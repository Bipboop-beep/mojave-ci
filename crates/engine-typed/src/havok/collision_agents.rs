use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_set_cd_body(
    e: &mut Engine,
    body: u32,
    shape: u32,
    key: u32,
    motion: u32,
    parent: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + FIELD_4, key);
    e.mem.set_u32(body + FIELD_8, motion);
    e.mem.set_u32(body + FIELD_C, parent);
}

fn component_allocate_object(e: &mut Engine, size: u32) -> u32 {
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let allocator = super::components::component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_append_word(e: &mut Engine, array: u32, word: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let allocator = super::components::component_allocator(e);
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), word);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_next_operand(e: &mut Engine, cursor: u32) -> u32 {
    const STEP: u32 = 4;
    let at = e.mem.u32(cursor).wrapping_add(STEP);
    e.mem.set_u32(cursor, at);
    e.mem.u32(at)
}

pub(super) fn component_add_rows(e: &mut Engine, data: u32, by: u32) {
    const FIELD_B8: u32 = 0xb8;
    let rows = e.mem.u32(data + FIELD_B8).wrapping_add(by);
    e.mem.set_u32(data + FIELD_B8, rows);
}

// Typed from 00d1a300
pub fn initialize_stride(e: &mut Engine, items: Ptr, count: i32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x40;
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let item = e
            .mem
            .u32(items.addr().wrapping_add(index.wrapping_mul(STRIDE)));
        e.mem.set_u32(item.wrapping_add(STEP), 1);
        e.mem.set_u32(item.wrapping_add(STEP_2), 0);
    }
}

// Typed from 00d1bb40
pub fn get_stride(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    const STRIDE: u32 = 0x30;
    let base = e.mem.u32(this.addr());
    Ptr::<()>::new(base.wrapping_add(u32::from(index) * STRIDE))
}

// Typed from 00d1e190
pub fn hkp_fixed_rigid_motion_get_position_and_velocities(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 8;
    const FIELD_D0: u32 = 0xd0;
    const VALUE: u32 = 4;
    let out = out.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6660,
        crate::havok::world_shapes::hk_motion_state_assign(
            e,
            crate::word_as(out + FIELD_10),
            crate::word_as(this.addr() + FIELD_10)
        )
    );
    for word in 0..COUNT {
        e.mem.set_u32((out + FIELD_D0) + VALUE * word, 0);
    }
}

// Typed from 00d1e690
pub fn hkpboxmotion_construct(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) -> Ptr {
    const FLOAT_ONE: u32 = 0x0101_2068;
    const BOX_MOTION_VTABLE: u32 = 0x010c_6dc4;
    const FIELD_8: u32 = 8;
    const VALUE: u8 = 3;
    const COUNT: u32 = 4;
    const FIELD_C0: u32 = 0xc0;
    const VALUE_2: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6530,
        crate::havok::mopp_compilation::hkpmotion_callback::construct(
            e,
            crate::word_as(this),
            crate::word_as(position),
            crate::word_as(rotation),
            crate::word_as(0u32)
        )
    );
    let one = e.mem.u32(FLOAT_ONE);
    e.mem.set_u32(this.addr(), BOX_MOTION_VTABLE);
    e.mem.set_u8(this.addr() + FIELD_8, VALUE);
    for lane in 0..COUNT {
        e.mem
            .set_u32((this.addr() + FIELD_C0) + VALUE_2 * lane, one);
    }
    this
}

// Typed from 00d1f1e0
pub fn hkp_shape_container_get_num_child_shapes(e: &mut Engine, this: Ptr) -> i32 {
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0xc;
    let mut count = 0i32;
    let mut key = e.vcall(this.addr(), SLOT, &args![]).i32();
    while key != (-1) {
        key = e.vcall(this.addr(), SLOT_2, &args![key]).i32();
        count = count.wrapping_add(1);
    }
    count
}

// Typed from 00d1f6f0
pub fn hkp_simple_shape_phantom_ensure_deterministic_order(e: &mut Engine, this: Ptr) {
    const FIELD_16C: u32 = 0x16c;
    const FIELD_164: u32 = 0x164;
    const FIELD_160: u32 = 0x160;
    const MASK: u32 = 0xffff_ff00;
    let base = this.addr();
    if e.mem.u8(base + FIELD_16C) == 0 {
        return;
    }
    let size = e.mem.i32(base + FIELD_164);
    if size > 1 {
        let table = e.mem.u32(base + FIELD_160);
        e.inline_helper().call(
            0x00cf_2ed0,
            &args![Ptr::<()>::new(table), 0i32, size - 1, base & MASK],
        );
    }
    e.mem.set_u8(base + FIELD_16C, 0);
}

// Typed from 00d1f9f0
pub fn hkadetectragdollpenetration_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_2: u32 = 2;
    const COUNT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    let me = this.addr();
    e.mem.set_u16(me, 0);
    e.mem.set_u16(me + FIELD_2, 1);
    for word in 0..COUNT {
        e.mem.set_u32((me + FIELD_10) + VALUE * word, 0);
        e.mem.set_u32((me + FIELD_20) + VALUE * word, 0);
    }
    this
}

// Typed from 00d1ff10
pub fn hkp_triangle_shape_get_num_collision_spheres_impl(e: &mut Engine, this: Ptr) -> u32 {
    const M_IS_EXTRUDED: u32 = 0x17;
    const FIELD_1: u32 = 1;
    const STRIDE: u32 = 3;
    (u32::from(e.mem.u8(this.byte_add(M_IS_EXTRUDED).addr())) + FIELD_1) * STRIDE
}

// Typed from 00d26080
pub fn hk_sampled_height_field_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    ray: Ptr,
    input: Ptr,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x10;
    const NEAREST_HIT_COLLECTOR_VTABLE: u32 = 0x010c_e304;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let fraction = engine_core::x87::x87_quiet_bits(e.mem.u32(input.addr() + FIELD_10));
    let hit = e.with_stack(FRAME_BYTES, |e, collector| {
        let collector = collector.addr();
        e.mem.set_u32(collector, NEAREST_HIT_COLLECTOR_VTABLE);
        e.mem.set_u32(collector + FIELD_4, fraction);
        e.mem.set_u8(collector + FIELD_8, 0);
        e.mem.set_u32(collector + FIELD_C, input.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_4b50,
            crate::havok::contact_storage::terrain_cast_havok::cast(
                e,
                crate::word_as(this),
                crate::word_as(ray),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(collector)
            )
        );
        e.mem.u8(collector + FIELD_8)
    });
    e.mem.set_u8(found.addr(), hit);
    found
}

// Typed from 00d268f0
pub fn query_obb(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    extents: Ptr,
    tolerance: f32,
    hits: Ptr,
) {
    const FRAME_BYTES: u32 = 0x20;
    const SLOT: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, aabb| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_e120, crate::havok::runtime_helpers::support_90_min_returns_a_only_when_b_is_greater_sdk::aabb_of_a_transformed_box_spreads_around_the_translation(e,crate::word_as(transform),crate::word_as(extents),crate::word_as(engine_core::x87::x87_quiet(tolerance)),crate::word_as(aabb)));
        e.vcall(this.addr(), SLOT, &args![aabb, hits]);
    });
}

// Typed from 00d27210
pub fn hk_buffered_stream_writer_flush_buffer(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    if stream == 0 {
        return 0;
    }
    let total = i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes());
    let mut written: u32 = 0;
    if total > 0 {
        loop {
            let stream = e.mem.u32(t + FIELD_8);
            let buffer = e.mem.u32(t + FIELD_C).wrapping_add(written);
            let remaining = (u32::from_ne_bytes(total.to_ne_bytes())).wrapping_sub(written);
            let count = e.vcall(stream, SLOT, &args![buffer, remaining]).u32();
            written = written.wrapping_add(count);
            if count == 0 {
                return written;
            }
            if i32::from_ne_bytes(written.to_ne_bytes()) >= total {
                break;
            }
        }
    }
    e.mem.set_u32(t + FIELD_10, 0);
    written
}

// Typed from 00d27260
pub fn hk_buffered_stream_writer_write(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    let mut source = buffer;
    let mut remaining = i32::from_ne_bytes(count.to_ne_bytes());
    let mut space = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
        .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
    while remaining > space {
        let destination = e.mem.u32(t + FIELD_10).wrapping_add(e.mem.u32(t + FIELD_C));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(u32::from_ne_bytes(space.to_ne_bytes()))
            )
        );
        let position = e
            .mem
            .u32(t + FIELD_10)
            .wrapping_add(u32::from_ne_bytes(space.to_ne_bytes()));
        e.mem.set_u32(t + FIELD_10, position);
        source = source.wrapping_add(u32::from_ne_bytes(space.to_ne_bytes()));
        remaining = remaining.wrapping_sub(space);
        if engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_7210,
            crate::havok::collision_agents::hk_buffered_stream_writer_flush_buffer(e, crate::word_as(this)); inline)
            != position
        {
            return count.wrapping_sub(u32::from_ne_bytes(remaining.to_ne_bytes()));
        }
        space = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
            .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
    }
    let destination = e.mem.u32(t + FIELD_C).wrapping_add(e.mem.u32(t + FIELD_10));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(u32::from_ne_bytes(remaining.to_ne_bytes()))
        )
    );
    let position = e
        .mem
        .u32(t + FIELD_10)
        .wrapping_add(u32::from_ne_bytes(remaining.to_ne_bytes()));
    e.mem.set_u32(t + FIELD_10, position);
    count
}

// Typed from 00d27300
pub fn hk_buffered_stream_writer_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xc;
    const FIELD_3: u32 = 3;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    if stream != 0 {
        let byte = e.with_stack(FRAME_BYTES, |e, local| {
            let result = e.vcall(stream, SLOT, &args![local.addr() + FIELD_3]).u32();
            e.mem.u8(result)
        });
        e.mem.set_u8(out, byte);
        return out;
    }
    let differs = e.mem.u32(t + FIELD_10) != e.mem.u32(t + FIELD_14);
    e.mem.set_u8(out, u8::from(differs));
    out
}

// Typed from 00d27340
pub fn hk_buffered_stream_writer_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x18;
    const FIELD_3: u32 = 3;
    let stream = e.mem.u32(this.addr() + FIELD_8);
    if stream != 0 {
        let byte = e.with_stack(FRAME_BYTES, |e, local| {
            let result = e.vcall(stream, SLOT, &args![local.addr() + FIELD_3]).u32();
            e.mem.u8(result)
        });
        e.mem.set_u8(out, byte);
        return out;
    }
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d2ab90
pub fn hkp_multi_sphere_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    const SPHERES: u32 = 0x20;
    const M_NUM_SPHERES: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_20: u32 = 0x20;
    let spheres = Ptr::<()>::new(this.addr() + SPHERES);
    let count = e.mem.i32(this.byte_add(M_NUM_SPHERES).addr());
    let best = e.with_stack(FRAME_BYTES, |e, block| {
        let indices = block;
        let fractions = Ptr::<()>::new(block.addr() + FIELD_20);
        let hits = i32::from_ne_bytes(
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_a960, crate::havok::multi_shape::hkpmultisphereshape_geometry::internal_records_the_hit_spheres_with_their_fractions(e,crate::word_as(indices),crate::word_as(input),crate::word_as(spheres),crate::word_as(count),crate::word_as(fractions)); registers indices, input, spheres, count, fractions)
            .u32()
            .to_ne_bytes(),
        );
        i32::from_ne_bytes(
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_a610, crate::havok::multi_shape::hkpmultisphereshape_callback::best_hit_picks_the_smallest_fraction_below_the_output(e,crate::word_as(output),crate::word_as(spheres),crate::word_as(fractions),crate::word_as(indices),crate::word_as(hits),crate::word_as(input)); registers output, spheres, fractions, indices, hits, input)
            .u32()
            .to_ne_bytes(),
        )
    });
    e.mem.set_u8(result.addr(), u8::from(best != (-1)));
    result
}

