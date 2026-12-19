use std::collections::BTreeMap;
use std::fs;

use anyhow::{Context, Result, bail, ensure};
use rmk_types::action::{Action, KeyAction, KeyboardAction};
use rmk_types::keycode::{HidKeyCode, KeyCode};
use rmk_types::modifier::ModifierCombination as Mods;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::vil;

#[derive(Clone, Copy, PartialEq)]
pub enum Model {
    K03,
    Op36,
    Vial42,
}

impl Model {
    pub fn uid(self) -> u64 {
        match self {
            Self::K03 => 6048656922071839729,
            Self::Op36 => 16882930253541522617,
            Self::Vial42 => 15126841831861545787,
        }
    }

    pub fn layers(self) -> usize {
        if self == Self::Vial42 { 4 } else { 16 }
    }

    pub fn rows(self) -> usize {
        match self {
            Self::K03 => 10,
            Self::Op36 => 6,
            Self::Vial42 => 8,
        }
    }

    pub fn position(self, i: usize) -> [u8; 3] {
        [
            (i / 6 / self.rows()) as u8,
            (i / 6 % self.rows()) as u8,
            (i % 6) as u8,
        ]
    }

    pub fn hole(self, i: usize) -> bool {
        self == Self::Vial42 && i % 24 >= 18 && i % 24 < 21
    }

