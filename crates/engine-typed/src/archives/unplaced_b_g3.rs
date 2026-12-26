// An altered version of zlib 1.2.1, Copyright (C) 1995-2003 Jean-loup Gailly and Mark Adler, zlib
// licence, rewritten from the game's program: see ../../LICENSE-zlib.
//! Native rewrites of `unplaced-b-012` (15 functions) and `unplaced-b-013` (22 functions):
//! zlib 1.2.1 inflate, deflate, checksums (Adler-32 and CRC-32), and Huffman tree encoding.
//! Pure integer code; runs identically on all threads.

use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;

// Stream record offsets.
const STREAM_INPUT: u32 = 0x00;
const STREAM_INPUT_LEFT: u32 = 0x04;
const STREAM_TOTAL_IN: u32 = 0x08;
const STREAM_OUTPUT: u32 = 0x0c;
const STREAM_OUTPUT_LEFT: u32 = 0x10;
const STREAM_TOTAL_OUT: u32 = 0x14;
const STREAM_MESSAGE: u32 = 0x18;
const STREAM_STATE: u32 = 0x1c;
const STREAM_ALLOCATE: u32 = 0x20;
const STREAM_FREE: u32 = 0x24;
const STREAM_OPAQUE: u32 = 0x28;
const STREAM_BLOCK_SUMMARY: u32 = 0x2c;
const STREAM_CHECKSUM: u32 = 0x30;

// Inflate state offsets.
const INF_MODE: u32 = 0x00;
const INF_LAST_BLOCK: u32 = 0x04;
const INF_WRAP: u32 = 0x08;
const INF_HAVE_DICT: u32 = 0x0c;
const INF_FLAGS: u32 = 0x10;
const INF_CHECK: u32 = 0x14;
const INF_TOTAL: u32 = 0x18;
const INF_WBITS: u32 = 0x1c;
const INF_WSIZE: u32 = 0x20;
const INF_WHAVE: u32 = 0x24;
const INF_WRITE: u32 = 0x28;
const INF_WINDOW: u32 = 0x2c;
const INF_HOLD: u32 = 0x30;
const INF_BITS: u32 = 0x34;
const INF_LENGTH: u32 = 0x38;
const INF_OFFSET: u32 = 0x3c;
const INF_EXTRA: u32 = 0x40;
const INF_LENCODE: u32 = 0x44;
const INF_DISTCODE: u32 = 0x48;
const INF_LENBITS: u32 = 0x4c;
const INF_DISTBITS: u32 = 0x50;
const INF_NCODE: u32 = 0x54;
const INF_NLEN: u32 = 0x58;
const INF_NDIST: u32 = 0x5c;
const INF_HAVE: u32 = 0x60;
const INF_NEXT: u32 = 0x64;
const INF_LENS: u32 = 0x68;
const INF_WORK: u32 = 0x2e8;
const INF_CODES: u32 = 0x528;

// Inflate mode constants.
const MODE_BLOCK_START: u32 = 0x0b;
const MODE_BLOCK_HEADER: u32 = 0x0c;
const MODE_CODES: u32 = 0x12;
const MODE_BAD: u32 = 0x1b;
const MODE_MEM: u32 = 0x1c;
const MODE_SYNC: u32 = 0x1d;

// Inflate `.rdata` tables and error strings.
const CODE_LENGTH_ORDER: u32 = 0x010a_6318;
const MSG_INCORRECT_HEADER_CHECK: u32 = 0x011a_d4b4;
const MSG_UNKNOWN_METHOD_IN_HEADER: u32 = 0x011a_d4cc;
const MSG_INVALID_WINDOW_SIZE: u32 = 0x011a_d4e8;
const MSG_UNKNOWN_METHOD_IN_FLAGS: u32 = 0x011a_d4fc;
const MSG_UNKNOWN_HEADER_FLAGS: u32 = 0x011a_d518;
const MSG_HEADER_CRC_MISMATCH: u32 = 0x011a_d534;
const MSG_INVALID_BLOCK_TYPE: u32 = 0x011a_d548;
const MSG_INVALID_STORED_LENGTHS: u32 = 0x011a_d55c;
const MSG_TOO_MANY_SYMBOLS: u32 = 0x011a_d57c;
const MSG_INVALID_CODE_LENGTHS: u32 = 0x011a_d5a0;
const MSG_REPEAT_WITHOUT_LENGTH: u32 = 0x011a_d5bc;
const MSG_REPEAT_TOO_LONG: u32 = 0x011a_d5d8;
const MSG_INVALID_LENGTH_SET: u32 = 0x011a_d5f4;
const MSG_INVALID_DISTANCE_SET: u32 = 0x011a_d610;
const MSG_INVALID_LENGTH_CODE: u32 = 0x011a_d628;
const MSG_INVALID_DISTANCE_CODE: u32 = 0x011a_d644;
const MSG_DISTANCE_TOO_FAR: u32 = 0x011a_d65c;
const MSG_INCORRECT_LENGTH: u32 = 0x011a_d67c;

// Fast inflate messages & inflate_table `.rdata` arrays.
const MSG_FAST_DIST_TOO_FAR: u32 = 0x011a_d71c;
const MSG_FAST_DIST_CODE: u32 = 0x011a_d73c;
const MSG_FAST_LITLEN_CODE: u32 = 0x011a_d754;
const LENGTH_BASE: u32 = 0x010a_6450;
const LENGTH_EXTRA: u32 = 0x010a_6490;
const DISTANCE_BASE: u32 = 0x010a_64d0;
const DISTANCE_EXTRA: u32 = 0x010a_6510;

// CRC-32 `.rdata` tables.
const CRC_TABLE_0: u32 = 0x010a_6550;
const CRC_TABLE_1: u32 = 0x010a_6950;
const CRC_TABLE_2: u32 = 0x010a_6d50;
const CRC_TABLE_3: u32 = 0x010a_7150;
const CRC_SWAPPED_0: u32 = 0x010a_7550;
const CRC_SWAPPED_1: u32 = 0x010a_7950;
const CRC_SWAPPED_2: u32 = 0x010a_7d50;
const CRC_SWAPPED_3: u32 = 0x010a_8150;

// Deflate state offsets and tables.
const DEFLATE_STATE_SIZE: u32 = 0x16b8;
const DS_STREAM: u32 = 0x00;
const DS_STATUS: u32 = 0x04;
const DS_PENDING_BUF: u32 = 0x08;
const DS_PENDING_BUF_SIZE: u32 = 0x0c;
const DS_PENDING: u32 = 0x14;
const DS_WRAP: u32 = 0x18;
const DS_DATA_TYPE: u32 = 0x1c;
const DS_METHOD: u32 = 0x1d;
const DS_LAST_FLUSH: u32 = 0x20;
const DS_WSIZE: u32 = 0x24;
const DS_WBITS: u32 = 0x28;
const DS_WMASK: u32 = 0x2c;
const DS_WINDOW: u32 = 0x30;
const DS_WINDOW_SIZE: u32 = 0x34;
const DS_PREV: u32 = 0x38;
const DS_HEAD: u32 = 0x3c;
const DS_INS_H: u32 = 0x40;
const DS_HASH_SIZE: u32 = 0x44;
const DS_HASH_BITS: u32 = 0x48;
const DS_HASH_MASK: u32 = 0x4c;
const DS_HASH_SHIFT: u32 = 0x50;
const DS_BLOCK_START: u32 = 0x54;
const DS_MATCH_LENGTH: u32 = 0x58;
const DS_PREV_MATCH: u32 = 0x5c;
const DS_MATCH_AVAILABLE: u32 = 0x60;
const DS_STRSTART: u32 = 0x64;
const DS_MATCH_START: u32 = 0x68;
const DS_LOOKAHEAD: u32 = 0x6c;
const DS_PREV_LENGTH: u32 = 0x70;
const DS_MAX_CHAIN: u32 = 0x74;
const DS_MAX_LAZY: u32 = 0x78;
const DS_LEVEL: u32 = 0x7c;
const DS_STRATEGY: u32 = 0x80;
const DS_GOOD_MATCH: u32 = 0x84;
const DS_NICE_MATCH: u32 = 0x88;
const DS_DYN_LTREE: u32 = 0x8c;
const DS_LEN_FREQS: u32 = 0x490;
const DS_DYN_DTREE: u32 = 0x980;
const DS_BL_TREE: u32 = 0xa74;
const DS_L_DESC: u32 = 0xb10;
const DS_D_DESC: u32 = 0xb1c;
const DS_BL_DESC: u32 = 0xb28;
const DS_BL_COUNT: u32 = 0xb34;
const DS_HEAP: u32 = 0xb54;
const DS_HEAP_LEN: u32 = 0x1448;
const DS_HEAP_MAX: u32 = 0x144c;
const DS_DEPTH: u32 = 0x1450;
const DS_L_BUF: u32 = 0x1690;
const DS_LIT_BUFSIZE: u32 = 0x1694;
const DS_LAST_LIT: u32 = 0x1698;
const DS_D_BUF: u32 = 0x169c;
const DS_OPT_LEN: u32 = 0x16a0;
const DS_STATIC_LEN: u32 = 0x16a4;
const DS_MATCHES: u32 = 0x16a8;
const DS_LAST_EOB_LEN: u32 = 0x16ac;
const DS_BI_BUF: u32 = 0x16b0;
const DS_BI_VALID: u32 = 0x16b4;

const STATUS_INIT: u32 = 0x2a;
const STATUS_BUSY: u32 = 0x71;
const STATUS_FINISH: u32 = 0x29a;

const MIN_LOOKAHEAD: u32 = 0x106;
const MAX_MATCH: u32 = 0x102;
const HEAP_SIZE: i32 = 0x23d;

const VERSION_STRING: u32 = 0x010a_63f0;
const COMPRESS_VERSION: u32 = 0x011a_d7ac;
const LEVEL_TABLE: u32 = 0x010a_6378;
const MESSAGE_TABLE: u32 = 0x010a_63f8;
const MESSAGE_STREAM_ERROR: u32 = 0x010a_6408;
const MESSAGE_MEMORY_ERROR: u32 = 0x010a_6410;
const MESSAGE_BUFFER_ERROR: u32 = 0x010a_6414;

const STATIC_LTREE: u32 = 0x010a_86a0;
const STATIC_DTREE: u32 = 0x010a_8b20;
const BIT_LENGTH_ORDER: u32 = 0x010a_85c4;
const LENGTH_CODE_TABLE: u32 = 0x010a_8d98;
const DISTANCE_CODE_TABLE: u32 = 0x010a_8b98;
const LENGTH_EXTRA_BITS: u32 = 0x010a_8550;
const LENGTH_BASES: u32 = 0x010a_8e98;
const DISTANCE_EXTRA_BITS: u32 = 0x010a_85d8;
const DISTANCE_BASES: u32 = 0x010a_8f10;

#[inline]
fn low_u8(v: u32) -> u8 {
    v.to_le_bytes()[0]
}

#[inline]
fn low_u16(v: u32) -> u16 {
    let b = v.to_le_bytes();
    u16::from_le_bytes([b[0], b[1]])
}

#[inline]
fn u8_as_i8(v: u8) -> i8 {
    i8::from_le_bytes([v])
}

#[inline]
fn half_at(base: u32, index: u32) -> u32 {
    base.wrapping_add(index.wrapping_mul(2))
}

#[inline]
fn level_row(level: u32) -> u32 {
    LEVEL_TABLE.wrapping_add(level.wrapping_mul(12))
}

// ---- Inflate helpers & functions -------------------------------------------

struct BitInput {
    next: u32,
    have: u32,
    hold: u32,
    bits: u32,
}

impl BitInput {
    fn pull(&mut self, e: &Engine) -> bool {
        if self.have == 0 {
            return false;
        }
        self.have -= 1;
        let byte = u32::from(e.mem.u8(self.next));
        self.hold = byte.wrapping_shl(self.bits).wrapping_add(self.hold);
        self.next = self.next.wrapping_add(1);
        self.bits = self.bits.wrapping_add(8);
        true
    }

    fn need(&mut self, e: &Engine, count: u32) -> bool {
        while self.bits < count {
            if !self.pull(e) {
                return false;
            }
        }
        true
    }

    fn drop_bits(&mut self, count: u32) {
        self.hold = self.hold.wrapping_shr(count);
        self.bits = self.bits.wrapping_sub(count);
    }

    fn clear_bits(&mut self) {
        self.hold = 0;
        self.bits = 0;
    }

    fn low(&self, count: u32) -> u32 {
        1u32.wrapping_shl(count).wrapping_sub(1) & self.hold
    }
}

#[inline]
fn code_op(code: u32) -> u32 {
    code & 0xff
}

#[inline]
fn code_bits(code: u32) -> u32 {
    (code >> 8) & 0xff
}

#[inline]
fn code_val(code: u32) -> u32 {
    code >> 16
}

#[inline]
fn code_at(e: &Engine, table: u32, index: u32) -> u32 {
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

fn inflate_store(e: &mut Engine, stream: u32, state: u32, put: u32, left: u32, input: &BitInput) {
    e.mem.set_u32(stream.wrapping_add(STREAM_OUTPUT), put);
    e.mem.set_u32(stream.wrapping_add(STREAM_OUTPUT_LEFT), left);
    e.mem.set_u32(stream.wrapping_add(STREAM_INPUT), input.next);
    e.mem
        .set_u32(stream.wrapping_add(STREAM_INPUT_LEFT), input.have);
    e.mem.set_u32(state.wrapping_add(INF_HOLD), input.hold);
    e.mem.set_u32(state.wrapping_add(INF_BITS), input.bits);
}

fn inflate_fail(e: &mut Engine, stream: u32, state: u32, msg: u32) {
    e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
    e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_BAD);
}

fn inflate_crc_held(e: &mut Engine, state: u32, hold: u32, count: u32) {
    let sum = e.with_stack(4, |e, buf| {
        for i in 0..count {
            e.mem
                .set_u8(buf.addr().wrapping_add(i), low_u8(hold >> (8 * i)));
        }
        let running = e.mem.u32(state.wrapping_add(INF_CHECK));
        typed_call!(FAMILY, 0x00b4_a070, crc32(e, running, buf.addr(), count))
    });
    e.mem.set_u32(state.wrapping_add(INF_CHECK), sum);
}

fn inflate_decode(
    e: &Engine,
    state: u32,
    table_off: u32,
    bits_off: u32,
    input: &mut BitInput,
    nonzero_op: bool,
) -> Option<u32> {
    let first = loop {
        let idx = input.low(e.mem.u32(state.wrapping_add(bits_off)));
        let code = code_at(e, e.mem.u32(state.wrapping_add(table_off)), idx);
        if code_bits(code) <= input.bits {
            break code;
        }
        if !input.pull(e) {
            return None;
        }
    };
    if (nonzero_op && code_op(first) == 0) || code_op(first) & 0xf0 != 0 {
        return Some(first);
    }
    let code = loop {
        let idx = code_val(first).wrapping_add(
            input
                .low(code_bits(first).wrapping_add(code_op(first)))
                .wrapping_shr(code_bits(first)),
        );
        let code = code_at(e, e.mem.u32(state.wrapping_add(table_off)), idx);
        if code_bits(first).wrapping_add(code_bits(code)) <= input.bits {
            break code;
        }
        if !input.pull(e) {
            return None;
        }
    };
    input.drop_bits(code_bits(first));
    Some(code)
}

