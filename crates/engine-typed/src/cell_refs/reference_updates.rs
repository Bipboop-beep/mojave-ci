use super::components::{
    component_base_form as component_base_form_2, component_cell_coordinate,
    component_checked_cast, component_construct_base, component_controller_of,
    component_extra_list, component_first_node, component_is_interior, component_lock_enter,
    component_lock_leave, component_manager_of, component_ni_pointer_get, component_node_item,
    component_node_item_2, component_object, component_parent_cell, component_reference_node,
    component_setting_int as component_setting_uint, component_world_space,
};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_compare_exchange(e: &mut Engine, target: Ptr, old: i32, new: i32) -> i32 {
    e.call(0x00fd_f1bc, &args![target, new, old]).i32()
}

fn component_queue_model(e: &mut Engine, model: u32, parent: Ptr, lod_mult: u32) {
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    let key = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(parent)); inline)).u8());
    let owner = e.mem.u32(FILE_MAP_OWNER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(owner), crate::word_as(model), crate::word_as(key), crate::word_as(parent), crate::word_as(lod_mult), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words owner, model, key, parent, lod_mult, 1u32, 0u32, 0u32);
}

fn component_shadow_scene_node(e: &mut Engine, index: u32) -> u32 {
    const SHADOW_SCENE_NODE_TABLE: u32 = 0x011f_91c8;
    const STRIDE: u32 = 4;
    e.mem
        .u32(SHADOW_SCENE_NODE_TABLE.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 00435e00
pub fn extradataobjects_query(e: &mut Engine, this: Ptr) -> f32 {
    let now = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    let stamp = f32::from_bits(e.mem.u32(this.addr()));
    crate::native::to_float(f64::from(now) - f64::from(stamp))
}

// Typed from 00437f90
pub fn extra_securitron_face_apply_face(e: &mut Engine, this: Ptr, root: Ptr) {
    const FRAME_BYTES: u32 = 0x228;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_120: u32 = 0x120;
    const FIELD_124: u32 = 0x124;
    const SECURITRON_SCREEN_NAME: u32 = 0x0101_5fac;
    const SLOT: u32 = 0x9c;
    const ARGUMENT: u32 = 0x104;
    const SECURITRON_TEXTURE_FORMAT: u32 = 0x0101_5f84;
    const TES: u32 = 0x011d_ea10;
    if root.is_null() {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        let name = Ptr::<()>::new(base);
        let first = base + FIELD_4;
        let second = base + FIELD_C;
        let path = base + FIELD_14;
        let texture = base + FIELD_120;
        let localized = base + FIELD_124;
        let name_text = e
            .call(0x0043_8170, &args![name, SECURITRON_SCREEN_NAME])
            .ptr::<()>();
        let screen = e.vcall(root.addr(), SLOT, &args![name_text]).ptr::<()>();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name)));
        if screen.is_null() {
            return;
        }
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8070, crate::extra_data::classes::first_string_to(e, crate::word_as(this), crate::word_as(first)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80b0, crate::extra_data::classes::second_string_to(e, crate::word_as(this), crate::word_as(second)));
        if (engine_core::typed_call!(crate::magic::FAMILY, 0x0040_48e0, crate::magic::methods::effectitem_query_offset(e, crate::word_as(first))) != 0)
            && (engine_core::typed_call!(crate::magic::FAMILY, 0x0040_48e0, crate::magic::methods::effectitem_query_offset(e, crate::word_as(second))) != 0)
        {
            let second_text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, second)
            );
            let first_text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, first)
            );
            e.call(
                0x0040_6d00,
                &args![
                    path,
                    ARGUMENT,
                    SECURITRON_TEXTURE_FORMAT,
                    first_text,
                    second_text
                ],
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(path), crate::word_as(localized), crate::word_as(ARGUMENT)));
            let tes = e.mem.u32(TES);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(localized), crate::word_as(texture), 0u8, 0u8); words tes, localized, texture, 0u32, 0u32);
        }
        let property_type = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8220, crate::cell_refs::fields::extradataobjects_return_constant(e));
        let property = e
            .call(0x00a5_9d30, &args![screen, property_type])
            .ptr::<()>();
        if !property.is_null() {
            let image = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, texture)
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8230, crate::cell_refs::lifecycle::extradataobjects_update_ni_pointer_assign(e, crate::word_as(property), crate::word_as(image)));
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(second)));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(first)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
    });
}

// Typed from 00439f50
pub fn multibound_matrix_get_axis(e: &mut Engine, matrix: Ptr, index: u32, result: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    for (component, offset) in (0u32..).zip([FIELD_0, FIELD_C, FIELD_18]) {
        let component_address = matrix
            .addr()
            .wrapping_add(offset)
            .wrapping_add(index.wrapping_mul(STRIDE));
        let value = f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(component_address),
        ));
        e.mem.set_f32(result.addr() + (component) * STEP, value);
    }
}

// Typed from 0043a320
pub fn door_teleport_data_get_teleport_world_space(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0;
    let door = e.mem.u32(this.addr());
    if door == 0 {
        return 0;
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
    );
    if cell != 0 {
        return engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        );
    }
    let cell = e.vcall(door + FIELD_18, SLOT, &args![]).u32();
    if cell == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    )
}

// Typed from 0043b410
pub fn model_mod_manual_ref_count(e: &mut Engine, this: Ptr, delta: i32) {
    const I_MANUAL_REF_COUNT: u32 = 8;
    let counter = this.byte_add(I_MANUAL_REF_COUNT);
    let mut current = e.mem.i32(this.byte_add(I_MANUAL_REF_COUNT).addr());
    while component_compare_exchange(e, counter, current, current.wrapping_add(delta)) != current {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fca0,
            crate::dispatch::forward::forward_sleep_import(e, 0u32)
        );
        current = e.mem.i32(this.byte_add(I_MANUAL_REF_COUNT).addr());
    }
}

// Typed from 0043c130
pub fn modelloader_get_tls_queued_flag(e: &mut Engine, _this: Ptr) -> u8 {
    const TLS_QUEUED_FLAG: u32 = 0x25c;
    let address = e.tls() + TLS_QUEUED_FLAG;
    e.mem.u8(address)
}

// Typed from 0043c3f0
pub fn modelloader_set_tls_queued_value(e: &mut Engine, value: u32) {
    const TLS_QUEUED_VALUE: u32 = 0x29c;
    let address = e.tls() + TLS_QUEUED_VALUE;
    e.mem.set_u32(address, value);
}

// Typed from 0043c410
pub fn modelloader_get_tls_queued_value(e: &mut Engine) -> u32 {
    const TLS_QUEUED_VALUE: u32 = 0x29c;
    let address = e.tls() + TLS_QUEUED_VALUE;
    e.mem.u32(address)
}

// Typed from 0043d910
pub fn queued_tree_model_queue_me(e: &mut Engine, this: Ptr) {
    const P_TREE: u32 = 0x4c;
    const FIELD_48: u32 = 0x48;
    const PATH_BUFFER_SIZE: u32 = 0x104;
    const SLOT: u32 = 0x18;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    let tree = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TREE).addr()));
    let icon = tree.byte_add(FIELD_48);
    let text = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(icon))
    );
    if e.mem.u8(text) != 0 {
        e.with_stack(PATH_BUFFER_SIZE, |e, path| {
            e.with_stack(PATH_BUFFER_SIZE, |e, normalized| {
                let tree = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TREE).addr()));
                let icon = tree.byte_add(FIELD_48);
                let directory = e.vcall(icon.addr(), SLOT, &args![]).u32();
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(PATH_BUFFER_SIZE),
                        crate::word_as(directory)
                    )
                );
                let text = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(icon))
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(PATH_BUFFER_SIZE),
                        crate::word_as(text)
                    )
                );
                engine_core::typed_call!(
                    crate::archives::FAMILY,
                    0x00af_4200,
                    crate::archives::paths::data_relative_path(
                        e,
                        crate::word_as(path),
                        crate::word_as(normalized),
                        crate::word_as(PATH_BUFFER_SIZE)
                    )
                );
                let key = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
                let owner = e.mem.u32(FILE_MAP_OWNER);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_36c0, crate::cell_refs::model_requests::model_loader_queue_texture(e, crate::word_as(owner), crate::word_as(normalized), crate::word_as(key), crate::word_as(this)));
            });
        });
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_cb10,
        crate::cell_refs::components::queued_model_queue_me(e, crate::word_as(this))
    );
}

// Typed from 0043e690
pub fn queued_anim_idle_queue_me(e: &mut Engine, this: Ptr) {
    const SP_ANIM_IDLE: u32 = 0x3c;
    const COUNT: u32 = 2;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 2;
    let slot = this.byte_add(SP_ANIM_IDLE);
    if !component_ni_pointer_get(e, slot).is_null() {
        for index in 0..COUNT {
            let idle = component_ni_pointer_get(e, slot);
            if e.inline_helper()
                .call(0x0043_e750, &engine_core::args![idle, index])
                .u32()
                != 0
            {
                let idle = component_ni_pointer_get(e, slot);
                let animation = e
                    .inline_helper()
                    .call(0x0043_e750, &engine_core::args![idle, index])
                    .u32();
                let model = if animation == 0 {
                    0u32
                } else {
                    animation + FIELD_18
                };
                component_queue_model(e, model, this, ARGUMENT);
            }
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1e10,
        crate::cell_refs::methods::queued_kf_queue_me(e, crate::word_as(this))
    );
}

// Typed from 00441290
pub fn modelloader_get_tls_queued_flag_2(e: &mut Engine, _this: Ptr, value: u8) -> u8 {
    const TLS_QUEUED_FLAG: u32 = 0x25c;
    let address = e.tls() + TLS_QUEUED_FLAG;
    let old = e.mem.u8(address);
    e.mem.set_u8(address, value);
    old
}

// Typed from 00441780
pub fn modelloader_initialize_tls_clone_reference(e: &mut Engine, reference: Ptr, node: u32) {
    const TLS_CLONE_REFERENCE: u32 = 0x264;
    const TLS_CLONE_WORD: u32 = 0x260;
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CLONE_REFERENCE, reference.addr());
    e.mem.set_u32(tls + TLS_CLONE_WORD, node);
}

// Typed from 004417c0
pub fn modelloader_clear_tls_clone_reference(e: &mut Engine) {
    const TLS_CLONE_REFERENCE: u32 = 0x264;
    const TLS_CLONE_WORD: u32 = 0x260;
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CLONE_REFERENCE, 0);
    e.mem.set_u32(tls + TLS_CLONE_WORD, 0);
}

// Typed from 00445300
pub fn model_loader_release_model(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    try_remove: u8,
    count: i32,
) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, loaded| {
        e.mem.set_u32(loaded.addr(), 0);
        let model_map = Ptr::<()>::new(e.mem.u32(this.addr()));
        if !super::reference_queries::component_map_find(e, model_map, name, loaded) {
            return;
        }
        let model = e.mem.u32(loaded.addr());
        if count == 1 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_acb0,
                crate::cell_refs::methods::modelloader_call_member_interlocked_decrement(
                    e,
                    crate::word_as(model)
                )
            );
        } else {
            let delta = (i32::from(i16::from_le_bytes([
                count.to_le_bytes()[0],
                count.to_le_bytes()[1],
            ])))
            .wrapping_neg();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_b410,
                crate::cell_refs::reference_updates::model_mod_manual_ref_count(
                    e,
                    crate::word_as(model),
                    crate::word_as(delta)
                )
            );
        }
        if try_remove != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8920,
                crate::cell_refs::components::model_loader_try_and_remove_model(
                    e,
                    crate::word_as(this),
                    crate::word_as(model),
                    crate::word_as(name)
                )
            );
        }
    });
}

