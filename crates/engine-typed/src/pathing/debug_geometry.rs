//! The debug drawing of paths (`009878b0`).

use crate::pathing::los::copy_words;
use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// The parent's vtable slot (byte offset) that detaches a child.
const SLOT_DETACH: u32 = 0xe8;
/// The player (`011dea3c`) and the object (`011dea24`) the drawing is
/// checked against.
const PLAYER: u32 = 0x011d_ea3c;
const SELECTED_OBJECT: u32 = 0x011d_ea24;
/// The selected object's vtable slots (byte offsets): a test (+0x100) and
/// its combat group (+0x3F8).
const SLOT_SELECTED_TEST: u32 = 0x100;
const SLOT_SELECTED_GROUP: u32 = 0x3f8;
/// `00408d60` (unnamed in the engine map): the address of a setting's value
/// (byte); the three settings that switch the parts of the drawing.
const FIRST_PART_SETTING: u32 = 0x011f_1824;
const SECOND_PART_SETTING: u32 = 0x011f_1858;
const THIRD_PART_SETTING: u32 = 0x011f_1814;
/// A byte (`011a4d34`) that turns the first part off.
const FIRST_PART_OFF: u32 = 0x011a_4d34;
/// The colour components and sizes (floats) the drawing uses.
const HALF: u32 = 0x0101_6248;
const ARROW_SIZE: u32 = 0x0101_e570;
const MARKER_SIZE: u32 = 0x0101_e57c;
const MARKER_HEIGHT: u32 = 0x0103_11a8;
const RING_SIZE: u32 = 0x011a_4d2c;
const SPHERE_SIZE: u32 = 0x0101_e340;
const BOX_HEIGHT: u32 = 0x0103_2adc;
/// The `double`s the rings are stacked by (`0104f2f0`) and an actor's
/// radius is scaled by (`01016ff0`).
const RING_STEP: u32 = 0x0104_f2f0;
const RADIUS_SCALE: u32 = 0x0101_6ff0;
/// The member reference's vtable slot (byte offset) with its position.
const SLOT_POSITION: u32 = 0x1f4;
/// The root's vtable slot (byte offset) that attaches a child.
const SLOT_ATTACH: u32 = 0xdc;

/// The fields of the object `009878b0` runs on (offsets as the code uses
/// them): the debug root node pointer (+0x158), the arrays at +0x138 and
/// +0x120, the LOS target pointer (+0xD4), the LOS geometry pointer
/// (+0x130) and its rebuild flag (+0x134).
const DEBUG_ROOT: u32 = 0x158;
const TARGETS: u32 = 0x138;
const PAIRS: u32 = 0x120;
const LOS_TARGET: u32 = 0xd4;
const LOS_GEOMETRY: u32 = 0x130;
const LOS_REBUILD: u32 = 0x134;

fn float_bits(e: &mut Engine, address: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(address))
}

fn setting_on(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(value) != 0
}

fn root_object(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this + DEBUG_ROOT)
    )
}

/// Makes the debug root node (`00aa13e0(0xAC)`, `00a5ecb0(block, 0)`; null
/// when the allocation fails) when the pointer has none.
fn ensure_root(e: &mut Engine, this: u32) {
    if root_object(e, this) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
        )
        .into_ret()
        .u32();
        let node = if block != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this + DEBUG_ROOT),
                crate::word_as(node)
            )
        );
    }
}

/// Attaches `object` to the debug root (vtable slot +0xDC with 1).
fn attach(e: &mut Engine, this: u32, object: u32) {
    let root = root_object(e, this);
    e.vcall(root, SLOT_ATTACH, &args![object, 1u32]);
}

/// `00414430` into `out` with four floats (bits).
fn colour(e: &mut Engine, out: u32, parts: [u32; 4]) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(out),
            crate::word_as(parts[0]),
            crate::word_as(parts[1]),
            crate::word_as(parts[2]),
            crate::word_as(parts[3])
        )
    )
    .into_ret()
    .u32()
}

