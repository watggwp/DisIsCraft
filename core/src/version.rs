pub const GAME: &str = "26.4.1";
pub const PROTOCOL: usize = 779;

/// One selectable value per wire protocol. The aliases are accepted in server
/// version refusals and share the same profile key.
pub struct JavaVersion {
    pub protocol: u16,
    pub label: &'static str,
    pub names: &'static [&'static str],
}

macro_rules! java {
    ($p:literal, $label:literal $(, $name:literal)*) => {
        JavaVersion {protocol: $p, label: $label, names: &[$($name,)*]}
    };
}

pub const SUPPORTED: &[JavaVersion] = &[
    java!(779, "26.4.1"),
    java!(778, "26.4"),
    java!(777, "26.3"),
    java!(776, "26.2"),
    java!(775, "26.1–26.1.2", "26.1", "26.1.1", "26.1.2"),
    java!(774, "1.21.11"),
    java!(773, "1.21.9–1.21.10", "1.21.9", "1.21.10"),
    java!(772, "1.21.7–1.21.8", "1.21.7", "1.21.8"),
    java!(771, "1.21.6"),
    java!(770, "1.21.5"),
    java!(769, "1.21.4"),
    java!(768, "1.21.2–1.21.3", "1.21.2", "1.21.3"),
    java!(767, "1.21–1.21.1", "1.21", "1.21.1"),
    java!(766, "1.20.5–1.20.6", "1.20.5", "1.20.6"),
    java!(765, "1.20.3–1.20.4", "1.20.3", "1.20.4"),
    java!(764, "1.20.2"),
    java!(763, "1.20–1.20.1", "1.20", "1.20.1"),
];

pub fn find(id: u16) -> Option<&'static JavaVersion> {
    SUPPORTED.iter().find(|v| v.protocol == id)
}

pub fn valid_selection(id: u16) -> bool {
    id == 0 || find(id).is_some()
}

pub fn label(id: u16) -> &'static str {
    if id == 0 {
        "Auto"
    } else {
        find(id).map_or("?", |v| v.label)
    }
}

pub fn requested_protocol(reason: &str) -> Option<u16> {
    if !(reason.to_ascii_lowercase().contains("version")
        || reason.contains("เวอร์ช")
        || reason.contains("รุ่น"))
    {
        return None;
    }
    let mut versions = reason
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|word| {
            let name = word.trim_end_matches('.');
            SUPPORTED
                .iter()
                .find(|v| name == v.label || v.names.contains(&name))
                .map(|v| v.protocol)
        });
    let first = versions.next()?;
    versions.all(|v| v == first).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_ids_and_server_version_tokens_are_unambiguous() {
        assert_eq!(label(PROTOCOL as u16), GAME);
        assert!(valid_selection(0));
        for version in SUPPORTED {
            let id = version.protocol;
            assert_eq!(label(id), version.label);
            assert_eq!(SUPPORTED.iter().filter(|v| v.protocol == id).count(), 1);
            for name in version
                .names
                .iter()
                .copied()
                .chain([version.label])
                .filter(|s| !s.contains('–'))
            {
                assert_eq!(
                    requested_protocol(&format!("Server version {name}.")),
                    Some(id)
                );
            }
        }
        assert!(!valid_selection(780));
        assert!(!valid_selection(762));
        assert_eq!(requested_protocol("version 26.1.2 or 26.3"), None);
        assert_eq!(requested_protocol("รุ่น 26.1 หรือ 26.1.1"), Some(775));
        assert_eq!(requested_protocol("version 26.1.12"), None);
    }
}
