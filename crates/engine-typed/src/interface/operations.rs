//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 007000b0
pub fn animatingtext_test(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_00f0,
        crate::interface::records::get_animating_text_uc_animation_types(
            e,
            crate::word_as(this),
            1u32
        )
    )
}

// Typed from 007000d0
pub fn animatingtext_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_00f0,
        crate::interface::records::get_animating_text_uc_animation_types(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    )
}

// Typed from 0070a0b0
pub fn interfacemanager_destruct(e: &mut Engine) {
    const MANAGER_SINGLETON: u32 = 0x011d_8a80;
    let manager = Ptr::<()>::new(e.mem.u32(MANAGER_SINGLETON));
    if !manager.is_null() {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_a100,
            crate::interface::destroy::interface_manager_scalar_deleting_destructor(
                e,
                crate::word_as(manager),
                1u32
            )
        );
        e.mem.set_u32(MANAGER_SINGLETON, 0u32);
    }
}

// Typed from 0070acb0
pub fn interfacemanager_initialize_globals(e: &mut Engine) {
    const GLOBAL_OBJECT_8CE8: u32 = 0x011d_8ce8;
    let object = e.mem.u32(GLOBAL_OBJECT_8CE8);
    if object != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_ad00,
            crate::interface::methods::interfacemanager_destruct(
                e,
                crate::word_as(Ptr::<()>::new(object)),
                1u32
            )
        );
    }
    e.mem.set_u32(GLOBAL_OBJECT_8CE8, 0u32);
}

// Typed from 00713c70
pub fn interfacemanager_update_get_setting_value(e: &mut Engine, this: Ptr) {
    const SETTING_HOLDER: u32 = 0x011c_3ea4;
    const TILES_UPDATING: u32 = 0x011d_8908;
    const FIELD_DC: u32 = 0xdc;
    const ARGUMENT: u32 = 0x3ef;
    const UPDATE_ARRAY: u32 = 0x011d_8b44;
    let setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_HOLDER))
    );
    if e.mem.i32(setting) > 1 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0071_3d80,
            crate::ai::actor_update::thread_table(e)
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0071_3d90,
            crate::ai::actor_update::enabled_flag(e)
        ) != 0
        {
            let pool = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0071_3d80,
                crate::ai::actor_update::thread_table(e)
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_7a70,
                crate::ai::run_008c7790::wait_stage(
                    e,
                    crate::word_as(pool),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_3c00,
        crate::interface::control::interfacemanager_destruct(e)
    );
    e.mem.set_u8(TILES_UPDATING, 1u8);
    engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x007f_a950,
        crate::ai_queries::queries::held_package(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_4510,
        crate::dispatch::tile_graph::wake_tiles(e)
    );
    e.mem.set_u8(this.addr() + FIELD_DC, 0);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    ) && (!engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    )) {
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(ARGUMENT))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4620,
            crate::dispatch::tile_graph::update_children(e, crate::word_as(menu), 0)
        );
    } else {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4200, crate::dispatch::tile_graph::update_all(e, crate::word_as(0u32)); words 0u32);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_80d0,
        crate::dispatch::tile_graph::update_fade_controls(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_3d60,
        crate::interface::methods::interfacemanager_initialize_globals_tile_update_depth(e)
    );
    if !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(UPDATE_ARRAY))
    ) {
        let lock = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_3d70,
            crate::interface::fields::interfacemanager_return_constant(e)
        );
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_38a0,
            crate::game_update::tes_helpers::enter_lock(e, crate::word_as(lock), 0u32)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_3e20,
            crate::interface::menu_navigation::interfacemanager_invoke_tile_image_node(
                e,
                crate::word_as(this)
            )
        );
        let lock = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_3d70,
            crate::interface::fields::interfacemanager_return_constant(e)
        );
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(lock))
        );
    }
    e.mem.set_u8(TILES_UPDATING, 0u8);
}

// Typed from 00713f00
pub fn interfacemanager_update_get_frame_scene_node(e: &mut Engine, this: Ptr) {
    const B_CLICK_MULTITHREADED: u32 = 0x148;
    const FIELD_8C: u32 = 0x8c;
    const ARGUMENT: u32 = 0x17;
    e.mem.set_u8(this.byte_add(B_CLICK_MULTITHREADED).addr(), 1);
    let scene = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x007f_a950,
        crate::ai_queries::queries::held_package(e, crate::word_as(this))
    );
    if (!engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23a0,
        crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(this))
    )) && (!engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    )) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_3c70,
            crate::interface::operations::interfacemanager_update_get_setting_value(
                e,
                crate::word_as(this)
            )
        );
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_79f0,
        crate::interface::interface_cpp_p2::fn_007079f0(e, crate::word_as(this))
    ) && (!engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    )) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_2c80, crate::interface::interface_cpp::interface_isolate_menu_elements(e, 0u8, 0u8); words 0u32, 0u32);
    }
    let accumulator = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_8C)
    );
    let camera = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(scene))
    );
    let system = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3390,
        crate::shader::tasks::add_accum_task(
            e,
            crate::word_as(system),
            crate::word_as(camera),
            0u32,
            crate::word_as(scene),
            0u32,
            0u32,
            crate::word_as(accumulator),
            1u32,
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let system = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_30f0,
        crate::shader::tasks::set_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 00714900
pub fn interfacemanager_read_global(e: &mut Engine) -> u32 {
    const WORKER_OBJECT: u32 = 0x011f_5b04;
    const FIELD_190: u32 = 0x190;
    let manager = e.mem.u32(WORKER_OBJECT);
    if manager == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_4930,
        crate::interface::lifecycle::interfacemanager_release(
            e,
            crate::word_as(Ptr::<()>::new(manager + FIELD_190))
        )
    )
}

// Typed from 00714960
pub fn interfacemanager_query_worker_object(e: &mut Engine, timeout: u32) -> u32 {
    const WORKER_OBJECT: u32 = 0x011f_5b04;
    const FIELD_190: u32 = 0x190;
    let manager = e.mem.u32(WORKER_OBJECT);
    if manager != 0 {
        let wrapper = Ptr::<()>::new(manager + FIELD_190);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_49b0,
            crate::interface::methods::interfacemanager_query_wait_for_single_object(
                e,
                crate::word_as(wrapper),
                crate::word_as(timeout)
            )
        ) == 1
        {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_49f0,
                crate::interface::methods::interfacemanager_initialize_globals_worker_was_blocked(
                    e
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_49b0,
                crate::interface::methods::interfacemanager_query_wait_for_single_object(
                    e,
                    crate::word_as(wrapper),
                    crate::word_as(u32::MAX)
                )
            );
        }
    }
    0
}

// Typed from 00717990
pub fn interface_manager_is_current_rendered_menu_topmost(e: &mut Engine) -> bool {
    const MANAGER_GLOBAL: u32 = 0x011d_8a80;
    const P_CURRENT_RENDERED_MENU: u32 = 0x16c;
    let manager = Ptr::<()>::new(e.mem.u32(MANAGER_GLOBAL));
    if (Ptr::<()>::new(e.mem.u32(manager.byte_add(P_CURRENT_RENDERED_MENU).addr()))).is_null() {
        return false;
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_78a0,
        crate::interface::interface_manager_p2::interface_manager_is_in_pipboy_menu(e)
    ) {
        return engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7920,
            crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
        );
    }
    let state = engine_core::typed_call!(crate::interface::FAMILY, 0x0071_b160, crate::interface::menu_console::menu_console_instance(e, 1u8); words 1u32).addr();
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4020,
        crate::cell_refs::methods::get_offset(e, crate::word_as(state))
    ) {
        return false;
    }
    let manager_now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let top = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_4f00,
        crate::interface::interface_manager::interface_manager_get_enter_stack_top(
            e,
            crate::word_as(manager_now)
        )
    );
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(top))
    );
    let node = if menu != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
        )
    } else {
        0u32
    };
    if node == 0 {
        return false;
    }
    let manager = Ptr::<()>::new(e.mem.u32(MANAGER_GLOBAL));
    let rendered = Ptr::<()>::new(e.mem.u32(manager.byte_add(P_CURRENT_RENDERED_MENU).addr()));
    let rendered_node = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d040,
        crate::sky::state::word_at_14(e, crate::word_as(rendered))
    );
    node == rendered_node
}

// Typed from 00717de0
pub fn interface_manager_clear_menu_button(e: &mut Engine, button: i32) {
    const FIELD_7D: u32 = 0x7d;
    const OBJECT: u32 = 0x011d_ea0c;
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return;
    }
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    if e.mem.u8(manager + FIELD_7D) != 0 {
        return;
    }
    let object = e.mem.u32(OBJECT);
    let target = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(object))
    );
    let mapped = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_89c0,
        crate::interface::interface_manager_p2::fn_007189c0(e, crate::word_as(button))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_5560,
        crate::bs_core::xcontrols::fn_00a25560(e, crate::word_as(target), crate::word_as(mapped))
    );
}

// Typed from 00718930
pub fn interfacemanager_invoke_object(e: &mut Engine, _this: Ptr, flag: u8) {
    const OBJECT: u32 = 0x011d_ea3c;
    let object = e.mem.u32(OBJECT);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_8960, crate::interface::methods::interfacemanager_clear_offset(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(flag)); words Ptr::<()>::new(object), flag);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_f530, crate::ai::operations::playercharacter_invoke_uc_controls_disabled(e, crate::word_as(object), crate::word_as(u32::from(flag)), 1u8); words object, u32::from(flag), 1u32);
}

// Typed from 00718b60
pub fn system_color_manager_get_instance(e: &mut Engine) -> Ptr {
    const SYSTEM_COLOR_MANAGER_INSTANCE: u32 = 0x011d_8a88;
    const ARGUMENT: u32 = 0x10;
    if e.mem.u32(SYSTEM_COLOR_MANAGER_INSTANCE) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let manager = if block != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_8c90,
                crate::interface::operations::system_color_manager_new(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            ))
            .ptr::<()>()
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(SYSTEM_COLOR_MANAGER_INSTANCE, manager);
    }
    Ptr::<()>::new(e.mem.u32(SYSTEM_COLOR_MANAGER_INSTANCE))
}

// Typed from 00718bf0
pub fn system_color_manager_destruct(e: &mut Engine) {
    const SYSTEM_COLOR_MANAGER_INSTANCE: u32 = 0x011d_8a88;
    let manager = e.mem.u32(SYSTEM_COLOR_MANAGER_INSTANCE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9010,
        crate::interface::framed::interfacemanager_destruct(e, crate::word_as(manager))
    );
    let manager = e.mem.u32(SYSTEM_COLOR_MANAGER_INSTANCE);
    if manager != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8c40,
            crate::interface::destroy::interfacemanager_scalar_deleting_destructor_2(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                1u32
            )
        );
    }
    e.mem.set_u32(SYSTEM_COLOR_MANAGER_INSTANCE, 0u32);
}

