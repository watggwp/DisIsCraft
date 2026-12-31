use super::*;
use ghast_client::{Account, Behavior, Client, GameVersion, SessionEnd, TickContext};
struct Reporter {
    driver: crate::control::Driver,
    combat: tokio::sync::watch::Receiver<(bool, bool)>,
    command: tokio::sync::watch::Receiver<Option<(String, u64)>>,
    chat_in: tokio::sync::mpsc::Receiver<String>,
    scheduled: tokio::sync::mpsc::Sender<String>,
    pacer: queue::ChatPacer,
    chat_out: mpsc::SyncSender<String>,
    capture_chat: std::sync::Arc<std::sync::atomic::AtomicBool>,
    bag: crate::inventory::InventoryService,
    readings: tokio::sync::watch::Sender<Option<Reading>>,
    events: mpsc::Sender<SessionEvent>,
    wake: Wake,
}

impl Reporter {
    fn schedule_command(&mut self, tick: u64) {
        if let Some((cmd, seconds)) = &*self.command.borrow() {
            if tick > 0
                && tick.is_multiple_of(20 * seconds.max(&1))
                && self.scheduled.try_send(cmd.clone()).is_err()
            {
                self.driver.screen.notify("คิวแชตเต็ม ข้ามคำสั่งรอบนี้");
            }
        }
    }
    fn update_readings(&self, value: Reading) {
        if self.readings.send_if_modified(|old| {
            if *old == Some(value) {
                false
            } else {
                *old = Some(value);
                true
            }
        }) {
            (self.wake)();
        }
    }

    fn report(&self, message: SessionEvent) {
        let _ = self.events.send(message);
        (self.wake)();
    }
}

impl crate::legacy::Events for Reporter {
    fn driver(&mut self) -> Option<&mut crate::control::Driver> {
        Some(&mut self.driver)
    }
    fn inventory(&self, bag: &crate::inventory::BagSnapshot) {
        if self.bag.publish(bag.clone()) {
            (self.wake)();
        }
    }
    fn readings(&self, value: Reading) {
        self.update_readings(value);
    }
    fn combat(&self) -> (bool, bool) {
        *self.combat.borrow()
    }
    fn schedule(&mut self, tick: u64) {
        self.schedule_command(tick);
    }
    fn chat_ready(&self) -> bool {
        self.pacer.ready(Instant::now())
    }
    fn joined(&mut self) {
        self.report(SessionEvent::Joined);
    }

    fn dispatched(&mut self) {
        self.pacer.sent(Instant::now());
        self.report(SessionEvent::ChatDispatched);
    }

    fn incoming(&mut self, line: String) {
        if self.capture_chat.load(std::sync::atomic::Ordering::Relaxed)
            && self
                .chat_out
                .try_send(line.chars().take(2048).collect())
                .is_ok()
        {
            (self.wake)();
        }
    }

    fn outgoing(&mut self) -> Option<String> {
        if self.pacer.ready(Instant::now()) {
            self.chat_in.try_recv().ok()
        } else {
            None
        }
    }
}

impl Behavior for Reporter {
    fn interests(&self) -> ghast_client::Interests {
        use ghast_client::Interests;
        let common = Interests::CHAT | Interests::DIALOGS;
        if self.combat.borrow().0 {
            common | Interests::ENTITIES
        } else {
            // Track crosshair targets from spawn, even with auto-attack off.
            common | Interests::ENTITY_TRACKING
        }
    }
    fn start(&mut self, ctx: &mut TickContext<'_>) {
        self.bag.start(ctx.inventory());
        self.report(SessionEvent::Joined);
    }
    fn after_tick(&mut self, view: &ghast_client::TickView<'_>) {
        if view
            .outbound()
            .iter()
            .any(|p| matches!(p, ghast_client::common::Outbound::Chat(_)))
        {
            self.report(SessionEvent::ChatDispatched);
        }
        self.driver
            .report
            .after_tick(view.tick(), view.outbound(), &mut self.driver.screen);
    }
    fn tick(&mut self, ctx: &mut TickContext<'_>) {
        let now = Instant::now();
        if self.pacer.ready(now) {
            if let Ok(line) = self.chat_in.try_recv() {
                ctx.chat(line);
                self.pacer.sent(now);
            }
        }
        if self.capture_chat.load(std::sync::atomic::Ordering::Relaxed)
            && !ctx.events().chat.is_empty()
        {
            let mut got = false;
            for msg in &ctx.events().chat {
                let plain = msg.plain();
                let trimmed = plain.trim();
                if !trimmed.is_empty() {
                    let _ = self.chat_out.try_send(trimmed.chars().take(2048).collect());
                    got = true;
                }
            }
            if got {
                (self.wake)();
            }
        }
        self.driver.tick(ctx, &mut self.pacer);
        let ev = &ctx.events().inventory;
        // Events update immediately. Reconcile once per second even if an event was missed.
        let dirty = ctx.tick() % 20 == 0
            || ev.player_changed
            || ev.window_changed
            || ev.cursor_changed
            || ev.opened.is_some()
            || ev.closed
            || !ev.clicks.is_empty();
        if self
            .bag
            .refresh(ctx.inventory(), &self.driver.screen, dirty)
        {
            (self.wake)();
        }
        if ctx.tick() % 20 != 0 {
            return;
        }
        self.schedule_command(ctx.tick());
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
        self.update_readings(value);
    }
}

