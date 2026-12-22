//! Commands from the seventh script function unit.
use super::commands::{console_print, echo_enabled, player, ScriptArgs};
use engine_core::{args, typed::leaf, typed_call, Engine, Ptr};

// Typed from 005d9160
/// Request the emergency close even if the script has no current object.
pub fn emergency_close(e: &mut Engine, _args: ScriptArgs) -> bool {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_37e0,
        crate::interface::interface_cpp::interface_emergency_close_all_menus_and_break_stuff(e)
    );
    true
}

// Typed from 005d9170
/// Print the disabled message before disconnecting output, or echo the new name
/// after installing it so that the message goes to the newly selected file.
pub fn set_console_output(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(0x108);
    let parsed = a.parse(e, &[name]);
    if parsed {
        let disabled = matches!(e.mem.u8(name), 0 | b'0');
        if disabled && echo_enabled(e) {
            console_print(e, &args![0x0103_cf84u32]);
        }
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, 1u8)
        );
        let path = if disabled { 0 } else { name };
        typed_call!(
            crate::interface::FAMILY,
            0x0071_dd50,
            crate::interface::unplaced_a_012::log_set_file_name(
                e,
                console.cast(),
                crate::word_as(path)
            )
        );
        if !disabled && echo_enabled(e) {
            console_print(e, &args![0x0103_cf60u32, name]);
        }
    }
    e.mem.free(name);
    parsed
}

// Typed from 005d9350
/// Open character creation in the default mode.
pub fn open_character_menu(e: &mut Engine, _args: ScriptArgs) -> bool {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5870,
        crate::interface::interface_cpp::interface_create_race_sex_menu(e, 0u32)
    );
    true
}

fn grabbed(e: &mut Engine) -> u32 {
    let actor = player(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0089_f4e0,
        crate::ai::actor_p3::fn_0089f4e0(e, actor)
    )
}

// Typed from 005d9730
/// The script result holds the grabbed form's raw ID in its low word.
/// A missing reference still produces an echo when the console asks for one.
pub fn grabbed_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let mut id = 0;
    if grabbed(e) != 0 {
        let object = grabbed(e);
        id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), id);
            typed_call!(
                super::FAMILY,
                0x005a_cc70,
                super::tesscript::script_put_numeric_id_in_double(e, cell.addr(), a.result.addr())
            );
        });
    }
    if echo_enabled(e) {
        console_print(e, &args![0x0103_cfb0u32, id]);
    }
    true
}

fn flag_result(e: &mut Engine, a: ScriptArgs, message: u32, set: bool) {
    let value = if set { 1.0f64 } else { 0.0 };
    e.mem.set_f64(a.result.addr(), value);
    if echo_enabled(e) {
        console_print(e, &args![message, value]);
    }
}

// Typed from 005d81b0
/// Return the current reference's radio state as a numeric script result.
pub fn broadcast_state(e: &mut Engine, a: ScriptArgs) -> bool {
    let state = typed_call!(
        crate::audio::FAMILY,
        0x0083_5b90,
        crate::audio::radio::fn_00835b90(e, a.this_obj.addr())
    );
    flag_result(e, a, 0x0103_cf0c, state != 0);
    true
}

fn find_objective(e: &mut Engine, quest: u32, index: u32) -> Ptr {
    Ptr::new(typed_call!(
        super::FAMILY,
        0x0060_c8e0,
        super::quest::fn_0060c8e0(e, Ptr::new(quest), index)
    ))
}
fn displayed(e: &mut Engine, objective: Ptr) -> bool {
    e.call(0x005a_5e70, &args![objective]).bool()
}