// Typed from 004457d0
pub fn model_loader_queue_creature_parts(
    e: &mut Engine,
    this: Ptr,
    model: Ptr,
    key: u32,
    parent: Ptr,
    actor: Ptr,
) {
    const SOURCE_TYPE: u32 = 0x0118_31e8;
    const CREATURE_TYPE: u32 = 0x0118_3a00;
    const FIELD_114: u32 = 0x114;
    const SLOT: u32 = 0x14;
    const PATH_BUFFER_SIZE: u32 = 0x104;
    const BACKSLASH: u32 = 0x5c;
    const FIELD_1: u32 = 1;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 6;
    let creature = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(model),
            0u32,
            crate::word_as(SOURCE_TYPE),
            crate::word_as(CREATURE_TYPE),
            0u32
        )
    ))
    .ptr::<()>();
    if creature.is_null() {
        return;
    }
    let part = creature.addr() + FIELD_114;
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, part)
    );
    let model_path = e.vcall(model.addr(), SLOT, &args![]).u32();
    e.with_stack(PATH_BUFFER_SIZE, |e, directory| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(directory),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(model_path)
            )
        );
        let separator = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(directory),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        if separator != 0 {
            e.mem.set_u8(separator + FIELD_1, 0);
        }
        let entries = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(part))
        )
        .addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_63b0, crate::cell_refs::model_requests::queue_models(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(list)), crate::word_as(Ptr::<()>::new(entries)), crate::word_as(key), crate::word_as(parent), crate::word_as(directory.addr())); inline);
        if actor.is_null() {
            return;
        }
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(actor)
            )
        );
        let first = e.with_stack(FRAME_BYTES, |e, float_out| {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004c_7400, crate::forms::actor_inventory::best_weapon(e, crate::word_as(changes), crate::word_as(creature), crate::word_as(float_out), crate::word_as(ARGUMENT), crate::word_as(0u32)); words changes, creature, float_out, ARGUMENT, 0u32)).u32()
        });
        if first != 0 {
            let queued = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, first)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4d40,
                crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes_3(
                    e,
                    crate::word_as(this),
                    crate::word_as(queued),
                    crate::word_as(key),
                    crate::word_as(parent),
                    crate::word_as(actor)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(Ptr::<()>::new(first)),
                    1u32
                )
            );
        }
        let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004c_6f60, crate::forms::actor_inventory::best_ammunition(e, crate::word_as(changes), crate::word_as(creature), crate::word_as(0u32)))).u32();
        if second != 0 {
            let queued = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, second)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4d40,
                crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes_3(
                    e,
                    crate::word_as(this),
                    crate::word_as(queued),
                    crate::word_as(key),
                    crate::word_as(parent),
                    crate::word_as(actor)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(Ptr::<()>::new(second)),
                    1u32
                )
            );
        }
    });
}

// Typed from 00451cf0
pub fn tes_update_grid_lights(e: &mut Engine, this: Ptr) {
    const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
    const P_GRID_CELL_A: u32 = 8;
    const FIELD_1: u32 = 1;
    let mut x = 0u32;
    while x < component_setting_uint(e, SETTING_GRIDS_TO_LOAD) {
        let mut y = 0u32;
        while y < component_setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let grid_cells = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GRID_CELL_A).addr()));
            let slot = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x004b_a490,
                crate::multibound::getters::grid_cell(
                    e,
                    crate::word_as(grid_cells),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            );
            let cell = e.mem.u32(slot);
            if (cell != 0)
                && engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
            {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ba80, crate::cell_refs::reference_updates::tes_object_cell_attach_lights(e, crate::word_as(cell), 1u8); words cell, 1u32);
            }
            y += FIELD_1;
        }
        x += FIELD_1;
    }
    let shadow_scene_node = component_shadow_scene_node(e, 0);
    engine_core::typed_call!(crate::scene_node::FAMILY, 0x00b5_ddb0, crate::scene_node::lists::queue_all_updates(e, crate::word_as(shadow_scene_node), 1u8, 1u8); words shadow_scene_node, 1u32, 1u32);
}

// Typed from 0049fc80
pub fn destruct(e: &mut Engine, _this: Ptr, array: Ptr, count: u32) {
    const STRIDE: u32 = 0x10;
    const SLOT: u32 = 0;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let element = array.addr().wrapping_add(index.wrapping_mul(STRIDE));
        e.vcall(element, SLOT, &args![0u32]);
        index += FIELD_1;
    }
}

// Typed from 004a4260
pub fn query_elapsed_ticks(e: &mut Engine, this: Ptr) -> f32 {
    const TICK_SCALE: u32 = 0x0101_e5a0;
    let ticks = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6be0,
        crate::dispatch::forward::bgsdestructibleobjectform_forward_2(e, crate::word_as(this))
    );
    let factor = e.mem.f64(TICK_SCALE);
    (x87_step(f64::from(ticks)) * factor).single()
}

// Typed from 004a4ac0
pub fn bgsprimitive_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BGS_PRIMITIVE_VTABLE: u32 = 0x0101_e72c;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const AT: u32 = 0x24;
    const AT_2: u32 = 0x28;
    const AT_3: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 7;
    let t = this.addr();
    e.mem.set_u32(t, BGS_PRIMITIVE_VTABLE);
    let zero = crate::native::to_float(0.0f64).to_bits();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(t + FIELD_8),
            crate::word_as(zero),
            crate::word_as(zero),
            crate::word_as(zero),
            crate::word_as(zero)
        )
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, t + FIELD_18)
    );
    for at in [AT, AT_2, AT_3] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(t + at),
                engine_core::Ptr::new(0)
            )
        );
    }
    for at in [AT, AT_3, AT_2] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + at),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.mem.set_u32(t + FIELD_30, VALUE);
    this
}

// Typed from 004a4e90
pub fn bgsprimitive_query_point3_scaled(e: &mut Engine, kind: u32, size: Ptr, word: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FLOAT_TWO: u32 = 0x0101_62c0;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    let s = size.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let point = frame.addr();
        let scaled = point + FIELD_8;
        let half_size = point + FIELD_14;
        let two = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_TWO));
        match kind {
            1 => {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(s),
                        crate::word_as(scaled),
                        crate::word_as(two)
                    )
                );
                e.inline_helper()
                    .call(0x004a_5040, &args![Ptr::<()>::new(scaled), word])
                    .u32()
            }
            CASE => {
                let first = engine_core::x87::x87_quiet_bits(e.mem.u32(s));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_5100,
                    crate::cell_refs::primitive::fn_004a5100(
                        e,
                        crate::word_as(first),
                        crate::word_as(word)
                    )
                )
            }
            CASE_2 => {
                let x = engine_core::x87::x87_quiet_bits(e.mem.u32(s));
                let z = engine_core::x87::x87_quiet_bits(e.mem.u32(s + FIELD_8));
                let made = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(point),
                        crate::word_as(x),
                        crate::word_as(z)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4f40,
                    crate::cell_refs::reference_updates::bgsprimitive_initialize_offset(
                        e,
                        crate::word_as(Ptr::<()>::new(made)),
                        crate::word_as(Ptr::<()>::new(half_size)),
                        crate::word_as(f32::from_bits(two))
                    ); inline);
                e.inline_helper()
                    .call(0x004a_4f80, &args![Ptr::<()>::new(half_size), word])
                    .u32()
            }
            _ => 0,
        }
    })
}

// Typed from 004a4f40
pub fn bgsprimitive_initialize_offset(e: &mut Engine, this: Ptr, out: Ptr, scale: f32) -> Ptr {
    const FIELD_4: u32 = 4;
    let x = e.mem.u32(this.addr());
    let y = e.mem.u32(this.addr() + FIELD_4);
    let x = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(x),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(scale.to_bits())))
        .wide(),
    )
    .to_bits();
    let y = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(y),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(scale.to_bits())))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(out.addr(), x);
    e.mem.set_u32(out.addr() + FIELD_4, y);
    out
}

// Typed from 004a7040
pub fn bgsprimitive_q_multi_bound_radius(e: &mut Engine, this: Ptr) -> f64 {
    const FIELD_18: u32 = 0x18;
    engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(this.byte_add(FIELD_18))); registers this.byte_add(FIELD_18)).f64()
}

// Typed from 004a7800
pub fn bgsprimitive_invoke_color_set(e: &mut Engine, this: Ptr) {
    let zero = crate::native::to_float(0.0f64).to_bits();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(this),
            crate::word_as(zero),
            crate::word_as(zero),
            crate::word_as(zero),
            crate::word_as(zero)
        )
    );
}

// Typed from 004aaf30
pub fn bipedanim_get_slot_count(e: &mut Engine, this: Ptr, form: Ptr) -> Ptr {
    const SLOT_COUNT: u32 = 0x14;
    if form.is_null() {
        return Ptr::<()>::NULL;
    }
    for slot in 0..SLOT_COUNT {
        let candidate = component_object(this, slot);
        if (Ptr::<()>::new(e.mem.u32(candidate.addr()))) == form {
            return candidate;
        }
    }
    Ptr::<()>::NULL
}

// Typed from 004aaf90
pub fn bipedanim_invoke_slot_count(e: &mut Engine, this: Ptr, form: Ptr) {
    const SLOT_COUNT: u32 = 0x14;
    if form.is_null() {
        return;
    }
    for slot in 0..SLOT_COUNT {
        if (Ptr::<()>::new(e.mem.u32(component_object(this, slot).addr()))) == form {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_aff0, crate::cell_refs::operations::bipedanim_invoke_objects_offset(e, crate::word_as(this), crate::word_as(slot), crate::word_as(1u8), crate::word_as(Ptr::<()>::NULL)); words this, slot, 1u8, Ptr::<()>::NULL);
        }
    }
}

// Typed from 004d5ad0
pub fn test_string_copy_into(e: &mut Engine, path: Ptr) -> bool {
    const FRAME_BYTES: u32 = 0x10c;
    const ARGUMENT: u32 = 0x104;
    const ARGUMENT_2: u32 = 0x2e;
    const FORMAT_LIP: u32 = 0x0102_09b0;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let text = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, path)
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(ARGUMENT),
                crate::word_as(text)
            )
        );
        let dot = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(buffer),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        if dot == 0 {
            return false;
        }
        e.mem.set_u8(dot, 0);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![path, FORMAT_LIP, buffer]); words path, FORMAT_LIP, buffer);
        true
    })
}

// Typed from 004d9910
pub fn rag_doll_data_update_reference_from_data(e: &mut Engine, this: Ptr, reference: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xc;
    const SLOT_2: u32 = 0x100;
    const SLOT_3: u32 = 0x1f4;
    const FRAME_BYTES_2: u32 = 0x24;
    const FRAME_BYTES_3: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, placed| {
        e.mem.set_u32(placed.addr(), 0);
        let mut clean = 1u8;
        if ((!reference.is_null()) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_fcd0, crate::dispatch::scene::reference_3d(e, crate::word_as(reference))).addr() != 0))
            && (e.mem.u8(this.addr()) != 0)
        {
            let root = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_fcd0, crate::dispatch::scene::reference_3d(e, crate::word_as(reference))).addr();
            let object = if root != 0 {
                e.vcall(root, SLOT, &args![]).u32()
            } else {
                0u32
            };
            if e.vcall(reference.addr(), SLOT_2, &args![]).bool() {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_a230, crate::cell_refs::reference_updates::ragdolldata_invoke_compare_439090(e, crate::word_as(this), crate::word_as(reference)));
            }
            clean = e.inline_helper().call(0x004d_9dc0, &args![this, Ptr::<()>::new(object), placed])
                .u8();
            if root != 0 {
                let position = e.vcall(reference.addr(), SLOT_3, &args![]).u32();
                let node = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(root))).addr();
                let mut move_root = true;
                if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(node), crate::word_as(position))) {
                    move_root = e.with_stack(FRAME_BYTES_2, |e, matrix| {
                        let orientation = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0056_fa00, crate::refr_3d::collision::tes_object_refr_get_orientation(e, crate::word_as(reference), crate::word_as(matrix))).addr();
                        let rotation = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(root)));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_9ab0, crate::cell_refs::operations::ragdolldata_test(e, crate::word_as(Ptr::<()>::new(rotation)), crate::word_as(Ptr::<()>::new(orientation))))
                    });
                }
                if move_root {
                    let position = e.vcall(reference.addr(), SLOT_3, &args![]).u32();
                    engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(root), crate::word_as(position)));
                    e.with_stack(FRAME_BYTES_2, |e, matrix| {
                        let orientation = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0056_fa00, crate::refr_3d::collision::tes_object_refr_get_orientation(e, crate::word_as(reference), crate::word_as(matrix))).addr();
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(root), crate::word_as(orientation)));
                    });
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_bd00, crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, crate::word_as(root), crate::word_as(1u32)); words root, 1u32);
                    e.with_stack(FRAME_BYTES_3, |e, update| {
                        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words update, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
                        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(root), crate::word_as(update)));
                    });
                }
            }
            if clean == 0 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a350, crate::havok::display_streams::bhk_world_set_motion(e, crate::word_as(object), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(1u32)); words object, 1u32, 1u32, 0u32, 1u32);
            }
        }
        let count = u32::from(e.mem.u8(this.addr()));
        (e.mem.u32(placed.addr()) == count) && (clean != 0)
    })
}

// Typed from 004d9ae0
pub fn ni_matrix3_operator_eq(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let mine = f32::from_bits(e.mem.u32(this.addr() + VALUE * i));
        let theirs = f32::from_bits(e.mem.u32(other.addr() + VALUE * i));
        if theirs != mine {
            return false;
        }
    }
    true
}

