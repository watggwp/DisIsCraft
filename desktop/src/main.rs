#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod control;
mod diagnostics;
mod fleet;
mod inventory;
mod inventory_ui;
mod item_icons;
mod landscape;
mod legacy;
mod mobile;
mod operations;
mod pacing;
mod pages;
mod profiles;
mod resources;
mod selection_ui;
mod server_menu;
mod session;
mod shell;
mod theme;
mod updater;
use eframe::egui::{self, RichText};
use std::sync::mpsc::{self, Receiver};
use theme::NavIcon;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Fleet,
    Connect,
    Log,
    Manual,
    Inventory,
    Automation,
    Schedule,
    Mobile,
    Maintenance,
    Appearance,
    Version,
}

const SIDEBAR_SECTIONS: &[(&str, &[(Page, NavIcon, &str)])] = &[
    (
        "ภาพรวม",
        &[
            (Page::Fleet, NavIcon::Dashboard, "แดชบอร์ด"),
            (Page::Connect, NavIcon::Plus, "เพิ่มบอท"),
            (Page::Log, NavIcon::Log, "บันทึกระบบ"),
        ],
    ),
    (
        "บอท",
        &[
            (Page::Manual, NavIcon::Manual, "ควบคุมบอท"),
            (Page::Inventory, NavIcon::Bag, "กระเป๋า"),
            (Page::Automation, NavIcon::Auto, "คำสั่งอัตโนมัติ"),
        ],
    ),
    (
        "โปรแกรม",
        &[
            (Page::Schedule, NavIcon::Schedule, "ตารางเวลา"),
            (Page::Mobile, NavIcon::Mobile, "ควบคุมผ่านเว็บ"),
            (Page::Maintenance, NavIcon::Clean, "สำรองและดูแลระบบ"),
            (Page::Appearance, NavIcon::Palette, "ตกแต่งธีม"),
            (Page::Version, NavIcon::Info, "รุ่นและอัปเดต"),
        ],
    ),
];

// Each display owns its navigation, open forms and file dialogs.
struct View {
    backup: profiles::BackupUi,
    version: u16,
    filter: fleet::Filter,
    log_search: String,
    sidebar_collapsed: bool,
    collapsed_servers: std::collections::BTreeSet<String>,
    toast: Option<(String, std::time::Instant)>,
    page: Page,
    player: String,
    login_cmd: String,
    broadcast_chat: String,
    selected_bot: Option<(String, String)>,
    control_server: Option<String>,
    host: String,
    port: String,
    result: String,
    login_error: String,
    pending: Option<Receiver<String>>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            backup: Default::default(),
            version: 0,
            filter: Default::default(),
            log_search: String::new(),
            sidebar_collapsed: false,
            collapsed_servers: Default::default(),
            toast: None,
            page: Page::Fleet,
            player: String::new(),
            login_cmd: String::new(),
            broadcast_chat: String::new(),
            selected_bot: None,
            control_server: None,
            host: String::new(),
            port: "25565".into(),
            result: String::new(),
            login_error: String::new(),
            pending: None,
        }
    }
}

struct Dashboard {
    view: View,
    updater: updater::Updater,
    resources: resources::Resources,
    lan_port: String,
    lan_ip: String,
    started_at: std::time::Instant,
    motion: bool,

    changes: std::sync::Arc<tokio::sync::Notify>,
    wake: session::Wake,
    mobile: Option<mobile::Mobile>,
    mobile_error: String,
    background: [u8; 3],
    accent: [u8; 3],
    scene: usize,
    weather: usize,
    auto: bool,
    engine: session::SessionManager,
    runtime: tokio::runtime::Runtime,
}

impl Dashboard {
    fn new(runtime: tokio::runtime::Runtime) -> Self {
        let changes = std::sync::Arc::new(tokio::sync::Notify::new());
        let signal = changes.clone();
        let wake: session::Wake = std::sync::Arc::new(move || signal.notify_one());
        Self {
            view: View::default(),
            updater: Default::default(),
            resources: Default::default(),
            lan_port: "8765".into(),
            lan_ip: String::new(),
            started_at: std::time::Instant::now(),
            motion: true,

            changes,
            wake,
            mobile: None,
            mobile_error: String::new(),
            runtime,
            background: theme::DEFAULT_BG,
            accent: theme::DEFAULT_ACCENT,
            scene: 5,
            weather: 0,
            auto: false,
            engine: Default::default(),
        }
    }

