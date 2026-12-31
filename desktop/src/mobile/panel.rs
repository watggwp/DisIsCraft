use super::*;
use crate::{
    theme::{self, Palette},
    Dashboard, NavIcon,
};
use egui::{RichText, Ui};

impl Dashboard {
    pub(crate) fn browser_access(&mut self, ctx: &egui::Context) {
        let Some(web) = &self.mobile else { return };
        let clients = web.clients().len();
        let p = Palette::from_rgb(self.background, self.accent);
        if clients > 0 {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        egui::TopBottomPanel::top("lan-access").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::status_dot(ui, p.mint, false);
                ui.strong(format!("เปิด LAN  ·  เชื่อมต่อ {clients} แท็บ"));
                if ui.button("จัดการ").clicked() {
                    self.view.page = crate::Page::Mobile;
                }
                if ui.button("ปิดเว็บ").clicked() {
                    self.mobile = None;
                    self.notify("ปิดเว็บและตัดการเชื่อมต่อทั้งหมดแล้ว");
                }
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
            theme::section(ui,NavIcon::Info,"เปิดใช้ได้หลายเครื่อง",p);
            let steps = [
                "เชื่อมต่ออุปกรณ์กับ LAN เดียวกัน",
                "เปิดที่อยู่เว็บพร้อมพอร์ตเพื่อเข้าใช้งานทันที",
                "แต่ละแท็บเลือกหน้าและบอทได้เอง ทุกคนใช้บอทชุดเดียวกัน",
            ];
            for (i,line) in steps.iter().enumerate() {
                ui.horizontal(|ui| {
                    theme::pill(ui,(i+1).to_string(),p.accent,p.accent_soft,None);
                    ui.add(egui::Label::new(*line).wrap());
                });
            }
            ui.separator();
            let warning = "ทุกคนใน LAN ที่เปิดลิงก์จะควบคุมบอทได้ทันที\nHTTP ไม่เข้ารหัส ใช้เฉพาะเครือข่ายที่ไว้ใจ\nห้ามทำ port forwarding ออกอินเทอร์เน็ต";
            ui.add(egui::Label::new(RichText::new(warning).color(p.gold)).wrap());
        });
    }

    fn lan_settings(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Palette) {
        theme::card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            theme::section(ui, NavIcon::Mobile, "เว็บควบคุมผ่าน LAN", p);
            let running = self.mobile.is_some();
            if remote(ctx) {
                ui.label("จัดการเว็บและพอร์ตได้ที่เครื่องหลักเท่านั้น");
                if ui.button("ออกจากแท็บนี้").clicked() {
                    let id=ctx.data(|d|d.get_temp::<Uuid>(egui::Id::new("lan-session")));
                    if let (Some(web),Some(id))=(&self.mobile,id){web.disconnect(id);}
                }
                return;
            }
            let clients=self.mobile.as_ref().map(Mobile::clients).unwrap_or_default();
            let (status,color)=if running {
                (format!("เชื่อมต่อ {} / {MAX_CLIENTS} แท็บ",clients.len()),p.mint)
            } else { ("ปิดอยู่".into(),p.muted) };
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
                        .char_limit(16)
                        .hint_text("8765"),
                );
                if running {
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
            if let Some(web) = &mut self.mobile {
                ui.separator();
                ui.label("ที่อยู่สำหรับเปิดในเบราว์เซอร์");
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&web.url).strong().size(16.).color(p.accent));
                    if ui.button("คัดลอก").clicked() {
                        ctx.copy_text(web.url.clone());
                    }
                });
                {
                    ui.separator();
                    ui.strong("แท็บที่เชื่อมต่อ");
                    if clients.is_empty(){
                        theme::hint(ui,"ยังไม่มีผู้ใช้งาน เปิด URL ด้านบนจากมือถือหรือคอมอีกเครื่องได้เลย",p);
                    } else {
                        for (id,number,ip) in clients {
                            ui.push_id(id,|ui|ui.horizontal_wrapped(|ui| {
                                ui.label(format!("#{number}  ·  {ip}"));
                                if ui.button("ตัดการเชื่อมต่อ").clicked(){web.disconnect(id);}
                            }));
                        }
                        theme::hint(ui,"แท็บที่ถูกตัดสามารถเปิดเว็บใหม่ได้ กดปิดเว็บเพื่อหยุดรับทุกเครื่อง",p);
                    }
                }
            } else {
                ui.collapsing("กำหนด IP", |ui| {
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
