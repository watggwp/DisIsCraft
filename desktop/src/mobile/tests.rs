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
fn lan_requires_approval_for_multiple_tabs_and_disconnects_independently() {
    let mut d = crate::layout_tests::sample();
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

    let connect = || {
        let (status, token) = send("/connect", "", "");
        assert_eq!(status, 200);
        String::from_utf8(token).unwrap()
    };
    let first = connect();
    let second = connect();
    assert_ne!(first, second);
    let waiting = send("/frame", &first, "{}");
    assert_eq!(waiting.0, 202);
    assert_eq!(waiting.1.len(), 8);
    {
        let mut access = d.mobile.as_ref().unwrap().access.lock().unwrap();
        assert!(access.frames.is_empty());
        let id = Uuid::parse_str(&first).unwrap();
        assert!(access.approve(id, Role::Viewer));
        assert!(!access.approve(id, Role::Admin));
        assert!(access.approve(Uuid::parse_str(&second).unwrap(), Role::Controller));
    }
    let upload = r#"{"seq":1,"width":360,"height":720,"events":[],"upload":"{}"}"#;
    assert_eq!(send("/frame", &first, upload).0, 403);
    assert_eq!(send("/frame", &second, upload).0, 403);
    assert!(!d.mobile.as_ref().unwrap().export_secrets);
    crate::configure_fonts(&ctx);
    d.view.page = crate::Page::Mobile;
    for width in [360., 1250.] {
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 960.),
                )),
                ..Default::default()
            },
            |ctx| {
                d.browser_access(ctx);
                d.render(ctx, [2, 2, 0, 0]);
            },
        );
        let labels = output
            .shapes
            .into_iter()
            .filter_map(|shape| match shape.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert!(labels.contains("เชื่อมต่อ 2 แท็บ"));
        assert!(!labels.contains("รออนุญาต"));
        let (used, available) = ctx
            .data(|d| d.get_temp::<(f32, f32)>(egui::Id::new("content-width")))
            .unwrap();
        assert!(used <= available + 1., "LAN panel overflow at {width}");
    }
    let frame = r#"{"seq":1,"width":1080,"height":720,"events":[]}"#;
    assert_eq!(send("/frame", "wrong", frame).0, 401);
    assert_eq!(send("/frame", &first, "{}").0, 400);
    std::thread::scope(|scope| {
        let one = scope.spawn(|| send("/frame", &first, frame));
        let two = scope.spawn(|| send("/frame", &second, frame));
        let access = &d.mobile.as_ref().unwrap().access;
        for _ in 0..300 {
            if access.lock().unwrap().frames.len() == 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(access.lock().unwrap().frames.len(), 2);
        assert_eq!(send("/frame", &first, frame).0, 429);
        d.pump_browser(&ctx, [2, 2, 0, 0]);
        d.pump_browser(&ctx, [2, 2, 0, 0]);
        for task in [one, two] {
            let (status, bytes) = task.join().unwrap();
            assert_eq!(status, 200);
            let mut data = vec![];
            flate2::read::GzDecoder::new(bytes.as_slice())
                .read_to_end(&mut data)
                .unwrap();
            let len = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let meta: serde_json::Value = serde_json::from_slice(&data[4..4 + len]).unwrap();
            assert!(!meta["meshes"].as_array().unwrap().is_empty());
            assert!(!meta["textures"].as_array().unwrap().is_empty());
        }
    });
    assert_eq!(d.mobile.as_ref().unwrap().browsers.len(), 2);
    assert_eq!(send("/frame", &first, frame).0, 409);
    assert_eq!(send("/disconnect", &first, "").0, 204);
    assert_eq!(send("/frame", &first, frame).0, 401);
    assert_eq!(send("/frame", &second, frame).0, 409);
    d.pump_browser(&ctx, [2, 2, 0, 0]);
    let web = d.mobile.as_ref().unwrap();
    assert_eq!(web.browsers.len(), 1);
    assert!(web
        .browsers
        .contains_key(&Uuid::parse_str(&second).unwrap()));
    let third = connect();
    let next = frame.replace("\"seq\":1", "\"seq\":2");
    std::thread::scope(|scope| {
        let task = scope.spawn(|| send("/frame", &second, &next));
        for _ in 0..300 {
            if !web.access.lock().unwrap().frames.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        web.disconnect(Uuid::parse_str(&second).unwrap());
        assert_eq!(task.join().unwrap().0, 401);
    });
    assert_eq!(send("/disconnect", &third, "").0, 204);
    d.pump_browser(&ctx, [2, 2, 0, 0]);
    assert!(d.mobile.as_ref().unwrap().browsers.is_empty());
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
        // Explicit test-only approval on this isolated loopback fixture.
        let web = app.mobile.as_ref().unwrap();
        for (id, _, _, role, _) in web.clients() {
            if role.is_none() {
                web.access.lock().unwrap().approve(id, Role::Admin);
            }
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

    let ip = Mobile::resolve_ip("192.168.1.32").unwrap();
    let mut access = Access::default();
    let id = access.connect(ip).unwrap();
    let other = access.connect("192.168.1.33".parse().unwrap()).unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        format!("Bearer {id}").parse().unwrap(),
    );
    assert!(access
        .authorize("192.168.1.33".parse().unwrap(), &headers)
        .is_err());
    assert!(access.authorize(ip, &headers).is_ok());
    access.devices[0].updated = Instant::now() - TIMEOUT;
    assert!(access.authorize(ip, &headers).is_err());
    assert_eq!(access.devices.len(), 1);
    assert_eq!(access.devices[0].id, other);
    access.devices[0].created = Instant::now() - Duration::from_secs(8 * 3600);
    assert!(!access.approve(other, Role::Controller));
    let other = access.connect(ip).unwrap();
    for _ in 1..MAX_CLIENTS {
        access.connect(ip).unwrap();
    }
    assert_eq!(access.connect(ip), Err(StatusCode::TOO_MANY_REQUESTS));
    access.disconnect(other);
    assert!(access.connect(ip).is_ok());
}
