//! Bounded collision/target cache. We only need solidity, not complete chunks or lighting.
use super::*;
use std::{collections::HashMap, sync::LazyLock};

#[derive(serde::Deserialize)]
struct Geometry {
    empty: Vec<[u32; 2]>,
    entities: Vec<Option<(f64, f64, bool)>>,
}
static GEOMETRY: LazyLock<Vec<Geometry>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("geometry.json")).expect("generated geometry")
});
fn geometry(v: u16) -> &'static Geometry {
    &GEOMETRY[usize::from(v - 763)]
}

fn solid(v: u16, state: u32) -> bool {
    let list = &geometry(v).empty;
    let i = list.partition_point(|[_, end]| *end < state);
    list.get(i).is_none_or(|[start, _]| *start > state)
}

type Section = [u64; 64];
fn palette(v: u16, b: &mut &[u8], blocks: bool) -> io::Result<Section> {
    let bits = bytes(b, 1)?[0] as usize;
    let mut out = [0; 64];
    if bits == 0 {
        let state = take(b)?;
        if v < 770 && take(b)? != 0 {
            return Err(invalid());
        }
        if blocks && solid(v, state) {
            out.fill(u64::MAX);
        }
        return Ok(out);
    }
    if bits > 24 || (blocks && bits < 4) {
        return Err(invalid());
    }
    let mut local = Vec::new();
    if bits <= if blocks { 8 } else { 3 } {
        let n = take(b)? as usize;
        if n == 0 || n > 1 << bits {
            return Err(invalid());
        }
        for _ in 0..n {
            local.push(solid(v, take(b)?));
        }
    }
    let per_word = 64 / bits;
    let count: usize = if blocks { 4096 } else { 64 };
    let words = count.div_ceil(per_word);
    if v < 770 && take(b)? as usize != words {
        return Err(invalid());
    }
    let raw = bytes(b, words * 8)?;
    if blocks {
        for (i, chunk) in raw.chunks_exact(8).enumerate() {
            let word = u64::from_be_bytes(chunk.try_into().map_err(|_| invalid())?);
            for j in 0..per_word {
                let k = i * per_word + j;
                if k >= 4096 {
                    break;
                }
                let index = (word >> (j * bits)) & ((1 << bits) - 1);
                let hit = if local.is_empty() {
                    solid(v, index as u32)
                } else {
                    *local.get(index as usize).ok_or_else(invalid)?
                };
                if hit {
                    out[k / 64] |= 1 << (k % 64);
                }
            }
        }
    }
    Ok(out)
}

struct Column {
    sections: Vec<Section>,
    bottom: i32,
}
impl Column {
    fn cell(&self, [x, y, z]: [i32; 3]) -> Option<(usize, usize)> {
        let section = usize::try_from((y - self.bottom) >> 4).ok()?;
        if section >= self.sections.len() {
            return None;
        }
        Some((
            section,
            ((y & 15) * 256 + (z & 15) * 16 + (x & 15)) as usize,
        ))
    }
    fn decode(v: u16, b: &mut &[u8]) -> io::Result<Self> {
        if v >= 770 {
            let count = take(b)?;
            if count > 64 {
                return Err(invalid());
            }
            for _ in 0..count {
                take(b)?;
                let len = take(b)?;
                bytes(b, len as usize * 8)?;
            }
        } else {
            let root = bytes(b, 1)?[0];
            if v == 763 {
                read_nbt_str(b).ok_or_else(invalid)?;
            }
            read_nbt_payload(root, b, &mut String::new(), 0).ok_or_else(invalid)?;
        }
        let len = take(b)? as usize;
        let mut data = bytes(b, len)?;
        let mut sections = Vec::new();
        while !data.is_empty() {
            if sections.len() >= 64 {
                return Err(invalid());
            }
            bytes(&mut data, 2)?;
            sections.push(palette(v, &mut data, true)?);
            palette(v, &mut data, false)?;
        }
        // Vanilla Overworld spans -64..320, Nether and End start at zero.
        let bottom = if sections.len() == 24 { -64 } else { 0 };
        Ok(Self { sections, bottom })
    }
}

