pub(crate) mod queue;
use queue::CommandQueue;
pub(crate) mod auth;
use crate::inventory::BagSnapshot;
mod manager;
mod transport;
mod view;
pub use manager::{now, AutomationScheduler, Engine, SessionManager};
use std::sync::Arc;
use std::time::Instant;

pub type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotState {
    Connecting,
    Playing,
    Reconnecting,
    Stopping,
    Stopped,
    Failed,
}

impl BotState {
    fn idle(self) -> bool {
        matches!(self, Self::Stopped | Self::Failed | Self::Reconnecting)
    }
}

#[derive(Debug)]
enum SessionEvent {
    ChatDispatched,
    Joined,
    Switching(u16),
    Disconnected(String),
    Throttled,
    Stopped,
}

use std::sync::mpsc;
use tokio::{runtime::Handle, sync::oneshot};

type Reading = (i32, i32, i32, i32, i32);
#[derive(Clone, Copy, PartialEq, Eq)]
enum StopIntent {
    Stop,
    Restart,
}

pub struct Session {
    pub version: u16,
    selected: tokio::sync::watch::Receiver<u16>,
    pub reconnect: bool,
    last_disconnect: Option<crate::diagnostics::Diagnosis>,
    online_since: Option<std::time::Instant>,
    attempts: u8,
    retry_at: Option<std::time::Instant>,
    commands: CommandQueue,
    chat_rx: mpsc::Receiver<String>,
    chat_log: std::collections::VecDeque<String>,
    pub keep_chat: bool,
    capture_chat: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub chat_limit: usize,

    redaction: auth::Redaction,
    login_pass: String,
    auto_login: bool,
    auto_login_due: bool,
    dispatched: u64,
    feedback: String,
    combat: tokio::sync::watch::Sender<(bool, bool)>,
    bag: tokio::sync::watch::Receiver<BagSnapshot>,
    command: tokio::sync::watch::Sender<Option<(String, u64)>>,
    inv_feedback: String,
    inv_notice: u64,

    pub player: String,
    pub address: String,
    readings: tokio::sync::watch::Receiver<Option<Reading>>,
    intent: Option<StopIntent>,
    worker: Option<tokio::task::JoinHandle<()>>,
    stop: Option<oneshot::Sender<()>>,
    events: mpsc::Receiver<SessionEvent>,
    status: String,
    state: BotState,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    Stay,
    Remove,
    Control,
    Inventory,
}

impl Session {
    pub fn control_action(&self, command: &str) -> bool {
        use crate::control::{Action, Input};
        if self.metric() != 1 || (763..=774).contains(&*self.selected.borrow()) {
            return false;
        }
        let input = match command {
            "stop" => Input::Stop,
            "use" => Input::Run(vec![Action::Use]),
            other => match crate::control::movement(other) {
                Some(c) => Input::Run(vec![Action::Move(c)]),
                None => return false,
            },
        };
        self.commands.action(input).is_ok()
    }

    pub fn trim_chat(&mut self) {
        self.capture_chat
            .store(self.keep_chat, std::sync::atomic::Ordering::Relaxed);
        self.chat_limit = self.chat_limit.clamp(1, 500);
        if !self.keep_chat {
            self.chat_log.clear();
        }
        while self.chat_log.len() > self.chat_limit {
            self.chat_log.pop_front();
        }
    }
    fn push_chat_line(&mut self, line: String) {
        if !self.keep_chat {
            return;
        }
        let line = self.redaction.filter(&line, &self.login_pass);
        self.chat_log.push_back(line.chars().take(2048).collect());
        while self.chat_log.len() > self.chat_limit.clamp(1, 500) {
            self.chat_log.pop_front();
        }
    }

