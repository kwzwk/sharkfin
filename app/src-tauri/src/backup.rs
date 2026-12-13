// SPDX-FileCopyrightText: JR Lanteigne <root@dnim.dev>
// SPDX-License-Identifier: GPL-3.0-or-later
//! Switch and macro exchanges that take more than one report: what a config
//! file reads and writes back, and writes to a picked set of keys. Both
//! backends call these.

use crate::ops;
use crate::protocol::hall::{self, SavedColumn, SavedSwitchProfile, SavedSwitches};
use crate::protocol::{self, cmd, Checksum, FamilyCmds, MACRO_BYTES, MACRO_SLOTS};
use crate::registry::DeviceSpec;
use crate::wire::{Wire, WireError};

/// The waits a restore keeps, from the backend that owns them.
#[derive(Clone, Copy)]
pub struct Pace {
    /// After a profile switch, which lands in flash and gets no ack.
    pub profile_ms: u64,
    pub page_ms: u64,
    /// Between single-key writes.
    pub key_ms: u64,
    /// After a write that saves to flash.
    pub settle_ms: u64,
    /// Before a write that saves to flash.
    pub cooldown_ms: u64,
}

/// Several keys of one layer, as when a layout is dropped on it. Keys that
/// already hold their value are not written. Returns how many were, and
/// whether the board turned out to need whole-layer uploads.
#[allow(clippy::too_many_arguments)]
pub async fn write_keys<W: Wire>(
    w: &W,
    fc: &'static FamilyCmds,
    spec: &DeviceSpec,
    profile: u8,
    fn_layer: bool,
    keys: &[(u8, [u8; 4])],
    pace: Pace,
) -> Result<(usize, bool), WireError> {
    if keys.iter().any(|(slot, _)| *slot >= 128) {
        return Err(WireError::Protocol("key slot out of range".into()));
    }
    let wire = if fn_layer {
        profile
    } else {
        protocol::yc500_profile_slot(ops::scaled_profiles(spec), profile, 0)
    };
    let current = ops::read_matrix(w, fc, wire, 0, fn_layer).await?;
    let mut matrix: [u8; 512] = current
        .try_into()
        .map_err(|_| WireError::Protocol("keymap read came back short".into()))?;
    let differ: Vec<(u8, [u8; 4])> = keys
        .iter()
        .copied()
        .filter(|(slot, value)| matrix[usize::from(*slot) * 4..][..4] != value[..])
        .collect();
    if differ.is_empty() {
        return Ok((0, spec.bulk_keymap));
    }
    if !spec.bulk_keymap {
        let mut dropped = false;
        for (i, &(slot, value)) in differ.iter().enumerate() {
            if i == 0 {
                // The first write is read back, as a single key's is.
                if !ops::write_slot_checked(w, fc, wire, 0, slot, value, fn_layer).await? {
                    if !ops::bulk_fallback_allowed(spec, 0, slot) {
                        return Err(WireError::Protocol(format!(
                            "{} did not take the key write",
                            spec.label()
                        )));
                    }
                    dropped = true;
                    w.sleep_ms(pace.cooldown_ms).await;
                    break;
                }
            } else {
                w.send(&ops::key_write_packet(fc, wire, 0, slot, value, fn_layer)?)
                    .await?;
            }
            w.sleep_ms(pace.key_ms).await;
        }
        if !dropped {
            return Ok((differ.len(), false));
        }
    }
    for &(slot, value) in &differ {
        if slot >= 126 {
            return Err(WireError::Protocol(format!(
                "slot {slot} is past what this board's keymap upload carries"
            )));
        }
        matrix[usize::from(slot) * 4..][..4].copy_from_slice(&value);
    }
    let flash = ops::FlashPace {
        page_gap_ms: pace.page_ms,
        settle_ms: pace.settle_ms,
    };
    ops::write_layer_bulk(w, fc, wire, &matrix, fn_layer, flash).await?;
    Ok((differ.len(), true))
}

