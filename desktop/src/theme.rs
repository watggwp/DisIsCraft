use eframe::egui::{self, Color32 as C, Rect, RichText, Stroke, Ui, Vec2};

pub const DEFAULT_BG: [u8; 3] = [12, 18, 29];
pub const DEFAULT_ACCENT: [u8; 3] = [99, 232, 193];

pub const LEGACY_BG: [u8; 3] = [15, 22, 32];
pub const LEGACY_ACCENT: [u8; 3] = [135, 234, 186];

pub const SCENES: [&str; 6] = [
    "เรียบ",
    "คริสต์มาส",
    "ปีใหม่",
    "Sunset City",
    "Walking Street",
    "หุบเขาสน",
];
pub const WEATHER: [&str; 6] = ["ฟ้าโปร่ง", "หิมะ", "ฝน", "แดด", "ใบไม้ร่วง", "ซากุระ"];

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
        name: "Pine",
        subtitle: "กรมท่าและมิ้นต์",
        bg: DEFAULT_BG,
        accent: DEFAULT_ACCENT,
        scene: 5,
        weather: 0,
    },
    ThemePreset {
        name: "Cloud",
        subtitle: "พื้นสว่างและเขียวสน",
        bg: [239, 244, 248],
        accent: [12, 107, 102],
        scene: 5,
        weather: 0,
    },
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

const BODY: f32 = 14.;
const RADIUS: u8 = 8;
const SPACING: Vec2 = Vec2::new(10., 8.);
const MIN_CONTRAST: f32 = 4.5;

fn luminance(c: C) -> f32 {
    let linear = |byte: u8| {
        let v = byte as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}

fn ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn adjust(color: C, target: C, valid: impl Fn(f32) -> bool) -> C {
    if valid(luminance(color)) {
        return color;
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..9 {
        let mid = (lo + hi) * 0.5;
        if valid(luminance(mix(color, target, mid))) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix(color, target, hi)
}

fn ink(color: C, bg: f32) -> C {
    let target = if bg > 0.179 { C::BLACK } else { C::WHITE };
    adjust(color, target, |v| ratio(v, bg) >= MIN_CONTRAST)
}

impl Palette {
    pub fn from_rgb(bg: [u8; 3], accent: [u8; 3]) -> Self {
        let canvas = C::from_rgb(bg[0], bg[1], bg[2]);
        let accent = C::from_rgb(accent[0], accent[1], accent[2]);
        let light_bg = luminance(canvas) > 0.179;
        // Leave room for hover/selection tints. Never rewrite stored custom RGB.
        let canvas = if light_bg {
            adjust(canvas, C::WHITE, |v| v >= 0.28)
        } else {
            adjust(canvas, C::BLACK, |v| v <= 0.045)
        };
        let (sidebar, surface, surface_alt, input_bg, border, border_soft, text, muted) =
            if light_bg {
                (
                    mix(canvas, C::WHITE, 0.54),
                    mix(canvas, C::WHITE, 0.94),
                    mix(canvas, C::WHITE, 0.30),
                    C::WHITE,
                    mix(canvas, C::BLACK, 0.18),
                    mix(canvas, C::BLACK, 0.10),
                    C::from_rgb(18, 24, 38),
                    C::from_rgb(88, 98, 120),
                )
            } else {
                (
                    mix(canvas, C::WHITE, 0.018),
                    mix(canvas, C::WHITE, 0.044),
                    mix(canvas, C::WHITE, 0.078),
                    mix(canvas, C::BLACK, 0.08),
                    mix(canvas, C::WHITE, 0.165),
                    mix(canvas, C::WHITE, 0.095),
                    C::from_rgb(238, 246, 246),
                    C::from_rgb(159, 175, 197),
                )
            };
        // Bound hover, active and danger fills using the most extreme possible tint.
        // This is independent of the adjusted accent, including RGB byte rounding.
        let tint = if light_bg { C::BLACK } else { C::WHITE };
        let edge = [
            canvas,
            sidebar,
            surface,
            input_bg,
            surface_alt,
            mix(surface, tint, 0.14),
            mix(surface_alt, tint, 0.12),
        ]
        .into_iter()
        .map(luminance)
        .reduce(if light_bg { f32::min } else { f32::max })
        .unwrap();
        let readable = |color| ink(color, edge);
        let accent = readable(accent);
        let accent_soft = mix(surface, accent, 0.14);
        let accent_ink = if light_bg {
            C::WHITE
        } else {
            ink(C::from_rgb(8, 22, 22), luminance(accent))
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
            violet: readable(if light_bg {
                C::from_rgb(97, 59, 177)
            } else {
                C::from_rgb(188, 160, 255)
            }),
            mint: readable(if light_bg {
                C::from_rgb(6, 115, 83)
            } else {
                C::from_rgb(86, 226, 171)
            }),
            gold: readable(if light_bg {
                C::from_rgb(148, 83, 12)
            } else {
                C::from_rgb(255, 195, 102)
            }),
            coral: readable(if light_bg {
                C::from_rgb(180, 44, 67)
            } else {
                C::from_rgb(255, 134, 146)
            }),
            sky: readable(if light_bg {
                C::from_rgb(18, 95, 153)
            } else {
                C::from_rgb(116, 186, 255)
            }),
            text: readable(text),
            muted: readable(muted),
        }
    }
}

pub fn apply_visuals(ctx: &egui::Context, p: &Palette) {
    let touch = crate::mobile::remote(ctx) && ctx.screen_rect().width() < 810.;
    ctx.style_mut(|s| {
        s.spacing.item_spacing = SPACING;
        s.spacing.icon_width = 17.0;
        s.spacing.icon_spacing = 7.0;
        s.visuals.hyperlink_color = p.sky;
        s.visuals.window_stroke = Stroke::new(1.0_f32, p.border);
        s.visuals.window_corner_radius = 12.into();
        s.visuals.popup_shadow.color = C::from_black_alpha(68);
        s.visuals.text_cursor.stroke = Stroke::new(2.0_f32, p.accent);
        for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
            if let Some(font) = s.text_styles.get_mut(&style) {
                font.size = BODY;
            }
        }
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = if touch { 44.0 } else { 34.0 };
        s.visuals.dark_mode = luminance(p.canvas) < 0.179;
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
        s.visuals.widgets.noninteractive.corner_radius = RADIUS.into();

        s.visuals.widgets.inactive.bg_fill = p.surface_alt;
        s.visuals.widgets.inactive.weak_bg_fill = p.surface_alt;
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        s.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.inactive.corner_radius = RADIUS.into();

        s.visuals.widgets.hovered.bg_fill = mix(p.surface_alt, p.accent, 0.08);
        s.visuals.widgets.hovered.weak_bg_fill = mix(p.surface_alt, p.accent, 0.08);
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
        s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.hovered.corner_radius = RADIUS.into();

        s.visuals.widgets.active.bg_fill = mix(p.surface_alt, p.accent, 0.12);
        s.visuals.widgets.active.weak_bg_fill = mix(p.surface_alt, p.accent, 0.12);
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.accent);
        s.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.visuals.widgets.active.corner_radius = RADIUS.into();
    });
}

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border_soft))
        .corner_radius(14)
        .inner_margin(16)
}

