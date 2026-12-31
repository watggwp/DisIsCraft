// Minecraft Java 1.21.11 packet IDs and fields: PrismarineJS/minecraft-data, data/pc/1.21.11/protocol.json.
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use std::io::{self, Read, Write};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
const LIMIT: usize = 8 * 1024 * 1024;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "แพ็กเก็ต 1.21.11 ไม่ถูกต้อง")
}
fn var(mut n: u32, out: &mut Vec<u8>) {
    while n >= 128 {
        out.push(n as u8 | 128);
        n >>= 7;
    }
    out.push(n as u8);
}
fn take(input: &mut &[u8]) -> io::Result<u32> {
    let mut n = 0;
    for i in 0..5 {
        let (&b, tail) = input.split_first().ok_or_else(invalid)?;
        *input = tail;
        if i == 4 && b > 15 {
            return Err(invalid());
        }
        n |= u32::from(b & 127) << (7 * i);
        if b < 128 {
            return Ok(n);
        }
    }
    Err(invalid())
}
fn string(s: &str, b: &mut Vec<u8>) {
    var(s.len() as u32, b);
    b.extend(s.bytes());
}
fn read_string(input: &mut &[u8]) -> io::Result<String> {
    let n = take(input)? as usize;
    let (s, remaining) = input.split_at_checked(n).ok_or_else(invalid)?;
    *input = remaining;
    String::from_utf8(s.to_vec()).map_err(|_| invalid())
}
struct Wire {
    socket: TcpStream,
    threshold: Option<usize>,
    incoming: PartialFrame,
}

#[derive(Default)]
struct PartialFrame {
    header: Vec<u8>,
    body: Vec<u8>,
    filled: usize,
}
impl Wire {
    async fn send(&mut self, id: u8, body: &[u8]) -> io::Result<()> {
        let mut packet = vec![id];
        packet.extend(body);
        let mut frame = Vec::new();
        if let Some(t) = self.threshold {
            if packet.len() >= t {
                var(packet.len() as u32, &mut frame);
                let mut z = ZlibEncoder::new(frame, Compression::fast());
                z.write_all(&packet)?;
                frame = z.finish()?;
            } else {
                frame.push(0);
                frame.extend(packet)
            }
        } else {
            frame = packet
        }
        let mut length = Vec::new();
        var(frame.len() as u32, &mut length);
        length.extend(frame);
        self.socket.write_all(&length).await
    }
    async fn recv(&mut self) -> io::Result<Vec<u8>> {
        // select! drops this future whenever outgoing chat wins. Each read commits
        // its progress to the connection before the next suspension point.
        let frame = &mut self.incoming;
        while frame.body.is_empty() {
            let byte = self.socket.read_u8().await?;
            frame.header.push(byte);
            if byte < 128 {
                let n = take(&mut frame.header.as_slice())? as usize;
                if n == 0 || n > LIMIT {
                    return Err(invalid());
                }
                frame.body.resize(n, 0);
                frame.header.clear();
            } else if frame.header.len() == 5 {
                return Err(invalid());
            }
        }
        while frame.filled < frame.body.len() {
            let count = self.socket.read(&mut frame.body[frame.filled..]).await?;
            if count == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            frame.filled += count;
        }
        frame.filled = 0;
        let buf = std::mem::take(&mut frame.body);
        if let Some(t) = self.threshold {
            let mut bytes = buf.as_slice();
            let size = take(&mut bytes)? as usize;
            if size == 0 {
                return Ok(bytes.to_vec());
            }
            if size < t || size > LIMIT {
                return Err(invalid());
            }
            let mut decoded = Vec::with_capacity(size);
            ZlibDecoder::new(bytes)
                .take(size as u64 + 1)
                .read_to_end(&mut decoded)?;
            if decoded.len() != size {
                return Err(invalid());
            }
            return Ok(decoded);
        }
        Ok(buf)
    }
}
enum Phase {
    Login,
    Config,
    Play,
}
fn read_nbt_u16(input: &mut &[u8]) -> Option<u16> {
    let (head, tail) = input.split_at_checked(2)?;
    *input = tail;
    Some(u16::from_be_bytes([head[0], head[1]]))
}

