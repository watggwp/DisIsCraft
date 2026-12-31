//! The desktop opts in once. Each LAN tab gets an independent view and input queue slot.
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
    collections::{HashMap, VecDeque},
    io::{self, Write},
    net::{IpAddr, SocketAddr, TcpListener, UdpSocket},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{runtime::Runtime, sync::oneshot, task::JoinHandle};
use uuid::Uuid;

// Bound per-tab font atlases, texture caches and pending frame memory.
const MAX_CLIENTS: usize = 16;
const TIMEOUT: Duration = Duration::from_secs(90);

pub fn port(text: &str) -> Option<u16> {
    let digits = text.trim();
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|p| *p > 0)
}

fn local(ip: IpAddr) -> bool {
    matches!(ip, IpAddr::V4(v) if v.is_private() || v.is_loopback() || v.is_link_local())
}

// Smooth bursts of pointer events while bounding render and command work per tab.
struct Rate {
    available: f64,
    last: Instant,
}
impl Rate {
    const BURST: f64 = 12.;
    fn new() -> Self {
        Self {
            available: Self::BURST,
            last: Instant::now(),
        }
    }
    fn allow(&mut self, now: Instant) -> bool {
        self.available = (self.available
            + now.saturating_duration_since(self.last).as_secs_f64() * 45.)
            .min(Self::BURST);
        self.last = now;
        if self.available < 1. {
            return false;
        }
        self.available -= 1.;
        true
    }
}

struct Device {
    rate: Rate,
    id: Uuid,
    number: u64,
    ip: IpAddr,
    updated: Instant,
    seq: u64,
    // Only one frame may be uploading, queued or compressing per tab.
    slot: Arc<tokio::sync::Semaphore>,
}

