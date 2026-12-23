//! Ammunition component lifetime, form resolution and arrow display.
use super::{
    component_parts, fallout_shared, fields, impact_records, inventory_updates, lifecycle, object,
    operations, tesform, FAMILY,
};
use crate::{ai, cell_refs, crt, dispatch, extra_data, havok, magic, multibound, scene, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0059_a1e0, effect_text(Ptr, u32, u32)),
        entry!(0x0050_2880, destruct(Ptr)),
        entry!(0x0050_2a50, init_item(Ptr)),
        entry!(0x0050_3820,clone_3d(Ptr,u32,u8)->u32),
    ]
}

pub(super) fn install_vtables(e: &mut Engine, ammo: Ptr) {
    let vtables: [(u32, u32); 10] = [
        (0x00, 0x0102_6064),
        (0x30, 0x0102_604c),
        (0x3c, 0x0102_6028),
        (0x5c, 0x0102_6008),
        (0x68, 0x0102_5ff4),
        (0x78, 0x0102_5fd4),
        (0x80, 0x0102_5fc0),
        (0x88, 0x0102_5fac),
        (0x90, 0x0102_5f98),
        (0x9c, 0x0102_5f84),
    ];
    for (offset, vtable) in vtables {
        e.mem.set_u32(ammo.addr() + offset, vtable);
    }
}

// Typed from 00502880
pub fn destruct(e: &mut Engine, ammo: Ptr) {
    install_vtables(e, ammo);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, ammo.byte_add(0xd4))
    );
    for offset in [0xcc, 0xc4] {
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, ammo.byte_add(offset))
        );
    }
    typed_call!(
        FAMILY,
        0x0047_b520,
        lifecycle::bgs_pickup_putdown_sounds_destruct(e, ammo.byte_add(0x90))
    );
    typed_call!(
        FAMILY,
        0x0047_5380,
        lifecycle::bgs_destructible_object_form_destruct(e, ammo.byte_add(0x88))
    );
    typed_call!(
        FAMILY,
        0x0047_50e0,
        lifecycle::bgs_clip_rounds_form_destruct(e, ammo.byte_add(0x80))
    );
    typed_call!(
        FAMILY,
        0x0048_e7d0,
        component_parts::value_form_destruct(e, ammo.addr() + 0x78)
    );
    typed_call!(
        FAMILY,
        0x0047_a1a0,
        lifecycle::bgs_message_icon_destruct(e, ammo.byte_add(0x68))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0040_2c40,
        dispatch::forward::forward_texture_destruct(e, ammo.byte_add(0x5c))
    );
    typed_call!(
        FAMILY,
        0x0048_a490,
        operations::tes_model_texture_swap_destruct(e, ammo.byte_add(0x3c))
    );
    typed_call!(
        FAMILY,
        0x0059_1300,
        fallout_shared::destruct_music_component(e, ammo.addr() + 0x30)
    );
    typed_call!(
        FAMILY,
        0x0050_e9f0,
        object::bound_object_destruct(e, ammo.addr())
    );
}

fn resolve(e: &mut Engine, ammo: Ptr, slot: Ptr) -> (u32, u32) {
    let file = typed_call!(
        FAMILY,
        0x0048_4e60,
        tesform::get_file(e, ammo.addr(), -1i32)
    );
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, slot.addr(), file)
    );
    let id = e.mem.u32(slot.addr());
    (
        id,
        typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id)),
    )
}

fn warn(e: &mut Engine, ammo: Ptr, message: u32, id: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, ammo));
    let name = e.vcall(ammo.addr(), 0x130, &args![]).u32();
    e.call(0x005b_5e40, &args![message, id, name, form_id]);
}

pub(super) fn cast_form(e: &mut Engine, form: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, 0x0118_3028u32, target, 0u32)
    )
}

fn projectile(e: &mut Engine, ammo: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x008d_80e0,
        ai::operations::dialogue_package_get_target_of_conversation(e, ammo)
    )
    .addr()
}

fn consumed(e: &mut Engine, ammo: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0097_ae90,
        ai::fields::combatactions_read_u32_at_bc(e, ammo)
    )
}

// Typed from 00502a50
pub fn init_item(e: &mut Engine, ammo: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, ammo)
    ) {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_cd90,
        inventory_updates::tes_scriptable_form_init_item(e, ammo.byte_add(0x9c), ammo)
    );
    typed_call!(
        FAMILY,
        0x0047_8be0,
        impact_records::bgs_destructible_object_form_init_item(
            e,
            Ptr::new(ammo.addr() + 0x88),
            ammo
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(ammo.byte_add(0x3c)),
            crate::word_as(ammo)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b6a0,
        crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
            e,
            crate::word_as(ammo.byte_add(0x90)),
            crate::word_as(ammo)
        )
    );
    e.with_stack(4, |e, slot| {
        let id = projectile(e, ammo);
        e.mem.set_u32(slot.addr(), id);
        if id != 0 {
            let (id, form) = resolve(e, ammo, slot);
            let value = cast_form(e, form, 0x0118_6228);
            typed_call!(
                ai::FAMILY,
                0x0050_2c90,
                ai::lifecycle::middle_low_process_set_package_evaluate_hour(e, ammo, value as i32)
            );
            if projectile(e, ammo) == 0 {
                warn(e, ammo, 0x0102_6288, id);
            }
        }
        let id = consumed(e, ammo);
        e.mem.set_u32(slot.addr(), id);
        if id != 0 {
            let (id, form) = resolve(e, ammo, slot);
            typed_call!(
                FAMILY,
                0x0050_2cb0,
                fields::tesammo_write_u32_at_bc(e, ammo, form)
            );
            if consumed(e, ammo) == 0 {
                warn(e, ammo, 0x0102_6238, id);
            }
        }
        let mut node = typed_call!(
            ai::FAMILY,
            0x0092_3000,
            ai::actor_step::member_at_d4(e, ammo.addr())
        );
        while node != 0 && super::actor_base_data::node_item(e, node) != 0 {
            let id = super::actor_base_data::node_item(e, node);
            e.mem.set_u32(slot.addr(), id);
            if id != 0 {
                let (id, form) = resolve(e, ammo, slot);
                let effect = cast_form(e, form, 0x0118_6474);
                if effect == 0 {
                    warn(e, ammo, 0x0102_61e8, id);
                }
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.mem.set_u32(data, effect);
            }
            node = super::actor_base_data::node_next(e, node);
        }
    });
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, ammo.addr(), true)
    );
}

