//! Native implementations for `unplaced-b-018` and `unplaced-b-019` (17 functions):
//! C++ runtime string exception helpers, `std::ios_base` and `std::locale` management,
//! wide `_Fiopen`, `_Tolower`/`_Toupper`, CRT atexit/locale cleanup, member-function thunk,
//! SEH translator guard, and try-block range lookup.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

use super::FAMILY;

// ---------------------------------------------------------------------------
// unplaced-b-018 (8 functions: 00ec30b0..00ec3504)
// ---------------------------------------------------------------------------

const STRING_TOO_LONG: u32 = 0x010f_1e18;
const INVALID_STRING_POSITION: u32 = 0x010f_1e28;
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;
const OUT_OF_RANGE_THROW_INFO: u32 = 0x0117_327c;
const STRING_SLOT_SIZE: u32 = 0x28;
const EXCEPTION_SLOT_SIZE: u32 = 0x28;

// Typed from 00ec30b0
/// Constructs and throws `std::length_error("string too long")` via `_CxxThrowException`.
pub fn fn_00ec30b0(e: &mut Engine) {
    e.with_stack(STRING_SLOT_SIZE, |e, message| {
        let msg_addr = message.addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a4c0,
            crate::forms::debug_string::construct_from_text(e, msg_addr, STRING_TOO_LONG)
        );
        e.with_stack(EXCEPTION_SLOT_SIZE, |e, exception| {
            let exc_addr = exception.addr();
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a2e0,
                crate::forms::std_exceptions::length_error_construct(e, exc_addr, msg_addr)
            );
            typed_call!(
                FAMILY,
                0x00ec_7894,
                super::runtime_objects::cxx_throw_exception(
                    e,
                    exc_addr,
                    Ptr::new(LENGTH_ERROR_THROW_INFO),
                )
            );
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

// Typed from 00ec30e8
/// Constructs and throws `std::out_of_range("invalid string position")` via `_CxxThrowException`.
pub fn fn_00ec30e8(e: &mut Engine) {
    e.with_stack(STRING_SLOT_SIZE, |e, message| {
        let msg_addr = message.addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a4c0,
            crate::forms::debug_string::construct_from_text(e, msg_addr, INVALID_STRING_POSITION)
        );
        e.with_stack(EXCEPTION_SLOT_SIZE, |e, exception| {
            let exc_addr = exception.addr();
            typed_call!(
                FAMILY,
                0x00ec_3093,
                super::lifecycle::out_of_range_ctor(e, exception, msg_addr)
            );
            typed_call!(
                FAMILY,
                0x00ec_7894,
                super::runtime_objects::cxx_throw_exception(
                    e,
                    exc_addr,
                    Ptr::new(OUT_OF_RANGE_THROW_INFO),
                )
            );
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

const STANDARD_STREAMS_0126FAFC: u32 = 0x0126_fafc;
const INDEX_COUNTS_0126FB24: u32 = 0x0126_fb24;

// Typed from 00ec31b3
/// Registers `ios` in the standard-stream table (`0126fafc`) under `_Lockit(2)` and increments its slot refcount.
pub fn ios_base_addstd(e: &mut Engine, ios: Ptr) {
    let ios_addr = ios.addr();
    e.with_stack(4, |e, lock| {
        typed_call!(
            FAMILY,
            0x00ec_32e3,
            super::methods::lockit_ctor(e, lock, 2i32)
        );
        e.mem.set_u32(ios_addr + 4, 1);
        loop {
            let index = e.mem.u32(ios_addr + 4);
            let slot = e.mem.u32(
                index
                    .wrapping_mul(4)
                    .wrapping_add(STANDARD_STREAMS_0126FAFC),
            );
            if slot == 0 || slot == ios_addr {
                break;
            }
            e.mem.set_u32(ios_addr + 4, index.wrapping_add(1));
            if e.mem.u32(ios_addr + 4) >= 8 {
                break;
            }
        }
        let index = e.mem.u32(ios_addr + 4);
        e.mem.set_u32(
            index
                .wrapping_mul(4)
                .wrapping_add(STANDARD_STREAMS_0126FAFC),
            ios_addr,
        );
        let index = e.mem.u32(ios_addr + 4);
        let at = index.wrapping_add(INDEX_COUNTS_0126FB24);
        let count = e.mem.u8(at);
        e.mem.set_u8(at, count.wrapping_add(1));
        typed_call!(FAMILY, 0x00ec_330b, super::methods::destruct_12(e, lock));
    });
}

// Typed from 00ec3205
/// Decrements a standard stream's slot count and tidies/deletes its locale when the count hits zero.
pub fn ios_base_dtor(e: &mut Engine, ios: Ptr) {
    let base = ios.addr();
    if e.mem.u32(base + 4) != 0 {
        let index = e.mem.u32(base + 4);
        let count = e.mem.u8(index.wrapping_add(INDEX_COUNTS_0126FB24));
        e.mem.set_u8(
            index.wrapping_add(INDEX_COUNTS_0126FB24),
            count.wrapping_sub(1),
        );
        let index = e.mem.u32(base + 4);
        if e.mem.i8(index.wrapping_add(INDEX_COUNTS_0126FB24)) > 0 {
            return;
        }
    }
    typed_call!(
        FAMILY,
        0x00ec_3147,
        super::object_callbacks::ios_base_tidy(e, ios);
        inline
    );
    let owned = e.mem.u32(base + 0x24);
    if owned != 0 {
        typed_call!(
            FAMILY,
            0x00ec_3192,
            super::methods::destruct_11(e, Ptr::new(owned), 1u32)
        );
    }
}

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const COUNTER_011C15E4: u32 = 0x011c_15e4;
const MUTEX_OBJECTS_START: u32 = 0x0126_fb30;
const MUTEX_OBJECTS_END: u32 = 0x0126_fb90;

// Typed from 00ec3289
/// Initializes the four CRT lock critical sections at `0126fb30` when `InterlockedIncrement(&011c15e4)` reaches 0.
pub fn fn_00ec3289(e: &mut Engine, this: Ptr) -> Ptr {
    if e.call(INTERLOCKED_INCREMENT, &args![COUNTER_011C15E4])
        .u32()
        == 0
    {
        let mut object = MUTEX_OBJECTS_START;
        loop {
            typed_call!(FAMILY, 0x00ec_3acf, super::forward::mtxinit(e, object));
            object += 0x18;
            if (object as i32) >= MUTEX_OBJECTS_END as i32 {
                break;
            }
        }
    }
    this
}

// Typed from 00ec32ba
/// Destroys the four CRT lock critical sections at `0126fb30` when `InterlockedDecrement(&011c15e4)` drops below 0.
pub fn fn_00ec32ba(e: &mut Engine) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![COUNTER_011C15E4])
        .i32();
    if count >= 0 {
        return;
    }
    let mut object = MUTEX_OBJECTS_START;
    loop {
        typed_call!(
            FAMILY,
            0x00ec_3adf,
            super::forward::forward_delete_critical_section_2(e, object)
        );
        object += 0x18;
        if (object as i32) >= MUTEX_OBJECTS_END as i32 {
            break;
        }
    }
}

const VALID_MODES_010F1E48: u32 = 0x010f_1e48;
const VALID_MODES_010F1E4C: u32 = 0x010f_1e4c;
const MODE_TEXTS_011C15EC: u32 = 0x011c_15ec;
const READ_MODE_TEXT_010F1E44: u32 = 0x010f_1e44;
const FCLOSE: u32 = 0x00ec_9907;
const FREE: u32 = 0x00ec_d291;

// Typed from 00ec3322
/// Opens a wide-character stream path with `ios::openmode` translation, handling `noreplace` and `ate`.
pub fn fiopen_wide(e: &mut Engine, name: Ptr, mode: u32, protection: u32) -> u32 {
    let ate = mode & 4;
    let no_replace = mode & 0x80;
    let mut mode = mode;
    if mode & 0x40 != 0 {
        mode |= 1;
    }
    if mode & 8 != 0 {
        mode |= 2;
    }
    let wanted = mode & 0xffff_ff3b;
    let mut index = 0u32;
    let mut candidate = 1u32;
    while candidate != wanted {
        candidate = e.mem.u32(VALID_MODES_010F1E4C + 4 * index);
        index += 1;
        if candidate == 0 {
            break;
        }
    }
    let slot = index << 2;
    if e.mem.u32(VALID_MODES_010F1E48 + slot) == 0 {
        return 0;
    }
    if no_replace != 0 && mode & 1 != 0 {
        let existing = typed_call!(
            crate::crt::FAMILY,
            0x00ec_ef9e,
            crate::crt::sbh::tmpfile_helper(e, name.addr(), READ_MODE_TEXT_010F1E44, protection)
        );
        if existing != 0 {
            e.call(FCLOSE, &args![existing]);
            return 0;
        }
    }
    let text = e.mem.u32(MODE_TEXTS_011C15EC + slot);
    let file = typed_call!(
        crate::crt::FAMILY,
        0x00ec_ef9e,
        crate::crt::sbh::tmpfile_helper(e, name.addr(), text, protection)
    );
    if file == 0 {
        return 0;
    }
    if ate != 0
        && typed_call!(
            crate::crt::FAMILY,
            0x00ec_b65a,
            crate::crt::stdio_b::fseek(e, Ptr::new(file), 0u32, 2u32)
        ) != 0
    {
        e.call(FCLOSE, &args![file]);
        return 0;
    }
    file
}

// Typed from 00ec3504
/// Releases and deletes each facet in a `_Locimp` facet array under `_Lockit(0)` and frees the array.
pub fn locimp_dtor(e: &mut Engine, locimp: Ptr) {
    e.with_stack(4, |e, lock| {
        typed_call!(
            FAMILY,
            0x00ec_32e3,
            super::methods::lockit_ctor(e, lock, 0i32)
        );
        let base = locimp.addr();
        let mut index = e.mem.u32(base + 0xc);
        while index > 0 {
            index -= 1;
            let slot = e.mem.u32(base + 8).wrapping_add(index.wrapping_mul(4));
            if e.mem.u32(slot) != 0 {
                let facet = e.mem.u32(slot);
                let delete = typed_call!(
                    crate::facegen::FAMILY,
                    0x00ac_b770,
                    crate::facegen::streambuf::facet_decref(e, Ptr::new(facet))
                )
                .addr();
                if delete != 0 {
                    e.vcall(delete, 0, &args![1u32]);
                }
            }
        }
        let facets = e.mem.u32(base + 8);
        e.call(FREE, &args![facets]);
        typed_call!(FAMILY, 0x00ec_330b, super::methods::destruct_12(e, lock));
    });
}

// ---------------------------------------------------------------------------
// unplaced-b-019 (9 functions: 00ec36a6..00ec3f12)
// ---------------------------------------------------------------------------

const GLOBAL_LOCALE_0126FB98: u32 = 0x0126_fb98;
const CLASSIC_LOCALE_0126FB9C: u32 = 0x0126_fb9c;
const CLASSIC_LOCALE_0126FBB4: u32 = 0x0126_fbb4;
const CLASSIC_LOCALE_NAME_01063D10: u32 = 0x0106_3d10;

// Typed from 00ec36a6
/// Lazily constructs and installs the global classic `std::locale::_Locimp` under `_Lockit(0)`.
pub fn locale_init(e: &mut Engine) -> Ptr {
    let current = e.mem.u32(GLOBAL_LOCALE_0126FB98);
    if current != 0 {
        return Ptr::new(current);
    }
    e.with_stack(4, |e, lock| {
        typed_call!(
            FAMILY,
            0x00ec_32e3,
            super::methods::lockit_ctor(e, lock, 0i32)
        );
        let mut locimp = e.mem.u32(GLOBAL_LOCALE_0126FB98);
        if locimp == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x34u32)
            )
            .addr();
            locimp = if block != 0 {
                typed_call!(
                    FAMILY,
                    0x00ec_35ff,
                    super::lifecycle::locimp_ctor(e, Ptr::new(block), 0u32)
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                FAMILY,
                0x00ec_34da,
                super::methods::set_global_locale(e, locimp)
            );
            e.mem.set_u32(locimp.wrapping_add(0x10), 0x3f);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a640,
                crate::forms::debug_string::assign_text(
                    e,
                    locimp.wrapping_add(0x18),
                    CLASSIC_LOCALE_NAME_01063D10,
                )
            );
            e.mem.set_u32(CLASSIC_LOCALE_0126FB9C, locimp);
            typed_call!(
                crate::facegen::FAMILY,
                0x00ac_e790,
                crate::facegen::streambuf::facet_incref(e, Ptr::new(locimp))
            );
            let classic = e.mem.u32(CLASSIC_LOCALE_0126FB9C);
            e.mem.set_u32(CLASSIC_LOCALE_0126FBB4, classic);
        }
        typed_call!(FAMILY, 0x00ec_330b, super::methods::destruct_12(e, lock));
        Ptr::new(locimp)
    })
}

fn map_locale_case(
    e: &mut Engine,
    c: i32,
    ctype: Ptr,
    kind_bit: u8,
    flags: u32,
    to_upper: bool,
    ascii_first: i32,
    ascii_shift: i32,
) -> i32 {
    let ctype_addr = ctype.addr();
    let (handle, codepage) = if ctype_addr == 0 {
        let locale = typed_call!(
            crate::crt::FAMILY,
            0x00ed_0cb9,
            crate::crt::glue::lc_handle_func(e)
        );
        let handle = e.mem.u32(locale + 8);
        let cp = typed_call!(
            crate::crt::FAMILY,
            0x00ed_0c93,
            crate::crt::time::lc_codepage_func(e)
        );
        (handle, cp)
    } else {
        (e.mem.u32(ctype_addr), e.mem.u32(ctype_addr + 4))
    };
    if handle == 0 {
        return if (c.wrapping_sub(ascii_first) as u32) <= 0x19 {
            c.wrapping_add(ascii_shift)
        } else {
            c
        };
    }
    if (c as u32) < 0x100 {
        if ctype_addr == 0 {
            let matches = if to_upper {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_87e1,
                    crate::crt::misc5::islower(e, c as u32)
                )
            } else {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_8762,
                    crate::crt::misc5::isupper(e, c as u32)
                )
            };
            if matches == 0 {
                return c;
            }
        } else {
            let table = e.mem.u32(ctype_addr + 8);
            if e.mem.u8(table.wrapping_add((c as u32).wrapping_mul(2))) & kind_bit == 0 {
                return c;
            }
        }
    }
    let high = c >> 8;
    let high_byte = high.to_le_bytes()[0];
    let low_byte = c.to_le_bytes()[0];
    let lead = if ctype_addr == 0 {
        let table = typed_call!(
            crate::crt::FAMILY,
            0x00ed_08c8,
            crate::crt::glue::pctype_func(e)
        );
        u32::from(e.mem.u16(table.wrapping_add(u32::from(high_byte) * 2))) & 0x8000
    } else {
        let table = e.mem.u32(ctype_addr + 8);
        let entry = i32::from(e.mem.i16(table.wrapping_add(u32::from(high_byte) * 2))) as u32;
        (entry >> 15) & 1
    };
    e.with_stack(8, |e, locals| {
        let source = locals.addr();
        let result = source + 4;
        e.mem.set_u32(source, ctype_addr);
        let count = if lead != 0 {
            e.mem.set_u8(source, high_byte);
            e.mem.set_u8(source + 1, low_byte);
            e.mem.set_u8(source + 2, 0);
            2u32
        } else {
            e.mem.set_u8(source, low_byte);
            e.mem.set_u8(source + 1, 0);
            1u32
        };
        let mapped = typed_call!(
            crate::crt::FAMILY,
            0x00ed_0883,
            crate::crt::stat::crt_lc_map_string_a(
                e, 0u32, handle, flags, source, count, result, 3u32, codepage, 1u32
            )
        );
        match mapped {
            0 => c,
            1 => i32::from(e.mem.u8(result)),
            _ => (i32::from(e.mem.u8(result)) << 8) | i32::from(e.mem.u8(result + 1)),
        }
    })
}

