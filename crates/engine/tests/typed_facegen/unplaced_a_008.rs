//! Differential tests for `engine_typed::facegen::unplaced_a_008` (`0065e1a0`..=`0065f0c0`,
//! 63 functions).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::{cell_refs, crt, dispatch, draw_f, facegen, forms, lockfree, scene, scripts};
use facegen::unplaced_a_008;

/// All five x87 control words exercised on float-touching tests.
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

/// Scratch page holding stand-in counters and call logs.
const SCRATCH: u32 = 0x0310_0000;
const INVALID_COUNT: u32 = SCRATCH;
const THROW_COUNT: u32 = SCRATCH + 4;
const THROW_OBJECT: u32 = SCRATCH + 8;
const THROW_INFO: u32 = SCRATCH + 0xc;
const BAD_ALLOC_COUNT: u32 = SCRATCH + 0x10;
const NEW_LAST_SIZE: u32 = SCRATCH + 0x14;
const DELETE_COUNT: u32 = SCRATCH + 0x18;
const DELETE_LAST: u32 = SCRATCH + 0x1c;
const DTOR_COUNT: u32 = SCRATCH + 0x20;
const DTOR_TRACE: u32 = SCRATCH + 0x100;

/// Sentinel fill byte for output and object buffers so unwritten bytes are detected.
const SENTINEL: u8 = 0x6b;

/// Float bit patterns: fractional asymmetric values, negative zero, signaling NaN and quiet NaN.
const FLOAT_BITS: [u32; 6] = [
    1.375_f32.to_bits(),
    (-3.141_592_5_f32).to_bits(),
    0.000_123_45_f32.to_bits(),
    0x8000_0000, // -0.0
    0x7f80_0001, // signaling NaN -> quieted by FLD/FSTP
    0x7fc1_2345, // quiet NaN with payload
];

/// Callees whose work `facegen::vectors::tidy` (`0065f430`) skips because element destroy is empty.
const TIDY_SKIPPED: [u32; 1] = [0x0065_f400];

trait UnplacedA008Diff {
    fn batch(self) -> Diff;
    fn maybe_tidy(self, element: u32) -> Diff;
    fn allocate_cases(self, element: u32) -> Diff;
    fn destroy_range_cases(self, element: u32) -> Diff;
    fn destroy_each_cases(self, element: u32) -> Diff;
    fn allocator_destroy_cases(self, element: u32) -> Diff;
    fn destroy_one_cases(self, element: u32) -> Diff;
    fn deleting_destruct_cases(self, element: u32) -> Diff;
    fn destruct_cases(self, element: u32) -> Diff;
    fn checked_copy_cases(self, element: u32) -> Diff;
    fn inner_copy_cases(self, element: u32) -> Diff;
    fn each_copy_cases(self, element: u32) -> Diff;
    fn vector_assign_cases(self, element: u32) -> Diff;
}

impl UnplacedA008Diff for Diff {
    fn batch(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .family(&cell_refs::CELL_REFS)
            .family(&scripts::SCRIPTS)
            .family(&scene::SCENE)
            .family_with_doubles(&crt::CRT)
            .family_with_doubles(&draw_f::DRAW_F)
            .family_with_doubles(&dispatch::DISPATCH)
            .family_with_doubles(&forms::FORMS)
            .family_with_doubles(&lockfree::LOCKFREE)
            .max_cases(256)
    }

    fn maybe_tidy(self, element: u32) -> Diff {
        if element == 0x1c {
            self.ignore_calls(&TIDY_SKIPPED)
        } else {
            self
        }
    }

    fn allocate_cases(self, element: u32) -> Diff {
        let limit = u32::MAX / element;
        let counts: &'static [u32] = vec![0, 1, 5, limit, limit + 1].leak();
        self.batch()
            .inputs(&[Input::Of(counts), Input::Of(&[0, 0xdead_beef])])
            .setup(|e, case: &Case| {
                setup_world(e, true);
                vec![case.word(0), case.word(1)]
            })
    }

