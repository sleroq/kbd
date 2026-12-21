use std::io::{ErrorKind, Read};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, ensure};
use hidapi::{BusType, HidApi, HidDevice};
use nusb::descriptors::TransferType;
use nusb::io::EndpointRead;
use nusb::transfer::{Bulk, Direction, In, Out};
use nusb::{Endpoint, MaybeFuture};
use rmk_types::action::KeyAction;
use rmk_types::protocol::rynk::{
    Deframer, GetKeymapBulkRequest, KeyPosition, ProtocolVersion, RYNK_HEADER_SIZE,
    RYNK_HID_REPORT_SIZE, RYNK_USB_INTERFACE_CLASS, RYNK_USB_INTERFACE_PROTOCOL,
    RYNK_USB_INTERFACE_SUBCLASS, RynkError, RynkHeader, SetKeyRequest, command, encode_frame,
    ergohaven, max_wire_size,
};

use crate::layout::Model;
const SHAPE: (u8, u8, u8) = (16, 6, 6);
const TIMEOUT: Duration = Duration::from_secs(8);

enum Transport {
    Usb {
        reader: EndpointRead<Bulk>,
        writer: Endpoint<Bulk, Out>,
    },
    Ble(HidDevice),
}

pub struct Board {
    transport: Transport,
    rx: Vec<u8>,
    frames: Deframer,
    seq: u8,
    max_payload: usize,
}

const OP36: (u16, u16) = (0xe126, 0x0036);

fn open_ble() -> Result<Transport> {
    let api = HidApi::new()?;
    // RMK's RynkHidReport, not the keyboard input collection.
    let mut boards = api.device_list().filter(|info| {
        matches!(info.bus_type(), BusType::Bluetooth)
            && (info.vendor_id(), info.product_id()) == OP36
            && (info.usage_page(), info.usage()) == (0xff14, 0x61)
    });
    let info = boards
        .next()
        .context("No Bluetooth Rynk OP36 found; pair and connect the keyboard first")?;
    ensure!(
        boards.next().is_none(),
        "multiple Bluetooth Rynk OP36 boards found"
    );
    Ok(Transport::Ble(info.open_device(&api).context(
        "Opening Bluetooth OP36; check HID permissions",
    )?))
}

fn open_usb() -> Result<Transport> {
    let mut boards = nusb::list_devices().wait()?.filter_map(|device| {
        if (device.vendor_id(), device.product_id()) != OP36 {
            return None;
        }
        let number = device
            .interfaces()
            .find(|i| {
                i.class() == RYNK_USB_INTERFACE_CLASS
                    && i.subclass() == RYNK_USB_INTERFACE_SUBCLASS
                    && i.protocol() == RYNK_USB_INTERFACE_PROTOCOL
            })?
            .interface_number();
        Some((device, number))
    });
    let (device, number) = boards.next().context("no USB Rynk OP36 found")?;
    ensure!(
        boards.next().is_none(),
        "multiple USB Rynk OP36 boards found"
    );
    let interface = device.open().wait()?.claim_interface(number).wait()?;
    let descriptor = interface
        .descriptor()
        .context("missing Rynk interface descriptor")?;
    let address = |direction| {
        descriptor
            .endpoints()
            .find(|ep| ep.transfer_type() == TransferType::Bulk && ep.direction() == direction)
            .map(|ep| ep.address())
            .context("missing Rynk bulk endpoint")
    };
    let input = interface.endpoint::<Bulk, In>(address(Direction::In)?)?;
    Ok(Transport::Usb {
        reader: EndpointRead::new(input, 4096),
        writer: interface.endpoint(address(Direction::Out)?)?,
    })
}

// HIDAPI expects a leading zero report ID. The firmware receives just the
// 32-byte payload; trailing zeros are empty COBS frames, not payload bytes.
fn reports(frame: &[u8]) -> impl Iterator<Item = [u8; RYNK_HID_REPORT_SIZE + 1]> + '_ {
    frame.chunks(RYNK_HID_REPORT_SIZE).map(|chunk| {
        let mut report = [0; RYNK_HID_REPORT_SIZE + 1];
        report[1..=chunk.len()].copy_from_slice(chunk);
        report
    })
}

