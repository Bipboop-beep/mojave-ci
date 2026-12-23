//! Native implementations of 23 CRT runtime, string, locale, path, time, and environment
//! functions from `unplaced-b` Group B5.

use engine_core::prelude::*;

// Overridable heap functions (must stay `e.call`, never `typed_call!`).
const MALLOC: u32 = 0x00ec_d1c7;
const FREE: u32 = 0x00ec_d291;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const RECALLOC_CRT: u32 = 0x00ed_0dbe;

// Win32 import slots.
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const IS_DEBUGGER_PRESENT: u32 = 0x00fd_f0f0;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const TERMINATE_PROCESS: u32 = 0x00fd_f178;
const UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f17c;
const SET_UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f180;
const GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x00fd_f184;
const GET_CP_INFO: u32 = 0x00fd_f1d8;
const SET_ENVIRONMENT_VARIABLE_A: u32 = 0x00fd_f1f4;
const COMPARE_STRING_W: u32 = 0x00fd_f1f8;
const COMPARE_STRING_A_IMPORT: u32 = 0x00fd_f208;

// CRT globals and constants.
const INVALID_CRUNTIME_PARAMETER: u32 = 0xc000_0417;
const WATSON_RECORD: u32 = 0;
const WATSON_POINTERS: u32 = 0x50;
const WATSON_CONTEXT: u32 = 0x58;
const WATSON_EBP: u32 = 0x328;

const START_TIME: u32 = 0x0126_fda0;
const TICKS_PER_MILLISECOND: u32 = 10_000;
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const ENVIRON: u32 = 0x0126_fdc8;
const INITIAL_ENVIRON: u32 = 0x0126_fdcc;
const WIDE_ENVIRON: u32 = 0x0126_fdd0;
const COMPARE_STRING_MODE: u32 = 0x0127_08e0;
const COMPARE_STRING_PROBE: u32 = 0x0101_1d78;

const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;
const LCMAP_UPPERCASE: u32 = 0x200;
const IGNORE_CASE_STRING_SORT: u32 = 0x1001;

const LOCALE_UPDATE_SIZE: u32 = 0x10;
const LOCALE_UPDATE_MBCINFO: u32 = 0x4;
const LOCALE_UPDATE_THREAD_DATA: u32 = 0x8;
const LOCALE_UPDATE_UPDATED: u32 = 0xc;

const MBCINFO_MBCODEPAGE: u32 = 0x4;
const MBCINFO_ISMBCODEPAGE: u32 = 0x8;
const MBCINFO_MBLCID: u32 = 0xc;
const MBCINFO_MBCTYPE: u32 = 0x1d;
const MBCINFO_MBCASEMAP: u32 = 0x11d;
const MBCTYPE_LEAD_BYTE: u8 = 0x4;
const MBCTYPE_LOWER: u8 = 0x10;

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
fn low_u32(v: u64) -> u32 {
    let b = v.to_le_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

#[inline]
fn high_u32(v: u64) -> u32 {
    let b = v.to_le_bytes();
    u32::from_le_bytes([b[4], b[5], b[6], b[7]])
}

fn set_errno(e: &mut Engine, code: u32) {
    let slot = typed_call!(super::FAMILY, 0x00ec_85e3, super::math::errno(e)).addr();
    e.mem.set_u32(slot, code);
}

fn report_invalid_parameter(e: &mut Engine, code: u32) {
    set_errno(e, code);
    typed_call!(
        super::FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0, 0, 0, 0, 0)
    );
}

fn end_locale_update(e: &mut Engine, update: u32) {
    if e.mem.u8(update.wrapping_add(LOCALE_UPDATE_UPDATED)) != 0 {
        let ptd = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_THREAD_DATA));
        let flags = e.mem.u32(ptd.wrapping_add(0x70));
        e.mem.set_u32(ptd.wrapping_add(0x70), flags & 0xffff_fffd);
    }
}

fn order_u16(first: u16, second: u16) -> i32 {
    if second < first {
        1
    } else {
        -1
    }
}

fn ascii_lower_u16(c: u16) -> u16 {
    if (0x41..=0x5a).contains(&c) {
        c + 0x20
    } else {
        c
    }
}

fn compare_wide_ascii(e: &Engine, first: u32, second: u32) -> i32 {
    let (mut a, mut b) = (first, second);
    loop {
        let x = ascii_lower_u16(e.mem.u16(a));
        let y = ascii_lower_u16(e.mem.u16(b));
        a = a.wrapping_add(2);
        b = b.wrapping_add(2);
        if x == 0 || x != y {
            return i32::from(x) - i32::from(y);
        }
    }
}

fn mbscmp_char(e: &mut Engine, mbcinfo: u32, p: &mut u32) -> u16 {
    let lead = e.mem.u8(*p);
    *p = p.wrapping_add(1);
    if e.mem.u8(mbcinfo
        .wrapping_add(MBCINFO_MBCTYPE)
        .wrapping_add(u32::from(lead)))
        & MBCTYPE_LEAD_BYTE
        == 0
    {
        return u16::from(lead);
    }
    let next = e.mem.u8(*p);
    if next == 0 {
        return 0;
    }
    *p = p.wrapping_add(1);
    (u16::from(lead) << 8) | u16::from(next)
}

fn mbsicmp_char(e: &mut Engine, update: u32, buffer: u32, p: &mut u32) -> Option<u16> {
    // A previous mapping callback can replace the active multibyte table.
    let mbcinfo = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_MBCINFO));
    let byte = e.mem.u8(*p);
    *p = p.wrapping_add(1);
    let flags = e.mem.u8(mbcinfo
        .wrapping_add(MBCINFO_MBCTYPE)
        .wrapping_add(u32::from(byte)));
    if flags & MBCTYPE_LEAD_BYTE != 0 {
        if e.mem.u8(*p) == 0 {
            return Some(0);
        }
        let lcid = e.mem.u32(mbcinfo.wrapping_add(MBCINFO_MBLCID));
        let code_page = e.mem.u32(mbcinfo.wrapping_add(MBCINFO_MBCODEPAGE));
        let source = p.wrapping_sub(1);
        let mapped = typed_call!(
            super::FAMILY,
            0x00ed_0883,
            super::stat::crt_lc_map_string_a(
                e,
                update,
                lcid,
                LCMAP_UPPERCASE,
                source,
                2,
                buffer,
                2,
                code_page,
                1
            )
        );
        let character = match mapped {
            1 => u16::from(e.mem.u8(buffer)),
            2 => {
                let high = u16::from(e.mem.u8(buffer)).wrapping_mul(0x100);
                high.wrapping_add(u16::from(e.mem.u8(buffer.wrapping_add(1))))
            }
            _ => return None,
        };
        *p = p.wrapping_add(1);
        Some(character)
    } else if flags & MBCTYPE_LOWER != 0 {
        Some(u16::from(
            e.mem.u8(mbcinfo
                .wrapping_add(MBCINFO_MBCASEMAP)
                .wrapping_add(u32::from(byte))),
        ))
    } else {
        Some(u16::from(byte))
    }
}

