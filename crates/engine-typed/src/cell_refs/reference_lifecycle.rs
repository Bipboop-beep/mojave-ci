use super::components::{
    component_assign_slot, component_construct_base, component_controller_of, component_copy_name,
    component_extra_list, component_is_interior, component_leave_texture_map, component_loaded_3d,
    component_manager_of, component_ni_pointer_get, component_node_item, component_parent_cell,
    component_queued_file_entry, component_setting_float, component_world_space,
};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_queued_file_name(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, this)
    )
}

pub(super) fn component_node_object(e: &mut Engine, node: u32) -> u32 {
    const SLOT: u32 = 0xc;
    if node != 0 {
        e.vcall(node, SLOT, &args![]).u32()
    } else {
        0
    }
}

pub(super) fn component_persistent_flag(e: &mut Engine, cell: Ptr) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_16c0,
        crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
    )
}

pub(super) fn component_first_dword(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, object)
    )
}

// Typed from 00435c10
pub fn extra_saved_animation_delete_buffer(e: &mut Engine, this: Ptr) {
    const P_ANIMATION_BUFFER: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ANIMATION_BUFFER).addr()));
    e.with_stack(FRAME_BYTES, |e, holder| {
        let built = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(holder), crate::word_as(buffer))
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5b20,
            crate::cell_refs::lifecycle::extradataobjects_release(e, crate::word_as(built))
        );
    });
}

// Typed from 00437510
pub fn extradataobjects_construct(e: &mut Engine, this: Ptr, item: u32) -> Ptr {
    const TYPE_SAY_TOPIC_INFO_ONCE_A_DAY: u32 = 0x73;
    const EXTRA_SAY_TOPIC_INFO_ONCE_A_DAY_VTABLE: u32 = 0x0101_5f3c;
    const LIST_BYTES: u32 = 8;
    const P_LISTOF_SAID_ONCE_TOPIC_INFOS: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    // 0043753d-0043758d: the executable has 00437440's body inline here, with no call to it.
    component_construct_base(
        e,
        this,
        TYPE_SAY_TOPIC_INFO_ONCE_A_DAY,
        EXTRA_SAY_TOPIC_INFO_ONCE_A_DAY_VTABLE,
    );
    let allocation = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(LIST_BYTES))
    )
    .addr();
    let list = if allocation == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(allocation))
        )
        .addr()
    };
    e.mem
        .set_u32(this.addr() + P_LISTOF_SAID_ONCE_TOPIC_INFOS, list);
    let list = Ptr::<()>::new(list);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
    this
}

// Typed from 00437c40
pub fn extra_follower_swim_breadcrumbs_extra_follower_swim_breadcrumbs(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const TYPE_FOLLOWER_SWIM_BREADCRUMBS: u32 = 0x8b;
    const EXTRA_FOLLOWER_SWIM_BREADCRUMBS_VTABLE: u32 = 0x0101_5f7c;
    const E_LEADER_STATE: u32 = 0xc;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const DEFAULT_LEADER_LOCATION: u32 = 0x011f_426c;
    const FIELD_10: u32 = 0x10;
    const LEADER_NAV_MESH_ID: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    component_construct_base(
        e,
        this,
        TYPE_FOLLOWER_SWIM_BREADCRUMBS,
        EXTRA_FOLLOWER_SWIM_BREADCRUMBS_VTABLE,
    );
    e.mem.set_u32(this.byte_add(E_LEADER_STATE).addr(), 0);
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let word = e.mem.u32(DEFAULT_LEADER_LOCATION + offset);
        e.mem.set_u32((this.addr() + FIELD_10) + offset, word);
    }
    e.mem.set_u32(this.byte_add(LEADER_NAV_MESH_ID).addr(), 0);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + FIELD_20))
    );
    this
}

// Typed from 00437df0
pub fn extradataobjects_update_crumb_delete(e: &mut Engine, this: Ptr) {
    const FIELD_20: u32 = 0x20;
    const FRAME_BYTES: u32 = 4;
    let list = this.addr() + FIELD_20;
    let crumb = component_node_item(e, list);
    if crumb != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::trivial_deleting_destructor(e, crate::word_as(crumb), 1u32)
        );
    }
    e.with_stack(FRAME_BYTES, |e, zero| {
        e.mem.set_u32(zero.addr(), 0);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c60,
            crate::interface::small_units::fn_00726c60(
                e,
                crate::word_as(list),
                crate::word_as(zero)
            )
        );
    });
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(list))
    );
}

// Typed from 00438f50
pub fn multi_bound_marker_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const DEFAULT_HALF_EXTENTS: u32 = 0x011c_3ae4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let value = e.mem.u32(DEFAULT_HALF_EXTENTS + offset);
        e.mem.set_u32(this.addr() + offset, value);
    }
    this
}

// Typed from 00438fc0
pub fn multi_bound_marker_data_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const LIMIT: u32 = 0x4f42_4d58;
    const ARGUMENT: u32 = 0xc;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if file.is_null()
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        ) != LIMIT)
    {
        return false;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(ARGUMENT)); registers file, this, ARGUMENT);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
    {
        for offset in [FIELD_0, FIELD_4, FIELD_8] {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(
                    e,
                    crate::word_as(this.addr() + offset),
                    0u32
                )
            );
        }
    }
    true
}

// Typed from 00439120
pub fn multi_bound_marker_data_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if !other.is_null() {
        for offset in [FIELD_0, FIELD_4, FIELD_8] {
            let value = e.mem.u32(other.addr() + offset);
            e.mem.set_u32(this.addr() + offset, value);
        }
    }
}

// Typed from 00439410
pub fn ni_av_object_attach_property(e: &mut Engine, this: Ptr, property: Ptr) {
    const SLOT: u32 = 0x8c;
    const LIMIT: i32 = 7;
    const FRAME_BYTES: u32 = 4;
    const FIELD_24: u32 = 0x24;
    if e.vcall(property.addr(), SLOT, &args![]).i32() < LIMIT {
        e.with_stack(FRAME_BYTES, |e, local_pointer| {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(local_pointer),
                    crate::word_as(property)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9fd0,
                crate::cell_refs::lifecycle::ni_property_pointer_list_add_head(
                    e,
                    crate::word_as(Ptr::<()>::new(this.addr() + FIELD_24)),
                    crate::word_as(local_pointer)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(local_pointer))
            );
        });
    }
}

// Typed from 0043a4e0
pub fn xtel_update_get_tes_chunk(e: &mut Engine, this: Ptr, file: Ptr) {
    const CHUNK_XTEL: u32 = 0x4c45_5458;
    const FRAME_BYTES: u32 = 0x20;
    const ARGUMENT: u32 = 0x20;
    const COUNT: u32 = 7;
    const VALUE: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const C_FLAGS: u32 = 0x1c;
    if file.is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) != CHUNK_XTEL
    {
        return;
    }
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, copy| {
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
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(copy), crate::word_as(ARGUMENT)); registers file, copy, ARGUMENT);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4030,
                crate::extra_data::records::swap_decal(e, crate::word_as(copy))
            );
        }
        for i in 0..COUNT {
            let word = e.mem.u32(copy.addr() + VALUE * i);
            e.mem.set_u32(base + VALUE * i, word);
        }
        let flags = e.mem.u8(copy.addr() + FIELD_1C);
        e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
    });
}

// Typed from 0043a930
pub fn door_teleport_data_save_game(e: &mut Engine, this: Ptr) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    let base = this.addr();
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(base + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(base + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    e.with_stack(FRAME_BYTES, |e, id| {
        e.mem.set_u32(id.addr(), 0);
        let door = e.mem.u32(this.addr());
        if door != 0 {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, door)
            );
            e.mem.set_u32(id.addr(), form_id);
        }
        let game = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(id),
                crate::word_as(ARGUMENT_2)
            )
        );
    });
}

// Typed from 0043a9a0
pub fn door_teleport_data_load_game(e: &mut Engine, this: Ptr) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    let base = this.addr();
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(base + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(base + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    e.with_stack(FRAME_BYTES, |e, id| {
        let game = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(id),
                crate::word_as(ARGUMENT_2)
            )
        );
        let form_id = e.mem.u32(id.addr());
        e.mem.set_u32(this.addr(), form_id);
    });
}

// Typed from 0043b320
pub fn modelloader_update_offset(e: &mut Engine, this: Ptr, index: u16, child: Ptr) {
    const FIELD_38: u32 = 0x38;
    const STRIDE: u32 = 4;
    let base = e.mem.u32(this.addr() + FIELD_38);
    e.mem
        .set_u32(base + (u32::from(index) * STRIDE), child.addr());
    if !child.is_null() {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b350, crate::dispatch::forward::modelloader_forward_2(e, crate::word_as(child), crate::word_as(1u8)); words child, 1u8);
    }
}

// Typed from 0043ba10
pub fn modelloader_initialize(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 4;
    let handle = e.mem.u32(this.addr());
    let new_handle = e.mem.u32(other.addr());
    if handle != new_handle {
        e.with_stack(FRAME_BYTES, |e, local| {
            e.mem.set_u32(local.addr(), new_handle);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_ba60,
                crate::cell_refs::methods::modelloader_invoke_fixed_string_refcount(
                    e,
                    crate::word_as(local)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81d0,
                crate::cell_refs::operations::fixed_string_release(e, crate::word_as(this))
            );
            let stored = e.mem.u32(local.addr());
            e.mem.set_u32(this.addr(), stored);
        });
    }
    this
}

// Typed from 0043baf0
pub fn modelloader_initialize_2(e: &mut Engine, this: Ptr, name: u32, file: Ptr) -> Ptr {
    const P_FILE: u32 = 8;
    const P_FILE_NAME: u32 = 4;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    const B_IN_LOADED_FILE_MAP: u32 = 0xc;
    const B_FILE_USED: u32 = 0xd;
    e.mem.set_u32(this.byte_add(P_FILE).addr(), file.addr());
    let copy = component_copy_name(e, name);
    e.mem.set_u32(this.byte_add(P_FILE_NAME).addr(), copy);
    let owner = e.mem.u32(FILE_MAP_OWNER);
    let added = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8330,
        crate::cell_refs::reference_lifecycle::modelloader_get_offset_4(
            e,
            crate::word_as(owner),
            crate::word_as(copy),
            crate::word_as(this)
        )
    );
    e.mem.set_u8(this.addr() + B_IN_LOADED_FILE_MAP, added);
    e.mem
        .set_u8(this.byte_add(B_FILE_USED).addr(), u8::from(false));
    e.mem.set_i32(this.addr(), 0);
    this
}

// Typed from 0043bb80
pub fn loaded_file_destructor(e: &mut Engine, this: Ptr) {
    const P_FILE_NAME: u32 = 4;
    const B_IN_LOADED_FILE_MAP: u32 = 0xc;
    const B_FILE_USED: u32 = 0xd;
    const LOADED_FILE_UNUSED_MESSAGE: u32 = 0x0101_6720;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    const FRAME_BYTES: u32 = 0x10c;
    const LOADED_FILE_REFERENCES_MESSAGE: u32 = 0x0101_66dc;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 4;
    const P_FILE: u32 = 8;
    const SLOT_2: u32 = 0;
    let name = e.mem.u32(this.byte_add(P_FILE_NAME).addr());
    let in_map = e.mem.u8(this.byte_add(B_IN_LOADED_FILE_MAP).addr()) != 0;
    if (!(e.mem.u8(this.byte_add(B_FILE_USED).addr()) != 0)) && in_map {
        e.call(0x005b_5e40, &args![LOADED_FILE_UNUSED_MESSAGE, name, this]);
    }
    if in_map {
        let owner = e.mem.u32(FILE_MAP_OWNER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8370,
            crate::cell_refs::methods::modelloader_set_offset_4(
                e,
                crate::word_as(owner),
                crate::word_as(name)
            )
        );
    }
    let references = e.mem.i32(this.addr());
    if references != 0 {
        e.with_stack(FRAME_BYTES, |e, text| {
            e.call(
                0x00ec_623a,
                &args![text, LOADED_FILE_REFERENCES_MESSAGE, name, this, references],
            );
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_bce0,
                crate::cell_refs::fields::modelloader_read_message_sink_1(e)
            ) {
                let sink = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_bd00,
                    crate::cell_refs::fields::modelloader_read_message_sink_2(e)
                );
                e.vcall(sink, SLOT, &args![ARGUMENT, text, 0u32, 0u32, 0u32]);
            }
        });
    }
    let name = e.mem.u32(this.byte_add(P_FILE_NAME).addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(name))
    );
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(P_FILE).addr()));
    if !file.is_null() {
        e.vcall(file.addr(), SLOT_2, &args![1u32]);
    }
}