impl Transport {
    fn send(&mut self, frame: &[u8]) -> Result<()> {
        match self {
            Self::Usb { writer, .. } => {
                let mut buffer = writer.allocate(frame.len());
                buffer.extend_from_slice(frame);
                let sent = writer.transfer_blocking(buffer, TIMEOUT);
                sent.status.context("writing Rynk request")?;
                ensure!(sent.actual_len == frame.len(), "short Rynk USB write");
            }
            Self::Ble(device) => {
                for report in reports(frame) {
                    ensure!(
                        device.write(&report)? == report.len(),
                        "short Rynk BLE write"
                    );
                }
            }
        }
        Ok(())
    }

    fn receive(&mut self, buf: &mut [u8], wait: Duration) -> Result<usize> {
        match self {
            Self::Usb { reader, .. } => {
                reader.set_read_timeout(wait);
                match reader.read(buf) {
                    Err(e) if e.kind() == ErrorKind::TimedOut => Ok(0),
                    result => Ok(result?),
                }
            }
            Self::Ble(device) => {
                let report = buf
                    .get_mut(..RYNK_HID_REPORT_SIZE)
                    .context("oversized Rynk BLE frame")?;
                let n = device.read_timeout(report, wait.as_millis().try_into()?)?;
                ensure!(
                    n == 0 || n == RYNK_HID_REPORT_SIZE,
                    "short Rynk BLE read: {n} bytes"
                );
                Ok(n)
            }
        }
    }
}

pub fn open(ble: bool) -> Result<Board> {
    let mut board = Board {
        transport: if ble { open_ble()? } else { open_usb()? },
        rx: vec![0; max_wire_size(RYNK_HEADER_SIZE + u16::MAX as usize)],
        frames: Deframer::new(),
        seq: 0,
        max_payload: 64,
    };
    board.drain(Duration::from_millis(50))?;
    let version = board.request::<command::GetVersion>(&())?;
    ensure!(
        version == ProtocolVersion::CURRENT,
        "unsupported Rynk version {version:?}"
    );
    let info = board.request::<ergohaven::GetErgohavenInfo>(&())?;
    let rev = info.revision;
    ensure!(
        rev == ergohaven::ERGOHAVEN_RYNK_REVISION,
        "expected Ergohaven Rynk revision 2, got {rev}"
    );
    let uid = u64::from_le_bytes(info.keyboard_uid);
    ensure!(uid == Model::Op36.uid(), "unexpected OP36 UID {uid}");
    let caps = board.request::<command::GetCapabilities>(&())?;
    let shape = (caps.num_layers, caps.num_rows, caps.num_cols);
    ensure!(shape == SHAPE, "unexpected OP36 matrix {shape:?}");
    board.max_payload = caps.max_payload_size.into();
    Ok(board)
}

impl Board {
    pub fn read(&mut self) -> Result<Vec<KeyAction>> {
        let (layers, rows, cols) = SHAPE;
        let stride = usize::from(rows) * usize::from(cols);
        let total = usize::from(layers) * stride;
        let mut keys = Vec::with_capacity(total);
        while keys.len() < total {
            let at = keys.len();
            let page = self.request::<command::GetKeymapBulk>(&GetKeymapBulkRequest {
                layer: (at / stride) as u8,
                start_row: (at % stride / usize::from(cols)) as u8,
                start_col: (at % usize::from(cols)) as u8,
            })?;
            ensure!(
                (1..=total - at).contains(&page.actions.len()),
                "invalid keymap page at {at}"
            );
            keys.extend(page.actions);
        }
        Ok(keys)
    }

    pub fn set(&mut self, layer: u8, row: u8, col: u8, action: KeyAction) -> Result<()> {
        let (layers, rows, cols) = SHAPE;
        ensure!(
            layer < layers && row < rows && col < cols,
            "invalid OP36 position"
        );
        self.request::<command::SetKeyAction>(&SetKeyRequest {
            position: KeyPosition { layer, row, col },
            action,
        })
    }

    pub fn setting(&mut self, id: u16) -> Result<Vec<u8>> {
        Ok(self.request::<ergohaven::GetSetting>(&id)?.0.to_vec())
    }

