// SPDX-FileCopyrightText: JR Lanteigne <root@dnim.dev>
// SPDX-License-Identifier: GPL-3.0-or-later
use super::{packet, Checksum, REPORT_LEN};
use serde::{Deserialize, Serialize};

pub const GET: u8 = 0xE5;
pub const SET: u8 = 0x65;

// Sub-ops, byte 1 of both opcodes.
pub const TRAVEL: u8 = 0;
pub const LIFT: u8 = 1;
pub const RT_PRESS: u8 = 2;
pub const RT_LIFT: u8 = 3;
pub const DKS_START: u8 = 4;
pub const MT_TIME: u8 = 5;
pub const DEAD_BOTTOM: u8 = 6;
pub const MODE: u8 = 7;
pub const DKS_ACTIONS: u8 = 8;
pub const SNAP_PARTNER: u8 = 9;
pub const DKS_ACTIONS_ALL: u8 = 10;
/// The switch model fitted, the vendor driver's enum (0 Outemu, 7
/// mechanical, 56 and 57 the TK75 TMR's magnetic pair). A byte column;
/// which codes a board takes is `DeviceSpec::switch_types`. The images
/// read apply 0..5 and treat the rest as 0.
pub const SWITCH_TYPE: u8 = 252;

/// `0x1B [flag]`, gen2 only: stream live travel. The handler stores the
/// byte to a RAM flag the key scan reads (2268 `0x80109ec`), so any
/// nonzero value starts it and a reboot forgets it. The sender writes the
/// USB input endpoint, so the stream is cable only. Issue #67.
pub const TRAVEL_STREAM: u8 = 0x1B;
/// The stream's input report: `[0x1B, lo, hi, slot]` under report ID 5 on
/// the board's `0xFFFF` input collection. Counts are `Columns::unit_mm`.
pub const TRAVEL_REPORT_ID: u8 = 5;

pub fn travel_stream_packet(on: bool) -> [u8; REPORT_LEN] {
    packet(TRAVEL_STREAM, &[on as u8], Checksum::Bit7)
}

/// One travel report as `(slot, counts)`; `None` for the other traffic
/// the collection carries. `data` is the report without its ID byte.
pub fn parse_travel(report_id: u8, data: &[u8]) -> Option<(u8, u16)> {
    if report_id != TRAVEL_REPORT_ID || data.len() < 4 || data[0] != TRAVEL_STREAM {
        return None;
    }
    Some((data[3], u16::from_le_bytes([data[1], data[2]])))
}

/// Bit 7 of the mode byte: rapid trigger on. Bits 0..6 pick the key's
/// kind.
pub const MODE_RAPID_TRIGGER: u8 = 0x80;
pub const KIND_NORMAL: u8 = 0;
pub const KIND_DKS: u8 = 2;
pub const KIND_MOD_TAP: u8 = 3;
pub const KIND_TOGGLE_HOLD: u8 = 4;
pub const KIND_TOGGLE_TAP: u8 = 5;
pub const KIND_SNAP: u8 = 7;

/// yc500 only. `0x1D [preset]` picks how the evaluator reads the key:
/// 0..2 are tables built into the firmware, 3 uses the columns. `0x9D`
/// answers `[9D, preset, 0 x6]`. Read out of 1618 (`0x010182e4`,
/// `0x0101830a`) and 1466 (`0x0101306a`, `0x01013086`).
pub const SET_PRESET: u8 = 0x1D;
pub const GET_PRESET: u8 = 0x9D;
pub const PRESET_CUSTOM: u8 = 3;

/// yc500 only. One record for every key (byte 5 set) or one slot (byte
/// 6). Handlers at 1466 `0x01013006` and 1618 `0x01017d76`; the apply
/// that fans it out sits at 1618 `0x010146f2`. Sets preset 3, saves.
pub const SET_GLOBAL: u8 = 0x1A;

/// The vendor's total travel for yc500 boards, tenths. The firmware
/// stores the bottom dead zone as a depth from the top; the vendor
/// shows 4.0 mm minus that.
const YC500_FULL_TRAVEL: i32 = 40;

/// Firmware clamps at gen2 apply, mirrored so the picture never lies:
/// travel below 0.10 mm becomes 0.15, a zero rapid-trigger step becomes
/// 0.01, a dead zone past 3.40 mm becomes 0.30. Counts from 2268 at
/// hundredths; the page's ranges keep every scale well inside them.
pub const GEN2_MIN_TRAVEL_MM: f64 = 0.10;
pub const GEN2_MIN_RT_MM: f64 = 0.01;
pub const GEN2_MAX_DEAD_MM: f64 = 3.40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Gen2,
    Yc500,
}

impl Format {
    pub fn slots(self) -> usize {
        match self {
            Format::Gen2 => 128,
            Format::Yc500 => 126,
        }
    }
}

