//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_stream_ready(e: &mut Engine, this: u32) -> bool {
    const STEP: u32 = 0x108;
    let stream = e.mem.u32(this.wrapping_add(STEP));
    (stream != 0)
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(stream))
        ) != 0)
}

fn component_free_if(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

fn component_map_base_construct(e: &mut Engine, this: Ptr, vtable: u32, bucket_count: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, vtable);
    e.mem.set_u32(t + FIELD_4, bucket_count);
    e.mem.set_u32(t + FIELD_C, 0);
    let bytes = e.mem.u32(t + FIELD_4) << SHIFT;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(t + FIELD_8, table);
    let bytes = e.mem.u32(t + FIELD_4) << SHIFT;
    let table = e.mem.u32(t + FIELD_8);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

fn component_array_element(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 0x50;
    const STRIDE: u32 = 4;
    let array = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(STRIDE)))
}

fn component_array_size(e: &mut Engine, array: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(array)); registers array).u32()
}

// Typed from 0082d6a0
pub fn falloutaudio_get_step(e: &mut Engine, this: Ptr, index: u32) -> u16 {
    const STEP: u32 = 0x50;
    const STRIDE: u32 = 2;
    e.mem.u16(
        this.addr()
            .wrapping_add(STEP)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    )
}

// Typed from 0082f310
pub fn update_step(e: &mut Engine, this: Ptr, low: u32, high: i32) -> u32 {
    const STEP: u32 = 0x12c;
    const STEP_2: u32 = 0x128;
    const STEP_3: u32 = 0x130;
    const STEP_4: u32 = 0x134;
    const SEEK_ARGUMENT: u32 = 0x010a_2480;
    const STEP_5: u32 = 0x108;
    const SLOT: u32 = 0x14;
    let base = this.addr();
    if high < 0 {
        return 1;
    }
    let length_high = e.mem.i32(base.wrapping_add(STEP));
    if (high > length_high)
        || ((high == length_high) && (low > e.mem.u32(base.wrapping_add(STEP_2))))
    {
        return 1;
    }
    if !component_stream_ready(e, base) {
        return 1;
    }
    e.mem.set_u32(base.wrapping_add(STEP_3), low);
    e.mem.set_u32(
        base.wrapping_add(STEP_4),
        u32::from_ne_bytes(high.to_ne_bytes()),
    );
    let word = e.mem.u32(SEEK_ARGUMENT);
    let stream = e.mem.u32(base.wrapping_add(STEP_5));
    e.vcall(stream, SLOT, &args![low, word]);
    0
}

// Typed from 008411c0
pub fn bgs_reconstruct_forms_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_11f0,
        crate::main_unit::lifecycle::bgs_reconstruct_forms_map_destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00841370
pub fn bgs_reconstruct_cells_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_13a0,
        crate::main_unit::reconstruct_maps::fn_008413a0(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008416f0
pub fn bgs_reconstruct_cell_sub_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1720,
        crate::main_unit::reconstruct_maps::fn_00841720(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00841a30
pub fn bgs_reconstruct_cell_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1a60,
        crate::main_unit::reconstruct_maps::fn_00841a60(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00841ed0
pub fn bgs_reconstruct_world_spaces_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1f00,
        crate::main_unit::reconstruct_maps::fn_00841f00(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008421c0
pub fn bgs_reconstruct_forms_in_file_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_21f0,
        crate::main_unit::resource_management::destroy_forms_in_file(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008431f0
pub fn bgs_offset_data_array_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_3220,
        crate::dispatch::forward::bgsreconstructformsinallfilesmap_forward(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00844180
pub fn ni_t_map_form_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4470,
        crate::ai::operations::ni_t_map_base_destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008441b0
pub fn ni_t_map_forms_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4600,
        crate::ai::operations::ni_t_map_base_destruct_2(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008441e0
pub fn ni_t_map_cells_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_47e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct(
            e,
            crate::word_as(this)
        )
    );
    component_free_if(e, this, flags)
}

// Typed from 00844210
pub fn ni_t_map_sub_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_48e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_2(
            e,
            crate::word_as(this)
        )
    );
    component_free_if(e, this, flags)
}

// Typed from 00844240
pub fn ni_t_map_cell_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_49e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_3(
            e,
            crate::word_as(this)
        )
    );
    component_free_if(e, this, flags)
}

// Typed from 00844270
pub fn ni_t_map_file_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4e20,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_4(
            e,
            crate::word_as(this)
        )
    );
    component_free_if(e, this, flags)
}

