use eframe::egui::{self, Color32 as C, Pos2, Rect, RichText, Stroke, Ui, Vec2};

pub const DEFAULT_BG: [u8; 3] = [23, 18, 56];
pub const DEFAULT_ACCENT: [u8; 3] = [255, 209, 102];

pub const LEGACY_BG: [u8; 3] = [15, 22, 32];
pub const LEGACY_ACCENT: [u8; 3] = [135, 234, 186];

pub const SCENES: [&str; 5] = ["ไม่ใช้", "คริสต์มาส", "ปีใหม่", "Sunset City", "Walking Street"];
pub const WEATHER: [&str; 6] = ["ท้องฟ้าโปร่ง", "หิมะ", "ฝน", "ร้อน / แดด", "ใบไม้ร่วง", "ซากุระ"];

pub struct SceneInfo {
    pub name: &'static str,
    pub desc: &'static str,
    pub sky_a: C,
    pub sky_b: C,
    pub badge_c: C,
}

pub const SCENE_CARDS: &[SceneInfo] = &[
    SceneInfo {
        name: "ไม่ใช้",
        desc: "หน้าจอเรียบ สะอาดตา ไม่มีของตกแต่งรอบโปรแกรม",
        sky_a: C::from_rgb(24, 38, 44),
        sky_b: C::from_rgb(16, 28, 34),
        badge_c: C::from_rgb(138, 158, 168),
    },
    SceneInfo {
        name: "คริสต์มาส",
        desc: "หมู่บ้านหิมะ ซานต้า รถไฟของขวัญ หิมะเกาะการ์ด และไฟประดับ",
        sky_a: C::from_rgb(18, 52, 60),
        sky_b: C::from_rgb(28, 76, 82),
        badge_c: C::from_rgb(246, 198, 78),
    },
    SceneInfo {
        name: "ปีใหม่",
        desc: "พลุเฉลิมฉลอง แสงทอง ดวงดาวระยิบระยับ และกล่องของขวัญ",
        sky_a: C::from_rgb(44, 34, 72),
        sky_b: C::from_rgb(154, 108, 42),
        badge_c: C::from_rgb(255, 202, 88),
    },
    SceneInfo {
        name: "Sunset City",
        desc: "ฟ้ายามเย็นริมหาด ต้นมะพร้าว คลื่นทะเล และแสงอาทิตย์อัสดง",
        sky_a: C::from_rgb(112, 46, 108),
        sky_b: C::from_rgb(246, 118, 106),
        badge_c: C::from_rgb(255, 148, 132),
    },
    SceneInfo {
        name: "Walking Street",
        desc: "ถนนคนเดินยามค่ำ แสงไฟนีออนสีม่วง-ฟ้า และตึกสไตล์พิกเซล",
        sky_a: C::from_rgb(38, 22, 68),
        sky_b: C::from_rgb(116, 40, 128),
        badge_c: C::from_rgb(196, 118, 255),
    },
];

pub struct WeatherInfo {
    pub name: &'static str,
    pub desc: &'static str,
    pub top: C,
    pub bottom: C,
    pub icon_c: C,
}

pub const WEATHER_CARDS: &[WeatherInfo] = &[
    WeatherInfo {
        name: "ท้องฟ้าโปร่ง",
        desc: "อากาศปลอดโปร่ง ดวงดาวชัด",
        top: C::from_rgb(22, 40, 52),
        bottom: C::from_rgb(30, 54, 68),
        icon_c: C::from_rgb(138, 188, 212),
    },
    WeatherInfo {
        name: "หิมะ",
        desc: "เกล็ดหิมะโปรยปรายและเกาะขอบการ์ด",
        top: C::from_rgb(46, 76, 114),
        bottom: C::from_rgb(96, 132, 168),
        icon_c: C::from_rgb(235, 246, 255),
    },
    WeatherInfo {
        name: "ฝน",
        desc: "สายฝนโปรยเบาๆ พร้อมละอองฟ้า",
        top: C::from_rgb(24, 52, 74),
        bottom: C::from_rgb(40, 82, 108),
        icon_c: C::from_rgb(96, 198, 248),
    },
    WeatherInfo {
        name: "ร้อน / แดด",
        desc: "ละอองแสงแดดอุ่นและประกายทอง",
        top: C::from_rgb(106, 66, 30),
        bottom: C::from_rgb(164, 108, 42),
        icon_c: C::from_rgb(255, 206, 86),
    },
    WeatherInfo {
        name: "ใบไม้ร่วง",
        desc: "ใบไม้สีส้มทองปลิวตามลม",
        top: C::from_rgb(96, 48, 26),
        bottom: C::from_rgb(166, 86, 36),
        icon_c: C::from_rgb(255, 164, 72),
    },
    WeatherInfo {
        name: "ซากุระ",
        desc: "กลีบดอกซากุระสีชมพูปลิวไสว",
        top: C::from_rgb(112, 52, 82),
        bottom: C::from_rgb(186, 108, 146),
        icon_c: C::from_rgb(255, 178, 208),
    },
];

pub struct ThemePreset {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub bg: [u8; 3],
    pub accent: [u8; 3],
    pub scene: usize,
    pub weather: usize,
}

pub const PRESETS: &[ThemePreset] = &[
    ThemePreset {
        name: "Emerald Festive",
        subtitle: "เขียวอมฟ้าลึก × มรกตทอง",
        bg: [10, 22, 27],
        accent: [44, 224, 158],
        scene: 1,
        weather: 1,
    },
    ThemePreset {
        name: "Midnight Gold",
        subtitle: "มืดหรู × ทองอำพัน",
        bg: [12, 18, 26],
        accent: [246, 194, 74],
        scene: 2,
        weather: 0,
    },
    ThemePreset {
        name: "Sunset Coral",
        subtitle: "ม่วงค่ำ × ส้มปะการัง",
        bg: [22, 15, 24],
        accent: [255, 126, 122],
        scene: 3,
        weather: 3,
    },
    ThemePreset {
        name: "Cyber Neon",
        subtitle: "ดำเข้ม × ม่วงนีออน",
        bg: [13, 12, 24],
        accent: [173, 130, 255],
        scene: 4,
        weather: 2,
    },
];

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: C,
    pub sidebar: C,
    pub surface: C,
    pub surface_alt: C,
    pub input_bg: C,
    pub border: C,
    pub border_soft: C,
    pub accent: C,
    pub accent_soft: C,
    pub accent_ink: C,
    pub violet: C,
    pub mint: C,
    pub gold: C,
    pub coral: C,
    pub sky: C,
    pub text: C,
    pub muted: C,
}

