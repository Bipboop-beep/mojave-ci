//! The runtime pieces of the translation's `units/crt/misc6.rs` (batch core-012): the wide
//! comparisons `wcsncmp`, `_wcsnicmp` and `_wcsnicmp_l`; the C++ exception helpers `__TypeMatch`,
//! `__AdjustPointer`, `IsInExceptionSpec`, the "processing a throw" test (`00ece56e`),
//! `__DestructExceptionObject` with its `__except` filter, and `__CxxUnhandledExceptionFilter`;
//! `_calloc_impl`; and the start-up's command line and environment: `_wincmdln`, `parse_cmdline`
//! and `_setenvp` (LIBCMT of MSVC 2008).
//!
//! HeapReplacer can replace `calloc` and `_recalloc`, so `wrapped` registers their fallbacks.
//!
//! The SEH frames of `__DestructExceptionObject` and `_calloc_impl` are not modelled, as in the
//! translations: no guest exception unwinds through them. `_calloc_impl` calls its heap lock's
//! `__finally` block (`00ee16de`) where the exe leaves the locked part. `IsInExceptionSpec` and
//! `parse_cmdline` take register arguments in the exe (`EDI`; `EDX` and `EDI`); here they are their
//! first words, as in their translations.
//!
//! No floats.

use super::{low_byte, low_half, signed, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `EINVAL` and `ENOMEM`.
const EINVAL: u32 = 0x16;
const ENOMEM: u32 = 0xc;
/// `__locale_changed` (`0126fdf4`).
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
/// The MSVC C++ exception code (`'msc' | 0xE0000000`).
const CXX_EXCEPTION: u32 = 0xe06d_7363;
/// The `HeapAlloc` import slot (`00fdf1a0`, stdcall: heap, flags, size).
const HEAP_ALLOC: u32 = 0x00fd_f1a0;
/// `__active_heap` (`01270948`, 3 for the small-block heap), `__sbh_threshold` (`01270938`),
/// `_crtheap` (`012705bc`) and `_newmode` (`01270730`).
const ACTIVE_HEAP: u32 = 0x0127_0948;
const SBH_THRESHOLD: u32 = 0x0127_0938;
const CRT_HEAP: u32 = 0x0127_05bc;
const NEW_MODE: u32 = 0x0127_0730;
/// The largest size the heap gives.
const HEAP_MAX: u32 = 0xffff_ffe0;
/// `__mbctype_initialized` (`01271a90`), `___initmbctable` (`00ed417e`, no arguments), `_acmdln`
/// (`01271a98`) and the empty text `_wincmdln` falls back to (`01011584`).
const MBCTYPE_INITIALIZED: u32 = 0x0127_1a90;
const ACMDLN: u32 = 0x0127_1a98;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `_aenvptr` (`0126fdac`), `_environ` (`0126fdc8`), `__env_initialized` (`01271a84`);
/// `_calloc_crt` (`00ed0d24`, overridable: count, size), `__invoke_watson` (`00ec7b08`, five words)
/// and `free` (`00ecd291`, overridable), cdecl.
const AENVPTR: u32 = 0x0126_fdac;
const ENVIRON: u32 = 0x0126_fdc8;
const ENV_INITIALIZED: u32 = 0x0127_1a84;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const FREE: u32 = 0x00ec_d291;

/// `errno` set to `code`, then the invalid-parameter report with five zeros.
fn invalid(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// The inlined ASCII lowering: `A` to `Z` plus 0x20.
fn ascii_lower(c: u16) -> u16 {
    if (0x41..=0x5a).contains(&c) {
        c + 0x20
    } else {
        c
    }
}

/// The difference of two units, zero-extended, the first minus the second.
fn difference(a: u16, b: u16) -> i32 {
    signed(u32::from(a).wrapping_sub(u32::from(b)))
}

// ---- The wide comparisons ----

// Typed from 00ee5a8b
/// `wcsncmp`, cdecl: first, second, count. 0 for a zero count; otherwise the units are walked while
/// the count (counted down first) stays nonzero, the first's unit is not 0 and both are equal; the
/// difference of the units where it stopped is answered.
pub fn wcsncmp(e: &mut Engine, first: u32, second: u32, count: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    let (mut a, mut b, mut n) = (first, second, count);
    loop {
        n -= 1;
        if n == 0 {
            break;
        }
        let c = e.mem.u16(a);
        if c == 0 || c != e.mem.u16(b) {
            break;
        }
        a = a.wrapping_add(2);
        b = b.wrapping_add(2);
    }
    difference(e.mem.u16(a), e.mem.u16(b))
}

/// The walk `_wcsnicmp` and `_wcsnicmp_l` share, with `lower` for each unit: both lowered, the
/// pointers moved on and the count counted down; it goes on while the count is not 0, the first's
/// lowered unit is not 0 and both are equal. Answers the difference of the last pair.
fn walk_lowered(
    e: &mut Engine,
    first: u32,
    second: u32,
    count: u32,
    mut lower: impl FnMut(&mut Engine, u16) -> u16,
) -> i32 {
    let (mut a, mut b, mut n) = (first, second, count);
    loop {
        let x = lower(e, e.mem.u16(a));
        let y = lower(e, e.mem.u16(b));
        a = a.wrapping_add(2);
        b = b.wrapping_add(2);
        n = n.wrapping_sub(1);
        if n == 0 || x == 0 || x != y {
            return difference(x, y);
        }
    }
}

// Typed from 00ee58fb
/// `_wcsnicmp_l`, cdecl: first, second, count, locale. 0 for a zero count; a null string reports
/// `EINVAL` and answers 0x7fffffff. Otherwise, with the locale taken (`_LocaleUpdate` on a local),
/// a locale without an `LC_CTYPE` handle (+0x14 of its info) lowers in ASCII, any other with
/// `_towlower_l` on each unit; the difference of the last pair is answered, and the update's
/// own-locale bit given back.
pub fn wcsnicmp_l(e: &mut Engine, first: u32, second: u32, count: u32, locale: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    if first == 0 || second == 0 {
        invalid(e, EINVAL);
        return 0x7fff_ffff;
    }
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let info = e.mem.u32(update);
        let result = if e.mem.u32(info.wrapping_add(0x14)) == 0 {
            walk_lowered(e, first, second, count, |_, c| ascii_lower(c))
        } else {
            walk_lowered(e, first, second, count, |e, c| {
                let lowered: u32 = typed_call!(
                    FAMILY,
                    0x00ed_d3f0,
                    super::locale3::towlower_l(e, u32::from(c), update)
                );
                low_half(lowered)
            })
        };
        if e.mem.u8(update + 0xc) != 0 {
            let thread = e.mem.u32(update + 8);
            let own = e.mem.u32(thread.wrapping_add(0x70)) & 0xffff_fffd;
            e.mem.set_u32(thread.wrapping_add(0x70), own);
        }
        result
    })
}

