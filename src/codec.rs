//! KCS byte stream ↔ intermediate token stream conversion.
//!
//! This module handles the conversion between raw KCS byte sequences
//! and the intermediate token representation, using a `CodData` for
//! the source or destination encoding tables.

use crate::algorithm::{compose_jamo_packed, is_jamo_valid, pair_lookup, reverse_lookup};
use crate::cod::CodData;
use crate::mem::word_at;
use crate::tag::{tag_to_array, ARRAY_ORDER, TAGS};
use crate::unicode::StreamToken;

/// Byte buffer for writing KCS-encoded output.
struct BinaryWriter {
    parts: Vec<u8>,
}

impl BinaryWriter {
    fn new() -> Self {
        Self { parts: Vec::new() }
    }

    #[inline]
    fn write_word(&mut self, value: u16) {
        self.parts.extend_from_slice(&value.to_be_bytes());
    }

    #[inline]
    fn write_text(&mut self, text: &[u8]) {
        self.parts.extend_from_slice(text);
    }

    fn finish(self) -> Vec<u8> {
        self.parts
    }
}

/// Find the tag for a given KCS code in the source encoding.
fn find_tag(src: &CodData, code: u16) -> u16 {
    let mem = &src.mem;

    // Search fixed blocks
    let searches: &[(u16, usize, usize)] = &[
        (0x100, 0xaa, 0x13), // Initial consonants
        (0x200, 0xd0, 0x15), // Medial vowels
        (0x300, 0xfa, 0x1b), // Final consonants
        (0x400, 0xde6, 0x80), // Symbols
    ];

    for &(tag_base, offset, count) in searches {
        for idx in 0..count {
            if word_at(mem, offset + idx * 2) == code {
                return tag_base + idx as u16;
            }
        }
    }

    // Search symbol arrays
    for (tag, (name, _, _)) in TAGS.iter().zip(ARRAY_ORDER.iter().skip(2)) {
        if let Some(table) = src.arrays.get(*name)
            && let Some(idx) = table.iter().position(|&v| v == code)
        {
            return tag + idx as u16 + 1;
        }
    }

    0x2000 // Not found
}

/// Look up the destination KCS code for a given tag.
fn dest_lookup(dst: &CodData, tag_val: u16) -> u16 {
    let tag = tag_val & 0xff00;
    let idx = (tag_val & 0x00ff) as usize;

    if tag == 0x2000 {
        return 0;
    }

    let arr_name = match tag_to_array(tag) {
        Some(name) => name,
        None => return 0,
    };

    if arr_name.starts_with("block_") {
        return match tag {
            0x100 if idx < 0x13 => word_at(&dst.mem, 0xaa + idx * 2),
            0x200 if idx < 0x15 => word_at(&dst.mem, 0xd0 + idx * 2),
            0x300 if idx < 0x1b => word_at(&dst.mem, 0xfa + idx * 2),
            0x400 if idx < 0x80 => word_at(&dst.mem, 0xde6 + idx * 2),
            _ => 0,
        };
    }

    dst.arrays
        .get(arr_name)
        .and_then(|t| (idx > 0 && idx - 1 < t.len()).then(|| t[idx - 1]))
        .unwrap_or(0)
}

/// Get the default replacement character from the destination encoding.
fn default_char(dst: &CodData) -> u16 {
    dst.arrays
        .get("f40_f3c")
        .and_then(|v| v.get(9).or_else(|| v.first()))
        .copied()
        .unwrap_or(0)
}

/// Encode a single KCS codepoint to intermediate tokens.
fn encode_codepoint(code: u16, src: &CodData, tokens: &mut Vec<StreamToken>) {
    let tag_val = find_tag(src, code);

    if tag_val & 0xFF00 == 0x2000 {
        // Not found in any table — try reverse lookup
        let mapped = reverse_lookup(src.base, &src.lookup_map, code);
        tokens.push(if mapped == 0 {
            StreamToken::PassThrough(code)
        } else {
            StreamToken::Mapped(mapped)
        });
    } else {
        tokens.push(StreamToken::Tagged(tag_val));
    }
}