pub fn mix(a: C, b: C, t: f32) -> C {
    let f = |x: u8, y: u8| -> u8 {
        ((x as f32) + ((y as f32) - (x as f32)) * t.clamp(0.0, 1.0))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    C::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn alpha(c: C, a: u8) -> C {
    C::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn luma(c: C) -> f32 {
    0.299 * (c.r() as f32) + 0.587 * (c.g() as f32) + 0.114 * (c.b() as f32)
}

impl Palette {
    pub fn from_rgb(bg: [u8; 3], accent: [u8; 3]) -> Self {
        let canvas = C::from_rgb(bg[0], bg[1], bg[2]);
        let accent = C::from_rgb(accent[0], accent[1], accent[2]);
        let light_bg = luma(canvas) > 135.0;
        let (sidebar, surface, surface_alt, input_bg, border, border_soft, text, muted) =
            if light_bg {
                (
                    mix(canvas, C::BLACK, 0.05),
                    mix(canvas, C::WHITE, 0.65),
                    mix(canvas, C::BLACK, 0.04),
                    C::WHITE,
                    mix(canvas, C::BLACK, 0.18),
                    mix(canvas, C::BLACK, 0.10),
                    C::from_rgb(18, 24, 38),
                    C::from_rgb(88, 98, 120),
                )
            } else {
                (
                    mix(canvas, C::BLACK, 0.35),
                    mix(canvas, C::WHITE, 0.05),
                    mix(canvas, C::WHITE, 0.09),
                    mix(canvas, C::BLACK, 0.28),
                    mix(canvas, C::WHITE, 0.19),
                    mix(canvas, C::WHITE, 0.12),
                    C::from_rgb(238, 246, 246),
                    C::from_rgb(195, 200, 218),
                )
            };
        let accent_soft = mix(surface, accent, 0.18);
        let accent_ink = if luma(accent) > 140.0 {
            C::from_rgb(8, 22, 22)
        } else {
            C::WHITE
        };
        Self {
            canvas,
            sidebar,
            surface,
            surface_alt,
            input_bg,
            border,
            border_soft,
            accent,
            accent_soft,
            accent_ink,
            violet: C::from_rgb(164, 132, 255),
            mint: C::from_rgb(44, 224, 158),
            gold: C::from_rgb(246, 194, 74),
            coral: C::from_rgb(255, 112, 124),
            sky: C::from_rgb(84, 210, 246),
            text,
            muted,
        }
    }
}

pub fn apply_visuals(ctx: &egui::Context, p: &Palette) {
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 9.0);
        s.spacing.button_padding = egui::vec2(13.0, 7.0);
        s.spacing.interact_size.y = 44.0;
        s.visuals.dark_mode = luma(p.canvas) <= 135.0;
        s.visuals.panel_fill = p.canvas;
        s.visuals.window_fill = p.surface;
        s.visuals.extreme_bg_color = p.input_bg;
        s.visuals.faint_bg_color = p.surface_alt;
        s.visuals.override_text_color = Some(p.text);
        s.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
        s.visuals.selection.bg_fill = p.accent_soft;
        s.visuals.selection.stroke = Stroke::new(1.5_f32, p.accent);

        s.visuals.widgets.noninteractive.bg_fill = p.surface;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_soft);
        s.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.noninteractive.corner_radius = 10.into();

        s.visuals.widgets.inactive.bg_fill = p.surface_alt;
        s.visuals.widgets.inactive.weak_bg_fill = p.surface_alt;
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        s.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.inactive.corner_radius = 10.into();

        s.visuals.widgets.hovered.bg_fill = mix(p.surface_alt, p.accent, 0.14);
        s.visuals.widgets.hovered.weak_bg_fill = mix(p.surface_alt, p.accent, 0.14);
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
        s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.hovered.corner_radius = 10.into();

        s.visuals.widgets.active.bg_fill = mix(p.surface_alt, p.accent, 0.26);
        s.visuals.widgets.active.weak_bg_fill = mix(p.surface_alt, p.accent, 0.26);
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.accent);
        s.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.active.corner_radius = 10.into();
    });
}

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(alpha(p.surface, 238))
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(18)
        .inner_margin(18)
}

pub fn inner_card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0_f32, p.border_soft))
        .corner_radius(11)
        .inner_margin(12)
}

pub fn pill(ui: &mut Ui, text: impl Into<String>, fg: C, bg: C, border: Option<C>) {
    let mut frame = egui::Frame::new()
        .fill(bg)
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(10, 4));
    if let Some(b) = border {
        frame = frame.stroke(Stroke::new(1.0_f32, b));
    }
    frame.show(ui, |ui| {
        ui.label(RichText::new(text).color(fg).size(11.5).strong());
    });
}

pub fn status_dot(ui: &mut Ui, color: C, pulse: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    if pulse {
        let t = ui.input(|i| i.time) as f32;
        let wave = (t * 2.2).fract();
        painter.circle_stroke(
            center,
            3.8 + wave * 4.8,
            Stroke::new(1.3_f32, alpha(color, ((1.0 - wave) * 140.0) as u8)),
        );
    }
    painter.circle_filled(center, 3.6, color);
}

pub fn primary_button(ui: &mut Ui, label: &str, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.accent_ink).strong())
            .fill(p.accent)
            .stroke(Stroke::NONE)
            .corner_radius(9)
            .min_size(egui::vec2(0.0, 35.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.coral).strong())
            .fill(mix(p.surface_alt, p.coral, 0.16))
            .stroke(Stroke::new(1.0_f32, mix(p.border, p.coral, 0.48)))
            .corner_radius(9),
    )
}

