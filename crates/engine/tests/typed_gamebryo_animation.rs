//! The differential tests of the Gamebryo animation classes (batches gamebryo-001 to gamebryo-013,
//! `engine_typed::animation`) against their translations, in one test program: each module is one
//! class or source unit with its own world, and compares every registered address of it under both
//! x87 control words where floats are involved.

use engine as _;

#[allow(dead_code)]
#[path = "support/stand_ins.rs"]
mod reached;

#[path = "typed_gamebryo_animation/accum_blend.rs"]
mod accum_blend;
#[path = "typed_gamebryo_animation/alpha_controller.rs"]
mod alpha_controller;
#[path = "typed_gamebryo_animation/anim_note_listener.rs"]
mod anim_note_listener;
#[path = "typed_gamebryo_animation/animation_key.rs"]
mod animation_key;
#[path = "typed_gamebryo_animation/blend_interp.rs"]
mod blend_interp;
#[path = "typed_gamebryo_animation/blend_transform.rs"]
mod blend_transform;
#[path = "typed_gamebryo_animation/bone_lod.rs"]
mod bone_lod;
#[path = "typed_gamebryo_animation/bool_blend.rs"]
mod bool_blend;
#[path = "typed_gamebryo_animation/bool_data.rs"]
mod bool_data;
#[path = "typed_gamebryo_animation/bool_interp.rs"]
mod bool_interp;
#[path = "typed_gamebryo_animation/bool_interp_controller.rs"]
mod bool_interp_controller;
#[path = "typed_gamebryo_animation/bool_timeline.rs"]
mod bool_timeline;
#[path = "typed_gamebryo_animation/bspline_basis.rs"]
mod bspline_basis;
#[path = "typed_gamebryo_animation/bspline_color.rs"]
mod bspline_color;
#[path = "typed_gamebryo_animation/bspline_comp_color.rs"]
mod bspline_comp_color;
#[path = "typed_gamebryo_animation/bspline_comp_float.rs"]
mod bspline_comp_float;
#[path = "typed_gamebryo_animation/bspline_comp_point3.rs"]
mod bspline_comp_point3;
#[path = "typed_gamebryo_animation/bspline_comp_transform.rs"]
mod bspline_comp_transform;
#[path = "typed_gamebryo_animation/bspline_data.rs"]
mod bspline_data;
#[path = "typed_gamebryo_animation/bspline_float.rs"]
mod bspline_float;
#[path = "typed_gamebryo_animation/bspline_interpolator.rs"]
mod bspline_interpolator;
#[path = "typed_gamebryo_animation/bspline_point3.rs"]
mod bspline_point3;
#[path = "typed_gamebryo_animation/bspline_transform.rs"]
mod bspline_transform;
#[path = "typed_gamebryo_animation/color_blend.rs"]
mod color_blend;
#[path = "typed_gamebryo_animation/color_data.rs"]
mod color_data;
#[path = "typed_gamebryo_animation/color_extra_controller.rs"]
mod color_extra_controller;
#[path = "typed_gamebryo_animation/color_interp.rs"]
mod color_interp;
#[path = "typed_gamebryo_animation/color_key.rs"]
mod color_key;
#[path = "typed_gamebryo_animation/controller_manager.rs"]
mod controller_manager;
#[path = "typed_gamebryo_animation/controller_sequence.rs"]
mod controller_sequence;
#[path = "typed_gamebryo_animation/extra_data_controller.rs"]
mod extra_data_controller;
#[path = "typed_gamebryo_animation/flip_controller.rs"]
mod flip_controller;
#[path = "typed_gamebryo_animation/float_blend.rs"]
mod float_blend;
#[path = "typed_gamebryo_animation/float_controller.rs"]
mod float_controller;
#[path = "typed_gamebryo_animation/float_data.rs"]
mod float_data;
#[path = "typed_gamebryo_animation/float_extra_controller.rs"]
mod float_extra_controller;
#[path = "typed_gamebryo_animation/float_interp_controller.rs"]
mod float_interp_controller;
#[path = "typed_gamebryo_animation/float_interpolator.rs"]
mod float_interpolator;
#[path = "typed_gamebryo_animation/floats_extra_controller.rs"]
mod floats_extra_controller;
#[path = "typed_gamebryo_animation/floats_extra_point3.rs"]
mod floats_extra_point3;
#[path = "typed_gamebryo_animation/forwarding.rs"]
mod forwarding;
#[path = "typed_gamebryo_animation/frustum_fov.rs"]
mod frustum_fov;
#[path = "typed_gamebryo_animation/geom_morpher.rs"]
mod geom_morpher;
#[path = "typed_gamebryo_animation/geom_morpher_task.rs"]
mod geom_morpher_task;
#[path = "typed_gamebryo_animation/grab_ik_note.rs"]
mod grab_ik_note;
#[path = "typed_gamebryo_animation/interp_controller.rs"]
mod interp_controller;
#[path = "typed_gamebryo_animation/interpolator.rs"]
mod interpolator;
#[path = "typed_gamebryo_animation/key_based_interp.rs"]
mod key_based_interp;
#[path = "typed_gamebryo_animation/keyframe_manager.rs"]
mod keyframe_manager;
#[path = "typed_gamebryo_animation/kfm_tool.rs"]
mod kfm_tool;
#[path = "typed_gamebryo_animation/light_color_controller.rs"]
mod light_color_controller;
#[path = "typed_gamebryo_animation/light_dimmer.rs"]
mod light_dimmer;
#[path = "typed_gamebryo_animation/look_at.rs"]
mod look_at;
#[path = "typed_gamebryo_animation/look_at_controller.rs"]
mod look_at_controller;
#[path = "typed_gamebryo_animation/look_ik_note.rs"]
mod look_ik_note;
#[path = "typed_gamebryo_animation/material_color_controller.rs"]
mod material_color_controller;
#[path = "typed_gamebryo_animation/misc_016.rs"]
mod misc_016;
#[path = "typed_gamebryo_animation/morph_data.rs"]
mod morph_data;
#[path = "typed_gamebryo_animation/multi_target.rs"]
mod multi_target;
#[path = "typed_gamebryo_animation/multi_target_transform.rs"]
mod multi_target_transform;
#[path = "typed_gamebryo_animation/notes.rs"]
mod notes;
#[path = "typed_gamebryo_animation/object_factories_and_streams.rs"]
mod object_factories_and_streams;
#[path = "typed_gamebryo_animation/old_animation_converter.rs"]
mod old_animation_converter;
#[path = "typed_gamebryo_animation/path_controller.rs"]
mod path_controller;
#[path = "typed_gamebryo_animation/path_interp.rs"]
mod path_interp;
#[path = "typed_gamebryo_animation/pixel_format.rs"]
mod pixel_format;
#[path = "typed_gamebryo_animation/point3_blend.rs"]
mod point3_blend;
#[path = "typed_gamebryo_animation/point3_interp.rs"]
mod point3_interp;
#[path = "typed_gamebryo_animation/point3_interp_controller.rs"]
mod point3_interp_controller;
#[path = "typed_gamebryo_animation/pos_data.rs"]
mod pos_data;
#[path = "typed_gamebryo_animation/quat_blend.rs"]
mod quat_blend;
#[path = "typed_gamebryo_animation/quat_interpolator.rs"]
mod quat_interpolator;
#[path = "typed_gamebryo_animation/quat_transform.rs"]
mod quat_transform;
#[path = "typed_gamebryo_animation/roll_controller.rs"]
mod roll_controller;
#[path = "typed_gamebryo_animation/rot_accum.rs"]
mod rot_accum;
#[path = "typed_gamebryo_animation/rot_data.rs"]
mod rot_data;
#[path = "typed_gamebryo_animation/rtti.rs"]
mod rtti;
#[path = "typed_gamebryo_animation/sequence_native.rs"]
mod sequence_native;
#[path = "typed_gamebryo_animation/sequence_stream_helpers.rs"]
mod sequence_stream_helpers;
#[path = "typed_gamebryo_animation/single_interp_controller.rs"]
mod single_interp_controller;
#[path = "typed_gamebryo_animation/string_palette.rs"]
mod string_palette;
#[path = "typed_gamebryo_animation/text_key.rs"]
mod text_key;
#[path = "typed_gamebryo_animation/text_key_extra.rs"]
mod text_key_extra;
#[path = "typed_gamebryo_animation/texture_transform.rs"]
mod texture_transform;
#[path = "typed_gamebryo_animation/transform_controller.rs"]
mod transform_controller;
#[path = "typed_gamebryo_animation/transform_data.rs"]
mod transform_data;
#[path = "typed_gamebryo_animation/transform_interp.rs"]
mod transform_interp;
#[path = "typed_gamebryo_animation/tread.rs"]
mod tread;
#[path = "typed_gamebryo_animation/tread_transf.rs"]
mod tread_transf;
#[path = "typed_gamebryo_animation/uv_controller.rs"]
mod uv_controller;
#[path = "typed_gamebryo_animation/uv_data.rs"]
mod uv_data;
#[path = "typed_gamebryo_animation/vis_controller.rs"]
mod vis_controller;