// Typed from 00718c90
pub fn system_color_manager_new(e: &mut Engine, this: Ptr) -> Ptr {
    const I_NEXT_ID: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x0106_f404;
    const ARGUMENT_3: u32 = 0xff;
    const ARGUMENT_4: u32 = 0xb6;
    const ARGUMENT_5: u32 = 0x42;
    const ARGUMENT_6: u32 = 0x011d_8ad4;
    const ARGUMENT_2_2: u32 = 0x0106_f3fc;
    const ARGUMENT_4_2: u32 = 0x43;
    const ARGUMENT_5_2: u32 = 0x2a;
    const ARGUMENT_6_2: i32 = 2;
    const ARGUMENT_2_3: u32 = 0x0102_93a8;
    const ARGUMENT_3_2: u32 = 0x21;
    const ARGUMENT_4_3: u32 = 0xe7;
    const ARGUMENT_5_3: u32 = 0x79;
    const ARGUMENT_6_3: i32 = 3;
    const ARGUMENT_2_4: u32 = 0x0101_fb30;
    const ARGUMENT_6_4: u32 = 0x011d_8ae4;
    const ARGUMENT_7: i32 = 4;
    const ARGUMENT_2_5: u32 = 0x0106_f3f0;
    const ARGUMENT_2_6: u32 = 0x0106_f3e8;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(this))
    );
    e.mem.set_i32(this.byte_add(I_NEXT_ID).addr(), 1);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8db0,
        crate::interface::framed::interfacemanager_update_operator_new(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5),
            crate::word_as(ARGUMENT_6),
            crate::word_as(1i32)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8ee0,
        crate::interface::framed::interfacemanager_update_operator_new_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4_2),
            crate::word_as(ARGUMENT_5_2),
            crate::word_as(ARGUMENT_6_2)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8ee0,
        crate::interface::framed::interfacemanager_update_operator_new_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(ARGUMENT_3_2),
            crate::word_as(ARGUMENT_4_3),
            crate::word_as(ARGUMENT_5_3),
            crate::word_as(ARGUMENT_6_3)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8db0,
        crate::interface::framed::interfacemanager_update_operator_new(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5),
            crate::word_as(ARGUMENT_6_4),
            crate::word_as(ARGUMENT_7)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8ee0,
        crate::interface::framed::interfacemanager_update_operator_new_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5),
            crate::word_as(-1i32)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8ee0,
        crate::interface::framed::interfacemanager_update_operator_new_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_6),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5),
            crate::word_as(-1i32)
        )
    );
    this
}

// Typed from 00719060
pub fn system_color_manager_get_color(e: &mut Engine, this: Ptr, id: u32, color: Ptr) -> bool {
    let found = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8fb0,
        crate::interface::framed::system_color_manager_find(
            e,
            crate::word_as(this),
            crate::word_as(id)
        )
    );
    if found == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_93b0,
        crate::interface::interface_manager_p2::system_color_get_color(
            e,
            crate::word_as(Ptr::<()>::new(found)),
            crate::word_as(color)
        )
    );
    true
}

// Typed from 007190a0
pub fn interfacemanager_query_slot(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const SLOT: u32 = 4;
    let found = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8fb0,
        crate::interface::framed::system_color_manager_find(
            e,
            crate::word_as(this),
            crate::word_as(id)
        )
    );
    if found == 0 {
        return 0;
    }
    e.vcall(found, SLOT, &args![]).u32()
}

// Typed from 007190e0
pub fn system_color_manager_set_color(e: &mut Engine, this: Ptr, id: u32, color: Ptr) -> bool {
    let found = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8fb0,
        crate::interface::framed::system_color_manager_find(
            e,
            crate::word_as(this),
            crate::word_as(id)
        )
    );
    if found == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9490,
        crate::interface::interface_manager_p2::system_color_set_color(
            e,
            crate::word_as(Ptr::<()>::new(found)),
            crate::word_as(color)
        )
    );
    true
}

// Typed from 00719120
pub fn interfacemanager_test_slot(e: &mut Engine, this: Ptr, id: u32, value: u32) -> bool {
    const SLOT: u32 = 8;
    let found = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8fb0,
        crate::interface::framed::system_color_manager_find(
            e,
            crate::word_as(this),
            crate::word_as(id)
        )
    );
    if found == 0 {
        return false;
    }
    e.vcall(found, SLOT, &args![value]);
    true
}

// Typed from 00719250
pub fn interfacemanager_construct(e: &mut Engine, this: Ptr, name: u32, rgb: u32, id: u32) -> Ptr {
    const HARD_SYSTEM_COLOR_VTABLE: u32 = 0x0106_f430;
    const I_RGB: u32 = 0xc;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9160,
        crate::interface::methods::interfacemanager_construct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr())),
            crate::word_as(name),
            crate::word_as(id)
        )
    );
    e.mem.set_u32(this.addr(), HARD_SYSTEM_COLOR_VTABLE);
    e.mem.set_u32(this.byte_add(I_RGB).addr(), rgb);
    this
}

// Typed from 007192c0
pub fn interfacemanager_destruct_2(e: &mut Engine, this: Ptr) {
    const HARD_SYSTEM_COLOR_VTABLE: u32 = 0x0106_f430;
    e.mem.set_u32(this.addr(), HARD_SYSTEM_COLOR_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9230,
        crate::interface::lifecycle::interfacemanager_destruct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr()))
        )
    );
}

// Typed from 007192e0
pub fn interfacemanager_construct_2(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    setting: u32,
    id: u32,
) -> Ptr {
    const SOFT_SYSTEM_COLOR_VTABLE: u32 = 0x0106_f448;
    const P_SETTING: u32 = 0xc;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9160,
        crate::interface::methods::interfacemanager_construct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr())),
            crate::word_as(name),
            crate::word_as(id)
        )
    );
    e.mem.set_u32(this.addr(), SOFT_SYSTEM_COLOR_VTABLE);
    e.mem.set_u32(this.byte_add(P_SETTING).addr(), setting);
    this
}

// Typed from 00719390
pub fn interfacemanager_destruct_3(e: &mut Engine, this: Ptr) {
    const SOFT_SYSTEM_COLOR_VTABLE: u32 = 0x0106_f448;
    e.mem.set_u32(this.addr(), SOFT_SYSTEM_COLOR_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9230,
        crate::interface::lifecycle::interfacemanager_destruct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr()))
        )
    );
}

// Typed from 00719740
pub fn interfacemanager_invoke_set_renderer_flag(e: &mut Engine, _unused_0: Ptr, flag: u8) {
    const RENDERER_OBJECT: u32 = 0x011d_8c4c;
    const OBJECT: u32 = 0x011d_ea0c;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(RENDERER_OBJECT), crate::word_as(flag)); words RENDERER_OBJECT, flag);
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9630,
        crate::interface::interface_manager_p2::fn_00719630(
            e,
            crate::word_as(Ptr::<()>::new(manager)),
            crate::word_as(u32::from(flag == 0))
        )
    );
    let object = e.mem.u32(OBJECT);
    let target = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(object))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(target), crate::word_as(flag)); words target, flag);
}

// Typed from 00726f50
pub fn recipe_menu_destruct(e: &mut Engine, this: Ptr) {
    const RECIPE_MENU_VTABLE: u32 = 0x0107_048c;
    const OWNER: u32 = 0x011c_3f2c;
    const RECIPE_MENU: u32 = 0x011d_8e90;
    const CONDITIONAL_LIST: u32 = 0xd0;
    const INGREDIENT_LIST: u32 = 0xa0;
    const RECIPE_LIST: u32 = 0x6c;
    e.mem.set_u32(this.addr(), RECIPE_MENU_VTABLE);
    let owner = e.mem.u32(OWNER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_fb20,
        crate::forms::methods::tesdatahandler_invoke_inventory_changes_clear_all(
            e,
            crate::word_as(owner)
        )
    );
    e.mem.set_u32(RECIPE_MENU, 0u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_b2e0,
        crate::interface::menu_lists::destroy_condition_list(
            e,
            Ptr::new(this.addr() + CONDITIONAL_LIST)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_a890,
        crate::interface::menu_lists::destroy_component_list(
            e,
            Ptr::new(this.addr() + INGREDIENT_LIST)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_9a70,
        crate::interface::menu_lists::destroy_recipe_list(e, Ptr::new(this.addr() + RECIPE_LIST))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00727430
pub fn recipe_menu_close(e: &mut Engine) {
    const RECIPE_MENU: u32 = 0x011d_8e90;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x474;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0x1772;
    if e.mem.u32(RECIPE_MENU) == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    if e.vcall(process, SLOT, &args![1u32]).bool() {
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_0030,
            crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_40a0,
        crate::interface::framed::dialog_menu_service_end(e, 0u32)
    );
    let tile = e.mem.u32(e.mem.u32(RECIPE_MENU).wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT_2),
            crate::word_as(1u32)
        )
    );
    let menu = e.mem.u32(RECIPE_MENU);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

// Typed from 00728a30
pub fn recipemenu_update_recipe_menu(e: &mut Engine, now: u8) {
    const RECIPE_MENU: u32 = 0x011d_8e90;
    const REFRESH: u32 = 0x011d_8ea4;
    if now != 0 {
        if e.mem.u32(RECIPE_MENU) != 0 {
            let menu = e.mem.u32(RECIPE_MENU);
            let category = 0u32;
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_7680,
                crate::interface::recipemenu::fn_00727680(
                    e,
                    crate::word_as(Ptr::<()>::new(menu)),
                    crate::word_as(0u32),
                    crate::word_as(category)
                )
            );
        }
        e.mem.set_u8(REFRESH, 0u8);
    } else {
        e.mem.set_u8(REFRESH, 1u8);
    }
}

// Typed from 0072ba50
pub fn recipemenu_query_slot(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x14;
    let last = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_bab0,
        crate::interface::menu_lists::recipe_count_unfiltered(e, this)
    )
    .wrapping_sub(1);
    e.vcall(this.addr(), SLOT, &args![last, 0u32]).u32()
}

// Typed from 0073ad00
pub fn book_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_ad30,
        crate::interface::lifecycle::bookmenu_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0073b6b0
pub fn book_menu_do_key(e: &mut Engine, this: Ptr, key: i32) -> bool {
    const LIMIT: i32 = 0x20;
    if key == LIMIT {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_b480,
            crate::interface::methods::book_menu_close(e, crate::word_as(this))
        );
        true
    } else {
        false
    }
}

// Typed from 007542d0
pub fn char_gen_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    const LIMIT: i32 = 0xb;
    const ARGUMENT: u32 = 0x44;
    const ARGUMENT_2: u32 = 0xfaf;
    const SLOT: u32 = 0xc;
    const ARGUMENT_3: u32 = 6;
    if button != LIMIT {
        return false;
    }
    let tile = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(ARGUMENT_2))
    ) {
        return false;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6f30,
        crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 1u32)
    );
    e.vcall(this.addr(), SLOT, &args![ARGUMENT_3, 0u32]);
    true
}

// Typed from 00754930
pub fn chargenmenu_invoke_argument_3(e: &mut Engine, this: Ptr, tile: u32) {
    const ARGUMENT_3: i32 = 2;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_4a00,
        crate::interface::skills::select_skill(e, this, tile, ARGUMENT_3)
    );
}

// Typed from 00758350
pub fn computersmenu_get_bool(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x6c;
    const STEP: u32 = 0x74;
    (e.mem.u32(this.addr().wrapping_add(ARGUMENT)) != 0)
        && ((e.mem.u8(this.addr().wrapping_add(STEP)) & 1) != 0)
}

// Typed from 00758a80
pub fn computers_menu_display_previous_terminal(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x98;
    const ARGUMENT: u32 = 0xa8;
    let this = this.addr();
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(this.wrapping_add(STEP)))
    );
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.wrapping_add(STEP))
    );
    let terminal = e.mem.u32(slot);
    e.mem.set_u32(this.wrapping_add(ARGUMENT), terminal);
    if e.mem.u32(this.wrapping_add(ARGUMENT)) != 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_86e0, crate::interface::inventory_dialog::list_available_items(e, crate::word_as(Ptr::<()>::new(this)), crate::word_as(0u8)); registers Ptr::<()>::new(this), 0u8);
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_7ea0,
            crate::interface::components::computers_menu_close(e)
        );
    }
}