/// Custom DisIsCraft mascot avatar (pixel-art duck/golem character with seasonal hat!)
pub fn brand_mascot(ui: &mut Ui, scene: usize, p: &Palette, t: f32, motion: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
    let pt = ui.painter_at(rect);
    let bob = if motion { (t * 2.4).sin() * 1.0 } else { 0.0 };

    // Rounded badge frame
    pt.rect_filled(rect, 10.0, p.surface_alt);
    pt.rect_stroke(
        rect,
        10.0,
        Stroke::new(1.2_f32, mix(p.border, p.gold, 0.4)),
        egui::StrokeKind::Inside,
    );

    let c = rect.center() + egui::vec2(0.0, 2.0 + bob);
    // Cute voxel character face
    let face = Rect::from_center_size(c, Vec2::new(22.0, 19.0));
    pt.rect_filled(face, 4.0, C::from_rgb(245, 248, 252));
    // Eyes
    pt.rect_filled(
        Rect::from_min_size(face.min + egui::vec2(4.0, 6.0), egui::vec2(3.5, 4.0)),
        1.0,
        C::from_rgb(22, 28, 36),
    );
    pt.rect_filled(
        Rect::from_min_size(face.min + egui::vec2(14.5, 6.0), egui::vec2(3.5, 4.0)),
        1.0,
        C::from_rgb(22, 28, 36),
    );
    // Beak / Visor
    pt.rect_filled(
        Rect::from_center_size(c + egui::vec2(0.0, 4.0), egui::vec2(10.0, 4.5)),
        1.5,
        C::from_rgb(248, 152, 56),
    );

    // Seasonal hat!
    if scene == 1 {
        // Santa hat
        let hat = [
            egui::pos2(face.left() + 1.0, face.top() + 2.0),
            egui::pos2(face.right() - 1.0, face.top() + 2.0),
            egui::pos2(c.x + 2.0, face.top() - 9.0),
        ];
        pt.add(egui::Shape::convex_polygon(
            hat.to_vec(),
            C::from_rgb(220, 52, 62),
            Stroke::NONE,
        ));
        pt.rect_filled(
            Rect::from_min_size(
                egui::pos2(face.left() - 1.0, face.top() - 1.0),
                egui::vec2(24.0, 4.5),
            ),
            2.0,
            C::WHITE,
        );
        pt.circle_filled(egui::pos2(c.x + 4.0, face.top() - 8.0), 3.0, C::WHITE);
    } else if scene == 2 {
        // Party crown
        let crown = [
            egui::pos2(face.left() + 3.0, face.top()),
            egui::pos2(face.left() + 6.0, face.top() - 6.0),
            egui::pos2(c.x, face.top() - 2.0),
            egui::pos2(face.right() - 6.0, face.top() - 6.0),
            egui::pos2(face.right() - 3.0, face.top()),
        ];
        pt.add(egui::Shape::convex_polygon(
            crown.to_vec(),
            p.gold,
            Stroke::NONE,
        ));
    } else {
        // Emerald prism gem above head
        let gem = [
            egui::pos2(c.x, face.top() - 8.0),
            egui::pos2(c.x + 5.0, face.top() - 3.0),
            egui::pos2(c.x, face.top() + 1.0),
            egui::pos2(c.x - 5.0, face.top() - 3.0),
        ];
        pt.add(egui::Shape::convex_polygon(
            gem.to_vec(),
            p.accent,
            Stroke::NONE,
        ));
    }
}

/// Unique voxel bot head avatar per player name
pub fn bot_avatar(ui: &mut Ui, player: &str, scene: usize, online: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
    let pt = ui.painter_at(rect);
    let mut hash: u32 = 2166136261;
    for b in player.bytes() {
        hash = hash.wrapping_mul(16777619) ^ u32::from(b);
    }
    let skin_palette = [
        C::from_rgb(245, 224, 198),
        C::from_rgb(218, 238, 250),
        C::from_rgb(232, 248, 226),
        C::from_rgb(248, 226, 240),
        C::from_rgb(252, 236, 204),
    ];
    let accent_palette = [
        C::from_rgb(56, 189, 248),
        C::from_rgb(52, 211, 153),
        C::from_rgb(167, 139, 250),
        C::from_rgb(251, 146, 60),
        C::from_rgb(244, 114, 182),
    ];
    let skin = skin_palette[(hash as usize) % skin_palette.len()];
    let hair = accent_palette[((hash >> 4) as usize) % accent_palette.len()];

    let head = Rect::from_center_size(rect.center() + egui::vec2(0.0, 2.0), Vec2::new(22.0, 20.0));
    pt.rect_filled(head, 4.0, skin);
    pt.rect_filled(
        Rect::from_min_size(head.min, egui::vec2(head.width(), 5.0)),
        2.0,
        hair,
    );
    let eye_c = if online {
        C::from_rgb(24, 30, 42)
    } else {
        C::from_rgb(100, 112, 128)
    };
    pt.rect_filled(
        Rect::from_min_size(head.min + egui::vec2(4.5, 9.0), egui::vec2(3.2, 3.5)),
        1.0,
        eye_c,
    );
    pt.rect_filled(
        Rect::from_min_size(head.min + egui::vec2(14.3, 9.0), egui::vec2(3.2, 3.5)),
        1.0,
        eye_c,
    );
    if scene == 1 {
        let hat = [
            egui::pos2(head.left(), head.top() + 2.0),
            egui::pos2(head.right(), head.top() + 2.0),
            egui::pos2(head.center().x + 2.0, head.top() - 7.0),
        ];
        pt.add(egui::Shape::convex_polygon(
            hat.to_vec(),
            C::from_rgb(218, 48, 58),
            Stroke::NONE,
        ));
        pt.rect_filled(
            Rect::from_min_size(
                egui::pos2(head.left() - 1.0, head.top() - 1.0),
                egui::vec2(24.0, 3.8),
            ),
            1.5,
            C::WHITE,
        );
        pt.circle_filled(
            egui::pos2(head.center().x + 3.0, head.top() - 6.0),
            2.3,
            C::WHITE,
        );
    }
}

#[derive(Clone, Copy)]
pub enum NavIcon {
    Dashboard,
    Plus,
    Log,
    Manual,
    Bag,
    Auto,
    Schedule,
    Mobile,
    Clean,
    Palette,
    Info,
}