/// What a restore needs to know about the connected board's switches.
#[derive(Clone, Copy)]
pub struct SwitchBoard {
    pub fc: &'static FamilyCmds,
    pub columns: hall::Columns,
    pub scaled_profiles: bool,
    pub profiles: u8,
    /// The registry lists switch models for the board.
    pub switch_type: bool,
    /// yc500 keeps a preset beside the columns.
    pub preset: bool,
    /// The board takes single-key writes to the extra layers.
    pub key_layers: bool,
}

async fn read_column<W: Wire>(
    w: &W,
    f: hall::Columns,
    subop: u8,
) -> Result<SavedColumn, WireError> {
    let mut raw = Vec::with_capacity(256);
    for page in 0..f.get_pages(subop) {
        raw.extend_from_slice(
            &w.read_raw_page(hall::GET, &f.get_payload(subop, page), Checksum::Bit7)
                .await?,
        );
    }
    Ok(SavedColumn {
        subop,
        values: f.decode(subop, &raw),
    })
}

/// One group of `key`'s settings on every picked slot, saved to flash once.
/// Columns that already hold them are not written.
pub async fn write_selection<W: Wire>(
    w: &W,
    f: hall::Columns,
    slots: &[u8],
    key: &hall::KeySwitch,
    group: hall::Group,
    model: Option<u8>,
    pace: Pace,
) -> Result<(), WireError> {
    let mut columns = Vec::new();
    for subop in group.columns(model.is_some()) {
        columns.push(read_column(w, f, subop).await?);
    }
    let current = SavedSwitchProfile {
        profile: 0,
        columns,
        dks_actions: vec![0; 4 * f.slots()],
        preset: None,
        key_layers: Vec::new(),
    };
    let target =
        hall::with_selection(f, &current, slots, key, group, model).map_err(WireError::Protocol)?;
    let packets = hall::restore_packets(f, &current, &target).map_err(WireError::Protocol)?;
    if packets.is_empty() {
        return Ok(());
    }
    for p in &packets {
        w.send(p).await?;
        w.sleep_ms(pace.page_ms).await;
    }
    w.sleep_ms(pace.settle_ms).await;
    Ok(())
}

/// One profile's switch settings, from whichever profile the board is on.
async fn read_profile<W: Wire>(
    w: &W,
    board: SwitchBoard,
    profile: u8,
) -> Result<SavedSwitchProfile, WireError> {
    let f = board.columns;
    let mut columns = Vec::new();
    for subop in hall::read_columns(board.switch_type) {
        columns.push(read_column(w, f, subop).await?);
    }
    let mut dks_actions = Vec::with_capacity(4 * f.slots());
    for block in 0..4u8 {
        let mut raw = Vec::with_capacity(128);
        for page in [2 * block, 2 * block + 1] {
            raw.extend_from_slice(
                &w.read_raw_page(
                    hall::GET,
                    &f.get_payload(hall::DKS_ACTIONS_ALL, page),
                    Checksum::Bit7,
                )
                .await?,
            );
        }
        dks_actions.extend_from_slice(&raw[..f.slots()]);
    }
    let preset = if board.preset {
        let reply = w.roundtrip(hall::GET_PRESET, &[], Checksum::Bit7).await?;
        (reply[1] <= hall::PRESET_CUSTOM).then_some(reply[1])
    } else {
        None
    };
    let mut key_layers = Vec::new();
    if board.key_layers {
        for sublayer in 1..4u8 {
            let wire = protocol::yc500_profile_slot(board.scaled_profiles, profile, sublayer);
            key_layers.push(ops::read_matrix(w, board.fc, wire, sublayer, false).await?);
        }
    }
    Ok(SavedSwitchProfile {
        key_layers,
        profile,
        columns,
        dks_actions,
        preset,
    })
}

/// The profile byte the board reports, as sent on the wire.
async fn current_profile<W: Wire>(w: &W, fc: &'static FamilyCmds) -> Result<u8, WireError> {
    Ok(w.roundtrip(fc.get_profile, &[], Checksum::Bit7).await?[1])
}

