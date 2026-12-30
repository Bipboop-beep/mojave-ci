use super::geometry_decal::copy_point;
use crate::crt::{low_byte, low_half};
use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// `006815c0` (no stack word): run on the point members before they are set.
const LOCAL_INIT: u32 = 0x0068_15c0;
/// The comparison constants of [`fn_00683a70`]: 0.0 and 1.0 (`double`) for
/// the first two coordinates, about 0.1 (`double`) for the third.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const DEPTH_LIMIT: u32 = 0x0101_ffa0;

// Typed from 00683a70
/// Unnamed: whether triangle `triangle` reaches the decal's unit square.
#[allow(clippy::too_many_arguments)]
pub fn fn_00683a70(
    e: &mut Engine,
    _unused_this: Ptr,
    triangle: u32,
    base: u32,
    strips: u32,
    indices: u32,
    points: u32,
    remap: u32,
) -> bool {
    let zero: f64 = e.global(ZERO_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    let depth: f64 = e.global(DEPTH_LIMIT);
    let mut flags: u32 = 0;
    for corner in 0..3u32 {
        let mut count: u32 = 0;
        let slot = if low_byte(strips) != 0 {
            triangle.wrapping_add(corner)
        } else {
            triangle.wrapping_mul(3).wrapping_add(corner)
        };
        let mut index = e
            .mem
            .u16(indices.wrapping_add(slot.wrapping_mul(2)))
            .wrapping_add(low_half(base));
        if remap != 0 {
            index = e.mem.u16(remap.wrapping_add(u32::from(index) * 2));
        }
        let point = points.wrapping_add(u32::from(index) * 0xc);
        let x = x87_load32(e.mem.u32(point));
        if x < zero {
            flags |= 1;
        } else if x > one {
            flags |= 2;
        } else {
            count += 1;
        }
        let y = x87_load32(e.mem.u32(point + 4));
        if y < zero {
            flags |= 4;
        } else if y > one {
            flags |= 8;
        } else {
            count += 1;
        }
        let z = x87_load32(e.mem.u32(point + 8));
        if z > depth {
            flags |= 0x10;
            count += 1;
        }
        if count == 3 {
            return true;
        }
    }
    (flags & 3 == 3 || flags & 0xc == 0xc) && flags & 0x10 != 0
}

const DISMEMBER_SKIN_INSTANCE_RTTI: u32 = 0x011f_49d8;
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const PARTITION_CONSTRUCT: u32 = 0x00a8_1ba0;
const PARTITION_DESTRUCT: u32 = 0x00a8_1bd0;
const BONE_CONSTRUCT: u32 = 0x00a8_4c90;
const WEIGHT_CONSTRUCT: u32 = 0x00a8_4c60;
const POINT_ZERO: u32 = 0x011f_426c;
const HALF_DOUBLE: u32 = 0x0101_1588;
const TWO_FIFTY_SIX: u32 = 0x0102_31d8;
const DEBUG_BREAK: u32 = 0x00fd_f0c8;

/// `MemoryManager` allocation of `count * size` bytes with the compiler's
/// overflow check (0xFFFFFFFF on overflow).
fn allocate_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32()
}

/// An array of `count` 12-byte points, each run through `006815c0`
/// (`00401050`), or null when the allocation fails.
fn allocate_points(e: &mut Engine, count: u32) -> u32 {
    let block = allocate_array(e, count, 0xc);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(block),
            crate::word_as(0xcu32),
            crate::word_as(count),
            crate::word_as(LOCAL_INIT)
        )
    );
    block
}

/// An array of `count` 8-byte bone weights (`00a84c60` on each through
/// `00401050`), or null when the allocation fails.
fn allocate_weights(e: &mut Engine, count: u32) -> u32 {
    let block = allocate_array(e, count, 8);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(block),
            crate::word_as(8u32),
            crate::word_as(count),
            crate::word_as(WEIGHT_CONSTRUCT)
        )
    );
    block
}

/// A partition's body part number as the builds reduce it: above 1000 the
/// thousands, above 100 the part minus hundreds until at most 100.
fn reduce_body_part(mut part: u16) -> u16 {
    if part > 1000 {
        part /= 1000;
    } else if part > 100 {
        while part > 100 {
            part -= 100;
        }
    }
    part
}

