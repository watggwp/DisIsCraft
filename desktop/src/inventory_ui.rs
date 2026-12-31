use crate::control::{Action, Input};
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, RichText, Stroke};
use ghast_inventory::{Click, WindowKind, OUTSIDE};
use std::sync::mpsc;

use crate::inventory::{BagSnapshot, SlotItem};
mod items;
use items::{draw_item_badge, item_color, pretty_name};
struct SlotContext<'a> {
    snap: &'a BagSnapshot,
    p: &'a Palette,
    slot_size: f32,
    drag_origin: &'a mut Option<(i16, bool)>,
    hovered_slot: &'a mut Option<i16>,
    queued: &'a mut Vec<Action>,
}

fn render_slot(
    ui: &mut egui::Ui,
    ctx: &mut SlotContext<'_>,
    slot_idx: usize,
    empty_hint: &str,
    active_hotbar: bool,
) {
    let size = egui::vec2(ctx.slot_size, ctx.slot_size);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    if hovered {
        *ctx.hovered_slot = Some(slot_idx as i16);
    }

    let is_drag_source = ctx
        .drag_origin
        .is_some_and(|(from, _)| from == slot_idx as i16);

    let bg = if hovered {
        theme::mix(ctx.p.input_bg, ctx.p.accent, 0.14)
    } else if active_hotbar {
        ctx.p.accent_soft
    } else {
        ctx.p.input_bg
    };
    let border = if is_drag_source {
        ctx.p.violet
    } else if active_hotbar || hovered {
        ctx.p.accent
    } else {
        ctx.p.border
    };
    let stroke_w = if active_hotbar || hovered || is_drag_source {
        1.8_f32
    } else {
        1.0_f32
    };

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 7.0, bg);
    painter.rect_stroke(
        rect,
        7.0,
        Stroke::new(stroke_w, border),
        egui::StrokeKind::Inside,
    );

    let item = ctx.snap.slots.get(slot_idx).and_then(|s| s.as_ref());
    if let Some(item) = item {
        draw_item_badge(&painter, rect, item, Color32::WHITE);
    } else if !empty_hint.is_empty() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            empty_hint,
            egui::FontId::proportional(10.5),
            ctx.p.muted,
        );
    }

    if let Some(item) = item {
        let display = if item.custom_name.is_empty() {
            pretty_name(&item.name)
        } else {
            format!("{} ({})", item.custom_name, pretty_name(&item.name))
        };
        resp.clone().on_hover_ui(|ui| {
            ui.label(
                RichText::new(display)
                    .strong()
                    .color(item_color(&item.name)),
            );
            ui.label(format!("จำนวน: {} ชิ้น", item.count));
            if item.max_damage > 0 {
                let left = (item.max_damage - item.damage).max(0);
                ui.label(format!("ความทนทาน: {left} / {}", item.max_damage));
            }
            ui.label(
                RichText::new(format!(
                    "ช่อง {} · ID #{} ({})",
                    slot_idx, item.id, item.name
                ))
                .size(11.5)
                .color(ctx.p.muted),
            );
        });
    } else {
        resp.clone().on_hover_text(format!("ช่อง {slot_idx} (ว่าง)"));
    }

    if resp.drag_started_by(egui::PointerButton::Primary) {
        *ctx.drag_origin = Some((slot_idx as i16, false));
    } else if resp.drag_started_by(egui::PointerButton::Secondary) {
        *ctx.drag_origin = Some((slot_idx as i16, true));
    }

    let shift = ui.input(|i| i.modifiers.shift);
    if resp.clicked() {
        let slot = slot_idx as i16;
        let click = if shift {
            Click::QuickMove { slot, right: false }
        } else {
            Click::Pickup { slot, right: false }
        };
        ctx.queued.push(Action::InvClick(click));
    } else if resp.secondary_clicked() {
        let slot = slot_idx as i16;
        let click = if shift {
            Click::QuickMove { slot, right: true }
        } else {
            Click::Pickup { slot, right: true }
        };
        ctx.queued.push(Action::InvClick(click));
    }
}

