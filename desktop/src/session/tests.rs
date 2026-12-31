use tokio::runtime::Runtime;

use super::*;
use std::{
    io::{Read, Write},
    net::TcpListener,
    time::Duration,
};

#[test]
fn server_text_cannot_impersonate_lifecycle_events() {
    let rt = Runtime::new().unwrap();
    let wake: Wake = Arc::new(|| {});
    let mut bot = Session::saved("localhost:25565".into(), "Bot".into(), 779);
    let (tx, rx) = mpsc::channel();
    bot.events = rx;
    bot.state = BotState::Connecting;
    bot.status = "เข้าเกมแล้ว".into();
    assert_eq!(bot.metric(), 2);
    tx.send(SessionEvent::Joined).unwrap();
    bot.refresh(rt.handle(), &wake);
    assert_eq!(bot.metric(), 1);
    tx.send(SessionEvent::Disconnected("เข้าเกมแล้ว".into()))
        .unwrap();
    bot.refresh(rt.handle(), &wake);
    assert_eq!(bot.state, BotState::Failed);
    assert_eq!(bot.metric(), 3);
}
#[test]
fn retry_stops_for_terminal_reasons_and_limits_and_can_be_cancelled() {
    let runtime = Runtime::new().unwrap();
    let ctx: Wake = Arc::new(|| {});
    let create = |reason: &str, attempts| {
        let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        s.state = BotState::Connecting;
        s.status = reason.into();
        s.reconnect = true;
        s.attempts = attempts;
        s
    };
    let mut network = create("Connection reset by peer", 0);
    network.refresh(runtime.handle(), &ctx);
    let retry_at = network.retry_at.expect("transient failure schedules retry");
    network.refresh(runtime.handle(), &ctx);
    assert_eq!(network.retry_at, Some(retry_at));
    network.stop();
    assert!(network.retry_at.is_none());
    assert!(network.reconnect);
    for reason in [
        "You are banned",
        "Incorrect password",
        "Not whitelisted",
        crate::pacing::NOTICE,
    ] {
        let mut s = create(reason, 0);
        s.refresh(runtime.handle(), &ctx);
        assert!(s.retry_at.is_none(), "{reason}");
        assert!(s.reconnect);
    }
    let mut exhausted = create("Connection reset", crate::diagnostics::MAX_RETRIES);
    exhausted.refresh(runtime.handle(), &ctx);
    assert!(exhausted.retry_at.is_none());
    assert!(exhausted.reconnect);
    assert!(exhausted.status.contains("6"));
}
#[test]
fn restart_preserves_preference_and_stop_or_terminal_failure_wins() {
    let runtime = Runtime::new().unwrap();
    let ctx: Wake = Arc::new(|| {});
    for enabled in [false, true] {
        for reason in ["Connection reset", crate::pacing::NOTICE, "You are banned"] {
            let mut s = Session::saved("127.0.0.1:0".into(), "Bot".into(), 779);
            s.sample_online();
            s.reconnect = enabled;
            let (events, rx) = mpsc::channel();
            s.events = rx;
            let (stop, mut cancel) = oneshot::channel();
            s.stop = Some(stop);
            s.restart();
            assert_eq!(cancel.try_recv(), Ok(()));
            assert_eq!(s.reconnect, enabled);
            if reason == "Connection reset" {
                s.stop();
            }
            events
                .send(SessionEvent::Disconnected(reason.into()))
                .unwrap();
            drop(events);
            s.refresh(runtime.handle(), &ctx);
            assert_eq!(s.reconnect, enabled);
            assert!(s.state.idle() && s.retry_at.is_none() && s.intent.is_none());
            assert_eq!(s.backup_profile(false)["reconnect"], enabled);
        }
    }
}

#[test]
fn restart_reopens_once_with_reconnect_still_enabled() {
    let rt = Runtime::new().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut s = Session::saved(
        listener.local_addr().unwrap().to_string(),
        "Bot".into(),
        774,
    );
    s.sample_online();
    s.reconnect = true;
    let (tx, rx) = mpsc::channel();
    s.events = rx;
    s.stop = Some(oneshot::channel().0);
    s.restart();
    tx.send(SessionEvent::Stopped).unwrap();
    drop(tx);
    s.refresh(rt.handle(), &(Arc::new(|| {}) as Wake));
    assert!(!s.state.idle() && s.stop.is_some() && s.reconnect && s.intent.is_none());
    s.stop();
}

