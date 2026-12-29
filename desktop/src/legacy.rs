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
        let mut header = Vec::new();
        loop {
            let b = self.socket.read_u8().await?;
            header.push(b);
            if b < 128 {
                break;
            }
            if header.len() == 5 {
                return Err(invalid());
            }
        }
        let n = take(&mut header.as_slice())? as usize;
        if n == 0 || n > LIMIT {
            return Err(invalid());
        }
        let mut buf = vec![0; n];
        self.socket.read_exact(&mut buf).await?;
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
pub async fn run(address: &str, player: &str, mut joined: impl FnMut()) -> io::Result<()> {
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
    loop {
        let frame = tokio::time::timeout(std::time::Duration::from_secs(45), wire.recv()).await??;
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
        778 => "26.4",
        779 => "26.4.1",
        _ => "Auto",
    }
}
pub fn requires_774(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    (lower.contains("version") || lower.contains("เวอร์ช") || lower.contains("รุ่น"))
        && lower
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .any(|v| v.trim_end_matches('.') == "1.21.11")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_version_in_refusal() {
        assert!(requires_774("กรุณาใช้เวอร์ชั่นเกม 1.21.11"));
        assert!(!requires_774("version 1.21.110"));
        assert!(!requires_774("Disconnected"));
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
            wire.send(0x2b, &7i64.to_be_bytes()).await.unwrap();
            let pong = wire.recv().await.unwrap();
            assert_eq!(pong[0], 0x1b);
            assert_eq!(&pong[1..], &7i64.to_be_bytes());
        });
        let mut joined = false;
        let _ = run(&address, "Bot", || joined = true).await;
        server.await.unwrap();
        assert!(joined);
    }
    #[test]
    fn auto_switches_wire_protocol_after_version_refusal() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async{
            let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address=listener.local_addr().unwrap().to_string();
            let _session=crate::session::Session::connect(&rt,eframe::egui::Context::default(),address,"Bot".into(),0).unwrap();
            for (index,expected) in [779,779,774].into_iter().enumerate(){
                let (socket,_)=tokio::time::timeout(std::time::Duration::from_secs(6),listener.accept()).await.unwrap().unwrap();
                let mut wire=Wire{socket,threshold:None};let frame=wire.recv().await.unwrap();let mut data=frame.as_slice();
                assert_eq!(take(&mut data).unwrap(),0);assert_eq!(take(&mut data).unwrap(),expected);
                let mut reply=Vec::new();let _=wire.recv().await.unwrap();
                match index{
                    0=>string(r#"{"version":{"name":"Velocity","protocol":779},"players":{"online":0,"max":10},"description":"mock"}"#,&mut reply),
                    1=>string(r#"{"text":"กรุณาใช้เวอร์ชั่นเกม 1.21.11"}"#,&mut reply),
                    _=>string(r#"{"text":"end of test"}"#,&mut reply),
                }
                wire.send(0,&reply).await.unwrap();
            }
        });
    }
}