// Typed from 00d2ba00
pub fn hk_buffered_stream_reader_read(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x30;
    let t = this.addr();
    let mut destination = buffer;
    let mut remaining = i32::from_ne_bytes(count.to_ne_bytes());
    let mut available = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
        .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
    while remaining > available {
        let source = e.mem.u32(t + FIELD_C).wrapping_add(e.mem.u32(t + FIELD_10));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(u32::from_ne_bytes(available.to_ne_bytes()))
            )
        );
        let position = e
            .mem
            .u32(t + FIELD_10)
            .wrapping_add(u32::from_ne_bytes(available.to_ne_bytes()));
        e.mem.set_u32(t + FIELD_10, position);
        destination = destination.wrapping_add(u32::from_ne_bytes(available.to_ne_bytes()));
        remaining = remaining.wrapping_sub(available);
        if e.vcall(t, SLOT, &args![]).u32() != 0 {
            return count.wrapping_sub(u32::from_ne_bytes(remaining.to_ne_bytes()));
        }
        available = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
            .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
    }
    let source = e.mem.u32(t + FIELD_C).wrapping_add(e.mem.u32(t + FIELD_10));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(u32::from_ne_bytes(remaining.to_ne_bytes()))
        )
    );
    let position = e
        .mem
        .u32(t + FIELD_10)
        .wrapping_add(u32::from_ne_bytes(remaining.to_ne_bytes()));
    e.mem.set_u32(t + FIELD_10, position);
    count
}

// Typed from 00d2ba80
pub fn hk_buffered_stream_reader_skip(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x30;
    let t = this.addr();
    let mut left = i32::from_ne_bytes(count.to_ne_bytes());
    let mut available = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
        .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
    if left > available {
        loop {
            left = left.wrapping_sub(available);
            if e.vcall(t, SLOT, &args![]).u32() != 0 {
                return count.wrapping_sub(u32::from_ne_bytes(left.to_ne_bytes()));
            }
            available = (i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes()))
                .wrapping_sub(i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes()));
            if left <= available {
                break;
            }
        }
    }
    let position = e
        .mem
        .u32(t + FIELD_10)
        .wrapping_add(u32::from_ne_bytes(left.to_ne_bytes()));
    e.mem.set_u32(t + FIELD_10, position);
    count
}

// Typed from 00d2be50
pub fn hkstdiostreamwriter_update_crt_fclose(e: &mut Engine, this: Ptr) {
    const FILE: u32 = 8;
    const CLOSES_FILE: u32 = 0xc;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(FILE).addr()));
    if (!file.is_null()) && (e.mem.u8(this.byte_add(CLOSES_FILE).addr()) != 0) {
        e.call(0x00ec_9907, &args![file]);
    }
    e.mem
        .set_u32(this.byte_add(FILE).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00d2bf30
pub fn hkstdiostreamwriter_construct(e: &mut Engine, this: Ptr, which: i32) -> Ptr {
    const M_REFERENCE_COUNT: u32 = 6;
    const STDIO_STREAM_WRITER_VTABLE: u32 = 0x010c_e6f4;
    const CLOSES_FILE: u32 = 0xc;
    const LIMIT: i32 = 2;
    const STEP: u32 = 0x40;
    const STEP_2: u32 = 0x20;
    const FILE: u32 = 8;
    e.mem.set_i16(this.byte_add(M_REFERENCE_COUNT).addr(), 1);
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    e.mem
        .set_u8(this.byte_add(CLOSES_FILE).addr(), u8::from(false));
    let table = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_df44,
        crate::crt::crt_a::iob_func(e)
    )
    .addr();
    let file = if which == LIMIT {
        table.wrapping_add(STEP)
    } else {
        table.wrapping_add(STEP_2)
    };
    e.mem
        .set_u32(this.byte_add(FILE).addr(), (Ptr::<()>::new(file)).addr());
    this
}

// Typed from 00d2bf70
pub fn hkstdiostreamwriter_construct_2(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    const M_REFERENCE_COUNT: u32 = 6;
    const STDIO_STREAM_WRITER_VTABLE: u32 = 0x010c_e6f4;
    const FILE: u32 = 8;
    const CLOSES_FILE: u32 = 0xc;
    const MODE_WRITE_BINARY: u32 = 0x0106_e798;
    e.mem.set_i16(this.byte_add(M_REFERENCE_COUNT).addr(), 1);
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    e.mem
        .set_u32(this.byte_add(FILE).addr(), (Ptr::<()>::NULL).addr());
    e.mem
        .set_u8(this.byte_add(CLOSES_FILE).addr(), u8::from(true));
    if !name.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_be30,
            crate::havok::methods::hkstdiostreamwriter_initialize(
                e,
                crate::word_as(this),
                crate::word_as(name),
                crate::word_as(Ptr::<()>::new(MODE_WRITE_BINARY))
            )
        );
    }
    this
}

// Typed from 00d2c350
pub fn hk_thread_memory_get_cached_size_unchecked(e: &mut Engine, this: Ptr) -> i32 {
    const COUNT: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 0x10;
    const FIELD_94: u32 = 0x94;
    const VALUE_2: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_98: u32 = 0x98;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_90: u32 = 0x90;
    let base = this.addr();
    let mut even = 0i32;
    let mut odd = 0i32;
    for pass in 0..COUNT {
        let count_even = e.mem.i32((base + FIELD_10) + VALUE * pass);
        let size_even = e.mem.i32((base + FIELD_94) + VALUE_2 * pass);
        let count_odd = e.mem.i32((base + FIELD_18) + VALUE * pass);
        let size_odd = e.mem.i32((base + FIELD_98) + VALUE_2 * pass);
        even = even.wrapping_add(size_even.wrapping_mul(count_even));
        odd = odd.wrapping_add(size_odd.wrapping_mul(count_odd));
    }
    let last = e
        .mem
        .i32(base + FIELD_D4)
        .wrapping_mul(e.mem.i32(base + FIELD_90));
    odd.wrapping_add(even).wrapping_add(last)
}

// Typed from 00d2c910
pub fn hk_liquid_action_hk_liquid_action(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    const VECTOR_START: u32 = 0x0101_1d78;
    const CLASS_VTABLE: u32 = 0x010c_e740;
    const COUNT: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b260,
        crate::havok::methods::hkp_unary_action_hkp_unary_action(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let start = e.mem.u32(VECTOR_START);
    e.mem.set_u32(this, CLASS_VTABLE);
    for lane in 0..COUNT {
        e.mem.set_u32((this + FIELD_20) + VALUE * lane, start);
    }
    this
}

// Typed from 00d2cc70
pub fn hk_mem_util_mem_move(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    if destination > source {
        e.inline_helper()
            .call(0x00d2_cb70, &args![destination, source, bytes]);
    } else {
        if destination < source {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00d2_caa0,
                crate::dispatch::forward::hk_mem_util_mem_cpy(
                    e,
                    crate::word_as(Ptr::<()>::new(destination)),
                    crate::word_as(Ptr::<()>::new(source)),
                    crate::word_as(bytes)
                )
            );
        }
    }
}

// Typed from 00d2cca0
pub fn init_mt_system_update_in_order(e: &mut Engine, queue: Ptr) {
    const COUNT: u32 = 0x11;
    const HANDLER_TABLE: u32 = 0x0126_8a90;
    const STRIDE: u32 = 4;
    const DEFAULT_HANDLER: u32 = 0x00d0_1e50;
    const FIELD_60: u32 = 0x60;
    const LIMIT: i32 = 2;
    const VALUE: i32 = 2;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x11;
    const ARGUMENT_3: u32 = 0x00d9_6600;
    const ARGUMENT_4: u32 = 0x00d9_69e0;
    const ARGUMENT_5: u32 = 0x00d9_67a0;
    const ARGUMENT_6: u32 = 0x00d9_68e0;
    for index in 0..COUNT {
        e.mem
            .set_u32(HANDLER_TABLE + index * STRIDE, DEFAULT_HANDLER);
    }
    if (e.mem.i32(queue.addr() + FIELD_60)) < LIMIT {
        e.mem.set_i32(queue.addr() + FIELD_60, VALUE);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_4a20, crate::havok::components::hkjobqueue_update_array_reserve_more(e, crate::word_as(queue), 0u32, crate::word_as(ARGUMENT), 1u32); words queue, 0u32, ARGUMENT, 1u32);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_44c0,
        crate::havok::object_patches::initialize_job_type(
            e,
            crate::word_as(queue),
            crate::word_as(0u32),
            crate::word_as(HANDLER_TABLE),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_44c0,
        crate::havok::object_patches::initialize_job_type(
            e,
            crate::word_as(queue),
            crate::word_as(1u32),
            crate::word_as(HANDLER_TABLE),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_5),
            crate::word_as(ARGUMENT_6)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_3400,
        crate::havok::lifecycle::hk_cpu_mopp_aabb_query_job_update_job_type_register(
            e,
            crate::word_as(queue)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_3480,
        crate::havok::lifecycle::hk_cpu_shape_ray_cast_job_update_job_type_register(
            e,
            crate::word_as(queue)
        )
    );
}

// Typed from 00d2d3e0
#[allow(clippy::too_many_arguments)]
pub fn update_slot(
    e: &mut Engine,
    _unused_1: u32,
    first: u32,
    second: u32,
    holder: Ptr,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> u32 {
    const SLOT: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_4: u32 = 4;
    let object = e.mem.u32(holder.addr());
    let value = e.vcall(object, SLOT, &args![]).u32();
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, second);
        e.mem.set_u32(r + FIELD_10, fourth);
        e.mem.set_u32(r + FIELD_14, fifth);
        e.mem.set_u32(r + FIELD_C, value);
        e.mem.set_u32(r + FIELD_18, sixth);
        e.mem.set_u32(r + FIELD_4, holder.addr());
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_48e0, crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(e, crate::word_as(first), crate::word_as(record)); registers first, record).u32()
    })
}

