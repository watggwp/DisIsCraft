#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod control;
mod inventory_ui;
mod legacy;
mod mobile;
mod operations;
mod pacing;
mod session;
mod theme;
use eframe::egui::{self, RichText};
use std::sync::mpsc::{self, Receiver};
use theme::NavIcon;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Fleet,
    Connect,
    Income,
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
            (Page::Income, NavIcon::Income, "รายได้"),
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
        "ทั้งโปรแกรม",
        &[
            (Page::Schedule, NavIcon::Schedule, "ตารางเวลา"),
            (Page::Mobile, NavIcon::Mobile, "ควบคุมผ่านเว็บ"),
            (Page::Maintenance, NavIcon::Clean, "ล้างบันทึก / รีสตาร์ท"),
            (Page::Appearance, NavIcon::Palette, "ตกแต่งธีม"),
            (Page::Version, NavIcon::Info, "รุ่นและอัปเดต"),
        ],
    ),
];

fn sidebar_nav(
    ui: &mut egui::Ui,
    page: &mut Page,
    pal: &theme::Palette,
    collapsed: bool,
    bot_count: usize,
    log_count: usize,
) {
    for (section, items) in SIDEBAR_SECTIONS {
        ui.add_space(8.0);
        if !collapsed {
            ui.label(RichText::new(*section).size(11.0).strong().color(pal.muted));
            ui.add_space(2.0);
        }
        for (id, icon, name) in *items {
            let active = *page == *id;
            let anim = ui
                .ctx()
                .animate_bool_with_time(egui::Id::new(("sb-item", *name)), active, 0.16);
            let fill = if active {
                theme::mix(pal.surface_alt, pal.gold, 0.14)
            } else {
                theme::alpha(pal.surface_alt, (anim * 80.0) as u8)
            };
            let stroke = if active {
                egui::Stroke::new(1.1_f32, theme::mix(pal.border, pal.gold, 0.65))
            } else {
                egui::Stroke::NONE
            };
            let fg = if active { pal.gold } else { pal.text };
            let resp = egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(if collapsed { 8 } else { 10 }, 7))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        theme::draw_icon(ui, *icon, fg, 16.0);
                        if !collapsed {
                            ui.label(RichText::new(*name).size(13.0).color(fg).strong());
                            let badge = match id {
                                Page::Fleet if bot_count > 0 => Some(bot_count.to_string()),
                                Page::Log if log_count > 0 => Some(log_count.to_string()),
                                _ => None,
                            };
                            if let Some(b) = badge {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        theme::pill(
                                            ui,
                                            b,
                                            if active { pal.gold } else { pal.muted },
                                            pal.surface,
                                            Some(pal.border_soft),
                                        );
                                    },
                                );
                            }
                        }
                    });
                })
                .response
                .interact(egui::Sense::click());
            if collapsed {
                resp.clone().on_hover_text(*name);
            }
            if resp.clicked() {
                *page = *id;
            }
        }
    }
}

