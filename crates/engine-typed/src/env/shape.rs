//! Shape container iteration and construction of arrow contact transforms.
use engine_core::prelude::*;

fn container(e: &mut Engine, shape: Ptr) -> u32 {
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, shape)
    );
    object.wrapping_add(0x10)
}

// Typed from 0062b480
pub fn first_key(e: &mut Engine, shape: Ptr) -> u32 {
    let keys = container(e, shape);
    e.vcall(keys, 8, &args![]).u32()
}

// Typed from 0062b4b0
pub fn next_key(e: &mut Engine, shape: Ptr, key: u32) -> u32 {
    let keys = container(e, shape);
    e.vcall(keys, 12, &args![key]).u32()
}

// Typed from 0062aad0
pub fn default_rotation(_e: &mut Engine) -> u32 {
    0x0126_83b0
}

// Typed from 0062aae0
pub fn build_transform(e: &mut Engine, transform: Ptr, rotation: Ptr, translation: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_df00,
        crate::cell_refs::lifecycle::tesobjectrefr_query(e, transform)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, transform.byte_add(0x30), translation)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, transform, rotation)
    );
    transform
}

// Typed from 0062a670
pub fn arrow_target(e: &mut Engine, element: Ptr) -> u32 {
    let slot = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, element.addr().wrapping_add(0x88))
    );
    e.mem.u32(slot)
}

// Typed from 0062be70
pub fn inner_shape(e: &mut Engine, object: Ptr) -> u32 {
    typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, object.addr() + 0x30)
    )
}

// Typed from 0062e910
pub fn wind_random(e: &mut Engine, _listener: Ptr, limit: f32) -> f32 {
    // The x87 load quiets signaling NaNs before FCHS flips the lower bound's sign.
    let upper = f32::from_bits(engine_core::x87::x87_quiet_bits(limit.to_bits()));
    typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, -upper, upper)
    )
}

// Typed from 0062b4e0
pub fn collidable_reference(e: &mut Engine, collidable: Ptr) -> Ptr {
    if collidable.is_null() {
        return Ptr::new(0);
    }
    let node = typed_call!(
        crate::havok::FAMILY,
        0x00c7_fa90,
        crate::havok::world::scene_object_of(e, collidable)
    );
    if node == 0 {
        return Ptr::new(0);
    }
    Ptr::new(typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, node)
    ))
}

// Typed from 0062ab20
pub fn dynamic_mass(e: &mut Engine, body: Ptr) -> f64 {
    let motion = typed_call!(
        crate::scripts::FAMILY,
        0x005d_3d10,
        crate::scripts::commands::fn_005d3d10(e, body.addr())
    );
    let mass = if motion == 0 {
        f64::from(typed_call!(
            crate::forms::FAMILY,
            0x004b_5400,
            crate::forms::methods::globalfunc_query_body_of_object(e, body)
        ))
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_6430,
            crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(
                e,
                crate::word_as(motion)
            )
        ))
        .f64()
    };
    x87_load32(x87_store32(mass))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_ab20, dynamic_mass(Ptr) -> f64),
        entry!(0x0062_b4e0, collidable_reference(Ptr) -> Ptr),
        entry!(0x0062_a670, arrow_target(Ptr) -> u32),
        entry!(0x0062_be70, inner_shape(Ptr) -> u32),
        entry!(0x0062_e910, wind_random(Ptr, f32) -> f32),
        entry!(0x0062_aad0, default_rotation() -> u32),
        entry!(0x0062_aae0, build_transform(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0062_b480, first_key(Ptr) -> u32),
        entry!(0x0062_b4b0, next_key(Ptr, u32) -> u32),
    ]
}