// Typed from 007596d0
pub fn computers_menu_animating_text_manager_get_instance(e: &mut Engine) -> u32 {
    const TEXT_MANAGER_SINGLETON: u32 = 0x011d_9338;
    const ARGUMENT: u32 = 0xc;
    if e.mem.u32(TEXT_MANAGER_SINGLETON) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let manager = if block != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_9760,
                crate::interface::lifecycle::animating_text_manager_construct(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(TEXT_MANAGER_SINGLETON, manager);
    }
    e.mem.u32(TEXT_MANAGER_SINGLETON)
}

// Typed from 00759780
pub fn computersmenu_initialize_globals(e: &mut Engine) {
    const TEXT_MANAGER_SINGLETON: u32 = 0x011d_9338;
    let manager = e.mem.u32(TEXT_MANAGER_SINGLETON);
    if manager != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_97c0,
            crate::interface::destroy::animating_text_manager_scalar_deleting_destructor(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                1u32
            )
        );
    }
    e.mem.set_u32(TEXT_MANAGER_SINGLETON, 0u32);
}

// Typed from 007597f0
pub fn animating_text_manager_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9850,
        crate::interface::framed::computersmenu_invoke_text_list_is_empty(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(this))
    );
}

// Typed from 00759f20
pub fn animating_text_reset_buffer(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this),
            crate::word_as(text)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x006f_fda0,
        crate::interface::framed::animatingtext_update_free(e, crate::word_as(this))
    );
    this
}

// Typed from 00759f90
pub fn computersmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 4;
    const LIST_BOX_VTABLE: u32 = 0x0107_2148;
    const P_SCROLL_BAR: u32 = 0x14;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const US_FLAGS: u32 = 0x2c;
    const US_NEXT_INDEX: u32 = 0x1c;
    const F_SAVED_SCROLLBAR_VALUE: u32 = 0x28;
    const F_SAVED_HIGHLIGHT_INDEX: u32 = 0x24;
    const F_TOTAL_LIST_HEIGHT: u32 = 0x20;
    let list = Ptr::<()>::new(this.addr());
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.addr().wrapping_add(STEP))
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(0), LIST_BOX_VTABLE);
    e.mem
        .set_u32(list.byte_add(P_SCROLL_BAR).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(
        list.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        list.byte_add(P_CONTAINER_RECT).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        list.byte_add(P_TEMPLATE_NAME).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u16(list.byte_add(US_FLAGS).addr(), 0);
    e.mem.set_u16(list.byte_add(US_NEXT_INDEX).addr(), 0);
    e.mem
        .set_f32(list.byte_add(F_SAVED_SCROLLBAR_VALUE).addr(), 0.0);
    e.mem
        .set_f32(list.byte_add(F_SAVED_HIGHLIGHT_INDEX).addr(), 0.0);
    e.mem
        .set_f32(list.byte_add(F_TOTAL_LIST_HEIGHT).addr(), 0.0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1950, crate::interface::map_menu::fn_007a1950(e, crate::word_as(this), 0u8, 1u8); words this, 0u32, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

// Typed from 0075a060
pub fn computersmenu_destruct(e: &mut Engine, this: Ptr) {
    const LIST_BOX_VTABLE: u32 = 0x0107_2148;
    const STEP: u32 = 4;
    e.mem.set_u32(this.addr().wrapping_add(0), LIST_BOX_VTABLE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_a3b0, crate::interface::inventory_dialog::list_box_terminal_menu_item_remove_all(e, crate::word_as(Ptr::<()>::new(this.addr()))); registers Ptr::<()>::new(this.addr()));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr().wrapping_add(STEP)))
    );
}

// Typed from 0075a5e0
pub fn list_box_terminal_menu_item_sort(e: &mut Engine, this: Ptr, compare: u32) {
    const STEP: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(this.addr().wrapping_add(STEP)),
            compare
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_aa50, crate::interface::inventory_dialog::list_box_terminal_menu_item_synchronize(e, crate::word_as(this)); registers this);
}

// Typed from 0075c250
pub fn container_menu_do_key(e: &mut Engine, _this: Ptr, key: i32) -> bool {
    const LIMIT: i32 = 0x20;
    if key == LIMIT {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_b750, crate::interface::inventory_dialog::container_menu_close(e); registers );
        true
    } else {
        false
    }
}

// Typed from 0075f200
pub fn credits_menu_destructor(e: &mut Engine, this: Ptr) {
    const CREDITS_MENU_VTABLE: u32 = 0x0107_235c;
    const AUDIO_OBJECT: u32 = 0x011c_3f3c;
    const START_MENU: u32 = 0x011d_aac0;
    const BACKGROUNDS: u32 = 0x60;
    const STEP: u32 = 0x30;
    e.mem.set_u32(this.addr(), CREDITS_MENU_VTABLE);
    let audio = e.mem.u32(AUDIO_OBJECT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_dce0,
        crate::forms::fields::tesdatahandler_write_f32_at_24(
            e,
            crate::word_as(audio),
            crate::word_as(0.0f32.to_bits())
        )
    );
    if e.mem.u32(START_MENU) != 0 {
        let start = e.mem.u32(START_MENU);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6c90,
            crate::interface::framed::start_menu_end_credits(e, crate::word_as(start))
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_14a0,
        crate::interface::lifecycle::bs_simple_array_destruct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(BACKGROUNDS)))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr().wrapping_add(STEP)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 0075f600
pub fn creditsmenu_read_global(e: &mut Engine) {
    const CREDITS_MENU_CLASS: u32 = 0x417;
    const STEP: u32 = 0x30;
    const SLOT: u32 = 0xe8;
    const TRAIT_0X1772: u32 = 0x1772;
    const START_MENU: u32 = 0x011d_aac0;
    const RECORD: u32 = 0x0200_0000;
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(CREDITS_MENU_CLASS))
    );
    if tile == 0 {
        return;
    }
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    if menu != 0 {
        let lock = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        );
        e.call(0x004a_0370, &args![lock]);
        let pointer = menu.wrapping_add(STEP);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_aa80,
            crate::forms::fallout_shared::word_differs(e, crate::word_as(pointer), 0u32)
        ) {
            let root = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, pointer)
            );
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
            ) != 0
            {
                let root = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, pointer)
                );
                let object = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
                );
                let root = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, pointer)
                );
                e.vcall(object, SLOT, &args![root]);
            }
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(pointer),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_0X1772),
                crate::word_as(1u32)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
        );
        let lock = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        );
        e.call(0x004a_03c0, &args![lock]);
    }
    let start = e.mem.u32(START_MENU);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(Ptr::<()>::new(start)), crate::word_as(RECORD), crate::word_as(1u8)); words Ptr::<()>::new(start), RECORD, 1u8);
}

// Typed from 00761410
pub fn creditsmenu_read_global_2(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const RECORD: u32 = 0x4000_0000;
    const OFFERED_ENTRY: u32 = 0x011d_9474;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_f600,
        crate::interface::operations::creditsmenu_read_global(e)
    );
    let start = e.mem.u32(START_MENU);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(Ptr::<()>::new(start)), crate::word_as(RECORD), crate::word_as(0u8)); words Ptr::<()>::new(start), RECORD, 0u8);
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    ) == 0)
        && (e.mem.u32(OFFERED_ENTRY) != 0)
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_1460, crate::interface::fields::creditsmenu_write_global_u8(e, crate::word_as(0u8)); words 0u8);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0083_04f0,
            crate::audio::media::fn_008304f0(e)
        );
        let entry = e.mem.u32(OFFERED_ENTRY);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_67b0,
            crate::save::misc_small::fn_008467b0(e, crate::word_as(entry))
        );
    }
}

// Typed from 00761470
pub fn creditsmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0107_2514;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_16d0,
        crate::interface::methods::creditsmenu_update_array_construct_elements(
            e,
            crate::word_as(this),
            0u32,
            0u32
        )
    );
    this
}

// Typed from 007615d0
pub fn creditsmenu_update_array_free_buffer(e: &mut Engine, this: Ptr, free: u8) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    if e.mem.u32(this.byte_add(P_BUFFER).addr()) == 0 {
        return;
    }
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_1760,
        crate::interface::framed::creditsmenu_destruct(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    if free != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
        e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    }
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
}

// Typed from 00761960
pub fn dialog_menu_destruct(e: &mut Engine, this: Ptr) {
    const DIALOG_MENU_VTABLE: u32 = 0x0107_257c;
    const FLAG: u32 = 0x011d_9514;
    const OPEN_MENU: u32 = 0x011d_9510;
    const FIELD_12C: u32 = 0x12c;
    const P_DEPTH_OF_FIELD_INSTANCE: u32 = 0x12c;
    const FIELD_74: u32 = 0x74;
    const FIELD_40: u32 = 0x40;
    e.mem.set_u32(this.addr(), DIALOG_MENU_VTABLE);
    e.mem.set_u8(FLAG, 0u8);
    let open = e.mem.u32(OPEN_MENU);
    if e.mem.u32(open + FIELD_12C) != 0 {
        let instance = e.mem.u32(this.byte_add(P_DEPTH_OF_FIELD_INSTANCE).addr());
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_93f0,
            crate::cell_refs::scene_effects::image_space_modifier_instance_stop(
                e,
                crate::word_as(instance)
            )
        );
        e.mem
            .set_u32(this.byte_add(P_DEPTH_OF_FIELD_INSTANCE).addr(), 0);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_e510,
        crate::interface::menutopic::fn_0083e510(e)
    );
    e.mem.set_u32(OPEN_MENU, 0u32);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + FIELD_74))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_43c0,
        crate::interface::operations::dialogmenu_destruct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_40))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007624d0
pub fn dialogmenu_read_global(e: &mut Engine) -> u32 {
    const OPEN_MENU: u32 = 0x011d_9510;
    let menu = e.mem.u32(OPEN_MENU);
    if menu == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(menu))
    )
}

// Typed from 00763ff0
pub fn dialog_menu_service_start(e: &mut Engine) {
    const OPEN_MENU: u32 = 0x011d_9510;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_138: u32 = 0x138;
    const FIELD_13A: u32 = 0x13a;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const SLOT: u32 = 0x264;
    const FIELD_7C: u32 = 0x7c;
    let menu = e.mem.u32(OPEN_MENU);
    if (menu == 0) || (e.mem.u32(menu + FIELD_2C) != 0) {
        return;
    }
    e.mem.set_u8(e.mem.u32(OPEN_MENU) + FIELD_138, 1);
    e.mem.set_u8(e.mem.u32(OPEN_MENU) + FIELD_13A, 1);
    let topics = e.mem.u32(e.mem.u32(OPEN_MENU) + FIELD_70);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_e4c0,
        crate::interface::menutopic::menu_topic_manager_get_current_topic(
            e,
            crate::word_as(topics)
        )
    ) != 0
    {
        let topics = e.mem.u32(e.mem.u32(OPEN_MENU) + FIELD_70);
        let topic = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e4c0,
            crate::interface::menutopic::menu_topic_manager_get_current_topic(
                e,
                crate::word_as(topics)
            )
        );
        let response = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e170,
            crate::interface::menutopic::menu_topic_get_current_response(e, crate::word_as(topic))
        );
        let speaker = e.mem.u32(e.mem.u32(OPEN_MENU) + FIELD_80);
        e.vcall(speaker, SLOT, &args![0.0f32.to_bits(), response, 0u32]);
        let speaker = e.mem.u32(e.mem.u32(OPEN_MENU) + FIELD_80);
        e.mem.set_u8(speaker + FIELD_7C, 1);
    }
    let menu = e.mem.u32(OPEN_MENU);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

