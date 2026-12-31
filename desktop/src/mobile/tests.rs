use super::*;
use std::{
    io::{Read, Write},
    net::TcpStream,
};

fn request(addr: SocketAddr, path: &str, origin: &str, key: &str, body: &str) -> (u16, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let method = if path == "/" { "GET" } else { "POST" };
    write!(stream,"{method} {path} HTTP/1.1\r\nHost: {addr}\r\nOrigin: {origin}\r\nConnection: close\r\nAuthorization: Bearer {key}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    let mut data = vec![];
    stream.read_to_end(&mut data).unwrap();
    let pos = data.windows(4).position(|b| b == b"\r\n\r\n").unwrap() + 4;
    (
        std::str::from_utf8(&data[9..12]).unwrap().parse().unwrap(),
        data.split_off(pos),
    )
}

#[test]
fn lan_is_opt_in_requires_local_approval_and_revokes_access() {
    let mut d = super::super::layout_tests::sample();
    assert!(d.mobile.is_none());
    assert_eq!(port("8765"), Some(8765));
    for invalid in ["0", "-2", "65536", "port", ""] {
        assert!(port(invalid).is_none());
    }
    let ctx = egui::Context::default();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    d.mobile = Some(Mobile::listen(&runtime, ctx.clone(), listener).unwrap());
    let url = format!("http://{addr}");
    let send = |path: &str, key: &str, body: &str| request(addr, path, &url, key, body);
    assert!(String::from_utf8(send("/", "", "").1)
        .unwrap()
        .contains("<canvas"));
    assert_eq!(
        request(addr, "/connect", "http://other.invalid", "", "").0,
        403
    );
    assert_eq!(send("/frame", "unknown", "{}").0, 401);
    let key = String::from_utf8(send("/connect", "", "").1).unwrap();
    let frame = r#"{"seq":1,"width":1080,"height":720,"events":[]}"#;
    assert_eq!(send("/frame", &key, frame).0, 202);
    assert_eq!(send("/connect", "", "").0, 409);
    let web = d.mobile.as_ref().unwrap();
    let pending = web.device().unwrap();
    web.decide(pending.id, false);
    assert_eq!(send("/frame", &key, frame).0, 401);
    let key = String::from_utf8(send("/connect", "", "").1).unwrap();
    web.decide(pending.id, true);
    assert_eq!(send("/frame", &key, frame).0, 202);
    web.decide(web.device().unwrap().id, true);
    assert_eq!(send("/frame", "wrong", frame).0, 401);
    assert_eq!(send("/frame", &key, "{}").0, 400);
    std::thread::scope(|scope| {
        let task = scope.spawn(|| send("/frame", &key, frame));
        for _ in 0..200 {
            if d.pump_browser(&ctx, [2, 2, 0, 0]) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let (status, bytes) = task.join().unwrap();
        assert_eq!(status, 200);
        let mut unzipped = vec![];
        flate2::read::GzDecoder::new(bytes.as_slice())
            .read_to_end(&mut unzipped)
            .unwrap();
        let len = u32::from_le_bytes(unzipped[..4].try_into().unwrap()) as usize;
        let meta: serde_json::Value = serde_json::from_slice(&unzipped[4..4 + len]).unwrap();
        assert!(!meta["meshes"].as_array().unwrap().is_empty());
        assert!(!meta["textures"].as_array().unwrap().is_empty());
    });
    assert_eq!(send("/frame", &key, frame).0, 409);
    assert_eq!(send("/disconnect", &key, "").0, 204);
    assert_eq!(send("/frame", &key, frame).0, 401);
    drop(d.mobile.take());
    for _ in 0..100 {
        if TcpStream::connect(addr).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("listener still open");
}

#[test]
#[ignore = "manual, loopback-only headless browser fixture with sample sessions"]
fn lan_loopback_preview() {
    let Ok(path) = std::env::var("DISISCRAFT_PREVIEW_URL") else {
        return;
    };
    let mut app = crate::layout_tests::sample();
    let ctx = egui::Context::default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    app.lan_port = listener.local_addr().unwrap().port().to_string();
    let web = Mobile::listen(&runtime, ctx.clone(), listener).unwrap();
    let url = web.url.clone();
    app.mobile = Some(web);
    std::fs::write(&path, &url).unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120)
        && std::fs::read_to_string(&path).ok().as_ref() == Some(&url)
    {
        let web = app.mobile.as_ref().unwrap();
        if let Some(device) = web.device().filter(|d| !d.approved && d.ip.is_loopback()) {
            web.decide(device.id, true);
        }
        app.pump_browser(&ctx, [2, 2, 0, 0]);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn lan_address_and_session_boundaries() {
    for invalid in ["0.0.0.0", "127.0.0.1", "203.0.113.7", "::", "localhost"] {
        assert!(Mobile::resolve_ip(invalid).is_err());
    }
    let ip = Mobile::resolve_ip(" 192.168.1.32 ").unwrap();
    let id = Uuid::new_v4();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        format!("Bearer {id}").parse().unwrap(),
    );
    let mut access = Access::default();
    let mut device = Device {
        id,
        ip,
        approved: false,
        updated: Instant::now(),
        seq: 0,
    };
    access.device = Some(device);
    assert!(access
        .authorize("192.168.1.33".parse().unwrap(), &headers)
        .is_err());
    assert!(access.authorize(ip, &headers).is_ok());
    device.updated = Instant::now() - WAIT;
    access.device = Some(device);
    assert!(access.current().is_none());
    device.approved = true;
    device.updated = Instant::now() - TIMEOUT;
    access.device = Some(device);
    assert!(access.current().is_none());
}
