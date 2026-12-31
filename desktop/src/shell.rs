use super::*;
use egui::{pos2, vec2, Align, Align2, Color32, FontId, Rect, Sense, Stroke, Ui, Vec2};
use theme::{mix, Palette};

impl Page {
    fn description(self) -> &'static str {
        match self {
            Self::Fleet => "ดูสถานะและจัดการบอทแยกตามเซิร์ฟเวอร์",
            Self::Connect => "ตั้งค่าโปรไฟล์สำหรับเซิร์ฟเวอร์ที่เปิด Offline-mode",
            Self::Log => "การเปลี่ยนสถานะในรอบนี้ เรียงจากล่าสุด",
            Self::Manual => "เลือกบอทตัวเดียวหรือสั่งงานพร้อมกันเป็นกลุ่ม",
            Self::Inventory => "เลือกช่องถือ จัดของ และใช้เมนูเซิร์ฟเวอร์",
            Self::Automation => "ตั้งค่าการต่อสู้และส่งคำสั่งซ้ำแยกตามบอท",
            Self::Schedule => "เริ่มหรือหยุดบอททุกตัวตามเวลาที่กำหนด",
            Self::Mobile => "ใช้มือถือหรือคอมอีกเครื่องควบคุมบอทผ่าน LAN",
            Self::Maintenance => "จัดการไฟล์โปรไฟล์และดูแลบอทที่กำลังทำงาน",
            Self::Appearance => "ปรับสี ฉาก และเอฟเฟกต์ให้เข้ากับการใช้งาน",
            Self::Version => "ตรวจสอบรุ่นใหม่เมื่อเปิดแอปและทุกชั่วโมง",
        }
    }
    fn info(self) -> (NavIcon, &'static str) {
        let &(_, icon, name) = SIDEBAR_SECTIONS
            .iter()
            .flat_map(|(_, items)| *items)
            .find(|(id, _, _)| *id == self)
            .expect("page in navigation");
        (icon, name)
    }
}

fn paint_text(ui: &Ui, at: egui::Pos2, align: Align2, text: &str, size: f32, ink: Color32) {
    ui.painter()
        .text(at, align, text, FontId::proportional(size), ink);
}