// Typed from 008442a0
pub fn bgsreconstructformsinallfilesmap_construct(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const FORM_DATA_NITMAP_BASE_VTABLE: u32 = 0x0107_ec68;
    component_map_base_construct(e, this, FORM_DATA_NITMAP_BASE_VTABLE, bucket_count)
}

// Typed from 00844870
pub fn bgsreconstructformsinallfilesmap_construct_2(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const SUB_BLOCKS_MAP_NITMAP_BASE_VTABLE: u32 = 0x0107_ecc8;
    component_map_base_construct(e, this, SUB_BLOCKS_MAP_NITMAP_BASE_VTABLE, bucket_count)
}

// Typed from 00844970
pub fn bgsreconstructformsinallfilesmap_construct_3(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const CELL_BLOCKS_MAP_NITMAP_BASE_VTABLE: u32 = 0x0107_ece8;
    component_map_base_construct(e, this, CELL_BLOCKS_MAP_NITMAP_BASE_VTABLE, bucket_count)
}

// Typed from 00844eb0
pub fn bgsreconstructformsinallfilesmap_update_array_next_index(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let t = this.addr();
    let index = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5460,
        crate::save::run_00845230::fn_00845460(e, crate::word_as(this))
    );
    let element = e
        .mem
        .u32(t + FIELD_4)
        .wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5300,
        crate::save::run_00845230::fn_00845300(
            e,
            crate::word_as(this),
            crate::word_as(element),
            1u32
        )
    );
    let first = e.mem.u32(source);
    let second = e.mem.u32(source + FIELD_4);
    let element = e
        .mem
        .u32(t + FIELD_4)
        .wrapping_add(index.wrapping_mul(STRIDE));
    e.mem.set_u32(element, first);
    e.mem.set_u32(element + FIELD_4, second);
    index
}

// Typed from 008450b0
pub fn ni_t_map_base_form_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_44d0,
        crate::ai::components::destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008450e0
pub fn ni_t_map_base_forms_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4660,
        crate::ai::components::destruct_2(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00845110
pub fn ni_t_map_base_cells_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4840,
        crate::dispatch::lifecycle::destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00845140
pub fn ni_t_map_base_sub_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4940,
        crate::dispatch::lifecycle::destruct_2(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00845170
pub fn ni_t_map_base_cell_blocks_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4a40,
        crate::dispatch::lifecycle::destruct_3(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008451a0
pub fn bs_simple_array_form_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4ac0,
        crate::main_unit::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 008451d0
pub fn ni_t_map_base_file_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4e80,
        crate::dispatch::lifecycle::destruct_4(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00845200
pub fn bs_simple_array_offset_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4fa0,
        crate::dispatch::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
    component_free_if(e, this, flags)
}

// Typed from 00866da0
pub fn appmemory_get(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let element = component_array_element(e, this, index);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, element)
    )
}

// Typed from 00866dc0
pub fn appmemory_query(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let element = component_array_element(e, this, index);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2530,
        crate::cell_refs::queue::release_second(e, crate::word_as(element))
    )
}

// Typed from 00866de0
pub fn appmemory_query_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let element = component_array_element(e, this, index);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_24c0,
        crate::cell_refs::queue::wait_first(e, crate::word_as(element))
    )
}

