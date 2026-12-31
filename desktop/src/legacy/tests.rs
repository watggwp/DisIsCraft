use super::*;

fn server(v: u16, phase: Phase, name: &str) -> u8 {
    let id = packets::RECV
        .iter()
        .find(|(p, n, _)| *p == phase && *n == name)
        .unwrap()
        .2[usize::from(v - 763)];
    assert_ne!(id, packets::ABSENT);
    id
}

#[tokio::test]
async fn compressed_offline_matrix() {
    for v in 763..=774 {
        tokio::time::timeout(std::time::Duration::from_secs(6), exchange(v))
            .await
            .unwrap_or_else(|_| panic!("protocol {v} timed out"));
    }
}

async fn exchange(v: u16) {
    use Phase::*;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (tx, rx) = std::sync::mpsc::sync_channel(4);
    let trace = |state: &str, name: &str, frame: &[u8]| {
        if std::env::var_os("DISISCRAFT_TEST_CODEC").is_some() {
            println!("FIXTURE {v} {state} {name} {frame:?}");
        }
    };
    let mock = async {
        let socket = listener.accept().await.unwrap().0;
        socket.set_nodelay(true).unwrap();
        let mut wire = Wire {
            socket,
            threshold: None,
            incoming: Default::default(),
        };
        let protocol = Protocol(v);
        let handshake = wire.recv().await.unwrap();
        let mut h = handshake.as_slice();
        assert_eq!(take(&mut h).unwrap(), 0);
        assert_eq!(take(&mut h).unwrap(), u32::from(v));
        assert_eq!(read_string(&mut h).unwrap(), "127.0.0.1");
        assert_eq!(h[2], 2);
        let hello = wire.recv().await.unwrap();
        trace("login", "login_start", &hello);
        assert_eq!(&hello[..5], &[0, 3, b'B', b'o', b't']);
        assert_eq!(hello.len(), 21 + usize::from(v == 763));
        if v == 763 {
            assert_eq!(hello[5], 1);
        }
        wire.send(server(v, Login, "compress"), &[1]).await.unwrap();
        wire.threshold = Some(1);
        let mut success = hello[hello.len() - 16..].to_vec();
        string("Bot", &mut success);
        success.push(0);
        if (766..768).contains(&v) {
            success.push(0);
        }
        wire.send(server(v, Login, "success"), &success)
            .await
            .unwrap();
        if v >= 764 {
            assert_eq!(
                wire.recv().await.unwrap(),
                [protocol.id(Login, "login_acknowledged").unwrap()]
            );
            let settings = wire.recv().await.unwrap();
            trace("configuration", "settings", &settings);
            assert_eq!(settings[0], protocol.id(Configuration, "settings").unwrap());
            assert_eq!(settings.len(), 14 + usize::from(v >= 768));
            if v >= 766 {
                wire.send(server(v, Configuration, "select_known_packs"), &[0])
                    .await
                    .unwrap();
                assert_eq!(
                    wire.recv().await.unwrap(),
                    [protocol.id(Configuration, "select_known_packs").unwrap(), 0]
                );
            }
            wire.send(server(v, Configuration, "finish_configuration"), &[])
                .await
                .unwrap();
            assert_eq!(
                wire.recv().await.unwrap(),
                [protocol.id(Configuration, "finish_configuration").unwrap()]
            );
        }
        // Only the entity ID out of the join payload is consumed.
        wire.send(server(v, Play, "login"), &7i32.to_be_bytes())
            .await
            .unwrap();
        if v == 763 {
            let settings = wire.recv().await.unwrap();
            trace("play", "settings", &settings);
            assert_eq!(settings[0], protocol.id(Play, "settings").unwrap());
        }
        let mut sys = Vec::new();
        if v >= 765 {
            sys.extend([8, 0, 5]);
            sys.extend(b"hello");
        } else {
            string(r#"{"text":"he","extra":[{"text":"llo"}]}"#, &mut sys);
        }
        sys.push(0);
        wire.send(server(v, Play, "system_chat"), &sys)
            .await
            .unwrap();
        for (name, text, remaining) in [
            ("chat_command", "login pass", if v < 766 { 21 } else { 0 }),
            ("chat_message", "hello world", 21 + usize::from(v >= 770)),
        ] {
            let data = wire.recv().await.unwrap();
            trace("play", name, &data);
            let mut b = &data[1..];
            assert_eq!(data[0], protocol.id(Play, name).unwrap());
            assert_eq!(read_string(&mut b).unwrap(), text);
            assert_eq!(b.len(), remaining);
            if remaining > 0 {
                assert_eq!(&b[8..21], &[0; 13]);
            }
        }
        wire.send(server(v, Play, "keep_alive"), &7i64.to_be_bytes())
            .await
            .unwrap();
        let pong = wire.recv().await.unwrap();
        trace("play", "keep_alive", &pong);
        assert_eq!(pong[0], protocol.id(Play, "keep_alive").unwrap());
        assert_eq!(&pong[1..], &7i64.to_be_bytes());
        let mut position = Vec::new();
        if v >= 768 {
            position.push(9);
        }
        for x in [3.0f64, 65., -2.] {
            position.extend(x.to_be_bytes());
        }
        if v >= 768 {
            position.extend([0; 24]);
        }
        position.extend([0; 8]);
        if v >= 768 {
            position.extend([0; 4]);
        } else {
            position.extend([0, 9]);
        }
        wire.send(server(v, Play, "position"), &position)
            .await
            .unwrap();
        assert_eq!(wire.recv().await.unwrap(), [0, 9]);
        let pos = wire.recv().await.unwrap();
        trace("play", "position_look", &pos);
        assert_eq!(pos[0], protocol.id(Play, "position_look").unwrap());
        assert_eq!(&pos[1..9], &3.0f64.to_be_bytes());
        assert_eq!(pos.len(), 34);
        if v >= 769 {
            assert_eq!(
                wire.recv().await.unwrap(),
                [protocol.id(Play, "player_loaded").unwrap()]
            );
        }
        let mut hp = 16.0f32.to_be_bytes().to_vec();
        hp.push(11);
        hp.extend(0.0f32.to_be_bytes());
        wire.send(server(v, Play, "update_health"), &hp)
            .await
            .unwrap();
        let actions = crate::control::parse("slot 4\nuse\nmove forward").unwrap();
        tx.send(crate::control::Input::Run(actions)).unwrap();
        let mut selected = false;
        let mut used = false;
        let mut moved = false;
        for _ in 0..30 {
            let frame = wire.recv().await.unwrap();
            let packet = |name| frame[0] == protocol.id(Play, name).unwrap();
            if packet("held_item_slot") {
                trace("play", "held_item_slot", &frame);
                assert_eq!(&frame[1..], &[0, 3]);
                selected = true;
            }
            if packet("use_item") {
                trace("play", "use_item", &frame);
                assert!(selected);
                assert_eq!(frame.len(), if v >= 767 { 11 } else { 3 });
                used = true;
            }
            if packet("position_look")
                && f64::from_be_bytes(frame[17..25].try_into().unwrap()) > -2.
            {
                assert!(used);
                moved = true;
                break;
            }
        }
        assert!(moved);
        let mut bag = vec![0, 12, 46];
        bag.extend([0; 47]);
        wire.send(server(v, Play, "window_items"), &bag)
            .await
            .unwrap();
        wire.send(server(v, Play, "keep_alive"), &8i64.to_be_bytes())
            .await
            .unwrap();
        let next = |name| protocol.id(Play, name).unwrap();
        while wire.recv().await.unwrap()[0] != next("keep_alive") {}
        tx.send(crate::control::Input::Run(vec![
            crate::control::Action::Click(9, false),
        ]))
        .unwrap();
        loop {
            let frame = wire.recv().await.unwrap();
            if frame[0] == next("window_click") {
                trace("play", "window_click", &frame);
                assert_eq!(&frame[1..], &[0, 12, 0, 9, 0, 0, 0, 0]);
                break;
            }
        }
    };
    let mut events = TestEvents {
        driver: Some(crate::control::Driver::new(rx)),
        ..Default::default()
    };
    let (_, result) = tokio::join!(mock, run(v, &address, "Bot", &mut events));
    assert!(result.is_err() && events.joined);
    assert_eq!(events.sent, 2);
    assert_eq!(events.chat, ["hello"]);
    assert_eq!(events.hp.get(), Some((16, 11)));
    assert_eq!(events.hotbar.get(), 3);
}

#[test]
fn exact_version_in_refusal() {
    use disiscraft::version::requested_protocol;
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
        Protocol(774).chat(&mut client, "/help").await.unwrap();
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
    let mut events = TestEvents::default();
    let _ = run(774, &address, "Bot", &mut events).await;
    server.await.unwrap();
    assert!(events.joined);
    assert_eq!(events.sent, 2);
    assert_eq!(events.chat, vec!["Please /login pass"]);
}

#[derive(Default)]
struct TestEvents {
    driver: Option<crate::control::Driver>,
    hp: std::cell::Cell<Option<(i32, i32)>>,
    hotbar: std::cell::Cell<u8>,
    joined: bool,
    sent: usize,
    chat: Vec<String>,
}
impl Events for TestEvents {
    fn driver(&mut self) -> Option<&mut crate::control::Driver> {
        self.driver.as_mut()
    }
    fn readings(&self, v: (i32, i32, i32, i32, i32)) {
        self.hp.set(Some((v.0, v.1)));
    }
    fn inventory(&self, bag: &crate::inventory::BagSnapshot) {
        self.hotbar.set(bag.selected_hotbar);
    }
    fn joined(&mut self) {
        self.joined = true;
    }
    fn dispatched(&mut self) {
        self.sent += 1;
    }
    fn incoming(&mut self, line: String) {
        self.chat.push(line);
    }
    fn outgoing(&mut self) -> Option<String> {
        if self.chat.is_empty() {
            return None;
        }
        ["/login pass", "hello world"]
            .get(self.sent)
            .map(|s| s.to_string())
    }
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

/// Reuse the vanilla traces from the locked dependency, never a remote game server.
/// The 26.4.1 client shares the 26.4 codec, with its own handshake number.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires ghast-protocol capture files from the local Cargo registry"]
async fn replay_26_sessions() {
    use crate::session::{Session, Wake};
    use tokio::time::{timeout, Duration};
    let root = std::path::PathBuf::from(
        std::env::var_os("DISISCRAFT_GHAST_FIXTURES")
            .expect("set to ghast-protocol/tests/fixtures"),
    );
    for (v, suffix) in [(775, "1_2"), (776, "2"), (777, "3"), (778, "4"), (779, "4")] {
        let data = std::fs::read(root.join(format!("capture_26_{suffix}.bin.zz"))).unwrap();
        let mut inflated = Vec::new();
        ZlibDecoder::new(data.as_slice())
            .take(32 * 1024 * 1024)
            .read_to_end(&mut inflated)
            .unwrap();
        let mut records = inflated.as_slice();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let wake: Wake = std::sync::Arc::new(|| {});
        let handle = tokio::runtime::Handle::current();
        let mut bot = Session::connect(&handle, wake.clone(), addr, "Bot".into(), v).unwrap();
        timeout(Duration::from_secs(12), async {
            let socket = listener.accept().await.unwrap().0;
            socket.set_nodelay(true).unwrap();
            let mut wire = Wire {
                socket,
                threshold: None,
                incoming: Default::default(),
            };
            let handshake = wire.recv().await.unwrap();
            let mut start = handshake.as_slice();
            take(&mut start).unwrap();
            assert_eq!(take(&mut start).unwrap(), u32::from(v));
            let _hello = wire.recv().await.unwrap();
            let mut compression = None;
            let mut login_packets = 0;
            let mut play = 0;
            while !records.is_empty() {
                let [state, direction] = array(&mut records).unwrap();
                let id = u8::try_from(take(&mut records).unwrap()).unwrap();
                let size = take(&mut records).unwrap();
                let mut body = bytes(&mut records, size as usize).unwrap();
                if direction != 0 || state < 2 {
                    continue;
                }
                wire.send(id, body).await.unwrap();
                if state == 2 {
                    login_packets += 1;
                    if login_packets == 1 {
                        compression = Some(take(&mut body).unwrap() as usize);
                        if v < 778 {
                            wire.threshold = compression;
                        }
                    } else {
                        // Starting in 26.4, compression begins after the login acknowledgement.
                        wire.recv().await.unwrap();
                        wire.threshold = compression;
                    }
                }
                if state == 4 {
                    play += 1;
                    if play == 48 {
                        break;
                    }
                }
            }
            assert_eq!(login_packets, 2);
            let mut sent = false;
            loop {
                bot.refresh(&handle, &wake);
                if !sent && bot.metric() == 1 {
                    bot.send_chat("/phase_a_probe").unwrap();
                    sent = true;
                }
                tokio::select! {
                    frame=wire.recv()=>{
                        let frame=frame.unwrap_or_else(|e|panic!("protocol {v}: {e}"));
                        if frame.windows(13).any(|w|w==b"phase_a_probe"){break;}
                    }
                    _=tokio::time::sleep(Duration::from_millis(20))=>{}
                }
            }
            assert!(sent);
            bot.stop();
            println!("protocol {v} entered play and sent probe");
        })
        .await
        .unwrap_or_else(|_| panic!("timeout for protocol {v}"));
    }
}
