//! Wire format for the egui renderer. A little-endian JSON byte count, padded
//! JSON, RGBA texture patches, then each mesh's packed vertices and u32 indices.
use super::{host_id, StatusCode, Uuid};
use crate::{Dashboard, View};
use eframe::egui::{self, epaint::Primitive, pos2, vec2, Event, Modifiers, TextureId};
use serde::Deserialize;
use serde_json::json;
use std::time::Instant;

#[derive(Deserialize)]
pub(super) struct Input {
    pub seq: u64,
    width: u16,
    height: u16,
    #[serde(default)]
    scale: f32,
    #[serde(default)]
    mods: u8,
    events: Vec<InputEvent>,
    upload: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum InputEvent {
    Move(i16, i16),
    Button(i16, i16, bool, bool, u8),
    Wheel(i16, i16, u8),
    Leave,
    Key(String, bool, u8),
    Text(String),
    Paste(String),
    Copy,
    Cut,
}

fn modifiers(flags: u8) -> Modifiers {
    Modifiers {
        shift: flags & 1 != 0,
        ctrl: flags & 2 != 0,
        command: flags & 2 != 0,
        alt: flags & 4 != 0,
        mac_cmd: false,
    }
}

impl Input {
    pub fn parse(bytes: &[u8]) -> Result<Self, StatusCode> {
        let input: Self = serde_json::from_slice(bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
        let too_long = |event: &InputEvent| match event {
            InputEvent::Key(s, ..) | InputEvent::Text(s) | InputEvent::Paste(s) => {
                s.len() > 32 * 1024
            }
            _ => false,
        };
        if input.width == 0
            || input.height == 0
            || input.width > 4096
            || input.height > 3072
            || input.mods > 7
            || input
                .upload
                .as_ref()
                .is_some_and(|text| text.len() > 5 * 1024 * 1024)
            || input.events.len() > 128
            || !input.scale.is_finite()
            || input.events.iter().any(too_long)
        {
            return Err(StatusCode::BAD_REQUEST);
        }
        Ok(input)
    }
    fn raw(self, time: f64) -> egui::RawInput {
        let size = vec2(
            self.width.clamp(360, 4096) as f32,
            self.height.clamp(320, 3072) as f32,
        );
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(time),
            modifiers: modifiers(self.mods),
            ..Default::default()
        };
        raw.viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(self.scale.clamp(1., 2.));
        for event in self.events {
            raw.events.push(match event {
                InputEvent::Move(x, y) => Event::PointerMoved(pos2(x as f32, y as f32)),
                InputEvent::Button(x, y, right, pressed, flags) => Event::PointerButton {
                    pos: pos2(x as f32, y as f32),
                    button: if right {
                        egui::PointerButton::Secondary
                    } else {
                        egui::PointerButton::Primary
                    },
                    pressed,
                    modifiers: modifiers(flags),
                },
                InputEvent::Wheel(x, y, flags) => Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(x as f32, y as f32),
                    modifiers: modifiers(flags),
                },
                InputEvent::Leave => Event::PointerGone,
                InputEvent::Key(name, pressed, flags) => {
                    let Some(key) = egui::Key::from_name(&name) else {
                        continue;
                    };
                    Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: modifiers(flags),
                    }
                }
                InputEvent::Text(text) => Event::Text(text),
                InputEvent::Paste(text) => Event::Paste(text),
                InputEvent::Copy => Event::Copy,
                InputEvent::Cut => Event::Cut,
            });
        }
        raw
    }
}

pub(super) struct Browser {
    ctx: egui::Context,
    view: View,
    since: Instant,
}
impl Browser {
    pub fn new(host: &egui::Context, id: Uuid) -> Self {
        let ctx = egui::Context::default();
        crate::configure_fonts(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ctx.data_mut(|d| d.insert_temp(host_id(), host.clone()));
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("lan-session"), id));
        Self {
            ctx,
            view: View::default(),
            since: Instant::now(),
        }
    }
    pub fn render(&mut self, app: &mut Dashboard, counts: [usize; 4], mut input: Input) -> Vec<u8> {
        if let Some(text) = input.upload.take() {
            self.view.backup.receive_web_file(&text);
        }
        let raw = input.raw(self.since.elapsed().as_secs_f64());
        // The desktop ticks sessions, schedules and update checks once. Each
        // viewport draws independently, with its own egui state and textures.
        std::mem::swap(&mut self.view, &mut app.view);
        app.poll_status();
        let output = self.ctx.run(raw, |ctx| {
            app.render(ctx, counts);
        });
        std::mem::swap(&mut self.view, &mut app.view);
        let file = self.view.backup.web_file.take();
        encode(&self.ctx, output, file)
    }
}

