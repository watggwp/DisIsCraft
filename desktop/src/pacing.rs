use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

const SPACING: Duration = Duration::from_secs(3);
const PAUSE: Duration = Duration::from_secs(60);
pub const NOTICE: &str =
    "เซิร์ฟเวอร์ขอให้เว้นช่วงล็อกอิน แอปพักการเชื่อมต่อไปยังเซิร์ฟเวอร์นี้ 60 วินาที แล้วจึงกดเริ่มอีกครั้ง";
static LIMITS: LazyLock<Mutex<HashMap<String, (Instant, bool)>>> = LazyLock::new(Default::default);

pub fn refused(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    text.contains("logging in too fast")
        || text.contains("logging in too quickly")
        || text.contains("connection throttled")
}

pub fn pause(address: &str) {
    let mut limits = LIMITS.lock().unwrap();
    limits.insert(address.to_ascii_lowercase(), (Instant::now() + PAUSE, true));
}

pub async fn admit(address: &str) -> Result<(), &'static str> {
    let key = address.to_ascii_lowercase();
    loop {
        let wait = {
            let mut limits = LIMITS.lock().unwrap();
            let now = Instant::now();
            limits.retain(|_, (end, _)| *end > now);
            match limits.get(&key) {
                Some((_, true)) => return Err(NOTICE),
                Some((end, false)) => *end - now,
                None => {
                    limits.insert(key.clone(), (now + SPACING, false));
                    return Ok(());
                }
            }
        };
        tokio::time::sleep(wait).await;
    }
}

#[tokio::test]
async fn refuses_another_bot_after_reported_throttle() {
    let server = "example.invalid:25565";
    assert!(refused(
        r#"{"text":"You are logging in too fast, try again later."}"#
    ));
    pause(server);
    assert_eq!(admit(server).await, Err(NOTICE));
    assert!(admit("other.invalid:25565").await.is_ok());
}