// Typed from 00b44000
/// zlib `inflate`: runs the decompressor state machine over `stream` for `flush`, delegating fast
/// decoding to `00b49070`, table building to `00b497d0`, and window updates to `00b45c00`.
pub fn inflate(e: &mut Engine, stream: u32, flush: i32) -> i32 {
    if stream == 0
        || e.mem.u32(stream.wrapping_add(STREAM_STATE)) == 0
        || e.mem.u32(stream.wrapping_add(STREAM_OUTPUT)) == 0
        || (e.mem.u32(stream.wrapping_add(STREAM_INPUT)) == 0
            && e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) != 0)
    {
        return -2;
    }
    let state = e.mem.u32(stream.wrapping_add(STREAM_STATE));
    if e.mem.u32(state.wrapping_add(INF_MODE)) == MODE_BLOCK_START {
        e.mem
            .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_HEADER);
    }
    let mut put = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let mut left = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT));
    let mut input = BitInput {
        next: e.mem.u32(stream.wrapping_add(STREAM_INPUT)),
        have: e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)),
        hold: e.mem.u32(state.wrapping_add(INF_HOLD)),
        bits: e.mem.u32(state.wrapping_add(INF_BITS)),
    };
    let input_start = input.have;
    let mut output_start = left;
    let mut ret = 0i32;

    'run: loop {
        let mode = e.mem.u32(state.wrapping_add(INF_MODE));
        match mode {
            0x00 => {
                if e.mem.u32(state.wrapping_add(INF_WRAP)) == 0 {
                    e.mem
                        .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_HEADER);
                    continue 'run;
                }
                if !input.need(e, 0x10) {
                    break 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_WRAP)) & 2 != 0 && input.hold == 0x8b1f {
                    let start = typed_call!(FAMILY, 0x00b4_a070, crc32(e, 0, 0, 0));
                    e.mem.set_u32(state.wrapping_add(INF_CHECK), start);
                    inflate_crc_held(e, state, input.hold, 2);
                    input.clear_bits();
                    e.mem.set_u32(state.wrapping_add(INF_MODE), 1);
                    continue 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_FLAGS), 0);
                if e.mem.u32(state.wrapping_add(INF_WRAP)) & 1 == 0
                    || ((input.hold & 0xff) << 8).wrapping_add(input.hold >> 8) % 0x1f != 0
                {
                    inflate_fail(e, stream, state, MSG_INCORRECT_HEADER_CHECK);
                    continue 'run;
                }
                if input.hold & 0xf != 8 {
                    inflate_fail(e, stream, state, MSG_UNKNOWN_METHOD_IN_HEADER);
                    continue 'run;
                }
                input.drop_bits(4);
                if (input.hold & 0xf).wrapping_add(8) > e.mem.u32(state.wrapping_add(INF_WBITS)) {
                    inflate_fail(e, stream, state, MSG_INVALID_WINDOW_SIZE);
                    continue 'run;
                }
                let start = typed_call!(FAMILY, 0x00b4_9e20, adler32(e, 0, 0, 0));
                e.mem.set_u32(state.wrapping_add(INF_CHECK), start);
                let check = e.mem.u32(state.wrapping_add(INF_CHECK));
                e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), check);
                let next_mode = if input.hold & 0x200 != 0 {
                    9
                } else {
                    MODE_BLOCK_START
                };
                e.mem.set_u32(state.wrapping_add(INF_MODE), next_mode);
                input.clear_bits();
            }
            0x01 => {
                if !input.need(e, 0x10) {
                    break 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_FLAGS), input.hold);
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0xff != 8 {
                    inflate_fail(e, stream, state, MSG_UNKNOWN_METHOD_IN_FLAGS);
                    continue 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0xe000 != 0 {
                    inflate_fail(e, stream, state, MSG_UNKNOWN_HEADER_FLAGS);
                    continue 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                    inflate_crc_held(e, state, input.hold, 2);
                }
                input.clear_bits();
                e.mem.set_u32(state.wrapping_add(INF_MODE), 2);
            }
            0x02 => {
                if !input.need(e, 0x20) {
                    break 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                    inflate_crc_held(e, state, input.hold, 4);
                }
                input.clear_bits();
                e.mem.set_u32(state.wrapping_add(INF_MODE), 3);
            }
            0x03 => {
                if !input.need(e, 0x10) {
                    break 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                    inflate_crc_held(e, state, input.hold, 2);
                }
                input.clear_bits();
                e.mem.set_u32(state.wrapping_add(INF_MODE), 4);
            }
            0x04 => {
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x400 != 0 {
                    if !input.need(e, 0x10) {
                        break 'run;
                    }
                    e.mem.set_u32(state.wrapping_add(INF_LENGTH), input.hold);
                    if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                        inflate_crc_held(e, state, input.hold, 2);
                    }
                    input.clear_bits();
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 5);
            }
            0x05 => {
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x400 != 0 {
                    let mut copy = e.mem.u32(state.wrapping_add(INF_LENGTH));
                    if copy > input.have {
                        copy = input.have;
                    }
                    if copy != 0 {
                        if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                            let running = e.mem.u32(state.wrapping_add(INF_CHECK));
                            let sum = typed_call!(
                                FAMILY,
                                0x00b4_a070,
                                crc32(e, running, input.next, copy)
                            );
                            e.mem.set_u32(state.wrapping_add(INF_CHECK), sum);
                        }
                        input.have = input.have.wrapping_sub(copy);
                        input.next = input.next.wrapping_add(copy);
                        let length = e.mem.u32(state.wrapping_add(INF_LENGTH)).wrapping_sub(copy);
                        e.mem.set_u32(state.wrapping_add(INF_LENGTH), length);
                    }
                    if e.mem.u32(state.wrapping_add(INF_LENGTH)) != 0 {
                        break 'run;
                    }
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 6);
            }
            0x06 | 0x07 => {
                let flag = if mode == 0x06 { 0x800 } else { 0x1000 };
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & flag != 0 {
                    if input.have == 0 {
                        break 'run;
                    }
                    let mut copy = 0u32;
                    let last = loop {
                        let byte = u32::from(e.mem.u8(input.next.wrapping_add(copy)));
                        copy = copy.wrapping_add(1);
                        if byte == 0 || copy >= input.have {
                            break byte;
                        }
                    };
                    if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x2000 != 0 {
                        let running = e.mem.u32(state.wrapping_add(INF_CHECK));
                        let sum =
                            typed_call!(FAMILY, 0x00b4_a070, crc32(e, running, input.next, copy));
                        e.mem.set_u32(state.wrapping_add(INF_CHECK), sum);
                    }
                    input.have = input.have.wrapping_sub(copy);
                    input.next = input.next.wrapping_add(copy);
                    if last != 0 {
                        break 'run;
                    }
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), mode + 1);
            }
            0x08 => {
                if e.mem.u32(state.wrapping_add(INF_FLAGS)) & 0x200 != 0 {
                    if !input.need(e, 0x10) {
                        break 'run;
                    }
                    if input.hold != e.mem.u32(state.wrapping_add(INF_CHECK)) & 0xffff {
                        inflate_fail(e, stream, state, MSG_HEADER_CRC_MISMATCH);
                        continue 'run;
                    }
                    input.clear_bits();
                }
                let start = typed_call!(FAMILY, 0x00b4_a070, crc32(e, 0, 0, 0));
                e.mem.set_u32(state.wrapping_add(INF_CHECK), start);
                let check = e.mem.u32(state.wrapping_add(INF_CHECK));
                e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), check);
                e.mem
                    .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_START);
            }
            0x09 => {
                if !input.need(e, 0x20) {
                    break 'run;
                }
                let hold = input.hold;
                let id = ((hold >> 24) & 0xff)
                    .wrapping_add((hold >> 8) & 0xff00)
                    .wrapping_add((hold & 0xff00) << 8)
                    .wrapping_add((hold & 0xff) << 24);
                e.mem.set_u32(state.wrapping_add(INF_CHECK), id);
                let check = e.mem.u32(state.wrapping_add(INF_CHECK));
                e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), check);
                input.clear_bits();
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x0a);
            }
            0x0a => {
                if e.mem.u32(state.wrapping_add(INF_HAVE_DICT)) == 0 {
                    inflate_store(e, stream, state, put, left, &input);
                    return 2;
                }
                let start = typed_call!(FAMILY, 0x00b4_9e20, adler32(e, 0, 0, 0));
                e.mem.set_u32(state.wrapping_add(INF_CHECK), start);
                let check = e.mem.u32(state.wrapping_add(INF_CHECK));
                e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), check);
                e.mem
                    .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_START);
            }
            0x0b | 0x0c => {
                if mode == MODE_BLOCK_START && flush == 5 {
                    break 'run;
                }
                if e.mem.u32(state.wrapping_add(INF_LAST_BLOCK)) != 0 {
                    input.drop_bits(input.bits & 7);
                    e.mem.set_u32(state.wrapping_add(INF_MODE), 0x18);
                    continue 'run;
                }
                if !input.need(e, 3) {
                    break 'run;
                }
                e.mem
                    .set_u32(state.wrapping_add(INF_LAST_BLOCK), input.hold & 1);
                input.drop_bits(1);
                match input.hold & 3 {
                    0 => e.mem.set_u32(state.wrapping_add(INF_MODE), 0x0d),
                    1 => {
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00b4_5bd0,
                            crate::dispatch::lifecycle::install_table(e, state)
                        );
                        e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_CODES);
                    }
                    2 => e.mem.set_u32(state.wrapping_add(INF_MODE), 0x0f),
                    _ => inflate_fail(e, stream, state, MSG_INVALID_BLOCK_TYPE),
                }
                input.drop_bits(2);
            }
            0x0d => {
                input.drop_bits(input.bits & 7);
                if !input.need(e, 0x20) {
                    break 'run;
                }
                if input.hold & 0xffff != (input.hold >> 16) ^ 0xffff {
                    inflate_fail(e, stream, state, MSG_INVALID_STORED_LENGTHS);
                    continue 'run;
                }
                e.mem
                    .set_u32(state.wrapping_add(INF_LENGTH), input.hold & 0xffff);
                input.clear_bits();
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x0e);
            }
            0x0e => {
                let mut copy = e.mem.u32(state.wrapping_add(INF_LENGTH));
                if copy == 0 {
                    e.mem
                        .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_START);
                    continue 'run;
                }
                if copy > input.have {
                    copy = input.have;
                }
                if copy > left {
                    copy = left;
                }
                if copy == 0 {
                    break 'run;
                }
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, put, input.next, copy)
                );
                input.have = input.have.wrapping_sub(copy);
                input.next = input.next.wrapping_add(copy);
                left = left.wrapping_sub(copy);
                put = put.wrapping_add(copy);
                let length = e.mem.u32(state.wrapping_add(INF_LENGTH)).wrapping_sub(copy);
                e.mem.set_u32(state.wrapping_add(INF_LENGTH), length);
            }
            0x0f => {
                if !input.need(e, 0x0e) {
                    break 'run;
                }
                e.mem.set_u32(
                    state.wrapping_add(INF_NLEN),
                    (input.hold & 0x1f).wrapping_add(0x101),
                );
                input.drop_bits(5);
                e.mem.set_u32(
                    state.wrapping_add(INF_NDIST),
                    (input.hold & 0x1f).wrapping_add(1),
                );
                input.drop_bits(5);
                e.mem.set_u32(
                    state.wrapping_add(INF_NCODE),
                    (input.hold & 0xf).wrapping_add(4),
                );
                input.drop_bits(4);
                if e.mem.u32(state.wrapping_add(INF_NLEN)) > 0x11e
                    || e.mem.u32(state.wrapping_add(INF_NDIST)) > 0x1e
                {
                    inflate_fail(e, stream, state, MSG_TOO_MANY_SYMBOLS);
                    continue 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_HAVE), 0);
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x10);
            }
            0x10 => {
                while e.mem.u32(state.wrapping_add(INF_HAVE))
                    < e.mem.u32(state.wrapping_add(INF_NCODE))
                {
                    if !input.need(e, 3) {
                        break 'run;
                    }
                    let have = e.mem.u32(state.wrapping_add(INF_HAVE));
                    let sym = u32::from(e.mem.u16(half_at(CODE_LENGTH_ORDER, have)));
                    e.mem.set_u16(
                        state
                            .wrapping_add(sym.wrapping_mul(2))
                            .wrapping_add(INF_LENS),
                        low_u16(input.hold & 7),
                    );
                    e.mem
                        .set_u32(state.wrapping_add(INF_HAVE), have.wrapping_add(1));
                    input.drop_bits(3);
                }
                while e.mem.u32(state.wrapping_add(INF_HAVE)) < 0x13 {
                    let have = e.mem.u32(state.wrapping_add(INF_HAVE));
                    let sym = u32::from(e.mem.u16(half_at(CODE_LENGTH_ORDER, have)));
                    e.mem.set_u16(
                        state
                            .wrapping_add(sym.wrapping_mul(2))
                            .wrapping_add(INF_LENS),
                        0,
                    );
                    e.mem
                        .set_u32(state.wrapping_add(INF_HAVE), have.wrapping_add(1));
                }
                e.mem
                    .set_u32(state.wrapping_add(INF_NEXT), state.wrapping_add(INF_CODES));
                let next = e.mem.u32(state.wrapping_add(INF_NEXT));
                e.mem.set_u32(state.wrapping_add(INF_LENCODE), next);
                e.mem.set_u32(state.wrapping_add(INF_LENBITS), 7);
                ret = typed_call!(
                    FAMILY,
                    0x00b4_97d0,
                    inflate_table(
                        e,
                        0,
                        state.wrapping_add(INF_LENS),
                        0x13,
                        state.wrapping_add(INF_NEXT),
                        state.wrapping_add(INF_LENBITS),
                        state.wrapping_add(INF_WORK)
                    )
                );
                if ret != 0 {
                    inflate_fail(e, stream, state, MSG_INVALID_CODE_LENGTHS);
                    continue 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_HAVE), 0);
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x11);
            }
            0x11 => {
                'lengths: while e.mem.u32(state.wrapping_add(INF_HAVE))
                    < e.mem
                        .u32(state.wrapping_add(INF_NLEN))
                        .wrapping_add(e.mem.u32(state.wrapping_add(INF_NDIST)))
                {
                    let code = loop {
                        let idx = input.low(e.mem.u32(state.wrapping_add(INF_LENBITS)));
                        let code = code_at(e, e.mem.u32(state.wrapping_add(INF_LENCODE)), idx);
                        if code_bits(code) <= input.bits {
                            break code;
                        }
                        if !input.pull(e) {
                            break 'run;
                        }
                    };
                    let val = code_val(code);
                    if val < 0x10 {
                        if !input.need(e, code_bits(code)) {
                            break 'run;
                        }
                        input.drop_bits(code_bits(code));
                        let have = e.mem.u32(state.wrapping_add(INF_HAVE));
                        e.mem.set_u16(
                            state
                                .wrapping_add(have.wrapping_mul(2))
                                .wrapping_add(INF_LENS),
                            low_u16(val),
                        );
                        e.mem
                            .set_u32(state.wrapping_add(INF_HAVE), have.wrapping_add(1));
                        continue 'lengths;
                    }
                    let (len, copy) = if val == 0x10 {
                        if !input.need(e, code_bits(code).wrapping_add(2)) {
                            break 'run;
                        }
                        input.drop_bits(code_bits(code));
                        let have = e.mem.u32(state.wrapping_add(INF_HAVE));
                        if have == 0 {
                            inflate_fail(e, stream, state, MSG_REPEAT_WITHOUT_LENGTH);
                            break 'lengths;
                        }
                        let prev = u32::from(
                            e.mem
                                .u16(state.wrapping_add(have.wrapping_mul(2)).wrapping_add(0x66)),
                        );
                        let copy = (input.hold & 3).wrapping_add(3);
                        input.drop_bits(2);
                        (prev, copy)
                    } else if val == 0x11 {
                        if !input.need(e, code_bits(code).wrapping_add(3)) {
                            break 'run;
                        }
                        input.drop_bits(code_bits(code));
                        let copy = (input.hold & 7).wrapping_add(3);
                        input.drop_bits(3);
                        (0, copy)
                    } else {
                        if !input.need(e, code_bits(code).wrapping_add(7)) {
                            break 'run;
                        }
                        input.drop_bits(code_bits(code));
                        let copy = (input.hold & 0x7f).wrapping_add(0xb);
                        input.drop_bits(7);
                        (0, copy)
                    };
                    let total = e
                        .mem
                        .u32(state.wrapping_add(INF_NLEN))
                        .wrapping_add(e.mem.u32(state.wrapping_add(INF_NDIST)));
                    if e.mem.u32(state.wrapping_add(INF_HAVE)).wrapping_add(copy) > total {
                        inflate_fail(e, stream, state, MSG_REPEAT_TOO_LONG);
                        break 'lengths;
                    }
                    for _ in 0..copy {
                        let have = e.mem.u32(state.wrapping_add(INF_HAVE));
                        e.mem.set_u16(
                            state
                                .wrapping_add(have.wrapping_mul(2))
                                .wrapping_add(INF_LENS),
                            low_u16(len),
                        );
                        e.mem
                            .set_u32(state.wrapping_add(INF_HAVE), have.wrapping_add(1));
                    }
                }
                e.mem
                    .set_u32(state.wrapping_add(INF_NEXT), state.wrapping_add(INF_CODES));
                let next = e.mem.u32(state.wrapping_add(INF_NEXT));
                e.mem.set_u32(state.wrapping_add(INF_LENCODE), next);
                e.mem.set_u32(state.wrapping_add(INF_LENBITS), 9);
                let nlen = e.mem.u32(state.wrapping_add(INF_NLEN));
                ret = typed_call!(
                    FAMILY,
                    0x00b4_97d0,
                    inflate_table(
                        e,
                        1,
                        state.wrapping_add(INF_LENS),
                        nlen,
                        state.wrapping_add(INF_NEXT),
                        state.wrapping_add(INF_LENBITS),
                        state.wrapping_add(INF_WORK)
                    )
                );
                if ret != 0 {
                    inflate_fail(e, stream, state, MSG_INVALID_LENGTH_SET);
                    continue 'run;
                }
                let next = e.mem.u32(state.wrapping_add(INF_NEXT));
                e.mem.set_u32(state.wrapping_add(INF_DISTCODE), next);
                e.mem.set_u32(state.wrapping_add(INF_DISTBITS), 6);
                let ndist = e.mem.u32(state.wrapping_add(INF_NDIST));
                let nlen = e.mem.u32(state.wrapping_add(INF_NLEN));
                ret = typed_call!(
                    FAMILY,
                    0x00b4_97d0,
                    inflate_table(
                        e,
                        2,
                        state
                            .wrapping_add(nlen.wrapping_mul(2))
                            .wrapping_add(INF_LENS),
                        ndist,
                        state.wrapping_add(INF_NEXT),
                        state.wrapping_add(INF_DISTBITS),
                        state.wrapping_add(INF_WORK)
                    )
                );
                if ret != 0 {
                    inflate_fail(e, stream, state, MSG_INVALID_DISTANCE_SET);
                    continue 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_CODES);
            }
            0x12 => {
                if input.have >= 6 && left >= 0x102 {
                    inflate_store(e, stream, state, put, left, &input);
                    typed_call!(FAMILY, 0x00b4_9070, inflate_fast(e, stream, output_start));
                    put = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
                    left = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT));
                    input.next = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
                    input.have = e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT));
                    input.hold = e.mem.u32(state.wrapping_add(INF_HOLD));
                    input.bits = e.mem.u32(state.wrapping_add(INF_BITS));
                    continue 'run;
                }
                let Some(code) =
                    inflate_decode(e, state, INF_LENCODE, INF_LENBITS, &mut input, true)
                else {
                    break 'run;
                };
                input.drop_bits(code_bits(code));
                e.mem
                    .set_u32(state.wrapping_add(INF_LENGTH), code_val(code));
                let op = code_op(code);
                if op == 0 {
                    e.mem.set_u32(state.wrapping_add(INF_MODE), 0x17);
                } else if op & 0x20 != 0 {
                    e.mem
                        .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_START);
                } else if op & 0x40 != 0 {
                    inflate_fail(e, stream, state, MSG_INVALID_LENGTH_CODE);
                } else {
                    e.mem.set_u32(state.wrapping_add(INF_EXTRA), op & 0xf);
                    e.mem.set_u32(state.wrapping_add(INF_MODE), 0x13);
                }
            }
            0x13 => {
                let extra = e.mem.u32(state.wrapping_add(INF_EXTRA));
                if extra != 0 {
                    if !input.need(e, extra) {
                        break 'run;
                    }
                    let length = input
                        .low(extra)
                        .wrapping_add(e.mem.u32(state.wrapping_add(INF_LENGTH)));
                    e.mem.set_u32(state.wrapping_add(INF_LENGTH), length);
                    input.drop_bits(extra);
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x14);
            }
            0x14 => {
                let Some(code) =
                    inflate_decode(e, state, INF_DISTCODE, INF_DISTBITS, &mut input, false)
                else {
                    break 'run;
                };
                input.drop_bits(code_bits(code));
                if code_op(code) & 0x40 != 0 {
                    inflate_fail(e, stream, state, MSG_INVALID_DISTANCE_CODE);
                    continue 'run;
                }
                e.mem
                    .set_u32(state.wrapping_add(INF_OFFSET), code_val(code));
                e.mem
                    .set_u32(state.wrapping_add(INF_EXTRA), code_op(code) & 0xf);
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x15);
            }
            0x15 => {
                let extra = e.mem.u32(state.wrapping_add(INF_EXTRA));
                if extra != 0 {
                    if !input.need(e, extra) {
                        break 'run;
                    }
                    let dist = input
                        .low(extra)
                        .wrapping_add(e.mem.u32(state.wrapping_add(INF_OFFSET)));
                    e.mem.set_u32(state.wrapping_add(INF_OFFSET), dist);
                    input.drop_bits(extra);
                }
                let reach = e
                    .mem
                    .u32(state.wrapping_add(INF_WHAVE))
                    .wrapping_add(output_start)
                    .wrapping_sub(left);
                if e.mem.u32(state.wrapping_add(INF_OFFSET)) > reach {
                    inflate_fail(e, stream, state, MSG_DISTANCE_TOO_FAR);
                    continue 'run;
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x16);
            }
            0x16 => {
                if left == 0 {
                    break 'run;
                }
                let made = output_start.wrapping_sub(left);
                let (mut from, mut copy) = if e.mem.u32(state.wrapping_add(INF_OFFSET)) > made {
                    let mut copy = e.mem.u32(state.wrapping_add(INF_OFFSET)).wrapping_sub(made);
                    let from = if copy > e.mem.u32(state.wrapping_add(INF_WRITE)) {
                        copy = copy.wrapping_sub(e.mem.u32(state.wrapping_add(INF_WRITE)));
                        e.mem
                            .u32(state.wrapping_add(INF_WSIZE))
                            .wrapping_sub(copy)
                            .wrapping_add(e.mem.u32(state.wrapping_add(INF_WINDOW)))
                    } else {
                        e.mem
                            .u32(state.wrapping_add(INF_WRITE))
                            .wrapping_sub(copy)
                            .wrapping_add(e.mem.u32(state.wrapping_add(INF_WINDOW)))
                    };
                    if copy > e.mem.u32(state.wrapping_add(INF_LENGTH)) {
                        copy = e.mem.u32(state.wrapping_add(INF_LENGTH));
                    }
                    (from, copy)
                } else {
                    (
                        put.wrapping_sub(e.mem.u32(state.wrapping_add(INF_OFFSET))),
                        e.mem.u32(state.wrapping_add(INF_LENGTH)),
                    )
                };
                if copy > left {
                    copy = left;
                }
                left = left.wrapping_sub(copy);
                let length = e.mem.u32(state.wrapping_add(INF_LENGTH));
                e.mem
                    .set_u32(state.wrapping_add(INF_LENGTH), length.wrapping_sub(copy));
                loop {
                    let b = e.mem.u8(from);
                    e.mem.set_u8(put, b);
                    put = put.wrapping_add(1);
                    from = from.wrapping_add(1);
                    copy = copy.wrapping_sub(1);
                    if copy == 0 {
                        break;
                    }
                }
                if e.mem.u32(state.wrapping_add(INF_LENGTH)) == 0 {
                    e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_CODES);
                }
            }
            0x17 => {
                if left == 0 {
                    break 'run;
                }
                let lit = e.mem.u8(state.wrapping_add(INF_LENGTH));
                e.mem.set_u8(put, lit);
                put = put.wrapping_add(1);
                left -= 1;
                e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_CODES);
            }
            0x18 => {
                if e.mem.u32(state.wrapping_add(INF_WRAP)) != 0 {
                    if !input.need(e, 0x20) {
                        break 'run;
                    }
                    output_start = output_start.wrapping_sub(left);
                    let total_out = e
                        .mem
                        .u32(stream.wrapping_add(STREAM_TOTAL_OUT))
                        .wrapping_add(output_start);
                    e.mem
                        .set_u32(stream.wrapping_add(STREAM_TOTAL_OUT), total_out);
                    let total = e
                        .mem
                        .u32(state.wrapping_add(INF_TOTAL))
                        .wrapping_add(output_start);
                    e.mem.set_u32(state.wrapping_add(INF_TOTAL), total);
                    if output_start != 0 {
                        e.mem.set_u32(state.wrapping_add(INF_CHECK), 0);
                        e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), 0);
                    }
                    output_start = left;
                    input.clear_bits();
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x19);
            }
            0x19 => {
                if e.mem.u32(state.wrapping_add(INF_WRAP)) != 0
                    && e.mem.u32(state.wrapping_add(INF_FLAGS)) != 0
                {
                    if !input.need(e, 0x20) {
                        break 'run;
                    }
                    if input.hold != e.mem.u32(state.wrapping_add(INF_TOTAL)) {
                        inflate_fail(e, stream, state, MSG_INCORRECT_LENGTH);
                        continue 'run;
                    }
                    input.clear_bits();
                }
                e.mem.set_u32(state.wrapping_add(INF_MODE), 0x1a);
            }
            0x1a => {
                ret = 1;
                break 'run;
            }
            0x1b => {
                ret = -3;
                break 'run;
            }
            MODE_MEM => return -4,
            _ => return -2,
        }
    }

    inflate_store(e, stream, state, put, left, &input);
    if (e.mem.u32(state.wrapping_add(INF_WSIZE)) != 0
        || (e.mem.i32(state.wrapping_add(INF_MODE)) < 0x18
            && output_start != e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT))))
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_5c00,
            crate::dispatch::object_callbacks::update_memcpy(e, stream, output_start)
        ) != 0
    {
        e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_MEM);
        return -4;
    }
    let in_used = input_start.wrapping_sub(e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)));
    let out_made = output_start.wrapping_sub(e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)));
    let total_in = e
        .mem
        .u32(stream.wrapping_add(STREAM_TOTAL_IN))
        .wrapping_add(in_used);
    e.mem
        .set_u32(stream.wrapping_add(STREAM_TOTAL_IN), total_in);
    let total_out = e
        .mem
        .u32(stream.wrapping_add(STREAM_TOTAL_OUT))
        .wrapping_add(out_made);
    e.mem
        .set_u32(stream.wrapping_add(STREAM_TOTAL_OUT), total_out);
    let total = e
        .mem
        .u32(state.wrapping_add(INF_TOTAL))
        .wrapping_add(out_made);
    e.mem.set_u32(state.wrapping_add(INF_TOTAL), total);
    if e.mem.u32(state.wrapping_add(INF_WRAP)) != 0 && out_made != 0 {
        e.mem.set_u32(state.wrapping_add(INF_CHECK), 0);
        e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), 0);
    }
    let last_flag = if e.mem.u32(state.wrapping_add(INF_LAST_BLOCK)) != 0 {
        0x40
    } else {
        0
    };
    let bits = e.mem.u32(state.wrapping_add(INF_BITS));
    let between_flag = if e.mem.u32(state.wrapping_add(INF_MODE)) == MODE_BLOCK_START {
        0x80
    } else {
        0
    };
    let summary = bits.wrapping_add(last_flag).wrapping_add(between_flag);
    e.mem
        .set_u32(stream.wrapping_add(STREAM_BLOCK_SUMMARY), summary);
    if ((in_used == 0 && out_made == 0) || flush == 4) && ret == 0 {
        ret = -5;
    }
    ret
}

