use super::*;
use std::collections::VecDeque;

#[derive(Default)]
pub struct SessionManager {
    pub sessions: Vec<Session>,
    pub history: VecDeque<String>,
}
impl SessionManager {
    pub fn refresh(&mut self, runtime: &Runtime, wake: &Wake) -> Option<Instant> {
        let mut deadline = None;
        for session in &mut self.sessions {
            let before = session.state;
            let status = session.status.clone();
            session.refresh(runtime, wake);
            if before != session.state || status != session.status {
                self.history.push_back(format!(
                    "{}  ·  {}  ·  {}",
                    session.address,
                    session.player,
                    session.status()
                ));
                if self.history.len() > 300 {
                    self.history.pop_front();
                }
            }
            if let Some(at) = session.retry_at {
                deadline = Some(deadline.map_or(at, |old: Instant| old.min(at)));
            }
        }
        deadline
    }
    pub fn counts(&self) -> [usize; 4] {
        let mut counts = [self.sessions.len(), 0, 0, 0];
        for session in &self.sessions {
            counts[session.metric()] += 1;
        }
        counts
    }
}