// Typed from 004dc2d0
pub fn renderer_initialize_gamma(e: &mut Engine, gamma: f32) {
    const GAMMA: u32 = 0x0118_945c;
    const ZERO: u32 = 0x0101_2060;
    const GAMMA_CHANGED: u32 = 0x011c_6fb8;
    const GAMMA_COPY: u32 = 0x011a_d83c;
    let stored = e.mem.f32(GAMMA);
    if stored != gamma {
        let zero = e.mem.f64(ZERO);
        if f64::from(gamma) > zero {
            e.mem.set_f32(GAMMA, gamma);
            e.mem.set_u8(GAMMA_CHANGED, 1u8);
            e.mem.set_f32(GAMMA_COPY, gamma);
        }
    }
}

// Typed from 004dcbe0
pub fn renderer_get_case(_e: &mut Engine, index: u32) -> u32 {
    const CASE: u32 = 0xb;
    const VALUE: u32 = 0x13;
    const CASE_2: u32 = 0xc;
    const VALUE_2: u32 = 0x6f;
    const CASE_3: u32 = 0xd;
    const VALUE_3: u32 = 0x70;
    const CASE_4: u32 = 0xe;
    const VALUE_4: u32 = 0x24;
    const CASE_5: u32 = 0xf;
    const CASE_6: u32 = 0x12;
    const VALUE_5: u32 = 0x62;
    match index {
        0 => 0,
        1..=CASE => VALUE + index,
        CASE_2 => VALUE_2,
        CASE_3 => VALUE_3,
        CASE_4 => VALUE_4,
        CASE_5..=CASE_6 => VALUE_5 + index,
        _ => 0,
    }
}

// Typed from 004e4450
pub fn teswater_query_crt_ceil(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9e10,
        crate::crt::arith::ceil(e, f64::from(value))
    ))
}

// Typed from 004e4490
pub fn teswater_query_crt_cos(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f30,
        crate::crt::trig::cos(e, f64::from(value))
    ))
}

// Typed from 004e44d0
pub fn teswater_query_crt_sin(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_a060,
        crate::crt::trig::sin(e, f64::from(value))
    ))
}

// Typed from 004e44f0
pub fn bs_wrap(e: &mut Engine, value: Ptr, low: f32, high: f32) {
    if high < low {
        return;
    }
    let current = e.mem.f32(value.addr());
    if high < current {
        let range = crate::native::to_float(f64::from(high) - f64::from(low));
        let offset = crate::native::to_float(f64::from(current) - f64::from(low));
        let remainder = e
            .call(0x004b_1520, &engine_core::args![offset, range])
            .f64();
        e.mem.set_f32(
            value.addr(),
            (x87_step(remainder) + f64::from(low)).single(),
        );
    } else {
        if current < low {
            let range = crate::native::to_float(f64::from(high) - f64::from(low));
            let offset = crate::native::to_float(f64::from(current) - f64::from(low));
            let remainder = e
                .call(0x004b_1520, &engine_core::args![offset, range])
                .f64();
            e.mem.set_f32(
                value.addr(),
                (x87_step(remainder) + f64::from(high)).single(),
            );
        }
    }
}

// Typed from 004e7530
pub fn divide_point_components(e: &mut Engine, this: u32, divisor: f32) -> u32 {
    const FIELD_4: u32 = 4;
    let x = crate::native::to_float(f64::from(e.mem.f32(this)) / f64::from(divisor));
    e.mem.set_f32(this, x);
    let y = crate::native::to_float(f64::from(e.mem.f32(this + FIELD_4)) / f64::from(divisor));
    e.mem.set_f32(this + FIELD_4, y);
    this
}

// Typed from 004e7560
pub fn teswater_unitize(e: &mut Engine, this: u32) -> f32 {
    const LENGTH_LIMIT: u32 = 0x0101_7cf8;
    const FIELD_4: u32 = 4;
    let length = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, crate::word_as(this))
    );
    let limit = e.mem.f64(LENGTH_LIMIT);
    if ((f64::from(length)) <= limit) || length.is_nan() {
        e.mem.set_f32(this, 0.0f32);
        e.mem.set_f32(this + FIELD_4, 0.0f32);
        return 0.0f32;
    }
    let inverse = crate::native::to_float(1.0f64 / f64::from(length));
    let x = crate::native::to_float(f64::from(e.mem.f32(this)) * f64::from(inverse));
    e.mem.set_f32(this, x);
    let y = crate::native::to_float(f64::from(e.mem.f32(this + FIELD_4)) * f64::from(inverse));
    e.mem.set_f32(this + FIELD_4, y);
    length
}

// Typed from 004e8880
pub fn teswater_get_offset_2(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let x = {
        let a = e.mem.f32(this);
        let b = e.mem.f32(other);
        crate::native::to_float(f64::from(a) - f64::from(b))
    };
    let y = {
        let a = e.mem.f32(this + FIELD_4);
        let b = e.mem.f32(other + FIELD_4);
        crate::native::to_float(f64::from(a) - f64::from(b))
    };
    e.mem.set_f32(out, x);
    e.mem.set_f32(out + FIELD_4, y);
    out
}

// Typed from 004e88d0
pub fn teswater_get_offset_3(e: &mut Engine, this: u32, other: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let x = crate::native::to_float(f64::from(e.mem.f32(this)) + f64::from(e.mem.f32(other)));
    e.mem.set_f32(this, x);
    let y = crate::native::to_float(
        f64::from(e.mem.f32(this + FIELD_4)) + f64::from(e.mem.f32(other + FIELD_4)),
    );
    e.mem.set_f32(this + FIELD_4, y);
    this
}

// Typed from 004e8910
pub fn teswater_get_offset_4(e: &mut Engine, this: u32, other: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let x = {
        let a = e.mem.f32(this);
        let b = e.mem.f32(other);
        crate::native::to_float(f64::from(a) - f64::from(b))
    };
    e.mem.set_f32(this, x);
    let y = {
        let a = e.mem.f32(this + FIELD_4);
        let b = e.mem.f32(other + FIELD_4);
        crate::native::to_float(f64::from(a) - f64::from(b))
    };
    e.mem.set_f32(this + FIELD_4, y);
    this
}

// Typed from 004ed230
pub fn teswater_get_step(e: &mut Engine, this: u32, offset: u32, a: f32, b: f32) -> f32 {
    const STEP: u32 = 0xe0;
    const COLOR_STEP_SCALE: u32 = 0x0102_31e8;
    let byte = e.mem.u8(this.wrapping_add(offset).wrapping_add(STEP));
    let scale = e.mem.f64(COLOR_STEP_SCALE);
    (((x87_step(f64::from(byte)) * scale) * (x87_step(f64::from(a)) - f64::from(b))) + f64::from(b))
        .single()
}

// Typed from 00528620
pub fn exteriorcellloader_update_offset(e: &mut Engine, _loader: Ptr, data: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
    const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;
    const FRAME_BYTES: u32 = 8;
    const RECORD: u32 = 0x011c_7adc;
    const FIELD_10: u32 = 0x10;
    if data.is_null() {
        return;
    }
    let x = e.mem.u32(data.addr());
    let y = e.mem.u32(data.addr() + FIELD_4);
    let worldspace = e.mem.u32(data.addr() + FIELD_8);
    let mut cell = e.mem.u32(data.addr() + FIELD_C);
    if cell == 0 {
        cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_5b30,
            crate::cell_refs::reference_queries::tes_world_space_load_cell(
                e,
                crate::word_as(worldspace),
                crate::word_as(x),
                crate::word_as(y)
            )
        ))
        .u32();
        e.mem.set_u32(data.addr() + FIELD_C, cell);
    }
    if cell == 0 {
        let handler = e.mem.u32(DATA_HANDLER_GLOBAL);
        cell = e
            .call(0x0046_1330, &args![handler, 0u32, x, y, worldspace])
            .u32();
        e.mem.set_u32(data.addr() + FIELD_C, cell);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5cf0,
        crate::cell_refs::cell_state::tes_object_cell_load_3d(e, crate::word_as(cell))
    );
    let land = e
        .call(0x0054_6fb0, &engine_core::args![cell])
        .ptr::<()>()
        .addr();
    if land != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_5b90, crate::cell_refs::tesland::tes_object_land_load_vertices(e, crate::word_as(land), true); words land, 1u32);
        let tes = e.mem.u32(TES_SINGLETON_GLOBAL);
        let water_present = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8790,
            crate::cell_refs::fields::exteriorcellloader_read_u8_at_60(
                e,
                crate::word_as(Ptr::<()>::new(tes))
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_fa40,
            crate::cell_refs::world_terrain::build_border(
                e,
                crate::word_as(land),
                crate::word_as(u32::from(water_present))
            )
        ; words land, u32::from(water_present));
    }
    if !(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1cd0,
        crate::cell_refs::fields::tes_read_u8_at_54(e, crate::word_as(cell))
    ) != 0)
    {
        e.with_stack(FRAME_BYTES, |e, heights| {
            let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_6fb0, crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(cell)))).ptr::<()>().addr();
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_f440, crate::cell_refs::world_terrain::get_min_max_land_height(e, crate::word_as(land), crate::word_as(heights)));
            let water_height = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)));
            let minimum_height = e.mem.f32(heights.addr());
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1250, crate::cell_refs::methods::tes_clear_offset(e, crate::word_as(cell), crate::word_as(u32::from(minimum_height < water_height))); words cell, u32::from(minimum_height < water_height));
        });
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(RECORD))
        );
        if ((e.mem.u8(setting) != 0)
            && engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            ))
            && (!(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1cd0,
                crate::cell_refs::fields::tes_read_u8_at_54(e, crate::word_as(cell))
            ) != 0))
        {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0049_c860, crate::cell_refs::reference_lifecycle::bg_auto_water_generate_placeable_water_for_cell(e, crate::word_as(cell)));
        }
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_1f30, crate::ai::fields::playercharacter_write_u8_at_54(e, crate::word_as(cell), 1u8); words cell, 1u32);
    }
    e.mem.set_u8(data.addr() + FIELD_10, 1);
}

// Typed from 0053d2e0
pub fn tesland_test_coord_data_size(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    out_position: Ptr,
    out_normal: Ptr,
) -> bool {
    const COORD_DATA_SIZE: u32 = 0x50;
    e.with_stack(COORD_DATA_SIZE, |e, info| {
        e.inline_helper()
            .call(0x0053_a510, &engine_core::args![info])
            .ptr::<()>();
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, crate::word_as(this), crate::word_as(info), crate::word_as(position), crate::word_as(false)); inline)).bool()
        {
            return false;
        }
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_caf0, crate::cell_refs::world_terrain::vertex_position_and_normal(e, crate::word_as(this), crate::word_as(info), crate::word_as(out_position), crate::word_as(out_normal)); inline)).bool()
    })
}

// Typed from 0053e210
pub fn tesland_query_coord_data_size(e: &mut Engine, this: Ptr, position: Ptr) -> u8 {
    const COORD_DATA_SIZE: u32 = 0x50;
    const QUADRANT: u32 = 0x18;
    const NEAREST_VERTEX: u32 = 0x3c;
    e.with_stack(COORD_DATA_SIZE, |e, info| {
        e.inline_helper()
            .call(0x0053_a510, &engine_core::args![info])
            .ptr::<()>();
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, crate::word_as(this), crate::word_as(info), crate::word_as(position), crate::word_as(false)); inline)).bool()
        {
            return 0;
        }
        let quadrant = e.mem.i32(info.byte_add(QUADRANT).addr());
        let vertex = e.mem.i32(info.byte_add(NEAREST_VERTEX).addr());
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_e260,
            crate::cell_refs::components::tesland_get_p_loaded_data(
                e,
                crate::word_as(this),
                crate::word_as(quadrant),
                crate::word_as(vertex)
            )
        )
    })
}

