//! Differential tests for batch `unplaced-a-007` (`engine_typed::facegen::unplaced_a_007`,
//! `0065cfb0`–`0065e170`): `std::vector` `_Buy`, `_Tidy`, `_Destroy`, `max_size`, `allocate`,
//! `erase`, container proxy construction/destruction, and checked-iterator operations.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, unplaced_a_007};
use engine_typed::{cell_refs, crt, dispatch, draw_f, forms, lockfree, pathing, scripts};

/// Scratch page holding stand-in counters and flags.
const TEST_PAGE: u32 = 0x0310_0000;
const INVALID_PARAM_CALLS: u32 = TEST_PAGE;
const THROW_CALLS: u32 = TEST_PAGE + 4;
const FREE_CALLS: u32 = TEST_PAGE + 8;
const LAST_FREED: u32 = TEST_PAGE + 0x0c;
const LAST_NEW_SIZE: u32 = TEST_PAGE + 0x10;
const FAIL_ALLOC: u32 = TEST_PAGE + 0x14;
const DELETE_CALLS: u32 = TEST_PAGE + 0x18;
const LAST_DELETED: u32 = TEST_PAGE + 0x1c;
const MEMBER_DTOR_CALLS: u32 = TEST_PAGE + 0x20;
const BYTE_VEC_DTOR_CALLS: u32 = TEST_PAGE + 0x24;

/// Non-native `unplaced-a-008` callees that the translations in `run_0065cfb0.rs` still invoke as
/// plain Rust functions rather than via `e.call`.
const PLAIN_CALLEES: &[u32] = &[
    0x0065_e1a0,
    0x0065_e1f0,
    0x0065_e260,
    0x0065_e2d0,
    0x0065_e310,
    0x0065_e360,
    0x0065_e3a0,
    0x0065_e3f0,
    0x0065_e430,
    0x0065_e480,
    0x0065_e4c0,
    0x0065_e510,
    0x0065_e550,
    0x0065_e5a0,
    0x0065_e5e0,
    0x0065_e630,
    0x0065_e670,
    0x0065_e6c0,
    0x0065_e700,
];

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

/// Callees that existing `facegen::colours` natives skip in place: `0064de90` (`max_size`)
/// returns `MAX_SIZE` without calling `0064e2d0`, and `0064dee0` (`destroy`) skips the empty
/// 16-byte destructor chain (`0064e3f0` -> `0065e750`, `0064e600` -> `0065e9a0`).
const IN_PLACE_CALLEES: &[u32] = &[
    0x0064_e2d0,
    0x0064_e3f0,
    0x0065_e750,
    0x0064_e600,
    0x0065_e9a0,
];

trait UnplacedA007 {
    fn batch(self) -> Diff;
    fn with_iterators(self) -> Diff;
    fn buy_case(self, max_size: u32) -> Diff;
    fn tidy_case(self, stride: u32) -> Diff;
    fn destroy_case(self, stride: u32) -> Diff;
    fn allocate_case(self, max_size: u32) -> Diff;
    fn max_size_case(self) -> Diff;
    fn erase_case(self, stride: u32) -> Diff;
}

impl UnplacedA007 for Diff {
    fn batch(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .family(&pathing::PATHING)
            .family(&scripts::SCRIPTS)
            .family(&cell_refs::CELL_REFS)
            .family_with_doubles(&lockfree::LOCKFREE)
            .family_with_doubles(&crt::CRT)
            .family_with_doubles(&dispatch::DISPATCH)
            .family_with_doubles(&draw_f::DRAW_F)
            .ignore_calls(IN_PLACE_CALLEES)
            .translation_calls_plainly(PLAIN_CALLEES)
            .max_cases(128)
    }

    // Only the iterator and proxy paths call Forms directly. Storage tests keep
    // the translated string helpers, including the calls Forms inlines.
    fn with_iterators(self) -> Diff {
        self.batch().family(&forms::FORMS)
    }

