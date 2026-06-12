//! KCS Jamo tables and index mapping tables.
//!
//! KCS uses a unique ordering for jamo that differs from Unicode:
//! - Basic consonants/vowels first, then tensed/compound forms
//! - This requires explicit mapping tables between KCS and Unicode indices

/// KCS Initial Consonant names (index 0 = unused, 1-19 = valid)
pub const KCS_INITIAL_CONSONANTS: &[&str] = &[
    "",   // 0: unused
    "ㄱ", // 1: g/k
    "ㄴ", // 2: n
    "ㄷ", // 3: d/t
    "ㄹ", // 4: r/l
    "ㅁ", // 5: m
    "ㅂ", // 6: b/p
    "ㅅ", // 7: s
    "ㅇ", // 8: silent/ng
    "ㅈ", // 9: j
    "ㅊ", // 10: ch
    "ㅋ", // 11: kh
    "ㅌ", // 12: th
    "ㅍ", // 13: ph
    "ㅎ", // 14: h
    "ㄲ", // 15: kk (tensed)
    "ㄸ", // 16: tt (tensed)
    "ㅃ", // 17: pp (tensed)
    "ㅆ", // 18: ss (tensed)
    "ㅉ", // 19: jj (tensed)
];

/// KCS Medial Vowel names (index 0 = unused, 1-21 = valid)
pub const KCS_MEDIAL_VOWELS: &[&str] = &[
    "",   // 0: unused
    "ㅏ", // 1: a
    "ㅑ", // 2: ya
    "ㅓ", // 3: eo
    "ㅕ", // 4: yeo
    "ㅗ", // 5: o
    "ㅛ", // 6: yo
    "ㅜ", // 7: u
    "ㅠ", // 8: yu
    "ㅡ", // 9: eu
    "ㅣ", // 10: i
    "ㅐ", // 11: ae
    "ㅒ", // 12: yae
    "ㅔ", // 13: e
    "ㅖ", // 14: ye
    "ㅚ", // 15: oe
    "ㅟ", // 16: wi
    "ㅢ", // 17: ui
    "ㅘ", // 18: wa
    "ㅝ", // 19: wo
    "ㅙ", // 20: wae
    "ㅞ", // 21: we
];

/// KCS Final Consonant names (index 0 = none/open syllable, 1-27 = valid)
pub const KCS_FINAL_CONSONANTS: &[&str] = &[
    "",   // 0: none (open syllable)
    "ㄱ", // 1: k
    "ㄴ", // 2: n
    "ㄷ", // 3: t
    "ㄹ", // 4: l
    "ㅁ", // 5: m
    "ㅂ", // 6: p
    "ㅅ", // 7: s
    "ㅇ", // 8: ng
    "ㅈ", // 9: j
    "ㅊ", // 10: ch
    "ㅋ", // 11: kh
    "ㅌ", // 12: th
    "ㅍ", // 13: ph
    "ㅎ", // 14: h
    "ㄲ", // 15: kk
    "ㄳ", // 16: ks
    "ㄵ", // 17: nj
    "ㄶ", // 18: nh
    "ㄺ", // 19: lg
    "ㄻ", // 20: lm
    "ㄼ", // 21: lb
    "ㄽ", // 22: ls
    "ㄾ", // 23: lt
    "ㄿ", // 24: lp
    "ㅀ", // 25: lh
    "ㅄ", // 26: ps
    "ㅆ", // 27: ss
];

// KCS → Unicode index mapping tables

/// KCS Initial index (1-19) → Unicode Initial index (0-18)
pub const KCS_TO_UNICODE_INITIAL: &[u8] = &[
    0,  // KCS 0 (unused) → dummy
    0,  // KCS 1 (ㄱ) → Unicode 0
    2,  // KCS 2 (ㄴ) → Unicode 2
    3,  // KCS 3 (ㄷ) → Unicode 3
    5,  // KCS 4 (ㄹ) → Unicode 5
    6,  // KCS 5 (ㅁ) → Unicode 6
    7,  // KCS 6 (ㅂ) → Unicode 7
    9,  // KCS 7 (ㅅ) → Unicode 9
    11, // KCS 8 (ㅇ) → Unicode 11
    12, // KCS 9 (ㅈ) → Unicode 12
    14, // KCS 10 (ㅊ) → Unicode 14
    15, // KCS 11 (ㅋ) → Unicode 15
    16, // KCS 12 (ㅌ) → Unicode 16
    17, // KCS 13 (ㅍ) → Unicode 17
    18, // KCS 14 (ㅎ) → Unicode 18
    1,  // KCS 15 (ㄲ) → Unicode 1
    4,  // KCS 16 (ㄸ) → Unicode 4
    8,  // KCS 17 (ㅃ) → Unicode 8
    10, // KCS 18 (ㅆ) → Unicode 10
    13, // KCS 19 (ㅉ) → Unicode 13
];