fn makepath_parts(
    e: &mut Engine,
    result: u32,
    size: u32,
    drive: Ptr,
    dir: Ptr,
    file_name: Ptr,
    ext: Ptr,
) -> Option<()> {
    let mut out = result;
    let mut length = 0u32;
    let mut put = |e: &mut Engine, byte: u8| {
        e.mem.set_u8(out, byte);
        out = out.wrapping_add(1);
    };
    if !drive.is_null() {
        let letter = e.mem.u8(drive.addr());
        if letter != 0 {
            length = 2;
            if size <= 2 {
                return None;
            }
            put(e, letter);
            put(e, b':');
        }
    }
    if !dir.is_null() && e.mem.u8(dir.addr()) != 0 {
        let mut p = dir.addr();
        loop {
            length += 1;
            if length >= size {
                return None;
            }
            let byte = e.mem.u8(p);
            put(e, byte);
            p = p.wrapping_add(1);
            if e.mem.u8(p) == 0 {
                break;
            }
        }
        let last_ptr = typed_call!(
            super::FAMILY,
            0x00ed_5d3e,
            super::stat::mbsdec(e, dir, Ptr::new(p))
        )
        .addr();
        let last = e.mem.u8(last_ptr);
        if last != b'/' && last != b'\\' {
            length += 1;
            if length >= size {
                return None;
            }
            put(e, b'\\');
        }
    }
    if !file_name.is_null() {
        let mut p = file_name.addr();
        while e.mem.u8(p) != 0 {
            length += 1;
            if length >= size {
                return None;
            }
            let byte = e.mem.u8(p);
            put(e, byte);
            p = p.wrapping_add(1);
        }
    }
    if !ext.is_null() {
        let mut p = ext.addr();
        let first = e.mem.u8(p);
        if first != 0 {
            if first != b'.' {
                length += 1;
                if length >= size {
                    return None;
                }
                put(e, b'.');
            }
            while e.mem.u8(p) != 0 {
                length += 1;
                if length >= size {
                    return None;
                }
                let byte = e.mem.u8(p);
                put(e, byte);
                p = p.wrapping_add(1);
            }
        }
    }
    length += 1;
    if length > size {
        return None;
    }
    put(e, 0);
    Some(())
}

fn check_collate_args(
    e: &mut Engine,
    update: u32,
    first: Ptr,
    second: Ptr,
    count: u32,
) -> Option<i32> {
    if count == 0 {
        end_locale_update(e, update);
        return Some(0);
    }
    if first.is_null() || second.is_null() {
        report_invalid_parameter(e, EINVAL);
        end_locale_update(e, update);
        return Some(0x7fff_ffff);
    }
    None
}

fn with_wide_buffer(
    e: &mut Engine,
    count: u32,
    with_buffer: impl FnOnce(&mut Engine, u32) -> i32,
) -> i32 {
    if (count as i32) <= 0 || 0xffff_ffe0u32 / count < 2 {
        return with_buffer(e, 0);
    }
    let size = count.wrapping_mul(2).wrapping_add(8);
    if size <= 0x400 {
        e.with_stack(size, |e, block| {
            let block = block.addr();
            e.mem.set_u32(block, 0xcccc);
            with_buffer(e, block.wrapping_add(8))
        })
    } else {
        let block = e.call(MALLOC, &args![size]).u32();
        if block == 0 {
            return with_buffer(e, 0);
        }
        e.mem.set_u32(block, 0xdddd);
        with_buffer(e, block.wrapping_add(8))
    }
}