    pub fn backup_profile(&self, secrets: bool) -> serde_json::Value {
        let mut value = serde_json::json!({"address": self.address, "player": self.player, "version": self.version,
            "reconnect": self.reconnect, "keep_chat": self.keep_chat, "chat_limit": self.chat_limit});
        if secrets && !self.login_pass.is_empty() {
            value["login"] = serde_json::json!(self.login_pass);
            value["auto_login"] = serde_json::json!(self.auto_login);
        }
        value
    }
    pub fn apply_profile(&mut self, profile: crate::profiles::Profile) {
        self.reconnect = profile.reconnect;
        self.keep_chat = profile.keep_chat;
        self.chat_limit = profile.chat_limit;
        self.login_pass = profile.login.unwrap_or_default();
        self.auto_login = profile.auto_login;
        self.trim_chat();
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn saved(address: String, player: String, version: u16) -> Self {
        let (_, selected) = tokio::sync::watch::channel(version);
        let (commands, _, _) = CommandQueue::new();
        let (_, chat_rx) = mpsc::channel();
        let (combat, _) = tokio::sync::watch::channel((false, true));
        let (_, bag) = tokio::sync::watch::channel(BagSnapshot::default());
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
            commands,
            chat_rx,
            chat_log: Default::default(),
            capture_chat: Default::default(),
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

            readings,
            worker: None,
            stop: None,
            intent: None,
            reconnect: false,
            last_disconnect: None,
            online_since: None,
            attempts: 0,
            retry_at: None,
            state: BotState::Stopped,
            status: "ออฟไลน์".into(),
        }
    }
    pub fn active(&self, player: &str, address: &str) -> bool {
        !self.state.idle()
            && self.player.eq_ignore_ascii_case(player)
            && self.address.eq_ignore_ascii_case(address)
    }

    pub fn set_auto_login(&mut self, pass_or_cmd: String) {
        let trimmed = pass_or_cmd.trim().to_string();
        if !trimmed.is_empty() {
            self.login_pass = trimmed;
            self.auto_login = true;
            self.auto_login_due = false;
        }
    }

    fn next_deadline(&self) -> Option<Instant> {
        if self.state == BotState::Playing {
            if self.auto_login && self.auto_login_due && !self.login_pass.trim().is_empty() {
                return Some(Instant::now() + std::time::Duration::from_millis(250));
            }
            if self.attempts > 0 {
                return self
                    .online_since
                    .map(|at| at + std::time::Duration::from_secs(60));
            }
        }
        self.retry_at
    }
    pub fn refresh(&mut self, runtime: &Handle, wake: &Wake) {
        self.trim_chat();
        while let Ok(line) = self.chat_rx.try_recv() {
            self.push_chat_line(line);
        }
        let mut cancelled = false;
        let finished = loop {
            match self.events.try_recv() {
                Ok(SessionEvent::ChatDispatched) => {
                    self.dispatched = self.dispatched.saturating_add(1);
                }
                Ok(SessionEvent::Joined) if self.intent.is_none() => {
                    self.state = BotState::Playing;
                    self.auto_login_due = self.auto_login && !self.login_pass.trim().is_empty();
                    self.online_since.get_or_insert_with(Instant::now);
                    self.status = "เข้าเกมแล้ว".into();
                }
                Ok(SessionEvent::Joined) => {}
                Ok(SessionEvent::Switching(next)) => {
                    self.state = BotState::Connecting;
                    self.online_since = None;
                    self.status = format!(
                        "เซิร์ฟเวอร์ขอ {} กำลังรอเชื่อมต่อใหม่…",
                        disiscraft::version::label(next)
                    );
                }
                Ok(SessionEvent::Disconnected(reason)) => {
                    self.status = self.redaction.filter(&reason, &self.login_pass);
                    break true;
                }
                Ok(SessionEvent::Throttled) => {
                    self.intent = Some(StopIntent::Stop);
                    self.retry_at = None;
                    self.status = crate::pacing::NOTICE.into();
                    break true;
                }
                Ok(SessionEvent::Stopped) => {
                    cancelled = true;
                    self.status = "หยุดแล้ว".into();
                    break true;
                }
                Err(mpsc::TryRecvError::Empty) => break false,
                Err(mpsc::TryRecvError::Disconnected) => break true,
            }
        };
        if !finished && self.intent.is_none() && self.state == BotState::Playing {
            if self
                .online_since
                .is_some_and(|at| at.elapsed() >= std::time::Duration::from_secs(60))
            {
                self.attempts = 0;
            }
            if self.auto_login && self.auto_login_due {
                let raw = self.login_pass.trim().to_string();
                if !raw.is_empty() {
                    let cmd = if raw.starts_with('/') {
                        raw
                    } else {
                        format!("/login {raw}")
                    };
                    match self.send_auth(&cmd) {
                        Ok(()) => self.auto_login_due = false,
                        Err(message) => {
                            self.feedback = message;
                            if cmd.chars().count() > 256 || cmd.chars().any(char::is_control) {
                                self.auto_login_due = false;
                            }
                        }
                    }
                }
            }
        }
        if finished && !self.state.idle() {
            let reason = self.redaction.filter(&self.status, &self.login_pass);
            self.state = if cancelled || self.intent == Some(StopIntent::Stop) {
                BotState::Stopped
            } else {
                BotState::Failed
            };
            let diagnosis = crate::diagnostics::diagnose(&reason);
            self.status = format!("{} · {}", diagnosis.label, diagnosis.detail);
            let can_retry = diagnosis.retry;
            self.last_disconnect = Some(diagnosis);
            self.online_since = None;
            // A terminal server response may race a restart request.
            if self.intent == Some(StopIntent::Restart) && !can_retry && !cancelled {
                self.intent = Some(StopIntent::Stop);
            }
            if self.intent.is_none() && self.reconnect {
                if can_retry && self.attempts < crate::diagnostics::MAX_RETRIES {
                    let jitter = self.player.bytes().fold(0u64, |a, b| a + b as u64) % 4;
                    let delay = crate::diagnostics::delay(self.attempts)
                        + std::time::Duration::from_secs(jitter);
                    self.retry_at = Some(std::time::Instant::now() + delay);
                    self.state = BotState::Reconnecting;
                } else {
                    self.retry_at = None;
                    self.status.push_str(if can_retry {
                        " · หยุดลองหลังครบ 6 ครั้ง"
                    } else {
                        " · หยุดต่ออัตโนมัติ กรุณาตรวจสอบก่อนกดเริ่มใหม่"
                    });
                }
            }
        }
        if finished {
            self.stop.take();
            if self
                .retry_at
                .is_some_and(|at| std::time::Instant::now() >= at)
            {
                self.retry_at = None;
                self.attempts += 1;
                self.start_attempt(runtime, wake);
                return;
            }
            if self.intent.take() == Some(StopIntent::Restart) {
                self.start(runtime, wake);
            }
        }
    }

