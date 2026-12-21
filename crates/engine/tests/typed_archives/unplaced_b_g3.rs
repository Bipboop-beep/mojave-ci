//! Differential tests for `engine_typed::archives::unplaced_b_g3` (37 zlib 1.2.1 functions from
//! `unplaced-b-012` [15] and `unplaced-b-013` [22]). Pure integer code.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::archives::{self, unplaced_b_g3};

const MALLOC: u32 = 0x00ec_d1c7;
const FREE: u32 = 0x00ec_d291;

// `.rdata` table addresses matching FalloutNV.exe zlib 1.2.1 layout.
const FIXED_LEN_CODES: u32 = 0x010a_5a98;
const FIXED_DIST_CODES: u32 = 0x010a_6298;
const CODE_LENGTH_ORDER: u32 = 0x010a_6318;
const LEVEL_TABLE: u32 = 0x010a_6378;
const VERSION_STRING: u32 = 0x010a_63f0;
const MESSAGE_TABLE: u32 = 0x010a_63f8;
const LENGTH_BASE: u32 = 0x010a_6450;
const LENGTH_EXTRA: u32 = 0x010a_6490;
const DISTANCE_BASE: u32 = 0x010a_64d0;
const DISTANCE_EXTRA: u32 = 0x010a_6510;
const CRC_TABLE_0: u32 = 0x010a_6550;
const CRC_SWAPPED_0: u32 = 0x010a_7550;

const LENGTH_EXTRA_BITS: u32 = 0x010a_8550;
const BIT_LENGTH_ORDER: u32 = 0x010a_85c4;
const DISTANCE_EXTRA_BITS: u32 = 0x010a_85d8;
const BIT_LENGTH_EXTRA_BITS: u32 = 0x010a_8650;
const STATIC_LTREE: u32 = 0x010a_86a0;
const STATIC_DTREE: u32 = 0x010a_8b20;
const DISTANCE_CODE_TABLE: u32 = 0x010a_8b98;
const LENGTH_CODE_TABLE: u32 = 0x010a_8d98;
const LENGTH_BASES: u32 = 0x010a_8e98;
const DISTANCE_BASES: u32 = 0x010a_8f10;

const STATIC_LITERAL_DESC: u32 = 0x011a_d770;
const STATIC_DISTANCE_DESC: u32 = 0x011a_d784;
const STATIC_BL_DESC: u32 = 0x011a_d798;
const COMPRESS_VERSION: u32 = 0x011a_d7ac;

const DS_WSIZE: u32 = 0x24;
const DS_WINDOW: u32 = 0x30;
const DS_PREV: u32 = 0x38;
const DS_HEAD: u32 = 0x3c;
const DS_HASH_SIZE: u32 = 0x44;
const DS_BLOCK_START: u32 = 0x54;
const DS_STRSTART: u32 = 0x64;
const DS_LOOKAHEAD: u32 = 0x6c;
const DS_PREV_LENGTH: u32 = 0x70;
const DS_NICE_MATCH: u32 = 0x88;
const DS_LIT_BUFSIZE: u32 = 0x1694;
const DS_LAST_LIT: u32 = 0x1698;

fn fill_sentinel(e: &mut Engine, addr: u32, size: u32) {
    let mut off = 0u32;
    while off + 4 <= size {
        e.mem.set_u32(addr + off, 0x6b6b_6b6b);
        off += 4;
    }
    while off < size {
        e.mem.set_u8(addr + off, 0x6b);
        off += 1;
    }
}

fn bit_reverse(mut code: u32, len: u32) -> u32 {
    let mut res = 0u32;
    for _ in 0..len {
        res = (res << 1) | (code & 1);
        code >>= 1;
    }
    res
}

