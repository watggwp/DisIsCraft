use super::*;
use egui::{vec2, Align2, FontId, Rect, Sense, Stroke, Ui, Vec2};
use theme::{mix, Palette};

type BotKey = (String, String);
#[derive(Default)]
pub(crate) struct Selection {
    pub marked: std::collections::BTreeSet<BotKey>,
    pub details: Option<BotKey>,
}

impl Selection {
    fn toolbar(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        visible: &std::collections::BTreeSet<BotKey>,
    ) -> Option<bool> {
        // Never apply a bulk command to rows hidden by a filter.
        self.marked.retain(|key| visible.contains(key));
        if self
            .details
            .as_ref()
            .is_some_and(|key| !visible.contains(key))
        {
            self.details = None;
        }
        if visible.is_empty() {
            return None;
        }
        let mut intent = None;
        ui.horizontal_wrapped(|ui| {
            let mut all = self.marked.len() == visible.len();
            if ui
                .checkbox(&mut all, format!("เลือกทั้งหมด ({})", visible.len()))
                .changed()
            {
                if all {
                    self.marked.clone_from(visible);
                } else {
                    self.marked.clear();
                }
            }
            if !self.marked.is_empty() {
                ui.label(format!("เลือก {} บอท", self.marked.len()));
                if theme::chip(ui, true, "เริ่มที่เลือก", p).clicked() {
                    intent = Some(true);
                }
                if theme::danger_button(ui, "หยุดที่เลือก", p).clicked() {
                    intent = Some(false);
                }
                if ui.button("ล้างที่เลือก").clicked() {
                    self.marked.clear();
                }
            }
        });
        intent
    }
}

#[derive(Default)]
pub(super) struct Filter {
    state: usize,
    server: Option<String>,
    text: String,
}

impl Filter {
    fn matches(&self, bot: &session::Session, query: &str) -> bool {
        self.server.as_ref().is_none_or(|a| a == &bot.address)
            && (self.state == 0 || self.state == bot.metric())
            && (query.is_empty()
                || bot.player.to_lowercase().contains(query)
                || bot.address.to_lowercase().contains(query))
    }

    fn metrics(&mut self, ui: &mut Ui, p: &Palette, counts: [usize; 4]) {
        let cols = if ui.available_width() < 600. { 2 } else { 4 };
        let labels = ["บอททั้งหมด", "ออนไลน์", "กำลังเชื่อมต่อ", "ออฟไลน์"];
        for start in (0..4).step_by(cols) {
            ui.columns(cols, |columns| {
                for (j, col) in columns.iter_mut().enumerate() {
                    let i = start + j;
                    let tint = [p.accent, p.mint, p.gold, p.sky][i];
                    let width = col.available_width();
                    let h = if cols == 2 { 65. } else { 83. };
                    let (r, response) = col.allocate_exact_size(vec2(width, h), Sense::click());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, labels[i])
                    });
                    if response.clicked() {
                        self.state = if self.state == i { 0 } else { i };
                    }
                    let selected = self.state == i;
                    let pt = col.painter_at(r);
                    let active = selected || response.hovered() || response.has_focus();
                    pt.rect_filled(
                        r,
                        13,
                        if active {
                            mix(p.surface, tint, 0.065)
                        } else {
                            p.surface
                        },
                    );
                    pt.rect_stroke(
                        r,
                        13,
                        Stroke::new(
                            1.0_f32,
                            if active {
                                mix(p.border, tint, 0.65)
                            } else {
                                p.border_soft
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    let left = r.left() + 15.;
                    pt.text(
                        egui::pos2(left, r.top() + h * 0.30),
                        Align2::LEFT_CENTER,
                        labels[i],
                        FontId::proportional(13.),
                        if selected { tint } else { p.muted },
                    );
                    pt.text(
                        egui::pos2(left, r.top() + h * 0.68),
                        Align2::LEFT_CENTER,
                        counts[i].to_string(),
                        FontId::proportional(if cols == 2 { 22. } else { 28. }),
                        p.text,
                    );
                    let center = r.right_bottom() - vec2(30., h * 0.43);
                    let badge = Rect::from_center_size(center, Vec2::splat(32.));
                    pt.rect_filled(badge, 9, mix(p.surface, tint, 0.12));
                    if i == 0 || i == 2 {
                        theme::paint_icon(
                            &pt,
                            Rect::from_center_size(center, Vec2::splat(20.)),
                            if i == 0 {
                                NavIcon::Dashboard
                            } else {
                                NavIcon::Schedule
                            },
                            tint,
                        );
                    } else {
                        pt.circle_stroke(center, 7., Stroke::new(1.6_f32, tint));
                        if i == 1 {
                            pt.circle_filled(center, 3.3, tint);
                        } else {
                            pt.line_segment(
                                [center - vec2(3., 0.), center + vec2(3., 0.)],
                                Stroke::new(1.8_f32, tint),
                            );
                        }
                    }
                    response.on_hover_text(if i == 2 {
                        "กรองบอทที่กำลังเชื่อมต่อหรือรอต่อใหม่"
                    } else if i == 0 {
                        "แสดงทุกสถานะ"
                    } else {
                        "กดเพื่อกรองตามสถานะ"
                    });
                }
            });
        }
    }
}

