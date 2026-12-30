use super::*;
use egui::{vec2, Align2, FontId, Rect, Sense, Stroke, Ui};
use theme::Palette;
impl Dashboard {
    pub(super) fn content(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        p: &Palette,
        counts: [usize; 4],
    ) {
        match self.page {
            Page::Fleet => self.fleet(ui, ctx, p, counts),
            Page::Connect => self.connect_form(ui, ctx, p),
            Page::Manual => self.compact_manual(ui, ctx, p),
            Page::Log => self.log_view(ui, p),
            Page::Schedule => self.ops.schedule(ui, p),
            Page::Version => self.updater.ui(ui, p),
            Page::Maintenance => self.maintenance(ui, p),
            Page::Mobile => self.mobile_view(ui, ctx, p),
            Page::Appearance => self.appearance(ui, p),
            Page::Inventory | Page::Automation => self.bot_tools(ui, p),
        }
    }

    pub(super) fn no_bots(&mut self, ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(12.);
            ui.vertical_centered(|ui| {
                theme::brand_mascot(ui, self.scene, p, 0., false);
                ui.label(RichText::new("เพิ่มบอทตัวแรก").size(20.).strong());
                theme::hint(ui, "กรอกที่อยู่เซิร์ฟเวอร์ เลือกรุ่น Minecraft แล้วตั้งชื่อบอท", p);
                if theme::primary_button(ui, "+ เพิ่มบอท", p).clicked() {
                    self.page = Page::Connect;
                }
            });
            ui.add_space(12.);
        });
    }

    fn bot_tools(&mut self, ui: &mut Ui, p: &Palette) {
        if self.sessions.is_empty() {
            self.no_bots(ui, p);
            return;
        }
        let bag = self.page == Page::Inventory;
        self.bot_dropdowns(ui, !bag, p);
        if bag && self.selected_bot.is_none() {
            theme::card(p).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                theme::section(ui, NavIcon::Bag, "เลือกบอทเพื่อเปิดกระเป๋า", p);
                theme::hint(ui, "เปิดได้ทีละตัวเมื่อบอทเข้าเกมแล้ว", p);
                ui.horizontal_wrapped(|ui| {
                    for i in self.selected_indices() {
                        let bot = &self.sessions[i];
                        let button = format!("{}  ·  {}", bot.player, bot.address);
                        if ui.add(egui::Button::new(button).wrap()).clicked() {
                            self.selected_bot = Some((bot.address.clone(), bot.player.clone()));
                        }
                    }
                });
            });
            return;
        }
        for i in self.selected_indices() {
            let s = &mut self.sessions[i];
            ui.push_id((s.address.clone(), s.player.clone()), |ui| {
                if bag && s.metric() == 1 {
                    s.tools(ui, true, p);
                } else {
                    theme::card(p).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        s.tools(ui, bag, p);
                        if s.metric() == 3 && theme::primary_button(ui, "เริ่มบอท", p).clicked()
                        {
                            s.start(&self.runtime, ui.ctx());
                        }
                    });
                }
            });
        }
    }

    fn maintenance(&mut self, ui: &mut Ui, p: &Palette) {
        theme::pair(
            ui,
            self,
            |this, ui| {
                theme::card(p).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    this.backup.ui(ui, &mut this.sessions, p);
                });
            },
            |this, ui| this.system_actions(ui, p),
        );
    }
    fn system_actions(&mut self, ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Manual, "ดูแลโปรแกรม", p);
            let online = self.sessions.iter().filter(|s| s.metric() == 1).count();
            theme::hint(
                ui,
                format!(
                    "บอทออนไลน์ {online} ตัว  ·  บันทึกระบบ {} รายการ",
                    self.history.len()
                ),
                p,
            );
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(online > 0, |ui| {
                    if ui.button("เริ่มบอทที่ออนไลน์ใหม่").clicked()
                    {
                        for s in self.sessions.iter_mut().filter(|s| s.metric() == 1) {
                            s.restart();
                        }
                        self.notify("สั่งเริ่มบอทที่ออนไลน์ใหม่แล้ว");
                    }
                });
                ui.add_enabled_ui(!self.history.is_empty(), |ui| {
                    if theme::danger_button(ui, "ล้างบันทึกระบบ", p).clicked()
                    {
                        self.history.clear();
                        self.notify("ล้างบันทึกระบบแล้ว");
                    }
                });
            });
        });
    }

    fn mobile_view(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Palette) {
        theme::pair(
            ui,
            self,
            |this, ui| this.pair_phone(ui, ctx, p),
            |_, ui| Self::phone_help(ui, p),
        );
    }
    fn pair_phone(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Mobile, "การเชื่อมต่อผ่าน LAN", p);
            let mut enabled = self.mobile.is_some();
            ui.horizontal_wrapped(|ui| {
                theme::status_dot(
                    ui,
                    if enabled { p.mint } else { p.muted },
                    enabled && self.motion,
                );
                if ui
                    .checkbox(&mut enabled, "เปิดรับคำสั่งจากเบราว์เซอร์ (LAN)")
                    .changed()
                {
                    self.mobile_error.clear();
                    self.reveal_code = false;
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
            if !enabled {
                theme::hint(ui, "เปิดสวิตช์เพื่อรับที่อยู่เว็บและรหัสสำหรับเชื่อมต่อ", p);
            }
            let mut copied_toast = None;
            if let Some(web) = &self.mobile {
                ui.add_space(8.0);
                theme::inner_card(p).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new("ที่อยู่สำหรับเปิดบนมือถือ").size(12.5).color(p.muted));
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&web.url).strong().size(15.5).color(p.sky),
                            )
                            .wrap(),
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
                            .color(p.muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(if self.reveal_code {
                                    web.code.as_str()
                                } else {
                                    "••••••••••••"
                                })
                                .strong()
                                .size(14.5)
                                .color(p.mint),
                            )
                            .wrap(),
                        );
                        if ui
                            .button(if self.reveal_code {
                                "ซ่อนรหัส"
                            } else {
                                "แสดงรหัส"
                            })
                            .clicked()
                        {
                            self.reveal_code = !self.reveal_code;
                        }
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
                ui.colored_label(p.coral, &self.mobile_error);
            }
        });
    }
    fn phone_help(ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Info, "เชื่อมต่อจากมือถือ", p);
            for (i, line) in [
                "เชื่อมต่อมือถือกับ Wi-Fi วงเดียวกับคอมพิวเตอร์",
                "เปิดที่อยู่เว็บจากแอปในเบราว์เซอร์มือถือ",
                "ใส่รหัสเชื่อมต่อ แล้วเลือกบอทเพื่อสั่งเริ่มหรือหยุด",
            ]
            .into_iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    theme::pill(ui, (i + 1).to_string(), p.accent, p.accent_soft, None);
                    ui.add(egui::Label::new(line).wrap());
                });
            }
            theme::hint(
                ui,
                "ใช้เฉพาะเครือข่ายที่ไว้ใจได้ เก็บรหัสเป็นความลับและปิดเมื่อใช้งานเสร็จ",
                p,
            );
        });
    }

    fn log_view(&mut self, ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            ui.horizontal_wrapped(|ui| {
                theme::search(
                    ui,
                    &mut self.log_search,
                    "ค้นหาเหตุการณ์ บอท หรือเซิร์ฟเวอร์",
                    width.min(365.),
                    p,
                );
                if !self.log_search.is_empty() && ui.button("ล้างคำค้น").clicked()
                {
                    self.log_search.clear();
                }
                if !self.history.is_empty() && theme::danger_button(ui, "ล้างบันทึก", p).clicked()
                {
                    self.history.clear();
                    self.notify("ล้างบันทึกแล้ว");
                }
            });
            let query = self.log_search.trim().to_lowercase();
            let mut lines = self
                .history
                .iter()
                .rev()
                .filter(|line| query.is_empty() || line.to_lowercase().contains(&query))
                .peekable();
            if lines.peek().is_none() {
                theme::hint(
                    ui,
                    if self.history.is_empty() {
                        "ยังไม่มีเหตุการณ์ในรอบนี้ เมื่อบอทเปลี่ยนสถานะจะปรากฏที่นี่"
                    } else {
                        "ไม่พบเหตุการณ์ที่ตรงกับคำค้น"
                    },
                    p,
                );
            }
            for line in lines {
                ui.separator();
                let mut parts = line.splitn(3, "  ·  ");
                let addr = parts.next().unwrap_or_default();
                let player = parts.next().unwrap_or_default();
                let status = parts.next().unwrap_or_default();
                let color = if status.contains("เข้าเกมแล้ว") {
                    p.mint
                } else if status.contains("กำลัง") {
                    p.gold
                } else if status.contains("ออฟไลน์") || status.contains("หยุด")
                {
                    p.muted
                } else {
                    p.coral
                };
                ui.horizontal_wrapped(|ui| {
                    theme::status_dot(ui, color, false);
                    ui.strong(player);
                    ui.add(egui::Label::new(RichText::new(addr).color(p.muted).size(13.)).wrap());
                    ui.add(egui::Label::new(RichText::new(status).color(color)).wrap());
                });
            }
        });
    }

    fn appearance(&mut self, ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Palette, "ชุดสี", p);
            let cols = if ui.available_width() >= 825. {
                6
            } else if ui.available_width() >= 420. {
                3
            } else {
                2
            };
            for presets in theme::PRESETS.chunks(cols) {
                ui.columns(cols, |columns| {
                    for (ui, preset) in columns.iter_mut().zip(presets) {
                        let selected = self.background == preset.bg && self.accent == preset.accent;
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 69.), Sense::click());
                        let colors = Palette::from_rgb(preset.bg, preset.accent);
                        let pt = ui.painter_at(rect);
                        pt.rect_filled(rect, 10, colors.canvas);
                        for (i, swatch) in [colors.accent, colors.sky, colors.violet]
                            .into_iter()
                            .enumerate()
                        {
                            pt.circle_filled(
                                rect.min + vec2(20. + i as f32 * 21., 19.),
                                7.,
                                swatch,
                            );
                        }
                        pt.text(
                            rect.left_bottom() + vec2(12., -10.),
                            Align2::LEFT_BOTTOM,
                            preset.name,
                            FontId::proportional(13.),
                            colors.text,
                        );
                        selection(ui, rect, selected, &response, p);
                        if response.on_hover_text(preset.subtitle).clicked() {
                            self.background = preset.bg;
                            self.accent = preset.accent;
                            self.scene = preset.scene;
                            self.weather = preset.weather;
                        }
                    }
                });
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("พื้นหลัง");
                ui.color_edit_button_srgb(&mut self.background);
                ui.label("สีเน้น");
                ui.color_edit_button_srgb(&mut self.accent);
                ui.checkbox(&mut self.motion, "เปิดภาพเคลื่อนไหว");
            });
        });
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Dashboard, "ฉากส่วนหัว", p);
            let cols = if ui.available_width() >= 825. {
                6
            } else if ui.available_width() >= 420. {
                3
            } else {
                2
            };
            for first in (0..theme::SCENES.len()).step_by(cols) {
                ui.columns(cols, |columns| {
                    for (i, ui) in columns.iter_mut().enumerate() {
                        let idx = first + i;
                        let Some(name) = theme::SCENES.get(idx) else {
                            break;
                        };
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 91.), Sense::click());
                        ui.painter().rect_filled(rect, 9, p.surface_alt);
                        let area = Rect::from_min_size(
                            rect.min + vec2(5., 5.),
                            vec2(rect.width() - 10., 53.),
                        );
                        ui.painter().rect_filled(area, 4, p.canvas);
                        crate::landscape::draw(ui, area, idx, 0, 0., p, false);
                        ui.painter().text(
                            rect.center_bottom() - vec2(0., 17.),
                            Align2::CENTER_CENTER,
                            name,
                            FontId::proportional(13.),
                            p.text,
                        );
                        selection(ui, rect, self.scene == idx, &response, p);
                        if response.clicked() {
                            self.scene = idx;
                        }
                    }
                });
            }
            ui.separator();
            ui.strong("สภาพอากาศ");
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in theme::WEATHER.iter().enumerate() {
                    if theme::chip(ui, self.weather == idx, name, p).clicked() {
                        self.weather = idx;
                    }
                }
            });
            theme::hint(ui, "แสดงฉากเมื่อมีพื้นที่เพียงพอ หน้ากระเป๋าและรุ่นแอปใช้ภาพนิ่งเสมอ", p);
        });
    }
}

fn selection(ui: &Ui, r: Rect, selected: bool, response: &egui::Response, p: &Palette) {
    let pt = ui.painter();
    pt.rect_stroke(
        r,
        9,
        Stroke::new(
            if selected { 2.0_f32 } else { 1.0_f32 },
            if selected || response.hovered() || response.has_focus() {
                p.accent
            } else {
                p.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    if selected {
        let c = r.right_top() + vec2(-16., 16.);
        pt.circle_filled(c, 9., p.accent);
        let st = Stroke::new(1.8_f32, p.accent_ink);
        pt.line_segment([c + vec2(-4., 0.), c + vec2(-1., 3.)], st);
        pt.line_segment([c + vec2(-1., 3.), c + vec2(4., -3.)], st);
    }
}