    /// Differential coverage for one `_Buy` function across count = 0, small counts, exact
    /// `max_size`, `max_size + 1`, and `u32::MAX`.
    fn buy_case(self, max_size: u32) -> Diff {
        let counts = [0, 1, 3, max_size, max_size + 1, u32::MAX];
        self.batch()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(move |e, case: &Case| {
                world(e);
                vec![sentinel(e, 0x18), counts[case.word(0) as usize]]
            })
    }

    /// Differential coverage for one `_Tidy` function across null storage, 0/1/3 live elements
    /// with extra capacity, and a reversed end < first span to verify signed `IDIV`/`SAR`.
    fn tidy_case(self, stride: u32) -> Diff {
        self.batch()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case: &Case| {
                world(e);
                let v = match case.word(0) {
                    0 => make_vector(e, stride, 0, 0),
                    1 => make_vector(e, stride, 0, 2),
                    2 => make_vector(e, stride, 1, 3),
                    3 => make_vector(e, stride, 3, 5),
                    _ => {
                        // Non-null storage with end < first (signed negative byte difference).
                        let v = make_vector(e, stride, 0, 2);
                        let first = e.mem.u32(v + 0x0c);
                        e.mem.set_u32(v + 0x14, first.wrapping_sub(3 * stride));
                        v
                    }
                };
                vec![v]
            })
    }

    /// Differential coverage for one `_Destroy(first, last)` function on empty, 1-, and 3-element
    /// ranges.
    fn destroy_case(self, stride: u32) -> Diff {
        self.batch()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(move |e, case: &Case| {
                world(e);
                let n = case.word(0);
                let v = make_vector(e, stride, n, n.max(1));
                let first = e.mem.u32(v + 0x0c);
                let last = first + n * stride;
                vec![v, first, last]
            })
    }

    /// Differential coverage for one `allocator::allocate(count)` across 0, 1, 4, `max_size`,
    /// `max_size + 1` (triggers `std::bad_alloc` throw), and `u32::MAX`.
    fn allocate_case(self, max_size: u32) -> Diff {
        let counts = [0, 1, 4, max_size, max_size + 1, u32::MAX];
        self.batch()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(move |e, case: &Case| {
                world(e);
                vec![sentinel(e, 0x10), counts[case.word(0) as usize]]
            })
    }

    /// Differential coverage for one `max_size()` getter (vector or allocator).
    fn max_size_case(self) -> Diff {
        self.batch()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case: &Case| {
                world(e);
                let obj = sentinel(e, 0x18);
                if case.word(0) == 1 {
                    e.mem.set_u32(obj + 8, 0x1234_5678);
                }
                vec![obj]
            })
    }

    /// Differential coverage for one `erase(result, first, last)` function across empty range,
    /// middle slice, head slice, tail slice, and full range.
    fn erase_case(self, stride: u32) -> Diff {
        self.with_iterators()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case: &Case| {
                world(e);
                let v = make_vector(e, stride, 4, 5);
                let proxy = e.mem.u32(v);
                let first = e.mem.u32(v + 0x0c);
                let (from_idx, to_idx) = match case.word(0) {
                    0 => (1, 1), // empty range: skips copy & destroy
                    1 => (1, 3), // middle range
                    2 => (0, 2), // prefix range
                    3 => (2, 4), // suffix range
                    _ => (0, 4), // full range
                };
                let result = sentinel(e, 8);
                vec![
                    v,
                    result,
                    proxy,
                    first + from_idx * stride,
                    proxy,
                    first + to_idx * stride,
                ]
            })
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn bump(e: &mut Engine, addr: u32) {
    let n = e.mem.u32(addr);
    e.mem.set_u32(addr, n.wrapping_add(1));
}

