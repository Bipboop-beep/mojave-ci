//! Test-all-cells save mode and reference placement.
use super::{door_travel::parent, initial_data::reference_world, save_maps::temporary, FAMILY};
use crate::{ai, cell_refs, extra_data, game_update};
use engine_core::x87::x87_step;
use engine_core::{prelude::*, typed::leaf, x87::x87_store32};
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const COUNTER: u32 = 0x011d_e500;
fn interior_cell(e: &mut Engine) -> u32 {
    let tes = Ptr::new(e.global(TES));
    typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, tes))
}
fn check_cells(e: &mut Engine) {
    let tes = Ptr::new(e.global(TES));
    let mut count = typed_call!(
        game_update::FAMILY,
        0x0045_3980,
        game_update::tes_helpers::loaded_cells_count(e, tes)
    );
    if interior_cell(e) != 0 {
        count = 1;
    }
    for index in 0..count {
        let mut cell = interior_cell(e);
        if cell == 0 {
            let tes = Ptr::new(e.global(TES));
            cell = typed_call!(
                cell_refs::FAMILY,
                0x0045_9470,
                cell_refs::tes_p2::fn_00459470(e, tes, index)
            );
        }
        if cell != 0 {
            typed_call!(
                cell_refs::FAMILY,
                0x0054_b5b0,
                cell_refs::reference_queries::tes_object_cell_save_game_test(e, Ptr::new(cell))
            );
        }
    }
}
fn place_above_player(e: &mut Engine, base: u32) {
    let player: u32 = e.global(PLAYER);
    let world = reference_world(e, player);
    let player: u32 = e.global(PLAYER);
    let cell = parent(e, player);
    let player: u32 = e.global(PLAYER);
    let rotation = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, player)
    );
    let player: u32 = e.global(PLAYER);
    let position = e.vcall(player, 0x1f4, &args![]).ptr::<()>();
    let handler = Ptr::new(e.global(0x011c_3f2c));
    let placed = typed_call!(
        FAMILY,
        0x0046_98a0,
        super::plugin_loading::place_reference_in_world(
            e,
            handler,
            base,
            position,
            Ptr::new(rotation),
            cell,
            world,
            0u32,
            0u32,
            0u32
        )
    );
    let point = e.vcall(placed, 0x1f4, &args![]).u32();
    temporary(e, 12, |e, location| {
        let bytes = e.mem.bytes(point, 12);
        e.mem.write(location.addr(), &bytes);
        let offset: f64 = e.global(0x0101_7b70);
        let z = location.addr() + 8;
        e.mem.set_u32(
            z,
            x87_store32((x87_step(f64::from(e.mem.f32(z))) + offset).value()),
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(placed),
                crate::word_as(location)
            )
        );
    });
}
// Typed from 00861f20
pub fn test_all_cells(e: &mut Engine, game: Ptr, mode: u32) {
    if !matches!(mode, 4 | 5) {
        return;
    }
    if mode == 5 {
        check_cells(e);
        let base: u32 = e.global(0x011c_a268);
        for _ in 0..5 {
            place_above_player(e, base);
        }
    }
    if e.global::<i32>(COUNTER) % 50 == 0 {
        temporary(e, 260, |e, name| {
            let index: i32 = e.global(COUNTER);
            e.call(0x0040_6d00, &args![name, 260u32, 0x0108_1d7cu32, index]);
            typed_call!(
                FAMILY,
                0x0085_6ca0,
                super::save_writer::save_game(e, game, Ptr::<()>::NULL, name, true)
            );
        });
    }
    let count: i32 = e.global(COUNTER);
    e.set_global(COUNTER, count.wrapping_add(1));
}
fn restore_angles(e: &mut Engine, r: Ptr, source: u32) {
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(source + offset));
    typed_call!(
        cell_refs::FAMILY,
        0x0057_5700,
        cell_refs::components::tesobjectrefr_angle(e, r, x, y, z)
    );
}
const DEFAULT: u32 = 0x011f_426c;
fn repair_position(e: &mut Engine, r: Ptr) {
    let actor = r.addr();
    if e.vcall(actor, 0x100, &args![]).bool() && e.vcall(actor, 0x290, &args![]).bool() {
        let cell = e.vcall(actor, 0x298, &args![]).u32();
        let world = e.vcall(actor, 0x294, &args![]).u32();
        if cell != 0 || world != 0 {
            temporary(e, 24, |e, out| {
                let pos = e.vcall(actor, 0x170, &args![out]).u32();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(r),
                        crate::word_as(pos)
                    )
                );
                let angle = e.vcall(actor, 0x16c, &args![out.byte_add(12)]).u32();
                let yaw = e.mem.f32(angle + 8);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0057_57d0,
                    cell_refs::components::z_angle(e, r, yaw)
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3800,
                    crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                        e,
                        crate::word_as(r),
                        crate::word_as(cell),
                        crate::word_as(world)
                    )
                );
            });
        }
        return;
    }
    let list = super::load_location::extra_list(e, r);
    let start = typed_call!(
        crate::dispatch::FAMILY,
        0x0041_0220,
        crate::dispatch::extra::get_extra_data(e, Ptr::new(list), 15u8)
    );
    if start.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(r),
                crate::word_as(DEFAULT)
            )
        );
        return;
    }
    temporary(e, 24, |e, out| {
        e.vcall(actor, 0x170, &args![out]);
        e.vcall(actor, 0x16c, &args![out.byte_add(12)]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(r),
                crate::word_as(out)
            )
        );
        restore_angles(e, r, out.addr() + 12);
        let list = super::load_location::extra_list(e, r);
        let space = typed_call!(
            extra_data::FAMILY,
            0x0041_b320,
            extra_data::setters::starting_world_or_cell(e, list)
        );
        if space != 0 {
            let cell = super::ammunition::cast_form(e, space, 0x0118_3fb4);
            let world = super::ammunition::cast_form(e, space, 0x0118_3fd0);
            if cell != 0 || world != 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3800,
                    crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                        e,
                        crate::word_as(r),
                        crate::word_as(cell),
                        crate::word_as(world)
                    )
                );
            }
        }
    });
}
// Typed from 008624e0
pub fn repair_transform(e: &mut Engine, game: Ptr, r: Ptr) {
    if r.is_null() {
        return;
    }
    temporary(e, 12, |e, pos| {
        temporary(e, 12, |e, angles| {
            for p in [pos, angles] {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p));
            }
            let point = e.vcall(r.addr(), 0x1f4, &args![]).u32();
            super::object::copy_three_words(e, point, pos.addr());
            let rotation = super::saved_references::reference_angles(e, r.addr());
            super::object::copy_three_words(e, rotation, angles.addr());
            let invalid = |e: &mut Engine, p: Ptr| typed_call!(FAMILY,0x0086_2430,super::entry_conditions::tessaveloadgame_test_crt_finite(e,game,p);inline);
            if invalid(e, pos) {
                let id = super::record_loaders::location_id(e, r.addr());
                e.call(0x005b_5e40, &args![0x0108_1de8u32, id]);
                repair_position(e, r);
            }
            if invalid(e, angles) {
                let id = super::record_loaders::location_id(e, r.addr());
                e.call(0x005b_5e40, &args![0x0108_1d98u32, id]);
                restore_angles(e, r, DEFAULT);
            }
        })
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_1f20, test_all_cells(Ptr, u32)),
        entry!(0x0086_24e0, repair_transform(Ptr, Ptr)),
    ]
}