fn detach(e: &mut Engine, node: u32) {
    if node != 0 {
        let owner = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(node))
        );
        e.vcall(owner, 0xe8, &args![node]);
    }
}

fn arrow_limit(e: &mut Engine) -> i32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(0x011c_846c))
    );
    e.mem.i32(at)
}

// Typed from 00503820
pub fn clone_3d(e: &mut Engine, ammo: Ptr, reference: u32, flag: u8) -> u32 {
    let clone = typed_call!(
        FAMILY,
        0x0050_ee50,
        object::bound_object_clone_3d(e, ammo.addr(), reference, flag)
    );
    let count = if reference == 0 {
        1
    } else {
        let extra = typed_call!(
            scripts::FAMILY,
            0x005d_43c0,
            scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
        );
        i32::from(typed_call!(
            extra_data::FAMILY,
            0x0041_8770,
            extra_data::access::count(e, extra)
        ) as i16)
    };
    if clone == 0 || count >= arrow_limit(e) {
        return clone;
    }
    if count == 1 {
        let name = typed_call!(FAMILY, 0x0050_39e0, fields::tesammo_read_global_u32(e));
        let node = e.vcall(clone, 0x9c, &args![name]).u32();
        detach(e, node);
        typed_call!(
            havok::FAMILY,
            0x00c8_ecf0,
            havok::ragdoll_motion::clear_tree_items(e, Ptr::new(clone))
        );
    } else {
        let mut index = count;
        while index < arrow_limit(e) {
            e.with_stack(12, |e, fixed| {
                let string = fixed.byte_add(4);
                typed_call!(
                    magic::FAMILY,
                    0x0040_37b0,
                    magic::lifecycle::calendar_get_date_string(e, string)
                );
                e.call(0x0040_6f60, &args![string, 0x0102_62ccu32, index]);
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
                let name = typed_call!(
                    cell_refs::FAMILY,
                    0x0043_8170,
                    cell_refs::methods::fixed_string_construct(e, fixed, text)
                );
                let node = e.vcall(clone, 0x9c, &args![name]).u32();
                typed_call!(
                    cell_refs::FAMILY,
                    0x0043_81b0,
                    cell_refs::operations::fixed_string_destruct(e, fixed)
                );
                detach(e, node);
                typed_call!(
                    magic::FAMILY,
                    0x0040_37d0,
                    magic::lifecycle::destruct(e, string)
                );
            });
            index = index.wrapping_add(1);
        }
    }
    clone
}

fn copy_text(e: &mut Engine, out: Ptr, size: u32, text: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_6d30,
        crt::game_wrappers::strcpy_s(e, out, size, Ptr::new(text))
    );
}

// Typed from 0059a1e0
pub fn effect_text(e: &mut Engine, effect: Ptr, buffer: u32, size: u32) {
    const SIGNS: [u32; 3] = [0x0103_45e8, 0x0103_45e4, 0x0103_45e0];
    const SETTINGS: [u32; 6] = [
        0x011c_aa94,
        0x011c_aa84,
        0x011c_aaa0,
        0x011c_aa78,
        0x011c_aaac,
        0x011c_aab8,
    ];
    e.with_stack(0x48,|e,name|{
    let sign=name.byte_add(0x44);
    e.mem.set_u8(sign.addr(),0);
    let operation=typed_call!(leaf::FAMILY,0x0045_cd60,leaf::word_at_28(e,effect));
    if let Some(&symbol)=SIGNS.get(operation as usize){copy_text(e,sign,2,symbol);}
    let kind=engine_core::typed_call!(crate::forms::FAMILY, 0x0059_bb30, crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(effect)));
    if let Some(&setting)=SETTINGS.get(kind as usize){
       let text=typed_call!(crate::game_update::FAMILY,0x0040_3df0,crate::game_update::readers::setting_string(e,setting));
       copy_text(e,name,0x40,text);
    }
    let value=typed_call!(crate::interface::FAMILY,0x0075_9450,crate::interface::fields::computersmenu_read_f32_at_2c(e,effect); registers effect).f64();
    e.call(0x0040_6d00,&args![buffer,size,0x0103_45d4u32,name,sign,value]);
 });
}