    pub fn start(&mut self, runtime: &Handle, wake: &Wake) {
        if !self.state.idle() {
            return;
        }
        self.attempts = 0;
        self.retry_at = None;
        self.start_attempt(runtime, wake);
    }
    fn start_attempt(&mut self, runtime: &Handle, wake: &Wake) {
        if !self.state.idle() {
            return;
        }
        self.intent = None;
        match Self::connect(
            runtime,
            wake.clone(),
            self.address.clone(),
            self.player.clone(),
            self.version,
        ) {
            Ok(mut session) => {
                session.reconnect = self.reconnect;
                session.attempts = self.attempts;
                session.last_disconnect = self.last_disconnect.take();
                session.login_pass = std::mem::take(&mut self.login_pass);
                session.auto_login = self.auto_login;
                session.chat_log = std::mem::take(&mut self.chat_log);
                session.keep_chat = self.keep_chat;
                session.chat_limit = self.chat_limit;
                session.trim_chat();
                *self = session;
            }
            Err(reason) => {
                self.status = reason;
                self.state = BotState::Failed;
            }
        }
    }
    pub fn restart(&mut self) {
        self.request_stop(StopIntent::Restart);
    }
    pub fn stop(&mut self) {
        self.request_stop(StopIntent::Stop);
    }
    fn request_stop(&mut self, intent: StopIntent) {
        self.retry_at = None;
        self.attempts = 0;
        self.intent = Some(intent);
        if let Some(cancel) = self.stop.take() {
            let _ = cancel.send(());
            self.state = BotState::Stopping;
            self.status = "กำลังหยุด…".into();
        } else {
            if self.state.idle() {
                self.state = BotState::Stopped;
            }
            self.status = "หยุดแล้ว".into();
        }
    }
    pub fn metric(&self) -> usize {
        match self.state {
            BotState::Playing => 1,
            BotState::Connecting | BotState::Reconnecting | BotState::Stopping => 2,
            BotState::Stopped | BotState::Failed => 3,
        }
    }

    #[cfg(test)]
    pub(crate) fn sample_chat(&mut self) -> tokio::sync::mpsc::Receiver<String> {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        self.commands.chat = tx;
        rx
    }

    #[cfg(test)]
    pub(crate) fn sample_online(&mut self) {
        self.status = "เข้าเกมแล้ว".into();
        self.state = BotState::Playing;
        self.readings = tokio::sync::watch::channel(Some((20, 15, 123, 70, 400))).1;
        self.bag = tokio::sync::watch::channel(BagSnapshot {
            slots: vec![None; 46],
            slot_count: 46,
            ..Default::default()
        })
        .1;
    }
}

#[cfg(test)]
mod tests;