/// Unicode Initial index (0-18) → KCS Initial index (1-19)
pub const UNICODE_TO_KCS_INITIAL: &[u8] = &[
    1,  // Unicode 0 (ㄱ) → KCS 1
    15, // Unicode 1 (ㄲ) → KCS 15
    2,  // Unicode 2 (ㄴ) → KCS 2
    3,  // Unicode 3 (ㄷ) → KCS 3
    16, // Unicode 4 (ㄸ) → KCS 16
    4,  // Unicode 5 (ㄹ) → KCS 4
    5,  // Unicode 6 (ㅁ) → KCS 5
    6,  // Unicode 7 (ㅂ) → KCS 6
    17, // Unicode 8 (ㅃ) → KCS 17
    7,  // Unicode 9 (ㅅ) → KCS 7
    18, // Unicode 10 (ㅆ) → KCS 18
    8,  // Unicode 11 (ㅇ) → KCS 8
    9,  // Unicode 12 (ㅈ) → KCS 9
    19, // Unicode 13 (ㅉ) → KCS 19
    10, // Unicode 14 (ㅊ) → KCS 10
    11, // Unicode 15 (ㅋ) → KCS 11
    12, // Unicode 16 (ㅌ) → KCS 12
    13, // Unicode 17 (ㅍ) → KCS 13
    14, // Unicode 18 (ㅎ) → KCS 14
];

/// KCS Medial index (1-21) → Unicode Medial index (0-20)
pub const KCS_TO_UNICODE_MEDIAL: &[u8] = &[
    0,  // KCS 0 (unused) → dummy
    0,  // KCS 1 (ㅏ) → Unicode 0
    2,  // KCS 2 (ㅑ) → Unicode 2
    4,  // KCS 3 (ㅓ) → Unicode 4
    6,  // KCS 4 (ㅕ) → Unicode 6
    8,  // KCS 5 (ㅗ) → Unicode 8
    12, // KCS 6 (ㅛ) → Unicode 12
    13, // KCS 7 (ㅜ) → Unicode 13
    17, // KCS 8 (ㅠ) → Unicode 17
    18, // KCS 9 (ㅡ) → Unicode 18
    20, // KCS 10 (ㅣ) → Unicode 20
    1,  // KCS 11 (ㅐ) → Unicode 1
    3,  // KCS 12 (ㅒ) → Unicode 3
    5,  // KCS 13 (ㅔ) → Unicode 5
    7,  // KCS 14 (ㅖ) → Unicode 7
    11, // KCS 15 (ㅚ) → Unicode 11
    16, // KCS 16 (ㅟ) → Unicode 16
    19, // KCS 17 (ㅢ) → Unicode 19
    9,  // KCS 18 (ㅘ) → Unicode 9
    14, // KCS 19 (ㅝ) → Unicode 14
    10, // KCS 20 (ㅙ) → Unicode 10
    15, // KCS 21 (ㅞ) → Unicode 15
];

/// Unicode Medial index (0-20) → KCS Medial index (1-21)
pub const UNICODE_TO_KCS_MEDIAL: &[u8] = &[
    1,  // Unicode 0 (ㅏ) → KCS 1
    11, // Unicode 1 (ㅐ) → KCS 11
    2,  // Unicode 2 (ㅑ) → KCS 2
    12, // Unicode 3 (ㅒ) → KCS 12
    3,  // Unicode 4 (ㅓ) → KCS 3
    13, // Unicode 5 (ㅔ) → KCS 13
    4,  // Unicode 6 (ㅕ) → KCS 4
    14, // Unicode 7 (ㅖ) → KCS 14
    5,  // Unicode 8 (ㅗ) → KCS 5
    18, // Unicode 9 (ㅘ) → KCS 18
    20, // Unicode 10 (ㅙ) → KCS 20
    15, // Unicode 11 (ㅚ) → KCS 15
    6,  // Unicode 12 (ㅛ) → KCS 6
    7,  // Unicode 13 (ㅜ) → KCS 7
    19, // Unicode 14 (ㅝ) → KCS 19
    21, // Unicode 15 (ㅞ) → KCS 21
    16, // Unicode 16 (ㅟ) → KCS 16
    8,  // Unicode 17 (ㅠ) → KCS 8
    9,  // Unicode 18 (ㅡ) → KCS 9
    17, // Unicode 19 (ㅢ) → KCS 17
    10, // Unicode 20 (ㅣ) → KCS 10
];