    pub fn set_setting(&mut self, id: u16, value: &[u8]) -> Result<()> {
        let bytes = value.try_into().ok().context("setting value too long")?;
        self.request::<ergohaven::SetSetting>(&ergohaven::SetSettingRequest {
            id,
            value: ergohaven::SettingValue(bytes),
        })
    }

    pub fn commit(&mut self) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(60);
        let poll = Duration::from_millis(100);
        let mut status = self.request::<ergohaven::CommitWrites>(&())?;
        loop {
            ensure!(!status.fault, "OP36 failed to store staged writes");
            if status.pending_keys == 0 && status.pending_macro_chunks == 0 {
                return Ok(());
            }
            ensure!(
                Instant::now() + poll <= deadline,
                "OP36 writes still pending"
            );
            std::thread::sleep(poll);
            status = self.request::<ergohaven::GetWriteStatus>(&())?;
        }
    }

    // USB firmware may block accepting a request until its previous output is read.
    fn drain(&mut self, quiet: Duration) -> Result<()> {
        let deadline = Instant::now() + Duration::from_millis(500);
        loop {
            while self.frames.next(&mut self.rx).is_some() {}
            ensure!(Instant::now() < deadline, "Rynk input did not settle");
            let n = self
                .transport
                .receive(self.frames.tail(&mut self.rx), quiet)?;
            if n == 0 {
                return Ok(());
            }
            self.frames.commit(n);
        }
    }

    fn request<E: command::Endpoint>(&mut self, value: &E::Request) -> Result<E::Response> {
        let cmd = E::CMD.raw();
        let size = postcard::to_stdvec(value)?.len();
        ensure!(
            size <= self.max_payload,
            "Rynk request {cmd:#06x} too large"
        );
        self.seq = self.seq.wrapping_add(1).max(1);
        let header = RynkHeader {
            cmd: E::CMD,
            seq: self.seq,
        };
        let mut frame = vec![0; max_wire_size(RYNK_HEADER_SIZE + size)];
        let len = encode_frame(&mut frame, header, value)
            .map_err(|e| anyhow!("encoding Rynk request {cmd:#06x}: {e:?}"))?;
        self.drain(Duration::ZERO)?;
        self.transport.send(&frame[..len])?;

        let deadline = Instant::now() + TIMEOUT;
        loop {
            while let Some(n) = self.frames.next(&mut self.rx) {
                let frame = &self.rx[..n];
                let reply = RynkHeader::parse(frame.first_chunk().context("short Rynk frame")?);
                if reply.cmd.is_topic() || reply.seq != self.seq {
                    continue;
                }
                ensure!(
                    reply.cmd == E::CMD,
                    "wrong reply to Rynk command {cmd:#06x}"
                );
                let (result, rest) = postcard::take_from_bytes::<Result<E::Response, RynkError>>(
                    &frame[RYNK_HEADER_SIZE..],
                )?;
                ensure!(rest.is_empty(), "trailing data in Rynk reply {cmd:#06x}");
                return result.map_err(|e| anyhow!("Rynk command {cmd:#06x}: {e:?}"));
            }
            let wait = deadline.saturating_duration_since(Instant::now());
            ensure!(!wait.is_zero(), "Rynk command {cmd:#06x} timed out");
            let n = self
                .transport
                .receive(self.frames.tail(&mut self.rx), wait)
                .with_context(|| format!("reading Rynk reply {cmd:#06x}"))?;
            ensure!(n != 0, "Rynk command {cmd:#06x} timed out");
            self.frames.commit(n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ble_reports_preserve_frames_across_report_boundaries() {
        let mut frames = Deframer::new();
        let mut rx = [0; 128];
        for size in [31, 32, 33, 65] {
            // A single COBS segment followed by its delimiter.
            let mut wire = vec![42; size];
            wire[0] = (size - 1) as u8;
            wire[size - 1] = 0;
            for report in reports(&wire) {
                assert_eq!(report[0], 0);
                frames.tail(&mut rx)[..RYNK_HID_REPORT_SIZE].copy_from_slice(&report[1..]);
                frames.commit(RYNK_HID_REPORT_SIZE);
            }
            let n = frames.next(&mut rx).unwrap();
            assert_eq!(rx[..n], wire[1..size - 1]);
            assert_eq!(frames.next(&mut rx), None);
        }
    }
}
