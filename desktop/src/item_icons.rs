//! Lazy, offline inventory icons from a local Java client or an optional resource pack.
//! Only read archive entries in memory. Never load code or follow URLs from a server.
use eframe::egui;
use image::{imageops, Rgba, RgbaImage};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::PathBuf;
use std::sync::mpsc::{self, SyncSender};
use std::time::Duration;
use zip::ZipArchive;

type Request = (egui::Context, String);
const CACHE_SIZE: usize = 512;

#[derive(Default, Clone)]
struct Cache {
    sender: Option<SyncSender<Request>>,
    // Cache misses, too, so missing assets don't trigger disk I/O on every repaint.
    entries: HashMap<String, Option<egui::TextureHandle>>,
}

fn cache_id() -> egui::Id {
    egui::Id::new("inventory-item-textures")
}

pub fn texture(
    ctx: &egui::Context,
    name: &str,
    model: Option<&str>,
) -> Option<egui::TextureHandle> {
    let lookup = |key: &str| {
        resource(key)?;
        let key = key.strip_prefix("minecraft:").unwrap_or(key);
        ctx.data_mut(|data| {
            let cache = data.get_temp_mut_or_default::<Cache>(cache_id());
            if let Some(texture) = cache.entries.get(key) {
                return texture.clone();
            }
            let sender = cache.sender.get_or_insert_with(start_loader);
            if sender.try_send((ctx.clone(), key.to_owned())).is_ok() {
                if cache.entries.len() >= CACHE_SIZE {
                    cache.entries.clear();
                }
                cache.entries.insert(key.to_owned(), None);
            }
            None
        })
    };
    model.and_then(lookup).or_else(|| lookup(name))
}

fn start_loader() -> SyncSender<Request> {
    let (sender, receiver) = mpsc::sync_channel::<Request>(256);
    std::thread::spawn(move || {
        // Release the ZIP directory and file handles after a burst of new items.
        while let Ok(mut request) = receiver.recv() {
            let mut packs = Packs::discover();
            loop {
                let (ctx, key) = request;
                if let Some(pixels) = packs.icon(&key) {
                    let size = [pixels.width() as usize, pixels.height() as usize];
                    let image = egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_raw());
                    let handle = ctx.load_texture(
                        format!("item/{key}"),
                        image,
                        egui::TextureOptions::NEAREST,
                    );
                    ctx.data_mut(|data| {
                        let cache = data.get_temp_mut_or_default::<Cache>(cache_id());
                        if let Some(slot) = cache.entries.get_mut(&key) {
                            *slot = Some(handle);
                        }
                    });
                    ctx.request_repaint();
                }
                drop(ctx);
                match receiver.recv_timeout(Duration::from_secs(15)) {
                    Ok(next) => request = next,
                    Err(_) => break,
                }
            }
        }
    });
    sender
}

// Identifier paths only. In particular, never look up an item's display name.
fn resource(id: &str) -> Option<(&str, &str)> {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let valid = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
    };
    (id.len() <= 128 && valid(ns) && path.split('/').all(valid)).then_some((ns, path))
}

struct Packs<R: Read + Seek>(Vec<ZipArchive<R>>);

impl Packs<BufReader<File>> {
    fn discover() -> Self {
        let open = |path: PathBuf| ZipArchive::new(BufReader::new(File::open(path).ok()?)).ok();
        let mut packs = Vec::new();
        if let Some(pack) = std::env::current_exe()
            .ok()
            .and_then(|exe| open(exe.with_file_name("DisIsCraft-items.zip")))
        {
            packs.push(pack);
        }
        let minecraft = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .map(|home| home.join(".minecraft/versions"));
        if let Some(dirs) = minecraft.and_then(|path| fs::read_dir(path).ok()) {
            let mut jars = Vec::new();
            for dir in dirs.flatten() {
                let mut name = dir.file_name();
                let preferred = name.to_string_lossy().contains(disiscraft::version::GAME);
                name.push(".jar");
                let path = dir.path().join(name);
                if let Ok(modified) = path.metadata().and_then(|m| m.modified()) {
                    jars.push((preferred, modified, path));
                }
            }
            jars.sort_unstable_by(|a, b| b.cmp(a));
            // Skip mod-loader stubs with no game textures.
            if let Some(client) =
                jars.into_iter()
                    .filter_map(|(_, _, path)| open(path))
                    .find(|jar| {
                        jar.index_for_name("assets/minecraft/textures/item/diamond.png")
                            .is_some()
                    })
            {
                packs.push(client);
            }
        }
        Self(packs)
    }
}

