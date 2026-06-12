//! .cod file parser and KCS code table data structure.
//!
//! A .cod file contains the encoding tables that define how Korean characters
//! map to KCS (Korean Code System) 2-byte codes.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::algorithm::{compose_jamo, is_jamo_valid};
use crate::error::{KcsError, KcsResult};
use crate::mem::{build_mem, parse_sections, read_word_array, word_at};
use crate::tag::{ARRAY_ORDER, TAGS};

/// Parsed .cod file data containing all encoding tables.
///
/// This struct holds the runtime representation of a .cod file,
/// including the flat memory layout, arrays, lookup tables, and
/// bidirectional Johab↔KCS conversion tables.
#[derive(Debug)]
pub struct CodData {
    /// Flat memory layout (0x1200 bytes)
    pub mem: Vec<u8>,
    /// Named u16 arrays from the .cod file
    pub arrays: HashMap<String, Vec<u16>>,
    /// Reverse lookup map: KCS code → packed jamo value
    pub lookup_map: Vec<i32>,
    /// Base address for KCS codes (0x8000)
    pub base: u16,
    /// Johab → KCS conversion table
    pub johab_to_kcs_table: Vec<u16>,
    /// KCS → Johab conversion table
    pub kcs_to_johab_table: Vec<u16>,
}

impl CodData {
    /// Check if a Johab syllable code exists in the KCS table.
    pub fn has_syllable(&self, johab: u16) -> bool {
        self.johab_to_kcs_table
            .get(johab as usize)
            .is_some_and(|&v| v != 0)
    }

    /// Validate a Korean syllable (initial + medial + final combination).
    pub fn is_korean_char(&self, initial: u16, medial: u16, final_c: u16) -> bool {
        is_jamo_valid(&self.mem, initial, medial, final_c)
    }

    /// Check if a tag represents a valid symbol in the code table.
    pub fn is_valid_symbol(&self, tag: u16) -> bool {
        let group = tag & 0xFF00;
        let idx = (tag & 0x00FF) as usize;

        if !(0x0400..=0x2600).contains(&group) {
            return false;
        }

        if group == 0x0400 {
            return (0x20..0x80).contains(&idx) && word_at(&self.mem, 0x0DE6 + idx * 2) != 0;
        }

        crate::tag::tag_to_array(group)
            .and_then(|name| self.arrays.get(name))
            .is_some_and(|arr| idx > 0 && idx <= arr.len() && arr[idx - 1] != 0)
    }

    /// Convert a Johab syllable to its KCS 2-byte code.
    pub fn johab_to_kcs(&self, johab: u16) -> u16 {
        self.johab_to_kcs_table
            .get(johab as usize)
            .copied()
            .unwrap_or(0)
    }

    /// Convert a jamo/symbol tag to its KCS 2-byte code.
    pub fn tag_to_kcs(&self, tag: u16) -> u16 {
        let group = (tag >> 8) & 0xFF;
        let index = (tag & 0xFF) as usize;

        match group {
            0x01 => {
                // Initial consonant
                if index > 0 && index <= 0x13 {
                    word_at(&self.mem, 0xAA + (index - 1) * 2)
                } else {
                    0
                }
            }
            0x02 => {
                // Medial vowel
                if index > 0 && index <= 0x15 {
                    word_at(&self.mem, 0xD0 + (index - 1) * 2)
                } else {
                    0
                }
            }
            0x03 => {
                // Final consonant
                if index > 0 && index <= 0x1B {
                    word_at(&self.mem, 0xFA + (index - 1) * 2)
                } else {
                    0
                }
            }
            0x04 => {
                // Symbol
                if (0x20..0x80).contains(&index) {
                    word_at(&self.mem, 0xDE6 + index * 2)
                } else {
                    0
                }
            }
            _ => crate::tag::tag_to_array(group << 8)
                .and_then(|name| self.arrays.get(name))
                .and_then(|arr| {
                    (index > 0 && index <= arr.len()).then(|| arr[index - 1])
                })
                .unwrap_or(0),
        }
    }

