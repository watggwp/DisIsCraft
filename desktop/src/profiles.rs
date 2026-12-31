use crate::session::Session;
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    sync::mpsc,
};
const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_PROFILES: usize = 1000;

#[derive(Debug)]
pub struct Profile {
    pub address: String,
    pub player: String,
    pub version: u16,
    pub reconnect: bool,
    pub keep_chat: bool,
    pub chat_limit: usize,
    pub login: Option<String>,
    pub auto_login: bool,
}
pub fn encode(sessions: &[Session], secrets: bool) -> Value {
    json!({"format": "disiscraft-profiles", "schema": 1, "app_version": env!("CARGO_PKG_VERSION"),
        "profiles": sessions.iter().map(|s| s.backup_profile(secrets)).collect::<Vec<_>>()})
}
pub fn decode(bytes: &[u8], secrets: bool) -> Result<Vec<Profile>, String> {
    if bytes.len() > MAX_BYTES {
        return Err("ไฟล์สำรองใหญ่เกิน 5 MiB".into());
    }
    let root: Value = serde_json::from_slice(bytes).map_err(|_| "ไฟล์ไม่ใช่ JSON สำรองที่ถูกต้อง")?;
    if root["format"] != "disiscraft-profiles" || root["schema"] != 1 {
        return Err("รูปแบบหรือ schema ไฟล์สำรองไม่รองรับ".into());
    }
    let entries = root["profiles"].as_array().ok_or("ไม่พบรายการโปรไฟล์")?;
    if entries.len() > MAX_PROFILES {
        return Err("นำเข้าได้ไม่เกิน 1000 โปรไฟล์ต่อครั้ง".into());
    }
    let mut keys = std::collections::BTreeSet::new();
    entries
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let error = || format!("โปรไฟล์ลำดับ {} มีข้อมูลไม่ถูกต้อง", i + 1);
            let address = v["address"].as_str().ok_or_else(error)?.to_owned();
            let player = v["player"].as_str().ok_or_else(error)?.to_owned();
            let valid_address = address.parse::<ghast_client::connect::TargetAddr>().is_ok()
                && address
                    .rsplit_once(':')
                    .is_some_and(|(_, port)| port.parse::<u16>().is_ok_and(|p| p > 0));
            if !valid_address
                || address.len() > 320
                || address.chars().any(|c| c.is_whitespace() || c.is_control())
                || player.is_empty()
                || player.len() > 16
                || !player
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(error());
            }
            if !keys.insert((address.to_lowercase(), player.to_lowercase())) {
                return Err(format!("โปรไฟล์ซ้ำในไฟล์: {address} / {player}"));
            }
            let version = v["version"].as_u64().ok_or_else(error)?;
            if !matches!(version, 0 | 774 | 776 | 778 | 779) {
                return Err(format!("โปรไฟล์ {} ใช้โปรโตคอลที่ยังไม่รองรับ", i + 1));
            }
            let read_bool = |key: &str| -> Result<bool, String> {
                match v.get(key) {
                    None => Ok(false),
                    Some(value) => value.as_bool().ok_or_else(error),
                }
            };
            let limit = match v.get("chat_limit") {
                None => 120,
                Some(value) => value
                    .as_u64()
                    .filter(|n| (1..=500).contains(n))
                    .ok_or_else(error)? as usize,
            };
            let login = match v.get("login") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) if s.len() <= 1024 && !s.contains(['\r', '\n']) => {
                    secrets.then(|| s.clone())
                }
                _ => return Err(error()),
            };
            Ok(Profile {
                address,
                player,
                version: version as u16,
                reconnect: read_bool("reconnect")?,
                keep_chat: read_bool("keep_chat")?,
                chat_limit: limit,
                auto_login: secrets && read_bool("auto_login")? && login.is_some(),
                login,
            })
        })
        .collect()
}
enum Outcome {
    Saved,
    Loaded(Vec<Profile>),
    Cancelled,
}
#[derive(serde::Serialize)]
pub enum WebFile {
    Import,
    Export(String),
}

