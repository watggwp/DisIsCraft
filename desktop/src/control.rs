use crate::server_menu::{Choice, Screen, UseReport};
use crate::session::queue::{ChatPacer, ACTION_CAPACITY, INPUT_CAPACITY};
use ghast_client::{Button, Buttons, ClickRefused, Controls, PressOutcome, TickContext};
use ghast_inventory::{Click, ClickError};
use std::{collections::VecDeque, sync::mpsc};

pub enum Action {
    Move(Controls),
    Use,
    MenuUse { slot: u8, item: i32 },
    Answer(Choice),
    ConfirmCommand(bool),
    LeftClick,
    Slot(u8),
    Click(i16, bool),
    InvClick(Click),
    Chat(String),
    Wait(u16),
    Close,
}

pub enum Input {
    Run(Vec<Action>),
    Queue(u64, Vec<Action>),
    Stop,
}

pub struct Driver {
    pub rx: mpsc::Receiver<Input>,
    queue: VecDeque<(Option<u64>, Action)>,
    pub screen: Screen,
    pub report: UseReport,
    original_pitch: Option<f32>,
    remaining: u16,
    retry_wait: u8,
}

impl Driver {
    pub fn new(rx: mpsc::Receiver<Input>) -> Self {
        Self {
            rx,
            queue: VecDeque::new(),
            screen: Screen::default(),
            report: UseReport::default(),
            original_pitch: None,
            remaining: 0,
            retry_wait: 0,
        }
    }

    pub(crate) fn collect_inputs(&mut self) -> bool {
        let mut reset = false;
        // A producer refilling the channel cannot monopolize a game tick.
        for _ in 0..INPUT_CAPACITY {
            let Ok(input) = self.rx.try_recv() else { break };
            match input {
                Input::Stop => {
                    self.queue.clear();
                    self.remaining = 0;
                    self.retry_wait = 0;
                    reset = true;
                }
                Input::Run(actions) => {
                    self.queue.clear();
                    self.remaining = 0;
                    self.retry_wait = 0;
                    reset = true;
                    self.queue.extend(actions.into_iter().map(|a| (None, a)));
                }
                Input::Queue(generation, actions) => {
                    if self.queue.len() + actions.len() > ACTION_CAPACITY {
                        self.screen
                            .notify("คิวกระเป๋าเต็ม รอให้รายการก่อนหน้าทำงานแล้วลองอีกครั้ง");
                        continue;
                    }
                    self.queue
                        .extend(actions.into_iter().map(|a| (Some(generation), a)));
                }
            }
        }
        reset
    }

    pub(crate) fn next_action(&mut self, chat_ready: bool) -> Option<Action> {
        if self.remaining > 0 {
            self.remaining -= 1;
            return None;
        }
        if !chat_ready
            && matches!(
                self.queue.front(),
                Some((_, Action::Chat(_) | Action::ConfirmCommand(true)))
            )
        {
            return None;
        }
        let (generation, action) = self.queue.pop_front()?;
        if generation.is_some_and(|g| g != self.screen.generation) {
            self.screen.notify("เมนูเปลี่ยนแล้ว เลือกช่องใหม่อีกครั้ง");
            return None;
        }
        if let Action::Wait(ticks) = action {
            self.remaining = ticks;
            return None;
        }
        Some(action)
    }

