use crate::inventory_ui::{BagSnapshot, SlotItem};
use eframe::egui;
use ghast_client::{Account, Behavior, Client, GameVersion, SessionEnd, TickContext};
use std::sync::mpsc;
use tokio::{runtime::Runtime, sync::oneshot};

type Reading = (i32, i32, i32, i32, i32);
struct Reporter {
    driver: crate::control::Driver,
    combat: tokio::sync::watch::Receiver<(bool, bool)>,
    command: tokio::sync::watch::Receiver<Option<(String, u64)>>,
    chat_in: tokio::sync::mpsc::UnboundedReceiver<String>,
    chat_out: mpsc::SyncSender<String>,
    capture_chat: std::sync::Arc<std::sync::atomic::AtomicBool>,
    bag: tokio::sync::watch::Sender<BagSnapshot>,
    readings: tokio::sync::watch::Sender<Option<Reading>>,
    events: mpsc::Sender<String>,
    ui: egui::Context,
}

fn build_slot_item(inv: &ghast_inventory::Inventory, stack: &ghast_inventory::Stack) -> SlotItem {
    let v = inv.version();
    let name = stack
        .item_name(v)
        .map(str::to_string)
        .unwrap_or_else(|| format!("item_{}", stack.id()));
    let custom_name = stack
        .custom_name(v)
        .map(|t| t.to_plain())
        .unwrap_or_default();
    let max_damage = stack.max_damage(v).unwrap_or(0);
    let damage = if max_damage > 0 {
        stack.damage_value(v)
    } else {
        0
    };
    SlotItem {
        id: stack.id(),
        count: stack.count(),
        name,
        custom_name,
        damage,
        max_damage,
    }
}

fn snapshot_inventory(inv: &ghast_inventory::Inventory) -> BagSnapshot {
    let slot_count = inv.slot_count();
    let slots = (0..slot_count)
        .map(|i| inv.slot(i).map(|s| build_slot_item(inv, s)))
        .collect();
    let (window_title, window_kind) = match inv.window() {
        Some(w) => (Some(w.title().to_string()), Some(w.kind())),
        None => (None, None),
    };
    BagSnapshot {
        slot_count,
        container_len: inv.container_len(),
        window_title,
        window_kind,
        slots,
        cursor: inv.cursor().map(|s| build_slot_item(inv, s)),
        selected_hotbar: inv.selected(),
        pending: inv.pending(),
        resyncing: inv.resyncing(),
    }
}

impl Reporter {
    fn report(&self, message: String) {
        let _ = self.events.send(message);
        self.ui.request_repaint();
    }
}

impl Behavior for Reporter {
    fn interests(&self) -> ghast_client::Interests {
        if self.combat.borrow().0 {
            ghast_client::Interests::CHAT | ghast_client::Interests::ENTITIES
        } else {
            ghast_client::Interests::CHAT
        }
    }
    fn start(&mut self, ctx: &mut TickContext<'_>) {
        let snap = snapshot_inventory(ctx.inventory());
        self.bag.send_replace(snap);
        self.report("เข้าเกมแล้ว".into());
    }
    fn tick(&mut self, ctx: &mut TickContext<'_>) {
        while let Ok(line) = self.chat_in.try_recv() {
            let clean: String = line.trim().chars().take(256).collect();
            if !clean.is_empty() {
                ctx.chat(clean);
            }
        }
        if self.capture_chat.load(std::sync::atomic::Ordering::Relaxed) && !ctx.events().chat.is_empty() {
            let mut got = false;
            for msg in &ctx.events().chat {
                let plain = msg.plain();
                let trimmed = plain.trim();
                if !trimmed.is_empty() {
                    let _ = self.chat_out.try_send(trimmed.chars().take(2048).collect());
                    got = true;
                }
            }
            if got {
                self.ui.request_repaint();
            }
        }
        self.driver.tick(ctx);
        let ev = &ctx.events().inventory;
        if ctx.tick() % 5 == 0
            || ev.player_changed
            || ev.window_changed
            || ev.cursor_changed
            || ev.opened.is_some()
            || ev.closed
            || !ev.clicks.is_empty()
        {
            let bag = snapshot_inventory(ctx.inventory());
            if self.bag.send_if_modified(|old| {
                if *old == bag {
                    false
                } else {
                    *old = bag;
                    true
                }
            }) {
                self.ui.request_repaint();
            }
        }
        if ctx.tick() % 20 != 0 {
            return;
        }
        if let Some((cmd, seconds)) = &*self.command.borrow() {
            if ctx.tick() > 0 && ctx.tick() % (20 * seconds.max(&1)) == 0 {
                ctx.chat(cmd.clone());
            }
        }
        let (attack, protect) = *self.combat.borrow();
        if attack {
            let inv = ctx.inventory();
            let worn = protect
                && inv.held().is_some_and(|s| {
                    s.max_damage(inv.version())
                        .is_some_and(|max| max - s.damage_value(inv.version()) <= 5)
                });
            if !worn {
                if let Some(hit) = ctx.target_entity() {
                    let mob = ctx
                        .entities()
                        .and_then(|entities| entities.get(hit.id))
                        .is_some_and(|e| !e.is_player() && e.health().is_some_and(|hp| hp > 0.));
                    if mob {
                        ctx.attack(hit.id);
                    }
                }
            }
        }
        let p = ctx.pose().pos;
        let h = ctx.health();
        let value = (
            h.health.round() as i32,
            h.food,
            p.x.floor() as i32,
            p.y.floor() as i32,
            p.z.floor() as i32,
        );
        if self.readings.send_if_modified(|old| {
            if *old == Some(value) {
                false
            } else {
                *old = Some(value);
                true
            }
        }) {
            self.ui.request_repaint();
        }
    }
}

