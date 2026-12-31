use super::*;
use ghast_inventory::{Inventory, Outgoing, Stack, Version};

fn player_bag() -> BagSnapshot {
    BagSnapshot {
        slot_count: 46,
        slots: vec![None; 46],
        selected_hotbar: 4,
        ..Default::default()
    }
}

fn draw_bag(
    ctx: &egui::Context,
    snap: &BagSnapshot,
    width: f32,
    events: Vec<egui::Event>,
    tx: &mpsc::SyncSender<Input>,
) -> (egui::Rect, Vec<(String, egui::Rect)>) {
    let palette = Palette::from_rgb(theme::DEFAULT_BG, theme::DEFAULT_ACCENT);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 640.0),
        )),
        events,
        ..Default::default()
    };
    let mut bounds = egui::Rect::NOTHING;
    let out = ctx.run(input, |ctx| {
        theme::apply_visuals(ctx, &palette);
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                render_minecraft_inventory(
                    ui,
                    &palette,
                    InventoryView {
                        player_name: "Craft_76a0a9d1",
                        snap,
                        readings: Some((20, 20, 0, 0, 0)),
                    },
                    &mut None,
                    tx,
                    &mut String::new(),
                );
                bounds = ui.min_rect();
            });
        });
    });
    let text = out
        .shapes
        .into_iter()
        .filter_map(|shape| match shape.shape {
            egui::Shape::Text(t) => Some((
                t.galley.text().to_owned(),
                egui::Rect::from_min_size(t.pos, t.galley.size()),
            )),
            _ => None,
        })
        .collect();
    (bounds, text)
}

#[test]
fn bag_fits_viewport_and_all_hotbar_numbers_are_visible() {
    let (tx, _) = mpsc::sync_channel(2);
    for width in [1260.0, 870.0, 555.0, 300.0] {
        let ctx = egui::Context::default();
        let mut chest = player_bag();
        chest.window_kind = Some(WindowKind::Chest { rows: 6 });
        chest.window_title = Some("Chest".into());
        chest.container_len = 54;
        chest.slot_count = 90;
        chest.slots.resize(90, None);
        for bag in [player_bag(), chest] {
            let (rect, text) = draw_bag(&ctx, &bag, width, vec![], &tx);
            assert!(rect.right() <= width, "{width}pt, {rect:?}");
            if width >= 870.0 {
                assert!(rect.bottom() <= 640.0, "{width}pt, {rect:?}");
                for n in 1..=9 {
                    assert!(text
                        .iter()
                        .any(|(s, r)| s == &n.to_string() && r.bottom() <= 640.0));
                }
            }
        }
    }
}

fn click_button(snap: &BagSnapshot, label: &str) -> Option<Vec<Action>> {
    let ctx = egui::Context::default();
    let (tx, rx) = mpsc::sync_channel(4);
    for _ in 0..3 {
        draw_bag(&ctx, snap, 1050.0, vec![], &tx);
    }
    let (_, text) = draw_bag(&ctx, snap, 1050.0, vec![], &tx);
    let pos = text
        .iter()
        .find(|(s, _)| s == label)
        .unwrap_or_else(|| panic!("Missing {label}"))
        .1
        .center();
    for pressed in [true, false] {
        let events = vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ];
        draw_bag(&ctx, snap, 1050.0, events, &tx);
    }
    match rx.try_recv().ok()? {
        Input::Queue(epoch, actions) => {
            assert_eq!(epoch, snap.screen.generation);
            Some(actions)
        }
        _ => panic!("Inventory should not cancel earlier clicks"),
    }
}

#[test]
fn picking_up_an_item_keeps_the_grid_still_and_counts_readable() {
    let (tx, _) = mpsc::sync_channel(2);
    let stack = SlotItem {
        name: "missing item".into(),
        custom_name: "iron_ingot".into(),
        count: 64,
        ..Default::default()
    };
    for width in [300.0, 1150.0] {
        let ctx = egui::Context::default();
        let mut bag = player_bag();
        bag.slots[9] = Some(stack.clone());
        let (_, before) = draw_bag(&ctx, &bag, width, vec![], &tx);
        bag.cursor = bag.slots[9].take();
        let (_, after) = draw_bag(&ctx, &bag, width, vec![], &tx);
        let top = |text: &[(String, egui::Rect)]| {
            text.iter()
                .find(|(s, _)| s.starts_with("ช่องเก็บของ"))
                .unwrap()
                .1
                .top()
        };
        assert_eq!(top(&before), top(&after));
        let title = before.iter().find(|(s, _)| s.starts_with("ir")).unwrap().1;
        let count = before
            .iter()
            .filter(|(s, _)| s == "64")
            .map(|(_, r)| r.top())
            .reduce(f32::min)
            .unwrap();
        assert!(
            title.bottom() <= count,
            "Title {title:?} overlaps count at {count}"
        );
    }
}

