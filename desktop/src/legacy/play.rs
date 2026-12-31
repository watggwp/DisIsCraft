use super::{
    world::{Hit, World},
    *,
};
use crate::{control::Action, inventory::BagSnapshot};
use ghast_client::Controls;

#[derive(Default)]
struct Motion {
    input: u8,
    sent: u8,
    remaining: u8,
    velocity: [f64; 3],
    jump_floor: Option<f64>,
}

impl Motion {
    fn start(&mut self, c: Controls) {
        self.input = [
            c.forward, c.back, c.left, c.right, c.jump, c.sneak, c.sprint,
        ]
        .into_iter()
        .enumerate()
        .fold(0, |bits, (i, value)| bits | ((value as u8) << i));
        self.remaining = 5;
    }

    fn step(&mut self, pose: &mut Pose, world: &World) -> bool {
        let [x, y, z] = pose.xyz;
        let yaw = f64::from(pose.angles[0]).to_radians();
        let axis =
            |a: u8, b: u8| f64::from((self.input & a != 0) as i8 - (self.input & b != 0) as i8);
        let (forward, left) = (axis(1, 2), axis(4, 8));
        let known = world
            .occupied([x.floor() as i32, y.floor() as i32, z.floor() as i32])
            .is_some();
        let collides = |pos: [f64; 3]| {
            [-0.299, 0.299].into_iter().any(|dx| {
                [-0.299, 0.299].into_iter().any(|dz| {
                    [0., 0.9, 1.799].into_iter().any(|dy| {
                        world
                            .occupied([
                                (pos[0] + dx).floor() as i32,
                                (pos[1] + dy).floor() as i32,
                                (pos[2] + dz).floor() as i32,
                            ])
                            .unwrap_or(known)
                    })
                })
            })
        };
        let grounded = if known {
            collides([x, y - 0.001, z])
        } else {
            self.jump_floor.is_none()
        };
        let acceleration = if grounded { 0.098 } else { 0.0196 };
        self.velocity[0] += acceleration * (left * yaw.cos() - forward * yaw.sin());
        self.velocity[2] += acceleration * (forward * yaw.cos() + left * yaw.sin());
        if grounded && self.input & 16 != 0 && self.remaining == 5 {
            self.velocity[1] = 0.42;
            self.jump_floor = Some(y);
        }
        if self.remaining > 0 {
            self.remaining -= 1;
        } else {
            self.input = 0;
        }
        for i in [1, 0, 2] {
            let mut next = pose.xyz;
            next[i] += self.velocity[i];
            if collides(next) {
                if i == 1 && self.velocity[i] < 0. {
                    pose.xyz[1] = pose.xyz[1].floor();
                }
                self.velocity[i] = 0.;
            } else if next[i].abs() < 32_000_000. {
                pose.xyz = next;
            }
        }
        let drag = if grounded { 0.546 } else { 0.91 };
        for i in [0, 2] {
            self.velocity[i] *= drag;
            if self.velocity[i].abs() < 0.003 {
                self.velocity[i] = 0.;
            }
        }
        if !known
            && self
                .jump_floor
                .is_some_and(|floor| pose.xyz[1] <= floor && self.velocity[1] <= 0.)
        {
            pose.xyz[1] = self.jump_floor.take().unwrap_or(y);
            self.velocity[1] = 0.;
        }
        let [x, y, z] = pose.xyz;
        let on_ground = if known {
            collides([x, y - 0.001, z])
        } else {
            self.jump_floor.is_none()
        };
        if on_ground {
            self.velocity[1] = 0.;
            self.jump_floor = None;
        } else {
            self.velocity[1] = ((self.velocity[1] - 0.08) * 0.98).max(-3.92);
        }
        if self.remaining == 0 {
            self.input = 0;
        }
        on_ground
    }
}

#[derive(Default)]
pub(super) struct Game {
    pub pose: Pose,
    world: World,
    motion: Motion,
    tick: u64,
    health: Option<(i32, i32)>,
    sequence: u32,
    bag: BagSnapshot,
    windows: windows::Windows,
    pub dialogs: dialogs::Dialogs,
    dirty: bool,
}

impl Game {
    pub fn respawn(&mut self) {
        self.pose.loaded = false;
        self.motion = Motion::default();
        self.world = World::default();
        self.windows.close(&mut self.bag);
        self.dirty = true;
    }
    pub fn teleport(&mut self, v: u16, b: &mut &[u8]) -> io::Result<u32> {
        self.motion = Motion::default();
        self.pose.teleport(v, b)
    }