// Typed from 00543ab0
pub fn tes_object_cell_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const RTTI_CELL: u32 = 0x0118_3fb4;
    const P_CELL_DATA: u32 = 0x48;
    const F_WATER_HEIGHT: u32 = 0x50;
    const ARGUMENT: u32 = 0x2c;
    const ARGUMENT_2: u32 = 0xc;
    const I_LIGHTING_TEMPLATE_INHERITANCE_FLAGS: u32 = 0xdc;
    const WATER_NOISE_TEXTURE_OFFSET: u32 = 0x58;
    const SLOT: u32 = 8;
    let cell = this;
    let source_cell = component_checked_cast(e, source, RTTI_CELL);
    if source_cell.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source_cell)
        )
    );
    let source_list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(source_cell))
    ))
    .ptr::<()>();
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_1ec0,
        crate::extra_data::copy::copy_list(e, crate::word_as(list), crate::word_as(source_list))
    );
    let _ = component_is_interior(e, cell);
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_DATA).addr()));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(data))
    );
    e.mem
        .set_u32(this.byte_add(P_CELL_DATA).addr(), (Ptr::<()>::NULL).addr());
    let flags = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_3c30,
        crate::cell_refs::records::get_tes_object_cell_c_cell_flags(e, crate::word_as(source_cell))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1310, crate::forms::unplaced_members::set_byte_24(e, crate::word_as(this), crate::word_as(u32::from(flags))); words this, u32::from(flags));
    let height = e.mem.f32(source_cell.addr() + F_WATER_HEIGHT);
    e.mem.set_f32(this.byte_add(F_WATER_HEIGHT).addr(), height);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_4630,
        crate::cell_refs::cell_state::tes_object_cell_create_cell_data(e, crate::word_as(this))
    );
    if component_is_interior(e, cell) {
        let to = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4600,
            crate::cell_refs::components::tesobjectcell_query_p_cell_data(e, crate::word_as(this))
        )
        .addr();
        let from = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4600,
            crate::cell_refs::components::tesobjectcell_query_p_cell_data(
                e,
                crate::word_as(source_cell)
            )
        )
        .addr();
        if (to != 0) && (from != 0) {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(to),
                    crate::word_as(from),
                    crate::word_as(ARGUMENT)
                )
            );
        }
    } else {
        let to = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_45d0,
            crate::game_update::frame::cell_exterior_data(e, crate::word_as(this))
        );
        let from = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_45d0,
            crate::game_update::frame::cell_exterior_data(e, crate::word_as(source_cell))
        );
        if (to != 0) && (from != 0) {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(to),
                    crate::word_as(from),
                    crate::word_as(ARGUMENT_2)
                )
            );
        }
    }
    let template = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(
            e,
            crate::word_as(source_cell)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b60,
        crate::cell_refs::records::set_tes_object_cell_p_lighting_template(
            e,
            crate::word_as(this),
            crate::word_as(template)
        )
    );
    let inheritance = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_7280,
        crate::animation::idle_save::sequence_map_of(e, crate::word_as(source_cell))
    )
    .addr();
    e.mem.set_u32(
        this.byte_add(I_LIGHTING_TEMPLATE_INHERITANCE_FLAGS).addr(),
        inheritance,
    );
    e.vcall(
        this.addr() + WATER_NOISE_TEXTURE_OFFSET,
        SLOT,
        &args![source_cell.addr() + WATER_NOISE_TEXTURE_OFFSET],
    );
}

// Typed from 00543df0
pub fn tesobjectcell_test_form_belongs_in_group_interior(
    e: &mut Engine,
    this: Ptr,
    header: Ptr,
    with_children: u8,
    strict: u8,
) -> bool {
    const GROUP_TAG: u32 = 0x0118_7020;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x110;
    const CASE: u32 = 2;
    const CASE_2: u32 = 4;
    const CASE_3: u32 = 3;
    const CASE_4: u32 = 5;
    let cell = this;
    if header.is_null() || e.mem.u32(header.addr()) != e.mem.u32(GROUP_TAG) {
        return false;
    }
    let world = component_world_space(e, cell);
    let label = e.mem.u32(header.addr() + FIELD_8);
    match e.mem.u32(header.addr() + FIELD_C) {
        0 => {
            if with_children != 0 {
                if component_is_interior(e, cell) {
                    return e
                        .call(
                            0x0048_54e0,
                            &args![this, header, u32::from(with_children), u32::from(strict)],
                        )
                        .bool();
                }
                return e
                    .vcall(
                        world.addr(),
                        SLOT,
                        &args![header, u32::from(with_children), u32::from(strict)],
                    )
                    .bool();
            }
            false
        }
        1 => {
            ((!component_is_interior(e, cell))
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5be0,
                    crate::forms::tesform::same_low_id(
                        e,
                        crate::word_as(world),
                        crate::word_as(label)
                    )
                ))
                && ((with_children != 0)
                    || super::reference_lifecycle::component_persistent_flag(e, cell))
        }
        CASE | CASE_2 => {
            ((!super::reference_lifecycle::component_persistent_flag(e, cell))
                && (with_children != 0))
                && (label == engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_41b0, crate::cell_refs::cell_state::cell_block_key(e, crate::word_as(this)); inline)).u32())
        }
        CASE_3 | CASE_4 => {
            (!super::reference_lifecycle::component_persistent_flag(e, cell))
                && (label == engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4210, crate::cell_refs::cell_state::cell_sub_block_key(e, crate::word_as(this)); inline)).u32())
        }
        _ => false,
    }
}

// Typed from 005471e0
pub fn tes_object_cell_get_water_height(e: &mut Engine, this: Ptr) -> f32 {
    const LOWEST_FLOAT: u32 = 0x0101_5f5c;
    const F_WATER_HEIGHT: u32 = 0x50;
    const UNSET_WATER_HEIGHT_DOUBLE: u32 = 0x0102_31b0;
    if (!engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0045_18e0,
        crate::scene::frame::cell_has_water(e, crate::word_as(this))
    )) || component_is_interior(e, this)
    {
        return e.mem.f32(LOWEST_FLOAT);
    }
    let height = e.mem.f32(this.byte_add(F_WATER_HEIGHT).addr());
    let unset = e.mem.f64(UNSET_WATER_HEIGHT_DOUBLE);
    if f64::from(height) != unset {
        return height;
    }
    let world = component_world_space(e, this);
    if world.is_null() {
        0.0f32
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_36e0,
            crate::cell_refs::tes::fn_004536e0(e, crate::word_as(world))
        )
    }
}

// Typed from 00553380
pub fn tesobjectcell_invoke_memory_manager_get(e: &mut Engine, pointer: u32) {
    if pointer != 0 {
        let distance = u32::from(e.mem.u8(pointer.wrapping_sub(1)));
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        e.call(0x00aa_4060, &args![manager, pointer.wrapping_sub(distance)]);
    }
}

// Typed from 0055d230
pub fn tesobjectrefr_test_get_data(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT: u32 = 0x1c;
    const EXTRA_OFFSET: u32 = 0x44;
    let me = this.addr();
    let other =
        super::reference_queries::component_form_cast(e, other.addr(), TYPE_TES_OBJECT_REFR);
    if other == 0 {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    let other_data = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(other))
    );
    if engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(me + FIELD_20),
            crate::word_as(other_data),
            crate::word_as(ARGUMENT)
        )
    ) != 0
    {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let theirs = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(other))
    );
    if mine != theirs {
        return true;
    }
    let other_extra = component_extra_list(e, other);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_27e0,
        crate::extra_data::copy::compare_list(
            e,
            crate::word_as(me + EXTRA_OFFSET),
            crate::word_as(other_extra)
        )
    ) {
        return true;
    }
    let mine = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_8040,
        crate::forms::media::level_float(e, crate::word_as(this))
    ));
    let theirs = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_8040,
        crate::forms::media::level_float(e, crate::word_as(other))
    ));
    mine != theirs
}

// Typed from 0055d420
pub fn tesobjectrefr_invoke_slot(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0xc8;
    if (!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )) && (flag != 0)
    {
        let cell = super::reference_queries::component_save_parent_cell(e, this);
        if cell != 0 {
            e.vcall(cell, SLOT, &args![1u32]);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4730, crate::forms::tesform::set_listed_flag(e, crate::word_as(this), crate::word_as(u32::from(flag))); words this, u32::from(flag));
}

// Typed from 0055e230
pub fn tesobjectrefr_set_zero_double(e: &mut Engine, speed: f32) {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const RUNNING_SPEED: u32 = 0x0126_7bc4;
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(speed) > zero {
        e.mem.set_f32(RUNNING_SPEED, speed);
    }
}

// Typed from 0055e4d0
pub fn tesobjectrefr_test_get_ref_persists(
    e: &mut Engine,
    this: Ptr,
    group: Ptr,
    first_flag: u8,
    second_flag: u8,
) -> bool {
    const GROUP_DATA_VTABLE_PTR: u32 = 0x0118_7020;
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 6;
    const LIMIT_2: u32 = 7;
    const LIMIT_3: u32 = 9;
    const FIELD_8: u32 = 8;
    const LIMIT_4: u32 = 8;
    const SLOT: u32 = 0x110;
    if group.is_null() || e.mem.u32(group.addr()) != e.mem.u32(GROUP_DATA_VTABLE_PTR) {
        return false;
    }
    let cell = super::reference_queries::component_save_parent_cell(e, this);
    let kind = e.mem.u32(group.addr() + FIELD_C);
    if (kind == LIMIT) || ((kind > LIMIT_2) && (kind <= LIMIT_3)) {
        if (kind == LIMIT) && (first_flag == 0) {
            return false;
        }
        let form_id = e.mem.u32(group.addr() + FIELD_8);
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5be0,
            crate::forms::tesform::same_low_id(e, crate::word_as(cell), crate::word_as(form_id))
        ) {
            return false;
        }
        if (second_flag == 0) || ((e.mem.u32(group.addr() + FIELD_C)) == LIMIT) {
            return true;
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
        ) {
            (e.mem.u32(group.addr() + FIELD_C)) == LIMIT_4
        } else {
            (e.mem.u32(group.addr() + FIELD_C)) == LIMIT_3
        }
    } else {
        if first_flag != 0 {
            e.vcall(
                cell,
                SLOT,
                &args![group, u32::from(first_flag), u32::from(second_flag)],
            )
            .bool()
        } else {
            false
        }
    }
}

// Typed from 0055fdb0
pub fn tesobjectrefr_query_manager_has_sequences(e: &mut Engine, manager: Ptr) -> u16 {
    const VALUE: u16 = 2;
    const FIELD_1: u32 = 1;
    let manager = manager.addr();
    let mut size = VALUE;
    if (manager != 0)
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_05a0,
            crate::animation::bip::controller_active(e, crate::word_as(manager))
        ))
        .bool()
    {
        let mut index = 0u32;
        while index
            < engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_5d00,
                crate::animation::controllers::sequence_count(e, crate::word_as(manager))
            )
        {
            let sequence = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0049_5d20,
                crate::game_update::cell_frame::manager_sequence_at(
                    e,
                    crate::word_as(manager),
                    crate::word_as(index)
                )
            );
            if (sequence != 0)
                && (engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0080_41a0,
                    crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                ) != 0)
            {
                size = size.wrapping_add(1);
                let name = super::reference_queries::component_sequence_name(e, sequence);
                let length = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(name))
                );
                size = size.wrapping_add(u16::from_le_bytes([
                    length.to_le_bytes()[0],
                    length.to_le_bytes()[1],
                ]));
                size = size.wrapping_add(engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x004e_fb10,
                    crate::animation::anim_group_sequence::save_size_this(
                        e,
                        crate::word_as(sequence)
                    )
                ));
            }
            index += FIELD_1;
        }
    }
    size
}

// Typed from 00563530
pub fn tesobjectrefr_test_extra_get_last_sequence(e: &mut Engine, this: Ptr) -> bool {
    const P_LOADED_DATA: u32 = 0x64;
    const LOADED_DATA_3D_OFFSET: u32 = 0x14;
    const NAME_SEQUENCE_A: u32 = 0x0119_77d8;
    const NAME_SEQUENCE_B: u32 = 0x0119_7820;
    let me = this.addr();
    let list = component_extra_list(e, me);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_28f0,
        crate::extra_data::followers::last_finished_sequence(e, crate::word_as(list))
    ) != 0
    {
        return true;
    }
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if loaded.is_null() {
        return false;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, loaded.addr() + LOADED_DATA_3D_OFFSET)
    )) == 0
    {
        return false;
    }
    let obj3d = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, loaded.addr() + LOADED_DATA_3D_OFFSET)
    );
    let controller = component_controller_of(e, obj3d);
    let manager = component_manager_of(e, controller);
    if (manager == 0)
        || (!engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_05a0,
            crate::animation::bip::controller_active(e, crate::word_as(manager))
        ))
        .bool())
    {
        return false;
    }
    let count = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5d00,
        crate::animation::controllers::sequence_count(e, crate::word_as(manager))
    );
    for index in 0..count {
        let sequence = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0049_5d20,
            crate::game_update::cell_frame::manager_sequence_at(
                e,
                crate::word_as(manager),
                crate::word_as(index)
            )
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
        ) == 0
        {
            continue;
        }
        let first = e.mem.u32(NAME_SEQUENCE_A);
        let name = super::reference_queries::component_sequence_name(e, sequence);
        if e.call(0x0040_4dc0, &args![name, first]).u32() == 0 {
            continue;
        }
        let second = e.mem.u32(NAME_SEQUENCE_B);
        let name = super::reference_queries::component_sequence_name(e, sequence);
        if e.call(0x0040_4dc0, &args![name, second]).u32() == 0 {
            continue;
        }
        return true;
    }
    false
}