// Typed from 005d7d30
/// Hide an objective unconditionally on an eligible quest. Showing one
/// already marked visible leaves its state untouched.
pub fn set_objective_displayed(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest, index, flag]) = a.parse_into(e, [0; 3]) else {
        return false;
    };
    if quest == 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let name = e.vcall(quest, 0x138, &args![]).u32();
        e.call(0x005b_5e40, &args![0x0103_ce84u32, name, id]);
        return true;
    }
    let objective = find_objective(e, quest, index);
    if objective.is_null() {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let name = e.vcall(quest, 0x138, &args![]).u32();
        e.call(0x005b_5e40, &args![0x0103_ceb4u32, index, name, id]);
    } else if !typed_call!(
        super::FAMILY,
        0x0059_e400,
        super::conditions::fn_0059e400(e, Ptr::new(quest))
    ) && (flag == 0 || !displayed(e, objective))
    {
        let state = u32::from(flag != 0);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_c5d0,
            crate::forms::operations::player_character_update_quest_test(e, objective, state)
        );
    }
    true
}

fn objective_status(e: &mut Engine, a: ScriptArgs, completion: bool) -> bool {
    let Some([quest, index, _]) = a.parse_into(e, [0; 3]) else {
        return false;
    };
    if quest != 0 {
        let objective = find_objective(e, quest, index);
        if !objective.is_null() {
            let (message, value) = if completion {
                (
                    0x0103_6458,
                    typed_call!(
                        super::FAMILY,
                        0x005a_5dc0,
                        super::conditions_p2b::fn_005a5dc0(e, objective)
                    ),
                )
            } else {
                (0x0103_6478, displayed(e, objective))
            };
            flag_result(e, a, message, value);
        }
    }
    true
}

// Typed from 005d7e30
/// A missing quest or objective leaves the caller's result intact.
pub fn objective_completed(e: &mut Engine, a: ScriptArgs) -> bool {
    objective_status(e, a, true)
}

// Typed from 005d7ef0
/// Query the display bit independently of completion.
pub fn objective_displayed(e: &mut Engine, a: ScriptArgs) -> bool {
    objective_status(e, a, false)
}

// Typed from 005d7fb0
/// Accept numeric switches and case-insensitive radio verbs. Tuning alone
/// leaves the power state unchanged.
pub fn pipboy_radio(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(0x200);
    let station = e.mem.alloc(4);
    e.mem.set_u32(station, 0);
    let parsed = a.parse(e, &[text, station]);
    if parsed {
        let target = e.mem.u32(station);
        let first = e.mem.u8(text);
        let matches =
            |e: &mut Engine, word: u32| e.call(0x0040_4dc0, &args![text, word]).i32() == 0;
        let enable = first == b'1' || matches(e, 0x0103_cf04) || matches(e, 0x0101_22c8);
        if enable {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_24e0,
                crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 1u32)
            );
        } else if first == b'0' || matches(e, 0x0103_cefc) || matches(e, 0x0103_94c8) {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_24e0,
                crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 0u32)
            );
            e.mem.free(text);
            e.mem.free(station);
            return true;
        }
        if enable || matches(e, 0x0103_cef4) {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_2240,
                crate::audio::radio::fn_00832240(e, target, 1u32)
            );
        }
    }
    e.mem.free(text);
    e.mem.free(station);
    parsed
}

fn parent_cell(e: &mut Engine) -> u32 {
    let actor = player(e).addr();
    typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, actor)
    )
}

// Typed from 005d8420
/// Build the point only when the player has a parent cell. Pass a null
/// label for an empty string and resolve the cell again before dispatch.
pub fn cell_point(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(0x200);
    e.mem.set_u8(text, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, text + 1, 0u32, 0x1ffu32)
    );
    let values = e.mem.alloc(16);
    e.mem.set_u32(values + 12, 0);
    let parsed = a.parse(e, &[values, values + 4, values + 8, text, values + 12]);
    if parsed {
        let [x, y, z, index] = [0, 4, 8, 12].map(|offset| e.mem.u32(values + offset));
        if parent_cell(e) != 0 {
            e.with_stack(12, |e, point| {
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, point, x, y, z)
                );
                let empty = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6130,
                    crate::crt::string::strlen(e, text)
                ) == 0;
                let entry = typed_call!(
                    super::FAMILY,
                    0x005d_8550,
                    super::quest_commands::rotating_entry(e, index)
                );
                let cell = Ptr::new(parent_cell(e));
                let label = if empty { 0 } else { text };
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_78e0,
                    crate::cell_refs::fields::tesobjectcell_return_zero(
                        e,
                        cell,
                        point.addr(),
                        label,
                        entry
                    )
                );
            });
        }
    }
    e.mem.free(text);
    e.mem.free(values);
    parsed
}

