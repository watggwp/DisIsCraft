use super::*;
use crate::{
    theme::{self, Palette},
    Dashboard, NavIcon,
};
use egui::{RichText, Ui};

impl Dashboard {
    // Do not render this panel in the browser. An approval is tied to the
    // request displayed when the user pressed the button, even if it expires.
    pub(crate) fn browser_access(&self, ctx: &egui::Context) {
        let Some(web) = &self.mobile else { return };
        let Some(device) = web.device() else { return };
        let p = Palette::from_rgb(self.background, self.accent);
        ctx.request_repaint_after(Duration::from_secs(1));
        egui::TopBottomPanel::top("lan-access").show(ctx, |ui| {
            ui.push_id(device.id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    theme::status_dot(ui, if device.approved { p.mint } else { p.gold }, false);
                    if device.approved {
                        ui.strong(format!("เว็บที่เชื่อมต่อ  ·  {}", device.ip));
                        if ui.button("ตัดการเชื่อมต่อ").clicked() {
                            web.decide(device.id, false);
                        }
                    } else {
                        ui.strong(format!("{} ขอควบคุมผ่าน LAN", device.ip));
                        ui.label("อนุญาตให้ควบคุมบอท ตั้งค่า และสำรองข้อมูลรวมถึงรหัสเกม");
                        if theme::primary_button(ui, "อนุญาต", &p).clicked() {
                            web.decide(device.id, true);
                        }
                        if ui.button("ปฏิเสธ").clicked() {
                            web.decide(device.id, false);
                        }
                    }
                });
            });
        });
    }

    pub(crate) fn mobile_view(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Palette) {
        theme::pair(
            ui,
            self,
            |this, ui| this.lan_settings(ui, ctx, p),
            |_, ui| Self::lan_help(ui, p),
        );
    }

    fn lan_help(ui: &mut Ui, p: &Palette) {
        theme::card(p).show(ui,|ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui,NavIcon::Info,"เชื่อมต่อโดยไม่ใช้รหัสผ่าน",p);
            let steps = [
                "ต่อมือถือหรือคอมอีกเครื่องเข้ากับ LAN เดียวกัน",
                "เปิดที่อยู่เว็บพร้อมพอร์ต แล้วกด “ขอเชื่อมต่อ”",
                "ตรวจ IP ที่แถบด้านบนของแอป แล้วกด “อนุญาต” ภายใน 45 วินาที",
            ];
            for (i,line) in steps.iter().enumerate() {
                ui.horizontal(|ui| {
                    theme::pill(ui,(i+1).to_string(),p.accent,p.accent_soft,None);
                    ui.add(egui::Label::new(*line).wrap());
                });
            }
            ui.separator();
            let warning = "ใช้เฉพาะ LAN ที่ไว้ใจได้ เพราะ HTTP ไม่เข้ารหัส\nอุปกรณ์ที่อนุญาตสามารถสำรองรหัสเกมได้\nปิดเว็บเมื่อใช้งานเสร็จ";
            theme::hint(ui,warning,p);
        });
    }

    fn lan_settings(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Mobile, "เว็บควบคุมผ่าน LAN", p);
            let running = self.mobile.is_some();
            let remote = remote(ctx);
            let device = self.mobile.as_ref().and_then(Mobile::device);
            let (status, color) = match device {
                Some(d) if d.approved => (format!("เชื่อมต่อแล้ว  ·  {}", d.ip), p.mint),
                Some(d) => (format!("รออนุญาต  ·  {}", d.ip), p.gold),
                None if running => ("พร้อมรับการเชื่อมต่อ".into(), p.mint),
                None => ("ปิดอยู่".into(), p.muted),
            };
            ui.horizontal_wrapped(|ui| {
                theme::status_dot(ui, color, false);
                ui.colored_label(color, status);
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("พอร์ต");
                ui.add_enabled(
                    !running,
                    egui::TextEdit::singleline(&mut self.lan_port)
                        .desired_width(76.)
                        .char_limit(5)
                        .hint_text("8765"),
                );
                if remote {
                    if theme::danger_button(ui, "ตัดการเชื่อมต่อ", p).clicked()
                    {
                        if let (Some(web), Some(d)) = (&self.mobile, device) {
                            web.decide(d.id, false);
                        }
                    }
                } else if running {
                    if theme::danger_button(ui, "ปิดเว็บ", p).clicked() {
                        self.mobile = None;
                        self.notify("ปิดเว็บและตัดการเชื่อมต่อแล้ว");
                    }
                } else if theme::primary_button(ui, "เปิดเว็บ", p).clicked() {
                    self.mobile_error.clear();
                    let Some(port) = port(&self.lan_port) else {
                        self.mobile_error = "กรอกพอร์ต 1–65535".into();
                        return;
                    };
                    match Mobile::open(&self.runtime, ctx.clone(), &self.lan_ip, port) {
                        Ok(web) => {
                            self.lan_port = port.to_string();
                            self.mobile = Some(web);
                        }
                        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                            self.mobile_error = format!("พอร์ต {port} ถูกใช้งานอยู่ ลองเปลี่ยนพอร์ต")
                        }
                        Err(e) => self.mobile_error = format!("เปิดเว็บไม่ได้  ·  {e}"),
                    }
                }
            });
            if let Some(web) = &self.mobile {
                ui.separator();
                ui.label("ที่อยู่สำหรับเปิดในเบราว์เซอร์");
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&web.url).strong().size(16.).color(p.accent));
                    if ui.button("คัดลอก").clicked() {
                        ctx.copy_text(web.url.clone());
                    }
                });
                theme::hint(ui, "เชื่อมต่อได้ครั้งละหนึ่งอุปกรณ์ ปิดเว็บก่อนเปลี่ยนพอร์ต", p);
            } else {
                ui.collapsing("เลือก IP ของเครื่องนี้เอง", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.lan_ip)
                        .hint_text("อัตโนมัติ").char_limit(15).desired_width(174.));
                    theme::hint(ui,"ถ้าใช้ VPN หรือมีหลายเครือข่าย ให้กรอก IPv4 ของเครื่องนี้ที่อยู่ในวงเดียวกับมือถือ เว้นว่างเพื่อเลือกอัตโนมัติ",p);
                });
                theme::hint(ui, "จำเฉพาะพอร์ต เมื่อเปิดแอปใหม่เว็บจะปิดอยู่เสมอ", p);
            }
            if !self.mobile_error.is_empty() {
                ui.colored_label(p.coral, &self.mobile_error);
            }
        });
    }
}