fn is_cp_lead_byte(e: &Engine, info: u32, string: u32) -> bool {
    let mut range = info.wrapping_add(6);
    if e.mem.u8(range) == 0 {
        return false;
    }
    loop {
        let high = e.mem.u8(range.wrapping_add(1));
        if high == 0 {
            return false;
        }
        let byte = e.mem.u8(string);
        if byte >= e.mem.u8(range) && byte <= high {
            return true;
        }
        range = range.wrapping_add(2);
        if e.mem.u8(range) == 0 {
            return false;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compare_ansi(
    e: &mut Engine,
    update: u32,
    string1: u32,
    locale: u32,
    flags: u32,
    count1: i32,
    string2: u32,
    count2: i32,
    code_page: u32,
) -> i32 {
    let locale = if locale == 0 {
        let locinfo = e.mem.u32(update);
        e.mem.u32(locinfo.wrapping_add(0x14))
    } else {
        locale
    };
    let code_page = if code_page == 0 {
        let locinfo = e.mem.u32(update);
        e.mem.u32(locinfo.wrapping_add(4))
    } else {
        code_page
    };
    let ansi = typed_call!(super::FAMILY, 0x00ee_13e5, super::locale::ansicp(e, locale));
    if ansi == u32::MAX {
        return 0;
    }
    e.with_stack(8, |e, counts| {
        let counts = counts.addr();
        e.mem.set_u32(counts, count1 as u32);
        e.mem.set_u32(counts.wrapping_add(4), count2 as u32);
        let (mut first, mut second) = (string1, string2);
        let (mut converted1, mut converted2) = (0u32, 0u32);
        if ansi != code_page {
            converted1 = typed_call!(
                super::FAMILY,
                0x00ee_142e,
                super::locale::convertcp(e, code_page, ansi, string1, counts, 0, 0)
            );
            if converted1 == 0 {
                return 0;
            }
            converted2 = typed_call!(
                super::FAMILY,
                0x00ee_142e,
                super::locale::convertcp(e, code_page, ansi, string2, counts.wrapping_add(4), 0, 0)
            );
            if converted2 == 0 {
                e.call(FREE, &args![converted1]);
                return 0;
            }
            first = converted1;
            second = converted2;
        }
        let c1 = e.mem.u32(counts);
        let c2 = e.mem.u32(counts.wrapping_add(4));
        let result = e
            .call(
                COMPARE_STRING_A_IMPORT,
                &args![locale, flags, first, c1, second, c2],
            )
            .i32();
        if converted1 != 0 {
            e.call(FREE, &args![converted1]);
            e.call(FREE, &args![converted2]);
        }
        result
    })
}

fn setenv_invalid(e: &mut Engine) -> i32 {
    set_errno(e, EINVAL);
    -1
}

// Typed from 00ec6e30
/// `strrchr`: locates the last occurrence of `character`'s low byte in `string` (including the NUL terminator).
pub fn strrchr(e: &mut Engine, string: Ptr, character: u32) -> Ptr {
    let wanted = low_u8(character);
    let mut cursor = string.addr();
    while e.mem.u8(cursor) != 0 {
        cursor = cursor.wrapping_add(1);
    }
    let mut count = cursor.wrapping_sub(string.addr()).wrapping_add(1);
    while count != 0 {
        let byte = e.mem.u8(cursor);
        cursor = cursor.wrapping_sub(1);
        count -= 1;
        if byte == wanted {
            break;
        }
    }
    let stop = cursor.wrapping_add(1);
    if e.mem.u8(stop) == wanted {
        Ptr::new(stop)
    } else {
        Ptr::NULL
    }
}

// Typed from 00ec7750
/// `strstr`: finds the first occurrence of `pattern` in `string`, delegating single-byte patterns to `strchr`.
pub fn strstr(e: &mut Engine, string: Ptr, pattern: Ptr) -> Ptr {
    let first = e.mem.u8(pattern.addr());
    if first == 0 {
        return string;
    }
    let second = e.mem.u8(pattern.addr().wrapping_add(1));
    if second == 0 {
        let found = typed_call!(
            super::FAMILY,
            0x00ec_7690,
            super::string::strchr(e, string.addr(), u32::from(first))
        );
        return Ptr::new(found);
    }
    let mut start = string.addr();
    'restart: loop {
        let mut cursor = start;
        let mut character = e.mem.u8(cursor);
        cursor = cursor.wrapping_add(1);
        loop {
            if character == first {
                character = e.mem.u8(cursor);
                cursor = cursor.wrapping_add(1);
                if character == second {
                    break;
                }
                continue;
            }
            if character == 0 {
                return Ptr::NULL;
            }
            character = e.mem.u8(cursor);
            cursor = cursor.wrapping_add(1);
        }
        start = cursor.wrapping_sub(1);
        let mut pattern_at = pattern.addr();
        loop {
            let wanted = e.mem.u8(pattern_at.wrapping_add(2));
            if wanted == 0 {
                return Ptr::new(start.wrapping_sub(1));
            }
            let found = e.mem.u8(cursor);
            cursor = cursor.wrapping_add(2);
            if found != wanted {
                continue 'restart;
            }
            let wanted = e.mem.u8(pattern_at.wrapping_add(3));
            if wanted == 0 {
                return Ptr::new(start.wrapping_sub(1));
            }
            let found = e.mem.u8(cursor.wrapping_sub(1));
            pattern_at = pattern_at.wrapping_add(2);
            if found != wanted {
                continue 'restart;
            }
        }
    }
}

// Typed from 00ec77e0
/// `__allshr`: arithmetic right shift of signed 64-bit `value` by the low byte of `count`, saturating at 64 bits to the sign bit.
pub fn allshr(_e: &mut Engine, value: u64, count: u32) -> u64 {
    let shift = (count & 0xff) as u8;
    let signed = value as i64;
    if shift >= 0x40 {
        return (signed >> 63) as u64;
    }
    (signed >> shift) as u64
}

// Typed from 00ec7810
/// `__allshl`: left shift of 64-bit `value` by the low byte of `count`, returning 0 when `shift >= 64`.
pub fn allshl(_e: &mut Engine, value: u64, count: u32) -> u64 {
    let shift = (count & 0xff) as u8;
    if shift >= 0x40 {
        return 0;
    }
    value << shift
}

// Typed from 00ec7b08
/// `__invoke_watson`: builds an invalid-parameter exception record/context, invokes unhandled-exception handling, and terminates the process.
pub fn invoke_watson(
    e: &mut Engine,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let frame = e.mem.alloc(WATSON_EBP + 8);
    let ebp = frame.wrapping_add(WATSON_EBP);
    e.mem.set_u32(frame.wrapping_add(WATSON_RECORD), 0);
    typed_call!(
        super::FAMILY,
        0x00ec_61c0,
        super::mem::memset(e, frame.wrapping_add(WATSON_RECORD + 4), 0, 0x4c)
    );
    e.mem.set_u32(
        frame.wrapping_add(WATSON_POINTERS),
        frame.wrapping_add(WATSON_RECORD),
    );
    e.mem.set_u32(
        frame.wrapping_add(WATSON_POINTERS + 4),
        frame.wrapping_add(WATSON_CONTEXT),
    );
    e.mem.set_u32(
        frame.wrapping_add(WATSON_CONTEXT + 0xb0),
        frame.wrapping_add(WATSON_CONTEXT),
    );
    e.mem.set_u32(
        frame.wrapping_add(WATSON_CONTEXT + 0xc4),
        ebp.wrapping_add(4),
    );
    e.mem
        .set_u32(frame.wrapping_add(WATSON_CONTEXT), 0x0001_0001);
    e.mem.set_u32(
        frame.wrapping_add(WATSON_RECORD),
        INVALID_CRUNTIME_PARAMETER,
    );
    e.mem.set_u32(frame.wrapping_add(WATSON_RECORD + 4), 1);
    let debugger_present = e.call(IS_DEBUGGER_PRESENT, &args![]).u32();
    e.call(SET_UNHANDLED_EXCEPTION_FILTER, &args![0u32]);
    let filter = e
        .call(
            UNHANDLED_EXCEPTION_FILTER,
            &args![frame.wrapping_add(WATSON_POINTERS)],
        )
        .u32();
    if filter == 0 && debugger_present == 0 {
        typed_call!(
            super::FAMILY,
            0x00ed_5bae,
            super::glue::clear_watson_word(e, 2)
        );
    }
    let process = e.call(GET_CURRENT_PROCESS, &args![]).u32();
    e.call(
        TERMINATE_PROCESS,
        &args![process, INVALID_CRUNTIME_PARAMETER],
    );
    panic!(
        "00ec7b08 __invoke_watson: TerminateProcess(GetCurrentProcess(), 0xc0000417): \
         the CRT invalid-parameter failure ended the process"
    );
}

// Typed from 00ec7ce3
/// `memmove_s`: validates pointers and destination capacity before delegating non-empty moves to `memmove`.
pub fn checked_move(
    e: &mut Engine,
    destination: Ptr,
    capacity: u32,
    source: Ptr,
    size: u32,
) -> u32 {
    if size == 0 {
        return 0;
    }
    let error = if destination.is_null() || source.is_null() {
        EINVAL
    } else if capacity < size {
        ERANGE
    } else {
        typed_call!(
            super::FAMILY,
            0x00ec_7230,
            super::mem::memmove(e, destination.addr(), source.addr(), size)
        );
        return 0;
    };
    report_invalid_parameter(e, error);
    error
}

// Typed from 00ec7d50
/// `clock`: returns elapsed milliseconds since `___inittime` stored `start_tics` at `0126fda0`.
pub fn clock(e: &mut Engine) -> u32 {
    e.with_stack(8, |e, file_time| {
        e.call(GET_SYSTEM_TIME_AS_FILE_TIME, &args![file_time]);
        let high = e.mem.u32(file_time.addr().wrapping_add(4));
        let product = typed_call!(
            super::FAMILY,
            0x00ec_c300,
            super::math::allmul(e, u64::from(high), 1u64 << 32)
        );
        let prod_lo = low_u32(product);
        let prod_hi = high_u32(product);
        let start_low = e.mem.u32(START_TIME);
        let (low, borrow) = prod_lo.overflowing_sub(start_low);
        let start_high = e.mem.u32(START_TIME + 4);
        let high = prod_hi
            .wrapping_sub(start_high)
            .wrapping_sub(u32::from(borrow));
        let time_low = e.mem.u32(file_time.addr());
        let (low, carry) = low.overflowing_add(time_low);
        let high = high.wrapping_add(u32::from(carry));
        let ticks = typed_call!(
            super::FAMILY,
            0x00ec_c590,
            super::math::aulldiv(e, low, high, TICKS_PER_MILLISECOND, 0)
        );
        low_u32(ticks)
    })
}

// Typed from 00ec7d95
/// `___inittime`: captures the current system `FILETIME` into `0126fda0..0126fda8` and returns 0.
pub fn inittime(e: &mut Engine) -> u32 {
    e.with_stack(8, |e, file_time| {
        e.call(GET_SYSTEM_TIME_AS_FILE_TIME, &args![file_time]);
        let high = e.mem.u32(file_time.addr().wrapping_add(4));
        let product = typed_call!(
            super::FAMILY,
            0x00ec_c300,
            super::math::allmul(e, u64::from(high), 1u64 << 32)
        );
        let prod_lo = low_u32(product);
        let prod_hi = high_u32(product);
        let low = e.mem.u32(file_time.addr());
        let (sum_low, carry) = prod_lo.overflowing_add(low);
        let sum_high = prod_hi.wrapping_add(u32::from(carry));
        e.mem.set_u32(START_TIME, sum_low);
        e.mem.set_u32(START_TIME + 4, sum_high);
    });
    0
}

// Typed from 00ec7dce
/// `_strnicmp_l`: locale-aware case-insensitive comparison of up to `count` bytes.
pub fn strnicmp_l(e: &mut Engine, first: Ptr, second: Ptr, count: u32, locale: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if first.is_null() || second.is_null() || count > 0x7fff_ffff {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let locinfo = e.mem.u32(update);
        let result = if e.mem.u32(locinfo.wrapping_add(0x14)) == 0 {
            typed_call!(
                super::FAMILY,
                0x00ed_5bc0,
                super::string::ascii_strnicmp(e, first.addr(), second.addr(), count)
            )
        } else {
            let (mut a, mut b) = (first.addr(), second.addr());
            let mut left = count;
            loop {
                let byte = u32::from(e.mem.u8(a));
                let lowered_first = typed_call!(
                    super::FAMILY,
                    0x00ec_6695,
                    super::stat::tolower_l(e, byte, update)
                ) as i32;
                a = a.wrapping_add(1);
                let byte = u32::from(e.mem.u8(b));
                let lowered_second = typed_call!(
                    super::FAMILY,
                    0x00ec_6695,
                    super::stat::tolower_l(e, byte, update)
                ) as i32;
                b = b.wrapping_add(1);
                left -= 1;
                if left == 0 || lowered_first == 0 || lowered_first != lowered_second {
                    break lowered_first.wrapping_sub(lowered_second);
                }
            }
        };
        end_locale_update(e, update);
        result
    })
}

// Typed from 00ec811d
/// `_mbscmp_l`: compares two multibyte strings under `locale`, falling back to `strcmp` for single-byte code pages.
pub fn mbscmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if first.is_null() || second.is_null() {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let mbcinfo = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_MBCINFO));
        if e.mem.u32(mbcinfo.wrapping_add(MBCINFO_ISMBCODEPAGE)) == 0 {
            let result = typed_call!(
                super::FAMILY,
                0x00ec_6da0,
                super::string::strcmp(e, first.addr(), second.addr())
            );
            end_locale_update(e, update);
            return result;
        }
        let (mut a, mut b) = (first.addr(), second.addr());
        loop {
            let first_char = mbscmp_char(e, mbcinfo, &mut a);
            let second_char = mbscmp_char(e, mbcinfo, &mut b);
            if second_char != first_char {
                let result = order_u16(first_char, second_char);
                end_locale_update(e, update);
                return result;
            }
            if first_char == 0 {
                end_locale_update(e, update);
                return 0;
            }
        }
    })
}

