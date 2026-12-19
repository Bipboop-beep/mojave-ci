use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;


const HALF_F32: u32 = 0x0101_6248;

// Typed from 00de7580
pub fn hkp_stiff_spring_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    display_handler: Ptr,
    id: u32,
    tag: u32,
) {
    let base = this.addr();
    let display = display_handler.addr();
    let data = e.mem.u32(constraint.addr() + 0xc);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::fields::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(base + 0xc0),
            Ptr::new(display)
        )
    );
    e.with_stack(0x90, |e, frame| {
        let transform_a = frame.addr();
        let transform_b = frame.addr() + 0x40;
        let stop_point = frame.addr() + 0x80;
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::constraint_tools::hkpconstraintdrawer_sdk::update_common_parameters(
                e,
                Ptr::new(base),
                constraint,
                Ptr::new(transform_a),
                Ptr::new(transform_b)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x50),
                Ptr::new(transform_a),
                Ptr::new(data + 0x30)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x40),
                Ptr::new(transform_b),
                Ptr::new(data + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::allocator_tables::draw_pivots(e, Ptr::new(base), id, tag)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_4530,
            crate::havok::constraint_tools::hkpconstraintdrawer_link::draw_body_frames(
                e,
                crate::word_as(base),
                crate::word_as(id),
                crate::word_as(tag)
            )
        );
        let length = x87_quiet(e.mem.f32(data + 0x44));
        let start = load_vec(e, base + 0x40);
        let end = load_vec(e, base + 0x50);
        let delta = zip_with(end, start, |end, start| end - start);
        let squares = delta.map(|lane| lane * lane);
        let inverse = inverse_length(e, sum3(squares));
        let direction = delta.map(|lane| inverse * lane);
        let stop = zip_with(direction, start, |direction, start| {
            length * direction + start
        });
        let vtable = e.mem.u32(display);
        let half = x87_quiet(e.global::<f32>(HALF_F32));
        let color = engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_bb30, crate::havok::command_and_memory_ops::hkcolor_service::hk_color_rgb_from_floats(e,crate::word_as(0.0f32),crate::word_as(half),crate::word_as(1.0f32),crate::word_as(1.0f32)); registers 0.0f32, half, 1.0f32, 1.0f32)
            .u32();
        store_vec(e, stop_point, stop);
        let draw_line = e.mem.u32(vtable + 0x24);
        let line = args![display, base + 0x40, stop_point, color, id, tag];
        e.call(draw_line, &line);
        e.vcall(
            display,
            0x24,
            &args![stop_point, base + 0x50, 0xffff_0000u32, id, tag],
        );
    });
}

type Vec4 = [f32; 4];

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