// Typed from 0043bd10
pub fn modelloader_construct(e: &mut Engine, this: Ptr, name: u32, context: u32) -> Ptr {
    const QUEUED_TEXTURE_VTABLE: u32 = 0x0101_6788;
    const SP_TEXTURE: u32 = 0x30;
    const C_FLAGS: u32 = 0x34;
    const FRAME_BYTES: u32 = 0x10c;
    const ARGUMENT: u32 = 0x104;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_TEXTURE_VTABLE);
    let texture = this.byte_add(SP_TEXTURE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(texture),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    e.with_stack(FRAME_BYTES, |e, path| {
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00af_4200,
            crate::archives::paths::data_relative_path(
                e,
                crate::word_as(name),
                crate::word_as(path),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_cee0,
            crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(path))
        );
    });
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), 1u32)
    );
    this
}

// Typed from 0043c550
pub fn queued_texture_finish(e: &mut Engine, this: Ptr) {
    const SP_TEXTURE: u32 = 0x30;
    let flag_1 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e530,
        crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_1_2(e, crate::word_as(this))
    );
    let slot = this.byte_add(SP_TEXTURE);
    if (!flag_1) && (!component_ni_pointer_get(e, slot).is_null()) {
        if component_queued_file_entry(e, this) != 0 {
            let file_entry = component_queued_file_entry(e, this);
            let texture = component_ni_pointer_get(e, slot);
            engine_core::typed_call!(
                crate::render::FAMILY,
                0x00a6_1c50,
                crate::render::texture_palette::set_texture(
                    e,
                    crate::word_as(texture),
                    crate::word_as(file_entry)
                )
            );
        } else {
            if component_queued_file_name(e, this) != 0 {
                let texture = component_ni_pointer_get(e, slot);
                engine_core::typed_call!(
                    crate::render::FAMILY,
                    0x00a6_1c50,
                    crate::render::texture_palette::set_texture(e, crate::word_as(texture), 0u32)
                );
            }
        }
    }
    component_leave_texture_map(e, this);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_c610,
        crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(this))
    );
}

// Typed from 0043ca30
pub fn queued_model_check_finished(e: &mut Engine, this: Ptr) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    const SLOT: u32 = 0x48;
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caf0,
        crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_4_2(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_c930,
            crate::lockfree::queued_files::check_finished(e, crate::word_as(this))
        );
    } else {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_caa0,
            crate::cell_refs::methods::modelloader_test_finished_count_getter(
                e,
                crate::word_as(this)
            )
        ) {
            if engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_b080,
                crate::pathing::vertex_map::map_is_empty(e, crate::word_as(this))
            ) {
                let queue = e.mem.u32(TASK_QUEUE);
                e.vcall(queue, SLOT, &args![this]);
            } else {
                engine_core::typed_call!(
                    crate::lockfree::FAMILY,
                    0x00c3_c930,
                    crate::lockfree::queued_files::check_finished(e, crate::word_as(this))
                );
            }
        }
    }
}

// Typed from 0043d050
pub fn ni_stream_save_link_id(e: &mut Engine, this: Ptr, object: Ptr) {
    const SLOT: u32 = 0x2c;
    const FRAME_BYTES: u32 = 4;
    let link_id = e.vcall(this.addr(), SLOT, &args![object]).u32();
    e.with_stack(FRAME_BYTES, |e, value| {
        e.mem.set_u32(value.addr(), link_id);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_adf0,
            crate::cell_refs::lifecycle::ni_stream_save_binary_u32(
                e,
                crate::word_as(this),
                crate::word_as(value)
            )
        );
    });
}

// Typed from 0043da00
pub fn queued_tree_model_run(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const TREE_MODEL_CONTEXT: u32 = 0x1e;
    const MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
    const TREE_RUN_SOURCE_LINE: u32 = 0x476;
    const TREE_MANAGER: u32 = 0x011d_5c48;
    const P_REF: u32 = 0x48;
    const P_TREE: u32 = 0x4c;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(TREE_MODEL_CONTEXT), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(TREE_RUN_SOURCE_LINE)); words guard, TREE_MODEL_CONTEXT, 1u32, MODEL_LOADER_SOURCE, TREE_RUN_SOURCE_LINE);
        let manager = e.mem.u32(TREE_MANAGER);
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let tree = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TREE).addr()));
        let node = engine_core::typed_call!(crate::scene::FAMILY, 0x0066_4f50, crate::scene::tree_manager::create_tree(e, crate::word_as(manager), crate::word_as(reference), crate::word_as(tree)));
        let manager = e.mem.u32(TREE_MANAGER);
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_5b80, crate::scene::tree_manager::add_background_loaded_tree(e, crate::word_as(manager), crate::word_as(reference), crate::word_as(node)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043e750
pub fn modelloader_get_offset(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 4;
    e.mem.u32((this.addr() + FIELD_1C) + (index * STRIDE))
}

// Typed from 0043ecb0
pub fn queued_head_run(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const HEAD_CONTEXT: u32 = 0x37;
    const MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
    const HEAD_RUN_SOURCE_LINE: u32 = 0x5f9;
    const FRAME_BYTES_2: u32 = 8;
    const FIELD_4: u32 = 4;
    const P_NPC: u32 = 0x28;
    const SP_BIPED_NODE: u32 = 0x2c;
    const SP_SKINNED_NODE: u32 = 0x30;
    const LIMIT: u32 = 7;
    const FIELD_10C: u32 = 0x10c;
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2140,
        crate::facegen::manager::lock(e)
    );
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(HEAD_CONTEXT), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(HEAD_RUN_SOURCE_LINE)); words guard, HEAD_CONTEXT, 1u32, MODEL_LOADER_SOURCE, HEAD_RUN_SOURCE_LINE);
        e.with_stack(FRAME_BYTES_2, |e, nodes| {
            let biped_out = nodes;
            let skinned_out = nodes.byte_add(FIELD_4);
            let npc = Ptr::<()>::new(e.mem.u32(this.byte_add(P_NPC).addr()));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7370, crate::forms::methods::tesnpc_init_head(e, crate::word_as(npc), crate::word_as(biped_out), crate::word_as(skinned_out)));
            let biped = e.mem.u32(biped_out.addr());
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(SP_BIPED_NODE)), crate::word_as(biped)));
            let skinned = e.mem.u32(skinned_out.addr());
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(SP_SKINNED_NODE)), crate::word_as(skinned)));
        });
        let npc = Ptr::<()>::new(e.mem.u32(this.byte_add(P_NPC).addr()));
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, npc)
        )) == LIMIT
        {
            let npc = Ptr::<()>::new(e.mem.u32(this.byte_add(P_NPC).addr()));
            let race = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, npc.byte_add(FIELD_10C))
            );
            { let arg0 = race; engine_core::typed_call!(crate::forms::FAMILY, 0x0061_3fd0, crate::forms::impact_records::tes_race_kill_egt_data(e, crate::word_as(arg0)); registers arg0) };
        }
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2190, crate::facegen::manager::unlock(e));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043ed90
pub fn modelloader_update_memory_context_enter(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    argument: u32,
) {
    const SP_BIPED_NODE: u32 = 0x2c;
    const SP_SKINNED_NODE: u32 = 0x30;
    const FRAME_BYTES: u32 = 4;
    const HEAD_CONTEXT: u32 = 0x37;
    const MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
    const HEAD_SETUP_SOURCE_LINE: u32 = 0x613;
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const FIELD_E8: u32 = 0xe8;
    let biped_slot = this.byte_add(SP_BIPED_NODE);
    let skinned_slot = this.byte_add(SP_SKINNED_NODE);
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(HEAD_CONTEXT), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(HEAD_SETUP_SOURCE_LINE)); words guard, HEAD_CONTEXT, 1u32, MODEL_LOADER_SOURCE, HEAD_SETUP_SOURCE_LINE);
        let base_form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        let skinned = component_ni_pointer_get(e, skinned_slot);
        let biped = component_ni_pointer_get(e, biped_slot);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7420, crate::forms::component_queries::tesnpc_invoke_log_message(e, crate::word_as(base_form), crate::word_as(reference), crate::word_as(argument), crate::word_as(biped), crate::word_as(skinned)));
        if reference.addr() != e.mem.u32(PLAYER_CHARACTER) {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, reference)
            );
            let biped = component_ni_pointer_get(e, biped_slot);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004b_6dc0, crate::cell_refs::scenegraph::set_reference_id_on_scenegraph(e, crate::word_as(biped), crate::word_as(form_id)));
            if !component_ni_pointer_get(e, skinned_slot).is_null() {
                let form_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, reference)
                );
                let skinned = component_ni_pointer_get(e, skinned_slot);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004b_6dc0, crate::cell_refs::scenegraph::set_reference_id_on_scenegraph(e, crate::word_as(skinned), crate::word_as(form_id)));
            }
        }
        if !component_ni_pointer_get(e, skinned_slot).is_null() {
            let skinned = component_ni_pointer_get(e, skinned_slot);
            e.mem.set_u32(skinned.addr() + FIELD_E8, reference.addr());
        }
        if !component_ni_pointer_get(e, biped_slot).is_null() {
            let biped = component_ni_pointer_get(e, biped_slot);
            e.mem.set_u32(biped.addr() + FIELD_E8, reference.addr());
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043ef10
pub fn queued_file_construct(
    e: &mut Engine,
    this: Ptr,
    biped_anim: Ptr,
    context: u32,
    _unused_3: u32,
) -> Ptr {
    const QUEUED_HELMET_VTABLE: u32 = 0x0101_6b4c;
    const P_BIPED_ANIM: u32 = 0x28;
    const HELMET_MODELS_OFFSET: u32 = 0x2c;
    const ARGUMENT: u32 = 4;
    const HELMET_SLOT_COUNT: u32 = 0x14;
    const HELMET_MODEL_POINTER_CONSTRUCT: u32 = 0x0043_f060;
    const TASK_POINTER_DESTRUCT: u32 = 0x0044_cbf0;
    const HELMET_FACE_GEN_MODELS_OFFSET: u32 = 0x7c;
    const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
    const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
    const HELMET_CLONED_NODES_OFFSET: u32 = 0xcc;
    const C_FLAGS: u32 = 0x120;
    const P_REF: u32 = 0x11c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c590,
        crate::lockfree::queued_files::construct(e, crate::word_as(this), crate::word_as(context))
    );
    e.mem.set_u32(this.addr(), QUEUED_HELMET_VTABLE);
    e.mem
        .set_u32(this.byte_add(P_BIPED_ANIM).addr(), biped_anim.addr());
    e.call(
        0x00ec_782f,
        &args![
            this.byte_add(HELMET_MODELS_OFFSET),
            ARGUMENT,
            HELMET_SLOT_COUNT,
            HELMET_MODEL_POINTER_CONSTRUCT,
            TASK_POINTER_DESTRUCT
        ],
    );
    e.call(
        0x00ec_782f,
        &args![
            this.byte_add(HELMET_FACE_GEN_MODELS_OFFSET),
            ARGUMENT,
            HELMET_SLOT_COUNT,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    e.call(
        0x00ec_782f,
        &args![
            this.byte_add(HELMET_CLONED_NODES_OFFSET),
            ARGUMENT,
            HELMET_SLOT_COUNT,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f010,
        crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(biped_anim))
    ))
    .ptr::<()>();
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference.addr());
    this
}

// Typed from 0043f080
pub fn queued_file_destruct(e: &mut Engine, this: Ptr) {
    const HELMET_CLONED_NODES_OFFSET: u32 = 0xcc;
    const ARGUMENT: u32 = 4;
    const HELMET_SLOT_COUNT: u32 = 0x14;
    const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
    const HELMET_FACE_GEN_MODELS_OFFSET: u32 = 0x7c;
    const HELMET_MODELS_OFFSET: u32 = 0x2c;
    const TASK_POINTER_DESTRUCT: u32 = 0x0044_cbf0;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.byte_add(HELMET_CLONED_NODES_OFFSET)),
            crate::word_as(ARGUMENT),
            crate::word_as(HELMET_SLOT_COUNT),
            crate::word_as(NI_POINTER_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.byte_add(HELMET_FACE_GEN_MODELS_OFFSET)),
            crate::word_as(ARGUMENT),
            crate::word_as(HELMET_SLOT_COUNT),
            crate::word_as(NI_POINTER_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.byte_add(HELMET_MODELS_OFFSET)),
            crate::word_as(ARGUMENT),
            crate::word_as(HELMET_SLOT_COUNT),
            crate::word_as(TASK_POINTER_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c620,
        crate::lockfree::queued_files::destroy(e, crate::word_as(this))
    );
}

// Typed from 0043fa80
pub fn modelloader_initialize_count(e: &mut Engine, this: Ptr, matrix: Ptr) {
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    const FIELD_34: u32 = 0x34;
    for i in 0..COUNT {
        let value = e.mem.u32(matrix.addr() + VALUE * i);
        e.mem.set_u32((this.addr() + FIELD_34) + VALUE * i, value);
    }
}

