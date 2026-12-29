use ghast_client::{Buttons, ClickRefused, Controls, TickContext};
use ghast_inventory::{Click, ClickError};
use std::{collections::VecDeque, sync::mpsc};

pub enum Action {
    Move(Controls),
    Use,
    Slot(u8),
    Click(i16, bool),
    InvClick(Click),
    Chat(String),
    Wait(u16),
    Close,
}

pub enum Input {
    Run(Vec<Action>),
    Queue(Vec<Action>),
    Stop,
}

pub struct Driver {
    pub rx: mpsc::Receiver<Input>,
    queue: VecDeque<Action>,
    remaining: u16,
    retry_wait: u8,
}

impl Driver {
    pub fn new(rx: mpsc::Receiver<Input>) -> Self {
        Self {
            rx,
            queue: VecDeque::new(),
            remaining: 0,
            retry_wait: 0,
        }
    }

    pub fn tick(&mut self, ctx: &mut TickContext<'_>) {
        while let Ok(input) = self.rx.try_recv() {
            match input {
                Input::Stop => {
                    self.queue.clear();
                    self.remaining = 0;
                    self.retry_wait = 0;
                    ctx.set_controls(Controls::NONE);
                    ctx.set_buttons(Buttons {
                        left: false,
                        right: false,
                    });
                }
                Input::Run(actions) => {
                    self.queue.clear();
                    self.remaining = 0;
                    self.retry_wait = 0;
                    ctx.set_controls(Controls::NONE);
                    ctx.set_buttons(Buttons {
                        left: false,
                        right: false,
                    });
                    self.queue.extend(actions);
                }
                Input::Queue(actions) => {
                    self.queue.extend(actions);
                }
            }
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
        match self.queue.pop_front() {
            Some(Action::Move(c)) => {
                ctx.set_controls(c);
                self.remaining = 5;
            }
            Some(Action::Use) => {
                ctx.set_buttons(Buttons {
                    left: false,
                    right: true,
                });
                self.remaining = 1;
            }
            Some(Action::Click(slot, right)) => {
                self.execute_click(ctx, Click::Pickup { slot, right });
            }
            Some(Action::InvClick(click)) => {
                self.execute_click(ctx, click);
            }
            Some(Action::Slot(n)) => ctx.select_slot(n),
            Some(Action::Chat(text)) => ctx.chat(text),
            Some(Action::Wait(ticks)) => self.remaining = ticks,
            Some(Action::Close) => {
                let _ = ctx.close_window();
            }
            None => {}
        }
    }

    fn execute_click(&mut self, ctx: &mut TickContext<'_>, click: Click) {
        let (slot, _, _) = click.wire();
        if slot >= 0 && (slot as usize) >= ctx.inventory().slot_count() {
            self.retry_wait = 0;
            return;
        }
        if !ctx.inventory().gui_open() {
            if self.retry_wait < 40 && ctx.open_inventory().is_ok() {
                self.retry_wait += 1;
                self.queue.push_front(Action::InvClick(click));
                return;
            }
            self.retry_wait = 0;
            return;
        }
        match ctx.can_click() {
            Ok(()) => {
                self.retry_wait = 0;
                let _ = ctx.click(click);
            }
            Err(ClickRefused::Inventory(
                ClickError::Pending | ClickError::Resyncing | ClickError::SameTick,
            )) if self.retry_wait < 40 => {
                self.retry_wait += 1;
                self.queue.push_front(Action::InvClick(click));
            }
            Err(_) => {
                self.retry_wait = 0;
            }
        }
    }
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
            "say" if !arg.is_empty() && arg.chars().count() <= 256 => {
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
    assert!(parse("move forward\nunknown").is_err());
    assert!(parse(&"use\n".repeat(33)).is_err());
}