// Typed from 00568650
pub fn tesobjectrefr_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const HEADING_DIVISOR: u32 = 0x0101_7b70;
    let raw = e.mem.u16(this.addr() + FIELD_C);
    let divisor = e.mem.f64(HEADING_DIVISOR);
    (x87_step(f64::from(raw)) / divisor).single()
}

// Typed from 005762b0
pub fn tesobjectrefr_query_frame_bytes(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x1dc;
    const SLOT_2: u32 = 0x1d8;
    const GLOBAL: u32 = 0x0101_62c0;
    const SLOT_3: u32 = 0x1f4;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, block| {
        let base = block.addr();
        let (quotient, sum, minimum, maximum) =
            (base, base + FIELD_C, base + FIELD_18, base + FIELD_24);
        let maximum = e.vcall(me, SLOT, &args![maximum]).u32();
        let minimum = e.vcall(me, SLOT_2, &args![minimum]).u32();
        let divisor = e.mem.f32(GLOBAL);
        let total = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(minimum),
                crate::word_as(sum),
                crate::word_as(maximum)
            )
        )
        .addr();
        let half = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(total),
                crate::word_as(quotient),
                crate::word_as(divisor)
            )
        )
        .addr();
        let position = e.vcall(me, SLOT_3, &args![]).u32();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(out),
                crate::word_as(half)
            )
        );
    });
    out
}

// Typed from 00577250
pub fn tesobjectrefr_query_get_extra_list(e: &mut Engine, this: Ptr, flag: u8) -> f32 {
    const SLOT: u32 = 0x100;
    const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
    let mut value = 0.0f32;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d310,
        crate::cell_refs::script::has_container(e, crate::word_as(this))
    ) != 0
    {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        let list = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8520,
            crate::extra_data::access::container_changes(e, crate::word_as(extra))
        );
        if list != 0 {
            value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_0900,
                crate::forms::inventorychanges::fn_004d0900(
                    e,
                    crate::word_as(list),
                    crate::word_as(flag)
                )
            );
        } else {
            let container = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d310,
                crate::cell_refs::script::has_container(e, crate::word_as(this))
            );
            value = e
                .call(0x0048_1e10, &engine_core::args![container, flag])
                .f32();
        }
    }
    if e.vcall(this.addr(), SLOT, &args![]).bool() {
        let player = e.mem.u32(GLOBAL_PLAYER);
        if this.addr() != player {
            let cap = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_0c20,
                crate::ai::actor_p3::fn_008a0c20(e, crate::word_as(this))
            );
            if f64::from(value) > f64::from(cap) {
                value = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_0c20,
                    crate::ai::actor_p3::fn_008a0c20(e, crate::word_as(this))
                );
            }
        } else {
            let bonus = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_7310,
                crate::cell_refs::fields::tesobjectrefr_read_f32_at_e04(
                    e,
                    crate::word_as(Ptr::<()>::new(player))
                )
            );
            value = crate::native::to_float(f64::from(bonus) + f64::from(value));
        }
    }
    value
}

// Typed from 00578790
pub fn tes_object_refr_is_owner_evil(e: &mut Engine, this: Ptr, owner: u32) -> bool {
    const FORM_TYPE_NPC_LIKE: u32 = 8;
    const FORM_TYPE_FACTION_LIKE: u32 = 0x2a;
    const RECORD: u32 = 0x011e_0e80;
    const FIELD_100: u32 = 0x100;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0x17;
    const LIMIT: i32 = 2;
    const LIMIT_2: i32 = 4;
    let mut evil = false;
    let owner = if owner == 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
        )
    } else {
        owner
    };
    if owner == 0 {
        return false;
    }
    let owner_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32();
    if owner_type == FORM_TYPE_NPC_LIKE {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_d7c0,
            crate::forms::actor_base_data::faction_flag_2(e, crate::word_as(owner))
        ) {
            evil = true;
        }
    } else {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == FORM_TYPE_FACTION_LIKE {
            let process_lists = RECORD;
            let actor_ref = e
                .call(0x0097_0a20, &args![process_lists, owner, 1u32])
                .u32();
            evil = true;
            if actor_ref != 0 {
                let base = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(actor_ref)));
                let values = base + FIELD_100;
                let value = e.vcall(values, SLOT, &args![ARGUMENT]).f32();
                let class = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_e040, crate::forms::actor_base_data::alignment_for_karma(e, crate::word_as(value)));
                if (class != LIMIT) && (class != LIMIT_2) {
                    evil = false;
                }
            }
        }
    }
    evil
}

// Typed from 00587440
pub fn tes_world_space_get_key_for_world_coord(e: &mut Engine, coords: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x7fff_7fff;
    let read = |e: &Engine, offset| engine_core::x87::x87_load32(e.mem.u32(coords.addr() + offset));
    let coordinates = [0, FIELD_4, FIELD_8];
    let valid = coordinates.into_iter().all(|offset| {
        let words = args![read(e, offset)];
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7595,
            crate::crt::math::finite(e, words[0], words[1])
        ) != 0
    }) && coordinates.into_iter().all(|offset| {
        let words = args![read(e, offset)];
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_75b1,
            crate::crt::math::isnan(e, words[0], words[1])
        ) == 0
    });
    if !valid {
        return RECORD;
    }
    let x = e.mem.f32(coords.addr());
    let cell_x = component_cell_coordinate(e, x);
    let y = e.mem.f32(coords.addr() + FIELD_4);
    let cell_y = component_cell_coordinate(e, y);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(i16::from_le_bytes([cell_x.to_le_bytes()[0], cell_x.to_le_bytes()[1]])), crate::word_as(i16::from_le_bytes([cell_y.to_le_bytes()[0], cell_y.to_le_bytes()[1]]))); words i16::from_le_bytes([cell_x.to_le_bytes()[0], cell_x.to_le_bytes()[1]]), i16::from_le_bytes([cell_y.to_le_bytes()[0], cell_y.to_le_bytes()[1]]))
}

fn component_node_item_3(e: &mut Engine, node: Ptr) -> Ptr {
    let address = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    Ptr::<()>::new(e.mem.u32(address))
}

fn component_list_item(e: &mut Engine, node: u32) -> u32 {
    let at = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(at)
}

// Typed from 00435fa0
pub fn extradataobjects_construct(e: &mut Engine, this: Ptr, reference: Ptr) -> Ptr {
    const TYPE_EDITOR_REF_MOVE_DATA: u32 = 0x4c;
    const EXTRA_EDITOR_REF_MOVE_DATA_VTABLE: u32 = 0x0101_5ed0;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const WORD_COUNT: u32 = 3;
    const SLOT: u32 = 0x1f4;
    component_construct_base(
        e,
        this,
        TYPE_EDITOR_REF_MOVE_DATA,
        EXTRA_EDITOR_REF_MOVE_DATA_VTABLE,
    );
    for offset in [FIELD_C, FIELD_18, FIELD_24] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, this.addr() + offset)
        );
    }
    if !reference.is_null() {
        let angle = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        );
        crate::dispatch::copy_words(e, angle, this.addr() + FIELD_C, WORD_COUNT);
        let location = e.vcall(reference.addr(), SLOT, &args![]).u32();
        crate::dispatch::copy_words(e, location, this.addr() + FIELD_18, WORD_COUNT);
        crate::dispatch::copy_words(
            e,
            this.addr() + FIELD_18,
            this.addr() + FIELD_24,
            WORD_COUNT,
        );
    }
    this
}

// Typed from 00437010
pub fn extra_faction_changes_get_is_in_faction(e: &mut Engine, this: Ptr, faction: Ptr) -> bool {
    const P_FACTION_CHANGES: u32 = 0xc;
    const C_RANK: u32 = 4;
    let mut node = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_FACTION_CHANGES).addr()))).addr();
    while (node != 0) && (component_node_item(e, node) != 0) {
        let entry = Ptr::<()>::new(component_node_item(e, node));
        if ((Ptr::<()>::new(e.mem.u32(entry.addr()))) == faction)
            && ((i8::from_ne_bytes(e.mem.u8(entry.byte_add(C_RANK).addr()).to_ne_bytes())) > (-1))
        {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    false
}

// Typed from 00437080
pub fn extra_faction_changes_get_is_expelled(e: &mut Engine, this: Ptr, faction: Ptr) -> bool {
    const P_FACTION_CHANGES: u32 = 0xc;
    const C_RANK: u32 = 4;
    let mut node = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_FACTION_CHANGES).addr()))).addr();
    while (node != 0) && (component_node_item(e, node) != 0) {
        let entry = Ptr::<()>::new(component_node_item(e, node));
        if ((Ptr::<()>::new(e.mem.u32(entry.addr()))) == faction)
            && ((i8::from_ne_bytes(e.mem.u8(entry.byte_add(C_RANK).addr()).to_ne_bytes())) == (-1))
        {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    false
}

// Typed from 0043a280
pub fn teleportdata_initialize_offset(e: &mut Engine, this: Ptr, point: Ptr) {
    const FIELD_10: u32 = 0x10;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, point.addr(), this.addr() + FIELD_10, WORD_COUNT);
}

// Typed from 0043a3c0
pub fn bgs_world_location_bgs_world_location(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    space: u32,
) -> Ptr {
    const WORD_COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    crate::dispatch::copy_words(e, point.addr(), this.addr(), WORD_COUNT);
    e.mem.set_u32(this.addr() + FIELD_C, space);
    this
}

// Typed from 0043a420
pub fn xtel_update_data_prepare(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x20;
    const ARGUMENT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const WORD_COUNT: u32 = 3;
    const FIELD_10: u32 = 0x10;
    const C_FLAGS: u32 = 0x1c;
    const FIELD_1C: u32 = 0x1c;
    const CHUNK_XTEL: u32 = 0x4c45_5458;
    let door = e.mem.u32(this.addr());
    if door == 0 {
        return;
    }
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, copy| {
        let buffer = copy.addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_a400,
            crate::cell_refs::methods::obj_refr_construct(e, crate::word_as(copy))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(copy),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        let door = e.mem.u32(base);
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, door)
        );
        e.mem.set_u32(buffer, id);
        crate::dispatch::copy_words(e, base + FIELD_4, buffer + FIELD_4, WORD_COUNT);
        crate::dispatch::copy_words(e, base + FIELD_10, buffer + FIELD_10, WORD_COUNT);
        let flags = e.mem.u8(this.byte_add(C_FLAGS).addr());
        e.mem.set_u8(buffer + FIELD_1C, flags);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4030,
                crate::extra_data::records::swap_decal(e, crate::word_as(copy))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_XTEL),
                crate::word_as(copy),
                crate::word_as(ARGUMENT)
            )
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4030,
                crate::extra_data::records::swap_decal(e, crate::word_as(copy))
            );
        }
    });
}

// Typed from 00440e30
pub fn modelloader_get_c_form_type(e: &mut Engine, this: Ptr) -> u32 {
    const C_FORM_TYPE: u32 = 4;
    const FORM_TYPE_TABLE: u32 = 0x0118_7004;
    const STEP: u32 = 0xc;
    let form_type = u32::from(e.mem.u8(this.byte_add(C_FORM_TYPE).addr()));
    e.mem.u32(FORM_TYPE_TABLE + (form_type * STEP))
}

// Typed from 00450470
pub fn tes_set_record(e: &mut Engine, index: u32, callback: u32) {
    const RECORD: u32 = 0x011a_fe88;
    const STRIDE: u32 = 4;
    e.mem
        .set_u32(RECORD.wrapping_add(index.wrapping_mul(STRIDE)), callback);
}

// Typed from 004504f0
pub fn tes_set_record_2(e: &mut Engine, index: u32, value: f32) {
    const RECORD: u32 = 0x011a_d7b8;
    const STRIDE: u32 = 4;
    e.mem
        .set_f32(RECORD.wrapping_add(index.wrapping_mul(STRIDE)), value);
}

// Typed from 004a0d30
pub fn bgsdecalmanager_initialize_decal_origin(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const DECAL_ORIGIN: u32 = 0x34;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, this.addr() + DECAL_ORIGIN, result.addr(), WORD_COUNT);
    result
}