    fn poll_status(&mut self) {
        if let Some(rx) = &self.view.pending {
            match rx.try_recv() {
                Ok(message) => {
                    self.view.result = message;
                    self.view.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.view.result = "การตรวจสถานะหยุดลง ลองตรวจอีกครั้ง".into();
                    self.view.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.view.toast = Some((msg.into(), std::time::Instant::now()));
    }

    fn connect_form(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &theme::Palette) {
        let existing_servers: Vec<String> = self
            .engine
            .sessions
            .iter()
            .map(|s| s.address.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();

        let wide = ui.available_width() >= 650.0;

        let server_card = |this: &mut Self, ui: &mut egui::Ui| {
            theme::card(pal).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::pill(ui, "01", pal.gold, pal.surface_alt, Some(pal.border));
                    ui.label(RichText::new("เซิร์ฟเวอร์").strong().size(16.0));
                });
                ui.add_space(6.0);

                ui.label(RichText::new("รุ่น Minecraft").size(13.5).color(pal.muted));
                egui::ComboBox::from_id_salt("version-select")
                    .selected_text(legacy::label(this.view.version))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for id in [0, 774, 776, 778, 779] {
                            ui.selectable_value(&mut this.view.version, id, legacy::label(id));
                        }
                    });

                if !existing_servers.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new("เซิร์ฟเวอร์ที่เคยใช้").size(12.0).color(pal.muted));
                    ui.horizontal_wrapped(|ui| {
                        for addr in &existing_servers {
                            if ui.add(egui::Button::new(addr).wrap()).clicked() {
                                if let Some((h, p)) = addr.rsplit_once(':') {
                                    this.view.host =
                                        h.trim_matches(|c| c == '[' || c == ']').into();
                                    this.view.port = p.into();
                                }
                            }
                        }
                    });
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("ที่อยู่เซิร์ฟเวอร์").size(13.5).color(pal.muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut this.view.host)
                                .margin(egui::Margin::symmetric(10, 8))
                                .hint_text(RichText::new("เช่น play.example.org").color(pal.muted))
                                .desired_width((ui.available_width() - 129.).max(112.)),
                        );
                    });
                    if ui.max_rect().width() < 340. {
                        ui.end_row();
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new("พอร์ต").size(13.5).color(pal.muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut this.view.port)
                                .margin(egui::Margin::symmetric(10, 8))
                                .desired_width(72.0),
                        );
                    });
                });

                ui.add_space(6.0);
                if ui
                    .add_enabled(
                        this.view.pending.is_none() && !this.view.host.trim().is_empty(),
                        egui::Button::new("ตรวจสถานะเซิร์ฟเวอร์"),
                    )
                    .clicked()
                {
                    let Ok(port) = this.view.port.trim().parse::<u16>() else {
                        this.view.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                        return;
                    };
                    if port == 0 {
                        this.view.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                        return;
                    }
                    let host = this.view.host.trim().to_owned();
                    let ctx = ctx.clone();
                    let (tx, rx) = mpsc::channel();
                    this.view.pending = Some(rx);
                    this.view.result = "กำลังเชื่อมต่อเพื่ออ่านสถานะ...".into();
                    std::thread::spawn(move || {
                        let message = match disiscraft::status(&host, port) {
                            Ok(raw) => match serde_json::from_str::<serde_json::Value>(&raw) {
                                Ok(s) => format!(
                                    "{}  |  Protocol {}  |  ผู้เล่น {} / {}",
                                    s["version"]["name"].as_str().unwrap_or("Unknown"),
                                    s["version"]["protocol"],
                                    s["players"]["online"],
                                    s["players"]["max"]
                                ),
                                Err(_) => "อ่านสถานะจากเซิร์ฟเวอร์ไม่ได้".into(),
                            },
                            Err(e) => e.to_string(),
                        };
                        let _ = tx.send(message);
                        ctx.request_repaint();
                    });
                }

                if !this.view.result.is_empty() {
                    ui.add_space(6.0);
                    let status_color = if this.view.pending.is_some() {
                        pal.gold
                    } else if this.view.result.contains("Protocol") {
                        pal.mint
                    } else {
                        pal.coral
                    };
                    egui::Frame::new()
                        .fill(pal.surface_alt)
                        .stroke(egui::Stroke::new(1.0_f32, status_color))
                        .corner_radius(10)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                theme::status_dot(ui, status_color, this.view.pending.is_some());
                                ui.colored_label(status_color, &this.view.result);
                            });
                        });
                }
            });
        };

        let profile_card = |this: &mut Self, ui: &mut egui::Ui| {
            theme::card(pal).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::pill(ui, "02", pal.accent, pal.surface_alt, Some(pal.border));
                    ui.label(RichText::new("โปรไฟล์บอท").strong().size(16.0));
                });
                ui.add_space(6.0);

                ui.label(RichText::new("ชื่อผู้เล่นในเกม").size(13.5).color(pal.muted));
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut this.view.player)
                            .margin(egui::Margin::symmetric(10, 8))
                            .hint_text(RichText::new("เช่น CraftBot_01").color(pal.muted))
                            .desired_width((ui.available_width() - 90.).max(130.)),
                    );
                    if ui.button("สุ่มชื่อ").clicked() {
                        this.view.player =
                            format!("Craft_{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
                    }
                });
                ui.label(
                    RichText::new("ใช้ A–Z, a–z, 0–9 หรือ _ ได้ 1–16 ตัว")
                        .size(12.0)
                        .color(pal.muted),
                );

                ui.add_space(8.0);
                if !mobile::remote(ctx) {
                    ui.label(
                        RichText::new("รหัส /login อัตโนมัติหลังเข้าเกม (ไม่บังคับ)")
                            .size(13.5)
                            .color(pal.muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut this.view.login_cmd)
                            .char_limit(256)
                            .password(true)
                            .margin(egui::Margin::symmetric(10, 8))
                            .hint_text(RichText::new("รหัสผ่านหรือ /login …").color(pal.muted))
                            .desired_width(ui.available_width()),
                    );
                } else {
                    theme::hint(ui, "ตั้งรหัสล็อกอินได้เฉพาะที่เครื่องหลัก", pal);
                }
                ui.add_space(12.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("เริ่มเชื่อมต่อบอท")
                                .color(pal.accent_ink)
                                .size(14.5)
                                .strong(),
                        )
                        .fill(pal.accent)
                        .corner_radius(10)
                        .min_size(egui::vec2(ui.available_width(), 42.0)),
                    )
                    .clicked()
                {
                    let host = this.view.host.trim();
                    let player = this.view.player.trim();
                    let port = this.view.port.trim().parse::<u16>().unwrap_or(0);
                    if host.is_empty() || port == 0 {
                        this.view.login_error = "กรอกที่อยู่และพอร์ต 1–65535".into();
                    } else {
                        let address = if host.parse::<std::net::Ipv6Addr>().is_ok() {
                            format!("[{host}]:{port}")
                        } else {
                            format!("{host}:{port}")
                        };
                        if this
                            .engine
                            .sessions
                            .iter()
                            .any(|s| s.active(player, &address))
                        {
                            this.view.login_error = "ชื่อนี้กำลังเชื่อมต่ออยู่".into();
                        } else {
                            match session::Session::connect(
                                this.runtime.handle(),
                                this.wake.clone(),
                                address,
                                player.into(),
                                this.view.version,
                            ) {
                                Ok(mut session) => {
                                    this.view.login_error.clear();
                                    let added_name = session.player.clone();
                                    if !mobile::remote(ctx)
                                        && !this.view.login_cmd.trim().is_empty()
                                    {
                                        session.set_auto_login(std::mem::take(
                                            &mut this.view.login_cmd,
                                        ));
                                    }
                                    this.engine.sessions.retain(|s| {
                                        !(s.address.eq_ignore_ascii_case(&session.address)
                                            && s.player.eq_ignore_ascii_case(&session.player))
                                    });
                                    this.view.filter = Default::default();
                                    this.view.collapsed_servers.remove(&session.address);
                                    this.engine.sessions.push(session);
                                    this.view.page = Page::Fleet;
                                    this.notify(format!("เริ่มเชื่อมต่อบอท {added_name} แล้ว"));
                                }
                                Err(error) => this.view.login_error = error,
                            }
                            ctx.request_repaint();
                        }
                    }
                }

                if !this.view.login_error.is_empty() {
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(pal.surface_alt)
                        .stroke(egui::Stroke::new(1.0_f32, pal.coral))
                        .corner_radius(10)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.colored_label(pal.coral, &this.view.login_error);
                        });
                }
            });
        };

        if wide {
            ui.columns(2, |cols| {
                server_card(self, &mut cols[0]);
                profile_card(self, &mut cols[1]);
            });
        } else {
            server_card(self, ui);
            ui.add_space(10.0);
            profile_card(self, ui);
        }
    }
}

