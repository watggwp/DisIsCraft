use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Diagnosis {
    pub label: &'static str,
    pub detail: String,
    pub retry: bool,
}
pub const MAX_RETRIES: u8 = 6;
pub fn delay(attempt: u8) -> Duration {
    Duration::from_secs((5u64 << attempt.min(6)).min(300))
}
pub fn diagnose(reason: &str) -> Diagnosis {
    let text = reason.to_lowercase();
    let has = |terms: &[&str]| terms.iter().any(|t| text.contains(t));
    let (label, retry) = if has(&["หยุดแล้ว", "กำลังหยุด"]) {
        ("หยุดโดยผู้ใช้", false)
    } else if has(&[
        "banned",
        "ถูกแบน",
        "ban reason",
        "multiplayer.disconnect.banned",
    ]) {
        ("ถูกแบน — ตรวจสอบกับผู้ดูแลเซิร์ฟเวอร์", false)
    } else if has(&[
        "wrong password",
        "incorrect password",
        "invalid password",
        "รหัสผ่านผิด",
        "รหัสผ่านไม่ถูก",
        "invalid session",
        "failed to verify",
        "authentication",
        "not authenticated",
        "premium",
        "online-mode",
        "not logged in",
        "login timeout",
        "login timed out",
        "invalidsession",
        "not registered",
    ]) {
        ("ข้อมูลเข้าระบบหรือการยืนยันบัญชีมีปัญหา", false)
    } else if has(&[
        "already connected",
        "already logged in",
        "duplicate login",
        "logged in from another",
    ]) {
        ("บัญชีนี้เชื่อมต่ออยู่แล้ว", false)
    } else if has(&["whitelist", "white-listed", "not whitelisted", "allowlist"]) {
        ("บัญชียังไม่ได้รับอนุญาตเข้าเซิร์ฟเวอร์", false)
    } else if has(&[
        "outdated",
        "incompatible",
        "unsupported",
        "ยังไม่รองรับ",
        "รุ่นที่เลือก",
        "version",
        "protocol",
    ]) {
        ("รุ่น Minecraft หรือโปรโตคอลไม่ตรงกัน", false)
    } else if crate::pacing::refused(reason) || reason == crate::pacing::NOTICE {
        ("เซิร์ฟเวอร์จำกัดความถี่ล็อกอิน — พักก่อนลองใหม่", false)
    } else if has(&[
        "server is full",
        "server full",
        "เซิร์ฟเวอร์เต็ม",
        "multiplayer.disconnect.server_full",
    ]) {
        ("เซิร์ฟเวอร์เต็ม", true)
    } else if has(&["timed out", "timeout", "time out", "หมดเวลา"]) {
        ("การเชื่อมต่อหมดเวลา", true)
    } else if has(&[
        "connection",
        "network",
        "socket",
        "i/o error",
        "eof",
        "broken pipe",
        "unexpected eof",
        "end of file",
        "dns",
        "lookup",
        "os error",
        "สิ้นสุดการเชื่อมต่อ",
        "เชื่อมต่อเซิร์ฟเวอร์ไม่ได้",
    ]) {
        ("เครือข่ายหรือเซิร์ฟเวอร์ขาดการเชื่อมต่อ", true)
    } else if has(&["เซิร์ฟเวอร์เตะ", "kicked", "disconnect"]) {
        ("เซิร์ฟเวอร์ยุติการเชื่อมต่อ — ตรวจสอบรายละเอียดก่อนลองใหม่", false)
    } else {
        ("การเชื่อมต่อสิ้นสุด — ไม่ทราบสาเหตุแน่ชัด", false)
    };
    Diagnosis {
        label,
        detail: reason.chars().take(4096).collect(),
        retry,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_reasons_never_retry_even_when_they_mention_connection() {
        for reason in [
            "Connection closed: You are banned",
            "Incorrect password",
            "Invalid session",
            "Not whitelisted",
            "Outdated client version",
            crate::pacing::NOTICE,
            "เซิร์ฟเวอร์เตะ: unknown rule",
        ] {
            assert!(!diagnose(reason).retry, "{reason}");
        }
        assert!(diagnose("Connection reset by peer").retry);
        assert!(diagnose("Server is full").retry);
        assert!(!diagnose("something unknown").retry);
    }
    #[test]
    fn backoff_is_bounded() {
        let values: Vec<_> = (0..MAX_RETRIES).map(|n| delay(n).as_secs()).collect();
        assert_eq!(values, [5, 10, 20, 40, 80, 160]);
        assert_eq!(delay(255).as_secs(), 300);
    }
}