async fn select_profile<W: Wire>(
    w: &W,
    fc: &'static FamilyCmds,
    wire: u8,
    pace: Pace,
) -> Result<(), WireError> {
    w.send(&protocol::packet(fc.set_profile, &[wire], Checksum::Bit7))
        .await?;
    w.sleep_ms(pace.profile_ms).await;
    if current_profile(w, fc).await? != wire {
        return Err(WireError::Protocol(
            "the board did not take the profile switch".into(),
        ));
    }
    Ok(())
}

/// Switch settings of every profile. The board only answers for the profile
/// it is on, so each is selected in turn and the first one put back. With
/// `can_switch` false only the current profile is read.
pub async fn read_switches<W: Wire>(
    w: &W,
    board: SwitchBoard,
    can_switch: bool,
    pace: Pace,
) -> Result<SavedSwitches, WireError> {
    let start = current_profile(w, board.fc).await?;
    let start_profile = protocol::yc500_profile_from_slot(board.scaled_profiles, start);
    let wanted: Vec<u8> = if can_switch && board.profiles > 1 {
        (0..board.profiles).collect()
    } else {
        vec![start_profile]
    };
    let mut on = start;
    let mut profiles = Vec::new();
    let mut failed = None;
    for p in wanted {
        let wire = protocol::yc500_profile_slot(board.scaled_profiles, p, 0);
        let read = async {
            if wire != on {
                // Assume the switch happened until it is put back.
                on = wire;
                select_profile(w, board.fc, wire, pace).await?;
            }
            read_profile(w, board, p).await
        }
        .await;
        match read {
            Ok(r) => profiles.push(r),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    // A stalled board takes nothing more.
    if on != start && !failed.as_ref().is_some_and(WireError::is_stall) {
        select_profile(w, board.fc, start, pace).await?;
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(SavedSwitches {
            format: board.columns.format,
            unit_mm: board.columns.unit_mm,
            profiles,
        }),
    }
}

async fn restore_profile<W: Wire>(
    w: &W,
    board: SwitchBoard,
    target: &SavedSwitchProfile,
    pace: Pace,
    wait_first: bool,
) -> Result<bool, WireError> {
    let current = read_profile(w, board, target.profile).await?;
    let packets =
        hall::restore_packets(board.columns, &current, target).map_err(WireError::Protocol)?;
    let mut wrote = false;
    // The actions go first, so a key never turns into a kind whose actions
    // are still the old ones.
    for (i, (now, want)) in current
        .key_layers
        .iter()
        .zip(&target.key_layers)
        .enumerate()
    {
        let sublayer = i as u8 + 1;
        let wire = protocol::yc500_profile_slot(board.scaled_profiles, target.profile, sublayer);
        let pairs = now.as_chunks::<4>().0.iter().zip(want.as_chunks::<4>().0);
        for (slot, (a, b)) in pairs.enumerate() {
            if a == b {
                continue;
            }
            let value = *b;
            let landed =
                ops::write_slot_checked(w, board.fc, wire, sublayer, slot as u8, value, false)
                    .await?;
            if !landed {
                return Err(WireError::Protocol(
                    "the board did not take a key write".into(),
                ));
            }
            w.sleep_ms(pace.key_ms).await;
            wrote = true;
        }
    }
    if !packets.is_empty() {
        if wait_first {
            w.sleep_ms(pace.cooldown_ms).await;
        }
        for p in &packets {
            w.send(p).await?;
            w.sleep_ms(pace.page_ms).await;
        }
        w.sleep_ms(pace.settle_ms).await;
        wrote = true;
    }
    if let Some(preset) = target.preset.filter(|&p| p <= hall::PRESET_CUSTOM) {
        let now = if board.preset {
            Some(w.roundtrip(hall::GET_PRESET, &[], Checksum::Bit7).await?[1])
        } else {
            None
        };
        if now.is_some_and(|n| n != preset) {
            w.send(&protocol::packet(
                hall::SET_PRESET,
                &[preset],
                Checksum::Bit7,
            ))
            .await?;
            w.sleep_ms(pace.profile_ms).await;
            wrote = true;
        }
    }
    Ok(wrote)
}

/// Writes back what differs, profile by profile, and returns to the profile
/// the board started on. Returns how many profiles changed. The caller has
/// already decided the board may be written.
pub async fn restore_switches<W: Wire>(
    w: &W,
    board: SwitchBoard,
    saved: &SavedSwitches,
    pace: Pace,
) -> Result<usize, WireError> {
    if !saved.matches(board.columns) {
        return Err(WireError::Protocol(
            "the file's switch settings use a different scale".into(),
        ));
    }
    // Refuse a bad file before anything is written.
    for p in &saved.profiles {
        p.check(board.columns).map_err(WireError::Protocol)?;
    }
    let start = current_profile(w, board.fc).await?;
    let mut on = start;
    let mut changed = 0;
    let mut failed = None;
    for target in saved.profiles.iter().filter(|p| p.profile < board.profiles) {
        let wire = protocol::yc500_profile_slot(board.scaled_profiles, target.profile, 0);
        let done = async {
            if wire != on {
                on = wire;
                select_profile(w, board.fc, wire, pace).await?;
            }
            restore_profile(w, board, target, pace, changed > 0).await
        }
        .await;
        match done {
            Ok(wrote) => changed += usize::from(wrote),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    if on != start && !failed.as_ref().is_some_and(WireError::is_stall) {
        select_profile(w, board.fc, start, pace).await?;
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(changed),
    }
}

async fn read_macro_blob<W: Wire>(w: &W, slot: u8) -> Result<[u8; MACRO_BYTES], WireError> {
    let mut blob = [0u8; MACRO_BYTES];
    for page in 0..4u8 {
        let reply = w
            .read_raw_page(cmd::GET_MACRO, &[slot, page], Checksum::Bit7)
            .await?;
        blob[page as usize * 64..(page as usize + 1) * 64].copy_from_slice(&reply);
    }
    Ok(blob)
}

/// Every macro slot, in order.
pub async fn read_macros<W: Wire>(w: &W) -> Result<Vec<Vec<u8>>, WireError> {
    let mut out = Vec::with_capacity(MACRO_SLOTS as usize);
    for slot in 0..MACRO_SLOTS {
        out.push(read_macro_blob(w, slot).await?.to_vec());
    }
    Ok(out)
}

/// Writes the slots whose macro differs, and returns how many did. Like
/// `restore_switches` it waits between its own flash writes; the wait before
/// the first is the backend's.
pub async fn restore_macros<W: Wire>(
    w: &W,
    fc: &'static FamilyCmds,
    saved: &[Vec<u8>],
    pace: Pace,
) -> Result<usize, WireError> {
    let blobs = saved
        .iter()
        .take(MACRO_SLOTS as usize)
        .map(|b| <[u8; MACRO_BYTES]>::try_from(b.as_slice()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| WireError::Protocol("a macro in the file has the wrong length".into()))?;
    let mut changed = 0;
    for (slot, want) in blobs.iter().enumerate() {
        let now = read_macro_blob(w, slot as u8).await?;
        // Bytes past the terminator are leftovers and play nothing.
        if protocol::Macro::from_blob(&now) == protocol::Macro::from_blob(want) {
            continue;
        }
        if changed > 0 {
            w.sleep_ms(pace.cooldown_ms).await;
        }
        // Far enough to overwrite a longer macro already in the slot.
        let pages = protocol::macro_pages(want).max(protocol::macro_pages(&now));
        for page in 0..pages {
            w.send(&protocol::macro_write_packet(
                fc.set_macro,
                slot as u8,
                page,
                page + 1 == pages,
                want,
            ))
            .await?;
            w.sleep_ms(pace.page_ms).await;
        }
        w.sleep_ms(pace.settle_ms).await;
        changed += 1;
    }
    Ok(changed)
}

// The fake board is driven by `block_on`, which the browser build lacks.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::protocol::{family_cmds, Macro, MacroEvent, REPORT_LEN};
    use crate::wire::{block_on, Node};
    use std::cell::RefCell;
    use std::collections::HashMap;

    const PACE: Pace = Pace {
        profile_ms: 0,
        page_ms: 0,
        key_ms: 0,
        settle_ms: 0,
        cooldown_ms: 0,
    };

    /// A gen2 board as far as these exchanges go: switch columns per
    /// profile, macro slots, and the profile it is on.
    struct Board {
        profile: u8,
        columns: HashMap<(u8, u8), Vec<u8>>,
        keys: HashMap<(u8, u8), [u8; 512]>,
        macros: HashMap<u8, [u8; MACRO_BYTES]>,
        reply: [u8; REPORT_LEN],
        flash_writes: usize,
    }

    struct Fake(RefCell<Board>);

    impl Fake {
        fn new() -> Self {
            Fake(RefCell::new(Board {
                profile: 0,
                columns: HashMap::new(),
                keys: HashMap::new(),
                macros: HashMap::new(),
                reply: [0; REPORT_LEN],
                flash_writes: 0,
            }))
        }

        fn set(&self, profile: u8, subop: u8, slot: usize, value: u16) {
            let f = columns();
            let mut b = self.0.borrow_mut();
            let col = b
                .columns
                .entry((profile, subop))
                .or_insert_with(|| vec![0; 512]);
            if f.wide(subop) {
                col[2 * slot..2 * slot + 2].copy_from_slice(&value.to_le_bytes());
            } else {
                col[slot] = value as u8;
            }
        }
    }

    impl Node for Fake {
        fn relay(&self) -> bool {
            false
        }
        fn set_relay(&self, _: bool) {}
        fn selected(&self) -> bool {
            true
        }
        fn set_selected(&self, _: bool) {}
        fn now_ms(&self) -> f64 {
            0.0
        }
        async fn sleep_ms(&self, _: u64) {}

        async fn raw_send(&self, p: &[u8; REPORT_LEN]) -> Result<(), WireError> {
            let f = columns();
            let fc = family_cmds("gen2").unwrap();
            let mut b = self.0.borrow_mut();
            let profile = b.profile;
            b.reply = [0; REPORT_LEN];
            if p[0] == fc.get_profile {
                b.reply[0] = p[0];
                b.reply[1] = profile;
            } else if p[0] == fc.set_profile {
                b.profile = p[1];
            } else if p[0] == hall::GET {
                let (subop, page) = (p[1], p[3] as usize);
                let col = b.columns.get(&(profile, subop)).cloned();
                if let Some(col) = col {
                    b.reply.copy_from_slice(&col[page * 64..page * 64 + 64]);
                }
            } else if p[0] == hall::SET && p[1] == hall::DKS_ACTIONS {
                // Written per key, read back as four blocks of every key.
                let slot = p[3] as usize;
                let col = b
                    .columns
                    .entry((profile, hall::DKS_ACTIONS_ALL))
                    .or_insert_with(|| vec![0; 512]);
                for i in 0..4 {
                    col[i * 128 + slot] = p[8 + i];
                }
                b.flash_writes += usize::from(p[4] == 1);
            } else if p[0] == hall::SET {
                let subop = p[1];
                let col = b
                    .columns
                    .entry((profile, subop))
                    .or_insert_with(|| vec![0; 512]);
                if p[2] == 1 {
                    let at = p[3] as usize * 56;
                    let n = if f.wide(subop) { 256 } else { 128 };
                    let len = 56.min(n - at);
                    col[at..at + len].copy_from_slice(&p[8..8 + len]);
                } else {
                    let slot = p[3] as usize;
                    if f.wide(subop) {
                        col[2 * slot..2 * slot + 2].copy_from_slice(&p[8..10]);
                    } else {
                        col[slot] = p[8];
                    }
                }
                b.flash_writes += usize::from(p[4] == 1);
            } else if p[0] == fc.get_keymatrix {
                let (prof, page, sublayer) = (p[1], p[3] as usize, p[4]);
                let layer = b.keys.get(&(prof, sublayer)).copied().unwrap_or([0; 512]);
                b.reply.copy_from_slice(&layer[page * 64..page * 64 + 64]);
            } else if p[0] == fc.set_keymatrix {
                let (prof, slot, sublayer) = (p[1], p[2] as usize, p[6]);
                let layer = b.keys.entry((prof, sublayer)).or_insert([0; 512]);
                layer[slot * 4..slot * 4 + 4].copy_from_slice(&p[8..12]);
            } else if p[0] == cmd::GET_MACRO {
                let (slot, page) = (p[1], p[2] as usize);
                let blob = b.macros.get(&slot).copied().unwrap_or([0; MACRO_BYTES]);
                b.reply.copy_from_slice(&blob[page * 64..page * 64 + 64]);
            } else if p[0] == fc.set_macro {
                let (slot, page, len) = (p[1], p[2] as usize, p[3] as usize);
                let blob = b.macros.entry(slot).or_insert([0; MACRO_BYTES]);
                let at = page * len;
                let n = len.min(MACRO_BYTES - at);
                blob[at..at + n].copy_from_slice(&p[8..8 + n]);
                b.flash_writes += usize::from(p[4] == 1);
            }
            Ok(())
        }

        async fn raw_read(&self) -> Result<[u8; REPORT_LEN], WireError> {
            Ok(self.0.borrow().reply)
        }
    }

    fn columns() -> hall::Columns {
        hall::Columns::gen2(Some(0x0306))
    }

    fn board() -> SwitchBoard {
        SwitchBoard {
            fc: family_cmds("gen2").unwrap(),
            columns: columns(),
            scaled_profiles: false,
            profiles: 4,
            switch_type: false,
            preset: false,
            key_layers: true,
        }
    }

    #[test]
    fn switches_of_every_profile_come_back_and_the_profile_is_kept() {
        let w = Fake::new();
        w.set(0, hall::TRAVEL, 4, 200);
        w.set(2, hall::TRAVEL, 4, 100);
        w.set(2, hall::MODE, 4, 0x80);
        w.0.borrow_mut()
            .columns
            .entry((3, hall::DKS_ACTIONS_ALL))
            .or_insert_with(|| vec![0; 512])[128 + 5] = 7;
        w.0.borrow_mut().profile = 1;
        let saved = block_on(read_switches(&w, board(), true, PACE)).unwrap();
        assert_eq!(saved.profiles.len(), 4);
        assert_eq!(w.0.borrow().profile, 1);

        w.set(0, hall::TRAVEL, 4, 30);
        w.set(2, hall::TRAVEL, 4, 30);
        w.set(2, hall::MODE, 4, 0);
        w.0.borrow_mut().columns.remove(&(3, hall::DKS_ACTIONS_ALL));
        let changed = block_on(restore_switches(&w, board(), &saved, PACE)).unwrap();
        assert_eq!(changed, 3);
        assert_eq!(w.0.borrow().profile, 1);
        assert_eq!(w.0.borrow().flash_writes, 3);
        assert_eq!(
            block_on(read_switches(&w, board(), true, PACE)).unwrap(),
            saved
        );
    }

    #[test]
    fn extra_key_layers_are_saved_and_put_back() {
        let w = Fake::new();
        let mut layer = [0u8; 512];
        layer[8..12].copy_from_slice(&[0, 0, 4, 0]);
        w.0.borrow_mut().keys.insert((1, 2), layer);
        let saved = block_on(read_switches(&w, board(), true, PACE)).unwrap();
        assert_eq!(saved.profiles[1].key_layers[1], layer.to_vec());
        w.0.borrow_mut().keys.clear();
        assert_eq!(
            block_on(restore_switches(&w, board(), &saved, PACE)).unwrap(),
            1
        );
        assert_eq!(w.0.borrow().keys[&(1, 2)], layer);
    }

    #[test]
    fn a_board_that_may_not_switch_saves_only_its_profile() {
        let w = Fake::new();
        w.0.borrow_mut().profile = 2;
        let saved = block_on(read_switches(&w, board(), false, PACE)).unwrap();
        assert_eq!(saved.profiles.len(), 1);
        assert_eq!(saved.profiles[0].profile, 2);
    }

    #[test]
    fn picked_keys_take_the_setting_in_one_save() {
        let w = Fake::new();
        w.set(0, hall::TRAVEL, 4, 30);
        w.set(0, hall::TRAVEL, 5, 30);
        let key = hall::KeySwitch {
            slot: 0,
            kind: 0,
            rapid_trigger: false,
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
        block_on(write_selection(
            &w,
            columns(),
            &[4, 9],
            &key,
            hall::Group::Actuation,
            None,
            PACE,
        ))
        .unwrap();
        assert_eq!(w.0.borrow().flash_writes, 1);
        let saved = block_on(read_switches(&w, board(), false, PACE)).unwrap();
        let travel = &saved.profiles[0]
            .columns
            .iter()
            .find(|c| c.subop == hall::TRAVEL)
            .unwrap()
            .values;
        assert_eq!((travel[4], travel[5], travel[9]), (200, 30, 200));
    }

    #[test]
    fn a_bad_file_writes_nothing() {
        let w = Fake::new();
        let mut saved = block_on(read_switches(&w, board(), true, PACE)).unwrap();
        saved.profiles[0].columns[1].values[0] = 9;
        saved.profiles[3].dks_actions.pop();
        assert!(block_on(restore_switches(&w, board(), &saved, PACE)).is_err());
        assert_eq!(w.0.borrow().flash_writes, 0);
    }

    #[test]
    fn writes_only_the_keys_that_differ() {
        let w = Fake::new();
        let spec = crate::registry::by_id(2307).unwrap().clone();
        let fc = family_cmds("gen2").unwrap();
        let mut layer = [0u8; 512];
        layer[4 * 4..4 * 4 + 4].copy_from_slice(&[0, 0, 4, 0]);
        w.0.borrow_mut().keys.insert((1, 0), layer);
        let keys = [(4, [0, 0, 4, 0]), (9, [0, 0, 82, 0])];
        let done = block_on(write_keys(&w, fc, &spec, 1, false, &keys, PACE)).unwrap();
        assert_eq!(done, (1, false));
        assert_eq!(w.0.borrow().keys[&(1, 0)][9 * 4..9 * 4 + 4], [0, 0, 82, 0]);
        let again = block_on(write_keys(&w, fc, &spec, 1, false, &keys, PACE)).unwrap();
        assert_eq!(again, (0, false));
        assert!(block_on(write_keys(&w, fc, &spec, 1, false, &[(128, [0; 4])], PACE)).is_err());
    }

    #[test]
    fn macros_round_trip_and_unchanged_slots_are_left_alone() {
        let w = Fake::new();
        let key = |usage| Macro {
            repeat: 1,
            events: (0..usage)
                .map(|_| MacroEvent::Key {
                    usage: 4,
                    pressed: true,
                    delay_ms: 500,
                })
                .collect(),
        };
        w.0.borrow_mut().macros.insert(3, key(2).to_blob().unwrap());
        let saved = block_on(read_macros(&w)).unwrap();
        let fc = board().fc;
        assert_eq!(block_on(restore_macros(&w, fc, &saved, PACE)).unwrap(), 0);
        // A longer macro in the slot, and one where the file has none.
        w.0.borrow_mut()
            .macros
            .insert(3, key(40).to_blob().unwrap());
        w.0.borrow_mut().macros.insert(7, key(1).to_blob().unwrap());
        assert_eq!(block_on(restore_macros(&w, fc, &saved, PACE)).unwrap(), 2);
        assert_eq!(block_on(read_macros(&w)).unwrap(), saved);
    }
}