// Typed from 00685ef0
/// Unnamed: nothing without `iBodyParts`.
pub fn fn_00685ef0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x60) == 0 {
        return;
    }
    // The frame below EBP: `local(n)` is EBP - n.
    e.with_stack(0x3c0, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x3c0 - offset;
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let skin = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
        )
        .addr();
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(
                e,
                crate::word_as(DISMEMBER_SKIN_INSTANCE_RTTI),
                crate::word_as(skin)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            return;
        }
        let dismember = skin;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let part_count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, controller));
        // The decal's projection: m1 (EBP-0x54) from the vector's rotation
        // and the decal's rotation, the target's inverse rotation
        // (EBP-0x17C), the vector in the target's space (EBP-0xC4), the
        // target's transform with the origin as translation (EBP-0x144).
        let projection = local(0x54);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, projection));
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        for i in 0..9 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(local(0xfc) + 4 * i, word);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(local(0xfc)),
                crate::word_as(local(0x17c))
            )
        );
        let vector = local(0xc4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        let moved = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(local(0x17c)),
                crate::word_as(local(0x264)),
                crate::word_as(base + 0x44)
            )
        )
        .addr();
        copy_point(e, moved, vector);
        let spin = local(0x80);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        let rotation = x87_quiet_bits(e.mem.u32(base + 0x54));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(spin),
                crate::word_as(rotation)
            )
        );
        let facing = typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b600,
            crate::geometry::utilities::rotation(
                e,
                crate::word_as(local(0x288)),
                crate::word_as(e.mem.u32(base + 0x44)),
                crate::word_as(e.mem.u32(base + 0x48)),
                crate::word_as(e.mem.u32(base + 0x4c))
            )
        )
        .addr();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(spin),
                crate::word_as(local(0x2ac)),
                crate::word_as(facing)
            )
        )
        .addr();
        for i in 0..9 {
            let word = e.mem.u32(product + 4 * i);
            e.mem.set_u32(projection + 4 * i, word);
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let transform = local(0x144);
        for i in 0..13 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(transform + 4 * i, word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_78c0,
            crate::cell_refs::tes::fn_004578c0(
                e,
                crate::word_as(transform + 0x24),
                crate::word_as(base + 0x38)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let source_bones = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        if source_bones == 0 || e.mem.u32(source_bones + 0x44) == 0 {
            return;
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        let vertex_count = u32::from(
            typed_call!(
                crate::forms::FAMILY,
                0x004a_8ae0,
                crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
            )
            .into_ret()
            .u16(),
        );
        let mut kept_triangles: u16 = 0;
        let mut any = false;
        let mut used: u32 = 0;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let parts = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, controller));
        // The exe computes the first partition's strip flag here; it is
        // set again for each partition before it is read.
        let _ = e.mem.u16(parts + 0x22);
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                any = true;
                kept_triangles = kept_triangles.wrapping_add(e.mem.u16(parts + i * 0x2c + 0x1e));
                used += 1;
            }
            index += 1;
        }
        if !any {
            return;
        }
        let index_total = u32::from(kept_triangles) * 3;
        let out_triangles = allocate_array(e, index_total, 2);
        let remap = allocate_array(e, vertex_count, 4);
        let part_triangles = allocate_array(e, index_total, 2);
        let part_vertex_map = allocate_array(e, vertex_count, 2);
        let part_remap = allocate_array(e, vertex_count, 4);
        let part_limit = part_count;
        let part_list = allocate_array(e, part_count, 2);
        let weights = allocate_array(e, vertex_count << 2, 4);
        let bone_indices = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(vertex_count << 2))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(remap),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(vertex_count << 2)
            )
        );
        // The new partitions: a count word, then `used` 0x2C-byte partitions.
        let bytes = used.saturating_mul(0x2c).saturating_add(4);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .into_ret()
        .u32();
        let partitions = if block != 0 {
            e.mem.set_u32(block, used);
            e.call(
                EH_VECTOR_CONSTRUCT,
                &args![
                    block + 4,
                    0x2cu32,
                    used,
                    PARTITION_CONSTRUCT,
                    PARTITION_DESTRUCT
                ],
            );
            block + 4
        } else {
            0
        };
        let projected = allocate_points(e, vertex_count);
        let positions = allocate_points(e, vertex_count);
        let normals = allocate_points(e, vertex_count);
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        typed_call!(
            crate::magic::FAMILY,
            0x0068_7d40,
            crate::magic::components::pack_skinned_positions(
                e,
                crate::word_as(Ptr::<()>::new(skin)),
                crate::word_as(data),
                crate::word_as(positions),
                crate::word_as(normals),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0xcu32)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let bone_data = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let bone_count = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let block = allocate_array(e, bone_count, 0x4c);
        let new_bones = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x4cu32),
                    crate::word_as(bone_count),
                    crate::word_as(BONE_CONSTRUCT)
                )
            );
            block
        } else {
            0
        };
        let mut bone: i32 = 0;
        while bone < bone_count as i32 {
            let b = bone as u32;
            let to = new_bones.wrapping_add(b * 0x4c);
            for i in 0..13 {
                let word = e.mem.u32(bone_data.wrapping_add(b * 0x4c) + 4 * i);
                e.mem.set_u32(to + 4 * i, word);
            }
            let array = if b == 0 {
                allocate_weights(e, vertex_count << 2)
            } else {
                allocate_weights(e, vertex_count)
            };
            e.mem.set_u32(to + 0x44, array);
            bone += 1;
        }
        let local_vector = local(0xa4);
        copy_point(e, vector, local_vector);
        let point = local(0x28);
        let normal = local(0x8c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let outer = local(0x1bc);
        let inner = local(0x1b0);
        let half: f64 = e.global(HALF_DOUBLE);
        let two_fifty_six: f64 = e.global(TWO_FIFTY_SIX);
        let mut vertex: i32 = 0;
        while vertex < vertex_count as i32 {
            let v = vertex as u32;
            copy_point(e, POINT_ZERO, outer);
            copy_point(e, positions.wrapping_add(v * 0xc), point);
            copy_point(e, normals.wrapping_add(v * 0xc), normal);
            copy_point(e, POINT_ZERO, inner);
            let scale = x87_quiet_bits(e.mem.u32(transform + 0x30));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(point), crate::word_as(scale))
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(transform),
                    crate::word_as(transform + 0x24),
                    crate::word_as(1u32),
                    crate::word_as(point),
                    crate::word_as(inner)
                )
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(projection),
                    crate::word_as(POINT_ZERO),
                    crate::word_as(1u32),
                    crate::word_as(inner),
                    crate::word_as(outer)
                )
            );
            let to = projected.wrapping_add(v * 0xc);
            for k in 0..2 {
                let value = x87_add(
                    x87_div(
                        x87_load32(e.mem.u32(outer + 4 * k)),
                        x87_m32(e.mem.u32(base + 0x50)),
                    ),
                    half,
                );
                e.mem.set_u32(to + 4 * k, x87_store32(value));
            }
            let dot = e
                .call(0x004b_6190, &args![Ptr::<()>::new(local_vector), normal])
                .f32();
            let larger = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(dot.to_bits())
                )
            )
            .into_ret()
            .f64();
            let facing = x87_store32(x87_sub(1.0, larger));
            let power = f64::from(
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_5d20,
                    crate::magic::operations::bstempeffectgeometrydecal_query(
                        e,
                        crate::word_as(f32::from_bits(facing)),
                        crate::word_as(10i32)
                    )
                )
                .into_ret()
                .f32(),
            );
            let depth = x87_quiet_bits(e.mem.u32(outer + 8));
            let magnitude = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(depth))
            )
            .into_ret()
            .f64();
            let fade = x87_sub(1.0, x87_div(magnitude, two_fifty_six));
            e.mem.set_u32(to + 8, x87_store32(x87_mul(fade, power)));
            vertex += 1;
        }
        let mut out_count: u16 = 0;
        let mut new_count: u16 = 0;
        used = 0;
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled == 0
                || (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) == 0
            {
                index += 1;
                continue;
            }
            let source = parts + i * 0x2c;
            let triangle_count = e.mem.u16(source + 0x1e);
            let triangles = e.mem.u32(source + 0x14);
            let vertex_map = e.mem.u32(source + 0xc);
            let strips = e.mem.u16(source + 0x22) != 0;
            let mut part_index_count: u16 = 0;
            let mut part_vertex_count: u16 = 0;
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(part_remap),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(vertex_count << 2)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(weights),
                    crate::word_as(0u32),
                    crate::word_as((vertex_count << 2) << 2)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(bone_indices),
                    crate::word_as(0u32),
                    crate::word_as(vertex_count << 2)
                )
            );
            let mut flip = false;
            let mut position: u32 = 0;
            let mut triangle: i32 = 0;
            while triangle < i32::from(triangle_count) {
                let ok = true;
                let corner = |e: &mut Engine, k: u32| {
                    let slot = e.mem.u16(triangles.wrapping_add((position + k) * 2));
                    e.mem.u16(vertex_map.wrapping_add(u32::from(slot) * 2))
                };
                let a = corner(e, 0);
                let b = corner(e, 1);
                let c = corner(e, 2);
                if a != b && a != c && b != c {
                    let hit = typed_call!(
                        crate::magic::FAMILY,
                        0x0068_3a70,
                        crate::magic::geometry_decal_projection::fn_00683a70(
                            e,
                            crate::word_as(this),
                            crate::word_as(triangle as u32),
                            crate::word_as(0),
                            crate::word_as(u32::from(strips)),
                            crate::word_as(triangles),
                            crate::word_as(projected),
                            crate::word_as(vertex_map)
                        )
                    )
                    .into_ret()
                    .bool();
                    if hit && ok {
                        let mut k: i32 = 0;
                        while k < 3 {
                            let slot = e.mem.u16(triangles.wrapping_add((position + k as u32) * 2));
                            let global =
                                u32::from(e.mem.u16(vertex_map.wrapping_add(u32::from(slot) * 2)));
                            let remapped = e.mem.u32(remap + global * 4);
                            if remapped == 0xffff_ffff {
                                e.mem.set_u32(remap + global * 4, u32::from(new_count));
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, new_count);
                                out_count = out_count.wrapping_add(1);
                                new_count = new_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(remap + global * 4);
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, word);
                                out_count = out_count.wrapping_add(1);
                            }
                            if e.mem.u32(part_remap + global * 4) == 0xffff_ffff {
                                let per_vertex = u32::from(e.mem.u16(source + 0x24));
                                let mut w: i32 = 0;
                                while w < per_vertex as i32 {
                                    let per_vertex = u32::from(e.mem.u16(source + 0x24));
                                    let from = u32::from(slot)
                                        .wrapping_mul(per_vertex)
                                        .wrapping_add(w as u32);
                                    let to = u32::from(part_vertex_count)
                                        .wrapping_mul(per_vertex)
                                        .wrapping_add(w as u32);
                                    let weight = x87_quiet_bits(
                                        e.mem.u32(e.mem.u32(source + 8).wrapping_add(from * 4)),
                                    );
                                    e.mem.set_u32(weights.wrapping_add(to * 4), weight);
                                    let bone_index =
                                        e.mem.u8(e.mem.u32(source + 0x10).wrapping_add(from));
                                    e.mem.set_u8(bone_indices.wrapping_add(to), bone_index);
                                    w += 1;
                                }
                                e.mem
                                    .set_u32(part_remap + global * 4, u32::from(part_vertex_count));
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    part_vertex_count,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                                let word = e.mem.u16(remap + global * 4);
                                e.mem.set_u16(
                                    part_vertex_map + u32::from(part_vertex_count) * 2,
                                    word,
                                );
                                part_vertex_count = part_vertex_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(part_remap + global * 4);
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    word,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                            }
                            k += 1;
                        }
                        if strips && flip {
                            for (array, count) in [
                                (out_triangles, out_count),
                                (part_triangles, part_index_count),
                            ] {
                                let last = array + u32::from(count) * 2;
                                let first = e.mem.u16(last - 6);
                                let third = e.mem.u16(last - 2);
                                e.mem.set_u16(last - 6, third);
                                e.mem.set_u16(last - 2, first);
                            }
                        }
                    }
                }
                if strips {
                    flip = !flip;
                    position += 1;
                } else {
                    position += 3;
                }
                triangle += 1;
            }
            if part_vertex_count > 0 {
                let to = partitions.wrapping_add(used * 0x2c);
                e.mem.set_u16(to + 0x1e, part_index_count / 3);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(part_index_count) << 1)
                    )
                )
                .addr();
                e.mem.set_u32(to + 0x14, block);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(part_triangles),
                        crate::word_as(u32::from(part_index_count) << 1)
                    )
                );
                e.mem.set_u16(to + 0x1c, part_vertex_count);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(part_vertex_count) << 1)
                    )
                )
                .addr();
                e.mem.set_u32(to + 0xc, block);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(part_vertex_map),
                        crate::word_as(u32::from(part_vertex_count) << 1)
                    )
                );
                let bones_used = e.mem.u16(source + 0x20);
                e.mem.set_u16(to + 0x20, bones_used);
                let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bones_used))
                )
                .addr();
                e.mem.set_u32(to + 4, block);
                let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                let bone_list = e.mem.u32(source + 4);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(bone_list),
                        crate::word_as(bones_used)
                    )
                );
                let per_vertex = e.mem.u16(source + 0x24);
                e.mem.set_u16(to + 0x24, per_vertex);
                let total =
                    u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(part_vertex_count));
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total << 2))
                )
                .addr();
                e.mem.set_u32(to + 8, block);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total))
                )
                .addr();
                e.mem.set_u32(to + 0x10, block);
                let size = (u32::from(e.mem.u16(to + 0x24)) << 2)
                    .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                let weights_to = e.mem.u32(to + 8);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(weights_to),
                        crate::word_as(weights),
                        crate::word_as(size)
                    )
                );
                let size =
                    u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                let indices_to = e.mem.u32(to + 0x10);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(indices_to),
                        crate::word_as(bone_indices),
                        crate::word_as(size)
                    )
                );
                if used >= part_limit {
                    e.call(DEBUG_BREAK, &args![]);
                }
                e.mem.set_u16(part_list + used * 2, part);
                used += 1;
            }
            index += 1;
        }
        let mut partition = 0;
        if used as i32 > 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
            )
            .into_ret()
            .u32();
            partition = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_1f90,
                    crate::nimain::skin_partition::construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_5e60,
                crate::magic::lifecycle::bstempeffectgeometrydecal_initialize_field_c(
                    e,
                    crate::word_as(Ptr::<()>::new(partition)),
                    crate::word_as(partitions),
                    crate::word_as(used)
                )
            );
        }
        if new_count > 0 {
            let triangles_copy = allocate_array(e, u32::from(out_count), 2);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(triangles_copy),
                    crate::word_as(out_triangles),
                    crate::word_as(u32::from(out_count) << 1)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr();
            let source_positions =
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr();
            // The exe also takes the source's +0x24 array and never reads it.
            typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(data)
                )
            );
            let new_positions = allocate_points(e, u32::from(new_count));
            let new_projected = allocate_points(e, u32::from(new_count));
            let mut v: i32 = 0;
            while v < vertex_count as i32 {
                let remapped = e.mem.u32(remap + (v as u32) * 4);
                if remapped != 0xffff_ffff {
                    copy_point(
                        e,
                        source_positions.wrapping_add((v as u32) * 0xc),
                        new_positions.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                    copy_point(
                        e,
                        projected.wrapping_add((v as u32) * 0xc),
                        new_projected.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                }
                v += 1;
            }
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let b = bone as u32;
                let from = bone_data.wrapping_add(b * 0x4c);
                let to = new_bones.wrapping_add(b * 0x4c);
                let mut w: i32 = 0;
                while w < i32::from(e.mem.u16(from + 0x48)) {
                    let entry = e.mem.u32(from + 0x44).wrapping_add((w as u32) * 8);
                    let vertex = u32::from(e.mem.u16(entry));
                    if e.mem.u32(remap + vertex * 4) != 0xffff_ffff {
                        let slot = e
                            .mem
                            .u32(to + 0x44)
                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                        let word = e.mem.u16(remap + vertex * 4);
                        e.mem.set_u16(slot, word);
                        let entry = e.mem.u32(from + 0x44).wrapping_add((w as u32) * 8);
                        let slot = e
                            .mem
                            .u32(to + 0x44)
                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                        let weight = x87_quiet_bits(e.mem.u32(entry + 4));
                        e.mem.set_u32(slot + 4, weight);
                        let count = e.mem.u16(to + 0x48).wrapping_add(1);
                        e.mem.set_u16(to + 0x48, count);
                    }
                    w += 1;
                }
                let old = e.mem.u32(to + 0x44);
                let count = u32::from(e.mem.u16(to + 0x48));
                let array = allocate_weights(e, count);
                e.mem
                    .set_u32(new_bones.wrapping_add(b * 0x4c) + 0x44, array);
                let size = u32::from(e.mem.u16(to + 0x48)) << 3;
                let array = e.mem.u32(new_bones.wrapping_add(b * 0x4c) + 0x44);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(array),
                        crate::word_as(old),
                        crate::word_as(size)
                    )
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(old))
                );
                bone += 1;
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let (list, list_parts) = if partition != 0 {
                (partition, part_list)
            } else {
                (0, 0)
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_7d90,
                crate::magic::geometry_decal::fn_00687d90(
                    e,
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(new_count),
                    crate::word_as(out_count),
                    crate::word_as(new_positions),
                    crate::word_as(new_projected),
                    crate::word_as(triangles_copy),
                    crate::word_as(new_bones),
                    crate::word_as(list),
                    crate::word_as(list_parts)
                )
            );
            e.mem.set_u32(base + 0x5c, u32::from(new_count));
        } else {
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let slot = new_bones.wrapping_add((bone as u32) * 0x4c) + 0x44;
                let array = e.mem.u32(slot);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(array))
                );
                e.mem.set_u32(slot, 0);
                bone += 1;
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(new_bones))
            );
        }
        for block in [
            positions,
            normals,
            out_triangles,
            part_triangles,
            part_vertex_map,
            remap,
            part_remap,
            weights,
            bone_indices,
            projected,
            part_list,
        ] {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
        }
    });
}
const ZERO_WEIGHT_CONSTRUCT: u32 = 0x0068_5d40;
const SMALL_WEIGHT: u32 = 0x0103_0f28;