    pub fn tick(&mut self, ctx: &mut TickContext<'_>, pacer: &mut ChatPacer) {
        let changed = self.screen.observe(ctx, false);
        if let Some(result) = ctx.events().inventory.clicks.last() {
            self.screen.notify(click_feedback(result.outcome));
        }
        self.report.update(ctx.tick(), changed, &mut self.screen);
        if self.collect_inputs() {
            ctx.set_controls(Controls::NONE);
            ctx.set_buttons(Buttons {
                left: false,
                right: false,
            });
        }
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                ctx.set_controls(Controls::NONE);
                ctx.set_buttons(Buttons {
                    left: false,
                    right: false,
                });
            }
            return;
        }
        if let Some(pitch) = self.original_pitch {
            if self.retry_wait == 0 && ctx.dialog().is_none() && !ctx.inventory().gui_open() {
                if (ctx.pose().pitch - pitch).abs() < 0.5 {
                    self.original_pitch = None;
                } else {
                    ctx.set_aim(ctx.pose().yaw, pitch);
                    if (ctx.planned_look().1 - ctx.pose().pitch).abs() < 0.01 {
                        self.original_pitch = None;
                    }
                }
            }
        }
        let Some((screen, action)) = self.queue.pop_front() else {
            return;
        };
        if screen.is_some_and(|generation| generation != self.screen.generation) {
            self.screen.notify("เมนูเปลี่ยนแล้ว เลือกช่องใหม่อีกครั้ง");
            self.retry_wait = 0;
            return;
        }
        if ctx.dialog().is_some()
            && !matches!(
                action,
                Action::Answer(_) | Action::ConfirmCommand(_) | Action::Chat(_) | Action::Wait(_)
            )
        {
            self.screen.notify("กรุณาเลือกหรือปิดเมนูเซิร์ฟเวอร์ก่อน");
            return;
        }
        match action {
            Action::Answer(choice) => self.screen.answer(ctx, choice),
            Action::ConfirmCommand(confirm) => self.screen.confirm_command(ctx, confirm),
            Action::Move(c) => {
                ctx.set_controls(c);
                self.remaining = 5;
            }
            action @ (Action::Use | Action::MenuUse { .. } | Action::LeftClick) => {
                // Ghast routes mouse input to an open GUI. Only dismiss the player's
                // implicit inventory, never a server menu or a stack on the cursor.
                let inv = ctx.inventory();
                if inv.window().is_some()
                    || inv.cursor().is_some()
                    || (1..=4).any(|slot| inv.slot(slot).is_some())
                {
                    self.retry_wait = 0;
                    self.screen.notify("ยังใช้มือไม่ได้ · ตรวจหน้าต่างและของที่ติดเมาส์");
                    return;
                }
                if let Action::MenuUse { slot, item } = action {
                    if inv.selected() != slot || inv.held().map(|stack| stack.id()) != Some(item) {
                        self.retry_wait = 0;
                        self.screen.notify("ของในมือเปลี่ยนไปแล้ว · เลือกเข็มทิศอีกครั้ง");
                        return;
                    }
                }
                if inv.pending()
                    || inv.resyncing()
                    || (inv.inventory_open() && ctx.close_window().is_err())
                {
                    if self.retry_wait < 40 {
                        self.retry_wait += 1;
                        self.queue.push_front((screen, action));
                    } else {
                        self.retry_wait = 0;
                        self.screen.notify("กระเป๋ายังไม่พร้อม · ลองอีกครั้ง");
                    }
                    return;
                }
                // A menu compass should use the item in air, not open a door,
                // interact with an NPC or place a torch from the other hand.
                if matches!(action, Action::MenuUse { .. })
                    && matches!(
                        ctx.press_preview(Button::Right),
                        PressOutcome::Entity(_) | PressOutcome::Block(_)
                    )
                {
                    if self.retry_wait >= 20 || ctx.pose().pitch <= -89.0 {
                        self.screen.notify("มีสิ่งกีดขวาง · ขยับบอทไปที่โล่งแล้วลองอีกครั้ง");
                        self.retry_wait = 0;
                        return;
                    }
                    self.original_pitch.get_or_insert(ctx.pose().pitch);
                    ctx.set_aim(ctx.pose().yaw, -90.0);
                    self.screen.notify("กำลังเล็งที่ว่างเพื่อใช้เข็มทิศ");
                    self.retry_wait += 1;
                    self.queue.push_front((screen, action));
                    return;
                }
                self.retry_wait = 0;
                if matches!(action, Action::LeftClick) {
                    ctx.press(ghast_client::Button::Left);
                } else {
                    ctx.set_buttons(Buttons {
                        left: false,
                        right: true,
                    });
                    self.report.pressed = true;
                    self.remaining = 1;
                }
            }
            Action::Click(slot, right) => {
                self.execute_click(ctx, screen, Click::Pickup { slot, right })
            }
            Action::InvClick(click) => self.execute_click(ctx, screen, click),
            Action::Slot(n) => ctx.select_slot(n),
            Action::Chat(text) => {
                let now = std::time::Instant::now();
                if pacer.ready(now) {
                    ctx.chat(text);
                    pacer.sent(now);
                } else {
                    self.queue.push_front((screen, Action::Chat(text)));
                }
            }
            Action::Wait(ticks) => self.remaining = ticks,
            Action::Close => {
                if ctx.close_window().is_err() {
                    self.screen.notify("ยังปิดไม่ได้ · รอการซิงค์แล้วลองอีกครั้ง");
                } else {
                    self.screen.observe(ctx, true);
                }
            }
        }
    }

    fn execute_click(&mut self, ctx: &mut TickContext<'_>, screen: Option<u64>, click: Click) {
        let (slot, _, _) = click.wire();
        if slot >= 0 && (slot as usize) >= ctx.inventory().slot_count() {
            self.screen.notify("ไม่พบช่องเดิม เปิดกระเป๋าแล้วเลือกใหม่");
            self.retry_wait = 0;
            return;
        }
        if !ctx.inventory().gui_open() {
            if self.retry_wait < 40 && ctx.open_inventory().is_ok() {
                self.retry_wait += 1;
                self.queue.push_front((screen, Action::InvClick(click)));
                return;
            }
            self.retry_wait = 0;
            self.screen.notify("เปิดกระเป๋าไม่ได้ รอให้บอทพร้อมแล้วลองใหม่");
            return;
        }
        match ctx.can_click() {
            Ok(()) => {
                self.retry_wait = 0;
                if ctx.click(click).is_err() {
                    self.screen.notify("เลือกช่องนี้ไม่ได้ · ลองอีกครั้ง");
                } else {
                    self.screen.notify("ส่งคลิกแล้ว · รอซิงค์กระเป๋า");
                }
            }
            Err(
                ClickRefused::Turning
                | ClickRefused::Inventory(
                    ClickError::Pending | ClickError::Resyncing | ClickError::SameTick,
                ),
            ) if self.retry_wait < 40 => {
                self.retry_wait += 1;
                self.queue.push_front((screen, Action::InvClick(click)));
            }
            Err(_) => {
                self.screen.notify("คลิกไม่ได้ · ตรวจสถานะกระเป๋าแล้วลองอีกครั้ง");
                self.retry_wait = 0;
            }
        }
    }
}

