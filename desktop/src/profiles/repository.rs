use crate::session::Session;
use serde_json::json;

pub struct Fleet {
    pub scene: usize,
    pub weather: usize,
    pub auto: bool,
    pub sessions: Vec<Session>,
}

/// Keep the four existing storage keys readable by previous versions.
/// This storage is plaintext. Only explicit, local JSON exports may include login commands.
pub struct ProfileRepository;

impl ProfileRepository {
    pub fn save(
        sessions: &[Session],
        scene: usize,
        weather: usize,
        auto: bool,
        mut put: impl FnMut(&str, String),
    ) {
        let mut profiles = Vec::with_capacity(sessions.len());
        let mut versions = Vec::with_capacity(sessions.len());
        let mut chat = Vec::with_capacity(sessions.len());
        let mut reconnect = Vec::with_capacity(sessions.len());
        for s in sessions {
            let (a, p) = (&s.address, &s.player);
            profiles.push((a, p));
            versions.push((a, p, s.version));
            chat.push((a, p, s.keep_chat, s.chat_limit));
            reconnect.push((a, p, s.reconnect));
        }
        put(
            "fleet_settings",
            json!([scene, weather, auto, profiles]).to_string(),
        );
        put("chat_retention", json!(chat).to_string());
        put("profile_versions", json!(versions).to_string());
        put("reconnect_settings", json!(reconnect).to_string());
    }

    pub fn load(get: impl Fn(&str) -> Option<String>) -> Option<Fleet> {
        type Settings = (usize, usize, bool, Vec<(String, String)>);
        let (scene, weather, auto, profiles): Settings =
            serde_json::from_str(&get("fleet_settings")?).ok()?;
        let versions = get("profile_versions")
            .and_then(|v| serde_json::from_str::<Vec<(String, String, u16)>>(&v).ok())
            .unwrap_or_default();
        let chat = get("chat_retention")
            .and_then(|v| serde_json::from_str::<Vec<(String, String, bool, usize)>>(&v).ok())
            .unwrap_or_default();
        let reconnect = get("reconnect_settings")
            .and_then(|v| serde_json::from_str::<Vec<(String, String, bool)>>(&v).ok())
            .unwrap_or_default();
        let mut sessions = Vec::with_capacity(profiles.len());
        for (address, player) in profiles {
            let matches = |a: &String, p: &String| a == &address && p == &player;
            let version = versions
                .iter()
                .find(|(a, p, _)| matches(a, p))
                .map(|v| v.2)
                .filter(|v| disiscraft::version::valid_selection(*v))
                .unwrap_or_default();
            let retention = chat.iter().rev().find(|(a, p, _, _)| matches(a, p));
            let retry = reconnect.iter().rev().find(|(a, p, _)| matches(a, p));
            let mut s = Session::saved(address, player, version);
            if let Some(&(_, _, keep, limit)) = retention {
                s.keep_chat = keep;
                s.chat_limit = limit.clamp(1, 500);
            }
            if let Some(&(_, _, enabled)) = retry {
                s.reconnect = enabled;
            }
            sessions.push(s);
        }
        Some(Fleet {
            scene,
            weather,
            auto,
            sessions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_roundtrip_omits_login_and_keeps_server_scoped_settings() {
        let mut first = Session::saved("a:25565".into(), "tester".into(), 779);
        first.keep_chat = true;
        first.chat_limit = 19;
        first.reconnect = true;
        first.set_auto_login("test-only-marker".into());
        let mut second = Session::saved("b:25565".into(), "tester".into(), 774);
        second.reconnect = false;
        let mut raw = std::collections::HashMap::new();
        ProfileRepository::save(&[first, second], 2, 3, true, |key, v| {
            raw.insert(key.to_owned(), v);
        });
        assert_eq!(raw.len(), 4);
        assert!(raw.values().all(|v| !v.contains("test-only-marker")));
        let fleet = ProfileRepository::load(|key| raw.get(key).cloned()).unwrap();
        assert_eq!((fleet.scene, fleet.weather, fleet.auto), (2, 3, true));
        assert_eq!(fleet.sessions.len(), 2);
        let s = &fleet.sessions[0];
        assert_eq!(
            (s.version, s.reconnect, s.keep_chat, s.chat_limit),
            (779, true, true, 19)
        );
        let s = &fleet.sessions[1];
        assert_eq!((s.version, s.reconnect), (774, false));
    }

    #[test]
    fn every_supported_protocol_round_trips() {
        for id in
            std::iter::once(0).chain(disiscraft::version::SUPPORTED.iter().map(|v| v.protocol))
        {
            let mut raw = std::collections::HashMap::new();
            ProfileRepository::save(
                &[Session::saved("test:25565".into(), "tester".into(), id)],
                0,
                0,
                false,
                |key, value| {
                    raw.insert(key.to_owned(), value);
                },
            );
            let fleet = ProfileRepository::load(|k| raw.get(k).cloned()).unwrap();
            assert_eq!(fleet.sessions[0].version, id);
        }
    }

    #[test]
    fn legacy_saved_profiles_survive_missing_or_invalid_optional_settings() {
        let fleet = ProfileRepository::load(|key| match key {
            "fleet_settings" => Some(json!([0, 0, false, [["test:1", "bot"]]]).to_string()),
            "chat_retention" => Some(json!([["test:1", "bot", true, 9999]]).to_string()),
            "profile_versions" => Some(json!([["test:1", "bot", 12345]]).to_string()),
            _ => None,
        })
        .unwrap();
        assert_eq!(fleet.sessions[0].version, 0);
        assert_eq!(fleet.sessions[0].chat_limit, 500);
        assert!(ProfileRepository::load(|_| Some("invalid".to_owned())).is_none());
    }
}