impl<R: Read + Seek> Packs<R> {
    fn read(&mut self, path: &str, limit: u64) -> Option<Vec<u8>> {
        self.0.iter_mut().find_map(|pack| {
            let entry = pack.by_name(path).ok()?;
            if entry.size() > limit {
                return None;
            }
            let mut bytes = Vec::new();
            entry.take(limit + 1).read_to_end(&mut bytes).ok()?;
            (bytes.len() <= limit as usize).then_some(bytes)
        })
    }

    fn decode(&mut self, id: &str) -> Option<RgbaImage> {
        let (ns, path) = resource(id)?;
        let bytes = self.read(&format!("assets/{ns}/textures/{path}.png"), 2 * 1024 * 1024)?;
        let mut reader =
            image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(512);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(16 * 1024 * 1024);
        reader.limits(limits);
        Some(reader.decode().ok()?.into_rgba8())
    }

    fn png(&mut self, id: &str) -> Option<RgbaImage> {
        let image = self.decode(id)?;
        // Animated textures are strips of frames. Keep just the first square.
        let side = image.width().min(image.height());
        let frame = imageops::crop_imm(&image, 0, 0, side, side);
        Some(if side > 64 {
            imageops::resize(&*frame, 64, 64, imageops::FilterType::Nearest)
        } else {
            frame.to_image()
        })
    }

    fn json(&mut self, ns: &str, path: &str) -> Option<Value> {
        serde_json::from_slice(&self.read(&format!("assets/{ns}/{path}.json"), 128 * 1024)?).ok()
    }

    fn icon(&mut self, key: &str) -> Option<RgbaImage> {
        let (ns, name) = resource(key)?;
        let name = name.strip_prefix("item/").unwrap_or(name);
        let definition = self.json(ns, &format!("items/{name}")).unwrap_or_default();
        let model = &definition["model"];
        let model = model
            .get("fallback")
            .or_else(|| model.get("on_false"))
            .unwrap_or(model);
        let tint_color = model.pointer("/tints/0/default").and_then(Value::as_i64);
        if tint_color.is_none() {
            if let Some(sprite) = self.png(&format!("{ns}:item/{name}")) {
                return Some(sprite);
            }
        }
        if ns == "minecraft" {
            let special = match name {
                "compass" | "recovery_compass" => self.png(&format!("item/{name}_16")),
                "clock" => self.png("item/clock_00"),
                "shield" => self.shield(),
                "chest" => self.chest("normal"),
                "trapped_chest" => self.chest("trapped"),
                "ender_chest" => self.chest("ender"),
                "player_head" => self.head("player/wide/steve"),
                "dragon_head" => self.head("enderdragon/dragon"),
                _ if name.ends_with("copper_golem_statue") => {
                    let texture = model
                        .pointer("/model/texture")
                        .and_then(Value::as_str)
                        .and_then(resource)
                        .and_then(|(_, path)| path.strip_prefix("textures/"))
                        .and_then(|path| path.strip_suffix(".png"));
                    texture.and_then(|path| self.golem(path))
                }
                "zombie_head" => self.head("zombie/zombie"),
                "creeper_head" => self.head("creeper/creeper"),
                "skeleton_skull" => self.head("skeleton/skeleton"),
                "wither_skeleton_skull" => self.head("skeleton/wither_skeleton"),
                "piglin_head" => self.head("piglin/piglin"),
                _ if name.ends_with("_bed") => self.bed(name),
                _ if name.ends_with("_banner") => self.banner(name),
                _ if name.ends_with("_chest") => model
                    .pointer("/model/texture")
                    .and_then(Value::as_str)
                    .and_then(resource)
                    .and_then(|(_, variant)| self.chest(variant)),
                _ => None,
            };
            if special.is_some() {
                return special;
            }
        }
        // Some sprites (e.g. torch and crossbow) have a different texture name.
        let model = model
            .get("model")
            .filter(|v| v.is_string())
            .or_else(|| model.get("base"))
            .and_then(Value::as_str)
            .and_then(resource);
        let (model_ns, path) = model.unwrap_or((ns, name));
        let item = path.strip_prefix("item/").unwrap_or(name);
        if let Some(json) = self.json(model_ns, &format!("models/item/{item}")) {
            if let Some(texture) = json.pointer("/textures/layer0").and_then(Value::as_str) {
                if let Some(mut sprite) = self.png(texture) {
                    if let Some(color) = tint_color {
                        let [_, r, g, b] = (color as u32).to_be_bytes();
                        tint(&mut sprite, [r, g, b]);
                    }
                    if let Some(layer) = json
                        .pointer("/textures/layer1")
                        .and_then(Value::as_str)
                        .and_then(|layer| self.png(layer))
                    {
                        let size = sprite.width();
                        let overlay =
                            imageops::resize(&layer, size, size, imageops::FilterType::Nearest);
                        imageops::overlay(&mut sprite, &overlay, 0, 0);
                    }
                    return Some(sprite);
                }
            }
            if let Some((ns, block)) = json["parent"].as_str().and_then(resource) {
                if let Some(block) = block.strip_prefix("block/") {
                    return self.block(ns, block);
                }
            }
        }
        if tint_color.is_some() {
            if let Some(sprite) = self.png(&format!("{ns}:item/{name}")) {
                return Some(sprite);
            }
        }
        self.block(model_ns, path.strip_prefix("block/").unwrap_or(item))
    }

