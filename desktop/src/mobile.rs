use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::get,
    Json, Router,
};
use eframe::egui;
use std::{
    net::{TcpListener, UdpSocket},
    sync::{mpsc, Arc, RwLock},
};
use tokio::{runtime::Runtime, task::JoinHandle};

type Rows = Vec<(String, String, String)>;
pub type Command = (String, String, bool);

#[derive(Clone)]
struct WebState {
    token: String,
    rows: Arc<RwLock<Rows>>,
    commands: mpsc::SyncSender<Command>,
    ctx: egui::Context,
    enabled: Arc<std::sync::atomic::AtomicBool>,
}

impl WebState {
    fn authorized(&self, headers: &HeaderMap) -> Result<(), StatusCode> {
        if self.enabled.load(std::sync::atomic::Ordering::Acquire)
            && headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                == Some(self.token.as_str())
        {
            Ok(())
        } else {
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

async fn list(State(s): State<WebState>, headers: HeaderMap) -> Result<Json<Rows>, StatusCode> {
    s.authorized(&headers)?;
    Ok(Json(
        s.rows
            .read()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .clone(),
    ))
}
async fn control(
    State(s): State<WebState>,
    headers: HeaderMap,
    Json(command): Json<Command>,
) -> Result<StatusCode, StatusCode> {
    s.authorized(&headers)?;
    if !s
        .rows
        .read()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .iter()
        .any(|(host, name, _)| host == &command.0 && name == &command.1)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    s.commands
        .try_send(command)
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    s.ctx.request_repaint();
    Ok(StatusCode::ACCEPTED)
}

pub struct Mobile {
    pub url: String,
    pub code: String,
    pub commands: mpsc::Receiver<Command>,
    rows: Arc<RwLock<Rows>>,
    task: JoinHandle<()>,
    enabled: Arc<std::sync::atomic::AtomicBool>,
}
impl Mobile {
    pub fn open(runtime: &Runtime, ctx: egui::Context) -> std::io::Result<Self> {
        let route = UdpSocket::bind("0.0.0.0:0")?;
        route.connect("192.0.2.1:9")?;
        let listener = TcpListener::bind((route.local_addr()?.ip(), 0))?;
        Self::listen(runtime, ctx, listener)
    }
    fn listen(
        runtime: &Runtime,
        ctx: egui::Context,
        listener: TcpListener,
    ) -> std::io::Result<Self> {
        let url = format!("http://{}", listener.local_addr()?);
        listener.set_nonblocking(true)?;
        let _guard = runtime.enter();
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let code = uuid::Uuid::new_v4().simple().to_string();
        let rows = Arc::new(RwLock::new(Vec::new()));
        let enabled = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let (tx, commands) = mpsc::sync_channel(32);
        let state = WebState {
            token: code.clone(),
            rows: rows.clone(),
            commands: tx,
            ctx,
            enabled: enabled.clone(),
        };
        let app = Router::new()
            .route("/", get(|| async { Html(include_str!("mobile.html")) }))
            .route(
                "/interface.css",
                get(|| async {
                    (
                        [("content-type", "text/css; charset=utf-8")],
                        include_str!("../../assets/interface.css"),
                    )
                }),
            )
            .route("/bots", get(list).post(control))
            .layer(axum::extract::DefaultBodyLimit::max(2048))
            .with_state(state);
        let task = runtime.spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Ok(Self {
            url,
            code,
            commands,
            rows,
            task,
            enabled,
        })
    }
    pub fn update(&self, rows: Rows) {
        if let Ok(mut current) = self.rows.write() {
            *current = rows;
        }
    }
}
impl Drop for Mobile {
    fn drop(&mut self) {
        self.enabled
            .store(false, std::sync::atomic::Ordering::Release);
        self.task.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpStream,
        time::Duration,
    };

    #[test]
    fn browser_control_requires_pairing_and_stops_listening() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let web = Mobile::listen(&runtime, egui::Context::default(), listener).unwrap();
        web.update(vec![("local".into(), "Bot".into(), "online".into())]);
        let request = |method: &str, path: &str, key: &str, body: &str| {
            let mut stream = TcpStream::connect(addr).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            write!(stream,"{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nAuthorization: Bearer {key}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
            let mut data = String::new();
            stream.read_to_string(&mut data).unwrap();
            data
        };
        let html = request("GET", "/", "", "");
        assert!(html.contains("<!doctype html>") && html.contains("/interface.css"));
        let styles = request("GET", "/interface.css", "", "");
        assert!(styles.contains("text/css") && styles.contains("--accent"));
        assert!(request("GET", "/bots", "wrong", "").starts_with("HTTP/1.1 401"));
        assert!(request("GET", "/bots", &web.code, "").contains("online"));
        for start in [true, false] {
            let command = ("local".to_owned(), "Bot".to_owned(), start);
            assert!(request(
                "POST",
                "/bots",
                &web.code,
                &serde_json::to_string(&command).unwrap()
            )
            .starts_with("HTTP/1.1 202"));
            assert_eq!(
                web.commands.recv_timeout(Duration::from_secs(1)).unwrap(),
                command
            );
        }
        drop(web);
        for _ in 0..100 {
            if TcpStream::connect(addr).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("listener still open");
    }
}
