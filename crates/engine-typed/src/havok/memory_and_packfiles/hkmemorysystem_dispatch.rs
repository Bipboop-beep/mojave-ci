use engine_core::prelude::*;
const FORMAT_AVAILABLE: u32 = 0x010c_8fc0;

const FORMAT_FREE: u32 = 0x010c_8f68;

const FORMAT_NAME: u32 = 0x010c_9078;

const FORMAT_OVERHEAD: u32 = 0x010c_8fe0;

const FORMAT_PEAK: u32 = 0x010c_8f3c;

const FORMAT_RESERVED: u32 = 0x010c_902c;

const FORMAT_SOFT_LIMIT: u32 = 0x010c_900c;

const FORMAT_TOTAL_SIZE: u32 = 0x010c_9058;

const FORMAT_USED: u32 = 0x010c_8f94;

const HUNDRED: u32 = 0x0101_7a40;

const PRINTF: u32 = 0x00cc_0410;

use crate::havok::data_objects::fild_unsigned;

use crate::havok::axis_selection_helpers::support_96_nothing_beyond_the_record_is_written_sdk::fistp_truncate_low as fistp_truncated_low_word;

// Typed from 00cbc000
pub fn print_detailed_statistics(
    e: &mut Engine,
    statistics: Ptr,
    soft_limit: u32,
    stream: u32,
    label: u32,
) {
    let base = statistics.addr();
    let words = [
        e.mem.u32(base),
        e.mem.u32(base + 4),
        e.mem.u32(base + 8),
        e.mem.u32(base + 0xc),
    ];
    let total = words[0].max(words[1]);
    let free = total.wrapping_sub(words[1]).wrapping_sub(words[3]);
    let used = words[1].wrapping_add(words[3]);
    let free_bits = store_float(f64::from(free as i32));
    let ratio_bits = store_float(x87_div(x87_load32(free_bits), fild_unsigned(e, used)));
    let mut limit = soft_limit;
    if limit == 0 || limit == 0x7fff_ffff {
        limit = total;
    }
    let limit_bits = store_float(fild_unsigned(e, limit));
    let remainder = x87_sub(1.0, x87_load32(ratio_bits));
    let scaled = x87_mul(remainder, x87_m32(limit_bits));
    let truncated = fistp_truncated_low_word(scaled);
    let beyond_limit = total.wrapping_sub(limit);
    let smaller = limit.min(truncated);
    let hundred = e.mem.f64(HUNDRED);
    let percent_bits = store_float(x87_div(hundred, fild_unsigned(e, smaller)));
    e.call(PRINTF, &args![stream, FORMAT_NAME, label]);
    e.call(PRINTF, &args![stream, FORMAT_TOTAL_SIZE, total]);
    if limit < total {
        let reserved = x87_div(
            x87_mul(fild_unsigned(e, beyond_limit), hundred),
            fild_unsigned(e, truncated),
        );
        e.call(
            PRINTF,
            &args![stream, FORMAT_RESERVED, beyond_limit, reserved],
        );
        e.call(PRINTF, &args![stream, FORMAT_SOFT_LIMIT, limit]);
    }
    let overhead = x87_div(x87_mul(x87_load32(free_bits), hundred), x87_m32(limit_bits));
    e.call(PRINTF, &args![stream, FORMAT_OVERHEAD, free, overhead]);
    e.call(PRINTF, &args![stream, FORMAT_AVAILABLE, truncated]);
    for (word, format) in [
        (words[1], FORMAT_USED),
        (words[3], FORMAT_FREE),
        (words[2], FORMAT_PEAK),
    ] {
        let shown = x87_mul(fild_unsigned(e, word), x87_m32(percent_bits));
        e.call(PRINTF, &args![stream, format, word, shown]);
    }
}

use engine_core::x87::x87_store32 as store_float;