// Typed from 00ec379c
/// Maps character `c` to lowercase using `ctype` (or the current CRT locale) via `__crtLCMapStringA`.
pub fn tolower_ctype(e: &mut Engine, c: i32, ctype: Ptr) -> i32 {
    map_locale_case(e, c, ctype, 1, 0x100, false, 0x41, 0x20)
}

// Typed from 00ec3909
/// Maps character `c` to uppercase using `ctype` (or the current CRT locale) via `__crtLCMapStringA`.
pub fn toupper_ctype(e: &mut Engine, c: i32, ctype: Ptr) -> i32 {
    map_locale_case(e, c, ctype, 2, 0x200, true, 0x61, -0x20)
}

const STREAM_0126FC10: u32 = 0x0126_fc10;
const SOURCE_0126FC50: u32 = 0x0126_fc50;
const STREAM_POINTER_0126FC54: u32 = 0x0126_fc54;
const FIELD_BASE_0126FC3C: u32 = 0x0126_fc3c;

// Typed from 00ec3a1b
/// Links the static stream object at `0126fc10` via its virtual-base table offset and marks bit 1 of its state flags.
pub fn fn_00ec3a1b(e: &mut Engine, this: u32) -> u32 {
    let value = e.mem.u32(SOURCE_0126FC50);
    let vbtable = e.mem.u32(STREAM_0126FC10);
    e.mem.set_u32(STREAM_POINTER_0126FC54, STREAM_0126FC10);
    let offset = e.mem.u32(vbtable + 4);
    e.mem
        .set_u32(offset.wrapping_add(FIELD_BASE_0126FC3C), value);
    let vbtable = e.mem.u32(STREAM_0126FC10);
    let offset = e.mem.u32(vbtable + 4);
    let state = offset.wrapping_add(STREAM_0126FC10).wrapping_add(0x10);
    let flags = e.mem.u32(state);
    e.mem.set_u32(state, flags | 2);
    this
}

