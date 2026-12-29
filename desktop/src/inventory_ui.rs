use crate::control::{Action, Input};
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, RichText, Stroke};
use ghast_inventory::{Click, OUTSIDE, WindowKind};
use std::sync::mpsc;

#[derive(Clone, PartialEq, Eq, Default)]
pub struct SlotItem {
    pub id: i32,
    pub count: i32,
    pub name: String,
    pub custom_name: String,
    pub damage: i32,
    pub max_damage: i32,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub struct BagSnapshot {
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

fn pretty_name(raw: &str) -> String {
    raw.strip_prefix("minecraft:")
        .unwrap_or(raw)
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn short_label(raw: &str) -> String {
    let clean = raw.strip_prefix("minecraft:").unwrap_or(raw);
    let parts: Vec<&str> = clean.split('_').filter(|s| !s.is_empty()).collect();
    let trim_word = |w: &str| -> String {
        let mut out = String::new();
        for ch in w.chars().take(6) {
            out.push(ch);
        }
        out
    };
    match parts.len() {
        0 => "?".into(),
        1 => trim_word(parts[0]),
        _ => format!("{}\n{}", trim_word(parts[0]), trim_word(parts[parts.len() - 1])),
    }
}

fn item_color(name: &str) -> Color32 {
    let n = name.strip_prefix("minecraft:").unwrap_or(name);
    if n.contains("diamond") || n.contains("prismarine") || n.contains("heart_of_the_sea") {
        Color32::from_rgb(66, 228, 236)
    } else if n.contains("emerald") || n.contains("slime") || n.contains("moss") || n.contains("bamboo") {
        Color32::from_rgb(44, 224, 158)
    } else if n.contains("gold") || n.contains("blaze") || n.contains("glowstone") || n.contains("totem") || n.contains("honey") {
        Color32::from_rgb(255, 198, 79)
    } else if n.contains("netherite") || n.contains("obsidian") || n.contains("coal") {
        Color32::from_rgb(156, 136, 196)
    } else if n.contains("redstone") || n.contains("apple") || n.contains("beef") || n.contains("pork") || n.contains("tnt") || n.contains("crimson") {
        Color32::from_rgb(255, 114, 128)
    } else if n.contains("lapis") || n.contains("ender") || n.contains("warped") || n.contains("ice") {
        Color32::from_rgb(96, 165, 250)
    } else if n.contains("potion") || n.contains("enchanted") || n.contains("amethyst") || n.contains("shulker") {
        Color32::from_rgb(179, 136, 255)
    } else if n.contains("iron") || n.contains("chainmail") || n.contains("shears") || n.contains("bucket") || n.contains("quartz") {
        Color32::from_rgb(214, 222, 235)
    } else if n.contains("wood") || n.contains("log") || n.contains("plank") || n.contains("oak") || n.contains("spruce") || n.contains("birch") || n.contains("chest") || n.contains("stick") {
        Color32::from_rgb(206, 146, 89)
    } else if n.contains("stone") || n.contains("cobble") || n.contains("deepslate") || n.contains("gravel") {
        Color32::from_rgb(152, 163, 181)
    } else {
        Color32::from_rgb(122, 208, 184)
    }
}

fn draw_item_badge(painter: &egui::Painter, rect: egui::Rect, item: &SlotItem, text_color: Color32) {
    let color = item_color(&item.name);
    let inner = rect.shrink(6.0);
    painter.rect_filled(
        inner,
        6.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36),
    );
    painter.rect_stroke(
        inner,
        6.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 145)),
        egui::StrokeKind::Inside,
    );

    let title = if item.custom_name.is_empty() {
        short_label(&item.name)
    } else {
        short_label(&item.custom_name)
    };
    painter.text(
        rect.center() - egui::vec2(0.0, 3.0),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(10.5),
        color,
    );

    if item.count != 1 {
        let count_text = item.count.to_string();
        let count_color = if item.count <= 0 {
            Color32::from_rgb(255, 107, 125)
        } else {
            text_color
        };
        let pos = rect.right_bottom() - egui::vec2(5.0, 3.0);
        painter.text(
            pos + egui::vec2(1.0, 1.0),
            egui::Align2::RIGHT_BOTTOM,
            &count_text,
            egui::FontId::proportional(12.5),
            Color32::from_rgba_unmultiplied(0, 0, 0, 210),
        );
        painter.text(
            pos,
            egui::Align2::RIGHT_BOTTOM,
            &count_text,
            egui::FontId::proportional(12.5),
            count_color,
        );
    }