pub struct Session {
    pub version: u16,
    selected: tokio::sync::watch::Receiver<u16>,
    pub reconnect: bool,
    last_disconnect: Option<crate::diagnostics::Diagnosis>,
    online_since: Option<std::time::Instant>,
    attempts: u8,
    retry_at: Option<std::time::Instant>,
    input: mpsc::SyncSender<crate::control::Input>,
    chat_tx: tokio::sync::mpsc::UnboundedSender<String>,
    chat_rx: mpsc::Receiver<String>,
    chat_log: std::collections::VecDeque<String>,
    pub keep_chat: bool,
    capture_chat: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub chat_limit: usize,
    chat_draft: String,
    login_pass: String,
    auto_login: bool,
    sent_auto_login: bool,
    script: String,
    feedback: String,
    combat: tokio::sync::watch::Sender<(bool, bool)>,
    bag: tokio::sync::watch::Receiver<BagSnapshot>,
    command: tokio::sync::watch::Sender<Option<(String, u64)>>,
    drag_origin: Option<(i16, bool)>,
    inv_feedback: String,
    draft: String,
    seconds: u64,
    pub player: String,
    pub address: String,
    readings: tokio::sync::watch::Receiver<Option<Reading>>,
    restart: bool,
    stop: Option<oneshot::Sender<()>>,
    events: mpsc::Receiver<String>,
    status: String,
    ended: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    Stay,
    Remove,
    Control,
    Inventory,
}

impl Session {
    pub fn control_action(&self, command: &str) -> bool {
        use crate::control::{Action, Input};
        if self.metric() != 1 || *self.selected.borrow() == 774 { return false; }
        let input = match command {
            "stop" => Input::Stop,
            "use" => Input::Run(vec![Action::Use]),
            other => match crate::control::movement(other) {
                Some(c) => Input::Run(vec![Action::Move(c)]),
                None => return false,
            },
        };
        self.input.try_send(input).is_ok()
    }

    pub fn trim_chat(&mut self) {
        self.capture_chat.store(self.keep_chat, std::sync::atomic::Ordering::Relaxed);
        self.chat_limit = self.chat_limit.clamp(1, 500);
        if !self.keep_chat { self.chat_log.clear(); }
        while self.chat_log.len() > self.chat_limit { self.chat_log.pop_front(); }
    }
    pub fn send_chat(&mut self, text: &str) -> Result<(), String> {
        if self.metric() != 1 {
            return Err("รอบอทเข้าเกมก่อนส่งข้อความ".into());
        }
        let clean: String = text.trim().chars().take(256).collect();
        if clean.is_empty() {
            return Err("กรอกข้อความหรือคำสั่งก่อนส่ง".into());
        }
        self.chat_tx
            .send(clean.clone())
            .map_err(|_| "ส่งคำสั่งแชตไม่สำเร็จ (เซสชันปิดแล้ว)".to_string())?;
        self.push_chat_line(format!("[คุณ] {clean}"));
        Ok(())
    }

    fn push_chat_line(&mut self, line: String) {
        if !self.keep_chat { return; }
        self.chat_log.push_back(line.chars().take(2048).collect());
        while self.chat_log.len() > self.chat_limit.clamp(1, 500) {
            self.chat_log.pop_front();
        }
    }