/// Populates standard RFC 1951 / IEEE CRC-32 / zlib 1.2.1 static tables programmatically.
fn init_zlib_env(e: &mut Engine) {
    for page in [
        0x010a_5000u32,
        0x010a_6000,
        0x010a_7000,
        0x010a_8000,
        0x010a_9000,
        0x011a_d000,
    ] {
        e.map(page, 0x1000);
    }

    e.register(MALLOC, |e, a| {
        let sz = a[0].max(4);
        let p = e.mem.alloc(sz);
        fill_sentinel(e, p, sz);
        p.into_ret()
    });
    e.register(FREE, |_, _| Ret::default());

    // Version strings ("1.2.1\0").
    e.mem.write(VERSION_STRING, b"1.2.1\0");
    e.mem.write(COMPRESS_VERSION, b"1.2.1\0");

    // Error message pointer table (10 distinct non-zero message addresses).
    for i in 0..10u32 {
        e.mem.set_u32(MESSAGE_TABLE + 4 * i, 0x011a_d400 + i * 0x10);
    }

    // Inflate code-length order (19 u16s).
    const ORDER: [u16; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    for (i, &v) in ORDER.iter().enumerate() {
        e.mem.set_u16(CODE_LENGTH_ORDER + 2 * i as u32, v);
        e.mem.set_u8(BIT_LENGTH_ORDER + i as u32, v as u8);
    }

    // RFC 1951 length/distance base & extra tables for inflate_table.
    const LBASE: [u16; 31] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258, 0, 0,
    ];
    const LEXT: [u16; 31] = [
        16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 18, 18, 18, 18, 19, 19, 19, 19, 20, 20, 20,
        20, 21, 21, 21, 21, 16, 76, 66,
    ];
    const DBASE: [u16; 32] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577, 0, 0,
    ];
    const DEXT: [u16; 32] = [
        16, 16, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26,
        26, 27, 27, 28, 28, 29, 29, 64, 64,
    ];
    for (i, (&b, &x)) in LBASE.iter().zip(LEXT.iter()).enumerate() {
        e.mem.set_u16(LENGTH_BASE + 2 * i as u32, b);
        e.mem.set_u16(LENGTH_EXTRA + 2 * i as u32, x);
    }
    for (i, (&b, &x)) in DBASE.iter().zip(DEXT.iter()).enumerate() {
        e.mem.set_u16(DISTANCE_BASE + 2 * i as u32, b);
        e.mem.set_u16(DISTANCE_EXTRA + 2 * i as u32, x);
    }

    // Standard IEEE 802.3 CRC-32 slicing-by-4 tables (little and byte-swapped).
    let mut t0 = [0u32; 256];
    for n in 0..256u32 {
        let mut c = n;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        t0[n as usize] = c;
    }
    for n in 0..256u32 {
        let mut c = t0[n as usize];
        for k in 0..4u32 {
            if k > 0 {
                c = t0[(c & 0xff) as usize] ^ (c >> 8);
            }
            e.mem.set_u32(CRC_TABLE_0 + k * 0x400 + n * 4, c);
            e.mem
                .set_u32(CRC_SWAPPED_0 + k * 0x400 + n * 4, c.swap_bytes());
        }
    }

    // Deflate configuration_table (levels 0..=9).
    const CONFIGS: [(u16, u16, u16, u16, u32); 10] = [
        (0, 0, 0, 0, 0x00b4_77e0),
        (4, 4, 8, 4, 0x00b4_7d20),
        (4, 5, 16, 8, 0x00b4_7d20),
        (4, 6, 32, 32, 0x00b4_7d20),
        (4, 4, 16, 16, 0x00b4_87b0),
        (8, 16, 32, 32, 0x00b4_87b0),
        (8, 16, 128, 128, 0x00b4_87b0),
        (8, 32, 128, 256, 0x00b4_87b0),
        (32, 128, 258, 1024, 0x00b4_87b0),
        (32, 258, 258, 4096, 0x00b4_87b0),
    ];
    for (i, &(good, lazy, nice, chain, func)) in CONFIGS.iter().enumerate() {
        let at = LEVEL_TABLE + (i as u32) * 12;
        e.mem.set_u16(at, good);
        e.mem.set_u16(at + 2, lazy);
        e.mem.set_u16(at + 4, nice);
        e.mem.set_u16(at + 6, chain);
        e.mem.set_u32(at + 8, func);
    }

    // Deflate trees extra bits and base tables.
    const EXTRA_LBITS: [i32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const EXTRA_DBITS: [i32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    for (i, &b) in EXTRA_LBITS.iter().enumerate() {
        e.mem.set_i32(LENGTH_EXTRA_BITS + 4 * i as u32, b);
    }
    for (i, &b) in EXTRA_DBITS.iter().enumerate() {
        e.mem.set_i32(DISTANCE_EXTRA_BITS + 4 * i as u32, b);
    }
    // Repeat symbols 16, 17 and 18 carry extra bits in the code-length alphabet.
    for (symbol, width) in [(16, 2), (17, 3), (18, 7)] {
        e.mem.set_u32(BIT_LENGTH_EXTRA_BITS + 4 * symbol, width);
    }
    let mut length = 0u32;
    for code in 0..28u32 {
        e.mem.set_i32(LENGTH_BASES + 4 * code, length as i32);
        for _ in 0..(1u32 << EXTRA_LBITS[code as usize]) {
            e.mem.set_u8(LENGTH_CODE_TABLE + length, code as u8);
            length += 1;
        }
    }
    e.mem.set_i32(LENGTH_BASES + 4 * 28, 0);
    e.mem.set_u8(LENGTH_CODE_TABLE + 255, 28);

    let mut dist = 0u32;
    for code in 0..16u32 {
        e.mem.set_i32(DISTANCE_BASES + 4 * code, dist as i32);
        for _ in 0..(1u32 << EXTRA_DBITS[code as usize]) {
            e.mem.set_u8(DISTANCE_CODE_TABLE + dist, code as u8);
            dist += 1;
        }
    }
    dist >>= 7;
    for code in 16..30u32 {
        e.mem.set_i32(DISTANCE_BASES + 4 * code, (dist << 7) as i32);
        for _ in 0..(1u32 << (EXTRA_DBITS[code as usize] - 7)) {
            e.mem.set_u8(DISTANCE_CODE_TABLE + 256 + dist, code as u8);
            dist += 1;
        }
    }

    // Static literal/length tree (RFC 1951 canonical codes, bit-reversed).
    let mut bl_count = [0u16; 16];
    let mut lens = [0u16; 288];
    for (sym, len) in lens.iter_mut().enumerate() {
        *len = match sym {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
        bl_count[*len as usize] += 1;
    }
    let mut next_code = [0u16; 16];
    let mut code = 0u16;
    for bits in 1..=15 {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }
    for (sym, &len) in lens.iter().enumerate() {
        let c = next_code[len as usize];
        next_code[len as usize] += 1;
        let rev = bit_reverse(u32::from(c), u32::from(len)) as u16;
        e.mem.set_u16(STATIC_LTREE + 4 * sym as u32, rev);
        e.mem.set_u16(STATIC_LTREE + 4 * sym as u32 + 2, len);
    }
    // Static distance tree (30 5-bit reversed codes).
    for sym in 0..30u32 {
        let rev = bit_reverse(sym, 5) as u16;
        e.mem.set_u16(STATIC_DTREE + 4 * sym, rev);
        e.mem.set_u16(STATIC_DTREE + 4 * sym + 2, 5);
    }

    // Static tree descriptors.
    for &(addr, tree, extra, base, elems, max_bits) in &[
        (
            STATIC_LITERAL_DESC,
            STATIC_LTREE,
            LENGTH_EXTRA_BITS,
            257u32,
            286u32,
            15u32,
        ),
        (
            STATIC_DISTANCE_DESC,
            STATIC_DTREE,
            DISTANCE_EXTRA_BITS,
            0,
            30,
            15,
        ),
        (STATIC_BL_DESC, 0, BIT_LENGTH_EXTRA_BITS, 0, 19, 7),
    ] {
        e.mem.set_u32(addr, tree);
        e.mem.set_u32(addr + 4, extra);
        e.mem.set_u32(addr + 8, base);
        e.mem.set_u32(addr + 12, elems);
        e.mem.set_u32(addr + 16, max_bits);
    }

    // Fixed inflate lookup tables at FIXED_LEN_CODES (512 entries, 9 bits) and
    // FIXED_DIST_CODES (32 entries, 5 bits).
    let mut next_fixed = [0u16; 16];
    let mut fc = 0u16;
    for bits in 1..=15 {
        fc = (fc + bl_count[bits - 1]) << 1;
        next_fixed[bits] = fc;
    }
    for (sym, &len) in lens.iter().enumerate() {
        let c = next_fixed[len as usize];
        next_fixed[len as usize] += 1;
        let rev = bit_reverse(u32::from(c), u32::from(len));
        let (op, val) = if sym < 256 {
            (0u8, sym as u16)
        } else if sym == 256 {
            (96u8, 0u16)
        } else if sym <= 285 {
            let idx = sym - 257;
            (LEXT[idx] as u8, LBASE[idx])
        } else {
            (64u8, 0u16)
        };
        let entry = u32::from(op) | (u32::from(len as u8) << 8) | (u32::from(val) << 16);
        let step = 1u32 << len;
        let mut idx = rev;
        while idx < 512 {
            e.mem.set_u32(FIXED_LEN_CODES + 4 * idx, entry);
            idx += step;
        }
    }
    for sym in 0..32u32 {
        let rev = bit_reverse(sym, 5);
        let op = DEXT[sym as usize] as u8;
        let val = DBASE[sym as usize];
        let entry = u32::from(op) | (5u32 << 8) | (u32::from(val) << 16);
        e.mem.set_u32(FIXED_DIST_CODES + 4 * rev, entry);
    }
}

fn check(diff: Diff) -> Diff {
    diff.control_words(&[MAIN_THREAD])
        .family(&archives::ARCHIVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::crt::CRT)
}

trait Configure: Sized {
    fn with(self, f: impl FnOnce(Self) -> Self) -> Self {
        f(self)
    }
}

impl Configure for Diff {}

/// Packs `(value, bit_count)` fields LSB-first into bytes.
fn pack_bits(fields: &[(u32, u32)]) -> Vec<u8> {
    let total_bits: u32 = fields.iter().map(|&(_, c)| c).sum();
    let mut bytes = vec![0u8; total_bits.div_ceil(8) as usize];
    let mut at = 0usize;
    for &(val, count) in fields {
        for bit in 0..count {
            if (val >> bit) & 1 != 0 {
                bytes[at / 8] |= 1 << (at % 8);
            }
            at += 1;
        }
    }
    bytes
}

fn sample_adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &c in bytes {
        a = (a + u32::from(c)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn sample_crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// Builds a valid minimal zlib stream containing a stored block for `payload`.
fn zlib_stored_stream(payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01]; // zlib CMF/FLG (deflate, 32K, valid check)
    out.push(0x01); // BFINAL=1, BTYPE=00 (stored)
    let len = payload.len() as u16;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&sample_adler32(payload).to_be_bytes());
    out
}

/// Builds a valid gzip stream containing a fixed Huffman block encoding "ABCABCABC".
fn gzip_fixed_stream() -> Vec<u8> {
    // Fixed Huffman: 'A'=65 (8-bit 0x30+65=0x71), 'B'=66 (0x72), 'C'=67 (0x73),
    // match len=6 (sym 260, 7-bit code 4) dist=3 (5-bit code 2), EOB (sym 256, 7-bit code 0).
    let fields = [
        (1, 1), // BFINAL=1
        (1, 2), // BTYPE=01 (fixed)
        (bit_reverse(0x30 + 65, 8), 8),
        (bit_reverse(0x30 + 66, 8), 8),
        (bit_reverse(0x30 + 67, 8), 8),
        (bit_reverse(4, 7), 7), // len 6
        (bit_reverse(2, 5), 5), // dist 3
        (bit_reverse(0, 7), 7), // EOB
    ];
    let body = pack_bits(&fields);
    let plain = b"ABCABCABC";
    let mut out = vec![
        0x1f, 0x8b, // gzip magic
        0x08, // deflate
        0x1e, // FHCRC | FEXTRA | FNAME | FCOMMENT
        0x01, 0x02, 0x03, 0x04, // mtime
        0x00, 0x03, // xfl, os
        0x02, 0x00, b'x', b'y', // FEXTRA (len=2)
        b'f', b'n', 0x00, // FNAME
        b'c', b'm', 0x00, // FCOMMENT
    ];
    let hcrc = (sample_crc32(&out) & 0xffff) as u16;
    out.extend_from_slice(&hcrc.to_le_bytes());
    out.extend_from_slice(&body);
    out.extend_from_slice(&sample_crc32(plain).to_le_bytes());
    out.extend_from_slice(&(plain.len() as u32).to_le_bytes());
    out
}

/// Builds a valid raw deflate stream with a dynamic Huffman block decoding "ABABABAB".
fn raw_dynamic_stream() -> Vec<u8> {
    // HLIT=257 (0), HDIST=1 (0), HCLEN=19 (15).
    // Give code-length symbols 0 (zero) and 8 (literal len 8) and 1 (EOB len 1) and 18 (repeat zeros).
    // Even simpler: use 1-bit code for 'A' (65) and 2-bit codes for 'B' (66) and EOB (256),
    // via code-length lengths: cl[0]=1, cl[1]=2, cl[2]=3, cl[18]=3 -> Kraft sum 1/2+1/4+1/8+1/8=1!
    // Canonical codes for cl:
    //   sym 0 (len 1): 0
    //   sym 1 (len 2): 10 (rev 01)
    //   sym 2 (len 3): 110 (rev 011)
    //   sym 18 (len 3): 111 (rev 111)
    // Order: [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15]
    let mut cl_lens = [0u32; 19];
    cl_lens[2] = 3; // sym 18
    cl_lens[3] = 1; // sym 0
    cl_lens[15] = 3; // sym 2
    cl_lens[17] = 2; // sym 1

    let mut fields: Vec<(u32, u32)> = vec![
        (1, 1),  // BFINAL=1
        (2, 2),  // BTYPE=10 (dynamic)
        (0, 5),  // HLIT - 257 = 0 -> 257 lit/len codes
        (0, 5),  // HDIST - 1 = 0 -> 1 dist code
        (15, 4), // HCLEN - 4 = 15 -> 19 cl codes
    ];
    for &l in &cl_lens {
        fields.push((l, 3));
    }
    // 257 lit/len lengths + 1 dist length = 258 lengths:
    // 0..65: 65 zeros -> sym 18 with extra 65-11=54 (7 bits)
    fields.push((0b111, 3));
    fields.push((54, 7));
    // sym 65 ('A'): len 1 -> cl sym 1 (rev 01, 2 bits)
    fields.push((0b01, 2));
    // sym 66 ('B'): len 2 -> cl sym 2 (rev 011, 3 bits)
    fields.push((0b011, 3));
    // 67..256: 189 zeros -> sym 18 (138 zeros, extra 127) + sym 18 (51 zeros, extra 40)
    fields.push((0b111, 3));
    fields.push((127, 7));
    fields.push((0b111, 3));
    fields.push((40, 7));
    // sym 256 (EOB): len 2 -> cl sym 2 (rev 011, 3 bits)
    fields.push((0b011, 3));
    // dist sym 0: len 1 -> cl sym 1 (rev 01, 2 bits)
    fields.push((0b01, 2));
    // Data: 'A' (code 0, 1b), 'B' (code 10 -> rev 01, 2b), 'A', 'B', EOB (code 11 -> rev 11, 2b)
    fields.push((0b0, 1));
    fields.push((0b01, 2));
    fields.push((0b0, 1));
    fields.push((0b01, 2));
    fields.push((0b11, 2));
    pack_bits(&fields)
}

fn init_deflate_stream(
    e: &mut Engine,
    level: i32,
    window_bits: i32,
    mem_level: i32,
    strategy: i32,
) -> (u32, u32) {
    let stream = e.mem.alloc(0x38);
    fill_sentinel(e, stream, 0x38);
    e.mem.set_u32(stream + 0x20, 0); // zalloc -> default
    e.mem.set_u32(stream + 0x24, 0); // zfree -> default
    e.mem.set_u32(stream + 0x28, 0); // opaque
    let rc = unplaced_b_g3::deflate_init2(
        e,
        stream,
        level,
        8,
        window_bits,
        mem_level,
        strategy,
        VERSION_STRING,
        0x38,
    );
    assert_eq!(rc, 0, "deflate_init2 failed with {rc}");
    let state = e.mem.u32(stream + 0x1c);
    (stream, state)
}

// ---- unplaced-b-012 (15 functions) -----------------------------------------

#[test]
fn inflate() {
    // 0: zlib stored block, 1: gzip with all flags + fixed block,
    // 2: raw dynamic block, 3: bad header check, 4: invalid block type, 5: null stream.
    Diff::new(entry!(0x00b4_4000, unplaced_b_g3::inflate(u32, i32) -> i32))
        .with(check)
        .local_at(0x00b4_a070, 1, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 4])])
        .setup(|e, c| {
            init_zlib_env(e);
            let mode = c.word(0);
            let flush = c.word(1);
            if mode == 5 {
                return vec![0, flush];
            }
            let (wrap, start_mode, data): (u32, u32, Vec<u8>) = match mode {
                0 => (1, 0, zlib_stored_stream(b"hello world! hello world!")),
                1 => (3, 0, gzip_fixed_stream()),
                2 => (0, 0x0b, raw_dynamic_stream()),
                3 => (1, 0, vec![0x78, 0x02, 0x00, 0x00]), // bad FCHECK
                _ => (0, 0x0b, vec![0x07, 0x00]),          // BTYPE=3 invalid
            };
            let stream = e.mem.alloc(0x38);
            fill_sentinel(e, stream, 0x38);
            let state = e.mem.alloc(0x2800);
            for off in (0..0x2800u32).step_by(4) {
                e.mem.set_u32(state + off, 0);
            }
            e.mem.set_u32(state, start_mode);
            e.mem.set_u32(state + 0x08, wrap);
            e.mem.set_u32(state + 0x14, 1);
            e.mem.set_u32(state + 0x1c, 9); // wbits = 9 -> 512B window

            let input = e.mem.alloc(data.len().max(16) as u32);
            e.mem.write(input, &data);
            let output = e.mem.alloc(0x100);
            fill_sentinel(e, output, 0x100);

            e.mem.set_u32(stream, input);
            e.mem.set_u32(stream + 0x04, data.len() as u32);
            e.mem.set_u32(stream + 0x08, 0);
            e.mem.set_u32(stream + 0x0c, output);
            e.mem.set_u32(stream + 0x10, 0x100);
            e.mem.set_u32(stream + 0x14, 0);
            e.mem.set_u32(stream + 0x18, 0);
            e.mem.set_u32(stream + 0x1c, state);
            e.mem.set_u32(stream + 0x20, 0x00b4_9020);
            e.mem.set_u32(stream + 0x24, 0x00b4_9050);
            e.mem.set_u32(stream + 0x28, 0);
            vec![stream, flush]
        })
        .run()
        .assert_same();
}