/// One gen2 travel count in millimetres, by firmware version as the
/// vendor's driver scales it: tenths below 3.00, hundredths from 3.00,
/// half-hundredths from 5.00. 3708 `v507` doubles 2268 `v309`'s scan
/// constants and the TK75HE-V2 bottoms out near 810 counts (issue #67).
/// Every gen2 image read answers the version; without it the scale of
/// the images read is assumed.
pub fn gen2_unit_mm(revision: Option<u16>) -> f64 {
    match revision {
        Some(r) if r >= 0x0500 => 0.005,
        Some(r) if r < 0x0300 => 0.1,
        _ => 0.01,
    }
}

/// The column format and the size of one travel count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Columns {
    pub format: Format,
    pub unit_mm: f64,
}

impl Columns {
    pub fn gen2(revision: Option<u16>) -> Columns {
        Columns {
            format: Format::Gen2,
            unit_mm: gen2_unit_mm(revision),
        }
    }

    pub fn yc500() -> Columns {
        Columns {
            format: Format::Yc500,
            unit_mm: 0.1,
        }
    }

    pub fn for_board(family: &str, revision: Option<u16>) -> Option<Columns> {
        match family {
            "gen2" => Some(Columns::gen2(revision)),
            "yc500" => Some(Columns::yc500()),
            _ => None,
        }
    }

    pub fn slots(self) -> usize {
        self.format.slots()
    }

    pub fn wide(self, subop: u8) -> bool {
        self.format == Format::Gen2
            && matches!(
                subop,
                TRAVEL | LIFT | RT_PRESS | RT_LIFT | DKS_START | DEAD_BOTTOM
            )
    }

    /// Pages a GET of this column takes: wide columns are 256 bytes,
    /// byte columns 128 (126 on yc500, the second page spilling two
    /// bytes of the next column).
    pub fn get_pages(self, subop: u8) -> u8 {
        if self.wide(subop) {
            4
        } else {
            2
        }
    }

    /// One column out of its raw pages, one value a slot.
    pub fn decode(self, subop: u8, pages: &[u8]) -> Vec<u16> {
        if self.wide(subop) {
            (0..(pages.len() / 2).min(self.slots()))
                .map(|i| u16::from_le_bytes([pages[2 * i], pages[2 * i + 1]]))
                .collect()
        } else {
            pages
                .iter()
                .take(self.slots())
                .map(|&b| u16::from(b))
                .collect()
        }
    }

    pub fn to_wire(self, subop: u8, mm: f64) -> u16 {
        match self.format {
            Format::Gen2 => {
                let mm = match subop {
                    TRAVEL | LIFT | DKS_START => mm.max(GEN2_MIN_TRAVEL_MM),
                    RT_PRESS | RT_LIFT => mm.max(GEN2_MIN_RT_MM),
                    DEAD_BOTTOM => mm.clamp(0.0, GEN2_MAX_DEAD_MM),
                    _ => mm,
                };
                (mm / self.unit_mm).round().clamp(0.0, 65535.0) as u16
            }
            Format::Yc500 => {
                let tenths = (mm * 10.0).round() as i32;
                let b = match subop {
                    DEAD_BOTTOM => YC500_FULL_TRAVEL - tenths - 1,
                    DKS_START => tenths - 2,
                    _ => tenths - 1,
                };
                b.clamp(0, 255) as u16
            }
        }
    }

    pub fn to_mm(self, subop: u8, wire: u16) -> f64 {
        match self.format {
            Format::Gen2 => f64::from(wire) * self.unit_mm,
            Format::Yc500 => {
                let b = i32::from(wire);
                let tenths = match subop {
                    DEAD_BOTTOM => YC500_FULL_TRAVEL - (b + 1),
                    DKS_START => b + 2,
                    _ => b + 1,
                };
                f64::from(tenths.max(0)) / 10.0
            }
        }
    }

    pub fn get_payload(self, subop: u8, page: u8) -> [u8; 3] {
        [subop, 1, page]
    }

    /// One slot of one column. `value` is the u16 (wide) or the byte.
    pub fn set_one(self, subop: u8, slot: u8, last: bool, value: u16) -> Option<[u8; REPORT_LEN]> {
        if usize::from(slot) >= self.slots() {
            return None;
        }
        let mut buf = packet(SET, &[subop, 0, slot, last as u8], Checksum::Bit7);
        let bytes = value.to_le_bytes();
        buf[8] = bytes[0];
        if self.wide(subop) {
            buf[9] = bytes[1];
        }
        Some(buf)
    }

    /// One slot's four dynamic-keystroke action bytes. Single-slot only;
    /// the handler has no bulk form for this column.
    pub fn set_dks_actions(
        self,
        slot: u8,
        last: bool,
        actions: [u8; 4],
    ) -> Option<[u8; REPORT_LEN]> {
        if usize::from(slot) >= self.slots() {
            return None;
        }
        let mut buf = packet(SET, &[DKS_ACTIONS, 0, slot, last as u8], Checksum::Bit7);
        buf[8..12].copy_from_slice(&actions);
        Some(buf)
    }

