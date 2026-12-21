//! Differential tests for batch forms-016 (29 functions) against their translations.
//!
//! Differential coverage for every forms-016 registration.
//! Each test names only the leaf family, so every other `typed_call!` goes by address over
//! a stand-in and is listed in `goes_by_address`; `e.call`/`e.vcall` callees (the warning
//! printer `005b5e40`, the overridable `00474cb0`, vtable slots) are stubbed with
//! `register_double` but are not `typed_call!` sites, so they are not listed.
//! At integration the harness reports any reached `typed_call!` missing from
//! `goes_by_address`, so those lists and the stand-in behaviours may need refinement.
//! The batch functions are re-exported from `engine_typed::forms::forms_016`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::forms::forms_016;

// ---------------------------------------------------------------------------
// Small helpers.
// ---------------------------------------------------------------------------

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// A stand-in that answers `eax`.
fn answer(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| ret(eax));
}

/// Stand-ins that do nothing and answer nothing.
fn quiet_all(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

/// Page 0 with a null vtable, so a read or virtual call on a null pointer runs as the exe's
/// would (every slot answers 0).
const NULL_SLOT: u32 = 0x0300_1000;
fn null_page(e: &mut Engine) {
    e.map(0, 0x1000);
    e.register_double(NULL_SLOT, |_, _| ret(0));
    let vt = e.mem.alloc(0x200);
    for slot in (0..0x200).step_by(4) {
        e.mem.set_u32(vt + slot, NULL_SLOT);
    }
    e.mem.set_u32(0, vt);
}

/// A zeroed block of `size` bytes.
fn block(e: &mut Engine, size: u32) -> u32 {
    e.mem.alloc(size)
}

// ---------------------------------------------------------------------------
// form_map_support — 0043a080 refill.
// ---------------------------------------------------------------------------

const BLOCK_COUNT: u32 = 0x0118_8f7c;

#[test]
fn refill_links_a_fresh_block() {
    Diff::new(entry!(0x0043_a080, forms_016::refill()))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[2, 3, 4, 9])])
        .setup(|e, c| {
            e.map(0x0118_8000, 0x1000);
            e.map(0x011c_5000, 0x1000);
            null_page(e);
            e.mem.set_u32(BLOCK_COUNT, c.word(0));
            // operator_new answers a fresh zeroed block of the requested size.
            e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            vec![]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// experiencepoints — 006705b0 get_experience_points.
// ---------------------------------------------------------------------------

#[test]
fn experience_points_pick_the_kinds_table() {
    Diff::new(entry!(
        0x0067_05b0,
        forms_016::experience_points_get_experience_points(u32, i32) -> i32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0067_0670])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, u32::MAX]), Input::Word])
    .setup(|e, c| {
        e.map(0x0119_b000, 0x1000);
        null_page(e);
        // The stride query answers a value derived from its three words.
        e.register_double(0x0067_0670, |_, a| {
            ret((a[0] as i32)
                .wrapping_add(a[1] as i32)
                .wrapping_add(a[2] as i32) as u32)
        });
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsworldlocation — 00527a40 / 00527a80 / 00527ac0.
// ---------------------------------------------------------------------------

const FAR_DISTANCE: u32 = 0x0101_6970;

/// Two locations whose `pSpace` (+0xc) the case chooses equal or different.
fn two_locations(e: &mut Engine, same_space: bool) -> (u32, u32) {
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f32(FAR_DISTANCE, f32::MAX);
    let this = block(e, 0x10);
    let other = block(e, 0x10);
    e.mem.set_f32(this, 1.0);
    e.mem.set_f32(this + 4, 2.0);
    e.mem.set_f32(this + 8, 3.0);
    e.mem.set_f32(other, 4.0);
    e.mem.set_f32(other + 4, 5.0);
    e.mem.set_f32(other + 8, 6.0);
    e.mem.set_u32(this + 0xc, 0x2000);
    e.mem
        .set_u32(other + 0xc, if same_space { 0x2000 } else { 0x3000 });
    (this, other)
}

/// The subtract stand-in: writes other-this into the out point and answers it.
fn subtract_double(e: &mut Engine) {
    e.register_double(0x0043_9ef0, |e, a| {
        for k in 0..3u32 {
            let d = e.mem.f32(a[0] + 4 * k) - e.mem.f32(a[2] + 4 * k);
            e.mem.set_f32(a[1] + 4 * k, d);
        }
        ret(a[1])
    });
}

/// The squared-length stand-in: answers ST0 with the sum of squares.
fn length_squared_double(e: &mut Engine) {
    e.register_double(0x004a_7290, |e, a| {
        let mut sum = 0.0f64;
        for k in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * k) as f64;
            sum += v * v;
        }
        st0(sum)
    });
}