fn slot_grid_rows(
    ui: &mut egui::Ui,
    ctx: &mut SlotContext<'_>,
    start: usize,
    rows: usize,
    cols: usize,
    hotbar_highlight: Option<u8>,
) {
    for r in 0..rows {
        ui.horizontal(|ui| {
            for c in 0..cols {
                let idx = start + r * cols + c;
                if idx < ctx.snap.slot_count {
                    let is_active = hotbar_highlight.is_some_and(|h| usize::from(h) == c);
                    render_slot(ui, ctx, idx, "", is_active);
                }
            }
        });
    }
}

fn hand_controls(
    ui: &mut egui::Ui,
    ctx: &mut SlotContext<'_>,
    player: &str,
    feedback: &str,
    readings: Option<(i32, i32, i32, i32, i32)>,
) {
    let snap = ctx.snap;
    let p = ctx.p;
    let reason = if snap.screen.dialog.is_some() {
        Some("เลือกหรือปิดเมนูเซิร์ฟเวอร์ก่อนใช้มือ")
    } else if snap.cursor.is_some() {
        Some("วางของที่ติดเมาส์ก่อนใช้มือ")
    } else if snap.window_kind.is_some() {
        Some("ปิดหน้าต่างในเกมก่อนใช้มือ")
    } else if snap.pending || snap.resyncing {
        Some("กำลังซิงค์กระเป๋า…")
    } else if snap
        .slots
        .get(1..5)
        .is_some_and(|grid| grid.iter().any(Option::is_some))
    {
        Some("เก็บวัตถุดิบออกจากช่องคราฟต์ก่อนใช้มือ")
    } else {
        None
    };

    theme::card(p)
        .inner_margin(12)
        .fill(p.surface)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let stats = |ui: &mut egui::Ui| {
                ui.horizontal(|ui| {
                    theme::status_dot(ui, p.mint, false);
                    ui.add(egui::Label::new(RichText::new(player).strong().size(14.0)).truncate())
                        .on_hover_text(player);
                });
                if let Some((hp, food, ..)) = readings {
                    ui.label(
                        RichText::new(format!("HP {hp}   ·   อาหาร {food}"))
                            .size(12.0)
                            .color(p.muted),
                    );
                }
            };
            let mut hands = |ui: &mut egui::Ui| {
                ui.add_enabled_ui(reason.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if theme::primary_button(ui, "ใช้งาน (คลิกขวา)", p)
                            .on_hover_text("ใช้ของในมือหรือโต้ตอบกับเป้าตรงหน้า 1 ครั้ง")
                            .clicked()
                        {
                            ctx.queued.push(use_action(snap));
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("คลิกซ้าย").strong())
                                    .min_size(egui::vec2(90.0, 35.0)),
                            )
                            .on_hover_text("โจมตีหรือเริ่มขุดตรงเป้าที่บอทมองอยู่ 1 ครั้ง")
                            .clicked()
                        {
                            ctx.queued.push(Action::LeftClick);
                        }
                    });
                });
            };
            if ui.available_width() >= 610.0 {
                ui.horizontal(|ui| {
                    theme::brand_mascot(ui, 0, p, 0.0, false);
                    let width = ui.available_width() - 270.0;
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 42.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(width);
                            stats(ui);
                        },
                    );
                    hands(ui);
                });
            } else {
                stats(ui);
                hands(ui);
            }
            // Reserve one row for cursor and sync state so slots stay under the pointer.
            ui.spacing_mut().button_padding.y = 2.0;
            ui.horizontal(|ui| {
                let text = if let Some(carried) = &snap.cursor {
                    if theme::danger_button(ui, "ทิ้งของในเมาส์", p).clicked()
                    {
                        ctx.queued.push(Action::InvClick(Click::Pickup {
                            slot: OUTSIDE,
                            right: false,
                        }));
                    }
                    format!(
                        "วางของก่อนใช้มือ  ·  {} ×{}",
                        pretty_name(&carried.name),
                        carried.count
                    )
                } else if snap.window_kind.is_some() {
                    if ui
                        .add_enabled(
                            !snap.pending && !snap.resyncing,
                            egui::Button::new("ปิดหน้าต่างในเกม"),
                        )
                        .clicked()
                    {
                        ctx.queued.push(Action::Close);
                    }
                    "ปิดหน้าต่างก่อนใช้มือ".into()
                } else if let Some(reason) = reason {
                    reason.into()
                } else if feedback.is_empty() {
                    "เลือกช่องถือแล้วกดปุ่มเพื่อใช้งานตรงเป้าที่บอทมองอยู่".into()
                } else {
                    feedback.to_owned()
                };
                let color = if reason.is_some() { p.gold } else { p.muted };
                // Keep slot hit targets fixed as the cursor stack and status change.
                let details = ui.id().with("inventory-notice");
                if ui
                    .add(
                        egui::Label::new(RichText::new(&text).size(12.0).color(color))
                            .truncate()
                            .sense(egui::Sense::click()),
                    )
                    .on_hover_text(&text)
                    .clicked()
                {
                    ui.data_mut(|data| data.insert_temp(details, text));
                }
                let message = ui.data(|data| data.get_temp::<String>(details));
                if let Some(message) = message {
                    let mut open = true;
                    egui::Window::new("สถานะกระเป๋า")
                        .id(details.with("popup"))
                        .open(&mut open)
                        .default_width(245.)
                        .collapsible(false)
                        .resizable(false)
                        .show(ui.ctx(), |ui| {
                            ui.add(egui::Label::new(message).wrap());
                        });
                    if !open {
                        ui.data_mut(|data| data.remove::<String>(details));
                    }
                }
            });
        });
}