    fn block(&mut self, ns: &str, name: &str) -> Option<RgbaImage> {
        let model = self
            .json(ns, &format!("models/block/{name}"))
            .unwrap_or(Value::Null);
        let textures = &model["textures"];
        let mut face = |keys: &[&str]| keys.iter().find_map(|k| self.png(textures[*k].as_str()?));
        if let Some(flat) = face(&["cross", "plant", "torch", "crop", "flower"]) {
            return Some(flat);
        }
        let top = face(&["top", "up", "end"]);
        let side = face(&[
            "side", "all", "east", "texture", "particle", "bottom", "wall", "wool",
        ])
        .or_else(|| self.png(&format!("{ns}:block/{name}")))
        .or_else(|| top.clone());
        let Some(side) = side else {
            // A variant may only define the moving parts, leaving all faces to its parent.
            let (parent_ns, parent) = resource(model["parent"].as_str()?)?;
            let parent = parent.strip_prefix("block/")?;
            return self.png(&format!("{parent_ns}:block/{parent}_top"));
        };
        let front = ["front", "north"]
            .iter()
            .find_map(|k| self.png(textures[*k].as_str()?));
        let mut top = top.unwrap_or_else(|| side.clone());
        if name == "grass_block" || name.ends_with("_leaves") {
            tint(&mut top, [145, 189, 89]);
        }
        let mut side = side;
        if name.ends_with("_leaves") {
            tint(&mut side, [118, 166, 70]);
        }
        let height = if name.ends_with("_carpet") {
            0.07
        } else if name.ends_with("_slab") {
            0.5
        } else {
            1.0
        };
        Some(block_icon(
            &top,
            front.as_ref().unwrap_or(&side),
            &side,
            height,
        ))
    }

    fn bed(&mut self, name: &str) -> Option<RgbaImage> {
        let mut icon = RgbaImage::new(32, 32);
        for (part, y) in [("head", 0), ("foot", 16)] {
            let top = self.png(&format!("block/{name}_{part}_up"))?;
            let tile = imageops::resize(&top, 16, 16, imageops::FilterType::Nearest);
            imageops::replace(&mut icon, &tile, 8, y);
        }
        Some(icon)
    }

    fn banner(&mut self, name: &str) -> Option<RgbaImage> {
        let wool = self.png(&format!("block/{}_wool", name.strip_suffix("_banner")?))?;
        let atlas = self
            .png("entity/banner/banner_base")
            .or_else(|| self.png("entity/banner_base"))?;
        if atlas.width() < 41 {
            return None;
        }
        let mut cloth = imageops::crop_imm(&atlas, 1, 1, 20, 40).to_image();
        let average = imageops::resize(&wool, 1, 1, imageops::FilterType::Triangle);
        let [r, g, b, _] = average.get_pixel(0, 0).0;
        tint(&mut cloth, [r, g, b]);
        let mut icon = RgbaImage::new(40, 40);
        imageops::replace(&mut icon, &cloth, 10, 0);
        Some(icon)
    }

    fn golem(&mut self, texture: &str) -> Option<RgbaImage> {
        let atlas = self.png(texture)?;
        if atlas.width() < 36 {
            return None;
        }
        let mut icon = RgbaImage::new(20, 20);
        let mut part = |u, v, w, h, x, y| {
            imageops::replace(&mut icon, &*imageops::crop_imm(&atlas, u, v, w, h), x, y)
        };
        part(10, 10, 8, 5, 6, 2);
        part(6, 21, 8, 6, 6, 7);
        for x in [6, 10] {
            part(4, 31, 4, 5, x, 13);
        }
        for x in [3, 14] {
            part(3, 31, 3, 5, x, 7);
        }
        Some(icon)
    }

