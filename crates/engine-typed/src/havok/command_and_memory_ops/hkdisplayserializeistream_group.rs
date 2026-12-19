use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}

fn allocate_object(e: &mut Engine, size: u16) -> u32 {
    let object = allocate(e, u32::from(size));
    e.mem.set_u16(object + 4, size);
    object
}

fn finish_with_transform(e: &mut Engine, out: Ptr, shape: u32, transform: u32) {
    e.mem.set_u32(out.addr(), shape);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_cd60,
        crate::havok::character_controller::fn_00c6cd60(
            e,
            crate::word_as(shape + 0x10),
            crate::word_as(transform)
        )
    );
}

fn quiet_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

fn read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(this.cast::<()>()),crate::word_as(buffer),crate::word_as(size),crate::word_as(count as i32)));
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00ddada0
pub fn hk_display_serialize_i_stream_read_display_geometry(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0xb0, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        read(e, this, b + 0x17, 1, 1);
        let kind = i32::from(e.mem.i8(b + 0x17)).wrapping_sub(1) as u32;
        let transform = b + 0x50;
        match kind {
            5 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                let geometry = allocate(e, 0x18);
                let geometry = if geometry != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_e5e0, crate::havok::convex_vertices_shape::fn_00cce5e0(e,crate::word_as(geometry)); registers geometry).u32()
                } else {
                    0
                };
                typed_call!(FAMILY,0x00dd_acd0, crate::havok::command_and_memory_ops::hkdisplayserializeistream_service::hk_display_serialize_i_stream_read_geometry(e, this, Ptr::new(geometry)));
                let shape = allocate_object(e, 0x60);
                let shape = typed_call!(FAMILY,0x00de_1d20, crate::havok::command_and_memory_ops::hkdisplayconvex_group::hk_display_convex_constructor(e, Ptr::new(shape), Ptr::new(geometry))).addr();
                finish_with_transform(e, out, shape, transform);
            }
            0 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0xc, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let radius = quiet_float(e, b + 0xc);
                let vector = load_vec(e, b + 0x20);
                store_vec(e, b + 0x30, vector);
                e.mem.set_f32(b + 0x3c, radius);
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0xc, 4, 1);
                let shape = allocate_object(e, 0x80);
                let (second, first) = (e.mem.u32(b + 0xc), e.mem.u32(b + 0x10));
                let shape = typed_call!(FAMILY,0x00e0_af50, crate::havok::command_and_memory_ops::hkdisplaysphere_object::hk_display_sphere_constructor(e, Ptr::new(shape), Ptr::new(b + 0x30), first, second)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            1 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let shape = allocate_object(e, 0x70);
                let shape = typed_call!(FAMILY,0x00de_1f50, crate::havok::command_and_memory_ops::hkdisplaybox_sdk::hk_display_box_construct(e, Ptr::new(shape), Ptr::new(b + 0x20))).addr();
                finish_with_transform(e, out, shape, transform);
            }
            2 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let shape = allocate_object(e, 0x80);
                let shape = typed_call!(FAMILY,0x00de_1190, crate::havok::command_and_memory_ops::hkdisplayaabb_sdk::construct_with_extents_copies_them_word_by_word(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20))).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            3 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0x90);
                let (angle, scale) = (quiet_float(e, b + 0xc), quiet_float(e, b + 0x10));
                let sides = e.mem.u32(b + 0x18);
                let shape = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_53b0, crate::havok::display_construction_helpers::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(e,crate::word_as(Ptr::<()>::new(shape)),crate::word_as(angle),crate::word_as(scale),crate::word_as(sides),crate::word_as(Ptr::<()>::new(b + 0x30)),crate::word_as(Ptr::<()>::new(b + 0x20))); registers Ptr::<()>::new(shape), angle, scale, sides, Ptr::<()>::new(b + 0x30), Ptr::<()>::new(b + 0x20)).ptr::<()>().addr();
                e.mem.set_u32(out.addr(), shape);
            }
            4 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x40)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x1c, 4, 1);
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0xa0);
                let words = (
                    quiet_float(e, b + 0x1c),
                    quiet_float(e, b + 0xc),
                    quiet_float(e, b + 0x10),
                    e.mem.u32(b + 0x18),
                );
                let shape = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_49b0, crate::havok::display_construction_helpers::support_101_the_setter_copies_the_vectors_and_the_parameters_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(e,crate::word_as(Ptr::<()>::new(shape)),crate::word_as(Ptr::<()>::new(b + 0x40)),crate::word_as(Ptr::<()>::new(b + 0x30)),crate::word_as(Ptr::<()>::new(b + 0x20)),crate::word_as(words.0),crate::word_as(words.1),crate::word_as(words.2),crate::word_as(words.3)); registers Ptr::<()>::new(shape), Ptr::<()>::new(b + 0x40), Ptr::<()>::new(b + 0x30), Ptr::<()>::new(b + 0x20), words.0, words.1, words.2, words.3).ptr::<()>().addr();
                e.mem.set_u32(out.addr(), shape);
            }
            6 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x90)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                read(e, this, b + 0x1c, 4, 1);
                let value = quiet_float(e, b + 0x1c);
                e.mem.set_f32(b + 0x1c, value);
                store_vec(e, b + 0x40, [value; 4]);
                let shape = allocate_object(e, 0xa0);
                let shape = typed_call!(FAMILY,0x00de_4f20, crate::havok::command_and_memory_ops::hkdisplayplane_vector::builds_the_header_and_copies_the_vectors(e, Ptr::new(shape), Ptr::new(b + 0x90), Ptr::new(b + 0x30), Ptr::new(b + 0x20), Ptr::new(b + 0x40))).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            7 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0x18, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x10, 4, 1);
                let shape = allocate_object(e, 0x90);
                let radius = quiet_float(e, b + 0x18);
                let (first, second) = (e.mem.u32(b + 0xc), e.mem.u32(b + 0x10));
                let shape = typed_call!(FAMILY,0x00d2_2dc0, crate::havok::command_and_memory_ops::hkdisplaycapsule_sdk::hk_display_capsule_construct(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20), radius, first, second)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            8 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0xc, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0x90);
                let radius = quiet_float(e, b + 0xc);
                let (first, second) = (e.mem.u32(b + 0x10), e.mem.u32(b + 0x18));
                let shape = typed_call!(FAMILY,0x00d5_8510, crate::havok::command_and_memory_ops::hkdisplaycylinder_vector::hk_display_cylinder_constructor(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20), radius, first as i32, second as i32)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            _ => {}
        }
    });
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