// Typed from 00ec825b
/// `_makepath_s`: assembles drive, directory, file name, and extension into `result` with bounds checking.
pub fn makepath_s(
    e: &mut Engine,
    result: Ptr,
    size: u32,
    drive: Ptr,
    dir: Ptr,
    file_name: Ptr,
    ext: Ptr,
) -> u32 {
    if result.is_null() || size == 0 {
        report_invalid_parameter(e, EINVAL);
        return EINVAL;
    }
    match makepath_parts(e, result.addr(), size, drive, dir, file_name, ext) {
        Some(()) => 0,
        None => {
            e.mem.set_u8(result.addr(), 0);
            report_invalid_parameter(e, ERANGE);
            ERANGE
        }
    }
}

// Typed from 00ec8364
/// `_mbsicmp_l`: case-insensitive multibyte string comparison under `locale`.
pub fn mbsicmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE + 4, |e, frame| {
        let update = frame.addr();
        let buffer = update.wrapping_add(LOCALE_UPDATE_SIZE);
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if first.is_null() || second.is_null() {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let mbcinfo = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_MBCINFO));
        if e.mem.u32(mbcinfo.wrapping_add(MBCINFO_ISMBCODEPAGE)) == 0 {
            let result = typed_call!(
                super::FAMILY,
                0x00ec_680f,
                super::stat::stricmp_l(e, first, second, update)
            );
            end_locale_update(e, update);
            return result;
        }
        let (mut a, mut b) = (first.addr(), second.addr());
        while let Some(first_char) = mbsicmp_char(e, update, buffer, &mut a) {
            let Some(second_char) = mbsicmp_char(e, update, buffer, &mut b) else {
                break;
            };
            if second_char != first_char {
                let result = order_u16(first_char, second_char);
                end_locale_update(e, update);
                return result;
            }
            if first_char == 0 {
                end_locale_update(e, update);
                return 0;
            }
        }
        set_errno(e, EINVAL);
        end_locale_update(e, update);
        0x7fff_ffff
    })
}

