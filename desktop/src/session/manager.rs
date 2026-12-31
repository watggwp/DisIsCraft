use super::*;
use std::{
    collections::VecDeque,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{Mutex, Notify};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default)]
pub struct AutomationScheduler {
    pub jobs: Vec<(u64, bool)>,
    // Retained for compatibility with previous profile files.
    pub entries: Vec<(String, i64)>,
}

impl AutomationScheduler {
    fn run_due(
        &mut self,
        sessions: &mut [Session],
        runtime: &Handle,
        wake: &Wake,
    ) -> Option<Instant> {
        let clock = now();
        self.jobs.sort_by_key(|job| job.0);
        let due = self.jobs.partition_point(|(time, _)| *time <= clock);
        for (_, start) in self.jobs.drain(..due) {
            for bot in sessions.iter_mut() {
                if start {
                    bot.start(runtime, wake);
                } else {
                    bot.stop();
                }
            }
        }
        // Recheck wall clock on resume and after system clock changes.
        self.jobs
            .first()
            .map(|(time, _)| Instant::now() + Duration::from_secs((time - clock).min(30)))
    }
}

#[derive(Default)]
pub struct SessionManager {
    pub sessions: Vec<Session>,
    pub history: VecDeque<String>,
    pub scheduler: AutomationScheduler,
}

impl SessionManager {
    fn refresh(&mut self, runtime: &Handle, wake: &Wake) -> Option<Instant> {
        let mut deadline = self.scheduler.run_due(&mut self.sessions, runtime, wake);
        for session in &mut self.sessions {
            let before = session.state;
            let version = *session.selected.borrow();
            session.refresh(runtime, wake);
            if before != session.state || version != *session.selected.borrow() {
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
            if let Some(at) = session.next_deadline() {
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

    async fn shutdown(&mut self) {
        for bot in &mut self.sessions {
            bot.stop();
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        for bot in &mut self.sessions {
            if let Some(mut task) = bot.worker.take() {
                if tokio::time::timeout_at(deadline, &mut task).await.is_err() {
                    task.abort();
                    let _ = task.await;
                }
            }
        }
    }
}

/// One event-driven task on the window's runtime. It never owns a UI context.
/// Notifications coalesce, and each pass drains all outstanding session events.
pub struct Engine {
    pub state: Arc<Mutex<SessionManager>>,
    shutdown: oneshot::Sender<()>,
    task: tokio::task::JoinHandle<()>,
}
impl Engine {
    pub fn spawn(
        runtime: &Handle,
        sessions: SessionManager,
        changes: Arc<Notify>,
        repaint: Wake,
    ) -> Self {
        let state = Arc::new(Mutex::new(sessions));
        let shared = state.clone();
        let (shutdown, mut stop) = oneshot::channel();
        let task = runtime.spawn(async move {
            let changed = changes.clone();
            let wake: Wake = Arc::new(move || changed.notify_one());
            let handle = Handle::current();
            loop {
                let deadline = shared.lock().await.refresh(&handle, &wake);
                repaint();
                tokio::select! {
                    biased;
                    _=&mut stop=>break,
                    _=changes.notified()=>{},
                    _=async {
                        if let Some(at)=deadline { tokio::time::sleep_until(at.into()).await; }
                        else { std::future::pending::<()>().await; }
                    }=>{},
                }
            }
            shared.lock().await.shutdown().await;
        });
        Self {
            state,
            shutdown,
            task,
        }
    }

    pub async fn shutdown(self) {
        let _ = self.shutdown.send(());
        let _ = self.task.await;
    }
}
