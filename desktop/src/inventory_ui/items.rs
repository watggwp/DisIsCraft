use super::*;
pub(super) fn pretty_name(raw: &str) -> String {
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

pub(super) fn item_color(name: &str) -> Color32 {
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

pub(super) fn draw_item_badge(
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