impl Dashboard {
    pub(super) fn open_bot(&mut self, target: (String, String), page: Page) {
        self.view.control_server = Some(target.0.clone());
        self.view.selected_bot = Some(target);
        self.view.page = page;
    }

    pub(super) fn fleet(
        &mut self,
        ui: &mut Ui,
        _ctx: &egui::Context,
        p: &Palette,
        counts: [usize; 4],
    ) {
        self.view.filter.metrics(ui, p, counts);
        if self.engine.sessions.is_empty() {
            self.no_bots(ui, p);
            ui.checkbox(&mut self.auto, "เริ่มบอทอัตโนมัติเมื่อเปิดแอป");
            return;
        }
        let total_width = ui.available_width();
        ui.horizontal_wrapped(|ui| {
            let width = if total_width < 560. {
                total_width
            } else {
                (total_width - 355.).min(410.)
            };
            theme::search(
                ui,
                &mut self.view.filter.text,
                "ค้นหาบอทหรือเซิร์ฟเวอร์",
                width,
                p,
            );
            if !self.view.filter.text.is_empty() && ui.button("ล้าง").clicked() {
                self.view.filter.text.clear();
            }
            ui.checkbox(&mut self.auto, "เริ่มบอทเมื่อเปิดแอป");
            if ui.available_size_before_wrap().x >= 105. {
                ui.add_space((ui.available_size_before_wrap().x - 105.).max(0.));
            }
            if theme::primary_button(ui, "+ เพิ่มบอท", p).clicked() {
                self.view.page = Page::Connect;
            }
        });
        let servers = self
            .engine
            .sessions
            .iter()
            .map(|s| &s.address)
            .collect::<std::collections::BTreeSet<_>>();
        if self
            .view
            .filter
            .server
            .as_ref()
            .is_some_and(|s| !servers.contains(s))
        {
            self.view.filter.server = None;
        }
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("fleet-server")
                .width((ui.available_width() - 4.).min(265.))
                .truncate()
                .selected_text(self.view.filter.server.as_deref().unwrap_or("ทุกเซิร์ฟเวอร์"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.view.filter.server, None, "ทุกเซิร์ฟเวอร์");
                    for addr in servers {
                        ui.selectable_value(&mut self.view.filter.server, Some(addr.clone()), addr);
                    }
                });
            if self.view.filter.server.is_some() && ui.button("ล้างตัวกรอง").clicked()
            {
                self.view.filter = Filter::default();
            }
        });
        let query = self.view.filter.text.trim().to_lowercase();
        let filtered =
            self.view.filter.server.is_some() || !query.is_empty() || self.view.filter.state != 0;
        let mut groups = std::collections::BTreeMap::<String, Vec<usize>>::new();
        for (i, bot) in self.engine.sessions.iter().enumerate() {
            if self.view.filter.matches(bot, &query) {
                groups.entry(bot.address.clone()).or_default().push(i);
            }
        }
        let visible = groups
            .values()
            .flatten()
            .map(|&i| {
                let bot = &self.engine.sessions[i];
                (bot.address.clone(), bot.player.clone())
            })
            .collect();
        if let Some(start) = self.view.selection.toolbar(ui, p, &visible) {
            let count = self.view.selection.marked.len();
            for s in &mut self.engine.sessions {
                if self
                    .view
                    .selection
                    .marked
                    .contains(&(s.address.clone(), s.player.clone()))
                {
                    if start {
                        s.start(self.runtime.handle(), &self.wake);
                    } else {
                        s.stop();
                    }
                }
            }
            self.notify(format!(
                "ขอ{} {} บอท",
                if start {
                    "เริ่ม"
                } else {
                    "หยุด"
                },
                count
            ));
        }
        if groups.is_empty() {
            theme::card(p).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label("ไม่พบบอทที่ตรงกับตัวกรอง");
                if ui.button("แสดงบอททั้งหมด").clicked() {
                    self.view.filter = Filter::default();
                }
            });
        }
        let mut remove = None;
        let mut jump = None;
        for (address, indices) in groups {
            let mut collapsed = self.view.collapsed_servers.contains(&address) && !filtered;
            let online = indices
                .iter()
                .filter(|&&i| self.engine.sessions[i].metric() == 1)
                .count();
            ui.push_id(&address, |ui| {
                theme::card(p).inner_margin(13).show(ui, |ui| {
                    let width = ui.available_width();
                    ui.set_min_width(width);
                    ui.spacing_mut().item_spacing.y = 8.;
                    ui.horizontal_wrapped(|ui| {
                        if !filtered
                            && ui
                                .button(if collapsed {
                                    "ขยาย"
                                } else {
                                    "ย่อ"
                                })
                                .clicked()
                        {
                            collapsed = !collapsed;
                        }
                        ui.add(egui::Label::new(RichText::new(&address).strong().size(15.)).wrap());
                        theme::pill(
                            ui,
                            format!("{online} / {} ออนไลน์", indices.len()),
                            if online > 0 { p.mint } else { p.muted },
                            p.surface_alt,
                            None,
                        );
                        if filtered {
                            theme::hint(ui, "กำลังกรอง", p);
                        } else {
                            if ui.available_size_before_wrap().x >= 195. {
                                ui.add_space(ui.available_size_before_wrap().x - 195.);
                            }
                            if theme::chip(ui, true, "เริ่มทั้งหมด", p)
                                .on_hover_text("เริ่มบอททุกตัวในเซิร์ฟเวอร์นี้")
                                .clicked()
                            {
                                for &i in &indices {
                                    self.engine.sessions[i]
                                        .start(self.runtime.handle(), &self.wake);
                                }
                            }
                            if theme::danger_button(ui, "หยุดทั้งหมด", p)
                                .on_hover_text("หยุดบอททุกตัวในเซิร์ฟเวอร์นี้")
                                .clicked()
                            {
                                for &i in &indices {
                                    self.engine.sessions[i].stop();
                                }
                            }
                        }
                    });
                    if collapsed {
                        return;
                    }
                    for &i in &indices {
                        let s = &mut self.engine.sessions[i];
                        ui.separator();
                        let result = ui
                            .push_id(&s.player.clone(), |ui| {
                                s.row(
                                    ui,
                                    self.runtime.handle(),
                                    &self.wake,
                                    p,
                                    self.scene,
                                    &mut self.view.selection,
                                )
                            })
                            .inner;
                        match result {
                            session::RowAction::Remove => remove = Some(i),
                            session::RowAction::Control => {
                                jump = Some(((s.address.clone(), s.player.clone()), Page::Manual))
                            }
                            session::RowAction::Inventory => {
                                jump =
                                    Some(((s.address.clone(), s.player.clone()), Page::Inventory))
                            }
                            session::RowAction::Stay => {}
                        }
                    }
                });
            });
            if !filtered {
                if collapsed {
                    self.view.collapsed_servers.insert(address);
                } else {
                    self.view.collapsed_servers.remove(&address);
                }
            }
        }
        if let Some(i) = remove {
            self.engine.sessions.remove(i);
        }
        if let Some((target, page)) = jump {
            self.open_bot(target, page);
        }
    }
}