    pub fn load(self, path: Option<&str>) -> Result<Layout> {
        let (default, original) = match self {
            Self::K03 => ("k03/Typing.entlayout", "k03/Before.entlayout"),
            Self::Op36 => ("op36/Typing.entlayout", "op36/Before.entlayout"),
            Self::Vial42 => ("vial-42/Untitled.vil", "vial-42/default-new.vil"),
        };
        let read = |file: &str| -> Result<Value> {
            serde_json::from_slice(&fs::read(file).with_context(|| file.to_owned())?)
                .with_context(|| file.to_owned())
        };
        let base = read(original)?;
        let path = path.unwrap_or(default);
        let source = read(path)?;
        let parse = |input: &Value| match self {
            Self::Vial42 => vil::parse(input, &base),
            _ => entropy(self, input, &base),
        };
        let layout = if path.ends_with(".json") {
            serde_json::from_value(source)?
        } else {
            parse(&source)?
        };
        let reference = parse(&base)?;
        ensure!(
            layout.uid == self.uid()
                && layout.keys.len() == self.layers() * self.rows() * 6
                && layout.dances.len() == reference.dances.len()
                && layout.settings.len() == reference.settings.len(),
            "Wrong board or incomplete layout"
        );
        for (i, key) in layout.keys.iter().enumerate() {
            ensure!(
                matches!(key, Key::Rynk(_)) == (self == Self::Op36),
                "Wrong key type at {i}"
            );
        }
        for (id, value) in reference.settings {
            ensure!(
                layout
                    .settings
                    .get(&id)
                    .is_some_and(|v| v.len() == value.len()),
                "Missing or wrong width for setting {id}"
            );
        }
        Ok(layout)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Key {
    Vial(u16),
    Rynk(KeyAction),
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Vial(a), Self::Vial(b)) => a == b,
            // RMK's PartialEq deliberately ignores the tap/hold profile.
            (Self::Rynk(a), Self::Rynk(b)) => {
                let profile = |key: &KeyAction| match key {
                    KeyAction::TapHold(_, _, p) => Some(*p),
                    _ => None,
                };
                a == b && profile(a) == profile(b)
            }
            _ => false,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub uid: u64,
    pub keys: Vec<Key>,
    pub settings: BTreeMap<u16, Vec<u8>>,
    pub dances: Vec<[u16; 5]>,
}

#[derive(Deserialize, PartialEq)]
struct Position {
    index: usize,
    row: usize,
    col: usize,
}
#[derive(Deserialize)]
struct Setting {
    qsid: u16,
    width: String,
    value: u16,
}

fn entropy(model: Model, source: &Value, base: &Value) -> Result<Layout> {
    let data = &source["data"];
    let geometry: Vec<Position> = serde_json::from_value(data["source_layout"]["keys"].clone())?;
    let reference: Vec<Position> =
        serde_json::from_value(base["data"]["source_layout"]["keys"].clone())?;
    ensure!(
        source["format"] == "entropy.layout"
            && source["version"] == base["version"]
            && source["keyboard"] == base["keyboard"]
            && geometry == reference,
        "Expected a matching Entropy export with unchanged geometry"
    );
    for (name, value) in base["data"].as_object().context("Missing data")? {
        if !matches!(
            name.as_str(),
            "source_layout" | "keymap" | "rynk_keymap" | "portable_settings" | "layer_names"
        ) {
            ensure!(
                data[name] == *value,
                "Unsupported change to {name}; not applying a partial layout"
            );
        }
    }
    let codes: Vec<Vec<u16>> = serde_json::from_value(data["keymap"].clone())?;
    let native: Vec<Vec<Option<KeyAction>>> = if model == Model::Op36 {
        serde_json::from_value(data["rynk_keymap"].clone())?
    } else {
        vec![]
    };
    let size = model.rows() * 6;
    ensure!(
        codes.len() == model.layers() && geometry.len() == size,
        "Wrong map size"
    );
    let mut keys = vec![None; size * model.layers()];
    for (layer, values) in codes.iter().enumerate() {
        ensure!(values.len() == size, "Wrong key count on layer {layer}");
        if model == Model::Op36 {
            ensure!(
                native.len() == codes.len() && native[layer].len() == size,
                "Incomplete Rynk map"
            );
        }
        for (i, p) in geometry.iter().enumerate() {
            ensure!(
                p.index == i && p.row < model.rows() && p.col < 6,
                "Bad matrix coordinate"
            );
            let code = values[i];
            keys[layer * size + p.row * 6 + p.col] = Some(if model == Model::Op36 {
                Key::Rynk(match native[layer][i] {
                    Some(action) => {
                        ensure!(
                            code == 0,
                            "Conflicting native action at layer {layer}, key {i}"
                        );
                        action
                    }
                    None => action(code)?,
                })
            } else {
                Key::Vial(code)
            });
        }
    }
    let mut settings = BTreeMap::new();
    for s in serde_json::from_value::<Vec<Setting>>(data["portable_settings"].clone())? {
        let bytes = match s.width.as_str() {
            "u8" => vec![s.value.try_into()?],
            "u16" => s.value.to_le_bytes().to_vec(),
            _ => bail!("Unknown setting width {}", s.width),
        };
        ensure!(
            settings.insert(s.qsid, bytes).is_none(),
            "Duplicate setting {}",
            s.qsid
        );
    }
    Ok(Layout {
        uid: source["keyboard"]["keyboard_id"]
            .as_u64()
            .context("Missing UID")?,
        keys: keys
            .into_iter()
            .collect::<Option<_>>()
            .context("Incomplete matrix")?,
        settings,
        dances: vec![],
    })
}

// Entropy v0.7 src/rynk/keycode.rs:from_vial_keycode, limited to supported actions.
fn action(code: u16) -> Result<KeyAction> {
    let lo = code as u8;
    let mods = Mods::from_packed_bits((code >> 8) as u8 & 31);
    let hid = HidKeyCode::from(lo);
    if (2..0x5000).contains(&code) {
        ensure!(hid as u8 == lo, "Invalid HID key {lo:#x}");
    }
    let key = Action::Key(KeyCode::Hid(hid));
    Ok(KeyAction::Single(match code {
        0 => return Ok(KeyAction::No),
        1 => return Ok(KeyAction::Transparent),
        2..=0xff => key,
        0x100..=0x1fff => Action::KeyWithModifier(hid, mods),
        0x2000..=0x3fff => return Ok(KeyAction::TapHold(key, Action::Modifier(mods), 255)),
        0x4000..=0x4fff => {
            return Ok(KeyAction::TapHold(
                key,
                Action::LayerOn((code >> 8) as u8 & 15),
                255,
            ));
        }
        0x5200..=0x520f => Action::LayerToggleOnly(lo & 15),
        0x5220..=0x522f => Action::LayerOn(lo & 15),
        0x5260..=0x526f => Action::LayerToggle(lo & 15),
        0x7c00 => Action::KeyboardControl(KeyboardAction::Bootloader),
        0x7c1c => {
            return Ok(KeyAction::TapHold(
                Action::KeyWithModifier(HidKeyCode::Kc9, Mods::LSHIFT),
                Action::Modifier(Mods::LALT),
                255,
            ));
        }
        0x7c73 => Action::KeyboardControl(KeyboardAction::CapsWordToggle),
        0x7e00..=0x7e3f => Action::User(lo),
        _ => bail!("Unsupported OP36 keycode {code:#06x}"),
    }))
}