// Typed from 00d2def0
pub fn hkpbvtreestreamagent_construct(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    input: Ptr,
    contact_mgr: u32,
) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010c_e838;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 4;
    let at = this.addr();
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u32(at + FIELD_8, contact_mgr);
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + FIELD_30, 0);
    e.mem.set_u32(at + FIELD_34, 0);
    e.mem.set_u32(at + FIELD_38, EMPTY_CAPACITY);
    let dispatcher = e.mem.u32(input.addr());
    e.mem.set_u32(at + FIELD_C, dispatcher);
    for word in 0..COUNT {
        e.mem.set_u32((at + FIELD_10) + VALUE * word, 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_4430,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(
            e,
            crate::word_as(at + FIELD_30)
        )
    );
    this
}

// Typed from 00d2f3f0
pub fn hkpmoppagent_install_table_and_call(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const VTABLE_COLLECTOR: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, collector| {
        let at = collector.addr();
        e.mem.set_u32(at + FIELD_8, fourth);
        e.mem.set_u8(at + FIELD_4, 0);
        e.mem.set_u32(at, VTABLE_COLLECTOR);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_15f0,
            crate::havok::bv_tree_agent::get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(collector)
            )
        );
    });
}

// Typed from 00d31730
pub fn install_table_and_call_4(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const GLOBAL: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r + FIELD_8, fourth);
        let large = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
        e.mem.set_u32(r + FIELD_4, large);
        e.mem.set_u32(r, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_15d0,
            crate::havok::bv_tree_agent::get_closest_points(
                e,
                crate::word_as(this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(record)
            )
        );
    });
}

// Typed from 00d32ca0
pub fn hkpconvexlistagent3_update_predicate_sep_normal(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    entry: Ptr,
    answer: Ptr,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    const NO_HIT_TIME: u32 = 0x010c_eb6c;
    const COUNT: u32 = 4;
    const NO_HIT_ANSWER: u32 = 0x0126_8370;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) != 0 {
        return engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_1930, crate::havok::path_and_plane_constraints::hkppredgskagent3_conversion::hkp_pred_gsk_agent3_sep_normal(e,crate::word_as(word_1),crate::word_as(word_2),crate::word_as(entry.addr()),crate::word_as(answer.addr())); registers word_1, word_2, entry.addr(), answer.addr())
            .u32();
    }
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(NO_HIT_TIME));
    for lane in 0..COUNT {
        let word = e.mem.u32(NO_HIT_ANSWER + VALUE * lane);
        e.mem.set_u32(answer.addr() + VALUE * lane, word);
    }
    e.mem.set_u32(answer.addr() + FIELD_C, time);
    answer.addr()
}

// Typed from 00d331a0
pub fn register_convex_list_agent(e: &mut Engine, dispatcher: Ptr) {
    const FRAME_BYTES: u32 = 0x50;
    const COUNT: u32 = 3;
    const FIELD_30: u32 = 0x30;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 0x12;
    const ARGUMENT_2: u32 = 0x16;
    e.with_stack(FRAME_BYTES, |e, table| {
        let table_addr = table.addr();
        for offset in 0..COUNT {
            e.mem.set_u8((table_addr + FIELD_30) + offset, 0);
        }
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
            e.mem.set_u32(table_addr + offset, 0);
        }
        e.inline_helper()
            .call(0x00d3_3140, &engine_core::args![table]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(dispatcher),
                crate::word_as(table),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT_2)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(dispatcher),
                crate::word_as(table),
                crate::word_as(ARGUMENT_2),
                crate::word_as(ARGUMENT_2)
            )
        );
    });
}

// Typed from 00d338e0
pub fn hkp_convex_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: u32,
    fourth: u32,
) {
    const FIELD_84: u32 = 0x84;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    let this = this.addr();
    if e.mem.u8(this + FIELD_84) != 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, record| {
        let record = record.addr();
        let owner = e.mem.u32(this + FIELD_8);
        let shape = e.mem.u32(second.addr());
        e.mem.set_u32(record, first.addr());
        e.mem.set_u32(record + FIELD_4, second.addr());
        let filter = e.vcall(shape, SLOT, &args![]).u32();
        e.mem.set_u32(record + FIELD_C, filter);
        e.mem.set_u32(record + FIELD_10, third);
        e.mem.set_u32(record + FIELD_14, owner);
        e.mem.set_u32(record + FIELD_18, fourth);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_48e0,
            crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(
                e,
                crate::word_as(this + FIELD_30),
                crate::word_as(record)
            )
        );
    });
}

// Typed from 00d33940
pub fn hkp_convex_list_agent_ctor(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    pair: Ptr,
    fourth: u32,
) -> Ptr {
    const CONVEX_LIST_AGENT_VTABLE: u32 = 0x010c_ebf0;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_85: u32 = 0x85;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x60;
    const FIELD_C: u32 = 0xc;
    const MINUS_ONE: u32 = 0x0101_2054;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_18: u32 = 0x18;
    let this_addr = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_cbd0,
        crate::havok::lifecycle::hkp_gskf_agent_construct(
            e,
            crate::word_as(this_addr),
            body_a.addr(),
            body_b.addr(),
            crate::word_as(fourth)
        )
    );
    e.mem.set_u32(this_addr, CONVEX_LIST_AGENT_VTABLE);
    let key = e.mem.u32(pair.addr());
    e.mem.set_u32(this_addr + FIELD_80, key);
    e.mem.set_u8(this_addr + FIELD_84, 1);
    e.mem.set_u8(this_addr + FIELD_85, 0);
    let collidable_a = e.mem.u32(body_a.addr());
    let collidable_b = e.mem.u32(body_b.addr());
    let transform_a = e.mem.u32(body_a.addr() + FIELD_8);
    let transform_b = e.mem.u32(body_b.addr() + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let relative = frame.addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(relative),
                crate::word_as(transform_a),
                crate::word_as(transform_b)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_fcd0,
            crate::havok::gsk_contacts::hkpgskcache_link::hkp_gsk_cache_init(
                e,
                crate::word_as(this_addr + FIELD_C),
                crate::word_as(collidable_a),
                crate::word_as(collidable_b),
                crate::word_as(relative)
            )
        );
    });
    let distance = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(this_addr + FIELD_2C, distance);
    e.mem.set_u32(this_addr + FIELD_18, distance);
    this
}

// Typed from 00d34790
pub fn hkpconvexlistagent_install_table_and_call(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const WRAPPED_PENETRATION_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u8(wrapper + FIELD_4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_3dc0, crate::havok::contact_storage::hkpshapecollectionagent_collection::the_static_penetrations_walk_stops_when_the_flag_is_set(e,crate::word_as(second.addr()),crate::word_as(first.addr()),crate::word_as(third.addr()),crate::word_as(wrapper)));
    });
}

// Typed from 00d347d0
pub fn hkpconvexlistagent_install_table_and_call_2(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const WRAPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        let far = engine_core::x87::x87_quiet_bits(e.mem.u32(FAR_DISTANCE));
        e.mem.set_u32(wrapper + FIELD_4, far);
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_3960, crate::havok::contact_storage::hkpshapecollectionagent_collection::the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8(e,crate::word_as(second.addr()),crate::word_as(first.addr()),crate::word_as(third.addr()),crate::word_as(wrapper)));
    });
}

// Typed from 00d34930
pub fn hkpconvexlistagent_install_table_and_call_3(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const WRAPPED_PENETRATION_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u8(wrapper + FIELD_4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        e.inline_helper().call(
            0x00d3_3b90,
            &args![second, first, third, Ptr::<()>::new(wrapper)],
        );
    });
}

// Typed from 00d34970
pub fn hkpconvexlistagent_install_table_and_call_4(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const WRAPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        let far = engine_core::x87::x87_quiet_bits(e.mem.u32(FAR_DISTANCE));
        e.mem.set_u32(wrapper + FIELD_4, far);
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        e.inline_helper().call(
            0x00d3_39d0,
            &args![second, first, third, Ptr::<()>::new(wrapper)],
        );
    });
}

// Typed from 00d34ac0
pub fn hkp_symmetric_agent_linear_cast_convex_list_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const WRAPPED_PENETRATION_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u8(wrapper + FIELD_4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_3c80,
            crate::havok::operations::hkp_convex_list_agent_get_penetrations(
                e,
                crate::word_as(_unused_this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(Ptr::<()>::new(wrapper))
            )
        );
    });
}

// Typed from 00d34b00
pub fn hkp_symmetric_agent_linear_cast_convex_list_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const WRAPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let wrapper = frame.addr();
        let far = engine_core::x87::x87_quiet_bits(e.mem.u32(FAR_DISTANCE));
        e.mem.set_u32(wrapper + FIELD_8, collector);
        e.mem.set_u32(wrapper + FIELD_4, far);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_3b70,
            crate::havok::operations::hkp_convex_list_agent_get_closest_points(
                e,
                crate::word_as(_unused_this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(Ptr::<()>::new(wrapper))
            )
        );
    });
}

// Typed from 00d367d0
pub fn update_frame_bytes_2(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 0x12;
    const ARGUMENT_2: u32 = 7;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_30, 0);
        e.mem.set_u8(r + FIELD_31, 0);
        e.mem.set_u8(r + FIELD_32, 0);
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
            e.mem.set_u32(r + offset, 0);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_67b0,
            crate::havok::lifecycle::update(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT_2)
            )
        );
    });
}

// Typed from 00d368c0
pub fn hkp_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: Ptr,
    c: u32,
    d: u32,
) {
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, record| {
        let at = record.addr();
        let word = e.mem.u32(this.addr() + FIELD_8);
        e.mem.set_u32(at + FIELD_10, c);
        e.mem.set_u32(at, a);
        e.mem.set_u32(at + FIELD_18, d);
        e.mem.set_u32(at + FIELD_4, b.addr());
        e.mem.set_u32(at + FIELD_14, word);
        let object = e.mem.u32(b.addr());
        let result = e.vcall(object, SLOT, &args![]).u32();
        e.mem.set_u32(at + FIELD_C, result);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_48e0,
            crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(
                e,
                crate::word_as(this.addr() + FIELD_10),
                crate::word_as(record)
            )
        );
    });
}

// Typed from 00d36c60
pub fn hkplistagent_update_register_agent(e: &mut Engine, dispatcher: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const ARGUMENT: u32 = 9;
    e.with_stack(FRAME_BYTES, |e, record| {
        e.mem.set_u8(record.addr() + FIELD_10, 0);
        e.mem.set_u8(record.addr() + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_6c30,
            crate::havok::lifecycle::hkplistagent_initialize_2(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(dispatcher),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(u32::MAX)
            )
        );
        e.mem.set_u8(record.addr() + FIELD_10, 0);
        e.mem.set_u8(record.addr() + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_6bb0,
            crate::havok::lifecycle::hkplistagent_initialize(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(dispatcher),
                crate::word_as(record),
                crate::word_as(u32::MAX),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d36ce0
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    const WRAPPER_FLOAT: u32 = 0x0104_da48;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const CLOSEST_POINTS_WRAPPER_VTABLE: u32 = 0x010c_e7fc;
    let value = engine_core::x87::x87_quiet(e.mem.f32(WRAPPER_FLOAT));
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        let at = wrapper.addr();
        e.mem.set_u32(at + FIELD_8, fourth);
        e.mem.set_f32(at + FIELD_4, value);
        e.mem.set_u32(at, CLOSEST_POINTS_WRAPPER_VTABLE);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d3_6940,
            crate::dispatch::forward::hkp_list_agent_get_closest_points(
                e,
                crate::word_as(this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(at)
            )
        );
    });
}

// Typed from 00d36d20
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const PENETRATIONS_WRAPPER_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        let at = wrapper.addr();
        e.mem.set_u32(at + FIELD_8, fourth);
        e.mem.set_u8(at + FIELD_4, 0);
        e.mem.set_u32(at, PENETRATIONS_WRAPPER_VTABLE);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d3_6b00,
            crate::dispatch::forward::hkp_list_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(at)
            )
        );
    });
}