// Typed from 00ee59e5
/// `_wcsnicmp`, cdecl: first, second, count. Once the locale has changed, `_wcsnicmp_l` with a null
/// locale. Otherwise 0 for a zero count, `EINVAL` and 0x7fffffff for a null string, else the ASCII
/// comparison.
pub fn wcsnicmp(e: &mut Engine, first: u32, second: u32, count: u32) -> i32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return typed_call!(
            FAMILY,
            0x00ee_58fb,
            wcsnicmp_l(e, first, second, count, 0u32)
        );
    }
    if count == 0 {
        return 0;
    }
    if first == 0 || second == 0 {
        invalid(e, EINVAL);
        return 0x7fff_ffff;
    }
    walk_lowered(e, first, second, count, |_, c| ascii_lower(c))
}

// ---- The C++ exception helpers ----

// Typed from 00ece322
/// `__TypeMatch`, cdecl: handler type, catchable type, throw information. 1 for a catch-all (no type
/// descriptor at +4, or an empty name at descriptor +8). Otherwise 0 when the descriptors differ
/// and their names compare unequal (`strcmp`), when the catchable type is by reference (bit 1 of its
/// attributes) and the handler is not (bit 3), or when the thrown object is const (bit 0 of the
/// throw attributes) or volatile (bit 1) and the handler is not; else 1.
pub fn type_match(e: &mut Engine, handler: u32, catchable: u32, throw_info: u32) -> u32 {
    let descriptor = e.mem.u32(handler.wrapping_add(4));
    if descriptor == 0 {
        return 1;
    }
    let name = descriptor.wrapping_add(8);
    if e.mem.u8(name) == 0 {
        return 1;
    }
    let other = e.mem.u32(catchable.wrapping_add(4));
    if descriptor != other {
        let unequal: i32 = typed_call!(
            FAMILY,
            0x00ec_6da0,
            super::string::strcmp(e, name, other.wrapping_add(8))
        );
        if unequal != 0 {
            return 0;
        }
    }
    if e.mem.u8(catchable) & 2 != 0 && e.mem.u8(handler) & 8 == 0 {
        return 0;
    }
    let attributes = low_byte(e.mem.u32(throw_info));
    if attributes & 1 != 0 && e.mem.u8(handler) & 1 == 0 {
        return 0;
    }
    if attributes & 2 != 0 && e.mem.u8(handler) & 2 == 0 {
        return 0;
    }
    1
}

// Typed from 00ece545
/// `__AdjustPointer`, cdecl: object, `PMD`. The object plus `mdisp` (+0); when `pdisp` (+4) is not
/// negative, plus the word at `vdisp` (+8) in the virtual base table the object holds at `pdisp`,
/// plus `pdisp`.
pub fn adjust_pointer(e: &mut Engine, object: u32, pmd: u32) -> u32 {
    let mut adjusted = e.mem.u32(pmd).wrapping_add(object);
    let pdisp = e.mem.u32(pmd.wrapping_add(4));
    if signed(pdisp) >= 0 {
        let vdisp = e.mem.u32(pmd.wrapping_add(8));
        let table = e.mem.u32(pdisp.wrapping_add(object));
        let offset = e.mem.u32(table.wrapping_add(vdisp)).wrapping_add(pdisp);
        adjusted = adjusted.wrapping_add(offset);
    }
    adjusted
}

/// The thread's data block (`_getptd`).
fn ptd(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e))
}

// Typed from 00ece56e
/// The "processing a throw" test (cdecl, no arguments): whether the thread's `_ProcessingThrow`
/// (`_getptd() + 0x90`) is not 0, in `AL`.
pub fn processing_throw(e: &mut Engine) -> u8 {
    let block = ptd(e);
    u8::from(e.mem.u32(block.wrapping_add(0x90)) != 0)
}