// Typed from 00440310
pub fn queued_reference_attach_distant_3d(e: &mut Engine, this: Ptr, node: Ptr) {
    const P_REF: u32 = 0x28;
    const SLOT: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0x24;
    const THREAD_OWNER_OBJECT: u32 = 0x011d_ea0c;
    const TES_GLOBAL: u32 = 0x011d_ea10;
    const ARGUMENT: u32 = 0x20;
    const SP_ATTACH_DISTANT3_D_TASK: u32 = 0x38;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    let position = e.vcall(reference.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let orientation = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fa00,
            crate::refr_3d::collision::tes_object_refr_get_orientation(
                e,
                crate::word_as(reference),
                crate::word_as(buffer)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(Ptr::<()>::new(orientation))
            ); inline);
    });
    let scale = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(reference))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
    );
    let owner = e.mem.u32(THREAD_OWNER_OBJECT);
    let owner_thread = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(owner))
    );
    let current_thread = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    if owner_thread == current_thread {
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_0f70,
            crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(reference), crate::word_as(node))
        );
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let tes = e.mem.u32(TES_GLOBAL);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1ef0, crate::cell_refs::scene::load_reference(e, crate::word_as(tes), crate::word_as(reference), crate::word_as(cell), 0u32, 0u8); words tes, reference, cell, 0u32, 0u32);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5210, crate::forms::actor_base::set_starts_dead(e, crate::word_as(reference), 1u8); words reference, 1u32);
    } else {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let task = if block != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_04c0,
                crate::cell_refs::operations::modelloader_construct_7(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(reference),
                    crate::word_as(node)
                )
            )
            .addr()
        } else {
            0u32
        };
        let slot = this.byte_add(SP_ATTACH_DISTANT3_D_TASK);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x006f_74f0,
            crate::cell_refs::queue::task_pointer_assign(
                e,
                crate::word_as(slot),
                crate::word_as(task)
            )
        );
        let task = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        );
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_0710,
            crate::cell_refs::reference_lifecycle::modelloader_invoke_task_pointer_construct(
                e,
                crate::word_as(Ptr::<()>::new(loader)),
                crate::word_as(Ptr::<()>::new(task))
            ); inline);
    }
}

// Typed from 00440710
pub fn modelloader_invoke_task_pointer_construct(e: &mut Engine, this: Ptr, task: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    e.with_stack(FRAME_BYTES, |e, holder| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(
                e,
                crate::word_as(holder),
                crate::word_as(task)
            )
        );
        let queue = e.mem.u32(this.addr() + FIELD_1C);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_9240,
            crate::lockfree::queue::push(e, crate::word_as(queue), crate::word_as(holder))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(holder))
        );
    });
}

// Typed from 00442580
pub fn modelloader_invoke_task_pointer_construct_2(e: &mut Engine, this: Ptr, task: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const P_CLONE_REFERENCES_QUEUE: u32 = 0x38;
    e.with_stack(FRAME_BYTES, |e, slot| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(
                e,
                crate::word_as(slot),
                crate::word_as(task)
            )
        );
        let queue = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CLONE_REFERENCES_QUEUE).addr()));
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_9240,
            crate::lockfree::queue::push(e, crate::word_as(queue), crate::word_as(slot))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(slot))
        );
    });
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2600,
        crate::cell_refs::queue::release_first_when_clear(e, crate::word_as(this))
    );
}

// Typed from 004464c0
pub fn modelloader_get_offset_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    if index < e.mem.u32(this.addr()) {
        let entries = e.mem.u32(this.addr() + FIELD_4);
        e.mem.u32(entries + (index * STRIDE))
    } else {
        0
    }
}

// Typed from 00446cb0
pub fn modelloader_update_task_manager_task_count(e: &mut Engine, this: Ptr) {
    const TASK_MANAGER: u32 = 0x0120_2d98;
    const PATH_BUFFER_SIZE: u32 = 0x104;
    const LOADING_STATUS_FORMAT: u32 = 0x0101_6ff8;
    const STATUS_SHOWN_FLAG: u32 = 0x011c_3bfc;
    const WINDOW_TEXT: u32 = 0x011a_2fe8;
    const WINDOW_OWNER: u32 = 0x011d_ea0c;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6e10,
        crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
    ) != 0
    {
        return;
    }
    let references = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6c90,
        crate::cell_refs::methods::modelloader_get_offset_3(e, crate::word_as(this))
    );
    let cloning = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6dc0,
        crate::cell_refs::operations::modelloader_query_offset(e, crate::word_as(this))
    );
    let manager = e.mem.u32(TASK_MANAGER);
    let tasks = engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_91f0,
        crate::lockfree::map::count(e, crate::word_as(manager))
    );
    let post_processing = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6da0,
        crate::cell_refs::methods::modelloader_get_offset_4(
            e,
            crate::word_as(Ptr::<()>::new(manager))
        )
    );
    if (((tasks != 0) || (cloning != 0)) || (references != 0)) || (post_processing != 0) {
        e.with_stack(PATH_BUFFER_SIZE, |e, buffer| {
            e.call(
                0x0040_6d00,
                &args![
                    buffer,
                    PATH_BUFFER_SIZE,
                    LOADING_STATUS_FORMAT,
                    references,
                    cloning,
                    tasks,
                    post_processing
                ],
            );
        });
        e.mem.set_u8(STATUS_SHOWN_FLAG, 1);
    } else {
        if e.mem.u8(STATUS_SHOWN_FLAG) != 0 {
            e.mem.set_u8(STATUS_SHOWN_FLAG, 0);
            let text = e.mem.u32(WINDOW_TEXT);
            let owner = e.mem.u32(WINDOW_OWNER);
            let window = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, owner)
            );
            e.call(0x00fd_f2dc, &args![window, text]);
        }
    }
}

// Typed from 00447010
pub fn modelloader_get_frame_bytes(e: &mut Engine, this: Ptr, name: u32, model: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x10;
    let map = e.mem.u32(this.addr());
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), model.addr());
        e.vcall(map, SLOT, &args![name, slot, 0u32]).bool()
    })
}

// Typed from 00447040
pub fn modelloader_get_offset_3(e: &mut Engine, this: Ptr, name: u32, kf_model: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x10;
    let map = e.mem.u32(this.addr() + FIELD_4);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), kf_model.addr());
        e.vcall(map, SLOT, &args![name, slot, 0u32]).bool()
    })
}

// Typed from 00448330
pub fn modelloader_get_offset_4(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u8 {
    const FIELD_24: u32 = 0x24;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x10;
    let map = e.mem.u32(this.addr() + FIELD_24);
    e.with_stack(FRAME_BYTES, |e, holder| {
        e.mem.set_u32(holder.addr(), second);
        e.vcall(map, SLOT, &args![first, holder, 0u32]).u8()
    })
}

// Typed from 0044b0f0
pub fn modelloader_invoke_interlocked_increment(e: &mut Engine, this: Ptr) {
    const LOADED_FILE_LOCK: u32 = 0x011c_3b6c;
    while !e
        .call(0x0044_b130, &args![Ptr::<()>::new(LOADED_FILE_LOCK)])
        .bool()
    {}
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(Ptr::<()>::new(LOADED_FILE_LOCK))
        )
    );
}

// Typed from 0044b180
pub fn modelloader_release(e: &mut Engine, this: Ptr) {
    const LOADED_FILE_LOCK: u32 = 0x011c_3b6c;
    while !e
        .call(0x0044_b130, &args![Ptr::<()>::new(LOADED_FILE_LOCK)])
        .bool()
    {}
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(Ptr::<()>::new(LOADED_FILE_LOCK))
        )
    );
    if e.mem.u32(this.addr()) == 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b1f0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_13(
                e,
                crate::word_as(this),
                1u32
            )
        );
    }
}

// Typed from 0044f870
pub fn setting_collection_list_setting_remove(e: &mut Engine, this: Ptr, setting: u32) {
    const FRAME_BYTES: u32 = 4;
    const SETTINGS_LIST_OFFSET: u32 = 0x10c;
    e.with_stack(FRAME_BYTES, |e, argument| {
        e.mem.set_u32(argument.addr(), setting);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(this.byte_add(SETTINGS_LIST_OFFSET)),
                crate::word_as(argument)
            )
        );
    });
}

// Typed from 004506b0
pub fn tes_invoke_setting_lod_fade_out_mult_items(e: &mut Engine) {
    const SETTING_LOD_FADE_OUT_MULT_ITEMS: u32 = 0x011c_3d0c;
    const ARGUMENT_1: u32 = 2;
    const SETTING_LOD_FADE_OUT_MULT_ACTORS: u32 = 0x011c_3ec0;
    const ARGUMENT_1_2: u32 = 3;
    const SETTING_LOD_FADE_OUT_MULT_OBJECTS: u32 = 0x011c_3d78;
    const FIELD_0: u32 = 0;
    const FIELD_1: u32 = 1;
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    const FIELD_8: u32 = 8;
    const FIELD_A: u32 = 0xa;
    let items = component_setting_float(e, SETTING_LOD_FADE_OUT_MULT_ITEMS);
    e.inline_helper()
        .call(0x0045_04f0, &engine_core::args![ARGUMENT_1, items]);
    let actors = component_setting_float(e, SETTING_LOD_FADE_OUT_MULT_ACTORS);
    e.inline_helper()
        .call(0x0045_04f0, &engine_core::args![ARGUMENT_1_2, actors]);
    let objects = component_setting_float(e, SETTING_LOD_FADE_OUT_MULT_OBJECTS);
    for index in [FIELD_0, FIELD_1, FIELD_4, FIELD_5, FIELD_8, FIELD_A] {
        e.inline_helper()
            .call(0x0045_04f0, &engine_core::args![index, objects]);
    }
}

// Typed from 00450c50
pub fn tes_construct(e: &mut Engine, this: Ptr) {
    const SCOPE_GUARD_SIZE: u32 = 4;
    const ARGUMENT: u32 = 0x1d;
    const TES_CPP_PATH: u32 = 0x0101_7874;
    const ARGUMENT_2: u32 = 0x286;
    const ARGUMENT_3: u32 = 0xa0;
    const P_WATER_SYSTEM: u32 = 0x64;
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(TES_CPP_PATH), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, TES_CPP_PATH, ARGUMENT_2);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
        let water_system = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004e_1650, crate::forms::run_004e0540::fn_004e1650(e, crate::word_as(block))).addr()
        };
        e.mem.set_u32(
            this.byte_add(P_WATER_SYSTEM).addr(),
            (Ptr::<()>::new(water_system)).addr(),
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0049c860
pub fn bg_auto_water_generate_placeable_water_for_cell(e: &mut Engine, cell: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1d;
    const RECORD: u32 = 0x0101_e018;
    const ARGUMENT_2: u32 = 0x53;
    const GLOBAL: u32 = 0x011c_57ac;
    const GLOBAL_2: u32 = 0x011c_57b0;
    e.with_stack(FRAME_BYTES, |e, timer| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(timer), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words timer, ARGUMENT, 1u32, RECORD, ARGUMENT_2);
        if (cell.addr() != 0) && engine_core::typed_call!(crate::scene::FAMILY, 0x0045_18e0, crate::scene::frame::cell_has_water(e, crate::word_as(cell))) {
            let point_array = e.mem.u32(GLOBAL);
            if point_array != 0 {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(point_array), 1u8); words point_array, 1u32);
            }
            let water_list = e.mem.u32(GLOBAL_2);
            if water_list != 0 {
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x004e_d900, crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(e, crate::word_as(water_list)));
            }
            e.inline_helper().call(0x0049_c930, &args![cell]);
            e.inline_helper().call(0x0049_db60, &args![cell]);
            e.inline_helper().call(0x0049_e410, &args![cell]);
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(timer)));
    });
}

// Typed from 0049eea0
pub fn bgsautowater_initialize_offset(e: &mut Engine, this: Ptr, point: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x30;
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let value = e.mem.u32(point.addr().wrapping_add(offset));
        e.mem
            .set_u32(this.addr().wrapping_add(VALUE + offset), value);
    }
}

// Typed from 004a1a50
pub fn bgsdecalmanager_update_singleton_getter(e: &mut Engine, object: u32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_14: u32 = 0x14;
    if object == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), object);
        let singleton = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_fef0,
            crate::cell_refs::operations::initialize_globals(e)
        )
        .addr();
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(singleton + FIELD_14),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 004a2c70
pub fn bgsdecalmanager_construct(
    e: &mut Engine,
    this: Ptr,
    particle_data: u32,
    impact_data: u32,
    decals_to_emit: u32,
) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const P_DECAL_IMPACT_DATA: u32 = 8;
    const B_FINISHED: u32 = 4;
    let slot = this.addr() + FIELD_C;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(slot),
            crate::word_as(particle_data)
        )
    );
    e.mem.set_u32(
        this.byte_add(P_DECAL_IMPACT_DATA).addr(),
        (Ptr::<()>::new(impact_data)).addr(),
    );
    e.mem.set_i32(
        this.addr(),
        i32::from_ne_bytes(decals_to_emit.to_ne_bytes()),
    );
    e.mem
        .set_u8(this.byte_add(B_FINISHED).addr(), u8::from(false));
    this
}