// Typed from 005d88a0
/// Forward the text and only the low byte of the optional argument.
pub fn text_and_byte(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(0x100);
    let value = e.mem.alloc(4);
    e.mem.set_u32(value, 0);
    let parsed = a.parse(e, &[text, value]);
    if parsed {
        let byte = e.mem.u32(value) & 0xff;
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004d_eed0,
            crate::scene::unplaced_a_004::splatter_load_texture(
                e,
                crate::word_as(text),
                crate::word_as(byte)
            )
        );
    }
    e.mem.free(text);
    e.mem.free(value);
    parsed
}

// Typed from 005d8bf0
/// A successful parse hands the complete command frame to the message formatter.
/// Release its temporary string even when formatting fails.
pub fn format_command(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(0x200);
    let result = a.parse(e, &[text])
        && e.with_stack(8, |e, string| {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, string)
            );
            let ok = typed_call!(
                super::FAMILY,
                0x005b_4960,
                super::messages::format_message_text(
                    e,
                    a.param_info,
                    a.script_data,
                    a.this_obj.addr(),
                    a.containing_obj.addr(),
                    a.script_obj.addr(),
                    a.event_list,
                    a.result.addr(),
                    Ptr::new(a.opcode_offset),
                    text,
                    string.addr()
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, string)
            );
            ok
        });
    e.mem.free(text);
    result
}

fn extra_list(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x005d_43c0,
        super::fields::tesscriptfunctions_member_address_at_44(e, object)
    )
}

// Typed from 005d8cf0
/// Set both trigger flags before invoking the reference script. At depth
/// five the action still takes effect but the interpreter cannot reenter.
pub fn trigger_enter(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target]) = a.parse_into(e, [0]) else {
        return false;
    };
    let object = a.this_obj.addr();
    if object == 0 {
        return true;
    }
    let list = extra_list(e, object);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x005a_c190,
        crate::cell_refs::init_action_list(e, object, list)
    );
    for mask in [0x2000_0000u32, 0x1000_0000] {
        let list = extra_list(e, object);
        e.call(0x005a_c750, &args![target, list, mask]);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e10,
        crate::cell_refs::components::tesobjectrefr_invoke_in_order(e, a.this_obj, target)
    );
    let depth = e.tls() + 0x290;
    let before = e.mem.i32(depth);
    if before < 5 {
        e.mem.set_i32(depth, before + 1);
        typed_call!(
            crate::game_update::FAMILY,
            0x0056_5870,
            crate::game_update::scripts::reference_run_script(e, object)
        );
        let after = e.mem.i32(depth);
        e.mem.set_i32(depth, after - 1);
    }
    true
}

// Typed from 005d8e20
/// Only references without a backing file join the pending list after the virtual update.
pub fn update_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    let object = a.this_obj;
    if object.is_null()
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object))
        || object.addr() == player(e).addr()
    {
        return true;
    }
    e.vcall(object.addr(), 0xc4, &args![1u32]);
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, object.addr(), 0i32)
    ) == 0
    {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), object.addr());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(0x011c_acb8u32),
                    crate::word_as(cell)
                )
            );
        });
    }
    true
}

// Typed from 005d9430
/// A valid actor can request the menu through either the update byte or a script argument.
pub fn queue_actor_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = a.this_obj;
    if !actor.is_null() && e.vcall(actor.addr(), 0x100, &args![]).bool() {
        let arg = e.mem.alloc(4);
        e.mem.set_u32(arg, 0);
        a.parse(e, &[arg]);
        let flag = e.mem.u32(arg);
        e.mem.free(arg);
        if typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::is_player_teammate(e, actor)
        ) != 0
            || flag != 0
        {
            typed_call!(crate::interface::FAMILY,0x0070_9470,crate::interface::interface_cpp_p2::interface_queue_menu_create(e,1u32,actor.addr(),0u32,0u32,3u32);words 1u32,actor.addr(),0u32,0u32,3u32;unused 0u32);
        }
    }
    true
}

