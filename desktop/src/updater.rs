use eframe::egui;
use std::sync::mpsc::{self, Receiver};

const CHECK: &str = include_str!("update_check.ps1");
const DOWNLOAD: &str = include_str!("update_download.ps1");
#[derive(Default)]
pub struct Updater {
    pending: Option<Receiver<Result<serde_json::Value, String>>>,
    release: Option<serde_json::Value>,
    staged: Option<std::path::PathBuf>,
    message: String,
    confirm: bool,
    next_check: Option<std::time::Instant>,
    dismissed_version: Option<String>,
}
fn newer(tag: &str) -> bool {
    fn version(s: &str) -> Option<Vec<u64>> {
        let parts: Vec<_> = s.strip_prefix('v').unwrap_or(s).split('.').collect();
        if parts.len() != 3 { return None; }
        parts.into_iter().map(|p| p.parse().ok()).collect()
    }
    matches!((version(tag), version(env!("CARGO_PKG_VERSION"))), (Some(a),Some(b)) if a > b)
}
fn powershell(script: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new("powershell.exe");
    // PowerShell treats the BOM as command text when passed through -Command.
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script.trim_start_matches('\u{feff}')]);
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}
impl Updater {
    fn start(&mut self, download: bool) {
        if !download { self.next_check = Some(std::time::Instant::now() + std::time::Duration::from_secs(3600)); }
        let release = self.release.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.message = if download { "กำลังดาวน์โหลดและตรวจ SHA256…" } else { "กำลังตรวจสอบรุ่นใหม่…" }.into();
        std::thread::spawn(move || {
            let result = (|| {
                let mut cmd = powershell(if download { DOWNLOAD } else { CHECK });
                if let Some(r) = release { cmd.env("DISISCRAFT_RELEASE", r.to_string()); }
                let out = cmd.output().map_err(|e| e.to_string())?;
                if !out.status.success() { return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()); }
                serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
            })();
            let _ = tx.send(result);
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        let now = std::time::Instant::now();
        if cfg!(windows) && self.pending.is_none() && self.staged.is_none() && !self.confirm
            && self.next_check.is_none_or(|due| now >= due) {
            self.start(false);
        }
        if let Some(due) = self.next_check {
            ctx.request_repaint_after(due.saturating_duration_since(now).max(std::time::Duration::from_secs(1)));
        }
        if let Some(rx) = &self.pending {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(value) if value["path"].is_string() => {
                            self.staged = value["path"].as_str().map(Into::into);
                            self.message = "พร้อมติดตั้งอัปเดต".into();
                        }
                        Ok(value) => {
                            if self.release.as_ref().map(|r| &r["tag_name"]) != Some(&value["tag_name"]) {
                                self.staged = None;
                                self.confirm = false;
                            }
                            self.release = if newer(value["tag_name"].as_str().unwrap_or("")) { Some(value) } else { None };
                            self.message = if self.release.is_some() { "พบรุ่นใหม่" } else { "ใช้รุ่นล่าสุดแล้ว" }.into();
                        }
                        Err(e) => self.message = format!("อัปเดตไม่สำเร็จ: {e}"),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.pending = None; self.message = "งานอัปเดตหยุดลง ลองใหม่อีกครั้ง".into(); }
                _ => {}
            }
        }
    }
    fn notice_version(&self) -> Option<&str> {
        let tag = self.release.as_ref()?["tag_name"].as_str()?;
        (self.dismissed_version.as_deref() != Some(tag)).then_some(tag)
    }
    pub fn notification(&mut self, ctx: &egui::Context) -> bool {
        let Some(tag) = self.notice_version().map(str::to_owned) else { return false; };
        let mut open = false;
        egui::TopBottomPanel::top("update-notification").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("มี DisIsCraft รุ่นใหม่ {tag} พร้อมอัปเดต"));
                if ui.button("ดูอัปเดต").clicked() { open = true; }
                if ui.button("ไว้ภายหลัง").clicked() { self.dismissed_version = Some(tag.clone()); }
            });
        });
        open
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        if !cfg!(windows) { ui.label("อัปเดตในแอปรองรับ Windows native"); return; }
        if ui.add_enabled(self.pending.is_none(), egui::Button::new("ตรวจสอบอัปเดต")).clicked() { self.start(false); }
        ui.label(&self.message);
        if let Some(r) = &self.release {
            ui.heading(r["tag_name"].as_str().unwrap_or(""));
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| { ui.label(r["body"].as_str().unwrap_or("")); });
            if self.staged.is_none() && ui.add_enabled(self.pending.is_none(), egui::Button::new("ดาวน์โหลดอัปเดต")).clicked() { self.start(true); }
        }
        if self.staged.is_some() && ui.button("ติดตั้งและเปิดใหม่").clicked() { self.confirm = true; }
        if self.confirm {
            ui.label("การติดตั้งจะปิดแอปและตัดการเชื่อมต่อบอททั้งหมด แล้วเปิดแอปใหม่");
            if ui.button("ยืนยันปิดแอปและติดตั้ง").clicked() {
                match self.install() {
                    Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(e) => self.message = e,
                }
                self.confirm = false;
            }
            if ui.button("ไว้ภายหลัง").clicked() { self.confirm = false; }
        }
    }
    fn install(&self) -> Result<(), String> {
        let staged = self.staged.as_ref().ok_or("ยังไม่ได้ดาวน์โหลด")?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let helper = staged.parent().ok_or("Invalid staging path")?.join("install.ps1");
        std::fs::write(&helper, include_str!("update_install.ps1")).map_err(|e| e.to_string())?;
        let mut cmd = powershell("& $env:DISISCRAFT_HELPER");
        cmd.env("DISISCRAFT_HELPER", helper).env("DISISCRAFT_STAGE", staged)
            .env("DISISCRAFT_TARGET", exe).env("DISISCRAFT_PID", std::process::id().to_string());
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn inline_powershell_command_strips_utf8_bom() {
        let command = super::powershell("\u{feff}$ErrorActionPreference = 'Stop'");
        assert_eq!(command.get_args().last().unwrap(), "$ErrorActionPreference = 'Stop'");
    }
    #[test]
    fn notification_is_dismissed_only_for_that_release() {
        let mut updater = super::Updater::default();
        assert_eq!(updater.notice_version(), None);
        updater.release = Some(serde_json::json!({"tag_name": "v99.0.0"}));
        assert_eq!(updater.notice_version(), Some("v99.0.0"));
        updater.dismissed_version = Some("v99.0.0".into());
        assert_eq!(updater.notice_version(), None);
        updater.release = Some(serde_json::json!({"tag_name": "v99.1.0"}));
        assert_eq!(updater.notice_version(), Some("v99.1.0"));
    }
    #[test]
    fn compares_app_versions() {
        assert!(super::newer("v99.0.0"));
        assert!(!super::newer("v0.1.0"));
        assert!(!super::newer(env!("CARGO_PKG_VERSION")));
        assert!(!super::newer("v99.0.0-beta"));
        assert!(!super::newer("779"));
    }
}
