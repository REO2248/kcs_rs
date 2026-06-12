//! UTF-8 ↔ KCS intermediate representation conversion.
//!
//! This module handles conversion between UTF-8 strings and the
//! intermediate token stream used by the KCS encoding system.
//!
//! Unicode Korean Syllables (U+AC00–U+D7A3) formula:
//!   codepoint = 0xAC00 + (initial × 21 × 28) + (medial × 28) + final

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cod::CodData;
use crate::jamo::{
    KCS_TO_UNICODE_FINAL, KCS_TO_UNICODE_INITIAL, KCS_TO_UNICODE_MEDIAL,
    UNICODE_TO_KCS_FINAL, UNICODE_TO_KCS_INITIAL, UNICODE_TO_KCS_MEDIAL,
};
use crate::tag::build_tag_maps;

// Unicode constants

/// Korean Syllables Block Start (가)
const SYLLABLE_BASE: u32 = 0xAC00;
/// Korean Syllables Block End (힣)
const SYLLABLE_END: u32 = 0xD7A3;
/// Number of Medials (Unicode order)
const N_MEDIAL: u32 = 21;
/// Number of Finals (Unicode order, including None)
const N_FINAL: u32 = 28;

/// Korean Compatibility Jamo consonant block start (ㄱ)
const COMPAT_CONSONANT_BASE: u32 = 0x3131;
/// Korean Compatibility Jamo consonant block end (ㅎ)
const COMPAT_CONSONANT_END: u32 = 0x314E;
/// Korean Compatibility Jamo vowel block start (ㅏ)
const COMPAT_VOWEL_BASE: u32 = 0x314F;
/// Korean Compatibility Jamo vowel block end (ㅣ)
const COMPAT_VOWEL_END: u32 = 0x3163;

/// Unicode Compatibility Jamo Consonant → KCS tag mapping
const COMPAT_CONSONANT_TO_TAG: &[u16] = &[
    0x0100, 0x010E, 0x030F, 0x0101, 0x0310, 0x0311, 0x0102, 0x010F, 0x0103,
    0x0312, 0x0313, 0x0314, 0x0315, 0x0316, 0x0317, 0x0318, 0x0104, 0x0105,
    0x0110, 0x0319, 0x0106, 0x0111, 0x0107, 0x0108, 0x0112, 0x0109, 0x010A,
    0x010B, 0x010C, 0x010D,
];

/// KCS Initial index → Unicode Compatibility Jamo codepoint
const KCS_INITIAL_TO_COMPAT: &[u32] = &[
    0, 0x3131, 0x3134, 0x3137, 0x3139, 0x3141, 0x3142, 0x3145, 0x3147,
    0x3148, 0x314A, 0x314B, 0x314C, 0x314D, 0x314E, 0x3132, 0x3138, 0x3143,
    0x3146, 0x3149,
];

/// KCS Final index → Unicode Compatibility Jamo codepoint
const KCS_FINAL_TO_COMPAT: &[u32] = &[
    0, 0x3131, 0x3134, 0x3137, 0x3139, 0x3141, 0x3142, 0x3145, 0x3147,
    0x3148, 0x314A, 0x314B, 0x314C, 0x314D, 0x314E, 0x3132, 0x3133, 0x3135,
    0x3136, 0x313A, 0x313B, 0x313C, 0x313D, 0x313E, 0x313F, 0x3140, 0x3144,
    0x3146,
];

/// KCS Medial index → Unicode Compatibility Jamo codepoint
const KCS_MEDIAL_TO_COMPAT: &[u32] = &[
    0, 0x314F, 0x3151, 0x3153, 0x3155, 0x3157, 0x315B, 0x315C, 0x3160,
    0x3161, 0x3163, 0x3150, 0x3152, 0x3154, 0x3156, 0x315A, 0x315F, 0x3162,
    0x3158, 0x315D, 0x3159, 0x315E,
];

/// Token in the intermediate character stream.
///
/// Represents one element during two-phase conversion:
/// source encoding → intermediate stream → destination encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamToken {
    /// ASCII literal byte
    Literal(u8),
    /// Mapped character (packed jamo or pair reference)
    Mapped(i32),
    /// Tagged symbol (tag | index)
    Tagged(u16),
    /// Unmapped double-byte character
    PassThrough(u16),
}

// Lazy-initialized symbol mapping tables

