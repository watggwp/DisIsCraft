use eframe::egui;
use ghast_client::{Account, Behavior, Client, GameVersion, SessionEnd, TickContext};
use std::sync::mpsc;
use tokio::{runtime::Runtime, sync::oneshot};

type Reading = (i32, i32, i32, i32, i32);
struct Reporter {
    driver: crate::control::Driver,
    combat: tokio::sync::watch::Receiver<(bool, bool)>,
    command: tokio::sync::watch::Receiver<Option<(String, u64)>>,
    bag: tokio::sync::watch::Sender<Vec<(usize, i32, i32)>>,
    readings: tokio::sync::watch::Sender<Option<Reading>>,
    events: mpsc::Sender<String>,
    ui: egui::Context,
}

impl Reporter {
    fn report(&self, message: String) {
        let _ = self.events.send(message);
        self.ui.request_repaint();
    }
}

impl Behavior for Reporter {
    fn interests(&self) -> ghast_client::Interests {
        if self.combat.borrow().0 {
            ghast_client::Interests::ENTITIES
        } else {
            ghast_client::Interests::NONE
        }
    }
    fn start(&mut self, _: &mut TickContext<'_>) {
        self.report("เข้าเกมแล้ว".into());
    }
    fn tick(&mut self, ctx: &mut TickContext<'_>) {
        self.driver.tick(ctx);
        if ctx.tick() % 20 != 0 {
            return;
        }
        if let Some((cmd, seconds)) = &*self.command.borrow() {
            if ctx.tick() > 0 && ctx.tick() % (20 * seconds.max(&1)) == 0 {
                ctx.chat(cmd.clone());
            }
        }
        let bag: Vec<_> = (0..ctx.inventory().slot_count())
            .filter_map(|slot| {
                ctx.inventory()
                    .slot(slot)
                    .map(|stack| (slot, stack.id(), stack.count()))
            })
            .collect();
        if self.bag.send_if_modified(|old| {
            if *old == bag {
                false
            } else {
                *old = bag;
                true
            }
        }) {
            self.ui.request_repaint();
        }
        let (attack, protect) = *self.combat.borrow();
        if attack {
            let inv = ctx.inventory();
            let worn = protect
                && inv.held().is_some_and(|s| {
                    s.max_damage(inv.version())
                        .is_some_and(|max| max - s.damage_value(inv.version()) <= 5)
                });
            if !worn {
                if let Some(hit) = ctx.target_entity() {
                    let mob = ctx
                        .entities()
                        .and_then(|entities| entities.get(hit.id))
                        .is_some_and(|e| !e.is_player() && e.health().is_some_and(|hp| hp > 0.));
                    if mob {
                        ctx.attack(hit.id);
                    }
                }
            }
        }
        let p = ctx.pose().pos;
        let h = ctx.health();
        let value = (
            h.health.round() as i32,
            h.food,
            p.x.floor() as i32,
            p.y.floor() as i32,
            p.z.floor() as i32,
        );
        if self.readings.send_if_modified(|old| {
            if *old == Some(value) {
                false
            } else {
                *old = Some(value);
                true
            }
        }) {
            self.ui.request_repaint();
        }
    }
}

pub struct Session {
    pub version: u16,
    selected: tokio::sync::watch::Receiver<u16>,
    reconnect: bool,
    attempts: u8,
    retry_at: Option<std::time::Instant>,
    input: mpsc::SyncSender<crate::control::Input>,
    script: String,
    feedback: String,
    combat: tokio::sync::watch::Sender<(bool, bool)>,
    bag: tokio::sync::watch::Receiver<Vec<(usize, i32, i32)>>,
    command: tokio::sync::watch::Sender<Option<(String, u64)>>,
    click_slot: i16,
    draft: String,
    seconds: u64,
    pub player: String,
    pub address: String,
    readings: tokio::sync::watch::Receiver<Option<Reading>>,
    restart: bool,
    stop: Option<oneshot::Sender<()>>,
    events: mpsc::Receiver<String>,
    status: String,
    ended: bool,
}