struct Target {
    kind: usize,
    pos: [f64; 3],
}
#[derive(Default)]
pub(super) struct World {
    chunks: HashMap<(i32, i32), Column>,
    targets: HashMap<u32, Target>,
}

pub(super) enum Hit {
    Block([i32; 3], u8, [f32; 3]),
    Entity(u32, bool),
    Air,
}

impl World {
    fn change(&mut self, p: [i32; 3], set: bool) {
        if let Some(column) = self.chunks.get_mut(&(p[0] >> 4, p[2] >> 4)) {
            if let Some((section, i)) = column.cell(p) {
                let word = &mut column.sections[section][i / 64];
                if set {
                    *word |= 1 << (i % 64);
                } else {
                    *word &= !(1 << (i % 64));
                }
            }
        }
    }
    pub(super) fn occupied(&self, p: [i32; 3]) -> Option<bool> {
        let column = self.chunks.get(&(p[0] >> 4, p[2] >> 4))?;
        let (section, i) = column.cell(p)?;
        Some(column.sections[section][i / 64] & (1 << (i % 64)) != 0)
    }

    pub(super) fn packet(&mut self, v: u16, name: &str, mut b: &[u8]) -> io::Result<()> {
        let b = &mut b;
        match name {
            "map_chunk" | "unload_chunk" => {
                let a = i32::from_be_bytes(array(b)?);
                let c = i32::from_be_bytes(array(b)?);
                if name == "unload_chunk" {
                    self.chunks.remove(&if v == 763 { (a, c) } else { (c, a) });
                } else {
                    self.chunks.remove(&(a, c));
                    let column = Column::decode(v, b)?;
                    if self.chunks.len() >= 121 {
                        if let Some(old) = self
                            .chunks
                            .keys()
                            .copied()
                            .max_by_key(|(x, z)| x.abs_diff(a).saturating_add(z.abs_diff(c)))
                        {
                            self.chunks.remove(&old);
                        }
                    }
                    self.chunks.insert((a, c), column);
                }
            }
            "block_change" => {
                let n = i64::from_be_bytes(array(b)?);
                self.change(
                    [
                        (n >> 38) as i32,
                        (n << 52 >> 52) as i32,
                        (n << 26 >> 38) as i32,
                    ],
                    solid(v, take(b)?),
                );
            }
            "multi_block_change" => {
                let n = i64::from_be_bytes(array(b)?);
                let base = [
                    (n >> 42) as i32,
                    (n << 44 >> 44) as i32,
                    (n << 22 >> 42) as i32,
                ];
                let count = take(b)?;
                if count > 4096 {
                    return Err(invalid());
                }
                for _ in 0..count {
                    let record = take(b)?;
                    let offset = record as i32;
                    self.change(
                        [
                            base[0] * 16 + ((offset >> 8) & 15),
                            base[1] * 16 + (offset & 15),
                            base[2] * 16 + ((offset >> 4) & 15),
                        ],
                        solid(v, record >> 12),
                    );
                }
            }
            "spawn_entity" | "entity_teleport" | "sync_entity_position" => {
                let id = take(b)?;
                let kind = if name == "spawn_entity" {
                    bytes(b, 16)?;
                    Some(take(b)? as usize)
                } else {
                    None
                };
                let mut pos = [0.; 3];
                for x in &mut pos {
                    *x = f64::from_be_bytes(array(b)?);
                    if !x.is_finite() {
                        return Err(invalid());
                    }
                }
                if let Some(kind) = kind {
                    if self.targets.len() < 1024 {
                        self.targets.insert(id, Target { kind, pos });
                    }
                } else if let Some(target) = self.targets.get_mut(&id) {
                    if name == "entity_teleport" && v >= 768 {
                        bytes(b, 32)?;
                        let flags = u32::from_be_bytes(array(b)?);
                        for (i, x) in pos.iter_mut().enumerate() {
                            if flags & (1 << i) != 0 {
                                *x += target.pos[i];
                            }
                        }
                    }
                    target.pos = pos;
                }
            }
            "rel_entity_move" | "entity_move_look" => {
                if let Some(t) = self.targets.get_mut(&take(b)?) {
                    for p in &mut t.pos {
                        *p += f64::from(i16::from_be_bytes(array(b)?)) / 4096.;
                    }
                }
            }
            "entity_destroy" => {
                let n = take(b)?;
                if n > 65536 {
                    return Err(invalid());
                }
                for _ in 0..n {
                    self.targets.remove(&take(b)?);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn target(&self, v: u16, pose: &Pose) -> Hit {
        let [yaw, pitch] = pose.angles.map(|x| f64::from(x.to_radians()));
        let dir = [
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let [x, y, z] = pose.xyz;
        let start = [x, y + 1.62, z];
        let mut last = start.map(|x| x.floor() as i32);
        let nearby: Vec<_> = self
            .targets
            .iter()
            .filter(|(_, t)| (0..3).all(|i| (t.pos[i] - start[i]).abs() < 8.))
            .collect();
        for step in 1..=90 {
            let point: [f64; 3] =
                std::array::from_fn(|i| start[i] + dir[i] * (f64::from(step) / 20.));
            let cell = point.map(|x| x.floor() as i32);
            if self.occupied(cell) == Some(true) {
                let face = if cell[1] > last[1] {
                    0
                } else if cell[1] < last[1] {
                    1
                } else if cell[2] > last[2] {
                    2
                } else if cell[2] < last[2] {
                    3
                } else if cell[0] > last[0] {
                    4
                } else {
                    5
                };
                return Hit::Block(cell, face, point.map(|x| (x - x.floor()) as f32));
            }
            last = cell;
            if step <= 60 {
                for &(id, t) in &nearby {
                    let Some(Some((width, height, mob))) = geometry(v).entities.get(t.kind) else {
                        continue;
                    };
                    if (point[0] - t.pos[0]).abs() <= width / 2.
                        && (point[2] - t.pos[2]).abs() <= width / 2.
                        && (t.pos[1]..=t.pos[1] + height).contains(&point[1])
                    {
                        return Hit::Entity(*id, *mob);
                    }
                }
            }
        }
        Hit::Air
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_boundaries_blocks_and_occlusion() {
        for v in 763..=774 {
            let mut data = vec![4, 2, 0, 1];
            if v < 770 {
                var(256, &mut data);
            }
            data.extend([0; 2048]);
            *data.last_mut().unwrap() = 1;
            let section = palette(v, &mut data.as_slice(), true).unwrap();
            assert_eq!(section[63], 1 << 48);
            assert!(palette(v, &mut &[32u8][..], true).is_err());
            let mut w = World::default();
            w.chunks.insert(
                (0, 0),
                Column {
                    sections: vec![[0; 64]],
                    bottom: 0,
                },
            );
            let pose = Pose {
                xyz: [1., 1., 1.],
                ..Default::default()
            };
            let kind = geometry(v)
                .entities
                .iter()
                .position(|e| matches!(e,Some((_,h,true)) if *h>=1.7))
                .unwrap();
            w.targets.insert(
                17,
                Target {
                    kind,
                    pos: [1., 1., 3.5],
                },
            );
            assert!(matches!(w.target(v, &pose), Hit::Entity(17, true)));
            w.change([1, 2, 2], true);
            assert!(matches!(w.target(v, &pose), Hit::Block([1, 2, 2], 2, _)));
            w.packet(v, "entity_destroy", &[1, 17]).unwrap();
            assert!(w.targets.is_empty());
        }
    }
}