pub fn draw_icon(ui: &mut Ui, icon: NavIcon, color: C, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let pt = ui.painter_at(rect);
    let c = rect.center();
    let r = size * 0.36;
    let st = Stroke::new(1.5_f32, color);

    match icon {
        NavIcon::Dashboard => {
            let gap = 1.5;
            let cell = r - 0.8;
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let p = c + egui::vec2(dx * (cell * 0.5 + gap), dy * (cell * 0.5 + gap));
                pt.rect_stroke(
                    Rect::from_center_size(p, Vec2::splat(cell)),
                    1.5,
                    st,
                    egui::StrokeKind::Inside,
                );
            }
        }
        NavIcon::Plus => {
            pt.circle_stroke(c, r, st);
            pt.line_segment(
                [c - egui::vec2(r * 0.5, 0.0), c + egui::vec2(r * 0.5, 0.0)],
                st,
            );
            pt.line_segment(
                [c - egui::vec2(0.0, r * 0.5), c + egui::vec2(0.0, r * 0.5)],
                st,
            );
        }
        NavIcon::Log => {
            pt.rect_stroke(
                Rect::from_center_size(c, Vec2::new(r * 1.6, r * 1.9)),
                2.0,
                st,
                egui::StrokeKind::Inside,
            );
            for dy in [-r * 0.4, 0.0, r * 0.4] {
                pt.line_segment(
                    [c + egui::vec2(-r * 0.45, dy), c + egui::vec2(r * 0.45, dy)],
                    st,
                );
            }
        }
        NavIcon::Manual => {
            pt.rect_stroke(
                Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.4)),
                3.0,
                st,
                egui::StrokeKind::Inside,
            );
            pt.line_segment(
                [c + egui::vec2(-r * 0.5, 0.0), c + egui::vec2(-r * 0.2, 0.0)],
                st,
            );
            pt.circle_filled(c + egui::vec2(r * 0.45, 0.0), 1.6, color);
        }
        NavIcon::Bag => {
            pt.rect_stroke(
                Rect::from_center_size(c + egui::vec2(0.0, 1.5), Vec2::new(r * 1.7, r * 1.5)),
                2.5,
                st,
                egui::StrokeKind::Inside,
            );
            pt.circle_stroke(c - egui::vec2(0.0, r * 0.55), r * 0.45, st);
        }
        NavIcon::Auto => {
            pt.line_segment(
                [
                    c + egui::vec2(-r * 0.6, r * 0.6),
                    c + egui::vec2(r * 0.6, -r * 0.6),
                ],
                st,
            );
            pt.line_segment(
                [
                    c + egui::vec2(-r * 0.6, -r * 0.6),
                    c + egui::vec2(r * 0.6, r * 0.6),
                ],
                st,
            );
        }
        NavIcon::Schedule => {
            pt.circle_stroke(c, r, st);
            pt.line_segment([c, c - egui::vec2(0.0, r * 0.55)], st);
            pt.line_segment([c, c + egui::vec2(r * 0.45, 0.0)], st);
        }
        NavIcon::Mobile => {
            pt.rect_stroke(
                Rect::from_center_size(c, Vec2::new(r * 1.25, r * 2.0)),
                2.5,
                st,
                egui::StrokeKind::Inside,
            );
            pt.circle_filled(c + egui::vec2(0.0, r * 0.65), 1.2, color);
        }
        NavIcon::Clean => {
            pt.circle_stroke(c, r * 0.85, st);
            pt.circle_filled(c, 1.8, color);
        }
        NavIcon::Palette => {
            pt.circle_stroke(c, r, st);
            pt.circle_filled(c + egui::vec2(-2.5, -1.5), 1.4, color);
            pt.circle_filled(c + egui::vec2(2.5, -1.5), 1.4, color);
            pt.circle_filled(c + egui::vec2(0.0, 2.5), 1.4, color);
        }
        NavIcon::Info => {
            pt.circle_stroke(c, r, st);
            pt.line_segment(
                [c - egui::vec2(0.0, r * 0.1), c + egui::vec2(0.0, r * 0.5)],
                st,
            );
            pt.circle_filled(c - egui::vec2(0.0, r * 0.45), 1.2, color);
        }
    }
}

pub fn page_header(ui: &mut Ui, icon: NavIcon, title: &str, subtitle: &str, p: &Palette) {
    ui.horizontal(|ui| {
        let (badge, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
        let pt = ui.painter_at(badge);
        pt.rect_filled(badge, 11.0, alpha(p.gold, 28));
        pt.rect_stroke(
            badge,
            11.0,
            Stroke::new(1.1_f32, alpha(p.gold, 130)),
            egui::StrokeKind::Inside,
        );
        // Draw icon centered inside badge
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(badge));
        child.centered_and_justified(|ui| draw_icon(ui, icon, p.gold, 24.0));

        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(22.0).strong().color(p.text));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(12.5).color(p.muted));
            }
        });
    });
    ui.add_space(4.0);
}

/// Snow cap resting along the top border of a card (when Christmas or Snow is active)
pub fn paint_card_snow_cap(painter: &egui::Painter, rect: Rect, t: f32, motion: bool) {
    let crest = if motion { (t * 0.25).min(1.0) } else { 1.0 };
    let h = 6.5 * crest;
    let steps = 16;
    for i in 0..steps {
        let f0 = i as f32 / steps as f32;
        let f1 = (i + 1) as f32 / steps as f32;
        let x0 = rect.left() + 10.0 + f0 * (rect.width() - 20.0).max(0.0);
        let x1 = rect.left() + 10.0 + f1 * (rect.width() - 20.0).max(0.0);
        let wave = ((f0 * 9.5).sin().abs() * 3.2 + 2.5).min(h);
        let seg = Rect::from_min_max(
            Pos2::new(x0, rect.top() - wave * 0.55),
            Pos2::new(x1 + 1.0, rect.top() + 3.0),
        );
        painter.rect_filled(seg, 3.0, C::from_rgb(232, 244, 252));
    }
}

pub fn metrics(
    ui: &mut Ui,
    counts: [usize; 4],
    scene: usize,
    weather: usize,
    p: &Palette,
    t: f32,
    motion: bool,
) {
    let snowy = scene == 1 || weather == 1;
    let items = [
        ("บอททั้งหมด", p.text, NavIcon::Dashboard, p.muted),
        ("ออนไลน์", p.mint, NavIcon::Auto, p.mint),
        ("กำลังเชื่อมต่อ / รอต่อใหม่", p.gold, NavIcon::Schedule, p.gold),
        ("ออฟไลน์", p.muted, NavIcon::Clean, p.muted),
    ];
    let columns = if ui.available_width() < 620.0 { 2 } else { 4 };
    for start in (0..4).step_by(columns) {
        ui.columns(columns, |cols| {
            for (offset, col) in cols.iter_mut().enumerate() {
                let i = start + offset;
                let (title, val_color, icon, icon_color) = items[i];
                let resp = egui::Frame::new()
                    .fill(alpha(p.surface, 236))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(14)
                    .inner_margin(15)
                    .show(col, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(title).color(p.muted).size(12.5));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let (badge, _) = ui.allocate_exact_size(
                                        egui::vec2(26.0, 26.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        badge.center(),
                                        13.0,
                                        alpha(icon_color, 26),
                                    );
                                    let mut child =
                                        ui.new_child(egui::UiBuilder::new().max_rect(badge));
                                    child.centered_and_justified(|ui| {
                                        draw_icon(ui, icon, icon_color, 15.0)
                                    });
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(counts[i].to_string())
                                .strong()
                                .size(28.0)
                                .color(val_color),
                        );
                    })
                    .response;
                if snowy {
                    paint_card_snow_cap(col.painter(), resp.rect, t, motion);
                }
            }
        });
        ui.add_space(6.0);
    }
}

