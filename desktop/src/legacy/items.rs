use super::*;
use crate::inventory::SlotItem;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
enum Field {
    Empty,
    Bytes(usize),
    Var,
    String,
    Nbt,
    Slot,
    Component,
    Effect,
    Set,
    Optional(Box<Field>),
    Holder(Box<Field>),
    List(Box<Field>),
    Sequence(Vec<Field>),
    Flag(Vec<Field>),
    Choice(Vec<Field>),
}
#[derive(Deserialize)]
struct Schema {
    ids: Vec<Option<usize>>,
    components: Vec<(String, Field)>,
    effect: Field,
}
#[derive(Deserialize)]
struct Data {
    items: Vec<(String, i32)>,
    versions: Vec<Schema>,
}
static DATA: LazyLock<Data> = LazyLock::new(|| {
    serde_json::from_str(include_str!("items.json")).expect("generated item schemas")
});

fn nbt(b: &mut &[u8], named: bool) -> io::Result<String> {
    let root = bytes(b, 1)?[0];
    if root != 0 && named {
        read_nbt_str(b).ok_or_else(invalid)?;
    }
    let mut text = String::new();
    read_nbt_payload(root, b, &mut text, 0).ok_or_else(invalid)?;
    Ok(text.chars().take(512).collect())
}

fn old_tags(b: &mut &[u8], named: bool, item: &mut SlotItem) -> io::Result<()> {
    let tag = bytes(b, 1)?[0];
    if tag == 0 {
        return Ok(());
    }
    if tag != 10 {
        return Err(invalid());
    }
    if named {
        read_nbt_str(b).ok_or_else(invalid)?;
    }
    loop {
        let tag = bytes(b, 1)?[0];
        if tag == 0 {
            return Ok(());
        }
        let key = read_nbt_str(b).ok_or_else(invalid)?;
        match (key.as_str(), tag) {
            ("Damage", 3) => item.damage = i32::from_be_bytes(array(b)?).max(0),
            ("display", 10) => loop {
                let kind = bytes(b, 1)?[0];
                if kind == 0 {
                    break;
                }
                let key = read_nbt_str(b).ok_or_else(invalid)?;
                if key == "Name" && kind == 8 {
                    let raw = read_nbt_str(b).ok_or_else(invalid)?;
                    let mut out = String::new();
                    if let Ok(value) = serde_json::from_str(&raw) {
                        json_text(&value, &mut out);
                    } else {
                        out = raw;
                    }
                    item.custom_name = out.chars().take(512).collect();
                } else {
                    read_nbt_payload(kind, b, &mut String::new(), 0).ok_or_else(invalid)?;
                }
            },
            _ => read_nbt_payload(tag, b, &mut String::new(), 0).ok_or_else(invalid)?,
        }
    }
}