#[test]
fn distance_squared_same_or_different_space() {
    Diff::new(entry!(
        0x0052_7a40,
        forms_016::bgs_world_location_get_distance_squared(Ptr, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_9ef0, 0x004a_7290])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        null_page(e);
        let (this, other) = two_locations(e, c.word(0) == 0);
        subtract_double(e);
        length_squared_double(e);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn distance_same_or_different_space() {
    Diff::new(entry!(
        0x0052_7a80,
        forms_016::bgs_world_location_get_distance(Ptr, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_9ef0, 0x0045_7990])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        null_page(e);
        let (this, other) = two_locations(e, c.word(0) == 0);
        subtract_double(e);
        e.register_double(0x0045_7990, |e, a| {
            let mut sum = 0.0f64;
            for k in 0..3u32 {
                let v = e.mem.f32(a[0] + 4 * k) as f64;
                sum += v * v;
            }
            st0(sum.sqrt())
        });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn scaled_distance_squared_same_or_different_space() {
    Diff::new(entry!(
        0x0052_7ac0,
        forms_016::fn_00527ac0(Ptr, Ptr, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_9ef0, 0x004a_7290])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        null_page(e);
        let (this, other) = two_locations(e, c.word(0) == 0);
        let scale = block(e, 0xc);
        e.mem.set_f32(scale, 2.0);
        e.mem.set_f32(scale + 4, 3.0);
        e.mem.set_f32(scale + 8, 4.0);
        subtract_double(e);
        length_squared_double(e);
        vec![this, other, scale]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// formcomponentcollection — 0047c070 init_form_component_array.
// ---------------------------------------------------------------------------

#[test]
fn init_component_array_casts_every_slot() {
    Diff::new(entry!(
        0x0047_c070,
        forms_016::form_component_collection_init_form_component_array(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0047_c540, 0x00ec_43fb])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x0118_3000, 0x1000);
        e.map(0x0118_5000, 0x1000);
        e.map(0x0118_6000, 0x1000);
        null_page(e);
        let this = block(e, 0x98);
        let form = block(e, 0x20);
        // The clear answers nothing; the cast answers the target descriptor + 1,
        // or null for one component when the case says so.
        quiet_all(e, &[0x0047_c540]);
        let null_one = c.word(0) != 0;
        e.register_double(0x00ec_43fb, move |_, a| {
            if null_one && a[3] == 0x0118_3218 {
                ret(0)
            } else {
                ret(a[3].wrapping_add(1))
            }
        });
        vec![this, form]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgstouchspellform — 0047beb0 init_item.
// ---------------------------------------------------------------------------

const WARNING: u32 = 0x005b_5e40;

#[test]
fn touch_spell_init_item_resolves_and_warns() {
    Diff::new(entry!(
        0x0047_beb0,
        forms_016::bgs_touch_spell_form_init_item(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0048_4e60,
        0x0048_5d50,
        0x0048_39c0,
        0x00ec_43fb,
        0x0040_94f0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.map(0x0101_a000, 0x1000);
        e.map(0x0118_3000, 0x1000);
        null_page(e);
        let scenario = c.word(0);
        let this = block(e, 0x10);
        // The loaded spell id at +4; 0 means there is nothing to do.
        e.mem
            .set_u32(this + 4, if scenario == 0 { 0 } else { 0x1234 });
        let owner = if scenario == 3 { block(e, 0x20) } else { 0 };
        answer(e, 0x0048_4e60, 0x9000);
        e.register_double(0x0048_5d50, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id.wrapping_add(0x100));
            Ret::default()
        });
        answer(e, 0x0048_39c0, 0x5000);
        let cast_ok = scenario != 2;
        let spell = block(e, 0x40);
        let spell_vtable = block(e, 0x200);
        let kind_slot = block(e, 4);
        e.mem.set_u32(spell + 0x18, spell_vtable);
        e.mem.set_u32(spell_vtable + 0x18, kind_slot);
        answer(e, kind_slot, 6);
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if cast_ok { spell } else { 0 })
        });
        answer(e, 0x0047_4cb0, 0);
        e.register_double(0x0040_94f0, |_, _| ret(1));
        quiet_all(e, &[WARNING]);
        vec![this, owner]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgstalkingactivator — 004fe890 / 004ff0e0 / 004ff1a0 / 004ff980.
// ---------------------------------------------------------------------------

/// The record loaders share a shape: LoadForm, clear flag 8, then chunk by chunk.
/// With the chunk reader answering 0 the loop body never runs.
fn loader_world(e: &mut Engine) -> (u32, u32) {
    null_page(e);
    let this = block(e, 0x100);
    let file = block(e, 0x100);
    quiet_all(e, &[0x0048_5110, 0x0048_4ab0, 0x0047_26f0]);
    answer(e, 0x0047_26b0, 0); // get_tes_chunk: no chunks
    (this, file)
}

#[test]
fn talking_activator_load_with_no_chunks() {
    Diff::new(entry!(
        0x004f_e890,
        forms_016::fn_004fe890(Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0048_5110,
        0x0048_4ab0,
        0x0047_26b0,
        0x0048_7050,
        0x0048_92d0,
        0x0040_1660,
        0x0047_2890,
        0x0040_3570,
        0x0048_a7b0,
        0x0047_81e0,
        0x006e_cd40,
        0x0048_cd90,
        0x004f_ebb0,
        0x004f_ebd0,
        0x004f_ebf0,
        0x0047_26f0,
    ])
    .setup(|e, _| {
        let (this, file) = loader_world(e);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn set_temp_ref_stores_and_flags() {
    Diff::new(entry!(0x004f_f0e0, forms_016::fn_004ff0e0(Ptr, Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x008d_6f30, 0x004f_f7e0, 0x006a_7af0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            null_page(e);
            let this = block(e, 0x100);
            let vtable = block(e, 0x200);
            let set_flags = block(e, 4);
            let clear_flags = block(e, 4);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x48, set_flags);
            e.mem.set_u32(vtable + 0x4c, clear_flags);
            quiet_all(e, &[set_flags, clear_flags]);
            let scenario = c.word(0);
            // A reference with a vtable whose slot 0x100 answers whether it is accepted.
            let reference = if scenario == 0 {
                0
            } else {
                let r = block(e, 0x20);
                let vt = block(e, 0x200);
                e.mem.set_u32(r, vt);
                let slot = block(e, 4);
                e.mem.set_u32(vt + 0x100, slot);
                e.register_double(slot, move |_, _| ret(if scenario == 2 { 0 } else { 1 }));
                r
            };
            vec![this, reference]
        })
        .run()
        .assert_same();
}

#[test]
fn add_distance_float_to_list() {
    Diff::new(entry!(0x004f_f980, forms_016::fn_004ff980(Ptr, Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1000, 0x004f_fa60])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            null_page(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            let this = block(e, 0x10);
            let value = block(e, 4);
            let bits = match c.word(0) {
                0 => 0.0f32.to_bits(),
                1 => 1.5f32.to_bits(),
                _ => (-2.5f32).to_bits(),
            };
            e.mem.set_u32(value, bits);
            e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            e.register_double(0x004f_fa60, |_, a| ret(a[0]));
            vec![this, value]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_stations_in_range_with_null_list() {
    Diff::new(entry!(
        0x004f_f1a0,
        forms_016::bgs_talking_activator_get_radio_stations_in_range_of_ref(Ptr, Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x008d_6f30,
        0x0057_5d70,
        0x0056_b210,
        0x0056_b140,
        0x0057_2380,
        0x0056_b190,
        0x006d_4eb0,
        0x006f_48b0,
        0x006d_4d20,
        0x006f_4930,
        0x004f_f980,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_6000, 0x1000);
        e.map(0x0102_5000, 0x1000);
        e.map(0x011c_8000, 0x1000);
        null_page(e);
        let reference = block(e, 0x20);
        let stations = if c.word(0) == 0 { 0 } else { block(e, 0x10) };
        let distances = if c.word(0) == 0 { 0 } else { block(e, 0x10) };
        quiet_all(
            e,
            &[
                0x008d_6f30,
                0x0057_5d70,
                0x0056_b210,
                0x0056_b140,
                0x0057_2380,
                0x0056_b190,
                0x006d_4eb0,
                0x006f_48b0,
                0x006d_4d20,
                0x006f_4930,
                0x004f_f980,
                WARNING,
                0x005a_e3d0,
            ],
        );
        vec![reference, stations, distances]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgstextureset — 00593140 create_null_texture_set, 005928a0 load.
// ---------------------------------------------------------------------------

#[test]
fn create_null_texture_set_when_absent_or_present() {
    Diff::new(entry!(
        0x0059_3140,
        forms_016::bgs_texture_set_create_null_texture_set()
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x00aa_13e0, 0x0059_22e0, 0x0046_03b0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x0103_3000, 0x1000);
        e.map(0x011c_3000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        null_page(e);
        e.mem
            .set_u32(0x011c_a898, if c.word(0) == 0 { 0 } else { 0x7000 });
        e.register_double(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
        quiet_all(e, &[0x0059_22e0, 0x0046_03b0]);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_set_load_with_no_chunks() {
    Diff::new(entry!(
        0x0059_28a0,
        forms_016::fn_005928a0(Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0048_5110,
        0x0048_4ab0,
        0x0047_26b0,
        0x0048_e3d0,
        0x0047_2840,
        0x0040_1000,
        0x0059_3240,
        0x0059_3450,
        0x0040_1660,
        0x0047_2890,
        0x0047_26f0,
        0x0040_6d30,
        0x0040_6d50,
        0x00af_4200,
        0x00af_d270,
        0x00af_6540,
        0x0040_8da0,
    ])
    .setup(|e, _| {
        e.map(0x0103_3000, 0x1000);
        e.map(0x011c_3000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        let (this, file) = loader_world(e);
        let empty = block(e, 1);
        answer(e, 0x0040_8da0, empty);
        vec![this, file]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// medialocationcontroller — 00596190 init_item_list.
// ---------------------------------------------------------------------------

#[test]
fn media_location_init_item_list_over_nodes() {
    Diff::new(entry!(
        0x0059_6190,
        forms_016::media_location_controller_init_item_list(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0048_4e60,
        0x0048_5d50,
        0x0048_39c0,
        0x00ec_43fb,
        0x0040_37b0,
        0x0090_5330,
        0x0063_f7b0,
        0x0040_37d0,
        0x0072_6c60,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.map(0x0103_4000, 0x1000);
        e.map(0x0118_3000, 0x1000);
        e.map(0x0118_6000, 0x1000);
        null_page(e);
        let this = block(e, 0x20);
        let list = block(e, 0x10);
        if c.word(0) != 0 {
            let node = block(e, 0x10);
            e.mem.set_u32(list, node);
            e.mem.set_u32(node + 4, 0x1234);
        }
        answer(e, 0x0048_4e60, 0x9000);
        quiet_all(e, &[0x0048_5d50]);
        answer(e, 0x0048_39c0, 0x5000);
        answer(e, 0x00ec_43fb, 0x6000);
        quiet_all(
            e,
            &[
                0x0040_37b0,
                0x0090_5330,
                0x0063_f7b0,
                0x0040_37d0,
                0x0072_6c60,
                WARNING,
            ],
        );
        vec![this, list]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// mediaset — 00598bc0 load, 005991b0 save.
// ---------------------------------------------------------------------------

#[test]
fn media_set_load_with_no_chunks() {
    Diff::new(entry!(
        0x0059_8bc0,
        forms_016::media_set_load(Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0048_5110,
        0x0048_4ab0,
        0x0047_26b0,
        0x0047_27f0,
        0x0048_61f0,
        0x0040_1660,
        0x0047_2890,
        0x0048_7050,
        0x0047_26f0,
    ])
    .setup(|e, _| {
        e.map(0x0103_4000, 0x1000);
        let (this, file) = loader_world(e);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn media_set_save_writes_chunks() {
    Diff::new(entry!(0x0059_91b0, forms_016::media_set_save(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_7010,
            0x0048_5910,
            0x0048_56f0,
            0x0048_58f0,
            0x0048_5e00,
            0x0048_5680,
            0x0040_48e0,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(0x0103_4000, 0x1000);
            null_page(e);
            let this = block(e, 0xd0);
            e.mem
                .set_u32(this + 0x44, if c.word(0) == 0 { 0 } else { 0x1234 });
            let first_form = block(e, 0x10);
            let second_form = block(e, 0x10);
            e.mem.set_u32(first_form + 0xc, 0x1111);
            e.mem.set_u32(second_form + 0xc, 0x2222);
            e.mem.set_u32(this + 0xbc, first_form);
            e.mem.set_u32(this + 0xc0, second_form);
            quiet_all(
                e,
                &[
                    0x0048_55a0,
                    0x0048_7010,
                    0x0048_5910,
                    0x0048_56f0,
                    0x0048_58f0,
                    0x0048_5e00,
                    0x0048_5680,
                    0x0040_48e0,
                ],
            );
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// creaturesounds — 005f0480 load_creature_sound.
// ---------------------------------------------------------------------------

#[test]
fn creature_sound_load_with_no_chunks() {
    Diff::new(entry!(
        0x005f_0480,
        forms_016::creature_sounds_load_creature_sound(Ptr, Ptr, u32, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0047_26b0,
        0x0047_27f0,
        0x0040_1000,
        0x0048_5d50,
        0x0048_39c0,
        0x00ec_43fb,
        0x0047_26f0,
        0x0047_2890,
        0x005e_3570,
        0x005f_0900,
        0x0040_1030,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x0104_7000, 0x1000);
        e.map(0x0118_3000, 0x1000);
        null_page(e);
        let this = block(e, 0x20);
        let file = block(e, 0x100);
        let creature = block(e, 0x20);
        answer(e, 0x0047_26b0, 0); // no chunks
        quiet_all(
            e,
            &[
                0x0047_27f0,
                0x0048_5d50,
                0x0047_26f0,
                0x0047_2890,
                0x005e_3570,
                0x005f_0900,
                0x0040_1030,
                WARNING,
            ],
        );
        e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
        answer(e, 0x0048_39c0, 0x5000);
        answer(e, 0x00ec_43fb, 0x6000);
        vec![this, file, c.word(0), creature]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgstextureusemap — 004aa900 write_to_file.
// ---------------------------------------------------------------------------

#[test]
fn texture_use_map_write_to_file_opens_and_writes() {
    Diff::new(entry!(
        0x004a_a900,
        forms_016::bgs_texture_use_map_write_to_file(Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x00b0_0260,
        0x004b_9ba0,
        0x006b_7f20,
        0x0065_3270,
        0x00af_fd10,
        0x00af_f240,
        0x0040_37b0,
        0x0043_b1b0,
        0x00af_fbb0,
        0x0044_0e30,
        0x0040_37d0,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x0101_f000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        null_page(e);
        let this = block(e, 0x20);
        let name = block(e, 0x20);
        let open = c.word(0) != 0;
        e.register_double(0x00af_f300, move |_, _| ret(u32::from(open)));
        answer(e, 0x004b_9ba0, 0); // the map's first position: empty
        quiet_all(
            e,
            &[
                0x00b0_0260,
                0x006b_7f20,
                0x0065_3270,
                0x00af_fd10,
                0x00af_f240,
                0x0040_37b0,
                0x0043_b1b0,
                0x00af_fbb0,
                0x0044_0e30,
                0x0040_37d0,
                0x005a_e380,
                0x0040_6f60,
            ],
        );
        vec![this, name]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// gameplayformulas — eleven functions.
// ---------------------------------------------------------------------------

/// The double constants and the setting reader the formulas share.
const HUNDRED: u32 = 0x0101_7a40;
const HALF: u32 = 0x0101_1588;
const TEN: u32 = 0x0102_0758;
const ONE: u32 = 0x0101_2070;
const TENTH: u32 = 0x0101_ffa0;
const FIFTH: u32 = 0x0101_8a90;
const SEVEN_TENTHS: u32 = 0x0104_ee98;

/// Map the globals the formulas read and stand in the setting reader: every setting
/// answers the same scratch float, so both sides compute on identical inputs.
fn gameplay_world(e: &mut Engine, setting: f32) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_7000,
        0x0101_8000,
        0x0101_f000,
        0x0102_0000,
        0x0104_e000,
        0x0119_b000,
        0x011c_f000,
        0x011d_0000,
        0x011d_1000,
    ] {
        e.map(page, 0x1000);
    }
    null_page(e);
    e.mem.set_f64(HUNDRED, 100.0);
    e.mem.set_f64(HALF, 0.5);
    e.mem.set_f64(TEN, 10.0);
    e.mem.set_f64(ONE, 1.0);
    e.mem.set_f64(TENTH, 0.1);
    e.mem.set_f64(FIFTH, 0.2);
    e.mem.set_f64(SEVEN_TENTHS, 0.7);
    let sv = e.mem.alloc(4);
    e.mem.set_f32(sv, setting);
    e.register_double(0x0040_3e20, move |_, _| ret(sv));
}

#[test]
fn repaired_condition_over_skill_and_conditions() {
    Diff::new(entry!(
        0x0064_8090,
        forms_016::game_play_formulas_get_repaired_condition(i32, f32, f32, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0040_ebd0,
        0x0040_4010,
        0x004b_d510,
        0x00ec_62c0,
        0x0040_3e20,
    ])
    .inputs(&[Input::Word, Input::F32, Input::F32, Input::Of(&[0, 1])])
    .max_cases(48)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        e.register_double(0x0040_ebd0, |_, a| {
            st0(f32::from_bits(a[0]).min(f32::from_bits(a[1])) as f64)
        });
        e.register_double(0x0040_4010, |_, a| {
            st0(f32::from_bits(a[0]).max(f32::from_bits(a[1])) as f64)
        });
        e.register_double(0x004b_d510, |_, a| ret(a[0]));
        e.register_double(0x00ec_62c0, |_, a| ret(a[0]));
        let out = if c.word(3) == 0 { 0 } else { block(e, 4) };
        vec![c.word(0), c.f32(1).to_bits(), c.f32(2).to_bits(), out]
    })
    .run()
    .assert_same();
}

#[test]
fn repair_cost_over_skill_condition_value() {
    Diff::new(entry!(
        0x0064_8230,
        forms_016::game_play_formulas_get_repair_cost(i32, f32, f32) -> i32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004b_d510, 0x00ec_62c0, 0x0064_7b70, 0x0040_3e20])
    .inputs(&[Input::Word, Input::F32, Input::F32])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        e.register_double(0x004b_d510, |_, a| ret(a[0]));
        e.register_double(0x00ec_62c0, |_, a| ret(a[0]));
        e.register_double(0x0064_7b70, |_, a| ret(a[0]));
        vec![c.word(0), c.f32(1).to_bits(), c.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn one_value_formula_over_mode_and_flags() {
    Diff::new(entry!(
        0x0064_8810,
        forms_016::fn_00648810(Ptr, f32, f32, u32, bool, f32, f32, f32, bool)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004d_d130, 0x0040_3e20])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::F32,
        Input::F32,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(48)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        e.register_double(0x004d_d130, |_, a| st0(f32::from_bits(a[0]) as f64));
        let out = block(e, 4);
        vec![
            out,
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.word(0),
            c.word(3),
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            c.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn scaled_float_plus_odd_adjustment() {
    Diff::new(entry!(0x0064_8c10, forms_016::fn_00648c10(i32, i32) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_6cc0, 0x00ec_62c0])
        .inputs(&[Input::Word, Input::Word])
        .max_cases(36)
        .setup(|e, c| {
            gameplay_world(e, 2.0);
            e.register_double(0x0040_6cc0, |_, a| st0(f32::from_bits(a[0]).floor() as f64));
            e.register_double(0x00ec_62c0, |_, a| ret(a[0]));
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn multiplier_by_kind_and_type() {
    Diff::new(entry!(
        0x0064_8cb0,
        forms_016::fn_00648cb0(u32, u32, bool) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0040_3e20])
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0x10, 0x18, 0x20]),
        Input::Flag,
    ])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn three_weights_from_two_floats_and_a_percentage() {
    Diff::new(entry!(
        0x0064_8d70,
        forms_016::fn_00648d70(Ptr, Ptr, Ptr, f32, f32, i32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::F32, Input::Word])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        let first_out = block(e, 4);
        let second_out = block(e, 4);
        let third_out = block(e, 4);
        vec![
            first_out,
            second_out,
            third_out,
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pain_caused_by_wound_scales_by_half() {
    Diff::new(entry!(
        0x0064_8e30,
        forms_016::game_play_formulas_get_pain_caused_by_wound(f32) -> f32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32])
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        vec![c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn clamped_product_of_two_float_helpers() {
    Diff::new(entry!(
        0x0064_8e50,
        forms_016::fn_00648e50(f32, f32, f32) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0040_4010, 0x0040_ebd0])
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        e.register_double(0x0040_4010, |_, a| {
            st0(f32::from_bits(a[0]).max(f32::from_bits(a[1])) as f64)
        });
        e.register_double(0x0040_ebd0, |_, a| {
            st0(f32::from_bits(a[0]).min(f32::from_bits(a[1])) as f64)
        });
        vec![c.f32(0).to_bits(), c.f32(1).to_bits(), c.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn chance_in_percent_over_two_floats_and_a_number() {
    Diff::new(entry!(
        0x0064_8ea0,
        forms_016::fn_00648ea0(f32, f32, i32) -> i32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x00ec_62c0, 0x0040_3e20])
    .inputs(&[Input::F32, Input::F32, Input::Word])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        e.register_double(0x00ec_62c0, |_, a| ret(a[0]));
        vec![c.f32(0).to_bits(), c.f32(1).to_bits(), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn surgery_auto_attempt_percentages() {
    Diff::new(entry!(
        0x0064_8fa0,
        forms_016::game_play_formulas_get_surgery_auto_attempt_percentages(Ptr, Ptr, i32, u8, f32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0047_6c00, 0x0047_6b90])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 50, 100]), Input::F32])
    .max_cases(36)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        let owner = block(e, 4);
        answer(e, 0x0047_6c00, owner);
        e.register_double(0x0047_6b90, |_, a| st0(f32::from_bits(a[2]) as f64));
        let first_out = block(e, 4);
        let second_out = block(e, 4);
        vec![
            first_out,
            second_out,
            c.word(0),
            c.word(1),
            c.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn barter_multipliers_from_a_number() {
    Diff::new(entry!(
        0x0064_9050,
        forms_016::game_play_formulas_get_barter_multipliers(i32, Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0040_3e20])
    .inputs(&[Input::Word])
    .max_cases(24)
    .setup(|e, c| {
        gameplay_world(e, 2.0);
        let buy = block(e, 4);
        let sell = block(e, 4);
        vec![c.word(0), buy, sell]
    })
    .run()
    .assert_same();
}
