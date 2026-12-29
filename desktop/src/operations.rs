use eframe::egui;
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
    pub fn schedule(&mut self, ui: &mut egui::Ui) {
        ui.heading("ตารางเวลา");
        ui.label("ตั้งให้โปรไฟล์ทั้งหมดเริ่มหรือหยุดหลังเวลาที่กำหนด ขณะโปรแกรมเปิดอยู่");
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.minutes)
                    .range(1..=10080)
                    .suffix(" นาที"),
            );
            for (name, start) in [("ตั้งเวลาเริ่ม", true), ("ตั้งเวลาหยุด", false)]
            {
                if ui.button(name).clicked() {
                    self.jobs
                        .push((now() + 60 * u64::from(self.minutes.max(1)), start));
                }
            }
        });
        let current = now();
        self.jobs.retain(|(time, start)| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} ในอีก {} นาที",
                    if *start {
                        "เริ่มทั้งหมด"
                    } else {
                        "หยุดทั้งหมด"
                    },
                    time.saturating_sub(current).div_ceil(60)
                ));
                !ui.button("ยกเลิก").clicked()
            })
            .inner
        });
        ui.ctx().request_repaint_after(Duration::from_secs(30));
    }
    pub fn income(&mut self, ui: &mut egui::Ui) {
        ui.heading("รายได้ในเกม");
        ui.label(format!(
            "ยอดรวม {} เหรียญ",
            self.entries
                .iter()
                .map(|(_, a)| i128::from(*a))
                .sum::<i128>()
        ));
        ui.label("ชื่อรายการ");
        ui.text_edit_singleline(&mut self.note);
        ui.label("จำนวนเหรียญที่ได้รับ");
        ui.text_edit_singleline(&mut self.amount);
        if ui.button("บันทึกรายรับ").clicked() {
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
                self.message = "กรอกชื่อรายการและจำนวนเต็มบวก".into();
            }
        }
        ui.label(&self.message);
        for (note, amount) in self.entries.iter().rev() {
            ui.label(format!("{note}   +{amount}"));
        }
    }
}
