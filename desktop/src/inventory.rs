use crate::server_menu::Screen;
use ghast_inventory::{Inventory, WindowKind};
use tokio::sync::watch;
#[derive(Clone, PartialEq, Eq, Default)]
pub struct SlotItem {
    pub id: i32,
    pub count: i32,
    pub name: String,
    pub model: Option<String>,
    pub custom_name: String,
    pub damage: i32,
    pub max_damage: i32,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub struct BagSnapshot {
    pub screen: crate::server_menu::Screen,
    pub slot_count: usize,
    pub container_len: usize,
    pub window_title: Option<String>,
    pub window_kind: Option<WindowKind>,
    pub slots: Vec<Option<SlotItem>>,
    pub cursor: Option<SlotItem>,
    pub selected_hotbar: u8,
    pub pending: bool,
    pub resyncing: bool,
}

fn build_slot_item(inv: &ghast_inventory::Inventory, stack: &ghast_inventory::Stack) -> SlotItem {
    let v = inv.version();
    let name = stack
        .item_name(v)
        .map(str::to_string)
        .unwrap_or_else(|| format!("item_{}", stack.id()));
    let custom_name = stack
        .custom_name(v)
        .map(|t| t.to_plain())
        .unwrap_or_default();
    let max_damage = stack.max_damage(v).unwrap_or(0);
    let damage = if max_damage > 0 {
        stack.damage_value(v)
    } else {
        0
    };
    SlotItem {
        id: stack.id(),
        count: stack.count(),
        name,
        model: ghast_inventory::ItemLook::new(stack, v)
            .model()
            .filter(|m| m.len() <= 128),
        custom_name,
        damage,
        max_damage,
    }
}

pub(crate) fn snapshot_inventory(inv: &ghast_inventory::Inventory) -> BagSnapshot {
    let slot_count = inv.slot_count();
    let slots = (0..slot_count)
        .map(|i| inv.slot(i).map(|s| build_slot_item(inv, s)))
        .collect();
    let (window_title, window_kind) = match inv.window() {
        Some(w) => (Some(w.title().to_string()), Some(w.kind())),
        None => (None, None),
    };
    BagSnapshot {
        screen: crate::server_menu::Screen {
            window: inv.window().map(|w| w.id()),
            ..Default::default()
        },
        slot_count,
        container_len: inv.container_len(),
        window_title,
        window_kind,
        slots,
        cursor: inv.cursor().map(|s| build_slot_item(inv, s)),
        selected_hotbar: inv.selected(),
        pending: inv.pending(),
        resyncing: inv.resyncing(),
    }
}

/// One producer per game connection. Slow views only retain the latest revision.
pub(crate) struct InventoryService(watch::Sender<BagSnapshot>);

impl InventoryService {
    pub fn new() -> (Self, watch::Receiver<BagSnapshot>) {
        let (tx, rx) = watch::channel(BagSnapshot::default());
        (Self(tx), rx)
    }
    pub fn start(&self, inv: &Inventory) {
        self.0.send_replace(snapshot_inventory(inv));
    }
    pub fn refresh(&self, inv: &Inventory, screen: &Screen, dirty: bool) -> bool {
        if !dirty {
            let last = self.0.borrow();
            if last.screen == *screen
                && last.selected_hotbar == inv.selected()
                && last.pending == inv.pending()
                && last.resyncing == inv.resyncing()
            {
                return false;
            }
        }
        let mut next = snapshot_inventory(inv);
        next.screen = screen.clone();
        self.publish(next)
    }
    pub(crate) fn publish(&self, next: BagSnapshot) -> bool {
        self.0.send_if_modified(|last| {
            if *last == next {
                return false;
            }
            *last = next;
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publish_only_changes_and_keep_last_menu_revision() {
        let inv = Inventory::new(ghast_inventory::Version::V26_4).unwrap();
        let (service, mut bag) = InventoryService::new();
        service.start(&inv);
        let mut screen = bag.borrow_and_update().screen.clone();
        assert!(!service.refresh(&inv, &screen, true));
        assert!(!bag.has_changed().unwrap());
        for generation in 1..=4 {
            screen.generation = generation;
            assert!(service.refresh(&inv, &screen, false));
        }
        assert_eq!(bag.borrow_and_update().screen.generation, 4);
        assert!(!bag.has_changed().unwrap());
    }
}
