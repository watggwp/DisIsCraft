use super::{compare, Failure, Job, UpdatePolicy, Updater, INSTALLED};
use crate::theme::{self, alpha, mix, Palette};
use eframe::egui::{self, vec2, Color32, Rect, RichText, Stroke, Ui};
use std::cmp::Ordering;

const RELEASES: &str = "https://github.com/watggwp/DisIsCraft/releases";

impl Updater {
    // Both entry points use the same check result. Dismissing the banner only hides the banner.
    fn status(&self, p: &Palette) -> (&'static str, &'static str, Color32) {
        if !cfg!(windows) {
            return ("DisIsCraft", "รุ่นที่ใช้อยู่", p.muted);
        }
        if matches!(self.error, Some(Failure::Check(_))) {
            return ("ตรวจสอบอัปเดตไม่สำเร็จ", "ตรวจไม่สำเร็จ", p.coral);
        }
        if let Some(task) = &self.pending {
            return match task.job {
                Job::Check => ("กำลังตรวจสอบรุ่นใหม่…", "กำลังตรวจสอบ", p.sky),
                Job::Download => {
                    let msg = match UpdatePolicy::current() {
                        Ok(UpdatePolicy::Authenticode(_)) => "กำลังตรวจ SHA256 และลายเซ็น…",
                        _ => "กำลังดาวน์โหลดและตรวจ SHA256…",
                    };
                    (msg, "กำลังโหลด", p.sky)
                }
            };
        }
        if self.staged.is_some() {
            return ("พร้อมติดตั้งอัปเดต", "พร้อมติดตั้ง", p.mint);
        }
        match self.latest().and_then(compare) {
            Some(Ordering::Greater) => ("มีอัปเดตใหม่", "มีอัปเดต", p.gold),
            Some(Ordering::Equal) => ("ใช้รุ่นล่าสุดแล้ว", "รุ่นล่าสุด", p.mint),
            Some(Ordering::Less) => ("รุ่นที่ใช้ใหม่กว่ารุ่นที่เผยแพร่", "ใหม่กว่า GitHub", p.sky),
            None => ("ยังไม่ได้ตรวจสอบรุ่น", "ยังไม่ได้ตรวจ", p.muted),
        }
    }

    pub fn sidebar_button(&self, ui: &mut Ui, p: &Palette) -> egui::Response {
        let (_, label, color) = self.status(p);
        let text = match self.available() {
            Some(tag) if self.pending.is_none() && self.error.is_none() => {
                format!("{INSTALLED}  ·  {label} {tag}")
            }
            _ => format!("{INSTALLED}   ·   {label}"),
        };
        let hint = match self.latest() {
            Some(tag) => format!("รุ่นที่ใช้อยู่ {INSTALLED}   ·   ผลตรวจล่าสุด {tag}"),
            None => "เปิดหน้ารุ่นและอัปเดต".into(),
        };
        ui.add(
            egui::Button::new(RichText::new(text).size(11.5).strong().color(ink(p, color)))
                .min_size(vec2(ui.available_width(), 31.0))
                .fill(mix(p.surface, color, 0.11))
                .stroke(Stroke::new(1.0_f32, mix(p.border_soft, color, 0.4)))
                .corner_radius(9),
        )
        .on_hover_text(hint)
    }

