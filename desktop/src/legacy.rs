mod dialogs;
mod items;
mod packets;
mod play;
mod windows;
mod world;
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use std::io::{self, Read, Write};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
const LIMIT: usize = 8 * 1024 * 1024;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "แพ็กเก็ต Minecraft ไม่ถูกต้อง")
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
        let mut packet = Vec::new();
        var(u32::from(id), &mut packet);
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
        tokio::time::timeout(
            std::time::Duration::from_secs(8),
            self.socket.write_all(&length),
        )
        .await?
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
#[derive(PartialEq, Eq, Clone, Copy)]
enum Phase {
    Handshaking,
    Login,
    Configuration,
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
            if count > 65536 || (elem_tag == 0 && count != 0) {
                return None;
            }
            for _ in 0..count {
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

pub(crate) trait Events {
    fn joined(&mut self);
    fn dispatched(&mut self);
    fn incoming(&mut self, line: String);
    fn outgoing(&mut self) -> Option<String>;
    fn driver(&mut self) -> Option<&mut crate::control::Driver> {
        None
    }
    fn inventory(&self, _bag: &crate::inventory::BagSnapshot) {}
    fn readings(&self, _value: (i32, i32, i32, i32, i32)) {}
    fn combat(&self) -> (bool, bool) {
        (false, true)
    }
    fn schedule(&mut self, _tick: u64) {}
    fn chat_ready(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy)]
struct Protocol(u16);

impl Protocol {
    fn id(self, phase: Phase, name: &str) -> io::Result<u8> {
        packets::SEND
            .iter()
            .find(|(p, n, _)| *p == phase && *n == name)
            .map(|(_, _, ids)| ids[usize::from(self.0 - 763)])
            .filter(|id| *id != packets::ABSENT)
            .ok_or_else(invalid)
    }

    fn name(self, phase: Phase, id: u32) -> &'static str {
        if id >= u32::from(packets::ABSENT) {
            return "";
        }
        packets::RECV
            .iter()
            .find(|(p, _, ids)| *p == phase && ids[usize::from(self.0 - 763)] == id as u8)
            .map_or("", |(_, name, _)| name)
    }

    async fn settings(self, wire: &mut Wire, phase: Phase) -> io::Result<()> {
        let mut body = Vec::new();
        string("en_us", &mut body);
        body.extend([4, 0, 1, 127, 1, 0, 1]);
        if self.0 >= 768 {
            body.push(2);
        }
        wire.send(self.id(phase, "settings")?, &body).await
    }

    async fn chat(self, wire: &mut Wire, text: &str) -> io::Result<()> {
        let text = text.trim();
        let command = text.strip_prefix('/').map(str::trim_start);
        let content = command.unwrap_or(text);
        if content.is_empty()
            || text.encode_utf16().count() > 256
            || text.chars().any(char::is_control)
        {
            return Err(invalid());
        }
        let mut body = Vec::new();
        string(content, &mut body);
        if command.is_none() || self.0 < 766 {
            let millis = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            body.extend(millis.to_be_bytes());
            body.extend(0i64.to_be_bytes());
            // Offline clients have no signatures (or signed arguments), nor last-seen signatures.
            body.extend([0; 5]);
            if self.0 >= 770 {
                body.push(1);
            }
        }
        let name = if command.is_some() {
            "chat_command"
        } else {
            "chat_message"
        };
        wire.send(self.id(Phase::Play, name)?, &body).await
    }
}

fn bytes<'a>(b: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    let (head, tail) = b.split_at_checked(n).ok_or_else(invalid)?;
    *b = tail;
    Ok(head)
}

fn array<const N: usize>(b: &mut &[u8]) -> io::Result<[u8; N]> {
    bytes(b, N)?.try_into().map_err(|_| invalid())
}

fn json_text(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::String(s) => out.push_str(s),
        serde_json::Value::Array(list) => {
            for element in list {
                json_text(element, out)
            }
        }
        serde_json::Value::Object(obj) => {
            for key in ["text", "translate", "with", "extra"] {
                if let Some(element) = obj.get(key) {
                    if key == "with" {
                        out.push(' ');
                    }
                    json_text(element, out)
                }
            }
        }
        _ => {}
    }
}

