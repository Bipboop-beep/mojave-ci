//! Initial position, orientation and cell data stored with a changed form.
use super::door_travel::{interior as is_interior, parent};
use super::{
    ammunition::cast_form, load_location::extra_list, operations, record_loaders::location_id,
    record_streams, save_maps::temporary, FAMILY,
};
use crate::{ai, cell_refs, crt, dispatch, extra_data, game_update};
use engine_core::{prelude::*, typed::leaf};

const REFERENCE: u32 = 0x0118_41cc;
const CELL: u32 = 0x0118_3fb4;
const WORLD: u32 = 0x0118_3fd0;
const DATA_SIZE: u32 = 28;

fn persists(e: &mut Engine, reference: u32) -> bool {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_53d0,
        cell_refs::refr_animation::get_ref_persists(e, reference)
    )
}
fn report_cell(e: &mut Engine, reference: u32, message: u32) {
    let id = location_id(e, reference);
    e.call(0x005b_5e40, &args![message, id]);
}
pub(super) fn process_of(e: &mut Engine, mobile: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile))
}
fn missing_cell(e: &mut Engine, reference: u32) {
    if !persists(e, reference) {
        report_cell(e, reference, 0x0108_0ba8);
    }
    if persists(e, reference) {
        let list = extra_list(e, Ptr::new(reference));
        if typed_call!(
            extra_data::FAMILY,
            0x0041_d460,
            extra_data::packages::persistent_cell(e, list)
        ) == 0
        {
            report_cell(e, reference, 0x0108_0b38);
        }
    }
    let mobile = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, reference, 0u32, REFERENCE, 0x0118_4920u32, 0u32)
    );
    if mobile == 0 || process_of(e, mobile) == 0 {
        return;
    }
    let level = |e: &mut Engine| {
        let process = process_of(e, mobile);
        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
    };
    if level(e) == 0 {
        report_cell(e, reference, 0x0108_0ae8);
    } else if level(e) == 1 {
        report_cell(e, reference, 0x0108_0a90);
    }
}
fn init_record(e: &mut Engine, data: Ptr) {
    typed_call!(
        FAMILY,
        0x0085_72f0,
        super::methods::tessaveloadgame_construct(e, data)
    );
}
// Typed from 0085a520
pub fn save_initial(e: &mut Engine, game: Ptr, form: Ptr, flags: u32) {
    let reference = cast_form(e, form.addr(), REFERENCE);
    if reference == 0 {
        cast_form(e, form.addr(), CELL);
        return;
    }
    temporary(e, DATA_SIZE, |e, data| {
        init_record(e, data);
        let cell = parent(e, reference);
        if cell == 0 {
            missing_cell(e, reference);
        } else {
            let world = typed_call!(
                cell_refs::FAMILY,
                0x0054_ddd0,
                cell_refs::cell_members::world_space(e, cell)
            );
            let id = location_id(e, if world == 0 { cell } else { world });
            let numeric = typed_call!(
                FAMILY,
                0x0086_1b70,
                record_streams::tes_save_load_game_add_numeric_id_to_array(e, game, id)
            );
            e.mem.set_u32(data.addr(), numeric);
        }
        let position = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, Ptr::new(reference))
        );
        let xyz = e.mem.bytes(position.addr(), 12);
        e.mem.write(data.addr() + 4, &xyz);
        let angles = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, reference)
        );
        let rotation = e.mem.bytes(angles, 12);
        e.mem.write(data.addr() + 16, &rotation);
        if flags & 6 != 0 {
            let singleton = Ptr::new(e.global(0x011d_e45c));
            typed_call!(
                FAMILY,
                0x0085_79b0,
                operations::tessaveloadgame_invoke_memcpy(e, singleton, data, DATA_SIZE)
            );
        }
    });
}