/// Shared world setup: sentinel counters, length-error string, and bottom-level stand-ins for
/// non-returning CRT routines, allocation, and unplaced member destructors.
fn world(e: &mut Engine) {
    e.map(TEST_PAGE, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    // `_invalid_parameter_noinfo`: count and return.
    e.register(0x00ec_7c56, |e, _| {
        bump(e, INVALID_PARAM_CALLS);
        Ret::default()
    });
    // `_CxxThrowException`: count and return.
    e.register(0x00ec_7894, |e, _| {
        bump(e, THROW_CALLS);
        Ret::default()
    });
    // FaceGen memory manager free (`thiscall(manager, ptr)`).
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(LAST_FREED, a[1]);
        bump(e, FREE_CALLS);
        Ret::default()
    });
    // `operator new`: record size and cap guest allocation so max_size boundary tests fit.
    e.register(0x0040_1000, |e, a| {
        e.mem.set_u32(LAST_NEW_SIZE, a[0]);
        if e.mem.u32(FAIL_ALLOC) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0].clamp(4, 0x1000)))
    });
    // `operator delete`: record freed block.
    e.register(0x0040_1030, |e, a| {
        e.mem.set_u32(LAST_DELETED, a[0]);
        bump(e, DELETE_CALLS);
        Ret::default()
    });
    // `0044d670` (`allocate_words`): respects `FAIL_ALLOC` so proxy allocation failure is covered.
    e.register(0x0044_d670, |e, a| {
        if e.mem.u32(FAIL_ALLOC) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(4 * a[0].clamp(1, 0x40)))
    });
    // Unplaced member destructors reached by 0x34 and 0x58 element destructors.
    e.register(0x0065_c6a0, |e, a| {
        e.mem.set_u32(a[0], 0);
        bump(e, MEMBER_DTOR_CALLS);
        Ret::default()
    });
    e.register(0x0065_7f60, |e, a| {
        for off in [0x0cu32, 0x10, 0x14] {
            e.mem.set_u32(a[0].wrapping_add(off), 0);
        }
        bump(e, BYTE_VEC_DTOR_CALLS);
        Ret::default()
    });
    // `eh vector destructor iterator(array, stride, count, dtor)`: invoke `dtor` in reverse order.
    e.register(0x00ec_5fce, |e, a| {
        let (array, stride, count, dtor) = (a[0], a[1], a[2], a[3]);
        for i in (0..count).rev() {
            let elem = array.wrapping_add(i.wrapping_mul(stride));
            e.call(dtor, &args![elem]);
        }
        Ret::default()
    });
}

/// Allocates `size` bytes filled with sentinel byte `0x6b` so untouched fields stand out.
fn sentinel(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.write(p, &vec![0x6b; size as usize]);
    p
}

/// Builds a one-character SSO `std::string` at `at` (0x1c bytes) with distinct inline bytes.
fn init_sso_string(e: &mut Engine, at: u32, tag: u8) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    e.mem.set_u8(at + 4, b'a'.wrapping_add(tag % 20));
    e.mem.set_u8(at + 5, 0);
    e.mem.set_u32(at + 0x14, 1);
    e.mem.set_u32(at + 0x18, 0x0f);
}

/// Builds an empty `std::vector` with a live proxy node at `at` (0x18 bytes).
fn init_empty_vector(e: &mut Engine, at: u32) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0x0c, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u32(at + 0x14, 0);
}

/// Builds a valid vector element of `stride` bytes at `elem` so real destructors and copy
/// constructors execute without hitting unmapped memory.
fn init_element(e: &mut Engine, elem: u32, stride: u32, idx: u32) {
    for off in (0..stride - 3).step_by(4) {
        e.mem
            .set_u32(elem + off, 0x1100_0000u32.wrapping_add(idx * 0x100 + off));
    }
    match stride {
        6 => e.mem.set_u16(elem + 4, 0x2500 + idx as u16),
        0x20 => init_sso_string(e, elem + 4, idx as u8),
        0x2c => init_sso_string(e, elem + 0x10, idx as u8),
        0x34 => {
            init_sso_string(e, elem, idx as u8);
            init_empty_vector(e, elem + 0x1c);
        }
        0x38 => {
            init_sso_string(e, elem, idx as u8);
            init_empty_vector(e, elem + 0x20);
        }
        0x1c => {
            e.mem.set_f32(elem, 1.25 + idx as f32 * 0.375);
            init_empty_vector(e, elem + 4);
        }
        0x58 => {
            e.mem.set_f32(elem, -2.5 + idx as f32 * 0.625);
            for plane in 0..3u32 {
                init_empty_vector(e, elem + 0x10 + plane * 0x18);
            }
        }
        _ => {}
    }
}