static UNICODE_TO_TAGGED: OnceLock<HashMap<char, u16>> = OnceLock::new();
static TAGGED_TO_UNICODE: OnceLock<HashMap<u16, char>> = OnceLock::new();

fn unicode_to_tagged() -> &'static HashMap<char, u16> {
    UNICODE_TO_TAGGED.get_or_init(|| build_tag_maps().unicode_to_tagged)
}

fn tagged_to_unicode() -> &'static HashMap<u16, char> {
    TAGGED_TO_UNICODE.get_or_init(|| build_tag_maps().tagged_to_unicode)
}

/// Look up a Unicode character by its KCS tag value.
pub fn tag_to_unicode_char(tag: u16) -> Option<char> {
    tagged_to_unicode().get(&tag).copied()
}

// ===========================================================================
// Encode: UTF-8 → Intermediate Token Stream
// ===========================================================================

/// Encode a UTF-8 string into an intermediate token stream.
///
/// Supported ranges:
/// - ASCII → `Literal`
/// - Korean Syllables (U+AC00–U+D7A3) → `Mapped(packed_jamo)`
/// - Korean Compatibility Jamo (U+3131–U+3163) → `Tagged`
/// - Other characters → `PassThrough`
pub fn encode_from_utf8(text: &str) -> Vec<StreamToken> {
    text.chars()
        .flat_map(|ch| encode_char(ch as u32))
        .collect()
}

/// Encode a single Unicode codepoint to tokens.
fn encode_char(cp: u32) -> impl Iterator<Item = StreamToken> {
    let mut tokens = Vec::with_capacity(2);

    match cp {
        0x00..=0x7F => {
            tokens.push(StreamToken::Literal(cp as u8));
        }
        SYLLABLE_BASE..=SYLLABLE_END => {
            let offset = cp - SYLLABLE_BASE;
            let uni_final = (offset % N_FINAL) as usize;
            let uni_medial = ((offset / N_FINAL) % N_MEDIAL) as usize;
            let uni_initial = (offset / (N_FINAL * N_MEDIAL)) as usize;

            let kcs_initial = UNICODE_TO_KCS_INITIAL[uni_initial];
            let kcs_medial = UNICODE_TO_KCS_MEDIAL[uni_medial];
            let kcs_final = UNICODE_TO_KCS_FINAL[uni_final];

            let packed = ((kcs_initial as i32 & 0x1F) << 10)
                | ((kcs_medial as i32 & 0x1F) << 5)
                | (kcs_final as i32 & 0x1F);
            tokens.push(StreamToken::Mapped(packed));
        }
        COMPAT_CONSONANT_BASE..=COMPAT_CONSONANT_END => {
            let idx = (cp - COMPAT_CONSONANT_BASE) as usize;
            tokens.push(StreamToken::Tagged(COMPAT_CONSONANT_TO_TAG[idx]));
        }
        COMPAT_VOWEL_BASE..=COMPAT_VOWEL_END => {
            let uni_medial_idx = (cp - COMPAT_VOWEL_BASE) as usize;
            let kcs_medial = UNICODE_TO_KCS_MEDIAL[uni_medial_idx];
            tokens.push(StreamToken::Tagged(0x0200 | (kcs_medial as u16 - 1)));
        }
        _ => {
            if let Some(&tag) = unicode_to_tagged().get(&(ch_from_cp(cp))) {
                tokens.push(StreamToken::Tagged(tag));
            } else if cp <= 0xFFFF {
                tokens.push(StreamToken::PassThrough(cp as u16));
            } else {
                // Surrogate pair for characters outside BMP
                let adjusted = cp - 0x10000;
                let hi = (0xD800 + (adjusted >> 10)) as u16;
                let lo = (0xDC00 + (adjusted & 0x3FF)) as u16;
                tokens.push(StreamToken::PassThrough(hi));
                tokens.push(StreamToken::PassThrough(lo));
            }
        }
    }

    tokens.into_iter()
}

/// Helper to convert u32 codepoint to char for HashMap lookup.
fn ch_from_cp(cp: u32) -> char {
    char::from_u32(cp).unwrap_or('\u{FFFD}')
}

// ===========================================================================
// Decode: Intermediate Token Stream → UTF-8
// ===========================================================================