// Typed from 00ece581
/// `IsInExceptionSpec`: the exception specification (`EDI` in the exe), then the stack word, the
/// exception record. A null specification calls `_inconsistency` and `terminate` (neither returns
/// in the exe; the code after them is the main path). Each of the specification's handler types
/// (+0 the count, +4 the 16-byte entries) is matched (`__TypeMatch`, the throw information read
/// again each time) against the thrown object's catchable types (the record's throw information
/// +0x1c, its array at +0xc: a count, then the types) until one matches; the outer walk always goes
/// on to the end. Answers in `AL` whether any matched.
pub fn is_in_exception_spec(e: &mut Engine, spec: u32, record: u32) -> u8 {
    if spec == 0 {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
    }
    let mut found = 0u8;
    let mut index = 0u32;
    if signed(e.mem.u32(spec)) <= 0 {
        return found;
    }
    loop {
        let throw_info = e.mem.u32(record.wrapping_add(0x1c));
        let array = e.mem.u32(throw_info.wrapping_add(0xc));
        let mut left = signed(e.mem.u32(array));
        let mut slot = array.wrapping_add(4);
        if left > 0 {
            let offset = index << 4;
            loop {
                let throw_info = e.mem.u32(record.wrapping_add(0x1c));
                let catchable = e.mem.u32(slot);
                let handler = e.mem.u32(spec.wrapping_add(4)).wrapping_add(offset);
                let matched: u32 = typed_call!(
                    FAMILY,
                    0x00ec_e322,
                    type_match(e, handler, catchable, throw_info)
                );
                if matched != 0 {
                    found = 1;
                    break;
                }
                left = left.wrapping_sub(1);
                slot = slot.wrapping_add(4);
                if left <= 0 {
                    break;
                }
            }
        }
        index = index.wrapping_add(1);
        if signed(index) >= signed(e.mem.u32(spec)) {
            return found;
        }
    }
}

// Typed from 00ece4f0
/// `__DestructExceptionObject`, cdecl: exception record, throw flag. For a C++ exception (code
/// 0xe06d7363) whose throw information (+0x1c) names a destructor (+4), the destructor runs on the
/// thrown object (+0x18) through `_CallMemberFunction0`. The `__except` around it (its filter
/// `00ece533` takes what the destructor throws when the throw flag is set, its handler calls
/// `terminate`) is not modelled: no guest exception reaches it.
pub fn destruct_exception_object(e: &mut Engine, record: u32, _throw_flag: u32) {
    if record == 0 || e.mem.u32(record) != CXX_EXCEPTION {
        return;
    }
    let throw_info = e.mem.u32(record.wrapping_add(0x1c));
    if throw_info == 0 {
        return;
    }
    let destructor = e.mem.u32(throw_info.wrapping_add(4));
    if destructor == 0 {
        return;
    }
    let object = e.mem.u32(record.wrapping_add(0x18));
    typed_call!(FAMILY,0x00ec_3cd8,super::misc6::call_member(e,&args![object, destructor]); words object, destructor);
}

// Typed from 00ece533
/// The `__except` filter of `__DestructExceptionObject`: its frame's throw flag (`[EBP+0xC]`) is
/// the argument; 1 (`EXCEPTION_EXECUTE_HANDLER`) when its low byte is not 0, else 0.
pub fn destruct_exception_object_filter(_e: &mut Engine, throw_flag: u32) -> u32 {
    u32::from(low_byte(throw_flag) != 0)
}

// Typed from 00edd4a5
/// `__CxxUnhandledExceptionFilter`, stdcall, the exception pointers: a C++ exception (code
/// 0xe06d7363, three parameters) with a known magic number (0x19930520, 0x19930521, 0x19930522 or
/// 0x01994000) calls `terminate`. Answers 0 (`EXCEPTION_CONTINUE_SEARCH`).
pub fn cxx_unhandled_exception_filter(e: &mut Engine, pointers: u32) -> u32 {
    let record = e.mem.u32(pointers);
    if e.mem.u32(record) == CXX_EXCEPTION && e.mem.u32(record.wrapping_add(0x10)) == 3 {
        let magic = e.mem.u32(record.wrapping_add(0x14));
        if matches!(magic, 0x1993_0520 | 0x1993_0521 | 0x1993_0522 | 0x0199_4000) {
            typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
        }
    }
    0
}

// ---- The zeroing allocator ----

/// `ENOMEM` into the caller's error word, when it gave one.
fn out_of_memory(e: &Engine, error: u32) {
    if error != 0 {
        e.mem.set_u32(error, ENOMEM);
    }
}

// Typed from 00ee15e2
/// `_calloc_impl`, cdecl: count, size, error out. A product over 0xffffffe0 (`0xffffffe0 / count <
/// size` for a nonzero count) sets `errno` to `ENOMEM` with the invalid-parameter report and
/// answers 0. The byte count (`count * size`, 1 for 0) is then tried until it is had: at most
/// 0xffffffe0, on the small-block heap (`__active_heap` 3) it is rounded up to 16 and a product at
/// most `__sbh_threshold` comes from `__sbh_alloc_block` under the heap lock (`_lock(4)`, the
/// `__finally` block after it), cleared with `memset` over the product; failing that
/// `HeapAlloc(_crtheap, HEAP_ZERO_MEMORY, bytes)`. Without a block, with `_newmode` set and
/// `_callnewh(bytes)` succeeding it tries again; otherwise `ENOMEM` goes to the error word when
/// there is one and 0 is answered.
pub fn calloc_impl(e: &mut Engine, count: u32, size: u32, error: u32) -> u32 {
    if count != 0 && HEAP_MAX / count < size {
        invalid(e, ENOMEM);
        return 0;
    }
    let total = count.wrapping_mul(size);
    let mut bytes = if total == 0 { 1 } else { total };
    loop {
        let mut block = 0u32;
        if bytes <= HEAP_MAX {
            if e.mem.u32(ACTIVE_HEAP) == 3 {
                bytes = bytes.wrapping_add(0xf) & 0xffff_fff0;
                if total <= e.mem.u32(SBH_THRESHOLD) {
                    typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 4u32));
                    block = typed_call!(FAMILY, 0x00ed_ea12, super::sbh::sbh_alloc_block(e, total));
                    typed_call!(FAMILY, 0x00ee_16de, super::misc5::calloc_impl_finally(e));
                    if block != 0 {
                        typed_call!(
                            FAMILY,
                            0x00ec_61c0,
                            super::mem::memset(e, block, 0u32, total)
                        );
                    }
                }
            }
            if block == 0 {
                let heap = e.mem.u32(CRT_HEAP);
                block = e.call(HEAP_ALLOC, &args![heap, 8u32, bytes]).u32();
            }
        }
        if block != 0 {
            return block;
        }
        if e.mem.u32(NEW_MODE) != 0 {
            let handled: u32 =
                typed_call!(FAMILY, 0x00ed_e20b, super::exit_heap::callnewh(e, bytes));
            if handled != 0 {
                continue;
            }
        }
        out_of_memory(e, error);
        return 0;
    }
}