impl Dashboard {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(port) = mobile::port(&self.lan_port) {
            storage.set_string("lan_port", port.to_string());
        }
        storage.set_string("sidebar_collapsed", self.view.sidebar_collapsed.to_string());
        storage.set_string("festive_design_v3", "1".into());
        storage.set_string(
            "collapsed_servers",
            serde_json::json!(self.view.collapsed_servers).to_string(),
        );
        let chat: Vec<_> = self
            .engine
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player, s.keep_chat, s.chat_limit))
            .collect();
        storage.set_string("chat_retention", serde_json::json!(chat).to_string());
        storage.set_string("motion", self.motion.to_string());
        let reconnect: Vec<_> = self
            .engine
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player, s.reconnect))
            .collect();
        storage.set_string(
            "reconnect_settings",
            serde_json::json!(reconnect).to_string(),
        );
        storage.set_string(
            "colors",
            serde_json::json!([self.background, self.accent]).to_string(),
        );
        storage.set_string(
            "operations",
            serde_json::json!([self.engine.scheduler.jobs, self.engine.scheduler.entries])
                .to_string(),
        );
        let versions: Vec<_> = self
            .engine
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player, s.version))
            .collect();
        storage.set_string("profile_versions", serde_json::json!(versions).to_string());
        let profiles: Vec<_> = self
            .engine
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player))
            .collect();
        storage.set_string(
            "fleet_settings".into(),
            serde_json::json!([self.scene, self.weather, self.auto, profiles]).to_string(),
        );
    }

    fn draw(&mut self, ctx: &egui::Context) {
        self.resources.tick(ctx);
        self.updater.tick(ctx);
        if self.view.page != Page::Version && self.updater.notification(ctx) {
            self.view.page = Page::Version;
        }
        let counts = self.engine.counts();
        self.poll_status();
        self.browser_access(ctx);
        self.render(ctx, counts);
        self.pump_browser(ctx, counts);
    }
}