// Typed from 00ecbf60
/// `_wcsicmp_l`: locale-aware case-insensitive UTF-16 string comparison.
pub fn wcsicmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if first.is_null() || second.is_null() {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let info = e.mem.u32(update);
        let result = if e.mem.u32(info.wrapping_add(0x14)) == 0 {
            compare_wide_ascii(e, first.addr(), second.addr())
        } else {
            let (mut a, mut b) = (first.addr(), second.addr());
            loop {
                let ca = u32::from(e.mem.u16(a));
                let x = low_u16(typed_call!(
                    super::FAMILY,
                    0x00ed_d3f0,
                    super::locale3::towlower_l(e, ca, update)
                ));
                let cb = u32::from(e.mem.u16(b));
                a = a.wrapping_add(2);
                let y = low_u16(typed_call!(
                    super::FAMILY,
                    0x00ed_d3f0,
                    super::locale3::towlower_l(e, cb, update)
                ));
                b = b.wrapping_add(2);
                if x == 0 || x != y {
                    break i32::from(x) - i32::from(y);
                }
            }
        };
        end_locale_update(e, update);
        result
    })
}

// Typed from 00ecc071
/// `_wcsicmp`: compares UTF-16 strings case-insensitively, delegating to `_wcsicmp_l` when the locale has changed.
pub fn wcsicmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return typed_call!(super::FAMILY, 0x00ec_bf60, wcsicmp_l(e, first, second, 0));
    }
    if first.is_null() || second.is_null() {
        report_invalid_parameter(e, EINVAL);
        return 0x7fff_ffff;
    }
    compare_wide_ascii(e, first.addr(), second.addr())
}

// Typed from 00ee62bb
/// `_mbsnbicoll_l`: locale-aware case-insensitive collation of up to `count` multibyte bytes.
pub fn mbsnbicoll_l(e: &mut Engine, first: Ptr, second: Ptr, count: u32, locale: u32) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if let Some(result) = check_collate_args(e, update, first, second, count) {
            return result;
        }
        if count > 0x7fff_ffff {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let mbcinfo = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_MBCINFO));
        let result = if e.mem.u32(mbcinfo.wrapping_add(8)) == 0 {
            typed_call!(
                super::FAMILY,
                0x00ee_682a,
                strnicoll_l(e, first, second, count, locale)
            )
        } else {
            let name = e.mem.u32(mbcinfo.wrapping_add(0xc));
            let code_page = e.mem.u32(mbcinfo.wrapping_add(4));
            let compared = typed_call!(
                super::FAMILY,
                0x00ee_67e8,
                crt_compare_string_a(
                    e,
                    update,
                    name,
                    IGNORE_CASE_STRING_SORT,
                    first,
                    count as i32,
                    second,
                    count as i32,
                    code_page
                )
            );
            if compared == 0 {
                end_locale_update(e, update);
                return 0x7fff_ffff;
            }
            compared.wrapping_sub(2)
        };
        end_locale_update(e, update);
        result
    })
}

// Typed from 00ee63c3
/// `___wtomb_environ`: converts `_wenviron` entries to multibyte strings and installs them via `__crtsetenv`.
pub fn wtomb_environ(e: &mut Engine) -> i32 {
    let mut wide = e.mem.u32(WIDE_ENVIRON);
    e.with_stack(4, |e, entry| {
        e.mem.set_u32(entry.addr(), 0);
        loop {
            let source = e.mem.u32(wide);
            if source == 0 {
                return 0;
            }
            let size = e
                .call(
                    WIDE_CHAR_TO_MULTI_BYTE,
                    &args![0u32, 0u32, source, u32::MAX, 0u32, 0u32, 0u32, 0u32],
                )
                .u32();
            if size == 0 {
                return -1;
            }
            let block = e.call(CALLOC_CRT, &args![size, 1u32]).u32();
            e.mem.set_u32(entry.addr(), block);
            if block == 0 {
                return -1;
            }
            let source = e.mem.u32(wide);
            let converted = e
                .call(
                    WIDE_CHAR_TO_MULTI_BYTE,
                    &args![0u32, 0u32, source, u32::MAX, block, size, 0u32, 0u32],
                )
                .u32();
            if converted == 0 {
                let block = e.mem.u32(entry.addr());
                e.call(FREE, &args![block]);
                return -1;
            }
            let set = typed_call!(super::FAMILY, 0x00ee_69d0, crtsetenv(e, entry, 0));
            if set < 0 && e.mem.u32(entry.addr()) != 0 {
                let block = e.mem.u32(entry.addr());
                e.call(FREE, &args![block]);
                e.mem.set_u32(entry.addr(), 0);
            }
            wide = wide.wrapping_add(4);
        }
    })
}