// ---- The command line and the environment ----

/// `INC dword [at]`.
fn count_up(e: &Engine, at: u32) {
    e.mem.set_u32(at, e.mem.u32(at).wrapping_add(1));
}

/// `___initmbctable` when the multibyte table is not set up yet.
fn init_mbctable(e: &mut Engine) {
    if e.mem.u32(MBCTYPE_INITIALIZED) == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ed_417e,
            crate::dispatch::methods::initialize_globals_6(e)
        );
    }
}

/// `_ismbblead` of a word.
fn is_lead(e: &mut Engine, c: u32) -> bool {
    let lead: u32 = typed_call!(FAMILY, 0x00ed_5c8d, super::stat::ismbblead(e, c));
    lead != 0
}

// Typed from 00edd655
/// `_wincmdln`, no arguments: the command line `_acmdln` (the empty text when null) past the
/// program's name, `___initmbctable` first when the multibyte table is not set up. The name runs to
/// the first byte at most 0x20 outside double quotes (a quote toggles; a lead byte takes the next
/// along); the blanks after it (1 to 0x20) are skipped. Answers the address reached.
pub fn wincmdln(e: &mut Engine) -> u32 {
    init_mbctable(e);
    let mut p = e.mem.u32(ACMDLN);
    if p == 0 {
        p = EMPTY_TEXT;
    }
    let mut quoted = false;
    loop {
        let c = e.mem.u8(p);
        if c <= 0x20 {
            if c == 0 {
                return p;
            }
            if !quoted {
                break;
            }
        }
        if c == 0x22 {
            quoted = !quoted;
        }
        if is_lead(e, u32::from(c)) {
            p = p.wrapping_add(1);
        }
        p = p.wrapping_add(1);
    }
    loop {
        let c = e.mem.u8(p);
        if c == 0 || c > 0x20 {
            return p;
        }
        p = p.wrapping_add(1);
    }
}

// Typed from 00edd792
/// `parse_cmdline`: the command line (`EDX` in the exe) and the character count's address (`EDI`),
/// then the stack words: the `argv` table, the argument text buffer, the argument count's address.
/// Either output may be null, which only counts. The program's name runs to a blank outside quotes
/// (quotes toggle and are dropped, a lead byte takes the next along). Each later argument follows
/// the C rules: `2n` backslashes before a quote give `n` and the quote toggles quoting (inside
/// quotes a doubled quote gives one), `2n+1` give `n` and a literal quote, other backslashes are
/// literal; blanks outside quotes end it. The `argv` table ends with a null entry, which the count
/// includes.
///
/// The exe keeps the buffer's position both in `EDX` and in its frame word `[EBP+0xC]`, and
/// updates one without the other in places (a lead byte's second byte, the backslashes); both are
/// kept here as `edx` and `kept`.
pub fn parse_cmdline(
    e: &mut Engine,
    cmdstart: u32,
    numchars: u32,
    argv: u32,
    args: u32,
    numargs: u32,
) {
    let mut p = cmdstart;
    let mut argv = argv;
    let mut edx = args;
    let mut kept = args;
    e.mem.set_u32(numchars, 0);
    e.mem.set_u32(numargs, 1);
    if argv != 0 {
        e.mem.set_u32(argv, edx);
        argv = argv.wrapping_add(4);
    }
    let mut quoted = false;
    loop {
        let c = if e.mem.u8(p) == 0x22 {
            quoted = !quoted;
            p = p.wrapping_add(1);
            0x22
        } else {
            count_up(e, numchars);
            if edx != 0 {
                e.mem.set_u8(edx, e.mem.u8(p));
                edx = edx.wrapping_add(1);
                kept = edx;
            }
            let c = e.mem.u8(p);
            p = p.wrapping_add(1);
            if is_lead(e, u32::from(c)) {
                count_up(e, numchars);
                if kept != 0 {
                    e.mem.set_u8(kept, e.mem.u8(p));
                    kept = kept.wrapping_add(1);
                }
                p = p.wrapping_add(1);
            }
            edx = kept;
            if c == 0 {
                p = p.wrapping_sub(1);
                break;
            }
            c
        };
        if quoted {
            continue;
        }
        if c == 0x20 || c == 9 {
            if edx != 0 {
                e.mem.set_u8(edx.wrapping_sub(1), 0);
            }
            break;
        }
    }
    loop {
        quoted = false;
        if e.mem.u8(p) == 0 {
            break;
        }
        while e.mem.u8(p) == 0x20 || e.mem.u8(p) == 9 {
            p = p.wrapping_add(1);
        }
        if e.mem.u8(p) == 0 {
            break;
        }
        if argv != 0 {
            e.mem.set_u32(argv, edx);
            argv = argv.wrapping_add(4);
        }
        count_up(e, numargs);
        loop {
            let mut copy = true;
            let mut slashes = 0u32;
            while e.mem.u8(p) == 0x5c {
                p = p.wrapping_add(1);
                slashes += 1;
            }
            if e.mem.u8(p) == 0x22 {
                if slashes & 1 == 0 {
                    if quoted && e.mem.u8(p.wrapping_add(1)) == 0x22 {
                        p = p.wrapping_add(1);
                    } else {
                        copy = false;
                        quoted = !quoted;
                    }
                }
                slashes >>= 1;
            }
            if slashes != 0 {
                while slashes != 0 {
                    slashes -= 1;
                    if edx != 0 {
                        e.mem.set_u8(edx, 0x5c);
                        edx = edx.wrapping_add(1);
                    }
                    count_up(e, numchars);
                }
                kept = edx;
            }
            let c = e.mem.u8(p);
            if c == 0 || (!quoted && (c == 0x20 || c == 9)) {
                break;
            }
            if copy {
                let word = unsigned(i32::from(i8::from_ne_bytes([c])));
                if edx != 0 {
                    if is_lead(e, word) {
                        e.mem.set_u8(kept, e.mem.u8(p));
                        kept = kept.wrapping_add(1);
                        p = p.wrapping_add(1);
                        count_up(e, numchars);
                    }
                    e.mem.set_u8(kept, e.mem.u8(p));
                    kept = kept.wrapping_add(1);
                } else if is_lead(e, word) {
                    p = p.wrapping_add(1);
                    count_up(e, numchars);
                }
                count_up(e, numchars);
                edx = kept;
            }
            p = p.wrapping_add(1);
        }
        if edx != 0 {
            e.mem.set_u8(edx, 0);
            edx = edx.wrapping_add(1);
            kept = edx;
        }
        count_up(e, numchars);
    }
    if argv != 0 {
        e.mem.set_u32(argv, 0);
    }
    count_up(e, numargs);
}