fn merge_item(e: &mut Engine, container: Ptr, form: u32, count: u32) {
    typed_call!(crate::forms::FAMILY,0x0048_18e0,crate::forms::actor_inventory::merge_container_item(e,container.cast(),form,crate::word_as(count),0u32);words container,form,count,0u32);
}

// Typed from 005d8e80
/// Build a temporary container from a leveled item, form list or single
/// object. Apply the quality setting before giving its contents to the caller.
/// The translation omits the exception-unwinding frame.
pub fn give_items(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([item, count, quality, flag]) = a.parse_into(e, [0; 4]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let level = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7e10,
        crate::cell_refs::refr_ownership::calc_level(e, a.this_obj.addr(), 0u8)
    );
    e.with_stack(12,|e,container|{
        typed_call!(crate::forms::FAMILY,0x0048_1610,crate::forms::lifecycle::tes_container_tes_container(e,container));
        let kind=typed_call!(crate::dispatch::FAMILY,0x0040_1170,crate::dispatch::form_words::byte_at_4(e,Ptr::new(item)));
        let single=!matches!(kind,0x34|0x55) && e.vcall(item,0xe4,&args![]).bool();
        if kind==0x34 && item!=0{
            typed_call!(crate::forms::FAMILY,0x0048_7f70,crate::forms::leveled_list::add_to_container(e,item+0x30,crate::word_as(level&0xffff),crate::word_as(count&0xffff),container.addr(),0i32);words item+0x30,level&0xffff,count&0xffff,container.addr(),0i32);
        }else if kind==0x55 && item!=0 && count!=0{
            let mut node=typed_call!(super::FAMILY,0x0050_0940,super::run::plus_18(e,Ptr::new(item)));
            while node!=0 && !typed_call!(leaf::FAMILY,0x0082_56d0,leaf::both_words_zero(e,node)){
                let data=typed_call!(leaf::FAMILY,0x0068_15c0,leaf::same_word(e,node));
                let form=e.mem.u32(data);
                node=typed_call!(leaf::FAMILY,0x0072_6070,leaf::word_at_4(e,node));
                if e.vcall(form,0xe4,&args![]).bool(){merge_item(e,container,form,count);}
            }
        }else if single && item!=0 && count!=0{
            merge_item(e,container,item,count);
        }else{
            let name=e.vcall(a.script_obj.addr(),0x130,&args![]).u32();
            e.call(0x005b_5e40,&args![0x0103_9358u32,name]);
        }
        e.call(0x0048_2090,&args![container,quality]);
        let silent=u32::from(flag==1);
        typed_call!(crate::forms::FAMILY,0x0048_21a0,crate::forms::actor_inventory::give_items(e,container.cast(),a.this_obj,crate::word_as(silent));words container,a.this_obj,silent);
        typed_call!(crate::forms::FAMILY,0x0048_1680,crate::forms::operations::tescontainer_destruct(e,container));
    });
    true
}

// Typed from 005d90a0
/// Start with a zero result and copy the new reference's ID into its low word only on success.
pub fn place_with_health(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([form, scale, count, distance, direction]) =
        a.parse_into(e, [0, 1.0f32.to_bits(), 1, 0, 0])
    else {
        return false;
    };
    let placed = typed_call!(super::FAMILY,0x005c_4b30,super::quest_commands::place_at_reference(e,a.this_obj,Ptr::new(form),crate::word_as(count),crate::word_as(distance),crate::word_as(direction),crate::word_as(scale));words a.this_obj,form,count,distance,direction,scale);
    if !placed.is_null() {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, placed.addr()));
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), id);
            typed_call!(
                super::FAMILY,
                0x005a_cc70,
                super::tesscript::script_put_numeric_id_in_double(e, cell.addr(), a.result.addr())
            );
        });
    }
    true
}