// The window borrows the manager only while rendering or saving. Socket tasks
// never acquire this lock. Tokio also drives the engine when the window is idle.
struct Desktop {
    dashboard: Dashboard,
    engine: Option<session::Engine>,
}
impl Desktop {
    fn new(mut dashboard: Dashboard, ctx: egui::Context) -> Self {
        let engine = session::Engine::spawn(
            dashboard.runtime.handle(),
            std::mem::take(&mut dashboard.engine),
            dashboard.changes.clone(),
            std::sync::Arc::new(move || ctx.request_repaint()),
        );
        Self {
            dashboard,
            engine: Some(engine),
        }
    }
    fn with_manager(&mut self, render: impl FnOnce(&mut Dashboard)) {
        let Some(engine) = &self.engine else { return };
        let mut manager = engine.state.blocking_lock();
        // Keep the transition local to this call so no observer ever sees the
        // temporary empty manager. This also covers LAN and persistence frames.
        std::mem::swap(&mut self.dashboard.engine, &mut manager);
        render(&mut self.dashboard);
        std::mem::swap(&mut self.dashboard.engine, &mut manager);
    }
}
impl eframe::App for Desktop {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.with_manager(|app| app.save(storage));
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.with_manager(|app| app.draw(ctx));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.dashboard.mobile.take();
        if let Some(engine) = self.engine.take() {
            self.dashboard.runtime.block_on(engine.shutdown());
        }
    }
}

#[cfg(test)]
mod layout_tests;
fn app_logo(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("app-icon");
    if let Some(logo) = ctx.data(|data| data.get_temp(id)) {
        return logo;
    }
    let logo = ctx.load_texture(
        "app-icon",
        egui::ColorImage::from_rgba_unmultiplied(
            [256, 256],
            include_bytes!("../../assets/icon-256.rgba"),
        ),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, logo.clone()));
    logo
}