fn storage(ui: &mut egui::Ui, ctx: &mut SlotContext<'_>, start: usize) {
    let snap = ctx.snap;
    let p = ctx.p;
    let used = snap.slots.iter().skip(start).take(27).flatten().count();
    ui.label(
        RichText::new(format!("ช่องเก็บของ   {used} / 27"))
            .size(15.0)
            .strong(),
    );
    ui.add_space(3.0);
    slot_grid_rows(ui, ctx, start, 3, 9, None);

    ui.add_space(8.0);
    let hotbar = start + 27;
    let active = snap.selected_hotbar;
    let held = snap
        .slots
        .get(hotbar + usize::from(active))
        .and_then(Option::as_ref);
    let name = match held {
        None => "มือเปล่า".to_owned(),
        Some(item) if item.custom_name.is_empty() => pretty_name(&item.name),
        Some(item) => item.custom_name.clone(),
    };
    let title = format!("Hotbar   ·   ถือช่อง {}   ·   {name}", active + 1);
    ui.add(egui::Label::new(RichText::new(&title).size(13.0).strong().color(p.accent)).truncate())
        .on_hover_text(title);
    slot_grid_rows(ui, ctx, hotbar, 1, 9, Some(active));
    ui.horizontal(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(0.0, 2.0);
        for n in 0..9u8 {
            let selected = active == n;
            let btn = egui::Button::new(
                RichText::new((n + 1).to_string())
                    .size(12.0)
                    .strong()
                    .color(if selected { p.accent_ink } else { p.text }),
            )
            .fill(if selected { p.accent } else { p.surface_alt })
            .corner_radius(6);
            if ui
                .add_sized(egui::vec2(ctx.slot_size, 24.0), btn)
                .on_hover_text(format!("ถือของช่อง {}", n + 1))
                .clicked()
            {
                ctx.queued.push(Action::Slot(n));
            }
        }
    });
    ui.add_space(3.0);
    ui.label(
        RichText::new("กดเลข 1–9 ด้านบนเพื่อเลือกช่องถือ")
            .size(12.0)
            .color(p.muted),
    );
}

