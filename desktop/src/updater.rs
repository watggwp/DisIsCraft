mod view;

use eframe::egui;
use std::cmp::Ordering;
use std::sync::mpsc::{self, Receiver};

const INSTALLED: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const CHECK: &str = include_str!("update_check.ps1");
const DOWNLOAD: &str = concat!(
    include_str!("update_verify.ps1"),
    "\n",
    include_str!("update_download.ps1")
);
const INSTALL: &str = concat!(
    include_str!("update_verify.ps1"),
    "\n",
    include_str!("update_replace.ps1"),
    "\n",
    include_str!("update_install.ps1")
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdatePolicy {
    GitHubChecksum,
    Authenticode(&'static str),
}

fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl UpdatePolicy {
    fn for_build(pin: Option<&'static str>) -> Result<Self, String> {
        match pin {
            None | Some("") => Ok(Self::GitHubChecksum),
            Some(pin) if is_sha256(pin) => Ok(Self::Authenticode(pin)),
            Some(_) => Err("คีย์ผู้เผยแพร่ในแอปไม่ถูกต้อง จึงหยุดการอัปเดต".into()),
        }
    }

    fn current() -> Result<Self, String> {
        Self::for_build(option_env!("DISISCRAFT_SIGNER_SHA256"))
    }

    // Both scripts use the policy compiled into the running client. Neither
    // release JSON nor inherited environment variables can select a different one.
    fn command(self, script: &str) -> std::process::Command {
        let mut cmd = powershell(script);
        match self {
            Self::GitHubChecksum => {
                cmd.env("DISISCRAFT_UPDATE_POLICY", "github-sha256")
                    .env_remove("DISISCRAFT_SIGNER_SHA256");
            }
            Self::Authenticode(pin) => {
                cmd.env("DISISCRAFT_UPDATE_POLICY", "authenticode")
                    .env("DISISCRAFT_SIGNER_SHA256", pin);
            }
        }
        cmd
    }
}

#[derive(serde::Deserialize)]
struct Staged {
    path: std::path::PathBuf,
    sha256: String,
    tag: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Check,
    Download,
}

struct Pending {
    job: Job,
    rx: Receiver<Result<serde_json::Value, String>>,
}

enum Failure {
    Check(String),
    Download(String),
    Install(String),
}

#[derive(Default)]
pub struct Updater {
    pending: Option<Pending>,
    // Keep the last valid response even when no download is needed.
    release: Option<serde_json::Value>,
    staged: Option<Staged>,
    error: Option<Failure>,
    confirm: bool,
    next_check: Option<std::time::Instant>,
    dismissed_version: Option<String>,
}

fn version(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.strip_prefix('v').unwrap_or(s).split('.');
    let mut numbers = [0; 3];
    for n in &mut numbers {
        let part = parts.next()?;
        if !part.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

fn compare(tag: &str) -> Option<Ordering> {
    Some(version(tag)?.cmp(&version(INSTALLED)?))
}

fn powershell(script: &str) -> std::process::Command {
    let mut cmd = crate::system_powershell();
    // PowerShell treats the BOM as command text when passed through -Command.
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        script.trim_start_matches('\u{feff}'),
    ]);
    cmd
}
impl Updater {
    fn latest(&self) -> Option<&str> {
        self.release.as_ref()?["tag_name"].as_str()
    }

    pub fn available(&self) -> Option<&str> {
        self.latest()
            .filter(|tag| compare(tag) == Some(Ordering::Greater))
    }

    fn start(&mut self, job: Job) {
        if self.pending.is_some() || self.confirm {
            return;
        }
        let release = match job {
            Job::Check => {
                self.next_check =
                    Some(std::time::Instant::now() + std::time::Duration::from_secs(3600));
                None
            }
            Job::Download if self.available().is_some() => self.release.clone(),
            Job::Download => return,
        };
        let (tx, rx) = mpsc::channel();
        self.pending = Some(Pending { job, rx });
        self.error = None;
        std::thread::spawn(move || {
            let result = (|| {
                let mut cmd = if let Some(r) = release {
                    let mut download = UpdatePolicy::current()?.command(DOWNLOAD);
                    download.env("DISISCRAFT_RELEASE", r.to_string());
                    download
                } else {
                    powershell(CHECK)
                };
                let out = cmd.output().map_err(|e| e.to_string())?;
                if !out.status.success() {
                    return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
                }
                serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
            })();
            let _ = tx.send(result);
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        let now = std::time::Instant::now();
        if cfg!(windows)
            && self.pending.is_none()
            && self.staged.is_none()
            && !self.confirm
            && self.next_check.is_none_or(|due| now >= due)
        {
            self.start(Job::Check);
        }
        if let Some(due) = self.next_check {
            ctx.request_repaint_after(
                due.saturating_duration_since(now)
                    .max(std::time::Duration::from_secs(1)),
            );
        }
        let Some(Pending { job, rx }) = &self.pending else {
            return;
        };
        let job = *job;
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => Err("งานอัปเดตหยุดลง ลองใหม่อีกครั้ง".into()),
        };
        self.pending = None;
        self.error = match (job, result) {
            (Job::Check, Ok(value)) => {
                let tag = value["tag_name"].as_str();
                if tag.and_then(compare).is_none() {
                    Some(Failure::Check("ข้อมูลรุ่นจาก GitHub ไม่ถูกต้อง".into()))
                } else {
                    if self.latest() != tag
                        || self.release.as_ref().map(|r| &r["assets"]) != Some(&value["assets"])
                    {
                        self.staged = None;
                        self.confirm = false;
                    }
                    self.release = Some(value);
                    None
                }
            }
            (Job::Download, Ok(value)) => {
                self.staged = serde_json::from_value::<Staged>(value)
                    .ok()
                    .filter(|stage| {
                        stage.path.is_absolute()
                            && is_sha256(&stage.sha256)
                            && self.available() == Some(stage.tag.as_str())
                    });
                self.staged.is_none().then(|| {
                    Failure::Download("ข้อมูลไฟล์ รุ่น หรือ SHA256 ไม่ถูกต้อง กรุณาดาวน์โหลดใหม่".into())
                })
            }
            (Job::Check, Err(e)) => Some(Failure::Check(e)),
            (Job::Download, Err(e)) => Some(Failure::Download(e)),
        };
    }

    fn notice_version(&self) -> Option<&str> {
        let tag = self.available()?;
        (self.dismissed_version.as_deref() != Some(tag)).then_some(tag)
    }
    pub fn notification(&mut self, ctx: &egui::Context) -> bool {
        let Some(tag) = self.notice_version().map(str::to_owned) else {
            return false;
        };
        let mut open = false;
        egui::TopBottomPanel::top("update-notification").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("มี DisIsCraft รุ่นใหม่ {tag} พร้อมอัปเดต"));
                if ui.button("ดูอัปเดต").clicked() {
                    open = true;
                }
                if ui.button("ไว้ภายหลัง").clicked() {
                    self.dismissed_version = Some(tag.clone());
                }
            });
        });
        open
    }
    fn install_command(&self, exe: &std::path::Path) -> Result<std::process::Command, String> {
        if !self.confirm || self.pending.is_some() {
            return Err("กรุณายืนยันการติดตั้ง".into());
        }
        let staged = self.staged.as_ref().ok_or("ยังไม่ได้ดาวน์โหลด")?;
        if self.available() != Some(staged.tag.as_str()) {
            return Err("รุ่นเปลี่ยนแล้ว กรุณาดาวน์โหลดใหม่".into());
        }
        let mut cmd = UpdatePolicy::current()?.command(INSTALL);
        cmd.env("DISISCRAFT_RELEASE_TAG", &staged.tag)
            .env("DISISCRAFT_UPDATE_SHA256", &staged.sha256)
            .env("DISISCRAFT_STAGE", &staged.path)
            .env("DISISCRAFT_TARGET", exe)
            .env("DISISCRAFT_PID", std::process::id().to_string());
        Ok(cmd)
    }
    fn install(&self) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut cmd = self.install_command(&exe)?;
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn complete(updater: &mut Updater, result: Result<serde_json::Value, String>) {
        let (tx, rx) = mpsc::channel();
        tx.send(result).unwrap();
        updater.pending = Some(Pending {
            job: Job::Check,
            rx,
        });
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| updater.tick(ctx));
    }

    #[cfg(windows)]
    #[test]
    fn long_release_highlights_the_features_before_the_full_notes() {
        let mut updater = Updater::default();
        let body = "Summary\n\n- **One** Long explanation\n- **Two** Extra detail\n- **Three** Details\n- **Four** Details\n## Download";
        complete(
            &mut updater,
            Ok(json!({"tag_name":"v99.0.0","body":body,"assets":[]})),
        );
        let text = page(&mut updater);
        for highlight in ["Summary", "One", "Two", "Three", "Four"] {
            assert!(text.contains(highlight), "{text}");
        }
        assert!(!text.contains("Long explanation"));
    }

    #[cfg(windows)]
    #[test]
    fn installation_still_needs_confirmation_and_cannot_follow_a_changed_tag() {
        let mut updater = Updater::default();
        complete(&mut updater, Ok(json!({"tag_name":"v99.0.0","assets":[]})));
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(json!({"path":std::env::temp_dir().join("mock-staging.exe"),"sha256":"a".repeat(64),"tag":"v99.0.0"}))).unwrap();
        updater.pending = Some(Pending {
            job: Job::Download,
            rx,
        });
        let _ = egui::Context::default().run(Default::default(), |ctx| updater.tick(ctx));
        let text = page(&mut updater);
        assert!(text.contains("ติดตั้งและเปิดใหม่") && !text.contains("ยืนยันปิดแอป"));
        let exe = std::env::temp_dir().join("test-only.exe");
        assert!(updater.install_command(&exe).is_err());
        updater.confirm = true;
        let cmd = updater.install_command(&exe).unwrap();
        assert!(cmd.get_envs().any(|(k, v)| k == "DISISCRAFT_UPDATE_SHA256"
            && v.unwrap() == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        let confirmation = page(&mut updater);
        assert!(confirmation.contains("ตัดการเชื่อมต่อบอททั้งหมด") && confirmation.contains("ไว้ภายหลัง"));
        complete(&mut updater, Ok(json!({"tag_name":"v99.1.0","assets":[]})));
        let changed = page(&mut updater);
        assert!(!changed.contains("ยืนยันปิดแอป") && changed.contains("ดาวน์โหลดอัปเดต"));
    }

    #[cfg(windows)]
    fn page(updater: &mut Updater) -> String {
        let ctx = egui::Context::default();
        let output = ctx.run(Default::default(), |ctx| {
            let pal = crate::theme::Palette::from_rgb(
                crate::theme::DEFAULT_BG,
                crate::theme::DEFAULT_ACCENT,
            );
            egui::CentralPanel::default().show(ctx, |ui| updater.ui(ui, &pal));
        });
        output
            .shapes
            .into_iter()
            .filter_map(|shape| match shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    #[cfg(windows)]
    fn version_numbers_share_a_row_and_sidebar_includes_the_target() {
        let mut updater = Updater::default();
        complete(
            &mut updater,
            Ok(json!({"tag_name":"v99.0.0","assets":[],"body":""})),
        );
        updater.dismissed_version = Some("v99.0.0".into());
        for width in [300.0, 950.0] {
            let ctx = egui::Context::default();
            let pal = crate::theme::Palette::from_rgb(
                crate::theme::DEFAULT_BG,
                crate::theme::DEFAULT_ACCENT,
            );
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 900.0),
                )),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                crate::theme::apply_visuals(ctx, &pal);
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.scope(|ui| {
                        ui.set_width(176.0);
                        updater.sidebar_button(ui, &pal);
                    });
                    updater.ui(ui, &pal);
                });
            });
            let labels: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some((text.galley.text(), text.pos)),
                    _ => None,
                })
                .collect();
            let row = |tag: &str| {
                labels
                    .iter()
                    .find(|(s, _)| *s == tag)
                    .unwrap_or_else(|| panic!("Missing {tag} at {width}pt. Rendered {labels:?}"))
                    .1
                    .y
            };
            assert!((row(INSTALLED) - row("v99.0.0")).abs() < 1.0, "{labels:?}");
            assert!(labels
                .iter()
                .any(|(s, _)| s.contains(INSTALLED) && s.contains("v99.0.0")));
        }
    }

    #[test]
    #[cfg(windows)]
    fn release_notes_ignore_a_utf8_bom_before_the_heading() {
        let mut updater = Updater::default();
        complete(
            &mut updater,
            Ok(
                json!({"tag_name":"v99.0.0","assets":[],"body":"\u{feff}# DisIsCraft 99.0.0\r\n\r\nImproved menus"}),
            ),
        );
        let text = page(&mut updater);
        assert!(
            text.contains("Improved menus") && !text.contains("# DisIsCraft"),
            "{text}"
        );
    }

    #[test]
    #[cfg(windows)]
    fn available_version_stays_visible_after_dismissing_banner() {
        let mut updater = Updater::default();
        complete(
            &mut updater,
            Ok(json!({"tag_name":"v99.0.0", "assets":[],
            "body":"# DisIsCraft 99.0.0\n- **New** feature\n| File | Use |\n| --- | --- |\n| `app.exe` | Run |"})),
        );
        updater.dismissed_version = Some("v99.0.0".into());
        assert!(updater.notice_version().is_none());
        let text = page(&mut updater);
        assert!(text.contains("รุ่นเก่า") && text.contains("มีอัปเดต"), "{text}");
        assert!(text.contains(env!("CARGO_PKG_VERSION")) && text.contains("v99.0.0"));
        assert!(text.contains("ดาวน์โหลดอัปเดต"));
        assert!(text.contains("feature") && text.contains("app.exe"));
        assert!(!text.contains("**") && !text.contains("| ---") && !text.contains('`'));
    }

    #[test]
    #[cfg(windows)]
    fn shows_both_versions_without_offering_downgrades() {
        let mut updater = Updater::default();
        let installed = format!("v{}", env!("CARGO_PKG_VERSION"));
        for tag in [installed.as_str(), "v0.0.1"] {
            complete(
                &mut updater,
                Ok(json!({"tag_name":tag, "assets":[], "body":""})),
            );
            let text = page(&mut updater);
            assert!(
                text.contains(&installed)
                    && text.matches(tag).count() == if tag == installed { 2 } else { 1 },
                "{text}"
            );
            assert!(updater.notice_version().is_none());
            assert!(!text.contains("ดาวน์โหลดอัปเดต"));
            assert_eq!(text.contains("ใช้รุ่นล่าสุดแล้ว"), tag == installed);
        }
    }

    #[test]
    #[cfg(windows)]
    fn failed_refresh_marks_cached_result_and_never_claims_current() {
        let mut updater = Updater::default();
        complete(
            &mut updater,
            Ok(json!({"tag_name":"v99.0.0", "assets":[], "body":""})),
        );
        complete(&mut updater, Err("offline".into()));
        let text = page(&mut updater);
        assert!(
            text.contains("v99.0.0") && text.contains("ครั้งก่อน"),
            "{text}"
        );
        for tag in ["779", "v99.0.0-beta"] {
            let mut empty = Updater::default();
            complete(&mut empty, Ok(json!({"tag_name":tag})));
            let text = page(&mut empty);
            assert!(
                !text.contains("ใช้รุ่นล่าสุดแล้ว") && !text.contains("ดาวน์โหลดอัปเดต"),
                "{text}"
            );
        }
    }

    #[test]
    fn inline_powershell_command_strips_utf8_bom() {
        let command = super::powershell("\u{feff}$ErrorActionPreference = 'Stop'");
        assert_eq!(
            command.get_args().last().unwrap(),
            "$ErrorActionPreference = 'Stop'"
        );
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
    #[cfg(windows)]
    #[test]
    fn unpinned_build_reaches_the_github_asset_check_instead_of_requiring_a_key() {
        if option_env!("DISISCRAFT_SIGNER_SHA256").is_some_and(|p| !p.is_empty()) {
            return;
        }
        let mut updater = Updater::default();
        complete(&mut updater, Ok(json!({"tag_name":"v99.0.0","assets":[]})));
        updater.start(Job::Download);
        let error = updater
            .pending
            .take()
            .unwrap()
            .rx
            .recv_timeout(std::time::Duration::from_secs(30))
            .unwrap()
            .unwrap_err();
        assert!(error.contains("Missing or invalid asset"), "{error}");
    }

    #[test]
    fn signing_policy_depends_on_build_only_and_never_falls_back_on_error() {
        use UpdatePolicy::*;
        for value in [None, Some("")] {
            assert_eq!(UpdatePolicy::for_build(value).unwrap(), GitHubChecksum);
        }
        for value in ["not-a-key", " ", "abc"] {
            assert!(UpdatePolicy::for_build(Some(value)).is_err());
        }
        const PIN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let signed = UpdatePolicy::for_build(Some(PIN)).unwrap();
        assert_eq!(signed, Authenticode(PIN));
        for script in [DOWNLOAD, INSTALL] {
            for (policy, mode, pin) in [
                (GitHubChecksum, "github-sha256", None),
                (signed, "authenticode", Some(PIN)),
            ] {
                let cmd = policy.command(script);
                let env = |key: &str| {
                    cmd.get_envs()
                        .find(|(k, _)| *k == key)
                        .unwrap()
                        .1
                        .and_then(|v| v.to_str())
                };
                assert_eq!(env("DISISCRAFT_UPDATE_POLICY"), Some(mode));
                assert_eq!(env("DISISCRAFT_SIGNER_SHA256"), pin);
            }
        }
    }

    #[test]
    fn compares_app_versions() {
        assert_eq!(compare("v99.0.0"), Some(Ordering::Greater));
        assert_eq!(compare("v0.1.0"), Some(Ordering::Less));
        assert_eq!(compare(env!("CARGO_PKG_VERSION")), Some(Ordering::Equal));
        assert_eq!(compare("v99.0.0-beta"), None);
        assert_eq!(compare("779"), None);
    }
}
