//! Saved animation and physics blocks awaiting a reference's 3D node.
use super::{
    ammunition::cast_form,
    models::free,
    operations, record_streams,
    save_maps::{temporary, visit_entries},
    tesform, FAMILY,
};
use crate::{ai, crt, dispatch, save};
use engine_core::{prelude::*, typed::leaf};

// Typed from 0085efc0
pub fn read_block(e: &mut Engine, game: Ptr, map: Ptr, key: u32, size: u16) {
    let block = typed_call!(FAMILY,0x0085_ef80,record_streams::tessaveloadgame_initialize(e,game,size);inline);
    typed_call!(
        FAMILY,
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(e, game, block.byte_add(2), u32::from(size))
    );
    typed_call!(
        save::FAMILY,
        0x0084_4700,
        save::refs::set_at(e, map, key, block.addr())
    );
}
fn lookup(e: &mut Engine, key: u32, target: u32) -> Ptr {
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, key));
    Ptr::new(cast_form(e, form, target))
}
fn has_node(e: &mut Engine, reference: Ptr) -> bool {
    !typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, reference)
    )
    .is_null()
}
enum Ownership {
    Release,
    Retain,
}
fn consume_blocks(
    e: &mut Engine,
    game: Ptr,
    offset: u32,
    consume: impl Fn(&mut Engine, u32, Ptr) -> Ownership,
) {
    let field = game.addr().wrapping_add(offset);
    let map = Ptr::new(e.mem.u32(field));
    visit_entries(e, map, |e, key, block| {
        if let Ownership::Release = consume(e, key, block) {
            free(e, block.addr());
        }
        // Loading a block may have replaced the map.
        let current = Ptr::new(e.mem.u32(field));
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, current, key)
        );
    });
}

// Typed from 0085f070
pub fn load_animations(e: &mut Engine, game: Ptr) {
    consume_blocks(e, game, 0x58, |e, key, block| {
        let reference = if key == 0 {
            Ptr::new(e.global(0x011d_ea3c))
        } else {
            lookup(e, key, 0x0118_41cc)
        };
        if !reference.is_null() && has_node(e, reference) {
            typed_call!(FAMILY,0x0085_f150,record_streams::tessaveloadgame_update_player_get_animation(e,game,reference,key,block);inline);
        }
        Ownership::Release
    });
}
fn load_when_ready(
    e: &mut Engine,
    game: Ptr,
    offset: u32,
    apply_block: impl Fn(&mut Engine, Ptr, Ptr),
) {
    consume_blocks(e, game, offset, |e, key, block| {
        let reference = lookup(e, key, 0x0118_41cc);
        if !reference.is_null() {
            if !has_node(e, reference) {
                let pending = e.mem.u32(game.addr().wrapping_add(4));
                let changes = Ptr::new(if pending == 0 {
                    e.mem.u32(game.addr())
                } else {
                    pending
                });
                typed_call!(FAMILY,0x0085_5010,record_streams::change_data_initialize(e,changes,reference,0u32);inline);
                return Ownership::Retain;
            }
            apply_block(e, reference, block);
        }
        Ownership::Release
    });
}
// Typed from 0085f2e0
pub fn load_attached(e: &mut Engine, game: Ptr) {
    load_when_ready(e, game, 0x5c, |e, reference, block| {
        typed_call!(FAMILY,0x0085_f3d0,record_streams::tessaveloadgame_update_set_loading_state(e,game,reference,block);inline);
    });
}
// Typed from 0085f5d0
pub fn load_havok(e: &mut Engine, game: Ptr) {
    load_when_ready(e, game, 0x64, |e, reference, block| {
        typed_call!(FAMILY,0x0085_f6c0,record_streams::tessaveloadgame_update_reference_apply_havok_block(e,game,reference,block);inline);
    });
}

fn controller_block(e: &mut Engine, game: Ptr, mobile: Ptr, process: u32, block: Ptr) {
    let field = game.addr().wrapping_add(0x14);
    let saved = e.mem.u32(field);
    e.mem.set_u32(field, block.addr());
    temporary(e, 4, |e, skipped| {
        let singleton = Ptr::new(e.global(0x011d_e45c));
        typed_call!(
            FAMILY,
            0x0085_79e0,
            operations::tessaveloadgame_invoke_memcpy_2(e, singleton, skipped, 2u32)
        );
    });
    if e.vcall(process, 0x28c, &args![]).u32() != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_6690,
            crate::ai::middle_high_process_p2::fn_00926690(
                e,
                crate::word_as(process),
                crate::word_as(mobile)
            )
        );
    } else if !(typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mobile))
        && typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mobile)))
    {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mobile));
        let name = e.vcall(mobile.addr(), 0x130, &args![]).u32();
        e.call(0x005b_5e40, &args![0x0108_19f0u32, name, id]);
    }
    e.mem.set_u32(field, saved);
}
// Typed from 0085f450
pub fn load_controllers(e: &mut Engine, game: Ptr) {
    consume_blocks(e, game, 0x60, |e, key, block| {
        let mobile = lookup(e, key, 0x0118_4920);
        if !mobile.is_null() {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
            let high = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, process, 0u32, 0x0118_a6b8u32, 0x0118_a6d4u32, 0u32)
            );
            if high != 0 {
                controller_block(e, game, mobile, high, block);
            }
        }
        Ownership::Release
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_efc0, read_block(Ptr, Ptr, u32, u16)),
        entry!(0x0085_f070, load_animations(Ptr)),
        entry!(0x0085_f2e0, load_attached(Ptr)),
        entry!(0x0085_f450, load_controllers(Ptr)),
        entry!(0x0085_f5d0, load_havok(Ptr)),
    ]
}
