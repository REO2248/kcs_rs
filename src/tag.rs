use std::collections::HashMap;

pub const ARRAY_ORDER: [(&str, usize, usize); 29] = [
    ("db0_dac", 0xdb0, 0xdac),
    ("dc4_dc0", 0xdc4, 0xdc0),
    ("ef0_eec", 0xef0, 0xeec),
    ("f04_f00", 0xf04, 0xf00),
    ("f18_f14", 0xf18, 0xf14),
    ("f2c_f28", 0xf2c, 0xf28),
    ("f40_f3c", 0xf40, 0xf3c),
    ("f54_f50", 0xf54, 0xf50),
    ("f68_f64", 0xf68, 0xf64),
    ("f7c_f78", 0xf7c, 0xf78),
    ("f90_f8c", 0xf90, 0xf8c),
    ("fa4_fa0", 0xfa4, 0xfa0),
    ("fb8_fb4", 0xfb8, 0xfb4),
    ("fcc_fc8", 0xfcc, 0xfc8),
    ("fe0_fdc", 0xfe0, 0xfdc),
    ("ff4_ff0", 0xff4, 0xff0),
    ("1008_1004", 0x1008, 0x1004),
    ("101c_1018", 0x101c, 0x1018),
    ("1030_102c", 0x1030, 0x102c),
    ("1044_1040", 0x1044, 0x1040),
    ("1058_1054", 0x1058, 0x1054),
    ("106c_1068", 0x106c, 0x1068),
    ("1080_107c", 0x1080, 0x107c),
    ("1094_1090", 0x1094, 0x1090),
    ("10a8_10a4", 0x10a8, 0x10a4),
    ("10bc_10b8", 0x10bc, 0x10b8),
    ("10d0_10cc", 0x10d0, 0x10cc),
    ("10e4_10e0", 0x10e4, 0x10e0),
    ("10f8_10f4", 0x10f8, 0x10f4),
];

pub const TAGS: [u16; 27] = [
    0x500, 0x600, 0x700, 0x800, 0x900, 0xa00, 0xb00, 0xc00, 0xd00, 0xe00, 0xf00, 0x1000, 0x1100,
    0x1200, 0x1300, 0x1400, 0x1500, 0x1600, 0x1700, 0x1800, 0x1900, 0x2100, 0x2200, 0x2300, 0x2400,
    0x2500, 0x2600,
];

pub fn tag_to_array(tag: u16) -> Option<&'static str> {
    match tag {
        0x100 => Some("block_aa"),
        0x200 => Some("block_d0"),
        0x300 => Some("block_fa"),
        0x400 => Some("block_de6"),
        0x500 => Some("ef0_eec"),
        0x600 => Some("f04_f00"),
        0x700 => Some("f18_f14"),
        0x800 => Some("f2c_f28"),
        0x900 => Some("f40_f3c"),
        0xa00 => Some("f54_f50"),
        0xb00 => Some("f68_f64"),
        0xc00 => Some("f7c_f78"),
        0xd00 => Some("f90_f8c"),
        0xe00 => Some("fa4_fa0"),
        0xf00 => Some("fb8_fb4"),
        0x1000 => Some("fcc_fc8"),
        0x1100 => Some("fe0_fdc"),
        0x1200 => Some("ff4_ff0"),
        0x1300 => Some("1008_1004"),
        0x1400 => Some("101c_1018"),
        0x1500 => Some("1030_102c"),
        0x1600 => Some("1044_1040"),
        0x1700 => Some("1058_1054"),
        0x1800 => Some("106c_1068"),
        0x1900 => Some("1080_107c"),
        0x2100 => Some("1094_1090"),
        0x2200 => Some("10a8_10a4"),
        0x2300 => Some("10bc_10b8"),
        0x2400 => Some("10d0_10cc"),
        0x2500 => Some("10e4_10e0"),
        0x2600 => Some("10f8_10f4"),
        _ => None,
    }
}

pub struct TagMap {
    pub unicode_to_tagged: HashMap<char, u16>,
    pub tagged_to_unicode: HashMap<u16, char>,
}

pub fn build_tag_maps() -> TagMap {
    let mut unicode_to_tagged = HashMap::new();
    let mut tagged_to_unicode = HashMap::new();

    for table in super::symbol_map::ALL_SYMBOLS {
        for &(tag, ch) in *table {
            unicode_to_tagged.insert(ch, tag);
            tagged_to_unicode.insert(tag, ch);
        }
    }

    TagMap {
        unicode_to_tagged,
        tagged_to_unicode,
    }
}