impl Dashboard {
    fn nav(&mut self, ui: &mut Ui, p: &Palette, mini: bool, popup: bool) {
        ui.spacing_mut().item_spacing.y = 2.;
        let height = if popup && crate::mobile::remote(ui.ctx()) {
            44.
        } else if ui.ctx().screen_rect().height() < 780. {
            32.
        } else {
            38.
        };
        for (section, items) in SIDEBAR_SECTIONS {
            let (bar, _) = ui.allocate_exact_size(
                vec2(ui.available_width(), if mini { 12. } else { height - 5. }),
                Sense::hover(),
            );
            if mini {
                ui.painter().hline(
                    bar.x_range(),
                    bar.center().y,
                    Stroke::new(1.0_f32, p.border_soft),
                );
            } else {
                paint_text(
                    ui,
                    bar.left_center() + vec2(11., 2.),
                    Align2::LEFT_CENTER,
                    section,
                    12.,
                    p.muted,
                );
            }
            for &(id, icon, name) in *items {
                let (r, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
                });
                let active = self.view.page == id;
                let hover = resp.hovered() || resp.has_focus();
                let tint = if active {
                    p.accent
                } else if hover {
                    p.text
                } else {
                    p.muted
                };
                if active || hover {
                    ui.painter().rect_filled(
                        r,
                        8,
                        if active { p.accent_soft } else { p.surface_alt },
                    );
                }
                if active {
                    ui.painter().rect_filled(
                        Rect::from_center_size(r.left_center() + vec2(2., 0.), vec2(3., 17.)),
                        2,
                        p.accent,
                    );
                }
                let center = if mini {
                    r.center()
                } else {
                    r.left_center() + vec2(21., 0.)
                };
                theme::paint_icon(
                    ui.painter(),
                    Rect::from_center_size(center, Vec2::splat(20.)),
                    icon,
                    tint,
                );
                if !mini {
                    paint_text(
                        ui,
                        r.left_center() + vec2(41., 0.),
                        Align2::LEFT_CENTER,
                        name,
                        14.,
                        if active { p.accent } else { p.text },
                    );
                    let n = match id {
                        Page::Fleet => self.engine.sessions.len(),
                        Page::Log => self.engine.history.len(),
                        Page::Schedule => self.engine.scheduler.jobs.len(),
                        _ => 0,
                    };
                    if n > 0 {
                        let badge = Rect::from_center_size(
                            r.right_center() - vec2(23., 0.),
                            vec2(32., 21.),
                        );
                        ui.painter().rect_filled(
                            badge,
                            6,
                            if active {
                                mix(p.surface, p.accent, 0.18)
                            } else {
                                p.surface_alt
                            },
                        );
                        paint_text(
                            ui,
                            badge.center(),
                            Align2::CENTER_CENTER,
                            &n.to_string(),
                            12.,
                            tint,
                        );
                    }
                }
                if id == Page::Version && self.updater.available().is_some() {
                    ui.painter()
                        .circle_filled(r.right_center() - vec2(8., 6.), 3.5, p.gold);
                }
                if resp.clicked() {
                    self.view.page = id;
                    if popup {
                        ui.close_menu();
                    }
                }
                if mini {
                    resp.on_hover_text(name);
                }
            }
        }
    }

    fn brand(&mut self, ui: &mut Ui, p: &Palette, mini: bool, compact: bool) {
        let size = vec2(
            if compact { 150. } else { ui.available_width() },
            if compact { 38. } else { 52. },
        );
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let c = if mini {
            rect.center()
        } else {
            rect.left_center() + vec2(20., 0.)
        };
        let logo = crate::app_logo(ui.ctx());
        ui.painter().image(
            logo.id(),
            Rect::from_center_size(c, Vec2::splat(35.)),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
        if !mini {
            paint_text(
                ui,
                c + vec2(26., if compact { 0. } else { -8. }),
                Align2::LEFT_CENTER,
                "DisIsCraft",
                20.,
                p.text,
            );
            if !compact {
                paint_text(
                    ui,
                    c + vec2(27., 12.),
                    Align2::LEFT_CENTER,
                    "Minecraft Java",
                    12.,
                    p.muted,
                );
            }
        }
        if !compact {
            let toggle = if mini {
                ui.allocate_exact_size(vec2(ui.available_width(), 25.), Sense::click())
                    .1
            } else {
                ui.interact(
                    Rect::from_center_size(rect.right_center() - vec2(15., 0.), Vec2::splat(29.)),
                    ui.id().with("fold"),
                    Sense::click(),
                )
            };
            let mid = toggle.rect.center();
            let d = if mini { 1. } else { -1. };
            ui.painter().rect_filled(
                toggle.rect,
                7,
                if toggle.hovered() {
                    p.surface_alt
                } else {
                    p.surface
                },
            );
            let stroke = Stroke::new(1.6_f32, p.muted);
            for y in [-4., 4.] {
                ui.painter()
                    .line_segment([mid + vec2(-2. * d, y), mid + vec2(2. * d, 0.)], stroke);
            }
            if toggle.clicked() {
                self.view.sidebar_collapsed = !mini;
            }
            toggle.on_hover_text(if mini {
                "ขยายเมนู"
            } else {
                "ย่อเมนู"
            });
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context, p: &Palette, counts: [usize; 4]) {
        let mini = self.view.sidebar_collapsed;
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(if mini { 68. } else { 226. })
            .frame(
                egui::Frame::new()
                    .inner_margin(10)
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border_soft)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                self.brand(ui, p, mini, false);
                let stats = ui.available_height() > 565.;
                let footer = if mini {
                    0.
                } else if stats {
                    139.
                } else {
                    42.
                };
                let available = ui.available_height();
                egui::ScrollArea::vertical()
                    .id_salt(("nav", mini))
                    .max_height((available - footer).max(90.))
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.nav(ui, p, mini, false));
                if mini {
                    return;
                }
                if stats {
                    let elapsed = self.started_at.elapsed().as_secs();
                    theme::inner_card(p).inner_margin(10).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 5.;
                        let (line, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 18.), Sense::hover());
                        ui.painter().circle_filled(
                            line.left_center() + vec2(4., 0.),
                            3.5,
                            if counts[1] > 0 { p.mint } else { p.muted },
                        );
                        paint_text(
                            ui,
                            line.left_center() + vec2(15., 0.),
                            Align2::LEFT_CENTER,
                            "ออนไลน์",
                            12.,
                            p.text,
                        );
                        paint_text(
                            ui,
                            line.right_center(),
                            Align2::RIGHT_CENTER,
                            &format!("{} / {}", counts[1], counts[0]),
                            13.,
                            p.mint,
                        );
                        let (bar, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 4.), Sense::hover());
                        ui.painter().rect_filled(bar, 2, p.border_soft);
                        if counts[1] > 0 {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    bar.min,
                                    vec2(
                                        bar.width() * counts[1] as f32 / counts[0].max(1) as f32,
                                        4.,
                                    ),
                                ),
                                2,
                                p.mint,
                            );
                        }
                        let (r, resp) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 18.), Sense::hover());
                        paint_text(
                            ui,
                            r.left_center(),
                            Align2::LEFT_CENTER,
                            &self.resources.text(),
                            11.8,
                            p.muted,
                        );
                        resp.on_hover_text("RAM และ CPU ของแอป รวมบอททุกตัว");
                        let (r, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 16.), Sense::hover());
                        paint_text(
                            ui,
                            r.left_center(),
                            Align2::LEFT_CENTER,
                            "เปิดมาแล้ว",
                            12.,
                            p.muted,
                        );
                        paint_text(
                            ui,
                            r.right_center(),
                            Align2::RIGHT_CENTER,
                            &format!(
                                "{:02}:{:02}:{:02}",
                                elapsed / 3600,
                                elapsed / 60 % 60,
                                elapsed % 60
                            ),
                            12.,
                            p.text,
                        );
                    });
                }
                if self.updater.sidebar_button(ui, p).clicked() {
                    self.view.page = Page::Version;
                }
            });
    }

    fn header(&mut self, ui: &mut Ui, p: &Palette) {
        let (icon, title) = self.view.page.info();
        let w = ui.available_width();
        let small = w < 435.;
        let h = if small {
            46.
        } else if ui.ctx().screen_rect().height() < 700. {
            58.
        } else {
            78.
        };
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let art = (w - 335.).clamp(0., 565.);
        if art >= 150. {
            let animated = self.motion
                && self.weather > 0
                && !matches!(self.view.page, Page::Version | Page::Inventory)
                && !ui.input(|i| i.viewport().minimized.unwrap_or(false));
            let time = if animated {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(66));
                ui.input(|i| i.time) as f32
            } else {
                0.
            };
            crate::landscape::draw(
                ui,
                Rect::from_min_size(r.right_top() - vec2(art, 0.), vec2(art, h)),
                self.scene,
                self.weather,
                time,
                p,
                true,
            );
        }
        let badge = Rect::from_center_size(r.left_center() + vec2(21., 0.), Vec2::splat(41.));
        ui.painter().rect_filled(badge, 11, p.accent_soft);
        theme::paint_icon(
            ui.painter(),
            Rect::from_center_size(badge.center(), Vec2::splat(26.)),
            icon,
            p.accent,
        );
        paint_text(
            ui,
            r.left_center() + vec2(55., if small { 0. } else { -11. }),
            Align2::LEFT_CENTER,
            title,
            if small {
                let w = ui
                    .painter()
                    .layout_no_wrap(title.to_owned(), FontId::proportional(21.), p.text)
                    .size()
                    .x;
                21. * ((r.width() - 60.) / w).min(1.)
            } else {
                24.
            },
            p.text,
        );
        if !small {
            paint_text(
                ui,
                r.left_center() + vec2(56., 16.),
                Align2::LEFT_CENTER,
                self.view.page.description(),
                13.,
                p.muted,
            );
        }
    }

    pub(super) fn render(&mut self, ctx: &egui::Context, counts: [usize; 4]) {
        let p = Palette::from_rgb(self.background, self.accent);
        theme::apply_visuals(ctx, &p);
        ctx.style_mut(|s| s.animation_time = if self.motion { 0.12 } else { 0.0 });
        let compact = ctx.screen_rect().width() < 810.;
        if !compact {
            self.sidebar(ctx, &p, counts);
        }
        let margin = if compact {
            12
        } else if ctx.screen_rect().width() < 1100. {
            16
        } else {
            24
        };
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(margin, 12)),
            )
            .show(ctx, |ui| {
                if compact {
                    ui.horizontal(|ui| {
                        self.brand(ui, &p, false, true);
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.menu_button("เมนู", |ui| {
                                ui.set_width(213.);
                                egui::ScrollArea::vertical()
                                    .max_height((ctx.screen_rect().height() - 96.).max(100.))
                                    .show(ui, |ui| self.nav(ui, &p, false, true));
                            });
                            if !matches!(self.view.page, Page::Connect | Page::Fleet)
                                && ui.available_width() > 85.
                                && theme::primary_button(ui, "+ เพิ่มบอท", &p).clicked()
                            {
                                self.view.page = Page::Connect;
                            }
                        });
                    });
                    ui.separator();
                }
                self.header(ui, &p);
                ui.add_space(3.);
                let id = self.view.page;
                let scroll = egui::ScrollArea::vertical()
                    .id_salt(id as u8)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 11.;
                        if ui.available_width() < 420. {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        }
                        self.content(ui, ctx, &p, counts);
                        ui.add_space(6.);
                    });
                #[cfg(test)]
                ctx.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("content-width"),
                        (scroll.content_size.x, scroll.inner_rect.width()),
                    )
                });
                #[cfg(not(test))]
                let _ = scroll;
                if self.view.page != id {
                    ctx.request_repaint();
                }
            });
        if let Some((msg, since)) = &self.view.toast {
            let ttl = std::time::Duration::from_millis(3200);
            if since.elapsed() < ttl {
                ctx.request_repaint_after(ttl.saturating_sub(since.elapsed()));
                egui::Area::new("toast-popup".into())
                    .order(egui::Order::Foreground)
                    .interactable(false)
                    .anchor(Align2::RIGHT_BOTTOM, vec2(-14., -14.))
                    .show(ctx, |ui| {
                        ui.set_max_width((ctx.screen_rect().width() - 38.).min(440.));
                        theme::card(&p)
                            .inner_margin(12)
                            .stroke(Stroke::new(1.0_f32, p.accent))
                            .show(ui, |ui| {
                                ui.label(RichText::new(msg).color(p.text).strong());
                            });
                    });
            } else {
                self.view.toast = None;
            }
        }
    }
}