    /// A whole column as bulk pages: 28 u16 or 56 bytes a page, the
    /// last page short, the `last` flag on the final page only.
    pub fn set_all(self, subop: u8, values: &[u16], last: bool) -> Vec<[u8; REPORT_LEN]> {
        let values = &values[..values.len().min(self.slots())];
        let wire: Vec<u8> = if self.wide(subop) {
            values.iter().flat_map(|v| v.to_le_bytes()).collect()
        } else {
            values.iter().map(|v| *v as u8).collect()
        };
        let pages = wire.chunks(56).collect::<Vec<_>>();
        let n = pages.len();
        pages
            .into_iter()
            .enumerate()
            .map(|(i, chunk)| {
                let final_page = i + 1 == n;
                let mut buf = packet(
                    SET,
                    &[subop, 1, i as u8, (last && final_page) as u8],
                    Checksum::Bit7,
                );
                buf[8..8 + chunk.len()].copy_from_slice(chunk);
                buf
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeySwitch {
    pub slot: u8,
    /// Bits 0..6 of the mode byte; 0 is a plain key.
    pub kind: u8,
    pub rapid_trigger: bool,
    pub travel: f64,
    pub lift: f64,
    pub rt_press: f64,
    pub rt_lift: f64,
    pub dead_bottom: f64,
    /// Dynamic keystroke: the second actuation point.
    #[serde(default)]
    pub dks_start: f64,
    /// Dynamic keystroke: one byte per sub-layer, four 2-bit cells.
    #[serde(default)]
    pub dks_actions: [u8; 4],
    /// Mod-tap: milliseconds held before the key counts as held.
    #[serde(default)]
    pub mt_time_ms: u16,
    /// Snap: the partner's slot, 255 for none.
    #[serde(default = "no_partner")]
    pub snap_partner: u8,
    /// Sub-op 252, the switch model code; 0 where the board lists none.
    #[serde(default)]
    pub switch_type: u8,
}

fn no_partner() -> u8 {
    0xFF
}

impl KeySwitch {
    pub fn mode_byte(&self) -> u8 {
        (self.kind & 0x7F)
            | if self.rapid_trigger {
                MODE_RAPID_TRIGGER
            } else {
                0
            }
    }

    /// Column value for a sub-op, clamped the way the firmware would.
    pub fn wire(&self, f: Columns, subop: u8) -> u16 {
        match subop {
            MODE => u16::from(self.mode_byte()),
            TRAVEL => f.to_wire(subop, self.travel),
            LIFT => f.to_wire(subop, self.lift),
            RT_PRESS => f.to_wire(subop, self.rt_press),
            RT_LIFT => f.to_wire(subop, self.rt_lift),
            DEAD_BOTTOM => f.to_wire(subop, self.dead_bottom),
            DKS_START => f.to_wire(subop, self.dks_start),
            MT_TIME => (self.mt_time_ms / 10).min(255),
            SNAP_PARTNER => u16::from(self.snap_partner),
            SWITCH_TYPE => u16::from(self.switch_type),
            _ => 0,
        }
    }
}

/// The `0x1A` record. Bytes as the 1618 handler stores them: 3 mode,
/// 4 travel, 5 all-keys flag, 6 slot, 8 release, 9 and 10 rapid
/// trigger, 11 dynamic keystroke start, 12..15 its actions, 16 mod-tap
/// time, 25 bottom dead zone. Bytes 1 and 2 are stored and never
/// read. Values are yc500 column bytes.
pub fn global_packet(key: &KeySwitch, all: bool) -> [u8; REPORT_LEN] {
    let f = Columns::yc500();
    let mut buf = packet(
        SET_GLOBAL,
        &[
            0,
            0,
            key.mode_byte(),
            key.wire(f, TRAVEL) as u8,
            all as u8,
            if all { 0 } else { key.slot },
        ],
        Checksum::Bit7,
    );
    buf[8] = key.wire(f, LIFT) as u8;
    buf[9] = key.wire(f, RT_PRESS) as u8;
    buf[10] = key.wire(f, RT_LIFT) as u8;
    buf[11] = key.wire(f, DKS_START) as u8;
    buf[12..16].copy_from_slice(&key.dks_actions);
    buf[16] = key.wire(f, MT_TIME) as u8;
    buf[25] = key.wire(f, DEAD_BOTTOM) as u8;
    buf
}

/// What the 1618 and 1466 apply routines write when there is no saved
/// block: 1.9 mm actuation, 2.9 release, 0.3 rapid trigger steps,
/// 0.6 mm dead zone, 0.4 mm dynamic start, 300 ms mod-tap.
pub fn yc500_default(slot: u8) -> KeySwitch {
    let f = Columns::yc500();
    KeySwitch {
        slot,
        kind: KIND_NORMAL,
        rapid_trigger: false,
        travel: f.to_mm(TRAVEL, 18),
        lift: f.to_mm(LIFT, 28),
        rt_press: f.to_mm(RT_PRESS, 2),
        rt_lift: f.to_mm(RT_LIFT, 2),
        dead_bottom: f.to_mm(DEAD_BOTTOM, 33),
        dks_start: f.to_mm(DKS_START, 2),
        dks_actions: [0; 4],
        mt_time_ms: 300,
        snap_partner: 0xFF,
        switch_type: 0,
    }
}

/// The columns one key's write touches: the plain six, then what its
/// kind needs, then the switch model when the board takes one.
pub fn columns_for(kind: u8, switch_type: bool) -> Vec<u8> {
    let mut cols = WRITE_COLUMNS.to_vec();
    match kind {
        KIND_DKS => cols.extend([DKS_START, DKS_ACTIONS]),
        KIND_MOD_TAP => cols.push(MT_TIME),
        KIND_SNAP => cols.push(SNAP_PARTNER),
        _ => {}
    }
    if switch_type {
        cols.push(SWITCH_TYPE);
    }
    cols
}

/// The columns a read fetches: the nine every board has, and the switch
/// model where the registry lists models for the board.
pub fn read_columns(switch_type: bool) -> Vec<u8> {
    let mut cols = READ_COLUMNS.to_vec();
    if switch_type {
        cols.push(SWITCH_TYPE);
    }
    cols
}

/// The travel columns a plain write touches, in the vendor's order,
/// mode first.
pub const WRITE_COLUMNS: [u8; 6] = [MODE, TRAVEL, LIFT, RT_PRESS, RT_LIFT, DEAD_BOTTOM];

pub const READ_COLUMNS: [u8; 9] = [
    MODE,
    TRAVEL,
    LIFT,
    RT_PRESS,
    RT_LIFT,
    DEAD_BOTTOM,
    DKS_START,
    MT_TIME,
    SNAP_PARTNER,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchSettings {
    pub format: Format,
    pub unit_mm: f64,
    pub keys: Vec<KeySwitch>,
}

/// Columns as read, keyed by sub-op, into per-key records. `dks_all`
/// is the sub-op 10 read: four blocks of one byte a slot.
pub fn assemble(f: Columns, columns: &[(u8, Vec<u16>)], dks_all: &[u8]) -> SwitchSettings {
    let col = |subop: u8, s: usize| -> u16 {
        columns
            .iter()
            .find(|(op, _)| *op == subop)
            .and_then(|(_, v)| v.get(s).copied())
            .unwrap_or(0)
    };
    let block = f.slots();
    let keys = (0..f.slots())
        .map(|s| {
            let mode = col(MODE, s) as u8;
            let mut actions = [0u8; 4];
            for (i, a) in actions.iter_mut().enumerate() {
                *a = dks_all.get(i * block + s).copied().unwrap_or(0);
            }
            KeySwitch {
                slot: s as u8,
                kind: mode & 0x7F,
                rapid_trigger: mode & MODE_RAPID_TRIGGER != 0,
                travel: f.to_mm(TRAVEL, col(TRAVEL, s)),
                lift: f.to_mm(LIFT, col(LIFT, s)),
                rt_press: f.to_mm(RT_PRESS, col(RT_PRESS, s)),
                rt_lift: f.to_mm(RT_LIFT, col(RT_LIFT, s)),
                dead_bottom: f.to_mm(DEAD_BOTTOM, col(DEAD_BOTTOM, s)),
                dks_start: f.to_mm(DKS_START, col(DKS_START, s)),
                dks_actions: actions,
                mt_time_ms: col(MT_TIME, s) * 10,
                snap_partner: col(SNAP_PARTNER, s) as u8,
                switch_type: col(SWITCH_TYPE, s) as u8,
            }
        })
        .collect();
    SwitchSettings {
        format: f.format,
        unit_mm: f.unit_mm,
        keys,
    }
}

/// Columns a backup may write as bulk pages, the ones a write to every key
/// already uses, mode first.
const RESTORE_BULK: [u8; 7] = [
    MODE,
    TRAVEL,
    LIFT,
    RT_PRESS,
    RT_LIFT,
    DEAD_BOTTOM,
    SWITCH_TYPE,
];

/// Columns a backup writes one slot at a time, as a single-key write does.
const RESTORE_SINGLE: [u8; 3] = [DKS_START, MT_TIME, SNAP_PARTNER];

/// One column of raw counts, one value a slot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedColumn {
    pub subop: u8,
    pub values: Vec<u16>,
}

/// One profile's switch settings as the board holds them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSwitchProfile {
    pub profile: u8,
    pub columns: Vec<SavedColumn>,
    /// Dynamic keystroke actions: four blocks of one byte a slot.
    pub dks_actions: Vec<u8>,
    /// yc500 only: the preset the board was on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<u8>,
    /// Keymap sub-layers 1..3, 512 bytes each: what dynamic keystroke,
    /// mod-tap and toggle keys send.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_layers: Vec<Vec<u8>>,
}

/// Switch settings in a config file. Counts mean nothing without the column
/// format and the size of one count, so both are kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSwitches {
    pub format: Format,
    pub unit_mm: f64,
    pub profiles: Vec<SavedSwitchProfile>,
}

impl SavedSwitches {
    pub fn matches(&self, f: Columns) -> bool {
        self.format == f.format && (self.unit_mm - f.unit_mm).abs() < 1e-9
    }
}

impl SavedSwitchProfile {
    fn column(&self, subop: u8) -> Option<&[u16]> {
        self.columns
            .iter()
            .find(|c| c.subop == subop)
            .map(|c| c.values.as_slice())
    }

    /// Whether every column is the right length and every value fits. A
    /// config file can be edited by hand, and a long column would run into
    /// the next one.
    pub fn check(&self, f: Columns) -> Result<(), String> {
        for c in &self.columns {
            if c.values.len() != f.slots() {
                return Err(format!("switch column {} has the wrong length", c.subop));
            }
            if !f.wide(c.subop) && c.values.iter().any(|&v| v > 255) {
                return Err(format!("switch column {} has a value over 255", c.subop));
            }
        }
        if !self.key_layers.is_empty()
            && (self.key_layers.len() != 3 || self.key_layers.iter().any(|l| l.len() != 512))
        {
            return Err("extra key layers have the wrong size".into());
        }
        if self.dks_actions.len() != 4 * f.slots() {
            return Err("dynamic keystroke actions have the wrong length".into());
        }
        if let (Some(modes), Some(partners)) = (self.column(MODE), self.column(SNAP_PARTNER)) {
            let stray = modes
                .iter()
                .zip(partners)
                .any(|(&m, &p)| m & 0x7F == u16::from(KIND_SNAP) && usize::from(p) >= f.slots());
            if stray {
                return Err("snap partner out of range".into());
            }
        }
        Ok(())
    }
}

/// The half of a key's plain settings that one tab shows and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    Actuation,
    RapidTrigger,
}

impl Group {
    /// The columns this group writes, plus the switch model when one is
    /// being set.
    pub fn columns(self, model: bool) -> Vec<u8> {
        let mut cols = match self {
            Group::Actuation => vec![TRAVEL, LIFT, DEAD_BOTTOM],
            Group::RapidTrigger => vec![MODE, RT_PRESS, RT_LIFT],
        };
        if model {
            cols.push(SWITCH_TYPE);
        }
        cols
    }
}

/// `current` with one group of `key`'s settings on the picked slots. Each
/// slot keeps its kind and everything outside the group.
pub fn with_selection(
    f: Columns,
    current: &SavedSwitchProfile,
    slots: &[u8],
    key: &KeySwitch,
    group: Group,
    model: Option<u8>,
) -> Result<SavedSwitchProfile, String> {
    current.check(f)?;
    if slots.is_empty() || slots.iter().any(|&s| usize::from(s) >= f.slots()) {
        return Err("pick keys on this board".into());
    }
    let cols = group.columns(model.is_some());
    let mut target = current.clone();
    for c in &mut target.columns {
        if !cols.contains(&c.subop) {
            continue;
        }
        for &slot in slots {
            let v = &mut c.values[usize::from(slot)];
            *v = match c.subop {
                MODE => {
                    let rt = if key.rapid_trigger {
                        MODE_RAPID_TRIGGER
                    } else {
                        0
                    };
                    (*v & 0x7F) | u16::from(rt)
                }
                SWITCH_TYPE => u16::from(model.unwrap_or(0)),
                subop => key.wire(f, subop),
            };
        }
    }
    Ok(target)
}

/// The packets that turn `current` into `target`, in order. Only columns and
/// slots that differ are written, and only the final packet carries the
/// flag that saves to flash. Empty when nothing differs.
pub fn restore_packets(
    f: Columns,
    current: &SavedSwitchProfile,
    target: &SavedSwitchProfile,
) -> Result<Vec<[u8; REPORT_LEN]>, String> {
    current.check(f)?;
    target.check(f)?;
    enum Op<'a> {
        Bulk(u8, &'a [u16]),
        One(u8, u8, u16),
        Actions(u8, [u8; 4]),
    }
    let mut ops = Vec::new();
    for subop in RESTORE_BULK {
        if let (Some(now), Some(want)) = (current.column(subop), target.column(subop)) {
            if now != want {
                ops.push(Op::Bulk(subop, want));
            }
        }
    }
    for subop in RESTORE_SINGLE {
        if let (Some(now), Some(want)) = (current.column(subop), target.column(subop)) {
            for (slot, (a, b)) in now.iter().zip(want).enumerate() {
                if a != b {
                    ops.push(Op::One(subop, slot as u8, *b));
                }
            }
        }
    }
    let n = f.slots();
    for slot in 0..n {
        let pick = |p: &SavedSwitchProfile| -> [u8; 4] {
            std::array::from_fn(|i| p.dks_actions[i * n + slot])
        };
        if pick(current) != pick(target) {
            ops.push(Op::Actions(slot as u8, pick(target)));
        }
    }
    let count = ops.len();
    let mut out = Vec::new();
    for (i, op) in ops.into_iter().enumerate() {
        let last = i + 1 == count;
        match op {
            Op::Bulk(subop, values) => out.extend(f.set_all(subop, values, last)),
            Op::One(subop, slot, value) => out.extend(f.set_one(subop, slot, last, value)),
            Op::Actions(slot, actions) => out.extend(f.set_dks_actions(slot, last, actions)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> KeySwitch {
        KeySwitch {
            slot: 0,
            kind: 0,
            rapid_trigger: true,
            travel: 0.05,
            lift: 1.0,
            rt_press: 0.0,
            rt_lift: 0.3,
            dead_bottom: 9.0,
            dks_start: 0.7,
            dks_actions: [0; 4],
            mt_time_ms: 300,
            snap_partner: 0xFF,
            switch_type: 7,
        }
    }

    #[test]
    fn single_slot_packet_matches_the_handler() {
        let g = Columns::gen2(Some(0x0309));
        let p = g.set_one(TRAVEL, 5, true, 200).unwrap();
        assert_eq!(&p[..5], &[SET, TRAVEL, 0, 5, 1]);
        assert_eq!((p[8], p[9]), (200, 0));
        assert_eq!(
            p[7],
            0xFF - (p[..7].iter().map(|&b| u32::from(b)).sum::<u32>() & 0xFF) as u8
        );
        assert!(
            g.set_one(TRAVEL, 128, true, 1).is_none(),
            "slot 128 would hit the hi array"
        );
        let m = g.set_one(MODE, 3, false, 0x80).unwrap();
        assert_eq!((m[4], m[8], m[9]), (0, 0x80, 0));
        let y = Columns::yc500();
        assert!(
            y.set_one(TRAVEL, 126, true, 1).is_none(),
            "1618 keeps 126 slots"
        );
        let p = y.set_one(TRAVEL, 125, true, 0x1FF).unwrap();
        assert_eq!((p[8], p[9]), (0xFF, 0), "yc500 columns are bytes");
        let d = g.set_dks_actions(7, true, [1, 2, 3, 4]).unwrap();
        assert_eq!(&d[..5], &[SET, DKS_ACTIONS, 0, 7, 1]);
        assert_eq!(&d[8..12], &[1, 2, 3, 4]);
    }

    #[test]
    fn bulk_pages_are_28_wide_or_56_narrow_with_last_on_the_final_page() {
        let g = Columns::gen2(Some(0x0309));
        let vals = [200u16; 128];
        let wide = g.set_all(TRAVEL, &vals, true);
        assert_eq!(wide.len(), 5);
        assert_eq!(wide[4][3], 4);
        assert!(wide[..4].iter().all(|p| p[4] == 0) && wide[4][4] == 1);
        assert_eq!(&wide[0][8..12], &[200, 0, 200, 0]);
        let narrow = g.set_all(MODE, &[0x80; 128], false);
        assert_eq!(narrow.len(), 3);
        assert!(narrow.iter().all(|p| p[4] == 0));
        assert_eq!(narrow[2][8 + 15], 0x80);
        assert_eq!(narrow[2][8 + 16], 0);
        // 1618: 56, 56, 14.
        let y = Columns::yc500().set_all(TRAVEL, &[18; 128], true);
        assert_eq!(y.len(), 3);
        assert_eq!(y[2][8 + 13], 18);
        assert_eq!(y[2][8 + 14], 0);
        assert_eq!(y[2][4], 1);
    }

    #[test]
    fn gen2_units_and_clamps_follow_the_firmware() {
        let g = Columns::gen2(Some(0x0309));
        assert_eq!(g.to_wire(TRAVEL, 2.0), 200);
        assert_eq!(g.to_mm(TRAVEL, 50), 0.5);
        let k = key();
        assert_eq!(k.wire(g, TRAVEL), 10);
        assert_eq!(k.wire(g, RT_PRESS), 1);
        assert_eq!(k.wire(g, DEAD_BOTTOM), 340);
        assert_eq!(k.wire(g, MODE), 0x80);
        assert_eq!(k.wire(g, DKS_START), 70);
        assert_eq!(k.wire(g, MT_TIME), 30);
        assert_eq!(k.wire(g, SNAP_PARTNER), 0xFF);
        assert_eq!(k.wire(g, SWITCH_TYPE), 7);
        let p = g.set_one(SWITCH_TYPE, 3, true, 57).unwrap();
        assert_eq!(
            (&p[..5], p[8], p[9]),
            (&[SET, SWITCH_TYPE, 0, 3, 1][..], 57, 0)
        );
        assert_eq!(g.decode(TRAVEL, &[0u8; 256]).len(), 128);
    }

    #[test]
    fn travel_stream_is_one_flag_and_a_five_byte_report() {
        let on = travel_stream_packet(true);
        assert_eq!(&on[..3], &[TRAVEL_STREAM, 1, 0]);
        assert_eq!(travel_stream_packet(false)[1], 0);
        assert_eq!(parse_travel(5, &[0x1B, 0x2A, 0x03, 7]), Some((7, 0x032A)));
        assert_eq!(parse_travel(5, &[0x1B, 0, 0, 7]), Some((7, 0)));
        assert_eq!(parse_travel(5, &[0x0F, 1, 0]), None);
        assert_eq!(parse_travel(6, &[0x1B, 0x2A, 0x03, 7]), None);
    }

    #[test]
    fn gen2_scale_follows_the_firmware_version() {
        assert_eq!(Columns::gen2(Some(0x0200)).unit_mm, 0.1);
        assert_eq!(Columns::gen2(Some(0x0309)).unit_mm, 0.01);
        assert_eq!(Columns::gen2(Some(0x0507)).unit_mm, 0.005);
        assert_eq!(Columns::gen2(None).unit_mm, 0.01);
        let g = Columns::gen2(Some(0x0507));
        assert_eq!(g.to_wire(TRAVEL, 2.0), 400);
        assert!((g.to_mm(TRAVEL, 810) - 4.05).abs() < 1e-9);
        assert_eq!(g.format, Format::Gen2);
    }

    /// 1618 evaluator: a key fires when live travel (tenths) exceeds the
    /// byte, so the 18/28 defaults are 1.9 and 2.9 mm and the dead
    /// zone byte 33 is 4.0 - 3.4 = 0.6 mm from the bottom.
    #[test]
    fn yc500_units_carry_the_one_tenth_offset() {
        let y = Columns::yc500();
        assert_eq!(y.to_mm(TRAVEL, 18), 1.9);
        assert_eq!(y.to_mm(LIFT, 28), 2.9);
        assert_eq!(y.to_mm(RT_PRESS, 2), 0.3);
        assert_eq!(y.to_mm(DEAD_BOTTOM, 33), 0.6);
        assert_eq!(y.to_mm(DKS_START, 2), 0.4);
        assert_eq!(y.to_wire(TRAVEL, 1.9), 18);
        assert_eq!(y.to_wire(TRAVEL, 0.0), 0);
        assert_eq!(y.to_wire(DEAD_BOTTOM, 0.6), 33);
        assert_eq!(y.to_wire(DKS_START, 0.4), 2);
        let pages = [7u8; 128];
        assert_eq!(y.decode(TRAVEL, &pages).len(), 126);
        assert_eq!(y.get_pages(TRAVEL), 2);
        assert_eq!(Columns::gen2(None).get_pages(TRAVEL), 4);
    }

    #[test]
    fn global_record_lands_where_the_1618_handler_reads() {
        let mut k = yc500_default(9);
        k.rapid_trigger = true;
        k.kind = KIND_MOD_TAP;
        let p = global_packet(&k, false);
        assert_eq!(&p[..7], &[SET_GLOBAL, 0, 0, 0x83, 18, 0, 9]);
        assert_eq!(&p[8..12], &[28, 2, 2, 2]);
        assert_eq!(p[16], 30);
        assert_eq!(p[25], 33);
        assert_eq!(global_packet(&k, true)[5..7], [1, 0]);
        assert_eq!(columns_for(KIND_DKS, false).len(), 8);
        assert_eq!(columns_for(KIND_NORMAL, false).len(), 6);
        assert_eq!(columns_for(KIND_NORMAL, true).last(), Some(&SWITCH_TYPE));
        assert_eq!(read_columns(false).len(), 9);
        assert_eq!(read_columns(true).last(), Some(&SWITCH_TYPE));
    }

    #[test]
    fn assemble_reads_dks_blocks_by_format() {
        let mut dks = vec![0u8; 512];
        dks[128 * 2 + 5] = 0x55;
        let s = assemble(
            Columns::gen2(Some(0x0309)),
            &[(MODE, vec![0x82; 128]), (SWITCH_TYPE, vec![7; 128])],
            &dks,
        );
        assert_eq!(s.keys[5].dks_actions, [0, 0, 0x55, 0]);
        assert_eq!(s.keys[5].switch_type, 7);
        assert_eq!(s.keys[5].kind, KIND_DKS);
        assert!(s.keys[5].rapid_trigger);
        let mut dks = vec![0u8; 504];
        dks[126 * 3 + 1] = 9;
        let s = assemble(Columns::yc500(), &[], &dks);
        assert_eq!(s.keys.len(), 126);
        assert_eq!(s.keys[1].dks_actions[3], 9);
        assert_eq!(s.unit_mm, 0.1);
    }

    fn saved(f: Columns) -> SavedSwitchProfile {
        SavedSwitchProfile {
            profile: 0,
            columns: read_columns(false)
                .into_iter()
                .map(|subop| SavedColumn {
                    subop,
                    values: vec![0; f.slots()],
                })
                .collect(),
            dks_actions: vec![0; 4 * f.slots()],
            preset: None,
            key_layers: Vec::new(),
        }
    }

    fn set(p: &mut SavedSwitchProfile, subop: u8, slot: usize, v: u16) {
        p.columns
            .iter_mut()
            .find(|c| c.subop == subop)
            .unwrap()
            .values[slot] = v;
    }

    #[test]
    fn restore_writes_nothing_when_nothing_differs() {
        let f = Columns::gen2(Some(0x0306));
        assert!(restore_packets(f, &saved(f), &saved(f)).unwrap().is_empty());
    }

    #[test]
    fn restore_saves_to_flash_once_on_the_final_packet() {
        let f = Columns::gen2(Some(0x0306));
        let now = saved(f);
        let mut want = saved(f);
        set(&mut want, TRAVEL, 3, 200);
        set(&mut want, SNAP_PARTNER, 4, 9);
        want.dks_actions[128 + 7] = 5;
        let p = restore_packets(f, &now, &want).unwrap();
        // Five bulk pages of travel, one slot of partner, one of actions.
        assert_eq!(p.len(), 7);
        assert!(p[..6].iter().all(|p| p[4] == 0));
        assert_eq!(p[6][4], 1);
        assert_eq!(&p[0][..3], &[SET, TRAVEL, 1]);
        assert_eq!(&p[5][..4], &[SET, SNAP_PARTNER, 0, 4]);
        assert_eq!(&p[6][..4], &[SET, DKS_ACTIONS, 0, 7]);
        assert_eq!(&p[6][8..12], &[0, 5, 0, 0]);
    }

    #[test]
    fn restore_refuses_a_column_that_would_overrun() {
        let f = Columns::gen2(Some(0x0306));
        let mut want = saved(f);
        want.columns[1].values.push(0);
        assert!(restore_packets(f, &saved(f), &want).is_err());
        let mut want = saved(f);
        set(&mut want, MODE, 0, 256);
        assert!(restore_packets(f, &saved(f), &want).is_err());
        let mut want = saved(f);
        set(&mut want, MODE, 0, u16::from(KIND_SNAP));
        set(&mut want, SNAP_PARTNER, 0, 200);
        assert!(restore_packets(f, &saved(f), &want).is_err());
        let mut want = saved(f);
        want.dks_actions.pop();
        assert!(restore_packets(f, &saved(f), &want).is_err());
    }

    #[test]
    fn saved_counts_only_fit_the_scale_they_were_read_at() {
        let s = SavedSwitches {
            format: Format::Gen2,
            unit_mm: 0.01,
            profiles: Vec::new(),
        };
        assert!(s.matches(Columns::gen2(Some(0x0306))));
        assert!(!s.matches(Columns::gen2(Some(0x0507))));
        assert!(!s.matches(Columns::yc500()));
    }

    #[test]
    fn a_selection_changes_only_the_picked_slots_and_keeps_their_kind() {
        let f = Columns::gen2(Some(0x0306));
        let mut now = saved(f);
        set(&mut now, MODE, 2, u16::from(KIND_SNAP));
        set(&mut now, SNAP_PARTNER, 2, 3);
        let key = KeySwitch {
            slot: 0,
            kind: 0,
            rapid_trigger: true,
            travel: 2.0,
            lift: 1.8,
            rt_press: 0.15,
            rt_lift: 0.15,
            dead_bottom: 0.3,
            dks_start: 0.0,
            dks_actions: [0; 4],
            mt_time_ms: 0,
            snap_partner: 255,
            switch_type: 0,
        };
        let col = |p: &SavedSwitchProfile, s| p.column(s).unwrap().to_vec();
        let pick = |g| with_selection(f, &now, &[2, 9], &key, g, None).unwrap();

        let rt = pick(Group::RapidTrigger);
        assert_eq!(col(&rt, MODE)[2], u16::from(KIND_SNAP | MODE_RAPID_TRIGGER));
        assert_eq!(col(&rt, RT_PRESS)[9], 15);
        assert_eq!(col(&rt, TRAVEL), col(&now, TRAVEL));

        let act = pick(Group::Actuation);
        assert_eq!(col(&act, TRAVEL)[9], 200);
        assert_eq!(col(&act, TRAVEL)[1], 0);
        assert_eq!(col(&act, MODE), col(&now, MODE));
        assert_eq!(col(&act, RT_PRESS), col(&now, RT_PRESS));
        assert_eq!(col(&act, SNAP_PARTNER), col(&now, SNAP_PARTNER));

        let p = restore_packets(f, &now, &act).unwrap();
        assert_eq!(p.iter().filter(|p| p[4] == 1).count(), 1);
        let none = |slots: &[u8]| with_selection(f, &now, slots, &key, Group::Actuation, None);
        assert!(none(&[]).is_err());
        assert!(none(&[128]).is_err());
    }
}