// Typed from 00ee6478
/// `__crtCompareStringA_stat`: compares two narrow strings using `CompareStringW` (preferred) or `CompareStringA` with code-page conversion.
#[allow(clippy::too_many_arguments)]
pub fn crt_compare_string_a_stat(
    e: &mut Engine,
    update: Ptr,
    string1: Ptr,
    locale: u32,
    flags: u32,
    count1: i32,
    string2: Ptr,
    count2: i32,
    code_page: u32,
) -> i32 {
    let update = update.addr();
    let (string1, string2) = (string1.addr(), string2.addr());
    if e.mem.u32(COMPARE_STRING_MODE) == 0 {
        let probe = e
            .call(
                COMPARE_STRING_W,
                &args![
                    0u32,
                    0u32,
                    COMPARE_STRING_PROBE,
                    1u32,
                    COMPARE_STRING_PROBE,
                    1u32
                ],
            )
            .u32();
        if probe != 0 {
            e.mem.set_u32(COMPARE_STRING_MODE, 1);
        } else if e.call(GET_LAST_ERROR, &args![]).u32() == 0x78 {
            e.mem.set_u32(COMPARE_STRING_MODE, 2);
        }
    }
    let mut count1 = count1;
    let mut count2 = count2;
    if count1 > 0 {
        count1 = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_645a,
            crate::dispatch::object_callbacks::strncnt(e, Ptr::new(string1), count1);
            inline
        );
    } else if count1 < -1 {
        return 0;
    }
    if count2 > 0 {
        count2 = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_645a,
            crate::dispatch::object_callbacks::strncnt(e, Ptr::new(string2), count2);
            inline
        );
    } else if count2 < -1 {
        return 0;
    }
    let mode = e.mem.u32(COMPARE_STRING_MODE);
    if mode == 2 || mode == 0 {
        return compare_ansi(
            e, update, string1, locale, flags, count1, string2, count2, code_page,
        );
    }
    if mode != 1 {
        return 0;
    }
    let code_page = if code_page == 0 {
        let locinfo = e.mem.u32(update);
        e.mem.u32(locinfo.wrapping_add(4))
    } else {
        code_page
    };
    if count1 == 0 || count2 == 0 {
        if count1 == count2 {
            return 2;
        }
        if count2 > 1 {
            return 1;
        }
        if count1 > 1 {
            return 3;
        }
        let answer = e.with_stack(0x14, |e, info| {
            let info = info.addr();
            if e.call(GET_CP_INFO, &args![code_page, info]).u32() == 0 {
                return Some(0);
            }
            if count1 > 0 {
                if e.mem.u32(info) < 2 || !is_cp_lead_byte(e, info, string1) {
                    return Some(3);
                }
                return Some(2);
            }
            if count2 > 0 {
                if e.mem.u32(info) < 2 || !is_cp_lead_byte(e, info, string2) {
                    return Some(1);
                }
                return Some(2);
            }
            None
        });
        if let Some(answer) = answer {
            return answer;
        }
    }
    let wide1 = e
        .call(
            MULTI_BYTE_TO_WIDE_CHAR,
            &args![code_page, 9u32, string1, count1, 0u32, 0u32],
        )
        .u32();
    if wide1 == 0 {
        return 0;
    }
    with_wide_buffer(e, wide1, |e, buffer1| {
        if buffer1 == 0 {
            return 0;
        }
        let mut result = 0;
        let converted = e
            .call(
                MULTI_BYTE_TO_WIDE_CHAR,
                &args![code_page, 1u32, string1, count1, buffer1, wide1],
            )
            .u32();
        if converted != 0 {
            let wide2 = e
                .call(
                    MULTI_BYTE_TO_WIDE_CHAR,
                    &args![code_page, 9u32, string2, count2, 0u32, 0u32],
                )
                .u32();
            if wide2 != 0 {
                result = with_wide_buffer(e, wide2, |e, buffer2| {
                    if buffer2 == 0 {
                        return 0;
                    }
                    let mut result = 0;
                    let converted = e
                        .call(
                            MULTI_BYTE_TO_WIDE_CHAR,
                            &args![code_page, 1u32, string2, count2, buffer2, wide2],
                        )
                        .u32();
                    if converted != 0 {
                        result = e
                            .call(
                                COMPARE_STRING_W,
                                &args![locale, flags, buffer1, wide1, buffer2, wide2],
                            )
                            .i32();
                    }
                    typed_call!(super::FAMILY, 0x00ec_8e14, super::crt_e::freea(e, buffer2));
                    result
                });
            }
        }
        typed_call!(super::FAMILY, 0x00ec_8e14, super::crt_e::freea(e, buffer1));
        result
    })
}

// Typed from 00ee67e8
/// `___crtCompareStringA`: wraps `__crtCompareStringA_stat` in a `_LocaleUpdate` scope.
#[allow(clippy::too_many_arguments)]
pub fn crt_compare_string_a(
    e: &mut Engine,
    locale_info: u32,
    locale: u32,
    flags: u32,
    string1: Ptr,
    count1: i32,
    string2: Ptr,
    count2: i32,
    code_page: u32,
) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update.addr(), locale_info)
        );
        let result = typed_call!(
            super::FAMILY,
            0x00ee_6478,
            crt_compare_string_a_stat(
                e, update, string1, locale, flags, count1, string2, count2, code_page
            )
        );
        end_locale_update(e, update.addr());
        result
    })
}