/// Creates a vector at a sentinel-filled 0x18-byte object with `len` initialized elements and
/// `cap` capacity slots of `stride` bytes each (or null storage when `cap == 0`).
fn make_vector(e: &mut Engine, stride: u32, len: u32, cap: u32) -> u32 {
    let vec_addr = sentinel(e, 0x18);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, vec_addr);
    e.mem.set_u32(vec_addr, proxy);
    if cap == 0 {
        e.mem.set_u32(vec_addr + 0x0c, 0);
        e.mem.set_u32(vec_addr + 0x10, 0);
        e.mem.set_u32(vec_addr + 0x14, 0);
    } else {
        let storage = sentinel(e, cap * stride);
        for i in 0..len {
            init_element(e, storage + i * stride, stride, i);
        }
        e.mem.set_u32(vec_addr + 0x0c, storage);
        e.mem.set_u32(vec_addr + 0x10, storage + len * stride);
        e.mem.set_u32(vec_addr + 0x14, storage + cap * stride);
    }
    vec_addr
}

#[test]
fn vector_buy_all_sizes() {
    Diff::new(entry!(0x0065_cfd0, unplaced_a_007::buy_0c(Ptr, u32) -> bool))
        .buy_case(0x1555_5555)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d0d0, unplaced_a_007::buy_10(Ptr, u32) -> bool))
        .buy_case(0x0fff_ffff)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d1c0, unplaced_a_007::buy_08(Ptr, u32) -> bool))
        .buy_case(0x1fff_ffff)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d2b0, unplaced_a_007::buy_20(Ptr, u32) -> bool))
        .buy_case(0x07ff_ffff)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d3e0, unplaced_a_007::buy_2c(Ptr, u32) -> bool))
        .buy_case(0x05d1_745d)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d4e0, unplaced_a_007::buy_34(Ptr, u32) -> bool))
        .buy_case(0x04ec_4ec4)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d5e0, unplaced_a_007::buy_38(Ptr, u32) -> bool))
        .buy_case(0x0492_4924)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d7e0, unplaced_a_007::buy_1c(Ptr, u32) -> bool))
        .buy_case(0x0924_9249)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d980, unplaced_a_007::buy_58(Ptr, u32) -> bool))
        .buy_case(0x02e8_ba2e)
        .run()
        .assert_same();
}

#[test]
fn vector_tidy_all_sizes() {
    Diff::new(entry!(0x0065_d050, unplaced_a_007::tidy_0c(Ptr)))
        .tidy_case(0x0c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d150, unplaced_a_007::tidy_10(Ptr)))
        .tidy_case(0x10)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d240, unplaced_a_007::tidy_08(Ptr)))
        .tidy_case(8)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d330, unplaced_a_007::tidy_20(Ptr)))
        .tidy_case(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d460, unplaced_a_007::tidy_2c(Ptr)))
        .tidy_case(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d560, unplaced_a_007::tidy_34(Ptr)))
        .tidy_case(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d660, unplaced_a_007::tidy_38(Ptr)))
        .tidy_case(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_d860, unplaced_a_007::tidy_1c(Ptr)))
        .tidy_case(0x1c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_da00, unplaced_a_007::tidy_58(Ptr)))
        .tidy_case(0x58)
        .run()
        .assert_same();
}