// Typed from 00d36fc0
pub fn hkp_multi_ray_convex_agent_cleanup(e: &mut Engine, this: Ptr, arg: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 2;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0;
    let t = this.addr();
    let size = i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes());
    for i in 0..u32::from_ne_bytes(size.max(0).to_ne_bytes()) {
        let id = e.mem.u16(e.mem.u32(t + FIELD_C) + VALUE * i);
        if id != u16::MAX {
            let owner = e.mem.u32(t + FIELD_8);
            e.vcall(owner, SLOT, &args![u32::from(id), arg]);
        }
    }
    e.vcall(t, SLOT_2, &args![1u32]);
}

// Typed from 00d37860
pub fn hkpmultirayconvexagent_install_table_and_call(
    e: &mut Engine,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + FIELD_8, a3);
        e.mem.set_u8(c + FIELD_4, 0);
        e.mem.set_u32(c, PENETRATION_COLLECTOR_VTABLE);
        e.inline_helper()
            .call(0x00d3_74f0, &args![a1, a0, a2, collector]);
    });
}

// Typed from 00d378a0
pub fn hkpmultirayconvexagent_install_table_and_call_2(
    e: &mut Engine,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const CLOSEST_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, collector| {
        let c = collector.addr();
        let limit = engine_core::x87::x87_quiet_bits(e.mem.u32(NEARLY_FLOAT_MAX));
        e.mem.set_u32(c + FIELD_8, a3);
        e.mem.set_u32(c + FIELD_4, limit);
        e.mem.set_u32(c, CLOSEST_COLLECTOR_VTABLE);
        e.inline_helper()
            .call(0x00d3_7280, &args![a1, a0, a2, collector]);
    });
}

// Typed from 00d37b90
pub fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points(
    e: &mut Engine,
    this: u32,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const CLOSEST_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + FIELD_8, a3);
        let limit = engine_core::x87::x87_quiet_bits(e.mem.u32(NEARLY_FLOAT_MAX));
        e.mem.set_u32(c + FIELD_4, limit);
        e.mem.set_u32(c, CLOSEST_COLLECTOR_VTABLE);
        e.inline_helper().call(
            0x00d3_7010,
            &args![Ptr::<()>::new(this), a1, a0, a2, collector],
        );
    });
}

// Typed from 00d37bd0
pub fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations(
    e: &mut Engine,
    this: u32,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    e.with_stack(FRAME_BYTES, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + FIELD_8, a3);
        e.mem.set_u8(c + FIELD_4, 0);
        e.mem.set_u32(c, PENETRATION_COLLECTOR_VTABLE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_7690,
            crate::havok::operations::hkp_multi_ray_convex_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(a1),
                crate::word_as(a0),
                crate::word_as(a2),
                crate::word_as(collector)
            )
        );
    });
}

// Typed from 00d37da0
pub fn install_table_and_call_5(
    e: &mut Engine,
    _unused_0: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x010c_ee4c;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    for offset in [FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
        e.mem.set_u32(block + offset, u32::MAX);
    }
    e.mem.set_u32(block, RECORD);
    let shape = e.mem.u32(body_b);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(shape + FIELD_20),crate::word_as(block + FIELD_C)));
    block
}

// Typed from 00d37e60
pub fn hkpmultispheretriangleagent_install_table_and_call(
    e: &mut Engine,
    body_a: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x010c_ee4c;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_ee88;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    for offset in [FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
        e.mem.set_u32(block + offset, u32::MAX);
    }
    e.mem.set_u32(block, RECORD);
    let shape = e.mem.u32(body_a);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(shape + FIELD_20),crate::word_as(block + FIELD_C)));
    e.mem.set_u32(block, RECORD_2);
    block
}

// Typed from 00d39030
pub fn get_count(e: &mut Engine, _unused_0: u32, record: u32, value: u32) -> u32 {
    const COUNT: u32 = 3;
    const STRIDE: u32 = 2;
    const VALUE: u32 = 3;
    let wanted = u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]);
    for index in 0..COUNT {
        let at = record.wrapping_add(index * STRIDE);
        if e.mem.u16(at) == wanted {
            e.mem.set_u16(at, u16::MAX);
            return index;
        }
    }
    VALUE
}

// Typed from 00d39060
pub fn get_count_2(e: &mut Engine, _unused_0: u32, record: u32, value: u32) -> u32 {
    const COUNT: u32 = 3;
    const STRIDE: u32 = 2;
    const VALUE: u32 = 3;
    for index in 0..COUNT {
        let at = record.wrapping_add(index * STRIDE);
        if e.mem.u16(at) == u16::MAX {
            e.mem.set_u16(
                at,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return index;
        }
    }
    VALUE
}

// Typed from 00d390e0
pub fn get_count_3(
    e: &mut Engine,
    _unused_1: u32,
    record: u32,
    receiver: u32,
    argument: u32,
) -> u32 {
    const COUNT: u32 = 3;
    const STRIDE: u32 = 2;
    const SLOT: u32 = 0x14;
    const STEP: u32 = 0x20;
    for slot in 0..COUNT {
        let at = record.wrapping_add(slot * STRIDE);
        let value = e.mem.u16(at);
        if value != u16::MAX {
            e.vcall(receiver, SLOT, &args![u32::from(value), argument]);
            e.mem.set_u16(at, u16::MAX);
        }
    }
    record.wrapping_add(STEP)
}

// Typed from 00d3cf80
pub fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        e.mem.set_u32(wrapper.addr(), PENETRATION_COLLECTOR_VTABLE);
        e.mem.set_u8(wrapper.addr() + FIELD_4, 0);
        e.mem.set_u32(wrapper.addr() + FIELD_8, collector);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_c590,
            crate::havok::operations::hkp_sphere_box_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(b),
                crate::word_as(a),
                crate::word_as(c),
                wrapper.addr()
            )
        );
    });
}

// Typed from 00d3cfc0
pub fn hkpsphereboxagent_destruct(e: &mut Engine, a: u32, b: u32, c: u32, collector: u32) {
    const FRAME_BYTES: u32 = 0xc;
    const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        e.mem.set_u32(wrapper.addr(), PENETRATION_COLLECTOR_VTABLE);
        e.mem.set_u8(wrapper.addr() + FIELD_4, 0);
        e.mem.set_u32(wrapper.addr() + FIELD_8, collector);
        e.inline_helper()
            .call(0x00d3_c440, &args![b, a, c, wrapper.addr()]);
    });
}

// Typed from 00d3d000
pub fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const SYMMETRIC_COLLECTOR_VALUE: u32 = 0x0104_da48;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const CLOSEST_POINTS_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        let value = engine_core::x87::x87_quiet(e.mem.f32(SYMMETRIC_COLLECTOR_VALUE));
        e.mem.set_u32(wrapper.addr() + FIELD_8, collector);
        e.mem.set_f32(wrapper.addr() + FIELD_4, value);
        e.mem
            .set_u32(wrapper.addr(), CLOSEST_POINTS_COLLECTOR_VTABLE);
        e.inline_helper()
            .call(0x00d3_c910, &args![this, b, a, c, wrapper.addr()]);
    });
}

// Typed from 00d3d040
pub fn hkpsphereboxagent_install_table_and_call(
    e: &mut Engine,
    a: u32,
    b: u32,
    c: u32,
    collector: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const SYMMETRIC_COLLECTOR_VALUE: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const CLOSEST_POINTS_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    e.with_stack(FRAME_BYTES, |e, wrapper| {
        let value = engine_core::x87::x87_quiet(e.mem.f32(SYMMETRIC_COLLECTOR_VALUE));
        e.mem.set_f32(wrapper.addr() + FIELD_4, value);
        e.mem.set_u32(wrapper.addr() + FIELD_8, collector);
        e.mem
            .set_u32(wrapper.addr(), CLOSEST_POINTS_COLLECTOR_VTABLE);
        e.inline_helper()
            .call(0x00d3_cc00, &args![b, a, c, wrapper.addr()]);
    });
}

// Typed from 00d3fd00
pub fn update_frame_bytes_3(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_10, 0);
        e.mem.set_u8(r + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_fce0,
            crate::havok::lifecycle::initialize(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    });
}

// Typed from 00d40130
pub fn update_frame_bytes_4(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_30, 0);
        e.mem.set_u8(r + FIELD_31, 0);
        e.mem.set_u8(r + FIELD_32, 0);
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
            e.mem.set_u32(r + offset, 0);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_00f0,
            crate::havok::lifecycle::initialize_2(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d40910
pub fn update_frame_bytes_5(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const ARGUMENT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_10, 0);
        e.mem.set_u8(r + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_08e0,
            crate::havok::lifecycle::initialize_3(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d409d0
pub fn update_count(e: &mut Engine, first: u32, second: u32) {
    const COUNT: u32 = 2;
    const STRIDE: u32 = 4;
    for k in 0..COUNT {
        let slot = first.wrapping_add(k * STRIDE);
        let value = e.mem.u32(second.wrapping_add(k * STRIDE));
        if value != 0 {
            let p = e.mem.u32(slot);
            let held = e.mem.u32(e.mem.u32(p));
            e.call(0x00c9_05b0, &args![held]);
            let p = e.mem.u32(slot);
            let value = e.mem.u32(second.wrapping_add(k * STRIDE));
            e.mem.set_u32(p, value);
        }
    }
}

// Typed from 00d41f00
pub fn update_frame_bytes_6(e: &mut Engine, queue: Ptr, first: u32, second: u32) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_30, 0);
        e.mem.set_u8(r + FIELD_31, 0);
        e.mem.set_u8(r + FIELD_32, 0);
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
            e.mem.set_u32(r + offset, 0);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_1ec0,
            crate::havok::lifecycle::initialize_4(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    });
}