// Typed from 00edd6b4
/// `_setenvp`, no arguments: `___initmbctable` first when needed; -1 when the environment block
/// `_aenvptr` is null. Its texts not starting with `=` are counted, a table of that many plus one
/// words made (`_calloc_crt`; -1 when that fails) and kept in `_environ`, and each such text copied
/// into a block of its own (`_calloc_crt(length + 1, 1)`, `strcpy_s`; a failed copy calls
/// `__invoke_watson`). A block that fails frees the table, clears `_environ` and answers -1. At the
/// end the environment block is freed and `_aenvptr` cleared, the table ended with a null word,
/// `__env_initialized` set and 0 answered.
pub fn setenvp(e: &mut Engine) -> i32 {
    init_mbctable(e);
    let mut p = e.mem.u32(AENVPTR);
    if p == 0 {
        return -1;
    }
    let mut count = 0u32;
    loop {
        let c = e.mem.u8(p);
        if c == 0 {
            break;
        }
        if c != 0x3d {
            count = count.wrapping_add(1);
        }
        let length = typed_call!(FAMILY, 0x00ec_6130, super::string::strlen(e, p));
        p = p.wrapping_add(length).wrapping_add(1);
    }
    let table = e
        .call(CALLOC_CRT, &args![count.wrapping_add(1), 4u32])
        .u32();
    e.mem.set_u32(ENVIRON, table);
    if table == 0 {
        return -1;
    }
    let mut slot = table;
    let mut p = e.mem.u32(AENVPTR);
    while e.mem.u8(p) != 0 {
        let size = typed_call!(FAMILY, 0x00ec_6130, super::string::strlen(e, p)).wrapping_add(1);
        if e.mem.u8(p) != 0x3d {
            let copy = e.call(CALLOC_CRT, &args![size, 1u32]).u32();
            e.mem.set_u32(slot, copy);
            if copy == 0 {
                let table = e.mem.u32(ENVIRON);
                e.call(FREE, &args![table]);
                e.mem.set_u32(ENVIRON, 0);
                return -1;
            }
            let copied: i32 = typed_call!(
                FAMILY,
                0x00ec_65a6,
                super::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(p))
            );
            if copied != 0 {
                e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
            }
            slot = slot.wrapping_add(4);
        }
        p = p.wrapping_add(size);
    }
    let block = e.mem.u32(AENVPTR);
    e.call(FREE, &args![block]);
    e.mem.set_u32(AENVPTR, 0);
    e.mem.set_u32(slot, 0);
    e.mem.set_u32(ENV_INITIALIZED, 1);
    0
}

// Typed from 00eddd7d
pub fn calloc(e: &mut Engine, count: u32, size: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        let error = slot.addr();
        e.mem.set_u32(error, 0);
        let block = typed_call!(FAMILY, 0x00ee_15e2, calloc_impl(e, count, size, error));
        if block == 0 && e.mem.u32(error) != 0 {
            let first: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
            if first.addr() != 0 {
                let target: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
                e.mem.set_u32(target.addr(), e.mem.u32(error));
            }
        }
        block
    })
}

// Typed from 00ee1700
pub fn recalloc(e: &mut Engine, block: u32, count: u32, size: u32) -> u32 {
    if count != 0 && size > HEAP_MAX / count {
        invalid(e, ENOMEM);
        return 0;
    }
    let bytes = count.wrapping_mul(size);
    let old = if block == 0 {
        0
    } else {
        e.call(0x00ec_d31f, &args![block]).u32()
    };
    let result = e.call(0x00ec_cf5d, &args![block, bytes]).u32();
    if result != 0 && bytes > old {
        typed_call!(
            FAMILY,
            0x00ec_61c0,
            super::mem::memset(e, result.wrapping_add(old), 0, bytes - old)
        );
    }
    result
}

pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_811d,mbscmp_l(Ptr,Ptr,u32)->i32),
        entry!(0x00ec_8364,mbsicmp_l(Ptr,Ptr,u32)->i32),
        entry!(0x00ec_825b,makepath_s(Ptr,u32,Ptr,Ptr,Ptr,Ptr)->u32),
        entry!(0x00ec_bf60,wcsicmp_l(u32,u32,u32)->i32),
        entry!(0x00ec_c071,wcsicmp(u32,u32)->i32),
        (0x00ec_3cd8, call_member as AbiFn),
        entry!(0x00ec_36a6,locale_init()->Ptr),
        entry!(0x00ec_379c,lower_ctype(i32,Ptr)->i32),
        entry!(0x00ec_3909,upper_ctype(i32,Ptr)->i32),
        entry!(0x00ec_3a1b, bind_stream(u32) -> u32),
        entry!(0x00ec_3b4f, run_exit_table()),
        entry!(0x00ec_3b5a, drain_locale_lists()),
        entry!(0x00ee_5a8b, wcsncmp(u32, u32, u32) -> i32),
        entry!(0x00ee_58fb, wcsnicmp_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ee_59e5, wcsnicmp(u32, u32, u32) -> i32),
        entry!(0x00ec_e322, type_match(u32, u32, u32) -> u32),
        entry!(0x00ec_e545, adjust_pointer(u32, u32) -> u32),
        entry!(0x00ec_e56e, processing_throw() -> u8),
        entry!(0x00ec_e581, is_in_exception_spec(u32, u32) -> u8),
        entry!(0x00ec_e4f0, destruct_exception_object(u32, u32)),
        entry!(0x00ec_e533, destruct_exception_object_filter(u32) -> u32),
        entry!(0x00ed_d4a5, cxx_unhandled_exception_filter(u32) -> u32),
        entry!(0x00ee_15e2, calloc_impl(u32, u32, u32) -> u32),
        entry!(0x00ed_d655, wincmdln() -> u32),
        entry!(0x00ed_d792, parse_cmdline(u32, u32, u32, u32, u32)),
        entry!(0x00ed_d6b4, setenvp() -> i32),
    ]
}

// Typed from 00ec3a1b
/// Connect the global stream to its virtual base. The first store can alias
/// the virtual base table, so resolve the displacement again for the flags.
pub fn bind_stream(e: &mut Engine, this: u32) -> u32 {
    const STREAM: u32 = 0x0126_fc10;
    let value = e.mem.u32(0x0126_fc50);
    let table = e.mem.u32(STREAM);
    e.mem.set_u32(0x0126_fc54, STREAM);
    let base = e.mem.u32(table.wrapping_add(4));
    e.mem.set_u32(base.wrapping_add(STREAM + 0x2c), value);
    let table = e.mem.u32(STREAM);
    let flags = e.mem.u32(table.wrapping_add(4)).wrapping_add(STREAM + 0x10);
    e.mem.set_u32(flags, e.mem.u32(flags) | 2);
    this
}

// Typed from 00ec3b4f
/// Pop each callback before invoking it so a callback can register another one.
pub fn run_exit_table(e: &mut Engine) {
    const INDEX: u32 = 0x011c_165c;
    loop {
        let index = e.mem.u32(INDEX);
        if index >= 10 {
            break;
        }
        let callback = e.mem.u32(0x0126_fc6c + 4 * index);
        e.mem.set_u32(INDEX, index + 1);
        if callback != 0 {
            e.call(callback, &[]);
        }
    }
}

// Typed from 00ec3b5a
/// Detach a whole chain before releasing its locales. Preserve the next link
/// before either release can invalidate the node.
pub fn drain_locale_lists(e: &mut Engine) {
    for slot in (0x0126_fc98u32..0x0126_fd90).step_by(4) {
        let mut current = e.call(0x00fd_f0e4, &args![slot, 0u32]).u32();
        while current != 0 {
            let next = e.mem.u32(current);
            let locale = e.mem.u32(current.wrapping_add(8));
            typed_call!(FAMILY, 0x00ec_f80b, super::locale2::free_locale(e, locale));
            e.call(0x00ec_d291, &args![current]);
            current = next;
        }
    }
}

// Typed from 00ec3cd8
/// Move the object into the receiver slot and skip the member address. All
/// explicit arguments keep their original order, including a virtual-base flag.
pub fn call_member(e: &mut Engine, words: &[u32]) -> engine_core::Ret {
    let mut args = Vec::with_capacity(words.len() - 1);
    args.push(words[0]);
    args.extend_from_slice(&words[2..]);
    e.call(words[1], &args)
}

