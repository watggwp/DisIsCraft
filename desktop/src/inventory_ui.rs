use crate::control::{Action, Input};
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, RichText, Stroke};
use ghast_inventory::{Click, WindowKind, OUTSIDE};
use std::sync::mpsc;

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
        _ => format!(
            "{}\n{}",
            trim_word(parts[0]),
            trim_word(parts[parts.len() - 1])
        ),
    }
}

fn item_color(name: &str) -> Color32 {
    let n = name.strip_prefix("minecraft:").unwrap_or(name);
    if n.contains("diamond") || n.contains("prismarine") || n.contains("heart_of_the_sea") {
        Color32::from_rgb(66, 228, 236)
    } else if n.contains("emerald")
        || n.contains("slime")
        || n.contains("moss")
        || n.contains("bamboo")
    {
        Color32::from_rgb(44, 224, 158)
    } else if n.contains("gold")
        || n.contains("blaze")
        || n.contains("glowstone")
        || n.contains("totem")
        || n.contains("honey")
    {
        Color32::from_rgb(255, 198, 79)
    } else if n.contains("netherite") || n.contains("obsidian") || n.contains("coal") {
        Color32::from_rgb(156, 136, 196)
    } else if n.contains("redstone")
        || n.contains("apple")
        || n.contains("beef")
        || n.contains("pork")
        || n.contains("tnt")
        || n.contains("crimson")
    {
        Color32::from_rgb(255, 114, 128)
    } else if n.contains("lapis")
        || n.contains("ender")
        || n.contains("warped")
        || n.contains("ice")
    {
        Color32::from_rgb(96, 165, 250)
    } else if n.contains("potion")
        || n.contains("enchanted")
        || n.contains("amethyst")
        || n.contains("shulker")
    {
        Color32::from_rgb(179, 136, 255)
    } else if n.contains("iron")
        || n.contains("chainmail")
        || n.contains("shears")
        || n.contains("bucket")
        || n.contains("quartz")
    {
        Color32::from_rgb(214, 222, 235)
    } else if n.contains("wood")
        || n.contains("log")
        || n.contains("plank")
        || n.contains("oak")
        || n.contains("spruce")
        || n.contains("birch")
        || n.contains("chest")
        || n.contains("stick")
    {
        Color32::from_rgb(206, 146, 89)
    } else if n.contains("stone")
        || n.contains("cobble")
        || n.contains("deepslate")
        || n.contains("gravel")
    {
        Color32::from_rgb(152, 163, 181)
    } else {
        Color32::from_rgb(122, 208, 184)
    }
}

fn draw_fallback(painter: &egui::Painter, rect: egui::Rect, item: &SlotItem) {
    let color = item_color(&item.name);
    let compact = rect.width() < 44.0;
    let inner = rect.shrink(if compact { 2.0 } else { 5.0 });
    painter.rect_filled(
        inner,
        6.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36),
    );
    painter.rect_stroke(
        inner,
        6.0,
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 145),
        ),
        egui::StrokeKind::Inside,
    );

    let name = if item.custom_name.is_empty() {
        &item.name
    } else {
        &item.custom_name
    };
    let label = short_label(name);
    let title = if compact {
        label
            .lines()
            .next()
            .unwrap_or("?")
            .chars()
            .take(if rect.width() < 32.0 { 3 } else { 4 })
            .collect()
    } else {
        label
    };
    let font = if compact {
        8.5
    } else if rect.width() < 54.0 {
        9.0
    } else {
        10.5
    };
    let mut title_area = rect.shrink(1.0);
    if item.count != 1 {
        title_area.max.y -= if compact { 12.0 } else { 16.0 };
    }
    painter
        .with_clip_rect(title_area.intersect(painter.clip_rect()))
        .text(
            title_area.center(),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(font),
            color,
        );
}

fn draw_item_badge(
    painter: &egui::Painter,
    rect: egui::Rect,
    item: &SlotItem,
    text_color: Color32,
) {
    if !painter.clip_rect().intersects(rect) {
        return;
    }
    let compact = rect.width() < 44.0;
    if let Some(icon) = crate::item_icons::texture(painter.ctx(), &item.name, item.model.as_deref())
    {
        let image_rect = rect.shrink((rect.width() * 0.10).max(2.0));
        painter.image(
            icon.id(),
            image_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        draw_fallback(painter, rect, item);
    }
    if item.count != 1 {
        let count_text = item.count.to_string();
        let count_color = if item.count <= 0 {
            Color32::from_rgb(255, 107, 125)
        } else {
            text_color
        };
        let pos = rect.right_bottom() - egui::vec2(3.0, 1.0);
        let count_font = egui::FontId::proportional(if compact { 9.0 } else { 11.5 });
        painter.text(
            pos + egui::vec2(1.0, 1.0),
            egui::Align2::RIGHT_BOTTOM,
            &count_text,
            count_font.clone(),
            Color32::from_black_alpha(210),
        );
        painter.text(
            pos,
            egui::Align2::RIGHT_BOTTOM,
            count_text,
            count_font,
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
        theme::mix(ctx.p.input_bg, ctx.p.accent, 0.14)
    } else if active_hotbar {
        ctx.p.accent_soft
    } else {
        ctx.p.input_bg
    };
    let border = if is_drag_source {
        ctx.p.violet
    } else if hovered && ctx.drag_origin.is_some() {
        ctx.p.accent
    } else if active_hotbar {
        ctx.p.accent
    } else if hovered {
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
                ui.add(egui::Label::new(RichText::new(&text).size(12.0).color(color)).truncate())
                    .on_hover_text(text);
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
mod tests {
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
                        "Craft_76a0a9d1",
                        snap,
                        Some((20, 20, 0, 0, 0)),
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
        let mut menu = crate::session::snapshot_inventory(&inv);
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
}