// Typed from 00b45f50
/// zlib `inflateSync`: scans buffered and incoming bytes for a `00 00 ff ff` sync point and resets
/// the decompressor into block-start mode when found.
pub fn inflate_sync(e: &mut Engine, stream: u32) -> i32 {
    if stream == 0 || e.mem.u32(stream.wrapping_add(STREAM_STATE)) == 0 {
        return -2;
    }
    let state = e.mem.u32(stream.wrapping_add(STREAM_STATE));
    if e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) == 0
        && e.mem.u32(state.wrapping_add(INF_BITS)) < 8
    {
        return -5;
    }
    if e.mem.u32(state.wrapping_add(INF_MODE)) != MODE_SYNC {
        e.mem.set_u32(state.wrapping_add(INF_MODE), MODE_SYNC);
        let bits = e.mem.u32(state.wrapping_add(INF_BITS));
        let hold = e
            .mem
            .u32(state.wrapping_add(INF_HOLD))
            .wrapping_shl(bits & 7);
        e.mem.set_u32(state.wrapping_add(INF_HOLD), hold);
        let bits = e.mem.u32(state.wrapping_add(INF_BITS));
        e.mem.set_u32(
            state.wrapping_add(INF_BITS),
            e.mem
                .u32(state.wrapping_add(INF_BITS))
                .wrapping_sub(bits & 7),
        );
        e.with_stack(4, |e, buf| {
            let buf = buf.addr();
            let mut count = 0u32;
            while e.mem.u32(state.wrapping_add(INF_BITS)) >= 8 {
                let byte = e.mem.u8(state.wrapping_add(INF_HOLD));
                e.mem.set_u8(buf.wrapping_add(count), byte);
                count = count.wrapping_add(1);
                let hold = e.mem.u32(state.wrapping_add(INF_HOLD)) >> 8;
                e.mem.set_u32(state.wrapping_add(INF_HOLD), hold);
                let bits = e.mem.u32(state.wrapping_add(INF_BITS)).wrapping_sub(8);
                e.mem.set_u32(state.wrapping_add(INF_BITS), bits);
            }
            e.mem.set_u32(state.wrapping_add(INF_HAVE), 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b4_60e0,
                crate::dispatch::object_callbacks::get_limit(
                    e,
                    state.wrapping_add(INF_HAVE),
                    buf,
                    count
                )
            );
        });
    }
    let have = e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT));
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let scanned = typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_60e0,
        crate::dispatch::object_callbacks::get_limit(e, state.wrapping_add(INF_HAVE), input, have)
    );
    let left = e
        .mem
        .u32(stream.wrapping_add(STREAM_INPUT_LEFT))
        .wrapping_sub(scanned);
    e.mem.set_u32(stream.wrapping_add(STREAM_INPUT_LEFT), left);
    let next = e
        .mem
        .u32(stream.wrapping_add(STREAM_INPUT))
        .wrapping_add(scanned);
    e.mem.set_u32(stream.wrapping_add(STREAM_INPUT), next);
    let total = e
        .mem
        .u32(stream.wrapping_add(STREAM_TOTAL_IN))
        .wrapping_add(scanned);
    e.mem.set_u32(stream.wrapping_add(STREAM_TOTAL_IN), total);
    if e.mem.u32(state.wrapping_add(INF_HAVE)) != 4 {
        return -3;
    }
    let total_in = e.mem.u32(stream.wrapping_add(STREAM_TOTAL_IN));
    let total_out = e.mem.u32(stream.wrapping_add(STREAM_TOTAL_OUT));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_3db0,
        crate::dispatch::runtime_objects::reset_stream_state(e, stream)
    );
    e.mem
        .set_u32(stream.wrapping_add(STREAM_TOTAL_IN), total_in);
    e.mem
        .set_u32(stream.wrapping_add(STREAM_TOTAL_OUT), total_out);
    e.mem
        .set_u32(state.wrapping_add(INF_MODE), MODE_BLOCK_START);
    0
}

// ---- Deflate helpers & functions -------------------------------------------

pub(crate) fn put_byte(e: &mut Engine, state: u32, byte: u32) {
    append_pending(e, state, |_| low_u8(byte));
}

fn append_pending(e: &mut Engine, state: u32, byte: impl FnOnce(&Engine) -> u8) {
    let buffer = e.mem.u32(state.wrapping_add(DS_PENDING_BUF));
    let pending = e.mem.u32(state.wrapping_add(DS_PENDING));
    e.mem.set_u8(buffer.wrapping_add(pending), byte(e));
    // The byte store can change the pending count itself.
    let pending = e.mem.u32(state.wrapping_add(DS_PENDING));
    e.mem
        .set_u32(state.wrapping_add(DS_PENDING), pending.wrapping_add(1));
}

fn insert_string(e: &mut Engine, state: u32) -> u32 {
    let hash = e
        .mem
        .u32(state.wrapping_add(DS_INS_H))
        .wrapping_shl(e.mem.u32(state.wrapping_add(DS_HASH_SHIFT)));
    let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    let byte = u32::from(e.mem.u8(window.wrapping_add(start).wrapping_add(2)));
    let hash = (hash ^ byte) & e.mem.u32(state.wrapping_add(DS_HASH_MASK));
    e.mem.set_u32(state.wrapping_add(DS_INS_H), hash);
    let hash = e.mem.u32(state.wrapping_add(DS_INS_H));
    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
    let slot = e.mem.u32(state.wrapping_add(DS_STRSTART)) & e.mem.u32(state.wrapping_add(DS_WMASK));
    let prev = e.mem.u32(state.wrapping_add(DS_PREV));
    let val = e.mem.u16(half_at(head, hash));
    e.mem.set_u16(half_at(prev, slot), val);
    let slot = e.mem.u32(state.wrapping_add(DS_STRSTART)) & e.mem.u32(state.wrapping_add(DS_WMASK));
    let prev = e.mem.u32(state.wrapping_add(DS_PREV));
    let hash_head = u32::from(e.mem.u16(half_at(prev, slot)));
    let hash = e.mem.u32(state.wrapping_add(DS_INS_H));
    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
    let start16 = e.mem.u16(state.wrapping_add(DS_STRSTART));
    e.mem.set_u16(half_at(head, hash), start16);
    hash_head
}

fn restart_hash(e: &mut Engine, state: u32) {
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
    e.mem.set_u32(
        state.wrapping_add(DS_INS_H),
        u32::from(e.mem.u8(window.wrapping_add(start))),
    );
    let hash = e
        .mem
        .u32(state.wrapping_add(DS_INS_H))
        .wrapping_shl(e.mem.u32(state.wrapping_add(DS_HASH_SHIFT)));
    let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    let byte = u32::from(e.mem.u8(window.wrapping_add(start).wrapping_add(1)));
    let hash = (hash ^ byte) & e.mem.u32(state.wrapping_add(DS_HASH_MASK));
    e.mem.set_u32(state.wrapping_add(DS_INS_H), hash);
}

fn inc_freq(e: &mut Engine, addr: u32) {
    let c = e.mem.u16(addr).wrapping_add(1);
    e.mem.set_u16(addr, c);
}

fn tally_literal(e: &mut Engine, state: u32, byte: u8) -> bool {
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    let d_buf = e.mem.u32(state.wrapping_add(DS_D_BUF));
    e.mem.set_u16(half_at(d_buf, last), 0);
    let l_buf = e.mem.u32(state.wrapping_add(DS_L_BUF));
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    e.mem.set_u8(l_buf.wrapping_add(last), byte);
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT)).wrapping_add(1);
    e.mem.set_u32(state.wrapping_add(DS_LAST_LIT), last);
    inc_freq(
        e,
        state
            .wrapping_add(DS_DYN_LTREE)
            .wrapping_add(4 * u32::from(byte)),
    );
    let limit = e
        .mem
        .u32(state.wrapping_add(DS_LIT_BUFSIZE))
        .wrapping_sub(1);
    e.mem.u32(state.wrapping_add(DS_LAST_LIT)) == limit
}

fn distance_code(e: &Engine, dist: u32) -> u32 {
    if dist < 0x100 {
        u32::from(e.mem.u8(DISTANCE_CODE_TABLE.wrapping_add(dist)))
    } else {
        u32::from(
            e.mem.u8(DISTANCE_CODE_TABLE
                .wrapping_add(0x100)
                .wrapping_add(dist >> 7)),
        )
    }
}

fn tally_distance(e: &mut Engine, state: u32, dist: u16, len: u8) -> bool {
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    let d_buf = e.mem.u32(state.wrapping_add(DS_D_BUF));
    e.mem.set_u16(half_at(d_buf, last), dist);
    let l_buf = e.mem.u32(state.wrapping_add(DS_L_BUF));
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    e.mem.set_u8(l_buf.wrapping_add(last), len);
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT)).wrapping_add(1);
    e.mem.set_u32(state.wrapping_add(DS_LAST_LIT), last);
    let dist = dist.wrapping_sub(1);
    let frequency_at = |e: &Engine| {
        let lcode = u32::from(e.mem.u8(LENGTH_CODE_TABLE.wrapping_add(u32::from(len))));
        state.wrapping_add(DS_LEN_FREQS).wrapping_add(4 * lcode)
    };
    let next = e.mem.u16(frequency_at(e)).wrapping_add(1);
    let at = frequency_at(e);
    e.mem.set_u16(at, next);
    let dcode = distance_code(e, u32::from(dist));
    inc_freq(e, state.wrapping_add(DS_DYN_DTREE).wrapping_add(4 * dcode));
    let limit = e
        .mem
        .u32(state.wrapping_add(DS_LIT_BUFSIZE))
        .wrapping_sub(1);
    e.mem.u32(state.wrapping_add(DS_LAST_LIT)) == limit
}

fn emit_block(e: &mut Engine, state: u32, last: bool) {
    let start = e.mem.u32(state.wrapping_add(DS_BLOCK_START));
    let block = if (start as i32) < 0 {
        0
    } else {
        e.mem
            .u32(state.wrapping_add(DS_WINDOW))
            .wrapping_add(e.mem.u32(state.wrapping_add(DS_BLOCK_START)))
    };
    let length = e
        .mem
        .u32(state.wrapping_add(DS_STRSTART))
        .wrapping_sub(e.mem.u32(state.wrapping_add(DS_BLOCK_START)));
    typed_call!(
        FAMILY,
        0x00b4_b250,
        tr_flush_block(e, state, block, length, u32::from(last))
    );
    let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
    e.mem.set_u32(state.wrapping_add(DS_BLOCK_START), start);
    let stream = e.mem.u32(state.wrapping_add(DS_STREAM));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_72a0,
        crate::dispatch::components::update_memcpy(e, stream)
    );
}

fn flush_block(e: &mut Engine, state: u32, last: bool) -> bool {
    emit_block(e, state, last);
    let stream = e.mem.u32(state.wrapping_add(DS_STREAM));
    e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) != 0
}

fn finish_answer(room: bool, flush: u32) -> u32 {
    match (room, flush == 4) {
        (false, true) => 2,
        (false, false) => 0,
        (true, true) => 3,
        (true, false) => 1,
    }
}

fn search_match(e: &mut Engine, state: u32, hash_head: u32) {
    let strategy = e.mem.i32(state.wrapping_add(DS_STRATEGY));
    if strategy < 2 {
        let len = typed_call!(FAMILY, 0x00b4_82b0, longest_match(e, state, hash_head));
        e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), len);
    } else if strategy == 3
        && e.mem
            .u32(state.wrapping_add(DS_STRSTART))
            .wrapping_sub(hash_head)
            == 1
    {
        let len = typed_call!(FAMILY, 0x00b4_85c0, longest_match_fast(e, state, hash_head));
        e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), len);
    }
}

// Typed from 00b46390
/// zlib `deflateInit2_`: validates parameters, installs default allocator/free callbacks, allocates
/// the deflate state and sliding/hash/pending buffers, and delegates to `deflateReset` (`00b46880`).
#[allow(clippy::too_many_arguments)]
pub fn deflate_init2(
    e: &mut Engine,
    stream: u32,
    level: i32,
    method: i32,
    window_bits: i32,
    mem_level: i32,
    strategy: i32,
    version: u32,
    stream_size: i32,
) -> i32 {
    let mut wrap = 1u32;
    if version == 0
        || u8_as_i8(e.mem.u8(version)) != u8_as_i8(e.mem.u8(VERSION_STRING))
        || stream_size != 0x38
    {
        return -6;
    }
    if stream == 0 {
        return -2;
    }
    e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), 0);
    if e.mem.u32(stream.wrapping_add(STREAM_ALLOCATE)) == 0 {
        e.mem
            .set_u32(stream.wrapping_add(STREAM_ALLOCATE), 0x00b4_9020);
        e.mem.set_u32(stream.wrapping_add(STREAM_OPAQUE), 0);
    }
    if e.mem.u32(stream.wrapping_add(STREAM_FREE)) == 0 {
        e.mem.set_u32(stream.wrapping_add(STREAM_FREE), 0x00b4_9050);
    }
    let mut level = level;
    if level == -1 {
        level = 6;
    }
    let mut wbits = window_bits;
    if wbits < 0 {
        wrap = 0;
        wbits = wbits.wrapping_neg();
    } else if wbits > 15 {
        wrap = 2;
        wbits = wbits.wrapping_sub(16);
    }
    if !(1..=9).contains(&mem_level)
        || method != 8
        || !(8..=15).contains(&wbits)
        || !(0..=9).contains(&level)
        || !(0..=3).contains(&strategy)
    {
        return -2;
    }
    if wbits == 8 {
        wbits = 9;
    }
    let alloc = |e: &mut Engine, count: u32, item: u32| {
        let opaque = e.mem.u32(stream.wrapping_add(STREAM_OPAQUE));
        let f = e.mem.u32(stream.wrapping_add(STREAM_ALLOCATE));
        e.call(f, &args![opaque, count, item]).u32()
    };
    let state = alloc(e, 1, DEFLATE_STATE_SIZE);
    if state == 0 {
        return -4;
    }
    e.mem.set_u32(stream.wrapping_add(STREAM_STATE), state);
    e.mem.set_u32(state.wrapping_add(DS_STREAM), stream);
    e.mem.set_u32(state.wrapping_add(DS_WRAP), wrap);
    e.mem.set_u32(state.wrapping_add(DS_WBITS), wbits as u32);
    let wsize = 1u32.wrapping_shl(e.mem.u32(state.wrapping_add(DS_WBITS)));
    e.mem.set_u32(state.wrapping_add(DS_WSIZE), wsize);
    let wmask = e.mem.u32(state.wrapping_add(DS_WSIZE)).wrapping_sub(1);
    e.mem.set_u32(state.wrapping_add(DS_WMASK), wmask);
    e.mem.set_u32(
        state.wrapping_add(DS_HASH_BITS),
        (mem_level as u32).wrapping_add(7),
    );
    let hash_size = 1u32.wrapping_shl(e.mem.u32(state.wrapping_add(DS_HASH_BITS)));
    e.mem.set_u32(state.wrapping_add(DS_HASH_SIZE), hash_size);
    let hash_mask = e.mem.u32(state.wrapping_add(DS_HASH_SIZE)).wrapping_sub(1);
    e.mem.set_u32(state.wrapping_add(DS_HASH_MASK), hash_mask);
    let hash_shift = e.mem.u32(state.wrapping_add(DS_HASH_BITS)).wrapping_add(2) / 3;
    e.mem.set_u32(state.wrapping_add(DS_HASH_SHIFT), hash_shift);
    let count = e.mem.u32(state.wrapping_add(DS_WSIZE));
    let window = alloc(e, count, 2);
    e.mem.set_u32(state.wrapping_add(DS_WINDOW), window);
    let count = e.mem.u32(state.wrapping_add(DS_WSIZE));
    let prev = alloc(e, count, 2);
    e.mem.set_u32(state.wrapping_add(DS_PREV), prev);
    let count = e.mem.u32(state.wrapping_add(DS_HASH_SIZE));
    let head = alloc(e, count, 2);
    e.mem.set_u32(state.wrapping_add(DS_HEAD), head);
    e.mem.set_u32(
        state.wrapping_add(DS_LIT_BUFSIZE),
        1u32.wrapping_shl((mem_level as u32).wrapping_add(6)),
    );
    let count = e.mem.u32(state.wrapping_add(DS_LIT_BUFSIZE));
    let overlay = alloc(e, count, 4);
    e.mem.set_u32(state.wrapping_add(DS_PENDING_BUF), overlay);
    let lits = e.mem.u32(state.wrapping_add(DS_LIT_BUFSIZE));
    e.mem.set_u32(
        state.wrapping_add(DS_PENDING_BUF_SIZE),
        lits.wrapping_shl(2),
    );
    if e.mem.u32(state.wrapping_add(DS_WINDOW)) == 0
        || e.mem.u32(state.wrapping_add(DS_PREV)) == 0
        || e.mem.u32(state.wrapping_add(DS_HEAD)) == 0
        || e.mem.u32(state.wrapping_add(DS_PENDING_BUF)) == 0
    {
        e.mem.set_u32(state.wrapping_add(DS_STATUS), STATUS_FINISH);
        let msg = e.mem.u32(MESSAGE_MEMORY_ERROR);
        e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_7370,
            crate::dispatch::object_callbacks::update_in_order_3(e, stream)
        );
        return -4;
    }
    let lits = e.mem.u32(state.wrapping_add(DS_LIT_BUFSIZE));
    e.mem.set_u32(
        state.wrapping_add(DS_D_BUF),
        overlay.wrapping_add((lits >> 1).wrapping_mul(2)),
    );
    let lits = e.mem.u32(state.wrapping_add(DS_LIT_BUFSIZE));
    let pending = e.mem.u32(state.wrapping_add(DS_PENDING_BUF));
    e.mem.set_u32(
        state.wrapping_add(DS_L_BUF),
        lits.wrapping_mul(3).wrapping_add(pending),
    );
    e.mem.set_u32(state.wrapping_add(DS_LEVEL), level as u32);
    e.mem
        .set_u32(state.wrapping_add(DS_STRATEGY), strategy as u32);
    e.mem
        .set_u8(state.wrapping_add(DS_METHOD), low_u8(method as u32));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_6880,
        crate::dispatch::operations::update_header_checksum(e, stream)
    )
}