/// The Gamebryo heap behind `00aa13e0`/`00aa1460`/`00aa1490` (CRT) and `00aa1070`/`00aa10f0`
/// (DISPATCH): the allocator reference at `011f6080`, through a word to an allocator whose
/// vtable's +4 is `allocate` and +8 is `free`.
pub(crate) fn gamebryo_heap(e: &mut engine_core::prelude::Engine) {
    use engine_core::prelude::*;
    if !e.mem.is_mapped(0x011f_6080) {
        e.map(0x011f_6000, 0x1000);
    }
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, 0x00ff_e100);
    e.mem.set_u32(vtable + 8, 0x00ff_e104);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(0x011f_6080, holder);
    e.register(0x00ff_e100, |e, a| {
        let size = e.mem.u32(a[1]).max(1);
        e.mem.alloc(size).into_ret()
    });
    e.register(0x00ff_e104, |_, _| Ret::default());
}

/// Builds a real `NiTPointerMap` holding `entries` for native `00a53c30` lookups (4 buckets,
/// hash = `key % 4`, equal = `a == b`).
pub(crate) fn pointer_map(e: &mut engine_core::prelude::Engine, entries: &[(u32, u32)]) -> u32 {
    use engine_core::prelude::*;
    const HASH: u32 = 0x00ff_e110;
    const EQUAL: u32 = 0x00ff_e114;
    e.register(HASH, |_, a| (a[1] % 4).into_ret());
    e.register(EQUAL, |_, a| (a[1] == a[2]).into_ret());
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, HASH);
    e.mem.set_u32(vtable + 8, EQUAL);
    let table = e.mem.alloc(16);
    for &(key, value) in entries {
        let bucket = (key % 4) * 4;
        let head = e.mem.u32(table + bucket);
        let item = e.mem.alloc(12);
        e.mem.set_u32(item, head);
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(item + 8, value);
        e.mem.set_u32(table + bucket, item);
    }
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, vtable);
    e.mem.set_u32(map + 4, 4);
    e.mem.set_u32(map + 8, table);
    map
}