// Typed from 00d41fd0
pub fn update(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const VALUE: u32 = 0x00d4_1f50;
    const FIELD_4: u32 = 4;
    const VALUE_2: u32 = 0x00da_c2b0;
    const FIELD_8: u32 = 8;
    const VALUE_3: u32 = 0x00da_c450;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00da_f8e0;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const ARGUMENT: u32 = 0x12;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, VALUE);
        e.mem.set_u32(r + FIELD_4, VALUE_2);
        e.mem.set_u32(r + FIELD_8, VALUE_3);
        e.mem.set_u32(r + FIELD_C, VALUE_4);
        e.mem.set_u8(r + FIELD_10, 0);
        e.mem.set_u8(r + FIELD_11, 1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d42960
pub fn update_in_order(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 0x00d4_2800;
    const FIELD_4: u32 = 4;
    const VALUE_2: u32 = 0x00d4_2730;
    const FIELD_8: u32 = 8;
    const VALUE_3: u32 = 0x00d4_2760;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00d4_2780;
    const FIELD_11: u32 = 0x11;
    const ARGUMENT: u32 = 0x1d;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_10, 0);
        e.mem.set_u32(r, VALUE);
        e.mem.set_u32(r + FIELD_4, VALUE_2);
        e.mem.set_u32(r + FIELD_8, VALUE_3);
        e.mem.set_u32(r + FIELD_C, VALUE_4);
        e.mem.set_u8(r + FIELD_11, 1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(u32::MAX)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(u32::MAX),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d42cf0
pub fn hkp_transform_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x14;
    let body = e.mem.u32(entry.addr());
    e.with_stack(FRAME_BYTES, |e, frame| {
        let record = frame.addr();
        let transform = frame.addr() + FIELD_10;
        let entry_transform = e.mem.u32(entry.addr() + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(transform),
                crate::word_as(entry_transform),
                crate::word_as(body + FIELD_30)
            )
        );
        let first = e.mem.u32(body + FIELD_14);
        e.mem.set_u32(record, first);
        e.mem.set_u32(record + FIELD_4, 0);
        e.mem.set_u32(record + FIELD_8, transform);
        e.mem.set_u32(record + FIELD_C, entry.addr());
        let agent = e.mem.u32(this.addr() + FIELD_C);
        e.vcall(agent, SLOT, &args![record, a, b, c, d]);
    });
}

// Typed from 00d45350
pub fn hkp_bv_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FIELD_4: u32 = 4;
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, body| {
        let body = body.addr();
        let bv_shape = e.mem.u32(shape + FIELD_10);
        component_set_cd_body(e, body, bv_shape, u32::MAX, motion, body_a.addr());
        let first = e.mem.u32(this.addr() + FIELD_C);
        e.vcall(first, SLOT, &args![body, body_b, third, fourth]);
        let second = e.mem.u32(this.addr() + FIELD_10);
        if second != 0 {
            let child_shape = e.mem.u32(shape + FIELD_18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + FIELD_4, 0);
            e.vcall(second, SLOT, &args![body, body_b, third, fourth]);
        }
    });
}

// Typed from 00d46710
pub fn memory_track_stream_reader_read(e: &mut Engine, this: Ptr, dest: u32, size: i32) -> i32 {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let r = this.addr();
    let answer = e.with_stack(FRAME_BYTES, |e, slot| {
        let result = e.vcall(r, SLOT, &args![slot]).u32();
        e.mem.u8(result)
    });
    if answer == 0 {
        return 0;
    }
    let track = e.mem.u32(r + FIELD_8);
    let position = e.mem.u32(r + FIELD_C);
    let end = e
        .mem
        .u32(track + FIELD_C)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(track))
        .wrapping_add(e.mem.u32(track + FIELD_4));
    let available = i32::from_ne_bytes(end.wrapping_sub(position).to_ne_bytes());
    let count = if size < available { size } else { available };
    e.inline_helper().call(
        0x00d4_6660,
        &args![
            Ptr::<()>::new(track),
            dest,
            count,
            i32::from_ne_bytes(position.to_ne_bytes())
        ],
    );
    e.mem.set_u32(
        r + FIELD_C,
        position.wrapping_add(u32::from_ne_bytes(size.to_ne_bytes())),
    );
    count
}

// Typed from 00d46d80
pub fn hkclass_update_str_cmp(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> u32 {
    let mut candidate = other;
    while !candidate.is_null() {
        let own_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(this))
        );
        let candidate_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(candidate))
        );
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(candidate_name),crate::word_as(own_name)); registers candidate_name, own_name).i32() == 0 {
            e.mem.set_u8(out.addr(), 1);
            return out.addr();
        }
        candidate = Ptr::<()>::new(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, crate::word_as(candidate))
        ));
    }
    e.mem.set_u8(out.addr(), 0);
    out.addr()
}

// Typed from 00d47690
pub fn hk_class_get_signature(e: &mut Engine, this: Ptr, flag: u32) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, writer| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_7870,
            crate::havok::methods::hkcrc32streamwriter_construct(e, crate::word_as(writer), 0u32)
        );
        let continue_to_parents = (flag & 1) == 0;
        let mut class = this;
        while !class.is_null() {
            e.inline_helper()
                .call(0x00d4_7490, &args![class, writer.addr()]);
            if !continue_to_parents {
                break;
            }
            class = Ptr::<()>::new(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6d50,
                crate::havok::fields::hk_class_get_parent(e, crate::word_as(class))
            ));
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_7860,
            crate::havok::methods::hkcrc32streamwriter_get_offset(e, crate::word_as(writer))
        )
    })
}

// Typed from 00d48680
pub fn load_stream_into_buffer(e: &mut Engine, stream: u32, buffer: u32) {
    const FRAME_BYTES: u32 = 8;
    const SLOT: u32 = 0x24;
    const FIELD_7: u32 = 7;
    const SLOT_2: u32 = 0x28;
    const ARGUMENT: u32 = 2;
    const SLOT_3: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const SLOT_4: u32 = 0x10;
    const STEP: i32 = 0x0002_0000;
    const ARGUMENT_2: u32 = 0x0002_0000;
    let seekable = e.with_stack(FRAME_BYTES, |e, frame| {
        let flag_at = e.vcall(stream, SLOT, &args![frame.addr() + FIELD_7]).u32();
        e.mem.u8(flag_at) != 0
    });
    if seekable {
        e.vcall(stream, SLOT_2, &args![0u32, ARGUMENT]);
        let size = e.vcall(stream, SLOT_3, &args![]).i32();
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_C);
        let capacity = i32::from_ne_bytes((e.mem.u32(buffer + FIELD_8) & MASK).to_ne_bytes());
        if capacity < size {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if size < doubled { doubled } else { size };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(buffer),
                    crate::word_as(wanted),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_i32(buffer + FIELD_4, size);
        e.vcall(stream, SLOT_2, &args![0u32, 0u32]);
        let count = e.mem.u32(buffer + FIELD_4);
        let data = e.mem.u32(buffer);
        e.vcall(stream, SLOT_4, &args![data, count]);
        return;
    }
    loop {
        let mut wanted = e.mem.i32(buffer + FIELD_4).wrapping_add(STEP);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_C);
        let capacity = i32::from_ne_bytes((e.mem.u32(buffer + FIELD_8) & MASK).to_ne_bytes());
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            if wanted < doubled {
                wanted = doubled;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(buffer),
                    crate::word_as(wanted),
                    crate::word_as(1u32)
                )
            );
        }
        let data = e.mem.u32(buffer);
        let size = e.mem.u32(buffer + FIELD_4);
        let read = e
            .vcall(stream, SLOT_4, &args![size.wrapping_add(data), ARGUMENT_2])
            .i32();
        let size = e.mem.u32(buffer + FIELD_4);
        e.mem.set_u32(
            buffer + FIELD_4,
            size.wrapping_add(u32::from_ne_bytes(read.to_ne_bytes())),
        );
        if read <= 0 {
            break;
        }
    }
}

// Typed from 00d48a90
pub fn load_binary_tagfile_into_world(
    e: &mut Engine,
    world: u32,
    error_details: u32,
    class_registry: u32,
    stream: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let handle = frame.addr();
        let reader = handle + FIELD_4;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_5d30,
            crate::havok::lifecycle::tagfile_reader_construct(e, crate::word_as(reader))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_5d50,
            crate::havok::data_containers::tagfile_load(
                e,
                crate::word_as(reader),
                crate::word_as(handle),
                crate::word_as(stream),
                crate::word_as(world)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(handle))
        );
    });
    if error_details != 0 {
        let patch_manager = e.mem.u32(PATCH_MANAGER_SINGLETON);
        if e.inline_helper()
            .call(
                0x00d4_8950,
                &args![world, error_details, patch_manager, class_registry],
            )
            .u32()
            == 0
        {
            return 1;
        }
    }
    let patch_manager = e.mem.u32(PATCH_MANAGER_SINGLETON);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a0d0,
        crate::havok::object_patches::hk_version_patch_manager_apply_patches(
            e,
            crate::word_as(patch_manager),
            crate::word_as(world),
            crate::word_as(class_registry)
        )
    ))
    .u32()
}

// Typed from 00d49310
pub fn hk_serialize_util_detect_format_ov2(e: &mut Engine, out: u32, stream: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let info = frame.addr() + FIELD_4;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(info + FIELD_4))
        );
        e.inline_helper().call(0x00d4_8af0, &args![stream, info]);
        let format = e.mem.u32(info);
        e.mem.set_u32(out, format);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(info + FIELD_4))
        );
    });
    out
}

// Typed from 00d4aef0
pub fn hkpstorageextendedmeshshape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TRIANGLES_STORAGE_VTABLE: u32 = 0x010c_fd84;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_38: u32 = 0x38;
    const FIELD_44: u32 = 0x44;
    const FIELD_50: u32 = 0x50;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let object = this.addr();
    e.mem.set_u32(object, TRIANGLES_STORAGE_VTABLE);
    e.mem.set_u16(object + FIELD_6, 1);
    for array in [
        FIELD_8, FIELD_14, FIELD_20, FIELD_2C, FIELD_38, FIELD_44, FIELD_50, FIELD_5C,
    ] {
        e.mem.set_u32(object + array, 0);
        e.mem.set_u32((object + array) + FIELD_4, 0);
        e.mem.set_u32((object + array) + FIELD_8, RECORD);
    }
    this
}

// Typed from 00d4bbb0
pub fn hk_array_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010d_052c;
    const FIELD_6: u32 = 6;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_38: u32 = 0x38;
    const FIELD_44: u32 = 0x44;
    const FIELD_4: u32 = 4;
    let me = this.addr();
    e.mem.set_u32(me, RECORD);
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_10, RECORD_2);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, 0);
    for base in [FIELD_14, FIELD_20, FIELD_2C, FIELD_38, FIELD_44] {
        e.mem.set_u32(me + base, 0);
        e.mem.set_u32((me + base) + FIELD_4, 0);
        e.mem.set_u32((me + base) + FIELD_8, RECORD_2);
    }
    this
}