// Typed from 00ec36a6
/// Acquire the classic locale lazily, rechecking after the lock in case another
/// thread installed one between the initial read and the acquisition.
pub fn locale_init(e: &mut Engine) -> Ptr {
    const GLOBAL: u32 = 0x0126_fb98;
    let current = e.mem.u32(GLOBAL);
    if current != 0 {
        return Ptr::new(current);
    }
    e.with_stack(4, |e, lock| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_32e3,
            crate::dispatch::methods::lockit_ctor(e, lock, 0)
        );
        let mut locale = e.mem.u32(GLOBAL);
        if locale == 0 {
            let allocation = typed_call!(FAMILY, 0x0040_1000, super::crt_a::operator_new(e, 0x34));
            if !allocation.is_null() {
                locale = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_35ff,
                    crate::dispatch::lifecycle::locimp_ctor(e, allocation, 0)
                )
                .addr();
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_34da,
                crate::dispatch::methods::set_global_locale(e, locale)
            );
            e.mem.set_u32(locale.wrapping_add(0x10), 0x3f);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a640,
                crate::forms::debug_string::assign_text(e, locale.wrapping_add(0x18), 0x0106_3d10)
            );
            e.mem.set_u32(0x0126_fb9c, locale);
            typed_call!(
                crate::facegen::FAMILY,
                0x00ac_e790,
                crate::facegen::streambuf::facet_incref(e, Ptr::new(locale))
            );
            e.mem.set_u32(0x0126_fbb4, e.mem.u32(0x0126_fb9c));
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_330b,
            crate::dispatch::methods::destruct_12(e, lock)
        );
        Ptr::new(locale)
    })
}

fn case_map(e: &mut Engine, value: i32, ctype: Ptr, upper: bool) -> i32 {
    let descriptor = ctype.addr();
    let (locale, page) = if ctype.is_null() {
        let handles = typed_call!(FAMILY, 0x00ed_0cb9, super::glue::lc_handle_func(e));
        let handle = e.mem.u32(handles.wrapping_add(8));
        (
            handle,
            typed_call!(FAMILY, 0x00ed_0c93, super::time::lc_codepage_func(e)),
        )
    } else {
        (e.mem.u32(descriptor), e.mem.u32(descriptor.wrapping_add(4)))
    };
    if locale == 0 {
        return match value {
            65..=90 if !upper => value + 32,
            97..=122 if upper => value - 32,
            _ => value,
        };
    }
    let code = unsigned(value);
    if code < 256 {
        let eligible = if !ctype.is_null() {
            let table = e.mem.u32(descriptor.wrapping_add(8));
            let mask = if upper { 2 } else { 1 };
            e.mem.u8(table.wrapping_add(2 * code)) & mask != 0
        } else if upper {
            typed_call!(FAMILY, 0x00ec_87e1, super::misc5::islower(e, code)) != 0
        } else {
            typed_call!(FAMILY, 0x00ec_8762, super::misc5::isupper(e, code)) != 0
        };
        if !eligible {
            return value;
        }
    }
    let classes = if ctype.is_null() {
        typed_call!(FAMILY, 0x00ed_08c8, super::glue::pctype_func(e))
    } else {
        e.mem.u32(descriptor.wrapping_add(8))
    };
    let high = low_byte(code >> 8);
    let pair = e.mem.u16(classes.wrapping_add(2 * u32::from(high))) & 0x8000 != 0;
    e.with_stack(8, |e, frame| {
        let src = frame.addr();
        let dst = src.wrapping_add(4);
        e.mem.set_u32(src, descriptor);
        let width = if pair {
            e.mem.write(src, &[high, low_byte(code), 0]);
            2
        } else {
            e.mem.write(src, &[low_byte(code), 0]);
            1
        };
        let flags = if upper { 0x200 } else { 0x100 };
        let count = typed_call!(
            FAMILY,
            0x00ed_0883,
            super::stat::crt_lc_map_string_a(e, 0, locale, flags, src, width, dst, 3, page, 1)
        );
        match count {
            0 => value,
            1 => i32::from(e.mem.u8(dst)),
            _ => i32::from(u16::from_be_bytes([e.mem.u8(dst), e.mem.u8(dst + 1)])),
        }
    })
}

// Typed from 00ec379c
/// Lowercase a character using the supplied ctype facet or the thread locale.
pub fn lower_ctype(e: &mut Engine, value: i32, ctype: Ptr) -> i32 {
    case_map(e, value, ctype, false)
}

// Typed from 00ec3909
/// Uppercase a character, preserving both bytes of a double-byte result.
pub fn upper_ctype(e: &mut Engine, value: i32, ctype: Ptr) -> i32 {
    case_map(e, value, ctype, true)
}

// Typed from 00ecbf60
/// Compare complete UTF-16 strings. Even invalid input needs the locale
/// guard because the error handler observes the current thread locale.
pub fn wcsicmp_l(e: &mut Engine, first: u32, second: u32, locale: u32) -> i32 {
    e.with_stack(16, |e, frame| {
        let update = frame.addr();
        typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let result = if first == 0 || second == 0 {
            invalid(e, EINVAL);
            i32::MAX
        } else if e.mem.u32(e.mem.u32(update) + 0x14) == 0 {
            walk_lowered(e, first, second, u32::MAX, |_, ch| ascii_lower(ch))
        } else {
            walk_lowered(e, first, second, u32::MAX, |e, ch| {
                low_half(typed_call!(
                    FAMILY,
                    0x00ed_d3f0,
                    super::locale3::towlower_l(e, u32::from(ch), update)
                ))
            })
        };
        if e.mem.u8(update + 12) != 0 {
            let flags = e.mem.u32(update + 8) + 0x70;
            e.mem.set_u32(flags, e.mem.u32(flags) & !2);
        }
        result
    })
}

