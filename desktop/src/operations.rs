use crate::theme::{self, Palette};
use eframe::egui::{self, RichText};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default)]
pub struct Operations {
    pub jobs: Vec<(u64, bool)>,
    pub entries: Vec<(String, i64)>,
    minutes: u32,
}

impl Operations {
    pub fn schedule(&mut self, ui: &mut egui::Ui, p: &Palette) {
        theme::page_header(
            ui,
            theme::NavIcon::Schedule,
            "ตารางเวลาอัตโนมัติ",
            "ตั้งเวลาให้โปรไฟล์ทั้งหมดเริ่มทำงานหรือหยุดเชื่อมต่ออัตโนมัติขณะที่เปิดโปรแกรมอยู่",
            p,
        );
        if self.minutes == 0 {
            self.minutes = 15;
        }
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("เพิ่มคำสั่งตั้งเวลาใหม่").strong().size(15.5));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("เลือกเวลาด่วน:").color(p.muted));
                for (label, mins) in [
                    ("5 นาที", 5),
                    ("15 นาที", 15),
                    ("30 นาที", 30),
                    ("1 ชั่วโมง", 60),
                    ("3 ชั่วโมง", 180),
                ] {
                    if ui
                        .selectable_label(self.minutes == mins, label)
                        .clicked()
                    {
                        self.minutes = mins;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("กำหนดเอง");
                ui.add(
                    egui::DragValue::new(&mut self.minutes)
                        .range(1..=10080)
                        .suffix(" นาที"),
                );
                if theme::primary_button(ui, "ตั้งเวลาเริ่มทั้งหมด", p).clicked() {
                    self.jobs
                        .push((now() + 60 * u64::from(self.minutes.max(1)), true));
                }
                if theme::danger_button(ui, "ตั้งเวลาหยุดทั้งหมด", p).clicked() {
                    self.jobs
                        .push((now() + 60 * u64::from(self.minutes.max(1)), false));
                }
            });
        });

        ui.add_space(8.0);
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(format!("รายการที่รอทำงาน ({})", self.jobs.len()))
                    .strong()
                    .size(15.5),
            );
            ui.add_space(4.0);
            if self.jobs.is_empty() {
                ui.label(
                    RichText::new("ยังไม่มีคิวตั้งเวลา เลือกช่วงเวลาด้านบนเพื่อเพิ่มรายการ")
                        .color(p.muted),
                );
            }
            let current = now();
            self.jobs.retain(|(time, start)| {
                let mins_left = time.saturating_sub(current).div_ceil(60);
                let mut keep = true;
                theme::inner_card(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        theme::status_dot(ui, if *start { p.mint } else { p.coral }, true);
                        ui.label(
                            RichText::new(if *start {
                                "เริ่มบอททั้งหมด"
                            } else {
                                "หยุดบอททั้งหมด"
                            })
                            .strong(),
                        );
                        theme::pill(
                            ui,
                            format!("ในอีก {mins_left} นาที"),
                            p.gold,
                            p.surface,
                            Some(p.border),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::danger_button(ui, "ยกเลิก", p).clicked() {
                                keep = false;
                            }
                        });
                    });
                });
                keep
            });
        });
        ui.ctx().request_repaint_after(Duration::from_secs(30));
    }

}