// Typed from 00d4c2d0
pub fn hkpphysicsdata_install_table_and_call(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    save_contacts: u8,
) {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 0xf0;
    const FIELD_C: u32 = 0xc;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT_2: u32 = 0x50;
    const SYSTEM_WITH_CONTACTS_VTABLE: u32 = 0x010d_07f4;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_40: u32 = 0x40;
    let me = this.addr();
    if e.mem.u32(me + FIELD_8) == 0 {
        let block = component_allocate_object(e, ARGUMENT);
        let info = engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0b80, crate::havok::runtime_helpers::support_90_constructor_writes_every_default_and_nothing_else_sdk::constructor_writes_every_default_and_nothing_else(e,crate::word_as(block)); registers block).u32();
        e.mem.set_u32(me + FIELD_8, info);
    }
    let info = e.mem.u32(me + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_1c50,
        crate::havok::hkpworld_h::apply_cinfo(e, crate::word_as(world), crate::word_as(info))
    );
    let systems = me + FIELD_C;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3b30,
        crate::havok::hkpworld_e::build_physics_systems(
            e,
            crate::word_as(world),
            crate::word_as(systems)
        )
    );
    if save_contacts != 0 {
        e.with_stack(FRAME_BYTES, |e, options| {
            let system = component_allocate_object(e, ARGUMENT_2);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_65e0,
                crate::havok::lifecycle::physics_system_construct(e, crate::word_as(system))
            );
            e.mem.set_u32(system, SYSTEM_WITH_CONTACTS_VTABLE);
            e.mem.set_u32(system + FIELD_44, 0);
            e.mem.set_u32(system + FIELD_48, 0);
            e.mem.set_u32(system + FIELD_4C, RECORD);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_da40, crate::havok::contact_storage::hkpsavecontactpointsutil_scene::serializes_every_entry_of_every_item(e,crate::word_as(options),crate::word_as(world),crate::word_as(system)));
            e.mem.set_u8(system + FIELD_40, 0);
            component_append_word(e, systems, system);
        });
    }
}

// Typed from 00d4e020
pub fn hkpbreakableconstraintdata_update_instance_broken(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    broken: u8,
    impulse: f32,
) {
    const FIELD_30: u32 = 0x30;
    const RUNTIME_OFFSET: u32 = 0x1c;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_12: u32 = 0x12;
    const MASK: u8 = 4;
    const MASK_2: u8 = 0xfb;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const EVENT_TYPE: u32 = 0x0126_9c44;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const THRESHOLD: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    let data = this.addr();
    let instance = instance.addr();
    let internal = e.mem.u32(instance + FIELD_30);
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + e.mem.u32(internal + FIELD_1C);
    let was_broken = i32::from(e.mem.u8(flag) != 0);
    if i32::from(i8::from_ne_bytes(broken.to_ne_bytes())) == was_broken {
        return;
    }
    e.mem.set_u8(flag, broken);
    let internal = e.mem.u32(instance + FIELD_30);
    let state = e.mem.u8(internal + FIELD_12);
    e.mem.set_u8(
        internal + FIELD_12,
        if broken == 0 {
            state | MASK
        } else {
            state & MASK_2
        },
    );
    let world = e.mem.u32(e.mem.u32(instance + FIELD_8) + FIELD_18);
    e.with_stack(FRAME_BYTES, |e, event| {
        let event = event.addr();
        e.mem.set_u32(event, world);
        e.mem.set_u32(event + FIELD_4, instance);
        e.mem.set_u32(event + FIELD_8, EVENT_TYPE);
        e.mem.set_u32(event + FIELD_C, 0);
        let has_listeners = e.mem.u16(instance + FIELD_24) != 0;
        if broken != 0 {
            e.mem.set_u32(
                event + FIELD_10,
                engine_core::x87::x87_quiet_bits(impulse.to_bits()),
            );
            let threshold = engine_core::x87::x87_quiet_bits(e.mem.u32(data + THRESHOLD));
            e.mem.set_u32(event + FIELD_14, threshold);
            if has_listeners {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d8_5fa0,
                    crate::havok::listeners::constraint_broken(e, crate::word_as(event))
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_0b40,
                crate::havok::listeners::world_constraint_broken(
                    e,
                    crate::word_as(world),
                    crate::word_as(event)
                )
            );
        } else {
            if has_listeners {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d8_6050,
                    crate::havok::listeners::constraint_repaired(e, crate::word_as(event))
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_0bf0,
                crate::havok::listeners::world_constraint_repaired(
                    e,
                    crate::word_as(world),
                    crate::word_as(event)
                )
            );
        }
    });
}

// Typed from 00d4f0f0
pub fn hkp_stiff_spring_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const STIFF_SPRING_VTABLE: u32 = 0x010d_0aac;
    const FIELD_10: u32 = 0x10;
    const VALUE: u16 = 3;
    const FIELD_40: u32 = 0x40;
    const VALUE_2: u16 = 6;
    const FIELD_44: u32 = 0x44;
    const COUNT: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const VALUE_3: u32 = 4;
    let object = this.addr();
    e.mem.set_u16(object + FIELD_6, 1);
    e.mem.set_u32(object + FIELD_8, 0);
    e.mem.set_u32(object, STIFF_SPRING_VTABLE);
    e.mem.set_u16(object + FIELD_10, VALUE);
    e.mem.set_u16(object + FIELD_40, VALUE_2);
    e.mem.set_f32(object + FIELD_44, 0.0f32);
    for lane in 0..COUNT {
        e.mem.set_u32((object + FIELD_20) + VALUE_3 * lane, 0);
    }
    this
}

// Typed from 00d50c90
pub fn hkp_generic_constraint_data(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x010d_0b9c;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const VALUE: u32 = 0x10;
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t + FIELD_8, 0);
    e.mem.set_u16(t + FIELD_C, 1);
    for array in [FIELD_28, FIELD_34, FIELD_40, FIELD_4C] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32((t + array) + FIELD_4, 0);
        e.mem.set_u32((t + array) + FIELD_8, RECORD);
    }
    for word in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24] {
        e.mem.set_u32(t + word, 0);
    }
    e.mem.set_u32(t + FIELD_1C, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(t + FIELD_C),
            crate::word_as(t)
        )
    );
    this
}

// Typed from 00d51060
pub fn hkpgenericconstraintdata_update_four_vector_build(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    const FRAME_BYTES: u32 = 0x20;
    const HALF: u32 = 0x0101_6248;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 5;
    const SHIFT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let data = data.addr();
    let m = component_next_operand(e, cursor.addr());
    let n = component_next_operand(e, cursor.addr());
    e.with_stack(FRAME_BYTES, |e, frame| {
        let block = frame.addr();
        super::allocator_tables::component_copy_float(e, HALF, block + FIELD_1C);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_fec0, crate::havok::object_dispatch_helpers::support_98_run_group_36_callback::run(e,crate::word_as(data.wrapping_add(m.wrapping_add(ARGUMENT) << SHIFT)),crate::word_as(data.wrapping_add(m.wrapping_add(ARGUMENT_2) << SHIFT)),crate::word_as(data.wrapping_add(n.wrapping_add(ARGUMENT) << SHIFT)),crate::word_as(data.wrapping_add(n.wrapping_add(ARGUMENT_2) << SHIFT)),crate::word_as(block),crate::word_as(block + FIELD_18)));
        let first = e.mem.u32(floats.addr());
        super::allocator_tables::component_copy_float(e, first, block + FIELD_10);
        e.mem.set_u32(floats.addr(), first.wrapping_add(STEP));
        super::allocator_tables::component_copy_float(
            e,
            first.wrapping_add(STEP_2),
            block + FIELD_14,
        );
        engine_core::typed_call!(crate::havok::FAMILY,0x00d6_cb30,crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::the_angular_record_scales_the_motor_terms(e,crate::word_as(block),crate::word_as(info),crate::word_as(extra)));
    });
    component_add_rows(e, data, 1);
}

// Typed from 00d51390
pub fn set_angular_friction_w(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    const FIELD_64: u32 = 0x64;
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT: u32 = 5;
    const SHIFT: u32 = 4;
    const STEP: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let data = data.addr();
    let table = e.mem.u32(info.addr() + FIELD_64);
    let index = component_next_operand(e, cursor.addr());
    e.with_stack(FRAME_BYTES, |e, frame| {
        let block = frame.addr();
        e.mem.set_u32(
            block,
            data.wrapping_add(index.wrapping_add(ARGUMENT) << SHIFT),
        );
        let first = e.mem.u32(floats.addr());
        e.mem.set_u32(floats.addr(), first.wrapping_add(STEP));
        super::allocator_tables::component_copy_float(e, first, block + FIELD_8);
        let rows = e.mem.u32(data + FIELD_B8);
        e.mem.set_u32(
            block + FIELD_4,
            table.wrapping_add(rows.wrapping_mul(STRIDE)),
        );
        e.mem.set_u32(block + FIELD_C, 1);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_efb0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_object::hk1d_angular_friction_build_jacobian(e,crate::word_as(block),crate::word_as(info),crate::word_as(extra)));
    });
    component_add_rows(e, data, 1);
}

// Typed from 00d51720
pub fn hkp_constraint_construction_kit_begin(e: &mut Engine, this: Ptr, data: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const FIELD_12: u32 = 0x12;
    const FIELD_13: u32 = 0x13;
    const FIELD_14: u32 = 0x14;
    const FIELD_15: u32 = 0x15;
    const FIELD_18: u32 = 0x18;
    const FIELD_19: u32 = 0x19;
    const FIELD_16: u32 = 0x16;
    const FIELD_17: u32 = 0x17;
    let scheme = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_04f0,
        crate::havok::fields::get_scheme(e, crate::word_as(data))
    )
    .addr();
    let at = this.addr();
    e.mem.set_u32(at + FIELD_4, scheme);
    e.mem.set_u32(at, data.addr());
    e.mem.set_u32(at + FIELD_8, 0);
    e.mem.set_u32(at + FIELD_C, 0);
    for offset in [
        FIELD_10, FIELD_11, FIELD_12, FIELD_13, FIELD_14, FIELD_15, FIELD_18, FIELD_19, FIELD_16,
        FIELD_17,
    ] {
        e.mem.set_u8(at + offset, 0);
    }
}

// Typed from 00d52fc0
pub fn hkp_hinge_limits_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const HINGE_LIMITS_VTABLE: u32 = 0x010d_0be4;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u16 = 4;
    const FIELD_82: u32 = 0x82;
    const FIELD_80: u32 = 0x80;
    const VALUE_2: u16 = 0xe;
    const FIELD_90: u32 = 0x90;
    const VALUE_3: u16 = 0xc;
    const COUNT: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const VALUE_4: u32 = 4;
    const FIELD_34: u32 = 0x34;
    const FIELD_48: u32 = 0x48;
    const FIELD_50: u32 = 0x50;
    const FIELD_64: u32 = 0x64;
    const FIELD_78: u32 = 0x78;
    const FIELD_92: u32 = 0x92;
    const MIN_ANGLE_LIMIT: u32 = 0x0106_b648;
    const FIELD_83: u32 = 0x83;
    const FIELD_84: u32 = 0x84;
    const MAX_ANGLE_LIMIT: u32 = 0x0102_b3c8;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    let me = this.addr();
    e.mem.set_u32(me, HINGE_LIMITS_VTABLE);
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u16(me + FIELD_10, VALUE);
    e.mem.set_u8(me + FIELD_82, 1);
    e.mem.set_u16(me + FIELD_80, VALUE_2);
    e.mem.set_u16(me + FIELD_90, VALUE_3);
    for word in 0..COUNT {
        e.mem.set_u32((me + FIELD_20) + VALUE_4 * word, 0);
    }
    let one = 1.0f32.to_bits();
    for offset in [FIELD_20, FIELD_34, FIELD_48, FIELD_50, FIELD_64, FIELD_78] {
        e.mem.set_u32(me + offset, one);
    }
    e.mem.set_u8(me + FIELD_92, 0);
    let low = engine_core::x87::x87_quiet_bits(e.mem.u32(MIN_ANGLE_LIMIT));
    e.mem.set_u8(me + FIELD_83, 0);
    e.mem.set_u32(me + FIELD_84, low);
    let high = engine_core::x87::x87_quiet_bits(e.mem.u32(MAX_ANGLE_LIMIT));
    e.mem.set_u32(me + FIELD_88, high);
    e.mem.set_u32(me + FIELD_8C, one);
    this
}