// Typed from 00ecc071
/// Use the initial ASCII case table until a locale change requires a guard.
pub fn wcsicmp(e: &mut Engine, first: u32, second: u32) -> i32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        typed_call!(FAMILY, 0x00ec_bf60, wcsicmp_l(e, first, second, 0u32))
    } else if first == 0 || second == 0 {
        invalid(e, EINVAL);
        i32::MAX
    } else {
        walk_lowered(e, first, second, u32::MAX, |_, ch| ascii_lower(ch))
    }
}
/// Decode one byte or one lead/trail pair. A dangling lead terminates the
/// string. The locale mapper can contract a pair to one byte.
fn read_mbc(e: &mut Engine, table: u32, at: &mut u32, upper: Option<u32>) -> Option<u16> {
    let start = *at;
    let byte = e.mem.u8(start);
    *at = start.wrapping_add(1);
    let flags = e.mem.u8(table + 0x1d + u32::from(byte));
    if flags & 4 == 0 {
        let value = if upper.is_some() && flags & 16 != 0 {
            e.mem.u8(table + 0x11d + u32::from(byte))
        } else {
            byte
        };
        return Some(u16::from(value));
    }
    let next = e.mem.u8(*at);
    if next == 0 {
        return Some(0);
    }
    *at = at.wrapping_add(1);
    let Some(update) = upper else {
        return Some(u16::from_be_bytes([byte, next]));
    };
    let dest = update + 16;
    let language = e.mem.u32(table + 12);
    let page = e.mem.u32(table + 4);
    let count = typed_call!(
        FAMILY,
        0x00ed_0883,
        super::stat::crt_lc_map_string_a(
            e, update, language, 0x200u32, start, 2u32, dest, 2u32, page, 1u32
        )
    );
    match count {
        1 => Some(u16::from(e.mem.u8(dest))),
        2 => Some(u16::from_be_bytes([e.mem.u8(dest), e.mem.u8(dest + 1)])),
        _ => None,
    }
}

fn compare_mbc(e: &mut Engine, first: Ptr, second: Ptr, locale: u32, fold: bool) -> i32 {
    e.with_stack(if fold { 20 } else { 16 }, |e, frame| {
        let update = frame.addr();
        typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let result = if first.is_null() || second.is_null() {
            invalid(e, EINVAL);
            i32::MAX
        } else {
            let table = e.mem.u32(update + 4);
            if e.mem.u32(table + 8) == 0 {
                if fold {
                    typed_call!(
                        FAMILY,
                        0x00ec_680f,
                        super::stat::stricmp_l(e, first, second, update)
                    )
                } else {
                    typed_call!(
                        FAMILY,
                        0x00ec_6da0,
                        super::string::strcmp(e, first.addr(), second.addr())
                    )
                }
            } else {
                let mut left = first.addr();
                let mut right = second.addr();
                let upper = fold.then_some(update);
                loop {
                    let pair = read_mbc(e, table, &mut left, upper)
                        .and_then(|a| read_mbc(e, table, &mut right, upper).map(|b| (a, b)));
                    let Some((a, b)) = pair else {
                        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
                        e.mem.set_u32(slot.addr(), EINVAL);
                        break i32::MAX;
                    };
                    if a != b || a == 0 {
                        break match a.cmp(&b) {
                            std::cmp::Ordering::Less => -1,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        };
                    }
                }
            }
        };
        if e.mem.u8(update + 12) != 0 {
            let flags = e.mem.u32(update + 8) + 0x70;
            e.mem.set_u32(flags, e.mem.u32(flags) & !2);
        }
        result
    })
}

// Typed from 00ec811d
/// Compare characters in the selected code page without folding case.
pub fn mbscmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    compare_mbc(e, first, second, locale, false)
}

// Typed from 00ec8364
/// Fold both characters before comparing, propagating conversion errors.
pub fn mbsicmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    compare_mbc(e, first, second, locale, true)
}

// Typed from 00ec825b
/// Compose a DOS path and reserve the last byte for the terminator. On a
/// short buffer the CRT clears only the first byte of the partial result.
pub fn makepath_s(
    e: &mut Engine,
    result: Ptr,
    size: u32,
    drive: Ptr,
    dir: Ptr,
    name: Ptr,
    ext: Ptr,
) -> u32 {
    if result.is_null() || size == 0 {
        invalid(e, EINVAL);
        return EINVAL;
    }
    let mut cursor = result.addr();
    let mut available = size - 1;
    let mut append = |e: &mut Engine, byte: u8| {
        available = available.checked_sub(1)?;
        e.mem.set_u8(cursor, byte);
        cursor = cursor.wrapping_add(1);
        Some(())
    };
    let complete = (|| {
        if !drive.is_null() && e.mem.u8(drive.addr()) != 0 {
            if size <= 2 {
                return None;
            }
            let letter = e.mem.u8(drive.addr());
            append(e, letter)?;
            append(e, b':')?;
        }
        for (index, part) in [dir, name, ext].into_iter().enumerate() {
            if part.is_null() {
                continue;
            }
            let mut p = part.addr();
            let initial = e.mem.u8(p);
            if initial == 0 {
                continue;
            }
            if index == 2 && initial != b'.' {
                append(e, b'.')?;
            }
            while e.mem.u8(p) != 0 {
                let byte = e.mem.u8(p);
                append(e, byte)?;
                p = p.wrapping_add(1);
            }
            if index == 0 {
                let last: Ptr = typed_call!(
                    FAMILY,
                    0x00ed_5d3e,
                    super::stat::mbsdec(e, dir, Ptr::new(p))
                );
                if !matches!(e.mem.u8(last.addr()), b'/' | b'\\') {
                    append(e, b'\\')?;
                }
            }
        }
        Some(())
    })();
    if complete.is_some() {
        e.mem.set_u8(cursor, 0);
        0
    } else {
        e.mem.set_u8(result.addr(), 0);
        invalid(e, 0x22);
        0x22
    }
}