fn component(b: &mut &[u8], json: bool) -> io::Result<String> {
    if !json {
        return Ok(read_anon_nbt_text(b).unwrap_or_default());
    }
    let raw = read_string(b)?;
    if raw.len() > 262144 {
        return Err(invalid());
    }
    let Ok(value) = serde_json::from_str(&raw) else {
        return Ok(raw);
    };
    let mut text = String::new();
    json_text(&value, &mut text);
    Ok(text)
}

fn player_message(v: u16, b: &mut &[u8]) -> io::Result<String> {
    if v >= 770 {
        take(b)?;
    }
    bytes(b, 16)?;
    take(b)?;
    if bytes(b, 1)?[0] != 0 {
        bytes(b, 256)?;
    }
    read_string(b)
}

#[derive(Default)]
struct Pose {
    xyz: [f64; 3],
    angles: [f32; 2],
    loaded: bool,
}
impl Pose {
    fn teleport(&mut self, v: u16, b: &mut &[u8]) -> io::Result<u32> {
        let mut id = if v >= 768 { take(b)? } else { 0 };
        let mut xyz = [0.; 3];
        for value in &mut xyz {
            *value = f64::from_be_bytes(array(b)?);
        }
        if v >= 768 {
            bytes(b, 24)?;
        }
        let mut angles = [f32::from_be_bytes(array(b)?), f32::from_be_bytes(array(b)?)];
        let flags = if v >= 768 {
            u32::from_be_bytes(array(b)?)
        } else {
            let flags = bytes(b, 1)?[0];
            id = take(b)?;
            u32::from(flags)
        };
        for (i, x) in xyz.iter_mut().enumerate() {
            if flags & (1 << i) != 0 {
                *x += self.xyz[i];
            }
            if !x.is_finite() || x.abs() > 32_000_000. {
                return Err(invalid());
            }
        }
        for (i, a) in angles.iter_mut().enumerate() {
            if flags & (8 << i) != 0 {
                *a += self.angles[i];
            }
            if !a.is_finite() {
                return Err(invalid());
            }
        }
        self.xyz = xyz;
        self.angles = angles;
        Ok(id)
    }

    fn position(&self, ground: bool) -> Vec<u8> {
        let mut body = Vec::with_capacity(33);
        for x in self.xyz {
            body.extend(x.to_be_bytes());
        }
        for a in self.angles {
            body.extend(a.to_be_bytes());
        }
        body.push(ground as u8);
        body
    }
}