    fn destroy_range_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let count = case.word(0);
                let first = build_destroy_array(e, element, count);
                let alloc = sentinel_alloc(e, 4);
                vec![first, first + count * element, alloc]
            })
    }

    fn destroy_each_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x77])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let count = case.word(0);
                let first = build_destroy_array(e, element, count);
                let alloc = sentinel_alloc(e, 4);
                vec![first, first + count * element, alloc, case.word(1)]
            })
    }

    fn allocator_destroy_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let obj = build_destroy_array(e, element, 1);
                let alloc = if case.word(0) == 0 {
                    sentinel_alloc(e, 4)
                } else {
                    0x0700_0008
                };
                vec![alloc, obj]
            })
    }

    fn destroy_one_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, _| {
                setup_world(e, false);
                vec![build_destroy_array(e, element, 1)]
            })
    }

    fn deleting_destruct_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let obj = build_destroy_array(e, element, 1);
                vec![obj, case.word(0)]
            })
    }

    fn destruct_cases(self, element: u32) -> Diff {
        self.batch()
            .maybe_tidy(element)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let obj = if element == 0x18 {
                    let v = sentinel_alloc(e, 0x18);
                    let cap = if case.word(0) == 0 { 0 } else { 3 };
                    init_vector_at(e, v, 6, cap.min(2), cap, 0, 17);
                    v
                } else {
                    build_destroy_array(e, element, 1)
                };
                vec![obj]
            })
    }

    fn checked_copy_cases(self, element: u32) -> Diff {
        self.batch()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let (first, last, dst) = setup_morph_copy_buffers(e, element, case.word(0));
                vec![first, last, dst]
            })
    }

    fn inner_copy_cases(self, element: u32) -> Diff {
        self.batch()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let (first, last, dst) = setup_morph_copy_buffers(e, element, case.word(0));
                vec![first, last, dst, 1, 2, 3]
            })
    }

    fn each_copy_cases(self, element: u32) -> Diff {
        self.batch()
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let (first, last, dst) = setup_morph_copy_buffers(e, element, case.word(0));
                vec![first, last, dst, 0, 0, 0]
            })
    }

    fn vector_assign_cases(self, element: u32) -> Diff {
        self.batch()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
            .setup(move |e, case: &Case| {
                setup_world(e, false);
                let mine = sentinel_alloc(e, 0x18);
                let theirs = sentinel_alloc(e, 0x18);
                match case.word(0) {
                    0 => {
                        init_vector_at(e, mine, element, 3, 4, 0, 11);
                        return vec![mine, mine];
                    }
                    1 => {
                        init_vector_at(e, mine, element, 3, 4, 0, 13);
                        init_vector_at(e, theirs, element, 0, 0, 0, 17);
                    }
                    2 => {
                        init_vector_at(e, mine, element, 4, 5, 0, 19);
                        init_vector_at(e, theirs, element, 2, 3, 0, 23);
                    }
                    3 => {
                        init_vector_at(e, mine, element, 3, 5, 0, 29);
                        init_vector_at(e, theirs, element, 3, 3, 0, 31);
                    }
                    4 => {
                        init_vector_at(e, mine, element, 2, 6, 0, 37);
                        init_vector_at(e, theirs, element, 5, 5, 0, 41);
                    }
                    5 | 7 => {
                        let extra = if element == 6 { 5 } else { 0 };
                        init_vector_at(e, mine, element, 2, 3, extra, 43);
                        init_vector_at(e, theirs, element, 7, 7, 0, 47);
                        if case.word(0) == 7 {
                            // Empty the source during deallocation. The fresh size query must
                            // now pass zero to _Buy and skip the uninitialized copy.
                            e.register_double(0x0040_1030, move |e, _| {
                                let first = e.mem.u32(theirs + 0xc);
                                e.mem.set_u32(theirs + 0x10, first);
                                Ret::default()
                            });
                        }
                    }
                    _ => {
                        init_vector_at(e, mine, element, 0, 0, 0, 53);
                        init_vector_at(e, theirs, element, 4, 4, 0, 59);
                    }
                }
                vec![mine, theirs]
            })
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn bump(e: &mut Engine, at: u32) {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

fn record_dtor(e: &mut Engine, tag: u32, target: u32) {
    let n = e.mem.u32(DTOR_COUNT);
    e.mem.set_u32(DTOR_COUNT, n + 1);
    if n < 64 {
        e.mem.set_u32(DTOR_TRACE + n * 8, tag);
        e.mem.set_u32(DTOR_TRACE + n * 8 + 4, target);
    }
}

/// Allocates a `size`-byte block initialized with [`SENTINEL`].
fn sentinel_alloc(e: &mut Engine, size: u32) -> u32 {
    let addr = e.mem.alloc(size.max(4));
    e.mem.write(addr, &vec![SENTINEL; size.max(4) as usize]);
    addr
}

/// Installs stand-ins for throwing/allocating/destructing external callees.
fn setup_world(e: &mut Engine, small_new: bool) {
    e.map(SCRATCH, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");

    e.register_double(0x00ec_7c56, |e, _| {
        bump(e, INVALID_COUNT);
        Ret::default()
    });
    e.register_double(0x00ec_7894, |e, a| {
        bump(e, THROW_COUNT);
        e.mem.set_u32(THROW_OBJECT, a[0]);
        e.mem.set_u32(THROW_INFO, a[1]);
        Ret::default()
    });
    e.register_double(0x0044_d6c0, |e, a| {
        bump(e, BAD_ALLOC_COUNT);
        e.mem.set_u32(a[0], 0x0bad_0000 | (a[1] & 0xffff));
        ret(a[0])
    });
    if small_new {
        e.register_double(0x0040_1000, |e, a| {
            e.mem.set_u32(NEW_LAST_SIZE, a[0]);
            ret(e.mem.alloc(0x20))
        });
    } else {
        e.register_double(0x0040_1000, |e, a| {
            e.mem.set_u32(NEW_LAST_SIZE, a[0]);
            ret(e.mem.alloc(a[0].max(4)))
        });
    }
    e.register_double(0x0040_1030, |e, a| {
        bump(e, DELETE_COUNT);
        e.mem.set_u32(DELETE_LAST, a[0]);
        Ret::default()
    });
    e.register_double(0x0044_a540, |e, a| {
        record_dtor(e, 1, a[0]);
        ret(a[0])
    });
    e.register_double(0x0044_a040, |e, a| {
        record_dtor(e, 2, a[0]);
        Ret::default()
    });
    // Let the vector destructors release their storage and proxies. Only the
    // empty base destructor records the vector address after each proxy release.
    e.register_double(0x0048_3710, |e, a| {
        record_dtor(e, 4, a[0]);
        Ret::default()
    });
}

/// Initializes a 0x18-byte checked vector at `vec_addr` with a real proxy pointing back to it,
/// optional backing storage of `capacity` elements (`extra_end_bytes` added to `_Myend`), and
/// `size` initialized elements of `element` bytes filled with a deterministic pattern.
fn init_vector_at(
    e: &mut Engine,
    vec_addr: u32,
    element: u32,
    size: u32,
    capacity: u32,
    extra_end_bytes: u32,
    seed: u32,
) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, vec_addr);
    e.mem.set_u32(vec_addr, proxy);
    e.mem.set_u32(vec_addr + 4, 0x0102_0304);
    e.mem.set_u32(vec_addr + 8, 0x0506_0708);
    if capacity == 0 {
        e.mem.set_u32(vec_addr + 0xc, 0);
        e.mem.set_u32(vec_addr + 0x10, 0);
        e.mem.set_u32(vec_addr + 0x14, 0);
    } else {
        let alloc_bytes = capacity * element + extra_end_bytes + 4;
        let buf = sentinel_alloc(e, alloc_bytes);
        for i in 0..(size * element) {
            e.mem
                .set_u8(buf + i, (i.wrapping_mul(13).wrapping_add(seed)) as u8);
        }
        e.mem.set_u32(vec_addr + 0xc, buf);
        e.mem.set_u32(vec_addr + 0x10, buf + size * element);
        e.mem
            .set_u32(vec_addr + 0x14, buf + capacity * element + extra_end_bytes);
    }
}

/// Initializes a 0x1c-byte EGM morph record at `addr`.
fn init_morph_1c_at(e: &mut Engine, addr: u32, float_bits: u32, size: u32, cap: u32, seed: u32) {
    e.mem.set_u32(addr, float_bits);
    init_vector_at(e, addr + 4, 6, size, cap, 0, seed);
}

/// Initializes a 0x58-byte EGT morph record at `addr`.
fn init_morph_58_at(
    e: &mut Engine,
    addr: u32,
    float_bits: u32,
    sizes: [u32; 3],
    caps: [u32; 3],
    seed: u32,
) {
    e.mem.set_u32(addr, float_bits);
    e.mem.set_u32(addr + 4, 0x1111_0000 | seed);
    e.mem.set_u32(addr + 8, 0x2222_0000 | (seed + 1));
    e.mem.set_u32(addr + 0xc, 0x3333_0000 | (seed + 2));
    for i in 0..3 {
        init_vector_at(
            e,
            addr + 0x10 + (i as u32) * 0x18,
            1,
            sizes[i],
            caps[i],
            0,
            seed + (i as u32) * 31,
        );
    }
}

fn build_destroy_array(e: &mut Engine, element: u32, count: u32) -> u32 {
    let base = sentinel_alloc(e, count.max(1) * element);
    for i in 0..count {
        let item = base + i * element;
        if element == 0x34 {
            init_vector_at(e, item + 0x1c, 12, 2, 3, 0, i + 1);
        } else if element == 0x1c {
            init_morph_1c_at(
                e,
                item,
                FLOAT_BITS[(i as usize) % FLOAT_BITS.len()],
                2,
                3,
                i + 1,
            );
        } else if element == 0x58 {
            init_morph_58_at(
                e,
                item,
                FLOAT_BITS[(i as usize) % FLOAT_BITS.len()],
                [1, 2, 0],
                [2, 2, 0],
                i + 1,
            );
        }
    }
    base
}

fn setup_morph_copy_buffers(e: &mut Engine, element: u32, count: u32) -> (u32, u32, u32) {
    let src = sentinel_alloc(e, count.max(1) * element);
    let dst = sentinel_alloc(e, count.max(1) * element);
    for i in 0..count {
        let bits = FLOAT_BITS[(i as usize) % FLOAT_BITS.len()];
        if element == 0x1c {
            init_morph_1c_at(e, src + i * element, bits, i + 1, i + 2, 5 + i * 7);
            init_morph_1c_at(e, dst + i * element, 0.5_f32.to_bits(), 1, 2, 91 + i);
        } else {
            init_morph_58_at(
                e,
                src + i * element,
                bits,
                [i + 1, 2, 0],
                [i + 1, 3, 0],
                13 + i * 5,
            );
            init_morph_58_at(
                e,
                dst + i * element,
                (-0.5_f32).to_bits(),
                [2, 1, 1],
                [2, 2, 2],
                71 + i,
            );
        }
    }
    (src, src + count * element, dst)
}

#[test]
fn unplaced_a_008_iterator_equals() {
    Diff::new(entry!(
        0x0065_e1a0,
        unplaced_a_008::iterator_equals(Ptr, Ptr) -> bool
    ))
    .batch()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case: &Case| {
        setup_world(e, false);
        let a = sentinel_alloc(e, 8);
        let b = sentinel_alloc(e, 8);
        let (ca, cb) = match case.word(0) {
            0 => (0x0400_1000, 0x0400_1000),
            1 => (0x0400_1000, 0x0400_2000),
            2 => (0, 0x0400_1000),
            _ => (0x0400_1000, 0),
        };
        e.mem.set_u32(a, ca);
        e.mem.set_u32(b, cb);
        e.mem.set_u32(a + 4, 0x0500_0100);
        e.mem.set_u32(
            b + 4,
            if case.word(1) == 0 {
                0x0500_0100
            } else {
                0x0500_0118
            },
        );
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_iterator_tag() {
    Diff::new((0x0065_e750, unplaced_a_008::iterator_tag_entry as AbiFn))
        .batch()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x0012_3456, 0x5a00_0001, 0xabff_ee11, 0xff00_0000]),
        ])
        .setup(|e, case: &Case| {
            setup_world(e, false);
            let ecx = case.word(1);
            match case.word(0) {
                0 => vec![],
                1 => vec![ecx],
                2 => vec![ecx, 0x1122_3344],
                _ => vec![ecx, 0x1122_3344, 0x5566_7788],
            }
        })
        .run()
        .assert_same();
}