fn equipment(ui: &mut egui::Ui, ctx: &mut SlotContext<'_>) {
    ui.label(RichText::new("อุปกรณ์สวมใส่และมือซ้าย").size(15.0).strong());
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        for (slot, hint) in [
            (5, "หมวก"),
            (6, "เกราะ"),
            (7, "กางเกง"),
            (8, "รองเท้า"),
            (45, "มือซ้าย"),
        ] {
            if slot < ctx.snap.slot_count {
                render_slot(ui, ctx, slot, hint, false);
            }
        }
    });
    ui.add_space(9.0);
    ui.separator();
    ui.add_space(5.0);
    ui.label(RichText::new("คราฟต์  2 × 2").size(15.0).strong());
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| slot_grid_rows(ui, ctx, 1, 2, 2, None));
        ui.label(RichText::new(" → ").size(20.0).color(ctx.p.accent));
        render_slot(ui, ctx, 0, "ผลลัพธ์", false);
    });
}

fn container(ui: &mut egui::Ui, sctx: &mut SlotContext<'_>, kind: WindowKind) {
    let snap = sctx.snap;
    let n = snap.container_len;
    let title = snap
        .window_title
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("หน้าต่างในเกม");
    ui.add(egui::Label::new(RichText::new(title).size(15.0).strong()).truncate())
        .on_hover_text(title);
    ui.add_space(3.0);
    match kind {
        WindowKind::Chest { rows } => {
            let r = usize::from(rows).max(1);
            slot_grid_rows(ui, sctx, 0, r, 9, None);
        }
        WindowKind::ShulkerBox => {
            slot_grid_rows(ui, sctx, 0, 3, 9, None);
        }
        WindowKind::Generic3x3 => {
            slot_grid_rows(ui, sctx, 0, 3, 3, None);
        }
        WindowKind::Hopper => {
            slot_grid_rows(ui, sctx, 0, 1, 5, None);
        }
        WindowKind::Crafting => {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    slot_grid_rows(ui, sctx, 1, 3, 3, None);
                });
                ui.add_space(10.0);
                ui.label(RichText::new("→").size(22.0).strong().color(sctx.p.accent));
                ui.add_space(10.0);
                render_slot(ui, sctx, 0, "ผล", false);
            });
        }
        WindowKind::Furnace => {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    render_slot(ui, sctx, 0, "วัตถุดิบ", false);
                    ui.add_space(5.0);
                    render_slot(ui, sctx, 1, "เชื้อเพลิง", false);
                });
                ui.add_space(12.0);
                ui.label(RichText::new("→").size(22.0).strong().color(sctx.p.gold));
                ui.add_space(12.0);
                render_slot(ui, sctx, 2, "ผลลัพธ์", false);
            });
        }
        WindowKind::Crafter => {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    slot_grid_rows(ui, sctx, 0, 3, 3, None);
                });
                ui.add_space(10.0);
                ui.label(RichText::new("→").size(22.0).strong().color(sctx.p.accent));
                ui.add_space(10.0);
                if snap.slot_count > 45 {
                    render_slot(ui, sctx, 45, "ผล", false);
                }
            });
        }
        _ => {
            let cols = n.clamp(1, 9);
            let rows = n.div_ceil(cols);
            slot_grid_rows(ui, sctx, 0, rows, cols, None);
        }
    }
}

fn panel(
    ui: &mut egui::Ui,
    ctx: &mut SlotContext<'_>,
    cols: usize,
    limit: f32,
    contents: impl FnOnce(&mut egui::Ui, &mut SlotContext<'_>),
) {
    theme::card(ctx.p)
        .fill(ctx.p.surface)
        .inner_margin(12)
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            let gap = if width < 390.0 { 3.0 } else { 5.0 };
            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
            ui.spacing_mut().interact_size = egui::vec2(0.0, 18.0);
            ctx.slot_size = ((width + gap) / cols as f32 - gap)
                .floor()
                .clamp(20.0, limit);
            contents(ui, ctx);
        });
}

fn use_action(snap: &BagSnapshot) -> Action {
    let slot = snap.selected_hotbar;
    if let Some(item) = snap
        .slots
        .get(36 + usize::from(slot))
        .and_then(Option::as_ref)
    {
        if !item.custom_name.is_empty()
            && matches!(
                item.name.trim_start_matches("minecraft:"),
                "compass" | "recovery_compass"
            )
        {
            return Action::MenuUse {
                slot,
                item: item.id,
            };
        }
    }
    Action::Use
}