fn texture_id(id: TextureId) -> u64 {
    match id {
        TextureId::Managed(n) => 2 * n,
        TextureId::User(n) => 2 * n + 1,
    }
}

fn encode(
    ctx: &egui::Context,
    out: egui::FullOutput,
    file: Option<crate::profiles::WebFile>,
) -> Vec<u8> {
    let mut data = Vec::new();
    let mut textures = vec![];
    let mut meshes = vec![];
    for (id, delta) in out.textures_delta.set {
        let [w, h] = delta.image.size();
        let offset = delta
            .pos
            .map(|[x, y]| [x as i32, y as i32])
            .unwrap_or([-1, 0]);
        let nearest = matches!(delta.options.magnification, egui::TextureFilter::Nearest);
        textures.push((texture_id(id), w, h, offset[0], offset[1], nearest));
        data.reserve(w * h * 4);
        match delta.image {
            egui::ImageData::Color(image) => {
                for c in &image.pixels {
                    data.extend(c.to_array())
                }
            }
            egui::ImageData::Font(font) => {
                for c in font.srgba_pixels(None) {
                    data.extend(c.to_array())
                }
            }
        }
    }
    // The loopback browser test clicks the rendered labels at their actual
    // positions. Never serialize free-form text, credentials or metadata in release.
    #[cfg(test)]
    let targets: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|shape| {
            let egui::Shape::Text(t) = &shape.shape else {
                return None;
            };
            let caption = t.galley.text();
            if !matches!(
                caption,
                "ควบคุม"
                    | "กระเป๋า"
                    | "พิมพ์ข้อความหรือคำสั่ง"
                    | "ส่งแชต"
                    | "test-first"
                    | "test-second"
            ) {
                return None;
            }
            let center = t.pos + t.galley.size() * 0.5;
            shape
                .clip_rect
                .contains(center)
                .then_some((caption.to_owned(), center.x, center.y))
        })
        .collect();
    for clipped in ctx.tessellate(out.shapes, out.pixels_per_point) {
        let Primitive::Mesh(mesh) = clipped.primitive else {
            continue;
        };
        let r = clipped.clip_rect;
        meshes.push((
            texture_id(mesh.texture_id),
            r.left(),
            r.top(),
            r.right(),
            r.bottom(),
            mesh.vertices.len(),
            mesh.indices.len(),
        ));
        data.reserve(mesh.vertices.len() * 20 + mesh.indices.len() * 4);
        for v in mesh.vertices {
            for f in [v.pos.x, v.pos.y, v.uv.x, v.uv.y] {
                data.extend(f.to_le_bytes());
            }
            data.extend(v.color.to_array());
        }
        for index in mesh.indices {
            data.extend(index.to_le_bytes());
        }
    }
    let free: Vec<_> = out
        .textures_delta
        .free
        .into_iter()
        .map(texture_id)
        .collect();
    let mut copy = None;
    let mut link = None;
    for cmd in out.platform_output.commands {
        match cmd {
            egui::OutputCommand::CopyText(text) => copy = Some(text),
            egui::OutputCommand::OpenUrl(url) => link = Some(url.url),
            _ => {}
        }
    }
    let cursor = match out.platform_output.cursor_icon {
        egui::CursorIcon::PointingHand => "pointer",
        egui::CursorIcon::Text => "text",
        egui::CursorIcon::Grab => "grab",
        egui::CursorIcon::Grabbing => "grabbing",
        _ => "default",
    };
    let meta = json!({"textures":textures,"meshes":meshes,"free":free,"copy":copy,
        "link":link,"cursor":cursor,"editing":out.platform_output.ime.is_some(),"file":file});
    #[cfg(test)]
    let meta = {
        let mut meta = meta;
        meta["targets"] = json!(targets);
        meta
    };
    let mut packet = vec![0; 4];
    serde_json::to_writer(&mut packet, &meta).unwrap();
    while packet.len() % 4 != 0 {
        packet.push(b' ');
    }
    let length = (packet.len() - 4) as u32;
    packet[..4].copy_from_slice(&length.to_le_bytes());
    packet.extend(data);
    packet
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout_tests::sample, Page, SIDEBAR_SECTIONS};
    fn input(width: u16, events: serde_json::Value) -> Input {
        let bytes =
            serde_json::to_vec(&json!({"seq":1,"width":width,"height":790,"events":events}))
                .unwrap();
        Input::parse(&bytes).unwrap()
    }
    #[test]
    fn browser_uses_all_native_pages_with_independent_navigation() {
        let mut app = sample();
        app.view.page = Page::Mobile;
        app.view.login_cmd = "private draft".into();
        let mut browser = Browser::new(&egui::Context::default(), Uuid::new_v4());
        for width in [360, 1250] {
            for &(page, _, _) in SIDEBAR_SECTIONS.iter().flat_map(|(_, items)| *items) {
                browser.view.page = page;
                browser.view.selected_bot = Some((
                    app.engine.sessions[0].address.clone(),
                    app.engine.sessions[0].player.clone(),
                ));
                let packet = browser.render(&mut app, [2, 2, 0, 0], input(width, json!([])));
                let len = u32::from_le_bytes(packet[..4].try_into().unwrap()) as usize;
                let meta: serde_json::Value = serde_json::from_slice(&packet[4..4 + len]).unwrap();
                let mut offset = 4 + len;
                for patch in meta["textures"].as_array().unwrap() {
                    offset +=
                        (patch[1].as_u64().unwrap() * patch[2].as_u64().unwrap() * 4) as usize;
                }
                for mesh in meta["meshes"].as_array().unwrap() {
                    offset +=
                        (mesh[5].as_u64().unwrap() * 20 + mesh[6].as_u64().unwrap() * 4) as usize;
                }
                assert_eq!(offset, packet.len());
                assert_eq!(app.view.page, Page::Mobile);
                assert!(browser.view.login_cmd.is_empty());
            }
        }
        assert_eq!(app.view.login_cmd, "private draft");
        assert!(crate::mobile::remote(&browser.ctx));
    }
    #[test]
    fn rejects_unbounded_input() {
        for invalid in [
            json!({"width":0,"height":320,"seq":1,"events":[]}),
            json!({"width":4097,"height":320,"seq":1,"events":[]}),
            json!({"width":360,"height":320,"seq":1,"events":vec!["leave";129]}),
            json!({"width":360,"height":320,"seq":1,"events":[{"text":"x".repeat(32769)}]}),
        ] {
            assert!(Input::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
        }
    }

    #[test]
    fn web_never_offers_installation_or_host_controls() {
        let mut app = sample();
        let browser = Browser::new(&egui::Context::default(), Uuid::new_v4());
        for page in [Page::Manual, Page::Maintenance, Page::Version, Page::Mobile] {
            let output = browser.ctx.run(input(810, json!([])).raw(1.), |ctx| {
                app.view.page = page;
                app.render(ctx, [2, 2, 0, 0]);
            });
            let labels = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ");
            match page {
                Page::Maintenance => {
                    assert!(labels.contains("สำรองเป็นไฟล์") && !labels.contains("รวมรหัสผ่านในไฟล์"))
                }
                Page::Manual => assert!(labels.contains("เริ่มที่เลือก")),
                Page::Version => assert!(labels.contains("เครื่องหลักเท่านั้น")),
                Page::Mobile => assert!(
                    !labels.contains("เปิดเว็บ")
                        && !labels.contains("ปิดเว็บ")
                        && !labels.contains("กำหนด IP")
                ),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn browser_maps_thai_text_and_shift_right_click() {
        let raw = input(
            720,
            json!([{"text":"สวัสดี"},{"button":[40,50,true,true,1]},{"wheel":[0,-90,0]}]),
        )
        .raw(1.);
        assert!(matches!(&raw.events[0],Event::Text(s) if s=="สวัสดี"));
        assert!(
            matches!(&raw.events[1],Event::PointerButton{button:egui::PointerButton::Secondary,modifiers,..} if modifiers.shift)
        );
        assert!(matches!(&raw.events[2],Event::MouseWheel{delta,..} if delta.y== -90.));
    }
}