impl Session {
    pub fn manual(&mut self, ui: &mut egui::Ui) {
        if *self.selected.borrow() == 774 {
            ui.label(format!(
                "{} · 1.21.11 รองรับการเข้าเกมและคงการเชื่อมต่อ",
                self.player
            ));
            return;
        }
        use crate::control::{Action, Input};
        ui.heading(&self.player);
        ui.label(&self.address);
        if self.metric() != 1 {
            ui.label("รอบอทเข้าเกมเพื่อใช้งาน");
            return;
        }
        let mut input = None;
        ui.horizontal_wrapped(|ui| {
            for (label, dir) in [
                ("เดินหน้า", "forward"),
                ("ถอย", "back"),
                ("ซ้าย", "left"),
                ("ขวา", "right"),
                ("กระโดด", "jump"),
            ] {
                if ui.button(label).clicked() {
                    input =
                        crate::control::movement(dir).map(|c| Input::Run(vec![Action::Move(c)]));
                }
            }
        });
        ui.label("ช่องลัด");
        ui.horizontal_wrapped(|ui| {
            for n in 0..9 {
                if ui.button((n + 1).to_string()).clicked() {
                    input = Some(Input::Run(vec![Action::Slot(n)]));
                }
            }
            if ui.button("ใช้ของในมือ").clicked() {
                input = Some(Input::Run(vec![Action::Use]));
            }
        });
        ui.collapsing("ชุดคำสั่ง", |ui| {
            ui.label(
                "หนึ่งขั้นตอนต่อบรรทัด เช่น slot 1, move forward, wait 2, use, close หรือ say ตามด้วยข้อความ",
            );
            ui.text_edit_multiline(&mut self.script);
            if ui.button("เรียกใช้").clicked() {
                match crate::control::parse(&self.script) {
                    Ok(actions) => input = Some(Input::Run(actions)),
                    Err(e) => self.feedback = e,
                }
            }
        });
        if ui.button("หยุดการเคลื่อนไหวและชุดคำสั่ง").clicked()
        {
            input = Some(Input::Stop);
        }
        if let Some(msg) = input {
            self.feedback = if self.input.try_send(msg).is_ok() {
                "ส่งคำสั่งแล้ว"
            } else {
                "ยังส่งไม่ได้ ลองอีกครั้ง"
            }
            .into();
        }
        ui.label(&self.feedback);
    }
    pub fn tools(&mut self, ui: &mut egui::Ui, inventory: bool) {
        if *self.selected.borrow() == 774 {
            ui.label(format!(
                "{} · เครื่องมือในเกมรองรับ 26.4 และ 26.4.1",
                self.player
            ));
            return;
        }
        ui.heading(format!("{} · {}", self.player, self.address));
        if self.metric() != 1 {
            ui.label("รอบอทเข้าเกม");
            return;
        }
        if inventory {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.click_slot)
                        .range(0..=255)
                        .prefix("ช่อง "),
                );
                for (label, right) in [("คลิกซ้าย", false), ("คลิกขวา", true)]
                {
                    if ui.button(label).clicked() {
                        let _ = self.input.try_send(crate::control::Input::Run(vec![
                            crate::control::Action::Click(self.click_slot, right),
                        ]));
                    }
                }
                if ui.button("ปิดหน้าต่างในเกม").clicked() {
                    let _ = self.input.try_send(crate::control::Input::Run(vec![
                        crate::control::Action::Close,
                    ]));
                }
            });
            let bag = self.bag.borrow();
            if bag.is_empty() {
                ui.label("ไม่มีสิ่งของในช่องที่ได้รับ");
            }
            for (slot, id, count) in bag.iter() {
                ui.label(format!("ช่อง {slot}   ·   ไอเทม #{id}   × {count}"));
            }
        } else {
            let (mut attack, mut protect) = *self.combat.borrow();
            let changed = ui.checkbox(&mut attack, "โจมตีม็อบที่อยู่ตรงเป้า").changed();
            if ui
                .checkbox(&mut protect, "พักการโจมตีเมื่อของในมือเหลือความทนทาน 5 หรือน้อยกว่า")
                .changed()
                || changed
            {
                self.combat.send_replace((attack, protect));
            }
            ui.label("ข้อความหรือคำสั่ง");
            ui.text_edit_singleline(&mut self.draft);
            ui.add(
                egui::DragValue::new(&mut self.seconds)
                    .range(1..=86400)
                    .suffix(" วินาที"),
            );
            if ui
                .add_enabled(
                    !self.draft.trim().is_empty() && self.draft.chars().count() <= 256,
                    egui::Button::new("ใช้คำสั่งตามรอบ"),
                )
                .clicked()
            {
                self.command
                    .send_replace(Some((self.draft.trim().into(), self.seconds)));
            }
            let active = self.command.borrow().clone();
            if let Some((cmd, sec)) = active {
                ui.label(format!("{cmd} · ทุก {sec} วินาที"));
                if ui.button("ปิดคำสั่ง").clicked() {
                    self.command.send_replace(None);
                }
            }
        }
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn saved(address: String, player: String, version: u16) -> Self {
        let (_, selected) = tokio::sync::watch::channel(version);
        let (input, _) = mpsc::sync_channel(8);
        let (combat, _) = tokio::sync::watch::channel((false, true));
        let (_, bag) = tokio::sync::watch::channel(Vec::new());
        let (command, _) = tokio::sync::watch::channel(None);
        let (_, events) = mpsc::channel();
        let (_, readings) = tokio::sync::watch::channel(None);
        Self {
            address,
            version,
            selected,
            player,
            events,
            bag,
            combat,
            input,
            script: String::new(),
            feedback: String::new(),
            command,
            click_slot: 0,
            draft: String::new(),
            seconds: 60,
            readings,
            stop: None,
            restart: false,
            reconnect: false,
            attempts: 0,
            retry_at: None,
            ended: true,
            status: "ออฟไลน์".into(),
        }
    }
    pub fn active(&self, player: &str, address: &str) -> bool {
        !self.ended
            && self.player.eq_ignore_ascii_case(player)
            && self.address.eq_ignore_ascii_case(address)
    }

    pub fn connect(
        runtime: &Runtime,
        ui: egui::Context,
        address: String,
        player: String,
        version: u16,
    ) -> Result<Self, String> {
        if player.is_empty()
            || player.len() > 16
            || !player
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err("ชื่อผู้เล่นต้องยาว 1–16 ตัว ใช้ A–Z, a–z, 0–9 หรือ _".into());
        }
        let target = address.parse().map_err(|e| format!("ที่อยู่ไม่ถูกต้อง: {e}"))?;
        let account = Account::offline(&player).map_err(|e| e.to_string())?;
        let (active, selected) = tokio::sync::watch::channel(version);
        let endpoint = address.clone();
        let name = player.clone();
        let (input, manual) = mpsc::sync_channel(8);
        let (combat, rules) = tokio::sync::watch::channel((false, true));
        let (inventory, bag) = tokio::sync::watch::channel(Vec::new());
        let (command, automation) = tokio::sync::watch::channel(None);
        let (metrics, readings) = tokio::sync::watch::channel(None);
        let (stop, cancel) = oneshot::channel();
        let (tx, events) = mpsc::channel();
        runtime.spawn(async move {
            let mut reporter = Reporter {
                events: tx,
                readings: metrics,
                command: automation,
                bag: inventory,
                combat: rules,
                driver: crate::control::Driver::new(manual),
                ui: ui.clone(),
            };
            let mut chosen = version;
            let work = async {
                if let Err(message) = crate::pacing::admit(&endpoint).await {
                    return message.into();
                }
                if chosen == 0 {
                    let mut options = ghast_client::status::StatusOptions::default();
                    options.ping = false;
                    options.timeout = std::time::Duration::from_secs(5);
                    chosen = match ghast_client::status::status_with(
                        &target,
                        &ghast_client::connect::Connector::new(),
                        &options,
                    )
                    .await
                    {
                        Ok(s) => match s.protocol {
                            Some(p @ (774 | 778 | 779)) => p as u16,
                            Some(p) => {
                                return format!("Auto พบโปรโตคอล {p} ที่ยังไม่รองรับ กรุณาเลือกรุ่นด้วยตัวเอง")
                            }
                            None => 779,
                        },
                        Err(_) => 779,
                    };
                }
                active.send_replace(chosen);
                if chosen != 774 {
                    let client = Client::new(
                        target,
                        if chosen == 778 {
                            GameVersion::V26_4
                        } else {
                            GameVersion::V26_4_1
                        },
                        account,
                    );
                    let reason = match client.run(&mut reporter).await {
                        Ok(SessionEnd::Shutdown) => "หยุดแล้ว".into(),
                        Ok(SessionEnd::Kicked { reason, .. }) => reason,
                        Ok(end) => format!("จบการเชื่อมต่อ: {end:?}"),
                        Err(error) => error.to_string(),
                    };
                    if crate::pacing::refused(&reason)
                        || version != 0
                        || !crate::legacy::requires_774(&reason)
                    {
                        return reason;
                    }
                    reporter.report("เซิร์ฟเวอร์ระบุ 1.21.11 กำลังเชื่อมต่อใหม่…".into());
                    if let Err(message) = crate::pacing::admit(&endpoint).await {
                        return message.into();
                    }
                    active.send_replace(774);
                }
                let events = reporter.events.clone();
                let repaint = ui.clone();
                match crate::legacy::run(&endpoint, &name, move || {
                    let _ = events.send("เข้าเกมแล้ว".into());
                    repaint.request_repaint();
                })
                .await
                {
                    Err(e) => e.to_string(),
                    Ok(()) => "สิ้นสุดการเชื่อมต่อ".into(),
                }
            };
            let reason = tokio::select! { _=cancel=>"หยุดแล้ว".into(), reason=work=>reason };
            if crate::pacing::refused(&reason) {
                crate::pacing::pause(&endpoint);
                reporter.report(crate::pacing::NOTICE.into());
            } else {
                reporter.report(reason);
            }
            drop(reporter);
            ui.request_repaint();
        });
        Ok(Self {
            player,
            address,
            version,
            selected,
            readings,
            restart: false,
            reconnect: false,
            attempts: 0,
            retry_at: None,
            bag,
            combat,
            input,
            script: String::new(),
            feedback: String::new(),
            command,
            click_slot: 0,
            draft: String::new(),
            seconds: 60,
            stop: Some(stop),
            events,
            status: "กำลังเข้าสู่ระบบ…".into(),
            ended: false,
        })
    }

    pub fn refresh(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        let finished = loop {
            match self.events.try_recv() {
                Ok(message) => {
                    if message == crate::pacing::NOTICE {
                        self.reconnect = false;
                        self.restart = false;
                        self.retry_at = None;
                    }
                    self.status = message;
                }
                Err(mpsc::TryRecvError::Empty) => break false,
                Err(mpsc::TryRecvError::Disconnected) => break true,
            }
        };
        if !finished && self.status == "เข้าเกมแล้ว" {
            self.attempts = 0;
        }
        if finished && !self.ended && !self.restart && self.reconnect && self.attempts < 3 {
            let delay = std::time::Duration::from_secs(5u64 << self.attempts);
            self.retry_at = Some(std::time::Instant::now() + delay);
            ctx.request_repaint_after(delay);
        }
        self.ended = finished;
        if finished {
            self.stop.take();
            if self
                .retry_at
                .is_some_and(|at| std::time::Instant::now() >= at)
            {
                self.retry_at = None;
                self.attempts += 1;
                self.start(runtime, ctx);
                return;
            }
            if self.restart {
                self.start(runtime, ctx);
            }
        }
    }

    pub fn start(&mut self, runtime: &Runtime, ctx: &egui::Context) {
        if !self.ended {
            return;
        }
        self.restart = false;
        match Self::connect(
            runtime,
            ctx.clone(),
            self.address.clone(),
            self.player.clone(),
            self.version,
        ) {
            Ok(mut session) => {
                session.reconnect = self.reconnect;
                session.attempts = self.attempts;
                *self = session;
            }
            Err(reason) => self.status = reason,
        }
    }
    pub fn restart(&mut self) {
        self.stop();
        self.restart = true;
    }
    pub fn stop(&mut self) {
        self.retry_at = None;
        self.reconnect = false;
        self.attempts = 0;
        self.restart = false;
        if let Some(cancel) = self.stop.take() {
            let _ = cancel.send(());
            self.status = "กำลังหยุด…".into();
        }
    }
    pub fn metric(&self) -> usize {
        if self.retry_at.is_some() {
            2
        } else if self.ended {
            3
        } else if self.status == "เข้าเกมแล้ว" {
            1
        } else {
            2
        }
    }

    pub fn row(&mut self, ui: &mut egui::Ui, runtime: &Runtime) -> bool {
        let finished = self.ended;
        ui.horizontal_wrapped(|ui| {
            ui.strong(&self.player);
            ui.label(crate::legacy::label(*self.selected.borrow()));
            if ui.checkbox(&mut self.reconnect, "ต่อใหม่เมื่อหลุด").changed()
            {
                self.attempts = 0;
                if !self.reconnect {
                    self.retry_at = None;
                }
            }
            if self.retry_at.is_some() {
                ui.label("รอเชื่อมต่อใหม่");
            }

            let status_color = if finished {
                egui::Color32::from_rgb(202, 211, 223)
            } else if self.status == "เข้าเกมแล้ว" {
                egui::Color32::from_rgb(114, 221, 204)
            } else {
                egui::Color32::from_rgb(255, 209, 133)
            };
            ui.colored_label(status_color, &self.status);
            if let Some((hp, food, x, y, z)) = *self.readings.borrow() {
                if !finished {
                    ui.label(format!("เลือด {hp}   อาหาร {food}   XYZ {x} {y} {z}"));
                }
            }
            if finished {
                if ui.button("เริ่ม").clicked() {
                    self.start(runtime, ui.ctx());
                }
                return ui.button("นำออก").clicked();
            }
            if ui
                .add_enabled(self.stop.is_some(), egui::Button::new("หยุด"))
                .clicked()
            {
                self.stop();
            }
            if ui
                .add_enabled(self.stop.is_some(), egui::Button::new("เริ่มใหม่"))
                .clicked()
            {
                self.restart();
            }
            false
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Duration,
    };

    #[test]
    fn offline_hello_uses_779_and_reports_server_refusal() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            // Both expected frames fit in one length byte.
            let mut frame = || {
                let mut length = [0];
                stream.read_exact(&mut length).unwrap();
                let mut data = vec![0; usize::from(length[0])];
                stream.read_exact(&mut data).unwrap();
                data
            };
            let handshake = frame();
            assert_eq!(&handshake[..3], &[0, 0x8b, 6]);
            assert_eq!(handshake.last(), Some(&2));
            let hello = frame();
            assert_eq!(&hello[..5], &[0, 3, b'B', b'o', b't']);
            assert_eq!(hello.len(), 5 + 16);
            let reason = br#"{"text":"mock refusal"}"#;
            let mut packet = vec![2 + reason.len() as u8, 0, reason.len() as u8];
            packet.extend(reason);
            stream.write_all(&packet).unwrap();
        });
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let session = Session::connect(
            &runtime,
            egui::Context::default(),
            address,
            "Bot".into(),
            779,
        )
        .unwrap();
        let result = session.events.recv_timeout(Duration::from_secs(8)).unwrap();
        assert!(result.contains("mock refusal"), "{result}");
        server.join().unwrap();
    }
}