#[derive(Default)]
struct Access {
    closed: bool,
    last_number: u64,
    devices: Vec<Device>,
    frames: VecDeque<RequestFrame>,
}
impl Access {
    fn retain(&mut self, keep: impl Fn(&Device) -> bool) {
        let before = self.devices.len();
        self.devices
            .retain(|device| device.updated.elapsed() < TIMEOUT && keep(device));
        if before != self.devices.len() {
            // Drop queued input before it can reach the shared Dashboard.
            self.frames
                .retain(|frame| self.devices.iter().any(|d| d.id == frame.id));
        }
    }
    fn expire(&mut self) {
        self.retain(|_| true);
    }
    fn connect(&mut self, ip: IpAddr) -> Result<Uuid, StatusCode> {
        self.expire();
        if self.closed {
            return Err(StatusCode::FORBIDDEN);
        }
        if self.devices.len() >= MAX_CLIENTS {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let id = Uuid::new_v4();
        self.last_number += 1;
        self.devices.push(Device {
            rate: Rate::new(),
            id,
            number: self.last_number,
            ip,
            updated: Instant::now(),
            seq: 0,
            slot: Arc::new(tokio::sync::Semaphore::new(1)),
        });
        Ok(id)
    }
    fn disconnect(&mut self, id: Uuid) {
        self.retain(|d| d.id != id);
    }
    fn authorize(&mut self, ip: IpAddr, headers: &HeaderMap) -> Result<&mut Device, StatusCode> {
        let key = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .and_then(|s| Uuid::parse_str(s).ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        self.expire();
        self.devices
            .iter_mut()
            .find(|d| d.ip == ip && d.id == key)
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
}

async fn guard(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    {
        let matches = |name: header::HeaderName, expected: &str| {
            let mut values = req.headers().get_all(name).iter();
            values.next().is_some_and(|v| v == expected) && values.next().is_none()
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
        "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"));
    Ok(r)
}

async fn connect(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<String, StatusCode> {
    let id = s.access.lock().unwrap().connect(addr.ip())?;
    s.ctx.request_repaint();
    Ok(id.to_string())
}

async fn disconnect(
    State(s): State<WebState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    let mut access = s.access.lock().unwrap();
    let id = access.authorize(addr.ip(), &headers)?.id;
    access.disconnect(id);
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
    let slot = {
        let mut access = s.access.lock().unwrap();
        let device = access.authorize(addr.ip(), &parts.headers)?;
        if !device.rate.allow(Instant::now()) {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        device.slot.clone()
    };
    let _permit = slot
        .try_acquire_owned()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let limit = if parts.headers.contains_key("x-lan-import") {
        11 * 1024 * 1024
    } else {
        64 * 1024
    };
    let bytes = tokio::time::timeout(Duration::from_secs(20), to_bytes(body, limit))
        .await
        .map_err(|_| StatusCode::REQUEST_TIMEOUT)?
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let input = frame::Input::parse(&bytes)?;
    let (reply, rx) = oneshot::channel();
    {
        let mut access = s.access.lock().unwrap();
        access.frames.retain(|f| !f.reply.is_closed());
        if access.frames.len() >= MAX_CLIENTS {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let device = access.authorize(addr.ip(), &parts.headers)?;
        if device.seq.checked_add(1) != Some(input.seq) {
            return Err(StatusCode::CONFLICT);
        }
        device.seq = input.seq;
        device.updated = Instant::now();
        let id = device.id;
        access.frames.push_back(RequestFrame { id, input, reply });
    }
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
    s.access
        .lock()
        .unwrap()
        .authorize(addr.ip(), &parts.headers)?;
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
    browsers: HashMap<Uuid, frame::Browser>,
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
        if !local(addr.ip()) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let host = if addr.port() == 80 {
            addr.ip().to_string()
        } else {
            addr.to_string()
        };
        let url = format!("http://{host}");
        listener.set_nonblocking(true)?;
        let _guard = runtime.enter();
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let access = Arc::new(Mutex::new(Access::default()));
        let state = WebState {
            host,
            origin: url.clone(),
            ctx,
            access: access.clone(),
        };
        let app: Router = Router::new()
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
            .route(
                "/thai.ttf",
                get(|| async { ([("content-type", "font/ttf")], crate::NOTO_THAI) }),
            )
            .route("/OFL.txt", get(|| async { crate::NOTO_OFL }))
            .route("/connect", post(connect))
            .route("/disconnect", post(disconnect))
            .route("/frame", post(render))
            .layer(middleware::from_fn_with_state(state.clone(), guard))
            .with_state(state);
        let task = runtime.spawn(async move {
            // Own the connections as well as the listener. Aborting the parent drops
            // this JoinSet, including idle keep-alive sockets and unfinished uploads.
            let mut connections = tokio::task::JoinSet::new();
            loop {
                tokio::select! {
                    _ = connections.join_next(), if !connections.is_empty() => {}
                    accepted = listener.accept(), if connections.len() < 64 => {
                        let Ok((socket, addr)) = accepted else {
                            tokio::time::sleep(Duration::from_millis(50)).await;
                            continue;
                        };
                        if !local(addr.ip()) { continue; }
                        let service = app.clone().layer(axum::Extension(ConnectInfo(addr)));
                        connections.spawn(async move {
                            let io = hyper_util::rt::TokioIo::new(socket);
                            let service = hyper_util::service::TowerToHyperService::new(service);
                            let _ = hyper::server::conn::http1::Builder::new()
                                .timer(hyper_util::rt::TokioTimer::new())
                                .header_read_timeout(Duration::from_secs(10))
                                .max_buf_size(32 * 1024)
                                .serve_connection(io, service).await;
                        });
                    }
                }
            }
        });
        Ok(Self {
            url,
            access,
            browsers: HashMap::new(),
            task,
        })
    }
    fn clients(&self) -> Vec<(Uuid, u64, IpAddr)> {
        let mut access = self.access.lock().unwrap();
        access.expire();
        access
            .devices
            .iter()
            .map(|d| (d.id, d.number, d.ip))
            .collect()
    }
    fn disconnect(&self, id: Uuid) {
        self.access.lock().unwrap().disconnect(id);
    }
}
impl Drop for Mobile {
    fn drop(&mut self) {
        let mut access = self.access.lock().unwrap();
        access.closed = true;
        access.retain(|_| false);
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
    pub(super) fn pump_browser(&mut self, ctx: &egui::Context, counts: [usize; 4]) {
        let Some(web) = self.mobile.as_mut() else {
            return;
        };
        {
            let mut access = web.access.lock().unwrap();
            access.expire();
            web.browsers
                .retain(|id, _| access.devices.iter().any(|d| d.id == *id));
        }
        // A burst of clients must not monopolize the desktop's event loop.
        // Take work in arrival order and never hold the access lock while painting.
        let start = Instant::now();
        for _ in 0..MAX_CLIENTS {
            let Some(web) = self.mobile.as_mut() else {
                return;
            };
            let req = {
                let mut access = web.access.lock().unwrap();
                access.expire();
                access.frames.pop_front()
            };
            let Some(req) = req else { return };
            if req.reply.is_closed() {
                continue;
            }
            let mut browser = web
                .browsers
                .remove(&req.id)
                .unwrap_or_else(|| frame::Browser::new(ctx, req.id));
            let bytes = browser.render(self, counts, req.input);
            if let Some(web) = self.mobile.as_mut() {
                web.browsers.insert(req.id, browser);
                let _ = req.reply.send(bytes);
            }
            if start.elapsed() >= Duration::from_millis(8) {
                break;
            }
        }
        if self
            .mobile
            .as_ref()
            .is_some_and(|web| !web.access.lock().unwrap().frames.is_empty())
        {
            ctx.request_repaint();
        }
    }
}