    fn chat_panel(&mut self, ui: &mut egui::Ui, p: &crate::theme::Palette) {
        if !self.keep_chat {
            ui.label("ไม่ได้เก็บข้อความเซิร์ฟเวอร์ เปิดได้ใน ‘การเก็บข้อความเซิร์ฟเวอร์’");
        }
        use crate::theme;
        let online = self.metric() == 1;
        theme::inner_card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("แชต & ล็อกอินเซิร์ฟเวอร์ (/login)")
                        .strong()
                        .size(14.5),
                );
                if !self.chat_log.is_empty() {
                    theme::pill(
                        ui,
                        format!("{} ข้อความ", self.chat_log.len()),
                        p.sky,
                        p.surface,
                        Some(p.border_soft),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !self.chat_log.is_empty() && ui.small_button("ล้างแชต").clicked() {
                        self.chat_log.clear();
                    }
                });
            });

            // Live Server Chat Feed
            egui::Frame::new()
                .fill(p.input_bg)
                .stroke(egui::Stroke::new(1.0_f32, p.border_soft))
                .corner_radius(8)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt(("chat-feed", &self.address, &self.player))
                        .max_height(110.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.chat_log.is_empty() {
                                ui.label(
                                    egui::RichText::new(
                                        "ข้อความจากเซิร์ฟเวอร์ (เช่น ให้พิมพ์ /login) จะแสดงที่นี่",
                                    )
                                    .size(12.0)
                                    .color(p.muted),
                                );
                            }
                            for line in &self.chat_log {
                                let color = if line.starts_with("[คุณ]") {
                                    p.mint
                                } else {
                                    p.text
                                };
                                ui.label(egui::RichText::new(line).size(12.5).color(color));
                            }
                        });
                });

            ui.add_space(4.0);
            // Instant Chat / Command Input
            ui.horizontal_wrapped(|ui| {
                let edit = ui.add_enabled(
                    online,
                    egui::TextEdit::singleline(&mut self.chat_draft)
                        .hint_text("พิมพ์แชต หรือ /login รหัสผ่าน (กด Enter เพื่อส่ง)")
                        .desired_width((ui.available_width() - 120.0).max(160.0)),
                );
                let enter_pressed =
                    edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let send_clicked = ui
                    .add_enabled(
                        online && !self.chat_draft.trim().is_empty(),
                        egui::Button::new(
                            egui::RichText::new("ส่งแชต").color(p.accent_ink).strong(),
                        )
                        .fill(p.accent),
                    )
                    .clicked();
                if (enter_pressed || send_clicked) && !self.chat_draft.trim().is_empty() {
                    let msg = std::mem::take(&mut self.chat_draft);
                    match self.send_chat(&msg) {
                        Ok(()) => self.feedback = "ส่งข้อความ/คำสั่งแล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
            });

            ui.add_space(4.0);
            // Quick /login & /register bar
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("รหัสล็อกอิน:").size(12.5).color(p.muted));
                ui.add(
                    egui::TextEdit::singleline(&mut self.login_pass)
                        .password(true)
                        .hint_text("รหัสผ่านหรือ /login ...")
                        .desired_width(150.0),
                );
                let has_pass = !self.login_pass.trim().is_empty();
                if ui
                    .add_enabled(online && has_pass, egui::Button::new("ส่ง /login"))
                    .clicked()
                {
                    let raw = self.login_pass.trim().to_string();
                    let cmd = if raw.starts_with('/') {
                        raw
                    } else {
                        format!("/login {raw}")
                    };
                    match self.send_chat(&cmd) {
                        Ok(()) => self.feedback = "ส่งคำสั่ง /login แล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
                if ui
                    .add_enabled(online && has_pass && !self.login_pass.trim().starts_with('/'), egui::Button::new("ส่ง /register"))
                    .clicked()
                {
                    let pass = self.login_pass.trim().to_string();
                    let cmd = format!("/register {pass} {pass}");
                    match self.send_chat(&cmd) {
                        Ok(()) => self.feedback = "ส่งคำสั่ง /register แล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
                ui.checkbox(&mut self.auto_login, "ส่ง /login อัตโนมัติเมื่อเข้าเกม");
            });
        });
    }

    pub fn manual(&mut self, ui: &mut egui::Ui, p: &crate::theme::Palette) {
        use crate::theme;
        use crate::control::{Action, Input};
        ui.horizontal_wrapped(|ui| {
            let online = self.metric() == 1;
            theme::status_dot(ui, if online { p.mint } else { p.gold }, online);
            ui.label(egui::RichText::new(&self.player).strong().size(17.0));
            theme::pill(
                ui,
                crate::legacy::label(*self.selected.borrow()),
                p.violet,
                p.surface_alt,
                Some(p.border),
            );
            theme::pill(ui, &self.address, p.muted, p.surface_alt, Some(p.border));
            if !online {
                theme::pill(ui, "รอบอทเข้าเกม", p.gold, p.surface_alt, Some(p.border));
            }
        });
        ui.add_space(6.0);
        self.chat_panel(ui, p);

        if *self.selected.borrow() == 774 {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("รุ่น 1.21.11 รองรับการเข้าเกม ส่งแชต และ /login ส่วน D-Pad และกระเป๋าใช้กับ 26.2–26.4.1")
                    .size(12.0)
                    .color(p.muted),
            );
            if !self.feedback.is_empty() {
                ui.colored_label(p.mint, &self.feedback);
            }
            return;
        }
        if self.metric() != 1 {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("บอทยังไม่ได้เข้าสู่โลกในเกม รอสถานะ “เข้าเกมแล้ว” เพื่อใช้งานปุ่มควบคุม")
                    .color(p.muted),
            );
            return;
        }
        ui.add_space(8.0);
        let mut input = None;
        let wide = ui.available_width() >= 560.0;
        let controls_panel = |ui: &mut egui::Ui, input: &mut Option<Input>| {
            theme::inner_card(p).show(ui, |ui| {
                ui.label(egui::RichText::new("การเคลื่อนไหว (D-Pad)").strong().size(14.0));
                ui.add_space(4.0);
                let btn_size = egui::vec2(74.0, 34.0);
                ui.horizontal(|ui| {
                    ui.add_space(84.0);
                    if ui.add_sized(btn_size, egui::Button::new("▲ เดินหน้า")).clicked() {
                        *input = crate::control::movement("forward")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add_sized(btn_size, egui::Button::new("◄ ซ้าย")).clicked() {
                        *input = crate::control::movement("left")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                    if ui
                        .add_sized(
                            btn_size,
                            egui::Button::new(egui::RichText::new("● กระโดด").color(p.accent_ink).strong())
                                .fill(p.accent),
                        )
                        .clicked()
                    {
                        *input = crate::control::movement("jump")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                    if ui.add_sized(btn_size, egui::Button::new("ขวา ►")).clicked() {
                        *input = crate::control::movement("right")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(84.0);
                    if ui.add_sized(btn_size, egui::Button::new("▼ ถอย")).clicked() {
                        *input = crate::control::movement("back")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
            });
        };
        let hotbar_panel = |ui: &mut egui::Ui, input: &mut Option<Input>| {
            theme::inner_card(p).show(ui, |ui| {
                ui.label(egui::RichText::new("ช่องลัด (Hotbar 1–9)").strong().size(14.0));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for n in 0..9 {
                        if ui
                            .add_sized(egui::vec2(34.0, 34.0), egui::Button::new((n + 1).to_string()))
                            .clicked()
                        {
                            *input = Some(Input::Run(vec![Action::Slot(n)]));
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, "ใช้ของในมือ", p).clicked() {
                        *input = Some(Input::Run(vec![Action::Use]));
                    }
                    if theme::danger_button(ui, "หยุดเคลื่อนไหว / ชุดคำสั่ง", p).clicked() {
                        *input = Some(Input::Stop);
                    }
                });
            });
        };
        if wide {
            ui.columns(2, |cols| {
                controls_panel(&mut cols[0], &mut input);
                hotbar_panel(&mut cols[1], &mut input);
            });
        } else {
            controls_panel(ui, &mut input);
            ui.add_space(6.0);
            hotbar_panel(ui, &mut input);
        }

        ui.add_space(8.0);
        ui.collapsing("ชุดคำสั่งอัตโนมัติ (Script Sequence)", |ui| {
            ui.label(
                egui::RichText::new(
                    "ใส่ 1 คำสั่งต่อบรรทัด (สูงสุด 32 ขั้นตอน) หรือกดแทรกตัวอย่างด้านล่าง:",
                )
                .color(p.muted)
                .size(12.5),
            );
            ui.horizontal_wrapped(|ui| {
                for (chip, snippet) in [
                    ("+ slot 1", "slot 1"),
                    ("+ move forward", "move forward"),
                    ("+ wait 2", "wait 2"),
                    ("+ use", "use"),
                    ("+ say /home", "say /home"),
                    ("+ close", "close"),
                ] {
                    if ui.small_button(chip).clicked() {
                        if !self.script.is_empty() && !self.script.ends_with('\n') {
                            self.script.push('\n');
                        }
                        self.script.push_str(snippet);
                    }
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.script)
                    .desired_rows(4)
                    .desired_width(ui.available_width())
                    .hint_text("slot 1\nwait 2\nmove forward\nuse"),
            );
            ui.horizontal_wrapped(|ui| {
                if theme::primary_button(ui, "เรียกใช้ชุดคำสั่ง", p).clicked() {
                    match crate::control::parse(&self.script) {
                        Ok(actions) => input = Some(Input::Run(actions)),
                        Err(e) => self.feedback = e,
                    }
                }
                if ui.button("ล้างข้อความ").clicked() {
                    self.script.clear();
                }
            });
        });
        if let Some(msg) = input {
            self.feedback = if self.input.try_send(msg).is_ok() {
                "ส่งคำสั่งแล้ว".into()
            } else {
                "ยังส่งไม่ได้ ลองอีกครั้ง".into()
            };
        }
        if !self.feedback.is_empty() {
            let color = if self.feedback == "ส่งคำสั่งแล้ว" {
                p.mint
            } else {
                p.gold
            };
            ui.add_space(4.0);
            ui.colored_label(color, &self.feedback);
        }
    }

    pub fn tools(&mut self, ui: &mut egui::Ui, inventory: bool, p: &crate::theme::Palette) {
        use crate::theme;
        if *self.selected.borrow() == 774 {
            ui.horizontal_wrapped(|ui| {
                theme::status_dot(ui, if self.metric() == 1 { p.mint } else { p.muted }, false);
                ui.label(egui::RichText::new(&self.player).strong().size(16.0));
                theme::pill(ui, "1.21.11", p.violet, p.surface_alt, Some(p.border));
                ui.label(
                    egui::RichText::new("เครื่องมือในเกมรองรับ 26.2, 26.4 และ 26.4.1").color(p.muted),
                );
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let online = self.metric() == 1;
            theme::status_dot(ui, if online { p.mint } else { p.gold }, online);
            ui.label(egui::RichText::new(&self.player).strong().size(17.0));
            theme::pill(ui, &self.address, p.muted, p.surface_alt, Some(p.border));
        });
        if self.metric() != 1 {
            ui.label(egui::RichText::new("รอบอทเข้าเกมก่อนใช้งาน").color(p.muted));
            return;
        }
        ui.add_space(6.0);
        if inventory {
            let snap = self.bag.borrow().clone();
            let readings = *self.readings.borrow();
            crate::inventory_ui::render_minecraft_inventory(
                ui,
                p,
                &self.player,
                &snap,
                readings,
                &mut self.drag_origin,
                &self.input,
                &mut self.inv_feedback,
            );
        } else {
            theme::inner_card(p).show(ui, |ui| {
                ui.label(egui::RichText::new("ระบบต่อสู้อัตโนมัติ").strong().size(14.0));
                let (mut attack, mut protect) = *self.combat.borrow();
                let changed = ui.checkbox(&mut attack, "โจมตีม็อบที่อยู่ตรงเป้า").changed();
                if ui
                    .checkbox(
                        &mut protect,
                        "พักการโจมตีเมื่ออุปกรณ์ในมือเหลือความทนทาน <= 5",
                    )
                    .changed()
                    || changed
                {
                    self.combat.send_replace((attack, protect));
                }
            });
            ui.add_space(6.0);
            theme::inner_card(p).show(ui, |ui| {
                ui.label(egui::RichText::new("ส่งข้อความหรือคำสั่งตามรอบ").strong().size(14.0));
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft)
                            .hint_text("เช่น /sell all หรือข้อความแชต")
                            .desired_width(240.0),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.seconds)
                            .range(1..=86400)
                            .suffix(" วินาที"),
                    );
                    if ui
                        .add_enabled(
                            !self.draft.trim().is_empty() && self.draft.chars().count() <= 256,
                            egui::Button::new(
                                egui::RichText::new("เริ่มส่งตามรอบ")
                                    .color(p.accent_ink)
                                    .strong(),
                            )
                            .fill(p.accent),
                        )
                        .clicked()
                    {
                        self.command
                            .send_replace(Some((self.draft.trim().into(), self.seconds)));
                    }
                });
                let active = self.command.borrow().clone();
                if let Some((cmd, sec)) = active {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        theme::status_dot(ui, p.mint, true);
                        theme::pill(
                            ui,
                            format!("กำลังทำงาน: {cmd} · ทุก {sec} วินาที"),
                            p.mint,
                            p.surface,
                            Some(p.border),
                        );
                        if theme::danger_button(ui, "ปิดคำสั่ง", p).clicked() {
                            self.command.send_replace(None);
                        }
                    });
                }
            });
        }
    }
    pub fn backup_profile(&self, secrets: bool) -> serde_json::Value {
        let mut value = serde_json::json!({"address": self.address, "player": self.player, "version": self.version,
            "reconnect": self.reconnect, "keep_chat": self.keep_chat, "chat_limit": self.chat_limit});
        if secrets && !self.login_pass.is_empty() {
            value["login"] = serde_json::json!(self.login_pass);
            value["auto_login"] = serde_json::json!(self.auto_login);
        }
        value
    }
    pub fn apply_profile(&mut self, profile: crate::profiles::Profile) {
        self.reconnect = profile.reconnect;
        self.keep_chat = profile.keep_chat;
        self.chat_limit = profile.chat_limit;
        self.login_pass = profile.login.unwrap_or_default();
        self.auto_login = profile.auto_login;
        self.trim_chat();
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn saved(address: String, player: String, version: u16) -> Self {
        let (_, selected) = tokio::sync::watch::channel(version);
        let (input, _) = mpsc::sync_channel(8);
        let (chat_tx, _) = tokio::sync::mpsc::unbounded_channel();
        let (_, chat_rx) = mpsc::channel();
        let (combat, _) = tokio::sync::watch::channel((false, true));
        let (_, bag) = tokio::sync::watch::channel(BagSnapshot::default());
        let (command, _) = tokio::sync::watch::channel(None);
        let (_, events) = mpsc::channel();
        let (_, readings) = tokio::sync::watch::channel(None);
        Self {
            address,
            version,
            selected,
            player,
            events,
            bag,
            combat,
            input,
            chat_tx,
            chat_rx,
            chat_log: Default::default(),
            capture_chat: Default::default(),
            keep_chat: false,
            chat_limit: 120,
            chat_draft: String::new(),
            login_pass: String::new(),
            auto_login: false,
            sent_auto_login: false,
            script: String::new(),
            feedback: String::new(),
            command,
            drag_origin: None,
            inv_feedback: String::new(),
            draft: String::new(),
            seconds: 60,
            readings,
            stop: None,
            restart: false,
            reconnect: false,
            last_disconnect: None,
            online_since: None,
            attempts: 0,
            retry_at: None,
            ended: true,
            status: "ออฟไลน์".into(),
        }
    }
    pub fn active(&self, player: &str, address: &str) -> bool {
        !self.ended
            && self.player.eq_ignore_ascii_case(player)
            && self.address.eq_ignore_ascii_case(address)
    }

    pub fn connect(
        runtime: &Runtime,
        ui: egui::Context,
        address: String,
        player: String,
        version: u16,
    ) -> Result<Self, String> {
        if player.is_empty()
            || player.len() > 16
            || !player
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err("ชื่อผู้เล่นต้องยาว 1–16 ตัว ใช้ A–Z, a–z, 0–9 หรือ _".into());
        }
        let target = address.parse().map_err(|e| format!("ที่อยู่ไม่ถูกต้อง: {e}"))?;
        let account = Account::offline(&player).map_err(|e| e.to_string())?;
        let (active, selected) = tokio::sync::watch::channel(version);
        let endpoint = address.clone();
        let name = player.clone();
        let (input, manual) = mpsc::sync_channel(32);
        let (chat_tx, chat_in) = tokio::sync::mpsc::unbounded_channel();
        let (chat_out, chat_rx) = mpsc::sync_channel(64);
        let (combat, rules) = tokio::sync::watch::channel((false, true));
        let (inventory, bag) = tokio::sync::watch::channel(BagSnapshot::default());
        let (command, automation) = tokio::sync::watch::channel(None);
        let (metrics, readings) = tokio::sync::watch::channel(None);
        let (stop, cancel) = oneshot::channel();
        let (tx, events) = mpsc::channel();
        let mut legacy_chat_in = Some(chat_in);
        let legacy_chat_out = chat_out.clone();
        let capture_chat = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let capture_worker = capture_chat.clone();
        runtime.spawn(async move {
            let (dummy_tx, dummy_rx) = tokio::sync::mpsc::unbounded_channel();
            let reporter_chat_in = if version == 774 {
                dummy_rx
            } else {
                legacy_chat_in.take().unwrap_or(dummy_rx)
            };
            drop(dummy_tx);
            let mut reporter = Reporter {
                events: tx,
                readings: metrics,
                command: automation,
                chat_in: reporter_chat_in,
                chat_out,
                capture_chat: capture_worker.clone(),
                bag: inventory,
                combat: rules,
                driver: crate::control::Driver::new(manual),
                ui: ui.clone(),
            };
            let mut chosen = version;
            let work = async {
                if let Err(message) = crate::pacing::admit(&endpoint).await {
                    return message.into();
                }
                if chosen == 0 {
                    let mut options = ghast_client::status::StatusOptions::default();
                    options.ping = false;
                    options.timeout = std::time::Duration::from_secs(5);
                    chosen = match ghast_client::status::status_with(
                        &target,
                        &ghast_client::connect::Connector::new(),
                        &options,
                    )
                    .await
                    {
                        Ok(s) => match s.protocol {
                            Some(p @ (774 | 776 | 778 | 779)) => p as u16,
                            Some(p) => {
                                return format!("Auto พบโปรโตคอล {p} ที่ยังไม่รองรับ กรุณาเลือกรุ่นด้วยตัวเอง")
                            }
                            None => 779,
                        },
                        Err(_) => 779,
                    };
                }
                let mut retried = false;
                loop {
                    active.send_replace(chosen);
                    let reason = if chosen == 774 {
                        let events = reporter.events.clone();
                        let repaint = ui.clone();
                        let chat_out = legacy_chat_out.clone();
                        let capture = capture_worker.clone();
                        let rx = legacy_chat_in
                            .take()
                            .unwrap_or_else(|| std::mem::replace(&mut reporter.chat_in, tokio::sync::mpsc::unbounded_channel().1));
                        match crate::legacy::run(
                            &endpoint,
                            &name,
                            rx,
                            move || {
                                let _ = events.send("เข้าเกมแล้ว".into());
                                repaint.request_repaint();
                            },
                            move |line| {
                                if capture.load(std::sync::atomic::Ordering::Relaxed) { let _ = chat_out.try_send(line.chars().take(2048).collect()); }
                            },
                        )
                        .await
                        {
                            Err(e) => e.to_string(),
                            Ok(()) => "สิ้นสุดการเชื่อมต่อ".into(),
                        }
                    } else {
                        let protocol = match chosen {
                            776 => GameVersion::V26_2,
                            778 => GameVersion::V26_4,
                            779 => GameVersion::V26_4_1,
                            _ => return "รุ่นที่เลือกยังไม่รองรับ".into(),
                        };
                        let client = Client::new(target.clone(), protocol, account.clone());
                        match client.run(&mut reporter).await {
                            Ok(SessionEnd::Shutdown) => "หยุดแล้ว".into(),
                            Ok(SessionEnd::Kicked { reason, .. }) => format!("เซิร์ฟเวอร์เตะ: {reason}"),
                            Ok(end) => format!("จบการเชื่อมต่อ: {end:?}"),
                            Err(e) => e.to_string(),
                        }
                    };
                    if version != 0 || retried || crate::pacing::refused(&reason) {
                        return reason;
                    }
                    let Some(next) =
                        crate::legacy::requested_protocol(&reason).filter(|p| *p != chosen)
                    else {
                        return reason;
                    };
                    reporter.report(format!(
                        "เซิร์ฟเวอร์ขอ {} กำลังรอเชื่อมต่อใหม่…",
                        crate::legacy::label(next)
                    ));
                    if let Err(message) = crate::pacing::admit(&endpoint).await {
                        return message.into();
                    }
                    chosen = next;
                    retried = true;
                }
            };
            let reason = tokio::select! { _=cancel=>"หยุดแล้ว".into(), reason=work=>reason };
            if crate::pacing::refused(&reason) {
                crate::pacing::pause(&endpoint);
                reporter.report(crate::pacing::NOTICE.into());
            } else {
                reporter.report(reason);
            }
            drop(reporter);
            ui.request_repaint();
        });
        Ok(Self {
            player,
            address,
            version,
            selected,
            readings,
            restart: false,
            reconnect: false,
            last_disconnect: None,
            online_since: None,
            attempts: 0,
            retry_at: None,
            bag,
            combat,
            input,
            chat_tx,
            chat_rx,
            chat_log: Default::default(),
            capture_chat,
            keep_chat: false,
            chat_limit: 120,
            chat_draft: String::new(),
            login_pass: String::new(),
            auto_login: false,
            sent_auto_login: false,
            script: String::new(),
            feedback: String::new(),
            command,
            drag_origin: None,
            inv_feedback: String::new(),
            draft: String::new(),
            seconds: 60,
            stop: Some(stop),
            events,
            status: "กำลังเข้าสู่ระบบ…".into(),
            ended: false,
        })
    }

    pub fn set_auto_login(&mut self, pass_or_cmd: String) {
        let trimmed = pass_or_cmd.trim().to_string();
        if !trimmed.is_empty() {
            self.login_pass = trimmed;
            self.auto_login = true;
            self.sent_auto_login = false;
        }
    }

    pub fn refresh(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        self.trim_chat();
        while let Ok(line) = self.chat_rx.try_recv() {
            self.push_chat_line(line);
        }
        let finished = loop {
            match self.events.try_recv() {
                Ok(message) => {
                    if message == crate::pacing::NOTICE {
                        self.reconnect = false;
                        self.restart = false;
                        self.retry_at = None;
                    }
                    if message == "เข้าเกมแล้ว" && self.online_since.is_none() {
                        self.online_since = Some(std::time::Instant::now());
                    }
                    self.status = message;
                }
                Err(mpsc::TryRecvError::Empty) => break false,
                Err(mpsc::TryRecvError::Disconnected) => break true,
            }
        };
        if !finished && self.status == "เข้าเกมแล้ว" {
            if self.online_since.is_some_and(|at| at.elapsed() >= std::time::Duration::from_secs(60)) {
                self.attempts = 0;
            }
            if self.auto_login && !self.sent_auto_login {
                let raw = self.login_pass.trim().to_string();
                if !raw.is_empty() {
                    let cmd = if raw.starts_with('/') {
                        raw
                    } else {
                        format!("/login {raw}")
                    };
                    let _ = self.send_chat(&cmd);
                    self.sent_auto_login = true;
                }
            }
        }
        if finished && !self.ended {
            let mut reason = self.status.clone();
            let secret = self.login_pass.trim();
            if !secret.is_empty() {
                reason = reason.replace(secret, "[ซ่อนข้อมูลเข้าระบบ]");
                if secret.starts_with('/') {
                    if let Some(password) = secret.split_whitespace().nth(1) {
                        reason = reason.replace(password, "[ซ่อนรหัสผ่าน]");
                    }
                }
            }
            let diagnosis = crate::diagnostics::diagnose(&reason);
            self.status = format!("{} · {}", diagnosis.label, diagnosis.detail);
            let can_retry = diagnosis.retry;
            self.last_disconnect = Some(diagnosis);
            self.online_since = None;
            if !self.restart && self.reconnect {
                if can_retry && self.attempts < crate::diagnostics::MAX_RETRIES {
                    let jitter = self.player.bytes().fold(0u64, |a,b| a + b as u64) % 4;
                    let delay = crate::diagnostics::delay(self.attempts) + std::time::Duration::from_secs(jitter);
                    self.retry_at = Some(std::time::Instant::now() + delay);
                    ctx.request_repaint_after(delay);
                } else {
                    self.retry_at = None;
                    self.reconnect = false;
                    self.status.push_str(if can_retry { " · หยุดลองหลังครบ 6 ครั้ง" } else { " · หยุดต่ออัตโนมัติ กรุณาตรวจสอบก่อนกดเริ่มใหม่" });
                }
            }
        }
        self.ended = finished;
        if finished {
            self.stop.take();
            if self
                .retry_at
                .is_some_and(|at| std::time::Instant::now() >= at)
            {
                self.retry_at = None;
                self.attempts += 1;
                self.start_attempt(runtime, ctx);
                return;
            }
            if self.restart {
                self.start(runtime, ctx);
            }
        }
    }

    pub fn start(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        if !self.ended { return; }
        self.attempts = 0;
        self.retry_at = None;
        self.start_attempt(runtime, ctx);
    }
    fn start_attempt(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        if !self.ended {
            return;
        }
        self.restart = false;
        match Self::connect(
            runtime,
            ctx.clone(),
            self.address.clone(),
            self.player.clone(),
            self.version,
        ) {
            Ok(mut session) => {
                session.reconnect = self.reconnect;
                session.attempts = self.attempts;
                session.last_disconnect = self.last_disconnect.take();
                session.login_pass = std::mem::take(&mut self.login_pass);
                session.auto_login = self.auto_login;
                session.chat_log = std::mem::take(&mut self.chat_log);
                session.keep_chat = self.keep_chat;
                session.chat_limit = self.chat_limit;
                session.trim_chat();
                *self = session;
            }
            Err(reason) => self.status = reason,
        }
    }
    pub fn restart(&mut self) {
        self.stop();
        self.restart = true;
    }
    pub fn stop(&mut self) {
        self.retry_at = None;
        self.reconnect = false;
        self.attempts = 0;
        self.restart = false;
        if let Some(cancel) = self.stop.take() {
            let _ = cancel.send(());
            self.status = "กำลังหยุด…".into();
        } else {
            self.status = "หยุดแล้ว".into();
        }
    }
    pub fn metric(&self) -> usize {
        if self.retry_at.is_some() {
            2
        } else if self.ended {
            3
        } else if self.status == "เข้าเกมแล้ว" {
            1
        } else {
            2
        }
    }

    pub fn row(
        &mut self,
        ui: &mut egui::Ui,
        runtime: &Runtime,
        p: &crate::theme::Palette,
        scene: usize,
    ) -> RowAction {
        use crate::theme;
        let finished = self.ended;
        let metric = self.metric();
        let dot_color = match metric {
            1 => p.mint,
            2 => p.gold,
            _ => p.muted,
        };
        let mut action = RowAction::Stay;
        let row_id = ui.make_persistent_id(("bot-row", &self.address, &self.player));
        let hover_anim = ui
            .ctx()
            .animate_bool_with_time(row_id, metric == 1, 0.25);
        let row_border = theme::mix(p.border_soft, p.accent, hover_anim * 0.4);
        egui::Frame::new()
            .fill(theme::alpha(p.surface_alt, 220))
            .stroke(egui::Stroke::new(1.0_f32, row_border))
            .corner_radius(11)
            .inner_margin(egui::Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    // Bot avatar + Name + Version
                    theme::bot_avatar(ui, &self.player, scene, metric == 1);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&self.player).strong().size(14.5));
                        ui.label(
                            egui::RichText::new(crate::legacy::label(*self.selected.borrow()))
                                .size(11.0)
                                .color(p.muted),
                        );
                    });

                    ui.add_space(6.0);
                    // Status pill
                    let status_label = if self.status == "เข้าเกมแล้ว" {
                        "ออนไลน์"
                    } else {
                        self.status.as_str()
                    };
                    egui::Frame::new()
                        .fill(theme::mix(p.surface, dot_color, 0.14))
                        .stroke(egui::Stroke::new(1.0_f32, theme::mix(p.border, dot_color, 0.45)))
                        .corner_radius(16)
                        .inner_margin(egui::Margin::symmetric(9, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                theme::status_dot(ui, dot_color, metric == 1);
                                ui.label(
                                    egui::RichText::new(status_label)
                                        .size(12.0)
                                        .strong()
                                        .color(dot_color),
                                );
                            });
                        });
                    if self.retry_at.is_some() {
                        let remaining = self.retry_at.unwrap().saturating_duration_since(std::time::Instant::now()).as_secs();
                        theme::pill(ui, format!("ต่อใหม่ใน {remaining}s · {}/6", self.attempts + 1), p.gold, p.surface, Some(p.border));
                        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                    }

                    // Health / Food bars + XYZ
                    let (hp, food, xyz) = match (*self.readings.borrow(), finished) {
                        (Some((hp, food, x, y, z)), false) => {
                            (Some(hp), Some(food), format!("{x} {y} {z}"))
                        }
                        _ => (None, None, "—".into()),
                    };

                    ui.add_space(8.0);
                    let gauge = |ui: &mut egui::Ui, label: &str, val: Option<i32>, color: egui::Color32| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(match val {
                                    Some(v) => format!("{label} {v}"),
                                    None => format!("{label} -"),
                                })
                                .size(11.5)
                                .color(color),
                            );
                            let (bar_r, _) = ui.allocate_exact_size(
                                egui::vec2(68.0, 4.5),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(bar_r, 2.5, p.surface);
                            if let Some(v) = val {
                                let ratio = (v as f32 / 20.0).clamp(0.0, 1.0);
                                let fill_r = egui::Rect::from_min_max(
                                    bar_r.min,
                                    egui::pos2(bar_r.left() + bar_r.width() * ratio, bar_r.bottom()),
                                );
                                ui.painter().rect_filled(fill_r, 2.5, color);
                            }
                        });
                    };
                    gauge(ui, "เลือด", hp, p.coral);
                    gauge(ui, "อาหาร", food, p.gold);
                    ui.label(
                        egui::RichText::new(format!("พิกัด {xyz}"))
                            .size(12.0)
                            .color(p.muted),
                    );

                    // Action controls on the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if finished {
                            if theme::danger_button(ui, "นำออก", p).clicked() {
                                action = RowAction::Remove;
                            }
                            if theme::primary_button(ui, "เริ่ม", p).clicked() {
                                self.start(runtime, ui.ctx());
                            }
                        } else {
                            if ui
                                .add_enabled(self.stop.is_some(), egui::Button::new("เริ่มใหม่"))
                                .clicked()
                            {
                                self.restart();
                            }
                            if ui
                                .add_enabled(
                                    self.stop.is_some() || self.retry_at.is_some(),
                                    egui::Button::new(egui::RichText::new("หยุด").color(p.coral)),
                                )
                                .clicked()
                            {
                                self.stop();
                            }
                            if metric == 1 && ui.button("ควบคุม").clicked() {
                                action = RowAction::Control;
                            }
                            if metric == 1 && ui.button("กระเป๋า").clicked() {
                                action = RowAction::Inventory;
                            }
                        }
                        if ui.checkbox(&mut self.reconnect, "ต่อใหม่อัตโนมัติ").changed() {
                            self.attempts = 0;
                            if !self.reconnect {
                                self.retry_at = None;
                            }
                        }
                    });
                });
            });
        if let Some(reason) = &self.last_disconnect {
            ui.push_id(("disconnect", &self.address, &self.player), |ui| {
                ui.collapsing(format!("เหตุผลล่าสุด: {}", reason.label), |ui| {
                    ui.label(&reason.detail);
                    if self.retry_at.is_none() && self.ended { ui.label(&self.status); }
                });
            });
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Duration,
    };

    #[test]
    fn retry_stops_for_terminal_reasons_and_limits_and_can_be_cancelled() {
        let runtime = Runtime::new().unwrap();
        let ctx = egui::Context::default();
        let create = |reason: &str, attempts| {
            let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
            s.ended = false; s.status = reason.into(); s.reconnect = true; s.attempts = attempts;
            s
        };
        let mut network = create("Connection reset by peer", 0);
        network.refresh(&runtime, &ctx);
        let retry_at = network.retry_at.expect("transient failure schedules retry");
        network.refresh(&runtime, &ctx);
        assert_eq!(network.retry_at, Some(retry_at));
        network.stop(); assert!(network.retry_at.is_none()); assert!(!network.reconnect);
        for reason in ["You are banned", "Incorrect password", "Not whitelisted", crate::pacing::NOTICE] {
            let mut s = create(reason, 0); s.refresh(&runtime, &ctx);
            assert!(s.retry_at.is_none(), "{reason}"); assert!(!s.reconnect);
        }
        let mut exhausted = create("Connection reset", crate::diagnostics::MAX_RETRIES);
        exhausted.refresh(&runtime, &ctx); assert!(exhausted.retry_at.is_none()); assert!(!exhausted.reconnect);
        assert!(exhausted.status.contains("6"));
    }
    #[test]
    fn brief_success_does_not_reset_retry_budget_and_password_is_redacted() {
        let runtime = Runtime::new().unwrap(); let ctx = egui::Context::default();
        let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        let (tx,rx) = mpsc::channel(); s.events=rx; s.ended=false; s.attempts=4;
        s.status="เข้าเกมแล้ว".into(); s.online_since=Some(std::time::Instant::now());
        s.refresh(&runtime,&ctx); assert_eq!(s.attempts,4);
        s.online_since=Some(std::time::Instant::now()-std::time::Duration::from_secs(61));
        s.refresh(&runtime,&ctx); assert_eq!(s.attempts,0);
        s.login_pass="/login supersecret".into();
        tx.send("Incorrect password: supersecret".into()).unwrap(); drop(tx);
        s.refresh(&runtime,&ctx); assert!(!s.status.contains("supersecret"));
        assert!(!s.last_disconnect.as_ref().unwrap().detail.contains("supersecret"));
    }
    #[test]
    fn chat_retention_is_opt_in_bounded_and_cleared() {
        let mut s=Session::saved("test:25565".into(),"Bot".into(),779);
        s.push_chat_line("discard".into());
        assert!(s.chat_log.is_empty());
        s.keep_chat=true;
        s.chat_limit=2;
        for n in 0..3 { s.push_chat_line(n.to_string()); }
        assert_eq!(s.chat_log.iter().cloned().collect::<Vec<_>>(), vec!["1","2"]);
        s.push_chat_line("ก".repeat(3000));
        assert_eq!(s.chat_log.back().unwrap().chars().count(),2048);
        s.keep_chat=false;
        s.trim_chat();
        assert!(s.chat_log.is_empty());
        assert!(!s.capture_chat.load(std::sync::atomic::Ordering::Relaxed));
    }

    #[test]
    fn offline_hello_uses_selected_version_and_reports_server_refusal() {
        for (version, encoded) in [(779, 0x8b), (776, 0x88)] {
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
                &runtime,
                egui::Context::default(),
                address,
                "Bot".into(),
                version,
            )
            .unwrap();
            let result = session.events.recv_timeout(Duration::from_secs(8)).unwrap();
            assert!(result.contains("mock refusal"), "{result}");
            server.join().unwrap();
        }
    }
}