// Typed from 004a0d60
pub fn bgsdecalmanager_initialize_decal_vector(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const DECAL_VECTOR: u32 = 0x40;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, this.addr() + DECAL_VECTOR, result.addr(), WORD_COUNT);
    result
}

// Typed from 004da230
pub fn ragdolldata_invoke_compare_439090(e: &mut Engine, this: Ptr, reference: Ptr) {
    const FIELD_8: u32 = 8;
    const ORIGIN: u32 = 0x011f_426c;
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x1d0;
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 0xc;
    const SLOT_3: u32 = 0xb8;
    if !(e
        .call(0x0043_9090, &args![this.addr() + FIELD_8, ORIGIN])
        .bool())
    {
        return;
    }
    let root = if (!reference.is_null()) && e.vcall(reference.addr(), SLOT, &args![]).bool() {
        e.vcall(reference.addr(), SLOT_2, &args![]).u32()
    } else {
        0u32
    };
    let object = super::reference_lifecycle::component_node_object(e, root);
    if object == 0 {
        return;
    }
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(object), 0u32)
    );
    if node == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, matrix| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, matrix)
        );
        let x = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_8));
        let y = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_C));
        let z = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_10));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9540, crate::nimain::matrix3::from_euler_angles_xyz(e, crate::word_as(matrix), crate::word_as(x), crate::word_as(y), crate::word_as(z)); registers matrix, x, y, z);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(matrix)
            )
        );
    });
    e.with_stack(FRAME_BYTES_2, |e, update| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words update, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
        e.vcall(node, SLOT_3, &args![update]);
    });
}

// Typed from 004da340
pub fn rag_doll_data_update_rag_doll_data_from_bip01_node(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) {
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x1d0;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    let root = if (!reference.is_null()) && e.vcall(reference.addr(), SLOT, &args![]).bool() {
        e.vcall(reference.addr(), SLOT_2, &args![]).u32()
    } else {
        0u32
    };
    let object = super::reference_lifecycle::component_node_object(e, root);
    if object == 0 {
        return;
    }
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(object), 0u32)
    );
    if node == 0 {
        return;
    }
    let base = this.addr();
    let rotation = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(node))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(rotation), crate::word_as(base + FIELD_8), crate::word_as(base + FIELD_C), crate::word_as(base + FIELD_10)); registers rotation, base + FIELD_8, base + FIELD_C, base + FIELD_10);
}

// Typed from 004e52f0
pub fn teswater_update_node_world_translate(e: &mut Engine, this: Ptr, reference: u32) {
    const FRAME_BYTES: u32 = 0x30;
    const WORD_COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const WORD_COUNT_2: u32 = 9;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let node = component_reference_node(e, reference);
        let translate = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        crate::dispatch::copy_words(e, translate, frame, WORD_COUNT);
        let node = component_reference_node(e, reference);
        let rotate = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        crate::dispatch::copy_words(e, rotate, frame + FIELD_C, WORD_COUNT_2);
        e.inline_helper()
            .call(0x004e_5370, &args![this, reference, frame, frame + FIELD_C]);
    });
}

// Typed from 004e75d0
pub fn copy_water_matrix(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_44: u32 = 0x44;
    const WORD_COUNT: u32 = 9;
    crate::dispatch::copy_words(e, this + FIELD_44, out, WORD_COUNT);
    out
}

// Typed from 004e8e40
pub fn ni_point2_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const ZERO_POINT2: u32 = 0x011f_4980;
    const WORD_COUNT: u32 = 2;
    const ZERO_POINT3: u32 = 0x011f_426c;
    const WORD_COUNT_2: u32 = 3;
    let address = this.addr();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, address)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, address + FIELD_8)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, address + FIELD_10)
    );
    crate::dispatch::copy_words(e, ZERO_POINT2, address, WORD_COUNT);
    crate::dispatch::copy_words(e, ZERO_POINT2, address + FIELD_8, WORD_COUNT);
    crate::dispatch::copy_words(e, ZERO_POINT3, address + FIELD_10, WORD_COUNT_2);
    this
}

// Typed from 004ea880
pub fn teswater_initialize_offset(e: &mut Engine, this: u32, color: u32) {
    const FIELD_154: u32 = 0x154;
    const WORD_COUNT: u32 = 4;
    crate::dispatch::copy_words(e, color, this + FIELD_154, WORD_COUNT);
}

// Typed from 004ecb10
pub fn teswater_set_render_state_counters(e: &mut Engine, index: u32) {
    const RENDER_STATE_COUNTERS: u32 = 0x011f_f9d8;
    const STRIDE: u32 = 4;
    let counter = RENDER_STATE_COUNTERS.wrapping_add(index.wrapping_mul(STRIDE));
    let value = e.mem.u32(counter);
    if value != 0 {
        e.mem.set_u32(counter, value.wrapping_sub(1));
    }
}

// Typed from 004ed140
pub fn teswater_update_d3_dx_matrix_multiply(
    e: &mut Engine,
    this: u32,
    out: u32,
    other: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0x40;
    const WORD_COUNT: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, product| {
        let product = product.addr();
        engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ee_6de0,
            crate::draw::thunks::matrix_multiply(
                e,
                crate::word_as(product),
                crate::word_as(this),
                crate::word_as(other)
            )
        );
        crate::dispatch::copy_words(e, product, out, WORD_COUNT);
    });
    out
}

// Typed from 0054abd0
pub fn tesobjectcell_update_reference_get_3_d(e: &mut Engine, reference: Ptr, node: Ptr) {
    const QUEUE_SEMAPHORE_GUARD: u32 = 0x011c_a1e0;
    const QUEUE_SEMAPHORE: u32 = 0x011c_a1d4;
    const QUEUE_SEMAPHORE_DESTRUCTOR: u32 = 0x00fc_af50;
    const QUEUED_ATTACH_MAP: u32 = 0x011c_a0f4;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if reference.is_null()
        || (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
        )
        .addr()
            == 0)
    {
        return;
    }
    let initialized = e.mem.u32(QUEUE_SEMAPHORE_GUARD);
    if (initialized & 1) == 0 {
        e.mem.set_u32(QUEUE_SEMAPHORE_GUARD, initialized | 1);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ad60,
            crate::cell_refs::lifecycle::tesobjectcell_initialize_2(
                e,
                crate::word_as(Ptr::<()>::new(QUEUE_SEMAPHORE)),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(QUEUE_SEMAPHORE_DESTRUCTOR))
        );
    }
    e.call(0x0044_24e0, &args![QUEUE_SEMAPHORE]);
    let node_3d = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
    )
    .addr();
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
    ) == node.addr()
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0040_5430,
            crate::ai::combat_threat_map::remove_at(
                e,
                crate::word_as(QUEUED_ATTACH_MAP),
                crate::word_as(node_3d)
            )
        );
    } else {
        e.with_stack(FRAME_BYTES, |e, entry| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_acf0,
                crate::cell_refs::lifecycle::tesobjectcell_initialize(e, crate::word_as(entry))
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(entry.byte_add(FIELD_4)),
                    crate::word_as(node.addr())
                )
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(entry),
                    crate::word_as(node_3d)
                )
            );
            e.with_stack(FRAME_BYTES, |e, copy| {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_adb0,
                    crate::cell_refs::lifecycle::tesobjectcell_copy_construct(
                        e,
                        crate::word_as(copy),
                        crate::word_as(entry)
                    )
                );
                let words = [
                    e.mem.u32(copy.addr()),
                    e.mem.u32(copy.addr() + FIELD_4),
                    e.mem.u32(copy.addr() + FIELD_8),
                ];
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_9260,
                    crate::cell_refs::reference_updates::tesobjectcell_update_queued_attach_destruct(
                        e,
                        crate::word_as(QUEUED_ATTACH_MAP),
                        crate::word_as(node_3d),
                        crate::word_as(words[0]),
                        crate::word_as(words[1]),
                        crate::word_as(words[2])
                    )
                );
            });
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_08d0,
                crate::havok::camera_caster::camera_caster_release(e, crate::word_as(entry))
            );
        });
    }
    e.call(0x0044_2550, &args![QUEUE_SEMAPHORE]);
}

// Typed from 0054b750
pub fn tesobjectcell_invoke_cell_prepare_unload(e: &mut Engine, this: Ptr) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x10;
    const SLOT_2: u32 = 0x1cc;
    component_lock_enter(e, this);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5c10,
        crate::cell_refs::components::tesobjectcell_call_member_global_table_entry(
            e,
            crate::word_as(this)
        )
    );
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        let player = e.mem.u32(PLAYER_POINTER);
        if (!item.is_null()) && (item.addr() != player) {
            let node_3d = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(item))
            )
            .addr();
            if node_3d != 0 {
                let fade_node = e.vcall(node_3d, SLOT, &args![]).ptr::<()>();
                if !fade_node.is_null() {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_b800,
                        crate::cell_refs::lifecycle::tesobjectcell_clear(
                            e,
                            crate::word_as(fade_node)
                        )
                    );
                }
            }
            e.vcall(item.addr(), SLOT_2, &args![0u32, 0u32]);
        }
    }
    component_lock_leave(e, this);
}

// Typed from 0054b950
pub fn tesobjectcell_invoke_data_handler_flag_4226_e0(e: &mut Engine, this: Ptr, flag: u8) {
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    const GAME_LOADER_POINTER: u32 = 0x011d_df38;
    let handler = e.mem.u32(DATA_HANDLER_POINTER);
    if (engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    ) != 0)
    {
        return;
    }
    let loader = e.mem.u32(GAME_LOADER_POINTER);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loader))
    ) {
        return;
    }
    component_lock_enter(e, this);
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if ((!item.is_null())
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_a2f0,
                crate::cell_refs::scene_effects::accepts_sound_reference(e, crate::word_as(item))
            ))
            .bool())
            && ((flag == 0)
                || engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_a370,
                    crate::cell_refs::components::tesobjectrefr_test_limit(e, crate::word_as(item))
                ))
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9ac0,
                crate::cell_refs::scene_effects::play_door_sound(
                    e,
                    crate::word_as(item),
                    crate::word_as(u32::from(flag))
                )
            ; words item, u32::from(flag));
        }
    }
    component_lock_leave(e, this);
}

// Typed from 0054ba00
pub fn tesobjectcell_invoke_reference_test_57_a2_f0(e: &mut Engine, this: Ptr) {
    component_lock_enter(e, this);
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if (!item.is_null())
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_a2f0,
                crate::cell_refs::scene_effects::accepts_sound_reference(e, crate::word_as(item))
            ))
            .bool()
        {
            let answer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_a370, crate::cell_refs::components::tesobjectrefr_test_limit(e, crate::word_as(item)); registers item).u8();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9ac0,
                crate::cell_refs::scene_effects::play_door_sound(
                    e,
                    crate::word_as(item),
                    crate::word_as(u32::from(answer))
                )
            ; words item, u32::from(answer));
        }
    }
    component_lock_leave(e, this);
}

// Typed from 0054ba80
pub fn tes_object_cell_attach_lights(e: &mut Engine, this: Ptr, attach: u8) {
    component_lock_enter(e, this);
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if !item.is_null() {
            if attach != 0 {
                engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_28c0, crate::refr_3d::queries::fn_005728c0(e, crate::word_as(item), 0u8); words item, 0u32);
            } else {
                engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_29e0, crate::refr_3d::queries::tes_object_refr_remove_light(e, crate::word_as(item), 0u8); words item, 0u32);
            }
        }
    }
    component_lock_leave(e, this);
}

// Typed from 0054baf0
pub fn tesobjectcell_invoke_extra_list_get_entry_29(e: &mut Engine, this: Ptr) {
    const FORM_TYPE_1E: u32 = 0x1e;
    component_lock_enter(e, this);
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if !item.is_null() {
            let base = super::reference_queries::component_base_form(e, item);
            if super::reference_queries::component_form_type(e, base) == FORM_TYPE_1E {
                let list = super::reference_queries::component_reference_extra_list(e, item);
                let entry = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8250,
                    crate::extra_data::access::light(e, crate::word_as(list))
                );
                if entry != 0 {
                    let base = super::reference_queries::component_base_form(e, item);
                    e.call(0x0050_de20, &args![base, entry, 0u32]);
                }
            }
        }
    }
    component_lock_leave(e, this);
}

