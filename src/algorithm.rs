//! Jamo composition algorithms for KCS encoding.
//!
//! These functions implement the core logic for converting between
//! jamo components (initial, medial, final) and KCS character codes.

use crate::mem::{dword_at, word_at};

/// Look up a jamo index from a base-offset table.
///
/// Returns the table value (>=0) or -1 if the value is out of range.
#[inline]
fn idx_from(mem: &[u8], base_off: usize, value: u16) -> i32 {
    let v = (value & 0x1f) as i32;
    if v < 1 {
        return -1;
    }
    word_at(mem, base_off + v as usize * 2) as i32
}

/// Check whether a jamo combination (initial, medial, final) is valid.
///
/// Uses the combination flags table at `mem[0x130]` to determine validity.
pub fn is_jamo_valid(mem: &[u8], initial: u16, medial: u16, final_c: u16) -> bool {
    let u2 = idx_from(mem, 0x22, initial);
    let u3 = idx_from(mem, 0x48, medial);
    let u4 = idx_from(mem, 0x72, final_c);

    if u2 < 0 {
        return false;
    }
    if u3 < 0 {
        return true;
    }

    let bit = if u4 >= 0 { u4 + 1 } else { 0 };
    let mask = 1u32 << (bit & 0x1f);
    let flags = dword_at(mem, (u2 * 0x15 + u3) as usize * 8 + 0x130);
    (flags & mask) != 0
}

/// Compose a syllable code from jamo components using the run-length pair list.
///
/// This is the core composition function used by both `compose_jamo` and
/// `compose_jamo_packed`. The algorithm:
/// 1. Look up indices for initial, medial, final
/// 2. Check the combination flags table
/// 3. Count set bits before the target position (popcount-based indexing)
/// 4. Walk the run-length pair list to find the actual KCS code
fn compose_jamo_inner(mem: &[u8], db0: &[u16], initial: u16, medial: u16, final_c: u16) -> u16 {
    let u6 = idx_from(mem, 0x22, initial);
    let u4 = idx_from(mem, 0x48, medial);
    let u3 = idx_from(mem, 0x72, final_c);

    if u6 < 0 {
        return 0;
    }
    if u4 < 0 {
        return word_at(mem, (u6 as usize) * 2 + 0xaa);
    }

    let comb_idx = u6 * 0x15 + u4;
    let list_idx = word_at(mem, comb_idx as usize * 8 + 0x134);
    let flags = dword_at(mem, comb_idx as usize * 8 + 0x130);

    let pos = if u3 >= 0 { (u3 + 1) as u32 } else { 0 };
    let mask = 1u32 << (pos & 0x1f);
    if (flags & mask) == 0 {
        return 0;
    }

    // Count set bits before position `pos`
    let ones_before = count_ones_before(flags, pos);

    // Walk the run-length pair list
    walk_pair_list(db0, list_idx, ones_before)
}

/// Count the number of set bits in `flags` before position `pos`.
#[inline]
fn count_ones_before(flags: u32, pos: u32) -> u16 {
    let mut count = 0u16;
    let mut temp = flags;
    let mut steps = pos;
    while steps > 0 {
        temp >>= 1;
        count += (temp & 1) as u16;
        steps -= 1;
    }
    if (flags & 1) == 0 {
        count = count.saturating_sub(1);
    }
    count
}

/// Walk the run-length pair list to find the KCS code.
///
/// The list is a sequence of `(base_code, count)` pairs.
/// We find the pair containing the `ones_before`-th entry.
#[inline]
fn walk_pair_list(db0: &[u16], list_idx: u16, mut remaining: u16) -> u16 {
    let mut pair_idx = (list_idx as usize) * 2;
    let limit = db0.len() / 2;

    while pair_idx / 2 < limit {
        let count = db0[pair_idx + 1];
        if remaining < count {
            return db0[pair_idx] + remaining;
        }
        remaining -= count;
        pair_idx += 2;
    }
    0
}

/// Compose a syllable code from individual jamo components.
///
/// # Arguments
/// * `mem` - The .cod memory layout
/// * `db0` - The run-length pair list array
/// * `initial` - Initial consonant index (1-19)
/// * `medial` - Medial vowel index (1-21)
/// * `final_c` - Final consonant index (0-27, 0=none)
///
/// # Returns
/// The KCS code, or 0 if the combination is invalid.
pub fn compose_jamo(mem: &[u8], db0: &[u16], initial: u16, medial: u16, final_c: u16) -> u16 {
    compose_jamo_inner(mem, db0, initial, medial, final_c)
}

/// Compose a syllable code from a packed jamo value.
///
/// The packed value uses 5+5+5 bit fields:
/// - Bits 14-10: initial (1-19)
/// - Bits 9-5: medial (1-21)
/// - Bits 4-0: final (0-27)
pub fn compose_jamo_packed(mem: &[u8], db0: &[u16], code: u16) -> u16 {
    let initial = (code & 0x7c00) >> 10;
    let medial = (code & 0x3e0) >> 5;
    let final_c = code & 0x1f;
    compose_jamo_inner(mem, db0, initial, medial, final_c)
}

/// Linear search through a pair table for a matching code.
///
/// The table is a sequence of `(key, value)` pairs.
/// Returns the associated value, or 0 if not found.
pub fn pair_lookup(pairs: &[u16], code: u16) -> u16 {
    pairs
        .chunks_exact(2)
        .find(|chunk| chunk[0] == code)
        .map(|chunk| chunk[1])
        .unwrap_or(0)
}

/// Reverse-lookup: find the packed jamo value for a given KCS code.
///
/// Returns 0 if the code is not in the lookup map.
#[inline]
pub fn reverse_lookup(map_base: u16, lookup: &[i32], code: u16) -> i32 {
    let idx = code.wrapping_sub(map_base) as usize;
    lookup.get(idx).copied().unwrap_or(0)
}