// Typed from 007643c0
pub fn dialogmenu_destruct(e: &mut Engine, this: Ptr) {
    const INT_LIST_BOX_VTABLE: u32 = 0x0107_286c;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), INT_LIST_BOX_VTABLE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_46d0, crate::interface::inventory_dialog::list_box_int_remove_all(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_4))
    );
}

// Typed from 00764900
pub fn list_box_int_sort(e: &mut Engine, this: Ptr, compare: u32) {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(this.addr() + FIELD_4),
            compare
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4930, crate::interface::inventory_dialog::list_box_int_synchronize(e, crate::word_as(this)); registers this);
}

// Typed from 00764a00
pub fn list_box_int_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    const ENABLED_TEXT: u32 = 0x0107_0244;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    if !engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4e40, crate::interface::inventory_dialog::list_box_int_is_enabled(e, crate::word_as(this)); registers this).bool() {
        return false;
    }
    if tile != 0 {
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        ) {
            return false;
        }
        let enabled = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(ENABLED_TEXT),
                    crate::word_as(u32::MAX)
                )
            )
            .to_ne_bytes(),
        );
        if !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
        ) {
            return false;
        }
    }
    e.mem.set_u32(
        this.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::new(tile)).addr(),
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4ef0, crate::interface::inventory_dialog::list_box_int_update_highlight_box_pos(e, crate::word_as(this)); registers this);
    true
}

// Typed from 00765810
pub fn hackingmenu_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076b2a0, crate::interface::menu_selection::destroy_word_list(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 00766aa0
pub fn hacking_menu_close(e: &mut Engine) {
    const HACKING_MENU: u32 = 0x011d_95b8;
    const CLOSE_FADE: u32 = 0x0101_6264;
    const ARGUMENT: u32 = 0xfc1;
    const INTERFACE_MANAGER: u32 = 0x011d_95bc;
    const CAST_SOURCE_TYPE: u32 = 0x0119_f43c;
    const CAST_TARGET_TYPE: u32 = 0x0119_f418;
    const ARGUMENT_2: u32 = 0x1772;
    const RETRY_TIME: u32 = 0x011d_95c0;
    const STEP: u32 = 0x1f40;
    if e.mem.u32(HACKING_MENU) == 0 {
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_fe40,
        super::rendered::play_shutdown_sound(e)
    );
    let fade = e.mem.u32(CLOSE_FADE);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, e.mem.u32(HACKING_MENU))
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(engine_core::x87::x87_quiet_bits(fade)), 1u8); words tile, ARGUMENT, engine_core::x87::x87_quiet_bits(fade), 1u32);
    let manager = e.mem.u32(INTERFACE_MANAGER);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7af0,
        crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(manager))
    ) != 0
    {
        let manager = e.mem.u32(INTERFACE_MANAGER);
        let reference = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7af0,
            crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(manager))
        );
        let left = engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_d040,
            crate::sky::state::word_at_14(e, crate::word_as(reference))
        );
        let tile = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, e.mem.u32(HACKING_MENU))
        );
        let right = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
        );
        if left == right {
            let manager = e.mem.u32(INTERFACE_MANAGER);
            let reference = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7af0,
                crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(manager))
            );
            let terminal = e
                .call(
                    0x00ec_43fb,
                    &args![reference, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
                )
                .u32();
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007f_faf0,
                crate::interface::control::fo_rendered_terminal_fade_out(
                    e,
                    crate::word_as(terminal)
                )
            );
        }
    }
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, e.mem.u32(HACKING_MENU))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT_2),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(e.mem.u32(HACKING_MENU)))
    );
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.mem.set_u32(RETRY_TIME, now.wrapping_add(STEP));
}

// Typed from 00767b80
pub fn hacking_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    const LIMIT: i32 = 0xa;
    const E_STAGE: u32 = 0x1c4;
    const VALUE: u32 = 4;
    if button == LIMIT {
        e.mem.set_u32(this.byte_add(E_STAGE).addr(), VALUE);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_6aa0,
            crate::interface::operations::hacking_menu_close(e)
        );
        true
    } else {
        false
    }
}

// Typed from 0076a510
pub fn hackingmenu_invoke_game_time(e: &mut Engine, this: Ptr) {
    const DW_ACCESS_TIME: u32 = 0x1d0;
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    if now > e.mem.u32(this.byte_add(DW_ACCESS_TIME).addr()) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_a540,
            crate::interface::components::hacking_menu_transition_to_computers_menu(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 0076b090
pub fn hacking_menu_grid_grid(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076b0c0, crate::interface::menu_selection::copy_grid(e, crate::word_as(this), crate::word_as(source)); registers this, source);
    this
}

// Typed from 0076b200
pub fn hackingmenu_grid_row(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let size = e.mem.u32(source.addr() + FIELD_4);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_8920,
        crate::interface::lifecycle::hackingmenu_grid_row(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    let count = e.mem.u32(this.addr() + FIELD_4);
    let from = e.mem.u32(source.addr());
    let to = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(to),
            crate::word_as(from),
            crate::word_as(count)
        )
    );
    this
}

// Typed from 00778b10
pub fn hud_main_menu_refresh_info_for_ref(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_96c0;
    const ARGUMENT: u32 = 0x1b8;
    if e.mem.u32(GLOBAL) != 0 {
        let reference = e.mem.u32(e.mem.u32(GLOBAL) + ARGUMENT);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_5a00,
            crate::interface::hud_main_menu::hud_main_menu_set_info_for_ref(
                e,
                crate::word_as(Ptr::<()>::new(reference)),
                crate::word_as(0u32),
                crate::word_as(1u8)
            )
        );
    }
}

// Typed from 00778b40
pub fn hudmainmenu_clear(e: &mut Engine, reference: Ptr) -> bool {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_1B8: u32 = 0x1b8;
    let hud = e.mem.u32(GLOBAL);
    if (hud != 0) && (e.mem.u32(hud + FIELD_1B8) == reference.addr()) {
        e.mem.set_u32(hud + FIELD_1B8, 0);
        true
    } else {
        false
    }
}

// Typed from 0077da30
pub fn hud_main_menu_clear_xp_meter_finished_moving(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_204: u32 = 0x204;
    const GLOBAL_2: u32 = 0x011a_010c;
    let hud = e.mem.u32(GLOBAL);
    if hud != 0 {
        let hud = e.mem.u32(GLOBAL);
        e.mem.set_u8(hud + FIELD_204, 0);
    }
    e.mem.set_u32(GLOBAL_2, 1);
}

// Typed from 00781620
pub fn inventory_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    const LIMIT: i32 = 0x1d;
    const LIMIT_2: i32 = 0x1e;
    const LIMIT_3: u32 = 0x3f8;
    const TRAIT_FROM_NAME: u32 = 0x011d_9ebc;
    if (id != LIMIT) && (id != LIMIT_2) {
        return;
    }
    let keep = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    ) == LIMIT_3);
    if !keep {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_1b10,
            crate::interface::framed::inventory_menu_clear_current_item(e, crate::word_as(this))
        );
    }
    let keyring = e.mem.u32(TRAIT_FROM_NAME);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(keyring),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00782470
pub fn inventorymenu_invoke_interface_singleton(e: &mut Engine, flag: u8) {
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const FIELD_84: u32 = 0x84;
    if e.mem.u32(INVENTORY_MENU) == 0 {
        return;
    }
    let tab = e.mem.u32(e.mem.u32(INVENTORY_MENU) + FIELD_84);
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_4370,
        crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_a0f0,
        crate::interface::pipboy::set_tab_knob_position(e, crate::word_as(pipboy), tab, flag)
    );
}

// Typed from 007824b0
pub fn inventorymenu_read_global_inventory_menu(e: &mut Engine) -> u8 {
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const FIELD_84: u32 = 0x84;
    if e.mem.u32(INVENTORY_MENU) == 0 {
        0
    } else {
        e.mem.u8(e.mem.u32(INVENTORY_MENU) + FIELD_84)
    }
}

// Typed from 00784bf0
pub fn level_up_menu_destruct(e: &mut Engine, this: Ptr) {
    const LEVEL_UP_MENU_VTABLE: u32 = 0x0107_3cdc;
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    const AVAILABLE_PERKS: u32 = 0xc4;
    const PERKS_LIST: u32 = 0x94;
    const SKILLS_LIST: u32 = 0x64;
    let base = this.addr();
    e.mem.set_u32(base, LEVEL_UP_MENU_VTABLE);
    e.mem.set_u32(LEVEL_UP_MENU_ME, 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + AVAILABLE_PERKS))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_6c80,
        crate::interface::operations::levelupmenu_destruct(
            e,
            crate::word_as(Ptr::<()>::new(base + PERKS_LIST))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1150,
        crate::interface::menu_manager_p2::fn_00721150(e, crate::word_as(base + SKILLS_LIST))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(base))
    );
}

// Typed from 00786550
pub fn levelupmenu_for_each(e: &mut Engine, tile: u32, _unused_1: u32) {
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_66e0,
        crate::interface::control::level_up_menu_set_display_string(
            e,
            crate::word_as(Ptr::<()>::new(me)),
            crate::word_as(tile)
        )
    );
}

// Typed from 00786c80
pub fn levelupmenu_destruct(e: &mut Engine, this: Ptr) {
    const PERK_LIST_BOX_VTABLE: u32 = 0x0107_3e28;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), PERK_LIST_BOX_VTABLE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x00786f90, crate::interface::menu_selection::list_box_bgs_perk_remove_all(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_4))
    );
}

// Typed from 007871c0
pub fn list_box_bgs_perk_sort(e: &mut Engine, this: Ptr, compare: u32) {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(this.addr() + FIELD_4),
            compare
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x00787aa0, crate::interface::menu_selection::list_box_bgs_perk_synchronize(e, crate::word_as(this)); registers this);
}

// Typed from 007871f0
pub fn list_box_bgs_perk_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    const ENABLED_TEXT: u32 = 0x0107_0244;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    if !engine_core::typed_call!(crate::interface::FAMILY, 0x00787b70, crate::interface::menu_selection::list_box_bgs_perk_is_enabled(e, crate::word_as(this)); registers this).bool() {
        return false;
    }
    if tile != 0 {
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        ) {
            return false;
        }
        let enabled = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(ENABLED_TEXT),
                    crate::word_as(u32::MAX)
                )
            )
            .to_ne_bytes(),
        );
        if !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
        ) {
            return false;
        }
    }
    e.mem.set_u32(
        this.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::new(tile)).addr(),
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x00787d80, crate::interface::menu_selection::list_box_bgs_perk_update_highlight_box_pos(e, crate::word_as(this)); registers this);
    true
}

// Typed from 00787760
pub fn levelupmenu_invoke(e: &mut Engine, this: Ptr, tile: u32) {
    engine_core::typed_call!(crate::interface::FAMILY, 0x00787c40, crate::interface::menu_selection::change_perk_selection(e, crate::word_as(this), crate::word_as(tile), crate::word_as(0u32)); registers this, tile, 0u32);
}

