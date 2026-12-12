//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 005b9f50
pub fn tesscriptfunctions_invoke_image_space_array_get(e: &mut Engine, this: Ptr, value: f32) {
    const ARGUMENT: u32 = 0xc;
    let element = e.call(0x004e_bbc0, &args![this, ARGUMENT]).u32();
    e.call(0x005b_9f80, &args![Ptr::<()>::new(element), value]);
}

// Typed from 005ba690
pub fn tesscriptfunctions_test_in_order(e: &mut Engine) -> bool {
    if e.call(0x005b_9b00, &args![]).bool() {
        e.call(0x005b_a6b0, &args![]);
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
    e.call(0x0045_3470, &args![scene]).u32() != 0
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
    e.call(0x005c_0880, &args![this]).u32() == LIMIT
}

// Typed from 005d8570
pub fn tesscriptfunctions_read_global(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    let player_object = e.mem.u32(PLAYER);
    if e.call(0x008d_6f30, &args![player_object]).u32() != 0 {
        let player_object = e.mem.u32(PLAYER);
        let cell = e.call(0x008d_6f30, &args![player_object]).u32();
        e.call(0x0055_78f0, &args![cell]);
    }
    true
}

// Typed from 005d8af0
pub fn tesscriptfunctions_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FUNCTOR_VTABLE: u32 = 0x0103_cf54;
    e.call(0x005d_8b10, &args![this]);
    e.mem.set_u32(this.addr(), FUNCTOR_VTABLE);
    this
}

// Typed from 005d8b40
pub fn tesscriptfunctions_read_global_2(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    let player_object = e.mem.u32(PLAYER);
    e.call(0x0096_6d70, &args![player_object]);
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
    let form = e.call(0x0048_39c0, &args![EXIT_GAME_FORM_ID]).u32();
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
    e.call(0x0046_dce0, &args![global, value]);
    e.call(0x0070_3da0, &args![]);
    e.call(0x007d_0a70, &args![]);
    true
}

// Typed from 005dc440
pub fn tesscriptfunctions_query(e: &mut Engine, x: f32) -> f32 {
    e.call(0x005d_c460, &args![x]).f32()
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
    e.call(0x0047_0470, &args![base + FIELD_E4]);
    e.call(0x0046_ffb0, &args![base + FIELD_E4]);
    e.call(0x005d_d810, &args![base + FIELD_C4]);
    e.call(0x005d_d7f0, &args![base + FIELD_B4]);
    e.call(0x005d_d7d0, &args![Ptr::<()>::new(base + FIELD_A4)]);
    e.call(0x005d_d7b0, &args![Ptr::<()>::new(base + FIELD_94)]);
    e.call(
        0x00ec_5fce,
        &args![base, ARGUMENT, ARGUMENT_2, ELEMENT_DESTRUCT],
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
    e.call(0x005e_08e0, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e0340
pub fn ni_t_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d3f8;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    e.call(0x004e_de70, &args![block]);
}

// Typed from 005e0370
pub fn tesscriptfunctions_construct_3(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d400;
    e.call(0x005e_0950, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e03a0
pub fn ni_t_array_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d408;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    e.call(0x004e_de70, &args![block]);
}

// Typed from 005e0430
pub fn tesscriptfunctions_construct_4(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d410;
    e.call(0x005e_09c0, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e0460
pub fn ni_t_array_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d418;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.byte_add(M_P_BASE).addr());
    e.call(0x004e_de70, &args![block]);
}

// Typed from 005e0490
pub fn tesscriptfunctions_construct_5(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d420;
    e.call(0x005e_0a30, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005e04c0
pub fn tesscriptfunctions_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d428;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x006b_3eb0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 005e04f0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d428;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x0084_54f0, &args![this, 1u32]);
}

// Typed from 005e0510
pub fn tesscriptfunctions_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d43c;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x006b_3eb0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 005e0540
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d43c;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x0084_54f0, &args![this, 1u32]);
}

// Typed from 005e0560
pub fn tesscriptfunctions_construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_d450;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x006b_3eb0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 005e0590
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d450;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x0084_54f0, &args![this, 1u32]);
}

// Typed from 005e05d0
pub fn tesscriptfunctions_construct_9(
    e: &mut Engine,
    this: Ptr,
    block_count: u32,
    _unused_1: u32,
) -> Ptr {
    e.call(0x0062_40d0, &args![this]);
    let block = e.call(0x005e_0aa0, &args![block_count, 0u32]).u32();
    e.call(0x0053_7e90, &args![this, block]);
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