const ATEXIT_FREE_011C165C: u32 = 0x011c_165c;
const ATEXIT_TABLE_0126FC6C: u32 = 0x0126_fc6c;

// Typed from 00ec3b4f
/// Drains and invokes remaining registered `std::_Atexit` callbacks from index `[011c165c]` up to 10.
pub fn fn_00ec3b4f(e: &mut Engine) {
    let mut index = e.mem.u32(ATEXIT_FREE_011C165C);
    while index < 10 {
        let slot = ATEXIT_TABLE_0126FC6C + index * 4;
        let function = e.mem.u32(slot);
        index += 1;
        e.mem.set_u32(ATEXIT_FREE_011C165C, index);
        if function != 0 {
            let target = e.mem.u32(slot);
            e.call(target, &args![]);
            index = e.mem.u32(ATEXIT_FREE_011C165C);
        }
    }
}

const INTERLOCKED_EXCHANGE: u32 = 0x00fd_f0e4;
const LISTS_0126FC98: u32 = 0x0126_fc98;
const LISTS_END_0126FD90: u32 = 0x0126_fd90;

// Typed from 00ec3b5a
/// Atomically takes and frees every linked locale list between `0126fc98` and `0126fd90`.
pub fn fn_00ec3b5a(e: &mut Engine) {
    let mut head = LISTS_0126FC98;
    loop {
        let mut node = e.call(INTERLOCKED_EXCHANGE, &args![head, 0u32]).u32();
        while node != 0 {
            let word = e.mem.u32(node + 8);
            let next = e.mem.u32(node);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_f80b,
                crate::crt::locale2::free_locale(e, word)
            );
            e.call(FREE, &args![node]);
            node = next;
        }
        head += 4;
        if (head as i32) >= LISTS_END_0126FD90 as i32 {
            return;
        }
    }
}

