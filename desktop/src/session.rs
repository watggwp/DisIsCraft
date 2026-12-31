pub(crate) mod auth;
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
    chat_in: tokio::sync::mpsc::Receiver<String>,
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
        model: ghast_inventory::ItemLook::new(stack, v)
            .model()
            .filter(|m| m.len() <= 128),
        custom_name,
        damage,
        max_damage,
    }
}

pub(crate) fn snapshot_inventory(inv: &ghast_inventory::Inventory) -> BagSnapshot {
    let slot_count = inv.slot_count();
    let slots = (0..slot_count)
        .map(|i| inv.slot(i).map(|s| build_slot_item(inv, s)))
        .collect();
    let (window_title, window_kind) = match inv.window() {
        Some(w) => (Some(w.title().to_string()), Some(w.kind())),
        None => (None, None),
    };
    BagSnapshot {
        screen: crate::server_menu::Screen {
            window: inv.window().map(|w| w.id()),
            ..Default::default()
        },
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
        use ghast_client::Interests;
        let common = Interests::CHAT | Interests::DIALOGS;
        if self.combat.borrow().0 {
            common | Interests::ENTITIES
        } else {
            // Track crosshair targets from spawn, even with auto-attack off.
            common | Interests::ENTITY_TRACKING
        }
    }
    fn start(&mut self, ctx: &mut TickContext<'_>) {
        let snap = snapshot_inventory(ctx.inventory());
        self.bag.send_replace(snap);
        self.report("เข้าเกมแล้ว".into());
    }
    fn after_tick(&mut self, view: &ghast_client::TickView<'_>) {
        self.driver
            .report
            .after_tick(view.tick(), view.outbound(), &mut self.driver.screen);
    }
    fn tick(&mut self, ctx: &mut TickContext<'_>) {
        if ctx.tick() % 5 == 0 {
            if let Ok(line) = self.chat_in.try_recv() {
                ctx.chat(line);
            }
        }
        if self.capture_chat.load(std::sync::atomic::Ordering::Relaxed)
            && !ctx.events().chat.is_empty()
        {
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
            || self.driver.screen != self.bag.borrow().screen
            || ev.player_changed
            || ev.window_changed
            || ev.cursor_changed
            || ev.opened.is_some()
            || ev.closed
            || !ev.clicks.is_empty()
        {
            let mut bag = snapshot_inventory(ctx.inventory());
            bag.screen = self.driver.screen.clone();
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum StopIntent {
    Stop,
    Restart,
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
    chat_tx: tokio::sync::mpsc::Sender<String>,
    chat_rx: mpsc::Receiver<String>,
    chat_log: std::collections::VecDeque<String>,
    pub keep_chat: bool,
    capture_chat: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub chat_limit: usize,

    redaction: auth::Redaction,
    login_pass: String,
    auto_login: bool,
    sent_auto_login: bool,
    feedback: String,
    combat: tokio::sync::watch::Sender<(bool, bool)>,
    bag: tokio::sync::watch::Receiver<BagSnapshot>,
    command: tokio::sync::watch::Sender<Option<(String, u64)>>,
    inv_feedback: String,
    inv_notice: u64,

    pub player: String,
    pub address: String,
    readings: tokio::sync::watch::Receiver<Option<Reading>>,
    intent: Option<StopIntent>,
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
        if self.metric() != 1 || *self.selected.borrow() == 774 {
            return false;
        }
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
        self.capture_chat
            .store(self.keep_chat, std::sync::atomic::Ordering::Relaxed);
        self.chat_limit = self.chat_limit.clamp(1, 500);
        if !self.keep_chat {
            self.chat_log.clear();
        }
        while self.chat_log.len() > self.chat_limit {
            self.chat_log.pop_front();
        }
    }
    fn push_chat_line(&mut self, line: String) {
        if !self.keep_chat {
            return;
        }
        let line = self.redaction.filter(&line, &self.login_pass);
        self.chat_log.push_back(line.chars().take(2048).collect());
        while self.chat_log.len() > self.chat_limit.clamp(1, 500) {
            self.chat_log.pop_front();
        }
    }

    fn chat_panel(&mut self, ui: &mut egui::Ui, p: &crate::theme::Palette) {
        use crate::theme;
        let online = self.metric() == 1;
        theme::inner_card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("แชตและล็อกอิน").strong().size(14.5));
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
                    if !self.chat_log.is_empty() && ui.small_button("ล้างแชต").clicked()
                    {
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
                                    egui::RichText::new(if self.keep_chat {
                                        "ข้อความจากเซิร์ฟเวอร์จะแสดงที่นี่"
                                    } else {
                                        "เปิดประวัติได้ที่ “เก็บแชตเซิร์ฟเวอร์”"
                                    })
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
            // Unsent input is local to this display, even when two tabs control the same bot.
            let chat_id = egui::Id::new(("chat-draft", &self.address, &self.player));
            let mut chat_draft = ui
                .data(|data| data.get_temp::<String>(chat_id))
                .unwrap_or_default();
            let masked = auth::is_auth(&chat_draft);
            ui.horizontal_wrapped(|ui| {
                let edit = ui.add_enabled(
                    online,
                    egui::TextEdit::singleline(&mut chat_draft)
                        .char_limit(256)
                        .password(masked)
                        .margin(egui::Margin::symmetric(10, 8))
                        .hint_text(egui::RichText::new("พิมพ์ข้อความหรือคำสั่ง").color(p.muted))
                        .desired_width((ui.available_width() - 103.0).max(110.0)),
                );
                let enter_pressed =
                    edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let send_clicked = ui
                    .add_enabled(
                        online && !chat_draft.trim().is_empty(),
                        egui::Button::new(
                            egui::RichText::new("ส่งแชต").color(p.accent_ink).strong(),
                        )
                        .fill(p.accent),
                    )
                    .clicked();
                if (enter_pressed || send_clicked) && !chat_draft.trim().is_empty() {
                    let msg = std::mem::take(&mut chat_draft);
                    match self.send_from_display(&msg, crate::mobile::remote(ui.ctx())) {
                        Ok(()) => self.feedback = "เข้าคิวส่งข้อความแล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
            });

            ui.add_space(4.0);
            ui.data_mut(|data| data.insert_temp(chat_id, chat_draft));
            // The password field belongs to the desktop owner only.
            if crate::mobile::remote(ui.ctx()) {
                return;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("รหัสล็อกอิน:").size(12.5).color(p.muted));
                ui.add(
                    egui::TextEdit::singleline(&mut self.login_pass)
                        .char_limit(256)
                        .password(true)
                        .margin(egui::Margin::symmetric(10, 8))
                        .hint_text(egui::RichText::new("รหัสผ่านหรือ /login …").color(p.muted))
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
                    match self.send_auth(&cmd) {
                        Ok(()) => self.feedback = "เข้าคิว /login แล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
                if ui
                    .add_enabled(
                        online && has_pass && !self.login_pass.trim().starts_with('/'),
                        egui::Button::new("ส่ง /register"),
                    )
                    .clicked()
                {
                    let pass = self.login_pass.trim().to_string();
                    let cmd = format!("/register {pass} {pass}");
                    match self.send_auth(&cmd) {
                        Ok(()) => self.feedback = "เข้าคิว /register แล้ว".into(),
                        Err(e) => self.feedback = e,
                    }
                }
                ui.checkbox(&mut self.auto_login, "ส่ง /login อัตโนมัติเมื่อเข้าเกม");
            });
        });
    }

    pub fn manual(&mut self, ui: &mut egui::Ui, p: &crate::theme::Palette) {
        use crate::control::{Action, Input};
        use crate::theme;
        ui.horizontal_wrapped(|ui| {
            let online = self.metric() == 1;
            theme::status_dot(ui, if online { p.mint } else { p.muted }, false);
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
        let wide = ui.available_width() >= 680.0;
        let controls_panel = |ui: &mut egui::Ui, input: &mut Option<Input>| {
            theme::inner_card(p).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                theme::section(ui, theme::NavIcon::Manual, "การเคลื่อนไหว", p);
                ui.add_space(4.0);
                let key_width = ((ui.available_width() - 20.) / 3.).clamp(50., 88.);
                ui.spacing_mut().button_padding.x = 3.;
                let btn_size = egui::vec2(key_width, 35.0);
                ui.horizontal(|ui| {
                    ui.add_space(key_width + 10.0);
                    if ui
                        .add_sized(btn_size, egui::Button::new("เดินหน้า"))
                        .clicked()
                    {
                        *input = crate::control::movement("forward")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add_sized(btn_size, egui::Button::new("ซ้าย")).clicked() {
                        *input = crate::control::movement("left")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                    if ui
                        .add_sized(
                            btn_size,
                            egui::Button::new(
                                egui::RichText::new("กระโดด").color(p.accent_ink).strong(),
                            )
                            .fill(p.accent),
                        )
                        .clicked()
                    {
                        *input = crate::control::movement("jump")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                    if ui.add_sized(btn_size, egui::Button::new("ขวา")).clicked() {
                        *input = crate::control::movement("right")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(key_width + 10.0);
                    if ui.add_sized(btn_size, egui::Button::new("ถอย")).clicked() {
                        *input = crate::control::movement("back")
                            .map(|c| Input::Run(vec![Action::Move(c)]));
                    }
                });
            });
        };
        let hotbar_panel =
            |ui: &mut egui::Ui, input: &mut Option<Input>| {
                theme::inner_card(p).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    theme::section(ui, theme::NavIcon::Bag, "ช่องลัด", p);
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let held = self.bag.borrow().selected_hotbar;
                        ui.spacing_mut().item_spacing.x = 4.;
                        ui.spacing_mut().button_padding.x = 2.;
                        let w = ((ui.available_width() - 32.) / 9.).clamp(21., 44.).floor();
                        for n in 0..9 {
                            if ui
                                .add_sized(
                                    egui::vec2(w, 34.0),
                                    egui::Button::new(
                                        egui::RichText::new((n + 1).to_string())
                                            .color(if n == held { p.accent_ink } else { p.text }),
                                    )
                                    .fill(if n == held {
                                        p.accent
                                    } else {
                                        p.surface_alt
                                    }),
                                )
                                .clicked()
                            {
                                *input = Some(Input::Run(vec![Action::Slot(n)]));
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::primary_button(ui, "ใช้ของในมือ", p).clicked()
                        {
                            *input = Some(Input::Run(vec![Action::Use]));
                        }
                        if theme::danger_button(ui, "หยุดเคลื่อนไหว / ชุดคำสั่ง", p).clicked()
                        {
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
        let key = egui::Id::new(("script-draft", &self.address, &self.player));
        let mut script = ui
            .data_mut(|data| data.remove_temp::<String>(key))
            .unwrap_or_default();
        ui.collapsing(
            "ชุดคำสั่งอัตโนมัติ",
            |ui| {
                ui.label(
                    egui::RichText::new("พิมพ์บรรทัดละหนึ่งคำสั่งได้สูงสุด 32 ขั้นตอน หรือกดเพิ่มจากตัวอย่าง")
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
                            if !script.is_empty() && !script.ends_with('\n') {
                                script.push('\n');
                            }
                            script.push_str(snippet);
                        }
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut script)
                        .char_limit(8448)
                        .desired_rows(4)
                        .desired_width(ui.available_width())
                        .hint_text("slot 1\nwait 2\nmove forward\nuse"),
                );
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, "เรียกใช้ชุดคำสั่ง", p).clicked()
                    {
                        match crate::control::parse(&script) {
                            Ok(actions) => input = Some(Input::Run(actions)),
                            Err(e) => self.feedback = e,
                        }
                    }
                    if ui.button("ล้างข้อความ").clicked() {
                        script.clear();
                    }
                });
            },
        );
        ui.data_mut(|data| data.insert_temp(key, script));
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
        if !inventory || self.metric() != 1 {
            ui.horizontal_wrapped(|ui| {
                let online = self.metric() == 1;
                theme::status_dot(ui, if online { p.mint } else { p.gold }, online);
                ui.label(egui::RichText::new(&self.player).strong().size(17.0));
                theme::pill(ui, &self.address, p.muted, p.surface_alt, Some(p.border));
            });
        }
        if self.metric() != 1 {
            theme::hint(
                ui,
                format!("{}  ·  เครื่องมือพร้อมใช้งานเมื่อเข้าเกมแล้ว", self.status),
                p,
            );
            return;
        }
        ui.add_space(6.0);
        if inventory {
            let snap = self.bag.borrow().clone();
            // Pointer gestures belong to one display and one open container.
            let drag_id = ui.id().with(("inventory-drag", snap.screen.generation));
            let mut drag = ui.data(|data| data.get_temp::<(i16, bool)>(drag_id));
            if self.inv_notice != snap.screen.notice.0 {
                self.inv_notice = snap.screen.notice.0;
                self.inv_feedback = snap.screen.notice.1.into();
            }
            let readings = *self.readings.borrow();
            crate::inventory_ui::render_minecraft_inventory(
                ui,
                p,
                &format!("{}  ·  {}", self.player, self.address),
                &snap,
                readings,
                &mut drag,
                &self.input,
                &mut self.inv_feedback,
            );
            ui.data_mut(|data| match drag {
                Some(value) => data.insert_temp(drag_id, value),
                None => data.remove::<(i16, bool)>(drag_id),
            });
        } else {
            theme::pair(
                ui,
                self,
                |s, ui| {
                    theme::inner_card(p).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        theme::section(ui, theme::NavIcon::Auto, "การต่อสู้อัตโนมัติ", p);
                        let (mut attack, mut protect) = *s.combat.borrow();
                        let changed = ui.checkbox(&mut attack, "โจมตีม็อบที่อยู่ตรงเป้า").changed();
                        if ui
                            .checkbox(&mut protect, "พักเมื่อความทนทานของอุปกรณ์เหลือ 5 หรือน้อยกว่า")
                            .changed()
                            || changed
                        {
                            s.combat.send_replace((attack, protect));
                        }
                    });
                },
                |s, ui| {
                    theme::inner_card(p).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        theme::section(ui, theme::NavIcon::Log, "ส่งข้อความหรือคำสั่งตามรอบ", p);
                        let draft_id = egui::Id::new(("command-draft", &s.address, &s.player));
                        let (mut draft, mut seconds) = ui
                            .data(|data| data.get_temp::<(String, u64)>(draft_id))
                            .unwrap_or_else(|| (String::new(), 60));
                        let masked = auth::is_auth(&draft);
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut draft)
                                    .char_limit(256)
                                    .password(masked)
                                    .margin(egui::Margin::symmetric(10, 8))
                                    .hint_text(
                                        egui::RichText::new("เช่น /sell all หรือข้อความแชต")
                                            .color(p.muted),
                                    )
                                    .desired_width(ui.available_width()),
                            );
                            ui.add(
                                egui::DragValue::new(&mut seconds)
                                    .range(1..=86400)
                                    .suffix(" วินาที"),
                            );
                            if ui
                                .add_enabled(
                                    !auth::is_auth(&draft)
                                        && !draft.trim().is_empty()
                                        && draft.chars().count() <= 256,
                                    egui::Button::new(
                                        egui::RichText::new("เริ่มส่งตามรอบ")
                                            .color(p.accent_ink)
                                            .strong(),
                                    )
                                    .fill(p.accent),
                                )
                                .clicked()
                            {
                                s.command.send_replace(Some((draft.trim().into(), seconds)));
                            }
                        });
                        ui.data_mut(|data| data.insert_temp(draft_id, (draft, seconds)));
                        if ui
                            .data(|data| data.get_temp::<(String, u64)>(draft_id))
                            .is_some_and(|(v, _)| auth::is_auth(&v))
                        {
                            ui.label("ใช้ช่องล็อกอินที่เครื่องหลักเพื่อส่งคำสั่งนี้ครั้งเดียว");
                        }
                        let active = s.command.borrow().clone();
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
                                if theme::danger_button(ui, "ปิดคำสั่ง", p).clicked()
                                {
                                    s.command.send_replace(None);
                                }
                            });
                        }
                    });
                },
            );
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
        let (chat_tx, _) = tokio::sync::mpsc::channel(16);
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

            redaction: Default::default(),
            login_pass: String::new(),
            auto_login: false,
            sent_auto_login: false,
            feedback: String::new(),
            command,
            inv_feedback: String::new(),
            inv_notice: 0,

            readings,
            stop: None,
            intent: None,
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
        let (chat_tx, chat_in) = tokio::sync::mpsc::channel(16);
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
            let (dummy_tx, dummy_rx) = tokio::sync::mpsc::channel(16);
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
                        let rx = legacy_chat_in.take().unwrap_or_else(|| {
                            std::mem::replace(
                                &mut reporter.chat_in,
                                tokio::sync::mpsc::channel(16).1,
                            )
                        });
                        match crate::legacy::run(
                            &endpoint,
                            &name,
                            rx,
                            move || {
                                let _ = events.send("เข้าเกมแล้ว".into());
                                repaint.request_repaint();
                            },
                            move |line| {
                                if capture.load(std::sync::atomic::Ordering::Relaxed) {
                                    let _ = chat_out.try_send(line.chars().take(2048).collect());
                                }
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
                            Ok(SessionEnd::Kicked { reason, .. }) => {
                                format!("เซิร์ฟเวอร์เตะ: {reason}")
                            }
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
            intent: None,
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

            redaction: Default::default(),
            login_pass: String::new(),
            auto_login: false,
            sent_auto_login: false,
            feedback: String::new(),
            command,
            inv_feedback: String::new(),
            inv_notice: 0,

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
                        self.intent = Some(StopIntent::Stop);
                        self.retry_at = None;
                    }
                    if message == "เข้าเกมแล้ว" && self.online_since.is_none()
                    {
                        self.online_since = Some(std::time::Instant::now());
                    }
                    self.status = if message == "เข้าเกมแล้ว"
                        || message == "หยุดแล้ว"
                        || message == crate::pacing::NOTICE
                    {
                        message
                    } else {
                        self.redaction.filter(&message, &self.login_pass)
                    };
                }
                Err(mpsc::TryRecvError::Empty) => break false,
                Err(mpsc::TryRecvError::Disconnected) => break true,
            }
        };
        if !finished && self.intent.is_none() && self.status == "เข้าเกมแล้ว"
        {
            if self
                .online_since
                .is_some_and(|at| at.elapsed() >= std::time::Duration::from_secs(60))
            {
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
                    match self.send_auth(&cmd) {
                        Ok(()) => self.sent_auto_login = true,
                        Err(message) => self.feedback = message,
                    }
                }
            }
        }
        if finished && !self.ended {
            let reason = self.redaction.filter(&self.status, &self.login_pass);
            let diagnosis = crate::diagnostics::diagnose(&reason);
            self.status = format!("{} · {}", diagnosis.label, diagnosis.detail);
            let can_retry = diagnosis.retry;
            self.last_disconnect = Some(diagnosis);
            self.online_since = None;
            // A terminal server response may race a restart request.
            if self.intent == Some(StopIntent::Restart) && !can_retry && reason != "หยุดแล้ว"
            {
                self.intent = Some(StopIntent::Stop);
            }
            if self.intent.is_none() && self.reconnect {
                if can_retry && self.attempts < crate::diagnostics::MAX_RETRIES {
                    let jitter = self.player.bytes().fold(0u64, |a, b| a + b as u64) % 4;
                    let delay = crate::diagnostics::delay(self.attempts)
                        + std::time::Duration::from_secs(jitter);
                    self.retry_at = Some(std::time::Instant::now() + delay);
                    ctx.request_repaint_after(delay);
                } else {
                    self.retry_at = None;
                    self.status.push_str(if can_retry {
                        " · หยุดลองหลังครบ 6 ครั้ง"
                    } else {
                        " · หยุดต่ออัตโนมัติ กรุณาตรวจสอบก่อนกดเริ่มใหม่"
                    });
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
            if self.intent.take() == Some(StopIntent::Restart) {
                self.start(runtime, ctx);
            }
        }
    }

    pub fn start(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        if !self.ended {
            return;
        }
        self.attempts = 0;
        self.retry_at = None;
        self.start_attempt(runtime, ctx);
    }
    fn start_attempt(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        if !self.ended {
            return;
        }
        self.intent = None;
        match Self::connect(
            runtime,
            crate::mobile::host(ctx),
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
        self.request_stop(StopIntent::Restart);
    }
    pub fn stop(&mut self) {
        self.request_stop(StopIntent::Stop);
    }
    fn request_stop(&mut self, intent: StopIntent) {
        self.retry_at = None;
        self.attempts = 0;
        self.intent = Some(intent);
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

    #[cfg(test)]
    pub(crate) fn sample_chat(&mut self) -> tokio::sync::mpsc::Receiver<String> {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        self.chat_tx = tx;
        rx
    }

    #[cfg(test)]
    pub(crate) fn sample_online(&mut self) {
        self.status = "เข้าเกมแล้ว".into();
        self.ended = false;
        self.readings = tokio::sync::watch::channel(Some((20, 15, 123, 70, 400))).1;
        self.bag = tokio::sync::watch::channel(BagSnapshot {
            slots: vec![None; 46],
            slot_count: 46,
            ..Default::default()
        })
        .1;
    }
    pub fn row(
        &mut self,
        ui: &mut egui::Ui,
        runtime: &Runtime,
        p: &crate::theme::Palette,
        scene: usize,
    ) -> RowAction {
        use crate::theme;
        use egui::{vec2, Align2, FontId, RichText};
        let metric = self.metric();
        let (tint, label) = match metric {
            1 => (p.mint, "ออนไลน์"),
            2 if self.retry_at.is_some() => (p.gold, "รอต่อใหม่"),
            2 => (p.gold, "กำลังเชื่อมต่อ"),
            _ => (p.muted, "ออฟไลน์"),
        };
        let mut action = RowAction::Stay;
        let width = ui.available_width();
        let wide = width >= 900.;
        let readings = if self.ended {
            None
        } else {
            *self.readings.borrow()
        };
        let player = self.player.clone();
        let version = *self.selected.borrow();
        let identity = |ui: &mut egui::Ui| {
            theme::bot_avatar(ui, &player, scene, metric == 1);
            let cell_width = (width - 151.).clamp(118., 166.);
            let (cell, resp) = ui.allocate_exact_size(vec2(cell_width, 42.), egui::Sense::hover());
            let pt = ui.painter_at(cell);
            pt.text(
                cell.left_top(),
                Align2::LEFT_TOP,
                &player,
                FontId::proportional(15.),
                p.text,
            );
            pt.text(
                cell.left_bottom(),
                Align2::LEFT_BOTTOM,
                format!("Java  {}", crate::legacy::label(version)),
                FontId::proportional(12.),
                p.muted,
            );
            resp.on_hover_text(&player);
            theme::pill(ui, label, tint, theme::mix(p.surface, tint, 0.105), None);
        };
        let stats = |ui: &mut egui::Ui| {
            if let Some((hp, food, x, y, z)) = readings {
                for (label, v, color) in [("HP", hp, p.coral), ("อาหาร", food, p.gold)] {
                    let (r, _) = ui.allocate_exact_size(vec2(60., 32.), egui::Sense::hover());
                    ui.painter().text(
                        r.left_top(),
                        Align2::LEFT_TOP,
                        format!("{label} {v}"),
                        FontId::proportional(12.),
                        color,
                    );
                    let bar =
                        egui::Rect::from_min_size(r.left_bottom() - vec2(0., 6.), vec2(60., 4.));
                    ui.painter().rect_filled(bar, 2, p.surface_alt);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(bar.min, vec2(3. * v.clamp(0, 20) as f32, 4.)),
                        2,
                        color,
                    );
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("XYZ   {x}  {y}  {z}"))
                            .size(12.)
                            .color(p.muted),
                    )
                    .wrap(),
                );
            }
        };
        ui.horizontal_wrapped(|ui| {
            identity(ui);
            if width < 630. && readings.is_some() {
                ui.end_row();
            }
            stats(ui);
            if !wide {
                ui.end_row();
            } else {
                let buttons = if metric == 1 { 278. } else { 160. };
                let remaining = ui.available_size_before_wrap().x;
                if remaining > buttons {
                    ui.add_space(remaining - buttons);
                }
            }
            ui.spacing_mut().item_spacing.x = 7.;
            if metric == 1 {
                if theme::chip(ui, true, "ควบคุม", p).clicked() {
                    action = RowAction::Control;
                }
                if ui.button("กระเป๋า").clicked() {
                    action = RowAction::Inventory;
                }
            }
            if self.ended && self.retry_at.is_none() {
                if theme::primary_button(ui, "เริ่มบอท", p).clicked() {
                    self.start(runtime, ui.ctx());
                }
            } else if ui
                .add_enabled(
                    self.stop.is_some() || self.retry_at.is_some(),
                    egui::Button::new(RichText::new("หยุด").color(p.coral)),
                )
                .clicked()
            {
                self.stop();
            }
            ui.menu_button("ตัวเลือก", |ui| {
                if ui.checkbox(&mut self.reconnect, "ต่อใหม่อัตโนมัติ").changed()
                {
                    self.attempts = 0;
                    if !self.reconnect {
                        self.retry_at = None;
                    }
                }
                if self.ended {
                    if theme::danger_button(ui, "นำออก", p).clicked() {
                        action = RowAction::Remove;
                        ui.close_menu();
                    }
                } else if ui
                    .add_enabled(self.stop.is_some(), egui::Button::new("เริ่มใหม่"))
                    .clicked()
                {
                    self.restart();
                    ui.close_menu();
                }
            });
        });

        if let Some(at) = self.retry_at {
            let remaining = at
                .saturating_duration_since(std::time::Instant::now())
                .as_secs();
            ui.colored_label(
                p.gold,
                format!("ต่อใหม่ใน {remaining} วินาที  ·  ครั้งที่ {}/6", self.attempts + 1),
            );
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.status != label
            && !matches!(self.status.as_str(), "ออฟไลน์" | "เข้าเกมแล้ว" | "หยุดแล้ว")
        {
            theme::hint(ui, &self.status, p);
        }
        if let Some(reason) = &self.last_disconnect {
            ui.collapsing(
                format!("เหตุผลล่าสุด  ·  {}", reason.label),
                |ui| {
                    ui.label(&reason.detail);
                },
            );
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
            s.ended = false;
            s.status = reason.into();
            s.reconnect = true;
            s.attempts = attempts;
            s
        };
        let mut network = create("Connection reset by peer", 0);
        network.refresh(&runtime, &ctx);
        let retry_at = network.retry_at.expect("transient failure schedules retry");
        network.refresh(&runtime, &ctx);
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
            s.refresh(&runtime, &ctx);
            assert!(s.retry_at.is_none(), "{reason}");
            assert!(s.reconnect);
        }
        let mut exhausted = create("Connection reset", crate::diagnostics::MAX_RETRIES);
        exhausted.refresh(&runtime, &ctx);
        assert!(exhausted.retry_at.is_none());
        assert!(exhausted.reconnect);
        assert!(exhausted.status.contains("6"));
    }
    #[test]
    fn restart_preserves_preference_and_stop_or_terminal_failure_wins() {
        let runtime = Runtime::new().unwrap();
        let ctx = egui::Context::default();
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
                events.send(reason.into()).unwrap();
                drop(events);
                s.refresh(&runtime, &ctx);
                assert_eq!(s.reconnect, enabled);
                assert!(s.ended && s.retry_at.is_none() && s.intent.is_none());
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
        tx.send("หยุดแล้ว".into()).unwrap();
        drop(tx);
        s.refresh(&rt, &egui::Context::default());
        assert!(!s.ended && s.stop.is_some() && s.reconnect && s.intent.is_none());
        s.stop();
    }

    #[test]
    fn brief_success_does_not_reset_retry_budget_and_password_is_redacted() {
        let runtime = Runtime::new().unwrap();
        let ctx = egui::Context::default();
        let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        let (tx, rx) = mpsc::channel();
        s.events = rx;
        s.ended = false;
        s.attempts = 4;
        s.status = "เข้าเกมแล้ว".into();
        s.online_since = Some(std::time::Instant::now());
        s.refresh(&runtime, &ctx);
        assert_eq!(s.attempts, 4);
        s.online_since = Some(std::time::Instant::now() - std::time::Duration::from_secs(61));
        s.refresh(&runtime, &ctx);
        assert_eq!(s.attempts, 0);
        s.login_pass = "/login supersecret".into();
        tx.send("Incorrect password: supersecret".into()).unwrap();
        drop(tx);
        s.refresh(&runtime, &ctx);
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
        let ctx = egui::Context::default();
        let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        s.sample_online();
        s.keep_chat = true;
        let (tx, mut wire) = tokio::sync::mpsc::channel(16);
        s.chat_tx = tx;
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
        s.refresh(&runtime, &ctx);
        s.refresh(&runtime, &ctx);
        assert_eq!(wire.try_recv().unwrap(), "/login hidden-four");
        assert!(wire.try_recv().is_err());
        s.send_chat("ordinary").unwrap();
        s.push_chat_line("[server] /register hidden-five hidden-five".into());
        s.push_chat_line("echo: hidden-one hidden-two hidden-four".into());
        assert!(s.chat_log.iter().any(|line| line.contains("ordinary")));
        assert!(s.chat_log.iter().all(|line| !line.contains("hidden-")));
        events
            .send("Incorrect password: hidden-one hidden-four".into())
            .unwrap();
        s.refresh(&runtime, &ctx);
        assert!(!s.status().contains("hidden-"));
        drop(events);
        s.refresh(&runtime, &ctx);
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
