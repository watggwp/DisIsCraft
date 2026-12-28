use eframe::egui;
use ghast_client::{Account, Behavior, Client, GameVersion, SessionEnd, TickContext};
use std::sync::mpsc;
use tokio::{runtime::Runtime, sync::oneshot};

struct Reporter {
    events: mpsc::Sender<String>,
    ui: egui::Context,
}

impl Reporter {
    fn report(&self, message: String) {
        let _ = self.events.send(message);
        self.ui.request_repaint();
    }
}

impl Behavior for Reporter {
    fn start(&mut self, _: &mut TickContext<'_>) {
        self.report("เข้าเกมแล้ว".into());
    }
    fn tick(&mut self, _: &mut TickContext<'_>) {}
}

pub struct Session {
    player: String,
    address: String,
    stop: Option<oneshot::Sender<()>>,
    events: mpsc::Receiver<String>,
    status: String,
    ended: bool,
}

impl Session {
    pub fn active(&self, player: &str, address: &str) -> bool {
        self.stop.is_some()
            && self.player.eq_ignore_ascii_case(player)
            && self.address.eq_ignore_ascii_case(address)
    }

    pub fn connect(
        runtime: &Runtime,
        ui: egui::Context,
        address: String,
        player: String,
    ) -> Result<Self, String> {
        if player.is_empty()
            || player.len() > 16
            || !player
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err("ชื่อผู้เล่นต้องยาว 1–16 ตัว ใช้ A–Z, a–z, 0–9 หรือ _".into());
        }
        let target = address.parse().map_err(|e| format!("ที่อยู่ไม่ถูกต้อง: {e}"))?;
        let account = Account::offline(&player).map_err(|e| e.to_string())?;
        let client = Client::new(target, GameVersion::V26_4_1, account);
        let (stop, cancel) = oneshot::channel();
        let (tx, events) = mpsc::channel();
        runtime.spawn(async move {
            let mut reporter = Reporter {
                events: tx,
                ui: ui.clone(),
            };
            let reason = match client
                .run_until(&mut reporter, async {
                    let _ = cancel.await;
                })
                .await
            {
                Ok(SessionEnd::Shutdown) => "หยุดแล้ว".into(),
                Ok(SessionEnd::Kicked { reason, .. }) => reason,
                Ok(end) => format!("จบการเชื่อมต่อ: {end:?}"),
                Err(error) => error.to_string(),
            };
            reporter.report(reason);
            drop(reporter);
            ui.request_repaint();
        });
        Ok(Self {
            player,
            address,
            stop: Some(stop),
            events,
            status: "กำลังเข้าสู่ระบบ…".into(),
            ended: false,
        })
    }

    pub fn refresh(&mut self) {
        let finished = loop {
            match self.events.try_recv() {
                Ok(message) => self.status = message,
                Err(mpsc::TryRecvError::Empty) => break false,
                Err(mpsc::TryRecvError::Disconnected) => break true,
            }
        };
        self.ended = finished;
        if finished {
            self.stop.take();
        }
    }

    pub fn metric(&self) -> usize {
        if self.ended {
            3
        } else if self.status == "เข้าเกมแล้ว" || self.stop.is_none() {
            1
        } else {
            2
        }
    }

    pub fn row(&mut self, ui: &mut egui::Ui) -> bool {
        let finished = self.ended;
        ui.horizontal_wrapped(|ui| {
            ui.strong(&self.player);
            ui.label(&self.address);
            let status_color = if finished {
                egui::Color32::from_rgb(202, 211, 223)
            } else if self.status == "เข้าเกมแล้ว" {
                egui::Color32::from_rgb(114, 221, 204)
            } else {
                egui::Color32::from_rgb(255, 209, 133)
            };
            ui.colored_label(status_color, &self.status);
            if finished {
                return ui.button("นำออก").clicked();
            }
            if ui
                .add_enabled(self.stop.is_some(), egui::Button::new("หยุด"))
                .clicked()
            {
                if let Some(stop) = self.stop.take() {
                    let _ = stop.send(());
                }
                self.status = "กำลังหยุด…".into();
            }
            false
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Duration,
    };

    #[test]
    fn offline_hello_uses_779_and_reports_server_refusal() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            // Both expected frames fit in one length byte.
            let mut frame = || {
                let mut length = [0];
                stream.read_exact(&mut length).unwrap();
                let mut data = vec![0; usize::from(length[0])];
                stream.read_exact(&mut data).unwrap();
                data
            };
            let handshake = frame();
            assert_eq!(&handshake[..3], &[0, 0x8b, 6]);
            assert_eq!(handshake.last(), Some(&2));
            let hello = frame();
            assert_eq!(&hello[..5], &[0, 3, b'B', b'o', b't']);
            assert_eq!(hello.len(), 5 + 16);
            let reason = br#"{"text":"mock refusal"}"#;
            let mut packet = vec![2 + reason.len() as u8, 0, reason.len() as u8];
            packet.extend(reason);
            stream.write_all(&packet).unwrap();
        });
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let session =
            Session::connect(&runtime, egui::Context::default(), address, "Bot".into()).unwrap();
        let result = session.events.recv_timeout(Duration::from_secs(8)).unwrap();
        assert!(result.contains("mock refusal"), "{result}");
        server.join().unwrap();
    }
}