/// Decode an intermediate token stream to a UTF-8 string.
pub fn decode_to_utf8(tokens: &[StreamToken]) -> String {
    let mut result = String::new();
    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {
            StreamToken::Literal(b) => {
                result.push(*b as char);
            }
            StreamToken::Mapped(raw) => {
                result.push_str(&decode_mapped(*raw));
            }
            StreamToken::Tagged(tag_val) => {
                result.push_str(&decode_tagged(*tag_val));
            }
            StreamToken::PassThrough(code) => {
                // Check for surrogate pair
                if (0xD800..=0xDBFF).contains(code)
                    && let Some(StreamToken::PassThrough(lo)) = tokens.get(i + 1)
                    && (0xDC00..=0xDFFF).contains(lo)
                {
                    let cp = 0x10000 + ((*code as u32 - 0xD800) << 10) + (*lo as u32 - 0xDC00);
                    result.push(ch_from_cp(cp));
                    i += 2;
                    continue;
                }
                result.push(ch_from_cp(*code as u32));
            }
        }
        i += 1;
    }
    result
}

/// Decode a mapped intermediate value to a UTF-8 string.
fn decode_mapped(raw: i32) -> String {
    if raw == 0 || !(0..=0xCFFF).contains(&raw) {
        return "\u{FFFD}".into();
    }

    let initial = ((raw as u16) & 0x7C00) >> 10;
    let medial = ((raw as u16) & 0x3E0) >> 5;
    let final_c = (raw as u16) & 0x1F;

    match (initial, medial) {
        (i, m) if i > 0 && m > 0 => {
            // Completed syllable
            let uni_initial = KCS_TO_UNICODE_INITIAL[i as usize] as u32;
            let uni_medial = KCS_TO_UNICODE_MEDIAL[m as usize] as u32;
            let uni_final = KCS_TO_UNICODE_FINAL[final_c as usize] as u32;
            let cp = SYLLABLE_BASE + (uni_initial * N_MEDIAL * N_FINAL) + (uni_medial * N_FINAL) + uni_final;
            char::from_u32(cp)
                .map(|c| c.to_string())
                .unwrap_or_else(|| "\u{FFFD}".into())
        }
        (i, 0) if i > 0 => {
            // Initial only → Compatibility Jamo Consonant
            KCS_INITIAL_TO_COMPAT
                .get(i as usize)
                .and_then(|&cp| char::from_u32(cp))
                .map(|c| c.to_string())
                .unwrap_or_else(|| "\u{FFFD}".into())
        }
        (0, m) if m > 0 => {
            // Medial only → Compatibility Jamo Vowel
            KCS_MEDIAL_TO_COMPAT
                .get(m as usize)
                .and_then(|&cp| char::from_u32(cp))
                .map(|c| c.to_string())
                .unwrap_or_else(|| "\u{FFFD}".into())
        }
        _ => "\u{FFFD}".into(),
    }
}

/// Decode a tagged value to a UTF-8 string.
fn decode_tagged(tag_val: u16) -> String {
    let tag = tag_val & 0xFF00;
    let idx = (tag_val & 0x00FF) as usize;

    match tag {
        0x0100 => KCS_INITIAL_TO_COMPAT
            .get(idx + 1)
            .and_then(|&cp| char::from_u32(cp))
            .map(|c| c.to_string())
            .unwrap_or_default(),
        0x0200 => KCS_MEDIAL_TO_COMPAT
            .get(idx + 1)
            .and_then(|&cp| char::from_u32(cp))
            .map(|c| c.to_string())
            .unwrap_or_default(),
        0x0300 => KCS_FINAL_TO_COMPAT
            .get(idx + 1)
            .and_then(|&cp| char::from_u32(cp))
            .map(|c| c.to_string())
            .unwrap_or_default(),
        _ => tagged_to_unicode()
            .get(&tag_val)
            .map(|c| c.to_string())
            .unwrap_or_else(|| "\u{FFFD}".into()),
    }
}

// ===========================================================================
// Convenience functions
// ===========================================================================

/// Convert KCS-encoded byte sequence to UTF-8 string.
pub fn kcs_to_utf8(data: &[u8], src: &CodData) -> String {
    let tokens = crate::codec::encode_stream(data, src);
    decode_to_utf8(&tokens)
}

