#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod session;
mod theme;
use eframe::egui;
use std::sync::mpsc::{self, Receiver};

struct Dashboard {
    runtime: tokio::runtime::Runtime,
    setup: bool,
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
            runtime,
            setup: false,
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
            session.refresh();
            counts[session.metric()] += 1;
        }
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
                    ui.small(format!("Minecraft Java {}", disiscraft::version::GAME));
                    ui.add_space(32.0);
                    ui.selectable_value(&mut self.setup, false, "ภาพรวมบอท");
                    ui.selectable_value(&mut self.setup, true, "เชื่อมต่อบอท");
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        ui.small(format!(
                            "รุ่น {}   /   Protocol {}",
                            env!("CARGO_PKG_VERSION"),
                            disiscraft::version::PROTOCOL
                        ));
                    });
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CANVAS).inner_margin(18))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if compact {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong("DisIsCraft");
                            ui.selectable_value(&mut self.setup, false, "ภาพรวม");
                            ui.selectable_value(&mut self.setup, true, "เชื่อมต่อ");
                        });
                    }
                    if !self.setup {
                        theme::skyline(ui);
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
                                            .fill(theme::MINT),
                                        )
                                        .clicked()
                                    {
                                        self.setup = true;
                                    }
                                },
                            );
                        });
                        theme::metrics(ui, counts);
                        ui.add_space(8.0);
                        theme::card().show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.heading("เซสชันบอท");
                            if self.sessions.is_empty() {
                                ui.label("ยังไม่มีบอท กด “เพิ่มบอท” เพื่อเชื่อมต่อเซิร์ฟเวอร์แรก");
                            }
                            self.sessions.retain_mut(|session| {
                                ui.separator();
                                !session.row(ui)
                            });
                        });
                        return;
                    }
                    theme::card().show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.heading("เชื่อมต่อเซิร์ฟเวอร์");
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
                                    ) {
                                        Ok(session) => {
                                            self.login_error.clear();
                                            self.sessions.push(session);
                                            self.setup = false;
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
            Ok(Box::new(Dashboard::new(runtime)))
        }),
    )
}