// Typed from 00b466b0
/// zlib `deflateSetDictionary`: updates the stream Adler-32 and hashes up to `w_size - 0x106`
/// dictionary bytes into the deflate window and hash chains.
pub fn deflate_set_dictionary(e: &mut Engine, stream: u32, dictionary: u32, length: u32) -> i32 {
    let mut count = length;
    let mut dict = dictionary;
    if stream == 0 || e.mem.u32(stream.wrapping_add(STREAM_STATE)) == 0 || dict == 0 {
        return -2;
    }
    let state_at = |e: &Engine| e.mem.u32(stream.wrapping_add(STREAM_STATE));
    if e.mem.u32(state_at(e).wrapping_add(DS_WRAP)) == 2
        || (e.mem.u32(state_at(e).wrapping_add(DS_WRAP)) == 1
            && e.mem.u32(state_at(e).wrapping_add(DS_STATUS)) != STATUS_INIT)
    {
        return -2;
    }
    let state = state_at(e);
    if e.mem.u32(state.wrapping_add(DS_WRAP)) != 0 {
        let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
        let adler = typed_call!(FAMILY, 0x00b4_9e20, adler32(e, adler, dict, length));
        e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), adler);
    }
    if count < 3 {
        return 0;
    }
    let limit = e.mem.u32(state.wrapping_add(DS_WSIZE)).wrapping_sub(0x106);
    if count > limit {
        count = e.mem.u32(state.wrapping_add(DS_WSIZE)).wrapping_sub(0x106);
        dict = length.wrapping_sub(count).wrapping_add(dict);
    }
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, window, dict, count)
    );
    e.mem.set_u32(state.wrapping_add(DS_STRSTART), count);
    e.mem.set_u32(state.wrapping_add(DS_BLOCK_START), count);
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    e.mem
        .set_u32(state.wrapping_add(DS_INS_H), u32::from(e.mem.u8(window)));
    let hash = e
        .mem
        .u32(state.wrapping_add(DS_INS_H))
        .wrapping_shl(e.mem.u32(state.wrapping_add(DS_HASH_SHIFT)));
    let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
    let hash = (hash ^ u32::from(e.mem.u8(window.wrapping_add(1))))
        & e.mem.u32(state.wrapping_add(DS_HASH_MASK));
    e.mem.set_u32(state.wrapping_add(DS_INS_H), hash);
    let mut index = 0u32;
    while index <= count.wrapping_sub(3) {
        let hash = e
            .mem
            .u32(state.wrapping_add(DS_INS_H))
            .wrapping_shl(e.mem.u32(state.wrapping_add(DS_HASH_SHIFT)));
        let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
        let byte = u32::from(e.mem.u8(window.wrapping_add(index).wrapping_add(2)));
        let hash = (hash ^ byte) & e.mem.u32(state.wrapping_add(DS_HASH_MASK));
        e.mem.set_u32(state.wrapping_add(DS_INS_H), hash);
        let hash = e.mem.u32(state.wrapping_add(DS_INS_H));
        let head = e.mem.u32(state.wrapping_add(DS_HEAD));
        let slot = index & e.mem.u32(state.wrapping_add(DS_WMASK));
        let prev = e.mem.u32(state.wrapping_add(DS_PREV));
        let val = e.mem.u16(half_at(head, hash));
        e.mem.set_u16(half_at(prev, slot), val);
        let slot = index & e.mem.u32(state.wrapping_add(DS_WMASK));
        let prev = e.mem.u32(state.wrapping_add(DS_PREV));
        let _ = e.mem.u16(half_at(prev, slot));
        let hash = e.mem.u32(state.wrapping_add(DS_INS_H));
        let head = e.mem.u32(state.wrapping_add(DS_HEAD));
        e.mem.set_u16(half_at(head, hash), low_u16(index));
        index = index.wrapping_add(1);
    }
    0
}

// Typed from 00b469e0
/// zlib `deflateParams`: updates compression level and strategy, flushing with `Z_PARTIAL_FLUSH`
/// when the active compressor callback changes after input has been consumed.
pub fn deflate_params(e: &mut Engine, stream: u32, level: i32, strategy: i32) -> i32 {
    let mut answer = 0;
    if stream == 0 || e.mem.u32(stream.wrapping_add(STREAM_STATE)) == 0 {
        return -2;
    }
    let state = e.mem.u32(stream.wrapping_add(STREAM_STATE));
    let mut level = level;
    if level == -1 {
        level = 6;
    }
    if !(0..=9).contains(&level) || !(0..=3).contains(&strategy) {
        return -2;
    }
    let old_fn = e
        .mem
        .u32(level_row(e.mem.u32(state.wrapping_add(DS_LEVEL))) + 8);
    if old_fn != e.mem.u32(level_row(level as u32) + 8)
        && e.mem.u32(stream.wrapping_add(STREAM_TOTAL_IN)) != 0
    {
        answer = typed_call!(FAMILY, 0x00b4_6b70, deflate(e, stream, 1));
    }
    if e.mem.u32(state.wrapping_add(DS_LEVEL)) != level as u32 {
        e.mem.set_u32(state.wrapping_add(DS_LEVEL), level as u32);
        let row = level_row(level as u32);
        e.mem.set_u32(
            state.wrapping_add(DS_MAX_LAZY),
            u32::from(e.mem.u16(row + 2)),
        );
        e.mem
            .set_u32(state.wrapping_add(DS_GOOD_MATCH), u32::from(e.mem.u16(row)));
        e.mem.set_u32(
            state.wrapping_add(DS_NICE_MATCH),
            u32::from(e.mem.u16(row + 4)),
        );
        e.mem.set_u32(
            state.wrapping_add(DS_MAX_CHAIN),
            u32::from(e.mem.u16(row + 6)),
        );
    }
    e.mem
        .set_u32(state.wrapping_add(DS_STRATEGY), strategy as u32);
    answer
}

// Typed from 00b46b70
/// zlib `deflate`: writes headers, flushes pending output, runs the level-selected block
/// compressor, handles partial/sync/full flushes, and emits the zlib or gzip trailer on finish.
pub fn deflate(e: &mut Engine, stream: u32, flush: i32) -> i32 {
    if stream == 0 || e.mem.u32(stream.wrapping_add(STREAM_STATE)) == 0 || !(0..=4).contains(&flush)
    {
        return -2;
    }
    let state = e.mem.u32(stream.wrapping_add(STREAM_STATE));
    if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT)) == 0
        || (e.mem.u32(stream.wrapping_add(STREAM_INPUT)) == 0
            && e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) != 0)
        || (e.mem.u32(state.wrapping_add(DS_STATUS)) == STATUS_FINISH && flush != 4)
    {
        let msg = e.mem.u32(MESSAGE_STREAM_ERROR);
        e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
        return -2;
    }
    if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) == 0 {
        let msg = e.mem.u32(MESSAGE_BUFFER_ERROR);
        e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
        return -5;
    }
    e.mem.set_u32(state.wrapping_add(DS_STREAM), stream);
    let old_flush = e.mem.i32(state.wrapping_add(DS_LAST_FLUSH));
    e.mem
        .set_u32(state.wrapping_add(DS_LAST_FLUSH), flush as u32);
    if e.mem.u32(state.wrapping_add(DS_STATUS)) == STATUS_INIT {
        if e.mem.u32(state.wrapping_add(DS_WRAP)) == 2 {
            for b in [0x1fu32, 0x8b, 8, 0, 0, 0, 0, 0] {
                put_byte(e, state, b);
            }
            let flags = if e.mem.i32(state.wrapping_add(DS_LEVEL)) == 9 {
                2
            } else if e.mem.i32(state.wrapping_add(DS_STRATEGY)) < 2
                && e.mem.i32(state.wrapping_add(DS_LEVEL)) >= 2
            {
                0
            } else {
                4
            };
            put_byte(e, state, flags);
            put_byte(e, state, 0xff);
            e.mem.set_u32(state.wrapping_add(DS_STATUS), STATUS_BUSY);
            let start = typed_call!(FAMILY, 0x00b4_a070, crc32(e, 0, 0, 0));
            e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), start);
        } else {
            let mut hdr = e
                .mem
                .u32(state.wrapping_add(DS_WBITS))
                .wrapping_sub(8)
                .wrapping_shl(4)
                .wrapping_add(8)
                .wrapping_shl(8);
            let level_flags = if e.mem.i32(state.wrapping_add(DS_STRATEGY)) >= 2
                || e.mem.i32(state.wrapping_add(DS_LEVEL)) < 2
            {
                0
            } else if e.mem.i32(state.wrapping_add(DS_LEVEL)) < 6 {
                1
            } else if e.mem.i32(state.wrapping_add(DS_LEVEL)) == 6 {
                2
            } else {
                3
            };
            hdr |= level_flags << 6;
            if e.mem.u32(state.wrapping_add(DS_STRSTART)) != 0 {
                hdr |= 0x20;
            }
            hdr = 0x1fu32.wrapping_sub(hdr % 0x1f).wrapping_add(hdr);
            e.mem.set_u32(state.wrapping_add(DS_STATUS), STATUS_BUSY);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b4_7250,
                crate::dispatch::components::initialize_shift_2(e, state, hdr)
            );
            if e.mem.u32(state.wrapping_add(DS_STRSTART)) != 0 {
                let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b4_7250,
                    crate::dispatch::components::initialize_shift_2(e, state, adler >> 16)
                );
                let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b4_7250,
                    crate::dispatch::components::initialize_shift_2(e, state, adler & 0xffff)
                );
            }
            let start = typed_call!(FAMILY, 0x00b4_9e20, adler32(e, 0, 0, 0));
            e.mem.set_u32(stream.wrapping_add(STREAM_CHECKSUM), start);
        }
    }
    if e.mem.u32(state.wrapping_add(DS_PENDING)) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_72a0,
            crate::dispatch::components::update_memcpy(e, stream)
        );
        if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) == 0 {
            e.mem.set_u32(state.wrapping_add(DS_LAST_FLUSH), u32::MAX);
            return 0;
        }
    } else if e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) == 0
        && flush <= old_flush
        && flush != 4
    {
        let msg = e.mem.u32(MESSAGE_BUFFER_ERROR);
        e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
        return -5;
    }
    if e.mem.u32(state.wrapping_add(DS_STATUS)) == STATUS_FINISH
        && e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) != 0
    {
        let msg = e.mem.u32(MESSAGE_BUFFER_ERROR);
        e.mem.set_u32(stream.wrapping_add(STREAM_MESSAGE), msg);
        return -5;
    }
    if e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) != 0
        || e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) != 0
        || (flush != 0 && e.mem.u32(state.wrapping_add(DS_STATUS)) != STATUS_FINISH)
    {
        let func = e
            .mem
            .u32(level_row(e.mem.u32(state.wrapping_add(DS_LEVEL))) + 8);
        let bstate = e.call(func, &args![state, flush as u32]).u32();
        if bstate == 2 || bstate == 3 {
            e.mem.set_u32(state.wrapping_add(DS_STATUS), STATUS_FINISH);
        }
        if bstate == 0 || bstate == 2 {
            if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) == 0 {
                e.mem.set_u32(state.wrapping_add(DS_LAST_FLUSH), u32::MAX);
            }
            return 0;
        }
        if bstate == 1 {
            if flush == 1 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b4_ad90,
                    crate::dispatch::runtime_objects::update_in_order(e, state)
                );
            } else {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b4_ac50,
                    crate::dispatch::runtime_objects::update_argument_3(e, state, 0, 0, 0)
                );
                if flush == 3 {
                    let size = e.mem.u32(state.wrapping_add(DS_HASH_SIZE));
                    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
                    e.mem
                        .set_u16(head.wrapping_add(size.wrapping_mul(2)).wrapping_sub(2), 0);
                    let size = e.mem.u32(state.wrapping_add(DS_HASH_SIZE));
                    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_61c0,
                        crate::crt::mem::memset(e, head, 0, size.wrapping_mul(2).wrapping_sub(2))
                    );
                }
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b4_72a0,
                crate::dispatch::components::update_memcpy(e, stream)
            );
            if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) == 0 {
                e.mem.set_u32(state.wrapping_add(DS_LAST_FLUSH), u32::MAX);
                return 0;
            }
        }
    }
    if flush != 4 {
        return 0;
    }
    if e.mem.i32(state.wrapping_add(DS_WRAP)) <= 0 {
        return 1;
    }
    if e.mem.u32(state.wrapping_add(DS_WRAP)) == 2 {
        for shift in [0u32, 8, 16, 24] {
            let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
            put_byte(e, state, (adler >> shift) & 0xff);
        }
        for shift in [0u32, 8, 16, 24] {
            let total = e.mem.u32(stream.wrapping_add(STREAM_TOTAL_IN));
            put_byte(e, state, (total >> shift) & 0xff);
        }
    } else {
        let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_7250,
            crate::dispatch::components::initialize_shift_2(e, state, adler >> 16)
        );
        let adler = e.mem.u32(stream.wrapping_add(STREAM_CHECKSUM));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_7250,
            crate::dispatch::components::initialize_shift_2(e, state, adler & 0xffff)
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_72a0,
        crate::dispatch::components::update_memcpy(e, stream)
    );
    if e.mem.i32(state.wrapping_add(DS_WRAP)) > 0 {
        let wrap = e.mem.u32(state.wrapping_add(DS_WRAP)).wrapping_neg();
        e.mem.set_u32(state.wrapping_add(DS_WRAP), wrap);
    }
    i32::from(e.mem.u32(state.wrapping_add(DS_PENDING)) == 0)
}

// Typed from 00b476f0
/// zlib `lm_init`: initializes the longest-match hash table, level thresholds, and match state.
pub fn lm_init(e: &mut Engine, state: u32) {
    let double = e.mem.u32(state.wrapping_add(DS_WSIZE)).wrapping_shl(1);
    e.mem.set_u32(state.wrapping_add(DS_WINDOW_SIZE), double);
    let size = e.mem.u32(state.wrapping_add(DS_HASH_SIZE));
    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
    e.mem
        .set_u16(head.wrapping_add(size.wrapping_mul(2)).wrapping_sub(2), 0);
    let size = e.mem.u32(state.wrapping_add(DS_HASH_SIZE));
    let head = e.mem.u32(state.wrapping_add(DS_HEAD));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, head, 0, size.wrapping_mul(2).wrapping_sub(2))
    );
    let row = level_row(e.mem.u32(state.wrapping_add(DS_LEVEL)));
    e.mem.set_u32(
        state.wrapping_add(DS_MAX_LAZY),
        u32::from(e.mem.u16(row + 2)),
    );
    let row = level_row(e.mem.u32(state.wrapping_add(DS_LEVEL)));
    e.mem
        .set_u32(state.wrapping_add(DS_GOOD_MATCH), u32::from(e.mem.u16(row)));
    let row = level_row(e.mem.u32(state.wrapping_add(DS_LEVEL)));
    e.mem.set_u32(
        state.wrapping_add(DS_NICE_MATCH),
        u32::from(e.mem.u16(row + 4)),
    );
    let row = level_row(e.mem.u32(state.wrapping_add(DS_LEVEL)));
    e.mem.set_u32(
        state.wrapping_add(DS_MAX_CHAIN),
        u32::from(e.mem.u16(row + 6)),
    );
    e.mem.set_u32(state.wrapping_add(DS_STRSTART), 0);
    e.mem.set_u32(state.wrapping_add(DS_BLOCK_START), 0);
    e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), 0);
    e.mem.set_u32(state.wrapping_add(DS_PREV_LENGTH), 2);
    e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), 2);
    e.mem.set_u32(state.wrapping_add(DS_MATCH_AVAILABLE), 0);
    e.mem.set_u32(state.wrapping_add(DS_INS_H), 0);
}