// Typed from 0054bb90
pub fn tesobjectcell_query_form_type_1e(e: &mut Engine, this: Ptr) -> u32 {
    const FORM_TYPE_1E: u32 = 0x1e;
    const FIELD_1: u32 = 1;
    component_lock_enter(e, this);
    let mut count = 0u32;
    let mut cursor = component_first_node(e, this);
    while cursor != 0 {
        let item = component_node_item_2(e, cursor);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if !item.is_null() {
            let base = super::reference_queries::component_base_form(e, item);
            if super::reference_queries::component_form_type(e, base) == FORM_TYPE_1E {
                count += FIELD_1;
            }
        }
    }
    component_lock_leave(e, this);
    count
}

// Typed from 0054cf20
pub fn tesobjectcell_query_in_order(e: &mut Engine, this: Ptr, form: Ptr, skip_flagged: u8) -> Ptr {
    if form.is_null() {
        return Ptr::<()>::NULL;
    }
    component_lock_enter(e, this);
    let mut cursor = component_first_node(e, this);
    while (cursor != 0) && (!super::reference_queries::component_node_is_end(e, cursor)) {
        let item = component_node_item_2(e, cursor);
        let base = super::reference_queries::component_base_form(e, item);
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
        if ((!base.is_null())
            && (!((skip_flagged != 0)
                && (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0d80,
                    engine_core::typed::leaf::form_flag_20(e, item)
                )))))
            && (base == form)
        {
            component_lock_leave(e, this);
            return item;
        }
    }
    component_lock_leave(e, this);
    Ptr::<()>::NULL
}

// Typed from 00553700
pub fn tesobjectcell_detach_havok(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1c0;
    const STATE_OBJECT_SINGLETON: u32 = 0x011d_e134;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    ) {
        let world = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
        );
        if world != 0 {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_4380, crate::game_update::tes_helpers::set_world_toggle(e, crate::word_as(world), crate::word_as(false)); words world, false);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_a640,
                crate::havok::world_queries::bhk_world_set_visual_debugger(
                    e,
                    crate::word_as(world),
                    crate::word_as(0u32)
                )
            ; words world, 0u32);
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, world)
            )) != 0
            {
                let object = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0045_cd60,
                    engine_core::typed::leaf::word_at_28(e, world)
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0061_f8e0,
                    crate::havok::acoustic_space::flush_removals(e, crate::word_as(object), 1u32)
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_93c0, crate::forms::records::set_tes_model_c_flags(e, crate::word_as(object), 0u8); words object, 0u32);
            }
        }
        return;
    }
    let collision = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b30,
        crate::cell_refs::tesland::fn_00537b30(e, crate::word_as(this))
    );
    if collision != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1e80,
            crate::havok::cell_mopp::remove_bodies(e, crate::word_as(collision))
        );
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    ))
    .ptr::<()>();
    while !node.is_null() {
        let reference = component_node_item_3(e, node);
        node = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        ));
        if !reference.is_null() {
            e.vcall(reference.addr(), SLOT, &args![]);
        }
    }
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    );
    if world != 0 {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, world)
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_93c0, crate::forms::records::set_tes_model_c_flags(e, crate::word_as(object), 0u8); words object, 0u32);
    }
    let state_object = e.mem.u32(STATE_OBJECT_SINGLETON);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_2da0,
        crate::cell_refs::fields::tesobjectcell_read_u8_at_26(
            e,
            crate::word_as(Ptr::<()>::new(state_object))
        )
    ) != 0
    {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a00, crate::havok::operations::bhkworld_invoke_in_order(e, crate::word_as(world), 0u8); words world, 0u32);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 00553bf0
pub fn tesobjectcell_test_cell_reference_nodes(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    a: u32,
    b: u32,
    limit: f32,
) -> bool {
    const SLOT: u32 = 0x1d0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    if object.is_null() {
        return false;
    }
    let mut node = engine_core::abi::RetVal::into_ret(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5710,
            crate::cell_refs::reference_streams::tesobjectcell_get_p_loaded_data(
                e,
                crate::word_as(this)
            )
        ))
        .ptr::<()>(),
    )
    .ptr::<()>();
    while !node.is_null() {
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        ) {
            return false;
        }
        let reference = component_node_item_3(e, node);
        if e.vcall(reference.addr(), SLOT, &args![]).u32() != 0 {
            let node_3d = e.vcall(reference.addr(), SLOT, &args![]).u32();
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_2800,
                crate::forms::impact_records::pick_children(
                    e,
                    crate::word_as(object),
                    crate::word_as(a),
                    crate::word_as(b),
                    crate::word_as(limit),
                    crate::word_as(node_3d)
                )
            ))
            .bool()
            {
                let position = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(object))
                );
                let position = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0096_8670,
                    crate::dispatch::refs::array_item(e, crate::word_as(position), 0u32)
                );
                let position = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(position))
                );
                let (x, y, z) = (
                    e.mem.u32(position),
                    e.mem.u32(position + FIELD_4),
                    e.mem.u32(position + FIELD_8),
                );
                let length = e.with_stack(FRAME_BYTES, |e, scratch| {
                    e.mem.set_u32(scratch.addr() + FIELD_10, x);
                    e.mem.set_u32(scratch.addr() + FIELD_14, y);
                    e.mem.set_u32(scratch.addr() + FIELD_18, z);
                    let difference = e
                        .call(0x0043_9ef0, &args![scratch.addr() + FIELD_10, scratch, a])
                        .u32();
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0045_7990,
                        crate::pathing::point::length(e, crate::word_as(difference))
                    )
                });
                if limit > length {
                    return true;
                }
            }
        }
        node = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        ));
    }
    false
}

// Typed from 005549d0
pub fn tesobjectcell_invoke_reference_update_for_flag(e: &mut Engine, this: Ptr, flag: u8) {
    const CELL_LIST_AC: u32 = 0xac;
    let mut node = this.addr().wrapping_add(CELL_LIST_AC);
    while node != 0 {
        let item = component_node_item_3(e, Ptr::<()>::new(node));
        if item.is_null() {
            return;
        }
        let item = component_node_item_3(e, Ptr::<()>::new(node));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_7390, crate::cell_refs::reference_streams::tesobjectrefr_update_get_extra_list(e, crate::word_as(item), crate::word_as(flag)); words item, flag);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00558ba0
pub fn tesobjectcell_invoke_cell_references(e: &mut Engine, this: Ptr, key: u32) {
    const DISTANCE_SOURCE_SINGLETON: u32 = 0x011d_ea3c;
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let address = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(address) == 0 {
            break;
        }
        let item = component_node_item_3(e, Ptr::<()>::new(node));
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_8c30,
            crate::cell_refs::methods::tesobjectcell_get_held_pointer_offset(
                e,
                crate::word_as(item)
            )
        ) == key
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_8c60,
                crate::cell_refs::methods::tesobjectcell_set_held_pointer_offset(
                    e,
                    crate::word_as(item),
                    0u32
                )
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let player = Ptr::<()>::new(e.mem.u32(DISTANCE_SOURCE_SINGLETON));
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8c30,
        crate::cell_refs::methods::tesobjectcell_get_held_pointer_offset(e, crate::word_as(player))
    ) == key
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_8c60,
            crate::cell_refs::methods::tesobjectcell_set_held_pointer_offset(
                e,
                crate::word_as(player),
                0u32
            )
        );
    }
}

// Typed from 00558c90
pub fn tesobjectcell_invoke_cell_references_2(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x100;
    const DOOR_FORM_TYPE: u32 = 0x1c;
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let address = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(address) == 0 {
            break;
        }
        let item = component_node_item_3(e, Ptr::<()>::new(node)).addr();
        if !e.vcall(item, SLOT, &args![]).bool() {
            let base = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, item)
            );
            if ((engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() != DOOR_FORM_TYPE)
                && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_9580, crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(item))))
                && (engine_core::typed_call!(crate::multibound::FAMILY, 0x0054_5cb0, crate::multibound::getters::cell_3d(e, crate::word_as(this))) != 0)
            {
                let node_3d = engine_core::typed_call!(crate::multibound::FAMILY, 0x0054_5cb0, crate::multibound::getters::cell_3d(e, crate::word_as(this)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a270, crate::havok::display_streams::bhk_world_activate(e, crate::word_as(node_3d), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32)); words node_3d, 1u32, 1u32, 1u32);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00559260
pub fn tesobjectcell_update_queued_attach_destruct(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    value_child: u32,
    value_node: u32,
    value_flag: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const SLOT_2: u32 = 8;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    const M_UI_COUNT: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, value| {
        e.mem.set_u32(value.addr(), value_child);
        e.mem.set_u32(value.addr() + FIELD_4, value_node);
        e.mem.set_u32(value.addr() + FIELD_8, value_flag);
        let index = e.vcall(this.addr(), SLOT, &args![key]).u32();
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let mut item = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
        while item != 0 {
            let item_key = e.mem.u32(item + FIELD_4);
            if e.vcall(this.addr(), SLOT_2, &args![key, item_key]).bool() {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_9900,
                    crate::cell_refs::lifecycle::tesobjectcell_initialize_3(
                        e,
                        crate::word_as(Ptr::<()>::new(item + FIELD_8)),
                        crate::word_as(value)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_08d0,
                    crate::havok::camera_caster::camera_caster_release(e, crate::word_as(value))
                );
                return;
            }
            item = e.mem.u32(item);
        }
        let item = e.vcall(this.addr(), SLOT_3, &args![]).u32();
        let copy = e.with_stack(FRAME_BYTES, |e, copy| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_adb0,
                crate::cell_refs::lifecycle::tesobjectcell_copy_construct(
                    e,
                    crate::word_as(copy),
                    crate::word_as(value)
                )
            );
            [
                e.mem.u32(copy.addr()),
                e.mem.u32(copy.addr() + FIELD_4),
                e.mem.u32(copy.addr() + FIELD_8),
            ]
        });
        e.vcall(
            this.addr(),
            SLOT_4,
            &args![item, key, copy[0], copy[1], copy[2]],
        );
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let slot = table.wrapping_add(index.wrapping_mul(STRIDE));
        let head = e.mem.u32(slot);
        e.mem.set_u32(item, head);
        e.mem.set_u32(slot, item);
        let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
        e.mem
            .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_add(1));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_08d0,
            crate::havok::camera_caster::camera_caster_release(e, crate::word_as(value))
        );
    });
}

// Typed from 00559bc0
pub fn tesobjectcell_clear_m_ui_hash_size(e: &mut Engine, this: Ptr) {
    const M_UI_HASH_SIZE: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const M_UI_COUNT: u32 = 0xc;
    let mut bucket = 0u32;
    while bucket < e.mem.u32(this.byte_add(M_UI_HASH_SIZE).addr()) {
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
        while item != 0 {
            e.vcall(this.addr(), SLOT, &args![item]);
            item = e.mem.u32(item);
        }
        bucket = bucket.wrapping_add(1);
    }
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
}

// Typed from 00559c30
pub fn remove_all_update_m_ui_count(e: &mut Engine, this: Ptr) {
    const M_UI_COUNT: u32 = 8;
    const M_PK_TAIL: u32 = 4;
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_9c90,
            crate::cell_refs::lifecycle::tesobjectcell_release(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(current))
            )
        );
    }
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.byte_add(M_PK_TAIL).addr(), 0);
}

// Typed from 00569620
pub fn tesobjectrefr_get_slot(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    const SLOT: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    const WORD_COUNT: u32 = 3;
    const SLOT_2: u32 = 0x8c;
    let position = e.vcall(this.addr(), SLOT, &args![]).u32();
    e.with_stack(FRAME_BYTES, |e, copy| {
        crate::dispatch::copy_words(e, position, copy.addr(), WORD_COUNT);
        e.vcall(other.addr(), SLOT_2, &args![copy.addr()]).u32()
    })
}

// Typed from 00576760
pub fn tes_object_refr_clean_up_traps(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 8;
    let me = this.addr();
    let cell = component_parent_cell(e, me);
    let trap_source = if cell != 0 {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0u32
    };
    if trap_source != 0 {
        let part = component_base_form_2(e, trap_source);
        let listener = if part != 0 {
            part.wrapping_sub(STEP)
        } else {
            0u32
        };
        if listener != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_6800,
                crate::cell_refs::operations::tesobjectrefr_invoke_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(listener)),
                    this.addr()
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_0130,
                crate::havok::zone_target::remove_target(
                    e,
                    crate::word_as(listener),
                    crate::word_as(me)
                )
            );
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_de90,
                crate::env::trap::clear_current(e, crate::word_as(listener), crate::word_as(me))
            );
        }
    }
}

// Typed from 00577bf0
pub fn hk_u_float8_get_ufloat8_table(e: &mut Engine, this: Ptr) -> f32 {
    const UFLOAT8_TABLE: u32 = 0x010c_7948;
    const STEP: u32 = 4;
    let index = u32::from(e.mem.u8(this.addr()));
    e.mem.f32(UFLOAT8_TABLE + (index * STEP))
}

