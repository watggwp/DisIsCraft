use eframe::egui::{self, Color32 as C, RichText, Ui};

pub const CANVAS: C = C::from_rgb(15, 22, 32);
pub const PANEL: C = C::from_rgb(28, 39, 53);
pub const MINT: C = C::from_rgb(135, 234, 186);
pub const GOLD: C = C::from_rgb(252, 201, 118);
pub const LILAC: C = C::from_rgb(191, 177, 245);

pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12)
        .inner_margin(16)
}

pub fn metrics(ui: &mut Ui, counts: [usize; 4]) {
    let names = ["บอททั้งหมด", "ออนไลน์", "กำลังเชื่อมต่อ", "สิ้นสุดแล้ว"];
    let colors = [LILAC, MINT, GOLD, C::LIGHT_GRAY];
    let columns = if ui.available_width() < 585.0 { 2 } else { 4 };
    for start in (0..4).step_by(columns) {
        ui.columns(columns, |cols| {
            for (offset, col) in cols.iter_mut().enumerate() {
                let i = start + offset;
                card().show(col, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new(names[i]).color(colors[i]));
                    ui.label(RichText::new(counts[i].to_string()).strong().size(29.0));
                });
            }
        });
    }
}

// A static pixel-art skyline, scaled and clipped to its own banner.
pub fn skyline(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 112.0),
        egui::Sense::hover(),
    );
    let p = ui.painter_at(r);
    p.rect_filled(r, 12, C::from_rgb(43, 45, 79));
    let point = |x: f32, y: f32| egui::pos2(r.left() + x * r.width(), r.top() + y);
    p.circle_filled(point(0.83, 34.0), 16.0, GOLD);
    for (x, y) in [
        (0.08, 22.),
        (0.23, 41.),
        (0.43, 16.),
        (0.55, 35.),
        (0.68, 12.),
        (0.94, 24.),
    ] {
        p.rect_filled(
            egui::Rect::from_min_size(point(x, y), egui::vec2(3., 3.)),
            0,
            C::from_rgb(220, 210, 211),
        );
    }
    for (step, base, shade) in [
        (24, 73.0, C::from_rgb(72, 75, 110)),
        (38, 86.0, C::from_rgb(44, 76, 83)),
        (60, 100.0, C::from_rgb(28, 55, 61)),
    ] {
        for i in 0..step {
            let t = i as f32 / step as f32;
            let y = base - (t * 14.0 + step as f32).sin() * 8.0 - (t * 23.0).cos() * 5.0;
            p.rect_filled(
                egui::Rect::from_min_max(point(t, y), point((i + 1) as f32 / step as f32, 112.)),
                0,
                shade,
            );
        }
    }
    // Pine silhouettes and a lantern tower above the ridge.
    let block = |x: f32, y: f32, w: f32, h: f32, c: C| {
        p.rect_filled(
            egui::Rect::from_min_size(egui::pos2(r.left() + x, y + r.top()), egui::vec2(w, h)),
            0,
            c,
        );
    };
    for (fraction, y, scale) in [
        (0.06, 72., 1.1),
        (0.11, 82., 0.8),
        (0.18, 67., 1.25),
        (0.69, 77., 1.0),
        (0.94, 65., 1.35),
        (0.98, 80., 0.9),
    ] {
        let x = r.width() * fraction;
        for (offset, width) in [(0., 4.), (5., 10.), (10., 16.), (15., 22.)] {
            block(
                x - width * scale / 2.,
                y + offset * scale,
                width * scale,
                6. * scale,
                C::from_rgb(35, 62, 68),
            );
        }
        block(x - 2., y + 21. * scale, 4., 8., C::from_rgb(35, 62, 68));
    }
    let x = r.width() * 0.48;
    block(x, 55., 14., 35., C::from_rgb(35, 47, 62));
    block(x - 3., 52., 20., 4., LILAC);
    block(x + 1., 43., 12., 9., GOLD);
    block(x + 6., 43., 2., 9., C::from_rgb(72, 65, 76));
    block(x - 3., 40., 20., 3., LILAC);
    block(x + 1., 37., 12., 3., LILAC);
}
