use super::*;
use eframe::egui;
impl Session {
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
                if ui
                    .checkbox(&mut self.auto_login, "ส่ง /login อัตโนมัติเมื่อเข้าเกม")
                    .changed()
                {
                    self.auto_login_due = false;
                }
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
                disiscraft::version::label(*self.selected.borrow()),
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
        if self.dispatched > 0 {
            theme::hint(
                ui,
                format!(
                    "ส่งแชตและคำสั่งออก {} ครั้งในเซสชันนี้ · ตรวจผลจากข้อความเซิร์ฟเวอร์",
                    self.dispatched
                ),
                p,
            );
        }
        if !self.feedback.is_empty() {
            let color = if self.feedback.starts_with("เข้าคิว") {
                p.sky
            } else {
                p.gold
            };
            ui.add(egui::Label::new(egui::RichText::new(&self.feedback).color(color)).wrap());
        }

        if (763..=774).contains(&*self.selected.borrow()) {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "รุ่นนี้รองรับการเข้าเกม ส่งแชต และ /login ส่วน D-Pad และกระเป๋าใช้กับ 26.2–26.4.1",
                )
                .size(12.0)
                .color(p.muted),
            );
            return;
        }
        if self.metric() != 1 {
            ui.add_space(4.0);
            theme::hint(
                ui,
                match self.state {
                    BotState::Connecting | BotState::Reconnecting => {
                        "กำลังเชื่อมต่อ ปุ่มควบคุมจะพร้อมเมื่อบอทเข้าเกม"
                    }
                    BotState::Stopping => "กำลังหยุดบอท รอจนปิดการเชื่อมต่อก่อนเริ่มใหม่",
                    _ => "บอทออฟไลน์ เปิดรายละเอียดในแดชบอร์ดเพื่อตรวจเหตุผล แล้วกดเริ่มบอท",
                },
                p,
            );
            return;
        }
        ui.add_space(8.0);
        let mut input = None;
        let wide = ui.available_width() >= 680.0;
        let touch = crate::mobile::remote(ui.ctx()) && ui.ctx().screen_rect().width() < 810.;
        let controls_panel = |ui: &mut egui::Ui, input: &mut Option<Input>| {
            theme::inner_card(p).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                theme::section(ui, theme::NavIcon::Manual, "การเคลื่อนไหว", p);
                ui.add_space(4.0);
                let key_width = ((ui.available_width() - 20.) / 3.).clamp(50., 88.);
                ui.spacing_mut().button_padding.x = 3.;
                let btn_size = egui::vec2(key_width, if touch { 44. } else { 35. });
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
                        let w = if touch {
                            44.
                        } else {
                            ((ui.available_width() - 32.) / 9.).clamp(21., 44.).floor()
                        };
                        for n in 0..9 {
                            if ui
                                .add_sized(
                                    egui::vec2(w, if touch { 44. } else { 34. }),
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
            ui.ctx().request_repaint();
            self.feedback = match self.commands.action(msg) {
                Ok(()) => "เข้าคิวคำสั่งแล้ว".into(),
                Err(error) => error.into(),
            };
        }
    }

    pub fn tools(&mut self, ui: &mut egui::Ui, inventory: bool, p: &crate::theme::Palette) {
        use crate::theme;
        if (763..=774).contains(&*self.selected.borrow()) {
            ui.horizontal_wrapped(|ui| {
                theme::status_dot(ui, if self.metric() == 1 { p.mint } else { p.muted }, false);
                ui.label(egui::RichText::new(&self.player).strong().size(16.0));
                theme::pill(
                    ui,
                    disiscraft::version::label(*self.selected.borrow()),
                    p.violet,
                    p.surface_alt,
                    Some(p.border),
                );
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
                crate::inventory_ui::InventoryView {
                    player_name: &format!("{}  ·  {}", self.player, self.address),
                    snap: &snap,
                    readings,
                },
                &mut drag,
                &self.commands.actions,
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
    pub fn row(
        &mut self,
        ui: &mut egui::Ui,
        runtime: &Handle,
        wake: &Wake,
        p: &crate::theme::Palette,
        scene: usize,
        selection: &mut crate::fleet::Selection,
    ) -> RowAction {
        use crate::theme;
        use egui::{vec2, Align2, FontId, RichText};
        let metric = self.metric();
        let (tint, label) = match metric {
            1 => (p.mint, "ออนไลน์"),
            2 if self.retry_at.is_some() => (p.gold, "รอต่อใหม่"),
            2 => (p.sky, "กำลังเชื่อมต่อ"),
            _ => (p.muted, "ออฟไลน์"),
        };
        let mut action = RowAction::Stay;
        let width = ui.available_width();
        let wide = width >= 960.;
        let key = (self.address.clone(), self.player.clone());
        let mut marked = selection.marked.contains(&key);
        let expanded = selection.details.as_ref() == Some(&key);
        let readings = if self.state.idle() {
            None
        } else {
            *self.readings.borrow()
        };
        let player = self.player.clone();
        let version = *self.selected.borrow();
        let mut identity = |ui: &mut egui::Ui| {
            if ui
                .checkbox(&mut marked, "")
                .on_hover_text("เลือกบอทนี้")
                .changed()
            {
                if marked {
                    selection.marked.insert(key.clone());
                } else {
                    selection.marked.remove(&key);
                }
            }
            if width >= 480. {
                theme::bot_avatar(ui, &player, scene, metric == 1);
            }
            let cell_width = (width - 148.).clamp(110., 166.);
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
                format!("Java  {}", disiscraft::version::label(version)),
                FontId::proportional(12.),
                p.muted,
            );
            resp.on_hover_text(&player);
            theme::pill(ui, label, tint, theme::mix(p.surface, tint, 0.105), None);
        };
        let stats = |ui: &mut egui::Ui| {
            if let Some((hp, food, x, y, z)) = readings {
                for (label, v, color) in [
                    ("HP", hp, if hp <= 6 { p.coral } else { p.mint }),
                    ("อาหาร", food, if food <= 6 { p.gold } else { p.sky }),
                ] {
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
            if width >= 680. {
                stats(ui);
            }
            if !wide {
                ui.end_row();
            } else {
                let buttons = if metric == 1 { 366. } else { 256. };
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
            if self.state.idle() && self.retry_at.is_none() {
                if theme::primary_button(ui, "เริ่มบอท", p).clicked() {
                    self.start(runtime, wake);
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
            if ui
                .button(if expanded {
                    "ซ่อนข้อมูล"
                } else {
                    "ข้อมูล"
                })
                .clicked()
            {
                selection.details = if expanded { None } else { Some(key.clone()) };
            }
            ui.menu_button("ตัวเลือก", |ui| {
                if ui.checkbox(&mut self.reconnect, "ต่อใหม่อัตโนมัติ").changed()
                {
                    self.attempts = 0;
                    if !self.reconnect {
                        self.retry_at = None;
                        if self.state == BotState::Reconnecting {
                            self.state = BotState::Stopped;
                        }
                    }
                }
                if self.state.idle() {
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
        if selection.details.as_ref() == Some(&key) {
            theme::inner_card(p).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    egui::RichText::new(format!("{}  ·  {}", self.player, self.address)).strong(),
                );
                ui.horizontal_wrapped(|ui| {
                    theme::pill(ui, label, tint, p.surface, None);
                    let uptime = self
                        .online_since
                        .filter(|_| metric == 1)
                        .map(|since| {
                            ui.ctx()
                                .request_repaint_after(std::time::Duration::from_secs(1));
                            let n = since.elapsed().as_secs();
                            format!("{:02}:{:02}:{:02}", n / 3600, (n / 60) % 60, n % 60)
                        })
                        .unwrap_or_else(|| "—".into());
                    ui.label(format!("เวลาออนไลน์  {uptime}"));
                });
                if readings.is_some() {
                    ui.horizontal_wrapped(stats);
                } else {
                    theme::hint(ui, "HP และอาหารจะแสดงเมื่อได้รับข้อมูลจากเกม", p);
                }
                if let Some(reason) = &self.last_disconnect {
                    ui.colored_label(p.gold, format!("เหตุผลล่าสุด  ·  {}", reason.label));
                    ui.label(&reason.detail);
                } else {
                    theme::hint(ui, "ยังไม่มีประวัติการหลุด", p);
                }
            });
        }
        action
    }
}