// Typed from 004a3970
pub fn bgsdecalmanager_initialize(e: &mut Engine, out: Ptr, source: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0x30;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const VALUE_2: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        for index in 0..COUNT {
            let scratch = frame.addr() + VALUE * index;
            let item = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8700,
                crate::cell_refs::tes_p2::fn_00458700(
                    e,
                    crate::word_as(source),
                    crate::word_as(scratch),
                    crate::word_as(index)
                )
            )
            .addr();
            let value = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_86d0,
                crate::cell_refs::tes_p2::fn_004586d0(e, crate::word_as(item))
            );
            e.mem.set_f32(out.addr() + VALUE_2 * index, value);
        }
    });
    out
}

// Typed from 004a3f70
pub fn initialize_frame_bytes(e: &mut Engine, this: Ptr, value: u32) {
    const FRAME_BYTES: u32 = 4;
    const M_FILTER_INFO: u32 = 0x24;
    let loaded = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )
    });
    let input = this;
    e.mem.set_u32(input.byte_add(M_FILTER_INFO).addr(), loaded);
}

// Typed from 004a5ff0
pub fn ni_object_construct(
    e: &mut Engine,
    this: Ptr,
    center: Ptr,
    size: Ptr,
    rotation: Ptr,
) -> Ptr {
    const OCCLUSION_PLANE_VTABLE: u32 = 0x0101_e794;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const COUNT_2: u32 = 9;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_44: u32 = 0x44;
    const FIELD_A8: u32 = 0xa8;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 4;
    const MEMBER_18_SET_UP: u32 = 0x0068_15c0;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_E5: u32 = 0xe5;
    const FIELD_40: u32 = 0x40;
    const FIELD_EA: u32 = 0xea;
    let t = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(t, OCCLUSION_PLANE_VTABLE);
    for word in 0..COUNT {
        let v = e.mem.u32(center.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_8) + VALUE * word, v);
    }
    let first = e.mem.u32(size.addr());
    let second = e.mem.u32(size.addr() + FIELD_4);
    e.mem.set_u32(t + FIELD_14, first);
    e.mem.set_u32(t + FIELD_18, second);
    for word in 0..COUNT_2 {
        let v = e.mem.u32(rotation.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_1C) + VALUE * word, v);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c620,
        crate::cell_refs::tes_p2::ni_frustum_planes_ni_frustum_planes(
            e,
            crate::word_as(t + FIELD_44)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(t + FIELD_A8),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(MEMBER_18_SET_UP)
        )
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, t + FIELD_D8)
    );
    e.mem.set_u8(t + FIELD_E4, 1);
    e.mem.set_u8(t + FIELD_E5, 1);
    e.mem.set_u32(t + FIELD_40, 0);
    e.mem.set_u8(t + FIELD_EA, 1);
    this
}

// Typed from 004a6fc0
pub fn bgsprimitive_construct(e: &mut Engine, this: Ptr, center: Ptr, size: Ptr) -> Ptr {
    const MULTI_BOUND_AABB_VTABLE: u32 = 0x0101_e8e4;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    let t = this.addr();
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f980,
        crate::multibound::shape::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(t, MULTI_BOUND_AABB_VTABLE);
    for word in 0..COUNT {
        let v = e.mem.u32(center.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_C) + VALUE * word, v);
    }
    for word in 0..COUNT {
        let v = e.mem.u32(size.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_18) + VALUE * word, v);
    }
    this
}

// Typed from 004a70b0
pub fn bgsprimitive_construct_2(
    e: &mut Engine,
    this: Ptr,
    center: Ptr,
    size: Ptr,
    rotation: Ptr,
) -> Ptr {
    const MULTI_BOUND_OBB_VTABLE: u32 = 0x0101_e9a4;
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    const FIELD_24: u32 = 0x24;
    let t = this.addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_6fc0,
        crate::cell_refs::reference_lifecycle::bgsprimitive_construct(
            e,
            crate::word_as(this),
            crate::word_as(center),
            crate::word_as(size)
        ); inline);
    e.mem.set_u32(t, MULTI_BOUND_OBB_VTABLE);
    for word in 0..COUNT {
        let v = e.mem.u32(rotation.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_24) + VALUE * word, v);
    }
    this
}

// Typed from 004a7b40
pub fn bs_multi_bound_sphere_bs_multi_bound_sphere(
    e: &mut Engine,
    this: Ptr,
    center: Ptr,
    radius: f32,
) -> Ptr {
    const MULTI_BOUND_SPHERE_VTABLE: u32 = 0x0101_ea8c;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    let t = this.addr();
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f980,
        crate::multibound::shape::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(t, MULTI_BOUND_SPHERE_VTABLE);
    for word in 0..COUNT {
        let v = e.mem.u32(center.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_C) + VALUE * word, v);
    }
    e.mem.set_u32(t + FIELD_18, {
        let bits = radius.to_bits();
        engine_core::x87::x87_quiet_bits(bits)
    });
    this
}

// Typed from 004a7ba0
pub fn bs_multi_bound_sphere_set_center(e: &mut Engine, this: Ptr, center: Ptr) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    for word in 0..COUNT {
        let v = e.mem.u32(center.addr() + VALUE * word);
        e.mem.set_u32((this.addr() + FIELD_C) + VALUE * word, v);
    }
}

// Typed from 004ab230
pub fn bipedanim_address_of_bones_offset(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const BONES_OFFSET: u32 = 4;
    const VALUE: u32 = 8;
    const P_PARENT: u32 = 4;
    Ptr::<()>::new(
        e.mem.u32(
            ((Ptr::<()>::new(this.addr().wrapping_add(BONES_OFFSET + (VALUE * index))))
                .byte_add(P_PARENT))
            .addr(),
        ),
    )
}

// Typed from 004d9280
pub fn ragdolldata_invoke_float_swap(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    for offset in [FIELD_4, FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr().wrapping_add(offset)),
                0u32
            )
        );
    }
}

// Typed from 004d9330
pub fn rag_doll_data_rag_doll_data(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const P_BONE_ARRAY: u32 = 4;
    const COUNT: u32 = 3;
    const ORIGIN: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_8)
    );
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u32(this.byte_add(P_BONE_ARRAY).addr(), 0);
    for i in 0..COUNT {
        let word = e.mem.u32(ORIGIN + VALUE * i);
        e.mem.set_u32((base + FIELD_8) + VALUE * i, word);
    }
    this
}

// Typed from 004d9780
pub fn rag_doll_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_8: u32 = 8;
    const P_BONE_ARRAY: u32 = 4;
    const BONE_SIZE: u32 = 0x1c;
    if other.is_null() {
        return true;
    }
    if e.mem.u8(this.addr()) != e.mem.u8(other.addr()) {
        return true;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(other.addr() + FIELD_8)
        )
    ) {
        return true;
    }
    let count = u32::from(e.mem.u8(this.addr()));
    if count != 0 {
        let mine = e.mem.u32(this.byte_add(P_BONE_ARRAY).addr());
        let theirs = e.mem.u32(other.byte_add(P_BONE_ARRAY).addr());
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(
                e,
                crate::word_as(mine),
                crate::word_as(theirs),
                crate::word_as(count * BONE_SIZE)
            )
        ))
        .u32()
            != 0
        {
            return true;
        }
    }
    false
}

// Typed from 004d9800
pub fn rag_doll_data_update_data_from_reference(e: &mut Engine, this: Ptr, reference: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x1d0;
    const SLOT_2: u32 = 0x100;
    e.with_stack(FRAME_BYTES, |e, placed| {
        e.mem.set_u32(placed.addr(), 0);
        let mut ok = 1u8;
        if (!reference.is_null()) && (e.vcall(reference.addr(), SLOT, &args![]).u32() != 0) {
            let root = e.vcall(reference.addr(), SLOT, &args![]).u32();
            let object = component_node_object(e, root);
            if e.vcall(reference.addr(), SLOT_2, &args![]).bool() {
                e.inline_helper()
                    .call(0x004d_a340, &engine_core::args![this, reference]);
            }
            if e.mem.u8(this.addr()) == 0 {
                e.inline_helper().call(0x004d_a010, &args![this, reference]);
            }
            if e.mem.u8(this.addr()) != 0 {
                ok = e
                    .inline_helper()
                    .call(
                        0x004d_9bd0,
                        &args![this, Ptr::<()>::new(object), placed, 0u32],
                    )
                    .u8();
            }
            if ok == 0 {
                e.inline_helper().call(0x004d_a010, &args![this, reference]);
            }
        }
        let count = u32::from(e.mem.u8(this.addr()));
        (e.mem.u32(placed.addr()) == count) && (ok != 0)
    })
}

// Typed from 004dce50
pub fn renderer_test_renderer_getter(e: &mut Engine, color: Ptr) -> bool {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const LIGHT_COLOR: u32 = 0x011c_74b8;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0xac;
    for i in 0..COUNT {
        let word = e.mem.u32(color.addr().wrapping_add(VALUE * i));
        e.mem.set_u32(LIGHT_COLOR + VALUE * i, word);
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    ) == 0
    {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(local),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        for i in 0..COUNT {
            let word = engine_core::x87::x87_quiet_bits(e.mem.u32(LIGHT_COLOR + VALUE * i));
            e.mem.set_u32(local.addr() + VALUE * i, word);
        }
        e.mem.set_u32(local.addr() + FIELD_C, 0);
        let renderer = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        );
        e.vcall(renderer, SLOT, &args![local]);
    });
    true
}

// Typed from 004dd180
pub fn renderer_test_windowed_from_setting(e: &mut Engine, multisample: u32, format: u32) -> bool {
    const RENDERER_POINTER: u32 = 0x011c_73b4;
    const B_FULL_SCREEN: u32 = 0x011c_77b4;
    const SLOT: u32 = 0x2c;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
    )) == 0
    {
        return false;
    }
    let format = if format != 0 {
        format
    } else {
        let index = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c270,
            crate::cell_refs::fields::renderer_read_renderer_arg_5(e)
        );
        e.inline_helper()
            .call(0x004d_cbe0, &engine_core::args![index])
            .u32()
    };
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
    );
    let direct3d = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c040,
        crate::cell_refs::fields::renderer_read_direct3d_object(e)
    );
    let windowed = u32::from(engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_9930, crate::game_update::readers::setting_off(e, crate::word_as(B_FULL_SCREEN)); registers B_FULL_SCREEN).u8());
    let renderer = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
    );
    let device_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_d220,
        crate::cell_refs::fields::renderer_read_u32_at_5c8(
            e,
            crate::word_as(Ptr::<()>::new(renderer))
        )
    );
    let adapter = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c210,
            crate::cell_refs::components::renderer_query_i_adapter(e)
        )
        .to_ne_bytes(),
    );
    let result = e
        .vcall(
            direct3d,
            SLOT,
            &args![adapter, device_type, format, windowed, multisample, 0u32],
        )
        .i32();
    result >= 0
}

// Typed from 004e7680
pub fn teswater_query_allocation_scope_construct(e: &mut Engine, _unused_0: u32, data: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1d;
    const TESWATER_SOURCE_PATH: u32 = 0x0102_301c;
    const ARGUMENT_2: u32 = 0xb91;
    const ARGUMENT_3: u32 = 0xc4;
    e.with_stack(FRAME_BYTES, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(ARGUMENT), 1u8, crate::word_as(TESWATER_SOURCE_PATH), crate::word_as(ARGUMENT_2)); words scope, ARGUMENT, 1u32, TESWATER_SOURCE_PATH, ARGUMENT_2);
        let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT_3)));
        let shape = if memory == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4480, crate::nimain::tri_shape::construct_with_data(e, crate::word_as(memory), crate::word_as(data)); registers memory, data).u32()
        };
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
        shape
    })
}

// Typed from 004ed190
pub fn teswater_set_render_object_device_offset(
    e: &mut Engine,
    this: u32,
    first: i32,
    count: i32,
    array: u32,
) {
    const RENDER_OBJECT_DEVICE_OFFSET: u32 = 0x288;
    const STRIDE: u32 = 0x10;
    const SLOT: u32 = 0xdc;
    const FIELD_1: i32 = 1;
    let mut i = 0i32;
    while i < count {
        let device = e.mem.u32(this + RENDER_OBJECT_DEVICE_OFFSET);
        let plane = array.wrapping_add((u32::from_ne_bytes(i.to_ne_bytes())).wrapping_mul(STRIDE));
        e.vcall(device, SLOT, &args![first.wrapping_add(i), plane]);
        i += FIELD_1;
    }
}

