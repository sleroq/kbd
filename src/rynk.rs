use std::io::{ErrorKind, Read};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, ensure};
use nusb::descriptors::TransferType;
use nusb::io::EndpointRead;
use nusb::transfer::{Bulk, Direction, In, Out};
use nusb::{Endpoint, MaybeFuture};
use rmk_types::action::KeyAction;
use rmk_types::protocol::rynk::{
    Deframer, GetKeymapBulkRequest, KeyPosition, ProtocolVersion, RYNK_HEADER_SIZE,
    RYNK_USB_INTERFACE_CLASS, RYNK_USB_INTERFACE_PROTOCOL, RYNK_USB_INTERFACE_SUBCLASS, RynkError,
    RynkHeader, SetKeyRequest, command, encode_frame, ergohaven, max_wire_size,
};

use crate::layout::Model;
const SHAPE: (u8, u8, u8) = (16, 6, 6);
const TIMEOUT: Duration = Duration::from_secs(8);

pub struct Board {
    reader: EndpointRead<Bulk>,
    writer: Endpoint<Bulk, Out>,
    rx: Vec<u8>,
    frames: Deframer,
    seq: u8,
    max_payload: usize,
}

pub fn open() -> Result<Board> {
    let mut boards = nusb::list_devices().wait()?.filter_map(|device| {
        if (device.vendor_id(), device.product_id()) != (0xe126, 0x0036) {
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
    let mut board = Board {
        reader: EndpointRead::new(input, 4096),
        writer: interface.endpoint(address(Direction::Out)?)?,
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
        self.reader.set_read_timeout(quiet);
        loop {
            while self.frames.next(&mut self.rx).is_some() {}
            ensure!(Instant::now() < deadline, "Rynk USB input did not settle");
            match self.reader.read(self.frames.tail(&mut self.rx)) {
                Ok(0) => return Ok(()),
                Ok(n) => self.frames.commit(n),
                Err(e) if e.kind() == ErrorKind::TimedOut => return Ok(()),
                Err(e) => return Err(e.into()),
            }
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
        let mut buffer = self.writer.allocate(len);
        buffer.extend_from_slice(&frame[..len]);
        let sent = self.writer.transfer_blocking(buffer, TIMEOUT);
        sent.status.context("writing Rynk request")?;
        ensure!(sent.actual_len == len, "short Rynk USB write");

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
            self.reader.set_read_timeout(wait);
            let n = self
                .reader
                .read(self.frames.tail(&mut self.rx))
                .with_context(|| format!("reading Rynk reply {cmd:#06x}"))?;
            self.frames.commit(n);
        }
    }
}