#[test]
fn vector_destroy_all_sizes() {
    Diff::new(entry!(
        0x0065_db60,
        unplaced_a_007::destroy_0c(Ptr, u32, u32)
    ))
    .destroy_case(0x0c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_dbf0,
        unplaced_a_007::destroy_08(Ptr, u32, u32)
    ))
    .destroy_case(8)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_dc60,
        unplaced_a_007::destroy_20(Ptr, u32, u32)
    ))
    .destroy_case(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_dd90,
        unplaced_a_007::destroy_2c(Ptr, u32, u32)
    ))
    .destroy_case(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_de00,
        unplaced_a_007::destroy_34(Ptr, u32, u32)
    ))
    .destroy_case(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_de80,
        unplaced_a_007::destroy_38(Ptr, u32, u32)
    ))
    .destroy_case(0x38)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_df10,
        unplaced_a_007::destroy_1c(Ptr, u32, u32)
    ))
    .destroy_case(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_df80,
        unplaced_a_007::destroy_58(Ptr, u32, u32)
    ))
    .destroy_case(0x58)
    .run()
    .assert_same();
}

/// The nested destructor loops belong to the translated range helpers. Count their
/// effects independently so a missing iteration on both sides cannot pass unnoticed.
#[test]
fn destroy_visits_every_member() {
    let mut e = Engine::new_untyped_for_test();
    world(&mut e);
    let records = make_vector(&mut e, 0x34, 3, 5);
    unplaced_a_007::tidy_34(&mut e, Ptr::new(records));
    assert_eq!(e.mem.u32(MEMBER_DTOR_CALLS), 3);

    let morphs = make_vector(&mut e, 0x58, 4, 5);
    let proxy = e.mem.u32(morphs);
    let first = e.mem.u32(morphs + 0x0c);
    let result = sentinel(&mut e, 8);
    let returned = unplaced_a_007::erase_58(
        &mut e,
        Ptr::new(morphs),
        Ptr::new(result),
        proxy,
        first,
        proxy,
        first + 2 * 0x58,
    );
    assert_eq!(returned.addr(), result);
    assert_eq!(e.mem.u32(result), proxy);
    assert_eq!(e.mem.u32(result + 4), first);
    assert_eq!(e.mem.u32(morphs + 0x10), first + 2 * 0x58);
    assert_eq!(e.mem.f32(first), -1.25);
    assert_eq!(e.mem.f32(first + 0x58), -0.625);
    assert_eq!(e.mem.u32(BYTE_VEC_DTOR_CALLS), 2 * 3);
}

#[test]
fn allocator_allocate_all_sizes() {
    Diff::new(entry!(0x0065_dbb0, unplaced_a_007::allocate_0c(Ptr, u32) -> u32))
        .allocate_case(0x1555_5555)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dc20, unplaced_a_007::allocate_08(Ptr, u32) -> u32))
        .allocate_case(0x1fff_ffff)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dd50, unplaced_a_007::allocate_20(Ptr, u32) -> u32))
        .allocate_case(0x07ff_ffff)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ddc0, unplaced_a_007::allocate_2c(Ptr, u32) -> u32))
        .allocate_case(0x05d1_745d)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_de40, unplaced_a_007::allocate_34(Ptr, u32) -> u32))
        .allocate_case(0x04ec_4ec4)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_deb0, unplaced_a_007::allocate_38(Ptr, u32) -> u32))
        .allocate_case(0x0492_4924)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_df40, unplaced_a_007::allocate_1c(Ptr, u32) -> u32))
        .allocate_case(0x0924_9249)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dfb0, unplaced_a_007::allocate_58(Ptr, u32) -> u32))
        .allocate_case(0x02e8_ba2e)
        .run()
        .assert_same();
}