/// Convert UTF-8 string to KCS-encoded byte sequence.
pub fn utf8_to_kcs(text: &str, dst: &CodData) -> Vec<u8> {
    let tokens = encode_from_utf8(text);
    crate::codec::decode_stream(&tokens, dst)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_syllable_ga() {
        let tokens = encode_from_utf8("가");
        assert_eq!(tokens, vec![StreamToken::Mapped(0x0420)]);
    }

    #[test]
    fn test_encode_syllable_gul() {
        let tokens = encode_from_utf8("글");
        assert_eq!(tokens, vec![StreamToken::Mapped(0x0524)]);
    }

    #[test]
    fn test_decode_syllable_ga() {
        let tokens = vec![StreamToken::Mapped(0x0420)];
        assert_eq!(decode_to_utf8(&tokens), "가");
    }

    #[test]
    fn test_roundtrip_syllables() {
        let test_cases = "가나다라마바사아자차카타파하까따빠싸짜";
        let tokens = encode_from_utf8(test_cases);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, test_cases);
    }

    #[test]
    fn test_roundtrip_complex_syllables() {
        let test_cases = "조선어입니다";
        let tokens = encode_from_utf8(test_cases);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, test_cases);
    }

    #[test]
    fn test_roundtrip_all_initials() {
        let text = "가나다라마바사아자차카타파하까따빠싸짜";
        let tokens = encode_from_utf8(text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }

    #[test]
    fn test_roundtrip_all_medials() {
        let text = "가갸거겨고교구규그기개걔게계괴귀";
        let tokens = encode_from_utf8(text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }

    #[test]
    fn test_encode_compat_jamo_consonant() {
        let tokens = encode_from_utf8("ㄱ");
        assert_eq!(tokens, vec![StreamToken::Tagged(0x0100)]);
    }

    #[test]
    fn test_encode_compat_jamo_medial() {
        let tokens = encode_from_utf8("ㅏ");
        assert_eq!(tokens, vec![StreamToken::Tagged(0x0200)]);
    }

    #[test]
    fn test_encode_compat_jamo_compound_final() {
        let tokens = encode_from_utf8("ㄳ");
        assert_eq!(tokens, vec![StreamToken::Tagged(0x030F)]);
    }

    #[test]
    fn test_decode_tagged_jamo() {
        let tokens = vec![
            StreamToken::Tagged(0x0100),
            StreamToken::Tagged(0x0200),
            StreamToken::Tagged(0x030F),
        ];
        assert_eq!(decode_to_utf8(&tokens), "ㄱㅏㄳ");
    }

    #[test]
    fn test_roundtrip_jamo() {
        let text = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
        let tokens = encode_from_utf8(text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }

    #[test]
    fn test_roundtrip_medials_compat() {
        let text = "ㅏㅑㅓㅕㅗㅛㅜㅠㅡㅣㅐㅒㅔㅖㅚㅟㅢㅘㅝㅙㅞ";
        let tokens = encode_from_utf8(text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }

    #[test]
    fn test_mixed_ascii_korean() {
        let text = "Hello 안녕 World";
        let tokens = encode_from_utf8(text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }

    #[test]
    fn test_encode_ascii() {
        let tokens = encode_from_utf8("ABC\n");
        assert_eq!(
            tokens,
            vec![
                StreamToken::Literal(b'A'),
                StreamToken::Literal(b'B'),
                StreamToken::Literal(b'C'),
                StreamToken::Literal(b'\n'),
            ]
        );
    }

    #[test]
    fn test_passthrough_non_korean() {
        let tokens = encode_from_utf8("😀");
        assert_eq!(
            tokens,
            vec![StreamToken::PassThrough(0xD83D), StreamToken::PassThrough(0xDE00)]
        );
        assert_eq!(decode_to_utf8(&tokens), "😀");
    }

    #[test]
    fn test_symbol_mapping() {
        let tokens = encode_from_utf8("０");
        assert_eq!(tokens.len(), 1);
        assert!(matches!(tokens[0], StreamToken::Tagged(t) if t >= 0x0400));
        assert_eq!(decode_to_utf8(&tokens), "０");
    }

    #[test]
    fn test_exhaustive_syllable_roundtrip() {
        let text: String = (0xAC00..=0xD7A3)
            .filter_map(char::from_u32)
            .collect();
        let tokens = encode_from_utf8(&text);
        let decoded = decode_to_utf8(&tokens);
        assert_eq!(decoded, text);
    }
}