// Typed from 004ed5f0
pub fn placeable_water_group_placeable_water_group(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_64: u32 = 0x64;
    const FIELD_70: u32 = 0x70;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_88: u32 = 0x88;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_A8: u32 = 0xa8;
    const B_RENDER_SILHOUETTE_REFLECTIONS: u32 = 0x60;
    const B_RENDER_GROUP_REFLECTIONS: u32 = 0x5f;
    const B_GROUP_AT_WORLD_SPACE_WATER_HEIGHT: u32 = 0x5c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(base + FIELD_4))
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(base + FIELD_14))
    );
    for offset in [FIELD_24, FIELD_30, FIELD_3C, FIELD_48] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f200,
            crate::animation::anim_object::list_construct(e, crate::word_as(base + offset))
        );
    }
    for offset in [FIELD_54, FIELD_58] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    for offset in [FIELD_64, FIELD_70, FIELD_7C, FIELD_88] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f200,
            crate::animation::anim_object::list_construct(e, crate::word_as(base + offset))
        );
    }
    for offset in [FIELD_94, FIELD_98, FIELD_A4, FIELD_A8] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    component_assign_slot(e, base + FIELD_94, 0);
    component_assign_slot(e, base + FIELD_98, 0);
    component_assign_slot(e, base + FIELD_58, 0);
    e.mem.set_u8(
        this.byte_add(B_RENDER_SILHOUETTE_REFLECTIONS).addr(),
        u8::from(false),
    );
    e.mem.set_u8(
        this.byte_add(B_RENDER_GROUP_REFLECTIONS).addr(),
        u8::from(false),
    );
    e.mem.set_u8(
        this.byte_add(B_GROUP_AT_WORLD_SPACE_WATER_HEIGHT).addr(),
        u8::from(false),
    );
    this
}

// Typed from 00527fc0
pub fn exteriorcellloader_invoke_frame_bytes(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 8;
    const FIELD_4: u32 = 4;
    const GLOBAL: u32 = 0x0120_2d98;
    e.with_stack(FRAME_BYTES, |e, stack| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8c70,
            crate::cell_refs::lifecycle::exteriorcellloader_construct_2(e, crate::word_as(stack))
        );
        while !engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x006e_bde0,
            crate::lockfree::map::iterator_at_end(e, crate::word_as(stack))
        ) {
            e.with_stack(FRAME_BYTES_2, |e, item| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_8cb0,
                    crate::forms::fallout_shared::store_counted(e, crate::word_as(item), 0u32)
                );
                let removed = e
                    .call(
                        0x0090_6570,
                        &args![this, stack, item.addr() + FIELD_4, item, 1u32],
                    )
                    .bool();
                if removed {
                    let task = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, item)
                    );
                    let manager = e.mem.u32(GLOBAL);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_ac40,
                        crate::cell_refs::queue::cancel_task(
                            e,
                            crate::word_as(manager),
                            crate::word_as(task),
                            0
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_cbf0,
                    crate::cell_refs::queue::task_pointer_release(e, crate::word_as(item))
                );
            });
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8800,
            crate::cell_refs::fields::exteriorcellloader_install_vtable(e, crate::word_as(stack))
        );
    });
}

// Typed from 00528080
pub fn exteriorcellloader_query_frame_bytes(e: &mut Engine, this: Ptr, x: u16, y: u16) -> u8 {
    const FRAME_BYTES: u32 = 0x10;
    const SLOT: u32 = 8;
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(x), crate::word_as(y)); words x, y);
    e.with_stack(FRAME_BYTES, |e, iter| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(e, crate::word_as(iter), 0u32)
        );
        let found = e.vcall(this.addr(), SLOT, &args![key, iter]).u8();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(iter))
        );
        found
    })
}

// Typed from 005283c0
pub fn exterior_cell_loader_queue_cell_load(
    e: &mut Engine,
    this: Ptr,
    worldspace: u32,
    x: u32,
    y: u32,
) {
    const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;
    const ARGUMENT: u32 = 0x20;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x10;
    const GLOBAL: u32 = 0x0120_2d98;
    const SLOT_2: u32 = 0x48;
    if worldspace == 0 {
        return;
    }
    let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_75a0,
        crate::cell_refs::world_terrain::get_cell_from_cell_coord(
            e,
            crate::word_as(worldspace),
            crate::word_as(x),
            crate::word_as(y)
        )
    ))
    .u32();
    let tes = e.mem.u32(TES_SINGLETON_GLOBAL);
    if (cell != 0)
        && (engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3490,
            crate::game_update::tes_buffers::contains(e, crate::word_as(tes), crate::word_as(cell))
        ) != 0)
    {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b90,
            crate::game_update::tes_buffers::add_to_buffer(
                e,
                crate::word_as(tes),
                crate::word_as(cell)
            )
        );
        return;
    }
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_8080, crate::cell_refs::reference_lifecycle::exteriorcellloader_query_frame_bytes(e, crate::word_as(this), crate::word_as(u16::from_le_bytes([x.to_le_bytes()[0], x.to_le_bytes()[1]])), crate::word_as(u16::from_le_bytes([y.to_le_bytes()[0], y.to_le_bytes()[1]]))); inline)
        != 0
    {
        return;
    }
    let data = e
        .call(0x0052_85c0, &args![this, worldspace, x, y])
        .ptr::<()>();
    if data.is_null() {
        return;
    }
    let allocation = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let task = if allocation == 0 {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_7c00,
            crate::cell_refs::lifecycle::exteriorcellloader_construct(
                e,
                crate::word_as(Ptr::<()>::new(allocation)),
                crate::word_as(this),
                crate::word_as(data)
            )
        ))
        .ptr::<()>()
    };
    e.with_stack(FRAME_BYTES, |e, holder| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_8cb0, crate::forms::fallout_shared::store_counted(e, crate::word_as(holder), crate::word_as(task)));
        let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(u16::from_le_bytes([x.to_le_bytes()[0], x.to_le_bytes()[1]])), crate::word_as(u16::from_le_bytes([y.to_le_bytes()[0], y.to_le_bytes()[1]]))); words u16::from_le_bytes([x.to_le_bytes()[0], x.to_le_bytes()[1]]), u16::from_le_bytes([y.to_le_bytes()[0], y.to_le_bytes()[1]]));
        e.vcall(this.addr(), SLOT, &args![key, holder, 1u32]);
        let held = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        );
        let manager = e.mem.u32(GLOBAL);
        e.vcall(manager, SLOT_2, &args![held]);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(holder)));
    });
}

// Typed from 0053a510
pub fn coord_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_30: u32 = 0x30;
    for offset in [FIELD_0, FIELD_8, FIELD_1C, FIELD_30] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, this.byte_add(offset))
        );
    }
    this
}

// Typed from 00540750
pub fn tesland_update_hk_array_allocator(e: &mut Engine, this: Ptr, new_size: i32) {
    const FRAME_BYTES: u32 = 4;
    let allocator = e.with_stack(FRAME_BYTES, |e, zero| {
        e.mem.set_u8(zero.addr(), 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(zero),
                crate::word_as(this)
            )
        )
    });
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_0860, crate::cell_refs::world_terrain::resize_byte_array(e, crate::word_as(this), crate::word_as(allocator), crate::word_as(new_size)); inline);
}

// Typed from 00540ad0
pub fn tesland_release(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    let allocator = e.with_stack(FRAME_BYTES, |e, zero| {
        e.mem.set_u8(zero.addr(), 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(zero),
                crate::word_as(this)
            )
        )
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0054_0b70,
        crate::forms::fallout_shared::release_buffer(
            e,
            crate::word_as(this),
            crate::word_as(allocator)
        )
    );
}

// Typed from 00540b00
pub fn tesland_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const BLOCK_ARRAY_VTABLE: u32 = 0x0102_e46c;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), BLOCK_ARRAY_VTABLE);
    e.mem.set_u16(this.addr() + FIELD_8, max_size);
    e.mem.set_u16(this.addr() + FIELD_E, grow_by);
    e.mem.set_u16(this.addr() + FIELD_A, 0);
    e.mem.set_u16(this.addr() + FIELD_C, 0);
    let table = if (e.mem.u16(this.addr() + FIELD_8)) != 0 {
        let count = u32::from(e.mem.u16(this.addr() + FIELD_8));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(count))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(this.addr() + FIELD_4, table);
    this
}

// Typed from 00546970
pub fn tesobjectcell_update_extra_list_get_type_1(e: &mut Engine, this: Ptr) {
    const EXTRA_DATA_OFFSET: u32 = 0x28;
    const STATIC_OBJECT: u32 = 0x011c_a088;
    const B_CELL_DETACHED: u32 = 0xd1;
    let list = this.byte_add(EXTRA_DATA_OFFSET);
    let extra = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b9a0,
        crate::extra_data::cell_data::havok_world(e, crate::word_as(list))
    ))
    .ptr::<()>();
    if !extra.is_null() && e.mem.u32(STATIC_OBJECT) != 0 {
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_1c80,
            crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(extra))
        );
        let object = e.mem.u32(STATIC_OBJECT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_42f0, crate::havok::unplaced_a_006::fo_island_listener_detach(e, crate::word_as(object), crate::word_as(value)); registers object, value);
    }
    e.call(0x0045_12a0, &args![this, 1u32]);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_5030, crate::cell_refs::cell_state::clear_loaded_data(e, crate::word_as(this)); inline);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b8d0,
        crate::extra_data::cell_data::set_havok_world(e, crate::word_as(list), 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6a00,
        crate::cell_refs::records::set_tes_object_cell_i_queued_ref_count(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6a20,
        crate::cell_refs::records::set_tes_object_cell_i_critical_queued_ref_count(
            e,
            crate::word_as(this)
        )
    );
    e.call(0x0045_12a0, &args![this, 0u32]);
    e.mem
        .set_u8(this.byte_add(B_CELL_DETACHED).addr(), u8::from(false));
}

// Typed from 00546fb0
pub fn tes_object_cell_get_land(e: &mut Engine, this: Ptr) -> Ptr {
    const P_CELL_LAND: u32 = 0x4c;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1b;
    const SOURCE_FILE: u32 = 0x0102_ed68;
    const ARGUMENT_2: u32 = 0xfb6;
    const ARGUMENT_3: u32 = 0x2c;
    if component_is_interior(e, this) || component_persistent_flag(e, this) {
        return Ptr::<()>::NULL;
    }
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_LAND).addr()))).is_null() {
        e.with_stack(FRAME_BYTES, |e, scope| {
            engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(ARGUMENT_2)); words scope, ARGUMENT, 1u32, SOURCE_FILE, ARGUMENT_2);
            let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3)))).ptr::<()>();
            let land = if block.is_null() {
                Ptr::<()>::NULL
            } else {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_3120, crate::cell_refs::tesland::tes_object_land_tes_object_land(e, crate::word_as(block)))).ptr::<()>()
            };
            e.mem
                .set_u32(this.byte_add(P_CELL_LAND).addr(), land.addr());
            let land = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_LAND).addr()));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_40e0, crate::cell_refs::tesland::tes_object_land_set_cell(e, crate::word_as(land), crate::word_as(this)));
            engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
        });
    }
    Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_LAND).addr()))
}

// Typed from 005474b0
pub fn tesobjectcell_update_cell_extra_data_list(
    e: &mut Engine,
    this: Ptr,
    _unused_argument: u32,
) -> u32 {
    const STATIC_RECORD_GUARD: u32 = 0x011c_a1d0;
    const COUNT: u32 = 3;
    const ZERO_VECTOR: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const STATIC_RECORD_COPY: u32 = 0x011c_a1c4;
    const STATIC_RECORD_LAST: u32 = 0x011c_a1c0;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let guard = e.mem.u32(STATIC_RECORD_GUARD);
    if (guard & 1) == 0 {
        e.mem.set_u32(STATIC_RECORD_GUARD, guard | 1);
        for word in 0..COUNT {
            let value = e.mem.u32(ZERO_VECTOR + VALUE * word);
            e.mem.set_u32(STATIC_RECORD_COPY + VALUE * word, value);
        }
    }
    let mut result = 0u32;
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    let value = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_bde0,
        crate::extra_data::cell_data::music_type(e, crate::word_as(list))
    );
    if (value != 0) || component_is_interior(e, this) {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_1ae0,
            crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
        );
        return value;
    }
    if !component_is_interior(e, this) {
        let world = component_world_space(e, this);
        if !world.is_null() {
            result = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(world)
                )
            )
            .addr();
            e.mem.set_u32(STATIC_RECORD_LAST, result);
        }
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
    result
}

