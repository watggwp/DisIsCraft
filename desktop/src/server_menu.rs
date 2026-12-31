//! GUI state for the selected bot. Inventory windows and Java dialogs are different
//! server screens and must be answered through their respective Ghast APIs.
use ghast_client::{
    common::Outbound,
    dialog::{Dialog, DialogAction, DialogAnswer, DialogBody, DialogButton, DialogSent},
    TickContext,
};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Button(usize),
    Exit,
    Close,
}

impl Choice {
    fn answer(self) -> DialogAnswer {
        match self {
            Self::Button(i) => DialogAnswer::button(i),
            Self::Exit => DialogAnswer::exit(),
            Self::Close => DialogAnswer::close(),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct MenuButton {
    pub label: String,
    pub tooltip: Option<String>,
    pub choice: Choice,
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub struct DialogView {
    pub title: String,
    pub body: Vec<String>,
    pub buttons: Vec<MenuButton>,
    pub close: bool,
}

impl DialogView {
    fn read(dialog: &Dialog) -> Self {
        let mut body: Vec<_> = dialog
            .body
            .iter()
            .filter_map(|item| match item {
                DialogBody::Text(text) => Some(text.clone()),
                DialogBody::Item {
                    id,
                    count,
                    description,
                    ..
                } => Some(format!("{} ×{count}", description.as_deref().unwrap_or(id))),
                _ => None,
            })
            .collect();
        if !dialog.inputs.is_empty() {
            body.push("แบบฟอร์มนี้ต้องกรอกข้อมูล ยังไม่รองรับการส่งแบบฟอร์ม".into());
        }
        let convert = |button: &DialogButton, choice| {
            let supported = matches!(
                &button.action,
                None | Some(
                    DialogAction::Custom { .. }
                        | DialogAction::ShowDialog(_)
                        | DialogAction::RunCommand(_)
                        | DialogAction::CommandTemplate(_)
                        | DialogAction::CustomTemplate { .. }
                )
            );
            let mut label = button.label.clone();
            if let Some(DialogAction::RunCommand(cmd) | DialogAction::CommandTemplate(cmd)) =
                &button.action
            {
                label.push_str(&format!("  ·  {cmd}"));
            }
            MenuButton {
                label,
                choice,
                enabled: supported && (dialog.inputs.is_empty() || choice == Choice::Exit),
                tooltip: if supported {
                    button.tooltip.clone()
                } else {
                    Some("แอปยังไม่รองรับการกระทำนี้".into())
                },
            }
        };
        let mut buttons: Vec<_> = dialog
            .buttons
            .iter()
            .enumerate()
            .map(|(i, b)| convert(b, Choice::Button(i)))
            .collect();
        if let Some(exit) = &dialog.exit {
            buttons.push(convert(exit, Choice::Exit));
        }
        Self {
            title: dialog.title.clone(),
            body,
            buttons,
            close: dialog.can_close_with_escape,
        }
    }
}

#[derive(Default, Clone, PartialEq, Eq)]
pub struct Screen {
    pub generation: u64,
    pub window: Option<i32>,
    pub dialog: Option<Arc<DialogView>>,
    pub confirmation: Option<(Choice, String)>,
    pub notice: (u64, &'static str),
}

impl Screen {
    pub fn notify(&mut self, text: &'static str) {
        self.notice = (self.notice.0.wrapping_add(1), text);
    }

    pub(crate) fn change(&mut self, window: Option<i32>, dialog: Option<Arc<DialogView>>) {
        self.window = window;
        self.dialog = dialog;
        self.confirmation = None;
        self.generation = self.generation.wrapping_add(1);
        self.notify(if self.window.is_some() || self.dialog.is_some() {
            "ได้รับเมนูจากเซิร์ฟเวอร์แล้ว"
        } else {
            "ปิดเมนูแล้ว"
        });
    }

    pub fn observe(&mut self, ctx: &TickContext<'_>, force: bool) -> bool {
        let window = ctx.inventory().window().map(|w| w.id());
        let dialog = ctx.dialog();
        if force
            || self.window != window
            || self.dialog.is_some() != dialog.is_some()
            || ctx.events().inventory.opened.is_some()
            || !ctx.dialog_events().is_empty()
        {
            self.change(window, dialog.map(|d| Arc::new(DialogView::read(d))));
            return true;
        }
        false
    }

    pub fn confirm_command(&mut self, ctx: &mut TickContext<'_>, confirm: bool) {
        let Some((choice, _)) = self.confirmation.take() else {
            return;
        };
        self.generation = self.generation.wrapping_add(1);
        if confirm {
            self.submit(ctx, choice, true);
        } else {
            self.notify("ยกเลิกแล้ว · ไม่ได้ส่งคำสั่ง");
        }
    }

    pub fn answer(&mut self, ctx: &mut TickContext<'_>, choice: Choice) {
        if self.confirmation.is_none() {
            self.submit(ctx, choice, false);
        }
    }

    fn submit(&mut self, ctx: &mut TickContext<'_>, choice: Choice, confirmed: bool) {
        let Some(dialog) = &self.dialog else {
            return;
        };
        let allowed = if choice == Choice::Close {
            dialog.close
        } else {
            dialog
                .buttons
                .iter()
                .any(|b| b.choice == choice && b.enabled)
        };
        if !allowed {
            return;
        }
        match ctx.answer_dialog(&choice.answer().confirm_commands(confirmed)) {
            Err(_) => self.notify("เซิร์ฟเวอร์ไม่รองรับปุ่มนี้หรือเมนูเปลี่ยนแล้ว"),
            Ok(result) => {
                if let DialogSent::CommandHeld { command, .. } = result.sent {
                    self.confirmation = Some((choice, command));
                    self.generation = self.generation.wrapping_add(1);
                    self.notify("คำสั่งนี้ต้องยืนยันเพิ่มเติม ยังไม่ได้ส่ง");
                    return;
                }
                self.observe(ctx, true);
                self.notify(if result.waiting {
                    "ส่งคำตอบแล้ว กำลังรอเซิร์ฟเวอร์"
                } else {
                    "เลือกเมนูแล้ว"
                });
            }
        }
    }
}

#[derive(Default)]
pub struct UseReport {
    pub pressed: bool,
    pub waiting_since: Option<u64>,
}

impl UseReport {
    pub fn after_tick(&mut self, tick: u64, packets: &[Outbound], screen: &mut Screen) {
        if !std::mem::take(&mut self.pressed) {
            return;
        }
        self.waiting_since = None;
        let message = if packets.iter().any(|p| {
            matches!(
                p,
                Outbound::UseItem {
                    off_hand: false,
                    ..
                }
            )
        }) {
            self.waiting_since = Some(tick);
            "ส่งคำสั่งใช้ของในมือหลักแล้ว · รอเซิร์ฟเวอร์ตอบกลับ"
        } else if packets.iter().any(|p| {
            matches!(
                p,
                Outbound::Place { .. } | Outbound::PlaceInside { .. } | Outbound::UseEntity { .. }
            )
        }) {
            "คลิกโดนบล็อกหรือสิ่งที่อยู่ตรงหน้า"
        } else if packets
            .iter()
            .any(|p| matches!(p, Outbound::UseItem { off_hand: true, .. }))
        {
            "ใช้ของในมือซ้ายแล้ว"
        } else {
            "ยังไม่ได้ส่งคลิกขวา · รอให้บอทพร้อมแล้วลองอีกครั้ง"
        };
        screen.notify(message);
    }

    pub fn update(&mut self, tick: u64, changed: bool, screen: &mut Screen) {
        if changed {
            self.waiting_since = None;
        }
        if self
            .waiting_since
            .is_some_and(|since| tick.saturating_sub(since) >= 80)
        {
            self.waiting_since = None;
            screen.notify("ส่งคำสั่งใช้แล้ว · ยังไม่ได้รับเมนูจากเซิร์ฟเวอร์");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_result_comes_from_the_outgoing_action_and_a_late_menu_still_opens() {
        let mut screen = Screen::default();
        let mut report = UseReport {
            pressed: true,
            ..Default::default()
        };
        report.after_tick(1, &[], &mut screen);
        assert!(screen.notice.1.contains("ยังไม่ได้ส่ง"));
        report.pressed = true;
        report.after_tick(
            2,
            &[Outbound::UseItem {
                off_hand: false,
                held: None,
            }],
            &mut screen,
        );
        assert!(screen.notice.1.contains("มือหลัก"));
        report.update(82, false, &mut screen);
        assert!(screen.notice.1.contains("ยังไม่ได้รับเมนู"));
        screen.change(Some(17), None);
        assert!(screen.notice.1.contains("ได้รับเมนู"));
        let generation = screen.generation;
        screen.change(Some(17), None);
        assert_ne!(generation, screen.generation);
    }
}