#[test]
fn inflate_partial_match_crosses_the_window_and_reuses_output() {
    for (write, expected) in [(2, b"efghabef"), (6, b"abcdefab")] {
        let mut e = Engine::new();
        let stream = e.mem.alloc(0x38);
        let state = e.mem.alloc(0x2800);
        let window = e.mem.alloc(8);
        let output = e.mem.alloc(12);
        for at in (0..0x38).step_by(4) {
            e.mem.set_u32(stream + at, 0);
        }
        for at in (0..0x2800).step_by(4) {
            e.mem.set_u32(state + at, 0);
        }
        e.mem.write(window, b"abcdefgh");
        fill_sentinel(&mut e, output, 12);
        e.mem.set_u32(stream + 0xc, output);
        e.mem.set_u32(stream + 0x10, 8);
        e.mem.set_u32(stream + 0x1c, state);
        e.mem.set_u32(state, 0x16);
        e.mem.set_u32(state + 0x20, 8);
        e.mem.set_u32(state + 0x24, 8);
        e.mem.set_u32(state + 0x28, write);
        e.mem.set_u32(state + 0x2c, window);
        e.mem.set_u32(state + 0x38, 9);
        e.mem.set_u32(state + 0x3c, 6);
        assert_eq!(unplaced_b_g3::inflate(&mut e, stream, 0), 0);
        for (index, &byte) in expected.iter().enumerate() {
            assert_eq!(e.mem.u8(output + index as u32), byte);
        }
        assert_eq!(e.mem.u32(output + 8), 0x6b6b_6b6b);
        assert_eq!(e.mem.u32(state + 0x38), 1);
        assert_eq!(e.mem.u32(stream + 0x14), 8);
    }
}

#[test]
fn inflate_sync() {
    // 0: null stream, 1: empty input & <8 bits, 2: sync marker found across hold+input,
    // 3: sync marker not found, 4: already in MODE_SYNC.
    Diff::new(entry!(0x00b4_5f50, unplaced_b_g3::inflate_sync(u32) -> i32))
        .with(check)
        .local_at(0x00b4_60e0, 1, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_zlib_env(e);
            let mode = c.word(0);
            if mode == 0 {
                return vec![0];
            }
            let stream = e.mem.alloc(0x38);
            fill_sentinel(e, stream, 0x38);
            let state = e.mem.alloc(0x100);
            for off in (0..0x100u32).step_by(4) {
                e.mem.set_u32(state + off, 0);
            }
            let bytes: &[u8] = match mode {
                1 => &[],
                2 => &[0x00, 0xff, 0xff, 0xaa, 0xbb],
                3 => &[0x11, 0x22, 0x33, 0x44],
                _ => &[0x00, 0x00, 0xff, 0xff, 0x55],
            };
            let input = e.mem.alloc(16);
            e.mem.write(input, bytes);
            e.mem.set_u32(stream, input);
            e.mem.set_u32(stream + 0x04, bytes.len() as u32);
            e.mem.set_u32(stream + 0x08, 12);
            e.mem.set_u32(stream + 0x14, 34);
            e.mem.set_u32(stream + 0x1c, state);
            e.mem.set_u32(state, if mode == 4 { 0x1d } else { 0x0b });
            if mode == 2 {
                // 3 misaligned bits + 1 byte of 0x00 in hold so sync completes with input.
                e.mem.set_u32(state + 0x30, 0x0000_0005);
                e.mem.set_u32(state + 0x34, 11);
            }
            vec![stream]
        })
        .run()
        .assert_same();
}