    if item.max_damage > 0 && item.damage > 0 {
        let ratio = (1.0 - (item.damage as f32 / item.max_damage as f32)).clamp(0.0, 1.0);
        let bar_bg = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 6.0, rect.bottom() - 5.0),
            egui::pos2(rect.right() - 6.0, rect.bottom() - 2.5),
        );
        painter.rect_filled(bar_bg, 1.0, Color32::from_rgb(20, 22, 28));
        let fill_color = if ratio > 0.55 {
            Color32::from_rgb(34, 230, 168)
        } else if ratio > 0.25 {
            Color32::from_rgb(255, 181, 71)
        } else {
            Color32::from_rgb(255, 107, 125)
        };
        let bar_fg = egui::Rect::from_min_max(
            bar_bg.min,
            egui::pos2(bar_bg.left() + bar_bg.width() * ratio, bar_bg.bottom()),
        );
        painter.rect_filled(bar_fg, 1.0, fill_color);
    }
}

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
        Color32::from_rgb(36, 44, 68)
    } else if active_hotbar {
        Color32::from_rgb(27, 36, 54)
    } else {
        Color32::from_rgb(19, 24, 38)
    };
    let border = if is_drag_source {
        ctx.p.violet
    } else if hovered && ctx.drag_origin.is_some() {
        ctx.p.accent
    } else if active_hotbar {
        let t = ui.input(|i| i.time) as f32;
        theme::mix(ctx.p.gold, ctx.p.accent, 0.5 + 0.5 * (t * 3.0).sin())
    } else if hovered {
        ctx.p.accent
    } else {
        Color32::from_rgb(52, 63, 94)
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
        draw_item_badge(&painter, rect, item, ctx.p.text);
    } else if !empty_hint.is_empty() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            empty_hint,
            egui::FontId::proportional(10.5),
            Color32::from_rgba_unmultiplied(148, 163, 192, 120),
        );
    }

    if let Some(item) = item {
        let display = if item.custom_name.is_empty() {
            pretty_name(&item.name)
        } else {
            format!("{} ({})", item.custom_name, pretty_name(&item.name))
        };
        resp.clone().on_hover_ui(|ui| {
            ui.label(RichText::new(display).strong().color(item_color(&item.name)));
            ui.label(format!("จำนวน: {} ชิ้น", item.count));
            if item.max_damage > 0 {
                let left = (item.max_damage - item.damage).max(0);
                ui.label(format!("ความทนทาน: {left} / {}", item.max_damage));
            }
            ui.label(
                RichText::new(format!("ช่อง {} · ID #{} ({})", slot_idx, item.id, item.name))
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
    ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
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

pub fn render_minecraft_inventory(
    ui: &mut egui::Ui,
    p: &Palette,
    player_name: &str,
    snap: &BagSnapshot,
    readings: Option<(i32, i32, i32, i32, i32)>,
    drag_origin: &mut Option<(i16, bool)>,
    input: &mpsc::SyncSender<Input>,
    feedback: &mut String,
) {
    let slot_size = if ui.available_width() < 560.0 {
        44.0
    } else {
        54.0
    };
    let mut hovered_slot = None;
    let mut queued = Vec::new();

    // Top bar: Window title + Held cursor + Drop + Close
    theme::inner_card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            if let Some(title) = &snap.window_title {
                theme::pill(ui, format!("หน้าต่าง: {title}"), p.violet, p.surface, Some(p.border));
                if theme::danger_button(ui, "ปิดหน้าต่าง (Esc)", p).clicked() {
                    queued.push(Action::Close);
                }
            } else {
                theme::pill(ui, "กระเป๋าผู้เล่น (Window 0)", p.mint, p.surface, Some(p.border));
            }
            if snap.pending || snap.resyncing {
                theme::pill(ui, "กำลังซิงค์กับเซิร์ฟเวอร์...", p.gold, p.surface, Some(p.border));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(carried) = &snap.cursor {
                    if theme::danger_button(ui, "ทิ้งของในเมาส์", p).clicked() {
                        queued.push(Action::InvClick(Click::Pickup {
                            slot: OUTSIDE,
                            right: false,
                        }));
                    }
                    theme::pill(
                        ui,
                        format!("ถืออยู่: {} ×{}", pretty_name(&carried.name), carried.count),
                        p.gold,
                        p.surface,
                        Some(p.gold),
                    );
                }
            });
        });
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "คลิกซ้าย: หยิบ/วางทั้งกอง  ·  คลิกขวา: แบ่งครึ่ง/วาง 1 ชิ้น  ·  Shift+คลิก: ย้ายด่วน  ·  ลากข้ามช่อง: ย้ายอัตโนมัติ",
            )
            .size(12.0)
            .color(p.muted),
        );
    });

    ui.add_space(8.0);

    if snap.slot_count == 0 {
        theme::inner_card(p).show(ui, |ui| {
            ui.label(RichText::new("รอรับข้อมูลช่องกระเป๋าจากเซิร์ฟเวอร์...").color(p.muted));
        });
        return;
    }

    let mut sctx = SlotContext {
        snap,
        p,
        slot_size,
        drag_origin,
        hovered_slot: &mut hovered_slot,
        queued: &mut queued,
    };

    // Main Minecraft Inventory Panel
    egui::Frame::new()
        .fill(Color32::from_rgb(24, 30, 46))
        .stroke(Stroke::new(1.5_f32, p.border))
        .corner_radius(14)
        .inner_margin(14)
        .show(ui, |ui| {
            if let Some(kind) = snap.window_kind {
                // Open Container Window
                let n = snap.container_len;
                match kind {
                    WindowKind::Chest { rows } => {
                        let r = usize::from(rows).max(1);
                        slot_grid_rows(ui, &mut sctx, 0, r, 9, None);
                    }
                    WindowKind::ShulkerBox => {
                        slot_grid_rows(ui, &mut sctx, 0, 3, 9, None);
                    }
                    WindowKind::Generic3x3 => {
                        slot_grid_rows(ui, &mut sctx, 0, 3, 3, None);
                    }
                    WindowKind::Hopper => {
                        slot_grid_rows(ui, &mut sctx, 0, 1, 5, None);
                    }
                    WindowKind::Crafting => {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                slot_grid_rows(ui, &mut sctx, 1, 3, 3, None);
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("➜").size(22.0).strong().color(sctx.p.accent));
                            ui.add_space(10.0);
                            render_slot(ui, &mut sctx, 0, "ผล", false);
                        });
                    }
                    WindowKind::Furnace => {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                render_slot(ui, &mut sctx, 0, "วัตถุดิบ", false);
                                ui.add_space(5.0);
                                render_slot(ui, &mut sctx, 1, "เชื้อเพลิง", false);
                            });
                            ui.add_space(12.0);
                            ui.label(RichText::new("➜").size(22.0).strong().color(sctx.p.gold));
                            ui.add_space(12.0);
                            render_slot(ui, &mut sctx, 2, "ผลลัพธ์", false);
                        });
                    }
                    WindowKind::Crafter => {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                slot_grid_rows(ui, &mut sctx, 0, 3, 3, None);
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("➜").size(22.0).strong().color(sctx.p.accent));
                            ui.add_space(10.0);
                            if snap.slot_count > 45 {
                                render_slot(ui, &mut sctx, 45, "ผล", false);
                            }
                        });
                    }
                    _ => {
                        let cols = n.clamp(1, 9);
                        let rows = n.div_ceil(cols);
                        slot_grid_rows(ui, &mut sctx, 0, rows, cols, None);
                    }
                }

                if kind.has_player_inventory() && snap.slot_count >= n + 36 {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(RichText::new("กระเป๋าผู้เล่น").size(12.0).color(sctx.p.muted));
                    slot_grid_rows(ui, &mut sctx, n, 3, 9, None);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("แถบเครื่องมือ (Hotbar)")
                            .size(12.0)
                            .color(sctx.p.muted),
                    );
                    slot_grid_rows(
                        ui,
                        &mut sctx,
                        n + 27,
                        1,
                        9,
                        Some(snap.selected_hotbar),
                    );
                }
            } else {
                // Window 0: Player Inventory
                ui.horizontal_wrapped(|ui| {
                    // Left: Armor + Character Preview + Offhand
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                        for (slot, hint) in
                            [(5, "หมวก"), (6, "เกราะ"), (7, "กางเกง"), (8, "รองเท้า")]
                        {
                            render_slot(ui, &mut sctx, slot, hint, false);
                        }
                    });
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(15, 19, 31))
                        .stroke(Stroke::new(1.0_f32, sctx.p.border_soft))
                        .corner_radius(10)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            let h = slot_size * 4.0 + 15.0 - 20.0;
                            ui.set_min_size(egui::vec2(138.0, h.max(120.0)));
                            ui.vertical_centered(|ui| {
                                ui.add_space(6.0);
                                let now_t = ui.input(|i| i.time) as f32;
                                theme::brand_mascot(ui, 0, sctx.p, now_t, true);
                                ui.add_space(6.0);
                                ui.label(RichText::new(player_name).strong().size(14.5));
                                if let Some((hp, food, _, _, _)) = readings {
                                    ui.label(
                                        RichText::new(format!("HP {hp}  ·  อาหาร {food}"))
                                            .size(12.0)
                                            .color(sctx.p.mint),
                                    );
                                }
                                ui.label(
                                    RichText::new(format!("ถือช่อง {}", snap.selected_hotbar + 1))
                                        .size(12.0)
                                        .color(sctx.p.gold),
                                );
                            });
                        });
                    if snap.slot_count >= 46 {
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.add_space(slot_size * 3.0 + 15.0);
                            render_slot(ui, &mut sctx, 45, "มือซ้าย", false);
                        });
                    }

                    ui.add_space(20.0);

                    // Right: 2x2 Crafting + Output
                    ui.vertical(|ui| {
                        ui.label(RichText::new("คราฟต์ (Crafting)").size(12.5).color(sctx.p.muted));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                ui.horizontal(|ui| {
                                    render_slot(ui, &mut sctx, 1, "", false);
                                    render_slot(ui, &mut sctx, 2, "", false);
                                });
                                ui.horizontal(|ui| {
                                    render_slot(ui, &mut sctx, 3, "", false);
                                    render_slot(ui, &mut sctx, 4, "", false);
                                });
                            });
                            ui.add_space(8.0);
                            ui.label(RichText::new("➜").size(20.0).strong().color(sctx.p.accent));
                            ui.add_space(8.0);
                            render_slot(ui, &mut sctx, 0, "ผล", false);
                        });
                    });
                });

                ui.add_space(12.0);
                ui.label(RichText::new("ช่องเก็บของ (27 ช่อง)").size(12.0).color(sctx.p.muted));
                ui.add_space(3.0);
                slot_grid_rows(ui, &mut sctx, 9, 3, 9, None);

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("แถบเครื่องมือ (Hotbar 1–9 · กดเลขด้านล่างเพื่อเปลี่ยนช่องถือ)")
                            .size(12.0)
                            .color(sctx.p.muted),
                    );
                });
                ui.add_space(3.0);
                slot_grid_rows(
                    ui,
                    &mut sctx,
                    36,
                    1,
                    9,
                    Some(snap.selected_hotbar),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                    for n in 0..9u8 {
                        let selected = snap.selected_hotbar == n;
                        let btn = egui::Button::new(
                            RichText::new(format!("{}", n + 1))
                                .size(11.5)
                                .color(if selected { sctx.p.accent_ink } else { sctx.p.muted })
                                .strong(),
                        )
                        .fill(if selected {
                            sctx.p.gold
                        } else {
                            sctx.p.surface_alt
                        })
                        .min_size(egui::vec2(slot_size, 22.0));
                        if ui.add(btn).clicked() {
                            sctx.queued.push(Action::Slot(n));
                        }
                    }
                });
            }
        });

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
            let preview_rect = egui::Rect::from_center_size(
                pos + egui::vec2(16.0, 16.0),
                egui::vec2(48.0, 48.0),
            );
            let painter = ui
                .ctx()
                .layer_painter(egui::LayerId::new(egui::Order::Foreground, ui.id().with("cursor-item")));
            painter.rect_filled(preview_rect, 8.0, Color32::from_rgba_unmultiplied(15, 19, 32, 230));
            painter.rect_stroke(
                preview_rect,
                8.0,
                Stroke::new(1.5_f32, p.accent),
                egui::StrokeKind::Inside,
            );
            draw_item_badge(&painter, preview_rect, item, p.text);
        }
    }

    if !queued.is_empty() {
        *feedback = if input.try_send(Input::Queue(queued)).is_ok() {
            "ส่งคำสั่งกระเป๋าแล้ว".into()
        } else {
            "คิวคำสั่งเต็ม กรุณารอสักครู่".into()
        };
    }
    if !feedback.is_empty() {
        ui.add_space(4.0);
        ui.label(RichText::new(feedback.as_str()).size(12.5).color(p.muted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghast_inventory::{Inventory, Outgoing, Stack, Version};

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
}