#[derive(Default)]
pub struct BackupUi {
    pub web_file: Option<WebFile>,
    web_import: Option<bool>,
    secrets: bool,
    pending: Option<mpsc::Receiver<Result<Outcome, String>>>,
    imported: Option<Vec<Profile>>,
    message: String,
}
fn dialog(save: bool) -> Result<Option<std::path::PathBuf>, String> {
    let script = r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=New-Object System.Text.UTF8Encoding
Add-Type -AssemblyName System.Windows.Forms
if ($env:DISISCRAFT_SAVE -eq '1') {
    $d=New-Object System.Windows.Forms.SaveFileDialog
    $d.FileName='DisIsCraft-profiles.json'
    $d.OverwritePrompt=$true
} else { $d=New-Object System.Windows.Forms.OpenFileDialog; $d.CheckFileExists=$true }
$d.Filter='DisIsCraft profiles (*.json)|*.json'
$d.DefaultExt='json'
try { if ($d.ShowDialog() -eq 'OK') { [Console]::Write($d.FileName) } } finally { $d.Dispose() }
"#;
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .env("DISISCRAFT_SAVE", if save { "1" } else { "0" });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("เปิดหน้าต่างเลือกไฟล์ไม่สำเร็จ".into());
    }
    let path = String::from_utf8(out.stdout).map_err(|_| "อ่านชื่อไฟล์ไม่สำเร็จ")?;
    Ok((!path.is_empty()).then(|| path.into()))
}
fn save_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_file_name(format!(".DisIsCraft-{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result.map_err(|e| format!("บันทึกไฟล์สำรองไม่สำเร็จ: {e}"))
}
impl BackupUi {
    pub fn receive_web_file(&mut self, text: &str) {
        let Some(secrets) = self.web_import.take() else {
            return;
        };
        match decode(text.as_bytes(), secrets) {
            Ok(profiles) => {
                self.message = format!("อ่าน {} โปรไฟล์แล้ว พร้อมนำเข้า", profiles.len());
                self.imported = Some(profiles);
            }
            Err(error) => self.message = error,
        }
    }

    fn export(
        &mut self,
        sessions: &[Session],
        allow_secret_export: bool,
        ctx: &eframe::egui::Context,
    ) {
        self.begin(
            Some(encode(sessions, self.secrets && allow_secret_export)),
            ctx,
        );
    }

    fn begin(&mut self, export: Option<Value>, ctx: &eframe::egui::Context) {
        if crate::mobile::remote(ctx) {
            self.web_import = None;
            self.message.clear();
            self.web_file = match export {
                Some(value) => match serde_json::to_string_pretty(&value) {
                    Ok(text) if text.len() <= MAX_BYTES => Some(WebFile::Export(text)),
                    _ => {
                        self.message = "ไฟล์สำรองใหญ่เกิน 5 MiB".into();
                        None
                    }
                },
                None => {
                    self.web_import = Some(self.secrets);
                    Some(WebFile::Import)
                }
            };
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.imported = None;
        self.message = "กำลังเลือกไฟล์…".into();
        let secrets = self.secrets;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let Some(path) = dialog(export.is_some())? else {
                    return Ok(Outcome::Cancelled);
                };
                if let Some(value) = export {
                    let bytes = serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?;
                    if bytes.len() > MAX_BYTES {
                        return Err("ไฟล์สำรองใหญ่เกิน 5 MiB".into());
                    }
                    save_atomic(&path, &bytes)?;
                    Ok(Outcome::Saved)
                } else {
                    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
                    let mut bytes = Vec::new();
                    file.take((MAX_BYTES + 1) as u64)
                        .read_to_end(&mut bytes)
                        .map_err(|e| e.to_string())?;
                    decode(&bytes, secrets).map(Outcome::Loaded)
                }
            })();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn ui(
        &mut self,
        ui: &mut eframe::egui::Ui,
        sessions: &mut Vec<Session>,
        p: &crate::theme::Palette,
        allow_secret_export: bool,
    ) {
        crate::theme::section(ui, crate::theme::NavIcon::Clean, "สำรองและนำเข้าโปรไฟล์", p);
        crate::theme::hint(
            ui,
            "นำเข้าเฉพาะชื่อที่ยังไม่มีในเซิร์ฟเวอร์นั้น บอทจะยังไม่เชื่อมต่อจนกว่าจะสั่งเริ่ม",
            p,
        );
        if let Some(rx) = &self.pending {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(Outcome::Saved) => self.message = "บันทึกไฟล์สำรองแล้ว".into(),
                        Ok(Outcome::Loaded(profiles)) => {
                            self.message = format!("อ่าน {} โปรไฟล์แล้ว พร้อมนำเข้า", profiles.len());
                            self.imported = Some(profiles)
                        }
                        Ok(Outcome::Cancelled) => self.message = "ยกเลิกเลือกไฟล์".into(),
                        Err(e) => self.message = e,
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.message = "งานไฟล์หยุดลง ลองใหม่อีกครั้ง".into()
                }
                _ => {}
            }
        }
        ui.add_enabled_ui(self.pending.is_none() && self.imported.is_none(), |ui| {
            ui.checkbox(
                &mut self.secrets,
                if allow_secret_export {
                    "รวม/อนุญาตนำเข้ารหัสผ่าน (ไฟล์ JSON ไม่เข้ารหัส)"
                } else {
                    "นำเข้ารหัสผ่าน (ไฟล์สำรองจากเว็บจะไม่รวมรหัส)"
                },
            );
            ui.horizontal_wrapped(|ui| {
                if crate::theme::primary_button(ui, "สำรองเป็นไฟล์…", p).clicked()
                {
                    self.export(sessions, allow_secret_export, ui.ctx())
                }
                if ui.button("นำเข้าจากไฟล์…").clicked() {
                    self.begin(None, ui.ctx())
                }
            });
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if let Some(profiles) = &self.imported {
            let duplicate = profiles
                .iter()
                .filter(|p| {
                    sessions.iter().any(|s| {
                        s.address.eq_ignore_ascii_case(&p.address)
                            && s.player.eq_ignore_ascii_case(&p.player)
                    })
                })
                .count();
            ui.label(format!(
                "จะเพิ่ม {} รายการ · ข้ามรายการซ้ำ {duplicate} รายการ",
                profiles.len() - duplicate
            ));
            if sessions.len() + profiles.len() - duplicate > MAX_PROFILES {
                ui.label("รวมแล้วเกิน 1000 โปรไฟล์ กรุณาลดจำนวนก่อนนำเข้า");
            } else if ui.button("ยืนยันเพิ่มโปรไฟล์").clicked()
            {
                let profiles = self.imported.take().unwrap();
                let mut added = 0;
                for p in profiles {
                    if sessions.iter().any(|s| {
                        s.address.eq_ignore_ascii_case(&p.address)
                            && s.player.eq_ignore_ascii_case(&p.player)
                    }) {
                        continue;
                    }
                    let mut s = Session::saved(p.address.clone(), p.player.clone(), p.version);
                    s.apply_profile(p);
                    sessions.push(s);
                    added += 1;
                }
                self.message = format!("นำเข้าสำเร็จ {added} รายการ โดยยังไม่เชื่อมต่อบอท");
            }
            if ui.button("ยกเลิกนำเข้า").clicked() {
                self.imported = None;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_backup_respects_secret_selection_and_requires_import_confirmation() {
        use eframe::egui;
        let mut app = crate::layout_tests::sample();
        let mut backup = BackupUi::default();
        let ctx = egui::Context::default();
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("lan-host"), egui::Context::default()));
        app.sessions[0].set_auto_login("test-password".into());
        // Even a checked box in the browser must respect the host's setting.
        backup.secrets = true;
        backup.export(&app.sessions, false, &ctx);
        let Some(WebFile::Export(text)) = backup.web_file.take() else {
            panic!("expected JSON export")
        };
        assert!(!text.contains("test-password"));
        assert!(backup.pending.is_none());
        backup.export(&app.sessions, true, &ctx);
        assert!(
            matches!(backup.web_file.take(),Some(WebFile::Export(json)) if json.contains("test-password"))
        );
        backup.secrets = false;
        backup.receive_web_file(&text);
        assert!(backup.imported.is_none());
        backup.begin(None, &ctx);
        assert!(matches!(backup.web_file, Some(WebFile::Import)));
        backup.receive_web_file(&text);
        assert_eq!(backup.imported.as_ref().unwrap().len(), 2);
        assert_eq!(app.sessions.len(), 2);
    }
    #[test]
    fn secrets_require_opt_in_on_export_and_import() {
        let mut s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        s.set_auto_login("secret123".into());
        s.reconnect = true;
        s.keep_chat = true;
        s.chat_limit = 42;
        let sessions = vec![s];
        let plain = encode(&sessions, false);
        assert!(!plain.to_string().contains("secret123"));
        let with_secret = serde_json::to_vec(&encode(&sessions, true)).unwrap();
        assert_eq!(decode(&with_secret, false).unwrap()[0].login, None);
        let mut profiles = decode(&with_secret, true).unwrap();
        let p = profiles.pop().unwrap();
        assert_eq!(p.login.as_deref(), Some("secret123"));
        assert!(p.reconnect && p.keep_chat && p.auto_login);
        assert_eq!(p.chat_limit, 42);
        let mut restored = Session::saved(p.address.clone(), p.player.clone(), p.version);
        restored.apply_profile(p);
        assert_eq!(
            encode(&[restored], true)["profiles"],
            encode(&sessions, true)["profiles"]
        );
    }
    #[test]
    fn validates_whole_backup_and_rejects_duplicates_and_bad_versions() {
        let s = Session::saved("localhost:25565".into(), "Bot".into(), 779);
        let mut root = encode(&[s], false);
        root["profiles"][0]["version"] = json!(999);
        assert!(decode(&serde_json::to_vec(&root).unwrap(), false).is_err());
        root["profiles"][0]["version"] = json!(779);
        let clone = root["profiles"][0].clone();
        root["profiles"].as_array_mut().unwrap().push(clone);
        assert!(decode(&serde_json::to_vec(&root).unwrap(), false).is_err());
        assert!(decode(&vec![b' '; MAX_BYTES + 1], false).is_err());
    }
    #[test]
    fn save_replaces_file_without_leaving_temporary_files() {
        let dir =
            std::env::temp_dir().join(format!("DisIsCraft-backup-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("profiles.json");
        save_atomic(&path, b"old").unwrap();
        save_atomic(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