fn read_nbt_str(input: &mut &[u8]) -> Option<String> {
    let len = usize::from(read_nbt_u16(input)?);
    let (bytes, tail) = input.split_at_checked(len)?;
    *input = tail;
    Some(String::from_utf8_lossy(bytes).into_owned())
}

fn read_nbt_payload(tag: u8, input: &mut &[u8], out: &mut String, depth: usize) -> Option<()> {
    if depth > 16 {
        return None;
    }
    match tag {
        0 => {}
        1 => {
            *input = input.get(1..)?;
        }
        2 => {
            *input = input.get(2..)?;
        }
        3 | 5 => {
            *input = input.get(4..)?;
        }
        4 | 6 => {
            *input = input.get(8..)?;
        }
        7 => {
            let n = usize::try_from(i32::from_be_bytes(input.get(..4)?.try_into().ok()?)).ok()?;
            *input = input.get(4 + n..)?;
        }
        8 => {
            out.push_str(&read_nbt_str(input)?);
        }
        9 => {
            let elem_tag = *input.first()?;
            let count =
                usize::try_from(i32::from_be_bytes(input.get(1..5)?.try_into().ok()?)).ok()?;
            *input = input.get(5..)?;
            for _ in 0..count.min(256) {
                read_nbt_payload(elem_tag, input, out, depth + 1)?;
            }
        }
        10 => loop {
            let child_tag = *input.first()?;
            *input = &input[1..];
            if child_tag == 0 {
                break;
            }
            let key = read_nbt_str(input)?;
            if matches!(key.as_str(), "text" | "" | "extra" | "translate" | "with") {
                if key == "translate" || key == "with" {
                    let mut tmp = String::new();
                    read_nbt_payload(child_tag, input, &mut tmp, depth + 1)?;
                    if !tmp.is_empty() {
                        if !out.is_empty() && !out.ends_with(' ') {
                            out.push(' ');
                        }
                        out.push_str(&tmp);
                    }
                } else {
                    read_nbt_payload(child_tag, input, out, depth + 1)?;
                }
            } else {
                let mut discard = String::new();
                read_nbt_payload(child_tag, input, &mut discard, depth + 1)?;
            }
        },
        11 => {
            let n = usize::try_from(i32::from_be_bytes(input.get(..4)?.try_into().ok()?)).ok()?;
            *input = input.get(4 + n * 4..)?;
        }
        12 => {
            let n = usize::try_from(i32::from_be_bytes(input.get(..4)?.try_into().ok()?)).ok()?;
            *input = input.get(4 + n * 8..)?;
        }
        _ => return None,
    }
    Some(())
}