// Typed from 00b477e0
/// zlib `deflate_stored`: copies input directly into stored blocks without compression.
pub fn deflate_stored(e: &mut Engine, state: u32, flush: u32) -> u32 {
    let mut limit = 0xffffu32;
    let max_pending = e
        .mem
        .u32(state.wrapping_add(DS_PENDING_BUF_SIZE))
        .wrapping_sub(5);
    if limit > max_pending {
        limit = e
            .mem
            .u32(state.wrapping_add(DS_PENDING_BUF_SIZE))
            .wrapping_sub(5);
    }
    loop {
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) <= 1 {
            typed_call!(FAMILY, 0x00b4_7a20, fill_window(e, state));
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) == 0 && flush == 0 {
                return 0;
            }
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) == 0 {
                break;
            }
        }
        let start = e
            .mem
            .u32(state.wrapping_add(DS_STRSTART))
            .wrapping_add(e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)));
        e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
        e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), 0);
        let max_start = e
            .mem
            .u32(state.wrapping_add(DS_BLOCK_START))
            .wrapping_add(limit);
        let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
        if start == 0 || start >= max_start {
            let ahead = e
                .mem
                .u32(state.wrapping_add(DS_STRSTART))
                .wrapping_sub(max_start);
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
            e.mem.set_u32(state.wrapping_add(DS_STRSTART), max_start);
            if !flush_block(e, state, false) {
                return 0;
            }
        }
        let since = e
            .mem
            .u32(state.wrapping_add(DS_STRSTART))
            .wrapping_sub(e.mem.u32(state.wrapping_add(DS_BLOCK_START)));
        if since
            >= e.mem
                .u32(state.wrapping_add(DS_WSIZE))
                .wrapping_sub(MIN_LOOKAHEAD)
            && !flush_block(e, state, false)
        {
            return 0;
        }
    }
    let room = flush_block(e, state, flush == 4);
    finish_answer(room, flush)
}

// Typed from 00b47a20
/// zlib `fill_window`: slides the window down when needed, reads more input into the lookahead
/// buffer via `read_buf` (`00b47c50`), and primes the insert hash.
pub fn fill_window(e: &mut Engine, state: u32) {
    let size = e.mem.u32(state.wrapping_add(DS_WSIZE));
    loop {
        let mut more = e
            .mem
            .u32(state.wrapping_add(DS_WINDOW_SIZE))
            .wrapping_sub(e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)))
            .wrapping_sub(e.mem.u32(state.wrapping_add(DS_STRSTART)));
        let limit = size
            .wrapping_add(e.mem.u32(state.wrapping_add(DS_WSIZE)))
            .wrapping_sub(MIN_LOOKAHEAD);
        if e.mem.u32(state.wrapping_add(DS_STRSTART)) >= limit {
            let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
            let upper = e.mem.u32(state.wrapping_add(DS_WINDOW)).wrapping_add(size);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, window, upper, size)
            );
            for off in [DS_MATCH_START, DS_STRSTART, DS_BLOCK_START] {
                let val = e.mem.u32(state.wrapping_add(off)).wrapping_sub(size);
                e.mem.set_u32(state.wrapping_add(off), val);
            }
            // The head slide can overwrite the previous-chain pointer.
            for heads in [true, false] {
                let count = if heads {
                    e.mem.u32(state.wrapping_add(DS_HASH_SIZE))
                } else {
                    size
                };
                let table = if heads {
                    e.mem.u32(state.wrapping_add(DS_HEAD))
                } else {
                    e.mem.u32(state.wrapping_add(DS_PREV))
                };
                let mut entry = table.wrapping_add(count.wrapping_mul(2));
                let mut left = count;
                loop {
                    entry = entry.wrapping_sub(2);
                    let val = u32::from(e.mem.u16(entry));
                    let slid = if val >= size {
                        val.wrapping_sub(size)
                    } else {
                        0
                    };
                    e.mem.set_u16(entry, low_u16(slid));
                    left = left.wrapping_sub(1);
                    if left == 0 {
                        break;
                    }
                }
            }
            more = more.wrapping_add(size);
        }
        let stream = e.mem.u32(state.wrapping_add(DS_STREAM));
        if e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)) == 0 {
            return;
        }
        let at = e
            .mem
            .u32(state.wrapping_add(DS_WINDOW))
            .wrapping_add(e.mem.u32(state.wrapping_add(DS_STRSTART)))
            .wrapping_add(e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)));
        let stream = e.mem.u32(state.wrapping_add(DS_STREAM));
        let read = typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_7c50,
            crate::dispatch::runtime_objects::update_data_checksum(e, stream, at, more)
        );
        let ahead = e
            .mem
            .u32(state.wrapping_add(DS_LOOKAHEAD))
            .wrapping_add(read);
        e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) >= 3 {
            restart_hash(e, state);
        }
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) >= MIN_LOOKAHEAD
            || e.mem.u32(
                e.mem
                    .u32(state.wrapping_add(DS_STREAM))
                    .wrapping_add(STREAM_INPUT_LEFT),
            ) == 0
        {
            return;
        }
    }
}

// Typed from 00b47d20
/// zlib `deflate_fast`: greedy LZ77 compressor used for compression levels 1 through 3.
pub fn deflate_fast(e: &mut Engine, state: u32, flush: u32) -> u32 {
    let mut hash_head = 0u32;
    loop {
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) < MIN_LOOKAHEAD {
            typed_call!(FAMILY, 0x00b4_7a20, fill_window(e, state));
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) < MIN_LOOKAHEAD && flush == 0 {
                return 0;
            }
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) == 0 {
                break;
            }
        }
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) >= 3 {
            hash_head = insert_string(e, state);
        }
        if hash_head != 0
            && e.mem
                .u32(state.wrapping_add(DS_STRSTART))
                .wrapping_sub(hash_head)
                <= e.mem
                    .u32(state.wrapping_add(DS_WSIZE))
                    .wrapping_sub(MIN_LOOKAHEAD)
        {
            search_match(e, state, hash_head);
        }
        let full;
        if e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)) >= 3 {
            let len = low_u8(
                e.mem
                    .u32(state.wrapping_add(DS_MATCH_LENGTH))
                    .wrapping_sub(3),
            );
            let dist = low_u16(
                e.mem
                    .u32(state.wrapping_add(DS_STRSTART))
                    .wrapping_sub(e.mem.u32(state.wrapping_add(DS_MATCH_START))),
            );
            full = tally_distance(e, state, dist, len);
            let ahead = e
                .mem
                .u32(state.wrapping_add(DS_LOOKAHEAD))
                .wrapping_sub(e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)));
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
            if e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH))
                <= e.mem.u32(state.wrapping_add(DS_MAX_LAZY))
                && e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) >= 3
            {
                let len = e
                    .mem
                    .u32(state.wrapping_add(DS_MATCH_LENGTH))
                    .wrapping_sub(1);
                e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), len);
                loop {
                    let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
                    e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
                    hash_head = insert_string(e, state);
                    let len = e
                        .mem
                        .u32(state.wrapping_add(DS_MATCH_LENGTH))
                        .wrapping_sub(1);
                    e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), len);
                    if e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)) == 0 {
                        break;
                    }
                }
                let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
                e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
            } else {
                let start = e
                    .mem
                    .u32(state.wrapping_add(DS_STRSTART))
                    .wrapping_add(e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)));
                e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
                e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), 0);
                restart_hash(e, state);
            }
        } else {
            let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
            let byte = e.mem.u8(window.wrapping_add(start));
            full = tally_literal(e, state, byte);
            let ahead = e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)).wrapping_sub(1);
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
            e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
        }
        if full && !flush_block(e, state, false) {
            return 0;
        }
    }
    let room = flush_block(e, state, flush == 4);
    finish_answer(room, flush)
}

// Typed from 00b482b0
/// zlib `longest_match`: searches the hash chain from `cur_match` for the longest match up to
/// `MAX_MATCH` (0x102), updating `match_start` when a longer match is found.
pub fn longest_match(e: &mut Engine, state: u32, cur_match: u32) -> u32 {
    let mut chain = e.mem.u32(state.wrapping_add(DS_MAX_CHAIN));
    let mut scan = e
        .mem
        .u32(state.wrapping_add(DS_WINDOW))
        .wrapping_add(e.mem.u32(state.wrapping_add(DS_STRSTART)));
    let mut best = e.mem.u32(state.wrapping_add(DS_PREV_LENGTH));
    let mut nice = e.mem.u32(state.wrapping_add(DS_NICE_MATCH));
    let margin = || {
        e.mem
            .u32(state.wrapping_add(DS_WSIZE))
            .wrapping_sub(MIN_LOOKAHEAD)
    };
    let limit = if e.mem.u32(state.wrapping_add(DS_STRSTART)) > margin() {
        let distance = margin();
        e.mem
            .u32(state.wrapping_add(DS_STRSTART))
            .wrapping_sub(distance)
    } else {
        0
    };
    let prev = e.mem.u32(state.wrapping_add(DS_PREV));
    let mask = e.mem.u32(state.wrapping_add(DS_WMASK));
    let strend = e
        .mem
        .u32(state.wrapping_add(DS_WINDOW))
        .wrapping_add(e.mem.u32(state.wrapping_add(DS_STRSTART)))
        .wrapping_add(MAX_MATCH);
    let mut scan_end1 = e.mem.u8(scan.wrapping_add(best).wrapping_sub(1));
    let mut scan_end = e.mem.u8(scan.wrapping_add(best));
    if e.mem.u32(state.wrapping_add(DS_PREV_LENGTH)) >= e.mem.u32(state.wrapping_add(DS_GOOD_MATCH))
    {
        chain >>= 2;
    }
    if nice > e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) {
        nice = e.mem.u32(state.wrapping_add(DS_LOOKAHEAD));
    }
    let mut cur = cur_match;
    loop {
        let mut cand = e.mem.u32(state.wrapping_add(DS_WINDOW)).wrapping_add(cur);
        let ok = e.mem.u8(cand.wrapping_add(best)) == scan_end
            && e.mem.u8(cand.wrapping_add(best).wrapping_sub(1)) == scan_end1
            && e.mem.u8(cand) == e.mem.u8(scan)
            && {
                cand = cand.wrapping_add(1);
                e.mem.u8(cand) == e.mem.u8(scan.wrapping_add(1))
            };
        if ok {
            scan = scan.wrapping_add(2);
            cand = cand.wrapping_add(1);
            'cmp: loop {
                for _ in 0..8 {
                    scan = scan.wrapping_add(1);
                    cand = cand.wrapping_add(1);
                    if e.mem.u8(cand) != e.mem.u8(scan) {
                        break 'cmp;
                    }
                }
                if scan >= strend {
                    break;
                }
            }
            let len = MAX_MATCH.wrapping_sub(strend.wrapping_sub(scan)) as i32;
            scan = strend.wrapping_sub(MAX_MATCH);
            if len > best as i32 {
                e.mem.set_u32(state.wrapping_add(DS_MATCH_START), cur);
                best = len as u32;
                if len >= nice as i32 {
                    break;
                }
                scan_end1 = e.mem.u8(scan.wrapping_add(best).wrapping_sub(1));
                scan_end = e.mem.u8(scan.wrapping_add(best));
            }
        }
        cur = u32::from(e.mem.u16(half_at(prev, cur & mask)));
        if cur <= limit {
            break;
        }
        chain = chain.wrapping_sub(1);
        if chain == 0 {
            break;
        }
    }
    if best <= e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) {
        best
    } else {
        e.mem.u32(state.wrapping_add(DS_LOOKAHEAD))
    }
}

// Typed from 00b485c0
/// zlib `longest_match_fast`: single-candidate match comparison used for `Z_RLE` strategy.
pub fn longest_match_fast(e: &mut Engine, state: u32, cur_match: u32) -> u32 {
    let mut scan = e
        .mem
        .u32(state.wrapping_add(DS_WINDOW))
        .wrapping_add(e.mem.u32(state.wrapping_add(DS_STRSTART)));
    let strend = e
        .mem
        .u32(state.wrapping_add(DS_WINDOW))
        .wrapping_add(e.mem.u32(state.wrapping_add(DS_STRSTART)))
        .wrapping_add(MAX_MATCH);
    let mut matched = e
        .mem
        .u32(state.wrapping_add(DS_WINDOW))
        .wrapping_add(cur_match);
    if e.mem.u8(matched) != e.mem.u8(scan)
        || e.mem.u8(matched.wrapping_add(1)) != e.mem.u8(scan.wrapping_add(1))
    {
        return 2;
    }
    scan = scan.wrapping_add(2);
    matched = matched.wrapping_add(2);
    'cmp: loop {
        for _ in 0..8 {
            scan = scan.wrapping_add(1);
            matched = matched.wrapping_add(1);
            if e.mem.u8(scan) != e.mem.u8(matched) {
                break 'cmp;
            }
        }
        if scan >= strend {
            break;
        }
    }
    let len = MAX_MATCH.wrapping_sub(strend.wrapping_sub(scan)) as i32;
    if len < 3 {
        return 2;
    }
    e.mem.set_u32(state.wrapping_add(DS_MATCH_START), cur_match);
    let len = len as u32;
    if len <= e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) {
        len
    } else {
        e.mem.u32(state.wrapping_add(DS_LOOKAHEAD))
    }
}

// Typed from 00b487b0
/// zlib `deflate_slow`: lazy-matching LZ77 compressor used for compression levels 4 through 9.
pub fn deflate_slow(e: &mut Engine, state: u32, flush: u32) -> u32 {
    let mut hash_head = 0u32;
    loop {
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) < MIN_LOOKAHEAD {
            typed_call!(FAMILY, 0x00b4_7a20, fill_window(e, state));
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) < MIN_LOOKAHEAD && flush == 0 {
                return 0;
            }
            if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) == 0 {
                break;
            }
        }
        if e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)) >= 3 {
            hash_head = insert_string(e, state);
        }
        let len = e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH));
        e.mem.set_u32(state.wrapping_add(DS_PREV_LENGTH), len);
        let start = e.mem.u32(state.wrapping_add(DS_MATCH_START));
        e.mem.set_u32(state.wrapping_add(DS_PREV_MATCH), start);
        e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), 2);
        if hash_head != 0
            && e.mem.u32(state.wrapping_add(DS_PREV_LENGTH))
                < e.mem.u32(state.wrapping_add(DS_MAX_LAZY))
            && e.mem
                .u32(state.wrapping_add(DS_STRSTART))
                .wrapping_sub(hash_head)
                <= e.mem
                    .u32(state.wrapping_add(DS_WSIZE))
                    .wrapping_sub(MIN_LOOKAHEAD)
        {
            search_match(e, state, hash_head);
            if e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)) <= 5
                && (e.mem.u32(state.wrapping_add(DS_STRATEGY)) == 1
                    || (e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH)) == 3
                        && e.mem
                            .u32(state.wrapping_add(DS_STRSTART))
                            .wrapping_sub(e.mem.u32(state.wrapping_add(DS_MATCH_START)))
                            > 0x1000))
            {
                e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), 2);
            }
        }
        if e.mem.u32(state.wrapping_add(DS_PREV_LENGTH)) >= 3
            && e.mem.u32(state.wrapping_add(DS_MATCH_LENGTH))
                <= e.mem.u32(state.wrapping_add(DS_PREV_LENGTH))
        {
            let max_insert = e
                .mem
                .u32(state.wrapping_add(DS_STRSTART))
                .wrapping_add(e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)))
                .wrapping_sub(3);
            let len = low_u8(
                e.mem
                    .u32(state.wrapping_add(DS_PREV_LENGTH))
                    .wrapping_sub(3),
            );
            let dist = low_u16(
                e.mem
                    .u32(state.wrapping_add(DS_STRSTART))
                    .wrapping_sub(1)
                    .wrapping_sub(e.mem.u32(state.wrapping_add(DS_PREV_MATCH))),
            );
            let full = tally_distance(e, state, dist, len);
            let ahead = e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)).wrapping_sub(
                e.mem
                    .u32(state.wrapping_add(DS_PREV_LENGTH))
                    .wrapping_sub(1),
            );
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
            let prev_len = e
                .mem
                .u32(state.wrapping_add(DS_PREV_LENGTH))
                .wrapping_sub(2);
            e.mem.set_u32(state.wrapping_add(DS_PREV_LENGTH), prev_len);
            loop {
                let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
                e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
                if e.mem.u32(state.wrapping_add(DS_STRSTART)) <= max_insert {
                    hash_head = insert_string(e, state);
                }
                let prev_len = e
                    .mem
                    .u32(state.wrapping_add(DS_PREV_LENGTH))
                    .wrapping_sub(1);
                e.mem.set_u32(state.wrapping_add(DS_PREV_LENGTH), prev_len);
                if e.mem.u32(state.wrapping_add(DS_PREV_LENGTH)) == 0 {
                    break;
                }
            }
            e.mem.set_u32(state.wrapping_add(DS_MATCH_AVAILABLE), 0);
            e.mem.set_u32(state.wrapping_add(DS_MATCH_LENGTH), 2);
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
            e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
            if full && !flush_block(e, state, false) {
                return 0;
            }
        } else if e.mem.u32(state.wrapping_add(DS_MATCH_AVAILABLE)) != 0 {
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
            let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
            let byte = e.mem.u8(window.wrapping_add(start).wrapping_sub(1));
            if tally_literal(e, state, byte) {
                emit_block(e, state, false);
            }
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
            e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
            let ahead = e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)).wrapping_sub(1);
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
            let stream = e.mem.u32(state.wrapping_add(DS_STREAM));
            if e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)) == 0 {
                return 0;
            }
        } else {
            e.mem.set_u32(state.wrapping_add(DS_MATCH_AVAILABLE), 1);
            let start = e.mem.u32(state.wrapping_add(DS_STRSTART)).wrapping_add(1);
            e.mem.set_u32(state.wrapping_add(DS_STRSTART), start);
            let ahead = e.mem.u32(state.wrapping_add(DS_LOOKAHEAD)).wrapping_sub(1);
            e.mem.set_u32(state.wrapping_add(DS_LOOKAHEAD), ahead);
        }
    }
    if e.mem.u32(state.wrapping_add(DS_MATCH_AVAILABLE)) != 0 {
        let start = e.mem.u32(state.wrapping_add(DS_STRSTART));
        let window = e.mem.u32(state.wrapping_add(DS_WINDOW));
        let byte = e.mem.u8(window.wrapping_add(start).wrapping_sub(1));
        tally_literal(e, state, byte);
        e.mem.set_u32(state.wrapping_add(DS_MATCH_AVAILABLE), 0);
    }
    let room = flush_block(e, state, flush == 4);
    finish_answer(room, flush)
}

// Typed from 00b48ef0
/// zlib `zlibCompileFlags`: returns the compiled type-size flags (`0x55` for 32-bit x86).
pub fn zlib_compile_flags(_e: &mut Engine) -> u32 {
    0x55
}

// Typed from 00b49000
/// zlib `zError`: looks up the error message pointer at `MESSAGE_TABLE + (2 - error) * 4`.
pub fn z_error(e: &mut Engine, error: i32) -> u32 {
    let idx = 2i32.wrapping_sub(error) as u32;
    e.mem.u32(MESSAGE_TABLE.wrapping_add(idx.wrapping_mul(4)))
}

// ---- Fast inflate & Huffman table builder ----------------------------------

#[inline]
fn fast_pull(e: &Engine, input: &mut u32, hold: &mut u32, bits: &mut u32) {
    *input = input.wrapping_add(1);
    let b = u32::from(e.mem.u8(*input));
    *hold = b.wrapping_shl(*bits).wrapping_add(*hold);
    *bits = bits.wrapping_add(8);
}

#[inline]
fn fast_copy_byte(e: &mut Engine, from: &mut u32, out: &mut u32) {
    *from = from.wrapping_add(1);
    *out = out.wrapping_add(1);
    let b = e.mem.u8(*from);
    e.mem.set_u8(*out, b);
}

fn fast_copy_run(e: &mut Engine, from: &mut u32, out: &mut u32, mut count: u32) {
    loop {
        fast_copy_byte(e, from, out);
        count = count.wrapping_sub(1);
        if count == 0 {
            break;
        }
    }
}

