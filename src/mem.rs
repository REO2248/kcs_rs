//! Binary reading utilities and .cod file section parsing.
//!
//! The .cod file format consists of fixed-length blocks followed by variable-length
//! word arrays. This module handles the low-level binary parsing.

use crate::error::{KcsError, KcsResult};

/// Read a little-endian u16 from `data` at `offset`.
///
/// Returns `None` if there aren't enough bytes remaining.
#[inline]
pub fn read_u16_le(data: &[u8], offset: usize) -> Option<u16> {
    data.get(offset..offset + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
}

/// Read a little-endian u16, returning 0 on out-of-bounds.
#[inline]
pub fn word_at(mem: &[u8], offset: usize) -> u16 {
    read_u16_le(mem, offset).unwrap_or(0)
}

/// Read a little-endian u32, returning 0 on out-of-bounds.
#[inline]
pub fn dword_at(mem: &[u8], offset: usize) -> u32 {
    mem.get(offset..offset + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .unwrap_or(0)
}

/// Read a fixed-size block from `data`, advancing `offset`.
///
/// Returns fewer bytes if `data` is shorter than requested.
pub fn read_block(data: &[u8], offset: &mut usize, size: usize) -> Vec<u8> {
    let end = (*offset + size).min(data.len());
    let block = data[*offset..end].to_vec();
    *offset = end;
    block
}

/// Read a length-prefixed u16 array from `data`, advancing `offset`.
///
/// Format: u16 LE count, followed by `count` u16 LE values.
pub fn read_word_array(data: &[u8], offset: &mut usize) -> Vec<u16> {
    let count = read_u16_le(data, *offset).unwrap_or(0);
    *offset += 2;
    (0..count)
        .map(|_| {
            let v = read_u16_le(data, *offset).unwrap_or(0);
            *offset += 2;
            v
        })
        .collect()
}

/// Parsed sections from a .cod file header.
///
/// Each section corresponds to a fixed block in the binary format.
pub struct Sections {
    pub header0: Vec<u8>,
    pub block_de6: Vec<u8>,
    pub block_24: Vec<u8>,
    pub block_4a: Vec<u8>,
    pub block_74: Vec<u8>,
    pub block_aa: Vec<u8>,
    pub block_d0: Vec<u8>,
    pub block_fa: Vec<u8>,
    pub block_130: Vec<u8>,
}

/// Minimum file size for a valid .cod file (fixed blocks only).
const MIN_COD_SIZE: usize = 0x20 + 0x100 + 0x26 + 0x2a + 0x36 + 0x26 + 0x2a + 0x36 + 0xc78;

/// Parse the fixed-length sections from a .cod file buffer.
pub fn parse_sections(buf: &[u8]) -> KcsResult<Sections> {
    if buf.len() < MIN_COD_SIZE {
        return Err(KcsError::FileTooSmall {
            expected: MIN_COD_SIZE,
            actual: buf.len(),
        });
    }

    let mut offset = 0usize;

    let header0 = read_block(buf, &mut offset, 0x20);
    if header0.len() != 0x20 {
        return Err(KcsError::CorruptedData("Incomplete header0 block".into()));
    }
    let block_de6 = read_block(buf, &mut offset, 0x100);
    if block_de6.len() != 0x100 {
        return Err(KcsError::CorruptedData("Incomplete block_de6".into()));
    }
    let block_24 = read_block(buf, &mut offset, 0x26);
    let block_4a = read_block(buf, &mut offset, 0x2a);
    let block_74 = read_block(buf, &mut offset, 0x36);
    let block_aa = read_block(buf, &mut offset, 0x26);
    let block_d0 = read_block(buf, &mut offset, 0x2a);
    let block_fa = read_block(buf, &mut offset, 0x36);
    let block_130 = read_block(buf, &mut offset, 0xc78);
    if block_130.len() != 0xc78 {
        return Err(KcsError::CorruptedData("Incomplete block_130".into()));
    }

    Ok(Sections {
        header0,
        block_de6,
        block_24,
        block_4a,
        block_74,
        block_aa,
        block_d0,
        block_fa,
        block_130,
    })
}

/// Reconstruct the flat memory layout from parsed .cod sections.
///
/// The resulting 0x1200-byte buffer is the runtime representation used by
/// the composition algorithm and lookup tables.
pub fn build_mem(sections: &Sections) -> Vec<u8> {
    let mut mem = vec![0u8; 0x1200];

    let layout: &[(usize, &[u8])] = &[
        (0x004, &sections.header0),
        (0x024, &sections.block_24),
        (0x04a, &sections.block_4a),
        (0x074, &sections.block_74),
        (0x0aa, &sections.block_aa),
        (0x0d0, &sections.block_d0),
        (0x0fa, &sections.block_fa),
        (0x130, &sections.block_130),
        (0xde6, &sections.block_de6),
    ];

    for &(offset, block) in layout {
        mem[offset..offset + block.len()].copy_from_slice(block);
    }

    mem
}
