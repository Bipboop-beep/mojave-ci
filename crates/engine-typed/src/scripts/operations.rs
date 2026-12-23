//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 005b9f50
pub fn tesscriptfunctions_invoke_image_space_array_get(e: &mut Engine, this: Ptr, value: f32) {
    const ARGUMENT: u32 = 0xc;
    let element = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9f80,
        crate::scripts::methods::tesscriptfunctions_initialize_offset(
            e,
            crate::word_as(Ptr::<()>::new(element)),
            crate::word_as(value)
        )
    );
}

// Typed from 005ba690
pub fn tesscriptfunctions_test_in_order(e: &mut Engine) -> bool {
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_a6b0,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_flag(e)
        );
    }
    true
}

// Typed from 005bac20
pub fn ni_pointer_read_global(e: &mut Engine) -> bool {
    const SLOT_SPLATTER_SCENE: u32 = 0x011c_786c;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SLOT_SPLATTER_SCENE)
    )) == 0
    {
        return false;
    }
    let scene = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SLOT_SPLATTER_SCENE)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(scene))
    ) != 0
}

// Typed from 005bac50
pub fn ni_pointer_read_global_slot_splatter_scene(e: &mut Engine) -> u32 {
    const SLOT_SPLATTER_SCENE: u32 = 0x011c_786c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SLOT_SPLATTER_SCENE)
    )
}

// Typed from 005bac60
pub fn ni_pointer_read_global_slot_interface_scene(e: &mut Engine) -> u32 {
    const SLOT_INTERFACE_SCENE: u32 = 0x011d_ee84;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SLOT_INTERFACE_SCENE)
    )
}

// Typed from 005bac70
pub fn ni_pointer_read_global_slot_interface_3d_scene(e: &mut Engine) -> u32 {
    const SLOT_INTERFACE_3D_SCENE: u32 = 0x011d_eca4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SLOT_INTERFACE_3D_SCENE)
    )
}

// Typed from 005c0860
pub fn tesscriptfunctions_test_limit(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005c_0880,
        crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(
            e,
            crate::word_as(this)
        )
    ) == LIMIT
}

// Typed from 005d8570
pub fn tesscriptfunctions_read_global(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    let player_object = e.mem.u32(PLAYER);
    if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player_object))
    ) != 0
    {
        let player_object = e.mem.u32(PLAYER);
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player_object))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_78f0,
            crate::cell_refs::reference_lifecycle::tesobjectcell_invoke_cell_node_d(
                e,
                crate::word_as(cell)
            )
        );
    }
    true
}

// Typed from 005d8af0
pub fn tesscriptfunctions_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FUNCTOR_VTABLE: u32 = 0x0103_cf54;
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_8b10,
        crate::scripts::lifecycle::tesscriptfunctions_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), FUNCTOR_VTABLE);
    this
}

// Typed from 005d8b40
pub fn tesscriptfunctions_read_global_2(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    let player_object = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_6d70,
        crate::ai::playercharacter_p3::fn_00966d70(e, crate::word_as(player_object))
    );
    true
}

// Typed from 005d8b60
pub fn script_exit_game(e: &mut Engine) -> bool {
    const EXIT_GAME_FORM_ID: u32 = 0x000e_d568;
    const RTTI_TES_FORM: u32 = 0x0118_3028;
    const RTTI_BGS_PERK: u32 = 0x0118_61dc;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x4a0;
    const EXIT_GAME_GLOBAL: u32 = 0x011c_3f3c;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(EXIT_GAME_FORM_ID))
    );
    let perk = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, RTTI_TES_FORM, RTTI_BGS_PERK, 0u32],
        )
        .u32();
    let player_object = e.mem.u32(PLAYER);
    let held = e.vcall(player_object, SLOT, &args![perk, 0u32]).bool();
    let global = e.mem.u32(EXIT_GAME_GLOBAL);
    let value = if held { 2.0f32 } else { 1.0f32 };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_dce0,
        crate::forms::fields::tesdatahandler_write_f32_at_24(
            e,
            crate::word_as(global),
            crate::word_as(value)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3da0,
        crate::interface::interface_cpp::interface_close_console(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d0a70, crate::interface::menu_selection::start_choose_main_menu(e); registers );
    true
}

// Typed from 005dc440
pub fn tesscriptfunctions_query(e: &mut Engine, x: f32) -> f32 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_c460,
        crate::scripts::control::log_f32(e, crate::word_as(x))
    )
}