#[test]
fn unplaced_a_008_allocators() {
    Diff::new(entry!(0x0065_e310, unplaced_a_008::allocate_c(u32, u32) -> u32))
        .allocate_cases(0xc)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e3a0, unplaced_a_008::allocate_8(u32, u32) -> u32))
        .allocate_cases(8)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e430, unplaced_a_008::allocate_20(u32, u32) -> u32))
        .allocate_cases(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e4c0, unplaced_a_008::allocate_2c(u32, u32) -> u32))
        .allocate_cases(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e550, unplaced_a_008::allocate_34(u32, u32) -> u32))
        .allocate_cases(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e5e0, unplaced_a_008::allocate_38(u32, u32) -> u32))
        .allocate_cases(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e670, unplaced_a_008::allocate_1c(u32, u32) -> u32))
        .allocate_cases(0x1c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_e700, unplaced_a_008::allocate_58(u32, u32) -> u32))
        .allocate_cases(0x58)
        .run()
        .assert_same();
}

#[test]
fn unplaced_a_008_destroy_ranges() {
    Diff::new(entry!(
        0x0065_e2d0,
        unplaced_a_008::destroy_range_c(u32, u32, u32)
    ))
    .destroy_range_cases(0xc)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e360,
        unplaced_a_008::destroy_range_8(u32, u32, u32)
    ))
    .destroy_range_cases(8)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e3f0,
        unplaced_a_008::destroy_range_20(u32, u32, u32)
    ))
    .destroy_range_cases(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e480,
        unplaced_a_008::destroy_range_2c(u32, u32, u32)
    ))
    .destroy_range_cases(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e510,
        unplaced_a_008::destroy_range_34(u32, u32, u32)
    ))
    .destroy_range_cases(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e5a0,
        unplaced_a_008::destroy_range_38(u32, u32, u32)
    ))
    .destroy_range_cases(0x38)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e630,
        unplaced_a_008::destroy_range_1c(u32, u32, u32)
    ))
    .destroy_range_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e6c0,
        unplaced_a_008::destroy_range_58(u32, u32, u32)
    ))
    .destroy_range_cases(0x58)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_destroy_each() {
    Diff::new(entry!(
        0x0065_e820,
        unplaced_a_008::destroy_each_c(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0xc)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e850,
        unplaced_a_008::destroy_each_8(u32, u32, u32, u32)
    ))
    .destroy_each_cases(8)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e880,
        unplaced_a_008::destroy_each_20(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e8b0,
        unplaced_a_008::destroy_each_2c(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e8e0,
        unplaced_a_008::destroy_each_34(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e910,
        unplaced_a_008::destroy_each_38(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x38)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e940,
        unplaced_a_008::destroy_each_1c(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e970,
        unplaced_a_008::destroy_each_58(u32, u32, u32, u32)
    ))
    .destroy_each_cases(0x58)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_allocator_destroy() {
    Diff::new(entry!(
        0x0065_e9a0,
        unplaced_a_008::allocator_destroy_plain(Ptr, u32)
    ))
    .allocator_destroy_cases(0xc)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e9c0,
        unplaced_a_008::allocator_destroy_20(Ptr, u32)
    ))
    .allocator_destroy_cases(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e9e0,
        unplaced_a_008::allocator_destroy_2c(Ptr, u32)
    ))
    .allocator_destroy_cases(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ea00,
        unplaced_a_008::allocator_destroy_34(Ptr, u32)
    ))
    .allocator_destroy_cases(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ea20,
        unplaced_a_008::allocator_destroy_38(Ptr, u32)
    ))
    .allocator_destroy_cases(0x38)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ea40,
        unplaced_a_008::allocator_destroy_1c(Ptr, u32)
    ))
    .allocator_destroy_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ea60,
        unplaced_a_008::allocator_destroy_58(Ptr, u32)
    ))
    .allocator_destroy_cases(0x58)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_destroy_one() {
    Diff::new(entry!(0x0065_eb00, unplaced_a_008::destroy_one_20(u32)))
        .destroy_one_cases(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_eb10, unplaced_a_008::destroy_one_2c(u32)))
        .destroy_one_cases(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_eb20, unplaced_a_008::destroy_one_34(u32)))
        .destroy_one_cases(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_eb30, unplaced_a_008::destroy_one_38(u32)))
        .destroy_one_cases(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_eb40, unplaced_a_008::destroy_one_1c(u32)))
        .destroy_one_cases(0x1c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_eb50, unplaced_a_008::destroy_one_58(u32)))
        .destroy_one_cases(0x58)
        .run()
        .assert_same();
}