// A new server screen comes to the front once. Minimizing keeps the window and
// its slot numbering live so items can still be transferred to the player's bag.
fn server_popup(
    ui: &mut egui::Ui,
    ctx: &mut SlotContext<'_>,
    player: &str,
    feedback: &str,
) -> bool {
    use crate::server_menu::Choice;
    let snap = ctx.snap;
    let p = ctx.p;
    let dialog = snap.screen.dialog.as_deref();
    let key = ui.id().with(("server-menu", player));
    if snap.window_kind.is_none() && dialog.is_none() {
        ui.data_mut(|d| d.remove::<u64>(key));
        return false;
    }
    let generation = snap.screen.generation;
    let minimized = ui.data(|d| d.get_temp::<u64>(key)) == Some(generation);
    if minimized || (dialog.is_none() && snap.cursor.is_some()) {
        if ui
            .add_enabled(
                snap.cursor.is_none() || dialog.is_some(),
                egui::Button::new("ขยายเมนูเซิร์ฟเวอร์"),
            )
            .clicked()
        {
            ui.data_mut(|d| d.remove::<u64>(key));
        }
        return false;
    }
    let screen = ui.ctx().screen_rect();
    let w = (screen.width() - 56.0).clamp(222.0, 566.0);
    let mut minimize = false;
    let popup = egui::Modal::new(key.with(generation))
        .frame(theme::card(p).fill(p.surface).inner_margin(14))
        .show(ui.ctx(), |ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = 7.0;
            ui.horizontal(|ui| {
                theme::status_dot(ui, p.mint, false);
                ui.label(
                    RichText::new("เมนูเซิร์ฟเวอร์")
                        .strong()
                        .color(p.mint)
                        .size(16.0),
                );
            });
            ui.add(egui::Label::new(RichText::new(player).size(12.0).color(p.muted)).truncate());
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .max_height((screen.height() - 230.0).max(105.0))
                .show(ui, |ui| {
                    if let Some((_, command)) = &snap.screen.confirmation {
                        ui.label(
                            RichText::new("ตรวจสอบคำสั่งจากเซิร์ฟเวอร์")
                                .strong()
                                .color(p.gold),
                        );
                        ui.add(
                            egui::Label::new(RichText::new(format!("/{command}")).monospace())
                                .wrap(),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("ยกเลิก").clicked() {
                                ctx.queued.push(Action::ConfirmCommand(false));
                            }
                            if ui.button("ยืนยันส่งคำสั่ง").clicked()
                            {
                                ctx.queued.push(Action::ConfirmCommand(true));
                            }
                        });
                    } else if let Some(dialog) = dialog {
                        ui.label(RichText::new(&dialog.title).strong().size(17.0));
                        for text in &dialog.body {
                            ui.label(text);
                        }
                        for button in &dialog.buttons {
                            let mut r = ui.add_enabled(
                                button.enabled,
                                egui::Button::new(RichText::new(&button.label).strong())
                                    .wrap()
                                    .min_size(egui::vec2(ui.available_width(), 34.0)),
                            );
                            if let Some(tip) = &button.tooltip {
                                r = r.on_hover_text(tip);
                            }
                            if r.clicked() {
                                ctx.queued.push(Action::Answer(button.choice));
                            }
                        }
                    } else if let Some(kind) = snap.window_kind {
                        let rows = snap.container_len.div_ceil(9).max(1);
                        let limit =
                            ((screen.height() - 295.0) / rows as f32 - 5.0).clamp(28.0, 54.0);
                        panel(ui, ctx, 9, limit, |ui, ctx| container(ui, ctx, kind));
                    }
                });
            let status = if snap.pending || snap.resyncing {
                "กำลังซิงค์กับเซิร์ฟเวอร์…"
            } else if feedback.is_empty() || feedback == "ได้รับเมนูจากเซิร์ฟเวอร์แล้ว"
            {
                if dialog.is_some() {
                    "เลือกปุ่มที่ต้องการ"
                } else {
                    "คลิกไอเทมเพื่อเลือก · ย่อเมนูเพื่อจัดของ"
                }
            } else {
                feedback
            };
            ui.add(egui::Label::new(RichText::new(status).size(12.5).color(p.muted)).truncate())
                .on_hover_text(status);
            ui.horizontal_wrapped(|ui| {
                if ui.button("ย่อเมนู").clicked() {
                    minimize = true;
                }
                if snap.screen.confirmation.is_none() && dialog.is_none_or(|d| d.close) {
                    let ready = dialog.is_some() || (!snap.pending && !snap.resyncing);
                    if ui
                        .add_enabled(
                            ready,
                            egui::Button::new(RichText::new("ปิดเมนู").color(p.gold)),
                        )
                        .clicked()
                    {
                        ctx.queued.push(if dialog.is_some() {
                            Action::Answer(Choice::Close)
                        } else {
                            Action::Close
                        });
                    }
                }
            });
        });
    if minimize || popup.should_close() {
        ui.data_mut(|d| d.insert_temp(key, generation));
        *ctx.drag_origin = None;
    }
    true
}