// Typed from 00ec3cd8
/// Dispatches `_CallMemberFunction` by invoking `words[1]` as a thiscall with `words[0]` and `words[2..]`.
pub fn call_member_function_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let mut call_words = Vec::with_capacity(words.len() - 1);
    call_words.push(words[0]);
    call_words.extend_from_slice(&words[2..]);
    e.call(words[1], &call_words)
}

const GET_CONTINUATION_CODE: u32 = 0x123;

// Typed from 00ec3e73
/// Handles structured exceptions inside `_CallSETranslator`, returning 1 during unwind or dispatching the C++ handler.
pub fn translator_guard_handler(
    e: &mut Engine,
    record: Ptr,
    guard: Ptr,
    context: Ptr,
    _unused_3: u32,
) -> u32 {
    let node = guard.addr();
    let cookie = e.mem.u32(node + 8) ^ node;
    typed_call!(
        FAMILY,
        0x00ec_408c,
        super::methods::security_check_cookie(e, cookie)
    );
    if e.mem.u32(record.addr() + 4) & 0x66 != 0 {
        e.mem.set_u32(node + 0x24, 1);
        return 1;
    }
    let frame = e.mem.u32(node + 0x10);
    let info = e.mem.u32(node + 0xc);
    let level = e.mem.u32(node + 0x14);
    let catch_frame = e.mem.u32(node + 0x18);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_eeb8,
        crate::crt::cxxframe::internal_cxx_frame_handler(
            e,
            record.addr(),
            frame,
            context.addr(),
            0u32,
            info,
            level,
            catch_frame,
            1u32,
        )
    );
    if e.mem.u32(node + 0x24) == 0 {
        typed_call!(
            FAMILY,
            0x00ec_3cdf,
            super::methods::unwind_nested_frames(e, guard, record)
        );
    }
    let continuation = e.with_stack(4, |e, local| {
        typed_call!(
            FAMILY,
            0x00ec_3d9c,
            super::object_callbacks::call_se_translator(
                e,
                Ptr::new(GET_CONTINUATION_CODE),
                local,
                Ptr::new(0),
                0u32,
                0u32,
                0u32,
                0u32,
            );
            inline
        );
        e.mem.u32(local.addr())
    });
    panic!(
        "TranslatorGuardHandler (00ec3e73) reached its stack switch to {continuation:#010x} \
         (ESP={:#010x}, EBP={:#010x})",
        e.mem.u32(node + 0x1c),
        e.mem.u32(node + 0x20),
    );
}

