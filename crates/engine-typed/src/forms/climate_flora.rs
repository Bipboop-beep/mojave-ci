//! Climate defaults and harvestable plants.
use super::{
    components, fallout_shared, fields, leveled_list, lifecycle, methods, tesform, FAMILY,
};
use crate::{
    cell_refs, crt, dispatch, draw_f, extra_data, game_update, magic, save, scene, scripts,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0052_b0f0, default_climate(Ptr)),
        entry!(0x0050_89d0,flora_differs(Ptr,Ptr)->bool),
        entry!(0x0050_8a40,harvest(Ptr,u32,u32,u32,u32,u32)->bool),
    ]
}

// Typed from 0052b0f0
pub fn default_climate(e: &mut Engine, form: Ptr) {
    for (offset, name) in [(0x38, 0x0102_d7d8), (0x44, 0x0102_d7c4)] {
        typed_call!(
            FAMILY,
            0x0048_9100,
            lifecycle::tessoundfile_set_sound_file(e, form.byte_add(offset), Ptr::new(name))
        );
    }
    e.vcall(form.addr() + 0x18, 0x18, &args![0x0102_d7b4u32]);
    for (offset, value) in [
        (0x50, 0x24),
        (0x51, 0x2a),
        (0x52, 0x6c),
        (0x53, 0x72),
        (0x54, 0),
    ] {
        e.mem.set_u8(form.addr() + offset, value);
    }
    typed_call!(
        FAMILY,
        0x0052_b260,
        methods::tesclimate_set_offset(e, form, 1u8)
    );
    typed_call!(
        FAMILY,
        0x0052_b2c0,
        methods::tesclimate_set_offset_2(e, form, 1u8)
    );
    typed_call!(
        FAMILY,
        0x0052_ac50,
        fallout_shared::set_climate_flag_bits(e, form.addr(), 3u32)
    );
    let list = form.byte_add(0x30);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, list)
    );
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 12u32));
    let weather = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x0082_4340,
            lifecycle::weather_entry_construct(e, block)
        )
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), weather.addr());
        let found = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, 0x15eu32));
        let cast = typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, found, 0u32, 0x0118_3028u32, 0x0118_629cu32, 0u32)
        );
        e.mem.set_u32(weather.addr(), cast);
        e.mem.set_u32(weather.addr() + 4, 100);
        if e.mem.u32(weather.addr()) == 0 {
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, weather)
            );
            e.call(0x005b_5e40, &args![0x0102_d758u32]);
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        }
    });
}

// Typed from 005089d0
pub fn flora_differs(e: &mut Engine, form: Ptr, other: Ptr) -> bool {
    let flora = components::component_cast_flora(e, other);
    flora == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, form.addr(), flora + 12)
        ) != 0
}

