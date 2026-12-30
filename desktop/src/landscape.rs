//! Pixel scenery confined to the header and the scene picker.
use crate::theme::{alpha, mix, Palette};
use eframe::egui::{pos2, Color32 as C, Mesh, Rect, Ui};

pub fn draw(ui: &Ui, area: Rect, scene: usize, weather: usize, time: f32, p: &Palette, fade: bool) {
    let pt = ui.painter_at(area);
    if scene == 0 && weather == 0 {
        return;
    }
    let (sky, horizon, lit) = match scene {
        1 => (0x284460, 0x6cb0b7, 0xffca7e),
        2 => (0x272453, 0xa36992, 0xffd481),
        3 => (0x794072, 0xff9566, 0xffefb2),
        4 => (0x202054, 0x8058b2, 0x95dfef),
        _ => (0x133049, 0x478e95, 0xffdd93),
    };
    let rgb = |n: u32| C::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
    let (sky, horizon, lit) = (rgb(sky), rgb(horizon), rgb(lit));
    let unit = area.height() / 40.0;
    let span = (area.width() / unit).ceil() as i32;
    // x measures distance from the right. Keep the cabin and moon visible at narrow widths.
    let tile = |x: i32, y: i32, w: i32, h: i32, color: C| {
        let a = pos2(
            area.right() - (x + w) as f32 * unit,
            area.top() + y as f32 * unit,
        );
        let b = pos2(
            area.right() - x as f32 * unit,
            area.top() + (y + h) as f32 * unit,
        );
        pt.rect_filled(Rect::from_min_max(a, b), 0., color);
    };
    if scene != 0 {
        for y in 0..20 {
            tile(0, y * 2, span, 2, mix(sky, horizon, y as f32 / 17.0));
        }
        for i in 1..(span / 4) {
            let (x, y) = ((i * 47 + 11) % span, (i * i * 7 + i * 3) % 19);
            tile(
                x,
                y,
                1,
                1,
                alpha(C::WHITE, if i % 3 == 0 { 180 } else { 85 }),
            );
        }
        let moon = (span * 2 / 5).clamp(22, 75);
        if scene != 2 {
            let glow = pos2(area.right() - moon as f32 * unit, area.top() + 12. * unit);
            for k in 1..5 {
                pt.circle_filled(glow, (5 + k * 2) as f32 * unit, alpha(lit, 13));
            }
            for (y, w) in [2, 4, 5, 5, 5, 5, 5, 5, 4, 2].into_iter().enumerate() {
                tile(
                    moon - w,
                    7 + y as i32,
                    w * 2,
                    1,
                    if y < 6 { rgb(0xfff3cc) } else { lit },
                );
            }
        } else {
            for (x, y, ink) in [
                (moon, 11, lit),
                (moon + 34, 17, rgb(0xffa6cc)),
                (14, 9, rgb(0x73f2e5)),
            ] {
                for k in 0..12 {
                    let a = k as f32 * std::f32::consts::TAU / 12.;
                    for r in [4., 8.] {
                        tile(
                            x + (r * a.cos()).round() as i32,
                            y + (r * a.sin()).round() as i32,
                            1,
                            1,
                            ink,
                        );
                    }
                }
            }
        }
        for (x, y, w) in [
            (6, 12, 18),
            (moon + 9, 10, 20),
            (moon - 21, 17, 12),
            (105, 6, 22),
        ] {
            tile(x, y, w, 1, alpha(C::WHITE, 48));
            tile(x + 5, y - 1, w / 2, 1, alpha(C::WHITE, 40));
        }
        let city = matches!(scene, 3 | 4);
        for layer in 0..2 {
            let color = mix(horizon, rgb(0x0b1526), 0.45 + 0.28 * layer as f32);
            let step = if city { 6 } else { 3 };
            for i in 0..=(span / step) {
                let h = if city {
                    (i * 13 + 7 * layer) % 16
                } else {
                    let ridge = (i as f32 * 0.39 + layer as f32 * 3.).sin();
                    (ridge * 4. + (i as f32 * 0.18).cos() * 4. + 7.) as i32
                };
                let top = 27 + layer * 5 - h;
                tile(i * step, top, step, 40 - top, color);
                if city && layer == 1 {
                    for y in (top + 2..37).step_by(3) {
                        tile(i * step + 1, y, 1, 1, alpha(lit, 170));
                        if (i + y) % 3 == 0 {
                            tile(i * step + 3, y, 1, 1, alpha(lit, 120));
                        }
                    }
                }
            }
        }
        let pine = |x, y, size| {
            let light = if scene == 1 {
                rgb(0xc0eaf2)
            } else {
                mix(horizon, rgb(0x0a4150), 0.58)
            };
            tile(x - 1, y - size * 8, 2, size * 8, rgb(0x101c2c));
            for j in 0..4 {
                let w = (j + 1) * size;
                let top = y - (10 - j * 2) * size;
                tile(x - w, top, w * 2, 2 * size, rgb(0x0c2432));
                tile(x + w / 3, top, w - w / 3, size, light);
            }
        };
        if !city {
            for (x, y) in [
                (9, 35),
                (22, 34),
                (42, 36),
                (59, 38),
                (87, 33),
                (102, 33),
                (108, 32),
                (132, 35),
                (150, 30),
            ] {
                pine(x, y, 1);
            }
            pine(12, 36, 2);
            pine(94, 37, 2);
            pine(121, 34, 2);
            let x = (span / 4).clamp(18, 33);
            tile(x, 24, 21, 11, rgb(0x493138));
            tile(x + 11, 24, 10, 11, rgb(0x71453a));
            tile(x + 4, 16, 3, 8, rgb(0x2e2633));
            for j in 0..5 {
                tile(x - 2 + j * 2, 24 - j * 2, 25 - j * 4, 2, rgb(0x19202f));
                tile(
                    x - 2 + j * 2,
                    24 - j * 2,
                    25 - j * 4,
                    1,
                    if scene == 1 {
                        rgb(0xdef4ff)
                    } else {
                        rgb(0xbf6148)
                    },
                );
            }
            for w in [x + 2, x + 7, x + 17] {
                tile(w, 28, 3, 4, lit);
                tile(w, 28, 3, 1, rgb(0xffae57));
            }
            tile(x + 12, 28, 3, 7, rgb(0x221d28));
            for j in 0..3 {
                tile(
                    x + 4 + j,
                    13 - j * 3,
                    2 + j,
                    2,
                    alpha(C::WHITE, 90 - j as u8 * 24),
                );
            }
        }
        for i in 0..=span / 5 {
            let y = 34 + ((i as f32 * 0.43).sin() * 2.) as i32;
            tile(i * 5, y, 5, 40 - y, rgb(0x0e1b29));
            tile(
                i * 5,
                y,
                5,
                1,
                if scene == 1 {
                    rgb(0xd0ecf6)
                } else {
                    mix(horizon, rgb(0x173f4a), 0.48)
                },
            );
        }
    }
    if weather > 0 {
        let tint = [0xffffff, 0xffffff, 0x82caff, 0xffdf82, 0xff9a4b, 0xffa8d4][weather];
        for i in 1..=(span / 4) {
            let cycle = time * (if weather == 2 { 29. } else { 6. }) + (i * 37) as f32;
            let x = (i * 61 + (cycle * 0.22).sin().mul_add(3., 3.) as i32) % span;
            let y = (cycle % 42.) as i32 - 2;
            tile(
                x,
                y,
                if weather >= 4 { 2 } else { 1 },
                if weather == 2 { 3 } else { 1 },
                alpha(rgb(tint), 180),
            );
        }
    }
    if fade {
        let width = area.width() * 0.53;
        let mut gradient = Mesh::default();
        for y in [area.top(), area.bottom()] {
            gradient.colored_vertex(pos2(area.left(), y), p.canvas);
            gradient.colored_vertex(pos2(area.left() + width, y), C::TRANSPARENT);
        }
        gradient.add_triangle(0, 1, 2);
        gradient.add_triangle(1, 3, 2);
        pt.add(gradient);
    }
}