fn move_exterior(e: &mut Engine, reference: u32, world: u32, data: Ptr) {
    let x = e.mem.f32(data.addr() + 4);
    let y = e.mem.f32(data.addr() + 8);
    let gx = grid(e, x);
    let gy = grid(e, y);
    let cell = exterior_cell(e, world, gx, gy);
    let interior = parent(e, reference) != 0 && {
        let current = parent(e, reference);
        is_interior(e, current)
    };
    if interior || parent(e, reference) != cell {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3800,
            crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                e,
                crate::word_as(reference),
                crate::word_as(0u32),
                crate::word_as(world)
            )
        );
    } else if cell == 0 && !persists(e, reference) {
        e.call(0x005b_5e40, &args![0x0108_0c48u32]);
    }
}
fn detach(e: &mut Engine, reference: u32) {
    if !persists(e, reference) {
        e.call(0x005b_5e40, &args![0x0108_0c00u32]);
        return;
    }
    if parent(e, reference) != 0 {
        let cell = parent(e, reference);
        typed_call!(
            cell_refs::FAMILY,
            0x0054_ca90,
            cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                Ptr::new(cell),
                Ptr::new(reference)
            )
        );
    }
    e.vcall(reference, 0x228, &args![0u32]);
    let loader = Ptr::new(e.global(0x011c_3b3c));
    typed_call!(
        cell_refs::FAMILY,
        0x0044_5570,
        cell_refs::reference_queries::model_loader_cancel_reference(e, loader, Ptr::new(reference))
    );
    e.vcall(reference, 0x1cc, &args![0u32, 1u32]);
}
pub(super) fn version(e: &mut Engine, game: Ptr) -> u8 {
    typed_call!(
        ai::FAMILY,
        0x008d_f040,
        ai::fields::highprocess_read_u8_at_80(e, game)
    )
}
// Typed from 0085ac30
pub fn load_initial(e: &mut Engine, game: Ptr, form: Ptr, flags: u32) {
    let reference = cast_form(e, form.addr(), REFERENCE);
    if reference == 0 {
        if cast_form(e, form.addr(), CELL) != 0 {
            let singleton = Ptr::new(e.global(0x011d_e45c));
            version(e, singleton);
            if version(e, singleton) < 0x5b {
                typed_call!(
                    FAMILY,
                    0x0085_7bd0,
                    super::methods::tessaveloadgame_set_m_p_buffer(e, game, 2u32)
                );
            }
        }
        return;
    }
    if flags & 6 == 0 {
        return;
    }
    temporary(e, DATA_SIZE, |e, data| {
        init_record(e, data);
        let singleton = Ptr::new(e.global(0x011d_e45c));
        typed_call!(
            FAMILY,
            0x0085_79e0,
            operations::tessaveloadgame_invoke_memcpy_2(e, singleton, data, DATA_SIZE)
        );
        let numeric = e.mem.u32(data.addr());
        let id = typed_call!(
            FAMILY,
            0x0086_1c00,
            record_streams::tessaveloadgame_query_data_handler_has_form(e, game, numeric)
        );
        e.mem.set_u32(data.addr(), id);
        let [x, y, z] = [16, 20, 24].map(|offset| e.mem.u32(data.addr() + offset));
        typed_call!(
            cell_refs::FAMILY,
            0x0057_5700,
            cell_refs::components::tesobjectrefr_angle(e, Ptr::new(reference), x, y, z)
        );
        if reference == e.global::<u32>(0x011d_ea3c) {
            return;
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(reference),
                crate::word_as(data.byte_add(4))
            )
        );
        typed_call!(
            FAMILY,
            0x0086_24e0,
            super::save_diagnostics::repair_transform(e, game, Ptr::new(reference))
        );
        let place = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
        let cell = cast_form(e, place, CELL);
        let world = cast_form(e, place, WORLD);
        if cell != 0 {
            if cell != parent(e, reference) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3800,
                    crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                        e,
                        crate::word_as(reference),
                        crate::word_as(cell),
                        crate::word_as(0u32)
                    )
                );
            }
        } else if world != 0 {
            move_exterior(e, reference, world, data);
        } else {
            detach(e, reference);
        }
    });
}
pub(super) fn grid(e: &mut Engine, value: f32) -> i32 {
    typed_call!(
        crt::FAMILY,
        0x0040_6d90,
        crt::game_wrappers::round_to_int(e, value)
    ) >> 12
}
fn exterior_cell(e: &mut Engine, world: u32, x: i32, y: i32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0058_75a0,
        cell_refs::world_terrain::get_cell_from_cell_coord(e, Ptr::new(world), x, y)
    )
    .addr()
}
pub(super) fn reference_world(e: &mut Engine, r: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_5d70,
        cell_refs::reference_streams::tes_object_refr_get_world_space(e, Ptr::new(r))
    )
}
fn check_location(e: &mut Engine, r: u32) {
    let actor = e.vcall(r, 0x100, &args![]).bool();
    let (cell, world) = if actor {
        (
            e.vcall(r, 0x298, &args![]).u32(),
            e.vcall(r, 0x294, &args![]).u32(),
        )
    } else {
        (0, 0)
    };
    if cell != 0 || world != 0 {
        temporary(e, 20, |e, out| {
            let pos = e.vcall(r, 0x170, &args![out]).u32();
            let x = e.mem.f32(pos);
            let y = e.mem.f32(pos + 4);
            if cell != 0 {
                parent(e, r);
            } else if world == reference_world(e, r) {
                let gx = grid(e, x);
                let gy = grid(e, y);
                exterior_cell(e, world, gx, gy);
                parent(e, r);
            }
        });
    } else if parent(e, r) != 0 {
        let current = parent(e, r);
        if !is_interior(e, current) {
            if actor {
                e.call(0x005b_5e40, &args![0x0108_0818u32]);
            }
            temporary(e, 12, |e, out| {
                e.vcall(r, 0x170, &args![out]);
                let x = e.mem.f32(out.addr());
                let y = e.mem.f32(out.addr() + 4);
                let gx = grid(e, x);
                let gy = grid(e, y);
                let world = reference_world(e, r);
                exterior_cell(e, world, gx, gy);
                parent(e, r);
            });
        }
    }
}
fn actor_flags(e: &mut Engine, actor: u32, mut flags: u32) -> u32 {
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x20c, &args![]);
    }
    // The translation invokes the running-package accessor inline, twice on a hit.
    let package = |e: &mut Engine| {
        let process = process_of(e, actor);
        e.vcall(process, 0x22c, &args![]).u32()
    };
    if process_of(e, actor) != 0 && package(e) != 0 {
        let running = package(e);
        flags |= typed_call!(
            ai::FAMILY,
            0x0093_3790,
            ai::mobile_object::answers_zero(e, Ptr::new(actor), running)
        );
    }
    if typed_call!(
        ai::FAMILY,
        0x008a_ad40,
        ai::actor_save_load::keeps_state_on_load(e, Ptr::new(actor), flags)
    ) {
        flags |= 4;
    } else if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        flags &= !4;
    }
    flags
}
// Typed from 008591b0
pub fn check_flags(e: &mut Engine, game: Ptr, form: Ptr, flags: u32) -> u32 {
    let mut flags = typed_call!(FAMILY,0x0085_9120,super::actor_forms::tes_save_load_game_check_new_reference(e,game,form,flags); inline);
    let r = cast_form(e, form.addr(), REFERENCE);
    let cell = cast_form(e, form.addr(), CELL);
    if cell != 0 {
        if flags & 0x8000_0000 != 0
            && typed_call!(
                extra_data::FAMILY,
                0x0055_5bc0,
                extra_data::more_setters::seen_data_at_28(e, cell)
            ) == 0
        {
            flags &= 0x7fff_ffff;
        }
        if !is_interior(e, cell) {
            typed_call!(
                game_update::FAMILY,
                0x0054_4c30,
                game_update::frame::cell_grid_x(e, cell)
            );
            typed_call!(
                game_update::FAMILY,
                0x0054_4c60,
                game_update::frame::cell_grid_y(e, cell)
            );
        }
        return flags;
    }
    if r == 0 {
        return flags;
    }
    if flags & 0x20 != 0 {
        let changes = extra_list(e, Ptr::new(r)) != 0 && {
            let list = extra_list(e, Ptr::new(r));
            typed_call!(
                extra_data::FAMILY,
                0x0041_8520,
                extra_data::access::container_changes(e, list)
            ) != 0
        };
        if !changes {
            flags &= !0x20;
        }
    }
    let actor = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, r, 0u32, REFERENCE, 0x0118_46d4u32, 0u32)
    );
    if actor != 0 {
        flags = actor_flags(e, actor, flags);
    }
    let player: u32 = e.global(0x011d_ea3c);
    if flags & 6 != 0 && !persists(e, r) && r != player {
        check_location(e, r);
    }
    flags
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_91b0,check_flags(Ptr,Ptr,u32)->u32),
        entry!(0x0085_a520, save_initial(Ptr, Ptr, u32)),
        entry!(0x0085_ac30, load_initial(Ptr, Ptr, u32)),
    ]
}