// Typed from 00d54350
pub fn query_obb_2(e: &mut Engine, this: Ptr, a1: u32, a2: u32, a3: f32, a4: u32) {
    const M_CODE: u32 = 0x14;
    const FRAME_BYTES: u32 = 0x40;
    let code = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CODE).addr()));
    e.with_stack(FRAME_BYTES, |e, machine| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_1bf0, crate::havok::mopp_compilation::hkpmoppobbvirtualmachine_link::hkp_mopp_obb_virtual_machine_query_obb(e,crate::word_as(machine),crate::word_as(code),crate::word_as(a1),crate::word_as(a2),crate::word_as(engine_core::x87::x87_quiet(a3).to_bits()),crate::word_as(a4)));
    });
}

// Typed from 00d54490
pub fn hkpmoppbvtreeshape_construct(e: &mut Engine, this: Ptr, shape_type: u32, code: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
    const FIELD_14: u32 = 0x14;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    let me = this.addr();
    let c = code.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_C, shape_type);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u8(me + FIELD_10, 0);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.mem.set_u32(me + FIELD_14, c);
    e.call(0x00c9_0510, &args![code]);
    for word in 0..COUNT {
        let value = e.mem.u32((c + FIELD_10) + VALUE * word);
        e.mem.set_u32((me + FIELD_20) + VALUE * word, value);
    }
    let first = e.mem.u32(c + FIELD_20);
    e.mem.set_u32(me + FIELD_18, first);
    let second = e.mem.u32(c + FIELD_24);
    e.mem.set_u32(me + FIELD_1C, second);
    this
}

// Typed from 00d554c0
pub fn initialize_count_2(e: &mut Engine, this: Ptr, source: Ptr) {
    const COUNT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_80: u32 = 0x80;
    for lane in 0..COUNT {
        let bits = e.mem.u32(source.addr() + lane * STRIDE);
        e.mem
            .set_u32((this.addr() + FIELD_80) + lane * STRIDE, bits);
    }
}

// Typed from 00d56800
pub fn hkpextendedmeshshape_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const STRIDE: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const MASK: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let me = this.addr();
    let allocator = super::components::component_allocator(e);
    let size = e.mem.i32(me + FIELD_18);
    let data = e.mem.u32(me + FIELD_14);
    for index in 0..u32::from_ne_bytes(size.max(0).to_ne_bytes()) {
        let slot = data.wrapping_add(index.wrapping_mul(STRIDE));
        let shape = e.mem.u32(slot);
        if shape != 0 {
            e.call(0x00c9_05b0, &args![shape]);
        }
        e.mem.set_u32(slot, 0);
    }
    let capacity = e.mem.u32(me + FIELD_1C);
    e.mem.set_u32(me + FIELD_18, 0);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(me + FIELD_14);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK_2).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(me + FIELD_1C, RECORD);
    e.mem.set_u32(me + FIELD_14, 0);
}

// Typed from 00d57090
pub fn hkpextendedmeshshape_initialize_count(e: &mut Engine, dest: u32, source: u32) {
    const COUNT: u32 = 0x18;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(source.wrapping_add(VALUE * word));
        e.mem.set_u32(dest.wrapping_add(VALUE * word), value);
    }
}

// Typed from 00d570d0
pub fn hkpextendedmeshshape_initialize_count_2(e: &mut Engine, dest: u32, source: u32) {
    const COUNT: u32 = 0x10;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(source.wrapping_add(VALUE * word));
        e.mem.set_u32(dest.wrapping_add(VALUE * word), value);
    }
}

// Typed from 00d5a5e0
pub fn hk_geometry_utility_create_convex_geometry(e: &mut Engine, vertices: u32, geometry: u32) {
    const FRAME_BYTES: u32 = 0x14;
    const FRAME_BYTES_2: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, hull| {
        e.with_stack(FRAME_BYTES_2, |e, config| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6ca0,
                crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_4d40,
                crate::havok::components::hkgp_convex_hull_build_config_build_config(
                    e,
                    crate::word_as(config)
                )
            );
            e.mem.set_u8(config.addr(), 1);
            let built = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_7200,
                crate::havok::convex_hulls::build_from_strided_points(
                    e,
                    crate::word_as(hull),
                    crate::word_as(vertices),
                    crate::word_as(config)
                )
            );
            if built != (-1) {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d7_6410,
                    crate::havok::convex_hulls::generate_geometry(
                        e,
                        crate::word_as(hull),
                        crate::word_as(0u32),
                        crate::word_as(geometry)
                    )
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6940,
                crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
            );
        });
    });
}

// Typed from 00d5d800
pub fn hkp_convex_transform_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    const M_CHILD_SHAPE: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x40;
    const TRANSFORM: u32 = 0x20;
    const SLOT: u32 = 0x1c;
    let child = e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr());
    e.with_stack(FRAME_BYTES, |e, combined| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(combined),
                crate::word_as(transform),
                crate::word_as(this.addr() + TRANSFORM)
            )
        );
        e.vcall(
            child,
            SLOT,
            &args![combined, engine_core::x87::x87_quiet(tolerance), out],
        );
    });
}

// Typed from 00d5e900
pub fn hk_solver_allocator_hk_solver_allocator(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x010d_1110;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x8000_0020;
    const FIELD_124: u32 = 0x124;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for offset in [FIELD_4, FIELD_8, FIELD_C, FIELD_10, FIELD_14] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_18, base + FIELD_24);
    e.mem.set_u32(base + FIELD_1C, 0);
    e.mem.set_u32(base + FIELD_20, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            crate::word_as(base + FIELD_124),
            0u32
        )
    );
    this
}

// Typed from 00d5f0a0
pub fn hk_leak_detect_allocator_checked_alloc(
    e: &mut Engine,
    this: Ptr,
    is_buffer: u32,
    size: u32,
) -> u32 {
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 0x2c;
    const FIELD_44: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 0x80;
    const ARGUMENT: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const FIELD_40: u32 = 0x40;
    const FIELD_34: u32 = 0x34;
    let base = this.addr();
    let section = base + FIELD_18;
    e.call(0x00fd_f05c, &args![section]);
    let child = e.mem.u32(base + FIELD_30);
    let block = e.vcall(child, SLOT, &args![size]).u32();
    let child = e.mem.u32(base + FIELD_30);
    let allocated = e.vcall(child, SLOT_2, &args![block, size]).u32();
    let total = e.mem.u32(base + FIELD_44).wrapping_add(allocated);
    e.mem.set_u32(base + FIELD_44, total);
    let flag = u32::from(is_buffer != 0);
    let tracer = e.mem.u32(base + FIELD_4);
    let entry = if tracer == 0 {
        0u32
    } else {
        e.with_stack(FRAME_BYTES, |e, stack| {
            let words = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00da_2b20,
                crate::havok::callbacks::hk_stack_tracer_get_stack_trace(
                    e,
                    crate::word_as(tracer),
                    crate::word_as(stack),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x00da_2bd0, crate::havok::serialization_and_statistics::hkstacktracer_geometry::hk_stack_tracer_call_tree_insert_call_stack(e,crate::word_as(base + FIELD_8),crate::word_as(stack),crate::word_as(words)); registers base + FIELD_8, stack, words)
                .u32()
        })
    };
    let map = e.mem.u32(base + FIELD_40);
    let word = e.mem.u32(base + FIELD_34);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_f480, crate::havok::array_growth_helpers::support_94_inserts_overwrites_and_probes_sdk::inserts_overwrites_and_probes(e,crate::word_as(map),crate::word_as(word),crate::word_as(block),crate::word_as(entry),crate::word_as(size),crate::word_as(flag)));
    e.call(0x00fd_f100, &args![section]);
    block
}

// Typed from 00d5f850
pub fn hk_free_list_allocator_reset_peak_memory_statistics(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x18;
    const SLOT: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, stats| {
        e.vcall(base, SLOT, &args![stats]);
        let used = e.mem.u32(stats.addr() + FIELD_4);
        e.mem.set_u32(base + FIELD_20, used);
    });
}

// Typed from 00d5f970
pub fn hk_free_list_allocator_block_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.vcall(this.addr(), SLOT, &args![slot]).u32()
    })
}

// Typed from 00d611e0
pub fn hk_process_is_ok(e: &mut Engine, this: u32) -> bool {
    const FIELD_C: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    const FIELD_3: u32 = 3;
    let archive = e.mem.u32(this + FIELD_C);
    if archive == 0 {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let ok_at = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_07e0,
            crate::havok::methods::hk_oarchive_is_ok(
                e,
                crate::word_as(archive),
                crate::word_as(frame.addr() + FIELD_3)
            )
        );
        e.mem.u8(ok_at) != 0
    })
}

// Typed from 00d635e0
pub fn hkp_vehicle_instance_update_class_derives(e: &mut Engine, this: Ptr, entity: u32) {
    const TYPE_REGISTRY: u32 = 0x0126_8b08;
    const SLOT: u32 = 0x10;
    const VEHICLE_CLASS_NAME: u32 = 0x010d_17d0;
    const SLOT_2: u32 = 0x14;
    const FRAME_BYTES: u32 = 4;
    const STEP: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let registry = e.mem.u32(TYPE_REGISTRY);
    let by_name = e.vcall(registry, SLOT, &args![]).u32();
    let vehicle_class = e.vcall(by_name, SLOT, &args![VEHICLE_CLASS_NAME]).u32();
    let by_object = e.vcall(registry, SLOT_2, &args![]).u32();
    let entity_class = e.vcall(by_object, SLOT, &args![entity]).u32();
    if (vehicle_class == 0) || (entity_class == 0) {
        return;
    }
    let derived = e.with_stack(FRAME_BYTES, |e, slot| {
        let result = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d80,
            crate::havok::collision_agents::hkclass_update_str_cmp(
                e,
                crate::word_as(vehicle_class),
                crate::word_as(slot),
                crate::word_as(entity_class)
            )
        );
        e.mem.u8(result)
    });
    if derived == 0 {
        return;
    }
    e.call(0x00c9_0510, &args![entity]);
    let array = this.addr().wrapping_add(STEP);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array.wrapping_add(STEP)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(STEP_2)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array.wrapping_add(STEP_2));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), entity);
    e.mem
        .set_u32(array.wrapping_add(STEP_2), size.wrapping_add(1));
}

