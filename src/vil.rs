use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use crate::layout::{Key, Layout, Model};

// Vial v6 names in the two 42-key exports. Never substitute KC_NO for unknowns.
fn code(name: &str) -> Result<u16> {
    if let Some(key) = name.strip_prefix("KC_") {
        for (start, names) in [
            (0, "NO TRNS"),
            (4, "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z"),
            (
                30,
                "1 2 3 4 5 6 7 8 9 0 ENTER ESCAPE BSPACE TAB SPACE MINUS EQUAL LBRACKET RBRACKET BSLASH",
            ),
            (
                51,
                "SCOLON QUOTE GRAVE COMMA DOT SLASH CAPSLOCK F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 PSCREEN",
            ),
            (
                73,
                "INSERT HOME PGUP DELETE END PGDOWN RIGHT LEFT DOWN UP NUMLOCK KP_SLASH KP_ASTERISK KP_MINUS KP_PLUS KP_ENTER KP_1 KP_2 KP_3 KP_4 KP_5 KP_6 KP_7 KP_8 KP_9 KP_0 KP_DOT",
            ),
            (104, "F13 F14 F15 F16 F17 F18 F19 F20 F21 F22 F23 F24"),
            (168, "MUTE VOLU VOLD MNXT MPRV MSTP MPLY"),
            (217, "WH_U WH_D"),
            (224, "LCTRL LSHIFT LALT LGUI RCTRL RSHIFT RALT RGUI"),
        ] {
            if let Some(i) = names.split_whitespace().position(|k| k == key) {
                return Ok(start + i as u16);
            }
        }
    }
    if let Some((func, arg)) = name.strip_suffix(')').and_then(|s| s.split_once('(')) {
        match func {
            "MO" if arg.parse::<u16>()? < 4 => return Ok(0x5220 + arg.parse::<u16>()?),
            "TD" if arg.parse::<u16>()? < 32 => return Ok(0x5700 + arg.parse::<u16>()?),
            "LSFT" | "LALT_T" | "LGUI_T" if arg.starts_with("KC_") => {
                let mask = match func {
                    "LSFT" => 0x200,
                    "LALT_T" => 0x2400,
                    _ => 0x2800,
                };
                return Ok(mask | code(arg)?);
            }
            _ => (),
        }
    }
    bail!("Unknown Vial v6 key {name}")
}

pub fn parse(input: &Value, base: &Value) -> Result<Layout> {
    let model = Model::Vial42;
    ensure!(
        input["version"] == 1 && input["vial_protocol"] == 6 && input["uid"] == model.uid(),
        "Expected the 42-key Vial v6 export"
    );
    for field in [
        "macro",
        "encoder_layout",
        "combo",
        "key_override",
        "alt_repeat_key",
        "layout_options",
    ] {
        ensure!(input[field] == base[field], "Unsupported change to {field}");
    }
    let layers: [[[Value; 6]; 8]; 4] = serde_json::from_value(input["layout"].clone())?;
    let mut keys = Vec::new();
    for (i, key) in layers.into_iter().flatten().flatten().enumerate() {
        keys.push(Key::Vial(if model.hole(i) {
            ensure!(key == -1, "Expected empty matrix position {i}");
            0
        } else {
            code(key.as_str().context("Expected Vial key name")?)?
        }));
    }
    let mut dances = Vec::new();
    for (a, b, c, d, term) in serde_json::from_value::<Vec<(String, String, String, String, u16)>>(
        input["tap_dance"].clone(),
    )? {
        dances.push([code(&a)?, code(&b)?, code(&c)?, code(&d)?, term]);
    }
    let mut settings = std::collections::BTreeMap::new();
    for (name, value) in input["settings"].as_object().context("Missing settings")? {
        let id = name.parse::<u16>()?;
        let value = value.as_u64().context("Invalid setting")?;
        let bytes = match id {
            1 | 3 | 5 | 8 | 20 => vec![value.try_into()?],
            2 | 4 | 6 | 7 | 9..=19 => u16::try_from(value)?.to_le_bytes().to_vec(),
            21 => u32::try_from(value)?.to_le_bytes().to_vec(),
            _ => bail!("Unknown Vial setting {id}"),
        };
        settings.insert(id, bytes);
    }
    Ok(Layout {
        uid: model.uid(),
        keys,
        settings,
        dances,
    })
}