// Typed from 00787780
pub fn levelupmenu_invoke_argument_3(e: &mut Engine, this: Ptr, tile: u32) {
    const ARGUMENT_3: u32 = 2;
    engine_core::typed_call!(crate::interface::FAMILY, 0x00787c40, crate::interface::menu_selection::change_perk_selection(e, crate::word_as(this), crate::word_as(tile), crate::word_as(ARGUMENT_3)); registers this, tile, ARGUMENT_3);
}

// Typed from 00787c20
pub fn levelupmenu_test(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    engine_core::typed_call!(crate::interface::FAMILY, 0x00787c40, crate::interface::menu_selection::change_perk_selection(e, crate::word_as(this), crate::word_as(tile), crate::word_as(1u32)); registers this, tile, 1u32).bool()
}

// Typed from 0078a230
pub fn loadingmenu_invoke_tile_show_frame(e: &mut Engine, this: Ptr) {
    const SLOT_WHEEL: u32 = 0x54;
    const MINUS_ONE: u32 = 0x0101_2054;
    let wheel = e.mem.u32(this.addr() + SLOT_WHEEL);
    let frame = e.mem.f32(MINUS_ONE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a2_0ed0, crate::dispatch::tile_3d::update_sequence(e, crate::word_as(wheel), crate::word_as(frame), crate::word_as(0u32)); words wheel, frame, 0u32);
}

// Typed from 0078bb40
pub fn loadingmenu_invoke_p_current_load_screen(e: &mut Engine, this: Ptr) {
    const P_CURRENT_LOAD_SCREEN: u32 = 0x1dc;
    let current = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_LOAD_SCREEN).addr()))).addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_bb60,
        crate::interface::menu_navigation::loadingmenu_update_load_screen_type_folded(
            e,
            crate::word_as(this),
            crate::word_as(current)
        )
    );
}

// Typed from 0078cfc0
pub fn loading_menu_suspend_background_thread(e: &mut Engine) {
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    const LOADING_THREAD: u32 = 0x011d_a0c4;
    const B_FLAG_SUSPEND: u32 = 0x48;
    const MAIN_SEMAPHORE: u32 = 0x3c;
    if (e.mem.u32(MENU_INSTANCE) == 0) || (e.mem.u32(LOADING_THREAD) == 0) {
        return;
    }
    let thread = e.mem.u32(LOADING_THREAD);
    if !(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0089_05f0,
        crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(thread))
    ) != 0)
    {
        return;
    }
    let thread = Ptr::<()>::new(e.mem.u32(LOADING_THREAD));
    if e.mem.u8(thread.byte_add(B_FLAG_SUSPEND).addr()) != 0 {
        return;
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6560,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(
            e,
            crate::word_as(thread),
            crate::word_as(1u32)
        )
    );
    let thread = Ptr::<()>::new(e.mem.u32(LOADING_THREAD));
    e.mem.set_u8(thread.byte_add(B_FLAG_SUSPEND).addr(), 1);
    let thread = e.mem.u32(LOADING_THREAD);
    e.call(0x0044_24e0, &args![thread + MAIN_SEMAPHORE]);
}

// Typed from 0078d020
pub fn loading_menu_resume_background_thread(e: &mut Engine) {
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    const LOADING_THREAD: u32 = 0x011d_a0c4;
    if (e.mem.u32(MENU_INSTANCE) != 0) && (e.mem.u32(LOADING_THREAD) != 0) {
        let thread = Ptr::<()>::new(e.mem.u32(LOADING_THREAD));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_d570,
            crate::interface::methods::loadingmenu_update_semaphore_release(
                e,
                crate::word_as(thread)
            )
        );
    }
}

// Typed from 0078d050
pub fn loadingmenu_initialize_globals(e: &mut Engine) {
    const LOADING_THREAD: u32 = 0x011d_a0c4;
    const B_EXIT: u32 = 0x4a;
    if e.mem.u32(LOADING_THREAD) != 0 {
        let thread = Ptr::<()>::new(e.mem.u32(LOADING_THREAD));
        e.mem.set_u8(thread.byte_add(B_EXIT).addr(), 1);
        let thread = Ptr::<()>::new(e.mem.u32(LOADING_THREAD));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_d570,
            crate::interface::methods::loadingmenu_update_semaphore_release(
                e,
                crate::word_as(thread)
            )
        );
    }
}

// Typed from 0078d1f0
pub fn loadingmenu_test_redraw_lock(e: &mut Engine) -> bool {
    const REDRAW_LOCK: u32 = 0x011f_4480;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d200,
        crate::interface::methods::loadingmenu_test_current_thread_id(
            e,
            crate::word_as(Ptr::<()>::new(REDRAW_LOCK))
        )
    )
}

// Typed from 0078d280
pub fn loading_menu_setup_for_main_menu(e: &mut Engine, create: u8) {
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    if e.mem.u32(MENU_INSTANCE) == 0 {
        if create != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_8cc0,
                crate::interface::menu_navigation::loading_menu_create(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(0u8),
                    crate::word_as(0u8)
                )
            );
        }
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_cfc0,
            crate::interface::operations::loading_menu_suspend_background_thread(e)
        );
    }
    let menu = e.mem.u32(MENU_INSTANCE);
    if menu != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_cbd0,
            crate::interface::loading_menu::loading_menu_hide_all_but(
                e,
                crate::word_as(Ptr::<()>::new(menu)),
                crate::word_as(0i32),
                crate::word_as(0u8)
            )
        );
    }
}

// Typed from 0078d2d0
pub fn loadingmenu_read_global(e: &mut Engine) {
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    let menu = e.mem.u32(MENU_INSTANCE);
    if menu != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_cbd0,
            crate::interface::loading_menu::loading_menu_hide_all_but(
                e,
                crate::word_as(Ptr::<()>::new(menu)),
                crate::word_as(0i32),
                crate::word_as(0u8)
            )
        );
    }
}

// Typed from 0078d2f0
pub fn loading_menu_thread_loading_menu_thread(e: &mut Engine, this: Ptr) -> Ptr {
    const THREAD_VTABLE: u32 = 0x0107_40ac;
    const BACKGROUND_SEMAPHORE: u32 = 0x30;
    const MAIN_SEMAPHORE: u32 = 0x3c;
    const B_FLAG_SUSPEND: u32 = 0x48;
    const B_FLAG_SUSPENDED: u32 = 0x49;
    const B_EXIT: u32 = 0x4a;
    const THREAD_NAME: u32 = 0x0107_409c;
    const THREAD_STACK_SIZE: u32 = 0x4000;
    const ARGUMENT: u32 = 5;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6360,
        crate::bs_core::bsthread_xenon::bs_thread_bs_thread(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), THREAD_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d3b0,
        crate::interface::lifecycle::loadingmenu_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + BACKGROUND_SEMAPHORE))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d3b0,
        crate::interface::lifecycle::loadingmenu_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MAIN_SEMAPHORE))
        )
    );
    e.mem.set_u8(this.byte_add(B_FLAG_SUSPEND).addr(), 0);
    e.mem.set_u8(this.byte_add(B_FLAG_SUSPENDED).addr(), 0);
    e.mem.set_u8(this.byte_add(B_EXIT).addr(), 0);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6540,
        crate::bs_core::bsthread_xenon::bs_thread_set_name(
            e,
            crate::word_as(this),
            crate::word_as(THREAD_NAME)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6430,
        crate::bs_core::bsthread_xenon::bs_thread_initialize(
            e,
            crate::word_as(this),
            crate::word_as(THREAD_STACK_SIZE),
            crate::word_as(THREAD_NAME),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6550,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_processor(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6560,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(
            e,
            crate::word_as(this),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 0078d670
pub fn loadingmenu_initialize_globals_2(e: &mut Engine) {
    const PLAYER_OWNER: u32 = 0x011d_ea3c;
    const TIP_TEXT_OWNER: u32 = 0x011d_a168;
    const TIP_SCALE: u32 = 0x011d_a16c;
    const MASK: u32 = 0xffff;
    const TIP_VALUE: u32 = 0x011d_a170;
    let owner = e.mem.u32(PLAYER_OWNER);
    let process = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_2b30,
        crate::ai::player_character_p2::fn_00952b30(e, crate::word_as(owner))
    );
    e.mem.set_u32(TIP_TEXT_OWNER, process);
    let progress = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d5a0,
        crate::interface::lanes::loading_menu_get_player_level_progress(e)
    );
    e.mem.set_f32(TIP_SCALE, progress);
    let owner = e.mem.u32(PLAYER_OWNER);
    let level = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(owner))
    ) & MASK;
    e.mem.set_u32(TIP_VALUE, level);
}

// Typed from 007915e0
pub fn lovetestermenu_create(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x23;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_15f0,
        crate::interface::lovetestermenu::love_tester_menu_create(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00795c60
pub fn love_tester_menu_next_page(e: &mut Engine) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_54: u32 = 0x54;
    let instance = e.mem.u32(MENU_INSTANCE);
    if (instance == 0) || (e.mem.u8(instance + FIELD_54) == 0) {
        return;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_49f0,
        crate::interface::lovetestermenu::love_tester_menu_turn_page(
            e,
            crate::word_as(Ptr::<()>::new(instance)),
            crate::word_as(true)
        )
    );
    let instance = e.mem.u32(MENU_INSTANCE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_5e20,
        crate::interface::lovetestermenu::love_tester_menu_refresh_page(
            e,
            crate::word_as(Ptr::<()>::new(instance))
        )
    );
}

// Typed from 00795ca0
pub fn love_tester_menu_previous_page(e: &mut Engine, _unused_0: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_54: u32 = 0x54;
    let instance = e.mem.u32(MENU_INSTANCE);
    if (instance == 0) || (e.mem.u8(instance + FIELD_54) == 0) {
        return;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_49f0,
        crate::interface::lovetestermenu::love_tester_menu_turn_page(
            e,
            crate::word_as(Ptr::<()>::new(instance)),
            crate::word_as(false)
        )
    );
    let instance = e.mem.u32(MENU_INSTANCE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_5e20,
        crate::interface::lovetestermenu::love_tester_menu_refresh_page(
            e,
            crate::word_as(Ptr::<()>::new(instance))
        )
    );
}

// Typed from 007a30a0
pub fn list_box_get_tile_at(e: &mut Engine, this: Ptr, index: u32, by_position: u8) -> Ptr {
    let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_6fa0,
        crate::interface::menu_selection::list_box_get_at(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(by_position)
        )
    ; words this, index, by_position))
    .ptr::<()>();
    if item.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(e.mem.u32(item.addr()))
    }
}

// Typed from 007aa6b0
pub fn message_menu_disable_message_menu(e: &mut Engine, disable: u8) {
    const DISABLE_MESSAGE_MENU: u32 = 0x011d_a4ec;
    const MESSAGE_MENU: u32 = 0x011d_a4f0;
    const SETTING: u32 = 0x011c_3ea4;
    const ARGUMENT: u32 = 7;
    e.mem.set_u8(DISABLE_MESSAGE_MENU, disable);
    if (e.mem.u32(MESSAGE_MENU) != 0) && (e.mem.u8(DISABLE_MESSAGE_MENU) != 0) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_8df0,
            crate::interface::components::message_menu_close(e)
        );
    }
    if ((e.mem.u32(MESSAGE_MENU) == 0) && (e.mem.u8(DISABLE_MESSAGE_MENU) == 0))
        && (!engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_92a0,
            crate::interface::components::messagemenu_read_global_entry_list(e)
        ))
        .ptr::<()>()
        .is_null())
    {
        let setting = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING))
        );
        if e.mem.i32(setting) > 1 {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, crate::word_as(ARGUMENT), 0u32, 0u32, 0u32, 1u32); words ARGUMENT, 0u32, 0u32, 0u32, 1u32; unused 0u32);
        } else {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_8ba0,
                crate::interface::messagemenu::message_menu_create(e)
            );
        }
    }
}