/// Encode a KCS byte stream into intermediate tokens.
pub fn encode_stream(data: &[u8], src: &CodData) -> Vec<StreamToken> {
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < data.len() {
        let b0 = data[i];
        i += 1;

        // Handle newlines (CR, LF, CRLF)
        if b0 == 0x0A || b0 == 0x0D {
            tokens.push(StreamToken::Literal(b0));
            if i < data.len() && (data[i] == 0x0A || data[i] == 0x0D) && data[i] != b0 {
                tokens.push(StreamToken::Literal(data[i]));
                i += 1;
            }
            continue;
        }

        // ASCII characters (including space)
        if b0 < 0x80 {
            tokens.push(StreamToken::Literal(b0));
            continue;
        }

        // Double-byte character
        if i >= data.len() {
            break;
        }
        let b1 = data[i];
        i += 1;
        let code = ((b0 as u16) << 8) | b1 as u16;
        encode_codepoint(code, src, &mut tokens);
    }

    tokens
}

/// Decode a mapped intermediate value to destination KCS bytes.
fn decode_mapped(mapped: i32, dst: &CodData, writer: &mut BinaryWriter) {
    let db0 = dst.arrays.get("db0_dac").map(|v| v.as_slice()).unwrap_or(&[]);
    let dc4 = dst.arrays.get("dc4_dc0").map(|v| v.as_slice()).unwrap_or(&[]);
    let fallback = default_char(dst);

    // Pair reference (negative or > 0xCFFF)
    if !(0..=0xCFFF).contains(&mapped) {
        let code = (mapped as u16).wrapping_add(0x3000);
        let result = pair_lookup(dc4, code);
        writer.write_word(if result != 0 { result } else { fallback });
        return;
    }

    let initial = ((mapped as u16) & 0x7C00) >> 10;
    let medial = ((mapped as u16) & 0x3E0) >> 5;
    let final_c = (mapped as u16) & 0x1F;

    // Try full syllable composition
    if is_jamo_valid(&dst.mem, initial, medial, final_c) {
        let out_code = compose_jamo_packed(&dst.mem, db0, mapped as u16);
        writer.write_word(if out_code != 0 { out_code } else { fallback });
        return;
    }

    // Fallback: decompose into individual jamo
    let uvar2 = if is_jamo_valid(&dst.mem, initial, medial, 0) {
        compose_jamo_packed(&dst.mem, db0, (mapped as u16) & 0xFFE0)
    } else {
        let val_initial = word_at(&dst.mem, 0xa8 + initial as usize * 2);
        writer.write_word(if val_initial != 0 { val_initial } else { fallback });
        word_at(&dst.mem, 0xce + medial as usize * 2)
    };

    writer.write_word(if uvar2 != 0 { uvar2 } else { fallback });

    if final_c != 0 {
        let trail = word_at(&dst.mem, 0xf8 + final_c as usize * 2);
        writer.write_word(if trail != 0 { trail } else { fallback });
    }
}

/// Decode a single intermediate token to destination KCS bytes.
fn decode_token(token: &StreamToken, dst: &CodData, writer: &mut BinaryWriter) {
    match token {
        StreamToken::Literal(b) => {
            writer.write_text(&[*b]);
        }
        StreamToken::PassThrough(code) => {
            writer.write_word(*code);
        }
        StreamToken::Tagged(tag_val) => {
            let tag = tag_val & 0xFF00;
            let mapped = dest_lookup(dst, *tag_val);

            match tag {
                0x100..=0x400 => {
                    if mapped != 0 {
                        writer.write_word(mapped);
                    }
                }
                0x500..=0x2600 => {
                    writer.write_word(if mapped != 0 { mapped } else { default_char(dst) });
                }
                _ => {}
            }
        }
        StreamToken::Mapped(code) => {
            decode_mapped(*code, dst, writer);
        }
    }
}

/// Decode an intermediate token stream into destination KCS bytes.
pub fn decode_stream(tokens: &[StreamToken], dst: &CodData) -> Vec<u8> {
    let mut w = BinaryWriter::new();
    for token in tokens {
        decode_token(token, dst, &mut w);
    }
    w.finish()
}

/// Convert KCS byte stream from one encoding to another.
pub fn convert_stream(data: &[u8], src: &CodData, dst: &CodData) -> Vec<u8> {
    let tokens = encode_stream(data, src);
    decode_stream(&tokens, dst)
}
