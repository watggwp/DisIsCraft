#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod control;
mod legacy;
mod mobile;
mod operations;
mod pacing;
mod session;
mod theme;
use eframe::egui;
use std::sync::mpsc::{self, Receiver};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Manual,
    Income,
    Schedule,
    Maintenance,
    Version,
    Inventory,
    Automation,
    Mobile,
    Fleet,
    Connect,
    Appearance,
    Log,
}
const NAV: &[(&str, &[(Page, &str)])] = &[
    (
        "บอท",
        &[
            (Page::Fleet, "ภาพรวม"),
            (Page::Connect, "เพิ่มบอท"),
            (Page::Manual, "ควบคุมบอท"),
            (Page::Inventory, "กระเป๋า"),
        ],
    ),
    (
        "การทำงาน",
        &[
            (Page::Automation, "คำสั่งอัตโนมัติ"),
            (Page::Schedule, "ตารางเวลา"),
            (Page::Income, "รายได้"),
            (Page::Log, "บันทึกระบบ"),
        ],
    ),
    (
        "โปรแกรม",
        &[
            (Page::Mobile, "ควบคุมผ่านเว็บ"),
            (Page::Appearance, "ตกแต่งธีม"),
            (Page::Maintenance, "ล้างบันทึก / รีสตาร์ท"),
            (Page::Version, "รุ่นและอัปเดต"),
        ],
    ),
];
fn navigation(ui: &mut egui::Ui, page: &mut Page) {
    for (section, items) in NAV {
        ui.add_space(6.0);
        ui.small(*section);
        for (id, name) in *items {
            ui.selectable_value(page, *id, *name);
        }
    }
}
struct Dashboard {
    version: u16,
    last_page: Page,
    motion: bool,
    transition: std::time::Instant,
    ops: operations::Operations,
    mobile: Option<mobile::Mobile>,
    mobile_error: String,
    background: [u8; 3],
    accent: [u8; 3],
    scene: usize,
    weather: usize,
    auto: bool,
    history: std::collections::VecDeque<String>,
    runtime: tokio::runtime::Runtime,
    page: Page,
    player: String,
    sessions: Vec<session::Session>,
    host: String,
    port: String,
    result: String,
    login_error: String,
    pending: Option<Receiver<String>>,
}

impl Dashboard {
    fn new(runtime: tokio::runtime::Runtime) -> Self {
        Self {
            version: 0,
            last_page: Page::Fleet,
            motion: true,
            transition: std::time::Instant::now(),
            ops: Default::default(),
            mobile: None,
            mobile_error: String::new(),
            runtime,
            page: Page::Fleet,
            background: [15, 22, 32],
            accent: [135, 234, 186],
            scene: 1,
            weather: 0,
            auto: false,
            history: Default::default(),
            player: String::new(),
            sessions: Vec::new(),
            host: String::new(),
            port: "25565".into(),
            result: String::new(),
            login_error: String::new(),
            pending: None,
        }
    }
}

