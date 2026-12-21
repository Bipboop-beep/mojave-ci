//! ViewCaster lifetime, filter updates and world changes.
//! Like the translation, these routines omit the FS:[0] exception frames.
use crate::{animation, cell_refs, crt, dispatch, havok, refr_3d, scene, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;

const SOURCE: u32 = 0x0104_e588;
const INITIALIZED: u32 = 4;
const GROUP: u32 = 8;

fn set_phantom(e: &mut Engine, caster: Ptr, phantom: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, caster, phantom)
    );
}

fn phantom(e: &mut Engine, caster: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, caster)
    ))
}

// Typed from 006319e0
pub fn construct(e: &mut Engine, caster: Ptr) -> Ptr {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, caster, Ptr::NULL)
    );
    set_phantom(e, caster, Ptr::NULL);
    e.mem.set_u8(caster.addr() + INITIALIZED, 0);
    e.mem.set_u32(caster.addr() + GROUP, 0);
    caster
}

// Typed from 00631a50
pub fn destroy(e: &mut Engine, caster: Ptr) {
    set_phantom(e, caster, Ptr::NULL);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, caster)
    );
}

fn store_group(e: &mut Engine, caster: Ptr, filter: Ptr, group: u32) {
    typed_call!(
        scripts::FAMILY,
        0x0059_ce80,
        scripts::conditions::fn_0059ce80(e, filter, group)
    );
    e.mem.set_u32(caster.addr() + GROUP, group);
}

// Typed from 00631ab0
pub fn initialize(e: &mut Engine, caster: Ptr, radius: f32, group: u32) {
    e.with_stack(0xa0, |e, frame| {
        let scope = frame.byte_add(0x88);
        let info = frame.byte_add(0x10);
        let filter = frame.byte_add(0xc);
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, 0x10, 1, SOURCE, 0x49)
        );
        let storage = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x14));
        let sphere = if storage == 0 {
            Ptr::NULL
        } else {
            typed_call!(
                cell_refs::FAMILY,
                0x0056_e950,
                cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(
                    e,
                    Ptr::new(storage),
                    x87_quiet(radius),
                    1
                )
            )
        };
        typed_call!(
            cell_refs::FAMILY,
            0x0056_e090,
            cell_refs::lifecycle::tesobjectrefr_query_2(e, info)
        );
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, filter, 0)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x004a_39f0,
            cell_refs::methods::bgsdecalmanager_set_mask(e, filter, 0x28)
        );
        store_group(e, caster, filter, group);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter));
        e.mem.set_u32(info.addr(), value);
        let shape = typed_call!(
            dispatch::FAMILY,
            0x004a_e750,
            dispatch::scene::character_proxy(e, sphere)
        );
        e.mem.set_u32(info.addr() + 4, shape);
        typed_call!(
            cell_refs::FAMILY,
            0x0056_e120,
            cell_refs::operations::tesobjectrefr_invoke_offset_2(e, info.byte_add(0x20))
        );
        let storage = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x18));
        let object = if storage == 0 {
            Ptr::NULL
        } else {
            typed_call!(
                cell_refs::FAMILY,
                0x0056_e2d0,
                cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(
                    e,
                    Ptr::new(storage),
                    info
                )
            )
        };
        set_phantom(e, caster, object);
        e.mem.set_u8(caster.addr() + INITIALIZED, 1);
        typed_call!(
            refr_3d::FAMILY,
            0x0056_ea90,
            refr_3d::collision::fn_0056ea90(e, info)
        );
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}

// Typed from 00631c50
pub fn set_group(e: &mut Engine, caster: Ptr, group: u32) {
    e.with_stack(4, |e, filter| {
        let object = phantom(e, caster);
        typed_call!(
            dispatch::FAMILY,
            0x0043_b4f0,
            dispatch::scene::loaded_3d(e, object, filter)
        );
        store_group(e, caster, filter, group);
        let object = phantom(e, caster);
        let value = e.mem.u32(filter.addr());
        typed_call!(
            havok::FAMILY,
            0x0062_6cb0,
            havok::melee_casters::apply_filter(e, object, value)
        );
    });
}

// Typed from 00631ca0
pub fn set_world(e: &mut Engine, caster: Ptr, world: Ptr) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, 0x10, 1, SOURCE, 0x74)
        );
        if !phantom(e, caster).is_null() {
            let object = phantom(e, caster);
            e.vcall(object.addr(), 0x9c, &args![world]);
            if !world.is_null() {
                let color = typed_call!(
                    havok::FAMILY,
                    0x00ca_bb00,
                    havok::components::hk_color_rgb_from_chars(e, 0x58, 0xad, 0x56, 0x19)
                );
                let object = phantom(e, caster);
                typed_call!(
                    havok::FAMILY,
                    0x00c6_8e30,
                    havok::components::bhk_world_set_debug_object_color(e, world, object, color)
                );
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}

// Typed from 00632b40
pub fn copy_transform(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    e.with_stack(0x50, |e, frame| {
        typed_call!(
            cell_refs::FAMILY,
            0x0056_df00,
            cell_refs::lifecycle::tesobjectrefr_query(e, dest)
        );
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, dest.byte_add(0x30))
        );
        // All four rows are read before any stores, including for overlapping transforms.
        let temporary = |row: u32| frame.byte_add(0x30 - 16 * row);
        for row in 0..4 {
            let from = typed_call!(
                dispatch::FAMILY,
                0x004b_4cf0,
                dispatch::scene::plane(e, source, row)
            );
            typed_call!(
                dispatch::FAMILY,
                0x004a_3c90,
                dispatch::math::copy_16(e, temporary(row), from)
            );
        }
        for row in 0..4 {
            let to = typed_call!(
                dispatch::FAMILY,
                0x004b_4cf0,
                dispatch::scene::plane(e, dest, row)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3f10,
                crate::cell_refs::decal_picks::fn_004a3f10(
                    e,
                    crate::word_as(to),
                    crate::word_as(temporary(row))
                )
            );
        }
    });
    dest
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_2b40,copy_transform(Ptr,Ptr)->Ptr),
        entry!(0x0063_19e0, construct(Ptr) -> Ptr),
        entry!(0x0063_1a50, destroy(Ptr)),
        entry!(0x0063_1ab0, initialize(Ptr, f32, u32)),
        entry!(0x0063_1c50, set_group(Ptr, u32)),
        entry!(0x0063_1ca0, set_world(Ptr, Ptr)),
    ]
}