// Typed from 00ee682a
/// `_strnicoll_l`: locale-aware case-insensitive collation of up to `count` narrow characters.
pub fn strnicoll_l(e: &mut Engine, first: Ptr, second: Ptr, count: u32, locale: u32) -> i32 {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if let Some(result) = check_collate_args(e, update, first, second, count) {
            return result;
        }
        if count > 0x7fff_ffff {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return 0x7fff_ffff;
        }
        let locinfo = e.mem.u32(update);
        let name = e.mem.u32(locinfo.wrapping_add(0x10));
        let result = if name == 0 {
            typed_call!(
                super::FAMILY,
                0x00ec_7dce,
                strnicmp_l(e, first, second, count, update)
            )
        } else {
            let code_page = e.mem.u32(locinfo.wrapping_add(8));
            let compared = typed_call!(
                super::FAMILY,
                0x00ee_67e8,
                crt_compare_string_a(
                    e,
                    update,
                    name,
                    IGNORE_CASE_STRING_SORT,
                    first,
                    count as i32,
                    second,
                    count as i32,
                    code_page
                )
            );
            if compared == 0 {
                set_errno(e, EINVAL);
                end_locale_update(e, update);
                return 0x7fff_ffff;
            }
            compared.wrapping_sub(2)
        };
        end_locale_update(e, update);
        result
    })
}

// Typed from 00ee6924
/// `_findenv`: finds the `_environ` index whose prefix of `length` bytes matches `name`, or `-count` if absent.
pub fn findenv(e: &mut Engine, length: u32, name: Ptr) -> i32 {
    let mut slot = e.mem.u32(ENVIRON);
    loop {
        let entry = e.mem.u32(slot);
        if entry == 0 {
            let start = e.mem.u32(ENVIRON);
            return ((slot.wrapping_sub(start) as i32) >> 2).wrapping_neg();
        }
        let cmp = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_63a9,
            crate::dispatch::operations::mbsnbicoll(e, name, Ptr::new(entry), length)
        );
        if cmp == 0 {
            let next = e.mem.u8(length.wrapping_add(e.mem.u32(slot)));
            if next == b'=' || next == 0 {
                let start = e.mem.u32(ENVIRON);
                return (slot.wrapping_sub(start) as i32) >> 2;
            }
        }
        slot = slot.wrapping_add(4);
    }
}

// Typed from 00ee6976
/// `_copy_environ`: duplicates a null-terminated array of environment strings using `__calloc_crt` and `_strdup`.
pub fn copy_environ(e: &mut Engine, environment: Ptr) -> Ptr {
    let mut source = environment.addr();
    if source == 0 {
        return Ptr::NULL;
    }
    let mut count = 0u32;
    if e.mem.u32(source) != 0 {
        let mut at = source;
        loop {
            at = at.wrapping_add(4);
            count = count.wrapping_add(1);
            if e.mem.u32(at) == 0 {
                break;
            }
        }
    }
    let copy = e
        .call(CALLOC_CRT, &args![count.wrapping_add(1), 4u32])
        .u32();
    if copy == 0 {
        typed_call!(super::FAMILY, 0x00ec_cc55, super::runtime::amsg_exit(e, 9));
    }
    let mut target = copy;
    loop {
        let entry = e.mem.u32(source);
        if entry == 0 {
            break;
        }
        let duplicate = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6c1b,
            crate::dispatch::methods::strdup(e, Ptr::new(entry))
        )
        .addr();
        e.mem.set_u32(target, duplicate);
        target = target.wrapping_add(4);
        source = source.wrapping_add(4);
    }
    e.mem.set_u32(target, 0);
    Ptr::new(copy)
}

// Typed from 00ee69d0
/// `___crtsetenv`: inserts, replaces, or removes a `name=value` entry in `_environ` and optionally updates the Win32 environment.
pub fn crtsetenv(e: &mut Engine, option: Ptr, primary: u32) -> i32 {
    let option_slot = option.addr();
    if option_slot == 0 {
        report_invalid_parameter(e, EINVAL);
        return -1;
    }
    let mut result = 0;
    let string = e.mem.u32(option_slot);
    if string == 0 {
        return setenv_invalid(e);
    }
    let equal = typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_6d2c,
        crate::dispatch::operations::mbschr(e, Ptr::new(string), u32::from(b'='))
    )
    .addr();
    if equal == 0 || string == equal {
        return setenv_invalid(e);
    }
    let remove = e.mem.u8(equal.wrapping_add(1)) == 0;
    let mut environment = e.mem.u32(ENVIRON);
    if environment == e.mem.u32(INITIAL_ENVIRON) {
        environment = typed_call!(
            super::FAMILY,
            0x00ee_6976,
            copy_environ(e, Ptr::new(environment))
        )
        .addr();
        e.mem.set_u32(ENVIRON, environment);
    }
    if environment == 0 {
        if primary != 0 && e.mem.u32(WIDE_ENVIRON) != 0 {
            if typed_call!(super::FAMILY, 0x00ee_63c3, wtomb_environ(e)) != 0 {
                return setenv_invalid(e);
            }
        } else {
            if remove {
                return 0;
            }
            let array = e.call(MALLOC_CRT, &args![4u32]).u32();
            e.mem.set_u32(ENVIRON, array);
            if array == 0 {
                return -1;
            }
            e.mem.set_u32(array, 0);
            if e.mem.u32(WIDE_ENVIRON) == 0 {
                let array = e.call(MALLOC_CRT, &args![4u32]).u32();
                e.mem.set_u32(WIDE_ENVIRON, array);
                if array == 0 {
                    return -1;
                }
                e.mem.set_u32(array, 0);
            }
        }
    }
    let environment = e.mem.u32(ENVIRON);
    if environment == 0 {
        return -1;
    }
    let mut index = typed_call!(
        super::FAMILY,
        0x00ee_6924,
        findenv(e, equal.wrapping_sub(string), Ptr::new(string))
    );
    if index >= 0 && e.mem.u32(environment) != 0 {
        let mut slot = environment.wrapping_add((index as u32).wrapping_mul(4));
        let old = e.mem.u32(slot);
        e.call(FREE, &args![old]);
        if !remove {
            e.mem.set_u32(slot, string);
            e.mem.set_u32(option_slot, 0);
        } else {
            while e.mem.u32(slot) != 0 {
                let next = e.mem.u32(slot.wrapping_add(4));
                e.mem.set_u32(slot, next);
                index = index.wrapping_add(1);
                slot = environment.wrapping_add((index as u32).wrapping_mul(4));
            }
            if (index as u32) < 0x3fff_ffff {
                let current = e.mem.u32(ENVIRON);
                let array = e.call(RECALLOC_CRT, &args![current, index, 4u32]).u32();
                if array != 0 {
                    e.mem.set_u32(ENVIRON, array);
                }
            }
        }
    } else {
        if remove {
            e.call(FREE, &args![string]);
            e.mem.set_u32(option_slot, 0);
            return 0;
        }
        if index < 0 {
            index = index.wrapping_neg();
        }
        let size = index.wrapping_add(2);
        if size < index || (size as u32) >= 0x3fff_ffff {
            return -1;
        }
        let current = e.mem.u32(ENVIRON);
        let array = e.call(RECALLOC_CRT, &args![current, 4u32, size]).u32();
        if array == 0 {
            return -1;
        }
        let slot = array.wrapping_add((index as u32).wrapping_mul(4));
        e.mem.set_u32(slot, string);
        e.mem.set_u32(slot.wrapping_add(4), 0);
        e.mem.set_u32(option_slot, 0);
        e.mem.set_u32(ENVIRON, array);
    }
    if primary != 0 {
        let length = typed_call!(super::FAMILY, 0x00ec_6130, super::string::strlen(e, string));
        let copy = e
            .call(CALLOC_CRT, &args![length.wrapping_add(2), 1u32])
            .u32();
        if copy != 0 {
            let length = typed_call!(super::FAMILY, 0x00ec_6130, super::string::strlen(e, string));
            let failed = typed_call!(
                super::FAMILY,
                0x00ec_65a6,
                super::string_b::strcpy_s(
                    e,
                    Ptr::new(copy),
                    length.wrapping_add(2),
                    Ptr::new(string)
                )
            );
            if failed != 0 {
                typed_call!(super::FAMILY, 0x00ec_7b08, invoke_watson(e, 0, 0, 0, 0, 0));
            }
            let split = copy.wrapping_sub(string).wrapping_add(equal);
            e.mem.set_u8(split, 0);
            let value = if remove { 0 } else { split.wrapping_add(1) };
            if e.call(SET_ENVIRONMENT_VARIABLE_A, &args![copy, value])
                .u32()
                == 0
            {
                result = -1;
                set_errno(e, EILSEQ);
            }
            e.call(FREE, &args![copy]);
        }
    }
    if remove {
        e.call(FREE, &args![string]);
        e.mem.set_u32(option_slot, 0);
    }
    result
}

