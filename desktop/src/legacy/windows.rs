//! Server-owned inventory. Keep the player inventory while a separate menu is visible.
use super::*;
use crate::inventory::{BagSnapshot, SlotItem};
use ghast_inventory::{Click, WindowKind};

#[derive(Default)]
pub(super) struct Windows {
    player: Vec<Option<SlotItem>>,
    player_state: u32,
    state: u32,
    waiting: u8,
}

fn window(v: u16, b: &mut &[u8]) -> io::Result<i32> {
    Ok(if v >= 768 {
        take(b)? as i32
    } else {
        i32::from(bytes(b, 1)?[0] as i8)
    })
}
fn window_bytes(v: u16, w: i32) -> Vec<u8> {
    if v < 768 {
        return vec![w as u8];
    }
    let mut body = Vec::new();
    var(w as u32, &mut body);
    body
}
fn player_slot(raw: i32) -> Option<usize> {
    match raw {
        0..=8 => Some(raw as usize + 36),
        9..=35 => Some(raw as usize),
        36..=39 => Some(44 - raw as usize),
        40 => Some(45),
        _ => None,
    }
}
impl Windows {
    fn ready(&mut self, bag: &mut BagSnapshot) {
        if bag.pending {
            bag.screen.notify("ได้รับข้อมูลกระเป๋าจากเซิร์ฟเวอร์แล้ว");
        }
        bag.resyncing = false;
        bag.pending = false;
        self.waiting = 0;
    }

    pub fn close(&mut self, bag: &mut BagSnapshot) {
        self.ready(bag);
        bag.screen.change(None, None);
        bag.window_kind = None;
        bag.window_title = None;
        bag.container_len = 0;
        bag.slots = self.player.clone();
        bag.slot_count = bag.slots.len();
        bag.cursor = None;
        self.state = self.player_state;
    }

    fn update_player(&mut self, bag: &mut BagSnapshot, slot: usize, item: Option<SlotItem>) {
        if slot >= 46 {
            return;
        }
        self.player.resize(46, None);
        self.player[slot] = item.clone();
        if bag.screen.window.is_none() {
            bag.slots.resize(46, None);
            bag.slot_count = 46;
            bag.slots[slot] = item;
        } else if (9..45).contains(&slot) {
            if let Some(dest) = bag.slots.get_mut(bag.container_len + slot - 9) {
                *dest = item;
            }
        }
    }

    pub fn packet(
        &mut self,
        bag: &mut BagSnapshot,
        v: u16,
        name: &str,
        mut b: &[u8],
    ) -> io::Result<()> {
        let mut reader = items::Reader::new(v);
        let current = bag.screen.window.unwrap_or(0);
        match name {
            "open_window" => {
                let w = take(&mut b)?;
                if !(1..=i32::MAX as u32).contains(&w) || (v < 768 && w > 127) {
                    return Err(invalid());
                }
                let kind = take(&mut b)?;
                let title = component(&mut b, v < 765)?;
                bag.window_title = Some(title.chars().take(256).collect());
                bag.window_kind = Some(match kind {
                    0..=5 => WindowKind::Chest {
                        rows: kind as u8 + 1,
                    },
                    6 => WindowKind::Generic3x3,
                    _ => WindowKind::Chest { rows: 1 },
                });
                bag.screen.change(Some(w as i32), None);
                bag.slots.clear();
                bag.container_len = 0;
                bag.slot_count = 0;
                bag.pending = false;
                bag.resyncing = true;
                self.state = 0;
                self.waiting = 40;
            }
            "close_window" => {
                if window(v, &mut b)? == current {
                    self.close(bag);
                }
            }
            "window_items" => {
                let w = window(v, &mut b)?;
                let state = take(&mut b)?;
                let count = take(&mut b)? as usize;
                if count > 256 || (w == 0 && count != 46) {
                    return Err(invalid());
                }
                let mut slots = Vec::with_capacity(count);
                for _ in 0..count {
                    slots.push(reader.slot(&mut b, 0)?);
                }
                let cursor = reader.slot(&mut b, 0)?;
                if !b.is_empty() {
                    return Err(invalid());
                }
                if w == 0 {
                    self.player_state = state;
                    self.player = slots.clone();
                    if current != 0 {
                        if bag.slots.len() == bag.container_len + 36 {
                            bag.slots[bag.container_len..].clone_from_slice(&slots[9..45]);
                        }
                        return Ok(());
                    }
                }
                if w != current {
                    return Ok(());
                }
                if w != 0 {
                    let n = count.checked_sub(36).unwrap_or(count);
                    bag.container_len = n;
                    if count >= 36 {
                        self.player.resize(46, None);
                        self.player[9..45].clone_from_slice(&slots[n..]);
                    }
                    bag.window_kind = Some(match (bag.window_kind, n) {
                        (Some(WindowKind::Generic3x3), 9) => WindowKind::Generic3x3,
                        (_, 5) => WindowKind::Hopper,
                        _ => WindowKind::Chest {
                            rows: n.div_ceil(9).max(1) as u8,
                        },
                    });
                }
                bag.slots = slots;
                bag.slot_count = count;
                bag.cursor = cursor;
                self.state = state;
                self.ready(bag);
            }
            "set_cursor_item" => {
                bag.cursor = reader.slot(&mut b, 0)?;
                self.ready(bag);
            }
            "set_player_inventory" => {
                let slot = player_slot(take(&mut b)? as i32).ok_or_else(invalid)?;
                self.update_player(bag, slot, reader.slot(&mut b, 0)?);
            }
            "set_slot" => {
                let w = window(v, &mut b)?;
                let state = take(&mut b)?;
                let slot = i16::from_be_bytes(array(&mut b)?);
                let item = reader.slot(&mut b, 0)?;
                if w == -1 {
                    bag.cursor = item;
                    self.ready(bag);
                } else if w == -2 {
                    let i = player_slot(i32::from(slot)).ok_or_else(invalid)?;
                    self.update_player(bag, i, item);
                } else if slot >= 0 && (w == 0 || current == w) {
                    let i = slot as usize;
                    if w == 0 {
                        self.player_state = state;
                        self.update_player(bag, i, item);
                        if current != 0 {
                            return Ok(());
                        }
                    } else if i < bag.slot_count {
                        bag.slots[i] = item.clone();
                        if i >= bag.container_len && i - bag.container_len < 36 {
                            self.update_player(bag, i - bag.container_len + 9, item);
                        }
                    } else {
                        return Ok(());
                    }
                    self.state = state;
                    // The empty cursor in our click is corrected by a separate
                    // cursor packet if the server still has an item on it.
                    if bag.pending {
                        bag.cursor = None;
                    }
                    self.ready(bag);
                }
            }
            _ => return Err(invalid()),
        }
        Ok(())
    }

