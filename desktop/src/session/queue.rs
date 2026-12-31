use crate::control::Input;
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
use tokio::sync::mpsc as channel;

pub(crate) const CHAT_GAP: Duration = Duration::from_millis(250);
pub(super) const CHAT_CAPACITY: usize = 16;
pub(crate) const INPUT_CAPACITY: usize = 32;
pub(crate) const ACTION_CAPACITY: usize = 64;

// Minecraft Java limits chat by Java String.length (UTF-16 code units).
pub(crate) fn valid_message(text: &str) -> bool {
    let s = text.trim();
    !s.is_empty() && s != "/" && s.encode_utf16().count() <= 256 && !s.chars().any(char::is_control)
}

pub(super) struct CommandQueue {
    pub actions: mpsc::SyncSender<Input>,
    pub chat: channel::Sender<String>,
}

impl CommandQueue {
    pub fn new() -> (Self, mpsc::Receiver<Input>, channel::Receiver<String>) {
        let (actions, manual) = mpsc::sync_channel(INPUT_CAPACITY);
        let (chat, outgoing) = channel::channel(CHAT_CAPACITY);
        (Self { actions, chat }, manual, outgoing)
    }

    pub fn action(&self, input: Input) -> Result<(), &'static str> {
        self.actions.try_send(input).map_err(|e| match e {
            mpsc::TrySendError::Full(_) => "คิวคำสั่งเต็ม กรุณารอก่อนลองใหม่",
            mpsc::TrySendError::Disconnected(_) => "บอทหลุดแล้ว กรุณาเชื่อมต่อใหม่",
        })
    }

    pub fn message(&self, text: &str) -> Result<(), String> {
        let clean = text.trim();
        if !valid_message(clean) {
            return Err("ระบุข้อความหรือคำสั่งบรรทัดเดียว ไม่เกิน 256 หน่วย UTF-16".into());
        }
        self.chat.try_send(clean.to_owned()).map_err(|e| match e {
            channel::error::TrySendError::Full(_) => "คิวแชตเต็ม กรุณารอก่อนส่งอีกครั้ง".into(),
            channel::error::TrySendError::Closed(_) => "เซสชันปิดแล้ว กรุณาเชื่อมต่อใหม่".into(),
        })
    }
}

// Use elapsed time, not tick count: catch-up ticks can arrive back-to-back.
#[derive(Default)]
pub(crate) struct ChatPacer(Option<Instant>);
impl ChatPacer {
    pub fn ready(&self, now: Instant) -> bool {
        self.0.is_none_or(|at| now >= at)
    }
    pub fn sent(&mut self, now: Instant) {
        self.0 = Some(now + CHAT_GAP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_inputs_report_pressure_and_closed_transport() {
        let (queue, rx, outgoing) = CommandQueue::new();
        for _ in 0..INPUT_CAPACITY {
            assert!(queue.action(Input::Stop).is_ok());
        }
        assert!(queue.action(Input::Stop).unwrap_err().contains("เต็ม"));
        let _ = rx.recv().unwrap();
        assert!(queue.action(Input::Stop).is_ok());
        drop(rx);
        drop(outgoing);
        assert!(queue.action(Input::Stop).unwrap_err().contains("หลุด"));
        assert!(queue.message("hello").unwrap_err().contains("ปิด"));
    }
    #[test]
    fn invalid_chat_never_reaches_the_connection() {
        let (queue, _, mut outgoing) = CommandQueue::new();
        for bad in ["/", "  /  ", "x\ny", &"🐈".repeat(129)] {
            assert!(queue.message(bad).is_err());
            assert!(crate::control::parse(&format!("say {bad}")).is_err());
        }
        assert!(outgoing.try_recv().is_err());
        assert!(queue.message(&"🐈".repeat(128)).is_ok());
        assert!(queue.message("/help").is_ok());
    }
    #[test]
    fn chat_pacing_does_not_allow_catch_up_bursts() {
        let mut pacer = ChatPacer::default();
        let now = Instant::now();
        assert!(pacer.ready(now));
        pacer.sent(now);
        assert!(!pacer.ready(now));
        assert!(!pacer.ready(now + CHAT_GAP - Duration::from_millis(1)));
        assert!(pacer.ready(now + CHAT_GAP));
    }
}
