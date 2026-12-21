mod layout;
mod rynk;
mod vial;
mod vil;

use std::fs::{self, File};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use layout::{Key, Layout, Model};

const USAGE: &str =
    "Usage: ./kbd <check|apply> <k03|op36|vial-42> [--ble] [layout file or backup.json]
Defaults to Typing.entlayout (Untitled.vil for vial-42). USB unless --ble (OP36 only).
check reads only; apply backs up, writes differences and verifies. Covers keys and
portable settings, plus vial-42 tap dances. Does not install GUI metadata or macros.";

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(
        args.first().map(String::as_str),
        Some("-h" | "--help") | None
    ) {
        println!("{USAGE}");
        return Ok(());
    }
    ensure!(
        args.len() >= 2 && matches!(args[0].as_str(), "check" | "apply"),
        USAGE
    );
    let model = match args[1].as_str() {
        "k03" => Model::K03,
        "op36" => Model::Op36,
        "vial-42" => Model::Vial42,
        _ => bail!(USAGE),
    };
    let ble = args.get(2).is_some_and(|arg| arg == "--ble");
    ensure!(!ble || model == Model::Op36, "--ble requires op36");
    let file = if ble { 3 } else { 2 };
    ensure!(args.len() <= file + 1, USAGE);
    let target = model.load(args.get(file).map(String::as_str))?;
    let mut device = match model {
        Model::Op36 => Device::Rynk(Box::new(rynk::open(ble)?)),
        _ => Device::Vial(vial::open(model)?),
    };
    let current = device.read(model, &target)?;
    if current != target {
        describe_changes(model, &current, &target);
        ensure!(args[0] == "apply", "Layout differs; nothing written");
        backup(&args[1], ble, &current)?;
        device.apply(model, &current, &target)?;
        let actual = device.read(model, &target)?;
        if actual != target {
            describe_changes(model, &actual, &target);
            bail!("Readback mismatch; keyboard may be locked or only partially updated");
        }
    }
    println!(
        "{}: verified {} layers, {} settings and {} tap dances",
        args[1],
        model.layers(),
        target.settings.len(),
        target.dances.len()
    );
    Ok(())
}

fn backup(board: &str, ble: bool, state: &Layout) -> Result<()> {
    fs::create_dir_all("backups")?;
    let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let path = format!("backups/{board}-{time}.json");
    let file = File::create_new(&path)?;
    serde_json::to_writer(&file, state)?;
    file.sync_all()?;
    let flag = if ble { " --ble" } else { "" };
    println!("Restore with: ./kbd apply {board}{flag} {path}");
    Ok(())
}

fn describe_changes(model: Model, from: &Layout, to: &Layout) {
    for (i, (a, b)) in from.keys.iter().zip(&to.keys).enumerate() {
        if a != b {
            println!("[layer,row,col] {:?}: {a:?} -> {b:?}", model.position(i));
        }
    }
    for (id, value) in &to.settings {
        if from.settings[id] != *value {
            println!("setting {id}: {:?} -> {value:?}", from.settings[id]);
        }
    }
    for (i, dance) in to.dances.iter().enumerate() {
        if from.dances[i] != *dance {
            println!("tap dance {i}: {:?} -> {dance:?}", from.dances[i]);
        }
    }
}

enum Device {
    Vial(vial::Board),
    Rynk(Box<rynk::Board>),
}

impl Device {
    fn read(&mut self, model: Model, target: &Layout) -> Result<Layout> {
        let mut state = target.clone();
        match self {
            Self::Vial(board) => board.read(model, &mut state)?,
            Self::Rynk(board) => {
                state.keys = board.read()?.into_iter().map(Key::Rynk).collect();
                ensure!(state.keys.len() == target.keys.len(), "Wrong keymap size");
                for (&id, bytes) in &mut state.settings {
                    let mut raw = board.setting(id)?;
                    ensure!(
                        !raw.is_empty() && raw.len() <= bytes.len(),
                        "Unexpected width for setting {id}"
                    );
                    raw.resize(bytes.len(), 0);
                    *bytes = raw;
                }
            }
        }
        Ok(state)
    }

    fn apply(&mut self, model: Model, from: &Layout, to: &Layout) -> Result<()> {
        for (i, (&old, &new)) in from.keys.iter().zip(&to.keys).enumerate() {
            if old == new || model.hole(i) {
                continue;
            }
            let pos @ [layer, row, col] = model.position(i);
            match (&mut *self, new) {
                (Self::Vial(board), Key::Vial(code)) => board.set(pos, code),
                (Self::Rynk(board), Key::Rynk(action)) => board.set(layer, row, col, action),
                _ => bail!("Incompatible keymap"),
            }
            .with_context(|| format!("Writing key {pos:?}"))?;
        }
        for (&id, bytes) in &to.settings {
            if from.settings[&id] != *bytes {
                match self {
                    Self::Vial(board) => board.set_setting(id, bytes),
                    Self::Rynk(board) => board.set_setting(id, bytes),
                }
                .with_context(|| format!("Writing setting {id}"))?;
            }
        }
        match self {
            Self::Vial(board) => {
                for (i, dance) in to.dances.iter().enumerate() {
                    if from.dances[i] != *dance {
                        board.set_dance(i, dance)?;
                    }
                }
            }
            Self::Rynk(board) => board.commit()?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_map_to_matrix_and_roundtrip_through_backup() -> Result<()> {
        for (model, original, first) in [
            (Model::K03, "k03/Before.entlayout", Key::Vial(34)),
            (
                Model::Op36,
                "op36/Before.entlayout",
                Key::Rynk(rmk_types::action::KeyAction::Single(
                    rmk_types::action::Action::Key(rmk_types::keycode::KeyCode::Hid(23.into())),
                )),
            ),
            (Model::Vial42, "vial-42/default-new.vil", Key::Vial(0x2829)),
        ] {
            let before = model.load(Some(original))?;
            assert_eq!(before.keys[0], first);
            for layout in [before, model.load(None)?] {
                let backup = serde_json::to_vec(&layout)?;
                assert!(layout == serde_json::from_slice::<Layout>(&backup)?);
            }
        }
        assert!(Model::K03.load(Some("op36/Typing.entlayout")).is_err());
        Ok(())
    }
}