// Typed from 005533f0
pub fn tesobjectcell_update_holder_get_world(e: &mut Engine, this: Ptr, value: u32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_70: u32 = 0x70;
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(this))
    );
    if world != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_3820,
            crate::havok::hkpworld_b::push_entity_listener(
                e,
                crate::word_as(world),
                crate::word_as(value)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_99c0,
            crate::env::loadedareabound::fn_006299c0(
                e,
                crate::word_as(this.byte_add(FIELD_70)),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00553540
pub fn hkp_world_cinfo_destructor(e: &mut Engine, this: Ptr) {
    const CINFO_VTABLE: u32 = 0x0102_f0ec;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_58: u32 = 0x58;
    e.mem.set_u32(this.addr(), CINFO_VTABLE);
    for offset in [FIELD_6C, FIELD_5C, FIELD_58] {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_8e80,
            crate::cell_refs::methods::tesobjectcell_release(
                e,
                crate::word_as(this.byte_add(offset))
            )
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8e10,
        crate::cell_refs::tesland::fn_00538e10(e, crate::word_as(this))
    );
}

// Typed from 00553ee0
pub fn tes_object_cell_pick(e: &mut Engine, this: Ptr, query: Ptr) -> u32 {
    const SLOT: u32 = 0xc8;
    const FRAME_BYTES: u32 = 4;
    const PICK_OWN_NODE_TYPE: u32 = 0x11;
    let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if world.is_null() || (!e.vcall(world.addr(), SLOT, &args![query]).bool()) {
        return 0;
    }
    let shape = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6fd0,
        crate::havok::world_queries::bhk_pick_data_get_hk_rigid_body(e, crate::word_as(query))
    )
    .addr();
    let entry = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, crate::word_as(shape))
    );
    if entry != 0 {
        let own_node = e.with_stack(FRAME_BYTES, |e, out| {
            let source = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(entry), crate::word_as(out))
            )
            .addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(source))
            ) == PICK_OWN_NODE_TYPE
        });
        if own_node {
            return engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0054_5cb0,
                crate::multibound::getters::cell_3d(e, crate::word_as(this))
            );
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6fb0,
        crate::havok::methods::bhk_pick_data_get_ni_av_object(e, crate::word_as(query))
    )
    .addr()
}

// Typed from 00553fc0
pub fn tesobjectcell_initialize(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const ARGUMENT: u32 = 3;
    for index in 0..COUNT {
        let component = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0056_0d30,
            crate::dispatch::math::lane(e, crate::word_as(destination), crate::word_as(index))
        )
        .addr();
        let value = e.mem.f32(source.addr() + VALUE * index);
        e.mem.set_f32(component, value);
    }
    let component = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(destination), crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_f32(component, 0.0f32);
    destination
}

// Typed from 00554720
pub fn tesobjectcell_invoke_scale_vector(e: &mut Engine, this: Ptr, vector: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, scaled| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, scaled)
        );
        let scaled = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(scaled), crate::word_as(vector))
        )
        .addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_a1f0,
            crate::havok::world_m::bounds(e, crate::word_as(this), crate::word_as(scaled))
        );
    });
}

// Typed from 005578f0
pub fn tesobjectcell_invoke_cell_node_d(e: &mut Engine, this: Ptr) {
    const CELL_LOCATION_MARKER_NAME: u32 = 0x0102_f154;
    const SLOT: u32 = 0xf0;
    const FIELD_1: u32 = 1;
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0052_4cf0,
        crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(this))
    );
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32() {
        let entry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))).addr();
        if entry != 0 {
            let holder = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(entry)));
            let name = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder)));
            if (name != 0)
                && (e
                    .call(0x0040_8b20, &args![name, CELL_LOCATION_MARKER_NAME])
                    .u32()
                    == 0)
            {
                e.vcall(node, SLOT, &args![index]);
            }
        }
        index += FIELD_1;
    }
}

// Typed from 00557be0
pub fn tesobjectcell_invoke_scene_cell_count(e: &mut Engine, _this: Ptr) {
    const SCENE_SINGLETON: u32 = 0x011d_ea10;
    const FIELD_1: u32 = 1;
    let scene = e.mem.u32(SCENE_SINGLETON);
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3980,
            crate::game_update::tes_helpers::loaded_cells_count(e, crate::word_as(scene))
        )
    {
        let cell = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_9470,
            crate::cell_refs::tes_p2::fn_00459470(e, crate::word_as(scene), crate::word_as(index))
        );
        if cell != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_7ae0, crate::cell_refs::cell_state::finish_detail_fade(e, crate::word_as(Ptr::<()>::new(cell))); inline);
        }
        index += FIELD_1;
    }
}

// Typed from 00559f20
pub fn tesobjectcell_update_queued_attach_destruct(
    e: &mut Engine,
    _this: Ptr,
    item: Ptr,
    key: u32,
    value_child: u32,
    value_node: u32,
    value_flag: u32,
) {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(item.addr() + FIELD_4, key);
    e.with_stack(FRAME_BYTES, |e, value| {
        e.mem.set_u32(value.addr(), value_child);
        e.mem.set_u32(value.addr() + FIELD_4, value_node);
        e.mem.set_u32(value.addr() + FIELD_8, value_flag);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_9900,
            crate::cell_refs::lifecycle::tesobjectcell_initialize_3(
                e,
                crate::word_as(Ptr::<()>::new(item.addr() + FIELD_8)),
                crate::word_as(value)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_08d0,
            crate::havok::camera_caster::camera_caster_release(e, crate::word_as(value))
        );
    });
}

// Typed from 0055a040
pub fn tesobjectcell_call_member_queued_attach_destruct(e: &mut Engine, this: Ptr, item: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, empty| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_a0c0,
            crate::cell_refs::lifecycle::tesobjectcell_construct_6(e, crate::word_as(empty), 0u32)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_9900,
            crate::cell_refs::lifecycle::tesobjectcell_initialize_3(
                e,
                crate::word_as(Ptr::<()>::new(item.addr() + FIELD_8)),
                crate::word_as(empty)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_08d0,
            crate::havok::camera_caster::camera_caster_release(e, crate::word_as(empty))
        );
    });
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_a1e0,
        crate::cell_refs::methods::deallocate_destruct(
            e,
            crate::word_as(this.byte_add(FIELD_C)),
            crate::word_as(item)
        )
    );
}

// Typed from 0055ac40
pub fn tesobjectrefr_update_list_remove(e: &mut Engine, this: Ptr, item: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_84C: u32 = 0x84c;
    if item.is_null() {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(this.addr() + FIELD_84C),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 005604b0
pub fn tesobjectrefr_update_form_save_data(e: &mut Engine, this: Ptr, record: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const S_ACTIVE_BONE_COUNT: u32 = 2;
    const S_INACTIVE_BONE_COUNT: u32 = 4;
    const ARGUMENT: u32 = 2;
    const I_MODE: u32 = 8;
    const VALUE: u32 = 0x12;
    const B_RECURSE: u32 = 4;
    const P_USER_DATA: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x0056_0a10;
    let obj3d = component_loaded_3d(e, this.addr());
    if obj3d != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(record),
                1u32
            )
        );
        e.with_stack(FRAME_BYTES, |e, frame| {
            let count_slot = frame.addr();
            let walk = Ptr::<()>::new(frame.addr() + FIELD_4);
            let active = e.mem.u16(record.byte_add(S_ACTIVE_BONE_COUNT).addr());
            let inactive = e.mem.u16(record.byte_add(S_INACTIVE_BONE_COUNT).addr());
            e.mem.set_u16(count_slot, active.wrapping_add(inactive));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(count_slot),
                    crate::word_as(ARGUMENT)
                )
            );
            e.mem.set_u32(walk.byte_add(I_MODE).addr(), VALUE);
            e.mem.set_u8(walk.byte_add(B_RECURSE).addr(), 1);
            e.mem
                .set_u32(walk.byte_add(P_USER_DATA).addr(), record.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_8900,
                crate::havok::display_streams::visit_request_targets(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(walk),
                    crate::word_as(ARGUMENT_2)
                )
            );
        });
    }
}

// Typed from 005609b0
pub fn bhk_rigid_body_is_active(e: &mut Engine, this: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    let entity = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if entity == 0 {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, flag| {
        let reported = engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_bff0, crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(e,crate::word_as(entity),crate::word_as(flag)); registers entity, flag).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(
                e,
                crate::word_as(Ptr::<()>::new(reported))
            )
        )
    })
}

// Typed from 00560c20
pub fn bhk_rigid_body_get_rotation(e: &mut Engine, this: Ptr, result: Ptr) {
    const FRAME_BYTES: u32 = 0x18;
    const SLOT: u32 = 0xd8;
    e.with_stack(FRAME_BYTES, |e, quaternion| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(quaternion))
        );
        let rotation = e.vcall(this.addr(), SLOT, &args![quaternion]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0c80,
            crate::cell_refs::operations::hk_quaternion_query_quaternion_set_0(
                e,
                crate::word_as(result),
                crate::word_as(Ptr::<()>::new(rotation))
            )
        );
    });
}

// Typed from 00561150
pub fn ni_quaternion_invoke_quaternion_construct(e: &mut Engine, this: Ptr, quaternion: Ptr) {
    const FRAME_BYTES: u32 = 0x18;
    const SLOT: u32 = 0xe0;
    e.with_stack(FRAME_BYTES, |e, scratch| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(scratch))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1500,
            crate::cell_refs::object_refr::fn_00561500(
                e,
                crate::word_as(scratch),
                crate::word_as(quaternion)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, crate::word_as(scratch))
        );
        e.vcall(this.addr(), SLOT, &args![scratch]);
    });
}

// Typed from 00561240
pub fn splat_first_lane(e: &mut Engine, this: Ptr, dest: Ptr) -> Ptr {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    let bits = e.mem.u32(this.addr());
    for lane in 0..COUNT {
        e.mem.set_u32(dest.addr() + VALUE * lane, bits);
    }
    dest
}

// Typed from 00561d90
pub fn tes_object_refr_get_original_open_by_default_state(e: &mut Engine, this: Ptr) -> u8 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x0040_0000;
    const GLOBAL_SAVE_LOAD_GAME: u32 = 0x011d_df38;
    const ARGUMENT_2: u32 = 8;
    let me = this.addr();
    let flags = e.with_stack(FRAME_BYTES, |e, cell| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(cell), crate::word_as(ARGUMENT))
        );
        e.mem.u32(cell.addr())
    });
    let save_load_game = e.mem.u32(GLOBAL_SAVE_LOAD_GAME);
    let recorded = e
        .call(0x0084_a6d0, &args![save_load_game, this, flags])
        .bool();
    let list = component_extra_list(e, me);
    let open = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_b3a0, crate::extra_data::setters::has_action_flag(e, crate::word_as(list), crate::word_as(ARGUMENT_2)); registers list, ARGUMENT_2).u8();
    if recorded {
        u8::from(open == 0)
    } else {
        open
    }
}

// Typed from 00561df0
pub fn tes_object_refr_get_editor_location(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
    space: Ptr,
    default_cell: Ptr,
) -> bool {
    const EXTRA_TYPE_EDITOR_LOCATION: u32 = 0xf;
    const P_PARENT_CELL: u32 = 0x40;
    const FORM_TYPE_CELL: u32 = 0x39;
    const COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    let list = component_extra_list(e, me);
    let record = e
        .call(0x0041_0220, &args![list, EXTRA_TYPE_EDITOR_LOCATION])
        .u32();
    if record == 0 {
        return false;
    }
    let list = component_extra_list(e, me);
    let starting = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b320,
        crate::extra_data::setters::starting_world_or_cell(e, crate::word_as(list))
    );
    e.mem.set_u32(space.addr(), starting);
    if e.mem.u32(space.addr()) == 0 {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        );
        e.mem.set_u32(space.addr(), world);
        if e.mem.u32(space.addr()) == 0 {
            let parent = Ptr::<()>::new(e.mem.u32(this.byte_add(P_PARENT_CELL).addr()));
            if !parent.is_null() {
                e.mem.set_u32(space.addr(), parent.addr());
            } else {
                if default_cell.is_null() {
                    return false;
                } else {
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(default_cell)); registers default_cell).u32() == FORM_TYPE_CELL {
                        if engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(default_cell))) {
                            e.mem.set_u32(space.addr(), default_cell.addr());
                        } else {
                            let world = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(default_cell)));
                            e.mem.set_u32(space.addr(), world);
                        }
                    } else {
                        e.mem.set_u32(space.addr(), default_cell.addr());
                    }
                }
            }
        }
    }
    for word in 0..COUNT {
        let value = e.mem.u32((record + FIELD_C) + VALUE * word);
        e.mem.set_u32(position.addr() + VALUE * word, value);
    }
    for word in 0..COUNT {
        let value = e.mem.u32((record + FIELD_18) + VALUE * word);
        e.mem.set_u32(rotation.addr() + VALUE * word, value);
    }
    true
}