    fn head(&mut self, skin: &str) -> Option<RgbaImage> {
        let mut atlas = self.decode(&format!("entity/{skin}"))?;
        let (u, v, size) = if skin == "enderdragon/dragon" {
            if let Some(eyes) = self.decode("entity/enderdragon/dragon_eyes") {
                imageops::overlay(&mut atlas, &eyes, 0, 0);
            }
            (128, 46, 16)
        } else {
            (8, 8, 8)
        };
        if atlas.width() < u + size * 2 || atlas.height() < v + size {
            return None;
        }
        let face = |x, y| imageops::crop_imm(&atlas, x, y, size, size).to_image();
        Some(block_icon(
            &face(u, v - size),
            &face(u, v),
            &face(u + size, v),
            1.0,
        ))
    }

    fn shield(&mut self) -> Option<RgbaImage> {
        let atlas = self
            .png("entity/shield/shield_base_nopattern")
            .or_else(|| self.png("entity/shield_base_nopattern"))?;
        if atlas.width() < 23 {
            return None;
        }
        let mut icon = RgbaImage::new(22, 22);
        imageops::replace(&mut icon, &*imageops::crop_imm(&atlas, 1, 1, 12, 22), 5, 0);
        Some(icon)
    }

    fn chest(&mut self, variant: &str) -> Option<RgbaImage> {
        let atlas = self.png(&format!("entity/chest/{variant}"))?;
        if atlas.width() < 43 {
            return None;
        }
        // Lid, body and lock occupy separate, upside-down regions of the entity texture.
        let part = |x, y, w, h| imageops::flip_vertical(&*imageops::crop_imm(&atlas, x, y, w, h));
        let mut side = RgbaImage::new(14, 14);
        imageops::replace(&mut side, &part(14, 14, 14, 5), 0, 0);
        imageops::replace(&mut side, &part(14, 33, 14, 9), 0, 5);
        let mut front = side.clone();
        imageops::overlay(&mut front, &part(1, 1, 2, 4), 6, 3);
        Some(block_icon(&part(28, 0, 14, 14), &front, &side, 1.0))
    }
}

fn tint(image: &mut RgbaImage, color: [u8; 3]) {
    for pixel in image.pixels_mut() {
        for (channel, scale) in pixel.0.iter_mut().zip(color) {
            *channel = (*channel as u16 * scale as u16 / 255) as u8;
        }
    }
}

