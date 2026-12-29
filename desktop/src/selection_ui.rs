use super::*;

impl Dashboard {
    pub(crate) fn bot_dropdowns(&mut self, ui: &mut egui::Ui, all: bool) {
        let servers: std::collections::BTreeSet<_> = self.sessions.iter().map(|s| s.address.clone()).collect();
        if self.control_server.as_ref().is_some_and(|a| !servers.contains(a)) { self.control_server = None; }
        if self.selected_bot.as_ref().is_some_and(|(a,p)| !self.sessions.iter().any(|s| &s.address==a && &s.player==p) || self.control_server.as_ref().is_some_and(|server| server!=a)) { self.selected_bot=None; }
        ui.horizontal_wrapped(|ui| {
            ui.label("เซิร์ฟเวอร์");
            egui::ComboBox::from_id_salt("server-filter").selected_text(self.control_server.as_deref().unwrap_or("ทุกเซิร์ฟเวอร์")).show_ui(ui, |ui| {
                if ui.selectable_value(&mut self.control_server, None, "ทุกเซิร์ฟเวอร์").changed() { self.selected_bot=None; }
                for a in servers {
                    if ui.selectable_value(&mut self.control_server, Some(a.clone()), a).changed() { self.selected_bot=None; }
                }
            });
            ui.label("บอท");
            egui::ComboBox::from_id_salt("bot-filter").selected_text(self.selected_bot.as_ref().map(|(_,p)|p.as_str()).unwrap_or(if all {"ทั้งหมด"} else {"เลือกบอท"})).show_ui(ui, |ui| {
                if all { ui.selectable_value(&mut self.selected_bot,None,"ทั้งหมดในเซิร์ฟเวอร์ที่เลือก"); }
                for s in self.sessions.iter().filter(|s| self.control_server.as_ref().is_none_or(|a|a==&s.address)) {
                    ui.selectable_value(&mut self.selected_bot,Some((s.address.clone(),s.player.clone())),format!("{} · {}",s.player,s.address));
                }
            });
        });
    }

    pub(crate) fn selected_indices(&self) -> Vec<usize> {
        self.sessions.iter().enumerate().filter(|(_,s)| self.control_server.as_ref().is_none_or(|a| a==&s.address) && self.selected_bot.as_ref().is_none_or(|(a,p)|a==&s.address && p==&s.player)).map(|(i,_)|i).collect()
    }

    pub(crate) fn compact_manual(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &theme::Palette) {
        theme::page_header(ui,NavIcon::Manual,"ควบคุมบอท","เลือกเซิร์ฟเวอร์และบอท หรือสั่งพร้อมกันทั้งหมดในกลุ่มที่เลือก",pal);
        self.bot_dropdowns(ui,true);
        let targets=self.selected_indices();
        ui.label(format!("เลือก {} ตัว", targets.len()));
        ui.horizontal_wrapped(|ui| {
            if ui.button("เริ่มที่เลือก").clicked() { for &i in &targets { self.sessions[i].start(&self.runtime,ctx); } }
            if ui.button("หยุดที่เลือก").clicked() { for &i in &targets { self.sessions[i].stop(); } }
            if ui.button("เปิดกระเป๋า").clicked() { self.page=Page::Inventory; }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("ข้อความถึงบอทที่เลือก");
            ui.text_edit_singleline(&mut self.broadcast_chat);
            if ui.add_enabled(!targets.is_empty() && !self.broadcast_chat.trim().is_empty(),egui::Button::new("ส่งข้อความ")).clicked() {
                let msg=std::mem::take(&mut self.broadcast_chat);
                let sent=targets.iter().filter(|&&i|self.sessions[i].send_chat(&msg).is_ok()).count();
                self.notify(format!("ส่งข้อความสำเร็จ {sent}/{} ตัว",targets.len()));
            }
        });
        ui.collapsing("การเก็บข้อความเซิร์ฟเวอร์",|ui| {
            ui.label("เก็บในหน่วยความจำเฉพาะบอทที่ติ๊กไว้ ปิดแล้วล้างข้อความเดิมทันที");
            ui.horizontal_wrapped(|ui| {
                for (label,keep) in [("เก็บของกลุ่มที่เลือก",true),("ไม่เก็บของกลุ่มที่เลือก",false)] {
                    if ui.button(label).clicked() { for &i in &targets {self.sessions[i].keep_chat=keep; self.sessions[i].trim_chat();} }
                }
                ui.menu_button("เลือกบอทที่จะเก็บข้อความ",|ui| {
                    egui::ScrollArea::vertical().max_height(260.0).show(ui,|ui| {
                        for s in &mut self.sessions {
                            ui.push_id((&s.address,&s.player),|ui| {
                                ui.checkbox(&mut s.keep_chat,format!("{} · {}",s.player,s.address));
                                if s.keep_chat { ui.add(egui::DragValue::new(&mut s.chat_limit).range(1..=500).suffix(" ข้อความ")); }
                            });
                            s.trim_chat();
                        }
                    });
                });
            });
        });
        if let Some((a,p))=&self.selected_bot {
            if let Some(s)=self.sessions.iter_mut().find(|s| &s.address==a && &s.player==p) { theme::card(pal).show(ui,|ui|s.manual(ui,pal)); }
        } else {
            ui.horizontal_wrapped(|ui| {
                for (label,cmd) in [("เดินหน้า","forward"),("ถอย","back"),("ซ้าย","left"),("ขวา","right"),("กระโดด","jump"),("ใช้ของ","use"),("หยุดเคลื่อนไหว","stop")] {
                    if ui.button(label).clicked() {
                        let sent=targets.iter().filter(|&&i| self.sessions[i].control_action(cmd)).count();
                        self.notify(format!("ส่งคำสั่งสำเร็จ {sent}/{} ตัว (ต้องออนไลน์และรองรับการควบคุม)",targets.len()));
                    }
                }
            });
            ui.label("เลือกบอทหนึ่งตัวเพื่อดูแชต ชุดคำสั่ง และกระเป๋าของตัวนั้น");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_name_on_different_servers_is_scoped_correctly() {
        let rt=tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let mut d=Dashboard::new(rt);
        d.sessions=vec![session::Session::saved("one:25565".into(),"Bot".into(),779),session::Session::saved("two:25565".into(),"Bot".into(),779)];
        assert_eq!(d.selected_indices(),vec![0,1]);
        d.control_server=Some("two:25565".into());
        assert_eq!(d.selected_indices(),vec![1]);
        d.selected_bot=Some(("one:25565".into(),"Bot".into()));
        assert!(d.selected_indices().is_empty());
        d.control_server=None;
        assert_eq!(d.selected_indices(),vec![0]);
    }
}