#[test]
fn deflate_init2() {
    // Tests zlib (wbits=9), raw (wbits=-9), gzip (wbits=25), default level (-1),
    // bad version, bad struct size, invalid level/wbits/memLevel/strategy, null stream.
    Diff::new(entry!(
        0x00b4_6390,
        unplaced_b_g3::deflate_init2(u32, i32, i32, i32, i32, i32, u32, i32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        if mode == 8 {
            return vec![0, 6, 8, 9, 1, 0, VERSION_STRING, 0x38];
        }
        let stream = e.mem.alloc(0x38);
        fill_sentinel(e, stream, 0x38);
        e.mem.set_u32(stream + 0x20, 0);
        e.mem.set_u32(stream + 0x24, 0);
        e.mem.set_u32(stream + 0x28, 0);
        let bad_ver = e.mem.alloc(8);
        e.mem.write(bad_ver, b"2.0.0\0");
        match mode {
            0 => vec![stream, 6, 8, 9, 1, 0, VERSION_STRING, 0x38],
            1 => vec![
                stream,
                (-1i32) as u32,
                8,
                (-9i32) as u32,
                1,
                0,
                VERSION_STRING,
                0x38,
            ],
            2 => vec![stream, 1, 8, 25, 2, 1, VERSION_STRING, 0x38],
            3 => vec![stream, 0, 8, 8, 1, 0, VERSION_STRING, 0x38], // wbits=8 promoted to 9
            4 => vec![stream, 6, 8, 9, 1, 0, bad_ver, 0x38],        // version error
            5 => vec![stream, 6, 8, 9, 1, 0, VERSION_STRING, 0x34], // stream_size error
            6 => vec![stream, 10, 8, 9, 1, 0, VERSION_STRING, 0x38], // bad level
            7 => vec![stream, 6, 8, 7, 1, 0, VERSION_STRING, 0x38],
            9 => vec![stream, 6, 8, 9, 1, 0, 0, 0x38],
            10 => vec![stream, 6, 8, 9, 0, 0, VERSION_STRING, 0x38],
            11 => vec![stream, 6, 8, 9, 10, 0, VERSION_STRING, 0x38],
            12 => vec![stream, 6, 7, 9, 1, 0, VERSION_STRING, 0x38],
            13 => vec![stream, 6, 8, 32, 1, 0, VERSION_STRING, 0x38],
            14 => vec![stream, (-2i32) as u32, 8, 9, 1, 0, VERSION_STRING, 0x38],
            15 => vec![stream, 6, 8, 9, 1, u32::MAX, VERSION_STRING, 0x38],
            16 => vec![stream, 6, 8, 9, 1, 4, VERSION_STRING, 0x38],
            _ => vec![stream, 9, 8, 15, 9, 3, VERSION_STRING, 0x38],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn deflate_init2_callbacks() {
    use std::{cell::RefCell, rc::Rc};

    const ALLOC: u32 = 0x0e93_0000;
    const RELEASE: u32 = 0x0e93_0100;
    const CONTEXT: u32 = 0x5140_0000;
    const REQUESTS: [(u32, u32); 5] = [(1, 0x16b8), (512, 2), (512, 2), (256, 2), (128, 4)];

    // One trace per engine. Failure of the state allocation returns immediately.
    // Later failures still request all buffers before freeing in reverse order.
    let traces = Rc::new(RefCell::new(Vec::new()));
    let runs = Rc::clone(&traces);
    Diff::new(entry!(
        0x00b4_6390,
        unplaced_b_g3::deflate_init2(u32, i32, i32, i32, i32, i32, u32, i32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        init_zlib_env(e);
        let fail = case.word(0);
        let stream = e.mem.alloc(0x38);
        fill_sentinel(e, stream, 0x38);
        e.mem.set_u32(stream + 0x20, ALLOC);
        e.mem.set_u32(stream + 0x24, RELEASE);
        e.mem.set_u32(stream + 0x28, CONTEXT);
        let blocks = Rc::new(RefCell::new(Vec::new()));
        let released = Rc::new(RefCell::new(Vec::new()));
        runs.borrow_mut()
            .push((fail, Rc::clone(&blocks), Rc::clone(&released)));
        for (index, (count, size)) in REQUESTS.into_iter().enumerate() {
            let blocks = Rc::clone(&blocks);
            let step = index as u32;
            e.register_double(ALLOC + step * 4, move |e, args| {
                assert_eq!(blocks.borrow().len(), index);
                assert_eq!(args, &[CONTEXT + step, count, size]);
                e.mem.set_u32(stream + 0x20, ALLOC + (step + 1) * 4);
                e.mem.set_u32(stream + 0x28, CONTEXT + step + 1);
                let block = if fail == step {
                    0
                } else {
                    e.mem.alloc(count * size)
                };
                blocks.borrow_mut().push(block);
                block.into_ret()
            });
        }
        e.register_double(RELEASE, move |e, args| {
            let context = CONTEXT + 5 + released.borrow().len() as u32;
            assert_eq!(args[0], context);
            assert_eq!(e.mem.u32(stream + 0x18), e.mem.u32(MESSAGE_TABLE + 24));
            released.borrow_mut().push(args[1]);
            e.mem.set_u32(stream + 0x28, context + 1);
            Ret::default()
        });
        vec![stream, 6, 8, 9, 1, 0, VERSION_STRING, 0x38]
    })
    .run()
    .assert_same();
    for (fail, blocks, released) in traces.borrow().iter() {
        let blocks = blocks.borrow();
        assert_eq!(blocks.len(), if *fail == 0 { 1 } else { 5 });
        let expected: Vec<_> = blocks
            .iter()
            .rev()
            .copied()
            .filter(|&p| p != 0 && *fail < 5)
            .collect();
        assert_eq!(*released.borrow(), expected);
    }
}

#[test]
fn deflate_set_dictionary() {
    // 0: normal dictionary, 1: long dictionary (> wsize - MIN_LOOKAHEAD, clamped),
    // 2: very short dictionary (< 3 bytes), 3: null dict / invalid status.
    Diff::new(entry!(
        0x00b4_66b0,
        unplaced_b_g3::deflate_set_dictionary(u32, u32, u32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        let (stream, state) = init_deflate_stream(e, 6, 9, 1, 0);
        if mode == 3 {
            return vec![stream, 0, 10];
        }
        if mode == 4 {
            e.mem.set_u32(state + 4, 0x71); // STATUS_BUSY -> error
            let d = e.mem.alloc(16);
            return vec![stream, d, 10];
        }
        let len: u32 = match mode {
            0 => 32,
            1 => 400, // exceeds 512 - 262 = 250 -> triggers clamping
            _ => 2,
        };
        let dict = e.mem.alloc(len.max(4));
        for i in 0..len {
            e.mem.set_u8(dict + i, (i.wrapping_mul(37) ^ 0x5a) as u8);
        }
        vec![stream, dict, len]
    })
    .run()
    .assert_same();
}

#[test]
fn deflate_params() {
    // 0: same func (level 6 -> 5), 1: func change with total_in > 0 (level 6 -> 1, triggers deflate flush),
    // 2: func change with total_in == 0 (level 0 -> 6), 3: invalid level, 4: null stream.
    Diff::new(entry!(
        0x00b4_69e0,
        unplaced_b_g3::deflate_params(u32, i32, i32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        if mode == 4 {
            return vec![0, 5, 0];
        }
        let init_lvl = if mode == 2 { 0 } else { 6 };
        let (stream, _) = init_deflate_stream(e, init_lvl, 9, 1, 0);
        let out = e.mem.alloc(0x80);
        fill_sentinel(e, out, 0x80);
        e.mem.set_u32(stream + 0x0c, out);
        e.mem.set_u32(stream + 0x10, 0x80);
        if mode == 1 {
            let inp = e.mem.alloc(32);
            e.mem.write(inp, b"abcdefabcdefabcdefabcdef");
            e.mem.set_u32(stream, inp);
            e.mem.set_u32(stream + 4, 24);
            assert_eq!(unplaced_b_g3::deflate(e, stream, 0), 0);
        }
        match mode {
            0 => vec![stream, 5, 0],
            1 => vec![stream, 1, 1],
            2 => vec![stream, (-1i32) as u32, 0],
            _ => vec![stream, 12, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn deflate() {
    // Tests zlib (level 0 stored, level 1 fast, level 6 slow), gzip (level 6), raw (level 1),
    // flushes (Z_NO_FLUSH=0, Z_PARTIAL_FLUSH=1, Z_SYNC_FLUSH=2, Z_FULL_FLUSH=3, Z_FINISH=4),
    // and error paths (bad flush=5, null stream).
    Diff::new(entry!(0x00b4_6b70, unplaced_b_g3::deflate(u32, i32) -> i32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            init_zlib_env(e);
            let mode = c.word(0);
            if mode == 8 {
                return vec![0, 0];
            }
            let (lvl, wbits, flush) = match mode {
                0 => (0, 9, 4),  // zlib stored + Z_FINISH
                1 => (1, 9, 4),  // zlib fast + Z_FINISH
                2 => (6, 9, 4),  // zlib slow + Z_FINISH
                3 => (6, 25, 4), // gzip + Z_FINISH
                4 => (1, -9, 2), // raw + Z_SYNC_FLUSH
                5 => (6, 9, 3),  // zlib + Z_FULL_FLUSH
                6 => (6, 9, 1),  // zlib + Z_PARTIAL_FLUSH
                _ => (6, 9, 5),  // invalid flush -> Z_STREAM_ERROR
            };
            let (stream, _) = init_deflate_stream(e, lvl, wbits, 1, 0);
            let data = b"The quick brown fox jumps over the lazy dog. The quick brown fox jumps over the lazy dog!";
            let inp = e.mem.alloc(data.len() as u32);
            e.mem.write(inp, data);
            let out = e.mem.alloc(0x200);
            fill_sentinel(e, out, 0x200);
            e.mem.set_u32(stream, inp);
            e.mem.set_u32(stream + 4, data.len() as u32);
            e.mem.set_u32(stream + 0x0c, out);
            e.mem.set_u32(stream + 0x10, 0x200);
            vec![stream, flush]
        })
        .run()
        .assert_same();
}

// A finished gzip stream goes straight to the trailer. The overlapping destinations
// let each byte overwrite the next source byte, exposing a cached checksum or size.
fn trailer_stream(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let stream = e.mem.alloc(0x40);
    let state = e.mem.alloc(0x16b8);
    let storage = e.mem.alloc(0x108);
    // In mode 2 the final trailer byte overlaps the low byte of the output pointer.
    let output = storage + (0x5au32.wrapping_sub(storage) & 0xff);
    fill_sentinel(e, output, 8);
    let pending = match mode {
        1 => stream + 0x31,
        2 => stream + 5,
        _ => e.mem.alloc(8),
    };
    e.mem.set_u32(stream, 0);
    e.mem.set_u32(stream + 4, 0);
    e.mem.set_u32(stream + 8, 0x8765_4321);
    e.mem.set_u32(stream + 0xc, output);
    e.mem.set_u32(stream + 0x10, 8);
    e.mem.set_u32(stream + 0x14, 0);
    e.mem.set_u32(stream + 0x1c, state);
    e.mem.set_u32(stream + 0x30, 0x5a34_7812);
    e.mem.set_u32(state + 4, 0x29a);
    e.mem.set_u32(state + 8, pending);
    e.mem.set_u32(state + 0x10, pending);
    e.mem.set_u32(state + 0x14, 0);
    e.mem.set_u32(state + 0x18, 2);
    e.mem.set_u32(state + 0x20, 0);
    e.mem.set_u32(state + 0x6c, 0);
    (stream, state, output)
}

#[test]
fn deflate_trailer_reloads_each_word() {
    Diff::new(entry!(0x00b4_6b70, unplaced_b_g3::deflate(u32, i32) -> i32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![trailer_stream(e, c.word(0)).0, 4])
        .run()
        .assert_same();

    for mode in 0..3 {
        let mut e = Engine::new();
        let (stream, state, output) = trailer_stream(&mut e, mode);
        assert_eq!(unplaced_b_g3::deflate(&mut e, stream, 4), 1);
        assert_eq!(
            e.mem.u32(output),
            if mode == 1 { 0x1212_1212 } else { 0x5a34_7812 }
        );
        assert_eq!(
            e.mem.u32(output + 4),
            if mode == 2 { 0x5a5a_5a5a } else { 0x8765_4321 }
        );
        assert_eq!(e.mem.u32(state + 0x14), 0);
        assert_eq!(e.mem.u32(stream + 0x14), 8);
        assert_eq!(e.mem.u32(stream + 0x10), 0);
    }
}

#[test]
fn lm_init() {
    Diff::new(entry!(0x00b4_76f0, unplaced_b_g3::lm_init(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 6, 9])])
        .setup(|e, c| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, c.word(0) as i32, 9, 1, 0);
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn deflate_stored() {
    Diff::new(entry!(
        0x00b4_77e0,
        unplaced_b_g3::deflate_stored(u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (stream, state) = init_deflate_stream(e, 0, 9, 1, 0);
        let data = b"stored block payload 0123456789abcdefghijklmnopqrstuvwxyz";
        let inp = e.mem.alloc(data.len() as u32);
        e.mem.write(inp, data);
        let out = e.mem.alloc(0x100);
        fill_sentinel(e, out, 0x100);
        e.mem.set_u32(stream, inp);
        e.mem.set_u32(stream + 4, data.len() as u32);
        e.mem.set_u32(stream + 0x0c, out);
        e.mem.set_u32(stream + 0x10, 0x100);
        vec![state, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_window() {
    // Mode 0: normal fill from strstart=0; Mode 1: strstart >= wsize + max_dist -> triggers window slide & hash/prev adjust!
    Diff::new(entry!(0x00b4_7a20, unplaced_b_g3::fill_window(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_zlib_env(e);
            let (stream, state) = init_deflate_stream(e, 6, 9, 1, 0);
            let wsize = e.mem.u32(state + DS_WSIZE); // 512
            let win = e.mem.u32(state + DS_WINDOW);
            let head = e.mem.u32(state + DS_HEAD);
            let prev = e.mem.u32(state + DS_PREV);
            let hash_size = e.mem.u32(state + DS_HASH_SIZE);
            for i in 0..(wsize * 2) {
                e.mem.set_u8(win + i, (i & 0xff) as u8);
            }
            if c.word(0) == 1 {
                // Place strstart past wsize + (wsize - 262) so window slide runs!
                e.mem
                    .set_u32(state + DS_STRSTART, wsize + (wsize - 262) + 8);
                e.mem.set_u32(state + DS_LOOKAHEAD, 16); // lookahead < MIN_LOOKAHEAD
                e.mem.set_i32(state + DS_BLOCK_START, 200);
                for i in 0..hash_size {
                    e.mem
                        .set_u16(head + 2 * i, if i % 2 == 0 { 600 } else { 100 });
                }
                for i in 0..wsize {
                    e.mem
                        .set_u16(prev + 2 * i, if i % 3 == 0 { 550 } else { 50 });
                }
            }
            let inp = e.mem.alloc(0x180);
            for i in 0..0x180u32 {
                e.mem.set_u8(inp + i, (i.wrapping_mul(13) + 5) as u8);
            }
            e.mem.set_u32(stream, inp);
            e.mem.set_u32(stream + 4, 0x180);
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn slide_reloads_previous_table_after_head_stores() {
    let mut e = Engine::new();
    init_zlib_env(&mut e);
    let (stream, state) = init_deflate_stream(&mut e, 6, 9, 1, 0);
    let region = e.mem.alloc(0x10000 + 1536);
    let table = (region + 0xffff) & !0xffff;
    e.mem.set_u32(stream + 4, 0);
    e.mem.set_u32(state + DS_STRSTART, 770);
    e.mem.set_u32(state + DS_HASH_SIZE, 1);
    e.mem.set_u32(state + DS_HEAD, state + DS_PREV);
    e.mem.set_u32(state + DS_PREV, table + 512);
    for offset in (0..1536).step_by(2) {
        e.mem.set_u16(table + offset, 600);
    }
    unplaced_b_g3::fill_window(&mut e, state);
    assert_eq!(e.mem.u32(state + DS_STRSTART), 258);
    assert_eq!(e.mem.u32(state + DS_PREV), table);
    assert_eq!(e.mem.u16(table), 88);
    assert_eq!(e.mem.u16(table + 1022), 88);
    assert_eq!(e.mem.u16(table + 1024), 600);
}

#[test]
fn match_lengths_stop_at_lookahead() {
    let mut e = Engine::new();
    init_zlib_env(&mut e);
    let (_, state) = init_deflate_stream(&mut e, 6, 9, 1, 0);
    let win = e.mem.u32(state + DS_WINDOW);
    e.mem.write(win + 160, b"abcdefghijX");
    e.mem.write(win + 300, b"abcdefghijY");
    e.mem.set_u32(state + DS_STRSTART, 300);
    e.mem.set_u32(state + DS_PREV_LENGTH, 2);
    e.mem.set_u32(state + DS_NICE_MATCH, 8);
    for (ahead, expected) in [(7, 7), (10, 10), (11, 10)] {
        e.mem.set_u32(state + DS_LOOKAHEAD, ahead);
        assert_eq!(unplaced_b_g3::longest_match(&mut e, state, 160), expected);
        assert_eq!(
            unplaced_b_g3::longest_match_fast(&mut e, state, 160),
            expected
        );
    }
}

#[test]
fn slow_literal_advances_before_checking_output_room() {
    for capacity in [2, 3] {
        for room in [0, 1] {
            let mut e = Engine::new();
            init_zlib_env(&mut e);
            let (stream, state) = init_deflate_stream(&mut e, 0, 9, 1, 0);
            let win = e.mem.u32(state + DS_WINDOW);
            let output = e.mem.alloc(4);
            e.mem.set_u32(output, 0x6b6b_6b6b);
            e.mem.set_u32(stream + 4, 0);
            e.mem.set_u32(stream + 0xc, output);
            e.mem.set_u32(stream + 0x10, room);
            e.mem.set_u32(stream + 0x14, 0);
            e.mem.set_u32(state + DS_LIT_BUFSIZE, capacity);
            e.mem.set_u32(state + DS_STRSTART, 1);
            e.mem.set_u32(state + DS_LOOKAHEAD, 262);
            e.mem.set_u32(state + 0x60, 1);
            e.mem.write(win, b"abcd");
            assert_eq!(unplaced_b_g3::deflate_slow(&mut e, state, 0), 0);
            assert_eq!(e.mem.u32(state + DS_STRSTART), 2);
            assert_eq!(e.mem.u32(state + DS_LOOKAHEAD), 261);
            let flushed = capacity == 2;
            let written = if flushed { room } else { 0 };
            assert_eq!(e.mem.u32(state + DS_BLOCK_START), u32::from(flushed));
            assert_eq!(e.mem.u32(state + DS_LAST_LIT), u32::from(!flushed));
            assert_eq!(
                e.mem.u32(state + 0x14),
                if flushed { 6 - written } else { 0 }
            );
            assert_eq!(e.mem.u32(stream + 0x14), written);
            assert_eq!(e.mem.u8(output), if written == 0 { 0x6b } else { 0 });
        }
    }
}

#[test]
fn deflate_fast() {
    Diff::new(entry!(
        0x00b4_7d20,
        unplaced_b_g3::deflate_fast(u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (stream, state) = init_deflate_stream(e, 1, 9, 1, 0);
        let mut data = Vec::new();
        for _ in 0..10 {
            data.extend_from_slice(b"ABCD1234ABCD1234xyz!");
        }
        let inp = e.mem.alloc(data.len() as u32);
        e.mem.write(inp, &data);
        let out = e.mem.alloc(0x200);
        fill_sentinel(e, out, 0x200);
        e.mem.set_u32(stream, inp);
        e.mem.set_u32(stream + 4, data.len() as u32);
        e.mem.set_u32(stream + 0x0c, out);
        e.mem.set_u32(stream + 0x10, 0x200);
        vec![state, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn longest_match() {
    // Tests multi-link prev chain, prev_length >= good_match (chain quartering), nice_match stop,
    // and clamping to lookahead.
    Diff::new(entry!(
        0x00b4_82b0,
        unplaced_b_g3::longest_match(u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
        let win = e.mem.u32(state + DS_WINDOW);
        let prev = e.mem.u32(state + DS_PREV);
        let pattern = b"hello_world_pattern_repeat_hello_world_pattern_repeat_1234567890";
        e.mem.write(win + 10, pattern);
        e.mem.write(win + 80, b"hello_world_X");
        e.mem.write(win + 140, pattern);
        // Chain: 80 -> 10 -> 0.
        e.mem.set_u16(prev + 2 * 80, 10);
        e.mem.set_u16(prev + 2 * 10, 0);
        e.mem.set_u32(state + DS_STRSTART, 140);
        e.mem.set_u32(
            state + DS_LOOKAHEAD,
            if c.word(0) == 2 {
                16
            } else {
                pattern.len() as u32
            },
        );
        e.mem
            .set_u32(state + DS_PREV_LENGTH, if c.word(0) == 1 { 10 } else { 2 });
        e.mem.set_u32(state + DS_NICE_MATCH, 32);
        vec![state, 80]
    })
    .run()
    .assert_same();
}

#[test]
fn longest_match_fast() {
    Diff::new(entry!(
        0x00b4_85c0,
        unplaced_b_g3::longest_match_fast(u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 1, 9, 1, 0);
        let win = e.mem.u32(state + DS_WINDOW);
        let pattern = b"fast_match_payload_with_many_matching_bytes_0123456789";
        e.mem.write(win + 16, pattern);
        e.mem.write(win + 100, pattern);
        e.mem.set_u32(state + DS_STRSTART, 100);
        e.mem.set_u32(
            state + DS_LOOKAHEAD,
            if c.word(0) == 0 {
                pattern.len() as u32
            } else {
                12
            },
        );
        vec![state, 16]
    })
    .run()
    .assert_same();
}

#[test]
fn deflate_slow() {
    // Tests strategy 0 (lazy match) and strategy 1 (Z_FILTERED) across flushes.
    Diff::new(entry!(
        0x00b4_87b0,
        unplaced_b_g3::deflate_slow(u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let strategy = c.word(0) as i32;
        let (stream, state) = init_deflate_stream(e, 6, 9, 1, strategy);
        let mut data = Vec::new();
        for i in 0..8u8 {
            data.extend_from_slice(b"abc_defghijk_abc_defghijk_");
            data.push(b'0' + i);
            data.extend_from_slice(b"defghijk_abc_");
        }
        let inp = e.mem.alloc(data.len() as u32);
        e.mem.write(inp, &data);
        let out = e.mem.alloc(0x200);
        fill_sentinel(e, out, 0x200);
        e.mem.set_u32(stream, inp);
        e.mem.set_u32(stream + 4, data.len() as u32);
        e.mem.set_u32(stream + 0x0c, out);
        e.mem.set_u32(stream + 0x10, 0x200);
        vec![state, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn zlib_compile_flags() {
    Diff::new(entry!(
        0x00b4_8ef0,
        unplaced_b_g3::zlib_compile_flags() -> u32
    ))
    .with(check)
    .run()
    .assert_same();
}

#[test]
fn z_error() {
    Diff::new(entry!(0x00b4_9000, unplaced_b_g3::z_error(i32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[
            2,
            1,
            0,
            (-1i32) as u32,
            (-2i32) as u32,
            (-3i32) as u32,
            (-4i32) as u32,
            (-5i32) as u32,
            (-6i32) as u32,
        ])])
        .setup(|e, c| {
            init_zlib_env(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

// ---- unplaced-b-013 (22 functions) -----------------------------------------

#[test]
fn inflate_fast() {
    // Covers literals, output back-copy, window back-copy (write==0, write<copy, write>=copy),
    // 2nd-level table lookup, EOB, and error paths (invalid lit/len, invalid dist, dist too far).
    const LEN_TABLE: [u32; 6] = [
        0x0003_0212, // len 3 + 2 extra bits
        0x0000_0260, // EOB
        0x0041_0200, // literal 'A'
        0x0004_0201, // 2nd-level table at +4 (1 bit)
        0x0042_0100, // literal 'B'
        0x0000_0140, // invalid lit/len
    ];
    const DIST_TABLE: [u32; 6] = [
        0x0001_0213, // dist 1 + 3 extra bits
        0x0000_0240, // invalid dist
        0x0004_0201, // 2nd-level table at +4 (1 bit)
        0,
        0x0002_0110, // dist 2
        0x0000_0140, // invalid dist
    ];

    Diff::new(entry!(0x00b4_9070, unplaced_b_g3::inflate_fast(u32, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            init_zlib_env(e);
            let mode = c.word(0);
            let stream = e.mem.alloc(0x38);
            fill_sentinel(e, stream, 0x38);
            let state = e.mem.alloc(0x100);
            for off in (0..0x100u32).step_by(4) {
                e.mem.set_u32(state + off, 0);
            }
            let lcode = e.mem.alloc(24);
            let dcode = e.mem.alloc(24);
            for (i, &w) in LEN_TABLE.iter().enumerate() {
                e.mem.set_u32(lcode + 4 * i as u32, w);
            }
            for (i, &w) in DIST_TABLE.iter().enumerate() {
                e.mem.set_u32(dcode + 4 * i as u32, w);
            }
            let win = e.mem.alloc(16);
            e.mem.write(win, b"01234567");
            let (fields, write_pos, whave): (Vec<(u32, u32)>, u32, u32) = match mode {
                0 => (
                    // 'A', 'B' (2nd-level), copy len=5 dist=2 (2nd-level dist), EOB
                    vec![
                        (2, 2),
                        (3, 2),
                        (0, 1),
                        (0, 2),
                        (2, 2),
                        (2, 2),
                        (0, 1),
                        (1, 2),
                    ],
                    0,
                    8,
                ),
                1 => (
                    // window copy with write==0: len=6, dist=5
                    vec![(0, 2), (3, 2), (0, 2), (4, 3), (1, 2)],
                    0,
                    8,
                ),
                2 => (
                    // window copy with write < copy (write=2, dist=6, len=5 -> wrap!)
                    vec![(0, 2), (2, 2), (0, 2), (5, 3), (1, 2)],
                    2,
                    8,
                ),
                3 => (
                    // window copy with write >= copy (write=6, dist=4, len=3)
                    vec![(0, 2), (0, 2), (0, 2), (3, 3), (1, 2)],
                    6,
                    8,
                ),
                4 => (vec![(3, 2), (1, 1)], 0, 8), // invalid lit/len
                5 => (vec![(0, 2), (0, 2), (1, 2)], 0, 8), // invalid dist
                _ => (vec![(0, 2), (0, 2), (0, 2), (7, 3)], 0, 2), // dist too far
            };
            let mut packed = pack_bits(&fields);
            packed.resize(32, 0); // ensure >= 6 bytes available so fast loop runs
            let inp = e.mem.alloc(32);
            e.mem.write(inp, &packed);
            let out = e.mem.alloc(0x140);
            fill_sentinel(e, out, 0x140);

            e.mem.set_u32(stream, inp);
            e.mem.set_u32(stream + 4, 32);
            e.mem.set_u32(stream + 0x0c, out);
            e.mem.set_u32(stream + 0x10, 0x140);
            e.mem.set_u32(stream + 0x1c, state);

            e.mem.set_u32(state, 0x12); // MODE_CODES
            e.mem.set_u32(state + 0x20, 8); // wsize
            e.mem.set_u32(state + 0x24, whave);
            e.mem.set_u32(state + 0x28, write_pos);
            e.mem.set_u32(state + 0x2c, win);
            e.mem.set_u32(state + 0x44, lcode);
            e.mem.set_u32(state + 0x48, dcode);
            e.mem.set_u32(state + 0x4c, 2); // lenbits
            e.mem.set_u32(state + 0x50, 2); // distbits
            vec![stream, 0x140]
        })
        .run()
        .assert_same();
}

#[test]
fn inflate_table() {
    // 0: kind 0 (CODES) complete, 1: kind 1 (LENS) with subtables (root=4, max=9),
    // 2: kind 2 (DISTS) incomplete single symbol, 3: all-zero lengths, 4: over-subscribed -> -1.
    Diff::new(entry!(
        0x00b4_97d0,
        unplaced_b_g3::inflate_table(u32, u32, u32, u32, u32, u32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        let lens_ptr = e.mem.alloc(288 * 2);
        let codes_buf = e.mem.alloc(0x1800);
        fill_sentinel(e, codes_buf, 0x1800);
        let table_ptr = e.mem.alloc(4);
        e.mem.set_u32(table_ptr, codes_buf);
        let bits_ptr = e.mem.alloc(4);
        let work_ptr = e.mem.alloc(288 * 2);
        fill_sentinel(e, work_ptr, 288 * 2);

        let (kind, count, root_bits): (u32, u32, u32) = match mode {
            0 => {
                // 4 symbols of length 2 -> complete code-length table.
                for i in 0..19u32 {
                    e.mem.set_u16(lens_ptr + 2 * i, if i < 4 { 2 } else { 0 });
                }
                (0, 19, 7)
            }
            1 => {
                // Fixed literal/length lengths (max 9) with small root=5 -> exercises 2nd-level subtables!
                for i in 0..288u32 {
                    let l = match i {
                        0..=143 => 8,
                        144..=255 => 9,
                        256..=279 => 7,
                        _ => 8,
                    };
                    e.mem.set_u16(lens_ptr + 2 * i, l);
                }
                (1, 288, 5)
            }
            2 => {
                // Single distance symbol of length 1 (incomplete allowed for kind 2).
                for i in 0..30u32 {
                    e.mem.set_u16(lens_ptr + 2 * i, if i == 3 { 1 } else { 0 });
                }
                (2, 30, 5)
            }
            3 => {
                for i in 0..16u32 {
                    e.mem.set_u16(lens_ptr + 2 * i, 0);
                }
                (1, 16, 5)
            }
            _ => {
                // Over-subscribed: three symbols of length 1 -> returns -1.
                for i in 0..8u32 {
                    e.mem.set_u16(lens_ptr + 2 * i, if i < 3 { 1 } else { 0 });
                }
                (0, 8, 4)
            }
        };
        e.mem.set_u32(bits_ptr, root_bits);
        vec![kind, lens_ptr, count, table_ptr, bits_ptr, work_ptr]
    })
    .run()
    .assert_same();
}

#[test]
fn adler32() {
    // 0: null buf, 1: short (< 16 bytes), 2: medium (37 bytes), 3: long (> NMAX=5552 -> multi-chunk!).
    Diff::new(entry!(
        0x00b4_9e20,
        unplaced_b_g3::adler32(u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[1, 0x1234_5678])])
    .setup(|e, c| {
        let mode = c.word(0);
        let init = c.word(1);
        if mode == 0 {
            return vec![init, 0, 99];
        }
        let len: u32 = match mode {
            1 => 9,
            2 => 37,
            _ => 5600,
        };
        let buf = e.mem.alloc(len);
        for i in 0..len {
            e.mem.set_u8(buf + i, (i.wrapping_mul(17) ^ 0xa5) as u8);
        }
        vec![init, buf, len]
    })
    .run()
    .assert_same();
}

#[test]
fn crc32() {
    Diff::new(entry!(
        0x00b4_a070,
        unplaced_b_g3::crc32(u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x89ab_cdef])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        let init = c.word(1);
        if mode == 0 {
            return vec![init, 0, 10];
        }
        let (off, len): (u32, u32) = match mode {
            1 => (0, 5),
            2 => (1, 41), // unaligned head + 32B loop + 4B loop + tail
            _ => (3, 70),
        };
        let buf = e.mem.alloc(off + len + 4);
        for i in 0..len {
            e.mem.set_u8(buf + off + i, (i.wrapping_mul(29) + 7) as u8);
        }
        vec![init, buf + off, len]
    })
    .run()
    .assert_same();
}

#[test]
fn crc32_little() {
    Diff::new(entry!(
        0x00b4_a270,
        unplaced_b_g3::crc32_little(u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0xdead_beef])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (off, len): (u32, u32) = match c.word(0) {
            0 => (0, 0),
            1 => (1, 3),
            2 => (2, 39), // unaligned + 32B + 4B + tail
            _ => (3, 75),
        };
        let buf = e.mem.alloc(off + len + 4);
        for i in 0..len {
            e.mem
                .set_u8(buf + off + i, (i.wrapping_mul(43) ^ 0x3c) as u8);
        }
        vec![c.word(1), buf + off, len]
    })
    .run()
    .assert_same();
}

#[test]
fn crc32_big() {
    Diff::new(entry!(
        0x00b4_a670,
        unplaced_b_g3::crc32_big(u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x1357_9bdf])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (off, len): (u32, u32) = match c.word(0) {
            0 => (0, 0),
            1 => (1, 3),
            2 => (2, 39),
            _ => (3, 75),
        };
        let buf = e.mem.alloc(off + len + 4);
        for i in 0..len {
            e.mem
                .set_u8(buf + off + i, (i.wrapping_mul(53) ^ 0x69) as u8);
        }
        vec![c.word(1), buf + off, len]
    })
    .run()
    .assert_same();
}

#[test]
fn tr_static_init() {
    Diff::new(entry!(0x00b4_ab70, unplaced_b_g3::tr_static_init()))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn init_block() {
    Diff::new(entry!(0x00b4_ab80, unplaced_b_g3::init_block(u32)))
        .with(check)
        .setup(|e, _| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            // Dirty frequencies so zeroing is observed.
            for i in 0..286u32 {
                e.mem.set_u16(state + 0x8c + 4 * i, 7);
            }
            for i in 0..30u32 {
                e.mem.set_u16(state + 0x980 + 4 * i, 5);
            }
            for i in 0..19u32 {
                e.mem.set_u16(state + 0xa74 + 4 * i, 3);
            }
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn tr_flush_block() {
    // 0: level 0 stored block, 1: static block (tiny tally), 2: dynamic block (skewed frequencies),
    // 3: eof=1 with null buf.
    Diff::new(entry!(
        0x00b4_b250,
        unplaced_b_g3::tr_flush_block(u32, u32, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        let lvl = if mode == 0 { 0 } else { 6 };
        let (_, state) = init_deflate_stream(e, lvl, 9, 1, 0);
        let buf = e.mem.alloc(0x80);
        e.mem
            .write(buf, b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBB");
        if mode == 1 {
            unplaced_b_g3::tr_tally(e, state, 0, u32::from(b'A'));
            unplaced_b_g3::tr_tally(e, state, 0, u32::from(b'B'));
        } else if mode == 2 {
            // Skewed tally so dynamic Huffman beats static & stored.
            for _ in 0..40 {
                unplaced_b_g3::tr_tally(e, state, 0, u32::from(b'A'));
            }
            for _ in 0..6 {
                unplaced_b_g3::tr_tally(e, state, 1, 5);
            }
        }
        let (ptr, len, eof) = match mode {
            3 => (0, 0, 1),
            1 => (buf, 2, 0),
            _ => (buf, 48, 1),
        };
        vec![state, ptr, len, eof]
    })
    .run()
    .assert_same();
}

#[test]
fn build_tree() {
    // 0: 0 active symbols, 1: 1 active symbol, 2: many active symbols (with static tree),
    // 3: bit-length descriptor (no static tree).
    Diff::new(entry!(0x00b4_b600, unplaced_b_g3::build_tree(u32, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_zlib_env(e);
            let mode = c.word(0);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            let desc = if mode == 3 {
                state + 0xb28
            } else {
                state + 0xb10
            };
            let tree = e.mem.u32(desc);
            // Clear existing frequencies.
            for i in 0..286u32 {
                e.mem.set_u16(state + 0x8c + 4 * i, 0);
            }
            match mode {
                0 => {}
                1 => {
                    e.mem.set_u16(tree + 4 * 65, 10);
                }
                2 => {
                    for (sym, freq) in [(65u32, 40u16), (66, 20), (67, 10), (256, 1), (260, 5)] {
                        e.mem.set_u16(tree + 4 * sym, freq);
                    }
                }
                _ => {
                    for (sym, freq) in [(0u32, 12u16), (7, 5), (8, 9), (16, 2), (18, 4)] {
                        e.mem.set_u16(tree + 4 * sym, freq);
                    }
                }
            }
            vec![state, desc]
        })
        .run()
        .assert_same();
}

#[test]
fn pqdownheap() {
    Diff::new(entry!(
        0x00b4_b9a0,
        unplaced_b_g3::pqdownheap(u32, u32, i32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
        let tree = state + 0x8c;
        // Set frequencies with a tie to exercise depth tie-breaking too!
        let freqs = [(1u32, 50u16), (2, 10), (3, 10), (4, 5), (5, 20), (6, 8)];
        for &(sym, f) in &freqs {
            e.mem.set_u16(tree + 4 * sym, f);
            e.mem.set_u8(state + 0x1450 + sym, (sym as u8) ^ 3);
        }
        e.mem.set_i32(state + 0x1448, 6); // heap_len
        for (idx, sym) in [1i32, 2, 3, 4, 5, 6].into_iter().enumerate() {
            e.mem.set_i32(state + 0xb54 + 4 * (idx as u32 + 1), sym);
        }
        vec![state, tree, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn gen_bitlen() {
    // Mode 0: normal tree; Mode 1: deep Fibonacci tree forcing bit-length overflow (> max_length=7)
    // so the overflow redistribution loop executes!
    Diff::new(entry!(0x00b4_bb30, unplaced_b_g3::gen_bitlen(u32, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            let desc = state + 0xb28; // bl_desc (max_length = 7!)
            let tree = e.mem.u32(desc);
            // Manually build a skewed binary tree in heap with depth > 7 for mode 1.
            let n = if c.word(0) == 1 { 10u32 } else { 4u32 };
            e.mem.set_i32(desc + 4, (n - 1) as i32); // max_code
            let mut heap_max = 573i32;
            // Chain internal nodes: node = 19, 20, ...
            let mut prev_node = 0i32;
            for i in 1..n {
                let parent = (19 + i - 1) as i32;
                e.mem
                    .set_u16(tree + 4 * (prev_node as u32) + 2, parent as u16);
                e.mem.set_u16(tree + 4 * i + 2, parent as u16);
                e.mem.set_u16(tree + 4 * i, (i as u16) + 1);
                heap_max -= 1;
                e.mem
                    .set_i32(state + 0xb54 + 4 * (heap_max as u32), i as i32);
                heap_max -= 1;
                e.mem
                    .set_i32(state + 0xb54 + 4 * (heap_max as u32), prev_node);
                prev_node = parent;
            }
            e.mem.set_u16(tree, 1);
            heap_max -= 1;
            e.mem
                .set_i32(state + 0xb54 + 4 * (heap_max as u32), prev_node);
            e.mem.set_i32(state + 0x144c, heap_max);
            vec![state, desc]
        })
        .run()
        .assert_same();
}

#[test]
fn gen_codes() {
    Diff::new(entry!(0x00b4_be40, unplaced_b_g3::gen_codes(u32, i32, u32)))
        .with(check)
        .setup(|e, _| {
            init_zlib_env(e);
            let tree = e.mem.alloc(16 * 4);
            fill_sentinel(e, tree, 16 * 4);
            let bl_count = e.mem.alloc(16 * 2);
            for i in 0..16u32 {
                e.mem.set_u16(bl_count + 2 * i, 0);
            }
            let lens = [0u16, 1, 2, 3, 3, 0, 0, 0];
            for (i, &l) in lens.iter().enumerate() {
                e.mem.set_u16(tree + 4 * i as u32 + 2, l);
                if l != 0 {
                    let c = e.mem.u16(bl_count + 2 * u32::from(l));
                    e.mem.set_u16(bl_count + 2 * u32::from(l), c + 1);
                }
            }
            vec![tree, 4, bl_count]
        })
        .run()
        .assert_same();
}

#[test]
fn build_bl_tree() {
    Diff::new(entry!(
        0x00b4_bf10,
        unplaced_b_g3::build_bl_tree(u32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
        for (sym, freq) in [(65u32, 30u16), (66, 12), (67, 7), (256, 1), (260, 4)] {
            e.mem.set_u16(state + 0x8c + 4 * sym, freq);
        }
        for (sym, freq) in [(0u32, 5u16), (2, 3), (5, 2)] {
            e.mem.set_u16(state + 0x980 + 4 * sym, freq);
        }
        unplaced_b_g3::build_tree(e, state, state + 0xb10);
        unplaced_b_g3::build_tree(e, state, state + 0xb1c);
        vec![state]
    })
    .run()
    .assert_same();
}

#[test]
fn scan_tree() {
    // Exercises short non-zero runs, repeat-prev (sym 16), short zero runs, 3..10 zero runs (sym 17),
    // and >=11 zero runs (sym 18).
    Diff::new(entry!(0x00b4_bfd0, unplaced_b_g3::scan_tree(u32, u32, i32)))
        .with(check)
        .setup(|e, _| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            let tree = e.mem.alloc(40 * 4);
            let pattern: [u16; 32] = [
                5, 5, 5, 5, 5, // 5x len=5 -> triggers sym 16
                0, 0, // 2 zeros -> plain 0
                0, 0, 0, 0, 0, 0, // +6 -> 8 zeros total -> sym 17
                4, 4, // 2x len=4 -> plain 4
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 13 zeros -> sym 18
                3, 3, 3, 3, // 4x len=3 -> sym 16
            ];
            for (i, &l) in pattern.iter().enumerate() {
                e.mem.set_u16(tree + 4 * i as u32 + 2, l);
            }
            vec![state, tree, 31]
        })
        .run()
        .assert_same();
}

#[test]
fn send_tree() {
    Diff::new(entry!(0x00b4_c670, unplaced_b_g3::send_tree(u32, u32, i32)))
        .with(check)
        .setup(|e, _| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            let tree = e.mem.alloc(40 * 4);
            let pattern: [u16; 32] = [
                5, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 3,
                3, 3, 3, 6,
            ];
            for (i, &l) in pattern.iter().enumerate() {
                e.mem.set_u16(tree + 4 * i as u32 + 2, l);
            }
            unplaced_b_g3::scan_tree(e, state, tree, 31);
            unplaced_b_g3::build_tree(e, state, state + 0xb28);
            vec![state, tree, 31]
        })
        .run()
        .assert_same();
}

#[test]
fn huffman_flush_boundary() {
    for (held, emitted, remaining, count) in
        [(12, 0, 0x5035, 15), (13, 0, 0xa035, 16), (14, 2, 1, 1)]
    {
        let mut e = Engine::new();
        let state = e.mem.alloc(0x16b8);
        let pending = e.mem.alloc(4);
        let tree = e.mem.alloc(0x404);
        e.mem.set_u32(state + 8, pending);
        e.mem.set_u32(state + 0x14, 0);
        e.mem.set_u32(state + DS_LAST_LIT, 0);
        e.mem.set_u16(state + 0x16b0, 0x35);
        e.mem.set_u32(state + 0x16b4, held);
        e.mem.set_u32(pending, 0x6b6b_6b6b);
        e.mem.set_u16(tree + 0x400, 5);
        e.mem.set_u16(tree + 0x402, 3);
        unplaced_b_g3::compress_block(&mut e, state, tree, 0);
        assert_eq!(e.mem.u32(state + 0x14), emitted);
        assert_eq!(
            e.mem.u32(pending),
            if emitted == 0 {
                0x6b6b_6b6b
            } else {
                0x6b6b_4035
            }
        );
        assert_eq!(e.mem.u16(state + 0x16b0), remaining);
        assert_eq!(e.mem.u32(state + 0x16b4), count);
    }
}

#[test]
fn tally_capacity_and_frequencies() {
    let mut e = Engine::new();
    init_zlib_env(&mut e);
    let (_, state) = init_deflate_stream(&mut e, 6, 9, 1, 0);
    e.mem.set_u32(state + DS_LIT_BUFSIZE, 4);
    let literal = state + 0x8c + 4 * 90;
    e.mem.set_u16(literal, u16::MAX);
    assert!(!unplaced_b_g3::tr_tally(&mut e, state, 0, 90));
    assert_eq!(e.mem.u16(literal), 0);
    assert!(!unplaced_b_g3::tr_tally(&mut e, state, 1, 0));
    assert!(unplaced_b_g3::tr_tally(&mut e, state, 1, 0));
    assert_eq!(e.mem.u32(state + DS_LAST_LIT), 3);
    assert_eq!(e.mem.u32(state + 0x16a8), 2);
    assert_eq!(e.mem.u16(state + 0x490), 2);
    assert_eq!(e.mem.u16(state + 0x980), 2);
}

#[test]
fn heap_ties_choose_the_shallower_child_then_the_right() {
    for (right_depth, expected) in [(1, [3, 2, 1]), (2, [3, 2, 1]), (3, [2, 1, 3])] {
        let mut e = Engine::new();
        let state = e.mem.alloc(0x16b8);
        let tree = state + 0x8c;
        e.mem.set_u32(state + 0x1448, 3);
        for (node, depth) in [(1, 4), (2, 2), (3, right_depth)] {
            e.mem.set_u32(state + 0xb54 + 4 * node, node);
            e.mem.set_u16(tree + 4 * node, 7);
            e.mem.set_u8(state + 0x1450 + node, depth);
        }
        unplaced_b_g3::pqdownheap(&mut e, state, tree, 1);
        assert_eq!(
            [1, 2, 3].map(|i| e.mem.u32(state + 0xb54 + 4 * i)),
            expected
        );
    }
}

#[test]
fn tr_tally() {
    // 0: literal, 1: match dist <= 256, 2: match dist > 256, 3: buffer full -> returns true.
    Diff::new(entry!(
        0x00b4_d0e0,
        unplaced_b_g3::tr_tally(u32, u32, u32) -> bool
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
        match c.word(0) {
            0 => vec![state, 0, u32::from(b'Z')],
            1 => vec![state, 42, 10],
            2 => vec![state, 310, 25],
            _ => {
                let lit_bufsize = e.mem.u32(state + DS_LIT_BUFSIZE);
                e.mem.set_u32(state + DS_LAST_LIT, lit_bufsize - 2);
                vec![state, 0, u32::from(b'X')]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn compress_block() {
    Diff::new(entry!(
        0x00b4_d210,
        unplaced_b_g3::compress_block(u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        init_zlib_env(e);
        let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
        // Tally literals + short match (dist < 256) + long match (dist >= 256) with extra bits.
        for &b in b"Hello!" {
            unplaced_b_g3::tr_tally(e, state, 0, u32::from(b));
        }
        unplaced_b_g3::tr_tally(e, state, 5, 12);
        unplaced_b_g3::tr_tally(e, state, 300, 35);
        vec![state, STATIC_LTREE, STATIC_DTREE]
    })
    .run()
    .assert_same();
}

#[test]
fn set_data_type() {
    // 0: binary byte present -> data_type = 0; 1: ASCII only -> data_type = 1; 2: binary > ascii -> 0.
    Diff::new(entry!(0x00b4_da00, unplaced_b_g3::set_data_type(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            match c.word(0) {
                0 => {
                    e.mem.set_u16(state + 0x8c + 4 * 1, 5); // control byte
                    e.mem.set_u16(state + 0x8c + 4 * 65, 100);
                }
                1 => {
                    e.mem.set_u16(state + 0x8c + 4 * 9, 2); // tab (allowed)
                    e.mem.set_u16(state + 0x8c + 4 * 65, 50);
                }
                _ => {
                    e.mem.set_u16(state + 0x8c + 4 * 200, 30); // high byte
                    e.mem.set_u16(state + 0x8c + 4 * 65, 10);
                }
            }
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn pending_byte_can_overwrite_its_counter() {
    for winding_up in [false, true] {
        for alias in [false, true] {
            for bits in [8, 16] {
                let mut e = Engine::new();
                let state = e.mem.alloc(0x16b8);
                let pending = if alias { state + 0x14 } else { e.mem.alloc(8) };
                e.mem.set_u32(state + 8, pending);
                e.mem.set_u32(state + 0x14, 0);
                e.mem.set_u16(state + 0x16b0, 0xab05);
                e.mem.set_u32(state + 0x16b4, bits);
                if winding_up {
                    unplaced_b_g3::bi_windup(&mut e, state);
                } else {
                    unplaced_b_g3::bi_flush(&mut e, state);
                }
                let after_first = if alias { 6 } else { 1 };
                assert_eq!(e.mem.u32(state + 0x14), after_first + u32::from(bits == 16));
                if !alias {
                    assert_eq!(e.mem.u8(pending), 5);
                }
                if bits == 16 {
                    assert_eq!(e.mem.u8(pending + after_first), 0xab);
                }
                assert_eq!(e.mem.u32(state + 0x16b4), 0);
                assert_eq!(
                    e.mem.u16(state + 0x16b0),
                    if !winding_up && bits == 8 { 0xab } else { 0 }
                );
            }
        }
    }
}

#[test]
fn bi_flush() {
    // Tests bi_valid == 16, 8..15, and < 8.
    Diff::new(entry!(0x00b4_daf0, unplaced_b_g3::bi_flush(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 5, 8, 12, 16]), Input::Flag])
        .setup(|e, c| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            if c.word(1) != 0 {
                e.mem.set_u32(state + 8, state + 0x14);
            }
            e.mem.set_u16(state + 0x16b0, 0xabcd);
            e.mem.set_i32(state + 0x16b4, c.word(0) as i32);
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn bi_windup() {
    // Tests bi_valid > 8, 1..=8, and 0.
    Diff::new(entry!(0x00b4_dbe0, unplaced_b_g3::bi_windup(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 3, 8, 11]), Input::Flag])
        .setup(|e, c| {
            init_zlib_env(e);
            let (_, state) = init_deflate_stream(e, 6, 9, 1, 0);
            if c.word(1) != 0 {
                e.mem.set_u32(state + 8, state + 0x14);
            }
            e.mem.set_u16(state + 0x16b0, 0x5a3c);
            e.mem.set_i32(state + 0x16b4, c.word(0) as i32);
            vec![state]
        })
        .run()
        .assert_same();
}

#[test]
fn compress2() {
    // 0: normal compression (level 1), 1: level 0 stored, 2: invalid level (-2 -> init error),
    // 3: dest buffer too small (returns Z_BUF_ERROR = -5).
    Diff::new(entry!(
        0x00b4_ddb0,
        unplaced_b_g3::compress2(u32, u32, u32, u32, i32) -> i32
    ))
    .with(check)
    .local_at(0x00b4_6390, 0, 0x38)
    .local_at(0x00b4_6b70, 0, 0x38)
    .local_at(0x00b4_7370, 0, 0x38)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_zlib_env(e);
        let mode = c.word(0);
        let src_data = b"compress2 test payload! compress2 test payload! compress2 test payload!";
        let src = e.mem.alloc(src_data.len() as u32);
        e.mem.write(src, src_data);
        let dest_cap: u32 = if mode == 3 { 8 } else { 0x100 };
        let dest = e.mem.alloc(dest_cap);
        fill_sentinel(e, dest, dest_cap);
        let dest_len = e.mem.alloc(4);
        e.mem.set_u32(dest_len, dest_cap);
        let level: i32 = match mode {
            0 => 1,
            1 => 0,
            2 => 99, // invalid level
            _ => 1,
        };
        vec![dest, dest_len, src, src_data.len() as u32, level as u32]
    })
    .run()
    .assert_same();
}