fn attach_script(e: &mut Engine, list: u32, script: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_9ed0,
        extra_data::access::set_script(e, list, script)
    );
    let attached = typed_call!(
        extra_data::FAMILY,
        0x0041_8800,
        extra_data::access::script(e, list)
    );
    let value = typed_call!(
        scripts::FAMILY,
        0x005a_bf60,
        scripts::tesscript::fn_005abf60(e, Ptr::new(attached))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_9f80,
        extra_data::access::set_script_locals(e, list, value.addr())
    );
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x68u32)
    );
    let runner = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0055_a2f0,
            cell_refs::operations::tes_object_refr_tes_object_refr(e, block)
        )
    };
    let locals = typed_call!(
        extra_data::FAMILY,
        0x0041_8830,
        extra_data::access::script_locals(e, list)
    );
    // Script execution can be replaced by an installed fix.
    e.call(0x005a_c1e0, &args![script, runner, locals, 0u32, 0u32]);
}
fn give_ingredient(e: &mut Engine, actor: u32, ingredient: u32) {
    let script = typed_call!(
        cell_refs::FAMILY,
        0x0048_26d0,
        cell_refs::script::form_script(e, ingredient)
    );
    if script == 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_4fa0,
            crate::forms::unplaced_a_005::inventory::ref_add_item(
                e,
                crate::word_as(actor),
                crate::word_as(ingredient),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        return;
    }
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x20u32)
    );
    let list = if block.is_null() {
        0
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0041_0360,
            cell_refs::extra_list::data_list_new(e, block.addr())
        )
    };
    typed_call!(
        extra_data::FAMILY,
        0x0041_9ad0,
        extra_data::access::set_count(e, list, 1u16)
    );
    if list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8800,
            extra_data::access::script(e, list)
        ) == 0
    {
        attach_script(e, list, script);
    }
    e.vcall(actor, 0x190, &args![ingredient, list, 1u32]);
}
fn notify_player(e: &mut Engine, text: u32) {
    let duration = engine_core::x87::x87_quiet_bits(e.mem.u32(0x0101_62c0));
    e.call(0x0070_52f0, &args![text, 0u32, 0u32, 0u32, duration, 0u32]);
}
fn picked_message(e: &mut Engine, ingredient: u32) {
    e.with_stack(0x30,|e,message|{
    let handle=message.addr()+0x10;
    let found=message.addr()+0x20;
    typed_call!(magic::FAMILY,0x0040_37b0,magic::lifecycle::calendar_get_date_string(e,message));
    let name=typed_call!(cell_refs::FAMILY,0x0040_8da0,cell_refs::methods::mapmarkerdata_get_offset(e,Ptr::new(ingredient.wrapping_add(0x30))));
    let format=typed_call!(game_update::FAMILY,0x0040_3df0,game_update::readers::setting_string(e,0x011c_856cu32));
    typed_call!(magic::FAMILY,0x0040_6f60,magic::methods::format_string(e,&args![message,format,name]); words message,format,name);
    let text=typed_call!(leaf::FAMILY,0x0055_9450,leaf::word_at_0(e,message.addr()));
    notify_player(e,text);
    typed_call!(extra_data::FAMILY,0x0041_a250,extra_data::access::sound_handle_init(e,handle));
    let audio=typed_call!(game_update::FAMILY,0x0045_3a70,game_update::readers::audio(e));
    let answer=typed_call!(crate::audio::FAMILY,0x00ad_7550,crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(e,Ptr::new(audio),Ptr::new(found),Ptr::new(0x0102_6be0),0x120u32)).addr();
    typed_call!(extra_data::FAMILY,0x0041_8900,extra_data::access::sound_handle_copy(e,handle,answer));
    typed_call!(dispatch::FAMILY,0x0048_3710,dispatch::refs::nothing_1(e,found));
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32)));
    typed_call!(dispatch::FAMILY,0x0048_3710,dispatch::refs::nothing_1(e,handle));
    typed_call!(magic::FAMILY,0x0040_37d0,magic::lifecycle::destruct(e,message));
 });
}
fn can_pick(e: &mut Engine, reference: u32, produce: u32) -> bool {
    if typed_call!(
        FAMILY,
        0x0050_8d70,
        fields::test_bit_13_at_8(e, Ptr::new(reference))
    ) || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, produce)) == 0
    {
        return false;
    }
    let season = typed_call!(
        save::FAMILY,
        0x0086_7ca0,
        save::calendar::fn_00867ca0(e, Ptr::new(0x011d_e7b8))
    );
    let chance = typed_call!(
        FAMILY,
        0x0050_8d90,
        components::get_step(e, Ptr::new(produce), season as u32)
    );
    chance != 0
        && typed_call!(FAMILY, 0x0048_7f50, leveled_list::random_number(e)) % 100
            < u32::from(chance)
}
// Typed from 00508a40
pub fn harvest(
    e: &mut Engine,
    plant: Ptr,
    reference: u32,
    activator: u32,
    _third: u32,
    _fourth: u32,
    _fifth: u32,
) -> bool {
    let actor = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, activator, 0u32, 0x0118_41ccu32, 0x0118_46d4u32, 0u32)
    );
    if reference == 0 || actor == 0 {
        return true;
    }
    let produce = plant.addr().wrapping_sub(12);
    if can_pick(e, reference, produce) {
        let ingredient = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, produce));
        give_ingredient(e, actor, ingredient);
        if actor == e.mem.u32(0x011d_ea3c) {
            picked_message(e, ingredient);
        }
    } else if actor == e.mem.u32(0x011d_ea3c) {
        let text = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, 0x011c_8590u32)
        );
        notify_player(e, text);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6f30,
            crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 0x1du32)
        );
    }
    typed_call!(FAMILY, 0x0048_4580, tesform::set_empty(e, reference, true));
    true
}