#[test]
fn max_size_all_sizes() {
    Diff::new(entry!(0x0065_db90, unplaced_a_007::max_size_0c(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dbd0, unplaced_a_007::max_size_08(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dc40, unplaced_a_007::max_size_20(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dd70, unplaced_a_007::max_size_2c(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_dde0, unplaced_a_007::max_size_34(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_de60, unplaced_a_007::max_size_38(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_def0, unplaced_a_007::max_size_1c(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_df60, unplaced_a_007::max_size_58(Ptr) -> u32))
        .max_size_case()
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0065_e020,
        unplaced_a_007::allocator_max_size_0c(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e050,
        unplaced_a_007::allocator_max_size_08(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e080,
        unplaced_a_007::allocator_max_size_20(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e0b0,
        unplaced_a_007::allocator_max_size_2c(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e0e0,
        unplaced_a_007::allocator_max_size_34(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e110,
        unplaced_a_007::allocator_max_size_38(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e140,
        unplaced_a_007::allocator_max_size_1c(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e170,
        unplaced_a_007::allocator_max_size_58(Ptr) -> u32
    ))
    .max_size_case()
    .run()
    .assert_same();
}

#[test]
fn vector_erase_1c_and_58() {
    Diff::new(entry!(
        0x0065_d740,
        unplaced_a_007::erase_1c(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .erase_case(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_d8e0,
        unplaced_a_007::erase_58(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .erase_case(0x58)
    .run()
    .assert_same();
}

#[test]
fn proxy_construct_and_destruct() {
    // 0065cfb0: forwards to 0065d6e0.
    Diff::new(entry!(
        0x0065_cfb0,
        unplaced_a_007::destroy_vector_base(Ptr)
    ))
    .with_iterators()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let obj = sentinel(e, 0x18);
        let block = if case.word(0) != 0 { e.mem.alloc(4) } else { 0 };
        e.mem.set_u32(obj, block);
        vec![obj]
    })
    .run()
    .assert_same();

    // 0065d6e0: deallocates proxy word at +0 and calls empty base destructor 00483710.
    Diff::new(entry!(
        0x0065_d6e0,
        unplaced_a_007::destroy_container_proxy(Ptr)
    ))
    .with_iterators()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let obj = sentinel(e, 0x18);
        let block = if case.word(0) != 0 { e.mem.alloc(4) } else { 0 };
        e.mem.set_u32(obj, block);
        vec![obj]
    })
    .run()
    .assert_same();

    // 0065d3a0: vector base constructor, both allocation-succeeds and allocation-fails paths.
    Diff::new(entry!(
        0x0065_d3a0,
        unplaced_a_007::construct_vector_base(Ptr, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Flag, Input::Of(&[0, 0x55aa_1234])])
    .setup(|e, case: &Case| {
        world(e);
        e.mem.set_u32(FAIL_ALLOC, case.word(0));
        vec![sentinel(e, 0x18), case.word(1)]
    })
    .run()
    .assert_same();

    // 0065dc90: container proxy constructor, both block != 0 and block == 0 paths.
    Diff::new(entry!(
        0x0065_dc90,
        unplaced_a_007::construct_container_proxy(Ptr, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
    .setup(|e, case: &Case| {
        world(e);
        e.mem.set_u32(FAIL_ALLOC, case.word(0));
        vec![sentinel(e, 0x10), case.word(1)]
    })
    .run()
    .assert_same();

    // 0065de30: empty allocator copy constructor.
    Diff::new(entry!(
        0x0065_de30,
        unplaced_a_007::allocator_copy_construct(Ptr, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .setup(|e, case: &Case| {
        world(e);
        vec![sentinel(e, 8), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterators() {
    // 0065da80: in-bounds (first, middle, last), below first, above last, and null vector.
    Diff::new(entry!(
        0x0065_da80,
        unplaced_a_007::iterator_construct_checked(Ptr, u32, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .expect_stops(|case| case.word(0) == 5)
    .setup(|e, case: &Case| {
        world(e);
        let v = make_vector(e, 8, 3, 4);
        let first = e.mem.u32(v + 0x0c);
        let last = e.mem.u32(v + 0x10);
        let it = sentinel(e, 8);
        let (ptr, container) = match case.word(0) {
            0 => (first, v),
            1 => (first + 8, v),
            2 => (last, v),
            3 => (first.wrapping_sub(8), v),
            4 => (last + 8, v),
            _ => (first, 0),
        };
        vec![it, ptr, container]
    })
    .run()
    .assert_same();

    // 0065e000: forwarding wrapper to 0065da80.
    Diff::new(entry!(
        0x0065_e000,
        unplaced_a_007::iterator_construct_forward(Ptr, u32, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let v = make_vector(e, 8, 2, 3);
        let first = e.mem.u32(v + 0x0c);
        let last = e.mem.u32(v + 0x10);
        let ptr = match case.word(0) {
            0 => first,
            1 => first + 8,
            2 => last,
            _ => last + 8,
        };
        vec![sentinel(e, 8), ptr, v]
    })
    .run()
    .assert_same();

    // 0065ded0: make checked iterator into result slot.
    Diff::new(entry!(
        0x0065_ded0,
        unplaced_a_007::make_iterator(Ptr, Ptr, u32, u32) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        let v = make_vector(e, 0x0c, 2, 3);
        let first = e.mem.u32(v + 0x0c);
        let ptr = first + case.word(0) * 0x0c;
        vec![v, sentinel(e, 8), 0x7777_8888, ptr]
    })
    .run()
    .assert_same();

    // 0065db40: default constructor clears both words.
    Diff::new(entry!(
        0x0065_db40,
        unplaced_a_007::iterator_default_construct(Ptr) -> Ptr
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        world(e);
        vec![sentinel(e, 8)]
    })
    .run()
    .assert_same();

    // 0065dae0: pre-increment by 6 bytes: valid, at end, past end, and missing container proxy.
    Diff::new(entry!(0x0065_dae0, unplaced_a_007::iterator_inc_6(Ptr) -> Ptr))
        .with_iterators()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .expect_stops(|case| case.word(0) == 3)
        .setup(|e, case: &Case| {
            world(e);
            let v = make_vector(e, 6, 3, 4);
            let proxy = e.mem.u32(v);
            let first = e.mem.u32(v + 0x0c);
            let last = e.mem.u32(v + 0x10);
            let it = sentinel(e, 8);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(it, proxy);
                    e.mem.set_u32(it + 4, first);
                }
                1 => {
                    e.mem.set_u32(it, proxy);
                    e.mem.set_u32(it + 4, last);
                }
                2 => {
                    e.mem.set_u32(it, proxy);
                    e.mem.set_u32(it + 4, last + 6);
                }
                _ => {
                    // Null proxy triggers invalid_parameter_noinfo then null container deref.
                    e.mem.set_u32(it, 0);
                    e.mem.set_u32(it + 4, first);
                }
            }
            vec![it]
        })
        .run()
        .assert_same();

    // 0065dfd0: operator!= across equal, unequal, different containers, and missing container.
    Diff::new(entry!(
        0x0065_dfd0,
        unplaced_a_007::iterator_ne(Ptr, Ptr) -> u32
    ))
    .with_iterators()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let v1 = make_vector(e, 8, 2, 3);
        let v2 = make_vector(e, 8, 2, 3);
        let p1 = e.mem.u32(v1);
        let p2 = e.mem.u32(v2);
        let f1 = e.mem.u32(v1 + 0x0c);
        let a = sentinel(e, 8);
        let b = sentinel(e, 8);
        match case.word(0) {
            0 => {
                e.mem.set_u32(a, p1);
                e.mem.set_u32(a + 4, f1);
                e.mem.set_u32(b, p1);
                e.mem.set_u32(b + 4, f1);
            }
            1 => {
                e.mem.set_u32(a, p1);
                e.mem.set_u32(a + 4, f1);
                e.mem.set_u32(b, p1);
                e.mem.set_u32(b + 4, f1 + 8);
            }
            2 => {
                e.mem.set_u32(a, p1);
                e.mem.set_u32(a + 4, f1);
                e.mem.set_u32(b, p2);
                e.mem.set_u32(b + 4, f1);
            }
            _ => {
                e.mem.set_u32(a, 0);
                e.mem.set_u32(a + 4, f1);
                e.mem.set_u32(b, p1);
                e.mem.set_u32(b + 4, f1);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}