    pub fn advance(&mut self, bag: &mut BagSnapshot) -> bool {
        if self.waiting == 0 {
            return false;
        }
        self.waiting -= 1;
        if self.waiting > 0 {
            return false;
        }
        bag.pending = false;
        bag.resyncing = false;
        bag.screen.generation = bag.screen.generation.wrapping_add(1);
        bag.screen.notify("หมดเวลารอข้อมูล เปิดเมนูใหม่ก่อนทำต่อ");
        true
    }

    pub fn click(&mut self, v: u16, bag: &mut BagSnapshot, click: Click) -> Option<Vec<u8>> {
        let (slot, button, mode) = click.wire();
        if bag.pending
            || bag.resyncing
            || bag.slot_count == 0
            || (slot != -999 && !(0..bag.slot_count as i16).contains(&slot))
        {
            bag.screen.notify("ช่องนี้ยังไม่พร้อม ตรวจเมนูแล้วเลือกใหม่");
            return None;
        }
        let mut body = window_bytes(v, bag.screen.window.unwrap_or(0));
        var(self.state, &mut body);
        body.extend(slot.to_be_bytes());
        body.extend([button, mode, 0, 0]); // no predicted changed slots, empty cursor (including hashed slots)
        if mode != 5 || button & 3 == 2 {
            bag.pending = true;
            self.waiting = 40;
            bag.screen.notify("ส่งคลิกแล้ว รอข้อมูลกระเป๋าจากเซิร์ฟเวอร์");
        }
        Some(body)
    }

    pub fn dismiss(&mut self, v: u16, bag: &mut BagSnapshot) -> Vec<u8> {
        let body = window_bytes(v, bag.screen.window.unwrap_or(0));
        self.close(bag);
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_player_and_chest_ignore_stale_updates_and_bound_clicks() {
        for v in 763..=774 {
            let mut windows = Windows::default();
            let mut bag = BagSnapshot::default();
            let mut data = vec![0, 5, 46];
            data.extend([0; 47]);
            windows.packet(&mut bag, v, "window_items", &data).unwrap();
            let mut open = vec![4, 2];
            if v < 765 {
                string(r#"{"text":"Hi"}"#, &mut open);
            } else {
                open.extend([8, 0, 2, 72, 105]);
            }
            windows.packet(&mut bag, v, "open_window", &open).unwrap();
            assert!(bag.resyncing);
            let mut items = vec![4, 11, 63, 1, 1];
            if v < 766 {
                items.extend([1, 0]);
            } else {
                items.extend([0, 0]);
            }
            items.extend([0; 63]);
            windows.packet(&mut bag, v, "window_items", &items).unwrap();
            assert_eq!(bag.window_title.as_deref(), Some("Hi"));
            assert_eq!(bag.container_len, 27);
            assert_eq!(bag.slots[0].as_ref().unwrap().name, "minecraft:stone");
            let click = Click::QuickMove {
                slot: 0,
                right: false,
            };
            assert_eq!(
                windows.click(v, &mut bag, click).unwrap(),
                [4, 11, 0, 0, 0, 1, 0, 0]
            );
            assert!(windows.click(v, &mut bag, click).is_none());
            windows
                .packet(&mut bag, v, "set_slot", &[6, 12, 0, 0, 0])
                .unwrap();
            assert!(bag.pending);
            windows
                .packet(&mut bag, v, "set_slot", &[4, 12, 0, 0, 0])
                .unwrap();
            assert!(!bag.pending && bag.slots[0].is_none());
            assert_eq!(windows.click(v, &mut bag, click).unwrap()[1], 12);
            let generation = bag.screen.generation;
            for _ in 0..40 {
                windows.advance(&mut bag);
            }
            assert!(!bag.pending && generation != bag.screen.generation);
            assert_eq!(windows.dismiss(v, &mut bag), [4]);
            assert_eq!(bag.slot_count, 46);
            assert!(bag.window_kind.is_none());
            assert!(windows
                .packet(&mut bag, v, "window_items", &[0, 0, 255, 2])
                .is_err());
        }
    }
}
