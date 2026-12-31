//! One opt-in LAN controller. Only the local app can grant or revoke a lease.
//! Browser events are processed on the UI thread against the same Dashboard.
mod frame;
mod panel;
#[cfg(test)]
mod tests;

use axum::{
    body::to_bytes,
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use eframe::egui;
use std::{
    io::{self, Write},
    net::{IpAddr, SocketAddr, TcpListener, UdpSocket},
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{runtime::Runtime, sync::oneshot, task::JoinHandle};
use uuid::Uuid;

const WAIT: Duration = Duration::from_secs(45);
const TIMEOUT: Duration = Duration::from_secs(90);

pub fn port(text: &str) -> Option<u16> {
    text.trim().parse().ok().filter(|p| *p > 0)
}

fn local(ip: IpAddr) -> bool {
    matches!(ip, IpAddr::V4(v) if v.is_private() || v.is_loopback() || v.is_link_local())
}

#[derive(Clone, Copy)]
struct Device {
    id: Uuid,
    ip: IpAddr,
    approved: bool,
    updated: Instant,
    seq: u64,
}

#[derive(Default)]
struct Access {
    closed: bool,
    device: Option<Device>,
}
impl Access {
    fn current(&mut self) -> Option<Device> {
        self.device = self.device.filter(|d| {
            !self.closed && d.updated.elapsed() < if d.approved { TIMEOUT } else { WAIT }
        });
        self.device
    }
    fn authorize(&mut self, ip: IpAddr, headers: &HeaderMap) -> Result<Device, StatusCode> {
        let key = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .and_then(|s| Uuid::parse_str(s).ok());
        self.current()
            .filter(|d| d.ip == ip && Some(d.id) == key)
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

struct RequestFrame {
    id: Uuid,
    input: frame::Input,
    reply: oneshot::Sender<Vec<u8>>,
}

#[derive(Clone)]
struct WebState {
    host: String,
    origin: String,
    ctx: egui::Context,
    access: Arc<Mutex<Access>>,
    frames: mpsc::SyncSender<RequestFrame>,
}

async fn guard(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    {
        let matches = |name: header::HeaderName, expected: &str| {
            req.headers().get(name).is_some_and(|v| v == expected)
        };
        if !local(addr.ip())
            || !matches(header::HOST, &s.host)
            || (req.method() == axum::http::Method::POST && !matches(header::ORIGIN, &s.origin))
            || s.access.lock().unwrap().closed
        {
            return Err(StatusCode::FORBIDDEN);
        }
    }
    let mut r = next.run(req).await;
    let headers = r.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(
        "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"));
    Ok(r)
}

async fn connect(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<String, StatusCode> {
    let mut access = s.access.lock().unwrap();
    if access.current().is_some() {
        return Err(StatusCode::CONFLICT);
    }
    let id = Uuid::new_v4();
    access.device = Some(Device {
        id,
        ip: addr.ip(),
        approved: false,
        updated: Instant::now(),
        seq: 0,
    });
    drop(access);
    s.ctx.request_repaint();
    Ok(id.to_string())
}

async fn disconnect(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    let mut access = s.access.lock().unwrap();
    access.authorize(addr.ip(), &headers)?;
    access.device = None;
    drop(access);
    s.ctx.request_repaint();
    Ok(StatusCode::NO_CONTENT)
}

async fn render(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
) -> Result<Response, StatusCode> {
    let (parts, body) = req.into_parts();
    let device = s
        .access
        .lock()
        .unwrap()
        .authorize(addr.ip(), &parts.headers)?;
    if !device.approved {
        return Err(StatusCode::ACCEPTED);
    }
    let limit = if parts.headers.contains_key("x-lan-import") {
        11 * 1024 * 1024
    } else {
        64 * 1024
    };
    let bytes = to_bytes(body, limit)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let input = frame::Input::parse(&bytes)?;
    let (reply, rx) = oneshot::channel();
    let id = {
        let mut access = s.access.lock().unwrap();
        let mut device = access.authorize(addr.ip(), &parts.headers)?;
        if input.seq != device.seq + 1 {
            return Err(StatusCode::CONFLICT);
        }
        device.seq = input.seq;
        device.updated = Instant::now();
        s.frames
            .try_send(RequestFrame {
                id: device.id,
                input,
                reply,
            })
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
        access.device = Some(device);
        device.id
    };
    s.ctx.request_repaint();
    let bytes = tokio::time::timeout(Duration::from_secs(8), rx)
        .await
        .map_err(|_| StatusCode::GATEWAY_TIMEOUT)?
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let data = tokio::task::spawn_blocking(move || {
        let mut zip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        zip.write_all(&bytes)?;
        zip.finish()
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if !s
        .access
        .lock()
        .unwrap()
        .current()
        .is_some_and(|d| d.id == id && d.approved)
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream"),
            (header::CONTENT_ENCODING, "gzip"),
        ],
        data,
    )
        .into_response())
}

pub struct Mobile {
    url: String,
    access: Arc<Mutex<Access>>,
    frames: mpsc::Receiver<RequestFrame>,
    browser: Option<frame::Browser>,
    task: JoinHandle<()>,
}

impl Mobile {
    fn resolve_ip(text: &str) -> io::Result<IpAddr> {
        let ip: IpAddr = if text.trim().is_empty() {
            // Use the routing table only. Do not send a probe to the network.
            let route = UdpSocket::bind("0.0.0.0:0")?;
            route.connect("192.0.2.1:9")?;
            route.local_addr()?.ip()
        } else {
            text.trim().parse().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "กรอก IPv4 ของเครื่องนี้ เช่น 192.168.1.20",
                )
            })?
        };
        if !local(ip) || ip.is_loopback() {
            return Err(io::Error::new(
                io::ErrorKind::AddrNotAvailable,
                "กรุณาระบุ IPv4 ส่วนตัวของเครื่องนี้ใน LAN",
            ));
        }
        Ok(ip)
    }

    fn open(runtime: &Runtime, ctx: egui::Context, address: &str, port: u16) -> io::Result<Self> {
        let ip = Self::resolve_ip(address)?;
        Self::listen(runtime, ctx, TcpListener::bind((ip, port))?)
    }

    fn listen(runtime: &Runtime, ctx: egui::Context, listener: TcpListener) -> io::Result<Self> {
        let addr = listener.local_addr()?;
        let host = if addr.port() == 80 {
            addr.ip().to_string()
        } else {
            addr.to_string()
        };
        let url = format!("http://{host}");
        listener.set_nonblocking(true)?;
        let _guard = runtime.enter();
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let (tx, frames) = mpsc::sync_channel(1);
        let access = Arc::new(Mutex::new(Access::default()));
        let state = WebState {
            host,
            origin: url.clone(),
            ctx,
            access: access.clone(),
            frames: tx,
        };
        let app = Router::new()
            .route("/", get(|| async { Html(include_str!("mobile.html")) }))
            .route(
                "/mobile.css",
                get(|| async {
                    (
                        [("content-type", "text/css; charset=utf-8")],
                        include_str!("mobile/mobile.css"),
                    )
                }),
            )
            .route(
                "/mobile.js",
                get(|| async {
                    (
                        [("content-type", "text/javascript; charset=utf-8")],
                        include_str!("mobile/mobile.js"),
                    )
                }),
            )
            .route("/connect", post(connect))
            .route("/disconnect", post(disconnect))
            .route("/frame", post(render))
            .layer(middleware::from_fn_with_state(state.clone(), guard))
            .with_state(state);
        let task = runtime.spawn(async move {
            let _ = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        });
        Ok(Self {
            url,
            access,
            frames,
            browser: None,
            task,
        })
    }
    fn device(&self) -> Option<Device> {
        self.access.lock().unwrap().current()
    }
    fn decide(&self, id: Uuid, allow: bool) {
        let mut access = self.access.lock().unwrap();
        if let Some(mut d) = access.current().filter(|d| d.id == id) {
            d.approved = allow;
            d.updated = Instant::now();
            access.device = allow.then_some(d);
        }
    }
}
impl Drop for Mobile {
    fn drop(&mut self) {
        self.access.lock().unwrap().closed = true;
        self.task.abort();
    }
}

fn host_id() -> egui::Id {
    egui::Id::new("lan-host")
}
pub fn host(ctx: &egui::Context) -> egui::Context {
    ctx.data(|d| d.get_temp(host_id()))
        .unwrap_or_else(|| ctx.clone())
}
pub fn remote(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<egui::Context>(host_id()).is_some())
}

impl crate::Dashboard {
    pub(super) fn pump_browser(&mut self, ctx: &egui::Context, counts: [usize; 4]) -> bool {
        let Some(web) = self.mobile.as_mut() else {
            return false;
        };
        let current = web.device().filter(|d| d.approved).map(|d| d.id);
        if web.browser.as_ref().is_some_and(|b| Some(b.id) != current) {
            web.browser = None;
        }
        let Ok(req) = web.frames.try_recv() else {
            return false;
        };
        if req.reply.is_closed() || Some(req.id) != current {
            return false;
        }
        let mut browser = web
            .browser
            .take()
            .unwrap_or_else(|| frame::Browser::new(ctx, req.id));
        let bytes = browser.render(self, counts, req.input);
        if let Some(web) = &mut self.mobile {
            web.browser = Some(browser);
            let _ = req.reply.send(bytes);
        }
        true
    }
}