    pub fn packet(&mut self, v: u16, name: &str, mut b: &[u8]) -> io::Result<()> {
        match name {
            "show_dialog" | "clear_dialog" => {
                let screen = &mut self.bag.screen;
                if name == "clear_dialog" {
                    screen.change(screen.window, None);
                } else if self.dialogs.show(screen, b).is_err() {
                    screen.change(screen.window, None);
                    screen.notify("อ่านกล่องโต้ตอบไม่ได้ กรุณาเปิดเมนูใหม่");
                }
                self.dirty = true;
            }
            "update_health" => {
                let hp = f32::from_be_bytes(array(&mut b)?);
                let food = take(&mut b)?;
                if !hp.is_finite() || food > i32::MAX as u32 {
                    return Err(invalid());
                }
                self.health = Some((hp.round() as i32, food as i32));
            }
            "held_item_slot" => {
                let slot = take(&mut b)?;
                if slot < 9 {
                    self.bag.selected_hotbar = slot as u8;
                    self.dirty = true;
                }
            }
            "open_window"
            | "close_window"
            | "window_items"
            | "set_slot"
            | "set_player_inventory"
            | "set_cursor_item" => {
                if self.windows.packet(&mut self.bag, v, name, b).is_err() {
                    self.bag.screen.generation = self.bag.screen.generation.wrapping_add(1);
                    self.bag
                        .screen
                        .notify("อ่านข้อมูลกระเป๋าไม่ได้ เปิดเมนูใหม่เพื่อตรวจสอบ");
                    self.bag.resyncing = true;
                    self.bag.pending = false;
                }
                self.dirty = true;
            }
            _ => self.world.packet(v, name, b)?,
        }
        Ok(())
    }

    fn sequence(&mut self, b: &mut Vec<u8>) {
        self.sequence = self.sequence.wrapping_add(1) & 0x7fff_ffff;
        var(self.sequence, b);
    }