// Typed from 00ec3f12
/// Finds the try-block range for `level` and `state` in `info`'s try map, writing `*start` and `*end`.
pub fn get_range_of_trys_to_check(
    e: &mut Engine,
    info: Ptr,
    level: i32,
    state: i32,
    start: Ptr,
    end: Ptr,
) -> u32 {
    let info_addr = info.addr();
    let map = e.mem.u32(info_addr + 0x10);
    let count = e.mem.u32(info_addr + 0xc);
    let mut index = count as i32;
    let mut last = count;
    let mut previous = index;
    let mut level = level;
    while level >= 0 {
        if index == -1 {
            typed_call!(
                crate::crt::FAMILY,
                0x00ed_1500,
                crate::crt::misc4::inconsistency(e)
            );
        }
        index -= 1;
        let entry = (index as u32).wrapping_mul(0x14).wrapping_add(map);
        let inside = e.mem.i32(entry + 4) < state && state <= e.mem.i32(entry + 8);
        if inside || index == -1 {
            level -= 1;
            last = previous as u32;
            previous = index;
        }
    }
    let first = index.wrapping_add(1) as u32;
    e.mem.set_u32(start.addr(), first);
    e.mem.set_u32(end.addr(), last);
    if last > e.mem.u32(info_addr + 0xc) || first > last {
        typed_call!(
            crate::crt::FAMILY,
            0x00ed_1500,
            crate::crt::misc4::inconsistency(e)
        );
    }
    first.wrapping_mul(0x14).wrapping_add(map)
}