// Typed from 005dd6f0
pub fn tesscriptfunctions_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_E4: u32 = 0xe4;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_94: u32 = 0x94;
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 4;
    const ELEMENT_DESTRUCT: u32 = 0x0044_9680;
    let base = this.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + FIELD_E4))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_E4))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d810,
        crate::dispatch::forward::tesscriptfunctions_forward_array_c4_destruct(
            e,
            crate::word_as(base + FIELD_C4)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7f0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_b4_destruct(
            e,
            crate::word_as(base + FIELD_B4)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7d0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_a4_destruct(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_A4))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7b0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_94_destruct(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_94))
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ELEMENT_DESTRUCT)
        )
    );
}

// Typed from 005e0310
pub fn tesscriptfunctions_construct_2(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d3f0;
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_08e0, crate::scripts::components::tesscriptfunctions_construct(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e0340
pub fn ni_t_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d3f8;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 005e0370
pub fn tesscriptfunctions_construct_3(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d400;
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0950, crate::scripts::components::tesscriptfunctions_construct_2(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e03a0
pub fn ni_t_array_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d408;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 005e0430
pub fn tesscriptfunctions_construct_4(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d410;
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_09c0, crate::scripts::components::tesscriptfunctions_construct_3(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e0460
pub fn ni_t_array_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d418;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 005e0490
pub fn tesscriptfunctions_construct_5(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d420;
    engine_core::typed_call!(crate::forms::FAMILY, 0x005e_0a30, crate::forms::run_005e::construct_array(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e04c0
pub fn tesscriptfunctions_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d428;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 005e04f0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d428;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 005e0510
pub fn tesscriptfunctions_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d43c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 005e0540
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d43c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 005e0560
pub fn tesscriptfunctions_construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d450;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 005e0590
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d450;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 005e05d0
pub fn tesscriptfunctions_construct_9(
    e: &mut Engine,
    this: Ptr,
    block_count: u32,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(this))
    );
    let block = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0aa0,
        crate::scripts::methods::tesscriptfunctions_query_block_pool(
            e,
            crate::word_as(block_count),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(this),
            crate::word_as(block)
        )
    );
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x005b_9f50,
            tesscriptfunctions_invoke_image_space_array_get(Ptr, f32)
        ),
        entry!(0x005b_a690, tesscriptfunctions_test_in_order() -> bool),
        entry!(0x005b_ac20, ni_pointer_read_global() -> bool),
        entry!(0x005b_ac50, ni_pointer_read_global_slot_splatter_scene() -> u32),
        entry!(0x005b_ac60, ni_pointer_read_global_slot_interface_scene() -> u32),
        entry!(0x005b_ac70, ni_pointer_read_global_slot_interface_3d_scene() -> u32),
        entry!(0x005c_0860, tesscriptfunctions_test_limit(Ptr) -> bool),
        entry!(0x005d_8570, tesscriptfunctions_read_global() -> bool),
        entry!(0x005d_8af0, tesscriptfunctions_construct(Ptr) -> Ptr),
        entry!(0x005d_8b40, tesscriptfunctions_read_global_2() -> bool),
        entry!(0x005d_8b60, script_exit_game() -> bool),
        entry!(0x005d_c440, tesscriptfunctions_query(f32) -> f32),
        entry!(0x005d_d6f0, tesscriptfunctions_destruct(Ptr)),
        entry!(0x005e_0310, tesscriptfunctions_construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_0340, ni_t_array_destruct(Ptr)),
        entry!(0x005e_0370, tesscriptfunctions_construct_3(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_03a0, ni_t_array_destruct_2(Ptr)),
        entry!(0x005e_0430, tesscriptfunctions_construct_4(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_0460, ni_t_array_destruct_3(Ptr)),
        entry!(0x005e_0490, tesscriptfunctions_construct_5(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_04c0, tesscriptfunctions_construct_6(Ptr) -> Ptr),
        entry!(0x005e_04f0, bs_simple_array_destruct(Ptr)),
        entry!(0x005e_0510, tesscriptfunctions_construct_7(Ptr) -> Ptr),
        entry!(0x005e_0540, bs_simple_array_destruct_2(Ptr)),
        entry!(0x005e_0560, tesscriptfunctions_construct_8(Ptr) -> Ptr),
        entry!(0x005e_0590, bs_simple_array_destruct_3(Ptr)),
        entry!(0x005e_05d0, tesscriptfunctions_construct_9(Ptr, u32, u32) -> Ptr),
    ]
}