// Typed from 00b49070
/// zlib `inflate_fast`: inner Huffman decoding loop while at least 6 input and 258 output bytes
/// remain.
pub fn inflate_fast(e: &mut Engine, stream: u32, start: u32) {
    let state = e.mem.u32(stream.wrapping_add(STREAM_STATE));
    let mut input = e.mem.u32(stream).wrapping_sub(1);
    let last = input
        .wrapping_add(e.mem.u32(stream.wrapping_add(STREAM_INPUT_LEFT)))
        .wrapping_sub(5);
    let mut out = e
        .mem
        .u32(stream.wrapping_add(STREAM_OUTPUT))
        .wrapping_sub(1);
    let begin =
        out.wrapping_sub(start.wrapping_sub(e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT))));
    let end = out
        .wrapping_add(e.mem.u32(stream.wrapping_add(STREAM_OUTPUT_LEFT)))
        .wrapping_sub(0x101);
    let wsize = e.mem.u32(state.wrapping_add(INF_WSIZE));
    let whave = e.mem.u32(state.wrapping_add(INF_WHAVE));
    let write = e.mem.u32(state.wrapping_add(INF_WRITE));
    let window = e.mem.u32(state.wrapping_add(INF_WINDOW));
    let mut hold = e.mem.u32(state.wrapping_add(INF_HOLD));
    let mut bits = e.mem.u32(state.wrapping_add(INF_BITS));
    let lcode = e.mem.u32(state.wrapping_add(INF_LENCODE));
    let dcode = e.mem.u32(state.wrapping_add(INF_DISTCODE));
    let lmask = 1u32
        .wrapping_shl(e.mem.u32(state.wrapping_add(INF_LENBITS)))
        .wrapping_sub(1);
    let dmask = 1u32
        .wrapping_shl(e.mem.u32(state.wrapping_add(INF_DISTBITS)))
        .wrapping_sub(1);

    'decode: loop {
        if bits < 0xf {
            fast_pull(e, &mut input, &mut hold, &mut bits);
            fast_pull(e, &mut input, &mut hold, &mut bits);
        }
        let mut code = code_at(e, lcode, hold & lmask);
        loop {
            let drop = code_bits(code);
            hold = hold.wrapping_shr(drop);
            bits = bits.wrapping_sub(drop);
            let op = code_op(code);
            if op == 0 {
                out = out.wrapping_add(1);
                e.mem.set_u8(out, low_u8(code_val(code)));
                break;
            }
            if op & 0x10 != 0 {
                let mut len = code_val(code);
                let extra = op & 0xf;
                if extra != 0 {
                    if bits < extra {
                        fast_pull(e, &mut input, &mut hold, &mut bits);
                    }
                    len = (1u32.wrapping_shl(extra).wrapping_sub(1) & hold).wrapping_add(len);
                    hold = hold.wrapping_shr(extra);
                    bits = bits.wrapping_sub(extra);
                }
                if bits < 0xf {
                    fast_pull(e, &mut input, &mut hold, &mut bits);
                    fast_pull(e, &mut input, &mut hold, &mut bits);
                }
                code = code_at(e, dcode, hold & dmask);
                loop {
                    let drop = code_bits(code);
                    hold = hold.wrapping_shr(drop);
                    bits = bits.wrapping_sub(drop);
                    let op = code_op(code);
                    if op & 0x10 != 0 {
                        let mut dist = code_val(code);
                        let extra = op & 0xf;
                        if bits < extra {
                            fast_pull(e, &mut input, &mut hold, &mut bits);
                            if bits < extra {
                                fast_pull(e, &mut input, &mut hold, &mut bits);
                            }
                        }
                        dist = (1u32.wrapping_shl(extra).wrapping_sub(1) & hold).wrapping_add(dist);
                        hold = hold.wrapping_shr(extra);
                        bits = bits.wrapping_sub(extra);
                        let mut copy = out.wrapping_sub(begin);
                        if dist > copy {
                            copy = dist.wrapping_sub(copy);
                            if copy > whave {
                                e.mem.set_u32(
                                    stream.wrapping_add(STREAM_MESSAGE),
                                    MSG_FAST_DIST_TOO_FAR,
                                );
                                e.mem.set_u32(state, MODE_BAD);
                                break 'decode;
                            }
                            let mut from = window.wrapping_sub(1);
                            if write == 0 {
                                from = wsize.wrapping_sub(copy).wrapping_add(from);
                                if copy < len {
                                    len = len.wrapping_sub(copy);
                                    fast_copy_run(e, &mut from, &mut out, copy);
                                    from = out.wrapping_sub(dist);
                                }
                            } else if write < copy {
                                from = wsize
                                    .wrapping_add(write)
                                    .wrapping_sub(copy)
                                    .wrapping_add(from);
                                copy = copy.wrapping_sub(write);
                                if copy < len {
                                    len = len.wrapping_sub(copy);
                                    fast_copy_run(e, &mut from, &mut out, copy);
                                    from = window.wrapping_sub(1);
                                    if write < len {
                                        copy = write;
                                        len = len.wrapping_sub(copy);
                                        fast_copy_run(e, &mut from, &mut out, copy);
                                        from = out.wrapping_sub(dist);
                                    }
                                }
                            } else {
                                from = write.wrapping_sub(copy).wrapping_add(from);
                                if copy < len {
                                    len = len.wrapping_sub(copy);
                                    fast_copy_run(e, &mut from, &mut out, copy);
                                    from = out.wrapping_sub(dist);
                                }
                            }
                            while len > 2 {
                                fast_copy_byte(e, &mut from, &mut out);
                                fast_copy_byte(e, &mut from, &mut out);
                                fast_copy_byte(e, &mut from, &mut out);
                                len = len.wrapping_sub(3);
                            }
                            if len != 0 {
                                fast_copy_byte(e, &mut from, &mut out);
                                if len > 1 {
                                    fast_copy_byte(e, &mut from, &mut out);
                                }
                            }
                        } else {
                            let mut from = out.wrapping_sub(dist);
                            loop {
                                fast_copy_byte(e, &mut from, &mut out);
                                fast_copy_byte(e, &mut from, &mut out);
                                fast_copy_byte(e, &mut from, &mut out);
                                len = len.wrapping_sub(3);
                                if len <= 2 {
                                    break;
                                }
                            }
                            if len != 0 {
                                fast_copy_byte(e, &mut from, &mut out);
                                if len > 1 {
                                    fast_copy_byte(e, &mut from, &mut out);
                                }
                            }
                        }
                        break;
                    }
                    if op & 0x40 == 0 {
                        let idx = (1u32.wrapping_shl(op).wrapping_sub(1) & hold)
                            .wrapping_add(code_val(code));
                        code = code_at(e, dcode, idx);
                        continue;
                    }
                    e.mem
                        .set_u32(stream.wrapping_add(STREAM_MESSAGE), MSG_FAST_DIST_CODE);
                    e.mem.set_u32(state, MODE_BAD);
                    break 'decode;
                }
                break;
            }
            if op & 0x40 == 0 {
                let idx =
                    (1u32.wrapping_shl(op).wrapping_sub(1) & hold).wrapping_add(code_val(code));
                code = code_at(e, lcode, idx);
                continue;
            }
            if op & 0x20 != 0 {
                e.mem.set_u32(state, MODE_BLOCK_START);
            } else {
                e.mem
                    .set_u32(stream.wrapping_add(STREAM_MESSAGE), MSG_FAST_LITLEN_CODE);
                e.mem.set_u32(state, MODE_BAD);
            }
            break 'decode;
        }
        if input >= last || out >= end {
            break;
        }
    }

    let unused = bits >> 3;
    input = input.wrapping_sub(unused);
    bits = bits.wrapping_sub(unused << 3);
    hold &= 1u32.wrapping_shl(bits).wrapping_sub(1);
    e.mem.set_u32(stream, input.wrapping_add(1));
    e.mem
        .set_u32(stream.wrapping_add(STREAM_OUTPUT), out.wrapping_add(1));
    let in_left = if input < last {
        last.wrapping_sub(input).wrapping_add(5)
    } else {
        5u32.wrapping_sub(input.wrapping_sub(last))
    };
    e.mem
        .set_u32(stream.wrapping_add(STREAM_INPUT_LEFT), in_left);
    let out_left = if out < end {
        end.wrapping_sub(out).wrapping_add(0x101)
    } else {
        0x101u32.wrapping_sub(out.wrapping_sub(end))
    };
    e.mem
        .set_u32(stream.wrapping_add(STREAM_OUTPUT_LEFT), out_left);
    e.mem.set_u32(state.wrapping_add(INF_HOLD), hold);
    e.mem.set_u32(state.wrapping_add(INF_BITS), bits);
}

#[inline]
fn pack_code_entry(op: u8, bits: u8, val: u16) -> u32 {
    u32::from(op) | (u32::from(bits) << 8) | (u32::from(val) << 16)
}

// Typed from 00b497d0
/// zlib `inflate_table`: builds a two-level canonical Huffman decoding table for code-lengths (0),
/// literal/lengths (1), or distances (2).
pub fn inflate_table(
    e: &mut Engine,
    kind: u32,
    lens: u32,
    codes: u32,
    table: u32,
    bits: u32,
    work: u32,
) -> i32 {
    e.with_stack(0x94, |e, frame| {
        let count = frame.addr().wrapping_add(0x70);
        let offs = frame.addr().wrapping_add(0x1c);
        for i in 0..=0xfu32 {
            e.mem.set_u16(half_at(count, i), 0);
        }
        for sym in 0..codes {
            let len = u32::from(e.mem.u16(half_at(lens, sym)));
            let c = e.mem.u16(half_at(count, len)).wrapping_add(1);
            e.mem.set_u16(half_at(count, len), c);
        }
        let mut root = e.mem.u32(bits);
        let mut max = 0xfu32;
        while max >= 1 {
            if e.mem.u16(half_at(count, max)) != 0 {
                break;
            }
            max -= 1;
        }
        if root > max {
            root = max;
        }
        if max == 0 {
            return -1;
        }
        let mut min = 1u32;
        while min <= 0xf {
            if e.mem.u16(half_at(count, min)) != 0 {
                break;
            }
            min += 1;
        }
        if root < min {
            root = min;
        }
        let mut left = 1i32;
        for len in 1..=0xfu32 {
            left <<= 1;
            left = left.wrapping_sub(i32::from(e.mem.u16(half_at(count, len))));
            if left < 0 {
                return -1;
            }
        }
        if left > 0
            && (kind == 0 || codes.wrapping_sub(u32::from(e.mem.u16(half_at(count, 0)))) != 1)
        {
            return -1;
        }
        e.mem.set_u16(half_at(offs, 1), 0);
        for len in 1..0xfu32 {
            let next = e
                .mem
                .u16(half_at(offs, len))
                .wrapping_add(e.mem.u16(half_at(count, len)));
            e.mem.set_u16(half_at(offs, len + 1), next);
        }
        for sym in 0..codes {
            let len = u32::from(e.mem.u16(half_at(lens, sym)));
            if len != 0 {
                let slot = u32::from(e.mem.u16(half_at(offs, len)));
                e.mem.set_u16(half_at(work, slot), low_u16(sym));
                let moved = e.mem.u16(half_at(offs, len)).wrapping_add(1);
                e.mem.set_u16(half_at(offs, len), moved);
            }
        }
        let (base, extra, end): (u32, u32, i32) = match kind {
            0 => (work, work, 0x13),
            1 => (LENGTH_BASE - 0x202, LENGTH_EXTRA - 0x202, 0x100),
            _ => (DISTANCE_BASE, DISTANCE_EXTRA, -1),
        };
        let mut huff = 0u32;
        let mut sym = 0u32;
        let mut len = min;
        let mut next = e.mem.u32(table);
        let mut curr = root;
        let mut drop = 0u32;
        let mut low = u32::MAX;
        let mut used = 1u32.wrapping_shl(root);
        let mask = used.wrapping_sub(1);
        if kind == 1 && used >= 0x506 {
            return 1;
        }
        loop {
            let entry_bits = low_u8(len.wrapping_sub(drop));
            let sorted = e.mem.u16(half_at(work, sym));
            let (op, val) = if i32::from(sorted) < end {
                (0u8, sorted)
            } else if i32::from(sorted) > end {
                (
                    e.mem.u8(half_at(extra, u32::from(sorted))),
                    e.mem.u16(half_at(base, u32::from(sorted))),
                )
            } else {
                (0x60u8, 0u16)
            };
            let entry = pack_code_entry(op, entry_bits, val);
            let incr = 1u32.wrapping_shl(len.wrapping_sub(drop));
            let mut fill = 1u32.wrapping_shl(curr);
            loop {
                fill = fill.wrapping_sub(incr);
                let at = huff.wrapping_shr(drop).wrapping_add(fill);
                e.mem.set_u32(next.wrapping_add(at.wrapping_mul(4)), entry);
                if fill == 0 {
                    break;
                }
            }
            let mut incr = 1u32.wrapping_shl(len.wrapping_sub(1));
            while huff & incr != 0 {
                incr >>= 1;
            }
            if incr != 0 {
                huff = (incr.wrapping_sub(1) & huff).wrapping_add(incr);
            } else {
                huff = 0;
            }
            sym = sym.wrapping_add(1);
            let rem = e.mem.u16(half_at(count, len)).wrapping_sub(1);
            e.mem.set_u16(half_at(count, len), rem);
            if rem == 0 {
                if len == max {
                    break;
                }
                let sorted = u32::from(e.mem.u16(half_at(work, sym)));
                len = u32::from(e.mem.u16(half_at(lens, sorted)));
            }
            if len > root && (huff & mask) != low {
                if drop == 0 {
                    drop = root;
                }
                next = next.wrapping_add(1u32.wrapping_shl(curr).wrapping_mul(4));
                curr = len.wrapping_sub(drop);
                let mut left = 1i32.wrapping_shl(curr);
                while curr.wrapping_add(drop) < max {
                    let counted = e.mem.u16(half_at(count, curr.wrapping_add(drop)));
                    left = left.wrapping_sub(i32::from(counted));
                    if left <= 0 {
                        break;
                    }
                    curr = curr.wrapping_add(1);
                    left = left.wrapping_shl(1);
                }
                used = used.wrapping_add(1u32.wrapping_shl(curr));
                if kind == 1 && used >= 0x506 {
                    return 1;
                }
                low = huff & mask;
                let root_table = e.mem.u32(table);
                e.mem
                    .set_u8(root_table.wrapping_add(low.wrapping_mul(4)), low_u8(curr));
                let root_table = e.mem.u32(table);
                e.mem.set_u8(
                    root_table.wrapping_add(low.wrapping_mul(4)).wrapping_add(1),
                    low_u8(root),
                );
                let off = (next.wrapping_sub(e.mem.u32(table)) as i32) >> 2;
                let root_table = e.mem.u32(table);
                e.mem.set_u16(
                    root_table.wrapping_add(low.wrapping_mul(4)).wrapping_add(2),
                    low_u16(off as u32),
                );
            }
        }
        let mut entry_bits = low_u8(len.wrapping_sub(drop));
        while huff != 0 {
            if drop != 0 && (huff & mask) != low {
                drop = 0;
                len = root;
                next = e.mem.u32(table);
                entry_bits = low_u8(len);
            }
            let entry = pack_code_entry(0x40, entry_bits, 0);
            let at = huff.wrapping_shr(drop);
            e.mem.set_u32(next.wrapping_add(at.wrapping_mul(4)), entry);
            let mut incr = 1u32.wrapping_shl(len.wrapping_sub(1));
            while huff & incr != 0 {
                incr >>= 1;
            }
            if incr != 0 {
                huff = (incr.wrapping_sub(1) & huff).wrapping_add(incr);
            } else {
                huff = 0;
            }
        }
        let moved = e.mem.u32(table).wrapping_add(used.wrapping_mul(4));
        e.mem.set_u32(table, moved);
        e.mem.set_u32(bits, root);
        0
    })
}

// ---- Adler-32 and CRC-32 ---------------------------------------------------

// Typed from 00b49e20
/// zlib `adler32`: returns `1` for a null buffer, otherwise accumulates the Adler-32 checksum in
/// 0x15b0-byte blocks modulo `65521`.
pub fn adler32(e: &mut Engine, checksum: u32, buffer: u32, mut length: u32) -> u32 {
    let mut low = checksum & 0xffff;
    let mut high = (checksum >> 16) & 0xffff;
    if buffer == 0 {
        return 1;
    }
    let mut at = buffer;
    while length != 0 {
        let mut block = length.min(0x15b0);
        length -= block;
        while (block as i32) >= 0x10 {
            for i in 0..0x10u32 {
                low = low.wrapping_add(u32::from(e.mem.u8(at.wrapping_add(i))));
                high = high.wrapping_add(low);
            }
            at = at.wrapping_add(0x10);
            block -= 0x10;
        }
        while block != 0 {
            low = low.wrapping_add(u32::from(e.mem.u8(at)));
            at = at.wrapping_add(1);
            high = high.wrapping_add(low);
            block -= 1;
        }
        low %= 0xfff1;
        high %= 0xfff1;
    }
    (high << 16) | low
}

#[inline]
fn crc_word(e: &Engine, table: u32, idx: u32) -> u32 {
    e.mem.u32(table.wrapping_add(idx.wrapping_mul(4)))
}

#[inline]
fn crc_byte_step(e: &Engine, crc: u32, at: u32) -> u32 {
    let idx = (u32::from(e.mem.u8(at)) ^ crc) & 0xff;
    (crc >> 8) ^ crc_word(e, CRC_TABLE_0, idx)
}

#[inline]
fn crc_word_step(e: &Engine, crc: u32) -> u32 {
    let mut next = crc_word(e, CRC_TABLE_3, crc & 0xff);
    next ^= crc_word(e, CRC_TABLE_2, (crc >> 8) & 0xff);
    next ^= crc_word(e, CRC_TABLE_1, (crc >> 16) & 0xff);
    next ^ crc_word(e, CRC_TABLE_0, crc >> 24)
}

// Typed from 00b4a070
/// zlib `crc32`: returns `0` for a null buffer, otherwise dispatches to little-endian slicing-by-4
/// (`00b4a270`).
pub fn crc32(e: &mut Engine, crc: u32, buffer: u32, length: u32) -> u32 {
    if buffer == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00b4_a270, crc32_little(e, crc, buffer, length))
}

// Typed from 00b4a270
/// zlib `crc32_little`: computes CRC-32 using four 256-entry lookup tables (`010a6550..010a7150`).
pub fn crc32_little(e: &mut Engine, crc: u32, mut buffer: u32, mut length: u32) -> u32 {
    let mut crc = !crc;
    while length != 0 && buffer & 3 != 0 {
        crc = crc_byte_step(e, crc, buffer);
        buffer = buffer.wrapping_add(1);
        length -= 1;
    }
    let mut at = buffer;
    while length >= 0x20 {
        for _ in 0..8 {
            crc ^= e.mem.u32(at);
            at = at.wrapping_add(4);
            crc = crc_word_step(e, crc);
        }
        length -= 0x20;
    }
    while length >= 4 {
        crc ^= e.mem.u32(at);
        at = at.wrapping_add(4);
        crc = crc_word_step(e, crc);
        length -= 4;
    }
    let mut tail = at;
    while length != 0 {
        crc = crc_byte_step(e, crc, tail);
        tail = tail.wrapping_add(1);
        length -= 1;
    }
    !crc
}

#[inline]
fn crc_swapped_byte_step(e: &Engine, crc: u32, at: u32) -> u32 {
    let idx = (crc >> 24) ^ u32::from(e.mem.u8(at));
    (crc << 8) ^ crc_word(e, CRC_SWAPPED_0, idx)
}

#[inline]
fn crc_swapped_word_step(e: &Engine, crc: u32) -> u32 {
    let mut next = crc_word(e, CRC_SWAPPED_0, crc & 0xff);
    next ^= crc_word(e, CRC_SWAPPED_1, (crc >> 8) & 0xff);
    next ^= crc_word(e, CRC_SWAPPED_2, (crc >> 16) & 0xff);
    next ^ crc_word(e, CRC_SWAPPED_3, crc >> 24)
}