// Typed from 00d648c0
pub fn hkp_world_viewer_base_destruct(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x34;
    const SWEPT_VTABLE_VIEWER: u32 = 0x010d_1918;
    const STEP_2: u32 = 8;
    const SWEPT_VTABLE_PROCESS: u32 = 0x010d_18f8;
    const STEP_3: u32 = 0x20;
    const SWEPT_VTABLE_FILTER: u32 = 0x010d_18e8;
    const STEP_4: u32 = 0x28;
    const SWEPT_VTABLE_ENTITY_LISTENER: u32 = 0x010d_18cc;
    const STEP_5: u32 = 0x2c;
    const SWEPT_VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_18bc;
    const STEP_6: u32 = 0x10;
    const STEP_7: u32 = 0x38;
    const STEP_8: u32 = 0x30;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
    const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
    let at = this.addr();
    let mut index = e.mem.u32(at.wrapping_add(STEP)).wrapping_sub(1);
    e.mem.set_u32(at, SWEPT_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(STEP_2), SWEPT_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(STEP_3), SWEPT_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(STEP_4), SWEPT_VTABLE_ENTITY_LISTENER);
    e.mem.set_u32(
        at.wrapping_add(STEP_5),
        SWEPT_VTABLE_POST_SIMULATION_LISTENER,
    );
    while (i32::from_ne_bytes(index.to_ne_bytes())) >= 0 {
        e.inline_helper().call(
            0x00d6_4800,
            &args![this, i32::from_ne_bytes(index.to_ne_bytes())],
        );
        index = index.wrapping_sub(1);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP_6));
    let capacity = e.mem.u32(at.wrapping_add(STEP_7));
    e.mem.set_u32(at.wrapping_add(STEP), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(at.wrapping_add(STEP_8));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(STEP_8), 0);
    e.mem.set_u32(at.wrapping_add(STEP_7), RECORD);
    e.mem.set_u32(
        at.wrapping_add(STEP_5),
        POST_SIMULATION_LISTENER_BASE_VTABLE,
    );
    e.mem
        .set_u32(at.wrapping_add(STEP_4), ENTITY_LISTENER_BASE_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_cc60, crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this)); registers this).u32()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d1_a300, initialize_stride(Ptr, i32)),
        entry!(0x00d1_bb40, get_stride(Ptr, u16) -> Ptr),
        entry!(
            0x00d1_e190,
            hkp_fixed_rigid_motion_get_position_and_velocities(Ptr, Ptr)
        ),
        entry!(0x00d1_e690, hkpboxmotion_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d1_f1e0, hkp_shape_container_get_num_child_shapes(Ptr) -> i32),
        entry!(
            0x00d1_f6f0,
            hkp_simple_shape_phantom_ensure_deterministic_order(Ptr)
        ),
        entry!(0x00d1_f9f0, hkadetectragdollpenetration_construct(Ptr) -> Ptr),
        entry!(0x00d1_ff10, hkp_triangle_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00d2_6080, hk_sampled_height_field_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d2_68f0, query_obb(Ptr, Ptr, Ptr, f32, Ptr)),
        entry!(0x00d2_7210, hk_buffered_stream_writer_flush_buffer(Ptr) -> u32),
        entry!(0x00d2_7260, hk_buffered_stream_writer_write(Ptr, u32, u32) -> u32),
        entry!(0x00d2_7300, hk_buffered_stream_writer_is_ok(Ptr, u32) -> u32),
        entry!(0x00d2_7340, hk_buffered_stream_writer_seek_tell_supported(Ptr, u32) -> u32),
        entry!(0x00d2_ab90, hkp_multi_sphere_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d2_ba00, hk_buffered_stream_reader_read(Ptr, u32, u32) -> u32),
        entry!(0x00d2_ba80, hk_buffered_stream_reader_skip(Ptr, u32) -> u32),
        entry!(0x00d2_be50, hkstdiostreamwriter_update_crt_fclose(Ptr)),
        entry!(0x00d2_bf30, hkstdiostreamwriter_construct(Ptr, i32) -> Ptr),
        entry!(0x00d2_bf70, hkstdiostreamwriter_construct_2(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_c350, hk_thread_memory_get_cached_size_unchecked(Ptr) -> i32),
        entry!(0x00d2_c910, hk_liquid_action_hk_liquid_action(u32, u32, u32) -> u32),
        entry!(0x00d2_cc70, hk_mem_util_mem_move(u32, u32, u32)),
        entry!(0x00d2_cca0, init_mt_system_update_in_order(Ptr)),
        entry!(0x00d2_d3e0, update_slot(u32, u32, u32, Ptr, u32, u32, u32) -> u32),
        entry!(0x00d2_def0, hkpbvtreestreamagent_construct(Ptr, u32, u32, Ptr, u32) -> Ptr),
        entry!(
            0x00d2_f3f0,
            hkpmoppagent_install_table_and_call(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_1730,
            install_table_and_call_4(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00d3_2ca0, hkpconvexlistagent3_update_predicate_sep_normal(u32, u32, Ptr, Ptr) -> u32),
        entry!(0x00d3_31a0, register_convex_list_agent(Ptr)),
        entry!(
            0x00d3_38e0,
            hkp_convex_list_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(0x00d3_3940, hkp_convex_list_agent_ctor(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00d3_4790,
            hkpconvexlistagent_install_table_and_call(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_47d0,
            hkpconvexlistagent_install_table_and_call_2(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_4930,
            hkpconvexlistagent_install_table_and_call_3(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_4970,
            hkpconvexlistagent_install_table_and_call_4(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_4ac0,
            hkp_symmetric_agent_linear_cast_convex_list_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_4b00,
            hkp_symmetric_agent_linear_cast_convex_list_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00d3_67d0, update_frame_bytes_2(Ptr)),
        entry!(
            0x00d3_68c0,
            hkp_list_agent_update_shape_collection_filter(Ptr, u32, Ptr, u32, u32)
        ),
        entry!(0x00d3_6c60, hkplistagent_update_register_agent(Ptr)),
        entry!(
            0x00d3_6ce0,
            hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00d3_6d20,
            hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(0x00d3_6fc0, hkp_multi_ray_convex_agent_cleanup(Ptr, u32)),
        entry!(
            0x00d3_7860,
            hkpmultirayconvexagent_install_table_and_call(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_78a0,
            hkpmultirayconvexagent_install_table_and_call_2(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_7b90,
            hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points(
                u32, Ptr, Ptr, u32, u32
            )
        ),
        entry!(
            0x00d3_7bd0,
            hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations(
                u32, Ptr, Ptr, u32, u32
            )
        ),
        entry!(0x00d3_7da0, install_table_and_call_5(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_7e60, hkpmultispheretriangleagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_9030, get_count(u32, u32, u32) -> u32),
        entry!(0x00d3_9060, get_count_2(u32, u32, u32) -> u32),
        entry!(0x00d3_90e0, get_count_3(u32, u32, u32, u32) -> u32),
        entry!(
            0x00d3_cf80,
            hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations(
                u32, u32, u32, u32, u32
            )
        ),
        entry!(0x00d3_cfc0, hkpsphereboxagent_destruct(u32, u32, u32, u32)),
        entry!(
            0x00d3_d000,
            hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points(
                u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00d3_d040,
            hkpsphereboxagent_install_table_and_call(u32, u32, u32, u32)
        ),
        entry!(0x00d3_fd00, update_frame_bytes_3(Ptr)),
        entry!(0x00d4_0130, update_frame_bytes_4(Ptr)),
        entry!(0x00d4_0910, update_frame_bytes_5(Ptr)),
        entry!(0x00d4_09d0, update_count(u32, u32)),
        entry!(0x00d4_1f00, update_frame_bytes_6(Ptr, u32, u32)),
        entry!(0x00d4_1fd0, update(Ptr)),
        entry!(0x00d4_2960, update_in_order(Ptr)),
        entry!(
            0x00d4_2cf0,
            hkp_transform_agent_linear_cast(Ptr, Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_5350,
            hkp_bv_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(0x00d4_6710, memory_track_stream_reader_read(Ptr, u32, i32) -> i32),
        entry!(0x00d4_6d80, hkclass_update_str_cmp(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d4_7690, hk_class_get_signature(Ptr, u32) -> u32),
        entry!(0x00d4_8680, load_stream_into_buffer(u32, u32)),
        entry!(0x00d4_8a90, load_binary_tagfile_into_world(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_9310, hk_serialize_util_detect_format_ov2(u32, u32) -> u32),
        entry!(0x00d4_aef0, hkpstorageextendedmeshshape_construct(Ptr) -> Ptr),
        entry!(0x00d4_bbb0, hk_array_construct_2(Ptr) -> Ptr),
        entry!(
            0x00d4_c2d0,
            hkpphysicsdata_install_table_and_call(Ptr, u32, u8)
        ),
        entry!(
            0x00d4_e020,
            hkpbreakableconstraintdata_update_instance_broken(Ptr, Ptr, u8, f32)
        ),
        entry!(0x00d4_f0f0, hkp_stiff_spring_constraint_data_construct(Ptr) -> Ptr),
        entry!(0x00d5_0c90, hkp_generic_constraint_data(Ptr) -> Ptr),
        entry!(
            0x00d5_1060,
            hkpgenericconstraintdata_update_four_vector_build(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_1390,
            set_angular_friction_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00d5_1720, hkp_constraint_construction_kit_begin(Ptr, Ptr)),
        entry!(0x00d5_2fc0, hkp_hinge_limits_data_construct(Ptr) -> Ptr),
        entry!(0x00d5_4350, query_obb_2(Ptr, u32, u32, f32, u32)),
        entry!(0x00d5_4490, hkpmoppbvtreeshape_construct(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d5_54c0, initialize_count_2(Ptr, Ptr)),
        entry!(0x00d5_6800, hkpextendedmeshshape_destruct(Ptr)),
        entry!(0x00d5_7090, hkpextendedmeshshape_initialize_count(u32, u32)),
        entry!(
            0x00d5_70d0,
            hkpextendedmeshshape_initialize_count_2(u32, u32)
        ),
        entry!(
            0x00d5_a5e0,
            hk_geometry_utility_create_convex_geometry(u32, u32)
        ),
        entry!(
            0x00d5_d800,
            hkp_convex_transform_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)
        ),
        entry!(0x00d5_e900, hk_solver_allocator_hk_solver_allocator(Ptr) -> Ptr),
        entry!(0x00d5_f0a0, hk_leak_detect_allocator_checked_alloc(Ptr, u32, u32) -> u32),
        entry!(
            0x00d5_f850,
            hk_free_list_allocator_reset_peak_memory_statistics(Ptr)
        ),
        entry!(0x00d5_f970, hk_free_list_allocator_block_alloc(Ptr, u32) -> u32),
        entry!(0x00d6_11e0, hk_process_is_ok(u32) -> bool),
        entry!(
            0x00d6_35e0,
            hkp_vehicle_instance_update_class_derives(Ptr, u32)
        ),
        entry!(0x00d6_48c0, hkp_world_viewer_base_destruct(Ptr) -> u32),
    ]
}