    /// Convert a jamo/symbol tag to a Unicode character.
    pub fn tag_to_unicode(&self, tag: u16) -> Option<char> {
        let group = (tag >> 8) & 0xFF;
        let index = (tag & 0xFF) as usize;

        match group {
            0x01 => INITIAL_TO_UNICODE
                .get(index.wrapping_sub(1))
                .and_then(|&u| char::from_u32(u)),
            0x02 => MEDIAL_TO_UNICODE
                .get(index.wrapping_sub(1))
                .and_then(|&u| char::from_u32(u)),
            0x03 => FINAL_TO_UNICODE
                .get(index.wrapping_sub(1))
                .and_then(|&u| char::from_u32(u)),
            _ => {
                let tag_map = crate::tag::build_tag_maps();
                tag_map
                    .tagged_to_unicode
                    .get(&tag)
                    .copied()
                    .or_else(|| {
                        let kcs = self.tag_to_kcs(tag);
                        (kcs != 0).then(|| kcs_to_unicode_char(kcs))?
                    })
            }
        }
    }

    /// Map KCS initial index to Unicode Syllables initial index (0-based).
    pub fn initial_to_unicode_idx(&self, kcs_idx: u32) -> Option<u32> {
        (kcs_idx > 0 && kcs_idx <= 19)
            .then(|| KCS_INITIAL_TO_UNICODE_IDX[(kcs_idx - 1) as usize])
    }

    /// Map KCS medial index to Unicode Syllables medial index (0-based).
    pub fn medial_to_unicode_idx(&self, kcs_idx: u32) -> Option<u32> {
        (kcs_idx > 0 && kcs_idx <= 21)
            .then(|| KCS_MEDIAL_TO_UNICODE_IDX[(kcs_idx - 1) as usize])
    }

    /// Map KCS final index to Unicode Syllables final index (0-based, where 0 = no final).
    pub fn final_to_unicode_idx(&self, kcs_idx: u32) -> Option<u32> {
        match kcs_idx {
            0 => Some(0),
            1..=27 => Some(KCS_FINAL_TO_UNICODE_IDX[(kcs_idx - 1) as usize]),
            _ => None,
        }
    }
}

// KCS → Unicode Compatibility Jamo codepoint tables

const INITIAL_TO_UNICODE: [u32; 19] = [
    0x3131, 0x3134, 0x3137, 0x3139, 0x3141, 0x3142, 0x3145, 0x3147, 0x3148,
    0x314A, 0x314B, 0x314C, 0x314D, 0x314E, 0x3132, 0x3138, 0x3143, 0x3146, 0x3149,
];

const MEDIAL_TO_UNICODE: [u32; 21] = [
    0x314F, 0x3151, 0x3153, 0x3155, 0x3157, 0x315B, 0x315C, 0x3160, 0x3161, 0x3163,
    0x3150, 0x3152, 0x3154, 0x3156, 0x315A, 0x315F, 0x3162, 0x3158, 0x315D, 0x3159, 0x315E,
];

const FINAL_TO_UNICODE: [u32; 27] = [
    0x3131, 0x3134, 0x3137, 0x3139, 0x3141, 0x3142, 0x3145, 0x3147, 0x3148,
    0x314A, 0x314B, 0x314C, 0x314D, 0x314E, 0x3132, 0x3133, 0x3135, 0x3136,
    0x313A, 0x313B, 0x313C, 0x313D, 0x313E, 0x313F, 0x3140, 0x3144, 0x3146,
];

const KCS_INITIAL_TO_UNICODE_IDX: [u32; 19] = [
    0, 2, 3, 5, 6, 7, 9, 11, 12, 14, 15, 16, 17, 18, 1, 4, 8, 10, 13,
];