// Typed from 00ee6c70
/// `_mbschr_l`: locates the first occurrence of multibyte character `character` in `string` under `locale`.
pub fn mbschr_l(e: &mut Engine, string: Ptr, character: u32, locale: u32) -> Ptr {
    e.with_stack(LOCALE_UPDATE_SIZE, |e, update| {
        let update = update.addr();
        typed_call!(
            super::FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let mut at = string.addr();
        if at == 0 {
            report_invalid_parameter(e, EINVAL);
            end_locale_update(e, update);
            return Ptr::NULL;
        }
        let mbcinfo = e.mem.u32(update.wrapping_add(LOCALE_UPDATE_MBCINFO));
        if e.mem.u32(mbcinfo.wrapping_add(8)) == 0 {
            let found = typed_call!(
                super::FAMILY,
                0x00ec_7690,
                super::string::strchr(e, at, character)
            );
            end_locale_update(e, update);
            return Ptr::new(found);
        }
        loop {
            let byte = u32::from(e.mem.u8(at));
            if byte == 0 {
                end_locale_update(e, update);
                if character == byte {
                    return Ptr::new(at);
                }
                return Ptr::NULL;
            }
            let kind = e.mem.u8(byte.wrapping_add(mbcinfo).wrapping_add(0x1d));
            if kind & MBCTYPE_LEAD_BYTE != 0 {
                at = at.wrapping_add(1);
                let trail = u32::from(e.mem.u8(at));
                if trail == 0 {
                    end_locale_update(e, update);
                    return Ptr::NULL;
                }
                if character == ((byte << 8) | trail) {
                    end_locale_update(e, update);
                    return Ptr::new(at.wrapping_sub(1));
                }
            } else if character == byte {
                end_locale_update(e, update);
                return Ptr::new(at);
            }
            at = at.wrapping_add(1);
        }
    })
}

/// CRT functions from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_6e30, strrchr(Ptr, u32) -> Ptr),
        entry!(0x00ec_7750, strstr(Ptr, Ptr) -> Ptr),
        entry!(0x00ec_77e0, allshr(u64, u32) -> u64),
        entry!(0x00ec_7810, allshl(u64, u32) -> u64),
        entry!(0x00ec_7b08, invoke_watson(u32, u32, u32, u32, u32)),
        entry!(0x00ec_7ce3, checked_move(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x00ec_7d50, clock() -> u32),
        entry!(0x00ec_7d95, inittime() -> u32),
        entry!(0x00ec_7dce, strnicmp_l(Ptr, Ptr, u32, u32) -> i32),
        entry!(0x00ec_811d, mbscmp_l(Ptr, Ptr, u32) -> i32),
        entry!(0x00ec_825b, makepath_s(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00ec_8364, mbsicmp_l(Ptr, Ptr, u32) -> i32),
        entry!(0x00ec_bf60, wcsicmp_l(Ptr, Ptr, u32) -> i32),
        entry!(0x00ec_c071, wcsicmp(Ptr, Ptr) -> i32),
        entry!(0x00ee_62bb, mbsnbicoll_l(Ptr, Ptr, u32, u32) -> i32),
        entry!(0x00ee_63c3, wtomb_environ() -> i32),
        entry!(
            0x00ee_6478,
            crt_compare_string_a_stat(Ptr, Ptr, u32, u32, i32, Ptr, i32, u32) -> i32
        ),
        entry!(
            0x00ee_67e8,
            crt_compare_string_a(u32, u32, u32, Ptr, i32, Ptr, i32, u32) -> i32
        ),
        entry!(0x00ee_682a, strnicoll_l(Ptr, Ptr, u32, u32) -> i32),
        entry!(0x00ee_6924, findenv(u32, Ptr) -> i32),
        entry!(0x00ee_6976, copy_environ(Ptr) -> Ptr),
        entry!(0x00ee_69d0, crtsetenv(Ptr, u32) -> i32),
        entry!(0x00ee_6c70, mbschr_l(Ptr, u32, u32) -> Ptr),
    ]
}