fn configure_fonts(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    #[cfg(windows)]
    if let Some(bytes) = std::env::var_os("WINDIR")
        .and_then(|dir| std::fs::read(std::path::PathBuf::from(dir).join("Fonts/tahoma.ttf")).ok())
    {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("tahoma".into(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "tahoma".into());
        ctx.set_fonts(fonts);
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "DisIsCraft",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(egui::IconData {
                    rgba: include_bytes!("../../assets/icon-256.rgba").to_vec(),
                    width: 256,
                    height: 256,
                })
                .with_inner_size([1440.0, 900.0])
                .with_min_inner_size([360.0, 440.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?;
            let mut app = Dashboard::new(runtime);
            if let Some(port) = cc
                .storage
                .and_then(|s| s.get_string("lan_port"))
                .and_then(|v| mobile::port(&v))
            {
                app.lan_port = port.to_string();
            }
            app.view.sidebar_collapsed = cc
                .storage
                .and_then(|s| s.get_string("sidebar_collapsed"))
                .is_some_and(|v| v == "true");
            app.view.collapsed_servers = cc
                .storage
                .and_then(|s| s.get_string("collapsed_servers"))
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            if let Some((scene, weather, auto, profiles)) = cc
                .storage
                .and_then(|s| s.get_string("fleet_settings"))
                .and_then(|s| {
                    serde_json::from_str::<(usize, usize, bool, Vec<(String, String)>)>(&s).ok()
                })
            {
                app.scene = scene.min(theme::SCENES.len() - 1);
                app.weather = weather.min(theme::WEATHER.len() - 1);
                app.auto = auto;
                let versions = cc
                    .storage
                    .and_then(|s| s.get_string("profile_versions"))
                    .and_then(|v| serde_json::from_str::<Vec<(String, String, u16)>>(&v).ok())
                    .unwrap_or_default();
                for (address, player) in profiles {
                    let mode = versions
                        .iter()
                        .find(|(a, p, _)| a == &address && p == &player)
                        .map(|v| v.2)
                        .filter(|v| matches!(v, 0 | 774 | 776 | 778 | 779))
                        .unwrap_or(0);
                    let s = session::Session::saved(address, player, mode);
                    app.engine.sessions.push(s);
                }
            }
            if let Some(settings) = cc
                .storage
                .and_then(|s| s.get_string("chat_retention"))
                .and_then(|s| serde_json::from_str::<Vec<(String, String, bool, usize)>>(&s).ok())
            {
                for (a, p, keep, limit) in settings {
                    if let Some(s) = app
                        .engine
                        .sessions
                        .iter_mut()
                        .find(|s| s.address == a && s.player == p)
                    {
                        s.keep_chat = keep;
                        s.chat_limit = limit.clamp(1, 500);
                    }
                }
            }
            if let Some(settings) = cc
                .storage
                .and_then(|s| s.get_string("reconnect_settings"))
                .and_then(|s| serde_json::from_str::<Vec<(String, String, bool)>>(&s).ok())
            {
                for (address, player, enabled) in settings {
                    if let Some(s) = app
                        .engine
                        .sessions
                        .iter_mut()
                        .find(|s| s.address == address && s.player == player)
                    {
                        s.reconnect = enabled;
                    }
                }
            }
            if let Some(colors) = cc
                .storage
                .and_then(|s| s.get_string("colors"))
                .and_then(|s| serde_json::from_str::<[[u8; 3]; 2]>(&s).ok())
            {
                if colors != [theme::LEGACY_BG, theme::LEGACY_ACCENT] {
                    [app.background, app.accent] = colors;
                }
            }
            if cc
                .storage
                .and_then(|s| s.get_string("festive_design_v3"))
                .is_none()
            {
                app.scene = 5;
                app.weather = 0;
                app.background = theme::DEFAULT_BG;
                app.accent = theme::DEFAULT_ACCENT;
            }
            if let Some((jobs, entries)) = cc
                .storage
                .and_then(|s| s.get_string("operations"))
                .and_then(|s| {
                    serde_json::from_str::<(Vec<(u64, bool)>, Vec<(String, i64)>)>(&s).ok()
                })
            {
                app.engine.scheduler.jobs = jobs
                    .into_iter()
                    .filter(|(t, _)| *t > session::now())
                    .collect();
                app.engine.scheduler.entries = entries;
            }
            app.motion = cc
                .storage
                .and_then(|s| s.get_string("motion"))
                .and_then(|s| s.parse().ok())
                .unwrap_or(true);
            if app.auto {
                for bot in &mut app.engine.sessions {
                    bot.start(app.runtime.handle(), &app.wake);
                }
            }
            Ok(Box::new(Desktop::new(app, cc.egui_ctx.clone())))
        }),
    )
}