fn read_anon_nbt_text(input: &mut &[u8]) -> Option<String> {
    let root_tag = *input.first()?;
    *input = &input[1..];
    let mut out = String::new();
    read_nbt_payload(root_tag, input, &mut out, 0)?;
    let trimmed = out.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

async fn send_chat_or_command(wire: &mut Wire, text: &str) -> io::Result<()> {
    let clean: String = text.trim().chars().take(256).collect();
    if clean.is_empty() {
        return Ok(());
    }
    let mut body = Vec::new();
    if let Some(cmd) = clean.strip_prefix('/') {
        let cmd = cmd.trim_start();
        if cmd.is_empty() {
            return Ok(());
        }
        // 1.21.11 play.toServer 0x06 = chat_command (command: string)
        string(cmd, &mut body);
        wire.send(0x06, &body).await
    } else {
        // 1.21.11 play.toServer 0x08 = chat_message
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        string(&clean, &mut body);
        body.extend(millis.to_be_bytes());
        body.extend(0i64.to_be_bytes());
        body.push(0); // signature: None
        var(0, &mut body); // offset
        body.extend([0u8; 3]); // acknowledged bitset
        body.push(1); // checksum for empty LastSeen
        wire.send(0x08, &body).await
    }
}

pub async fn run(
    address: &str,
    player: &str,
    mut chat_rx: tokio::sync::mpsc::Receiver<String>,
    mut joined: impl FnMut(),
    mut dispatched: impl FnMut(),
    mut on_chat: impl FnMut(String),
) -> io::Result<()> {
    let (host, port) = address.rsplit_once(':').ok_or_else(invalid)?;
    let port: u16 = port.parse().map_err(|_| invalid())?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let socket = tokio::time::timeout(
        std::time::Duration::from_secs(8),
        TcpStream::connect((host, port)),
    )
    .await??;
    let mut wire = Wire {
        socket,
        threshold: None,
        incoming: Default::default(),
    };
    let mut body = Vec::new();
    var(774, &mut body);
    string(host, &mut body);
    body.extend(port.to_be_bytes());
    body.push(2);
    wire.send(0, &body).await?;
    body.clear();
    string(player, &mut body);
    // Java's offline UUID is MD5 of the name alone, with UUID v3 bits (no namespace).
    use md5::{Digest, Md5};
    let digest: [u8; 16] = Md5::digest(format!("OfflinePlayer:{player}").as_bytes()).into();
    body.extend(uuid::Builder::from_md5_bytes(digest).into_uuid().as_bytes());
    wire.send(0, &body).await?;
    let mut phase = Phase::Login;
    let mut loaded = false;
    let timeout = std::time::Duration::from_secs(45);
    let mut deadline = tokio::time::Instant::now() + timeout;
    let mut outgoing = true;
    let mut next_chat = tokio::time::Instant::now();
    loop {
        let frame = tokio::select! {
            res = tokio::time::timeout_at(deadline, wire.recv()) => res??,
            msg = async { tokio::time::sleep_until(next_chat).await; chat_rx.recv().await }, if outgoing && matches!(phase, Phase::Play) => {
                if let Some(text) = msg {
                    tokio::time::timeout_at(deadline, send_chat_or_command(&mut wire, &text)).await??;
                    dispatched();
                    next_chat = tokio::time::Instant::now() + crate::session::queue::CHAT_GAP;
                } else { outgoing = false; }
                continue;
            }
        };
        deadline = tokio::time::Instant::now() + timeout;
        let mut b = frame.as_slice();
        let id = take(&mut b)?;
        match (&phase, id) {
            (Phase::Login, 0) => return Err(io::Error::other(read_string(&mut b)?)),
            (Phase::Login, 1) => {
                return Err(io::Error::other(
                    "เซิร์ฟเวอร์ขอการเข้ารหัส/ยืนยันบัญชี รุ่นนี้รองรับ offline-mode",
                ))
            }
            (Phase::Login, 2) => {
                wire.send(3, &[]).await?;
                phase = Phase::Config;
                wire.send(
                    0,
                    &[5, b'e', b'n', b'_', b'u', b's', 4, 0, 1, 127, 1, 0, 1, 2],
                )
                .await?;
            }
            (Phase::Login, 3) => wire.threshold = Some(take(&mut b)? as usize),
            (Phase::Login, 4) => {
                let mut reply = Vec::new();
                var(take(&mut b)?, &mut reply);
                reply.push(0);
                wire.send(2, &reply).await?;
            }
            (Phase::Login, 5) | (Phase::Config, 0) => {
                let mut reply = Vec::new();
                string(&read_string(&mut b)?, &mut reply);
                reply.push(0);
                wire.send(if matches!(phase, Phase::Login) { 4 } else { 1 }, &reply)
                    .await?;
            }
            (Phase::Config, 2) | (Phase::Play, 0x20) => {
                return Err(io::Error::other(format!(
                    "เซิร์ฟเวอร์ตัดการเชื่อมต่อ: {}",
                    String::from_utf8_lossy(b)
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(300)
                        .collect::<String>()
                )))
            }
            (Phase::Config, 3) => {
                wire.send(3, &[]).await?;
                phase = Phase::Play;
            }
            (Phase::Config, 4) | (Phase::Config, 5) => wire.send(id as u8, b).await?,
            (Phase::Config, 0xe) => wire.send(7, &[0]).await?,
            (Phase::Config, 0x13) => {
                return Err(io::Error::other("เซิร์ฟเวอร์กำหนดให้ผู้เล่นยอมรับกฎก่อนเข้าเกม"))
            }
            (Phase::Play, 0x30) => joined(),
            (Phase::Play, 0x77) | (Phase::Play, 0x21) => {
                if let Some(msg) = read_anon_nbt_text(&mut b) {
                    on_chat(msg);
                }
            }
            (Phase::Play, 0x46) => {
                let mut reply = Vec::new();
                var(take(&mut b)?, &mut reply);
                wire.send(0, &reply).await?;
                if !loaded {
                    wire.send(0x2b, &[]).await?;
                    loaded = true;
                }
            }
            (Phase::Play, 0x2b) => wire.send(0x1b, b).await?,
            (Phase::Play, 0x3b) => wire.send(0x2c, b).await?,
            (Phase::Play, 0x0b) => wire.send(0x0a, &4f32.to_be_bytes()).await?,
            (Phase::Play, 0x74) => {
                wire.send(0x0f, &[]).await?;
                phase = Phase::Config;
                loaded = false;
            }
            _ => {}
        }
    }
}

pub fn label(version: u16) -> &'static str {
    match version {
        774 => "1.21.11",
        776 => "26.2",
        778 => "26.4",
        779 => "26.4.1",
        _ => "Auto",
    }
}
pub fn requested_protocol(reason: &str) -> Option<u16> {
    let lower = reason.to_lowercase();
    if !(lower.contains("version") || lower.contains("เวอร์ช") || lower.contains("รุ่น"))
    {
        return None;
    }
    let mut versions = lower
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|word| {
            [774, 776, 778, 779]
                .into_iter()
                .find(|&p| label(p) == word.trim_end_matches('.'))
        });
    let requested = versions.next()?;
    versions.all(|p| p == requested).then_some(requested)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_version_in_refusal() {
        assert_eq!(requested_protocol("กรุณาใช้เวอร์ชั่นเกม 1.21.11"), Some(774));
        assert_eq!(
            requested_protocol("เข้า lobby ไม่ได้: เซิร์ฟนี้ใช้เวอร์ชัน 26.2"),
            Some(776)
        );
        assert_eq!(requested_protocol("version 1.21.110"), None);
        assert_eq!(requested_protocol("Disconnected"), None);
    }

    async fn tcp_pair() -> (Wire, Wire) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let socket = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let peer = listener.accept().await.unwrap().0;
        let wrap = |socket| Wire {
            socket,
            threshold: None,
            incoming: Default::default(),
        };
        (wrap(socket), wrap(peer))
    }

    #[tokio::test]
    async fn outgoing_chat_does_not_discard_partial_header_or_body() {
        let (mut client, mut server) = tcp_pair().await;
        // 130 bytes, split between the VarInt bytes and again inside the body.
        for (chunk, header, filled) in [(&[0x82][..], 1, 0), (&[1, 7, 7][..], 0, 2)] {
            server.socket.write_all(chunk).await.unwrap();
            tokio::time::timeout(std::time::Duration::from_secs(2), async {
                loop {
                    tokio::select! {
                        biased;
                        result = client.recv() => panic!("incomplete frame: {result:?}"),
                        _ = tokio::task::yield_now() => {}
                    }
                    if client.incoming.header.len() == header && client.incoming.filled == filled {
                        break;
                    }
                }
            })
            .await
            .unwrap();
            send_chat_or_command(&mut client, "/help").await.unwrap();
            assert!(server.recv().await.unwrap().ends_with(b"help"));
        }
        server.socket.write_all(&[7; 128]).await.unwrap();
        server.socket.write_all(&[1, 9]).await.unwrap();
        assert_eq!(client.recv().await.unwrap(), vec![7; 130]);
        assert_eq!(client.recv().await.unwrap(), [9]);
    }

    #[tokio::test]
    async fn rejects_oversized_and_truncated_frames() {
        let mut large = vec![];
        var(LIMIT as u32 + 1, &mut large);
        for (data, kind) in [
            (large, io::ErrorKind::InvalidData),
            (vec![0x80; 5], io::ErrorKind::InvalidData),
            (vec![0], io::ErrorKind::InvalidData),
            (vec![3, 1], io::ErrorKind::UnexpectedEof),
        ] {
            let (mut client, mut server) = tcp_pair().await;
            server.socket.write_all(&data).await.unwrap();
            server.socket.shutdown().await.unwrap();
            assert_eq!(client.recv().await.unwrap_err().kind(), kind);
        }
    }

    #[tokio::test]
    async fn offline_774_compressed_login_configuration_and_play() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let mut wire = Wire {
                socket,
                threshold: None,
                incoming: Default::default(),
            };
            let handshake = wire.recv().await.unwrap();
            let mut h = handshake.as_slice();
            assert_eq!(take(&mut h).unwrap(), 0);
            assert_eq!(take(&mut h).unwrap(), 774);
            let hello = wire.recv().await.unwrap();
            assert_eq!(&hello[..5], &[0, 3, b'B', b'o', b't']);
            wire.send(3, &[1]).await.unwrap();
            wire.threshold = Some(1);
            let mut success = hello[5..].to_vec();
            string("Bot", &mut success);
            success.push(0);
            wire.send(2, &success).await.unwrap();
            assert_eq!(wire.recv().await.unwrap(), [3]);
            assert_eq!(wire.recv().await.unwrap()[0], 0);
            wire.send(14, &[0]).await.unwrap();
            assert_eq!(wire.recv().await.unwrap(), [7, 0]);
            wire.send(3, &[]).await.unwrap();
            assert_eq!(wire.recv().await.unwrap(), [3]);
            wire.send(0x30, &[]).await.unwrap();
            // Send system_chat (0x77): TAG_String ("Please /login pass") + isActionBar=false
            let mut sys = Vec::new();
            sys.push(8);
            sys.extend(18u16.to_be_bytes());
            sys.extend(b"Please /login pass");
            sys.push(0);
            wire.send(0x77, &sys).await.unwrap();
            // Expect chat_command (0x06) and chat_message (0x08)
            let cmd = wire.recv().await.unwrap();
            let mut c = cmd.as_slice();
            assert_eq!(take(&mut c).unwrap(), 0x06);
            assert_eq!(read_string(&mut c).unwrap(), "login pass");
            let chat = wire.recv().await.unwrap();
            let mut ch = chat.as_slice();
            assert_eq!(take(&mut ch).unwrap(), 0x08);
            assert_eq!(read_string(&mut ch).unwrap(), "hello world");
            wire.send(0x2b, &7i64.to_be_bytes()).await.unwrap();
            let pong = wire.recv().await.unwrap();
            assert_eq!(pong[0], 0x1b);
            assert_eq!(&pong[1..], &7i64.to_be_bytes());
        });
        let (chat_tx, chat_rx) = tokio::sync::mpsc::channel(16);
        let mut joined = false;
        let mut seen_chat = Vec::new();
        let mut dispatched = 0;
        let _ = run(
            &address,
            "Bot",
            chat_rx,
            || joined = true,
            || dispatched += 1,
            |line| {
                seen_chat.push(line);
                let _ = chat_tx.try_send("/login pass".into());
                let _ = chat_tx.try_send("hello world".into());
            },
        )
        .await;
        server.await.unwrap();
        assert!(joined);
        assert_eq!(dispatched, 2);
        assert_eq!(seen_chat, vec!["Please /login pass"]);
    }
    #[test]
    fn auto_switches_wire_protocol_after_version_refusal() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        for (requested, refusal) in [
            (774, "กรุณาใช้เวอร์ชั่นเกม 1.21.11"),
            (776, "เข้า lobby ไม่ได้: เซิร์ฟนี้ใช้เวอร์ชัน 26.2"),
        ] {
            rt.block_on(async {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let address = listener.local_addr().unwrap().to_string();
                let _session = crate::session::Session::connect(
                    rt.handle(), std::sync::Arc::new(||{}), address, "Bot".into(), 0
                ).unwrap();
                for (index, expected) in [779, 779, requested].into_iter().enumerate() {
                    let (socket, _) = tokio::time::timeout(
                        std::time::Duration::from_secs(8), listener.accept()
                    ).await.unwrap().unwrap();
                    let mut wire = Wire { socket, threshold: None, incoming: Default::default() };
                    let handshake = wire.recv().await.unwrap();
                    let mut data = handshake.as_slice();
                    assert_eq!(take(&mut data).unwrap(), 0);
                    assert_eq!(take(&mut data).unwrap(), expected);
                    let _request = wire.recv().await.unwrap();
                    let message = match index {
                        0 => serde_json::json!({"version":{"name":"Velocity","protocol":779},"players":{"online":0,"max":10},"description":"mock"}),
                        1 => serde_json::json!({"text":refusal}),
                        _ => serde_json::json!({"text":"end of test"}),
                    };
                    let mut reply = Vec::new();
                    string(&message.to_string(), &mut reply);
                    wire.send(0, &reply).await.unwrap();
                }
        });
        }
    }
}
