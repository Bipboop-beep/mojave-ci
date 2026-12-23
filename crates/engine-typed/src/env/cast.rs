//! Collision filtering and contact records used by the phantom cast.
use engine_core::prelude::*;

// Typed from 00632d00
pub fn controller_state(e: &mut Engine, controller: Ptr) -> u32 {
    e.mem.u32(controller.addr() + 0x600)
}

// Typed from 00632dc0
pub fn copy_hit_vectors(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    for offset in [0, 16] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, dest.byte_add(offset), source.byte_add(offset))
        );
    }
    dest
}

// Typed from 00632df0
pub fn set_cast_layers(e: &mut Engine, _caster: Ptr) -> u32 {
    // Preserve the returned register when the filter call is replaced.
    typed_call!(crate::havok::FAMILY,0x00c8_2870,crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(e,0x28u32,0x700e_ef7eu32,0u32); registers 0x28u32,0x700e_ef7eu32,0u32).u32()
}

// Typed from 00632c30
pub fn cast_ray(e: &mut Engine, caster: Ptr, flag: Ptr, input: Ptr, output: Ptr) -> Ptr {
    e.vcall(caster.addr(), 0x20, &args![flag, input, output]);
    flag
}

// Typed from 00632c60
pub fn ray_hit(e: &mut Engine, output: Ptr, flag: Ptr) -> Ptr {
    let distance = f64::from(e.mem.f32(output.addr() + 0x10));
    let hit = u8::from(distance < e.global::<f64>(0x0101_2070));
    typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(e, flag, hit)
    );
    flag
}

// Typed from 00632ca0
pub fn initialize_ray(e: &mut Engine, input: Ptr) -> Ptr {
    for offset in [0, 16] {
        typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, input.byte_add(offset))
        );
    }
    e.mem.set_u32(input.addr() + 0x20, 0);
    e.mem.set_u32(input.addr() + 0x24, 0);
    input
}

// Typed from 00632d40
pub fn copy_contact(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    typed_call!(super::FAMILY,0x0063_2dc0,copy_hit_vectors(e,dest,source);inline);
    // Forward word copies preserve the read order with overlapping records.
    for offset in (0x20..0x70).step_by(4) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(dest.addr() + offset, word);
    }
    dest
}

// Typed from 00632ce0
pub fn pick_result(e: &mut Engine, pick: Ptr) -> u8 {
    e.mem.u8(pick.addr() + 0xac)
}

// Typed from 00632d20
pub fn set_pick_mode(e: &mut Engine, pick: Ptr, mode: u8) {
    e.mem.set_u8(pick.addr() + 0x10, mode);
}

// Typed from 00621440
pub fn caster_world(e: &mut Engine, caster: Ptr) -> u32 {
    use engine_core::typed::leaf;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, caster)) == 0 {
        return 0;
    }
    let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, caster));
    let world = typed_call!(
        crate::havok::FAMILY,
        0x00c8_7a40,
        crate::havok::bodies::world_of(e, Ptr::new(phantom))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1480,
        crate::havok::unplaced_a_006::bhk_world_from_hk_world(e, crate::word_as(world))
    )
}

// Typed from 0062c3c0
pub fn should_ragdoll(e: &mut Engine, reference: Ptr, node: Ptr) -> bool {
    if !reference.is_null()
        && e.vcall(reference.addr(), 0x100, &[]).bool()
        && (e.vcall(reference.addr(), 0x22c, &args![0u32]).bool()
            || e.vcall(reference.addr(), 0x230, &[]).bool())
    {
        return true;
    }
    const RAGDOLL_FLAGS: u32 = 0x48;
    typed_call!(
        crate::nimain::FAMILY,
        0x0062_4b70,
        crate::nimain::flags::find(e, node, RAGDOLL_FLAGS)
    ) == RAGDOLL_FLAGS
}

// Typed from 0062a320
pub fn filtered_hit(e: &mut Engine, collector: Ptr, body: Ptr, hit: Ptr) {
    use crate::{cell_refs, dispatch, havok};
    let root = typed_call!(
        havok::FAMILY,
        0x0062_4020,
        havok::collision_listener::collidable_root(e, body.addr())
    );
    if root == 0 {
        return;
    }
    let word = typed_call!(
        dispatch::FAMILY,
        0x0043_b540,
        dispatch::scene::handle_3d(e, Ptr::new(root))
    );
    let own = collector.byte_add(0x70);
    let allowed = e.with_stack(4, |e, filter| {
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, filter, word)
        );
        let layer = typed_call!(
            havok::FAMILY,
            0x0043_b4d0,
            havok::filter::layer_of(e, filter)
        );
        let own_layer = typed_call!(havok::FAMILY, 0x0043_b4d0, havok::filter::layer_of(e, own));
        if layer != own_layer {
            return true;
        }
        let group = typed_call!(
            cell_refs::FAMILY,
            0x004a_3a20,
            cell_refs::methods::bgsdecalmanager_get_shift(e, filter)
        );
        let own_group = typed_call!(
            cell_refs::FAMILY,
            0x004a_3a20,
            cell_refs::methods::bgsdecalmanager_get_shift(e, own)
        );
        group == own_group
    });
    if allowed {
        let minimum = e.mem.f32(collector.addr() + 0x74);
        if e.mem.f32(hit.addr() + 0x10) >= minimum {
            typed_call!(
                havok::FAMILY,
                0x00ca_9440,
                havok::casts::closest_add_hit(e, collector, body, hit)
            );
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_a320, filtered_hit(Ptr, Ptr, Ptr)),
        entry!(0x0062_1440, caster_world(Ptr) -> u32),
        entry!(0x0062_c3c0, should_ragdoll(Ptr, Ptr) -> bool),
        entry!(0x0063_2ce0,pick_result(Ptr)->u8),
        entry!(0x0063_2d20, set_pick_mode(Ptr, u8)),
        entry!(0x0063_2c30,cast_ray(Ptr,Ptr,Ptr,Ptr)->Ptr),
        entry!(0x0063_2c60,ray_hit(Ptr,Ptr)->Ptr),
        entry!(0x0063_2ca0,initialize_ray(Ptr)->Ptr),
        entry!(0x0063_2d40,copy_contact(Ptr,Ptr)->Ptr),
        entry!(0x0063_2d00,controller_state(Ptr)->u32),
        entry!(0x0063_2dc0,copy_hit_vectors(Ptr,Ptr)->Ptr),
        entry!(0x0063_2df0,set_cast_layers(Ptr)->u32),
    ]
}
