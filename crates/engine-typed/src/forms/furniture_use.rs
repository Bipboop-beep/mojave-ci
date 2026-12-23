//! Furniture activation and player sleep restrictions.
use super::{fields, lifecycle, methods, FAMILY};
use crate::{ai, ai_queries, cell_refs, crt, game_update, interface, magic};
use engine_core::prelude::*;
const PLAYER: u32 = 0x011d_ea3c;
const SLEEP_STATE: Ptr = Ptr::new(0x011e_0e80);
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0050_95b0,activate(Ptr,Ptr,Ptr,u32,u32,u32)->bool)]
}
fn warning(e: &mut Engine, setting: u32) {
    let text = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    );
    let time: f32 = e.global(0x0101_62c0);
    e.call(
        0x0070_52f0,
        &args![text, 0u32, 0x0102_08a0u32, 0u32, time, 0u32],
    );
}
fn prepare_camera(e: &mut Engine, actor: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x0095_0340,
        ai::process_actions::player_character_force_temp_3rd_person(e, actor, 1u8)
    );
    typed_call!(
        FAMILY,
        0x0050_98c0,
        lifecycle::tesfurniture_set_field_6e4(e, actor)
    );
}
fn marker(e: &mut Engine, target: Ptr, activator: Ptr) -> Option<u32> {
    let description = e.mem.alloc(16);
    let marker = e.mem.alloc(4);
    e.mem.set_u32(marker, 0);
    typed_call!(
        FAMILY,
        0x0050_9890,
        methods::tesfurniture_initialize_offset(e, Ptr::new(description), 0xffu8)
    );
    let source = e.vcall(activator.addr(), 0x1f4, &[]).u32();
    let found = e
        .call(
            0x0056_86b0,
            &args![target, source, 1u32, 1u32, description, marker, 1u32],
        )
        .bool();
    let kind = found.then(|| {
        u32::from(typed_call!(
            FAMILY,
            0x0050_94b0,
            fields::tesfurniture_read_u8_at_e(e, Ptr::new(description))
        ))
    });
    e.mem.free(description);
    e.mem.free(marker);
    kind
}
fn sleep(e: &mut Engine, target: Ptr, actor: Ptr) -> bool {
    // The shipped xNVSE check reads a byte before testing bit 12, so it never blocks the bed.
    let owner = typed_call!(
        cell_refs::FAMILY,
        0x0056_7790,
        cell_refs::refr_ownership::owner(e, target.addr())
    );
    let is_player = actor.addr() == e.global::<u32>(PLAYER);
    if owner != 0
        && !typed_call!(
            cell_refs::FAMILY,
            0x0057_85e0,
            cell_refs::scene_effects::tes_object_refr_is_an_owner(e, target, actor.addr(), true)
        )
    {
        if is_player {
            warning(e, 0x011d_2898);
        }
        return !is_player;
    }
    if is_player {
        let player: u32 = e.global(PLAYER);
        let seated = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, player)
        );
        if typed_call!(
            cell_refs::FAMILY,
            0x0054_44c0,
            cell_refs::components::tesobjectcell_query_world_space_flag_80000(e, Ptr::new(seated))
        ) != 0
        {
            warning(e, 0x011d_20ac);
            return false;
        }
    }
    let player: u32 = e.global(PLAYER);
    if e.vcall(player, 0x448, &[]).bool() {
        warning(e, 0x011d_421c);
        return true;
    }
    let interior = typed_call!(
        cell_refs::FAMILY,
        0x0057_5d10,
        cell_refs::reference_streams::tes_object_refr_get_interior(e, Ptr::new(player))
    );
    if typed_call!(
        ai::FAMILY,
        0x0097_64a0,
        ai::process_lists::fn_009764a0(e, SLEEP_STATE, interior)
    ) {
        warning(e, 0x011d_384c);
    } else if typed_call!(
        FAMILY,
        0x0050_98e0,
        methods::tesfurniture_get_offset(e, SLEEP_STATE)
    ) {
        warning(e, 0x011d_252c);
    } else if typed_call!(
        magic::FAMILY,
        0x0082_2e00,
        magic::magic_target::loses_health(e, Ptr::new(player + 0x94))
    ) {
        warning(e, 0x011d_1e0c);
    } else {
        typed_call!(interface::FAMILY,0x0070_54f0,interface::interface_cpp::interface_create_sleep_menu(e,crate::word_as(1u32)); words 1u32);
    }
    true
}
// Typed from 005095b0
pub fn activate(
    e: &mut Engine,
    _form: Ptr,
    target: Ptr,
    activator: Ptr,
    _third: u32,
    _fourth: u32,
    _fifth: u32,
) -> bool {
    let player = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            activator.addr(),
            0u32,
            0x0118_41ccu32,
            0x0118_a23cu32,
            0u32
        )
    );
    if player == 0 {
        return false;
    }
    let actor = Ptr::new(player);
    if e.vcall(player, 0x214, &[]).u32() != 0 {
        prepare_camera(e, actor);
        e.vcall(player, 0x418, &[]);
        return true;
    }
    let Some(kind) = marker(e, target, activator) else {
        return false;
    };
    if typed_call!(
        FAMILY,
        0x0050_94f0,
        methods::tes_furniture_is_sleep_marker(e, kind)
    ) {
        return sleep(e, target, actor);
    }
    prepare_camera(e, actor);
    typed_call!(
        ai::FAMILY,
        0x0095_3d80,
        ai::components::player_character_initiate_sit_sleep_package(e, actor, target.addr())
    );
    true
}