struct Dashboard {
    version: u16,
    last_page: Page,
    sidebar_collapsed: bool,
    started_at: std::time::Instant,
    motion: bool,
    transition: std::time::Instant,
    toast: Option<(String, std::time::Instant)>,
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
    login_cmd: String,
    broadcast_chat: String,
    sessions: Vec<session::Session>,
    selected_bot: Option<(String, String)>,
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
            sidebar_collapsed: false,
            started_at: std::time::Instant::now(),
            motion: true,
            transition: std::time::Instant::now(),
            toast: None,
            ops: Default::default(),
            mobile: None,
            mobile_error: String::new(),
            runtime,
            page: Page::Fleet,
            background: theme::DEFAULT_BG,
            accent: theme::DEFAULT_ACCENT,
            scene: 1,
            weather: 1,
            auto: false,
            history: Default::default(),
            player: String::new(),
            login_cmd: String::new(),
            broadcast_chat: String::new(),
            sessions: Vec::new(),
            selected_bot: None,
            host: String::new(),
            port: "25565".into(),
            result: String::new(),
            login_error: String::new(),
            pending: None,
        }
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), std::time::Instant::now()));
    }

    fn connect_form(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &theme::Palette) {
        theme::page_header(
            ui,
            NavIcon::Plus,
            "เพิ่มบอทใหม่",
            "ตรวจสอบสถานะเซิร์ฟเวอร์และสร้างเซสชันสำหรับเซิร์ฟเวอร์ที่เปิด Offline-mode",
            pal,
        );

        let existing_servers: Vec<String> = self
            .sessions
            .iter()
            .map(|s| s.address.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();

        let wide = ui.available_width() >= 720.0;

        let server_card = |this: &mut Self, ui: &mut egui::Ui| {
            theme::card(pal).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::pill(ui, "ขั้นตอน 1", pal.gold, pal.surface_alt, Some(pal.border));
                    ui.label(RichText::new("เซิร์ฟเวอร์และรุ่น").strong().size(16.0));
                });
                ui.add_space(6.0);

                ui.label(RichText::new("รุ่น Minecraft").size(12.5).color(pal.muted));
                egui::ComboBox::from_id_salt("version-select")
                    .selected_text(legacy::label(this.version))
                    .width(ui.available_width().min(280.0))
                    .show_ui(ui, |ui| {
                        for id in [0, 774, 776, 778, 779] {
                            ui.selectable_value(&mut this.version, id, legacy::label(id));
                        }
                    });

                if !existing_servers.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("เลือกเซิร์ฟเวอร์ที่มีอยู่:")
                            .size(12.0)
                            .color(pal.muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for addr in &existing_servers {
                            if ui.small_button(addr).clicked() {
                                if let Some((h, p)) = addr.rsplit_once(':') {
                                    this.host = h.trim_matches(|c| c == '[' || c == ']').into();
                                    this.port = p.into();
                                }
                            }
                        }
                    });
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("ที่อยู่เซิร์ฟเวอร์")
                                .size(12.5)
                                .color(pal.muted),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut this.host)
                                .hint_text("เช่น play.example.org")
                                .desired_width(ui.available_width().min(240.0)),
                        );
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new("พอร์ต").size(12.5).color(pal.muted));
                        ui.add(egui::TextEdit::singleline(&mut this.port).desired_width(86.0));
                    });
                });

                ui.add_space(6.0);
                if ui
                    .add_enabled(
                        this.pending.is_none() && !this.host.trim().is_empty(),
                        egui::Button::new("ตรวจสถานะเซิร์ฟเวอร์"),
                    )
                    .clicked()
                {
                    let Ok(port) = this.port.trim().parse::<u16>() else {
                        this.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                        return;
                    };
                    if port == 0 {
                        this.result = "กรอกพอร์ตระหว่าง 1 ถึง 65535".into();
                        return;
                    }
                    let host = this.host.trim().to_owned();
                    let ctx = ctx.clone();
                    let (tx, rx) = mpsc::channel();
                    this.pending = Some(rx);
                    this.result = "กำลังเชื่อมต่อเพื่ออ่านสถานะ...".into();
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

                if !this.result.is_empty() {
                    ui.add_space(6.0);
                    let status_color = if this.pending.is_some() {
                        pal.gold
                    } else if this.result.contains("Protocol") {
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
                                theme::status_dot(ui, status_color, this.pending.is_some());
                                ui.colored_label(status_color, &this.result);
                            });
                        });
                }
            });
        };

        let profile_card = |this: &mut Self, ui: &mut egui::Ui| {
            theme::card(pal).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::pill(ui, "ขั้นตอน 2", pal.accent, pal.surface_alt, Some(pal.border));
                    ui.label(RichText::new("โปรไฟล์บอท (Offline-mode)").strong().size(16.0));
                });
                ui.add_space(6.0);

                ui.label(RichText::new("ชื่อผู้เล่นในเกม").size(12.5).color(pal.muted));
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut this.player)
                            .hint_text("เช่น CraftBot_01")
                            .desired_width(ui.available_width().min(220.0)),
                    );
                    if ui.button("สุ่มชื่อ").clicked() {
                        this.player = format!(
                            "Craft_{}",
                            &uuid::Uuid::new_v4().simple().to_string()[..8]
                        );
                    }
                });
                ui.label(
                    RichText::new("ใช้ A–Z, a–z, 0–9 หรือ _ ความยาว 1–16 ตัวอักษร")
                        .size(12.0)
                        .color(pal.muted),
                );

                ui.add_space(8.0);
                ui.label(
                    RichText::new("รหัส /login อัตโนมัติหลังเข้าเกม (ไม่บังคับ)")
                        .size(12.5)
                        .color(pal.muted),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut this.login_cmd)
                        .password(true)
                        .hint_text("เช่น 123456 หรือ /login 123456")
                        .desired_width(ui.available_width().min(280.0)),
                );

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
                        .min_size(egui::vec2(ui.available_width().min(220.0), 42.0)),
                    )
                    .clicked()
                {
                    let host = this.host.trim();
                    let player = this.player.trim();
                    let port = this.port.trim().parse::<u16>().unwrap_or(0);
                    if host.is_empty() || port == 0 {
                        this.login_error = "กรอกที่อยู่และพอร์ต 1–65535".into();
                    } else {
                        let address = if host.parse::<std::net::Ipv6Addr>().is_ok() {
                            format!("[{host}]:{port}")
                        } else {
                            format!("{host}:{port}")
                        };
                        if this.sessions.iter().any(|s| s.active(player, &address)) {
                            this.login_error = "ชื่อนี้กำลังเชื่อมต่ออยู่".into();
                        } else {
                            match session::Session::connect(
                                &this.runtime,
                                ctx.clone(),
                                address,
                                player.into(),
                                this.version,
                            ) {
                                Ok(mut session) => {
                                    this.login_error.clear();
                                    let added_name = session.player.clone();
                                    if !this.login_cmd.trim().is_empty() {
                                        session.set_auto_login(this.login_cmd.clone());
                                    }
                                    this.sessions.retain(|s| {
                                        !(s.address.eq_ignore_ascii_case(&session.address)
                                            && s.player.eq_ignore_ascii_case(&session.player))
                                    });
                                    this.sessions.push(session);
                                    this.page = Page::Fleet;
                                    this.notify(format!("เริ่มเชื่อมต่อบอท {added_name} แล้ว"));
                                }
                                Err(error) => this.login_error = error,
                            }
                            ctx.request_repaint();
                        }
                    }
                }

                if !this.login_error.is_empty() {
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(pal.surface_alt)
                        .stroke(egui::Stroke::new(1.0_f32, pal.coral))
                        .corner_radius(10)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.colored_label(pal.coral, &this.login_error);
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

        let pal = theme::Palette::from_rgb(self.background, self.accent);
        theme::apply_visuals(ctx, &pal);

        let t = ctx.input(|i| i.time) as f32;
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if self.motion && !minimized {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }

        let compact = ctx.screen_rect().width() < 760.0;
        let snowy = self.scene == 1 || self.weather == 1;

        if !compact {
            let sb_width = if self.sidebar_collapsed { 66.0 } else { 226.0 };
            egui::SidePanel::left("navigation")
                .resizable(false)
                .exact_width(sb_width)
                .frame(
                    egui::Frame::new()
                        .fill(pal.sidebar)
                        .stroke(egui::Stroke::new(1.0_f32, pal.border_soft))
                        .inner_margin(if self.sidebar_collapsed { 10 } else { 14 }),
                )
                .show(ctx, |ui| {
                    // Brand header + Collapse toggle
                    ui.horizontal(|ui| {
                        theme::brand_mascot(ui, self.scene, &pal, t, self.motion);
                        if !self.sidebar_collapsed {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("DisIsCraft")
                                        .size(17.5)
                                        .strong()
                                        .color(pal.text),
                                );
                                ui.label(
                                    RichText::new("ตัวจัดการบอท MINECRAFT")
                                        .size(9.5)
                                        .color(pal.muted),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new("<").size(12.0))
                                                .fill(pal.surface_alt)
                                                .corner_radius(14)
                                                .min_size(egui::vec2(24.0, 24.0)),
                                        )
                                        .clicked()
                                    {
                                        self.sidebar_collapsed = true;
                                    }
                                },
                            );
                        }
                    });
                    if self.sidebar_collapsed {
                        ui.add_space(4.0);
                        if ui
                            .add(
                                egui::Button::new(RichText::new(">").size(12.0))
                                    .fill(pal.surface_alt)
                                    .corner_radius(14)
                                    .min_size(egui::vec2(ui.available_width(), 24.0)),
                            )
                            .clicked()
                        {
                            self.sidebar_collapsed = false;
                        }
                    }

                    let footer_h = if self.sidebar_collapsed { 30.0 } else { 130.0 };
                    egui::ScrollArea::vertical()
                        .id_salt("side-menu")
                        .max_height((ui.available_height() - footer_h).max(90.0))
                        .show(ui, |ui| {
                            sidebar_nav(
                                ui,
                                &mut self.page,
                                &pal,
                                self.sidebar_collapsed,
                                counts[0],
                                self.history.len(),
                            );
                        });

                    // Bottom Sidebar Status Widget (like reference screenshot!)
                    if !self.sidebar_collapsed {
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                            egui::Frame::new()
                                .fill(pal.surface)
                                .stroke(egui::Stroke::new(1.0_f32, pal.border_soft))
                                .corner_radius(12)
                                .inner_margin(10)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("บอทออนไลน์")
                                                .size(11.5)
                                                .color(pal.muted),
                                        );
                                        theme::status_dot(
                                            ui,
                                            if counts[1] > 0 { pal.mint } else { pal.muted },
                                            counts[1] > 0 && self.motion,
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}/{}",
                                                        counts[1], counts[0]
                                                    ))
                                                    .strong()
                                                    .size(12.0)
                                                    .color(pal.gold),
                                                );
                                            },
                                        );
                                    });
                                    // Festive candy-cane or accent progress bar
                                    let (bar, _) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 6.0),
                                        egui::Sense::hover(),
                                    );
                                    let pt = ui.painter_at(bar);
                                    pt.rect_filled(bar, 3.0, pal.surface_alt);
                                    let ratio = if counts[0] == 0 {
                                        0.0
                                    } else {
                                        counts[1] as f32 / counts[0] as f32
                                    };
                                    if ratio > 0.0 {
                                        let fill_w = bar.width() * ratio;
                                        let fill_r = egui::Rect::from_min_size(
                                            bar.min,
                                            egui::vec2(fill_w, bar.height()),
                                        );
                                        if self.scene == 1 {
                                            let segs = (fill_w / 8.0).ceil() as usize;
                                            for s in 0..segs {
                                                let sx0 = bar.left() + s as f32 * 8.0;
                                                let sx1 = (sx0 + 8.0).min(fill_r.right());
                                                let c = if s % 2 == 0 {
                                                    egui::Color32::from_rgb(232, 68, 76)
                                                } else {
                                                    egui::Color32::WHITE
                                                };
                                                pt.rect_filled(
                                                    egui::Rect::from_min_max(
                                                        egui::pos2(sx0, bar.top()),
                                                        egui::pos2(sx1, bar.bottom()),
                                                    ),
                                                    2.0,
                                                    c,
                                                );
                                            }
                                        } else {
                                            pt.rect_filled(fill_r, 3.0, pal.accent);
                                        }
                                    }

                                    ui.add_space(4.0);
                                    let secs = self.started_at.elapsed().as_secs();
                                    let h = secs / 3600;
                                    let m = (secs % 3600) / 60;
                                    let s = secs % 60;
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("เปิดมาแล้ว")
                                                .size(11.0)
                                                .color(pal.muted),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!("{h:02}:{m:02}:{s:02}"))
                                                        .size(11.0)
                                                        .strong(),
                                                );
                                            },
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("เวอร์ชัน")
                                                .size(11.0)
                                                .color(pal.muted),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "v{}",
                                                        env!("CARGO_PKG_VERSION")
                                                    ))
                                                    .size(11.0)
                                                    .strong(),
                                                );
                                            },
                                        );
                                    });
                                });
                        });
                    }
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.canvas).inner_margin(18))
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();
                theme::paint_surrounding_decor(
                    ui,
                    panel_rect,
                    self.scene,
                    self.weather,
                    &pal,
                    t,
                    self.motion,
                );

                if compact {
                    egui::Frame::new()
                        .fill(theme::alpha(pal.surface, 238))
                        .stroke(egui::Stroke::new(1.0_f32, pal.border))
                        .corner_radius(12)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                theme::brand_mascot(ui, self.scene, &pal, t, self.motion);
                                ui.label(RichText::new("DisIsCraft").strong().size(16.0));
                                ui.menu_button("เมนู", |ui| {
                                    sidebar_nav(
                                        ui,
                                        &mut self.page,
                                        &pal,
                                        false,
                                        counts[0],
                                        self.history.len(),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::primary_button(ui, "+ เพิ่มบอท", &pal).clicked()
                                        {
                                            self.page = Page::Connect;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(6.0);
                } else if self.scene != 0 {
                    // Leave room under the top fairy lights / moon / Santa sleigh
                    ui.add_space(30.0);
                }

                if self.page != self.last_page {
                    self.last_page = self.page;
                    self.transition = std::time::Instant::now();
                }

                if self.motion {
                    let progress = (self.transition.elapsed().as_secs_f32() / 0.26).min(1.0);
                    if progress < 1.0 {
                        let ease = 1.0 - (1.0 - progress).powi(3);
                        let rect = ui.available_rect_before_wrap();
                        ui.painter().line_segment(
                            [rect.left_top(), rect.left_top() + egui::vec2(rect.width() * ease, 0.0)],
                            egui::Stroke::new(2.0_f32, pal.gold),
                        );
                    }
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.page {
                        Page::Manual => {
                            theme::page_header(
                                ui,
                                NavIcon::Manual,
                                "ควบคุมบอท & ส่งแชต",
                                "ส่งแชตและคำสั่ง /login ดูข้อความจากเซิร์ฟเวอร์ สั่งเดิน และรันชุดคำสั่ง",
                                &pal,
                            );
                            if self.sessions.is_empty() {
                                theme::card(&pal).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label("ยังไม่มีบอทในรายการ เพิ่มบอทก่อนเพื่อเริ่มควบคุม");
                                    if theme::primary_button(ui, "+ เพิ่มบอท", &pal).clicked() {
                                        self.page = Page::Connect;
                                    }
                                });
                            } else {
                                let online_count =
                                    self.sessions.iter().filter(|s| s.metric() == 1).count();
                                theme::card(&pal).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new("ส่งแชต / คำสั่งถึงทุกบอทที่ออนไลน์:")
                                                .strong()
                                                .size(13.5),
                                        );
                                        let edit = ui.add_enabled(
                                            online_count > 0,
                                            egui::TextEdit::singleline(&mut self.broadcast_chat)
                                                .hint_text("เช่น /login 123456 หรือ สวัสดี")
                                                .desired_width(260.0),
                                        );
                                        let enter = edit.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        let clicked = ui
                                            .add_enabled(
                                                online_count > 0
                                                    && !self.broadcast_chat.trim().is_empty(),
                                                egui::Button::new(
                                                    RichText::new("ส่งทุกตัว")
                                                        .color(pal.accent_ink)
                                                        .strong(),
                                                )
                                                .fill(pal.accent),
                                            )
                                            .clicked();
                                        if (enter || clicked)
                                            && !self.broadcast_chat.trim().is_empty()
                                        {
                                            let msg = std::mem::take(&mut self.broadcast_chat);
                                            let mut sent = 0usize;
                                            for s in &mut self.sessions {
                                                if s.metric() == 1 && s.send_chat(&msg).is_ok() {
                                                    sent += 1;
                                                }
                                            }
                                            self.notify(format!(
                                                "ส่งข้อความไปยังบอทที่ออนไลน์ {sent} ตัวแล้ว"
                                            ));
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                            }
                            for s in &mut self.sessions {
                                ui.push_id((s.address.clone(), s.player.clone()), |ui| {
                                    theme::card(&pal).show(ui, |ui| s.manual(ui, &pal));
                                });
                                ui.add_space(8.0);
                            }
                        }
                        Page::Schedule => self.ops.schedule(ui, &pal),
                        Page::Income => self.ops.income(ui, &pal),
                        Page::Maintenance => {
                            theme::page_header(
                                ui,
                                NavIcon::Clean,
                                "ล้างบันทึก / รีสตาร์ท",
                                "ล้างประวัติเหตุการณ์หรือสั่งรีสตาร์ทบอทที่กำลังออนไลน์อยู่ทั้งหมด",
                                &pal,
                            );
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("ล้างบันทึกระบบ").clicked() {
                                        self.history.clear();
                                        self.notify("ล้างบันทึกระบบแล้ว");
                                    }
                                    if theme::primary_button(ui, "เริ่มบอทที่ออนไลน์ใหม่", &pal)
                                        .clicked()
                                    {
                                        for s in &mut self.sessions {
                                            if s.metric() == 1 {
                                                s.restart();
                                            }
                                        }
                                        self.notify("สั่งเริ่มบอทที่ออนไลน์ใหม่แล้ว");
                                    }
                                });
                            });
                        }
                        Page::Version => {
                            theme::page_header(
                                ui,
                                NavIcon::Info,
                                "รุ่นและอัปเดต",
                                "ข้อมูลเวอร์ชันโปรแกรมและโปรโตคอล Minecraft Java ที่รองรับ",
                                &pal,
                            );
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!(
                                        "DisIsCraft รุ่น {}",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(18.0)
                                    .strong(),
                                );
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    for ver in [
                                        "1.21.11 (774)",
                                        "26.2 (776)",
                                        "26.4 (778)",
                                        "26.4.1 (779)",
                                    ] {
                                        theme::pill(
                                            ui,
                                            ver,
                                            pal.mint,
                                            pal.surface_alt,
                                            Some(pal.border),
                                        );
                                    }
                                });
                                ui.add_space(8.0);
                                ui.hyperlink_to(
                                    "เปิดหน้า Releases บน GitHub เพื่อตรวจสอบรุ่นใหม่",
                                    "https://github.com/watggwp/DisIsCraft/releases",
                                );
                            });
                        }
                        Page::Inventory => {
                            theme::page_header(
                                ui,
                                NavIcon::Bag,
                                "กระเป๋าและหน้าต่างไอเทม",
                                "เลือกบอทที่ต้องการเพื่อเปิดหน้าต่างกระเป๋าแบบ Minecraft แล้วย้าย/จัดการไอเทมได้ทันที",
                                &pal,
                            );
                            if self.sessions.is_empty() {
                                theme::card(&pal).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label("ยังไม่มีบอทในรายการ เพิ่มบอทก่อนเพื่อเปิดดูกระเป๋า");
                                    if theme::primary_button(ui, "+ เพิ่มบอท", &pal).clicked() {
                                        self.page = Page::Connect;
                                    }
                                });
                            } else {
                                let valid = self.selected_bot.as_ref().is_some_and(|(a, p)| {
                                    self.sessions
                                        .iter()
                                        .any(|s| &s.address == a && &s.player == p)
                                });
                                if !valid {
                                    self.selected_bot = self
                                        .sessions
                                        .iter()
                                        .find(|s| s.metric() == 1)
                                        .or_else(|| self.sessions.first())
                                        .map(|s| (s.address.clone(), s.player.clone()));
                                }
                                theme::card(&pal).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new("เลือกบอทที่ต้องการดูและย้ายไอเทม:")
                                            .size(13.0)
                                            .strong()
                                            .color(pal.muted),
                                    );
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for s in &self.sessions {
                                            let is_selected = self
                                                .selected_bot
                                                .as_ref()
                                                .is_some_and(|(a, p)| {
                                                    a == &s.address && p == &s.player
                                                });
                                            let metric = s.metric();
                                            let dot = match metric {
                                                1 => pal.mint,
                                                2 => pal.gold,
                                                _ => pal.muted,
                                            };
                                            let fill = if is_selected {
                                                pal.accent_soft
                                            } else {
                                                pal.surface_alt
                                            };
                                            let border = if is_selected {
                                                pal.accent
                                            } else {
                                                pal.border
                                            };
                                            let resp = egui::Frame::new()
                                                .fill(fill)
                                                .stroke(egui::Stroke::new(1.2_f32, border))
                                                .corner_radius(10)
                                                .inner_margin(egui::Margin::symmetric(12, 8))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        theme::status_dot(
                                                            ui,
                                                            dot,
                                                            metric == 1 && self.motion,
                                                        );
                                                        ui.label(
                                                            RichText::new(&s.player)
                                                                .strong()
                                                                .color(if is_selected {
                                                                    pal.accent
                                                                } else {
                                                                    pal.text
                                                                }),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!("({})", s.address))
                                                                .size(11.5)
                                                                .color(pal.muted),
                                                        );
                                                    });
                                                })
                                                .response
                                                .interact(egui::Sense::click());
                                            if resp.clicked() {
                                                self.selected_bot =
                                                    Some((s.address.clone(), s.player.clone()));
                                            }
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                                if let Some((addr, name)) = &self.selected_bot {
                                    if let Some(s) = self
                                        .sessions
                                        .iter_mut()
                                        .find(|s| &s.address == addr && &s.player == name)
                                    {
                                        ui.push_id((addr.clone(), name.clone()), |ui| {
                                            theme::card(&pal)
                                                .show(ui, |ui| s.tools(ui, true, &pal));
                                        });
                                    }
                                }
                            }
                        }
                        Page::Automation => {
                            theme::page_header(
                                ui,
                                NavIcon::Auto,
                                "คำสั่งอัตโนมัติ",
                                "ตั้งค่าระบบโจมตีม็อบอัตโนมัติและส่งคำสั่งซ้ำตามช่วงเวลา",
                                &pal,
                            );
                            if self.sessions.is_empty() {
                                theme::card(&pal).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label("ยังไม่มีบอทในรายการ เพิ่มบอทก่อนเพื่อใช้งาน");
                                    if theme::primary_button(ui, "+ เพิ่มบอท", &pal).clicked() {
                                        self.page = Page::Connect;
                                    }
                                });
                            }
                            for s in &mut self.sessions {
                                ui.push_id((&s.player.clone(), &s.address.clone()), |ui| {
                                    theme::card(&pal).show(ui, |ui| s.tools(ui, false, &pal));
                                });
                                ui.add_space(8.0);
                            }
                        }
                        Page::Mobile => {
                            theme::page_header(
                                ui,
                                NavIcon::Mobile,
                                "ควบคุมผ่านเว็บ",
                                "เปิดเซิร์ฟเวอร์ขนาดเล็กบน Wi-Fi วงเดียวกันเพื่อดูสถานะและสั่งเริ่ม/หยุดบอทจากมือถือ",
                                &pal,
                            );
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                let mut enabled = self.mobile.is_some();
                                ui.horizontal_wrapped(|ui| {
                                    theme::status_dot(
                                        ui,
                                        if enabled { pal.mint } else { pal.muted },
                                        enabled && self.motion,
                                    );
                                    if ui
                                        .checkbox(&mut enabled, "เปิดรับคำสั่งจากเบราว์เซอร์ (LAN)")
                                        .changed()
                                    {
                                        self.mobile_error.clear();
                                        if enabled {
                                            match mobile::Mobile::open(&self.runtime, ctx.clone()) {
                                                Ok(web) => {
                                                    self.mobile = Some(web);
                                                    self.notify("เปิดเว็บควบคุมผ่าน LAN แล้ว");
                                                }
                                                Err(e) => self.mobile_error = e.to_string(),
                                            }
                                        } else {
                                            self.mobile = None;
                                            self.notify("ปิดเว็บควบคุมผ่าน LAN แล้ว");
                                        }
                                    }
                                });
                                let mut copied_toast = None;
                                if let Some(web) = &self.mobile {
                                    ui.add_space(8.0);
                                    theme::inner_card(&pal).show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new("ที่อยู่สำหรับเปิดบนมือถือ")
                                                .size(12.5)
                                                .color(pal.muted),
                                        );
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(&web.url)
                                                    .strong()
                                                    .size(15.5)
                                                    .color(pal.sky),
                                            );
                                            if ui.button("คัดลอกที่อยู่").clicked() {
                                                ctx.copy_text(web.url.clone());
                                                copied_toast = Some("คัดลอก URL แล้ว");
                                            }
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("รหัสเชื่อมต่อ (เปลี่ยนใหม่ทุกครั้งที่เปิด)")
                                                .size(12.5)
                                                .color(pal.muted),
                                        );
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(&web.code)
                                                    .strong()
                                                    .size(14.5)
                                                    .color(pal.mint),
                                            );
                                            if ui.button("คัดลอกรหัส").clicked() {
                                                ctx.copy_text(web.code.clone());
                                                copied_toast = Some("คัดลอกรหัสเชื่อมต่อแล้ว");
                                            }
                                        });
                                    });
                                }
                                if let Some(msg) = copied_toast {
                                    self.notify(msg);
                                }
                                if !self.mobile_error.is_empty() {
                                    ui.colored_label(pal.coral, &self.mobile_error);
                                }
                            });
                        }
                        Page::Log => {
                            ui.horizontal_wrapped(|ui| {
                                theme::page_header(
                                    ui,
                                    NavIcon::Log,
                                    "บันทึกระบบ",
                                    "ติดตามการเปลี่ยนแปลงสถานะของบอททั้งหมดในรอบนี้",
                                    &pal,
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if !self.history.is_empty()
                                            && theme::danger_button(ui, "ล้างบันทึก", &pal).clicked()
                                        {
                                            self.history.clear();
                                            self.notify("ล้างบันทึกเรียบร้อย");
                                        }
                                    },
                                );
                            });
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                if self.history.is_empty() {
                                    ui.label(
                                        RichText::new("ยังไม่มีเหตุการณ์ในรอบนี้").color(pal.muted),
                                    );
                                }
                                for line in self.history.iter().rev() {
                                    let dot_color = if line.contains("เข้าเกมแล้ว") {
                                        pal.mint
                                    } else if line.contains("หยุด") || line.contains("ออฟไลน์") {
                                        pal.muted
                                    } else if line.contains("กำลัง") {
                                        pal.gold
                                    } else {
                                        pal.coral
                                    };
                                    ui.horizontal(|ui| {
                                        theme::status_dot(ui, dot_color, false);
                                        ui.label(line);
                                    });
                                }
                            });
                        }
                        Page::Appearance => {
                            theme::page_header(
                                ui,
                                NavIcon::Palette,
                                "ตกแต่งธีม",
                                "เลือกสีพื้นหลังและสีเน้นของโปรแกรม พร้อมธีมเทศกาลตกแต่งรอบโปรแกรม",
                                &pal,
                            );
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label("สีพื้นหลัง");
                                    ui.color_edit_button_srgb(&mut self.background);
                                    ui.add_space(10.0);
                                    ui.label("สีเน้น");
                                    ui.color_edit_button_srgb(&mut self.accent);
                                    ui.add_space(12.0);
                                    ui.checkbox(&mut self.motion, "เปิดอนิเมชันรอบโปรแกรม");
                                });
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("ชุดสีแนะนำ:").size(12.5).color(pal.muted));
                                    for preset in theme::PRESETS {
                                        let active = self.background == preset.bg
                                            && self.accent == preset.accent;
                                        if ui
                                            .selectable_label(active, preset.name)
                                            .on_hover_text(preset.subtitle)
                                            .clicked()
                                        {
                                            self.background = preset.bg;
                                            self.accent = preset.accent;
                                            self.scene = preset.scene;
                                            self.weather = preset.weather;
                                            self.notify(format!("ใช้งานชุดสี {}", preset.name));
                                        }
                                    }
                                });
                                ui.label(
                                    RichText::new(
                                        "ระบบคำนวณสีของการ์ด เส้นขอบ และตัวหนังสือให้เข้ากันเอง (พื้นหลังเข้มใช้ตัวหนังสือสว่าง พื้นหลังอ่อนใช้ตัวหนังสือเข้ม)",
                                    )
                                    .size(11.5)
                                    .color(pal.muted),
                                );
                            });

                            ui.add_space(10.0);
                            theme::card(&pal).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new("ธีมเทศกาล / ธีมพิเศษ (ตกแต่งรอบโปรแกรม)")
                                        .strong()
                                        .size(15.5),
                                );
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    for idx in 0..theme::SCENE_CARDS.len() {
                                        if theme::scene_preview_card(
                                            ui,
                                            idx,
                                            self.scene == idx,
                                            &pal,
                                        ) {
                                            self.scene = idx;
                                            if idx == 1 && self.weather == 0 {
                                                self.weather = 1;
                                            }
                                            self.notify(format!(
                                                "เปิดธีม {}",
                                                theme::SCENE_CARDS[idx].name
                                            ));
                                        }
                                    }
                                });

                                ui.add_space(12.0);
                                ui.label(RichText::new("สภาพอากาศ").strong().size(15.0));
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    for idx in 0..theme::WEATHER_CARDS.len() {
                                        if theme::weather_preview_card(
                                            ui,
                                            idx,
                                            self.weather == idx,
                                            &pal,
                                        ) {
                                            self.weather = idx;
                                            self.notify(format!(
                                                "สภาพอากาศ: {}",
                                                theme::WEATHER_CARDS[idx].name
                                            ));
                                        }
                                    }
                                });
                            });
                        }
                        Page::Fleet => {
                            ui.horizontal_wrapped(|ui| {
                                theme::page_header(
                                    ui,
                                    NavIcon::Dashboard,
                                    "แดชบอร์ด",
                                    "ภาพรวมของบอททั้งหมด",
                                    &pal,
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::primary_button(ui, "+ เพิ่มบอท", &pal).clicked() {
                                            self.page = Page::Connect;
                                        }
                                    },
                                );
                            });

                            ui.add_space(4.0);
                            theme::metrics(
                                ui,
                                counts,
                                self.scene,
                                self.weather,
                                &pal,
                                t,
                                self.motion,
                            );

                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "ธีมรอบโปรแกรม: {} · {}",
                                        theme::SCENES[self.scene],
                                        theme::WEATHER[self.weather]
                                    ))
                                    .size(12.0)
                                    .color(pal.muted),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.checkbox(
                                            &mut self.auto,
                                            "เปิดโปรแกรมครั้งหน้า เริ่มบอทให้อัตโนมัติ",
                                        );
                                    },
                                );
                            });
                            ui.add_space(6.0);

                            if self.sessions.is_empty() {
                                let empty_resp = theme::card(&pal)
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new("เริ่มต้นใช้งาน DisIsCraft ใน 3 ขั้นตอน")
                                                .size(16.5)
                                                .strong(),
                                        );
                                        ui.add_space(6.0);
                                        for (step, desc) in [
                                            ("1", "กรอกที่อยู่เซิร์ฟเวอร์และพอร์ต พร้อมตรวจสอบสถานะออนไลน์"),
                                            ("2", "ตั้งชื่อผู้เล่นสำหรับ Offline-mode หรือสุ่มชื่อได้ทันที"),
                                            ("3", "กดเริ่มบอท เปิดกระเป๋า Minecraft ควบคุมการเดิน และตั้งเวลาอัตโนมัติ"),
                                        ] {
                                            ui.horizontal_wrapped(|ui| {
                                                theme::pill(
                                                    ui,
                                                    format!("ขั้นที่ {step}"),
                                                    pal.accent,
                                                    pal.surface_alt,
                                                    Some(pal.border),
                                                );
                                                ui.label(desc);
                                            });
                                        }
                                        ui.add_space(10.0);
                                        if theme::primary_button(ui, "+ เพิ่มบอทตัวแรกของคุณ", &pal)
                                            .clicked()
                                        {
                                            self.page = Page::Connect;
                                        }
                                    })
                                    .response;
                                if snowy {
                                    theme::paint_card_snow_cap(
                                        ui.painter(),
                                        empty_resp.rect,
                                        t,
                                        self.motion,
                                    );
                                }
                            } else {
                                let addresses: std::collections::BTreeSet<_> =
                                    self.sessions.iter().map(|s| s.address.clone()).collect();
                                let mut jump_manual = false;
                                let mut jump_inventory = None;
                                for address in addresses {
                                    let total_addr = self
                                        .sessions
                                        .iter()
                                        .filter(|s| s.address == address)
                                        .count();
                                    let online = self
                                        .sessions
                                        .iter()
                                        .filter(|s| s.address == address && s.metric() == 1)
                                        .count();
                                    let card_border = if online > 0 {
                                        theme::mix(pal.border, pal.mint, 0.55)
                                    } else {
                                        pal.border
                                    };
                                    let srv_resp = egui::Frame::new()
                                        .fill(theme::alpha(pal.surface, 238))
                                        .stroke(egui::Stroke::new(1.2_f32, card_border))
                                        .corner_radius(14)
                                        .inner_margin(16)
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.horizontal_wrapped(|ui| {
                                                theme::status_dot(
                                                    ui,
                                                    if online > 0 { pal.mint } else { pal.muted },
                                                    online > 0 && self.motion,
                                                );
                                                ui.label(
                                                    RichText::new(&address)
                                                        .strong()
                                                        .size(15.5)
                                                        .color(if online > 0 {
                                                            pal.mint
                                                        } else {
                                                            pal.text
                                                        }),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{online} / {total_addr} ออนไลน์"
                                                    ))
                                                    .size(12.5)
                                                    .color(pal.muted),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        if theme::danger_button(
                                                            ui,
                                                            "หยุดทั้งหมด",
                                                            &pal,
                                                        )
                                                        .clicked()
                                                        {
                                                            for s in self
                                                                .sessions
                                                                .iter_mut()
                                                                .filter(|s| s.address == address)
                                                            {
                                                                s.stop();
                                                            }
                                                        }
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new("เริ่มทั้งหมด")
                                                                        .color(pal.mint)
                                                                        .strong(),
                                                                )
                                                                .fill(theme::mix(
                                                                    pal.surface_alt,
                                                                    pal.mint,
                                                                    0.14,
                                                                ))
                                                                .stroke(egui::Stroke::new(
                                                                    1.0_f32,
                                                                    theme::mix(
                                                                        pal.border,
                                                                        pal.mint,
                                                                        0.45,
                                                                    ),
                                                                )),
                                                            )
                                                            .clicked()
                                                        {
                                                            for s in self
                                                                .sessions
                                                                .iter_mut()
                                                                .filter(|s| s.address == address)
                                                            {
                                                                s.start(&self.runtime, ctx);
                                                            }
                                                        }
                                                    },
                                                );
                                            });
                                            ui.add_space(6.0);
                                            self.sessions.retain_mut(|s| {
                                                if s.address != address {
                                                    return true;
                                                }
                                                let act = s.row(
                                                    ui,
                                                    &self.runtime,
                                                    &pal,
                                                    self.scene,
                                                );
                                                ui.add_space(4.0);
                                                match act {
                                                    session::RowAction::Remove => false,
                                                    session::RowAction::Control => {
                                                        jump_manual = true;
                                                        true
                                                    }
                                                    session::RowAction::Inventory => {
                                                        jump_inventory = Some((
                                                            s.address.clone(),
                                                            s.player.clone(),
                                                        ));
                                                        true
                                                    }
                                                    session::RowAction::Stay => true,
                                                }
                                            });
                                        })
                                        .response;
                                    if snowy {
                                        theme::paint_card_snow_cap(
                                            ui.painter(),
                                            srv_resp.rect,
                                            t,
                                            self.motion,
                                        );
                                    }
                                    ui.add_space(8.0);
                                }
                                if let Some(target) = jump_inventory {
                                    self.selected_bot = Some(target);
                                    self.page = Page::Inventory;
                                } else if jump_manual {
                                    self.page = Page::Manual;
                                }
                            }
                        }
                        Page::Connect => {
                            self.connect_form(ui, ctx, &pal);
                        }
                    }

                    // Bottom space so bottom village / animated train remains visible!
                    if self.scene != 0 {
                        ui.add_space(90.0);
                    }
                });

                // Floating Animated Toast Notification
                if let Some((msg, since)) = &self.toast {
                    let age = since.elapsed().as_secs_f32();
                    if age < 2.8 {
                        let slide_y = if age < 0.22 {
                            (1.0 - age / 0.22).powi(2) * 24.0
                        } else if age > 2.4 {
                            ((age - 2.4) / 0.4) * 24.0
                        } else {
                            0.0
                        };
                        egui::Area::new(egui::Id::new("toast-popup"))
                            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-22.0, -18.0 + slide_y))
                            .show(ctx, |ui| {
                                egui::Frame::new()
                                    .fill(pal.surface)
                                    .stroke(egui::Stroke::new(1.3_f32, pal.gold))
                                    .corner_radius(24)
                                    .inner_margin(egui::Margin::symmetric(16, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            theme::status_dot(ui, pal.gold, self.motion);
                                            ui.label(RichText::new(msg).strong().color(pal.text));
                                        });
                                    });
                            });
                    } else {
                        self.toast = None;
                    }
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "DisIsCraft",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1120.0, 760.0])
                .with_min_inner_size([360.0, 440.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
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
                        .filter(|v| matches!(v, 0 | 774 | 776 | 778 | 779))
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
                if colors != [theme::LEGACY_BG, theme::LEGACY_ACCENT] {
                    [app.background, app.accent] = colors;
                }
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