pub(super) struct Reader {
    v: u16,
    schema: &'static Schema,
    budget: usize,
}
impl Reader {
    pub fn new(v: u16) -> Self {
        Self {
            v,
            schema: &DATA.versions[usize::from(v - 763)],
            budget: 65536,
        }
    }
    fn limit(&mut self, depth: u8) -> io::Result<()> {
        if depth > 32 || self.budget == 0 {
            return Err(invalid());
        }
        self.budget -= 1;
        Ok(())
    }
    fn skip(&mut self, f: &Field, b: &mut &[u8], depth: u8) -> io::Result<()> {
        self.limit(depth)?;
        let next = depth + 1;
        match f {
            Field::Empty => {}
            Field::Bytes(n) => {
                bytes(b, *n)?;
            }
            Field::Var => {
                take(b)?;
            }
            Field::String => {
                let n = take(b)?;
                bytes(b, n as usize)?;
            }
            Field::Nbt => {
                nbt(b, false)?;
            }
            Field::Slot => {
                self.slot(b, next)?;
            }
            Field::Effect => self.skip(&self.schema.effect, b, next)?,
            Field::Component => {
                let (_, kind) = self.component(b)?;
                self.skip(kind, b, next)?;
            }
            Field::Set => {
                let n = take(b)?;
                if n == 0 {
                    self.skip(&Field::String, b, next)?;
                } else if n > 65536 {
                    return Err(invalid());
                } else {
                    for _ in 1..n {
                        take(b)?;
                    }
                }
            }
            Field::Optional(inner) => {
                if bytes(b, 1)?[0] != 0 {
                    self.skip(inner, b, next)?;
                }
            }
            Field::Holder(inner) => {
                if take(b)? == 0 {
                    self.skip(inner, b, next)?;
                }
            }
            Field::List(inner) => {
                let n = take(b)?;
                if n > 16384 {
                    return Err(invalid());
                }
                for _ in 0..n {
                    self.skip(inner, b, next)?;
                }
            }
            Field::Sequence(fields) => {
                for field in fields {
                    self.skip(field, b, next)?;
                }
            }
            Field::Flag(fields) | Field::Choice(fields) => {
                let index = if matches!(f, Field::Flag(_)) {
                    bytes(b, 1)?[0] as usize
                } else {
                    take(b)? as usize
                };
                self.skip(fields.get(index).ok_or_else(invalid)?, b, next)?;
            }
        }
        Ok(())
    }
    fn component(&self, b: &mut &[u8]) -> io::Result<&'static (String, Field)> {
        self.schema
            .components
            .get(take(b)? as usize)
            .ok_or_else(invalid)
    }
    pub fn slot(&mut self, b: &mut &[u8], depth: u8) -> io::Result<Option<SlotItem>> {
        self.limit(depth)?;
        let (id, count) = if self.v < 766 {
            if bytes(b, 1)?[0] == 0 {
                return Ok(None);
            }
            (take(b)?, u32::from(bytes(b, 1)?[0]))
        } else {
            let n = if self.v == 766 {
                u32::from(bytes(b, 1)?[0])
            } else {
                take(b)?
            };
            if n == 0 {
                return Ok(None);
            }
            (take(b)?, n)
        };
        if !(1..=127).contains(&count) {
            return Err(invalid());
        }
        let index = self
            .schema
            .ids
            .get(id as usize)
            .copied()
            .flatten()
            .ok_or_else(invalid)?;
        let (name, max_damage) = &DATA.items[index];
        let mut item = SlotItem {
            id: id as i32,
            count: count as i32,
            name: format!("minecraft:{name}"),
            max_damage: *max_damage,
            ..Default::default()
        };
        if self.v < 766 {
            old_tags(b, self.v == 763, &mut item)?;
        } else {
            let added = take(b)?;
            let removed = take(b)?;
            if added > 256 || removed > 256 {
                return Err(invalid());
            }
            for _ in 0..added {
                let (key, field) = self.component(b)?;
                match key.as_str() {
                    "damage" => item.damage = i32::try_from(take(b)?).map_err(|_| invalid())?,
                    "max_damage" => {
                        item.max_damage = i32::try_from(take(b)?).map_err(|_| invalid())?
                    }
                    "custom_name" => item.custom_name = nbt(b, false)?,
                    "item_name" => {
                        let name = nbt(b, false)?;
                        if item.custom_name.is_empty() {
                            item.custom_name = name;
                        }
                    }
                    "item_model" => {
                        let model = read_string(b)?;
                        if model.len() <= 128 {
                            item.model = Some(model);
                        }
                    }
                    _ => self.skip(field, b, depth + 1)?,
                }
            }
            for _ in 0..removed {
                self.component(b)?;
            }
        }
        Ok(Some(item))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_named_sword_and_following_empty_slot() {
        for v in 763..=774 {
            let mut reader = Reader::new(v);
            let schema = reader.schema;
            let id = schema
                .ids
                .iter()
                .position(|x| x.is_some_and(|i| DATA.items[i].0 == "diamond_sword"))
                .unwrap();
            let mut b = vec![1];
            var(id as u32, &mut b);
            if v < 766 {
                b.extend([1, 10]);
                if v == 763 {
                    b.extend([0, 0]);
                }
                b.extend(b"\x03\0\x06Damage\0\0\0\x07\x0a\0\x07display\x08\0\x04Name\0\x03ABC\0\0");
            } else {
                let code = |key: &str| {
                    schema
                        .components
                        .iter()
                        .position(|(n, _)| n == key)
                        .unwrap() as u8
                };
                b.extend([
                    3,
                    0,
                    code("damage"),
                    7,
                    code("lore"),
                    1,
                    8,
                    0,
                    2,
                    65,
                    66,
                    code("custom_name"),
                    8,
                    0,
                    3,
                    65,
                    66,
                    67,
                ]);
            }
            b.push(0);
            let mut input = b.as_slice();
            let item = reader.slot(&mut input, 0).unwrap().unwrap();
            assert_eq!(
                (item.damage, item.max_damage, item.custom_name.as_str()),
                (7, 1561, "ABC")
            );
            assert!(reader.slot(&mut input, 0).unwrap().is_none() && input.is_empty());
            assert!(reader
                .slot(&mut &[1, 1, 255, 255, 255, 255, 15, 0][..], 0)
                .is_err());
        }
    }
}