pub(crate) async fn run(
    v: u16,
    address: &str,
    player: &str,
    events: &mut impl Events,
) -> io::Result<()> {
    use tokio::time::{Duration, Instant};
    if !(763..=774).contains(&v) {
        return Err(invalid());
    }
    let protocol = Protocol(v);
    let (host, port) = address.rsplit_once(':').ok_or_else(invalid)?;
    let port: u16 = port.parse().map_err(|_| invalid())?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let socket =
        tokio::time::timeout(Duration::from_secs(8), TcpStream::connect((host, port))).await??;
    socket.set_nodelay(true)?;
    let mut wire = Wire {
        socket,
        threshold: None,
        incoming: Default::default(),
    };
    let mut body = Vec::new();
    var(u32::from(v), &mut body);
    string(host, &mut body);
    body.extend(port.to_be_bytes());
    body.push(2);
    wire.send(protocol.id(Phase::Handshaking, "set_protocol")?, &body)
        .await?;
    body.clear();
    string(player, &mut body);
    if v == 763 {
        body.push(1);
    }
    use md5::{Digest, Md5};
    let digest: [u8; 16] = Md5::digest(format!("OfflinePlayer:{player}").as_bytes()).into();
    body.extend(uuid::Builder::from_md5_bytes(digest).into_uuid().as_bytes());
    wire.send(protocol.id(Phase::Login, "login_start")?, &body)
        .await?;
    let mut phase = Phase::Login;
    let mut game = play::Game::default();
    let mut joined = false;
    let timeout = Duration::from_secs(45);
    let mut deadline = Instant::now() + timeout;
    let mut timer = tokio::time::interval(Duration::from_millis(50));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let frame = tokio::select! {
            res = tokio::time::timeout_at(deadline, wire.recv()) => res??,
            _ = timer.tick(), if joined && phase==Phase::Play => {
                game.tick(protocol,&mut wire,events).await?;
                continue;
            }
        };
        deadline = Instant::now() + timeout;
        let mut b = frame.as_slice();
        let name = protocol.name(phase, take(&mut b)?);
        let id = |n: &str| protocol.id(phase, n);
        match name {
            "disconnect" | "kick_disconnect" => {
                let message = component(&mut b, phase == Phase::Login || v < 765)?;
                return Err(io::Error::other(format!(
                    "เซิร์ฟเวอร์ตัดการเชื่อมต่อ: {}",
                    message
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(300)
                        .collect::<String>()
                )));
            }
            "encryption_begin" => {
                return Err(io::Error::other(
                    "เซิร์ฟเวอร์ขอการเข้ารหัส/ยืนยันบัญชี รุ่นนี้รองรับ offline-mode",
                ))
            }
            "success" if v == 763 => phase = Phase::Play,
            "success" | "start_configuration" => {
                wire.send(
                    id(if phase == Phase::Login {
                        "login_acknowledged"
                    } else {
                        "configuration_acknowledged"
                    })?,
                    &[],
                )
                .await?;
                phase = Phase::Configuration;
                game = play::Game::default();
                protocol.settings(&mut wire, phase).await?;
            }
            "compress" => wire.threshold = usize::try_from(take(&mut b)? as i32).ok(),
            "login_plugin_request" | "cookie_request" => {
                let mut reply = Vec::new();
                if name == "cookie_request" {
                    string(&read_string(&mut b)?, &mut reply);
                } else {
                    var(take(&mut b)?, &mut reply);
                }
                reply.push(0);
                wire.send(
                    id(if name == "cookie_request" {
                        "cookie_response"
                    } else {
                        "login_plugin_response"
                    })?,
                    &reply,
                )
                .await?;
            }
            "finish_configuration" => {
                wire.send(id("finish_configuration")?, &[]).await?;
                phase = Phase::Play;
            }
            "keep_alive" => wire.send(id("keep_alive")?, bytes(&mut b, 8)?).await?,
            "ping" => wire.send(id("pong")?, bytes(&mut b, 4)?).await?,
            "select_known_packs" => wire.send(id("select_known_packs")?, &[0]).await?,
            "resource_pack_send" | "add_resource_pack" => {
                let mut reply = Vec::new();
                if v >= 765 {
                    reply.extend(bytes(&mut b, 16)?);
                }
                reply.push(1); // decline, never fetch arbitrary server URLs
                wire.send(id("resource_pack_receive")?, &reply).await?;
            }
            "code_of_conduct" => {
                return Err(io::Error::other("เซิร์ฟเวอร์กำหนดให้ผู้เล่นยอมรับกฎก่อนเข้าเกม"))
            }
            "login" => {
                if v == 763 {
                    protocol.settings(&mut wire, phase).await?;
                }
                if !joined {
                    events.joined();
                    joined = true;
                }
            }
            "registry_data" if v >= 771 => {
                let _ = game.dialogs.registry(b);
            }
            "respawn" => game.respawn(),
            "system_chat" | "profileless_chat" | "player_chat" => {
                let message = if name == "player_chat" {
                    player_message(v, &mut b)
                } else {
                    component(&mut b, v < 765)
                };
                if let Ok(line) = message {
                    if !line.trim().is_empty() {
                        events.incoming(line);
                    }
                }
            }
            "position" => {
                let teleport = game.teleport(v, &mut b)?;
                let mut reply = Vec::new();
                var(teleport, &mut reply);
                wire.send(id("teleport_confirm")?, &reply).await?;
                wire.send(id("position_look")?, &game.pose.position(false))
                    .await?;
                if !game.pose.loaded && v >= 769 {
                    wire.send(id("player_loaded")?, &[]).await?;
                }
                game.pose.loaded = true;
            }
            "chunk_batch_finished" => {
                wire.send(id("chunk_batch_received")?, &4f32.to_be_bytes())
                    .await?
            }
            _ if phase == Phase::Play => {
                game.packet(v, name, b)?;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