// Typed from 007aaf20
pub fn message_menu_set_pause_menu_mode(e: &mut Engine, pause: u8) {
    const ENTRY_LIST: u32 = 0x011d_a53c;
    const START_INDEX: u32 = 0x011d_a4f4;
    const DISABLE_MESSAGE_MENU: u32 = 0x011d_a4ec;
    const SAVED_DISABLE_FLAG: u32 = 0x011d_a594;
    if pause != 0 {
        let size = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, ENTRY_LIST)
        );
        e.mem.set_u32(START_INDEX, size);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_8df0,
            crate::interface::components::message_menu_close(e)
        );
        let flag = e.mem.u8(DISABLE_MESSAGE_MENU);
        e.mem.set_u8(SAVED_DISABLE_FLAG, flag);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_a6b0, crate::interface::operations::message_menu_disable_message_menu(e, crate::word_as(0u8)); words 0u8);
    } else {
        e.mem.set_u32(START_INDEX, 0u32);
        let saved = e.mem.u8(SAVED_DISABLE_FLAG);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_a6b0, crate::interface::operations::message_menu_disable_message_menu(e, crate::word_as(saved)); words saved);
    }
}

// Typed from 007aaf80
pub fn messagemenu_query_c_string_length(
    e: &mut Engine,
    this: u32,
    pos: u32,
    count: u32,
    text: u32,
) -> u32 {
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_b0a0,
        crate::interface::components::messagemenu_query_std_string_inside(
            e,
            crate::word_as(this),
            crate::word_as(pos),
            crate::word_as(count),
            crate::word_as(text),
            crate::word_as(length)
        )
    )
}

// Typed from 007ad940
pub fn racesexmenu_test_get_sex(e: &mut Engine, option: u32) -> bool {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const FIELD_D8: u32 = 0xd8;
    const LIMIT: u32 = 0x15;
    const LIMIT_2: u32 = 0x16;
    if option == 0 {
        return false;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    if (me == 0) || (e.mem.u32(me + FIELD_D8) == 0) {
        return false;
    }
    let player_base = e.mem.u32(me + FIELD_D8);
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
    ))
    .u32()
        == 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, option)
        )) == LIMIT)
    {
        return true;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let player_base = e.mem.u32(me + FIELD_D8);
    (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
    ))
    .u32()
        == 1)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, option)
        )) == LIMIT_2)
}

// Typed from 007af610
pub fn race_sex_menu_make_preset_head_list(e: &mut Engine, this: Ptr) {
    const FIELD_DC: u32 = 0xdc;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(base + FIELD_DC), 0u8); words base + FIELD_DC, 0u32);
    let player_base = e.mem.u32(base + FIELD_D8);
    let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
    ))
    .u32();
    let race = e
        .call(0x004a_c110, &args![e.mem.u32(base + FIELD_D8)])
        .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_3280,
        crate::forms::component_queries::bs_simple_array_update_get_form_type(
            e,
            crate::word_as(race),
            crate::word_as(sex),
            crate::word_as(base + FIELD_DC)
        )
    );
    let list = e.mem.u32(base + FIELD_30);
    let option = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_4210,
        crate::interface::control::racesexmenu_update_list_advance_2(
            e,
            crate::word_as(list),
            crate::word_as(ARGUMENT)
        )
    );
    if engine_core::typed_call!(crate::scene::FAMILY, 0x0076_b610, crate::scene::helpers::word_8_is_zero(e, crate::word_as(base + FIELD_DC)); registers base + FIELD_DC).u8() != 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3970, crate::interface::methods::menu_option_set_enabled(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(0u8)); words Ptr::<()>::new(option), 0u8);
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3970, crate::interface::methods::menu_option_set_enabled(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(1u8)); words Ptr::<()>::new(option), 1u8);
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, base + FIELD_DC)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3890, crate::interface::operations::menu_option_set_range(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(1i32), crate::word_as(i32::from_ne_bytes(count.to_ne_bytes()))));
    }
}

// Typed from 007b3890
pub fn menu_option_set_range(e: &mut Engine, this: Ptr, min: i32, max: i32) {
    const ARGUMENT: u32 = 0x1006;
    const ARGUMENT_2: u32 = 0x1007;
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT),
            crate::word_as(min)
        )
    );
    let tile = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT_2),
            crate::word_as(max)
        )
    );
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3740,
        crate::interface::control::menu_option_get_value(e, crate::word_as(this))
    ) < min
    {
        engine_core::abi::RetVal::into_ret(
            engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, crate::word_as(this), crate::word_as(min)); words this, min),
        );
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3740,
        crate::interface::control::menu_option_get_value(e, crate::word_as(this))
    ) > max
    {
        engine_core::abi::RetVal::into_ret(
            engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, crate::word_as(this), crate::word_as(max)); words this, max),
        );
    }
}

// Typed from 007b3b80
pub fn racesexmenu_query_list_item_template(
    e: &mut Engine,
    this: Ptr,
    caption: u32,
    id: u32,
) -> Ptr {
    const LIST_ITEM_TEMPLATE: u32 = 0x0107_5b10;
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_4650,
        super::option_list::add_option(e, this, caption, LIST_ITEM_TEMPLATE, id, 0)
    )
}

// Typed from 007c01b0
pub fn sleep_wait_menu_close(e: &mut Engine) {
    const OPEN_MENU: u32 = 0x011d_a920;
    const OBJECT: u32 = 0x011d_df38;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const SLEEPING_IN_BED: u32 = 0x45;
    const FADER_MANAGER: u32 = 0x011d_8804;
    const ARGUMENT: u32 = 0x1772;
    if e.mem.u32(OPEN_MENU) == 0 {
        return;
    }
    let object = e.mem.u32(OBJECT);
    if !engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_5d10,
            crate::ai::process_lists::processlists_update_3d_after_resting(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
    }
    if (e.mem.u8(e.mem.u32(OPEN_MENU) + SLEEPING_IN_BED)) != 0 {
        let faders = e.mem.u32(FADER_MANAGER);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_10e0,
            crate::interface::faders::remove(e, engine_core::Ptr::new(faders), 0, false)
        );
    }
    let menu = e.mem.u32(OPEN_MENU);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, menu)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT),
            crate::word_as(1u32)
        )
    );
    let menu = e.mem.u32(OPEN_MENU);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

// Typed from 007c5fb0
pub fn special_book_menu_create(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x23;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_5fc0,
        crate::interface::lanes::special_book_menu_create_ov2(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 007d04d0
pub fn startmenu_read_global(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const ARGUMENT: u32 = 0x0001_0000;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_3: u32 = 0xfa9;
    const RECORD: u32 = 0x8000_0000;
    const ARGUMENT_4: u32 = 9;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 1u8); words menu, ARGUMENT, 1u32);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(ARGUMENT_2), false, crate::word_as(ARGUMENT_3), crate::word_as(minus_one)); words menu, ARGUMENT_2, 0u32, ARGUMENT_3, minus_one);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), 0u32, false, crate::word_as(RECORD), crate::word_as(minus_one)); words menu, 0u32, 0u32, RECORD, minus_one);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(ARGUMENT_4), false, crate::word_as(ARGUMENT_3), crate::word_as(minus_one)); words menu, ARGUMENT_4, 0u32, ARGUMENT_3, minus_one);
}

// Typed from 007d0680
pub fn startmenu_read_global_2(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_64: u32 = 0x64;
    const TRAIT_USER_0: u32 = 0x1004;
    const ARGUMENT: u32 = 8;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    let tile = e.mem.u32(menu.addr() + FIELD_64);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_USER_0),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 0u8); words menu, ARGUMENT, 0u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_3b60,
        crate::interface::framed::start_menu_prep_save_load(e, crate::word_as(menu))
    );
}

// Typed from 007d06c0
pub fn startmenu_read_global_3(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_64: u32 = 0x64;
    const TRAIT_USER_0: u32 = 0x1004;
    const ARGUMENT: u32 = 8;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    let tile = e.mem.u32(menu.addr() + FIELD_64);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_USER_0),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 1u8); words menu, ARGUMENT, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_3b60,
        crate::interface::framed::start_menu_prep_save_load(e, crate::word_as(menu))
    );
}

// Typed from 007d0700
pub fn start_menu_choose_settings(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_B4: u32 = 0xb4;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const RECORD: u32 = 0x8000_0000;
    const ARGUMENT: u32 = 5;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    let options = menu.byte_add(FIELD_B4);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_74f0, crate::interface::menu_lists::option_set_enabled(e, options, 1u8); words options, 1u32);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), 1u32, true, crate::word_as(RECORD), crate::word_as(minus_one)); words menu, 1u32, 1u32, RECORD, minus_one);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let options = menu.byte_add(FIELD_B4);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_7b50, crate::interface::menu_lists::option_deselect_all(e, options, 1u8); words options, 1u32);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(ARGUMENT), true, crate::word_as(RECORD), crate::word_as(minus_one)); words menu, ARGUMENT, 1u32, RECORD, minus_one);
}

// Typed from 007d12d0
pub fn startmenu_invoke_in_order(e: &mut Engine, this: Ptr, value: u32) {
    let old = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_1340,
        crate::interface::fields::startmenu_read_u32_at_7c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_1320,
        crate::interface::fields::startmenu_write_u32_at_7c0(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    if (old
        != engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_1340,
            crate::interface::fields::startmenu_read_u32_at_7c0(e, crate::word_as(this))
        ))
        && engine_core::typed_call!(crate::interface::FAMILY, 0x007d_1360, crate::interface::inventory_dialog::object_value_enabled(e, crate::word_as(this)); registers this).bool()
    {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0093_e770, crate::ai::operations::playercharacter_update_game_timer(e, crate::word_as(this), crate::word_as(old), true); words this, old, 1u32);
    }
}

// Typed from 007d3a30
pub fn startmenu_read_global_4(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const I_REMAP_DEVICE: u32 = 0x1c8;
    const MAIN_OBJECT: u32 = 0x011d_ea0c;
    const ARGUMENT: u32 = 2;
    const FIELD_114: u32 = 0x114;
    const ARGUMENT_2: u32 = 0x007c_fe40;
    const RECORD: u32 = 0x7fff_ffff;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    let result = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3fa0,
            crate::interface::interface_cpp::interface_get_message_menu_result(e)
        )
        .to_ne_bytes(),
    );
    if result != 1 {
        return;
    }
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let device = e.mem.u32(menu.byte_add(I_REMAP_DEVICE).addr());
    let main = e.mem.u32(MAIN_OBJECT);
    let target = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(main))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_4b70,
        crate::dispatch::unplaced_b_g2::controls_reset_bindings(
            e,
            crate::word_as(target),
            crate::word_as(device)
        )
    );
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 1u8); words menu, ARGUMENT, 1u32);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(menu.byte_add(FIELD_114)),
            crate::word_as(ARGUMENT_2),
            crate::word_as(0u32),
            crate::word_as(RECORD)
        )
    );
}

// Typed from 007d4950
pub fn startmenu_invoke(
    e: &mut Engine,
    this: Ptr,
    dialog_mode: u32,
    x_value: u32,
    y_value: u32,
    layout: u8,
) {
    const VALUE: u32 = 0xa8;
    const VALUE_2: u32 = 0x55;
    const MASK: u8 = 2;
    let spacing = if (layout & 1) != 0 { VALUE } else { VALUE_2 };
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_49a0,
        crate::interface::menu_navigation::startmenu_invoke_option_list_set_enabled(
            e,
            crate::word_as(this),
            crate::word_as(dialog_mode),
            crate::word_as(x_value),
            crate::word_as(y_value),
            crate::word_as(spacing),
            crate::word_as((layout & MASK) != 0)
        )
    );
}