/// Surrounding program-wide decorations (top fairy lights, Santa sleigh, bottom village + moving train, weather particles)
#[allow(dead_code)]
pub fn paint_surrounding_decor(
    ui: &Ui,
    panel_rect: Rect,
    scene: usize,
    weather: usize,
    p: &Palette,
    t: f32,
    motion: bool,
) {
    let pt = ui.painter_at(panel_rect);
    let phase = if motion { t } else { 0.0 };

    // 1) Ambient subtle radial aura in scene colors
    if scene != 0 {
        let info = &SCENE_CARDS[scene.min(SCENE_CARDS.len() - 1)];
        pt.circle_filled(
            Pos2::new(panel_rect.right() - 140.0, panel_rect.top() + 80.0),
            210.0,
            alpha(info.sky_b, 26),
        );
        pt.circle_filled(
            Pos2::new(panel_rect.left() + 180.0, panel_rect.bottom() - 60.0),
            240.0,
            alpha(info.sky_a, 24),
        );
    }

    // 2) Top Edge Decorations (above header)
    match scene {
        1 => {
            // Festive string fairy lights across top
            let bulb_colors = [
                C::from_rgb(255, 86, 98),
                C::from_rgb(250, 204, 72),
                C::from_rgb(52, 232, 178),
                C::from_rgb(96, 186, 255),
                C::from_rgb(244, 114, 182),
            ];
            let count = ((panel_rect.width() / 28.0) as usize).clamp(8, 52);
            let mut prev: Option<Pos2> = None;
            for i in 0..=count {
                let f = i as f32 / count as f32;
                let x = panel_rect.left() + 8.0 + f * (panel_rect.width() - 16.0);
                let sag = ((f * 10.0).sin().abs()) * 11.0 + 4.0;
                let pos = Pos2::new(x, panel_rect.top() + sag);
                if let Some(p0) = prev {
                    pt.line_segment([p0, pos], Stroke::new(1.2_f32, C::from_rgb(48, 72, 74)));
                }
                if i < count {
                    let c = bulb_colors[i % bulb_colors.len()];
                    let glow_pulse = if motion {
                        0.55 + 0.45 * (phase * 3.0 + i as f32 * 0.9).sin()
                    } else {
                        0.9
                    };
                    pt.circle_filled(
                        pos + egui::vec2(0.0, 5.0),
                        8.5,
                        alpha(c, (glow_pulse * 48.0) as u8),
                    );
                    pt.circle_filled(
                        pos + egui::vec2(0.0, 5.0),
                        3.8,
                        alpha(c, (170.0 + glow_pulse * 85.0) as u8),
                    );
                }
                prev = Some(pos);
            }

            // Glowing Moon top-right
            let moon = Pos2::new(panel_rect.right() - 88.0, panel_rect.top() + 56.0);
            pt.circle_filled(moon, 32.0, alpha(p.gold, 28));
            pt.circle_filled(moon, 20.0, C::from_rgb(255, 240, 178));

            // Animated Santa sleigh & reindeer gliding across top sky
            let sleigh_x = panel_rect.right()
                - 170.0
                - ((phase * 22.0).rem_euclid(panel_rect.width() * 0.45) - 60.0);
            let sleigh_y = panel_rect.top() + 48.0 + (phase * 2.2).sin() * 4.0;
            // Sleigh body
            pt.rect_filled(
                Rect::from_min_size(Pos2::new(sleigh_x - 36.0, sleigh_y), Vec2::new(32.0, 12.0)),
                3.0,
                C::from_rgb(206, 46, 56),
            );
            pt.line_segment(
                [
                    Pos2::new(sleigh_x - 40.0, sleigh_y + 14.0),
                    Pos2::new(sleigh_x - 2.0, sleigh_y + 14.0),
                ],
                Stroke::new(2.0_f32, p.gold),
            );
            // Santa
            pt.circle_filled(
                Pos2::new(sleigh_x - 22.0, sleigh_y - 4.0),
                5.0,
                C::from_rgb(226, 54, 62),
            );
            pt.circle_filled(Pos2::new(sleigh_x - 22.0, sleigh_y - 8.0), 3.0, C::WHITE);
            // Two reindeer
            for r_off in [16.0, 40.0] {
                let rx = sleigh_x + r_off;
                let ry = sleigh_y + 3.0 + ((phase * 4.0 + r_off).sin() * 2.0);
                pt.line_segment(
                    [Pos2::new(sleigh_x - 4.0, sleigh_y + 6.0), Pos2::new(rx, ry)],
                    Stroke::new(1.0_f32, alpha(p.gold, 160)),
                );
                pt.rect_filled(
                    Rect::from_min_size(Pos2::new(rx, ry - 4.0), Vec2::new(12.0, 8.0)),
                    2.0,
                    C::from_rgb(168, 108, 62),
                );
                pt.circle_filled(
                    Pos2::new(rx + 12.0, ry - 5.0),
                    3.5,
                    C::from_rgb(168, 108, 62),
                );
            }
            // Rudolph red nose
            pt.circle_filled(
                Pos2::new(sleigh_x + 55.0, sleigh_y - 2.0),
                2.0,
                C::from_rgb(255, 68, 78),
            );
        }
        2 => {
            // New Year Fireworks in top-right sky
            for (idx, (dx, dy, fc)) in [
                (110.0, 46.0, p.gold),
                (210.0, 38.0, p.accent),
                (310.0, 52.0, p.violet),
            ]
            .iter()
            .enumerate()
            {
                let burst = if motion {
                    (phase * 0.8 + idx as f32 * 0.34).fract()
                } else {
                    0.55
                };
                let center = Pos2::new(panel_rect.right() - *dx, panel_rect.top() + *dy);
                let fade = ((1.0 - burst * 0.72) * 230.0) as u8;
                for n in 0..12 {
                    let a = n as f32 * std::f32::consts::TAU / 12.0;
                    let d = egui::vec2(a.cos(), a.sin());
                    pt.line_segment(
                        [
                            center + d * (3.0 + burst * 6.0),
                            center + d * (7.0 + burst * 16.0),
                        ],
                        Stroke::new(1.7_f32, alpha(*fc, fade)),
                    );
                }
            }
        }
        3 => {
            // Sunset City glowing sun
            let sun = Pos2::new(panel_rect.right() - 105.0, panel_rect.top() + 58.0);
            pt.circle_filled(sun, 34.0, alpha(C::from_rgb(255, 132, 104), 34));
            pt.circle_filled(sun, 21.0, C::from_rgb(255, 152, 108));
        }
        4 => {
            // Walking Street neon tubes along top
            for (i, c) in [p.violet, p.sky, p.accent, p.coral].iter().enumerate() {
                let x = panel_rect.left() + 60.0 + i as f32 * 190.0;
                if x + 120.0 < panel_rect.right() {
                    let pulse = if motion {
                        0.6 + 0.4 * (phase * 2.5 + i as f32).sin()
                    } else {
                        0.9
                    };
                    pt.line_segment(
                        [
                            Pos2::new(x, panel_rect.top() + 8.0),
                            Pos2::new(x + 90.0, panel_rect.top() + 8.0),
                        ],
                        Stroke::new(3.0_f32, alpha(*c, (pulse * 190.0) as u8)),
                    );
                }
            }
        }
        _ => {}
    }

    // 3) Bottom Scenic Village / Skyline / Train
    let bottom = panel_rect.bottom();
    let left = panel_rect.left();
    let width = panel_rect.width();
    if scene == 1 {
        // Distant pine silhouettes
        for i in 0..16 {
            let tx = left + (i as f32 + 0.4) * (width / 16.0);
            let h = 28.0 + ((i * 19) % 24) as f32;
            let tri = [
                Pos2::new(tx, bottom - h - 18.0),
                Pos2::new(tx - 16.0, bottom - 14.0),
                Pos2::new(tx + 16.0, bottom - 14.0),
            ];
            pt.add(egui::Shape::convex_polygon(
                tri.to_vec(),
                alpha(C::from_rgb(22, 62, 62), 180),
                Stroke::NONE,
            ));
        }
        // Snow ground
        pt.rect_filled(
            Rect::from_min_max(
                Pos2::new(left, bottom - 22.0),
                Pos2::new(panel_rect.right(), bottom),
            ),
            0.0,
            C::from_rgb(218, 236, 246),
        );
        pt.rect_filled(
            Rect::from_min_max(
                Pos2::new(left, bottom - 24.0),
                Pos2::new(panel_rect.right(), bottom - 19.0),
            ),
            0.0,
            C::WHITE,
        );

        // Cozy Snow Cottage (bottom-left)
        let hx = left + 54.0;
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(hx, bottom - 68.0), Vec2::new(56.0, 46.0)),
            3.0,
            C::from_rgb(132, 74, 52),
        );
        let roof = [
            Pos2::new(hx - 6.0, bottom - 66.0),
            Pos2::new(hx + 28.0, bottom - 94.0),
            Pos2::new(hx + 62.0, bottom - 66.0),
        ];
        pt.add(egui::Shape::convex_polygon(
            roof.to_vec(),
            C::from_rgb(236, 246, 255),
            Stroke::NONE,
        ));
        // Warm glowing windows
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(hx + 10.0, bottom - 54.0), Vec2::new(14.0, 14.0)),
            2.0,
            C::from_rgb(255, 214, 102),
        );
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(hx + 34.0, bottom - 52.0), Vec2::new(12.0, 28.0)),
            2.0,
            C::from_rgb(86, 48, 32),
        );
        // Chimney smoke puffs
        for s in 0..3 {
            let cyc = ((phase * 0.55) + s as f32 * 0.33).fract();
            pt.circle_filled(
                Pos2::new(hx + 48.0 + cyc * 14.0, bottom - 92.0 - cyc * 28.0),
                4.0 + cyc * 5.0,
                alpha(C::WHITE, ((1.0 - cyc) * 110.0) as u8),
            );
        }

        // Animated Christmas Gift Train chugging across the bottom!
        let train_span = width + 260.0;
        let train_x = left - 180.0 + (phase * 48.0).rem_euclid(train_span);
        for w in 0..3 {
            let wx = train_x - (w as f32 + 1.0) * 44.0;
            pt.rect_filled(
                Rect::from_min_size(Pos2::new(wx, bottom - 40.0), Vec2::new(36.0, 14.0)),
                3.0,
                C::from_rgb(48, 128, 152),
            );
            let gift_c = [
                C::from_rgb(236, 72, 86),
                C::from_rgb(250, 198, 66),
                C::from_rgb(76, 178, 255),
            ][w];
            pt.rect_filled(
                Rect::from_min_size(Pos2::new(wx + 9.0, bottom - 54.0), Vec2::new(18.0, 14.0)),
                2.0,
                gift_c,
            );
            pt.circle_filled(
                Pos2::new(wx + 9.0, bottom - 24.0),
                4.0,
                C::from_rgb(38, 46, 56),
            );
            pt.circle_filled(
                Pos2::new(wx + 27.0, bottom - 24.0),
                4.0,
                C::from_rgb(38, 46, 56),
            );
        }
        // Locomotive
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(train_x, bottom - 46.0), Vec2::new(42.0, 20.0)),
            3.0,
            C::from_rgb(210, 52, 62),
        );
        pt.rect_filled(
            Rect::from_min_size(
                Pos2::new(train_x + 28.0, bottom - 58.0),
                Vec2::new(8.0, 12.0),
            ),
            1.0,
            C::from_rgb(36, 44, 54),
        );
        pt.circle_filled(
            Pos2::new(train_x + 10.0, bottom - 24.0),
            4.5,
            C::from_rgb(246, 194, 74),
        );
        pt.circle_filled(
            Pos2::new(train_x + 32.0, bottom - 24.0),
            4.5,
            C::from_rgb(246, 194, 74),
        );

        // Decorated Christmas Tree (bottom-right)
        let tree_x = panel_rect.right() - 78.0;
        pt.rect_filled(
            Rect::from_min_size(
                Pos2::new(tree_x - 6.0, bottom - 34.0),
                Vec2::new(12.0, 14.0),
            ),
            1.0,
            C::from_rgb(108, 68, 42),
        );
        for (tier_y, half_w, h) in [(32.0, 34.0, 32.0), (54.0, 26.0, 28.0), (74.0, 18.0, 24.0)] {
            let tri = [
                Pos2::new(tree_x, bottom - tier_y - h),
                Pos2::new(tree_x - half_w, bottom - tier_y),
                Pos2::new(tree_x + half_w, bottom - tier_y),
            ];
            pt.add(egui::Shape::convex_polygon(
                tri.to_vec(),
                C::from_rgb(30, 118, 84),
                Stroke::NONE,
            ));
        }
        // Star on top + twinkling ornaments
        pt.circle_filled(Pos2::new(tree_x, bottom - 102.0), 5.5, p.gold);
        for (idx, (ox, oy, oc)) in [
            (-14.0, -44.0, C::from_rgb(255, 86, 98)),
            (12.0, -48.0, C::from_rgb(96, 198, 255)),
            (-6.0, -64.0, p.gold),
            (10.0, -70.0, C::from_rgb(244, 114, 182)),
        ]
        .iter()
        .enumerate()
        {
            let tw = if motion {
                140 + ((phase * 3.5 + idx as f32).sin().abs() * 115.0) as u8
            } else {
                235
            };
            pt.circle_filled(Pos2::new(tree_x + *ox, bottom + *oy), 3.0, alpha(*oc, tw));
        }
    } else if scene == 2 {
        // New Year City Ridge + Gifts
        for i in 0..18 {
            let bx = left + i as f32 * (width / 18.0);
            let bh = 28.0 + ((i * 23) % 36) as f32;
            pt.rect_filled(
                Rect::from_min_max(
                    Pos2::new(bx, bottom - bh),
                    Pos2::new(bx + width / 18.0 - 4.0, bottom),
                ),
                2.0,
                alpha(C::from_rgb(38, 30, 62), 190),
            );
        }
    } else if scene == 3 {
        // Sunset Ocean waves
        pt.rect_filled(
            Rect::from_min_max(
                Pos2::new(left, bottom - 28.0),
                Pos2::new(panel_rect.right(), bottom),
            ),
            0.0,
            alpha(C::from_rgb(38, 92, 132), 160),
        );
        for i in 0..22 {
            let x = left + i as f32 * (width / 22.0);
            let y = bottom - 26.0 + (phase * 2.0 + i as f32 * 0.6).sin() * 3.0;
            pt.line_segment(
                [Pos2::new(x, y), Pos2::new(x + 28.0, y)],
                Stroke::new(2.0_f32, alpha(C::from_rgb(255, 198, 132), 120)),
            );
        }
    } else if scene == 4 {
        // Walking Street neon blocks
        for i in 0..14 {
            let bx = left + i as f32 * (width / 14.0);
            let bh = 30.0 + ((i * 17) % 38) as f32;
            let nc = [p.violet, p.sky, p.accent, p.coral][i % 4];
            pt.rect_filled(
                Rect::from_min_max(
                    Pos2::new(bx + 2.0, bottom - bh),
                    Pos2::new(bx + width / 14.0 - 4.0, bottom),
                ),
                2.0,
                alpha(C::from_rgb(24, 18, 46), 195),
            );
            pt.line_segment(
                [
                    Pos2::new(bx + 6.0, bottom - bh + 4.0),
                    Pos2::new(bx + width / 14.0 - 8.0, bottom - bh + 4.0),
                ],
                Stroke::new(2.0_f32, alpha(nc, 175)),
            );
        }
    }

    // 4) Ambient Falling Weather Particles across the entire workspace
    if weather != 0 {
        for n in 0..48 {
            let sx = ((n * 73) % 101) as f32 / 101.0;
            let sy = ((n * 41) % 103) as f32 / 103.0;
            let speed = 0.04 + ((n * 19) % 17) as f32 * 0.004;
            let x = left
                + ((sx
                    + (phase * 0.03 * if n % 2 == 0 { 1.0 } else { -0.4 })
                    + (phase + n as f32).sin() * 0.01)
                    .rem_euclid(1.0))
                    * width;
            let y = panel_rect.top() + ((sy + phase * speed).rem_euclid(1.0)) * panel_rect.height();
            let pos = Pos2::new(x, y);
            match weather {
                1 => {
                    pt.circle_filled(pos, 2.0 + (n % 2) as f32, alpha(C::WHITE, 140));
                }
                2 => {
                    let ry = panel_rect.top()
                        + ((sy + phase * 0.36).rem_euclid(1.0)) * panel_rect.height();
                    let rx = left + ((sx - phase * 0.08).rem_euclid(1.0)) * width;
                    pt.line_segment(
                        [Pos2::new(rx, ry), Pos2::new(rx - 3.5, ry + 10.0)],
                        Stroke::new(1.1_f32, alpha(p.sky, 120)),
                    );
                }
                3 => {
                    let glow = 90 + ((phase * 2.8 + n as f32).sin().abs() * 110.0) as u8;
                    pt.circle_filled(pos, 2.0, alpha(p.gold, glow));
                }
                4 | 5 => {
                    let color = if weather == 4 {
                        C::from_rgb(248, 152, 58)
                    } else {
                        C::from_rgb(255, 166, 198)
                    };
                    pt.rect_filled(
                        Rect::from_min_size(pos, Vec2::new(5.5, 3.0)),
                        1.5,
                        alpha(color, 155),
                    );
                }
                _ => {}
            }
        }
    }
}

