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
    note: String,
    amount: String,
    minutes: u32,
    message: String,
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

    pub fn income(&mut self, ui: &mut egui::Ui, p: &Palette) {
        theme::page_header(
            ui,
            theme::NavIcon::Income,
            "บันทึกรายได้ในเกม",
            "สมุดบันทึกยอดเหรียญจากฟาร์มหรือการค้าขายสำหรับติดตามผลรายวัน",
            p,
        );
        let total = self
            .entries
            .iter()
            .map(|(_, a)| i128::from(*a))
            .sum::<i128>();

        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("ยอดเหรียญสะสมทั้งหมด").color(p.muted).size(13.0));
                    ui.label(
                        RichText::new(format!("{total} เหรียญ"))
                            .size(30.0)
                            .strong()
                            .color(p.gold),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    theme::pill(
                        ui,
                        format!("{} รายการ", self.entries.len()),
                        p.violet,
                        p.surface_alt,
                        Some(p.border),
                    );
                });
            });
        });

        ui.add_space(8.0);
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("เพิ่มรายการใหม่").strong().size(15.5));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("ชื่อรายการ").color(p.muted).size(12.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.note)
                            .hint_text("เช่น ขายผลผลิต / ฟาร์มม็อบ")
                            .desired_width(220.0),
                    );
                });
                ui.vertical(|ui| {
                    ui.label(RichText::new("จำนวนเหรียญ").color(p.muted).size(12.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.amount)
                            .hint_text("เช่น 500")
                            .desired_width(130.0),
                    );
                });
                ui.vertical(|ui| {
                    ui.add_space(18.0);
                    if theme::primary_button(ui, "+ บันทึกรายรับ", p).clicked() {
                        if let Some(a) = self
                            .amount
                            .trim()
                            .parse::<i64>()
                            .ok()
                            .filter(|a| *a > 0 && !self.note.trim().is_empty())
                        {
                            self.entries.push((self.note.trim().into(), a));
                            self.note.clear();
                            self.amount.clear();
                            self.message.clear();
                        } else {
                            self.message = "กรอกชื่อรายการและจำนวนเหรียญที่เป็นจำนวนเต็มบวก".into();
                        }
                    }
                });
            });
            if !self.message.is_empty() {
                ui.colored_label(p.coral, &self.message);
            }
        });

        ui.add_space(8.0);
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("ประวัติรายการ").strong().size(15.5));
            ui.add_space(4.0);
            if self.entries.is_empty() {
                ui.label(RichText::new("ยังไม่มีบันทึกรายรับ").color(p.muted));
            }
            let mut remove_idx = None;
            for (idx, (note, amount)) in self.entries.iter().enumerate().rev() {
                theme::inner_card(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        theme::status_dot(ui, p.mint, false);
                        ui.label(RichText::new(note).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("ลบ").clicked() {
                                remove_idx = Some(idx);
                            }
                            theme::pill(
                                ui,
                                format!("+{amount}"),
                                p.mint,
                                p.surface,
                                Some(p.border),
                            );
                        });
                    });
                });
            }
            if let Some(i) = remove_idx {
                self.entries.remove(i);
            }
        });
    }
}