// Typed from 007d6f80
pub fn list_box_option_ptr_destruct(e: &mut Engine, this: Ptr) {
    const OPTION_LIST_BOX_VTABLE: u32 = 0x0107_706c;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), OPTION_LIST_BOX_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7290,
        crate::interface::menu_lists::option_remove_all(e, this)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(FIELD_4)))
    );
}

// Typed from 007d7a80
pub fn startmenu_test(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9000,
        crate::interface::menu_lists::select_option(e, this, tile, 0u32)
    )
}

// Typed from 007d7d30
pub fn list_box_file_entry_destruct(e: &mut Engine, this: Ptr) {
    const FILE_ENTRY_LIST_BOX_VTABLE: u32 = 0x0107_7094;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), FILE_ENTRY_LIST_BOX_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_81f0,
        crate::interface::menu_lists::file_entry_remove_all(e, this)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(FIELD_4)))
    );
}

// Typed from 007d8420
pub fn list_box_file_entry_sort(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            this.byte_add(FIELD_4),
            argument
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9590,
        crate::interface::menu_lists::file_entry_synchronize(e, crate::word_as(this))
    );
}

// Typed from 007d8d60
pub fn list_box_file_entry_set_selection(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9660,
        crate::interface::menu_lists::select_file_entry(e, this, tile, 0u32)
    )
}

// Typed from 007d8d80
pub fn startmenu_test_2(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9660,
        crate::interface::menu_lists::select_file_entry(e, this, tile, 1u32)
    )
}

// Typed from 007d8e20
pub fn startmenu_update_array_buffer_release(e: &mut Engine, this: Ptr, free_buffer: u8) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    if buffer == 0 {
        return;
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9e80,
        crate::interface::framed::startmenu_invoke_array_element_destroy(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    if free_buffer != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
        e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    }
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
}

// Typed from 007d8fe0
pub fn startmenu_test_3(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9000,
        crate::interface::menu_lists::select_option(e, this, tile, 1u32)
    )
}

// Typed from 007e65b0
pub fn initialize_globals(e: &mut Engine) {
    const TEXT_EDIT_MENU: u32 = 0x011d_aec4;
    const TRAIT_0X1772: u32 = 0x1772;
    if (Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU))).is_null() {
        return;
    }
    let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0X1772),
            crate::word_as(1i32)
        )
    );
    let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
    );
    e.mem.set_u32(TEXT_EDIT_MENU, 0u32);
}

// Typed from 007e65f0
pub fn invoke_editor_is_active(e: &mut Engine, this: Ptr) {
    const EDITOR: u32 = 0x34;
    let editor = this.addr() + EDITOR;
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_6ae0,
        crate::interface::records::get_text_entry_active(e, crate::word_as(editor))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7050,
            crate::interface::methods::interfacemanager_update_fade_clock_read(
                e,
                crate::word_as(editor)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_6700,
            crate::interface::menu_navigation::invoke_editor_display_text(e, crate::word_as(this))
        );
    }
}

// Typed from 007e6620
pub fn test_is_trait_true(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const LIMIT: u32 = 0x8000_0008;
    const ARGUMENT: u32 = 0x2c;
    const TRAIT_TARGET: u32 = 0xfaf;
    const SLOT: u32 = 0xc;
    const EDITOR: u32 = 0x34;
    if key == LIMIT {
        let button = e.mem.u32(this.addr() + ARGUMENT);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(button), crate::word_as(TRAIT_TARGET))
        ) {
            let button = e.mem.u32(this.addr() + ARGUMENT);
            e.vcall(this.addr(), SLOT, &args![1u32, button]);
            true
        } else {
            false
        }
    } else {
        let editor = this.addr() + EDITOR;
        if (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_6ae0,
            crate::interface::records::get_text_entry_active(e, crate::word_as(editor))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_6b00,
                crate::interface::interface_manager::fn_00716b00(
                    e,
                    crate::word_as(editor),
                    crate::word_as(key)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_6700,
                crate::interface::menu_navigation::invoke_editor_display_text(
                    e,
                    crate::word_as(this)
                )
            );
            true
        } else {
            false
        }
    }
}

// Typed from 007e7630
pub fn trait_menu_reset_perks_func(e: &mut Engine, tile: u32) {
    const USER_TRAIT: u32 = 0x011d_af5c;
    const TRAIT_MENU_ME: u32 = 0x011d_af74;
    let which = e.mem.u32(USER_TRAIT);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(which))
    ) {
        return;
    }
    let which = e.mem.u32(USER_TRAIT);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(which),
            crate::word_as(0u32)
        )
    );
    let me = e.mem.u32(TRAIT_MENU_ME);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_7850,
        crate::interface::traitmenu::trait_menu_apply_perk_effects(
            e,
            crate::word_as(Ptr::<()>::new(me)),
            crate::word_as(tile)
        )
    );
}

// Typed from 007e82b0
pub fn trait_select_menu_do_wheel_move(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const SCROLL_UP_STEP: u32 = 0x0101_81bc;
    const SCROLL_DOWN_STEP: u32 = 0x0105_0e24;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    if engine_core::typed_call!(
        super::FAMILY,
        0x0070_ec70,
        super::unplaced_a_012::truncated_float_at_44(e, Ptr::new(manager))
    ) < 0
    {
        let step = engine_core::x87::x87_quiet_bits(e.mem.u32(SCROLL_UP_STEP));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_8310,
            crate::interface::menu_navigation::trait_select_menu_scroll_form(
                e,
                crate::word_as(this),
                crate::word_as(f32::from_bits(step))
            )
        );
    }
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    if engine_core::typed_call!(
        super::FAMILY,
        0x0070_ec70,
        super::unplaced_a_012::truncated_float_at_44(e, Ptr::new(manager))
    ) > 0
    {
        let step = engine_core::x87::x87_quiet_bits(e.mem.u32(SCROLL_DOWN_STEP));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_8310,
            crate::interface::menu_navigation::trait_select_menu_scroll_form(
                e,
                crate::word_as(this),
                crate::word_as(f32::from_bits(step))
            )
        );
    }
}

// Typed from 007e8860
pub fn traitselectmenu_invoke_uncheck(e: &mut Engine, this: Ptr, index: i32) {
    const CHECKED: u32 = 0x7c;
    if (e.mem.i32(this.addr() + CHECKED)) == index {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007e_8840,
            crate::dispatch::forward::forward_set_box_as_checked(e, crate::word_as(this))
        );
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007e_86c0, crate::interface::streams::trait_select_menu_set_box_as_checked(e, crate::word_as(this), crate::word_as(index), crate::word_as(0u8)); words this, index, 0u8);
    }
}

// Typed from 007e8e20
pub fn tutorialmenu_invoke_i_current_page(e: &mut Engine, this: Ptr) {
    const I_CURRENT_PAGE: u32 = 0x48;
    let page = e
        .mem
        .u32(this.byte_add(I_CURRENT_PAGE).addr())
        .wrapping_add(1);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_8ed0,
        crate::interface::lanes::tutorial_menu_set_page(
            e,
            crate::word_as(this),
            crate::word_as(page)
        )
    );
}

// Typed from 007e8e40
pub fn tutorialmenu_invoke_i_current_page_2(e: &mut Engine, this: Ptr) {
    const I_CURRENT_PAGE: u32 = 0x48;
    let page = e
        .mem
        .u32(this.byte_add(I_CURRENT_PAGE).addr())
        .wrapping_sub(1);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_8ed0,
        crate::interface::lanes::tutorial_menu_set_page(
            e,
            crate::word_as(this),
            crate::word_as(page)
        )
    );
}

// Typed from 007e8e80
pub fn tutorial_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_1: u32,
) -> bool {
    const SLOT: u32 = 0x34;
    const LIMIT: i32 = 0xa;
    const ARGUMENT: i32 = 0xa;
    let class = e.vcall(this.addr(), SLOT, &args![]).u32();
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) != 0)
        && (button == LIMIT)
    {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7de0,
            crate::interface::operations::interface_manager_clear_menu_button(
                e,
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_8d60,
            crate::interface::components::tutorial_menu_close(e)
        );
        true
    } else {
        false
    }
}

// Typed from 007ef710
pub fn vats_menu_do_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const LIMIT: u32 = 0x42;
    const LIMIT_2: u32 = 0x62;
    const VATS: u32 = 0x011f_2250;
    const LIMIT_3: u32 = 2;
    const FIELD_F8: u32 = 0xf8;
    if (key != LIMIT) && (key != LIMIT_2) {
        return false;
    }
    if ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, VATS)
    )) == LIMIT_3)
        && ((e.mem.u8(this.addr() + FIELD_F8)) != 0)
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_fa10,
            crate::interface::vatsmenu::vats_menu_update_queued_action_list(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u8),
                crate::word_as(0u8)
            )
        );
    }
    true
}

// Typed from 007f3bd0
pub fn vatsmenu_set_vats_menu(e: &mut Engine, flag: u8) {
    const VATS_MENU: u32 = 0x011d_b0d4;
    const FIELD_F8: u32 = 0xf8;
    let menu = e.mem.u32(VATS_MENU);
    if menu != 0 {
        e.mem.set_u8(menu + FIELD_F8, flag);
    }
}

// Typed from 007f5280
pub fn vatsmenu_read_global_vats_menu(e: &mut Engine) -> u32 {
    const VATS_MENU: u32 = 0x011d_b0d4;
    const FIELD_118: u32 = 0x118;
    const FIELD_11C: u32 = 0x11c;
    let menu = e.mem.u32(VATS_MENU);
    if (menu != 0) && (e.mem.u8(menu + FIELD_118) != 0) {
        menu + FIELD_11C
    } else {
        0
    }
}

// Typed from 007f7790
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_50: u32 = 0x50;
    const SLOT: u32 = 0;
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    let owned = e.mem.u32(this.addr() + FIELD_50);
    if owned != 0 {
        e.vcall(owned, SLOT, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007f_7770,
        crate::dispatch::forward::forward_15(e, crate::word_as(this.byte_add(FIELD_4)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this))
    );
}

// Typed from 007fa8d0
pub fn fo_rendered_menu_invoke_set_app_culled(e: &mut Engine, this: Ptr, hide: u8) {
    const FIELD_4: u32 = 4;
    if ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_4))
    )) == 0)
        || (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_a970,
            crate::interface::methods::address_of_offset(e, crate::word_as(this))
        ) == 0)
    {
        return;
    }
    let culled = u32::from(hide != 0);
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_4))
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(culled)); words object, culled);
    let object = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_a970,
        crate::interface::methods::address_of_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(culled)); words object, culled);
}

// Typed from 007fb0b0
pub fn forenderedmenu_clear(e: &mut Engine, this: Ptr) {
    const B_MENU_RENDERING: u32 = 0xb9;
    const B_BURST_ACTIVE: u32 = 0x4d;
    const B_VERT_HOLD_ACTIVE: u32 = 0x60;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    e.mem.set_u8(this.byte_add(B_MENU_RENDERING).addr(), 0);
    e.mem.set_u8(this.byte_add(B_BURST_ACTIVE).addr(), 0);
    e.mem.set_u8(this.byte_add(B_VERT_HOLD_ACTIVE).addr(), 0);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
    )) != 0
    {
        let light = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(light), 1u8); words light, 1u32);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_ae70,
        crate::interface::methods::fo_rendered_menu_set_screen_texture(
            e,
            crate::word_as(this),
            0u32
        )
    );
}