/// KCS Final index (1-27) → Unicode Final index (1-27, 0=none)
pub const KCS_TO_UNICODE_FINAL: &[u8] = &[
    0,  // KCS 0 (none) → Unicode 0
    1,  // KCS 1 (ㄱ) → Unicode 1
    4,  // KCS 2 (ㄴ) → Unicode 4
    7,  // KCS 3 (ㄷ) → Unicode 7
    8,  // KCS 4 (ㄹ) → Unicode 8
    16, // KCS 5 (ㅁ) → Unicode 16
    17, // KCS 6 (ㅂ) → Unicode 17
    19, // KCS 7 (ㅅ) → Unicode 19
    21, // KCS 8 (ㅇ) → Unicode 21
    22, // KCS 9 (ㅈ) → Unicode 22
    23, // KCS 10 (ㅊ) → Unicode 23
    24, // KCS 11 (ㅋ) → Unicode 24
    25, // KCS 12 (ㅌ) → Unicode 25
    26, // KCS 13 (ㅍ) → Unicode 26
    27, // KCS 14 (ㅎ) → Unicode 27
    2,  // KCS 15 (ㄲ) → Unicode 2
    3,  // KCS 16 (ㄳ) → Unicode 3
    5,  // KCS 17 (ㄵ) → Unicode 5
    6,  // KCS 18 (ㄶ) → Unicode 6
    9,  // KCS 19 (ㄺ) → Unicode 9
    10, // KCS 20 (ㄻ) → Unicode 10
    11, // KCS 21 (ㄼ) → Unicode 11
    12, // KCS 22 (ㄽ) → Unicode 12
    13, // KCS 23 (ㄾ) → Unicode 13
    14, // KCS 24 (ㄿ) → Unicode 14
    15, // KCS 25 (ㅀ) → Unicode 15
    18, // KCS 26 (ㅄ) → Unicode 18
    20, // KCS 27 (ㅆ) → Unicode 20
];

/// Unicode Final index (0-27) → KCS Final index (0-27)
pub const UNICODE_TO_KCS_FINAL: &[u8] = &[
    0,  // Unicode 0 (none) → KCS 0
    1,  // Unicode 1 (ㄱ) → KCS 1
    15, // Unicode 2 (ㄲ) → KCS 15
    16, // Unicode 3 (ㄳ) → KCS 16
    2,  // Unicode 4 (ㄴ) → KCS 2
    17, // Unicode 5 (ㄵ) → KCS 17
    18, // Unicode 6 (ㄶ) → KCS 18
    3,  // Unicode 7 (ㄷ) → KCS 3
    4,  // Unicode 8 (ㄹ) → KCS 4
    19, // Unicode 9 (ㄺ) → KCS 19
    20, // Unicode 10 (ㄻ) → KCS 20
    21, // Unicode 11 (ㄼ) → KCS 21
    22, // Unicode 12 (ㄽ) → KCS 22
    23, // Unicode 13 (ㄾ) → KCS 23
    24, // Unicode 14 (ㄿ) → KCS 24
    25, // Unicode 15 (ㅀ) → KCS 25
    5,  // Unicode 16 (ㅁ) → KCS 5
    6,  // Unicode 17 (ㅂ) → KCS 6
    26, // Unicode 18 (ㅄ) → KCS 26
    7,  // Unicode 19 (ㅅ) → KCS 7
    27, // Unicode 20 (ㅆ) → KCS 27
    8,  // Unicode 21 (ㅇ) → KCS 8
    9,  // Unicode 22 (ㅈ) → KCS 9
    10, // Unicode 23 (ㅊ) → KCS 10
    11, // Unicode 24 (ㅋ) → KCS 11
    12, // Unicode 25 (ㅌ) → KCS 12
    13, // Unicode 26 (ㅍ) → KCS 13
    14, // Unicode 27 (ㅎ) → KCS 14
];
