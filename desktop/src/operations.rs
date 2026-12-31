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
}

impl Operations {
    pub fn schedule(&mut self, ui: &mut egui::Ui, p: &Palette) {
        theme::pair(
            ui,
            self,
            |this, ui| this.new_job(ui, p),
            |this, ui| this.queue(ui, p),
        );
    }

    fn new_job(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let id = egui::Id::new("schedule-draft");
        let mut minutes = ui.data(|data| data.get_temp::<u32>(id)).unwrap_or(15);
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, theme::NavIcon::Schedule, "เพิ่มกำหนดการ", p);
            theme::hint(ui, "คำสั่งจะทำงานครั้งเดียวกับทุกโปรไฟล์เมื่อเปิดแอปค้างไว้", p);
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (label, mins) in [
                    ("5 นาที", 5),
                    ("15 นาที", 15),
                    ("30 นาที", 30),
                    ("1 ชั่วโมง", 60),
                    ("3 ชั่วโมง", 180),
                ] {
                    if theme::chip(ui, minutes == mins, label, p).clicked() {
                        minutes = mins;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("ทำงานในอีก");
                ui.add(
                    egui::DragValue::new(&mut minutes)
                        .range(1..=10080)
                        .suffix(" นาที"),
                );
            });
            ui.horizontal_wrapped(|ui| {
                if theme::primary_button(ui, "ตั้งเวลาเริ่มทั้งหมด", p).clicked()
                {
                    self.jobs
                        .push((now() + 60 * u64::from(minutes.max(1)), true));
                }
                if theme::danger_button(ui, "ตั้งเวลาหยุดทั้งหมด", p).clicked()
                {
                    self.jobs
                        .push((now() + 60 * u64::from(minutes.max(1)), false));
                }
            });
        });
        ui.data_mut(|data| data.insert_temp(id, minutes));
    }
    fn queue(&mut self, ui: &mut egui::Ui, p: &Palette) {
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
                    RichText::new("ยังไม่มีคิวตั้งเวลา เลือกระยะเวลาและคำสั่งเพื่อเพิ่มรายการ").color(p.muted),
                );
            }
            let current = now();
            self.jobs.retain(|(time, start)| {
                let left = time.saturating_sub(current);
                let countdown =
                    format!("{:02}:{:02}:{:02}", left / 3600, left / 60 % 60, left % 60);
                let mut keep = true;
                theme::inner_card(p).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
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
                        theme::pill(ui, countdown, p.gold, p.surface, Some(p.border));
                        if theme::danger_button(ui, "ยกเลิก", p).clicked() {
                            keep = false;
                        }
                    });
                });
                keep
            });
        });
        if !self.jobs.is_empty() {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }
}
