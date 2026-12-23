//! Rebuild references created in a save, or moved from their original plugin.
use super::{
    ammunition::cast_form,
    initial_data::grid,
    load_location::extra_list,
    models::allocate,
    save_maps::{scoped_kind, temporary},
    FAMILY,
};
use crate::crt::low_byte;
use crate::{ai, cell_refs, crt, dispatch, extra_data, magic};
use engine_core::{prelude::*, typed::leaf};
const REFERENCE: u32 = 0x0118_41cc;

fn lookup_id(e: &mut Engine, id: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id))
}
fn allocate_reference(
    e: &mut Engine,
    size: u32,
    initialize_block: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> u32 {
    let block = allocate(e, size);
    if block == 0 {
        0
    } else {
        initialize_block(e, Ptr::new(block)).addr()
    }
}
fn new_bound_reference(e: &mut Engine, kind: u32, bound: u32) -> u32 {
    let form = if kind == 1 {
        allocate_reference(e, 0xc8, |e, p| {
            typed_call!(ai::FAMILY, 0x008c_ab20, ai::run_008caa70::construct(e, p))
        })
    } else {
        let base_type=typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,Ptr::new(bound));registers bound).u32();
        match base_type {
            0x2a => allocate_reference(e, 0x1c8, |e, p| {
                typed_call!(ai::FAMILY, 0x008d_1d30, ai::character::construct(e, p))
            }),
            0x2b => allocate_reference(e, 0x1c0, |e, p| {
                typed_call!(
                    ai::FAMILY,
                    0x008d_43a0,
                    ai::lifecycle::creature_constructor(e, p)
                )
            }),
            _ => allocate_reference(e, 0x68, |e, p| {
                typed_call!(
                    cell_refs::FAMILY,
                    0x0055_a2f0,
                    cell_refs::operations::tes_object_refr_tes_object_refr(e, p)
                )
            }),
        }
    };
    let r = cast_form(e, form, REFERENCE);
    typed_call!(
        cell_refs::FAMILY,
        0x0057_5690,
        cell_refs::operations::tes_object_refr_set_object_reference(e, Ptr::new(r), bound)
    );
    form
}
fn new_spell(e: &mut Engine, kind: u32) -> u32 {
    match kind {
        0 => allocate_reference(e, 0xc4, |e, p| {
            typed_call!(
                magic::FAMILY,
                0x0080_f6e0,
                magic::projectiles::magic_ball_projectile_construct(e, p)
            )
        }),
        3 => allocate_reference(e, 0xd0, |e, p| {
            typed_call!(
                magic::FAMILY,
                0x0081_92a0,
                magic::projectiles::magic_fog_projectile_construct(e, p)
            )
        }),
        1 => allocate_reference(e, 0xd8, |e, p| {
            typed_call!(
                magic::FAMILY,
                0x0081_17d0,
                magic::projectiles::magic_bolt_projectile_construct(e, p)
            )
        }),
        _ => 0,
    }
}
// Typed from 00859a90
pub fn create_saved(e: &mut Engine, game: Ptr, id: u32, record: Ptr) -> Ptr {
    scoped_kind(e, 0x31, 0x133b, |e| {
        let mut form = lookup_id(e, id);
        let kind = e.mem.u32(record.addr());
        let bound_id = e.mem.u32(record.addr() + 4);
        let mut bound = 0;
        if kind != 2 {
            let object = lookup_id(e, bound_id);
            bound = cast_form(e, object, 0x0118_3108);
            if bound == 0 {
                e.call(0x005b_5e40, &args![0x0107_fa20u32, bound_id, id]);
                return Ptr::NULL;
            }
        }
        if form != 0 {
            let r = cast_form(e, form, REFERENCE);
            if r == 0
                || !matches!(kind, 0 | 3)
                || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, r)) != bound
            {
                typed_call!(
                    FAMILY,
                    0x0085_a2e0,
                    super::components::tes_save_load_game_delete_form(e, game, Ptr::new(form))
                );
                form = 0;
            }
        }
        if form == 0 {
            form = match kind {
                0 | 1 | 3 => new_bound_reference(e, kind, bound),
                2 => new_spell(e, bound_id),
                _ => {
                    let location = e.mem.u32(record.addr() + 8);
                    e.call(
                        0x005b_5e40,
                        &args![0x0108_08a0u32, kind, id, bound_id, location],
                    );
                    return Ptr::NULL;
                }
            };
            e.vcall(form, 0x128, &args![id, 1u32]);
        }
        if form != 0 {
            typed_call!(
                FAMILY,
                0x0046_a010,
                super::methods::tesdatahandler_clear_offset(e, Ptr::new(form), 1u8)
            );
        }
        Ptr::new(form)
    })
}
fn load_plugin_reference(e: &mut Engine, file: Ptr) -> u32 {
    let kind = low_byte(super::record_loaders::form_type(e, file));
    let reference = typed_call!(
        cell_refs::FAMILY,
        0x0056_4480,
        cell_refs::refr_lifecycle::create_reference(e, kind, 1u8)
    );
    typed_call!(
        FAMILY,
        0x0046_01d0,
        super::methods::tes_data_handler_load_form(e, Ptr::new(reference), file)
    );
    reference
}
pub(super) fn reference_angles(e: &mut Engine, r: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, r)
    )
}
fn place_moved(e: &mut Engine, r: u32, cell: u32, world: u32) {
    e.vcall(r, 0x88, &args![]);
    let actor = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, r, 0u32, REFERENCE, 0x0118_46d4u32, 0u32)
    );
    if actor != 0 {
        let rotation = reference_angles(e, r);
        let angle = e.mem.f32(rotation + 8);
        let position = e.vcall(r, 0x1f4, &args![]).u32();
        typed_call!(
            ai::FAMILY,
            0x0087_f890,
            ai::actor_core_values::set_editor_location(
                e,
                Ptr::new(actor),
                world,
                cell,
                Ptr::new(position),
                angle
            )
        );
    } else {
        let position = e.vcall(r, 0x1f4, &args![]).u32();
        let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(position + offset));
        temporary(e, 16, |e, scratch| {
            let list = extra_list(e, Ptr::new(r));
            typed_call!(
                extra_data::FAMILY,
                0x0041_b180,
                extra_data::setters::set_starting_location(e, list, scratch.addr(), r, x, y, z)
            );
            let rotation = reference_angles(e, r);
            let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(rotation + offset));
            let list = extra_list(e, Ptr::new(r));
            typed_call!(
                extra_data::FAMILY,
                0x0041_b120,
                extra_data::setters::set_starting_rotation(e, list, scratch.addr(), r, x, y, z)
            );
        });
    }
}
// Typed from 00859f20
pub fn load_moved(e: &mut Engine, _game: Ptr, id: u32, moved: Ptr) -> Ptr {
    let original = e.mem.u32(moved.addr());
    let location = if original == 0 {
        e.mem.u32(moved.addr() + 16)
    } else {
        original
    };
    let place = lookup_id(e, location);
    let cell = cast_form(e, place, 0x0118_3fb4);
    let world = cast_form(e, place, 0x0118_3fd0);
    let mut result = 0;
    let (mut gx, mut gy) = (0, 0);
    if cell == 0 && world == 0 {
        e.call(0x005b_5e40, &args![0x0108_0958u32]);
    } else {
        let owner = if cell != 0 { cell } else { world };
        let count = typed_call!(
            cell_refs::FAMILY,
            0x0055_04e0,
            cell_refs::cell_file::file_count(e, owner)
        );
        if cell == 0 {
            let x = e.mem.f32(moved.addr() + 4);
            gx = grid(e, x);
            let y = e.mem.f32(moved.addr() + 8);
            gy = grid(e, y);
        }
        for index in 0..count {
            let entry = typed_call!(
                FAMILY,
                0x0048_4e60,
                super::tesform::get_file(e, owner, index)
            );
            let file = typed_call!(
                FAMILY,
                0x0047_39b0,
                super::file_records::tes_file_get_thread_safe_file(e, Ptr::new(entry))
            );
            let has_cell = if cell != 0 {
                typed_call!(
                    FAMILY,
                    0x0047_34d0,
                    super::plugin_loading::find_form(e, file.cast(), Ptr::new(cell))
                )
            } else {
                e.call(0x0058_54f0, &args![world, file, gx, gy]).bool()
            };
            if has_cell
                && typed_call!(
                    cell_refs::FAMILY,
                    0x0055_0e10,
                    cell_refs::cell_file::group_holds_form_id(e, file.addr(), id)
                )
            {
                result = load_plugin_reference(e, file);
            }
        }
    }
    if result == 0 {
        e.call(0x005b_5e40, &args![0x0108_0900u32, id, location, gx, gy]);
    } else {
        place_moved(e, result, cell, world);
    }
    Ptr::new(result)
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_9a90,create_saved(Ptr,u32,Ptr)->Ptr),
        entry!(0x0085_9f20,load_moved(Ptr,u32,Ptr)->Ptr),
    ]
}