// Typed from 00683c10
/// Unnamed: as [`fn_00685ef0`], but the target's vertex data comes from its streams.
pub fn fn_00683c10(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x320, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x320 - offset;
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let skin = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
        )
        .addr();
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(
                e,
                crate::word_as(DISMEMBER_SKIN_INSTANCE_RTTI),
                crate::word_as(skin)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            return;
        }
        let dismember = skin;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let part_count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, controller));
        let projection = local(0x84);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, projection));
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        for i in 0..9 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(local(0x138) + 4 * i, word);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(local(0x138)),
                crate::word_as(local(0x1bc))
            )
        );
        let vector = local(0x108);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        let moved = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(local(0x1bc)),
                crate::word_as(local(0x2bc)),
                crate::word_as(base + 0x44)
            )
        )
        .addr();
        copy_point(e, moved, vector);
        let spin = local(0xbc);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        let rotation = x87_quiet_bits(e.mem.u32(base + 0x54));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(spin),
                crate::word_as(rotation)
            )
        );
        let facing = typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b600,
            crate::geometry::utilities::rotation(
                e,
                crate::word_as(local(0x2e0)),
                crate::word_as(e.mem.u32(base + 0x44)),
                crate::word_as(e.mem.u32(base + 0x48)),
                crate::word_as(e.mem.u32(base + 0x4c))
            )
        )
        .addr();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(spin),
                crate::word_as(local(0x304)),
                crate::word_as(facing)
            )
        )
        .addr();
        for i in 0..9 {
            let word = e.mem.u32(product + 4 * i);
            e.mem.set_u32(projection + 4 * i, word);
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let transform = local(0x184);
        for i in 0..13 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(transform + 4 * i, word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_78c0,
            crate::cell_refs::tes::fn_004578c0(
                e,
                crate::word_as(transform + 0x24),
                crate::word_as(base + 0x38)
            )
        );
        // The stream readers (12 bytes each).
        let positions_stream = local(0x2c);
        let normals_stream = local(0x44);
        let third_stream = local(0x98);
        let weights_stream = local(0x60);
        let bones_stream = local(0x20);
        for stream in [
            positions_stream,
            normals_stream,
            third_stream,
            weights_stream,
            bones_stream,
        ] {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4550,
                crate::cell_refs::tesland::fn_00534550(e, crate::word_as(stream))
            );
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        let partition_data = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32()
            == 0
        {
            return;
        }
        let vertex_count = u32::from(
            typed_call!(
                crate::forms::FAMILY,
                0x0047_d370,
                crate::forms::actor_base_data::level(e, crate::word_as(partition_data))
            )
            .into_ret()
            .u16(),
        );
        let geometry_data = |e: &mut Engine| {
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr()
        };
        let data = geometry_data(e);
        let locked = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7360,
            crate::nimain::geometry_data::lock_vertex_buffers(
                e,
                crate::word_as(data),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8();
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7410,
            crate::nimain::geometry_data::get_locked_vertices(
                e,
                crate::word_as(data),
                crate::word_as(positions_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_75b0,
            crate::nimain::geometry_data::get_locked_normals(
                e,
                crate::word_as(data),
                crate::word_as(normals_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7720,
            crate::nimain::geometry_data::get_locked_textures(
                e,
                crate::word_as(data),
                crate::word_as(0u32),
                crate::word_as(third_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_74b0,
            crate::nimain::geometry_data::get_additional_stream_1(
                e,
                crate::word_as(data),
                crate::word_as(weights_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7530,
            crate::nimain::geometry_data::get_additional_stream_2(
                e,
                crate::word_as(data),
                crate::word_as(bones_stream)
            )
        );
        let mut kept_triangles: u16 = 0;
        let mut any = false;
        let mut used: u32 = 0;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let parts = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, controller));
        let strips = e.mem.u16(parts + 0x22) != 0;
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                any = true;
                kept_triangles = kept_triangles.wrapping_add(e.mem.u16(parts + i * 0x2c + 0x1e));
                used += 1;
            }
            index += 1;
        }
        if !any {
            return;
        }
        let index_total = u32::from(kept_triangles) * 3;
        let out_triangles = allocate_array(e, index_total, 2);
        let remap = allocate_array(e, vertex_count, 4);
        let mut new_count: u16 = 0;
        let part_triangles = allocate_array(e, index_total, 2);
        let part_vertex_map = allocate_array(e, vertex_count, 2);
        let part_remap = allocate_array(e, vertex_count, 4);
        let part_limit = used;
        let part_list = allocate_array(e, used, 2);
        let weights = allocate_array(e, vertex_count << 2, 4);
        let bone_indices = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(vertex_count << 2))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(remap),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(vertex_count << 2)
            )
        );
        let bytes = used.saturating_mul(0x2c).saturating_add(4);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .into_ret()
        .u32();
        let partitions = if block != 0 {
            e.mem.set_u32(block, used);
            e.call(
                EH_VECTOR_CONSTRUCT,
                &args![
                    block + 4,
                    0x2cu32,
                    used,
                    PARTITION_CONSTRUCT,
                    PARTITION_DESTRUCT
                ],
            );
            block + 4
        } else {
            0
        };
        let projected = allocate_points(e, vertex_count);
        let block = allocate_array(e, vertex_count, 0x10);
        let vertex_weights = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x10u32),
                    crate::word_as(vertex_count),
                    crate::word_as(ZERO_WEIGHT_CONSTRUCT)
                )
            );
            block
        } else {
            0
        };
        let positions = allocate_points(e, vertex_count);
        let normals = allocate_points(e, vertex_count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a8_5510,
            crate::dispatch::unplaced_b_g2::noop_8_words(
                e,
                crate::word_as(skin),
                crate::word_as(positions_stream),
                crate::word_as(weights_stream),
                crate::word_as(bones_stream),
                crate::word_as(normals_stream),
                crate::word_as(vertex_count),
                crate::word_as(positions),
                crate::word_as(normals),
                crate::word_as(0xcu32)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let bone_data = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let bone_count = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let block = allocate_array(e, bone_count, 0x4c);
        let new_bones = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x4cu32),
                    crate::word_as(bone_count),
                    crate::word_as(BONE_CONSTRUCT)
                )
            );
            block
        } else {
            0
        };
        let mut bone: i32 = 0;
        while bone < bone_count as i32 {
            let b = bone as u32;
            let to = new_bones.wrapping_add(b * 0x4c);
            for i in 0..13 {
                let word = e.mem.u32(bone_data.wrapping_add(b * 0x4c) + 4 * i);
                e.mem.set_u32(to + 4 * i, word);
            }
            let array = if b == 0 {
                allocate_weights(e, vertex_count << 2)
            } else {
                allocate_weights(e, vertex_count)
            };
            e.mem.set_u32(to + 0x44, array);
            bone += 1;
        }
        let local_vector = local(0xe4);
        copy_point(e, vector, local_vector);
        let point = local(0x50);
        let normal = local(0xcc);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let outer = local(0x1fc);
        let inner = local(0x1f0);
        let half: f64 = e.global(HALF_DOUBLE);
        let two_fifty_six: f64 = e.global(TWO_FIFTY_SIX);
        let small: f64 = e.global(SMALL_WEIGHT);
        let mut vertex: i32 = 0;
        while vertex < vertex_count as i32 {
            let v = vertex as u32;
            copy_point(e, POINT_ZERO, outer);
            copy_point(e, positions.wrapping_add(v * 0xc), point);
            copy_point(e, normals.wrapping_add(v * 0xc), normal);
            let color = vertex_weights.wrapping_add(v * 0x10);
            e.inline_helper()
                .call(0x0068_5d70, &args![weights_stream, v, color]);
            let sum = x87_add(
                x87_add(x87_load32(e.mem.u32(color)), x87_m32(e.mem.u32(color + 4))),
                x87_m32(e.mem.u32(color + 8)),
            );
            let sum = x87_store32(sum);
            e.mem
                .set_u32(color + 0xc, x87_store32(x87_sub(1.0, x87_load32(sum))));
            if x87_load32(e.mem.u32(color + 0xc)) < small {
                e.mem.set_u32(color + 0xc, x87_store32(0.0));
            }
            let scale = x87_quiet_bits(e.mem.u32(transform + 0x30));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(point), crate::word_as(scale))
            );
            copy_point(e, POINT_ZERO, inner);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(transform),
                    crate::word_as(transform + 0x24),
                    crate::word_as(1u32),
                    crate::word_as(point),
                    crate::word_as(inner)
                )
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(projection),
                    crate::word_as(POINT_ZERO),
                    crate::word_as(1u32),
                    crate::word_as(inner),
                    crate::word_as(outer)
                )
            );
            let to = projected.wrapping_add(v * 0xc);
            for k in 0..2 {
                let value = x87_add(
                    x87_div(
                        x87_load32(e.mem.u32(outer + 4 * k)),
                        x87_m32(e.mem.u32(base + 0x50)),
                    ),
                    half,
                );
                e.mem.set_u32(to + 4 * k, x87_store32(value));
            }
            let dot = e
                .call(0x004b_6190, &args![Ptr::<()>::new(local_vector), normal])
                .f32();
            let larger = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(dot.to_bits())
                )
            )
            .into_ret()
            .f64();
            let facing = x87_store32(x87_sub(1.0, larger));
            let power = f64::from(
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_5d20,
                    crate::magic::operations::bstempeffectgeometrydecal_query(
                        e,
                        crate::word_as(f32::from_bits(facing)),
                        crate::word_as(10i32)
                    )
                )
                .into_ret()
                .f32(),
            );
            let depth = x87_quiet_bits(e.mem.u32(outer + 8));
            let magnitude = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(depth))
            )
            .into_ret()
            .f64();
            let fade = x87_sub(1.0, x87_div(magnitude, two_fifty_six));
            e.mem.set_u32(to + 8, x87_store32(x87_mul(fade, power)));
            vertex += 1;
        }
        let mut out_count: u16 = 0;
        let mut vertex_base: u32 = 0;
        used = 0;
        let index_bytes = local(0x248);
        let part_bytes = local(0x258);
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            let source = parts + i * 0x2c;
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                // The exe also reads the partition's +0x28 word here and never uses it.
                let _ = e.mem.u32(source + 0x28);
                let triangle_count = e.mem.u16(source + 0x1e);
                let triangles = e.mem.u32(source + 0x14);
                let mut part_index_count: u16 = 0;
                let mut part_vertex_count: u16 = 0;
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(part_remap),
                        crate::word_as(0xffff_ffffu32),
                        crate::word_as(vertex_count << 2)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(weights),
                        crate::word_as(0u32),
                        crate::word_as((vertex_count << 2) << 2)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(bone_indices),
                        crate::word_as(0u32),
                        crate::word_as(vertex_count << 2)
                    )
                );
                let mut flip = false;
                let mut triangle: i32 = 0;
                while triangle < i32::from(triangle_count) {
                    let t = triangle as u32;
                    let ok = true;
                    let slot_of = |k: u32| {
                        if strips {
                            t.wrapping_add(k)
                        } else {
                            t.wrapping_mul(3).wrapping_add(k)
                        }
                    };
                    let corner = |e: &mut Engine, k: u32| {
                        e.mem
                            .u16(triangles.wrapping_add(slot_of(k) * 2))
                            .wrapping_add(low_half(vertex_base))
                    };
                    let a = corner(e, 0);
                    let b = corner(e, 1);
                    let c = corner(e, 2);
                    if a == b || a == c || b == c {
                        if strips {
                            flip = !flip;
                        }
                        triangle += 1;
                        continue;
                    }
                    let hit = typed_call!(
                        crate::magic::FAMILY,
                        0x0068_3a70,
                        crate::magic::geometry_decal_projection::fn_00683a70(
                            e,
                            crate::word_as(this),
                            crate::word_as(t),
                            crate::word_as(vertex_base),
                            crate::word_as(u32::from(strips)),
                            crate::word_as(triangles),
                            crate::word_as(projected),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .bool();
                    if hit && ok {
                        let mut k: i32 = 0;
                        while k < 3 {
                            let slot = e.mem.u16(triangles.wrapping_add(slot_of(k as u32) * 2));
                            let global = u32::from(slot.wrapping_add(low_half(vertex_base)));
                            if e.mem.u32(remap + global * 4) == 0xffff_ffff {
                                e.mem.set_u32(remap + global * 4, u32::from(new_count));
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, new_count);
                                out_count = out_count.wrapping_add(1);
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0068_5e20,
                                    crate::magic::components::bstempeffectgeometrydecal_update(
                                        e,
                                        crate::word_as(Ptr::<()>::new(bones_stream)),
                                        crate::word_as(global),
                                        crate::word_as(index_bytes)
                                    )
                                );
                                let mut w: i32 = 0;
                                while w < 4 {
                                    let weight_at = vertex_weights
                                        .wrapping_add(global * 0x10)
                                        .wrapping_add((w as u32) * 4);
                                    if x87_load32(e.mem.u32(weight_at)) != 0.0 {
                                        let byte = u32::from(e.mem.u8(index_bytes + 3 - w as u32));
                                        let bone_list = e.mem.u32(source + 4);
                                        let bone_number =
                                            e.mem.u16(bone_list.wrapping_add(byte * 2));
                                        let to =
                                            new_bones.wrapping_add(u32::from(bone_number) * 0x4c);
                                        let slot = e
                                            .mem
                                            .u32(to + 0x44)
                                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                                        e.mem.set_u16(slot, new_count);
                                        let weight = x87_quiet_bits(e.mem.u32(weight_at));
                                        let slot = e
                                            .mem
                                            .u32(to + 0x44)
                                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                                        e.mem.set_u32(slot + 4, weight);
                                        let count = e.mem.u16(to + 0x48).wrapping_add(1);
                                        e.mem.set_u16(to + 0x48, count);
                                    }
                                    w += 1;
                                }
                                new_count = new_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(remap + global * 4);
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, word);
                                out_count = out_count.wrapping_add(1);
                            }
                            if e.mem.u32(part_remap + global * 4) == 0xffff_ffff {
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0068_5e20,
                                    crate::magic::components::bstempeffectgeometrydecal_update(
                                        e,
                                        crate::word_as(Ptr::<()>::new(bones_stream)),
                                        crate::word_as(global),
                                        crate::word_as(part_bytes)
                                    )
                                );
                                let mut w: i32 = 0;
                                while w < 4 {
                                    let weight_at = vertex_weights
                                        .wrapping_add(global * 0x10)
                                        .wrapping_add((w as u32) * 4);
                                    if x87_load32(e.mem.u32(weight_at)) != 0.0 {
                                        let byte = e.mem.u8(part_bytes + 3 - w as u32);
                                        let at = (w as u32)
                                            .wrapping_add(u32::from(part_vertex_count) * 4);
                                        let weight = x87_quiet_bits(e.mem.u32(weight_at));
                                        e.mem.set_u32(weights.wrapping_add(at * 4), weight);
                                        e.mem.set_u8(bone_indices.wrapping_add(at), byte);
                                    }
                                    w += 1;
                                }
                                e.mem
                                    .set_u32(part_remap + global * 4, u32::from(part_vertex_count));
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    part_vertex_count,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                                let word = e.mem.u16(remap + global * 4);
                                e.mem.set_u16(
                                    part_vertex_map + u32::from(part_vertex_count) * 2,
                                    word,
                                );
                                part_vertex_count = part_vertex_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(part_remap + global * 4);
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    word,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                            }
                            k += 1;
                        }
                        if strips && flip {
                            for (array, count) in [
                                (out_triangles, out_count),
                                (part_triangles, part_index_count),
                            ] {
                                let last = array + u32::from(count) * 2;
                                let first = e.mem.u16(last - 6);
                                let third = e.mem.u16(last - 2);
                                e.mem.set_u16(last - 6, third);
                                e.mem.set_u16(last - 2, first);
                            }
                        }
                    }
                    if strips {
                        flip = !flip;
                    }
                    triangle += 1;
                }
                if part_vertex_count > 0 {
                    let to = partitions.wrapping_add(used * 0x2c);
                    e.mem.set_u16(to + 0x1e, part_index_count / 3);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(u32::from(part_index_count) << 1)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 0x14, block);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(part_triangles),
                            crate::word_as(u32::from(part_index_count) << 1)
                        )
                    );
                    e.mem.set_u16(to + 0x1c, part_vertex_count);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(u32::from(part_vertex_count) << 1)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 0xc, block);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(part_vertex_map),
                            crate::word_as(u32::from(part_vertex_count) << 1)
                        )
                    );
                    let bones_used = e.mem.u16(source + 0x20);
                    e.mem.set_u16(to + 0x20, bones_used);
                    let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(bones_used)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 4, block);
                    let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                    let bone_list = e.mem.u32(source + 4);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(bone_list),
                            crate::word_as(bones_used)
                        )
                    );
                    let per_vertex = e.mem.u16(source + 0x24);
                    e.mem.set_u16(to + 0x24, per_vertex);
                    let total =
                        u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(part_vertex_count));
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(total << 2)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 8, block);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total))
                    )
                    .addr();
                    e.mem.set_u32(to + 0x10, block);
                    let size = (u32::from(e.mem.u16(to + 0x24)) << 2)
                        .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                    let weights_to = e.mem.u32(to + 8);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(weights_to),
                            crate::word_as(weights),
                            crate::word_as(size)
                        )
                    );
                    let size = u32::from(e.mem.u16(to + 0x24))
                        .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                    let indices_to = e.mem.u32(to + 0x10);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(indices_to),
                            crate::word_as(bone_indices),
                            crate::word_as(size)
                        )
                    );
                    if used >= part_limit {
                        e.call(DEBUG_BREAK, &args![]);
                    }
                    e.mem.set_u16(part_list + used * 2, part);
                    used += 1;
                }
            }
            vertex_base = u32::from(e.mem.u16(source + 0x1c)).wrapping_add(vertex_base);
            index += 1;
        }
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(vertex_weights))
        );
        let mut partition = 0;
        if used as i32 > 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
            )
            .into_ret()
            .u32();
            partition = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_1f90,
                    crate::nimain::skin_partition::construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_5e60,
                crate::magic::lifecycle::bstempeffectgeometrydecal_initialize_field_c(
                    e,
                    crate::word_as(Ptr::<()>::new(partition)),
                    crate::word_as(partitions),
                    crate::word_as(used)
                )
            );
        }
        if new_count > 0 {
            let triangles_copy = allocate_array(e, u32::from(out_count), 2);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(triangles_copy),
                    crate::word_as(out_triangles),
                    crate::word_as(u32::from(out_count) << 1)
                )
            );
            let new_positions = allocate_points(e, u32::from(new_count));
            let new_projected = allocate_points(e, u32::from(new_count));
            let position = local(0x294);
            let second = local(0x2a0);
            let mut v: i32 = 0;
            while v < vertex_count as i32 {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                let remapped = e.mem.u32(remap + (v as u32) * 4);
                if remapped != 0xffff_ffff {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(positions_stream),
                            crate::word_as(v as u32),
                            crate::word_as(position)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(normals_stream),
                            crate::word_as(v as u32),
                            crate::word_as(second)
                        )
                    );
                    let remapped = e.mem.u32(remap + (v as u32) * 4);
                    copy_point(
                        e,
                        position,
                        new_positions.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                    copy_point(
                        e,
                        projected.wrapping_add((v as u32) * 0xc),
                        new_projected.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                }
                v += 1;
            }
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let to = new_bones.wrapping_add((bone as u32) * 0x4c);
                let old = e.mem.u32(to + 0x44);
                let count = u32::from(e.mem.u16(to + 0x48));
                let array = allocate_weights(e, count);
                e.mem.set_u32(to + 0x44, array);
                let size = u32::from(e.mem.u16(to + 0x48)) << 3;
                let array = e.mem.u32(to + 0x44);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(array),
                        crate::word_as(old),
                        crate::word_as(size)
                    )
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(old))
                );
                bone += 1;
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let (list, list_parts) = if partition != 0 {
                (partition, part_list)
            } else {
                (0, 0)
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_7d90,
                crate::magic::geometry_decal::fn_00687d90(
                    e,
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(new_count),
                    crate::word_as(out_count),
                    crate::word_as(new_positions),
                    crate::word_as(new_projected),
                    crate::word_as(triangles_copy),
                    crate::word_as(new_bones),
                    crate::word_as(list),
                    crate::word_as(list_parts)
                )
            );
            e.mem.set_u32(base + 0x5c, u32::from(new_count));
        } else {
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let slot = new_bones.wrapping_add((bone as u32) * 0x4c) + 0x44;
                let array = e.mem.u32(slot);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(array))
                );
                e.mem.set_u32(slot, 0);
                bone += 1;
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(new_bones))
            );
        }
        for block in [
            positions,
            normals,
            out_triangles,
            remap,
            projected,
            part_triangles,
            part_vertex_map,
            part_remap,
            weights,
            bone_indices,
            part_list,
        ] {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
        }
        if locked != 0 {
            let data = geometry_data(e);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_73d0,
                crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0068_3a70, fn_00683a70(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0068_3c10, fn_00683c10(Ptr)),
        entry!(0x0068_5ef0, fn_00685ef0(Ptr)),
    ]
}