    pub fn ui(&mut self, ui: &mut Ui, p: &Palette) {
        ui.spacing_mut().interact_size.y = 26.0;

        let (title, _, color) = self.status(p);
        let tint = ink(p, color);
        theme::card(p)
            .fill(mix(p.surface, color, 0.055))
            .stroke(Stroke::new(1.0_f32, mix(p.border, color, 0.4)))
            .show(ui, |ui| {
                let width = ui.available_width();
                ui.set_min_width(width);
                let art_width = if width >= 630.0 {
                    (width * 0.32).min(360.0)
                } else {
                    0.0
                };
                let content = ui
                    .allocate_ui(vec2(width - art_width, 0.0), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            self.status_icon(ui, tint);
                            ui.label(RichText::new(title).size(22.0).strong().color(tint));
                        });
                        ui.add_space(4.0);
                        self.versions(ui, p, tint);
                        ui.add_space(6.0);
                        self.actions(ui, p);
                    })
                    .response
                    .rect;
                if art_width > 0.0 {
                    let area = Rect::from_min_size(
                        egui::pos2(ui.max_rect().right() - art_width, content.top()),
                        vec2(art_width, content.height()),
                    );
                    self.illustration(ui, area, p, color);
                }
            });

        ui.add_space(5.0);
        let width = ui.available_width();
        if width >= 750.0 {
            let side = (width * 0.31).clamp(240.0, 340.0);
            let main = width - side - ui.spacing().item_spacing.x;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(main, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.notes(ui, p),
                );
                ui.allocate_ui_with_layout(
                    vec2(side, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| protocols(ui, p),
                );
            });
        } else {
            self.notes(ui, p);
            protocols(ui, p);
        }
    }

    fn status_icon(&self, ui: &mut Ui, tint: Color32) {
        let (badge, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
        let center = badge.center();
        let painter = ui.painter();
        painter.circle_filled(center, 13.0, alpha(tint, 35));
        let stroke = Stroke::new(2.0_f32, tint);
        if self.pending.is_some() || self.error.is_some() || self.latest().is_none() {
            painter.circle_filled(center, 4.0, tint);
        } else if self.available().is_some() && self.staged.is_none() {
            painter.line_segment([center + vec2(0.0, 6.0), center - vec2(0.0, 6.0)], stroke);
            for dx in [-5.0, 5.0] {
                painter.line_segment([center + vec2(dx, -1.0), center - vec2(0.0, 6.0)], stroke);
            }
        } else {
            painter.line_segment([center + vec2(-6.0, 0.0), center + vec2(-2.0, 4.0)], stroke);
            painter.line_segment([center + vec2(-2.0, 4.0), center + vec2(6.0, -5.0)], stroke);
        }
    }

    fn versions(&self, ui: &mut Ui, p: &Palette, tint: Color32) {
        let narrow = ui.available_width() < 360.0;
        let stale = matches!(self.error, Some(Failure::Check(_)))
            || self
                .pending
                .as_ref()
                .is_some_and(|job| job.job == Job::Check);
        let current = if self.available().is_some() {
            "รุ่นเก่าที่ใช้อยู่"
        } else {
            "รุ่นที่ใช้อยู่"
        };
        let latest = if stale && self.latest().is_some() {
            "ผลตรวจครั้งก่อน"
        } else {
            "รุ่นล่าสุด"
        };
        let size = if narrow { 22.0 } else { 30.0 };
        let symbol = match self.latest().and_then(compare) {
            Some(Ordering::Greater) => "→",
            Some(Ordering::Equal) => "=",
            Some(Ordering::Less) => ">",
            None => "·",
        };
        let gap = if narrow { 12.0 } else { 26.0 };
        egui::Grid::new("app-version-comparison")
            .min_col_width(0.0)
            .max_col_width(((ui.available_width() - 32.0) * 0.5 - gap).max(1.0))
            .min_row_height(0.0)
            .spacing(vec2(gap, 3.0))
            .show(ui, |ui| {
                ui.label(RichText::new(current).size(12.5).color(p.muted));
                ui.label("");
                ui.label(RichText::new(latest).size(12.5).color(p.muted));
                ui.end_row();
                ui.label(RichText::new(INSTALLED).size(size).strong().color(p.text));
                ui.label(RichText::new(symbol).size(23.0).color(p.muted));
                ui.label(
                    RichText::new(self.latest().unwrap_or("—"))
                        .size(size)
                        .strong()
                        .color(tint),
                );
                ui.end_row();
            });
    }

    fn actions(&mut self, ui: &mut Ui, p: &Palette) {
        if !cfg!(windows) {
            ui.label("อัปเดตในแอปรองรับ Windows native");
            return;
        }
        if let Some(error) = &self.error {
            let (label, detail) = match error {
                Failure::Check(e) => ("ตรวจสอบการเชื่อมต่อแล้วลองอีกครั้ง", e),
                Failure::Download(e) => ("ดาวน์โหลดไม่สำเร็จ ลองอีกครั้ง", e),
                Failure::Install(e) => ("เปิดตัวติดตั้งไม่สำเร็จ", e),
            };
            ui.collapsing(RichText::new(label).color(ink(p, p.coral)), |ui| {
                ui.label(detail);
            });
        }
        if self.available().is_some() && UpdatePolicy::current() == Ok(UpdatePolicy::GitHubChecksum)
        {
            ui.add(
                egui::Label::new(
                    RichText::new("ตรวจ SHA256 จาก GitHub โดยไม่ยืนยันลายเซ็นผู้เผยแพร่")
                        .color(ink(p, p.gold)),
                )
                .wrap(),
            );
        }
        if self.confirm {
            ui.label(
                RichText::new("การติดตั้งจะปิดแอปและตัดการเชื่อมต่อบอททั้งหมด แล้วเปิดแอปใหม่")
                    .color(ink(p, p.gold)),
            );
            ui.horizontal_wrapped(|ui| {
                if theme::danger_button(ui, "ยืนยันปิดแอปและติดตั้ง", p).clicked()
                {
                    match self.install() {
                        Ok(()) => crate::mobile::host(ui.ctx())
                            .send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => self.error = Some(Failure::Install(e)),
                    }
                    self.confirm = false;
                }
                if ui.button("ไว้ภายหลัง").clicked() {
                    self.confirm = false;
                }
            });
            return;
        }
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().interact_size.y = 36.0;
                if self.staged.is_some() {
                    if theme::primary_button(ui, "ติดตั้งและเปิดใหม่", p).clicked()
                    {
                        self.confirm = true;
                    }
                } else if self.available().is_some()
                    && theme::primary_button(ui, "ดาวน์โหลดอัปเดต", p).clicked()
                {
                    self.start(Job::Download);
                }
                let check = if self.available().is_some() {
                    ui.button("ตรวจสอบอีกครั้ง")
                } else {
                    theme::primary_button(ui, "ตรวจสอบอัปเดต", p)
                };
                if check.clicked() {
                    self.start(Job::Check);
                }
            });
        });
    }

    fn notes(&self, ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("บันทึกการอัปเดต").strong().size(16.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.hyperlink_to(RichText::new("GitHub ↗").color(ink(p, p.sky)), RELEASES);
                });
            });
            ui.separator();
            let body = self
                .release
                .as_ref()
                .and_then(|r| r["body"].as_str())
                .unwrap_or("");
            let mut lines = body
                .trim_start_matches('\u{feff}')
                .lines()
                .map(str::trim)
                .filter(|line| {
                    !line.is_empty()
                        && !line.starts_with("# DisIsCraft ")
                        && !line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
                })
                .peekable();
            if lines.peek().is_none() {
                let empty = if self.latest().is_some() {
                    "รุ่นนี้ไม่มีบันทึกการเปลี่ยนแปลง"
                } else {
                    "รายละเอียดจะแสดงเมื่อเชื่อมต่อ GitHub ได้"
                };
                ui.label(RichText::new(empty).color(p.muted));
                return;
            }
            // In a long release, show the feature names and keep the full text expandable.
            let highlights: Vec<_> = lines
                .clone()
                .filter_map(|line| {
                    line.strip_prefix("- **")?
                        .split_once("**")
                        .map(|(name, _)| name)
                })
                .take(4)
                .collect();
            if highlights.len() >= 3 {
                if let Some(summary) = lines.next_if(|line| !line.starts_with(['-', '#', '|'])) {
                    note_line(ui, p, summary);
                }
                for name in highlights {
                    ui.horizontal(|ui| {
                        theme::status_dot(ui, ink(p, p.mint), false);
                        ui.add(
                            egui::Label::new(RichText::new(name).color(p.text).size(13.0)).wrap(),
                        );
                    });
                }
            } else {
                for line in lines.by_ref().take(4) {
                    note_line(ui, p, line);
                }
            }
            if lines.peek().is_some() {
                egui::CollapsingHeader::new("อ่านรายละเอียดเพิ่มเติม")
                    .id_salt(("release-notes", self.latest()))
                    .show(ui, |ui| {
                        for line in lines {
                            note_line(ui, p, line);
                        }
                    });
            }
        });
    }

    // A single cached app icon on a stack of isometric tiles, painted with egui.
    fn illustration(&mut self, ui: &Ui, area: Rect, p: &Palette, color: Color32) {
        let logo = crate::app_logo(ui.ctx());
        let pt = ui.painter_at(area);
        let center = area.center();
        let unit = (area.width() / 250.0).min(area.height() / 154.0).min(1.4);
        let at = |x, y| center + vec2(x, y) * unit;
        let block = |x: f32, y: f32, w: f32, h: f32, c: Color32| {
            let face = |vertices: [egui::Pos2; 4], fill| {
                pt.add(egui::Shape::convex_polygon(
                    vertices.to_vec(),
                    fill,
                    Stroke::NONE,
                ));
            };
            let [a, b, c1, d] = [
                at(x - w, y),
                at(x, y - w * 0.42),
                at(x + w, y),
                at(x, y + w * 0.42),
            ];
            let depth = vec2(0.0, h * unit);
            face([a, d, d + depth, a + depth], mix(c, Color32::BLACK, 0.30));
            face([d, c1, c1 + depth, d + depth], mix(c, Color32::BLACK, 0.57));
            face([a, b, c1, d], c);
        };
        block(0.0, 36.0, 65.0, 11.0, mix(p.surface, color, 0.32));
        block(0.0, 32.0, 65.0, 3.0, color);
        block(0.0, 23.0, 65.0, 9.0, mix(p.surface, color, 0.24));
        block(0.0, 22.0, 47.0, 1.0, mix(p.surface, color, 0.46));
        block(-78.0, -20.0, 12.0, 11.0, p.gold);
        block(76.0, -40.0, 9.0, 8.0, p.mint);
        block(96.0, 16.0, 15.0, 14.0, p.sky);
        for (x, y) in [(-51.0, -53.0), (-102.0, 21.0), (63.0, -7.0), (29.0, 63.0)] {
            for v in [vec2(3.0, 0.0), vec2(0.0, 3.0)] {
                pt.line_segment(
                    [at(x, y) - v * unit, at(x, y) + v * unit],
                    Stroke::new(1.4_f32, alpha(color, 185)),
                );
            }
        }
        pt.image(
            logo.id(),
            Rect::from_center_size(at(0.0, -19.0), vec2(110.0, 110.0) * unit),
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

fn ink(p: &Palette, color: Color32) -> Color32 {
    if p.text.r() < 128 {
        mix(color, p.text, 0.62)
    } else {
        color
    }
}

// Release notes use Markdown headings, bullets and a two-column file table.
fn note_line(ui: &mut Ui, p: &Palette, line: &str) {
    let heading = line.starts_with('#');
    let raw = line.trim_start_matches('#').trim().trim_matches('|');
    let mut text = raw
        .replace("**", "")
        .replace('`', "")
        .replace(" | ", "  ·  ");
    if let Some(rest) = text.strip_prefix("- ") {
        text = format!("•  {rest}");
    }
    let rich = if heading {
        RichText::new(text).strong().color(p.text).size(14.0)
    } else {
        RichText::new(text.trim()).color(p.muted).size(13.0)
    };
    ui.add(egui::Label::new(rich).wrap());
}

fn protocols(ui: &mut Ui, p: &Palette) {
    theme::card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        theme::section(ui, theme::NavIcon::Info, "Minecraft Java ที่รองรับ", p);
        ui.separator();
        for version in disiscraft::version::SUPPORTED {
            let protocol = version.protocol;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(disiscraft::version::label(protocol))
                        .strong()
                        .size(14.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    theme::pill(
                        ui,
                        format!("โปรโตคอล {protocol}"),
                        ink(p, p.mint),
                        p.surface_alt,
                        Some(p.border_soft),
                    );
                });
            });
        }
    });
}
