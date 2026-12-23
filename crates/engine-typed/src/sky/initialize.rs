//! Sky component replacement and scene attachment.
use super::{
    clouds, moon, pointer_get, pointer_set, precipitation, run_006368f0, run_0063fb70, state, sun,
    FAMILY,
};
use crate::{animation, cell_refs, crt, dispatch, forms, game_update, multibound, scene};
use engine_core::prelude::*;

fn node_storage(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, size)
    ))
}
fn replace_root(e: &mut Engine, slot: u32, requested: u32) {
    if typed_call!(
        forms::FAMILY,
        0x0052_aa80,
        forms::fallout_shared::word_differs(e, slot, 0)
    ) {
        if state::root_scene(e, slot) != 0 {
            let parent = state::root_scene(e, slot);
            let old = pointer_get(e, slot);
            e.vcall(parent, 0xe8, &args![old]);
        }
        pointer_set(e, slot, 0);
    }
    if requested != 0 {
        pointer_set(e, slot, requested);
    } else {
        let storage = node_storage(e, 0xb4);
        let node = if storage.is_null() {
            0
        } else {
            typed_call!(
                multibound::FAMILY,
                0x00c4_6970,
                multibound::node::construct(e, storage)
            )
            .addr()
        };
        pointer_set(e, slot, node);
        let current = pointer_get(e, slot);
        typed_call!(
            cell_refs::FAMILY,
            0x0054_68d0,
            cell_refs::fields::tesobjectcell_write_u32_at_b0(e, Ptr::new(current), 1)
        );
        let current = pointer_get(e, slot);
        typed_call!(
            animation::FAMILY,
            0x0049_02f0,
            animation::anim_object::node_set_flag(e, Ptr::new(current), 1)
        );
    }
    let current = pointer_get(e, slot);
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, Ptr::new(current), Ptr::new(0x011f_426c))
    );
}

fn attach_moons(e: &mut Engine, sky: u32) {
    let storage = node_storage(e, 0xac);
    let node = if storage.is_null() {
        0
    } else {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, storage, 0)
        )
        .addr()
    };
    pointer_set(e, sky + 8, node);
    let root = pointer_get(e, sky + 4);
    let moons = pointer_get(e, sky + 8);
    e.vcall(root, 0xdc, &args![moons, 1u32]);
}

fn attach_alpha(e: &mut Engine, sky: u32) {
    e.with_stack(4, |e, temp| {
        let storage = node_storage(e, 0x1c);
        let property = if storage.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                cell_refs::FAMILY,
                0x0043_91c0,
                cell_refs::operations::ni_alpha_property_construct(e, storage)
            )
        };
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, temp, property)
        );
        let held = |e: &mut Engine| Ptr::new(pointer_get(e, temp.addr()));
        let alpha = held(e);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_9340,
            cell_refs::operations::ni_alpha_property_set_field_1(e, alpha, 6)
        );
        let alpha = held(e);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_9390,
            cell_refs::operations::ni_alpha_property_set_field_5(e, alpha, 7)
        );
        let alpha = held(e);
        typed_call!(
            dispatch::FAMILY,
            0x0049_ed90,
            dispatch::forward::bgsautowater_forward(e, alpha, 1)
        );
        let alpha = held(e);
        typed_call!(
            FAMILY,
            0x0063_6000,
            moon::moon_set_property_flag(e, alpha, 1)
        );
        let alpha = held(e);
        let root = pointer_get(e, sky + 4);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_9410,
            cell_refs::reference_lifecycle::ni_av_object_attach_property(e, Ptr::new(root), alpha)
        );
        pointer_set(e, temp.addr(), 0);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, temp)
        );
    });
}

fn replace(
    e: &mut Engine,
    slot: u32,
    size: u32,
    build_component: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> u32 {
    let storage = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size));
    let component = if storage.is_null() {
        0
    } else {
        build_component(e, storage).addr()
    };
    e.mem.set_u32(slot, component);
    component
}

fn initialize_child(
    e: &mut Engine,
    sky: u32,
    offset: u32,
    size: u32,
    build_component: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) {
    super::delete_component(e, sky + offset);
    let child = replace(e, sky + offset, size, build_component);
    let root = pointer_get(e, sky + 4);
    e.vcall(child, 8, &args![root]);
}

// Typed from 0063a630
pub fn initialize(e: &mut Engine, sky: u32, root: u32, argument: u32) {
    state::timed(e, 0x152, |e| {
        replace_root(e, sky + 4, root);
        super::delete_component(e, sky + 0x20);
        let atmosphere = replace(e, sky + 0x20, 0x1c, |e, block| {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_3080,
                crate::sky::unplaced_a_006::atmosphere_construct(e, crate::word_as(block))
            ))
            .ptr()
        });
        let current = pointer_get(e, sky + 4);
        e.vcall(atmosphere, 0x10, &args![current, argument]);
        initialize_child(e, sky, 0x24, 0x10, |e, block| {
            typed_call!(FAMILY, 0x0063_fc70, run_0063fb70::stars_construct(e, block))
        });
        initialize_child(e, sky, 0x28, 0x2c, |e, block| {
            typed_call!(FAMILY, 0x0064_04f0, sun::sun_construct(e, block))
        });
        attach_moons(e, sky);
        super::delete_component(e, sky + 0x38);
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, 0x011c_cb8c)
        );
        if e.mem.u8(setting) != 0 {
            let rain = replace(e, sky + 0x38, 0x18, |e, block| {
                typed_call!(
                    FAMILY,
                    0x0063_6a40,
                    run_006368f0::precipitation_construct(e, block)
                )
            });
            typed_call!(
                FAMILY,
                0x0063_6bb0,
                precipitation::set_parent_from_global(e, Ptr::new(rain))
            );
        } else {
            e.mem.set_u32(sky + 0x38, 0);
        }
        initialize_child(e, sky, 0x2c, 0x5c, |e, block| {
            typed_call!(FAMILY, 0x0063_3cc0, clouds::clouds_construct(e, block))
        });
        attach_alpha(e, sky);
        if e.global::<u8>(0x011f_941e) != 0 {
            e.set_global(0x011a_d87c, 1.0f32);
            e.set_global(0x011a_d880, 1.0f32);
        }
        let root = pointer_get(e, sky + 4);
        typed_call!(
            scene::FAMILY,
            0x00a5_a040,
            scene::properties::update_properties(e, Ptr::new(root))
        );
    });
}