pub struct InventoryView<'a> {
    pub player_name: &'a str,
    pub snap: &'a BagSnapshot,
    pub readings: Option<(i32, i32, i32, i32, i32)>,
}

pub fn render_minecraft_inventory(
    ui: &mut egui::Ui,
    p: &Palette,
    InventoryView {
        player_name,
        snap,
        readings,
    }: InventoryView<'_>,
    drag_origin: &mut Option<(i16, bool)>,
    input: &mpsc::SyncSender<Input>,
    feedback: &mut String,
) {
    ui.spacing_mut().interact_size.y = 24.0;
    ui.spacing_mut().item_spacing = egui::vec2(9.0, 6.0);
    ui.spacing_mut().button_padding = egui::vec2(9.0, 5.0);
    if snap.slot_count == 0 {
        ui.label(RichText::new("รอรับข้อมูลช่องกระเป๋าจากเซิร์ฟเวอร์…").color(p.muted));
        return;
    }
    let mut hovered_slot = None;
    let mut queued = Vec::new();
    let mut sctx = SlotContext {
        snap,
        p,
        slot_size: 0.0,
        drag_origin,
        hovered_slot: &mut hovered_slot,
        queued: &mut queued,
    };
    let popup = server_popup(ui, &mut sctx, player_name, feedback);
    ui.add_enabled_ui(!popup, |ui| {
        hand_controls(ui, &mut sctx, player_name, feedback, readings)
    });
    ui.add_space(3.0);

    let width = ui.available_width();
    // Size from the viewport, not the scrolled cursor position.
    let height = ui.clip_rect().height() - 185.0;
    let has_storage = snap.window_kind.is_none_or(|kind| {
        kind.has_player_inventory() && snap.slot_count >= snap.container_len + 36
    });
    let limit = ((height - 200.0) / 4.0).floor().clamp(38.0, 68.0);
    let bag = |ui: &mut egui::Ui, ctx: &mut SlotContext<'_>| {
        let start = if snap.window_kind.is_some() {
            snap.container_len
        } else {
            9
        };
        ui.add_enabled_ui(!popup && snap.screen.dialog.is_none(), |ui| {
            panel(ui, ctx, 9, limit, |ui, ctx| storage(ui, ctx, start))
        });
    };
    let other = |ui: &mut egui::Ui, ctx: &mut SlotContext<'_>| {
        if popup || snap.screen.dialog.is_some() {
            return;
        }
        if let Some(kind) = snap.window_kind {
            let rows = snap.container_len.div_ceil(9).max(1);
            let size = ((height - 122.0) / rows as f32).clamp(32.0, limit);
            panel(ui, ctx, 9, size, |ui, ctx| container(ui, ctx, kind));
        } else {
            panel(ui, ctx, 5, limit, equipment);
        }
    };
    if width >= 660.0 && has_storage {
        let gap = ui.spacing().item_spacing.x;
        let left = ((width - gap)
            * if snap.window_kind.is_some() {
                0.5
            } else {
                0.57
            })
        .floor();
        ui.horizontal_top(|ui| {
            let layout = egui::Layout::top_down(egui::Align::Min);
            ui.allocate_ui_with_layout(egui::vec2(left, 0.0), layout, |ui| bag(ui, &mut sctx));
            ui.allocate_ui_with_layout(egui::vec2(width - gap - left, 0.0), layout, |ui| {
                other(ui, &mut sctx)
            });
        });
    } else {
        if snap.window_kind.is_some() {
            other(ui, &mut sctx);
        }
        if has_storage {
            bag(ui, &mut sctx);
        }
        if snap.window_kind.is_none() {
            other(ui, &mut sctx);
        }
    }
    ui.label(RichText::new("ในช่องของ  ·  ซ้ายหยิบหรือวางทั้งกอง  ·  ขวาแบ่งครึ่งหรือวาง 1 ชิ้น  ·  Shift + คลิกเพื่อย้ายด่วน  ·  ลากเพื่อย้ายช่อง").size(12.0).color(p.muted));

    // Handle drag-and-drop release
    if let Some((from_slot, right)) = *drag_origin {
        if ui.input(|i| i.pointer.any_released()) {
            if let Some(to_slot) = hovered_slot {
                if to_slot != from_slot {
                    if snap.cursor.is_none() {
                        queued.push(Action::InvClick(Click::Pickup {
                            slot: from_slot,
                            right,
                        }));
                        queued.push(Action::InvClick(Click::Pickup {
                            slot: to_slot,
                            right,
                        }));
                    } else {
                        queued.push(Action::InvClick(Click::Pickup {
                            slot: to_slot,
                            right,
                        }));
                    }
                }
            }
            *drag_origin = None;
        }
    }

    // Floating cursor item preview following pointer
    let floating_item = snap.cursor.as_ref().or_else(|| {
        drag_origin.and_then(|(from, _)| {
            usize::try_from(from)
                .ok()
                .and_then(|idx| snap.slots.get(idx))
                .and_then(|s| s.as_ref())
        })
    });
    if let Some(item) = floating_item {
        if let Some(pos) = ui.ctx().pointer_latest_pos() {
            let preview_rect =
                egui::Rect::from_center_size(pos + egui::vec2(16.0, 16.0), egui::vec2(48.0, 48.0));
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                ui.id().with("cursor-item"),
            ));
            painter.rect_filled(
                preview_rect,
                8.0,
                Color32::from_rgba_unmultiplied(15, 19, 32, 230),
            );
            painter.rect_stroke(
                preview_rect,
                8.0,
                Stroke::new(1.5_f32, p.accent),
                egui::StrokeKind::Inside,
            );
            draw_item_badge(&painter, preview_rect, item, Color32::WHITE);
        }
    }

    if !queued.is_empty() {
        let sent = match queued.first() {
            Some(Action::Use | Action::MenuUse { .. }) => "เข้าคิวใช้งานของในมือแล้ว",
            Some(Action::Answer(_) | Action::ConfirmCommand(_)) => "กำลังเลือกเมนู…",
            Some(Action::Close) => "กำลังปิดเมนู…",
            Some(Action::LeftClick) => "เข้าคิวคลิกซ้ายแล้ว",
            Some(Action::Slot(_)) => "เข้าคิวเลือกช่องถือแล้ว",
            _ => "เข้าคิวจัดกระเป๋าแล้ว",
        };
        ui.ctx().request_repaint();
        *feedback = match input.try_send(Input::Queue(snap.screen.generation, queued)) {
            Ok(()) => sent,
            Err(mpsc::TrySendError::Full(_)) => "คิวคำสั่งเต็ม กรุณารอสักครู่",
            Err(mpsc::TrySendError::Disconnected(_)) => "บอทขาดการเชื่อมต่อ",
        }
        .into();
    }
}

#[cfg(test)]
mod tests;