/// Maps the `.rdata` sentinel floats (`01015f5c`, `0109696c`, `0109a918`) and registers
/// `NiObject::NiObject` (`00a5d3a0`) so real `NiInterpolator`/`NiBlendInterpolator`/
/// `NiFloatInterpolator` constructors can run natively in tests.
pub(crate) fn interp_ctor_env(e: &mut engine_core::prelude::Engine) {
    use engine_core::prelude::*;
    let lowest = (-f32::MAX).to_bits();
    for (page, addr) in [
        (0x0101_5000u32, 0x0101_5f5cu32),
        (0x0109_6000, 0x0109_696c),
        (0x0109_a000, 0x0109_a918),
    ] {
        if !e.mem.is_mapped(addr) {
            e.map(page, 0x1000);
        }
        if e.mem.u32(addr) == 0 {
            e.mem.set_u32(addr, lowest);
        }
    }
    e.register(0x00a5_d3a0, |_, a| a[0].into_ret());
}

// Observe the viewer's argument word when the string is formatted and when the array grows.
fn viewer_slot((addr, typed): (u32, engine_core::abi::AbiFn), parent: u32, rtti: u32, size: u16) {
    use engine_core::prelude::*;
    let run = |rewrite: bool| {
        let mut e = Engine::new_untyped_for_test();
        e.map(rtti & !0xfff, 0x1000);
        e.mem.set_u32(rtti, 0x0108_5555);
        let this = e.mem.alloc(0x80);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, size);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 2);
        let slot = e.with_stack(4, |_, p| p.addr());
        e.register(parent, |_, _| Ret::default());
        e.register_double(0x00a7_d330, move |e, a| {
            e.mem.set_u32(strings + 0x10, e.mem.u32(slot));
            a[0].into_ret()
        });
        e.register(0x00a7_d370, |_, _| Ret::default());
        e.register_double(0x0096_ad30, move |e, a| {
            e.mem.set_u32(strings + 0x14, e.mem.u32(slot));
            e.mem.set_u16(strings + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |_, _| Ret::default());
        if rewrite {
            typed(&mut e, &[this, strings]);
        } else {
            e.call(addr, &[this, strings]);
        }
        (e.mem.u32(strings + 0x10), e.mem.u32(strings + 0x14))
    };
    assert_eq!(run(false), run(true));
}
