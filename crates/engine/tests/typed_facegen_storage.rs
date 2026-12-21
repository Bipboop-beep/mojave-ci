//! FaceGen vector capacity, allocator forwarding, overflow and storage boundaries.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::facegen::vectors;

trait Storage {
    fn reserve(self, limit: u32, allocate: u32) -> Diff;
    fn maximum(self, inner: u32) -> Diff;
    fn forward(self, inner: u32) -> Diff;
    fn elements(self, stride: u32) -> Diff;
}
impl Storage for Diff {
    fn reserve(self, limit: u32, allocate: u32) -> Diff {
        self.goes_by_address(&[limit, allocate, 0x0065_f640])
            .inputs(&[Input::Of(&[0, 1, 7, 8, u32::MAX]), Input::Word])
            .setup(move |e, c| {
                let base = e.mem.alloc(24);
                for offset in [12, 16, 20] {
                    e.mem.set_u32(base + offset, 0xfeed_cafe);
                }
                let start = c.word(1);
                e.register_double(limit, |_, _| ret(7));
                e.register_double(allocate, move |_, _| ret(start));
                e.register_double(0x0065_f640, |_, _| ret(0));
                vec![base, c.word(0)]
            })
    }
    fn maximum(self, inner: u32) -> Diff {
        self.goes_by_address(&[inner])
            .inputs(&[Input::Word])
            .setup(|_, c| vec![c.word(0) & 0x7fff_ffff])
    }
    fn forward(self, inner: u32) -> Diff {
        self.goes_by_address(&[inner])
            .inputs(&[Input::Word])
            .setup(move |e, c| {
                e.register_double(inner, |_, a| ret(a[0].rotate_left(5) ^ a[1]));
                vec![0x1240, c.word(0)]
            })
    }
    fn elements(self, stride: u32) -> Diff {
        self.goes_by_address(&[0x0040_1000, 0x0044_d6c0, 0x00ec_7894])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Word])
            .setup(move |e, c| {
                let last = u32::MAX / stride;
                let count = [0, 1, last, last + 1, u32::MAX][c.word(0) as usize];
                e.register_double(0x0044_d6c0, |_, a| ret(a[0]));
                e.register_double(0x00ec_7894, |_, _| ret(0));
                e.register_double(0x0040_1000, |_, a| ret(a[0].wrapping_add(0x100)));
                vec![count, c.word(1)]
            })
    }
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
#[test]
fn buy_triples() {
    Diff::new(entry!(0x0065_cfd0, vectors::buy_triples(Ptr,u32) -> bool))
        .reserve(0x0065_db90, 0x0065_dbb0)
        .run()
        .assert_same();
}
#[test]
fn max_triples() {
    Diff::new(entry!(0x0065_db90, vectors::max_triples(Ptr) -> u32))
        .maximum(0x0065_e020)
        .run()
        .assert_same();
}
#[test]
fn limit_triples() {
    Diff::new(entry!(0x0065_e020, vectors::limit_triples(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_triples() {
    Diff::new(entry!(0x0065_dbb0, vectors::allocate_triples(Ptr,u32) -> u32))
        .forward(0x0065_e310)
        .run()
        .assert_same();
}
#[test]
fn storage_triples() {
    Diff::new(entry!(0x0065_e310, vectors::storage_triples(u32,u32) -> u32))
        .elements(12)
        .run()
        .assert_same();
}
#[test]
fn buy_pairs() {
    Diff::new(entry!(0x0065_d1c0, vectors::buy_pairs(Ptr,u32) -> bool))
        .reserve(0x0065_dbd0, 0x0065_dc20)
        .run()
        .assert_same();
}
#[test]
fn max_pairs() {
    Diff::new(entry!(0x0065_dbd0, vectors::max_pairs(Ptr) -> u32))
        .maximum(0x0065_e050)
        .run()
        .assert_same();
}
#[test]
fn limit_pairs() {
    Diff::new(entry!(0x0065_e050, vectors::limit_pairs(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_pairs() {
    Diff::new(entry!(0x0065_dc20, vectors::allocate_pairs(Ptr,u32) -> u32))
        .forward(0x0065_e3a0)
        .run()
        .assert_same();
}
#[test]
fn storage_pairs() {
    Diff::new(entry!(0x0065_e3a0, vectors::storage_pairs(u32,u32) -> u32))
        .elements(8)
        .run()
        .assert_same();
}
#[test]
fn buy_records_20() {
    Diff::new(entry!(0x0065_d2b0, vectors::buy_records_20(Ptr,u32) -> bool))
        .reserve(0x0065_dc40, 0x0065_dd50)
        .run()
        .assert_same();
}
#[test]
fn max_records_20() {
    Diff::new(entry!(0x0065_dc40, vectors::max_records_20(Ptr) -> u32))
        .maximum(0x0065_e080)
        .run()
        .assert_same();
}
#[test]
fn limit_records_20() {
    Diff::new(entry!(0x0065_e080, vectors::limit_records_20(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_records_20() {
    Diff::new(entry!(0x0065_dd50, vectors::allocate_records_20(Ptr,u32) -> u32))
        .forward(0x0065_e430)
        .run()
        .assert_same();
}
#[test]
fn storage_records_20() {
    Diff::new(entry!(0x0065_e430, vectors::storage_records_20(u32,u32) -> u32))
        .elements(32)
        .run()
        .assert_same();
}
#[test]
fn buy_records_2c() {
    Diff::new(entry!(0x0065_d3e0, vectors::buy_records_2c(Ptr,u32) -> bool))
        .reserve(0x0065_dd70, 0x0065_ddc0)
        .run()
        .assert_same();
}
#[test]
fn max_records_2c() {
    Diff::new(entry!(0x0065_dd70, vectors::max_records_2c(Ptr) -> u32))
        .maximum(0x0065_e0b0)
        .run()
        .assert_same();
}
#[test]
fn limit_records_2c() {
    Diff::new(entry!(0x0065_e0b0, vectors::limit_records_2c(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_records_2c() {
    Diff::new(entry!(0x0065_ddc0, vectors::allocate_records_2c(Ptr,u32) -> u32))
        .forward(0x0065_e4c0)
        .run()
        .assert_same();
}
#[test]
fn storage_records_2c() {
    Diff::new(entry!(0x0065_e4c0, vectors::storage_records_2c(u32,u32) -> u32))
        .elements(44)
        .run()
        .assert_same();
}
#[test]
fn buy_records_34() {
    Diff::new(entry!(0x0065_d4e0, vectors::buy_records_34(Ptr,u32) -> bool))
        .reserve(0x0065_dde0, 0x0065_de40)
        .run()
        .assert_same();
}
#[test]
fn max_records_34() {
    Diff::new(entry!(0x0065_dde0, vectors::max_records_34(Ptr) -> u32))
        .maximum(0x0065_e0e0)
        .run()
        .assert_same();
}
#[test]
fn limit_records_34() {
    Diff::new(entry!(0x0065_e0e0, vectors::limit_records_34(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_records_34() {
    Diff::new(entry!(0x0065_de40, vectors::allocate_records_34(Ptr,u32) -> u32))
        .forward(0x0065_e550)
        .run()
        .assert_same();
}
#[test]
fn storage_records_34() {
    Diff::new(entry!(0x0065_e550, vectors::storage_records_34(u32,u32) -> u32))
        .elements(52)
        .run()
        .assert_same();
}
#[test]
fn buy_records_38() {
    Diff::new(entry!(0x0065_d5e0, vectors::buy_records_38(Ptr,u32) -> bool))
        .reserve(0x0065_de60, 0x0065_deb0)
        .run()
        .assert_same();
}
#[test]
fn max_records_38() {
    Diff::new(entry!(0x0065_de60, vectors::max_records_38(Ptr) -> u32))
        .maximum(0x0065_e110)
        .run()
        .assert_same();
}
#[test]
fn limit_records_38() {
    Diff::new(entry!(0x0065_e110, vectors::limit_records_38(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_records_38() {
    Diff::new(entry!(0x0065_deb0, vectors::allocate_records_38(Ptr,u32) -> u32))
        .forward(0x0065_e5e0)
        .run()
        .assert_same();
}
#[test]
fn storage_records_38() {
    Diff::new(entry!(0x0065_e5e0, vectors::storage_records_38(u32,u32) -> u32))
        .elements(56)
        .run()
        .assert_same();
}
#[test]
fn buy_egm() {
    Diff::new(entry!(0x0065_d7e0, vectors::buy_egm(Ptr,u32) -> bool))
        .reserve(0x0065_def0, 0x0065_df40)
        .run()
        .assert_same();
}
#[test]
fn max_egm() {
    Diff::new(entry!(0x0065_def0, vectors::max_egm(Ptr) -> u32))
        .maximum(0x0065_e140)
        .run()
        .assert_same();
}
#[test]
fn limit_egm() {
    Diff::new(entry!(0x0065_e140, vectors::limit_egm(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_egm() {
    Diff::new(entry!(0x0065_df40, vectors::allocate_egm(Ptr,u32) -> u32))
        .forward(0x0065_e670)
        .run()
        .assert_same();
}
#[test]
fn storage_egm() {
    Diff::new(entry!(0x0065_e670, vectors::storage_egm(u32,u32) -> u32))
        .elements(28)
        .run()
        .assert_same();
}
#[test]
fn buy_egt() {
    Diff::new(entry!(0x0065_d980, vectors::buy_egt(Ptr,u32) -> bool))
        .reserve(0x0065_df60, 0x0065_dfb0)
        .run()
        .assert_same();
}
#[test]
fn max_egt() {
    Diff::new(entry!(0x0065_df60, vectors::max_egt(Ptr) -> u32))
        .maximum(0x0065_e170)
        .run()
        .assert_same();
}
#[test]
fn limit_egt() {
    Diff::new(entry!(0x0065_e170, vectors::limit_egt(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn allocate_egt() {
    Diff::new(entry!(0x0065_dfb0, vectors::allocate_egt(Ptr,u32) -> u32))
        .forward(0x0065_e700)
        .run()
        .assert_same();
}
#[test]
fn storage_egt() {
    Diff::new(entry!(0x0065_e700, vectors::storage_egt(u32,u32) -> u32))
        .elements(88)
        .run()
        .assert_same();
}

trait DestroyFixture {
    fn vector_range(self, inner: u32) -> Diff;
    fn tagged_range(self, inner: u32) -> Diff;
    fn walk(self, stride: u32, destroy: u32) -> Diff;
}

impl DestroyFixture for Diff {
    fn vector_range(self, inner: u32) -> Diff {
        self.goes_by_address(&[inner])
            .inputs(&[Input::Word, Input::Word])
            .setup(move |e, c| {
                e.register_double(inner, |_, _| ret(0));
                vec![e.mem.alloc(24), c.word(0), c.word(1)]
            })
    }
    fn tagged_range(self, inner: u32) -> Diff {
        self.goes_by_address(&[inner, 0x0065_e750])
            .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
            .setup(move |e, c| {
                let change = c.word(2) != 0;
                e.register_double(0x0065_e750, move |e, a| {
                    if change {
                        e.mem.set_u32(a[1], 0x1234);
                        e.mem.set_u32(a[2], 0x4567);
                    }
                    ret(0x1234_abcd)
                });
                e.register_double(inner, |_, _| ret(0));
                vec![c.word(0), c.word(1), 0x8100]
            })
    }
    fn walk(self, stride: u32, destroy: u32) -> Diff {
        self.goes_by_address(&[destroy])
            .inputs(&[
                Input::Of(&[0, 1, 3]),
                Input::Of(&[0x1000, 0xffff_fff0]),
                Input::Word,
            ])
            .setup(move |e, c| {
                let first = c.word(1);
                let last = first.wrapping_add(stride * c.word(0));
                e.register_double(destroy, |_, _| ret(0));
                vec![first, last, 0x8100, c.word(2)]
            })
    }
}
#[test]
fn destroy_triples() {
    Diff::new(entry!(0x0065_db60, vectors::destroy_triples(Ptr, u32, u32)))
        .vector_range(0x0065_e2d0)
        .run()
        .assert_same();
}
#[test]
fn range_triples() {
    Diff::new(entry!(0x0065_e2d0, vectors::range_triples(u32, u32, u32)))
        .tagged_range(0x0065_e820)
        .run()
        .assert_same();
}
#[test]
fn walk_triples() {
    Diff::new(entry!(
        0x0065_e820,
        vectors::walk_triples(u32, u32, u32, u32)
    ))
    .walk(12, 0x0065_e9a0)
    .run()
    .assert_same();
}
#[test]
fn destroy_pairs() {
    Diff::new(entry!(0x0065_dbf0, vectors::destroy_pairs(Ptr, u32, u32)))
        .vector_range(0x0065_e360)
        .run()
        .assert_same();
}
#[test]
fn range_pairs() {
    Diff::new(entry!(0x0065_e360, vectors::range_pairs(u32, u32, u32)))
        .tagged_range(0x0065_e850)
        .run()
        .assert_same();
}
#[test]
fn walk_pairs() {
    Diff::new(entry!(0x0065_e850, vectors::walk_pairs(u32, u32, u32, u32)))
        .walk(8, 0x0065_e9a0)
        .run()
        .assert_same();
}
#[test]
fn destroy_records_20() {
    Diff::new(entry!(
        0x0065_dc60,
        vectors::destroy_records_20(Ptr, u32, u32)
    ))
    .vector_range(0x0065_e3f0)
    .run()
    .assert_same();
}
#[test]
fn range_records_20() {
    Diff::new(entry!(
        0x0065_e3f0,
        vectors::range_records_20(u32, u32, u32)
    ))
    .tagged_range(0x0065_e880)
    .run()
    .assert_same();
}
#[test]
fn walk_records_20() {
    Diff::new(entry!(
        0x0065_e880,
        vectors::walk_records_20(u32, u32, u32, u32)
    ))
    .walk(32, 0x0065_e9c0)
    .run()
    .assert_same();
}
#[test]
fn destroy_records_2c() {
    Diff::new(entry!(
        0x0065_dd90,
        vectors::destroy_records_2c(Ptr, u32, u32)
    ))
    .vector_range(0x0065_e480)
    .run()
    .assert_same();
}
#[test]
fn range_records_2c() {
    Diff::new(entry!(
        0x0065_e480,
        vectors::range_records_2c(u32, u32, u32)
    ))
    .tagged_range(0x0065_e8b0)
    .run()
    .assert_same();
}
#[test]
fn walk_records_2c() {
    Diff::new(entry!(
        0x0065_e8b0,
        vectors::walk_records_2c(u32, u32, u32, u32)
    ))
    .walk(44, 0x0065_e9e0)
    .run()
    .assert_same();
}
#[test]
fn destroy_records_34() {
    Diff::new(entry!(
        0x0065_de00,
        vectors::destroy_records_34(Ptr, u32, u32)
    ))
    .vector_range(0x0065_e510)
    .run()
    .assert_same();
}
#[test]
fn range_records_34() {
    Diff::new(entry!(
        0x0065_e510,
        vectors::range_records_34(u32, u32, u32)
    ))
    .tagged_range(0x0065_e8e0)
    .run()
    .assert_same();
}
#[test]
fn walk_records_34() {
    Diff::new(entry!(
        0x0065_e8e0,
        vectors::walk_records_34(u32, u32, u32, u32)
    ))
    .walk(52, 0x0065_ea00)
    .run()
    .assert_same();
}
#[test]
fn destroy_records_38() {
    Diff::new(entry!(
        0x0065_de80,
        vectors::destroy_records_38(Ptr, u32, u32)
    ))
    .vector_range(0x0065_e5a0)
    .run()
    .assert_same();
}
#[test]
fn range_records_38() {
    Diff::new(entry!(
        0x0065_e5a0,
        vectors::range_records_38(u32, u32, u32)
    ))
    .tagged_range(0x0065_e910)
    .run()
    .assert_same();
}
#[test]
fn walk_records_38() {
    Diff::new(entry!(
        0x0065_e910,
        vectors::walk_records_38(u32, u32, u32, u32)
    ))
    .walk(56, 0x0065_ea20)
    .run()
    .assert_same();
}
#[test]
fn destroy_egm() {
    Diff::new(entry!(0x0065_df10, vectors::destroy_egm(Ptr, u32, u32)))
        .vector_range(0x0065_e630)
        .run()
        .assert_same();
}
#[test]
fn range_egm() {
    Diff::new(entry!(0x0065_e630, vectors::range_egm(u32, u32, u32)))
        .tagged_range(0x0065_e940)
        .run()
        .assert_same();
}
#[test]
fn walk_egm() {
    Diff::new(entry!(0x0065_e940, vectors::walk_egm(u32, u32, u32, u32)))
        .walk(28, 0x0065_ea40)
        .run()
        .assert_same();
}
#[test]
fn destroy_egt() {
    Diff::new(entry!(0x0065_df80, vectors::destroy_egt(Ptr, u32, u32)))
        .vector_range(0x0065_e6c0)
        .run()
        .assert_same();
}
#[test]
fn range_egt() {
    Diff::new(entry!(0x0065_e6c0, vectors::range_egt(u32, u32, u32)))
        .tagged_range(0x0065_e970)
        .run()
        .assert_same();
}
#[test]
fn walk_egt() {
    Diff::new(entry!(0x0065_e970, vectors::walk_egt(u32, u32, u32, u32)))
        .walk(88, 0x0065_ea60)
        .run()
        .assert_same();
}

trait ElementFixture {
    fn element(self, helper: u32, allocator: bool) -> Diff;
    fn deleting(self, body: u32) -> Diff;
}

impl ElementFixture for Diff {
    fn element(self, helper: u32, allocator: bool) -> Diff {
        self.goes_by_address(&[helper])
            .inputs(&[Input::Word])
            .setup(move |e, c| {
                e.register_double(helper, |_, _| ret(0));
                if allocator {
                    vec![0x1030, c.word(0)]
                } else {
                    vec![c.word(0)]
                }
            })
    }

    fn deleting(self, body: u32) -> Diff {
        self.goes_by_address(&[body, 0x0040_1030])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100, 0x101])])
            .setup(move |e, c| {
                e.register_double(body, |e, a| {
                    e.mem.set_u32(a[0], 0x1234);
                    ret(0)
                });
                e.register_double(0x0040_1030, |e, a| {
                    let old = e.mem.u32(a[0]);
                    e.mem.set_u32(a[0], old + 1);
                    ret(0)
                });
                vec![e.mem.alloc(0x58), c.word(0)]
            })
    }
}
#[test]
fn destroy_trivial() {
    Diff::new(entry!(0x0065_e9a0, vectors::destroy_trivial(Ptr, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|_, c| vec![0x1234, c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn destroy_one_records_20() {
    Diff::new(entry!(
        0x0065_e9c0,
        vectors::destroy_one_records_20(Ptr, u32)
    ))
    .element(0x0065_eb00, true)
    .run()
    .assert_same();
}
#[test]
fn end_lifetime_records_20() {
    Diff::new(entry!(0x0065_eb00, vectors::end_lifetime_records_20(u32)))
        .element(0x0065_ec10, false)
        .run()
        .assert_same();
}
#[test]
fn delete_records_20() {
    Diff::new(entry!(0x0065_ec10, vectors::delete_records_20(Ptr,u32) -> Ptr))
        .deleting(0x0065_ed30)
        .run()
        .assert_same();
}
#[test]
fn destroy_one_records_2c() {
    Diff::new(entry!(
        0x0065_e9e0,
        vectors::destroy_one_records_2c(Ptr, u32)
    ))
    .element(0x0065_eb10, true)
    .run()
    .assert_same();
}
#[test]
fn end_lifetime_records_2c() {
    Diff::new(entry!(0x0065_eb10, vectors::end_lifetime_records_2c(u32)))
        .element(0x0065_ec40, false)
        .run()
        .assert_same();
}
#[test]
fn delete_records_2c() {
    Diff::new(entry!(0x0065_ec40, vectors::delete_records_2c(Ptr,u32) -> Ptr))
        .deleting(0x0065_ed50)
        .run()
        .assert_same();
}
#[test]
fn destroy_one_records_34() {
    Diff::new(entry!(
        0x0065_ea00,
        vectors::destroy_one_records_34(Ptr, u32)
    ))
    .element(0x0065_eb20, true)
    .run()
    .assert_same();
}
#[test]
fn end_lifetime_records_34() {
    Diff::new(entry!(0x0065_eb20, vectors::end_lifetime_records_34(u32)))
        .element(0x0065_ec70, false)
        .run()
        .assert_same();
}
#[test]
fn delete_records_34() {
    Diff::new(entry!(0x0065_ec70, vectors::delete_records_34(Ptr,u32) -> Ptr))
        .deleting(0x0065_ed70)
        .run()
        .assert_same();
}
#[test]
fn destroy_one_records_38() {
    Diff::new(entry!(
        0x0065_ea20,
        vectors::destroy_one_records_38(Ptr, u32)
    ))
    .element(0x0065_eb30, true)
    .run()
    .assert_same();
}
#[test]
fn end_lifetime_records_38() {
    Diff::new(entry!(0x0065_eb30, vectors::end_lifetime_records_38(u32)))
        .element(0x0065_eca0, false)
        .run()
        .assert_same();
}
#[test]
fn delete_records_38() {
    Diff::new(entry!(0x0065_eca0, vectors::delete_records_38(Ptr,u32) -> Ptr))
        .deleting(0x0065_edd0)
        .run()
        .assert_same();
}
#[test]
fn destroy_one_egm() {
    Diff::new(entry!(0x0065_ea40, vectors::destroy_one_egm(Ptr, u32)))
        .element(0x0065_eb40, true)
        .run()
        .assert_same();
}
#[test]
fn end_lifetime_egm() {
    Diff::new(entry!(0x0065_eb40, vectors::end_lifetime_egm(u32)))
        .element(0x0065_ecd0, false)
        .run()
        .assert_same();
}
#[test]
fn delete_egm() {
    Diff::new(entry!(0x0065_ecd0, vectors::delete_egm(Ptr,u32) -> Ptr))
        .deleting(0x0065_ee30)
        .run()
        .assert_same();
}
#[test]
fn destroy_one_egt() {
    Diff::new(entry!(0x0065_ea60, vectors::destroy_one_egt(Ptr, u32)))
        .element(0x0065_eb50, true)
        .run()
        .assert_same();
}
#[test]
fn end_lifetime_egt() {
    Diff::new(entry!(0x0065_eb50, vectors::end_lifetime_egt(u32)))
        .element(0x0065_ed00, false)
        .run()
        .assert_same();
}
#[test]
fn delete_egt() {
    Diff::new(entry!(0x0065_ed00, vectors::delete_egt(Ptr,u32) -> Ptr))
        .deleting(0x0065_ee50)
        .run()
        .assert_same();
}

trait CleanupFixture {
    fn with_storage(self, destroy: u32, stride: u32) -> Diff;
}
impl CleanupFixture for Diff {
    fn with_storage(self, destroy: u32, stride: u32) -> Diff {
        self.goes_by_address(&[destroy, 0x0064_df10])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, c| {
                let base = e.mem.alloc(24);
                let mode = c.word(0);
                let first = if mode == 0 { 0 } else { 0x8100 };
                e.mem.set_u32(base + 12, first);
                e.mem.set_u32(
                    base + 16,
                    if mode == 1 { first } else { first + stride * 2 },
                );
                e.mem.set_u32(
                    base + 20,
                    if mode == 3 {
                        first - 17
                    } else {
                        first + stride * 3
                    },
                );
                e.register_double(destroy, move |e, a| {
                    if mode == 4 {
                        e.mem.set_u32(a[0] + 12, 0x8000);
                        e.mem.set_u32(a[0] + 20, 0x8200);
                    }
                    ret(0)
                });
                e.register_double(0x0064_df10, |_, _| ret(0));
                vec![base]
            })
    }
}
#[test]
fn buy_colours() {
    Diff::new(entry!(0x0065_d0d0,vectors::buy_colours(Ptr,u32)->bool))
        .reserve(0x0064_de90, 0x0064_df30)
        .run()
        .assert_same();
}
#[test]
fn tidy_triples() {
    Diff::new(entry!(0x0065_d050, vectors::tidy_triples(Ptr)))
        .with_storage(0x0065_db60, 12)
        .run()
        .assert_same();
}
#[test]
fn tidy_colours() {
    Diff::new(entry!(0x0065_d150, vectors::tidy_colours(Ptr)))
        .with_storage(0x0064_dee0, 16)
        .run()
        .assert_same();
}
#[test]
fn tidy_pairs() {
    Diff::new(entry!(0x0065_d240, vectors::tidy_pairs(Ptr)))
        .with_storage(0x0065_dbf0, 8)
        .run()
        .assert_same();
}
#[test]
fn tidy_records_20() {
    Diff::new(entry!(0x0065_d330, vectors::tidy_records_20(Ptr)))
        .with_storage(0x0065_dc60, 32)
        .run()
        .assert_same();
}
#[test]
fn tidy_records_2c() {
    Diff::new(entry!(0x0065_d460, vectors::tidy_records_2c(Ptr)))
        .with_storage(0x0065_dd90, 44)
        .run()
        .assert_same();
}
#[test]
fn tidy_records_34() {
    Diff::new(entry!(0x0065_d560, vectors::tidy_records_34(Ptr)))
        .with_storage(0x0065_de00, 52)
        .run()
        .assert_same();
}
#[test]
fn tidy_records_38() {
    Diff::new(entry!(0x0065_d660, vectors::tidy_records_38(Ptr)))
        .with_storage(0x0065_de80, 56)
        .run()
        .assert_same();
}
#[test]
fn tidy_egm() {
    Diff::new(entry!(0x0065_d860, vectors::tidy_egm(Ptr)))
        .with_storage(0x0065_df10, 28)
        .run()
        .assert_same();
}
#[test]
fn tidy_egt() {
    Diff::new(entry!(0x0065_da00, vectors::tidy_egt(Ptr)))
        .with_storage(0x0065_df80, 88)
        .run()
        .assert_same();
}

trait MemberFixture {
    fn members(self, callees: &'static [u32]) -> Diff;
}
impl MemberFixture for Diff {
    fn members(self, callees: &'static [u32]) -> Diff {
        self.goes_by_address(callees).setup(move |e, _| {
            for &addr in callees {
                e.register_double(addr, |_, _| ret(0));
            }
            vec![e.mem.alloc(0x58)]
        })
    }
}
#[test]
fn release_records_20() {
    Diff::new(entry!(0x0065_ed30, vectors::release_records_20(Ptr)))
        .members(&[0x0044_a540])
        .run()
        .assert_same();
}
#[test]
fn release_records_2c() {
    Diff::new(entry!(0x0065_ed50, vectors::release_records_2c(Ptr)))
        .members(&[0x0044_a540])
        .run()
        .assert_same();
}
#[test]
fn release_records_34() {
    Diff::new(entry!(0x0065_ed70, vectors::release_records_34(Ptr)))
        .members(&[0x0065_c6a0, 0x0044_a540])
        .run()
        .assert_same();
}
#[test]
fn release_records_38() {
    Diff::new(entry!(0x0065_edd0, vectors::release_records_38(Ptr)))
        .members(&[0x0044_a040, 0x0044_a540])
        .run()
        .assert_same();
}
#[test]
fn release_egm() {
    Diff::new(entry!(0x0065_ee30, vectors::release_egm(Ptr)))
        .members(&[0x0065_ee70])
        .run()
        .assert_same();
}
#[test]
fn release_egt() {
    Diff::new(entry!(0x0065_ee50, vectors::release_egt(Ptr)))
        .members(&[0x00ec_5fce])
        .run()
        .assert_same();
}
#[test]
fn release_deltas() {
    Diff::new(entry!(0x0065_ee70, vectors::release_deltas(Ptr)))
        .members(&[0x0065_f430, 0x0065_cfb0])
        .run()
        .assert_same();
}
#[test]
fn release_plane() {
    Diff::new(entry!(0x0065_f060, vectors::release_plane(Ptr)))
        .members(&[0x0065_7f60, 0x0065_cfb0])
        .run()
        .assert_same();
}

#[test]
fn checked_position() {
    Diff::new(entry!(0x0065_da80,vectors::checked_position(Ptr,u32,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, _, owner) = iterator_fixture(e, c);
            vec![it, c.word(0), owner]
        })
        .run()
        .assert_same();
}

#[test]
fn advance_delta() {
    Diff::new(entry!(0x0065_dae0,vectors::advance_delta(Ptr)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, _, _) = iterator_fixture(e, c);
            vec![it]
        })
        .run()
        .assert_same();
}

#[test]
fn empty_position() {
    Diff::new(entry!(0x0065_db40,vectors::empty_position(Ptr)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, _, _) = iterator_fixture(e, c);
            vec![it]
        })
        .run()
        .assert_same();
}

#[test]
fn rebind_position() {
    Diff::new(entry!(0x0065_ded0,vectors::rebind_position(Ptr,Ptr,u32,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (v, it, _, _) = iterator_fixture(e, c);
            vec![v, it, 77, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn positions_differ() {
    Diff::new(entry!(0x0065_dfd0,vectors::positions_differ(Ptr,Ptr)->u32))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, other, _) = iterator_fixture(e, c);
            vec![it, other]
        })
        .run()
        .assert_same();
}

#[test]
fn position() {
    Diff::new(entry!(0x0065_e000,vectors::position(Ptr,u32,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, _, owner) = iterator_fixture(e, c);
            vec![it, c.word(0), owner]
        })
        .run()
        .assert_same();
}

#[test]
fn same_position() {
    Diff::new(entry!(0x0065_e1a0,vectors::same_position(Ptr,Ptr)->bool))
        .family(&engine_typed::facegen::FACEGEN)
        .goes_by_address(&[
            0x0044_ac20,
            0x005c_a4f0,
            0x0060_b980,
            0x004b_0460,
            0x00ec_7c56,
            0x0044_dee0,
        ])
        .inputs(&[
            Input::Of(&[9, 10, 16, 22, 23, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let (_, it, other, _) = iterator_fixture(e, c);
            vec![it, other]
        })
        .run()
        .assert_same();
}

fn iterator_fixture(e: &mut Engine, c: &engine_core::typed::diff::Case) -> (u32, u32, u32, u32) {
    e.register_double(0x0044_ac20, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    let v = e.mem.alloc(24);
    let it = e.mem.alloc(8);
    let other = e.mem.alloc(8);
    let owner = if c.word(1) == 0 { 0 } else { v };
    e.mem.set_u32(v + 12, 10);
    e.mem.set_u32(v + 16, 22);
    e.mem.set_u32(it, owner);
    e.mem.set_u32(it + 4, c.word(0));
    e.mem.set_u32(other + 4, 16);
    e.register_double(0x00ec_7c56, |_, _| ret(0));
    e.register_double(0x005c_a4f0, move |_, _| ret(u32::from(owner != 0)));
    e.register_double(0x0060_b980, move |_, _| ret(v));
    let compatible = c.word(1) == 1;
    e.register_double(0x004b_0460, move |_, _| ret(u32::from(compatible)));
    (v, it, other, owner)
}

#[test]
fn iterator_tag() {
    Diff::new((0x0065_e750, vectors::iterator_tag as engine_core::AbiFn))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff]),
        ])
        .setup(|_, c| vec![c.word(1), 5, 7][..c.word(0) as usize].to_vec())
        .run()
        .assert_same();
}

#[test]
fn drop_vector_base() {
    Diff::new(entry!(0x0065_cfb0, vectors::drop_vector_base(Ptr)))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0044_abd0,
            0x006e_6da0,
            0x008c_71b0,
            0x0048_3710,
            0x0040_1030,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let v = e.mem.alloc(24);
            let proxy = if c.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(v, proxy);
            e.register_double(0x0044_abd0, move |_, _| ret(proxy));
            e.register_double(0x0040_1030, |_, _| ret(0));
            vec![v]
        })
        .run()
        .assert_same();
}

#[test]
fn drop_proxy() {
    Diff::new(entry!(0x0065_d6e0, vectors::drop_proxy(Ptr)))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0044_abd0,
            0x006e_6da0,
            0x008c_71b0,
            0x0048_3710,
            0x0040_1030,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let v = e.mem.alloc(24);
            let proxy = if c.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(v, proxy);
            e.register_double(0x0044_abd0, move |_, _| ret(proxy));
            e.register_double(0x0040_1030, |_, _| ret(0));
            vec![v]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_allocator() {
    Diff::new(entry!(0x0065_de30,vectors::copy_allocator(Ptr,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0044_abd0,
            0x006e_6da0,
            0x008c_71b0,
            0x0048_3710,
            0x0040_1030,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let v = e.mem.alloc(24);
            let proxy = if c.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(v, proxy);
            e.register_double(0x0044_abd0, move |_, _| ret(proxy));
            e.register_double(0x0040_1030, |_, _| ret(0));
            vec![v, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn make_proxy() {
    Diff::new(entry!(0x0065_dc90,vectors::make_proxy(Ptr,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0044_abd0,
            0x006e_6da0,
            0x008c_71b0,
            0x0048_3710,
            0x0040_1030,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let v = e.mem.alloc(24);
            let proxy = if c.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(v, proxy);
            e.register_double(0x0044_abd0, move |_, _| ret(proxy));
            e.register_double(0x0040_1030, |_, _| ret(0));
            vec![v, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn make_vector_base() {
    Diff::new(entry!(0x0065_d3a0,vectors::make_vector_base(Ptr,u32)->Ptr))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0044_abd0,
            0x006e_6da0,
            0x008c_71b0,
            0x0048_3710,
            0x0040_1030,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let v = e.mem.alloc(24);
            let proxy = if c.word(0) == 0 { 0 } else { e.mem.alloc(4) };
            e.mem.set_u32(v, proxy);
            e.register_double(0x0044_abd0, move |_, _| ret(proxy));
            e.register_double(0x0040_1030, |_, _| ret(0));
            vec![v, c.word(1)]
        })
        .run()
        .assert_same();
}