impl eframe::App for Dashboard {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("motion", self.motion.to_string());
        storage.set_string(
            "colors",
            serde_json::json!([self.background, self.accent]).to_string(),
        );
        storage.set_string(
            "operations",
            serde_json::json!([self.ops.jobs, self.ops.entries]).to_string(),
        );
        let versions: Vec<_> = self
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player, s.version))
            .collect();
        storage.set_string("profile_versions", serde_json::json!(versions).to_string());
        let profiles: Vec<_> = self
            .sessions
            .iter()
            .map(|s| (&s.address, &s.player))
            .collect();
        storage.set_string(
            "fleet_settings".into(),
            serde_json::json!([self.scene, self.weather, self.auto, profiles]).to_string(),
        );
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(message) => {
                    self.result = message;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = "การตรวจสถานะหยุดลง ลองตรวจอีกครั้ง".into();
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let mut counts = [self.sessions.len(), 0, 0, 0];
        for session in &mut self.sessions {
            let before = session.metric();
            session.refresh(&self.runtime, ctx);
            if before != session.metric() {
                self.history.push_back(format!(
                    "{}  ·  {}  ·  {}",
                    session.address,
                    session.player,
                    session.status()
                ));
                if self.history.len() > 300 {
                    self.history.pop_front();
                }
            }
            counts[session.metric()] += 1;
        }
        if let Some(web) = &self.mobile {
            for (host, name, start) in web.commands.try_iter() {
                if let Some(s) = self
                    .sessions
                    .iter_mut()
                    .find(|s| s.address == host && s.player == name)
                {
                    if start {
                        s.start(&self.runtime, ctx)
                    } else {
                        s.stop()
                    }
                }
            }
            web.update(
                self.sessions
                    .iter()
                    .map(|s| (s.address.clone(), s.player.clone(), s.status().into()))
                    .collect(),
            );
        }
        let [r, g, b] = self.accent;
        let accent = egui::Color32::from_rgb(r, g, b);
        let [r, g, b] = self.background;
        let background = egui::Color32::from_rgb(r, g, b);
        let now = operations::now();
        self.ops.jobs.sort_by_key(|(time, _)| *time);
        self.ops.jobs.retain(|(time, start)| {
            if *time > now {
                ctx.request_repaint_after(std::time::Duration::from_secs(time - now));
                return true;
            }
            for s in &mut self.sessions {
                if *start {
                    s.start(&self.runtime, ctx);
                } else {
                    s.stop();
                }
            }
            false
        });
        let compact = ctx.screen_rect().width() < 760.0;
        if !compact {
            egui::SidePanel::left("navigation")
                .resizable(false)
                .exact_width(198.0)
                .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(18))
                .show(ctx, |ui| {
                    ui.colored_label(
                        theme::MINT,
                        egui::RichText::new("DisIsCraft").size(26.0).strong(),
                    );
                    ui.small("Minecraft Java · หลายรุ่น");
                    egui::ScrollArea::vertical()
                        .id_salt("side-menu")
                        .max_height((ui.available_height() - 46.0).max(80.0))
                        .show(ui, |ui| {
                            navigation(ui, &mut self.page);
                        });
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        ui.small(format!("DisIsCraft {}", env!("CARGO_PKG_VERSION")));
                    });
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(background).inner_margin(18))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if compact {
                        ui.menu_button("เมนู DisIsCraft", |ui| {
                            navigation(ui, &mut self.page)
                        });
                    }
                    if self.page != self.last_page {
                        self.last_page = self.page;
                        self.transition = std::time::Instant::now();
                    }
                    if self.motion {
                        let progress = (self.transition.elapsed().as_secs_f32() / 0.28).min(1.0);
                        if progress < 1.0 {
                            let rect = ui.available_rect_before_wrap();
                            let width = rect.width() * (1.0 - (1.0 - progress).powi(3));
                            ui.painter().line_segment(
                                [rect.left_top(), rect.left_top() + egui::vec2(width, 0.)],
                                egui::Stroke::new(2.0_f32, accent),
                            );
                            ctx.request_repaint_after(std::time::Duration::from_millis(33));
                        }
                    }
                    if self.page == Page::Manual {
                        ui.heading("ควบคุมบอท");
                        if self.sessions.is_empty() {
                            ui.label("เพิ่มบอทจากหน้าภาพรวม แล้วเลือกการเคลื่อนไหวหรือของในมือที่นี่");
                        }
                        for s in &mut self.sessions {
                            ui.push_id((s.address.clone(), s.player.clone()), |ui| {
                                theme::card().show(ui, |ui| s.manual(ui))
                            });
                        }
                        return;
                    }
                    if self.page == Page::Schedule {
                        self.ops.schedule(ui);
                        return;
                    }
                    if self.page == Page::Income {
                        self.ops.income(ui);
                        return;
                    }
                    if self.page == Page::Maintenance {
                        ui.heading("จัดการเซสชัน");
                        if ui.button("ล้างบันทึกระบบ").clicked() {
                            self.history.clear();
                        }
                        if ui.button("เริ่มบอทที่ออนไลน์ใหม่").clicked()
                        {
                            for s in &mut self.sessions {
                                if s.metric() == 1 {
                                    s.restart();
                                }
                            }
                        }
                        return;
                    }
                    if self.page == Page::Version {
                        ui.heading("รุ่นและอัปเดต");
                        ui.label(format!(
                            "DisIsCraft {} · Minecraft Java 1.21.11 / 26.4 / 26.4.1",
                            env!("CARGO_PKG_VERSION")
                        ));
                        ui.hyperlink_to(
                            "เปิดหน้า Releases บน GitHub",
                            "https://github.com/watggwp/DisIsCraft/releases",
                        );
                        return;
                    }
                    if matches!(self.page, Page::Inventory | Page::Automation) {
                        let bag = self.page == Page::Inventory;
                        ui.heading(if bag {
                            "กระเป๋า"
                        } else {
                            "คำสั่งอัตโนมัติ"
                        });
                        if self.sessions.is_empty() {
                            ui.label("เพิ่มบอทจากหน้าภาพรวมก่อน");
                        }
                        for s in &mut self.sessions {
                            ui.push_id((&s.player.clone(), &s.address.clone()), |ui| {
                                theme::card().show(ui, |ui| s.tools(ui, bag))
                            });
                        }
                        return;
                    }
                    if self.page == Page::Mobile {
                        ui.heading("ควบคุมผ่านเว็บ");
                        ui.label("เปิดบนเครือข่าย Wi-Fi ที่เชื่อถือได้ แล้วกรอกที่อยู่และรหัสนี้ในเบราว์เซอร์มือถือ");
                        let mut enabled = self.mobile.is_some();
                        if ui.checkbox(&mut enabled, "เปิดรับคำสั่งจากเบราว์เซอร์").changed()
                        {
                            self.mobile_error.clear();
                            if enabled {
                                match mobile::Mobile::open(&self.runtime, ctx.clone()) {
                                    Ok(web) => self.mobile = Some(web),
                                    Err(e) => self.mobile_error = e.to_string(),
                                }
                            } else {
                                self.mobile = None;
                            }
                        }
                        if let Some(web) = &self.mobile {
                            ui.label(&web.url);
                            if ui.button("คัดลอกที่อยู่").clicked() {
                                ctx.copy_text(web.url.clone());
                            }
                            ui.label(format!("รหัสเชื่อมต่อ  {}", web.code));
                            if ui.button("คัดลอกรหัส").clicked() {
                                ctx.copy_text(web.code.clone());
                            }
                        }
                        ui.label(&self.mobile_error);
                        return;
                    }
                    if self.page == Page::Log {
                        ui.heading("บันทึกระบบ");
                        if self.history.is_empty() {
                            ui.label("ยังไม่มีเหตุการณ์ในรอบนี้");
                        }
                        for line in self.history.iter().rev() {
                            ui.label(line);
                        }
                        return;
                    }
                    if self.page == Page::Appearance {
                        ui.heading("ตกแต่งธีม");
                        ui.checkbox(&mut self.motion, "แสดงแอนิเมชันเมื่อเปลี่ยนหน้า");
                        theme::card().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("สีพื้นหลัง");
                                ui.color_edit_button_srgb(&mut self.background);
                                ui.label("สีเน้น");
                                ui.color_edit_button_srgb(&mut self.accent);
                            });
                            ui.heading("ฉาก");
                            ui.horizontal_wrapped(|ui| {
                                for (id, name) in theme::SCENES.iter().enumerate() {
                                    ui.selectable_value(&mut self.scene, id, *name);
                                }
                            });
                            ui.heading("สภาพอากาศ");
                            ui.horizontal_wrapped(|ui| {
                                for (id, name) in theme::WEATHER.iter().enumerate() {
                                    ui.selectable_value(&mut self.weather, id, *name);
                                }
                            });
                        });
                        if self.scene != 0 || self.weather != 0 {
                            theme::skyline(ui, self.scene, self.weather);
                        }
                        return;
                    }
                    if self.page == Page::Fleet {
                        if self.scene != 0 || self.weather != 0 {
                            theme::skyline(ui, self.scene, self.weather);
                        }
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new("ภาพรวมบอท").strong().size(27.0));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("+ เพิ่มบอท")
                                                    .color(theme::CANVAS)
                                                    .strong(),
                                            )
                                            .fill(accent),
                                        )
                                        .clicked()
                                    {
                                        self.page = Page::Connect;
                                    }
                                },
                            );
                        });
                        theme::metrics(ui, counts);
                        ui.checkbox(&mut self.auto, "เปิดครั้งหน้า ให้เริ่มบอทในรายการอัตโนมัติ");
                        ui.add_space(8.0);
                        theme::card().show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.heading("เซสชันบอท");
                            if self.sessions.is_empty() {
                                ui.label("ยังไม่มีบอท กด “เพิ่มบอท” เพื่อเชื่อมต่อเซิร์ฟเวอร์แรก");
                            }
                            let addresses: std::collections::BTreeSet<_> =
                                self.sessions.iter().map(|s| s.address.clone()).collect();
                            for address in addresses {
                                let online = self
                                    .sessions
                                    .iter()
                                    .filter(|s| s.address == address && s.metric() == 1)
                                    .count();
                                egui::CollapsingHeader::new(format!(
                                    "{address}   ·   ออนไลน์ {online}"
                                ))
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("เริ่มทั้งหมด").clicked()
                                        {
                                            for s in self
                                                .sessions
                                                .iter_mut()
                                                .filter(|s| s.address == address)
                                            {
                                                s.start(&self.runtime, ctx);
                                            }
                                        }
                                        if ui.button("หยุดทั้งหมด").clicked()
                                        {
                                            for s in self
                                                .sessions
                                                .iter_mut()
                                                .filter(|s| s.address == address)
                                            {
                                                s.stop();
                                            }
                                        }
                                    });
                                    self.sessions.retain_mut(|s| {
                                        if s.address != address {
                                            return true;
                                        }
                                        ui.separator();
                                        !s.row(ui, &self.runtime)
                                    });
                                });
                            }
                        });
                        return;
                    }
                    theme::card().show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.heading("เชื่อมต่อเซิร์ฟเวอร์");
                        egui::ComboBox::from_label("รุ่น Minecraft")
                            .selected_text(legacy::label(self.version))
                            .show_ui(ui, |ui| {
                                for id in [0, 774, 778, 779] {
                                    ui.selectable_value(&mut self.version, id, legacy::label(id));
                                }
                            });
                        ui.label("ที่อยู่เซิร์ฟเวอร์");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.host)
                                .hint_text("เช่น play.example.org")
                                .desired_width(ui.available_width().min(340.0)),
                        );
                        ui.label("พอร์ต");
                        ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(80.0));
                        if ui
                            .add_enabled(
                                self.pending.is_none() && !self.host.trim().is_empty(),
                                egui::Button::new("ตรวจสถานะเซิร์ฟเวอร์"),
                            )
                            .clicked()
                        {
                            let Ok(port) = self.port.trim().parse::<u16>() else {
                                self.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                                return;
                            };
                            if port == 0 {
                                self.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                                return;
                            }
                            let host = self.host.trim().to_owned();
                            let ctx = ctx.clone();
                            let (tx, rx) = mpsc::channel();
                            self.pending = Some(rx);
                            self.result = "กำลังเชื่อมต่อ...".into();
                            std::thread::spawn(move || {
                                let message = match disiscraft::status(&host, port) {
                                    Ok(raw) => {
                                        match serde_json::from_str::<serde_json::Value>(&raw) {
                                            Ok(s) => format!(
                                                "{}  |  Protocol {}  |  ผู้เล่น {} / {}",
                                                s["version"]["name"].as_str().unwrap_or("Unknown"),
                                                s["version"]["protocol"],
                                                s["players"]["online"],
                                                s["players"]["max"]
                                            ),
                                            Err(_) => "อ่านสถานะจากเซิร์ฟเวอร์ไม่ได้".into(),
                                        }
                                    }
                                    Err(e) => e.to_string(),
                                };
                                let _ = tx.send(message);
                                ctx.request_repaint();
                            });
                        }
                        if !self.result.is_empty() {
                            ui.label(&self.result);
                        }
                        ui.separator();
                        ui.heading("เพิ่มบอท");
                        ui.label("สำหรับเซิร์ฟเวอร์ที่เปิด Offline-mode");
                        ui.label("ชื่อผู้เล่น");
                        ui.small("ใช้ตัวอักษรอังกฤษ ตัวเลข หรือ _ ได้ 1–16 ตัว");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.player)
                                .hint_text("เช่น CraftBot_01")
                                .desired_width(ui.available_width().min(340.0)),
                        );
                        if ui.button("สร้างชื่อผู้เล่น").clicked() {
                            self.player = format!(
                                "Craft_{}",
                                &uuid::Uuid::new_v4().simple().to_string()[..8]
                            );
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("เริ่มบอท")
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                )
                                .fill(egui::Color32::from_rgb(16, 108, 96))
                                .min_size(egui::vec2(144.0, 42.0)),
                            )
                            .clicked()
                        {
                            let host = self.host.trim();
                            let player = self.player.trim();
                            let port = self.port.trim().parse::<u16>().unwrap_or(0);
                            if host.is_empty() || port == 0 {
                                self.login_error = "กรอกที่อยู่และพอร์ต 1–65535".into();
                            } else {
                                let address = if host.parse::<std::net::Ipv6Addr>().is_ok() {
                                    format!("[{host}]:{port}")
                                } else {
                                    format!("{host}:{port}")
                                };
                                if self.sessions.iter().any(|s| s.active(player, &address)) {
                                    self.login_error = "ชื่อนี้กำลังเชื่อมต่ออยู่".into();
                                } else {
                                    match session::Session::connect(
                                        &self.runtime,
                                        ctx.clone(),
                                        address,
                                        player.into(),
                                        self.version,
                                    ) {
                                        Ok(session) => {
                                            self.login_error.clear();
                                            self.sessions.retain(|s| {
                                                !(s.address.eq_ignore_ascii_case(&session.address)
                                                    && s.player
                                                        .eq_ignore_ascii_case(&session.player))
                                            });
                                            self.sessions.push(session);
                                            self.page = Page::Fleet;
                                        }
                                        Err(error) => self.login_error = error,
                                    }
                                    ctx.request_repaint();
                                }
                            }
                        }
                        if !self.login_error.is_empty() {
                            ui.colored_label(
                                egui::Color32::from_rgb(255, 172, 151),
                                &self.login_error,
                            );
                        }
                        ui.separator();
                    });
                });
            });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "DisIsCraft",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1040.0, 710.0])
                .with_min_inner_size([360.0, 400.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut(|s| {
                s.spacing.item_spacing = egui::vec2(10.0, 8.0);
                s.spacing.button_padding = egui::vec2(12.0, 6.0);
                s.spacing.interact_size.y = 38.0;
                s.visuals.selection.stroke =
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(114, 221, 204));
                s.visuals.widgets.active.bg_stroke = s.visuals.selection.stroke;
                s.visuals.extreme_bg_color = egui::Color32::from_rgb(13, 23, 36);
                s.visuals.override_text_color = Some(egui::Color32::from_rgb(229, 236, 244));
                s.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
            });
            #[cfg(windows)]
            if let Some(bytes) = std::env::var_os("WINDIR").and_then(|dir| {
                std::fs::read(std::path::PathBuf::from(dir).join("Fonts/tahoma.ttf")).ok()
            }) {
                let mut fonts = egui::FontDefinitions::default();
                fonts
                    .font_data
                    .insert("tahoma".into(), egui::FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "tahoma".into());
                cc.egui_ctx.set_fonts(fonts);
            }
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?;
            let mut app = Dashboard::new(runtime);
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
                        .filter(|v| matches!(v, 0 | 774 | 778 | 779))
                        .unwrap_or(0);
                    let mut s = session::Session::saved(address, player, mode);
                    if auto {
                        s.start(&app.runtime, &cc.egui_ctx);
                    }
                    app.sessions.push(s);
                }
            }
            if let Some(colors) = cc
                .storage
                .and_then(|s| s.get_string("colors"))
                .and_then(|s| serde_json::from_str::<[[u8; 3]; 2]>(&s).ok())
            {
                [app.background, app.accent] = colors;
            }
            if let Some((jobs, entries)) = cc
                .storage
                .and_then(|s| s.get_string("operations"))
                .and_then(|s| {
                    serde_json::from_str::<(Vec<(u64, bool)>, Vec<(String, i64)>)>(&s).ok()
                })
            {
                app.ops.jobs = jobs
                    .into_iter()
                    .filter(|(t, _)| *t > operations::now())
                    .collect();
                app.ops.entries = entries;
            }
            app.motion = cc
                .storage
                .and_then(|s| s.get_string("motion"))
                .and_then(|s| s.parse().ok())
                .unwrap_or(true);
            Ok(Box::new(app))
        }),
    )
}