    fn mouse(
        &mut self,
        v: u16,
        left: bool,
        menu: bool,
        automatic: bool,
        out: &mut Vec<(&'static str, Vec<u8>)>,
    ) {
        let target = if menu {
            Hit::Air
        } else {
            self.world.target(v, &self.pose)
        };
        if automatic && !matches!(target, Hit::Entity(_, true)) {
            return;
        }
        let mut body = Vec::new();
        match target {
            Hit::Entity(id, _) => {
                var(id, &mut body);
                body.push(u8::from(left));
                if !left {
                    body.push(0);
                }
                body.push(0);
                out.push(("use_entity", body));
            }
            Hit::Block([x, y, z], face, hit) => {
                let packed = ((i64::from(x) & 0x3ffffff) << 38)
                    | ((i64::from(z) & 0x3ffffff) << 12)
                    | (i64::from(y) & 0xfff);
                body.push(0);
                body.extend(packed.to_be_bytes());
                body.push(face);
                if !left {
                    for f in hit {
                        body.extend(f.to_be_bytes());
                    }
                    body.push(0);
                    if v >= 768 {
                        body.push(0);
                    }
                }
                self.sequence(&mut body);
                out.push((if left { "block_dig" } else { "block_place" }, body));
            }
            Hit::Air if !left => {
                body.push(0);
                self.sequence(&mut body);
                if v >= 767 {
                    for a in self.pose.angles {
                        body.extend(a.to_be_bytes());
                    }
                }
                out.push(("use_item", body));
            }
            Hit::Air => {}
        }
        out.push(("arm_animation", vec![0]));
    }

    fn held(&self) -> Option<&crate::inventory::SlotItem> {
        self.bag
            .slots
            .get(36 + self.bag.selected_hotbar as usize)?
            .as_ref()
    }

    pub async fn tick(
        &mut self,
        p: Protocol,
        wire: &mut Wire,
        events: &mut impl Events,
    ) -> io::Result<()> {
        self.tick += 1;
        let mut out = Vec::new();
        if self.tick.is_multiple_of(20) {
            events.schedule(self.tick);
        }
        let chat = events.outgoing();
        let ready = chat.is_none() && events.chat_ready();
        if let Some(line) = chat {
            p.chat(wire, &line).await?;
            events.dispatched();
        }
        self.dirty |= self.windows.advance(&mut self.bag);
        let mut manual = false;
        if let Some(driver) = events.driver() {
            if self.dirty {
                driver.screen = self.bag.screen.clone();
            }
            if driver.collect_inputs() {
                self.motion.input = 0;
                self.motion.remaining = 0;
            }
            let action = if self.bag.pending {
                None
            } else {
                driver.next_action(ready)
            };
            let screen = &mut driver.screen;
            manual = action.is_some();
            match action {
                Some(action @ (Action::Answer(_) | Action::ConfirmCommand(_))) => {
                    let reply = match action {
                        Action::Answer(choice) => self.dialogs.answer(screen, choice, false),
                        Action::ConfirmCommand(confirm) => {
                            screen.confirmation.take().and_then(|(choice, _)| {
                                if confirm {
                                    self.dialogs.answer(screen, choice, true)
                                } else {
                                    screen.generation = screen.generation.wrapping_add(1);
                                    screen.notify("ยกเลิกแล้ว ยังไม่ได้ส่งคำสั่ง");
                                    None
                                }
                            })
                        }
                        _ => None,
                    };
                    match reply {
                        Some(dialogs::Send::Custom(body)) => {
                            out.push(("custom_click_action", body))
                        }
                        Some(dialogs::Send::Command(line)) => {
                            p.chat(wire, &line).await?;
                            events.dispatched();
                        }
                        None => {}
                    }
                }
                Some(ref a) if screen.dialog.is_some() && !matches!(a, Action::Chat(_)) => {
                    screen.notify("กรุณาเลือกหรือปิดเมนูเซิร์ฟเวอร์ก่อน");
                }
                Some(Action::Close) => {
                    let body = self.windows.dismiss(p.0, &mut self.bag);
                    out.push(("close_window", body));
                    *screen = self.bag.screen.clone();
                    self.dirty = true;
                }
                Some(a @ (Action::Click(..) | Action::InvClick(_))) => {
                    let click = match a {
                        Action::Click(slot, right) => {
                            ghast_inventory::Click::Pickup { slot, right }
                        }
                        Action::InvClick(click) => click,
                        _ => unreachable!(),
                    };
                    if let Some(body) = self.windows.click(p.0, &mut self.bag, click) {
                        out.push(("window_click", body));
                    }
                    *screen = self.bag.screen.clone();
                    self.dirty = true;
                }
                Some(Action::Chat(line)) => {
                    p.chat(wire, &line).await?;
                    events.dispatched();
                }
                Some(Action::Move(c)) if self.pose.loaded => self.motion.start(c),
                Some(Action::Slot(slot)) if slot < 9 => {
                    out.push(("held_item_slot", i16::from(slot).to_be_bytes().to_vec()));
                    self.bag.selected_hotbar = slot;
                    self.dirty = true;
                }
                Some(action @ (Action::LeftClick | Action::Use | Action::MenuUse { .. }))
                    if self.pose.loaded =>
                {
                    if self.bag.cursor.is_some() || screen.window.is_some() || self.bag.pending {
                        screen.notify("รอซิงค์หรือปิดหน้าต่างก่อนใช้มือ");
                    } else if matches!(action,Action::MenuUse{slot,item} if self.bag.selected_hotbar!=slot || self.held().map(|s|s.id)!=Some(item))
                    {
                        screen.notify("ของในมือเปลี่ยนไปแล้ว เลือกใหม่อีกครั้ง");
                    } else {
                        self.mouse(
                            p.0,
                            matches!(action, Action::LeftClick),
                            matches!(action, Action::MenuUse { .. }),
                            false,
                            &mut out,
                        );
                        screen.notify("ส่งคำสั่งใช้มือแล้ว รอผลจากเซิร์ฟเวอร์");
                    }
                }
                Some(_) => screen.notify("รอให้บอทและกระเป๋าพร้อมก่อน"),
                None => {}
            }
        }
        if self.pose.loaded {
            let (attack, protect) = events.combat();
            if attack
                && !manual
                && self.tick.is_multiple_of(20)
                && self.bag.screen.window.is_none()
                && self.bag.screen.dialog.is_none()
                && (!protect
                    || (self.bag.slot_count > 0
                        && !self
                            .held()
                            .is_some_and(|s| s.max_damage > 0 && s.max_damage - s.damage <= 5)))
            {
                self.mouse(p.0, true, false, true, &mut out);
            }
            if p.0 >= 768 && self.motion.input != self.motion.sent {
                self.motion.sent = self.motion.input;
                out.push(("player_input", vec![self.motion.input]));
            }
            let before = self.pose.xyz;
            let grounded = self.motion.step(&mut self.pose, &self.world);
            if before != self.pose.xyz || self.tick.is_multiple_of(20) {
                out.push(("position_look", self.pose.position(grounded)));
            }
            if let Some((hp, food)) = self.health {
                let [x, y, z] = self.pose.xyz.map(|c| c.floor() as i32);
                events.readings((hp, food, x, y, z));
            }
            if p.0 >= 768 {
                out.push(("tick_end", vec![]));
            }
        }
        for (name, body) in out {
            wire.send(p.id(Phase::Play, name)?, &body).await?;
        }
        if let Some(driver) = events.driver() {
            if driver.screen != self.bag.screen {
                self.bag.screen = driver.screen.clone();
                self.dirty = true;
            }
        }
        if self.dirty {
            events.inventory(&self.bag);
            self.dirty = false;
        }
        Ok(())
    }
}