// Typed from 0057c400
pub fn tesobjectrefr_get(e: &mut Engine, this: Ptr, form_id: u32) -> u32 {
    let mut node = this.addr();
    while (node != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, node)
        )) != form_id)
    {
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    node
}

// Typed from 0057c850
pub fn tesobjectrefr_get_slot_2(e: &mut Engine, this: Ptr, key: u32, out: u32) -> bool {
    const SLOT: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let me = this.addr();
    let bucket = e.vcall(me, SLOT, &args![key]).u32();
    let table = e.mem.u32(me + FIELD_8);
    let mut entry = e.mem.u32(table + (VALUE * bucket));
    while entry != 0 {
        let entry_key = e.mem.u32(entry + FIELD_4);
        if e.vcall(me, SLOT_2, &args![key, entry_key]).bool() {
            let value = e.mem.u8(entry + FIELD_8);
            e.mem.set_u8(out, value);
            return true;
        }
        entry = e.mem.u32(entry);
    }
    false
}

// Typed from 00588d10
pub fn tesworldspace_test_region_point_build_xy(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    const FRAME_BYTES: u32 = 8;
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6260,
        crate::cell_refs::records::tes_world_space_get_has_border_region(e, crate::word_as(this))
    ) {
        return true;
    }
    let x = e.mem.u32(point.addr());
    let y = e.mem.u32(point.addr() + FIELD_4);
    let handler = e.mem.u32(DATA_HANDLER_POINTER);
    let mut covered = false;
    e.with_stack(FRAME_BYTES, |e, probe| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_7070,
            crate::forms::region::construct_point_at(
                e,
                crate::word_as(probe),
                crate::word_as(x),
                crate::word_as(y)
            )
        );
        let list = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(handler))
        );
        let mut node = if list != 0 { list + FIELD_4 } else { 0u32 };
        while node != 0 {
            let item_at = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            if e.mem.u32(item_at) == 0 {
                break;
            }
            let entry = component_list_item(e, node);
            if (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_9580,
                crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(entry))
            ) && (!(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0d80,
                engine_core::typed::leaf::form_flag_20(e, entry)
            )))) && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, entry)
            )) == this.addr())
            {
                let mut entries = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(entry))
                );
                while (entries != 0) && (component_list_item(e, entries) != 0) {
                    let candidate = component_list_item(e, entries);
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_8360,
                        crate::forms::unplaced_a_004::polygon_contains_point(
                            e,
                            crate::word_as(candidate),
                            crate::word_as(probe)
                        )
                    ) {
                        covered = true;
                    }
                    entries = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0072_6070,
                        engine_core::typed::leaf::word_at_4(e, entries)
                    );
                }
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    });
    covered
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_5e00, extradataobjects_query(Ptr) -> f32),
        entry!(0x0043_7f90, extra_securitron_face_apply_face(Ptr, Ptr)),
        entry!(0x0043_9f50, multibound_matrix_get_axis(Ptr, u32, Ptr)),
        entry!(0x0043_a320, door_teleport_data_get_teleport_world_space(Ptr) -> u32),
        entry!(0x0043_b410, model_mod_manual_ref_count(Ptr, i32)),
        entry!(0x0043_c130, modelloader_get_tls_queued_flag(Ptr) -> u8),
        entry!(0x0043_c3f0, modelloader_set_tls_queued_value(u32)),
        entry!(0x0043_c410, modelloader_get_tls_queued_value() -> u32),
        entry!(0x0043_d910, queued_tree_model_queue_me(Ptr)),
        entry!(0x0043_e690, queued_anim_idle_queue_me(Ptr)),
        entry!(0x0044_1290, modelloader_get_tls_queued_flag_2(Ptr, u8) -> u8),
        entry!(
            0x0044_1780,
            modelloader_initialize_tls_clone_reference(Ptr, u32)
        ),
        entry!(0x0044_17c0, modelloader_clear_tls_clone_reference()),
        entry!(0x0044_5300, model_loader_release_model(Ptr, u32, u8, i32)),
        entry!(
            0x0044_57d0,
            model_loader_queue_creature_parts(Ptr, Ptr, u32, Ptr, Ptr)
        ),
        entry!(0x0045_1cf0, tes_update_grid_lights(Ptr)),
        entry!(0x0049_fc80, destruct(Ptr, Ptr, u32)),
        entry!(0x004a_4260, query_elapsed_ticks(Ptr) -> f32),
        entry!(0x004a_4ac0, bgsprimitive_construct(Ptr) -> Ptr),
        entry!(0x004a_4e90, bgsprimitive_query_point3_scaled(u32, Ptr, u32) -> u32),
        entry!(0x004a_4f40, bgsprimitive_initialize_offset(Ptr, Ptr, f32) -> Ptr),
        entry!(0x004a_7040, bgsprimitive_q_multi_bound_radius(Ptr) -> f64),
        entry!(0x004a_7800, bgsprimitive_invoke_color_set(Ptr)),
        entry!(0x004a_af30, bipedanim_get_slot_count(Ptr, Ptr) -> Ptr),
        entry!(0x004a_af90, bipedanim_invoke_slot_count(Ptr, Ptr)),
        entry!(0x004d_5ad0, test_string_copy_into(Ptr) -> bool),
        entry!(0x004d_9910, rag_doll_data_update_reference_from_data(Ptr, Ptr) -> bool),
        entry!(0x004d_9ae0, ni_matrix3_operator_eq(Ptr, Ptr) -> bool),
        entry!(0x004d_c2d0, renderer_initialize_gamma(f32)),
        entry!(0x004d_cbe0, renderer_get_case(u32) -> u32),
        entry!(0x004e_4450, teswater_query_crt_ceil(f32) -> f32),
        entry!(0x004e_4490, teswater_query_crt_cos(f32) -> f32),
        entry!(0x004e_44d0, teswater_query_crt_sin(f32) -> f32),
        entry!(0x004e_44f0, bs_wrap(Ptr, f32, f32)),
        entry!(0x004e_7530, divide_point_components(u32, f32) -> u32),
        entry!(0x004e_7560, teswater_unitize(u32) -> f32),
        entry!(0x004e_8880, teswater_get_offset_2(u32, u32, u32) -> u32),
        entry!(0x004e_88d0, teswater_get_offset_3(u32, u32) -> u32),
        entry!(0x004e_8910, teswater_get_offset_4(u32, u32) -> u32),
        entry!(0x004e_d230, teswater_get_step(u32, u32, f32, f32) -> f32),
        entry!(0x0052_8620, exteriorcellloader_update_offset(Ptr, Ptr)),
        entry!(0x0053_d2e0, tesland_test_coord_data_size(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0053_e210, tesland_query_coord_data_size(Ptr, Ptr) -> u8),
        entry!(0x0054_3ab0, tes_object_cell_copy(Ptr, Ptr)),
        entry!(0x0054_3df0, tesobjectcell_test_form_belongs_in_group_interior(Ptr, Ptr, u8, u8) -> bool),
        entry!(0x0054_71e0, tes_object_cell_get_water_height(Ptr) -> f32),
        entry!(0x0055_3380, tesobjectcell_invoke_memory_manager_get(u32)),
        entry!(0x0055_d230, tesobjectrefr_test_get_data(Ptr, Ptr) -> bool),
        entry!(0x0055_d420, tesobjectrefr_invoke_slot(Ptr, u8)),
        entry!(0x0055_e230, tesobjectrefr_set_zero_double(f32)),
        entry!(0x0055_e4d0, tesobjectrefr_test_get_ref_persists(Ptr, Ptr, u8, u8) -> bool),
        entry!(0x0055_fdb0, tesobjectrefr_query_manager_has_sequences(Ptr) -> u16),
        entry!(0x0056_3530, tesobjectrefr_test_extra_get_last_sequence(Ptr) -> bool),
        entry!(0x0056_8650, tesobjectrefr_get_offset(Ptr) -> f32),
        entry!(0x0057_62b0, tesobjectrefr_query_frame_bytes(Ptr, Ptr) -> Ptr),
        entry!(0x0057_7250, tesobjectrefr_query_get_extra_list(Ptr, u8) -> f32),
        entry!(0x0057_8790, tes_object_refr_is_owner_evil(Ptr, u32) -> bool),
        entry!(0x0058_7440, tes_world_space_get_key_for_world_coord(Ptr) -> u32),
        entry!(0x0043_5fa0, extradataobjects_construct(Ptr, Ptr) -> Ptr),
        entry!(0x0043_7010, extra_faction_changes_get_is_in_faction(Ptr, Ptr) -> bool),
        entry!(0x0043_7080, extra_faction_changes_get_is_expelled(Ptr, Ptr) -> bool),
        entry!(0x0043_a280, teleportdata_initialize_offset(Ptr, Ptr)),
        entry!(0x0043_a3c0, bgs_world_location_bgs_world_location(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_a420, xtel_update_data_prepare(Ptr)),
        entry!(0x0044_0e30, modelloader_get_c_form_type(Ptr) -> u32),
        entry!(0x0045_0470, tes_set_record(u32, u32)),
        entry!(0x0045_04f0, tes_set_record_2(u32, f32)),
        entry!(0x004a_0d30, bgsdecalmanager_initialize_decal_origin(Ptr, Ptr) -> Ptr),
        entry!(0x004a_0d60, bgsdecalmanager_initialize_decal_vector(Ptr, Ptr) -> Ptr),
        entry!(0x004d_a230, ragdolldata_invoke_compare_439090(Ptr, Ptr)),
        entry!(
            0x004d_a340,
            rag_doll_data_update_rag_doll_data_from_bip01_node(Ptr, Ptr)
        ),
        entry!(0x004e_52f0, teswater_update_node_world_translate(Ptr, u32)),
        entry!(0x004e_75d0, copy_water_matrix(u32, u32) -> u32),
        entry!(0x004e_8e40, ni_point2_construct(Ptr) -> Ptr),
        entry!(0x004e_a880, teswater_initialize_offset(u32, u32)),
        entry!(0x004e_cb10, teswater_set_render_state_counters(u32)),
        entry!(0x004e_d140, teswater_update_d3_dx_matrix_multiply(u32, u32, u32) -> u32),
        entry!(
            0x0054_abd0,
            tesobjectcell_update_reference_get_3_d(Ptr, Ptr)
        ),
        entry!(0x0054_b750, tesobjectcell_invoke_cell_prepare_unload(Ptr)),
        entry!(
            0x0054_b950,
            tesobjectcell_invoke_data_handler_flag_4226_e0(Ptr, u8)
        ),
        entry!(
            0x0054_ba00,
            tesobjectcell_invoke_reference_test_57_a2_f0(Ptr)
        ),
        entry!(0x0054_ba80, tes_object_cell_attach_lights(Ptr, u8)),
        entry!(
            0x0054_baf0,
            tesobjectcell_invoke_extra_list_get_entry_29(Ptr)
        ),
        entry!(0x0054_bb90, tesobjectcell_query_form_type_1e(Ptr) -> u32),
        entry!(0x0054_cf20, tesobjectcell_query_in_order(Ptr, Ptr, u8) -> Ptr),
        entry!(0x0055_3700, tesobjectcell_detach_havok(Ptr)),
        entry!(0x0055_3bf0, tesobjectcell_test_cell_reference_nodes(Ptr, Ptr, u32, u32, f32) -> bool),
        entry!(
            0x0055_49d0,
            tesobjectcell_invoke_reference_update_for_flag(Ptr, u8)
        ),
        entry!(0x0055_8ba0, tesobjectcell_invoke_cell_references(Ptr, u32)),
        entry!(0x0055_8c90, tesobjectcell_invoke_cell_references_2(Ptr)),
        entry!(
            0x0055_9260,
            tesobjectcell_update_queued_attach_destruct(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x0055_9bc0, tesobjectcell_clear_m_ui_hash_size(Ptr)),
        entry!(0x0055_9c30, remove_all_update_m_ui_count(Ptr)),
        entry!(0x0056_9620, tesobjectrefr_get_slot(Ptr, Ptr) -> u32),
        entry!(0x0057_6760, tes_object_refr_clean_up_traps(Ptr)),
        entry!(0x0057_7bf0, hk_u_float8_get_ufloat8_table(Ptr) -> f32),
        entry!(0x0057_c400, tesobjectrefr_get(Ptr, u32) -> u32),
        entry!(0x0057_c850, tesobjectrefr_get_slot_2(Ptr, u32, u32) -> bool),
        entry!(0x0058_8d10, tesworldspace_test_region_point_build_xy(Ptr, Ptr) -> bool),
    ]
}