// Typed from 007fd640
pub fn ni_pointer_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_90: u32 = 0x90;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_90)
    )
}

// Typed from 007ffd50
pub fn forenderedterminal_invoke_menu_object(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0;
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_fe40,
        super::rendered::play_shutdown_sound(e)
    );
    let object = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
    );
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4f60,
        crate::ai::fields::write_u32_at_18(e, crate::word_as(this), 0u32)
    );
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_81d0,
        crate::interface::framed::interface_manager_enter_rendered_menu(
            e,
            crate::word_as(manager),
            0u32
        )
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_00b0, animatingtext_test(Ptr) -> bool),
        entry!(0x0070_00d0, animatingtext_test_argument(Ptr) -> bool),
        entry!(0x0070_a0b0, interfacemanager_destruct()),
        entry!(0x0070_acb0, interfacemanager_initialize_globals()),
        entry!(0x0071_3c70, interfacemanager_update_get_setting_value(Ptr)),
        entry!(
            0x0071_3f00,
            interfacemanager_update_get_frame_scene_node(Ptr)
        ),
        entry!(0x0071_4900, interfacemanager_read_global() -> u32),
        entry!(0x0071_4960, interfacemanager_query_worker_object(u32) -> u32),
        entry!(0x0071_7990, interface_manager_is_current_rendered_menu_topmost() -> bool),
        entry!(0x0071_7de0, interface_manager_clear_menu_button(i32)),
        entry!(0x0071_8930, interfacemanager_invoke_object(Ptr, u8)),
        entry!(0x0071_8b60, system_color_manager_get_instance() -> Ptr),
        entry!(0x0071_8bf0, system_color_manager_destruct()),
        entry!(0x0071_8c90, system_color_manager_new(Ptr) -> Ptr),
        entry!(0x0071_9060, system_color_manager_get_color(Ptr, u32, Ptr) -> bool),
        entry!(0x0071_90a0, interfacemanager_query_slot(Ptr, u32) -> u32),
        entry!(0x0071_90e0, system_color_manager_set_color(Ptr, u32, Ptr) -> bool),
        entry!(0x0071_9120, interfacemanager_test_slot(Ptr, u32, u32) -> bool),
        entry!(0x0071_9250, interfacemanager_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0071_92c0, interfacemanager_destruct_2(Ptr)),
        entry!(0x0071_92e0, interfacemanager_construct_2(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0071_9390, interfacemanager_destruct_3(Ptr)),
        entry!(
            0x0071_9740,
            interfacemanager_invoke_set_renderer_flag(Ptr, u8)
        ),
        entry!(0x0072_6f50, recipe_menu_destruct(Ptr)),
        entry!(0x0072_7430, recipe_menu_close()),
        entry!(0x0072_8a30, recipemenu_update_recipe_menu(u8)),
        entry!(0x0072_ba50, recipemenu_query_slot(Ptr) -> u32),
        entry!(0x0073_ad00, book_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0073_b6b0, book_menu_do_key(Ptr, i32) -> bool),
        entry!(0x0075_42d0, char_gen_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x0075_4930, chargenmenu_invoke_argument_3(Ptr, u32)),
        entry!(0x0075_8350, computersmenu_get_bool(Ptr) -> bool),
        entry!(0x0075_8a80, computers_menu_display_previous_terminal(Ptr)),
        entry!(0x0075_96d0, computers_menu_animating_text_manager_get_instance() -> u32),
        entry!(0x0075_9780, computersmenu_initialize_globals()),
        entry!(0x0075_97f0, animating_text_manager_destruct(Ptr)),
        entry!(0x0075_9f20, animating_text_reset_buffer(Ptr, u32) -> Ptr),
        entry!(0x0075_9f90, computersmenu_construct(Ptr) -> Ptr),
        entry!(0x0075_a060, computersmenu_destruct(Ptr)),
        entry!(0x0075_a5e0, list_box_terminal_menu_item_sort(Ptr, u32)),
        entry!(0x0075_c250, container_menu_do_key(Ptr, i32) -> bool),
        entry!(0x0075_f200, credits_menu_destructor(Ptr)),
        entry!(0x0075_f600, creditsmenu_read_global()),
        entry!(0x0076_1410, creditsmenu_read_global_2()),
        entry!(0x0076_1470, creditsmenu_construct(Ptr) -> Ptr),
        entry!(0x0076_15d0, creditsmenu_update_array_free_buffer(Ptr, u8)),
        entry!(0x0076_1960, dialog_menu_destruct(Ptr)),
        entry!(0x0076_24d0, dialogmenu_read_global() -> u32),
        entry!(0x0076_3ff0, dialog_menu_service_start()),
        entry!(0x0076_43c0, dialogmenu_destruct(Ptr)),
        entry!(0x0076_4900, list_box_int_sort(Ptr, u32)),
        entry!(0x0076_4a00, list_box_int_highlight(Ptr, u32) -> bool),
        entry!(0x0076_5810, hackingmenu_destruct(Ptr)),
        entry!(0x0076_6aa0, hacking_menu_close()),
        entry!(0x0076_7b80, hacking_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x0076_a510, hackingmenu_invoke_game_time(Ptr)),
        entry!(0x0076_b090, hacking_menu_grid_grid(Ptr, Ptr) -> Ptr),
        entry!(0x0076_b200, hackingmenu_grid_row(Ptr, Ptr) -> Ptr),
        entry!(0x0077_8b10, hud_main_menu_refresh_info_for_ref()),
        entry!(0x0077_8b40, hudmainmenu_clear(Ptr) -> bool),
        entry!(0x0077_da30, hud_main_menu_clear_xp_meter_finished_moving()),
        entry!(0x0078_1620, inventory_menu_do_leave(Ptr, i32, u32)),
        entry!(0x0078_2470, inventorymenu_invoke_interface_singleton(u8)),
        entry!(0x0078_24b0, inventorymenu_read_global_inventory_menu() -> u8),
        entry!(0x0078_4bf0, level_up_menu_destruct(Ptr)),
        entry!(0x0078_6550, levelupmenu_for_each(u32, u32)),
        entry!(0x0078_6c80, levelupmenu_destruct(Ptr)),
        entry!(0x0078_71c0, list_box_bgs_perk_sort(Ptr, u32)),
        entry!(0x0078_71f0, list_box_bgs_perk_highlight(Ptr, u32) -> bool),
        entry!(0x0078_7760, levelupmenu_invoke(Ptr, u32)),
        entry!(0x0078_7780, levelupmenu_invoke_argument_3(Ptr, u32)),
        entry!(0x0078_7c20, levelupmenu_test(Ptr, u32) -> bool),
        entry!(0x0078_a230, loadingmenu_invoke_tile_show_frame(Ptr)),
        entry!(0x0078_bb40, loadingmenu_invoke_p_current_load_screen(Ptr)),
        entry!(0x0078_cfc0, loading_menu_suspend_background_thread()),
        entry!(0x0078_d020, loading_menu_resume_background_thread()),
        entry!(0x0078_d050, loadingmenu_initialize_globals()),
        entry!(0x0078_d1f0, loadingmenu_test_redraw_lock() -> bool),
        entry!(0x0078_d280, loading_menu_setup_for_main_menu(u8)),
        entry!(0x0078_d2d0, loadingmenu_read_global()),
        entry!(0x0078_d2f0, loading_menu_thread_loading_menu_thread(Ptr) -> Ptr),
        entry!(0x0078_d670, loadingmenu_initialize_globals_2()),
        entry!(0x0079_15e0, lovetestermenu_create()),
        entry!(0x0079_5c60, love_tester_menu_next_page()),
        entry!(0x0079_5ca0, love_tester_menu_previous_page(u32)),
        entry!(0x007a_30a0, list_box_get_tile_at(Ptr, u32, u8) -> Ptr),
        entry!(0x007a_a6b0, message_menu_disable_message_menu(u8)),
        entry!(0x007a_af20, message_menu_set_pause_menu_mode(u8)),
        entry!(0x007a_af80, messagemenu_query_c_string_length(u32, u32, u32, u32) -> u32),
        entry!(0x007a_d940, racesexmenu_test_get_sex(u32) -> bool),
        entry!(0x007a_f610, race_sex_menu_make_preset_head_list(Ptr)),
        entry!(0x007b_3890, menu_option_set_range(Ptr, i32, i32)),
        entry!(0x007b_3b80, racesexmenu_query_list_item_template(Ptr, u32, u32) -> Ptr),
        entry!(0x007c_01b0, sleep_wait_menu_close()),
        entry!(0x007c_5fb0, special_book_menu_create()),
        entry!(0x007d_04d0, startmenu_read_global()),
        entry!(0x007d_0680, startmenu_read_global_2()),
        entry!(0x007d_06c0, startmenu_read_global_3()),
        entry!(0x007d_0700, start_menu_choose_settings()),
        entry!(0x007d_12d0, startmenu_invoke_in_order(Ptr, u32)),
        entry!(0x007d_3a30, startmenu_read_global_4()),
        entry!(0x007d_4950, startmenu_invoke(Ptr, u32, u32, u32, u8)),
        entry!(0x007d_6f80, list_box_option_ptr_destruct(Ptr)),
        entry!(0x007d_7a80, startmenu_test(Ptr, Ptr) -> bool),
        entry!(0x007d_7d30, list_box_file_entry_destruct(Ptr)),
        entry!(0x007d_8420, list_box_file_entry_sort(Ptr, u32)),
        entry!(0x007d_8d60, list_box_file_entry_set_selection(Ptr, Ptr) -> bool),
        entry!(0x007d_8d80, startmenu_test_2(Ptr, Ptr) -> bool),
        entry!(0x007d_8e20, startmenu_update_array_buffer_release(Ptr, u8)),
        entry!(0x007d_8fe0, startmenu_test_3(Ptr, Ptr) -> bool),
        entry!(0x007e_65b0, initialize_globals()),
        entry!(0x007e_65f0, invoke_editor_is_active(Ptr)),
        entry!(0x007e_6620, test_is_trait_true(Ptr, u32) -> bool),
        entry!(0x007e_7630, trait_menu_reset_perks_func(u32)),
        entry!(0x007e_82b0, trait_select_menu_do_wheel_move(Ptr, u32, u32)),
        entry!(0x007e_8860, traitselectmenu_invoke_uncheck(Ptr, i32)),
        entry!(0x007e_8e20, tutorialmenu_invoke_i_current_page(Ptr)),
        entry!(0x007e_8e40, tutorialmenu_invoke_i_current_page_2(Ptr)),
        entry!(0x007e_8e80, tutorial_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x007e_f710, vats_menu_do_key(Ptr, u32) -> bool),
        entry!(0x007f_3bd0, vatsmenu_set_vats_menu(u8)),
        entry!(0x007f_5280, vatsmenu_read_global_vats_menu() -> u32),
        entry!(0x007f_7790, destruct(Ptr)),
        entry!(0x007f_a8d0, fo_rendered_menu_invoke_set_app_culled(Ptr, u8)),
        entry!(0x007f_b0b0, forenderedmenu_clear(Ptr)),
        entry!(0x007f_d640, ni_pointer_get_offset(Ptr) -> u32),
        entry!(0x007f_fd50, forenderedterminal_invoke_menu_object(Ptr)),
    ]
}