const KCS_MEDIAL_TO_UNICODE_IDX: [u32; 21] = [
    0, 2, 4, 6, 8, 12, 13, 17, 18, 20, 1, 3, 5, 7, 11, 16, 19, 9, 14, 10, 15,
];

const KCS_FINAL_TO_UNICODE_IDX: [u32; 27] = [
    1, 4, 7, 8, 16, 17, 19, 21, 22, 23, 24, 25, 26, 27, 2, 3, 5, 6,
    9, 10, 11, 12, 13, 14, 15, 18, 20,
];

/// Stub: Convert a KCS code to Unicode character.
/// TODO: Requires full KCS-to-Unicode mapping table from .cod data.
fn kcs_to_unicode_char(_kcs: u16) -> Option<char> {
    None
}

/// Populate fixed tables (initial/medial/final/symbol) into the lookup map.
fn apply_fixed_tables(mem: &[u8], lookup: &mut [i32], base: u16) {
    // Initial consonants (0xAA)
    for idx in 0..0x13 {
        let val = word_at(mem, 0xaa + idx * 2);
        if val > base {
            lookup[(val - base) as usize] = (idx as i32 + 1) | 0x100;
        }
    }
    // Medial vowels (0xD0)
    for idx in 0..0x15 {
        let val = word_at(mem, 0xd0 + idx * 2);
        if val > base {
            lookup[(val - base) as usize] = (idx as i32 + 1) | 0x200;
        }
    }
    // Final consonants (0xFA)
    for idx in 0..0x1b {
        let val = word_at(mem, 0xfa + idx * 2);
        if val > base {
            lookup[(val - base) as usize] = (idx as i32 + 1) | 0x300;
        }
    }
    // Symbols (0xDE6)
    for idx in 0x20..0x80 {
        let val = word_at(mem, 0xde6 + idx * 2);
        if val > base {
            lookup[(val - base) as usize] = idx as i32 | 0x400;
        }
    }
}

/// Build the reverse lookup map: KCS code → packed jamo value.
///
/// This map enables decoding KCS byte sequences back to jamo components.
pub fn build_lookup(mem: &[u8], arrays: &HashMap<String, Vec<u16>>) -> Vec<i32> {
    let base: u16 = 0x8000;
    let mut lookup = vec![0i32; 0x8000];

    // Populate syllable compositions
    let db0 = arrays.get("db0_dac").map(|v| v.as_slice()).unwrap_or(&[]);
    for initial in 1..0x14u16 {
        for medial in 1..0x16u16 {
            for final_c in 0..0x1cu16 {
                if is_jamo_valid(mem, initial, medial, final_c) {
                    let code = compose_jamo(mem, db0, initial, medial, final_c);
                    if code != 0 && code >= base {
                        lookup[(code - base) as usize] = (((initial & 0x1f) as i32) << 10)
                            | (((medial & 0x1f) as i32) << 5)
                            | (final_c as i32 & 0x1f);
                    }
                }
            }
        }
    }

    apply_fixed_tables(mem, &mut lookup, base);

    // Process Hanja pair table (dc4_dc0)
    let pairs = arrays.get("dc4_dc0").map(|v| v.as_slice()).unwrap_or(&[]);
    let mut best_pair_out: HashMap<u16, u16> = HashMap::new();
    for chunk in pairs.chunks_exact(2) {
        let out_code = chunk[0];
        let in_code = chunk[1];
        if in_code != 0 && in_code >= base {
            best_pair_out
                .entry(in_code)
                .and_modify(|prev| {
                    if out_code < *prev {
                        *prev = out_code;
                    }
                })
                .or_insert(out_code);
        }
    }
    for (in_code, out_code) in best_pair_out {
        lookup[(in_code - base) as usize] = out_code as i32 - 0x3000;
    }

    // Process symbol arrays
    for (tag, (name, _, _)) in TAGS.iter().zip(ARRAY_ORDER.iter().skip(2)) {
        if let Some(table) = arrays.get(*name) {
            for (idx, &val) in table.iter().enumerate() {
                if val != 0 && val >= base {
                    lookup[(val - base) as usize] = (idx as i32 + 1) | *tag as i32;
                }
            }
        }
    }

    lookup
}

