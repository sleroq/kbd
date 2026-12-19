use anyhow::{Context, Result, ensure};
use hidapi::{HidApi, HidDevice};

use crate::layout::{Key, Layout, Model};

pub struct Board(HidDevice);

pub fn open(model: Model) -> Result<Board> {
    let api = HidApi::new()?;
    let mut found = None;
    for info in api
        .device_list()
        .filter(|d| d.usage_page() == 0xff60 && d.usage() == 0x61)
    {
        let is_k03 = (info.vendor_id(), info.product_id()) == (0xe126, 0x0070);
        if is_k03 != (model == Model::K03) {
            continue;
        }
        let board = Board(
            info.open_device(&api)
                .context("Cannot open keyboard; check HID permissions")?,
        );
        let id = board.send(&[0xfe, 0])?;
        if id[4..12] != model.uid().to_le_bytes() {
            continue;
        }
        ensure!(
            found.is_none(),
            "Multiple matching keyboards; connect only one"
        );
        ensure!(id[..4] == 6u32.to_le_bytes(), "Expected Vial protocol 6");
        let layers = board.send(&[0x11])?;
        ensure!(
            layers[0] == 0x11 && layers[1] as usize == model.layers(),
            "Unexpected layer count"
        );
        found = Some(board);
    }
    found.context("No matching Vial keyboard; connect it by USB and check permissions")
}

impl Board {
    fn send(&self, command: &[u8]) -> Result<[u8; 32]> {
        let mut report = [0; 33]; // unnumbered HID report
        report[1..=command.len()].copy_from_slice(command);
        ensure!(self.0.write(&report)? == report.len(), "Short HID write");
        let mut response = [0; 32];
        ensure!(
            self.0.read_timeout(&mut response, 1500)? == response.len(),
            "Missing Vial response for {command:02x?}"
        );
        Ok(response)
    }

    fn status(&self, cmd: &[u8]) -> Result<[u8; 32]> {
        let response = self.send(cmd)?;
        ensure!(
            response[0] == 0,
            "Vial rejected {cmd:02x?} (status {})",
            response[0]
        );
        Ok(response)
    }

    pub fn read(&self, model: Model, state: &mut Layout) -> Result<()> {
        // VIA transports the key matrix in big-endian order, 28 data bytes per report.
        for (page, chunk) in state.keys.chunks_mut(14).enumerate() {
            let [hi, lo] = ((page * 28) as u16).to_be_bytes();
            let cmd = [0x12, hi, lo, (chunk.len() * 2) as u8];
            let response = self.send(&cmd)?;
            ensure!(response.starts_with(&cmd), "Unexpected VIA keymap reply");
            for (i, key) in chunk.iter_mut().enumerate() {
                let offset = 4 + i * 2;
                *key = Key::Vial(if model.hole(page * 14 + i) {
                    0
                } else {
                    u16::from_be_bytes([response[offset], response[offset + 1]])
                });
            }
        }
        for (&id, bytes) in &mut state.settings {
            let [lo, hi] = id.to_le_bytes();
            let response = self.status(&[0xfe, 0x0a, lo, hi])?;
            let len = bytes.len();
            bytes.copy_from_slice(&response[1..=len]);
        }
        if !state.dances.is_empty() {
            ensure!(
                self.send(&[0xfe, 0x0d, 0])?[0] as usize == state.dances.len(),
                "Unexpected tap dance count"
            );
            for (i, dance) in state.dances.iter_mut().enumerate() {
                let response = self.status(&[0xfe, 0x0d, 1, i as u8])?;
                for (value, pair) in dance.iter_mut().zip(response[1..].as_chunks::<2>().0) {
                    *value = u16::from_le_bytes(*pair);
                }
            }
        }
        Ok(())
    }

    pub fn set(&self, [layer, row, col]: [u8; 3], code: u16) -> Result<()> {
        let [hi, lo] = code.to_be_bytes();
        let cmd = [5, layer, row, col, hi, lo];
        ensure!(self.send(&cmd)?[0] == 5, "VIA rejected key write");
        // Older Vial builds can acknowledge SET before GET sees the new key.
        for attempt in 0..4 {
            if attempt != 0 {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            let get = [4, layer, row, col];
            let reply = self.send(&get)?;
            ensure!(reply.starts_with(&get), "Unexpected VIA key reply");
            if reply[4..6] == [hi, lo] {
                return Ok(());
            }
        }
        anyhow::bail!("Key write did not stick; firmware may require physical unlock")
    }

    pub fn set_setting(&self, id: u16, value: &[u8]) -> Result<()> {
        let [lo, hi] = id.to_le_bytes();
        let mut cmd = vec![0xfe, 0x0b, lo, hi];
        cmd.extend(value);
        self.status(&cmd)?;
        Ok(())
    }

    pub fn set_dance(&self, index: usize, dance: &[u16; 5]) -> Result<()> {
        let mut cmd = vec![0xfe, 0x0d, 2, index as u8];
        cmd.extend(dance.iter().flat_map(|x| x.to_le_bytes()));
        self.status(&cmd)?;
        Ok(())
    }
}