// Typed from 00b4a670
/// zlib `crc32_big`: big-endian slicing-by-4 CRC-32 using byte-reversed tables
/// (`010a7550..010a8150`).
pub fn crc32_big(e: &mut Engine, crc: u32, mut buffer: u32, mut length: u32) -> u32 {
    let mut crc = !crc.swap_bytes();
    while length != 0 && buffer & 3 != 0 {
        crc = crc_swapped_byte_step(e, crc, buffer);
        buffer = buffer.wrapping_add(1);
        length -= 1;
    }
    let mut at = buffer.wrapping_sub(4);
    while length >= 0x20 {
        for _ in 0..8 {
            at = at.wrapping_add(4);
            crc ^= e.mem.u32(at);
            crc = crc_swapped_word_step(e, crc);
        }
        length -= 0x20;
    }
    while length >= 4 {
        at = at.wrapping_add(4);
        crc ^= e.mem.u32(at);
        crc = crc_swapped_word_step(e, crc);
        length -= 4;
    }
    let mut tail = at.wrapping_add(4);
    while length != 0 {
        crc = crc_swapped_byte_step(e, crc, tail);
        tail = tail.wrapping_add(1);
        length -= 1;
    }
    (!crc).swap_bytes()
}

// ---- Deflate Huffman trees -------------------------------------------------

fn send_bits(e: &mut Engine, state: u32, value: u32, length: i32) {
    write_bits(e, state, length, |_| value);
}

// The count is tested before fetching a tree code, then loaded again for the shift.
fn write_bits(e: &mut Engine, state: u32, length: i32, read_value: impl FnOnce(&Engine) -> u32) {
    let overflow = e.mem.i32(state.wrapping_add(DS_BI_VALID)) > 16i32.wrapping_sub(length);
    let value = read_value(e);
    let held = e.mem.i32(state.wrapping_add(DS_BI_VALID));
    if overflow {
        let buf =
            u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF))) | value.wrapping_shl(held as u32);
        e.mem.set_u16(state.wrapping_add(DS_BI_BUF), low_u16(buf));
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf & 0xff);
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf >> 8);
        let shift = 16i32.wrapping_sub(e.mem.i32(state.wrapping_add(DS_BI_VALID))) as u32;
        let rest = (value & 0xffff).wrapping_shr(shift);
        e.mem.set_u16(state.wrapping_add(DS_BI_BUF), low_u16(rest));
        let held = e.mem.i32(state.wrapping_add(DS_BI_VALID));
        e.mem.set_i32(
            state.wrapping_add(DS_BI_VALID),
            length.wrapping_add(held).wrapping_sub(16),
        );
    } else {
        let buf =
            u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF))) | value.wrapping_shl(held as u32);
        e.mem.set_u16(state.wrapping_add(DS_BI_BUF), low_u16(buf));
        let held = e.mem.i32(state.wrapping_add(DS_BI_VALID));
        e.mem
            .set_i32(state.wrapping_add(DS_BI_VALID), held.wrapping_add(length));
    }
}

fn send_code(e: &mut Engine, state: u32, tree: u32, code: u32) {
    let entry = tree.wrapping_add(code.wrapping_mul(4));
    let len = i32::from(e.mem.u16(entry.wrapping_add(2)));
    write_bits(e, state, len, |e| u32::from(e.mem.u16(entry)));
}

#[inline]
fn heap_at(e: &Engine, state: u32, index: i32) -> i32 {
    e.mem.i32(
        state
            .wrapping_add(DS_HEAP)
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}

#[inline]
fn set_heap_at(e: &mut Engine, state: u32, index: i32, value: i32) {
    e.mem.set_i32(
        state
            .wrapping_add(DS_HEAP)
            .wrapping_add((index as u32).wrapping_mul(4)),
        value,
    );
}

#[inline]
fn tree_freq(e: &Engine, tree: u32, node: i32) -> u32 {
    u32::from(e.mem.u16(tree.wrapping_add((node as u32).wrapping_mul(4))))
}

#[inline]
fn node_depth(e: &Engine, state: u32, node: i32) -> u32 {
    u32::from(
        e.mem
            .u8(state.wrapping_add(DS_DEPTH).wrapping_add(node as u32)),
    )
}

#[inline]
fn smaller(e: &Engine, state: u32, tree: u32, n: impl Fn() -> i32, m: impl Fn() -> i32) -> bool {
    tree_freq(e, tree, n()) < tree_freq(e, tree, m())
        || (tree_freq(e, tree, n()) == tree_freq(e, tree, m())
            && node_depth(e, state, n()) <= node_depth(e, state, m()))
}

#[inline]
fn run_limits(cur: u32, next: u32) -> (i32, i32) {
    if next == 0 {
        (0x8a, 3)
    } else if cur == next {
        (6, 3)
    } else {
        (7, 4)
    }
}

// Typed from 00b4ab70
/// zlib `tr_static_init`: no-op because static Huffman tables are compiled into `.rdata`.
pub fn tr_static_init(_e: &mut Engine) {}

// Typed from 00b4ab80
/// zlib `init_block`: zeroes literal/length, distance, and bit-length frequencies, sets EOB
/// frequency to 1, and clears block counters.
pub fn init_block(e: &mut Engine, state: u32) {
    for (tree, count) in [
        (DS_DYN_LTREE, 0x11eu32),
        (DS_DYN_DTREE, 0x1e),
        (DS_BL_TREE, 0x13),
    ] {
        for code in 0..count {
            e.mem
                .set_u16(state.wrapping_add(tree).wrapping_add(code * 4), 0);
        }
    }
    e.mem
        .set_u16(state.wrapping_add(DS_DYN_LTREE).wrapping_add(0x100 * 4), 1);
    e.mem.set_u32(state.wrapping_add(DS_STATIC_LEN), 0);
    e.mem.set_u32(state.wrapping_add(DS_OPT_LEN), 0);
    e.mem.set_u32(state.wrapping_add(DS_MATCHES), 0);
    e.mem.set_u32(state.wrapping_add(DS_LAST_LIT), 0);
}

// Typed from 00b4b250
/// zlib `_tr_flush_block`: chooses stored, static, or dynamic Huffman encoding for the current
/// block, emits it, resets block statistics, and winds up the bit buffer on the last block.
pub fn tr_flush_block(e: &mut Engine, state: u32, buf: u32, stored_len: u32, eof: u32) {
    let mut max_blindex = 0i32;
    let (opt_lenb, static_lenb);
    if e.mem.i32(state.wrapping_add(DS_LEVEL)) > 0 {
        if e.mem.u8(state.wrapping_add(DS_DATA_TYPE)) == 2 {
            typed_call!(FAMILY, 0x00b4_da00, set_data_type(e, state));
        }
        typed_call!(
            FAMILY,
            0x00b4_b600,
            build_tree(e, state, state.wrapping_add(DS_L_DESC))
        );
        typed_call!(
            FAMILY,
            0x00b4_b600,
            build_tree(e, state, state.wrapping_add(DS_D_DESC))
        );
        max_blindex = typed_call!(FAMILY, 0x00b4_bf10, build_bl_tree(e, state));
        let mut best = e.mem.u32(state.wrapping_add(DS_OPT_LEN)).wrapping_add(0xa) >> 3;
        let stat = e
            .mem
            .u32(state.wrapping_add(DS_STATIC_LEN))
            .wrapping_add(0xa)
            >> 3;
        if stat <= best {
            best = stat;
        }
        opt_lenb = best;
        static_lenb = stat;
    } else {
        static_lenb = stored_len.wrapping_add(5);
        opt_lenb = static_lenb;
    }
    if stored_len.wrapping_add(4) <= opt_lenb && buf != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_ac50,
            crate::dispatch::runtime_objects::update_argument_3(e, state, buf, stored_len, eof)
        );
    } else if static_lenb == opt_lenb {
        send_bits(e, state, eof.wrapping_add(2), 3);
        typed_call!(
            FAMILY,
            0x00b4_d210,
            compress_block(e, state, STATIC_LTREE, STATIC_DTREE)
        );
    } else {
        send_bits(e, state, eof.wrapping_add(4), 3);
        let lcodes = e
            .mem
            .i32(state.wrapping_add(DS_L_DESC).wrapping_add(4))
            .wrapping_add(1);
        let dcodes = e
            .mem
            .i32(state.wrapping_add(DS_D_DESC).wrapping_add(4))
            .wrapping_add(1);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_c170,
            crate::dispatch::object_callbacks::update_step(
                e,
                state,
                lcodes,
                dcodes,
                max_blindex.wrapping_add(1)
            )
        );
        typed_call!(
            FAMILY,
            0x00b4_d210,
            compress_block(
                e,
                state,
                state.wrapping_add(DS_DYN_LTREE),
                state.wrapping_add(DS_DYN_DTREE)
            )
        );
    }
    typed_call!(FAMILY, 0x00b4_ab80, init_block(e, state));
    if eof != 0 {
        typed_call!(FAMILY, 0x00b4_dbe0, bi_windup(e, state));
    }
}

// Typed from 00b4b600
/// zlib `build_tree`: constructs a Huffman tree in `desc` via the min-heap, computes length-limited
/// bit lengths (`00b4bb30`), and assigns reversed canonical codes (`00b4be40`).
pub fn build_tree(e: &mut Engine, state: u32, desc: u32) {
    let tree = e.mem.u32(desc);
    let stree = e.mem.u32(e.mem.u32(desc.wrapping_add(8)));
    let elems = e.mem.i32(e.mem.u32(desc.wrapping_add(8)).wrapping_add(0xc));
    let mut max_code = -1i32;
    e.mem.set_i32(state.wrapping_add(DS_HEAP_LEN), 0);
    e.mem.set_i32(state.wrapping_add(DS_HEAP_MAX), HEAP_SIZE);
    for n in 0..elems {
        if tree_freq(e, tree, n) != 0 {
            max_code = n;
            let len = e.mem.i32(state.wrapping_add(DS_HEAP_LEN)).wrapping_add(1);
            e.mem.set_i32(state.wrapping_add(DS_HEAP_LEN), len);
            let len = e.mem.i32(state.wrapping_add(DS_HEAP_LEN));
            set_heap_at(e, state, len, max_code);
            e.mem
                .set_u8(state.wrapping_add(DS_DEPTH).wrapping_add(n as u32), 0);
        } else {
            e.mem.set_u16(
                tree.wrapping_add((n as u32).wrapping_mul(4))
                    .wrapping_add(2),
                0,
            );
        }
    }
    while e.mem.i32(state.wrapping_add(DS_HEAP_LEN)) < 2 {
        let node = if max_code < 2 {
            max_code += 1;
            max_code
        } else {
            0
        };
        let len = e.mem.i32(state.wrapping_add(DS_HEAP_LEN)).wrapping_add(1);
        e.mem.set_i32(state.wrapping_add(DS_HEAP_LEN), len);
        let len = e.mem.i32(state.wrapping_add(DS_HEAP_LEN));
        set_heap_at(e, state, len, node);
        e.mem
            .set_u16(tree.wrapping_add((node as u32).wrapping_mul(4)), 1);
        e.mem
            .set_u8(state.wrapping_add(DS_DEPTH).wrapping_add(node as u32), 0);
        let opt = e.mem.u32(state.wrapping_add(DS_OPT_LEN)).wrapping_sub(1);
        e.mem.set_u32(state.wrapping_add(DS_OPT_LEN), opt);
        if stree != 0 {
            let slen = u32::from(
                e.mem.u16(
                    stree
                        .wrapping_add((node as u32).wrapping_mul(4))
                        .wrapping_add(2),
                ),
            );
            let val = e
                .mem
                .u32(state.wrapping_add(DS_STATIC_LEN))
                .wrapping_sub(slen);
            e.mem.set_u32(state.wrapping_add(DS_STATIC_LEN), val);
        }
    }
    e.mem.set_i32(desc.wrapping_add(4), max_code);
    let mut n = e.mem.i32(state.wrapping_add(DS_HEAP_LEN)) / 2;
    while n >= 1 {
        typed_call!(FAMILY, 0x00b4_b9a0, pqdownheap(e, state, tree, n));
        n -= 1;
    }
    let mut node = elems;
    loop {
        let n = heap_at(e, state, 1);
        let last = heap_at(e, state, e.mem.i32(state.wrapping_add(DS_HEAP_LEN)));
        set_heap_at(e, state, 1, last);
        let len = e.mem.i32(state.wrapping_add(DS_HEAP_LEN)).wrapping_sub(1);
        e.mem.set_i32(state.wrapping_add(DS_HEAP_LEN), len);
        typed_call!(FAMILY, 0x00b4_b9a0, pqdownheap(e, state, tree, 1));
        let m = heap_at(e, state, 1);
        let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX)).wrapping_sub(1);
        e.mem.set_i32(state.wrapping_add(DS_HEAP_MAX), top);
        let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX));
        set_heap_at(e, state, top, n);
        let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX)).wrapping_sub(1);
        e.mem.set_i32(state.wrapping_add(DS_HEAP_MAX), top);
        let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX));
        set_heap_at(e, state, top, m);
        let sum = tree_freq(e, tree, n).wrapping_add(tree_freq(e, tree, m));
        e.mem.set_u16(
            tree.wrapping_add((node as u32).wrapping_mul(4)),
            low_u16(sum),
        );
        let dn = node_depth(e, state, n);
        let dm = node_depth(e, state, m);
        let deeper = node_depth(e, state, if dn >= dm { n } else { m });
        e.mem.set_u8(
            state.wrapping_add(DS_DEPTH).wrapping_add(node as u32),
            low_u8(deeper.wrapping_add(1)),
        );
        for child in [m, n] {
            e.mem.set_u16(
                tree.wrapping_add((child as u32).wrapping_mul(4))
                    .wrapping_add(2),
                low_u16(node as u32),
            );
        }
        set_heap_at(e, state, 1, node);
        node += 1;
        typed_call!(FAMILY, 0x00b4_b9a0, pqdownheap(e, state, tree, 1));
        if e.mem.i32(state.wrapping_add(DS_HEAP_LEN)) < 2 {
            break;
        }
    }
    let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX)).wrapping_sub(1);
    e.mem.set_i32(state.wrapping_add(DS_HEAP_MAX), top);
    let top = e.mem.i32(state.wrapping_add(DS_HEAP_MAX));
    let root = heap_at(e, state, 1);
    set_heap_at(e, state, top, root);
    typed_call!(FAMILY, 0x00b4_bb30, gen_bitlen(e, state, desc));
    typed_call!(
        FAMILY,
        0x00b4_be40,
        gen_codes(e, tree, max_code, state.wrapping_add(DS_BL_COUNT))
    );
}

// Typed from 00b4b9a0
/// zlib `pqdownheap`: restores the min-heap invariant starting from index `k`.
pub fn pqdownheap(e: &mut Engine, state: u32, tree: u32, mut k: i32) {
    let v = heap_at(e, state, k);
    let mut j = k.wrapping_shl(1);
    while j <= e.mem.i32(state.wrapping_add(DS_HEAP_LEN)) {
        if j < e.mem.i32(state.wrapping_add(DS_HEAP_LEN))
            && smaller(
                e,
                state,
                tree,
                || heap_at(e, state, j + 1),
                || heap_at(e, state, j),
            )
        {
            j += 1;
        }
        if smaller(e, state, tree, || v, || heap_at(e, state, j)) {
            break;
        }
        let child = heap_at(e, state, j);
        set_heap_at(e, state, k, child);
        k = j;
        j = j.wrapping_shl(1);
    }
    set_heap_at(e, state, k, v);
}

// Typed from 00b4bb30
/// zlib `gen_bitlen`: computes optimal bit lengths for `desc`, enforcing the maximum code length
/// and accumulating `opt_len` and `static_len`.
pub fn gen_bitlen(e: &mut Engine, state: u32, desc: u32) {
    let tree = e.mem.u32(desc);
    let max_code = e.mem.i32(desc.wrapping_add(4));
    let stree = e.mem.u32(e.mem.u32(desc.wrapping_add(8)));
    let extra = e.mem.u32(e.mem.u32(desc.wrapping_add(8)).wrapping_add(4));
    let base = e.mem.i32(e.mem.u32(desc.wrapping_add(8)).wrapping_add(8));
    let max_length = e
        .mem
        .i32(e.mem.u32(desc.wrapping_add(8)).wrapping_add(0x10));
    let len_of = |e: &Engine, node: u32| {
        u32::from(
            e.mem
                .u16(tree.wrapping_add(node.wrapping_mul(4)).wrapping_add(2)),
        )
    };
    let count_at = |bits: i32| {
        state
            .wrapping_add(DS_BL_COUNT)
            .wrapping_add((bits as u32).wrapping_mul(2))
    };
    let mut overflow = 0i32;
    for bits in 0..=0xfi32 {
        e.mem.set_u16(count_at(bits), 0);
    }
    let root = heap_at(e, state, e.mem.i32(state.wrapping_add(DS_HEAP_MAX))) as u32;
    e.mem
        .set_u16(tree.wrapping_add(root.wrapping_mul(4)).wrapping_add(2), 0);
    let mut h = e.mem.i32(state.wrapping_add(DS_HEAP_MAX)).wrapping_add(1);
    while h < HEAP_SIZE {
        let n = heap_at(e, state, h) as u32;
        let parent = len_of(e, n);
        let mut bits = len_of(e, parent) as i32 + 1;
        if bits > max_length {
            bits = max_length;
            overflow += 1;
        }
        e.mem.set_u16(
            tree.wrapping_add(n.wrapping_mul(4)).wrapping_add(2),
            low_u16(bits as u32),
        );
        if (n as i32) <= max_code {
            let c = e.mem.u16(count_at(bits)).wrapping_add(1);
            e.mem.set_u16(count_at(bits), c);
            let mut xbits = 0i32;
            if (n as i32) >= base {
                xbits = e.mem.i32(
                    extra.wrapping_add(((n as i32).wrapping_sub(base) as u32).wrapping_mul(4)),
                );
            }
            let f = tree_freq(e, tree, n as i32);
            let opt = f
                .wrapping_mul(bits.wrapping_add(xbits) as u32)
                .wrapping_add(e.mem.u32(state.wrapping_add(DS_OPT_LEN)));
            e.mem.set_u32(state.wrapping_add(DS_OPT_LEN), opt);
            if stree != 0 {
                let slen = u32::from(
                    e.mem
                        .u16(stree.wrapping_add(n.wrapping_mul(4)).wrapping_add(2)),
                );
                let val = f
                    .wrapping_mul(slen.wrapping_add(xbits as u32))
                    .wrapping_add(e.mem.u32(state.wrapping_add(DS_STATIC_LEN)));
                e.mem.set_u32(state.wrapping_add(DS_STATIC_LEN), val);
            }
        }
        h += 1;
    }
    if overflow == 0 {
        return;
    }
    loop {
        let mut bits = max_length - 1;
        while e.mem.u16(count_at(bits)) == 0 {
            bits -= 1;
        }
        let c = e.mem.u16(count_at(bits)).wrapping_sub(1);
        e.mem.set_u16(count_at(bits), c);
        let c = e.mem.u16(count_at(bits + 1)).wrapping_add(2);
        e.mem.set_u16(count_at(bits + 1), c);
        let c = e.mem.u16(count_at(max_length)).wrapping_sub(1);
        e.mem.set_u16(count_at(max_length), c);
        overflow -= 2;
        if overflow <= 0 {
            break;
        }
    }
    let mut bits = max_length;
    while bits != 0 {
        let mut n = u32::from(e.mem.u16(count_at(bits)));
        while n != 0 {
            h -= 1;
            let m = heap_at(e, state, h);
            if m > max_code {
                continue;
            }
            let len = len_of(e, m as u32);
            if len != bits as u32 {
                let opt = (bits as u32)
                    .wrapping_sub(len)
                    .wrapping_mul(tree_freq(e, tree, m))
                    .wrapping_add(e.mem.u32(state.wrapping_add(DS_OPT_LEN)));
                e.mem.set_u32(state.wrapping_add(DS_OPT_LEN), opt);
                e.mem.set_u16(
                    tree.wrapping_add((m as u32).wrapping_mul(4))
                        .wrapping_add(2),
                    low_u16(bits as u32),
                );
            }
            n -= 1;
        }
        bits -= 1;
    }
}