/// Build bidirectional Johab↔KCS syllable conversion tables.
///
/// This replicates `FUN_10002020` from KCG.dll: iterates over all valid
/// Initial×Medial×Final combinations, composes their KCS code, and builds
/// bidirectional mapping tables.
pub fn build_johab_tables(mem: &[u8], arrays: &HashMap<String, Vec<u16>>) -> (Vec<u16>, Vec<u16>) {
    let db0 = arrays.get("db0_dac").map(|v| v.as_slice()).unwrap_or(&[]);

    let mut johab_to_kcs = vec![0u16; 0x8000];
    let mut kcs_to_johab = vec![0u16; 0x10000];

    // Enumerate all valid syllable combinations
    for initial in 1u16..0x14 {
        for medial in 1u16..0x16 {
            for final_c in 0u16..0x1C {
                if is_jamo_valid(mem, initial, medial, final_c) {
                    let johab =
                        ((initial & 0x1F) << 10) | ((medial & 0x1F) << 5) | (final_c & 0x1F);
                    let kcs = compose_jamo(mem, db0, initial, medial, final_c);
                    if kcs != 0 {
                        johab_to_kcs[johab as usize] = kcs;
                        kcs_to_johab[kcs as usize] = johab | 0x8000;
                    }
                }
            }
        }
    }

    // Map individual jamo tags
    let tag_ranges: &[(u16, u16, usize)] = &[
        (0x0100, 0xAA, 0x13), // Initial consonants
        (0x0200, 0xD0, 0x15), // Medial vowels
        (0x0300, 0xFA, 0x1B), // Final consonants
    ];

    for &(tag_base, mem_offset, count) in tag_ranges {
        for idx in 0..count {
            let kcs = word_at(mem, mem_offset as usize + idx * 2);
            if kcs != 0 {
                let tag = tag_base | (idx as u16 + 1);
                johab_to_kcs[tag as usize] = kcs;
                kcs_to_johab[kcs as usize] = tag;
            }
        }
    }

    (johab_to_kcs, kcs_to_johab)
}

/// Load a .cod file and parse it into a `CodData` structure.
///
/// # Arguments
/// * `path` - Path to the .cod file
///
/// # Errors
/// Returns `KcsError` if the file cannot be read or is malformed.
pub fn load<P: AsRef<Path>>(path: P) -> KcsResult<CodData> {
    let buf = fs::read(path)?;
    let sections = parse_sections(&buf)?;

    // Parse variable-length word arrays
    let mut offset = MIN_COD_SIZE;
    let arrays: HashMap<String, Vec<u16>> = ARRAY_ORDER
        .iter()
        .map(|&(name, _, _)| {
            let arr = read_word_array(&buf, &mut offset);
            (name.to_string(), arr)
        })
        .collect();

    let mem = build_mem(&sections);

    // Validate required arrays
    for &required in &["db0_dac", "dc4_dc0"] {
        if !arrays.contains_key(required) {
            return Err(KcsError::MissingRequiredArray(required.into()));
        }
    }

    let lookup_map = build_lookup(&mem, &arrays);
    let (johab_to_kcs_table, kcs_to_johab_table) = build_johab_tables(&mem, &arrays);

    Ok(CodData {
        mem,
        arrays,
        lookup_map,
        base: 0x8000,
        johab_to_kcs_table,
        kcs_to_johab_table,
    })
}

/// Minimum file size for a valid .cod file.
const MIN_COD_SIZE: usize = 0x20 + 0x100 + 0x26 + 0x2a + 0x36 + 0x26 + 0x2a + 0x36 + 0xc78;
