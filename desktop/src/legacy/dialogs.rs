//! Play-state dialogs. Only explicit user actions can send a reply.
use super::*;
use crate::server_menu::{Choice, DialogView, MenuButton, Screen};
use serde_json::Value;

fn value(tag: u8, b: &mut &[u8], depth: u8, nodes: &mut usize) -> io::Result<Value> {
    if depth > 16 || *nodes == 0 {
        return Err(invalid());
    }
    *nodes -= 1;
    Ok(match tag {
        1 => Value::Bool(bytes(b, 1)?[0] != 0),
        8 => Value::String(read_nbt_str(b).ok_or_else(invalid)?),
        9 => {
            let elem = bytes(b, 1)?[0];
            let n = u32::from_be_bytes(array(b)?);
            if n > 1024 {
                return Err(invalid());
            }
            let mut list = Vec::new();
            for _ in 0..n {
                list.push(value(elem, b, depth + 1, nodes)?);
            }
            Value::Array(list)
        }
        10 => {
            let mut map = serde_json::Map::new();
            loop {
                let tag = bytes(b, 1)?[0];
                if tag == 0 {
                    break;
                }
                let key = read_nbt_str(b).ok_or_else(invalid)?;
                if key == "additions" && tag == 10 {
                    let start = *b;
                    read_nbt_payload(tag, b, &mut String::new(), 0).ok_or_else(invalid)?;
                    let len = start.len() - b.len();
                    if len > 4096 {
                        return Err(invalid());
                    }
                    map.insert(
                        key,
                        Value::Array(start[..len].iter().copied().map(Value::from).collect()),
                    );
                } else {
                    map.insert(key, value(tag, b, depth + 1, nodes)?);
                }
            }
            Value::Object(map)
        }
        _ => {
            read_nbt_payload(tag, b, &mut String::new(), 0).ok_or_else(invalid)?;
            Value::Null
        }
    })
}
fn text(v: &Value) -> String {
    let mut out = String::new();
    json_text(v, &mut out);
    out.chars().take(512).collect()
}
fn list(v: &Value) -> &[Value] {
    match v {
        Value::Array(items) => items,
        Value::Null => &[],
        _ => std::slice::from_ref(v),
    }
}
fn kind(v: &Value) -> &str {
    v["type"]
        .as_str()
        .unwrap_or_default()
        .trim_start_matches("minecraft:")
}

enum Reply {
    Close,
    Command(String),
    Custom(Vec<u8>),
    Show(Value),
}
#[derive(Default)]
pub(super) struct Dialogs {
    registry: Vec<(String, Value)>,
    replies: Vec<(Choice, Reply)>,
}
pub(super) enum Send {
    Command(String),
    Custom(Vec<u8>),
}

impl Dialogs {
    pub fn registry(&mut self, mut b: &[u8]) -> io::Result<()> {
        if read_string(&mut b)? != "minecraft:dialog" {
            return Ok(());
        }
        let count = take(&mut b)?;
        if count > 256 || b.len() > 524288 {
            return Err(invalid());
        }
        let mut registry = Vec::new();
        let mut nodes = 8192;
        for _ in 0..count {
            let key = read_string(&mut b)?;
            let data = if bytes(&mut b, 1)?[0] == 0 {
                Value::Null
            } else {
                let tag = bytes(&mut b, 1)?[0];
                value(tag, &mut b, 0, &mut nodes)?
            };
            registry.push((key, data));
        }
        self.registry = registry;
        Ok(())
    }

    pub fn show(&mut self, screen: &mut Screen, mut b: &[u8]) -> io::Result<()> {
        if b.len() > 131072 {
            return Err(invalid());
        }
        let id = take(&mut b)?;
        let dialog = if id == 0 {
            let tag = bytes(&mut b, 1)?[0];
            value(tag, &mut b, 0, &mut 2048)?
        } else {
            self.registry
                .get(id as usize - 1)
                .ok_or_else(invalid)?
                .1
                .clone()
        };
        self.open(screen, &dialog)
    }

