//! Dialogue response audio paths and linked forms.
use super::{
    ammunition::cast_form,
    record_loaders::{location_id, set_id},
    tesform, FAMILY,
};
use crate::{ai, crt, dispatch, extra_data, game_update, magic, multibound, scene, sky};
use engine_core::{prelude::*, typed::leaf};
const SLASH: u32 = 0x0101_3444;
const DOT: u32 = 0x0104_4c28;
// Typed from 00616e20
#[allow(clippy::too_many_arguments)]
pub fn build_path(
    e: &mut Engine,
    _response: Ptr,
    result: Ptr,
    folder: u32,
    file: u32,
    voice: u32,
    name: u32,
    extension: u32,
) -> bool {
    e.with_stack(0x108, |e, buf| {
        e.mem.set_u8(buf.addr(), 0);
        for part in [
            folder, SLASH, file, SLASH, voice, SLASH, name, DOT, extension,
        ] {
            typed_call!(
                crt::FAMILY,
                0x0040_6d50,
                crt::game_wrappers::strcat_s(e, buf, 0x104u32, Ptr::new(part))
            );
        }
        typed_call!(
            extra_data::FAMILY,
            0x0043_8390,
            extra_data::object_templates::fn_00438390(e, result.addr(), buf.addr())
        );
    });
    true
}
fn construct(e: &mut Engine, string: Ptr) {
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, string)
    );
}
fn destroy(e: &mut Engine, string: Ptr) {
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, string)
    );
}
fn kind(e: &mut Engine, form: u32) -> u32 {
    typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,Ptr::new(form));registers form).u32()
}
fn speaker(e: &mut Engine, info: u32) -> u32 {
    typed_call!(
        sky::FAMILY,
        0x0063_9b40,
        sky::precipitation::word_at_3c(e, Ptr::new(info))
    )
}
fn voice_for(e: &mut Engine, info: u32, form: u32) -> u32 {
    if info != 0 && speaker(e, info) != 0 {
        let actor = speaker(e, info);
        let voice = e.vcall(actor + 0x30, 0x68, &[]).u32();
        if voice != 0 {
            return voice;
        }
    }
    if kind(e, form) == 0x2a || kind(e, form) == 0x2b {
        return e.vcall(form + 0x30, 0x68, &[]).u32();
    }
    if kind(e, form) == 0x16 {
        return typed_call!(
            ai::FAMILY,
            0x0091_85e0,
            ai::operations::middlehighprocess_get_u32(e, form)
        );
    }
    let race = typed_call!(
        FAMILY,
        0x0061_7270,
        super::methods::tes_race_form_get_form_race(e, form)
    );
    if race == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0060_4780,
        super::components::tesnpc_get_step(e, Ptr::new(race), 0i32)
    )
    .addr()
}
fn voice_path(
    e: &mut Engine,
    response: Ptr,
    form: u32,
    info: u32,
    filename: Ptr,
    result: Ptr,
) -> bool {
    let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, info, 0i32));
    if file == 0 {
        return false;
    }
    let voice = voice_for(e, info, form);
    if voice == 0 {
        return false;
    }
    let voice_name = e.vcall(voice, 0x130, &[]).u32();
    if voice_name == 0 {
        return false;
    }
    let plugin = typed_call!(
        scene::FAMILY,
        0x0089_1170,
        scene::frame::member_at_20(e, Ptr::new(file))
    );
    if plugin == 0 {
        return false;
    }
    let extension = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, 0x011c_be14u32)
    );
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filename));
    typed_call!(
        FAMILY,
        0x0061_6e20,
        build_path(
            e,
            response,
            result,
            0x0104_c974u32,
            plugin,
            voice_name,
            name,
            extension
        )
    );
    true
}
// Typed from 00616fa0
pub fn full_path(
    e: &mut Engine,
    response: Ptr,
    form: Ptr,
    quest: u32,
    topic: u32,
    info: u32,
    result: Ptr,
) -> bool {
    e.with_stack(16, |e, filename| {
        let full = filename.byte_add(8);
        construct(e, full);
        construct(e, filename);
        typed_call!(
            FAMILY,
            0x0061_7400,
            super::actor_forms::tes_response_get_audio_filename(
                e, response, quest, topic, info, filename
            ); inline
        );
        let ok = voice_path(e, response, form.addr(), info, filename, result);
        destroy(e, filename);
        destroy(e, full);
        ok
    })
}
fn copy_name(e: &mut Engine, form: u32, slot: u32, out: Ptr) {
    let text = e.vcall(form, slot, &[]).ptr::<()>();
    typed_call!(
        dispatch::FAMILY,
        0x0040_46f0,
        dispatch::forward::effectitem_forward_2(e, out, text)
    );
}
// Typed from 006172c0
pub fn quest_topic(e: &mut Engine, quest: u32, topic: u32, buffer: Ptr, size: u32) {
    if buffer.is_null() || size == 0 {
        return;
    }
    e.mem.set_u8(buffer.addr(), 0);
    if quest == 0 || topic == 0 {
        return;
    }
    e.with_stack(0x210, |e, names| {
        let second = names.byte_add(0x108);
        copy_name(e, quest, 0x138, names);
        copy_name(e, topic, 0x130, second);
        let a = typed_call!(
            crt::FAMILY,
            0x00ec_6130,
            crt::string::strlen(e, names.addr())
        );
        let b = typed_call!(
            crt::FAMILY,
            0x00ec_6130,
            crt::string::strlen(e, second.addr())
        );
        if a.wrapping_add(b) > 25 {
            if a > 10 {
                e.mem.set_u8(names.addr() + 10, 0);
            }
            e.mem.set_u8(second.addr().wrapping_add(25 - a.min(10)), 0);
        }
        e.call(
            0x0040_6d00,
            &args![buffer, size, 0x0104_c988u32, names, second],
        );
    });
}
fn describe(e: &mut Engine, form: u32, slot: u32) -> (u32, u32) {
    if form == 0 {
        return (0, 0x0101_1584);
    }
    (location_id(e, form), e.vcall(form, slot, &[]).u32())
}
fn missing(e: &mut Engine, owner: Ptr, format: u32, id: u32, include_text: bool) {
    let info = cast_form(e, owner.addr(), 0x0118_4738);
    let topic = e.call(0x0061_a310, &args![info]).u32();
    let quest = if topic == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_9d00,
            crate::forms::unplaced_a_006::topic_find_quest_for_info(
                e,
                crate::word_as(topic),
                crate::word_as(info)
            )
        )
    };
    e.with_stack(8, |e, string| {
        construct(e, string);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_e2b0,
            crate::forms::topic_info::display_text(
                e,
                crate::word_as(info),
                crate::word_as(string),
                crate::word_as(1u32)
            )
        );
        e.with_stack(0x10c, |e, buf| {
            // Missing listener idles pass the untouched buffer to the logger.
            if include_text {
                let (topic_id, topic_name) = describe(e, topic, 0x130);
                let (quest_id, quest_name) = describe(e, quest, 0x138);
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
                let info_id = location_id(e, info);
                e.call(
                    0x00ec_623a,
                    &args![
                        buf,
                        0x0104_cae0u32,
                        info_id,
                        text,
                        quest_name,
                        quest_id,
                        topic_name,
                        topic_id
                    ],
                );
            }
            e.call(0x005b_5e40, &args![format, id, buf]);
        });
        destroy(e, string);
    });
}
// Typed from 00617580
pub fn init_response(e: &mut Engine, response: Ptr, owner: Ptr) {
    for (offset, expected, warning) in [
        (8, 0x45, 0x0104_ca98),
        (16, 0x0d, 0x0104_ca50),
        (32, 0x48, 0x0104_ca00),
        (36, 0x48, 0x0104_c9b0),
    ] {
        let field = response.addr() + offset;
        let raw = e.mem.u32(field);
        if raw == 0 {
            continue;
        }
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), raw);
            let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner.addr(), -1));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            e.mem.u32(slot.addr())
        });
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        if form != 0 && kind(e, form) == expected {
            e.mem.set_u32(field, form)
        } else {
            e.mem.set_u32(field, 0);
            missing(e, owner, warning, id, offset != 36)
        }
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, response)) != 0 {
        let setting = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, Ptr::new(0x011c_bdf4))
        );
        let value = e.mem.u32(setting);
        set_id(e, response, value);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_6e20,build_path(Ptr,Ptr,u32,u32,u32,u32,u32)->bool),
        entry!(0x0061_6fa0,full_path(Ptr,Ptr,u32,u32,u32,Ptr)->bool),
        entry!(0x0061_72c0, quest_topic(u32, u32, Ptr, u32)),
        entry!(0x0061_7580, init_response(Ptr, Ptr)),
    ]
}
