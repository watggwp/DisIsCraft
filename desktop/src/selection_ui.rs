use super::*;

impl Dashboard {
    pub(crate) fn bot_dropdowns(&mut self, ui: &mut egui::Ui, all: bool, p: &theme::Palette) {
        let servers: std::collections::BTreeSet<_> = self
            .engine
            .sessions
            .iter()
            .map(|s| s.address.clone())
            .collect();
        if self
            .view
            .control_server
            .as_ref()
            .is_some_and(|a| !servers.contains(a))
        {
            self.view.control_server = None;
        }
        if self.view.selected_bot.as_ref().is_some_and(|(a, p)| {
            !self
                .engine
                .sessions
                .iter()
                .any(|s| &s.address == a && &s.player == p)
                || self
                    .view
                    .control_server
                    .as_ref()
                    .is_some_and(|server| server != a)
        }) {
            self.view.selected_bot = None;
        }
        theme::card(p).inner_margin(10).show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            let narrow = width < 580.;
            let field = if narrow {
                {
                    let label = ui.painter().layout_no_wrap(
                        "เซิร์ฟเวอร์".into(),
                        egui::FontId::proportional(13.),
                        p.muted,
                    );
                    (width - label.size().x - ui.spacing().item_spacing.x - 4.).max(100.)
                }
            } else {
                ((width - 320.) / 2.).clamp(130., 260.)
            };
            ui.spacing_mut().interact_size.y = 31.;
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("เซิร์ฟเวอร์").color(p.muted).size(13.));
                egui::ComboBox::from_id_salt("server-filter")
                    .width(field)
                    .truncate()
                    .selected_text(self.view.control_server.as_deref().unwrap_or("ทุกเซิร์ฟเวอร์"))
                    .show_ui(ui, |ui| {
                        ui.set_max_width(field);
                        if ui
                            .selectable_value(&mut self.view.control_server, None, "ทุกเซิร์ฟเวอร์")
                            .changed()
                        {
                            self.view.selected_bot = None;
                        }
                        for a in servers {
                            if ui
                                .selectable_value(&mut self.view.control_server, Some(a.clone()), a)
                                .changed()
                            {
                                self.view.selected_bot = None;
                            }
                        }
                    });
                if narrow {
                    ui.end_row();
                }
                ui.label(RichText::new("บอท").color(p.muted).size(13.));
                egui::ComboBox::from_id_salt("bot-filter")
                    .width(field)
                    .truncate()
                    .selected_text(
                        self.view
                            .selected_bot
                            .as_ref()
                            .map(|(_, p)| p.as_str())
                            .unwrap_or(if all {
                                "ทั้งหมด"
                            } else {
                                "เลือกบอท"
                            }),
                    )
                    .show_ui(ui, |ui| {
                        ui.set_max_width(field.max(205.));
                        if all {
                            ui.selectable_value(
                                &mut self.view.selected_bot,
                                None,
                                "ทั้งหมดในเซิร์ฟเวอร์ที่เลือก",
                            );
                        }
                        for s in self.engine.sessions.iter().filter(|s| {
                            self.view
                                .control_server
                                .as_ref()
                                .is_none_or(|a| a == &s.address)
                        }) {
                            ui.selectable_value(
                                &mut self.view.selected_bot,
                                Some((s.address.clone(), s.player.clone())),
                                format!("{} · {}", s.player, s.address),
                            );
                        }
                    });
                if narrow {
                    ui.end_row();
                }
                let label = if self.view.page == Page::Manual {
                    "เปิดกระเป๋า"
                } else {
                    "ควบคุมบอท"
                };
                if ui.button(label).clicked() {
                    self.view.page = if self.view.page == Page::Manual {
                        Page::Inventory
                    } else {
                        Page::Manual
                    };
                }
            });
        });
    }
    pub(crate) fn selected_indices(&self) -> Vec<usize> {
        self.engine
            .sessions
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                self.view
                    .control_server
                    .as_ref()
                    .is_none_or(|a| a == &s.address)
                    && self
                        .view
                        .selected_bot
                        .as_ref()
                        .is_none_or(|(a, p)| a == &s.address && p == &s.player)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn compact_manual(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        pal: &theme::Palette,
    ) {
        if self.engine.sessions.is_empty() {
            self.no_bots(ui, pal);
            return;
        }

        self.bot_dropdowns(ui, true, pal);
        let targets = self.selected_indices();
        let online = targets
            .iter()
            .filter(|&&i| self.engine.sessions[i].metric() == 1)
            .count();
        theme::card(pal).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("เลือก {} ตัว", targets.len()));
                theme::pill(
                    ui,
                    format!("ออนไลน์ {online}"),
                    pal.mint,
                    pal.surface_alt,
                    None,
                );
                if theme::primary_button(ui, "เริ่มที่เลือก", pal).clicked()
                {
                    for &i in &targets {
                        self.engine.sessions[i].start(&self.runtime, &crate::engine_wake(ctx));
                    }
                }
                if theme::danger_button(ui, "หยุดที่เลือก", pal).clicked() {
                    for &i in &targets {
                        self.engine.sessions[i].stop();
                    }
                }
            });
            if self.view.selected_bot.is_none() {
                ui.separator();
                theme::section(ui, NavIcon::Manual, "ควบคุมกลุ่ม", pal);
                ui.horizontal_wrapped(|ui| {
                    let masked = crate::session::auth::is_auth(&self.view.broadcast_chat);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.view.broadcast_chat)
                            .char_limit(256)
                            .password(masked)
                            .margin(egui::Margin::symmetric(10, 8))
                            .hint_text(RichText::new("ข้อความถึงกลุ่มที่เลือก").color(pal.muted))
                            .desired_width((ui.available_width() - 136.).max(120.)),
                    );
                    if ui
                        .add_enabled(
                            online > 0 && !self.view.broadcast_chat.trim().is_empty(),
                            egui::Button::new("ส่งข้อความ"),
                        )
                        .clicked()
                    {
                        let msg = std::mem::take(&mut self.view.broadcast_chat);
                        let sent = targets
                            .iter()
                            .filter(|&&i| {
                                self.engine.sessions[i]
                                    .send_from_display(&msg, mobile::remote(ctx))
                                    .is_ok()
                            })
                            .count();
                        self.notify(format!("เข้าคิวส่งข้อความ {sent}/{} ตัว", targets.len()));
                    }
                });
                ui.add_enabled_ui(online > 0, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (label, cmd) in [
                            ("เดินหน้า", "forward"),
                            ("ถอย", "back"),
                            ("ซ้าย", "left"),
                            ("ขวา", "right"),
                            ("กระโดด", "jump"),
                            ("ใช้ของ", "use"),
                            ("หยุดเคลื่อนไหว", "stop"),
                        ] {
                            if ui.button(label).clicked() {
                                let sent = targets
                                    .iter()
                                    .filter(|&&i| self.engine.sessions[i].control_action(cmd))
                                    .count();
                                self.notify(format!(
                                    "ส่งคำสั่งสำเร็จ {sent}/{} ตัว (ต้องออนไลน์และรองรับการควบคุม)",
                                    targets.len()
                                ));
                            }
                        }
                    });
                });
                theme::hint(ui, "เลือกบอทหนึ่งตัวเพื่อดูแชต ล็อกอิน และใช้ชุดคำสั่ง", pal);
            }
            ui.collapsing(
                "เก็บแชตเซิร์ฟเวอร์",
                |ui| {
                    ui.label("เก็บในหน่วยความจำเฉพาะบอทที่ติ๊กไว้ ปิดแล้วล้างข้อความเดิมทันที");
                    ui.horizontal_wrapped(|ui| {
                        for (label, keep) in [("เก็บของกลุ่มที่เลือก", true), ("ไม่เก็บของกลุ่มที่เลือก", false)]
                        {
                            if ui.button(label).clicked() {
                                for &i in &targets {
                                    self.engine.sessions[i].keep_chat = keep;
                                    self.engine.sessions[i].trim_chat();
                                }
                            }
                        }
                        ui.menu_button(
                            "เลือกบอทที่จะเก็บข้อความ",
                            |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(260.0)
                                    .show(ui, |ui| {
                                        for s in &mut self.engine.sessions {
                                            ui.push_id((&s.address, &s.player), |ui| {
                                                ui.checkbox(
                                                    &mut s.keep_chat,
                                                    format!("{} · {}", s.player, s.address),
                                                );
                                                if s.keep_chat {
                                                    ui.add(
                                                        egui::DragValue::new(&mut s.chat_limit)
                                                            .range(1..=500)
                                                            .suffix(" ข้อความ"),
                                                    );
                                                }
                                            });
                                            s.trim_chat();
                                        }
                                    });
                            },
                        );
                    });
                },
            );
        });
        if self.view.selected_bot.is_some() {
            if let Some(&i) = targets.first() {
                let s = &mut self.engine.sessions[i];
                ui.push_id((s.address.clone(), s.player.clone()), |ui| {
                    theme::card(pal).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        s.manual(ui, pal);
                    });
                });
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_name_on_different_servers_is_scoped_correctly() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mut d = Dashboard::new(rt);
        d.engine.sessions = vec![
            session::Session::saved("one:25565".into(), "Bot".into(), 779),
            session::Session::saved("two:25565".into(), "Bot".into(), 779),
        ];
        assert_eq!(d.selected_indices(), vec![0, 1]);
        d.view.control_server = Some("two:25565".into());
        assert_eq!(d.selected_indices(), vec![1]);
        d.view.selected_bot = Some(("one:25565".into(), "Bot".into()));
        assert!(d.selected_indices().is_empty());
        d.view.control_server = None;
        assert_eq!(d.selected_indices(), vec![0]);
    }
}