#[test]
fn hand_buttons_do_not_pick_up_slots_or_drop_cursor_stacks() {
    let mut bag = player_bag();
    let right = click_button(&bag, "ใช้งาน (คลิกขวา)").unwrap();
    assert!(matches!(right.as_slice(), [Action::Use]));
    let left = click_button(&bag, "คลิกซ้าย").unwrap();
    assert!(matches!(left.as_slice(), [Action::LeftClick]));
    let selection = click_button(&bag, "9").unwrap();
    assert!(matches!(selection.as_slice(), [Action::Slot(8)]));
    bag.cursor = Some(SlotItem {
        count: 5,
        ..Default::default()
    });
    assert!(click_button(&bag, "คลิกซ้าย").is_none());
    assert!(click_button(&bag, "ใช้งาน (คลิกขวา)").is_none());
}

#[test]
#[ignore = "needs a Minecraft Java installation with item textures"]
fn installed_icons_replace_labels_but_keep_counts_for_renamed_items() {
    let (tx, _) = mpsc::sync_channel(2);
    let mut bag = player_bag();
    for (slot, name) in [
        (9, "minecraft:diamond"),
        (10, "stone"),
        (11, "chest"),
        (36, "compass"),
        (45, "shield"),
    ] {
        bag.slots[slot] = Some(SlotItem {
            name: name.into(),
            custom_name: "Lobby".into(),
            count: 32,
            ..Default::default()
        });
    }
    let ctx = egui::Context::default();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let (_, text) = draw_bag(&ctx, &bag, 1050.0, vec![], &tx);
        let labels = text.iter().filter(|(s, _)| s == "Lobby").count();
        if labels == 0 {
            assert!(text.iter().filter(|(s, _)| s == "32").count() >= 5);
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{labels} unresolved icons"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn rearranged_slots_keep_their_inventory_indices() {
    let mut bag = player_bag();
    for (index, label) in [
        (0, "out"),
        (4, "wood"),
        (8, "boot"),
        (9, "ore"),
        (35, "gem"),
        (36, "bar"),
        (44, "tool"),
        (45, "hand"),
    ] {
        bag.slots[index] = Some(SlotItem {
            name: "missing item".into(),
            custom_name: label.into(),
            count: 1,
            ..Default::default()
        });
        let actions = click_button(&bag, label).unwrap();
        assert!(matches!(actions.as_slice(),
            [Action::InvClick(Click::Pickup { slot, right: false })] if *slot == index as i16
        ));
    }
    assert!(click_button(&bag, "ใช้งาน (คลิกขวา)").is_none());
}

#[test]
fn menu_compass_uses_selected_item_and_dialog_clicks_keep_their_indices() {
    use crate::server_menu::{Choice, DialogView, MenuButton};
    let mut bag = player_bag();
    bag.selected_hotbar = 8;
    bag.slots[44] = Some(SlotItem {
        name: "minecraft:compass".into(),
        custom_name: "เมนู (กดใช้)".into(),
        id: 1063,
        count: 1,
        ..Default::default()
    });
    let actions = click_button(&bag, "ใช้งาน (คลิกขวา)").unwrap();
    assert!(matches!(
        actions.as_slice(),
        [Action::MenuUse {
            slot: 8,
            item: 1063
        }]
    ));
    bag.screen.generation = 23;
    bag.screen.dialog = Some(std::sync::Arc::new(DialogView {
        title: "เลือกเซิร์ฟเวอร์".into(),
        buttons: vec![MenuButton {
            label: "เข้าเล่น".into(),
            tooltip: None,
            enabled: true,
            choice: Choice::Button(3),
        }],
        close: true,
        ..Default::default()
    }));
    assert!(matches!(
        click_button(&bag, "เข้าเล่น").unwrap().as_slice(),
        [Action::Answer(Choice::Button(3))]
    ));
    assert!(matches!(
        click_button(&bag, "ปิดเมนู").unwrap().as_slice(),
        [Action::Answer(Choice::Close)]
    ));
    assert!(click_button(&bag, "ใช้งาน (คลิกขวา)").is_none());
    bag.screen.confirmation = Some((Choice::Button(3), "server sky".into()));
    assert!(matches!(
        click_button(&bag, "ยืนยันส่งคำสั่ง").unwrap().as_slice(),
        [Action::ConfirmCommand(true)]
    ));
    assert!(matches!(
        click_button(&bag, "ยกเลิก").unwrap().as_slice(),
        [Action::ConfirmCommand(false)]
    ));
}

#[test]
fn server_menu_opens_in_front_and_clicks_its_own_slot() {
    let mut inv = Inventory::new(Version::V26_4).unwrap();
    inv.on_open_window(
        7,
        Some(WindowKind::Chest { rows: 3 }),
        "Chocolate-MC".into(),
    );
    let mut slots = vec![None; 63];
    let id = ghast_inventory::modern::item_id(inv.version(), "grass_block").unwrap();
    slots[13] = Some(Stack::new(id, 1, 0));
    inv.on_window_items_modern(7, 21, slots, None);
    inv.tick();
    let mut menu = crate::inventory::snapshot_inventory(&inv);
    menu.screen.generation = 18;
    assert_eq!(menu.screen.window, Some(7));
    assert_eq!(menu.container_len, 27);
    let slot = menu.slots[13].as_mut().unwrap();
    assert_eq!(slot.id, id);
    // Locate the clickable rectangle by its fallback label even on a machine with game assets.
    slot.name = "missing item".into();
    slot.custom_name = "Sky".into();
    let ctx = egui::Context::default();
    let (tx, _) = mpsc::sync_channel(2);
    for width in [1050., 300.] {
        for _ in 0..3 {
            draw_bag(&ctx, &menu, width, vec![], &tx);
        }
        let (_, text) = draw_bag(&ctx, &menu, width, vec![], &tx);
        for label in ["เมนูเซิร์ฟเวอร์", "Chocolate-MC", "Sky", "ปิดเมนู"]
        {
            assert!(
                text.iter().any(|(s, rect)| s == label
                    && rect.left() >= 0.
                    && rect.right() <= width
                    && rect.bottom() <= 640.),
                "{width}: {label}"
            );
        }
    }
    let actions = click_button(&menu, "Sky").unwrap();
    let [Action::InvClick(click)] = actions.as_slice() else {
        panic!("expected one menu click")
    };
    let Outgoing::ContainerClick(packet) = inv.click(*click).unwrap() else {
        panic!("expected a container click")
    };
    assert_eq!(
        (
            packet.window_id,
            packet.state_id,
            packet.slot,
            packet.button,
            packet.mode
        ),
        (7, 21, 13, 0, 0)
    );
    assert!(matches!(
        actions.as_slice(),
        [Action::InvClick(Click::Pickup {
            slot: 13,
            right: false
        })]
    ));
    assert!(matches!(
        click_button(&menu, "ปิดเมนู").unwrap().as_slice(),
        [Action::Close]
    ));
}

#[test]
fn minecraft_slot_move_updates_exact_slots_and_counts() {
    let mut inv = Inventory::new(Version::V26_4).unwrap();
    let mut items = vec![None; 46];
    items[36] = Some(Stack::new(1, 64, 0));
    inv.on_window_items(0, items);
    inv.tick();
    let _ = inv.open_inventory();
    inv.tick();

    // Right-click slot 36 picks up half (32) onto cursor, leaving 32 in slot 36.
    let Ok(Outgoing::ContainerClick(c1)) = inv.click(Click::Pickup {
        slot: 36,
        right: true,
    }) else {
        panic!("expected 26.4 container click");
    };
    assert_eq!(c1.carried.as_ref().map(Stack::count), Some(32));
    assert_eq!(inv.cursor().map(Stack::count), Some(32));
    assert_eq!(inv.slot(36).map(Stack::count), Some(32));

    for _ in 0..5 {
        inv.tick();
    }
    // Left-click empty slot 9 places all 32 items there and clears cursor.
    let res2 = inv.click(Click::Pickup {
        slot: 9,
        right: false,
    });
    let Ok(Outgoing::ContainerClick(c2)) = res2 else {
        panic!("expected 26.4 container click, got {res2:?}");
    };
    assert!(c2.carried.is_none());
    assert!(inv.cursor().is_none());
    assert_eq!(inv.slot(9).map(Stack::count), Some(32));
    assert_eq!(inv.slot(36).map(Stack::count), Some(32));
}