/// Illustrated preview card for Theme Scene selection (matching reference screenshot)
pub fn scene_preview_card(ui: &mut Ui, idx: usize, selected: bool, p: &Palette) -> bool {
    let info = &SCENE_CARDS[idx];
    let border = if selected { p.gold } else { p.border };
    let fill = if selected {
        mix(p.surface, p.gold, 0.08)
    } else {
        alpha(p.surface, 235)
    };
    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            border,
        ))
        .corner_radius(14)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(178.0);
            ui.set_min_height(152.0);
            // Illustrated header thumbnail
            let (thumb, _) = ui.allocate_exact_size(Vec2::new(178.0, 68.0), egui::Sense::hover());
            let pt = ui.painter_at(thumb);
            pt.rect_filled(thumb, 10.0, info.sky_a);
            pt.rect_filled(
                Rect::from_min_max(thumb.center_top() - egui::vec2(0.0, 0.0), thumb.max),
                10.0,
                alpha(info.sky_b, 140),
            );
            if idx == 1 {
                // Snow ridge at bottom of thumbnail
                pt.rect_filled(
                    Rect::from_min_max(Pos2::new(thumb.left(), thumb.bottom() - 12.0), thumb.max),
                    4.0,
                    C::from_rgb(236, 246, 255),
                );
            }
            // Center icon circle
            pt.circle_filled(thumb.center(), 17.0, alpha(C::BLACK, 85));
            pt.circle_stroke(thumb.center(), 17.0, Stroke::new(1.2_f32, info.badge_c));
            let icon = match idx {
                0 => NavIcon::Clean,
                1 => NavIcon::Palette,
                2 => NavIcon::Auto,
                3 => NavIcon::Schedule,
                _ => NavIcon::Dashboard,
            };
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_center_size(thumb.center(), Vec2::splat(20.0))),
            );
            child.centered_and_justified(|ui| draw_icon(ui, icon, info.badge_c, 18.0));

            if selected {
                let ck = Pos2::new(thumb.right() - 16.0, thumb.top() + 16.0);
                pt.circle_filled(ck, 9.5, p.gold);
                pt.line_segment(
                    [ck + egui::vec2(-3.5, 0.5), ck + egui::vec2(-0.5, 3.5)],
                    Stroke::new(2.0_f32, p.accent_ink),
                );
                pt.line_segment(
                    [ck + egui::vec2(-0.5, 3.5), ck + egui::vec2(4.0, -3.0)],
                    Stroke::new(2.0_f32, p.accent_ink),
                );
            }

            ui.add_space(6.0);
            ui.label(RichText::new(info.name).strong().size(14.5).color(p.text));
            ui.label(RichText::new(info.desc).size(11.5).color(p.muted));
        })
        .response
        .interact(egui::Sense::click());
    resp.clicked()
}