    fn reply(&self, action: &Value) -> Option<Reply> {
        match kind(action) {
            "" if action.is_null() => Some(Reply::Close),
            "run_command" => {
                let cmd = action["command"].as_str()?.trim();
                let line = format!("/{}", cmd.trim_start_matches('/'));
                if line.len() <= 1
                    || line.encode_utf16().count() > 256
                    || line.chars().any(char::is_control)
                    || crate::session::auth::is_auth(&line)
                {
                    return None;
                }
                Some(Reply::Command(line))
            }
            "custom" => {
                let id = action["id"].as_str()?;
                if id.is_empty()
                    || id.len() > 256
                    || !id.bytes().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || b"_./:-".contains(&c)
                    })
                {
                    return None;
                }
                let mut body = Vec::new();
                string(id, &mut body);
                if let Some(extra) = action["additions"].as_array() {
                    body.extend([1, 10]);
                    for x in extra {
                        body.push(u8::try_from(x.as_u64()?).ok()?);
                    }
                } else {
                    body.push(0);
                }
                Some(Reply::Custom(body))
            }
            "show_dialog" => {
                let next = &action["dialog"];
                if let Some(key) = next.as_str() {
                    Some(Reply::Show(
                        self.registry.iter().find(|(k, _)| k == key)?.1.clone(),
                    ))
                } else if next.is_object() {
                    Some(Reply::Show(next.clone()))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn open(&mut self, screen: &mut Screen, d: &Value) -> io::Result<()> {
        if !d.is_object() {
            return Err(invalid());
        }
        let mut view = DialogView {
            title: text(&d["title"]),
            close: d["can_close_with_escape"].as_bool().unwrap_or(true),
            ..Default::default()
        };
        for part in list(&d["body"]).iter().take(64) {
            view.body.push(text(part.get("contents").unwrap_or(part)));
        }
        let inputs = !list(&d["inputs"]).is_empty();
        if inputs {
            view.body.push("ยังไม่รองรับแบบฟอร์มที่ต้องกรอกข้อมูล".into());
        }
        self.replies.clear();
        let mut buttons: Vec<_> = match kind(d) {
            "confirmation" => vec![&d["yes"], &d["no"]],
            "notice" => vec![&d["action"]],
            _ => list(&d["actions"]).iter().take(64).collect(),
        };
        let exit = buttons.len();
        if !d["exit_action"].is_null() {
            buttons.push(&d["exit_action"]);
        }
        for (i, button) in buttons.into_iter().enumerate() {
            let choice = if i == exit {
                Choice::Exit
            } else {
                Choice::Button(i)
            };
            let mut label = text(&button["label"]);
            if label.is_empty() {
                label = "ปิด".into();
            }
            let reply = self
                .reply(&button["action"])
                .filter(|_| !inputs || choice == Choice::Exit);
            let enabled = reply.is_some();
            if let Some(reply) = reply {
                if let Reply::Command(cmd) = &reply {
                    label.push_str(&format!(" · {cmd}"));
                }
                self.replies.push((choice, reply));
            }
            view.buttons.push(MenuButton {
                label,
                choice,
                enabled,
                tooltip: button.get("tooltip").map(text),
            });
        }
        screen.change(screen.window, Some(std::sync::Arc::new(view)));
        Ok(())
    }

    pub fn answer(&mut self, screen: &mut Screen, choice: Choice, confirmed: bool) -> Option<Send> {
        let view = screen.dialog.as_ref()?;
        if screen.confirmation.is_some() {
            return None;
        }
        let response = if choice == Choice::Close && view.close {
            &Reply::Close
        } else {
            &self.replies.iter().find(|(key, _)| *key == choice)?.1
        };
        let send = match response {
            Reply::Close => None,
            Reply::Command(line) if !confirmed => {
                screen.confirmation = Some((choice, line.clone()));
                screen.generation = screen.generation.wrapping_add(1);
                screen.notify("ตรวจสอบคำสั่งก่อนยืนยัน");
                return None;
            }
            Reply::Command(line) => Some(Send::Command(line.clone())),
            Reply::Custom(body) => Some(Send::Custom(body.clone())),
            Reply::Show(next) => {
                let _ = self.open(screen, &next.clone());
                return None;
            }
        };
        screen.change(screen.window, None);
        send
    }
}

#[test]
fn hold_commands_disable_auth_and_allow_explicit_custom_click() {
    let mut dialogs = Dialogs::default();
    let mut screen = Screen::default();
    let d = serde_json::json!({"type":"multi_action","title":"Select","actions":[
        {"label":"Play","action":{"type":"run_command","command":"play"}},
        {"label":"Sign in","action":{"type":"run_command","command":"/login test"}},
        {"label":"Choose","action":{"type":"custom","id":"test:go"}}]});
    dialogs.open(&mut screen, &d).unwrap();
    assert!(!screen.dialog.as_ref().unwrap().buttons[1].enabled);
    assert!(dialogs
        .answer(&mut screen, Choice::Button(0), false)
        .is_none());
    let (choice, line) = screen.confirmation.take().unwrap();
    assert_eq!(line, "/play");
    assert!(
        matches!(dialogs.answer(&mut screen,choice,true),Some(Send::Command(cmd)) if cmd==line)
    );
    dialogs.open(&mut screen, &d).unwrap();
    assert!(
        matches!(dialogs.answer(&mut screen,Choice::Button(2),false),Some(Send::Custom(body)) if body==b"\x07test:go\x00")
    );
    assert!(dialogs
        .show(&mut screen, &[0, 10, 9, 0, 0, 8, 255, 255, 255, 255])
        .is_err());
}