// Typed from 00868d10
pub fn garbage_collector_clear_temp_effects(e: &mut Engine) {
    const EFFECT_GARBAGE_FLAG_SET: u32 = 0x011d_e828;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const NAME_CLEAR_TEMP_EFFECTS: u32 = 0x0108_279c;
    if (component_array_size(e, EFFECT_GARBAGE_FLAG_SET) != 0)
        && engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(
                e,
                crate::word_as(Ptr::<()>::new(e.mem.u32(MODEL_LOADER)))
            )
        )
    {
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x0086_7f50,
            crate::garbage::collector::fn_00867f50(e, crate::word_as(NAME_CLEAR_TEMP_EFFECTS))
        );
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(Ptr::<()>::new(EFFECT_GARBAGE_FLAG_SET))
            )
        );
        let model_loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_af10,
            crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
        );
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x0086_7f80,
            crate::garbage::collector::fn_00867f80(e)
        );
    }
}

// Typed from 0087a2a0
pub fn int_seen_data_get_save_size(e: &mut Engine, this: Ptr, nested: u8) -> u16 {
    const STEP: u16 = 2;
    const P_NEXT_SECTION: u32 = 0x28;
    const SLOT: u32 = 8;
    let mut size = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0087_a030,
        crate::dispatch::misc_018::fn_0087a030(e, crate::word_as(this.addr()), 0u32)
    );
    if nested == 0 {
        size = size.wrapping_add(STEP);
    }
    size = size.wrapping_add(1).wrapping_add(1);
    let next = e.mem.u32(this.byte_add(P_NEXT_SECTION).addr());
    if next != 0 {
        let more = e.vcall(next, SLOT, &args![1u32]).u16();
        size = size.wrapping_add(more);
    }
    size
}

// Typed from 00ee6de6
#[allow(clippy::too_many_arguments)]
pub fn d3dxmath_query_import_slot(
    e: &mut Engine,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) -> u32 {
    e.call(
        0x00fd_f3d0,
        &args![word_0, word_1, word_2, word_3, word_4, word_5, word_6, word_7],
    )
    .u32()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_d6a0, falloutaudio_get_step(Ptr, u32) -> u16),
        entry!(0x0082_f310, update_step(Ptr, u32, i32) -> u32),
        entry!(0x0084_11c0, bgs_reconstruct_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_1370, bgs_reconstruct_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_16f0, bgs_reconstruct_cell_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_1a30, bgs_reconstruct_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_1ed0, bgs_reconstruct_world_spaces_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_21c0, bgs_reconstruct_forms_in_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_31f0, bgs_offset_data_array_destruct(Ptr, u32) -> Ptr),
        entry!(0x0084_4180, ni_t_map_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_41b0, ni_t_map_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_41e0, ni_t_map_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_4210, ni_t_map_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_4240, ni_t_map_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_4270, ni_t_map_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_42a0, bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
        entry!(0x0084_4870, bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0084_4970, bgsreconstructformsinallfilesmap_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0084_4eb0, bgsreconstructformsinallfilesmap_update_array_next_index(Ptr, u32) -> u32),
        entry!(0x0084_50b0, ni_t_map_base_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_50e0, ni_t_map_base_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_5110, ni_t_map_base_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_5140, ni_t_map_base_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_5170, ni_t_map_base_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_51a0, bs_simple_array_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_51d0, ni_t_map_base_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_5200, bs_simple_array_offset_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_6da0, appmemory_get(Ptr, u32) -> u32),
        entry!(0x0086_6dc0, appmemory_query(Ptr, u32) -> u32),
        entry!(0x0086_6de0, appmemory_query_2(Ptr, u32) -> u32),
        entry!(0x0086_8d10, garbage_collector_clear_temp_effects()),
        entry!(0x0087_a2a0, int_seen_data_get_save_size(Ptr, u8) -> u16),
        entry!(0x00ee_6de6, d3dxmath_query_import_slot(u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