// Typed from 00b4be40
/// zlib `gen_codes`: assigns bit-reversed canonical Huffman codes to entries `0..=max_code` in
/// `tree` using bit-length counts at `bl_count`.
pub fn gen_codes(e: &mut Engine, tree: u32, max_code: i32, bl_count: u32) {
    e.with_stack(0x20, |e, next_code| {
        let next = next_code.addr();
        let mut code = 0u16;
        for bits in 1..=0xfu32 {
            let cnt = e.mem.u16(bl_count.wrapping_add(bits * 2).wrapping_sub(2));
            code = code.wrapping_add(cnt).wrapping_shl(1);
            e.mem.set_u16(next.wrapping_add(bits * 2), code);
        }
        let mut n = 0i32;
        while n <= max_code {
            let entry = tree.wrapping_add((n as u32).wrapping_mul(4));
            let len = u32::from(e.mem.u16(entry.wrapping_add(2)));
            if len != 0 {
                let slot = next.wrapping_add(len.wrapping_mul(2));
                let val = u32::from(e.mem.u16(slot));
                let adv = e.mem.u16(slot).wrapping_add(1);
                e.mem.set_u16(slot, adv);
                let rev = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b4_dab0,
                    crate::dispatch::runtime_objects::reverse_code_bits(e, val, len as i32)
                );
                e.mem.set_u16(entry, low_u16(rev));
            }
            n += 1;
        }
    });
}

// Typed from 00b4bf10
/// zlib `build_bl_tree`: scans both dynamic trees, builds the bit-length Huffman tree, and returns
/// the last non-zero index in transmit order (`>= 3`).
pub fn build_bl_tree(e: &mut Engine, state: u32) -> i32 {
    let lmax = e.mem.i32(state.wrapping_add(DS_L_DESC).wrapping_add(4));
    typed_call!(
        FAMILY,
        0x00b4_bfd0,
        scan_tree(e, state, state.wrapping_add(DS_DYN_LTREE), lmax)
    );
    let dmax = e.mem.i32(state.wrapping_add(DS_D_DESC).wrapping_add(4));
    typed_call!(
        FAMILY,
        0x00b4_bfd0,
        scan_tree(e, state, state.wrapping_add(DS_DYN_DTREE), dmax)
    );
    typed_call!(
        FAMILY,
        0x00b4_b600,
        build_tree(e, state, state.wrapping_add(DS_BL_DESC))
    );
    let mut idx = 0x12i32;
    while idx >= 3 {
        let code = u32::from(e.mem.u8(BIT_LENGTH_ORDER.wrapping_add(idx as u32)));
        if e.mem.u16(
            state
                .wrapping_add(DS_BL_TREE)
                .wrapping_add(2)
                .wrapping_add(code * 4),
        ) != 0
        {
            break;
        }
        idx -= 1;
    }
    let opt = (idx.wrapping_add(1).wrapping_mul(3) as u32)
        .wrapping_add(e.mem.u32(state.wrapping_add(DS_OPT_LEN)))
        .wrapping_add(0xe);
    e.mem.set_u32(state.wrapping_add(DS_OPT_LEN), opt);
    idx
}

// Typed from 00b4bfd0
/// zlib `scan_tree`: tallies bit-length symbol frequencies (including RLE codes 16-18) for `tree`.
pub fn scan_tree(e: &mut Engine, state: u32, tree: u32, max_code: i32) {
    let len_at = |e: &Engine, n: i32| {
        u32::from(
            e.mem.u16(
                tree.wrapping_add((n as u32).wrapping_mul(4))
                    .wrapping_add(2),
            ),
        )
    };
    let bl_freq = |code: u32| state.wrapping_add(DS_BL_TREE).wrapping_add(code * 4);
    let mut prevlen = u32::MAX;
    let first = len_at(e, 0);
    let mut count = 0i32;
    let (mut max_count, mut min_count) = (7i32, 4i32);
    if first == 0 {
        max_count = 0x8a;
        min_count = 3;
    }
    e.mem.set_u16(
        tree.wrapping_add((max_code as u32).wrapping_mul(4))
            .wrapping_add(6),
        0xffff,
    );
    let mut curlen = first;
    let mut n = 0i32;
    while n <= max_code {
        let nextlen = len_at(e, n + 1);
        count += 1;
        if count < max_count && curlen == nextlen {
            curlen = nextlen;
            n += 1;
            continue;
        }
        if count < min_count {
            let v = e
                .mem
                .u16(bl_freq(curlen))
                .wrapping_add(low_u16(count as u32));
            e.mem.set_u16(bl_freq(curlen), v);
        } else if curlen != 0 {
            if curlen != prevlen {
                let v = e.mem.u16(bl_freq(curlen)).wrapping_add(1);
                e.mem.set_u16(bl_freq(curlen), v);
            }
            let v = e.mem.u16(bl_freq(16)).wrapping_add(1);
            e.mem.set_u16(bl_freq(16), v);
        } else if count < 0xb {
            let v = e.mem.u16(bl_freq(17)).wrapping_add(1);
            e.mem.set_u16(bl_freq(17), v);
        } else {
            let v = e.mem.u16(bl_freq(18)).wrapping_add(1);
            e.mem.set_u16(bl_freq(18), v);
        }
        count = 0;
        prevlen = curlen;
        (max_count, min_count) = run_limits(curlen, nextlen);
        curlen = nextlen;
        n += 1;
    }
}

// Typed from 00b4c670
/// zlib `send_tree`: emits a dynamic tree's bit lengths run-length encoded with the bit-length
/// Huffman tree.
pub fn send_tree(e: &mut Engine, state: u32, tree: u32, max_code: i32) {
    let len_at = |e: &Engine, n: i32| {
        u32::from(
            e.mem.u16(
                tree.wrapping_add((n as u32).wrapping_mul(4))
                    .wrapping_add(2),
            ),
        )
    };
    let bl_tree = state.wrapping_add(DS_BL_TREE);
    let mut prevlen = u32::MAX;
    let first = len_at(e, 0);
    let mut count = 0i32;
    let (mut max_count, mut min_count) = (7i32, 4i32);
    if first == 0 {
        max_count = 0x8a;
        min_count = 3;
    }
    let mut curlen = first;
    let mut n = 0i32;
    while n <= max_code {
        let nextlen = len_at(e, n + 1);
        count += 1;
        if count < max_count && curlen == nextlen {
            curlen = nextlen;
            n += 1;
            continue;
        }
        if count < min_count {
            loop {
                send_code(e, state, bl_tree, curlen);
                count -= 1;
                if count == 0 {
                    break;
                }
            }
        } else if curlen != 0 {
            if curlen != prevlen {
                send_code(e, state, bl_tree, curlen);
                count -= 1;
            }
            send_code(e, state, bl_tree, 16);
            send_bits(e, state, count.wrapping_sub(3) as u32, 2);
        } else if count < 0xb {
            send_code(e, state, bl_tree, 17);
            send_bits(e, state, count.wrapping_sub(3) as u32, 3);
        } else {
            send_code(e, state, bl_tree, 18);
            send_bits(e, state, count.wrapping_sub(0xb) as u32, 7);
        }
        count = 0;
        prevlen = curlen;
        (max_count, min_count) = run_limits(curlen, nextlen);
        curlen = nextlen;
        n += 1;
    }
}

// Typed from 00b4d0e0
/// zlib `_tr_tally`: records a literal (`dist == 0`) or length/distance match and returns whether
/// the literal buffer is now full.
pub fn tr_tally(e: &mut Engine, state: u32, dist: u32, lc: u32) -> bool {
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    let d_buf = e.mem.u32(state.wrapping_add(DS_D_BUF));
    e.mem.set_u16(half_at(d_buf, last), low_u16(dist));
    let l_buf = e.mem.u32(state.wrapping_add(DS_L_BUF));
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT));
    e.mem.set_u8(l_buf.wrapping_add(last), low_u8(lc));
    let last = e.mem.u32(state.wrapping_add(DS_LAST_LIT)).wrapping_add(1);
    e.mem.set_u32(state.wrapping_add(DS_LAST_LIT), last);
    if dist == 0 {
        let at = state
            .wrapping_add(DS_DYN_LTREE)
            .wrapping_add(lc.wrapping_mul(4));
        inc_freq(e, at);
    } else {
        let matches = e.mem.u32(state.wrapping_add(DS_MATCHES)).wrapping_add(1);
        e.mem.set_u32(state.wrapping_add(DS_MATCHES), matches);
        let frequency_at = |e: &Engine| {
            let lcode = u32::from(e.mem.u8(LENGTH_CODE_TABLE.wrapping_add(lc)));
            state
                .wrapping_add(DS_DYN_LTREE)
                .wrapping_add((lcode + 0x101) * 4)
        };
        let next = e.mem.u16(frequency_at(e)).wrapping_add(1);
        let at = frequency_at(e);
        e.mem.set_u16(at, next);
        let dcode = distance_code(e, dist.wrapping_sub(1));
        let at = state.wrapping_add(DS_DYN_DTREE).wrapping_add(dcode * 4);
        inc_freq(e, at);
    }
    let limit = e
        .mem
        .u32(state.wrapping_add(DS_LIT_BUFSIZE))
        .wrapping_sub(1);
    e.mem.u32(state.wrapping_add(DS_LAST_LIT)) == limit
}

// Typed from 00b4d210
/// zlib `compress_block`: emits all buffered literals and matches using `ltree` and `dtree`,
/// followed by the end-of-block symbol.
pub fn compress_block(e: &mut Engine, state: u32, ltree: u32, dtree: u32) {
    let mut lx = 0u32;
    if e.mem.u32(state.wrapping_add(DS_LAST_LIT)) != 0 {
        loop {
            let d_buf = e.mem.u32(state.wrapping_add(DS_D_BUF));
            let mut dist = u32::from(e.mem.u16(half_at(d_buf, lx)));
            let l_buf = e.mem.u32(state.wrapping_add(DS_L_BUF));
            let mut lc = u32::from(e.mem.u8(l_buf.wrapping_add(lx)));
            lx += 1;
            if dist == 0 {
                send_code(e, state, ltree, lc);
            } else {
                let lcode = u32::from(e.mem.u8(LENGTH_CODE_TABLE.wrapping_add(lc)));
                send_code(e, state, ltree, lcode + 0x101);
                let extra = e.mem.i32(LENGTH_EXTRA_BITS.wrapping_add(lcode * 4));
                if extra != 0 {
                    lc = lc.wrapping_sub(e.mem.u32(LENGTH_BASES.wrapping_add(lcode * 4)));
                    send_bits(e, state, lc, extra);
                }
                dist = dist.wrapping_sub(1);
                let dcode = distance_code(e, dist);
                send_code(e, state, dtree, dcode);
                let extra = e.mem.i32(DISTANCE_EXTRA_BITS.wrapping_add(dcode * 4));
                if extra != 0 {
                    dist = dist.wrapping_sub(e.mem.u32(DISTANCE_BASES.wrapping_add(dcode * 4)));
                    send_bits(e, state, dist, extra);
                }
            }
            if lx >= e.mem.u32(state.wrapping_add(DS_LAST_LIT)) {
                break;
            }
        }
    }
    send_code(e, state, ltree, 0x100);
    let eob_len = u32::from(e.mem.u16(ltree.wrapping_add(0x100 * 4 + 2)));
    e.mem.set_u32(state.wrapping_add(DS_LAST_EOB_LEN), eob_len);
}

// Typed from 00b4da00
/// zlib `set_data_type`: classifies the current block as binary (`0`) or ASCII (`1`) from its
/// literal frequency histogram.
pub fn set_data_type(e: &mut Engine, state: u32) {
    let mut ascii = 0u32;
    let mut binary = 0u32;
    let at = |n: u32| state.wrapping_add(DS_DYN_LTREE).wrapping_add(n * 4);
    for n in 0..7u32 {
        binary = u32::from(e.mem.u16(at(n))).wrapping_add(binary);
    }
    for n in 7..0x80u32 {
        ascii = u32::from(e.mem.u16(at(n))).wrapping_add(ascii);
    }
    for n in 0x80..0x100u32 {
        binary = u32::from(e.mem.u16(at(n))).wrapping_add(binary);
    }
    let dtype = 1u8.wrapping_sub(u8::from((ascii >> 2) < binary));
    e.mem.set_u8(state.wrapping_add(DS_DATA_TYPE), dtype);
}

// Typed from 00b4daf0
/// zlib `bi_flush`: emits any complete bytes (1 or 2) from the deflate bit buffer.
pub fn bi_flush(e: &mut Engine, state: u32) {
    if e.mem.i32(state.wrapping_add(DS_BI_VALID)) == 0x10 {
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf & 0xff);
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf >> 8);
        e.mem.set_u16(state.wrapping_add(DS_BI_BUF), 0);
        e.mem.set_u32(state.wrapping_add(DS_BI_VALID), 0);
    } else if e.mem.i32(state.wrapping_add(DS_BI_VALID)) > 7 {
        append_pending(e, state, |e| e.mem.u8(state.wrapping_add(DS_BI_BUF)));
        let buf = e.mem.u16(state.wrapping_add(DS_BI_BUF)) >> 8;
        e.mem.set_u16(state.wrapping_add(DS_BI_BUF), buf);
        let held = e.mem.i32(state.wrapping_add(DS_BI_VALID)).wrapping_sub(8);
        e.mem.set_i32(state.wrapping_add(DS_BI_VALID), held);
    }
}

// Typed from 00b4dbe0
/// zlib `bi_windup`: flushes any remaining bits in the deflate bit buffer on a byte boundary.
pub fn bi_windup(e: &mut Engine, state: u32) {
    if e.mem.i32(state.wrapping_add(DS_BI_VALID)) > 8 {
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf & 0xff);
        let buf = u32::from(e.mem.u16(state.wrapping_add(DS_BI_BUF)));
        put_byte(e, state, buf >> 8);
    } else if e.mem.i32(state.wrapping_add(DS_BI_VALID)) > 0 {
        append_pending(e, state, |e| e.mem.u8(state.wrapping_add(DS_BI_BUF)));
    }
    e.mem.set_u16(state.wrapping_add(DS_BI_BUF), 0);
    e.mem.set_u32(state.wrapping_add(DS_BI_VALID), 0);
}

// Typed from 00b4ddb0
/// zlib `compress2`: one-shot deflate into `dest` (`dest_len` updated on success) using a stack
/// `z_stream` record.
pub fn compress2(
    e: &mut Engine,
    dest: u32,
    dest_len: u32,
    source: u32,
    source_len: u32,
    level: i32,
) -> i32 {
    e.with_stack(0x38, |e, stream| {
        let stream = stream.addr();
        e.mem.set_u32(stream, source);
        e.mem.set_u32(stream.wrapping_add(4), source_len);
        e.mem.set_u32(stream.wrapping_add(0xc), dest);
        let room = e.mem.u32(dest_len);
        e.mem.set_u32(stream.wrapping_add(0x10), room);
        if e.mem.u32(stream.wrapping_add(0x10)) != e.mem.u32(dest_len) {
            return -5;
        }
        e.mem.set_u32(stream.wrapping_add(0x20), 0);
        e.mem.set_u32(stream.wrapping_add(0x24), 0);
        e.mem.set_u32(stream.wrapping_add(0x28), 0);
        let err = typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_6360,
            crate::dispatch::operations::query_argument_3_2(
                e,
                stream,
                level,
                COMPRESS_VERSION,
                0x38
            )
        );
        if err != 0 {
            return err;
        }
        let err = typed_call!(FAMILY, 0x00b4_6b70, deflate(e, stream, 4));
        if err != 1 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b4_7370,
                crate::dispatch::object_callbacks::update_in_order_3(e, stream)
            );
            return if err == 0 { -5 } else { err };
        }
        let total = e.mem.u32(stream.wrapping_add(0x14));
        e.mem.set_u32(dest_len, total);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_7370,
            crate::dispatch::object_callbacks::update_in_order_3(e, stream)
        )
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // unplaced-b-012 (15 functions)
        entry!(0x00b4_4000, inflate(u32, i32) -> i32),
        entry!(0x00b4_5f50, inflate_sync(u32) -> i32),
        entry!(0x00b4_6390, deflate_init2(u32, i32, i32, i32, i32, i32, u32, i32) -> i32),
        entry!(0x00b4_66b0, deflate_set_dictionary(u32, u32, u32) -> i32),
        entry!(0x00b4_69e0, deflate_params(u32, i32, i32) -> i32),
        entry!(0x00b4_6b70, deflate(u32, i32) -> i32),
        entry!(0x00b4_76f0, lm_init(u32)),
        entry!(0x00b4_77e0, deflate_stored(u32, u32) -> u32),
        entry!(0x00b4_7a20, fill_window(u32)),
        entry!(0x00b4_7d20, deflate_fast(u32, u32) -> u32),
        entry!(0x00b4_82b0, longest_match(u32, u32) -> u32),
        entry!(0x00b4_85c0, longest_match_fast(u32, u32) -> u32),
        entry!(0x00b4_87b0, deflate_slow(u32, u32) -> u32),
        entry!(0x00b4_8ef0, zlib_compile_flags() -> u32),
        entry!(0x00b4_9000, z_error(i32) -> u32),
        // unplaced-b-013 (22 functions)
        entry!(0x00b4_9070, inflate_fast(u32, u32)),
        entry!(0x00b4_97d0, inflate_table(u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00b4_9e20, adler32(u32, u32, u32) -> u32),
        entry!(0x00b4_a070, crc32(u32, u32, u32) -> u32),
        entry!(0x00b4_a270, crc32_little(u32, u32, u32) -> u32),
        entry!(0x00b4_a670, crc32_big(u32, u32, u32) -> u32),
        entry!(0x00b4_ab70, tr_static_init()),
        entry!(0x00b4_ab80, init_block(u32)),
        entry!(0x00b4_b250, tr_flush_block(u32, u32, u32, u32)),
        entry!(0x00b4_b600, build_tree(u32, u32)),
        entry!(0x00b4_b9a0, pqdownheap(u32, u32, i32)),
        entry!(0x00b4_bb30, gen_bitlen(u32, u32)),
        entry!(0x00b4_be40, gen_codes(u32, i32, u32)),
        entry!(0x00b4_bf10, build_bl_tree(u32) -> i32),
        entry!(0x00b4_bfd0, scan_tree(u32, u32, i32)),
        entry!(0x00b4_c670, send_tree(u32, u32, i32)),
        entry!(0x00b4_d0e0, tr_tally(u32, u32, u32) -> bool),
        entry!(0x00b4_d210, compress_block(u32, u32, u32)),
        entry!(0x00b4_da00, set_data_type(u32)),
        entry!(0x00b4_daf0, bi_flush(u32)),
        entry!(0x00b4_dbe0, bi_windup(u32)),
        entry!(0x00b4_ddb0, compress2(u32, u32, u32, u32, i32) -> i32),
    ]
}