/// Illustrated preview card for Weather selection
pub fn weather_preview_card(ui: &mut Ui, idx: usize, selected: bool, p: &Palette) -> bool {
    let info = &WEATHER_CARDS[idx];
    let border = if selected { p.gold } else { p.border };
    let fill = if selected {
        mix(p.surface, p.gold, 0.08)
    } else {
        alpha(p.surface, 235)
    };
    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            border,
        ))
        .corner_radius(14)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(152.0);
            ui.set_min_height(126.0);
            let (thumb, _) = ui.allocate_exact_size(Vec2::new(152.0, 56.0), egui::Sense::hover());
            let pt = ui.painter_at(thumb);
            pt.rect_filled(thumb, 10.0, info.top);
            pt.rect_filled(
                Rect::from_min_max(Pos2::new(thumb.left(), thumb.center().y), thumb.max),
                10.0,
                alpha(info.bottom, 175),
            );
            pt.circle_filled(thumb.center(), 15.0, alpha(C::BLACK, 70));
            pt.circle_stroke(thumb.center(), 15.0, Stroke::new(1.1_f32, info.icon_c));
            pt.circle_filled(thumb.center(), 4.5, info.icon_c);
            if selected {
                let ck = Pos2::new(thumb.right() - 15.0, thumb.top() + 15.0);
                pt.circle_filled(ck, 8.5, p.gold);
                pt.line_segment(
                    [ck + egui::vec2(-3.0, 0.5), ck + egui::vec2(-0.5, 3.0)],
                    Stroke::new(1.8_f32, p.accent_ink),
                );
                pt.line_segment(
                    [ck + egui::vec2(-0.5, 3.0), ck + egui::vec2(3.5, -2.5)],
                    Stroke::new(1.8_f32, p.accent_ink),
                );
            }
            ui.add_space(5.0);
            ui.label(RichText::new(info.name).strong().size(14.0).color(p.text));
            ui.label(RichText::new(info.desc).size(11.0).color(p.muted));
        })
        .response
        .interact(egui::Sense::click());
    resp.clicked()
}
pub fn paint_festive_dashboard(
    ui: &Ui,
    rect: Rect,
    scene: usize,
    weather: usize,
    p: &Palette,
    t: f32,
    motion: bool,
) {
    if scene == 0 || scene == 4 {
        paint_surrounding_decor(ui, rect, scene, weather, p, t, motion);
        return;
    }
    let pt = ui.painter_at(rect);
    let end = match scene {
        1 => C::from_rgb(20, 69, 59),
        3 => C::from_rgb(138, 58, 63),
        _ => C::from_rgb(74, 29, 79),
    };
    for i in 0..100 {
        let y = rect.top() + rect.height() * i as f32 / 100.0;
        pt.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), y),
                egui::vec2(rect.width(), rect.height() / 100.0 + 1.0),
            ),
            0.0,
            mix(p.canvas, end, i as f32 / 99.0),
        );
    }
    let phase = if motion { t } else { 0.0 };
    let colors = [
        C::from_rgb(255, 107, 129),
        C::from_rgb(255, 209, 102),
        C::from_rgb(94, 231, 223),
    ];
    pt.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(2.0_f32, alpha(C::WHITE, 56)),
    );
    for i in 0..(rect.width() / 32.0) as usize {
        let c = colors[i % 3];
        let center = Pos2::new(
            rect.left() + 16.0 + i as f32 * 32.0,
            rect.top() + 8.0 + (i % 2) as f32 * 3.0,
        );
        pt.circle_filled(
            center,
            9.0,
            alpha(c, (24.0 + 16.0 * (phase * 2.0 + i as f32).sin()) as u8),
        );
        pt.circle_filled(center, 4.5, c);
    }
    for i in 0..14 {
        let x = rect.left() + rect.width() * ((i * 37 + 5) % 100) as f32 / 100.0;
        let y = rect.top() + ((phase * 25.0 + i as f32 * 67.0) % rect.height());
        let c = if scene == 1 {
            alpha(C::WHITE, 120)
        } else {
            alpha(colors[i % 3], 100)
        };
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(x, y), egui::vec2(4.0, 6.0)),
            if scene == 1 { 3.0 } else { 0.0 },
            c,
        );
    }
    let base = rect.bottom();
    for i in 0..25 {
        let x = rect.left() + i as f32 * rect.width() / 25.0;
        let h = 30.0 + ((i * 37) % 55) as f32;
        pt.rect_filled(
            Rect::from_min_size(
                Pos2::new(x, base - h),
                egui::vec2(rect.width() / 25.0 + 1.0, h),
            ),
            0.0,
            alpha(C::BLACK, 85),
        );
    }
    for (f, w, h, c) in [
        (0.33, 28.0, 32.0, colors[2]),
        (0.38, 30.0, 22.0, colors[0]),
        (0.75, 40.0, 30.0, colors[0]),
        (0.81, 26.0, 18.0, colors[2]),
    ] {
        let x = rect.left() + rect.width() * f;
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(x, base - h), egui::vec2(w, h)),
            0.0,
            c,
        );
        pt.rect_filled(
            Rect::from_min_size(Pos2::new(x + w * 0.4, base - h), egui::vec2(6.0, h)),
            0.0,
            colors[1],
        );
    }
}