pub fn inner_card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(mix(p.surface, p.surface_alt, 0.55))
        .stroke(Stroke::new(1.0_f32, p.border_soft))
        .corner_radius(11)
        .inner_margin(12)
}

pub fn pill(ui: &mut Ui, text: impl Into<String>, fg: C, bg: C, border: Option<C>) {
    let fg = ink(fg, luminance(bg));
    // Reserve the whole badge before wrapping a horizontal row.
    let galley = ui.painter().layout(
        text.into(),
        egui::FontId::proportional(12.),
        fg,
        (ui.max_rect().width() - 18.).max(40.),
    );
    let (rect, _) =
        ui.allocate_exact_size(galley.size() + egui::vec2(18., 9.), egui::Sense::hover());
    ui.painter().rect_filled(rect, 8, bg);
    if let Some(color) = border {
        ui.painter().rect_stroke(
            rect,
            8,
            Stroke::new(1.0_f32, color),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
}

pub fn status_dot(ui: &mut Ui, color: C, pulse: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    if pulse && ui.style().animation_time > 0. {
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
            .fill(mix(p.surface, p.coral, 0.08))
            .stroke(Stroke::new(1.0_f32, mix(p.border_soft, p.coral, 0.26)))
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
    paint_icon(ui.painter(), rect, icon, color);
}

pub fn paint_icon(pt: &egui::Painter, rect: Rect, icon: NavIcon, color: C) {
    let size = rect.width();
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
            let points = [
                (0.18, -1.0),
                (-0.78, 0.15),
                (-0.12, 0.15),
                (-0.24, 1.0),
                (0.82, -0.18),
                (0.14, -0.18),
            ];
            pt.add(egui::Shape::closed_line(
                points
                    .into_iter()
                    .map(|(x, y)| c + egui::vec2(x * r, y * r))
                    .collect(),
                st,
            ));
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
            pt.rect_stroke(
                Rect::from_center_size(c + egui::vec2(0., r * 0.2), Vec2::new(r * 1.7, r * 1.35)),
                1,
                st,
                egui::StrokeKind::Inside,
            );
            pt.rect_stroke(
                Rect::from_center_size(c - egui::vec2(0., r * 0.62), Vec2::new(r * 2., r * 0.62)),
                1,
                st,
                egui::StrokeKind::Inside,
            );
            pt.line_segment(
                [c + egui::vec2(-r * 0.22, 0.), c + egui::vec2(r * 0.22, 0.)],
                st,
            );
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

/// Show related panels side by side when each has enough room for its controls.
pub fn pair<T>(
    ui: &mut Ui,
    state: &mut T,
    first: impl FnOnce(&mut T, &mut Ui),
    second: impl FnOnce(&mut T, &mut Ui),
) {
    if ui.available_width() >= 800. {
        ui.columns(2, |cols| {
            first(state, &mut cols[0]);
            second(state, &mut cols[1]);
        });
    } else {
        first(state, ui);
        second(state, ui);
    }
}

pub fn section(ui: &mut Ui, icon: NavIcon, title: &str, p: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 23.0;
        ui.spacing_mut().item_spacing.x = 7.0;
        draw_icon(ui, icon, p.accent, 20.0);
        ui.add(egui::Label::new(RichText::new(title).size(16.0).strong()).wrap());
    });
}

pub fn hint(ui: &mut Ui, text: impl Into<String>, p: &Palette) {
    ui.add(egui::Label::new(RichText::new(text).color(p.muted).size(13.0)).wrap());
}

pub fn chip(ui: &mut Ui, selected: bool, label: &str, p: &Palette) -> egui::Response {
    let tint = if selected { p.accent } else { p.muted };
    ui.add(
        egui::Button::new(RichText::new(label).color(tint))
            .fill(if selected { p.accent_soft } else { p.surface })
            .stroke(Stroke::new(
                1.0_f32,
                if selected {
                    mix(p.border, tint, 0.55)
                } else {
                    p.border_soft
                },
            )),
    )
}

pub fn search(ui: &mut Ui, value: &mut String, placeholder: &str, width: f32, p: &Palette) {
    let rect = ui
        .add(
            egui::TextEdit::singleline(value)
                .hint_text(RichText::new(placeholder).color(p.muted))
                .margin(egui::Margin {
                    left: 33,
                    right: 9,
                    top: 7,
                    bottom: 7,
                })
                .desired_width((width - 43.).max(60.)),
        )
        .rect;
    let center = rect.left_center() - egui::vec2(17., 1.);
    let stroke = Stroke::new(1.6_f32, p.muted);
    ui.painter().circle_stroke(center, 5., stroke);
    ui.painter().line_segment(
        [center + Vec2::splat(3.5), center + Vec2::splat(7.)],
        stroke,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wcag_text_on_presets_and_custom_surfaces() {
        assert!((ratio(luminance(C::WHITE), luminance(C::BLACK)) - 21.).abs() < 0.0001);
        let check = |bg, accent| {
            let p = Palette::from_rgb(bg, accent);
            let verify = |fg, b| {
                let r = ratio(luminance(fg), luminance(b));
                assert!(r >= 4.5, "{bg:?} {accent:?} {fg:?} on {b:?} = {r}");
            };
            for surface in [
                p.canvas,
                p.surface,
                p.surface_alt,
                p.sidebar,
                p.input_bg,
                p.accent_soft,
                mix(p.surface_alt, p.accent, 0.08),
                mix(p.surface_alt, p.accent, 0.12),
                mix(p.surface, p.coral, 0.08),
            ] {
                for fg in [
                    p.text, p.muted, p.accent, p.sky, p.mint, p.gold, p.coral, p.violet,
                ] {
                    verify(fg, surface);
                }
            }
            verify(p.accent_ink, p.accent);
        };
        for preset in PRESETS {
            check(preset.bg, preset.accent);
        }
        for gray in 0..=255 {
            for accent in [DEFAULT_ACCENT, [gray; 3], [0; 3], [255; 3], [255, 0, 0]] {
                check([gray; 3], accent);
            }
        }
    }
}