// Project three faces once when loading, then paint the result just like any other sprite.
fn block_icon(top: &RgbaImage, front: &RgbaImage, side: &RgbaImage, height: f32) -> RgbaImage {
    RgbaImage::from_fn(64, 64, |i, j| {
        let x = (i as f32 + 0.5) / 32.0 - 1.0;
        let y = (j as f32 + 0.5) / 32.0 - (1.0 - height) / 2.0;
        let slope = x.abs() / 2.0;
        if y < slope || y >= 1.0 + height - slope {
            return Rgba([0; 4]);
        }
        let (face, u, v, shade) = if y < 1.0 - slope {
            (top, y + x / 2.0, y - x / 2.0, 1.0)
        } else if x < 0.0 {
            (front, x + 1.0, y - 1.0 + slope, 0.84)
        } else {
            (side, x, y - 1.0 + slope, 0.65)
        };
        let mut pixel = *face.get_pixel(
            (u * face.width() as f32) as u32,
            (v * face.height() as f32) as u32,
        );
        for c in &mut pixel.0[..3] {
            *c = (*c as f32 * shade) as u8;
        }
        pixel
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn archive(files: &[(&str, &[u8])]) -> ZipArchive<Cursor<Vec<u8>>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, bytes) in files {
            zip.start_file(
                format!("assets/{path}"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(bytes).unwrap();
        }
        ZipArchive::new(zip.finish().unwrap()).unwrap()
    }

    fn png(image: RgbaImage) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn explicit_model_wins_and_missing_models_use_the_base_item() {
        let ctx = egui::Context::default();
        let handle = |name| {
            ctx.load_texture(
                name,
                egui::ColorImage::example(),
                egui::TextureOptions::NEAREST,
            )
        };
        let book = handle("book");
        let menu = handle("lobby:menu");
        ctx.data_mut(|data| {
            let cache = data.get_temp_mut_or_default::<Cache>(cache_id());
            cache.entries.insert("book".into(), Some(book.clone()));
            cache
                .entries
                .insert("lobby:menu".into(), Some(menu.clone()));
            cache.entries.insert("lobby:missing".into(), None);
        });
        assert_eq!(
            texture(&ctx, "minecraft:book", Some("lobby:menu"))
                .unwrap()
                .id(),
            menu.id()
        );
        assert_eq!(
            texture(&ctx, "book", Some("lobby:missing")).unwrap().id(),
            book.id()
        );
        assert_eq!(
            texture(&ctx, "book", Some("../menu")).unwrap().id(),
            book.id()
        );
    }

    #[test]
    fn pack_overrides_client_and_resolves_model_textures_and_first_frame() {
        let red = Rgba([255, 0, 0, 255]);
        let blue = Rgba([0, 0, 255, 255]);
        let sheet = png(RgbaImage::from_fn(
            16,
            32,
            |_, y| if y < 16 { red } else { blue },
        ));
        let still = png(RgbaImage::from_pixel(16, 16, blue));
        let mut packs = Packs(vec![
            archive(&[
                ("minecraft/textures/item/apple.png", &sheet),
                (
                    "lobby/items/menu.json",
                    br#"{"model":{"model":"lobby:item/panel"}}"#,
                ),
                (
                    "lobby/models/item/panel.json",
                    br#"{"textures":{"layer0":"lobby:item/gui/icon"}}"#,
                ),
                ("lobby/textures/item/gui/icon.png", &sheet),
            ]),
            archive(&[
                ("minecraft/textures/item/apple.png", &still),
                ("minecraft/textures/item/book.png", &still),
            ]),
        ]);
        for name in ["apple", "minecraft:apple", "lobby:menu"] {
            let icon = packs.icon(name).unwrap();
            assert_eq!(icon.dimensions(), (16, 16));
            assert!(icon.pixels().all(|p| *p == red));
        }
        assert_eq!(packs.icon("book").unwrap().get_pixel(0, 0), &blue);
    }

    #[test]
    fn cube_uses_separate_top_and_side_textures_and_transparent_corners() {
        let top = png(RgbaImage::from_pixel(16, 16, Rgba([255, 0, 0, 255])));
        let side = png(RgbaImage::from_pixel(16, 16, Rgba([0, 0, 255, 255])));
        let mut packs = Packs(vec![archive(&[
            (
                "minecraft/models/block/log.json",
                br#"{"textures":{"side":"block/log","end":"minecraft:block/cut"}}"#,
            ),
            ("minecraft/textures/block/log.png", &side),
            ("minecraft/textures/block/cut.png", &top),
        ])]);
        let icon = packs.icon("log").unwrap();
        assert_eq!(icon.dimensions(), (64, 64));
        assert_eq!(icon.get_pixel(0, 0)[3], 0);
        assert_eq!(icon.get_pixel(32, 12)[0], 255);
        assert!(icon.get_pixel(12, 40)[2] > icon.get_pixel(52, 40)[2]);
    }

    #[test]
    fn missing_oversized_corrupt_and_invalid_inputs_fall_back_to_text() {
        let huge = png(RgbaImage::new(513, 1));
        let mut packs = Packs(vec![archive(&[
            ("minecraft/textures/item/oversize.png", &huge),
            ("minecraft/textures/item/corrupt.png", b"bad data"),
        ])]);
        for invalid in [
            "../stone",
            "minecraft:../foo",
            "a:b:c",
            "a:/x",
            "https://example.com",
            "บัญชี",
        ] {
            assert!(resource(invalid).is_none());
        }
        for name in ["absent", "corrupt", "oversize"] {
            assert!(packs.icon(name).is_none());
        }
        assert!(Packs::<Cursor<Vec<u8>>>(vec![]).icon("stone").is_none());
    }

    #[test]
    #[ignore = "requires a local Java client with modern item definitions"]
    fn installed_icons_coverage() {
        let mut packs = Packs::discover();
        let ids: Vec<_> = packs
            .0
            .last()
            .expect("game archive")
            .file_names()
            .flatten()
            .filter_map(|name| {
                Some(
                    name.strip_prefix("assets/minecraft/items/")?
                        .strip_suffix(".json")?
                        .to_string(),
                )
            })
            .filter(|name| name != "air")
            .collect();
        assert!(!ids.is_empty());
        let mut missing = Vec::new();
        for id in &ids {
            match packs.icon(id) {
                Some(icon) if icon.pixels().any(|p| p[3] > 0) => {
                    assert!(icon.width() <= 64 && icon.height() <= 64);
                }
                _ => missing.push(id.as_str()),
            }
        }
        println!(
            "Loaded {}/{} icons. Missing {:?}",
            ids.len() - missing.len(),
            ids.len(),
            missing
        );
        for id in [
            "compass",
            "chest",
            "diamond",
            "book",
            "shield",
            "stone",
            "torch",
            "diamond_pickaxe",
            "grass_block",
        ] {
            assert!(
                ids.iter().any(|name| name == id) && !missing.contains(&id),
                "{id}"
            );
        }
    }
}