#[test]
fn unplaced_a_008_deleting_destructors() {
    Diff::new(entry!(
        0x0065_ec10,
        unplaced_a_008::deleting_destruct_20(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ec40,
        unplaced_a_008::deleting_destruct_2c(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ec70,
        unplaced_a_008::deleting_destruct_34(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_eca0,
        unplaced_a_008::deleting_destruct_38(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x38)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ecd0,
        unplaced_a_008::deleting_destruct_1c(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ed00,
        unplaced_a_008::deleting_destruct_58(Ptr, u32) -> Ptr
    ))
    .deleting_destruct_cases(0x58)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_destructors() {
    Diff::new(entry!(0x0065_ed30, unplaced_a_008::destruct_20(Ptr)))
        .destruct_cases(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ed50, unplaced_a_008::destruct_2c(Ptr)))
        .destruct_cases(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ed70, unplaced_a_008::destruct_34(Ptr)))
        .destruct_cases(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_edd0, unplaced_a_008::destruct_38(Ptr)))
        .destruct_cases(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ee30, unplaced_a_008::destruct_1c(Ptr)))
        .destruct_cases(0x1c)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ee50, unplaced_a_008::destruct_58(Ptr)))
        .destruct_cases(0x58)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_ee70,
        unplaced_a_008::destruct_six_vector(Ptr)
    ))
    .destruct_cases(0x18)
    .ignore_calls(&TIDY_SKIPPED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_f060,
        unplaced_a_008::destruct_byte_vector(Ptr)
    ))
    .destruct_cases(0x18)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_assign_1c_and_58() {
    Diff::new(entry!(
        0x0065_eb60,
        unplaced_a_008::assign_1c(Ptr, Ptr) -> Ptr
    ))
    .batch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&FLOAT_BITS),
        Input::Of(&[0, 1, 2, 4]),
        Input::Of(&[0, 2, 3]),
    ])
    .setup(|e, case: &Case| {
        setup_world(e, false);
        let dst = sentinel_alloc(e, 0x1c);
        let src = sentinel_alloc(e, 0x1c);
        init_morph_1c_at(e, dst, (-0.75_f32).to_bits(), case.word(2), 3, 11);
        init_morph_1c_at(e, src, case.word(0), case.word(1), case.word(1).max(2), 29);
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0065_eb90,
        unplaced_a_008::assign_58(Ptr, Ptr) -> Ptr
    ))
    .batch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&FLOAT_BITS), Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        setup_world(e, false);
        let dst = sentinel_alloc(e, 0x58);
        let src = sentinel_alloc(e, 0x58);
        let dst_sizes = match case.word(1) {
            0 => [0, 2, 4],
            1 => [3, 0, 1],
            _ => [2, 2, 2],
        };
        init_morph_58_at(e, dst, 0.25_f32.to_bits(), dst_sizes, [3, 3, 4], 7);
        init_morph_58_at(e, src, case.word(0), [2, 5, 0], [2, 5, 0], 43);
        vec![dst, src]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_morph_copies() {
    Diff::new(entry!(
        0x0065_e1f0,
        unplaced_a_008::copy_1c_checked(u32, u32, u32) -> u32
    ))
    .checked_copy_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e760,
        unplaced_a_008::copy_1c(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .inner_copy_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ea80,
        unplaced_a_008::copy_each_1c(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .each_copy_cases(0x1c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e260,
        unplaced_a_008::copy_58_checked(u32, u32, u32) -> u32
    ))
    .checked_copy_cases(0x58)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_e7c0,
        unplaced_a_008::copy_58(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .inner_copy_cases(0x58)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_eac0,
        unplaced_a_008::copy_each_58(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .each_copy_cases(0x58)
    .run()
    .assert_same();
}

#[test]
fn unplaced_a_008_vector_assign() {
    Diff::new(entry!(
        0x0065_eed0,
        unplaced_a_008::assign_vector_six(Ptr, Ptr) -> Ptr
    ))
    .vector_assign_cases(6)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_f0c0,
        unplaced_a_008::assign_vector_bytes(Ptr, Ptr) -> Ptr
    ))
    .vector_assign_cases(1)
    .run()
    .assert_same();
}

fn calls_to(e: &Engine, callee: u32) -> usize {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(addr, _)| *addr == callee)
        .count()
}