impl Session {
    pub fn connect(
        runtime: &Handle,
        wake: Wake,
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
        let (commands, manual, chat_in) = CommandQueue::new();
        let scheduled = commands.chat.clone();
        let (chat_out, chat_rx) = mpsc::sync_channel(64);
        let (combat, rules) = tokio::sync::watch::channel((false, true));
        let (inventory, bag) = crate::inventory::InventoryService::new();
        let (command, automation) = tokio::sync::watch::channel(None);
        let (metrics, readings) = tokio::sync::watch::channel(None);
        let (stop, cancel) = oneshot::channel();
        let (tx, events) = mpsc::channel();
        let capture_chat = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let capture_worker = capture_chat.clone();
        let worker = runtime.spawn(async move {
            let mut reporter = Reporter {
                events: tx,
                readings: metrics,
                command: automation,
                chat_in,
                scheduled,
                pacer: Default::default(),
                chat_out,
                capture_chat: capture_worker,
                bag: inventory,
                combat: rules,
                driver: crate::control::Driver::new(manual),
                wake: wake.clone(),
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
                            Some(p)
                                if u16::try_from(p)
                                    .is_ok_and(|id| disiscraft::version::find(id).is_some()) =>
                            {
                                p as u16
                            }
                            Some(p) => {
                                return format!("Auto พบโปรโตคอล {p} ที่ยังไม่รองรับ กรุณาเลือกรุ่นด้วยตัวเอง")
                            }
                            None => disiscraft::version::PROTOCOL as u16,
                        },
                        Err(_) => disiscraft::version::PROTOCOL as u16,
                    };
                }
                let mut retried = false;
                loop {
                    active.send_replace(chosen);
                    let reason = if (763..=774).contains(&chosen) {
                        match crate::legacy::run(chosen, &endpoint, &name, &mut reporter).await {
                            Err(e) => e.to_string(),
                            Ok(()) => "สิ้นสุดการเชื่อมต่อ".into(),
                        }
                    } else {
                        let protocol = match chosen {
                            775 => GameVersion::V26_1,
                            776 => GameVersion::V26_2,
                            777 => GameVersion::V26_3,
                            778 => GameVersion::V26_4,
                            779 => GameVersion::V26_4_1,
                            _ => return "รุ่นที่เลือกยังไม่รองรับ".into(),
                        };
                        let client = Client::new(target.clone(), protocol, account.clone());
                        match client.run(&mut reporter).await {
                            Ok(SessionEnd::Shutdown) => "หยุดแล้ว".into(),
                            Ok(SessionEnd::Kicked { reason, .. }) => {
                                format!("เซิร์ฟเวอร์เตะ: {reason}")
                            }
                            Ok(end) => format!("จบการเชื่อมต่อ: {end:?}"),
                            Err(e) => e.to_string(),
                        }
                    };
                    if version != 0 || retried || crate::pacing::refused(&reason) {
                        return reason;
                    }
                    let Some(next) =
                        disiscraft::version::requested_protocol(&reason).filter(|p| *p != chosen)
                    else {
                        return reason;
                    };
                    reporter.report(SessionEvent::Switching(next));
                    if let Err(message) = crate::pacing::admit(&endpoint).await {
                        return message.into();
                    }
                    chosen = next;
                    retried = true;
                }
            };
            let end = tokio::select! {
                biased;
                reason = work => {
                    if crate::pacing::refused(&reason) || reason == crate::pacing::NOTICE {
                        crate::pacing::pause(&endpoint);
                        SessionEvent::Throttled
                    } else {
                        SessionEvent::Disconnected(reason)
                    }
                },
                _ = cancel => SessionEvent::Stopped,
            };
            reporter.report(end);
            drop(reporter);
            wake();
        });
        Ok(Self {
            player,
            address,
            version,
            selected,
            readings,
            intent: None,
            reconnect: false,
            last_disconnect: None,
            online_since: None,
            attempts: 0,
            retry_at: None,
            bag,
            combat,
            commands,
            chat_rx,
            chat_log: Default::default(),
            capture_chat,
            keep_chat: false,
            chat_limit: 120,

            redaction: Default::default(),
            login_pass: String::new(),
            auto_login: false,
            auto_login_due: false,
            dispatched: 0,
            feedback: String::new(),
            command,
            inv_feedback: String::new(),
            inv_notice: 0,

            worker: Some(worker),
            stop: Some(stop),
            events,
            status: "กำลังเข้าสู่ระบบ…".into(),
            state: BotState::Connecting,
        })
    }
}