// Typed from 00562020
pub fn tes_object_refr_update_3d_position(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0xfc;
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    let me = this.addr();
    let obj3d = component_loaded_3d(e, me);
    if obj3d == 0 {
        return;
    }
    if e.vcall(me, SLOT, &args![]).bool() {
        let controller = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        );
        if controller != 0 {
            e.inline_helper().call(
                0x0056_20e0,
                &args![Ptr::<()>::new(controller), Ptr::<()>::new(me + FIELD_30)],
            );
        }
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(obj3d),
            crate::word_as(me + FIELD_30)
        )
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let matrix = frame.addr();
        let record = frame.addr() + FIELD_24;
        let orientation = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0056_fa00, crate::refr_3d::collision::tes_object_refr_get_orientation(e, crate::word_as(this), crate::word_as(matrix))).addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(obj3d), crate::word_as(orientation)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_9f50, crate::havok::display_streams::bhk_world_update_position(e, crate::word_as(obj3d), crate::word_as(1u32), crate::word_as(0u32)); words obj3d, 1u32, 0u32);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(record), 0.0f32, 0u8, 0u8); words record, 0.0f32, 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(record)));
    });
}

// Typed from 00562d20
pub fn tesobjectrefr_update_collision_root(e: &mut Engine, this: Ptr, record: Ptr) {
    const P_REF: u32 = 0x10;
    const P_OBJ3_D: u32 = 0x14;
    const P_COLLISION_ROOT: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x10;
    const I_MODE: u32 = 8;
    const VALUE: u32 = 0x12;
    const B_RECURSE: u32 = 4;
    const P_USER_DATA: u32 = 0xc;
    const ARGUMENT: u32 = 0x0056_3120;
    const I_ACTIVE_BONE_COUNT: u32 = 4;
    const I_INACTIVE_BONE_COUNT: u32 = 8;
    const MASK: u8 = 4;
    const I_KEY_FRAMED_BONE_COUNT: u32 = 0xc;
    let me = this.addr();
    let obj3d = component_loaded_3d(e, me);
    if obj3d == 0 {
        return;
    }
    e.mem.set_u32(record.byte_add(P_REF).addr(), this.addr());
    e.mem.set_u32(
        record.byte_add(P_OBJ3_D).addr(),
        (Ptr::<()>::new(obj3d)).addr(),
    );
    let root = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(obj3d))
    );
    e.mem.set_u32(
        record.byte_add(P_COLLISION_ROOT).addr(),
        (Ptr::<()>::new(root)).addr(),
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let walk = frame;
        e.mem.set_u32(walk.byte_add(I_MODE).addr(), VALUE);
        e.mem.set_u8(walk.byte_add(B_RECURSE).addr(), 1);
        e.mem
            .set_u32(walk.byte_add(P_USER_DATA).addr(), record.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(obj3d),
                crate::word_as(walk),
                crate::word_as(ARGUMENT)
            )
        );
    });
    let active = e.mem.u32(record.byte_add(I_ACTIVE_BONE_COUNT).addr());
    let inactive = e.mem.u32(record.byte_add(I_INACTIVE_BONE_COUNT).addr());
    let flags = e.mem.u8(record.addr());
    if (active != 0) && (inactive != 0) {
        e.mem.set_u8(record.addr(), flags | MASK);
    } else {
        if active != 0 {
            e.mem.set_u8(record.addr(), flags | 1);
        }
    }
    if e.mem.u32(record.byte_add(I_KEY_FRAMED_BONE_COUNT).addr()) != 0 {
        let flags = e.mem.u8(record.addr());
        e.mem.set_u8(record.addr(), flags | MASK);
    }
}

// Typed from 00562de0
pub fn tes_object_refr_save_havok_data(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const P_SAVE_LOAD_BUFFER: u32 = 0x1c;
    const I_ACTIVE_BONE_COUNT: u32 = 4;
    const I_INACTIVE_BONE_COUNT: u32 = 8;
    const I_MODE: u32 = 8;
    const VALUE: u32 = 0x12;
    const B_RECURSE: u32 = 4;
    const P_USER_DATA: u32 = 0xc;
    const ARGUMENT: u32 = 0x0056_3220;
    let me = this.addr();
    let obj3d = component_loaded_3d(e, me);
    if obj3d == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let record = frame;
        let walk = Ptr::<()>::new(frame.addr() + FIELD_20);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_2e70,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_construct(e, crate::word_as(record)); inline);
        e.mem
            .set_u32(record.byte_add(P_SAVE_LOAD_BUFFER).addr(), buffer.addr());
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_2d20,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_update_collision_root(
                e,
                crate::word_as(this),
                crate::word_as(record)
            ); inline);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(record),
                1u32,
                0u32
            )
        );
        let total = e
            .mem
            .u32(record.byte_add(I_ACTIVE_BONE_COUNT).addr())
            .wrapping_add(e.mem.u32(record.byte_add(I_INACTIVE_BONE_COUNT).addr()));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5f60,
            crate::save::savegame_buffer::save_variable_sized_value(
                e,
                crate::word_as(buffer),
                crate::word_as(total)
            )
        );
        e.mem.set_u32(walk.byte_add(I_MODE).addr(), VALUE);
        e.mem.set_u8(walk.byte_add(B_RECURSE).addr(), 1);
        e.mem
            .set_u32(walk.byte_add(P_USER_DATA).addr(), record.addr());
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8900, crate::havok::display_streams::visit_request_targets(e, crate::word_as(obj3d), crate::word_as(walk), crate::word_as(ARGUMENT)));
    });
}

// Typed from 00562e70
pub fn tesobjectrefr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 8;
    const VALUE: u32 = 4;
    e.mem.set_u8(this.addr(), 0);
    for word in 1..COUNT {
        e.mem.set_u32(this.addr() + VALUE * word, 0);
    }
    this
}

// Typed from 005636e0
pub fn tesobjectrefr_invoke_buffer_load_string(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 0x110;
    const TEXT_OPEN_SIDE: u32 = 0x0101_1f30;
    const ARGUMENT: u32 = 0x104;
    const TEXT_CLOSE_SIDE: u32 = 0x0101_abac;
    const FLOAT_MAX: u32 = 0x0102_f510;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    let me = this.addr();
    let mut manager = 0u32;
    let obj3d = component_loaded_3d(e, me);
    if (obj3d != 0) && (component_controller_of(e, obj3d) != 0) {
        let controller = component_controller_of(e, obj3d);
        manager = component_manager_of(e, controller);
    }
    e.with_stack(FRAME_BYTES, |e, name| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_49a0,
            crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                e,
                crate::word_as(buffer),
                crate::word_as(name)
            )
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        ) != 0
        {
            let list = component_extra_list(e, me);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2850,
                crate::extra_data::followers::set_last_finished_sequence(
                    e,
                    crate::word_as(list),
                    crate::word_as(name)
                )
            );
            let mut swapped = false;
            let base = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, this)
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_a490,
                crate::forms::bgsopencloseform::bgs_open_close_form_is_open_close_form(
                    e,
                    crate::word_as(base)
                )
            ) {
                if e.call(0x0040_4dc0, &args![name, TEXT_OPEN_SIDE]).u32() == 0 {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(name),
                            crate::word_as(ARGUMENT),
                            crate::word_as(TEXT_CLOSE_SIDE)
                        )
                    );
                    swapped = true;
                } else {
                    if e.call(0x0040_4dc0, &args![name, TEXT_CLOSE_SIDE]).u32() == 0 {
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                crate::word_as(name),
                                crate::word_as(ARGUMENT),
                                crate::word_as(TEXT_OPEN_SIDE)
                            )
                        );
                        swapped = true;
                    }
                }
            }
            let maximum = e.mem.f32(FLOAT_MAX);
            let time = if swapped { -maximum } else { maximum };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_3d80,
                crate::cell_refs::refr_lifecycle::restart_sequence(
                    e,
                    crate::word_as(this),
                    crate::word_as(manager),
                    crate::word_as(name),
                    crate::word_as(time)
                )
            );
        }
    });
    let marker = e.mem.f32(MINUS_ONE_FLOAT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4010,
        crate::cell_refs::refr_lifecycle::load_controller_manager(
            e,
            crate::word_as(manager),
            crate::word_as(buffer),
            crate::word_as(marker)
        )
    );
}

// Typed from 00569be0
pub fn tes_object_refr_draw_ref_link(e: &mut Engine, this: Ptr, _unused_1: u8) {
    const SLOT: u32 = 0x1d0;
    const SLOT_2: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    const LINK_LINE_NAME: u32 = 0x0103_0088;
    const SLOT_3: u32 = 0x9c;
    const SLOT_4: u32 = 0xe8;
    let node = e.vcall(this.addr(), SLOT, &args![]).u32();
    if node == 0 {
        return;
    }
    let as_node = e.vcall(node, SLOT_2, &args![]).u32();
    if as_node == 0 {
        return;
    }
    let child = e.with_stack(FRAME_BYTES, |e, fixed| {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(LINK_LINE_NAME)
            )
        )
        .addr();
        let child = e.vcall(as_node, SLOT_3, &args![name]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        child
    });
    if child != 0 {
        e.vcall(as_node, SLOT_4, &args![child]);
    }
}

// Typed from 0056e810
pub fn tesobjectrefr_invoke_frame_bytes(e: &mut Engine, this: Ptr, half_extents: Ptr) {
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xb0;
    e.with_stack(FRAME_BYTES, |e, cinfo| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e860,
            crate::cell_refs::operations::tesobjectrefr_query_offset_4(e, crate::word_as(cinfo))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(cinfo.addr() + FIELD_10),
                crate::word_as(half_extents)
            )
        );
        e.vcall(this.addr(), SLOT, &args![cinfo]);
    });
}

// Typed from 0056ea00
pub fn tesobjectrefr_update_frame_bytes(e: &mut Engine, this: Ptr, radius: f32) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0xb0;
    e.with_stack(FRAME_BYTES, |e, cinfo| {
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_ea40,
            crate::refr_3d::collision::fn_0056ea40(e, crate::word_as(cinfo))
        );
        e.mem.set_f32(cinfo.addr() + FIELD_4, radius);
        e.vcall(this.addr(), SLOT, &args![cinfo]);
    });
}

// Typed from 00576870
pub fn tesobjectrefr_query_offset(e: &mut Engine, this: Ptr, form_id: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let found = e
        .call(0x0057_c400, &args![this.addr() + FIELD_4, form_id])
        .u32();
    if found == 0 {
        0
    } else {
        found - STEP
    }
}

// Typed from 00577090
pub fn tesobjectrefr_update_count(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 3;
    e.inline_helper()
        .call(0x0057_7110, &engine_core::args![this]);
    for k in 0..COUNT {
        let cell = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_70e0,
            crate::cell_refs::lifecycle::tesobjectrefr_query_in_order(
                e,
                crate::word_as(this),
                crate::word_as(k),
                crate::word_as(k)
            )
        );
        e.mem.set_f32(cell, 1.0f32);
    }
}

// Typed from 005771f0
pub fn tesobjectrefr_query_slot(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x10;
    const STEP: u32 = 0x10;
    let first = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if first == 0 {
        return 0;
    }
    let second = e.vcall(first, SLOT, &args![]).u32();
    if second == 0 {
        0
    } else {
        second - STEP
    }
}

// Typed from 00577330
pub fn tes_object_refr_restore_rag_doll_data(e: &mut Engine, this: Ptr, data: u32) {
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        let mut data = data;
        if data == 0 {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            data = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d6d0,
                crate::extra_data::packages::rag_doll_data(e, crate::word_as(extra))
            );
        }
        if data != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_9910,
                crate::cell_refs::reference_updates::rag_doll_data_update_reference_from_data(
                    e,
                    crate::word_as(data),
                    crate::word_as(this)
                )
            );
        }
    } else {
        if data != 0 {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d5b0,
                crate::extra_data::packages::set_rag_doll_data_from_copy(
                    e,
                    crate::word_as(extra),
                    crate::word_as(data)
                )
            );
        }
    }
}

// Typed from 0057aa90
pub fn check_within_multi_bound_task_post_process(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const OBJECT_REFERENCE_MAP: u32 = 0x011c_a304;
    let me = this.addr();
    if e.mem.u8(me + FIELD_24) == 0 {
        return;
    }
    let bound_source = if component_first_dword(e, me + FIELD_1C) != 0 {
        let target = component_first_dword(e, me + FIELD_1C);
        e.vcall(target, SLOT, &args![]).u32()
    } else {
        0u32
    };
    let bound = if bound_source != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009a_d610,
            crate::dispatch::refs::word_cc(e, crate::word_as(bound_source))
        )
        .addr()
    } else {
        0u32
    };
    if bound == 0 {
        return;
    }
    let reference = e.mem.u32(me + FIELD_18);
    if component_parent_cell(e, reference) == 0 {
        return;
    }
    component_parent_cell(e, reference);
    if e.inline_helper()
        .call(0x0057_ab50, &engine_core::args![bound])
        .bool()
    {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(OBJECT_REFERENCE_MAP),
                crate::word_as(bound),
                crate::word_as(reference)
            )
        );
    }
}