// Typed from 009878b0
/// Rebuilds the combat group's debug shapes, each kind by its own setting; with `skip`, or without
/// the player's node, it only removes them.
pub fn fn_009878b0(e: &mut Engine, this: Ptr, skip: u8) {
    let base = this.addr();
    e.with_stack(0x1c0, |e, locals| {
        let ebp = locals.addr() + 0x1c0;
        if root_object(e, base) != 0 {
            let root = root_object(e, base);
            if typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
            )
            .into_ret()
            .u32()
                != 0
            {
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008c_7aa0,
                    crate::ai::actor_update::thread_is_special(e)
                )
                .into_ret()
                .u8()
                    == 0
                {
                    let root = root_object(e, base);
                    let parent = typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
                    )
                    .into_ret()
                    .u32();
                    let root = root_object(e, base);
                    e.vcall(parent, SLOT_DETACH, &args![root]);
                } else {
                    let root = root_object(e, base);
                    let queue = typed_call!(
                        crate::ai::FAMILY,
                        0x0045_37b0,
                        crate::ai::actor_update::current_object(e)
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_ac60,
                        crate::task_queue::interface::fn_0087ac60(
                            e,
                            crate::word_as(queue),
                            crate::word_as(root)
                        )
                    );
                }
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + DEBUG_ROOT),
                crate::word_as(0u32)
            )
        );
        if skip != 0 {
            return;
        }
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32()
            == 0
        {
            return;
        }
        let player = e.global::<u32>(PLAYER);
        let holder = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0052_4cf0,
            crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(holder))
        )
        .into_ret()
        .u32()
            == 0
        {
            return;
        }
        let player = e.global::<u32>(PLAYER);
        let space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5ca0,
            crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let mut selected = 0u32;
        let candidate = e.global::<u32>(SELECTED_OBJECT);
        if candidate != 0 && e.vcall(candidate, SLOT_SELECTED_TEST, &args![]).u8() != 0 {
            let candidate = e.global::<u32>(SELECTED_OBJECT);
            if e.vcall(candidate, SLOT_SELECTED_GROUP, &args![]).u32() == base {
                selected = candidate;
            }
        }
        let half = float_bits(e, HALF);
        let zero = x87_store32(0.0);
        let one = x87_store32(1.0);

        if setting_on(e, FIRST_PART_SETTING) && e.global::<u8>(FIRST_PART_OFF) == 0 && selected != 0
        {
            let mut index = 0u32;
            while index
                < typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, base + TARGETS)
                )
            {
                let slot = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7ad0,
                    crate::pathing::search::element(
                        e,
                        crate::word_as(base + TARGETS),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                let target = e.mem.u32(slot);
                ensure_root(e, base);
                let ring_colour = ebp - 0x3c;
                colour(e, ring_colour, [half, zero, half, half]);
                let mut drawn = false;
                let position = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));
                let at = ebp - 0x2c;
                copy_words(e, at, position, 3);
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x0099_0890,
                    crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let mut member = 0u32;
                while member < count {
                    let entry = typed_call!(
                        crate::ai::FAMILY,
                        0x0098_8790,
                        crate::ai::run_00988750::fn_00988790(
                            e,
                            crate::word_as(this),
                            crate::word_as(member)
                        )
                    )
                    .into_ret()
                    .u32();
                    let reference = e.mem.u32(entry);
                    if e.mem.u32(entry + 0x10) == target
                        && typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0057_5ca0,
                            crate::cell_refs::components::tes_object_refr_get_space(
                                e,
                                crate::word_as(reference)
                            )
                        )
                        .into_ret()
                        .u32()
                            == space
                    {
                        let reference = e.mem.u32(entry);
                        let from = e.vcall(reference, SLOT_POSITION, &args![]).u32();
                        copy_words(e, ebp - 0x80, from, 3);
                        colour(e, ebp - 0x60, [half, zero, half, half]);
                        colour(e, ebp - 0x74, [one, one, one, half]);
                        let size = float_bits(e, ARROW_SIZE);
                        let arrow = typed_call!(
                            crate::geometry::FAMILY,
                            0x00c5_a0f0,
                            crate::geometry::test_objects::solid_arrow(
                                e,
                                crate::word_as(ebp - 0x80),
                                crate::word_as(at),
                                crate::word_as(size),
                                crate::word_as(size),
                                crate::word_as(ebp - 0x60),
                                crate::word_as(ebp - 0x74)
                            )
                        )
                        .into_ret()
                        .u32();
                        attach(e, base, arrow);
                        drawn = true;
                    }
                    member = member.wrapping_add(1);
                }
                if drawn {
                    let mut ring = 0u32;
                    while ring < 5 {
                        let size = float_bits(e, RING_SIZE);
                        let shape = typed_call!(
                            crate::geometry::FAMILY,
                            0x00c5_8f00,
                            crate::geometry::test_objects::circle(
                                e,
                                crate::word_as(size),
                                crate::word_as(0x24u32),
                                crate::word_as(ring_colour)
                            )
                        )
                        .into_ret()
                        .u32();
                        let step: f64 = e.global(RING_STEP);
                        let z = x87_add(x87_mul(f64::from(ring), step), x87_m32(e.mem.u32(at + 8)));
                        let z = x87_quiet_bits(x87_store32(z));
                        let x = x87_quiet_bits(e.mem.u32(at));
                        let y = x87_quiet_bits(e.mem.u32(at + 4));
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004b_c1f0,
                            crate::forms::run_004baf10::fn_004bc1f0(
                                e,
                                crate::word_as(shape),
                                crate::word_as(x),
                                crate::word_as(y),
                                crate::word_as(z)
                            )
                        );
                        attach(e, base, shape);
                        ring = ring.wrapping_add(1);
                    }
                    let side = float_bits(e, MARKER_SIZE);
                    let height = float_bits(e, MARKER_HEIGHT);
                    let marker = typed_call!(
                        crate::geometry::FAMILY,
                        0x00c5_8d30,
                        crate::geometry::test_objects::capped_cylinder(
                            e,
                            crate::word_as(side),
                            crate::word_as(side),
                            crate::word_as(height),
                            crate::word_as(10u32),
                            crate::word_as(10u32),
                            crate::word_as(ring_colour)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(marker),
                            crate::word_as(at)
                        )
                    );
                    attach(e, base, marker);
                }
                index = index.wrapping_add(1);
            }
        }

        if setting_on(e, SECOND_PART_SETTING) {
            ensure_root(e, base);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0099_0890,
                crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let mut index = 0u32;
            while index < count {
                let actor = typed_call!(
                    crate::ai::FAMILY,
                    0x0090_3600,
                    crate::ai::methods::highprocess_query_offset(
                        e,
                        crate::word_as(this),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32()
                    == space
                {
                    let radius = typed_call!(
                        crate::ai::FAMILY,
                        0x008b_e1b0,
                        crate::ai::actor_p6b::radius(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .f64();
                    let scale: f64 = e.global(RADIUS_SCALE);
                    e.mem
                        .set_u32(ebp - 0xac, x87_store32(x87_mul(radius, scale)));
                    let first = e.mem.u32(base);
                    let source = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_8550,
                        crate::scripts::quest_commands::rotating_entry(e, crate::word_as(first))
                    )
                    .into_ret()
                    .u32();
                    let box_colour = ebp - 0xa4;
                    copy_words(e, box_colour, source, 4);
                    e.mem.set_u32(box_colour + 0xc, half);
                    let size = x87_quiet_bits(e.mem.u32(ebp - 0xac));
                    let height = float_bits(e, MARKER_SIZE);
                    let shape = typed_call!(
                        crate::geometry::FAMILY,
                        0x00c5_8d30,
                        crate::geometry::test_objects::capped_cylinder(
                            e,
                            crate::word_as(size),
                            crate::word_as(size),
                            crate::word_as(height),
                            crate::word_as(10u32),
                            crate::word_as(10u32),
                            crate::word_as(box_colour)
                        )
                    )
                    .into_ret()
                    .u32();
                    let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(shape),
                            crate::word_as(position)
                        )
                    );
                    attach(e, base, shape);
                }
                index = index.wrapping_add(1);
            }
        }

        let mut los_geometry = 0u32;
        if setting_on(e, THIRD_PART_SETTING) && selected != 0 {
            ensure_root(e, base);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0098_8750,
                crate::ai::run_00988750::fn_00988750(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let mut index = 0u32;
            while index < count {
                let element = typed_call!(
                    crate::ai::FAMILY,
                    0x0098_8770,
                    crate::ai::run_00988750::fn_00988770(
                        e,
                        crate::word_as(this),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, element)) == space {
                    let sphere_colour = ebp - 0xc8;
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0098_5be0,
                        crate::ai::combat_roster::search_location_color(
                            e,
                            crate::word_as(element),
                            crate::word_as(sphere_colour)
                        )
                    );
                    let size = float_bits(e, SPHERE_SIZE);
                    let sphere = typed_call!(
                        crate::geometry::FAMILY,
                        0x00c5_6680,
                        crate::geometry::test_objects::sphere(
                            e,
                            crate::word_as(size),
                            crate::word_as(10u32),
                            crate::word_as(10u32),
                            crate::word_as(sphere_colour)
                        )
                    )
                    .into_ret()
                    .u32();
                    let position =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, element));
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(sphere),
                            crate::word_as(position)
                        )
                    );
                    attach(e, base, sphere);
                }
                index = index.wrapping_add(1);
            }
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + PAIRS)) {
                let pair = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7af0,
                    crate::pathing::navmesh::entry_12_of(
                        e,
                        crate::word_as(base + PAIRS),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                let mut reference = 0u32;
                if e.mem.u32(pair) != 0
                    && typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5ca0,
                        crate::cell_refs::components::tes_object_refr_get_space(
                            e,
                            crate::word_as(e.mem.u32(pair))
                        )
                    )
                    .into_ret()
                    .u32()
                        == space
                {
                    reference = e.mem.u32(pair);
                } else if e.mem.u32(pair + 4) != 0
                    && typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5ca0,
                        crate::cell_refs::components::tes_object_refr_get_space(
                            e,
                            crate::word_as(e.mem.u32(pair + 4))
                        )
                    )
                    .into_ret()
                    .u32()
                        == space
                {
                    reference = e.mem.u32(pair + 4);
                }
                if reference == 0 {
                    index = index.wrapping_add(1);
                    continue;
                }
                let box_colour = ebp - 0xe4;
                colour(e, box_colour, [zero, zero, zero, zero]);
                let chosen = if e.mem.u8(pair + 9) != 0 {
                    colour(e, ebp - 0x138, [zero, zero, one, half])
                } else if e.mem.u8(pair + 0xa) != 0 {
                    colour(e, ebp - 0x148, [zero, one, zero, half])
                } else {
                    colour(e, ebp - 0x158, [one, one, zero, half])
                };
                copy_words(e, box_colour, chosen, 4);
                let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
                copy_words(e, ebp - 0xfc, position, 3);
                let side = float_bits(e, SPHERE_SIZE);
                let height = float_bits(e, BOX_HEIGHT);
                let shape = typed_call!(
                    crate::geometry::FAMILY,
                    0x00c5_8d30,
                    crate::geometry::test_objects::capped_cylinder(
                        e,
                        crate::word_as(side),
                        crate::word_as(side),
                        crate::word_as(height),
                        crate::word_as(10u32),
                        crate::word_as(10u32),
                        crate::word_as(box_colour)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(shape),
                        crate::word_as(ebp - 0xfc)
                    )
                );
                attach(e, base, shape);
                index = index.wrapping_add(1);
            }
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + LOS_TARGET)
            ) != 0
                && e.mem.u8(base + LOS_REBUILD) != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(selected)
                    )
                )
                .into_ret()
                .u32()
                    == space
            {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0x50u32))
                )
                .into_ret()
                .u32();
                let map = if block != 0 {
                    let target = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + LOS_TARGET)
                    );
                    let float = x87_store32(
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0050_8050,
                            crate::forms::fields::read_f32_at_44(e, crate::word_as(target))
                        )
                        .into_ret()
                        .f64(),
                    );
                    let target = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + LOS_TARGET)
                    );
                    let position = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_abd0,
                        crate::pathing::los::location_position(
                            e,
                            crate::word_as(target),
                            crate::word_as(ebp - 0x16c)
                        )
                    )
                    .addr();
                    let x = e.mem.u32(position);
                    let y = e.mem.u32(position + 4);
                    let z = e.mem.u32(position + 8);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_1370,
                        crate::pathing::search::los_map_new(
                            e,
                            crate::word_as(block),
                            crate::word_as(x),
                            crate::word_as(y),
                            crate::word_as(z),
                            crate::word_as(float)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                let pointer = ebp - 0x100;
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(pointer),
                        crate::word_as(map)
                    )
                );
                let target = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, base + LOS_TARGET)
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_07a0,
                    crate::pathing::los_grid::fill_los_map(
                        e,
                        crate::word_as(target),
                        crate::word_as(pointer)
                    )
                );
                let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                let geometry = typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_1800,
                    crate::pathing::los_map::debug_geometry(e, crate::word_as(map))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(base + LOS_GEOMETRY),
                        crate::word_as(geometry)
                    )
                );
                e.mem.set_u8(base + LOS_REBUILD, 0);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(pointer))
                );
            }
            los_geometry = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + LOS_GEOMETRY)
            );
        }

        if root_object(e, base) != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x1cu32))
            )
            .into_ret()
            .u32();
            let property = if block != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_91c0,
                    crate::cell_refs::operations::ni_alpha_property_construct(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x0049_ed90,
                crate::dispatch::forward::bgsautowater_forward(
                    e,
                    crate::word_as(property),
                    crate::word_as(1u32)
                )
            );
            let root = root_object(e, base);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9410,
                crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    crate::word_as(root),
                    crate::word_as(property)
                )
            );
            let root = root_object(e, base);
            typed_call!(
                crate::forms::FAMILY,
                0x004b_6e90,
                crate::forms::impact_records::add_no_lighting_property_recurse(
                    e,
                    crate::word_as(root)
                )
            );
            let root = root_object(e, base);
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_7e30,
                crate::shader::manager::prepare_object(
                    e,
                    crate::word_as(root),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            if los_geometry != 0 {
                attach(e, base, los_geometry);
            }
            let player = e.global::<u32>(PLAYER);
            let holder = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            let node = typed_call!(
                crate::dispatch::FAMILY,
                0x0052_4cf0,
                crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(holder))
            )
            .into_ret()
            .u32();
            let root = root_object(e, base);
            e.vcall(node, SLOT_ATTACH, &args![root, 1u32]);
            let root = root_object(e, base);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(root))
            );
            let zero_record = ebp - 0x110;
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(zero_record),
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let root = root_object(e, base);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(root), crate::word_as(zero_record))
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0098_78b0, fn_009878b0(Ptr, u8))]
}