#[test]
fn brief_success_does_not_reset_retry_budget_and_password_is_redacted() {
    let runtime = Runtime::new().unwrap();
    let ctx: Wake = Arc::new(|| {});
    let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
    let (tx, rx) = mpsc::channel();
    s.events = rx;
    s.state = BotState::Connecting;
    s.attempts = 4;
    s.state = BotState::Playing;
    s.status = "sample display text".into();
    s.online_since = Some(std::time::Instant::now());
    s.refresh(runtime.handle(), &ctx);
    assert_eq!(s.attempts, 4);
    s.online_since = Some(std::time::Instant::now() - std::time::Duration::from_secs(61));
    s.refresh(runtime.handle(), &ctx);
    assert_eq!(s.attempts, 0);
    s.login_pass = "/login supersecret".into();
    tx.send(SessionEvent::Disconnected(
        "Incorrect password: supersecret".into(),
    ))
    .unwrap();
    drop(tx);
    s.refresh(runtime.handle(), &ctx);
    assert!(!s.status.contains("supersecret"));
    assert!(!s
        .last_disconnect
        .as_ref()
        .unwrap()
        .detail
        .contains("supersecret"));
}
#[test]
fn shared_chat_queue_rejects_overflow_without_recording_unsent_text() {
    let mut bot = Session::saved("localhost:25565".into(), "Bot".into(), 779);
    bot.sample_online();
    bot.keep_chat = true;
    let mut transport = bot.sample_chat();
    for i in 0..16 {
        bot.send_from_display(&format!("line {i}"), i % 2 == 0)
            .unwrap();
    }
    assert!(bot.send_chat("overflow").unwrap_err().contains("เต็ม"));
    assert_eq!(bot.chat_log.len(), 16);
    assert_eq!(transport.try_recv().unwrap(), "line 0");
    bot.send_chat("resumed").unwrap();
}

#[test]
fn auth_manual_and_auto_never_enter_history_or_diagnostics() {
    let runtime = Runtime::new().unwrap();
    let ctx: Wake = Arc::new(|| {});
    let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
    s.sample_online();
    s.keep_chat = true;
    let (tx, mut wire) = tokio::sync::mpsc::channel(16);
    s.commands.chat = tx;
    let (events, rx) = mpsc::channel();
    s.events = rx;
    for cmd in [
        "/LOGIN hidden-one",
        "/register hidden-two hidden-two",
        "/authme:login hidden-three",
    ] {
        s.send_chat(cmd).unwrap();
        assert_eq!(wire.try_recv().unwrap(), cmd);
    }
    assert!(s
        .send_from_display("/reg hidden-web hidden-web", true)
        .is_err());
    assert!(s.send_chat(&"a".repeat(257)).is_err());
    assert!(s.send_chat("text\n/login hidden-web").is_err());
    assert!(wire.try_recv().is_err());
    s.set_auto_login("hidden-four".into());
    events.send(SessionEvent::Joined).unwrap();
    s.refresh(runtime.handle(), &ctx);
    s.refresh(runtime.handle(), &ctx);
    assert_eq!(wire.try_recv().unwrap(), "/login hidden-four");
    assert!(wire.try_recv().is_err());
    s.send_chat("ordinary").unwrap();
    s.push_chat_line("[server] /register hidden-five hidden-five".into());
    s.push_chat_line("echo: hidden-one hidden-two hidden-four".into());
    assert!(s.chat_log.iter().any(|line| line.contains("ordinary")));
    assert!(s.chat_log.iter().all(|line| !line.contains("hidden-")));
    events
        .send(SessionEvent::Disconnected(
            "Incorrect password: hidden-one hidden-four".into(),
        ))
        .unwrap();
    s.refresh(runtime.handle(), &ctx);
    assert!(!s.status().contains("hidden-"));
    drop(events);
    s.refresh(runtime.handle(), &ctx);
    assert!(!s.last_disconnect.unwrap().detail.contains("hidden-"));
}

#[test]
fn chat_retention_is_opt_in_bounded_and_cleared() {
    let mut s = Session::saved("test:25565".into(), "Bot".into(), 779);
    s.push_chat_line("discard".into());
    assert!(s.chat_log.is_empty());
    s.keep_chat = true;
    s.chat_limit = 2;
    for n in 0..3 {
        s.push_chat_line(n.to_string());
    }
    assert_eq!(
        s.chat_log.iter().cloned().collect::<Vec<_>>(),
        vec!["1", "2"]
    );
    s.push_chat_line("ก".repeat(3000));
    assert_eq!(s.chat_log.back().unwrap().chars().count(), 2048);
    s.keep_chat = false;
    s.trim_chat();
    assert!(s.chat_log.is_empty());
    assert!(!s.capture_chat.load(std::sync::atomic::Ordering::Relaxed));
}

