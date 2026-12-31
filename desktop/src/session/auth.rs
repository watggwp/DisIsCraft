//! Credentials go to the transport only. Never use the command as UI feedback.
use super::Session;

pub(crate) fn is_auth(text: &str) -> bool {
    let Some(rest) = text.trim_start().strip_prefix('/') else {
        return false;
    };
    let name = rest.trim_start().split_whitespace().next().unwrap_or("");
    matches!(
        name.rsplit(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "login" | "l" | "register" | "reg" | "changepassword" | "unregister"
    )
}

#[derive(Default)]
pub(super) struct Redaction {
    // Some plugins echo just an argument. Keep a bounded, session-only list.
    arguments: Vec<String>,
    suppress: bool,
}

impl Redaction {
    fn remember(&mut self, cmd: &str) {
        for value in cmd.trim_start_matches('/').split_whitespace().skip(1) {
            if self.arguments.iter().any(|arg| arg == value) {
                continue;
            }
            if self.arguments.len() >= 32 {
                self.suppress = true;
                return;
            }
            self.arguments.push(value.into());
        }
    }

    pub(super) fn filter(&self, text: &str, login: &str) -> String {
        let login = login.trim();
        let configured = if login.starts_with('/') {
            login
                .split_whitespace()
                .skip(1)
                .any(|arg| text.contains(arg))
        } else {
            !login.is_empty() && text.contains(login)
        };
        if self.suppress
            || configured
            || self.arguments.iter().any(|v| text.contains(v))
            || text.match_indices('/').any(|(i, _)| is_auth(&text[i..]))
        {
            return "[ซ่อนข้อมูลเข้าระบบ]".into();
        }
        text.to_owned()
    }
}

impl Session {
    pub(crate) fn send_from_display(&mut self, text: &str, remote: bool) -> Result<(), String> {
        if remote && is_auth(text) {
            return Err("ส่งคำสั่งยืนยันตัวตนที่เครื่องหลักเท่านั้น".into());
        }
        self.send_chat(text)
    }

    pub fn send_chat(&mut self, text: &str) -> Result<(), String> {
        if is_auth(text) {
            return self.send_auth(text);
        }
        self.queue_text(text)?;
        self.push_chat_line(format!("[คุณ] {}", text.trim()));
        Ok(())
    }

    pub(super) fn send_auth(&mut self, cmd: &str) -> Result<(), String> {
        self.queue_text(cmd)?;
        self.redaction.remember(cmd.trim());
        Ok(())
    }

    fn queue_text(&self, text: &str) -> Result<(), String> {
        if self.metric() != 1 {
            return Err("รอบอทเข้าเกมก่อนส่งข้อความ".into());
        }
        let clean = text.trim();
        if clean.is_empty() || clean.chars().count() > 256 || clean.chars().any(char::is_control) {
            return Err("ใช้ข้อความบรรทัดเดียว 1–256 ตัวอักษร".into());
        }
        self.chat_tx
            .try_send(clean.to_owned())
            .map_err(|e| match e {
                tokio::sync::mpsc::error::TrySendError::Full(_) => {
                    "คิวแชตเต็ม กรุณารอก่อนส่งอีกครั้ง".into()
                }
                tokio::sync::mpsc::error::TrySendError::Closed(_) => {
                    "เซสชันปิดแล้ว กรุณาเชื่อมต่อใหม่".into()
                }
            })
    }
}