// Typed from 0057b750
pub fn tesobjectrefr_query_offset_2(e: &mut Engine, this: Ptr, form_id: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0x10;
    let found = e
        .inline_helper()
        .call(
            0x0057_c400,
            &args![Ptr::<()>::new(this.addr() + FIELD_10), form_id],
        )
        .u32();
    if found == 0 {
        0
    } else {
        found - STEP
    }
}

// Typed from 0057c5d0
pub fn tesobjectrefr_update_frame_bytes_2(
    e: &mut Engine,
    this: Ptr,
    dest: u32,
    source: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_c6a0, crate::cell_refs::scene_effects::next_matching_word(e, crate::word_as(this), crate::word_as(source), crate::word_as(0u32)); inline)).u32();
    e.with_stack(FRAME_BYTES, |e, slots| {
        let entry_at = slots.addr();
        let temporary = entry_at + FIELD_4;
        e.mem.set_u32(entry_at, found);
        let value = if found == 0 {
            source
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_4500,
                crate::forms::file_records::initialize(
                    e,
                    crate::word_as(this),
                    crate::word_as(temporary),
                    crate::word_as(entry_at)
                )
            )
            .addr()
        };
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(e, crate::word_as(dest), crate::word_as(value))
        );
        if found != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(temporary))
            );
        }
    });
    dest
}

// Typed from 0057c730
pub fn tesobjectrefr_update_frame_bytes_3(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_c680,
        crate::dispatch::refs::list_find(e, crate::word_as(this), crate::word_as(slot), 0u32)
    );
    if found == 0 {
        return e.mem.u32(slot);
    }
    e.with_stack(FRAME_BYTES, |e, holder| {
        e.mem.set_u32(holder.addr(), found);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_f590,
            crate::cell_refs::methods::bgsautowater_update_step_2(
                e,
                crate::word_as(this),
                crate::word_as(holder.addr())
            )
        )
    })
}

// Typed from 0057caf0
pub fn tesobjectrefr_release(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u8(local.addr(), 0);
        let argument = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(local),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_cb20,
            crate::forms::fallout_shared::release_havok_array(
                e,
                crate::word_as(this),
                crate::word_as(argument)
            )
        );
    });
}

// Typed from 00ba87e0
pub fn biped_anim_get_parent_bone(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const BONES_OFFSET: u32 = 4;
    const VALUE: u32 = 8;
    const P_PARENT: u32 = 4;
    Ptr::<()>::new(
        e.mem.u32(
            ((Ptr::<()>::new(this.addr().wrapping_add(BONES_OFFSET + (VALUE * index))))
                .byte_add(P_PARENT))
            .addr(),
        ),
    )
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_5c10, extra_saved_animation_delete_buffer(Ptr)),
        entry!(0x0043_7510, extradataobjects_construct(Ptr, u32) -> Ptr),
        entry!(0x0043_7c40, extra_follower_swim_breadcrumbs_extra_follower_swim_breadcrumbs(Ptr) -> Ptr),
        entry!(0x0043_7df0, extradataobjects_update_crumb_delete(Ptr)),
        entry!(0x0043_8f50, multi_bound_marker_data_construct(Ptr) -> Ptr),
        entry!(0x0043_8fc0, multi_bound_marker_data_load(Ptr, Ptr) -> bool),
        entry!(0x0043_9120, multi_bound_marker_data_copy(Ptr, Ptr)),
        entry!(0x0043_9410, ni_av_object_attach_property(Ptr, Ptr)),
        entry!(0x0043_a4e0, xtel_update_get_tes_chunk(Ptr, Ptr)),
        entry!(0x0043_a930, door_teleport_data_save_game(Ptr)),
        entry!(0x0043_a9a0, door_teleport_data_load_game(Ptr)),
        entry!(0x0043_b320, modelloader_update_offset(Ptr, u16, Ptr)),
        entry!(0x0043_ba10, modelloader_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x0043_baf0, modelloader_initialize_2(Ptr, u32, Ptr) -> Ptr),
        entry!(0x0043_bb80, loaded_file_destructor(Ptr)),
        entry!(0x0043_bd10, modelloader_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0043_c550, queued_texture_finish(Ptr)),
        entry!(0x0043_ca30, queued_model_check_finished(Ptr)),
        entry!(0x0043_d050, ni_stream_save_link_id(Ptr, Ptr)),
        entry!(0x0043_da00, queued_tree_model_run(Ptr)),
        entry!(0x0043_e750, modelloader_get_offset(Ptr, u32) -> u32),
        entry!(0x0043_ecb0, queued_head_run(Ptr)),
        entry!(
            0x0043_ed90,
            modelloader_update_memory_context_enter(Ptr, Ptr, u32)
        ),
        entry!(0x0043_ef10, queued_file_construct(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x0043_f080, queued_file_destruct(Ptr)),
        entry!(0x0043_fa80, modelloader_initialize_count(Ptr, Ptr)),
        entry!(0x0044_0310, queued_reference_attach_distant_3d(Ptr, Ptr)),
        entry!(
            0x0044_0710,
            modelloader_invoke_task_pointer_construct(Ptr, Ptr)
        ),
        entry!(
            0x0044_2580,
            modelloader_invoke_task_pointer_construct_2(Ptr, Ptr)
        ),
        entry!(0x0044_64c0, modelloader_get_offset_2(Ptr, u32) -> u32),
        entry!(0x0044_6cb0, modelloader_update_task_manager_task_count(Ptr)),
        entry!(0x0044_7010, modelloader_get_frame_bytes(Ptr, u32, Ptr) -> bool),
        entry!(0x0044_7040, modelloader_get_offset_3(Ptr, u32, Ptr) -> bool),
        entry!(0x0044_8330, modelloader_get_offset_4(Ptr, u32, u32) -> u8),
        entry!(0x0044_b0f0, modelloader_invoke_interlocked_increment(Ptr)),
        entry!(0x0044_b180, modelloader_release(Ptr)),
        entry!(
            0x0044_f870,
            setting_collection_list_setting_remove(Ptr, u32)
        ),
        entry!(0x0045_06b0, tes_invoke_setting_lod_fade_out_mult_items()),
        entry!(0x0045_0c50, tes_construct(Ptr)),
        entry!(
            0x0049_c860,
            bg_auto_water_generate_placeable_water_for_cell(Ptr)
        ),
        entry!(0x0049_eea0, bgsautowater_initialize_offset(Ptr, Ptr)),
        entry!(0x004a_1a50, bgsdecalmanager_update_singleton_getter(u32)),
        entry!(0x004a_2c70, bgsdecalmanager_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x004a_3970, bgsdecalmanager_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x004a_3f70, initialize_frame_bytes(Ptr, u32)),
        entry!(0x004a_5ff0, ni_object_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_6fc0, bgsprimitive_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_70b0, bgsprimitive_construct_2(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_7b40, bs_multi_bound_sphere_bs_multi_bound_sphere(Ptr, Ptr, f32) -> Ptr),
        entry!(0x004a_7ba0, bs_multi_bound_sphere_set_center(Ptr, Ptr)),
        entry!(0x004a_b230, bipedanim_address_of_bones_offset(Ptr, u32) -> Ptr),
        entry!(0x004d_9280, ragdolldata_invoke_float_swap(Ptr)),
        entry!(0x004d_9330, rag_doll_data_rag_doll_data(Ptr) -> Ptr),
        entry!(0x004d_9780, rag_doll_data_compare(Ptr, Ptr) -> bool),
        entry!(0x004d_9800, rag_doll_data_update_data_from_reference(Ptr, Ptr) -> bool),
        entry!(0x004d_ce50, renderer_test_renderer_getter(Ptr) -> bool),
        entry!(0x004d_d180, renderer_test_windowed_from_setting(u32, u32) -> bool),
        entry!(0x004e_7680, teswater_query_allocation_scope_construct(u32, u32) -> u32),
        entry!(
            0x004e_d190,
            teswater_set_render_object_device_offset(u32, i32, i32, u32)
        ),
        entry!(0x004e_d5f0, placeable_water_group_placeable_water_group(Ptr) -> Ptr),
        entry!(0x0052_7fc0, exteriorcellloader_invoke_frame_bytes(Ptr)),
        entry!(0x0052_8080, exteriorcellloader_query_frame_bytes(Ptr, u16, u16) -> u8),
        entry!(
            0x0052_83c0,
            exterior_cell_loader_queue_cell_load(Ptr, u32, u32, u32)
        ),
        entry!(0x0053_a510, coord_data_construct(Ptr) -> Ptr),
        entry!(0x0054_0750, tesland_update_hk_array_allocator(Ptr, i32)),
        entry!(0x0054_0ad0, tesland_release(Ptr)),
        entry!(0x0054_0b00, tesland_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0054_6970, tesobjectcell_update_extra_list_get_type_1(Ptr)),
        entry!(0x0054_6fb0, tes_object_cell_get_land(Ptr) -> Ptr),
        entry!(0x0054_74b0, tesobjectcell_update_cell_extra_data_list(Ptr, u32) -> u32),
        entry!(0x0055_33f0, tesobjectcell_update_holder_get_world(Ptr, u32)),
        entry!(0x0055_3540, hkp_world_cinfo_destructor(Ptr)),
        entry!(0x0055_3ee0, tes_object_cell_pick(Ptr, Ptr) -> u32),
        entry!(0x0055_3fc0, tesobjectcell_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x0055_4720, tesobjectcell_invoke_scale_vector(Ptr, Ptr)),
        entry!(0x0055_78f0, tesobjectcell_invoke_cell_node_d(Ptr)),
        entry!(0x0055_7be0, tesobjectcell_invoke_scene_cell_count(Ptr)),
        entry!(
            0x0055_9f20,
            tesobjectcell_update_queued_attach_destruct(Ptr, Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x0055_a040,
            tesobjectcell_call_member_queued_attach_destruct(Ptr, Ptr)
        ),
        entry!(0x0055_ac40, tesobjectrefr_update_list_remove(Ptr, Ptr)),
        entry!(0x0056_04b0, tesobjectrefr_update_form_save_data(Ptr, Ptr)),
        entry!(0x0056_09b0, bhk_rigid_body_is_active(Ptr) -> bool),
        entry!(0x0056_0c20, bhk_rigid_body_get_rotation(Ptr, Ptr)),
        entry!(
            0x0056_1150,
            ni_quaternion_invoke_quaternion_construct(Ptr, Ptr)
        ),
        entry!(0x0056_1240, splat_first_lane(Ptr, Ptr) -> Ptr),
        entry!(0x0056_1d90, tes_object_refr_get_original_open_by_default_state(Ptr) -> u8),
        entry!(0x0056_1df0, tes_object_refr_get_editor_location(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0056_2020, tes_object_refr_update_3d_position(Ptr)),
        entry!(0x0056_2d20, tesobjectrefr_update_collision_root(Ptr, Ptr)),
        entry!(0x0056_2de0, tes_object_refr_save_havok_data(Ptr, Ptr)),
        entry!(0x0056_2e70, tesobjectrefr_construct(Ptr) -> Ptr),
        entry!(
            0x0056_36e0,
            tesobjectrefr_invoke_buffer_load_string(Ptr, Ptr)
        ),
        entry!(0x0056_9be0, tes_object_refr_draw_ref_link(Ptr, u8)),
        entry!(0x0056_e810, tesobjectrefr_invoke_frame_bytes(Ptr, Ptr)),
        entry!(0x0056_ea00, tesobjectrefr_update_frame_bytes(Ptr, f32)),
        entry!(0x0057_6870, tesobjectrefr_query_offset(Ptr, u32) -> u32),
        entry!(0x0057_7090, tesobjectrefr_update_count(Ptr)),
        entry!(0x0057_71f0, tesobjectrefr_query_slot(Ptr) -> u32),
        entry!(0x0057_7330, tes_object_refr_restore_rag_doll_data(Ptr, u32)),
        entry!(0x0057_aa90, check_within_multi_bound_task_post_process(Ptr)),
        entry!(0x0057_b750, tesobjectrefr_query_offset_2(Ptr, u32) -> u32),
        entry!(0x0057_c5d0, tesobjectrefr_update_frame_bytes_2(Ptr, u32, u32) -> u32),
        entry!(0x0057_c730, tesobjectrefr_update_frame_bytes_3(Ptr, u32) -> u32),
        entry!(0x0057_caf0, tesobjectrefr_release(Ptr)),
        entry!(0x00ba_87e0, biped_anim_get_parent_bone(Ptr, u32) -> Ptr),
    ]
}