fn click_feedback(outcome: ghast_inventory::ClickOutcome) -> &'static str {
    use ghast_inventory::ClickOutcome;
    // Modern protocols settle predictions after quiet ticks. No explicit server ACK.
    match outcome {
        ClickOutcome::Accepted => "ซิงค์กระเป๋าแล้ว · ไม่พบการแก้ไขจากเซิร์ฟเวอร์",
        ClickOutcome::Rejected => "เซิร์ฟเวอร์แก้ไขรายการ ตรวจช่องล่าสุดก่อนย้ายอีกครั้ง",
        ClickOutcome::TimedOut => "หมดเวลารอผล เปิดกระเป๋าใหม่เพื่อตรวจสอบ",
        _ => "ไม่ทราบผล ตรวจช่องล่าสุดก่อนทำต่อ",
    }
}

#[test]
fn inventory_feedback_distinguishes_settled_correction_and_timeout() {
    use ghast_inventory::ClickOutcome::*;
    assert!(click_feedback(Accepted).contains("ไม่พบการแก้ไข"));
    assert!(!click_feedback(Accepted).contains("ยืนยัน"));
    assert!(click_feedback(Rejected).contains("ตรวจช่อง"));
    assert!(click_feedback(TimedOut).contains("หมดเวลา"));
}

pub fn parse(text: &str) -> Result<Vec<Action>, String> {
    let mut actions = Vec::new();
    for (line, raw) in text.lines().enumerate() {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let (verb, arg) = raw.split_once(' ').unwrap_or((raw, ""));
        let arg = arg.trim();
        let action = match verb {
            "say"
                if !arg.is_empty()
                    && !crate::session::auth::is_auth(arg)
                    && crate::session::queue::valid_message(arg) =>
            {
                Some(Action::Chat(arg.into()))
            }
            "slot" => arg
                .parse::<u8>()
                .ok()
                .filter(|i| (1..=9).contains(i))
                .map(|i| Action::Slot(i - 1)),
            "left-click" | "right-click" => arg
                .parse::<i16>()
                .ok()
                .filter(|s| (0..=255).contains(s))
                .map(|slot| Action::Click(slot, verb == "right-click")),
            "wait" => arg
                .parse::<u16>()
                .ok()
                .filter(|i| (1..=300).contains(i))
                .map(|i| Action::Wait(i * 20)),
            "use" if arg.is_empty() => Some(Action::Use),
            "close" if arg.is_empty() => Some(Action::Close),
            "move" => movement(arg).map(Action::Move),
            _ => None,
        };
        actions.push(action.ok_or_else(|| format!("ตรวจคำสั่งบรรทัด {}", line + 1))?);
        if actions.len() > 32 {
            return Err("ใส่ได้ไม่เกิน 32 ขั้นตอน".into());
        }
    }
    if actions.is_empty() {
        return Err("เพิ่มคำสั่งอย่างน้อยหนึ่งบรรทัด".into());
    }
    Ok(actions)
}

pub fn movement(dir: &str) -> Option<Controls> {
    let mut c = Controls::NONE;
    match dir {
        "forward" => c.forward = true,
        "back" => c.back = true,
        "left" => c.left = true,
        "right" => c.right = true,
        "jump" => c.jump = true,
        _ => return None,
    }
    Some(c)
}

#[test]
fn sequence_validates_all_steps_before_execution() {
    assert!(parse("slot 1\nwait 2\nmove forward\nuse").is_ok());
    assert!(parse("slot 10").is_err());
    assert!(parse("say /LOGIN hidden").is_err());
    assert!(parse("say /register hidden hidden").is_err());
    assert!(parse("move forward\nunknown").is_err());
    assert!(parse(&"use\n".repeat(33)).is_err());
}