#[test]
fn unplaced_a_008_loop_callee_counts() {
    for (element, range, destroy) in [
        (0xc, 0x0065_e2d0, 0x0065_e9a0),
        (8, 0x0065_e360, 0x0065_e9a0),
        (0x20, 0x0065_e3f0, 0x0065_e9c0),
        (0x2c, 0x0065_e480, 0x0065_e9e0),
        (0x34, 0x0065_e510, 0x0065_ea00),
        (0x38, 0x0065_e5a0, 0x0065_ea20),
        (0x1c, 0x0065_e630, 0x0065_ea40),
        (0x58, 0x0065_e6c0, 0x0065_ea60),
    ] {
        let mut e = Engine::new();
        setup_world(&mut e, false);
        let base = build_destroy_array(&mut e, element, 3);
        e.call_log = Some(vec![]);
        e.call(range, &args![base, base + 3 * element, 0x7000u32]);
        assert_eq!(calls_to(&e, destroy), 3, "record size {element:#x}");
        match element {
            0x34 => {
                assert_eq!(calls_to(&e, 0x0065_c6a0), 3);
                assert_eq!(calls_to(&e, 0x0065_cfb0), 3);
                assert_eq!(e.mem.u32(DELETE_COUNT), 6);
                assert_eq!(e.mem.u32(DTOR_COUNT), 6);
                for i in 0..3 {
                    assert_eq!(e.mem.u32(DTOR_TRACE + 16 * i + 4), base + 0x34 * i + 0x1c);
                    assert_eq!(e.mem.u32(DTOR_TRACE + 16 * i + 12), base + 0x34 * i);
                }
            }
            0x38 => assert_eq!(e.mem.u32(DTOR_COUNT), 6),
            0x1c => {
                assert_eq!(calls_to(&e, 0x0065_cfb0), 3);
                assert_eq!(e.mem.u32(DELETE_COUNT), 6);
            }
            0x58 => {
                assert_eq!(calls_to(&e, 0x0065_f060), 9);
                assert_eq!(calls_to(&e, 0x0065_7f60), 9);
                assert_eq!(calls_to(&e, 0x0065_cfb0), 9);
                // Each record has three proxies and two allocated byte buffers.
                assert_eq!(e.mem.u32(DELETE_COUNT), 15);
                assert_eq!(e.mem.u32(DTOR_COUNT), 9);
                for i in 0..3 {
                    for j in 0..3 {
                        let vector = base + 0x58 * i + 0x10 + 0x18 * (2 - j);
                        assert_eq!(e.mem.u32(DTOR_TRACE + 8 * (3 * i + j) + 4), vector);
                    }
                }
            }
            _ => {}
        }
    }
}

#[test]
fn unplaced_a_008_copy_callee_counts() {
    for &word in ROUNDING_BY_THREAD {
        for (element, copy, assign, member, members) in [
            (0x1c, 0x0065_e1f0, 0x0065_eb60, 0x0065_eed0, 1),
            (0x58, 0x0065_e260, 0x0065_eb90, 0x0065_f0c0, 3),
        ] {
            let mut e = Engine::new();
            setup_world(&mut e, false);
            let (first, last, dst) = setup_morph_copy_buffers(&mut e, element, 3);
            e.call_log = Some(vec![]);
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            let end = e.call(copy, &args![first, last, dst]).u32();
            engine_core::x87::set_control_word(saved);
            assert_eq!(end, dst + 3 * element);
            assert_eq!(calls_to(&e, assign), 3);
            assert_eq!(calls_to(&e, member), 3 * members);
        }
    }
}