#[test]
fn offline_hello_uses_selected_version_and_reports_server_refusal() {
    for (version, encoded) in [
        (779, 0x8b),
        (778, 0x8a),
        (777, 0x89),
        (776, 0x88),
        (775, 0x87),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            // Both expected frames fit in one length byte.
            let mut frame = || {
                let mut length = [0];
                stream.read_exact(&mut length).unwrap();
                let mut data = vec![0; usize::from(length[0])];
                stream.read_exact(&mut data).unwrap();
                data
            };
            let handshake = frame();
            assert_eq!(&handshake[..3], &[0, encoded, 6]);
            assert_eq!(handshake.last(), Some(&2));
            let hello = frame();
            assert_eq!(&hello[..5], &[0, 3, b'B', b'o', b't']);
            assert_eq!(hello.len(), 5 + 16);
            let reason = br#"{"text":"mock refusal"}"#;
            let mut packet = vec![2 + reason.len() as u8, 0, reason.len() as u8];
            packet.extend(reason);
            stream.write_all(&packet).unwrap();
        });
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let session = Session::connect(
            runtime.handle(),
            Arc::new(|| {}),
            address,
            "Bot".into(),
            version,
        )
        .unwrap();
        let result = session.events.recv_timeout(Duration::from_secs(8)).unwrap();
        assert!(
            matches!(result,SessionEvent::Disconnected(ref msg) if msg.contains("mock refusal")),
            "{result:?}"
        );
        server.join().unwrap();
    }
}

#[test]
fn engine_runs_login_and_scheduler_without_painting_a_frame() {
    let runtime = Runtime::new().unwrap();
    let changes = Arc::new(tokio::sync::Notify::new());
    let mut manager = SessionManager::default();
    let mut bot = Session::saved("localhost:25565".into(), "Bot".into(), 779);
    bot.state = BotState::Connecting;
    bot.set_auto_login("test-fixture".into());
    let mut outgoing = bot.sample_chat();
    let (event, rx) = mpsc::channel();
    bot.events = rx;
    let (cancel, wait) = oneshot::channel();
    bot.stop = Some(cancel);
    manager.sessions.push(bot);
    let worker = Engine::spawn(runtime.handle(), manager, changes.clone(), Arc::new(|| {}));
    runtime.block_on(async {
        event.send(SessionEvent::Joined).unwrap();
        changes.notify_one();
        let line = tokio::time::timeout(Duration::from_secs(2), outgoing.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(line, "/login test-fixture");
        let mut engine = worker.state.lock().await;
        assert_eq!(engine.counts(), [1, 1, 0, 0]);
        engine.scheduler.jobs.push((now() + 1, false));
        drop(engine);
        changes.notify_one();
        tokio::time::timeout(Duration::from_secs(3), wait)
            .await
            .unwrap()
            .unwrap();
        assert!(worker.state.lock().await.scheduler.jobs.is_empty());
        assert!(outgoing.try_recv().is_err());
        worker.shutdown().await;
    });
}

#[test]
fn retry_deadline_and_shutdown_close_the_socket_without_ui_ticks() {
    let runtime = Runtime::new().unwrap();
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut bot = Session::saved(
            listener.local_addr().unwrap().to_string(),
            "Bot".into(),
            774,
        );
        bot.state = BotState::Reconnecting;
        bot.reconnect = true;
        bot.retry_at = Some(Instant::now() + Duration::from_millis(80));
        let mut manager = SessionManager::default();
        manager.sessions.push(bot);
        let worker = Engine::spawn(
            runtime.handle(),
            manager,
            Default::default(),
            Arc::new(|| {}),
        );
        let (mut socket, _) = tokio::time::timeout(Duration::from_secs(3), listener.accept())
            .await
            .unwrap()
            .unwrap();
        worker.shutdown().await;
        let mut received = Vec::new();
        use tokio::io::AsyncReadExt;
        tokio::time::timeout(Duration::from_secs(2), socket.read_to_end(&mut received))
            .await
            .unwrap()
            .unwrap();
    });
}