/// Registered native functions for `unplaced-b-018` and `unplaced-b-019` (17 entries).
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_30b0, fn_00ec30b0()),
        entry!(0x00ec_30e8, fn_00ec30e8()),
        entry!(0x00ec_31b3, ios_base_addstd(Ptr)),
        entry!(0x00ec_3205, ios_base_dtor(Ptr)),
        entry!(0x00ec_3289, fn_00ec3289(Ptr) -> Ptr),
        entry!(0x00ec_32ba, fn_00ec32ba()),
        entry!(0x00ec_3322, fiopen_wide(Ptr, u32, u32) -> u32),
        entry!(0x00ec_3504, locimp_dtor(Ptr)),
        entry!(0x00ec_36a6, locale_init() -> Ptr),
        entry!(0x00ec_379c, tolower_ctype(i32, Ptr) -> i32),
        entry!(0x00ec_3909, toupper_ctype(i32, Ptr) -> i32),
        entry!(0x00ec_3a1b, fn_00ec3a1b(u32) -> u32),
        entry!(0x00ec_3b4f, fn_00ec3b4f()),
        entry!(0x00ec_3b5a, fn_00ec3b5a()),
        (0x00ec_3cd8, call_member_function_entry as AbiFn),
        entry!(0x00ec_3e73, translator_guard_handler(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00ec_3f12, get_range_of_trys_to_check(Ptr, i32, i32, Ptr, Ptr) -> u32),
    ]
}
