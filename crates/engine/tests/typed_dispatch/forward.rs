//! The callee supplies independently varied integer and x87 results. Diff also
//! checks the target and the exact stack words, including secondary-base adjustments.
use engine_core::abi::Ret;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Ptr};
use engine_typed::dispatch::{forward, DISPATCH};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const WORDS: &[u32] = &[
    0,
    1,
    0x81,
    0xa000_0100,
    0x7f80_1234,
    0xffc0_0001,
    0xffff_fffe,
];
/// The answers of a callee that answers exactly 0 or 1: `BSStringT::Set` (004037f0: `xor eax,eax`
/// then `setne al`, 00403923 to 00403929) and `bhkShape::CanShare` (00c84ec0: `mov eax,1` or
/// `xor eax,eax`, 00c84efa and 00c84f02).
const BOOL_ANSWERS: &[u32] = &[0, 1];
const ST0: &[u32] = &[0x8000_0000, 0x3f80_0001, 0xff80_0000, 0x7fc0_0ace];
const BASE: u32 = 0x0432_1800;

fn parameters(count: usize, seed: u32) -> Vec<u32> {
    (0..count)
        .map(|i| {
            if i == 0 {
                BASE ^ (seed & 0x00ff_ffff)
            } else {
                seed.rotate_left(i as u32) ^ (i as u32 * 0x0102_0304)
            }
        })
        .collect()
}
fn answers(diff: Diff, float: bool) -> Diff {
    let d = diff.family_with_doubles(&DISPATCH);
    let d = if float {
        d.control_words(ROUNDING_BY_THREAD)
    } else {
        d
    };
    d.inputs(&[Input::Of(WORDS), Input::Of(if float { ST0 } else { &[0] })])
}
fn result(word: u32, st0: u32) -> Ret {
    Ret {
        eax: word,
        edx: !word,
        st0: f64::from(f32::from_bits(st0)),
    }
}
/// Stands in for `target`, answering the case's words, and passes `count` parameters.
fn forwarding(diff: Diff, count: usize, target: u32) -> Diff {
    diff.goes_by_address(&[target]).setup(move |e, c| {
        let r = result(c.word(0), c.word(1));
        e.register_double(target, move |_, _| r);
        parameters(count, c.word(0))
    })
}
pub(super) trait ForwardDiff {
    fn with_forward(self, count: usize, target: u32, float: bool) -> Self;
    fn with_set_forward(self, count: usize) -> Self;
    fn with_bool_forward(self, count: usize, target: u32) -> Self;
    fn with_virtual(self, count: usize, position: usize, slot: u32, float: bool) -> Self;
}
impl ForwardDiff for Diff {
    fn with_forward(self, count: usize, target: u32, float: bool) -> Self {
        forwarding(answers(self, float), count, target)
    }
    fn with_set_forward(self, count: usize) -> Self {
        const SET: u32 = 0x0040_37f0;
        self.with_bool_forward(count, SET)
    }
    fn with_bool_forward(self, count: usize, target: u32) -> Self {
        let d = self
            .family(&DISPATCH)
            .inputs(&[Input::Of(BOOL_ANSWERS), Input::Of(&[0])]);
        forwarding(d, count, target)
    }
    fn with_virtual(self, count: usize, position: usize, slot: u32, float: bool) -> Self {
        const SLOT_TARGET: u32 = 0x0348_5670;
        const WORD: u32 = 4;
        answers(self, float).setup(move |e, c| {
            let r = result(c.word(0), c.word(1));
            let object = e.mem.alloc(WORD);
            let table = e.mem.alloc(slot + WORD);
            e.mem.set_u32(object, table);
            e.mem.set_u32(table + slot, SLOT_TARGET);
            e.register_double(SLOT_TARGET, move |_, _| r);
            let mut words = parameters(count, c.word(0));
            words[position] = object;
            words
        })
    }
}

#[test]
fn forward_from_00402c40() {
    Diff::new(entry!(0x0040_2c40, forward::forward_texture_destruct(Ptr)))
        .with_forward(1, 0x0048_e2e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3a40, forward::magic_item_adjust_and_forward_set_flag_wrapper(Ptr, u32) -> u32)).with_forward(2, 0x0040_29f0, false).run().assert_same();
    Diff::new(
        entry!(0x0040_3a50, forward::magic_item_adjust_and_forward_flag_clear_test(Ptr) -> u32),
    )
    .with_forward(1, 0x0040_29b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_3a60, forward::run_adjust_and_forward_deleting_destructor_shape(Ptr, u32) -> u32)).with_forward(2, 0x0040_2b10, false).run().assert_same();
    Diff::new(entry!(0x0040_3e60, forward::effectitem_forward(Ptr, u32) -> bool))
        .with_forward(2, 0x0058_cba0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_46f0, forward::effectitem_forward_2(Ptr, Ptr)))
        .with_forward(2, 0x00ec_6370, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_7000, forward::forward_vsprintf(Ptr, Ptr, Ptr) -> u32))
        .with_forward(3, 0x00ec_6cc4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_8b20, forward::forward_strcmp(u32, u32) -> i32))
        .with_forward(2, 0x00ec_6da0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_8b40, forward::adjust_and_forward(Ptr, u32) -> u32))
        .with_forward(2, 0x0040_7200, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_98d0, forward::forward_to_member(Ptr)))
        .with_forward(1, 0x005a_6b10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_a0f0, forward::forward_to_member_2(Ptr)))
        .with_forward(1, 0x0050_3210, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_a110,
        forward::ret_adjust_and_forward(Ptr, u32)
    ))
    .with_forward(2, 0x0040_9a70, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_a120, forward::adjust_and_forward_2(Ptr) -> bool))
        .with_forward(1, 0x0040_9a50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_a130, forward::adjust_and_forward_3(Ptr, u32) -> u32))
        .with_forward(2, 0x0040_9b10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_a1c0, forward::forward_to_member_3(Ptr)))
        .with_forward(1, 0x0046_ffb0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_ab30, forward::magicitem_forward_crt_strrchr(Ptr, u32) -> Ptr))
        .with_forward(2, 0x00ec_6e30, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_fca0, forward::forward_sleep_import(u32)))
        .with_forward(1, 0x00fd_f104, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_8260,
        forward::extra_securitron_face_set_personality(Ptr, u32)
    ))
    .with_forward(2, 0x0043_8390, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_8280,
        forward::extra_securitron_face_set_mood(Ptr, u32)
    ))
    .with_forward(2, 0x0043_8390, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_8bf0, forward::forward_remove_all(Ptr)))
        .with_forward(1, 0x0059_1300, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_92c0, forward::ni_property_destruct(Ptr)))
        .with_forward(1, 0x00a5_c240, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_93c0,
        forward::ni_alpha_property_set_flag_9(Ptr, u8)
    ))
    .with_forward(2, 0x0063_3ba0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_b1b0, forward::modelloader_forward(Ptr) -> u32))
        .with_forward(1, 0x0043_b1d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b350, forward::modelloader_forward_2(Ptr, u8)))
        .with_forward(2, 0x0043_b370, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_0043b9d0() {
    Diff::new(entry!(0x0043_b9d0, forward::modelloader_forward_strchr(u32, i32) -> Ptr))
        .with_forward(2, 0x00ec_7690, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_baa0, forward::ni_pointer_forward_to_member_ni_pointer_assign(Ptr, Ptr) -> Ptr)).with_forward(2, 0x0066_b0d0, false).run().assert_same();
    Diff::new(entry!(0x0043_c6b0, forward::queued_texture_get_description(Ptr, u32, u32) -> bool))
        .with_forward(3, 0x00c3_d0e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_ca10, forward::queued_model_generate_key(Ptr)))
        .with_forward(1, 0x00c3_d440, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d510, forward::queued_model_get_description(Ptr, u32, u32) -> bool))
        .with_forward(3, 0x00c3_d0e0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_d820, forward::queued_tree_billboard_get_description(Ptr, u32, u32) -> bool),
    )
    .with_forward(3, 0x00c3_d0e0, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_db00, forward::queued_tree_model_get_description(Ptr, u32, u32) -> bool),
    )
    .with_forward(3, 0x00c3_d0e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_dc50,
        forward::modelloader_forward_queued_file_destruct(Ptr)
    ))
    .with_forward(1, 0x00c3_c620, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_e550, forward::queued_kf_get_description(Ptr, u32, u32) -> bool))
        .with_forward(3, 0x00c3_d0e0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_e880, forward::queued_anim_idle_get_description(Ptr, u32, u32) -> bool),
    )
    .with_forward(3, 0x00c3_d0e0, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_ea00, forward::queued_replacement_kf_get_description(Ptr, u32, u32) -> bool),
    )
    .with_forward(3, 0x00c3_d0e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_f060,
        forward::modelloader_forward_task_pointer_construct(Ptr)
    ))
    .with_forward(1, 0x0052_8cb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_0640,
        forward::modelloader_forward_io_task_base_destruct(Ptr)
    ))
    .with_forward(1, 0x0044_90e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_31d0,
        forward::modelloader_forward_model_iterator_base_destruct(Ptr)
    ))
    .with_forward(1, 0x0044_9940, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_3220,
        forward::modelloader_forward_kf_iterator_base_destruct(Ptr)
    ))
    .with_forward(1, 0x0044_99a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_6a40,
        forward::queued_replacement_kf_list_check_finished(Ptr)
    ))
    .with_forward(1, 0x00c3_c930, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_7300, forward::model_loader_build_file_list(Ptr, u32, u32, u32) -> u32),
    )
    .with_forward(4, 0x00af_e420, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_9c30, forward::modelloader_forward_3(Ptr)))
        .with_forward(1, 0x0044_9c50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9d40, forward::modelloader_forward_4(Ptr)))
        .with_forward(1, 0x0044_9d60, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9ea0, forward::modelloader_forward_5(Ptr)))
        .with_forward(1, 0x0044_9ec0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_fb00,
        forward::forward_delete_critical_section(Ptr)
    ))
    .with_forward(1, 0x00fd_f058, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_1570, forward::tes_forward(u32)))
        .with_forward(1, 0x0066_b0d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0045_d930,
        forward::ni_t_primitive_array_forward_cell_array_destruct(Ptr)
    ))
    .with_forward(1, 0x0046_ffd0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0045_d950,
        forward::tesdatahandler_forward_addon_node_array_destruct(Ptr)
    ))
    .with_forward(1, 0x0047_0070, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00462ec0() {
    Diff::new(
        entry!(0x0046_2ec0, forward::bs_string_t_forward_to_member_summary_set(Ptr, Ptr) -> Ptr),
    )
    .with_forward(2, 0x0043_8390, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_9880, forward::tesdatahandler_forward_mbscmp(u32, u32) -> i32))
        .with_forward(2, 0x00ec_811d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_e850, forward::tesdatahandler_forward_make_path_s(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> i32)).with_forward(6, 0x00ec_825b, false).run().assert_same();
    Diff::new(entry!(0x0046_fd30, forward::tesdatahandler_forward_mbsicmp(u32, u32) -> i32))
        .goes_by_address(&[0x00ec_8364])
        .family(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            const BYTES: u32 = 4;
            const VALUES: [&[u8; 4]; 3] = [b"abc\0", b"abb\0", b"AbD\0"];
            let first = e.mem.alloc(BYTES);
            let second = e.mem.alloc(BYTES);
            e.mem.write(first, b"AbC\0");
            e.mem.write(second, VALUES[c.word(0) as usize]);
            const THREAD_DATA: u32 = 0x0520_0000;
            crate::crt_fixture::c_locale(e, THREAD_DATA);
            vec![first, second]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_6b00,
        forward::bgsdestructibleobjectform_forward(Ptr, u8)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_6be0, forward::bgsdestructibleobjectform_forward_2(Ptr) -> u32))
        .with_forward(1, 0x00aa_5230, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_7410,
        forward::bgsdestructibleobjectform_forward_map_remove_at(Ptr)
    ))
    .with_forward(1, 0x0040_5430, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_a300, forward::bgsmessageicon_forward_to_member(Ptr) -> u32))
        .with_forward(1, 0x0040_8da0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_a380, forward::forward_to_member_4(Ptr, u32)))
        .with_forward(2, 0x0048_9100, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_c540,
        forward::formcomponentcollection_forward_memset(Ptr)
    ))
    .with_forward(1, 0x0040_3d30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_2d30, forward::tesdescription_forward_string_length(Ptr) -> u32))
        .with_forward(1, 0x0040_48e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_3080,
        forward::tesdescription_forward_string_set(Ptr, Ptr)
    ))
    .with_set_forward(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_6a90, forward::ni_t_pointer_map_unsigned_int_change_data_p_new_item(Ptr) -> Ptr)).with_forward(1, 0x0043_a010, false).run().assert_same();
    Diff::new(entry!(0x0048_90e0, forward::tesmodel_forward_to_member(Ptr) -> bool))
        .with_forward(1, 0x0048_9620, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_98c0, forward::tesmodel_forward_to_member_mask_test(Ptr, u32) -> u32))
        .with_forward(2, 0x008c_1be0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_a470,
        forward::tes_model_texture_swap_initialize_data_component(Ptr)
    ))
    .with_forward(1, 0x0048_9040, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_b2f0,
        forward::tesmodeltextureswap_forward_to_member(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_baf0,
        forward::tes_reaction_form_clear_data_component(Ptr)
    ))
    .with_forward(1, 0x0048_bb10, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_d0d0,
        forward::tes_spell_list_clear_data_component(Ptr)
    ))
    .with_forward(1, 0x0048_d0f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_ed90, forward::bgsautowater_forward(Ptr, u8)))
        .with_forward(2, 0x0063_3ba0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0049_edb0,
        forward::bgsautowater_forward_2(Ptr, u16)
    ))
    .with_forward(2, 0x0043_9360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_ede0,
        forward::bgsautowater_forward_3(Ptr, u16)
    ))
    .with_forward(2, 0x0043_9360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_ee10,
        forward::bgsautowater_forward_4(Ptr, u16)
    ))
    .with_forward(2, 0x0043_9360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_ee30,
        forward::bgsautowater_forward_5(Ptr, u16)
    ))
    .with_forward(2, 0x0043_9360, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_0049ee80() {
    Diff::new(entry!(
        0x0049_ee80,
        forward::bgsautowater_forward_6(Ptr, u8)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_f830, forward::bgsautowater_forward_7(u32, u32) -> bool))
        .with_forward(2, 0x0043_90c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_fa80, forward::forward_to_member_allocate_node(Ptr) -> u32))
        .with_forward(1, 0x0043_a010, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_fe00, forward::forward(Ptr)))
        .with_forward(1, 0x004a_44a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_19f0, forward::bgsdecalmanager_forward_setting_float_value() -> f32))
        .with_forward(0, 0x0045_0410, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_1a00, forward::bgsdecalmanager_forward_setting_float_value_2() -> f32))
        .with_forward(0, 0x0045_0410, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_1a10,
        forward::bgsdecalmanager_forward_collision_call(Ptr, u32, u8)
    ))
    .with_forward(3, 0x00c8_27f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_2c00,
        forward::ni_pointer_forward_to_member_ni_pointer_assign_2(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_4440,
        forward::bgsdecalmanager_forward_hit_array_destructor(Ptr)
    ))
    .with_forward(1, 0x004a_46d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_7090,
        forward::bgsprimitive_forward_ni_object_destruct(Ptr)
    ))
    .with_forward(1, 0x00a5_d3d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_7220, forward::bgsprimitive_forward(Ptr)))
        .with_forward(1, 0x004a_4bd0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_95b0, forward::bgssceneinfo_forward_array_element_address(Ptr, u32) -> Ptr),
    )
    .with_forward(2, 0x006b_30e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_ae30, forward::bipedanim_forward_find_object_by_name(Ptr, Ptr) -> Ptr))
        .with_forward(2, 0x00c4_b310, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_dd50, forward::bipedanim_forward_to_member_strncpy_s(Ptr, Ptr, u32) -> u32),
    )
    .with_forward(3, 0x00ec_8d5f, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x004a_de00, forward::ni_fixed_string_forward_get_object_by_name(Ptr, Ptr) -> Ptr),
    )
    .with_forward(2, 0x00c4_b470, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_fb00, forward::bipedanim_forward_strlwr_s(u32, u32) -> u32))
        .with_forward(2, 0x00ec_8feb, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_71a0, forward::globalfunc_forward() -> bool))
        .with_forward(0, 0x004b_71d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_7220, forward::get_current_tex_language() -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3, 4, 0x8000_0000])])
        .setup(|e, c| {
            e.map(0x011a_7ed0, 4);
            e.mem.set_u32(0x011a_7ed0, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004b_7580, forward::globalfunc_forward_crt_memcpy_s(Ptr, u32, Ptr, u32) -> u32),
    )
    .with_forward(4, 0x00ec_7c66, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_9de0, forward::globalfunc_forward_operator_new(Ptr) -> u32))
        .with_forward(1, 0x0040_1000, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004c_69f0, forward::inventorychanges_forward_string_object_to_chars(Ptr) -> u32),
    )
    .with_forward(1, 0x0040_3df0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_8510, forward::forward_2(Ptr) -> u32))
        .with_forward(1, 0x00c8_aa00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9190, forward::forward_3(Ptr)))
        .with_forward(1, 0x004d_91b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cda0, forward::renderer_forward_setting_bool_value() -> u32))
        .with_forward(0, 0x0045_4af0, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_004dd130() {
    Diff::new(entry!(0x004d_d130, forward::renderer_forward_powf(f32, f32) -> f32))
        .with_forward(2, 0x004d_d150, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_d240, forward::renderer_forward(u32) -> u32))
        .with_forward(1, 0x0040_1000, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_eb10, forward::screensplatter_forward(Ptr)))
        .with_forward(1, 0x00a7_b300, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_bb30,
        forward::teswater_forward_effect_param_first_member_destruct(u32)
    ))
    .with_forward(1, 0x004e_dc60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004e_bb50,
        forward::teswater_forward_effect_param_second_member_destruct(u32)
    ))
    .with_forward(1, 0x004e_dcc0, false)
    .run()
    .assert_same();
    // Its target, NiAlloc's free (00aa10f0), is native: it runs, and the allocator's free stands in.
    Diff::new(entry!(0x004e_de70, forward::forward_free(u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, c| {
            super::ni_allocator::install(e);
            e.register(super::ni_allocator::FREE, |_, _| Ret::default());
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_eae0,
        forward::forward_to_member_member_set(Ptr, u32)
    ))
    .with_forward(2, 0x0043_ba10, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_10b0, forward::tesweatherlist_forward_to_member(Ptr) -> u32))
        .with_forward(1, 0x0058_27d0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004f_93a0, forward::bgs_addon_node_deleting_destructor_thunk(Ptr, u32) -> Ptr),
    )
    .with_forward(2, 0x004f_8b90, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_9c90,
        forward::ret_adjust_and_forward_2(Ptr, u32)
    ))
    .with_forward(2, 0x0051_b070, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_9ca0, forward::ret_adjust_and_forward_3(Ptr, u32) -> u16))
        .with_forward(2, 0x0051_b020, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9cb0, forward::adjust_and_forward_4(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_9480, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_9cc0,
        forward::ret_adjust_and_forward_4(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0051_b0a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_9ef0, forward::forward_to_member_5(Ptr)))
        .with_forward(1, 0x0048_8ff0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_b9f0, forward::adjust_and_forward_scalar_deleting_destructor(Ptr, u32) -> u32)).with_forward(2, 0x004f_acf0, false).run().assert_same();
    Diff::new(entry!(
        0x004f_c360,
        forward::bgsplaceablewater_forward_set_flag_bits(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c380,
        forward::bgsplaceablewater_forward_set_flag_bits_2(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c3a0,
        forward::bgsplaceablewater_forward_set_flag_bits_3(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c3c0,
        forward::bgsplaceablewater_forward_set_flag_bits_4(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c3e0,
        forward::bgsplaceablewater_forward_set_flag_bits_5(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c400,
        forward::bgsplaceablewater_forward_set_flag_bits_6(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c450,
        forward::bgsplaceablewater_forward_set_flag_bits_7(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c470,
        forward::bgsplaceablewater_forward_set_flag_bits_8(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c490,
        forward::bgsplaceablewater_forward_set_flag_bits_9(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_004fcbf0() {
    Diff::new(entry!(0x004f_cbf0, forward::adjust_and_forward_5(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_c240, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_d360, forward::forward_4(Ptr) -> bool))
        .with_forward(1, 0x004f_d420, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_df20, forward::bgsprojectile_forward_flags_test(Ptr) -> bool))
        .with_forward(1, 0x004f_d420, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_df40, forward::bgsprojectile_forward_flags_test_2(Ptr) -> bool))
        .with_forward(1, 0x004f_d420, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e250, forward::adjust_and_forward_6(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_cf50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e630, forward::adjust_and_forward_7(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_e2e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_f190,
        forward::bgs_talking_activator_clear_radio_station_list()
    ))
    .with_forward(0, 0x0047_0470, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_fa90, forward::adjust_and_forward_8(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_e6e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1b90, forward::forward_5(Ptr, Ptr)))
        .with_forward(2, 0x0051_1860, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1cc0, forward::adjust_and_forward_9(Ptr, u32) -> u32))
        .with_forward(2, 0x004f_fb70, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0050_3bb0, forward::adjust_and_forward_second_base_destructor(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x0050_2850, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0050_3bc0, forward::adjust_and_forward_third_base_destructor(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x0050_39f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_3e70,
        forward::forward_to_member_set_string(Ptr)
    ))
    .with_set_forward(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_4620,
        forward::tescasinochips_forward_to_member_memset(Ptr)
    ))
    .with_forward(1, 0x0040_3d30, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_4fe0,
        forward::ret_adjust_and_forward_5(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0050_4420, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_4ff0, forward::adjust_and_forward_10(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_3d10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_5000, forward::tes_combat_style_forward_lookup_form() -> u32))
        .with_forward(0, 0x0048_39c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_7550,
        forward::teseffectshader_forward_to_member_set_pointer(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_7810,
        forward::tes_effect_shader_stop_particle_shader(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00ba_6290, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_8db0, forward::adjust_and_forward_11(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_8dc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8df0, forward::adjust_and_forward_12(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_8dc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_94d0, forward::tesfurniture_forward_to_member(Ptr, u32) -> Ptr))
        .with_forward(2, 0x0055_8dd0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9a00, forward::adjust_and_forward_13(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_8eb0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a590, forward::adjust_and_forward_14(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_9c90, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_0050a760() {
    Diff::new(entry!(0x0050_a760, forward::adjust_and_forward_15(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_a670, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_ade0, forward::adjust_and_forward_16(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_a820, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b3f0, forward::adjust_and_forward_17(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_aea0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_e6a0,
        forward::ret_adjust_and_forward_6(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0050_e580, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_e6b0,
        forward::ret_adjust_and_forward_7(Ptr, u32)
    ))
    .with_forward(2, 0x0050_e550, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_0380, forward::forward_node_previous(Ptr, u32) -> u32))
        .with_forward(2, 0x0044_1110, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_04b0, forward::forward_memcmp(u32, u32, u32) -> u32))
        .with_forward(3, 0x00ec_4835, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1840, forward::forward_to_member_get_location_name(Ptr) -> u32))
        .with_forward(1, 0x0040_8da0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1940, forward::adjust_and_forward_18(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_05f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1e30, forward::adjust_and_forward_19(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_19e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_2010, forward::forward_to_member_6(Ptr)))
        .with_forward(1, 0x0040_3d30, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_2810,
        forward::tesobjectarma_forward_swap_word16(Ptr)
    ))
    .with_forward(1, 0x0040_7a90, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_29c0,
        forward::ret_adjust_and_forward_8(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0061_6640, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_29d0,
        forward::ret_adjust_and_forward_9(Ptr, u32)
    ))
    .with_forward(2, 0x0059_adb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_29e0, forward::ret_adjust_and_forward_10(Ptr, u32) -> u16))
        .with_forward(2, 0x005a_7770, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_44f0, forward::ret_adjust_and_forward_11(Ptr, u32) -> u16))
        .with_forward(2, 0x0051_4470, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0051_5010, forward::tesobjectbook_forward(Ptr, u32, u32, u8, u32, u32) -> u32),
    )
    .with_forward(6, 0x0050_f670, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_5400, forward::run_adjust_and_forward(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_46a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_5410,
        forward::ret_adjust_and_forward_12(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0051_52e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_5420,
        forward::ret_adjust_and_forward_13(Ptr, u32)
    ))
    .with_forward(2, 0x0051_5290, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_5430, forward::ret_adjust_and_forward_14(Ptr, u32) -> u16))
        .with_forward(2, 0x0051_5220, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_56b0, forward::run_forward_to_member(Ptr)))
        .with_forward(1, 0x0041_fd00, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_60d0,
        forward::ret_adjust_and_forward_15(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0051_6070, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_60e0,
        forward::ret_adjust_and_forward_16(Ptr, u32)
    ))
    .with_forward(2, 0x0051_6040, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00517610() {
    Diff::new(entry!(0x0051_7610, forward::forward_6(Ptr)))
        .with_forward(1, 0x0051_9550, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0051_7690, forward::forward_to_member_package_target_get_targ_type(Ptr) -> u32),
    )
    .with_forward(1, 0x0051_9b00, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_9cb0, forward::adjust_and_forward_20(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_74d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a660, forward::ret_adjust_and_forward_17(Ptr, u32) -> u16))
        .with_forward(2, 0x0051_a550, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_a670,
        forward::ret_adjust_and_forward_18(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0051_a5d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_a680, forward::adjust_and_forward_21(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_9e40, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_a690,
        forward::ret_adjust_and_forward_19(Ptr, u32)
    ))
    .with_forward(2, 0x0051_a5a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_b130, forward::adjust_and_forward_22(Ptr, u32) -> u32))
        .with_forward(2, 0x0051_a810, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_cfe0, forward::tesobjecttree_forward(Ptr)))
        .with_forward(1, 0x00a5_e930, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4cf0, forward::tesobjectweap_forward(Ptr) -> u32))
        .with_forward(1, 0x0045_6fc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_7ce0,
        forward::exteriorcellloader_forward(Ptr)
    ))
    .with_forward(1, 0x0043_d690, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_7e30, forward::exteriorcellloader_forward_2(Ptr) -> Ptr))
        .with_forward(1, 0x0052_89e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_a880, forward::drb_print_info(Ptr, Ptr)))
        .with_forward(2, 0x0040_6d00, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_b410,
        forward::initialize_data_forward_to_member_memset(Ptr)
    ))
    .with_forward(1, 0x0040_3d30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_baf0, forward::tesimagespacemodifier_forward_key_interpolator_construct(Ptr) -> u32)).goes_by_address(&[0x00a3_c340]).with_forward(1, 0x00a3_c340, false).run().assert_same();
    Diff::new(entry!(
        0x0052_d220,
        forward::tesimagespacemodifier_forward(Ptr)
    ))
    .with_forward(1, 0x0052_d240, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_d3b0,
        forward::tesimagespacemodifier_forward_to_member_pointer_assign(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0053_9f20,
        forward::tesland_forward_to_member_texturing_property_set(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_22b0,
        forward::ni_t_array_forward_ni_array_destruct(Ptr)
    ))
    .with_forward(1, 0x0055_9460, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_67c0,
        forward::tesobjectcell_forward_node_set_flag_bits(Ptr, bool)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_68b0,
        forward::tesobjectcell_forward_node_set_flag_bits_2(Ptr, bool)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0054_8210, forward::tesobjectcell_forward_to_member_string_get_text(Ptr) -> Ptr),
    )
    .with_forward(1, 0x0040_8da0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_9610,
        forward::tesobjectcell_forward_to_member_slot_assign(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_7090, forward::tesobjectcell_forward_to_member(Ptr) -> bool))
        .with_forward(1, 0x0055_70b0, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_0056d6c0() {
    Diff::new(entry!(0x0056_d6c0, forward::tesobjectrefr_forward(Ptr)))
        .with_forward(1, 0x0053_8e10, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_d7a0,
        forward::tesobjectrefr_forward_to_member(Ptr)
    ))
    .with_forward(1, 0x0057_c530, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_3eb0, forward::tesobjectrefr_forward_2(Ptr) -> bool))
        .with_forward(1, 0x0047_b4d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_3f00,
        forward::tesobjectrefr_forward_3(Ptr, u8)
    ))
    .with_forward(2, 0x004d_9fc0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_6640,
        forward::tesobjectrefr_forward_4(Ptr, u8)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_6660,
        forward::tesobjectrefr_forward_5(Ptr, u8)
    ))
    .with_forward(2, 0x0043_b370, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_71d0, forward::tesobjectrefr_forward_6(u32) -> u32))
        .with_forward(1, 0x004a_3a40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_acc0, forward::tesobjectrefr_forward_7(u32) -> u32))
        .with_forward(1, 0x0040_5430, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0057_fef0, forward::bs_string_t_forward_to_member_string_set(Ptr, u32) -> u32),
    )
    .with_set_forward(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_0080, forward::teswaterform_forward_to_member_texture_name_length(Ptr) -> u32)).with_forward(1, 0x0048_cee0, false).run().assert_same();
    Diff::new(entry!(0x0058_00a0, forward::teswaterform_forward_to_member_string_text_or_empty(Ptr) -> u32)).with_forward(1, 0x0040_8da0, false).run().assert_same();
    Diff::new(entry!(0x0058_00c0, forward::teswaterform_forward_to_member_pointer_assign(Ptr, u32) -> u32)).with_forward(2, 0x0066_b0d0, false).run().assert_same();
    Diff::new(
        entry!(0x0058_00e0, forward::ni_pointer_forward_to_member_pointer_copy(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x006e_5cc0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_02d0,
        forward::teswaterform_forward_placeable_set_flag(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_02f0,
        forward::teswaterform_forward_placeable_set_flag_2(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0058_0310, forward::teswaterform_forward_placeable_set_flag_3(Ptr, u8) -> u32),
    )
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_0540,
        forward::teswaterform_forward_placeable_set_flag_4(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_0560,
        forward::teswaterform_forward_placeable_set_flag_5(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_0580,
        forward::teswaterform_forward_placeable_set_flag_6(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_05a0,
        forward::teswaterform_forward_placeable_set_flag_7(Ptr, u8)
    ))
    .with_forward(2, 0x004f_c990, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_6980, forward::tesworldspace_forward_default_location_text() -> Ptr))
        .with_forward(0, 0x0040_3df0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b450, forward::forward_7(Ptr)))
        .with_forward(1, 0x0046_4f40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b830, forward::forward_member_destruct(Ptr)))
        .with_forward(1, 0x0058_bc00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_d670, forward::adjust_and_forward_23(Ptr, u32) -> u32))
        .with_forward(2, 0x0058_be60, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_0058eb10() {
    Diff::new(entry!(
        0x0058_eb10,
        forward::bgs_impact_data_set_forward_to_member_memset(Ptr)
    ))
    .with_forward(1, 0x0040_3d30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_3230, forward::run_adjust_and_forward_2(Ptr, u32) -> u32))
        .with_forward(2, 0x0059_2380, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_add0, forward::tescaravan_forward(Ptr, Ptr)))
        .with_forward(2, 0x0048_4d60, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_adf0, forward::tescaravan_forward_2(Ptr, Ptr)))
        .with_forward(2, 0x0048_4da0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_b820, forward::forward_8(Ptr, u32, u8) -> u32))
        .with_forward(3, 0x0050_ee50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9e80, forward::tesscriptfunctions_forward(f32) -> f32))
        .with_forward(1, 0x004e_4470, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_bc10,
        forward::tesscriptfunctions_forward_to_member(Ptr)
    ))
    .with_forward(1, 0x004e_d900, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_f840,
        forward::tesscriptfunctions_forward_renderer_set_byte(u8)
    ))
    .with_forward(1, 0x004d_e2d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_0880, forward::tesscriptfunctions_forward_to_member_controller_part_value(Ptr) -> u32)).family(&DISPATCH).inputs(&[Input::Of(WORDS)]).setup(|e,c|{
    const CONTROLLER:u32=0x3e0;
    const FIELD:u32=0x10;
    let this=e.mem.alloc(CONTROLLER+FIELD+4);
    e.mem.set_u32(this+CONTROLLER+FIELD,c.word(0));
    vec![this]
}).run().assert_same();
    Diff::new(entry!(0x005c_53d0, forward::tesscriptfunctions_forward_ring_y(f32) -> f32))
        .with_forward(1, 0x004e_44b0, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_e040,
        forward::tesscriptfunctions_forward_faction_set_flag_bits(Ptr, u8)
    ))
    .with_forward(2, 0x005f_c970, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_1070,
        forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(Ptr, u8)
    ))
    .with_forward(2, 0x0047_dd50, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_1720,
        forward::tesscriptfunctions_forward_audio_mute_type(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00ad_8480, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_1740,
        forward::tesscriptfunctions_forward_2(Ptr, u32)
    ))
    .with_forward(2, 0x00ad_84b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_c270, forward::tesscriptfunctions_forward_3(f32) -> f32))
        .with_forward(1, 0x004f_6e40, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_c330, forward::tesscriptfunctions_forward_4(f32) -> f32))
        .with_forward(1, 0x004b_1460, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_d7b0,
        forward::tesscriptfunctions_forward_array_94_destruct(Ptr)
    ))
    .with_forward(1, 0x005e_0340, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_d7d0,
        forward::tesscriptfunctions_forward_array_a4_destruct(Ptr)
    ))
    .with_forward(1, 0x005e_03a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_d7f0,
        forward::tesscriptfunctions_forward_array_b4_destruct(Ptr)
    ))
    .with_forward(1, 0x005e_0460, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_d810,
        forward::tesscriptfunctions_forward_array_c4_destruct(Ptr)
    ))
    .with_forward(1, 0x005e_02e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_e080, forward::tesscriptfunctions_forward_form_flag_test(Ptr) -> bool))
        .with_forward(1, 0x004f_d420, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_fa10,
        forward::tesscriptfunctions_forward_dlc_system_utility_instance(Ptr) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(WORDS)])
    .setup(|e, c| {
        e.map(0x011f_7244, 4);
        e.set_global(0x011f_7244, 0x3456u32);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_6490,
        forward::bgs_entry_point_function_data_forward(Ptr)
    ))
    .with_forward(1, 0x005e_6470, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9690,
        forward::bgsperk_forward_add_chunk_empty(Ptr)
    ))
    .with_forward(1, 0x0048_56d0, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_005e9860() {
    Diff::new(entry!(0x005e_9860, forward::bgs_perk_entry_forward(Ptr)))
        .with_forward(1, 0x005e_9590, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c1f0, forward::bgsquestobjective_forward(Ptr)))
        .with_forward(1, 0x005e_c460, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_daf0, forward::forward_to_member_7(Ptr)))
        .family(&engine_typed::forms::FORMS)
        .family(&DISPATCH)
        .setup(|e, _| {
            let outer = e.mem.alloc(0x50);
            e.mem.set_u32(outer + 0x40, 0xabab_abab);
            e.mem.set_u32(outer + 0x44, 0);
            vec![outer]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_f150, forward::bs_simple_array_foot_ik_leg_data_1024_allocate(Ptr, u32) -> u32)).with_forward(2, 0x0040_1000, false).run().assert_same();
    Diff::new(entry!(0x005e_f180, forward::bs_simple_array_foot_ik_leg_data_1024_reallocate(Ptr, u32, u32) -> u32)).with_forward(3, 0x0042_f5d0, false).run().assert_same();
    Diff::new(entry!(0x005e_f330, forward::look_ik_head_data_forward_allocate(Ptr, u32) -> u32))
        .with_forward(2, 0x0040_1000, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_f360, forward::look_ik_head_data_forward_reallocate(Ptr, u32, u32) -> u32),
    )
    .with_forward(3, 0x0042_f5d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_f510, forward::grab_ik_arm_data_forward_allocate(Ptr, u32) -> u32))
        .with_forward(2, 0x0040_1000, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_f540, forward::grab_ik_arm_data_forward_reallocate(Ptr, u32, u32) -> u32),
    )
    .with_forward(3, 0x0042_f5d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_9040, forward::tescreature_forward_form_flags_test(Ptr) -> bool))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_9060, forward::tescreature_forward_form_flags_test_2(Ptr) -> bool))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_9080, forward::tescreature_forward_form_flags_test_3(Ptr) -> bool))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_90a0, forward::tescreature_forward_form_flags_test_4(Ptr) -> bool))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_b430, forward::tescreature_forward(Ptr, Ptr)))
        .with_forward(2, 0x009d_ace0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_bf70,
        forward::ret_adjust_and_forward_20(Ptr, u32)
    ))
    .with_forward(2, 0x005f_18c0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_bf80,
        forward::ret_adjust_and_forward_21(Ptr, u32, u32)
    ))
    .with_forward(3, 0x005f_b270, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_bf90, forward::ret_adjust_and_forward_22(Ptr, u32) -> u16))
        .with_forward(2, 0x005f_16f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_bfa0, forward::adjust_and_forward_24(Ptr, u32) -> u32))
        .with_forward(2, 0x005f_78b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_bfb0,
        forward::ret_adjust_and_forward_23(Ptr, u32)
    ))
    .with_forward(2, 0x005f_b1e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_bfc0,
        forward::ret_adjust_and_forward_24(Ptr, u32, u32)
    ))
    .with_forward(3, 0x005f_1b30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_bfd0, forward::ret_adjust_and_forward_25(Ptr, u32) -> u16))
        .with_forward(2, 0x005f_b180, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_bfe0, forward::ret_adjust_and_forward_26(Ptr, u32) -> u16))
        .with_forward(2, 0x005f_16f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_bff0, forward::adjust_and_forward_25(Ptr, u32) -> u32))
        .with_forward(2, 0x005f_75b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_c000,
        forward::ret_adjust_and_forward_27(Ptr, u32)
    ))
    .with_forward(2, 0x005f_18c0, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_005fc010() {
    Diff::new(entry!(
        0x005f_c010,
        forward::ret_adjust_and_forward_28(Ptr, u32, u32)
    ))
    .with_forward(3, 0x005f_b270, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_c020,
        forward::ret_adjust_and_forward_29(Ptr, u32, u32)
    ))
    .with_forward(3, 0x005f_1b30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c030, forward::ret_adjust_and_forward_30(Ptr, u32) -> u16))
        .with_forward(2, 0x005f_b180, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_c040,
        forward::ret_adjust_and_forward_31(Ptr, u32)
    ))
    .with_forward(2, 0x005f_b1e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c840, forward::forward_9(Ptr)))
        .with_forward(1, 0x005f_c860, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_d3b0, forward::tesfaction_forward_to_member(Ptr, u32) -> u32))
        .with_forward(2, 0x0048_bf50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e030, forward::adjust_and_forward_26(Ptr, u32) -> u32))
        .with_forward(2, 0x005f_db60, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_ea20,
        forward::tesidleform_forward_to_member_swap_short(Ptr)
    ))
    .with_forward(1, 0x0040_7a90, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_f880, forward::adjust_and_forward_27(Ptr, u32) -> u32))
        .with_forward(2, 0x005f_e130, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_fbd0, forward::tesidlemanager_forward(Ptr)))
        .with_forward(1, 0x0060_0b90, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0d70, forward::tesidlemanager_forward_2(Ptr)))
        .with_forward(1, 0x0060_0d90, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_55d0, forward::tesnpc_forward(Ptr, u32) -> u32))
        .with_forward(2, 0x0050_fbf0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_af60, forward::tesnpc_forward_2(Ptr, u16)))
        .with_forward(2, 0x004f_32e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b1d0, forward::tesnpc_forward_test_actor_flags(Ptr) -> u32))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b1f0, forward::tesnpc_forward_test_actor_flags_2(Ptr) -> u32))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b210, forward::tesnpc_forward_3(Ptr, u8)))
        .with_forward(2, 0x0047_dd50, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_bed0,
        forward::tesnpc_forward_uninitialized_fill(u32, u32, u32, u32, u32, u32)
    ))
    .with_forward(6, 0x0060_c2e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_6dc0,
        forward::forward_to_member_string_destruct(Ptr)
    ))
    .with_forward(1, 0x0040_37d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_7e80, forward::forward_10(Ptr)))
        .with_forward(1, 0x0061_7ea0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8940, forward::run_forward(Ptr)))
        .with_forward(1, 0x0061_bcf0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_9010,
        forward::run_forward_to_member_string_set(Ptr, Ptr)
    ))
    .with_set_forward(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_cfd0,
        forward::testopicinfo_forward_to_member_string_set(Ptr, u32)
    ))
    .with_set_forward(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_e760, forward::spellitem_forward(Ptr, Ptr) -> Ptr))
        .with_forward(2, 0x0061_e780, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_eb40,
        forward::testopicinfo_forward_to_member_string_set_2(Ptr, Ptr)
    ))
    .with_set_forward(2)
    .run()
    .assert_same();
}

#[test]
fn forward_from_0066e910() {
    Diff::new(entry!(0x0066_e910, forward::forward_11()))
        .with_forward(0, 0x0047_0470, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_c670,
        forward::packagedatapatrol_forward_to_member_action_release(Ptr)
    ))
    .with_forward(1, 0x0067_da80, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_25e0, forward::run_forward_2(Ptr)))
        .with_forward(1, 0x0068_2600, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2680, forward::run_forward_3(Ptr)))
        .with_forward(1, 0x0068_26d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_3480, forward::bstempeffectdebris_forward(Ptr, u32) -> bool))
        .with_forward(2, 0x0068_34a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_ab60, forward::forward_12(Ptr)))
        .with_forward(1, 0x0068_ab80, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_b4a0,
        forward::bstempeffectsimpledecal_forward_queued_file_pointer_assign()
    ))
    .with_forward(0, 0x006f_74f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_e740,
        forward::bstempeffectsimpledecal_forward_to_member_property_list_clear(Ptr)
    ))
    .with_forward(1, 0x004a_4650, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0070_aca0,
        forward::interfacemanager_forward_pointer_list_remove_all()
    ))
    .with_forward(0, 0x004e_d900, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0070_bba0,
        forward::interfacemanager_forward_audio_pause_type(Ptr)
    ))
    .with_forward(1, 0x00ad_8510, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0070_bbe0, forward::forward_13(Ptr)))
        .with_forward(1, 0x00ad_8510, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_bc00, forward::forward_14(Ptr)))
        .with_forward(1, 0x00ad_8540, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_f670, forward::interfacemanager_forward_to_member(Ptr) -> u32))
        .with_forward(1, 0x0070_1740, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_8c70, forward::interfacemanager_forward(Ptr)))
        .with_forward(1, 0x004a_1a30, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_87b0, forward::hackingmenu_forward(Ptr)))
        .family(&DISPATCH)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::bs_core::BS_CORE)
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            use super::unplaced_b_g1::{alloc_sentinel, register_allocator_stubs};
            use engine_core::abi::RetVal;
            register_allocator_stubs(e, false);
            let head = alloc_sentinel(e, 8);
            let tail = alloc_sentinel(e, 8);
            e.mem.set_u32(head, 0x1234);
            e.mem.set_u32(head + 4, tail);
            e.mem.set_u32(tail, 0x5678);
            e.mem.set_u32(tail + 4, 0);
            e.register_double(0x005a_e380, |_, _| 2u32.into_ret());
            // The hacking menu's comparator chooses a sign from this generator.
            e.map(0x011c_4000, 0x1000);
            e.mem.set_u32(0x011c_4b4c, 1);
            e.mem.set_u32(0x011c_4188, case.word(0));
            e.mem.set_u32(0x011c_4b48, 0);
            vec![head]
        })
        .goes_by_address(&[0x005a_e380])
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_a3d0, forward::hackingmenu_forward_2(Ptr, Ptr) -> bool))
        .with_forward(2, 0x0070_0270, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0077_00b0,
        forward::ni_pointer_forward_to_member(Ptr, Ptr)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_b2e0, forward::hudmainmenu_forward(Ptr)))
        .with_forward(1, 0x0063_f7b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_f5c0, forward::hudmainmenu_forward_2(Ptr)))
        .with_forward(1, 0x0047_0470, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0078_d1d0, forward::loadingmenu_forward_try_enter_critical_section(Ptr) -> i32),
    )
    .with_forward(1, 0x00fd_f1b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_b560,
        forward::startmenu_forward_list_box_base_destroy(Ptr)
    ))
    .with_forward(1, 0x007d_6f80, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_1b30, forward::startmenu_forward_float_at_object() -> f32))
        .with_forward(0, 0x0045_0410, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_30d0, forward::startmenu_forward_setting_get_bool() -> u8))
        .with_forward(0, 0x0045_4af0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007d_6720, forward::startmenu_forward_network_system_utility_instance(Ptr) -> u32),
    )
    .with_forward(1, 0x00af_2c90, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_007d9ec0() {
    Diff::new(entry!(
        0x007d_9ec0,
        forward::startmenu_forward_string_destruct(Ptr)
    ))
    .with_forward(1, 0x0040_37d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_8840,
        forward::forward_set_box_as_checked(Ptr)
    ))
    .with_forward(1, 0x007e_86c0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_b8a0,
        forward::vatsmenu_forward_audio_pause_type(u32)
    ))
    .with_forward(1, 0x00ad_8510, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_c380,
        forward::vatsmenu_forward_audio_resume_type(u32)
    ))
    .with_forward(1, 0x00ad_8540, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_6a00,
        forward::vatsmenu_forward_to_member_list_destruct_46ffb0(u32)
    ))
    .with_forward(1, 0x0046_ffb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_7770, forward::forward_15(Ptr)))
        .with_forward(1, 0x0070_04e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_9010,
        forward::ni_pointer_forward_to_member_pointer_assign(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_a200, forward::fopipboymanager_forward(Ptr)))
        .with_forward(1, 0x007f_9840, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_c2b0,
        forward::forenderedmenu_forward_to_member_pointer_set(Ptr, u32)
    ))
    .with_forward(2, 0x0066_b0d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_e910,
        forward::forenderedmenuracesex_forward(Ptr, u32)
    ))
    .with_forward(2, 0x007a_f180, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_e930, forward::forenderedmenuracesex_forward_2(Ptr) -> u32))
        .with_forward(1, 0x0063_d040, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_f8c0, forward::forenderedterminal_forward(Ptr) -> bool))
        .with_forward(1, 0x007f_f8e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_fad0, forward::forenderedterminal_forward_2(Ptr) -> u32))
        .with_forward(1, 0x0045_0b80, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_fb60,
        forward::forenderedterminal_forward_3(u32)
    ))
    .with_forward(1, 0x0045_ce80, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_d390,
        forward::magic_shader_hit_effect_init_load_game(Ptr, u32, u32)
    ))
    .with_forward(3, 0x0081_be50, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_d9d0,
        forward::magic_shader_hit_effect_init_load_game_ov2(Ptr, Ptr)
    ))
    .with_forward(2, 0x0081_bf20, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_64b0, forward::paralysis_effect_finish(Ptr)))
        .with_forward(1, 0x0082_c810, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_6550,
        forward::paralysis_effect_finish_init_load_game(Ptr, Ptr)
    ))
    .with_forward(2, 0x0082_cd10, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_9b90,
        forward::vampirism_effect_copy_data(Ptr, Ptr)
    ))
    .with_forward(2, 0x0080_4090, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_f190, forward::forward_to_member_8(Ptr)))
        .with_forward(1, 0x0082_f1b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_f1d0, forward::forward_to_member_9(Ptr)))
        .with_forward(1, 0x0082_f1f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_73f0, forward::forward_16(Ptr)))
        .with_forward(1, 0x0083_7410, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_e0a0, forward::forward_to_member_10(Ptr) -> u32))
        .with_forward(1, 0x0040_48e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_3220,
        forward::bgsreconstructformsinallfilesmap_forward(Ptr)
    ))
    .family(&DISPATCH)
    .goes_by_address(&[0x0072_ba80])
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        const ARRAY_BYTES: u32 = 0x10;
        const VTABLE: u32 = 0x0107_ed3c;
        const FREE_SLOT: u32 = 8;
        const FREE: u32 = 0x00ff_7080;
        super::stand_ins(e);
        e.map(VTABLE, FREE_SLOT + 4);
        e.mem.set_u32(VTABLE + FREE_SLOT, FREE);
        e.register(FREE, |_, _| Ret::default());
        let buffer = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(case.word(0))
        };
        vec![super::block(e, ARRAY_BYTES, &[0, buffer, 3, 8])]
    })
    .run()
    .assert_same();
}

#[test]
fn forward_from_00844500() {
    Diff::new(entry!(0x0084_4500, forward::forward_to_member_11(Ptr) -> Ptr))
        .with_forward(1, 0x0084_5260, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_7210,
        forward::tessaveloadgame_forward_file_flush(Ptr)
    ))
    .with_forward(1, 0x00aa_15a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_7350,
        forward::tessaveloadgame_forward_init_array_destruct(Ptr)
    ))
    .with_forward(1, 0x0086_3d60, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0085_7ba0, forward::tessaveloadgame_forward_file_read(Ptr, Ptr, Ptr, u32) -> u32),
    )
    .with_forward(4, 0x0046_2d80, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_fbb0,
        forward::bs_file_forward_bsfile_destruct(Ptr)
    ))
    .with_forward(1, 0x00af_f240, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_0e00, forward::tessaveloadgame_forward_strpbrk(Ptr, Ptr) -> Ptr))
        .with_forward(2, 0x00ec_bf20, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0086_40e0,
        forward::ni_t_large_primitive_array_forward_array_destruct_body(Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(WORDS)])
    .setup(|e, c| {
        const BUFFER: u32 = 4;
        let this = e.mem.alloc(BUFFER + 4);
        e.mem.set_u32(this + BUFFER, c.word(0));
        super::ni_allocator::install(e);
        e.register(super::ni_allocator::FREE, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_7270,
        forward::bgs_movie_player_pause_music(Ptr)
    ))
    .with_forward(1, 0x0083_05e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_7280,
        forward::bgs_movie_player_unpause_music(Ptr)
    ))
    .with_forward(1, 0x0083_0610, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a0c0,
        forward::seen_data_save_game_ov2(Ptr, u32)
    ))
    .with_forward(2, 0x0086_5e50, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a0e0,
        forward::seen_data_load_game_ov2(Ptr, u32)
    ))
    .with_forward(2, 0x0086_4980, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_a770, forward::forward_word_at_0xc_is_zero(Ptr) -> bool))
        .with_forward(1, 0x0069_b080, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d5e0, forward::forward_17(Ptr, u32) -> u32))
        .with_forward(2, 0x0093_1cc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_7270,
        forward::forward_element_destruct_body(Ptr)
    ))
    .with_forward(1, 0x0055_a2d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_7490,
        forward::ailineartaskthreadmanager_forward_to_member_semaphore_wait(Ptr)
    ))
    .with_forward(1, 0x0044_24e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8a50,
        forward::actor_update_task_data_handle_end_message(Ptr, u32)
    ))
    .with_forward(2, 0x0045_38c0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_9fb0,
        forward::ai_task_thread_release_semaphore(Ptr)
    ))
    .with_forward(1, 0x0044_2550, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_47d0,
        forward::creature_forward_refr_set_3d(Ptr, u32, u8)
    ))
    .with_forward(3, 0x0057_02e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8400,
        forward::middle_high_process_set_run_once_procedure_index(Ptr, u32)
    ))
    .with_forward(2, 0x0041_fd00, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8440,
        forward::middle_high_process_add_to_run_once_procedure_index(Ptr, u32)
    ))
    .with_forward(2, 0x0049_bb50, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_98c0, forward::highprocess_forward(Ptr)))
        .with_forward(1, 0x0044_afe0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_bda0,
        forward::pathing_location_forward_to_member(Ptr, Ptr)
    ))
    .with_forward(2, 0x006d_cce0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_f000,
        forward::highprocess_forward_to_member(Ptr)
    ))
    .with_forward(1, 0x006d_2c00, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_0ad0,
        forward::highprocess_forward_2(Ptr, Ptr, f32)
    ))
    .with_forward(3, 0x008f_31d0, true)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00905ae0() {
    Diff::new(entry!(
        0x0090_5ae0,
        forward::highprocess_forward_message_holder_destruct(Ptr)
    ))
    .with_forward(1, 0x009b_c890, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5b90, forward::adjust_and_forward_28(Ptr, u32) -> u32))
        .with_forward(2, 0x008d_f980, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_5c30,
        forward::lipsyncbackgroundmanager_forward(Ptr)
    ))
    .with_forward(1, 0x00c3_cea0, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5e00, forward::lip_task_get_description(Ptr, u32, u32) -> bool))
        .with_forward(3, 0x00c3_d0e0, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_57c0,
        forward::middlehighprocess_forward_to_member_queued_file_pointer_release(Ptr)
    ))
    .with_forward(1, 0x0044_cbf0, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0091_5ef0, forward::middlehighprocess_forward_actor_byte_70(Ptr, u32) -> u8),
    )
    .with_forward(2, 0x008b_3b90, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_c7c0,
        forward::middle_high_process_cast_ability(Ptr, u32, u32, u8)
    ))
    .with_forward(4, 0x0081_5600, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_c7e0,
        forward::middle_high_process_transfer_disease(Ptr, u32, u32, u32, u8)
    ))
    .with_forward(5, 0x0081_57a0, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_2ad0,
        forward::middle_high_process_process_get_up_one_hour(Ptr, u32)
    ))
    .with_forward(2, 0x0088_d640, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_8d00,
        forward::middlehighprocess_forward_to_member_controller_set_value_450(u32, u32)
    ))
    .with_forward(2, 0x004a_3f10, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_7b30, forward::modifierlist_forward(Ptr)))
        .with_forward(1, 0x0093_70b0, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_7d50, forward::forward_18(Ptr, u32)))
        .with_forward(2, 0x0093_70b0, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_8160,
        forward::forward_set_or_clear_flag_mask(Ptr, u8)
    ))
    .with_forward(2, 0x0043_b370, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_97e0, forward::actor_controls_disabled(Ptr) -> u8))
        .with_forward(1, 0x005a_03f0, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_d4f0, forward::playercharacter_forward() -> u8))
        .with_forward(0, 0x0045_4af0, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_c380, forward::playercharacter_forward_2(Ptr)))
        .with_forward(1, 0x0062_1370, false)
        .goes_by_address(&[0x0062_1370])
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_c640, forward::playercharacter_forward_modifier_item_getter(Ptr, u32, u32) -> f32)).with_forward(3, 0x0088_0660, true).goes_by_address(&[0x00a6_d2d0]).run().assert_same();
    Diff::new(entry!(
        0x0094_c660,
        forward::playercharacter_forward_modifier_item_setter(Ptr, u32, f32)
    ))
    .with_forward(3, 0x0088_0690, true)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_c870,
        forward::playercharacter_forward_magic_caster_cast_ability(Ptr, u32, u8)
    ))
    .with_forward(3, 0x0081_5600, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_c890,
        forward::playercharacter_forward_magic_caster_transfer_disease(Ptr, u32, u32, u8)
    ))
    .with_forward(4, 0x0081_57a0, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_ca20, forward::playercharacter_forward_magic_target_add_target(Ptr, u32, u32, u32, u8) -> u8)).with_forward(5, 0x0082_30f0, false).goes_by_address(&[0x00a6_d2d0]).run().assert_same();
    Diff::new(entry!(
        0x0094_fce0,
        forward::playercharacter_forward_to_member_process_lists_print_lists(Ptr, u32, u32)
    ))
    .with_forward(3, 0x008d_0600, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_fd10,
        forward::character_progression_forward_to_member_character_progression_reward_experience(
            Ptr, u32
        )
    ))
    .with_forward(2, 0x008d_5100, false)
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_ee60, forward::playercharacter_forward_3() -> u32))
        .with_forward(0, 0x0070_5800, false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
}

#[test]
fn forward_from_0096a730() {
    Diff::new(entry!(0x0096_a730, forward::forward_19(Ptr)))
        .with_forward(1, 0x0096_a750, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_a930, forward::forward_20(Ptr)))
        .with_forward(1, 0x0096_ad00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8ed0, forward::ni_pointer_forward_to_member_2(Ptr, u32) -> u32))
        .with_forward(2, 0x0042_f780, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8f10, forward::forward_21(Ptr) -> u32))
        .with_forward(1, 0x0077_eac0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_9bb0, forward::run_forward_4(Ptr, u32)))
        .with_forward(2, 0x009c_4ff0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_9f50, forward::combataction_forward_to_member_list_find(Ptr, u32, u32) -> bool)).with_forward(3, 0x009a_a410, false).run().assert_same();
    Diff::new(entry!(
        0x0097_adc0,
        forward::forward_to_member_list_add(Ptr, u32, u32)
    ))
    .with_forward(3, 0x009a_a2b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_ade0,
        forward::forward_to_member_list_add_2(Ptr, u32, u32)
    ))
    .with_forward(3, 0x009a_a2b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_bc60,
        forward::combatactions_forward_to_member_list_add(Ptr, u32, u32)
    ))
    .with_forward(3, 0x009a_a2b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_c070,
        forward::combatactions_forward_to_member_list_remove(Ptr, u32)
    ))
    .with_forward(2, 0x009a_a340, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_c240,
        forward::combatactions_forward_to_member_list_remove_2(Ptr, u32)
    ))
    .with_forward(2, 0x009a_a340, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_c260,
        forward::combatactions_forward_to_member_list_remove_3(Ptr, u32)
    ))
    .with_forward(2, 0x009a_a340, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_c470, forward::combatactions_forward(Ptr)))
        .with_forward(1, 0x0097_9c80, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_fd40, forward::combatcontroller_forward(Ptr) -> bool))
        .with_forward(1, 0x0046_1580, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2610, forward::run_forward_5(Ptr)))
        .with_forward(1, 0x00aa_5460, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_4390,
        forward::run_forward_to_member_list_add(Ptr, u32, u32)
    ))
    .with_forward(3, 0x009a_a2b0, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0098_ebc0, forward::combatgroup_forward_search_location_slot(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x006b_f670, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0098_efa0, forward::bs_simple_array_combat_target_allocate(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x0040_1000, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_efd0, forward::bs_simple_array_combat_target_reallocate(Ptr, u32, u32) -> u32)).with_forward(3, 0x0042_f5d0, false).run().assert_same();
    Diff::new(
        entry!(0x0098_f280, forward::combatgroup_forward_array_realloc_bytes(Ptr, u32, u32) -> u32),
    )
    .with_forward(3, 0x0042_f5d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_0a80, forward::combatgroupstrategy_forward_to_member_array_element(Ptr, u32) -> Ptr)).with_forward(2, 0x0084_4160, false).run().assert_same();
    Diff::new(entry!(0x0099_0aa0, forward::combatgroupstrategy_forward_to_member_array_element_2(Ptr, u32) -> Ptr)).with_forward(2, 0x0084_4160, false).run().assert_same();
    Diff::new(entry!(0x0099_1130, forward::forward_22(Ptr)))
        .with_forward(1, 0x0099_3880, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3bf0, forward::combatmanager_forward_to_member(Ptr) -> Ptr))
        .with_forward(1, 0x0099_3cd0, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_00995870() {
    Diff::new(entry!(0x0099_5870, forward::combatplanner_forward_to_member(Ptr) -> bool))
        .with_forward(1, 0x00aa_6330, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_5890,
        forward::combatplanner_forward_to_member_2(Ptr)
    ))
    .with_forward(1, 0x00aa_62e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6ed0,
        forward::combat_procedure_save_game(Ptr, Ptr)
    ))
    .with_forward(2, 0x0086_5e50, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6ef0,
        forward::combat_procedure_load_game(Ptr, Ptr)
    ))
    .with_forward(2, 0x0086_4980, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_89d0, forward::combatstate_forward(u32) -> bool))
        .with_forward(1, 0x0099_28c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_9100, forward::combatstate_forward_2(Ptr)))
        .with_forward(1, 0x0062_96b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_b520,
        forward::combatstate_forward_3(Ptr, u32)
    ))
    .with_forward(2, 0x0041_fd00, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_c210,
        forward::combatstate_forward_to_member(u32)
    ))
    .with_forward(1, 0x00aa_6060, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_1240, forward::combatstate_forward_4(u32) -> u32))
        .with_forward(1, 0x0099_28c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_3280, forward::combatstate_forward_5(Ptr, u32) -> Ptr))
        .with_forward(2, 0x0090_52c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_b9a0,
        forward::continuous_beam_projectile_set_kill(Ptr, u32)
    ))
    .with_forward(2, 0x005d_e0a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_c170, forward::explosion_forward_to_member(Ptr, Ptr) -> u32))
        .with_forward(2, 0x0042_f780, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_fc10, forward::explosion_forward(Ptr)))
        .with_forward(1, 0x0062_1100, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_fc30, forward::explosion_forward_to_member_2(Ptr) -> Ptr))
        .with_forward(1, 0x0045_8b50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_fc50, forward::explosion_forward_to_member_3(Ptr) -> u32))
        .with_forward(1, 0x0045_8b50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2770, forward::explosion_forward_2(Ptr, u32)))
        .with_forward(2, 0x0093_2d60, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2db0, forward::explosion_forward_3(Ptr)))
        .with_forward(1, 0x0057_c530, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_afc0,
        forward::combat_procedure_attack_grenade_shutdown(Ptr)
    ))
    .with_forward(1, 0x0099_6ea0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_c4b0,
        forward::combatprocedureattackmelee_forward(Ptr, u32)
    ))
    .with_forward(2, 0x006e_cd40, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_1dc0, forward::disarmed(Ptr, u32)))
        .with_forward(2, 0x009c_aac0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009d_3370, forward::combatprocedurebeincover_forward_to_member(Ptr) -> bool),
    )
    .with_forward(1, 0x006e_4820, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_7c00,
        forward::combat_state_forward_to_member_state_copy_record(u32, u32)
    ))
    .with_forward(2, 0x0099_7520, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_9c10, forward::forward_23(Ptr)))
        .with_forward(1, 0x009e_9c30, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_a680,
        forward::player_mover_init_load_game(Ptr, u32)
    ))
    .with_forward(2, 0x009d_f8c0, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_009ed010() {
    Diff::new(entry!(0x009e_d010, forward::forward_24(Ptr, Ptr)))
        .with_forward(2, 0x0067_9a90, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_6190, forward::sandboxpackage_forward(Ptr, u32) -> Ptr))
        .with_forward(2, 0x0055_8dd0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_87b0, forward::tes_package_forward(Ptr)))
        .with_forward(1, 0x0067_96c0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_8a80, forward::spectatorpackage_forward(Ptr, u32) -> Ptr))
        .with_forward(2, 0x009f_8ac0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_8d60, forward::bs_simple_array_spectator_threat_info_allocate(Ptr, u32) -> u32)).with_forward(2, 0x0040_1000, false).goes_by_address(&[0x00a6_cfe0]).run().assert_same();
    Diff::new(entry!(0x009f_8d90, forward::bs_simple_array_spectator_threat_info_reallocate(Ptr, u32, u32) -> u32)).with_forward(3, 0x0042_f5d0, false).goes_by_address(&[0x00a6_cfe0]).run().assert_same();
    Diff::new(entry!(0x009f_9968, forward::forward_25(u32)))
        .with_forward(1, 0x00fd_f3c8, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    // 009f9bb0 runs: it allocates the format at 009f9bcf (`CALL [0x00fdf460]`), copies it at
    // 009f9bf4 (`CALL 0x00ec44d0`) and adds a reference through +0x3c's slot 4 at 009f9c09.
    const MEMCPY: u32 = 0x00ec_44d0;
    const FORMAT_BYTES: u32 = 0x10;
    Diff::new(entry!(0x009f_9d50, forward::forward_26(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[MEMCPY])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, FORMAT_BYTES]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            const MEDIA_TYPE_BYTES: u32 = 0x48;
            const UNKNOWN: u32 = 0x3c;
            const FORMAT_SIZE: u32 = 0x40;
            const FORMAT_BLOCK: u32 = 0x44;
            const CO_TASK_MEM_ALLOC: u32 = 0x00fd_f460;
            const ADD_REF_SLOT: u32 = 4;
            const ADD_REF: u32 = 0x3630_0004;
            let destination = e.mem.alloc(MEDIA_TYPE_BYTES);
            let source = if c.word(0) == 0 {
                destination
            } else {
                e.mem.alloc(MEDIA_TYPE_BYTES)
            };
            let size = c.word(1);
            if source != destination && size != 0 {
                let format = e.mem.alloc(size);
                e.mem.set_u32(source + FORMAT_SIZE, size);
                e.mem.set_u32(source + FORMAT_BLOCK, format);
            }
            let allocation_fails = c.word(2) != 0;
            e.register_double(CO_TASK_MEM_ALLOC, move |e, a| {
                result(
                    if allocation_fails {
                        0
                    } else {
                        e.mem.alloc(a[0])
                    },
                    0,
                )
            });
            e.register_double(MEMCPY, |_, a| result(a[0], 0));
            if source != destination && c.word(3) != 0 {
                let vtable = e.mem.alloc(ADD_REF_SLOT + 4);
                e.mem.set_u32(vtable + ADD_REF_SLOT, ADD_REF);
                let unknown = e.mem.alloc(4);
                e.mem.set_u32(unknown, vtable);
                e.mem.set_u32(source + UNKNOWN, unknown);
                e.register_double(ADD_REF, |_, _| result(1, 0));
            }
            vec![destination, source]
        })
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd50, forward::adjust_and_forward_29(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, c| {
            const BASE: u32 = 8;
            const PIN_SIZE: u32 = 0x90;
            const DEALLOCATE: u32 = 0x00aa_4060;
            super::stand_ins(e);
            const OBJECT_COUNT: u32 = 0x011f_3298;
            e.map(OBJECT_COUNT, 4);
            e.set_global(OBJECT_COUNT, 2u32);
            let pin = e.mem.alloc(PIN_SIZE);
            e.register(DEALLOCATE, |_, _| Ret::default());
            vec![pin + BASE, c.word(0)]
        })
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_2640, forward::forward_to_member_string_set_text(u32) -> u32))
        .with_set_forward(1)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5e00, forward::filetime_forward_to_member_import_compare_file_time(u32, u32) -> i32)).with_forward(2, 0x00fd_f06c, false).goes_by_address(&[0x00a6_cfe0]).run().assert_same();
    Diff::new(entry!(0x00a2_f8a0, forward::forward_27(Ptr, Ptr, Ptr)))
        .with_forward(3, 0x00a6_cfe0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_7620, forward::forward_28(Ptr, Ptr, Ptr)))
        .with_forward(3, 0x00a3_8ef0, false)
        .goes_by_address(&[0x00a3_8ef0, 0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_d7a0, forward::forward_29(Ptr, Ptr, Ptr)))
        .with_forward(3, 0x00a5_c290, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_0ab0, forward::forward_30(Ptr, Ptr, Ptr)))
        .with_forward(3, 0x00aa_1000, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_0ad0, forward::forward_31(Ptr, Ptr) -> bool))
        .with_forward(2, 0x00a8_1fe0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .goes_by_address(&[0x00a8_1fe0])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00aa_2ea0, forward::forward_mem_stream_write_body(Ptr, u32, u32, u32, u32) -> u32),
    )
    .with_forward(5, 0x00aa_2dd0, false)
    .goes_by_address(&[0x00a6_cfe0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00ad_6690, forward::forward_copy_strings(u32, u32, u32) -> u32))
        .with_forward(3, 0x00ad_5a80, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_e590, forward::forward_build_file_list(u32, u32, u32) -> u32))
        .with_forward(3, 0x00af_e420, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_9050, forward::forward_free_2(u32, u32)))
        .with_forward(2, 0x00ec_d291, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8650, forward::forward_32(Ptr, u32) -> u32))
        .with_forward(2, 0x00b6_6780, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8660, forward::forward_33(Ptr, u32) -> u32))
        .with_forward(2, 0x00b6_8ed0, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_87d0, forward::forward_34(Ptr, Ptr) -> bool))
        .with_forward(2, 0x00a5_d470, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3770, forward::forward_35(Ptr, Ptr) -> bool))
        .with_forward(2, 0x00ba_8a80, false)
        .goes_by_address(&[0x00a6_cfe0])
        .run()
        .assert_same();
}

#[test]
fn forward_from_00be08b0() {
    Diff::new(entry!(0x00be_08b0, forward::forward_thunk_target(Ptr)))
        .with_forward(1, 0x00e8_14b0, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00e8_14b0, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_4950, forward::forward_36(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, c| {
            const HELD_TEXTURE: u32 = 0x011f_949c;
            const MANAGER: u32 = 0x011f_91a8;
            e.map(HELD_TEXTURE, 4);
            e.map(MANAGER, 4);
            e.mem.set_u32(HELD_TEXTURE, c.word(0));
            e.mem.set_u32(MANAGER, !c.word(0));
            e.register(0x00b6_da10, |_, _| Ret::default());
            vec![BASE]
        })
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a390, forward::tall_grass_tri_strips_forward_strips_create_clone(Ptr, u32) -> u32)).with_forward(2, 0x00a7_1db0, false).goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10]).run().assert_same();
    Diff::new(entry!(0x00c1_a630, forward::forward_shape_create_clone(Ptr, u32) -> u32))
        .with_forward(2, 0x00a7_4640, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_4da0, forward::attach_point_pair_set_first(Ptr, Ptr) -> u32))
        .with_forward(2, 0x0043_ba10, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_4dc0, forward::attach_point_pair_set_second(Ptr, Ptr) -> u32))
        .with_forward(2, 0x0043_ba10, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5160, forward::ni_stream_forward(Ptr, Ptr)))
        .with_forward(2, 0x00a7_b3b0, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5290, forward::bs_attach_points_is_equal(Ptr, Ptr) -> u8))
        .with_forward(2, 0x00a7_b3d0, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_57f0, forward::forward_37(Ptr, Ptr, Ptr)))
        .with_forward(3, 0x00c6_ba30, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_6240,
        forward::bhk_world_set_hk_object(Ptr, u32)
    ))
    .with_forward(2, 0x00c8_7c50, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_6630, forward::bhk_on_startup_callback_delete_adjustor_8(Ptr, u8) -> Ptr),
    )
    .with_forward(2, 0x00df_f470, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_6640, forward::bhk_on_startup_callback_delete_adjustor_12(Ptr, u8) -> Ptr),
    )
    .with_forward(2, 0x00df_f470, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_6650, forward::bhk_on_startup_callback_delete_adjustor_16(Ptr, u8) -> Ptr),
    )
    .with_forward(2, 0x00df_f470, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_6660, forward::bhk_on_startup_callback_delete_adjustor_20(Ptr, u8) -> Ptr),
    )
    .with_forward(2, 0x00df_f470, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_6be0,
        forward::bhk_world_scale_origin(Ptr, Ptr)
    ))
    .with_forward(2, 0x0045_8620, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_b5e0,
        forward::bhk_ni_collision_object_set_scene_graph_object(Ptr, Ptr)
    ))
    .with_forward(2, 0x00a8_10b0, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00a8_10b0, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c7_5f40, forward::bhkragdollcontroller_forward_memory_allocate(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x00aa_3e40, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_a5d0, forward::bs_simple_array_bone_transf_allocate(Ptr, u32) -> u32))
        .with_forward(2, 0x00aa_3e40, false)
        .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c7_a600, forward::bs_simple_array_bone_transf_reallocate(Ptr, u32, u32) -> u32),
    )
    .with_forward(3, 0x00aa_4150, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_4cc0,
        forward::bhk_shape_link_object(Ptr, Ptr)
    ))
    .with_forward(2, 0x00c8_7670, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_6380,
        forward::hkp_motion_set_center_of_mass_in_local(Ptr, u32)
    ))
    .with_forward(2, 0x00cf_14a0, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_63a0,
        forward::hkp_motion_set_position(Ptr, u32)
    ))
    .with_forward(2, 0x00cf_20d0, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_63c0,
        forward::hkp_motion_set_rotation(Ptr, u32)
    ))
    .with_forward(2, 0x00cf_2160, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_6400,
        forward::hkp_motion_set_transform(Ptr, u32)
    ))
    .with_forward(2, 0x00cf_2020, false)
    .goes_by_address(&[0x00a7_1db0, 0x00a7_4640, 0x00b6_da10])
    .run()
    .assert_same();
}

#[test]
fn forward_from_00c876f0() {
    Diff::new(entry!(
        0x00c8_76f0,
        forward::bhk_serializable_clone_crit_lock()
    ))
    .with_forward(0, 0x00fd_f05c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_7700,
        forward::bhk_serializable_clone_crit_unlock()
    ))
    .with_forward(0, 0x00fd_f100, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_8240, forward::adjust_and_forward_30(Ptr, u32) -> u32))
        .with_forward(2, 0x00c9_8370, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_db60,
        forward::hkp_box_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_e3a0,
        forward::hkp_phantom_callback_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_e820,
        forward::hkp_shape_phantom_deallocate_internal_arrays(Ptr)
    ))
    .with_forward(1, 0x00d0_7e20, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00ca_3b00, forward::hkpackednitristripsshape_adjust_and_forward(u32, u32) -> u32),
    )
    .with_forward(2, 0x00ca_40f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ca_6610, forward::bhk_ni_tri_strips_shape_can_share(Ptr, Ptr) -> u8))
        .with_bool_forward(2, 0x00c8_4ec0)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ca_a1b0,
        forward::bhklimitedhingeconstraint_forward_constraint_set_entity_b(Ptr, u32)
    ))
    .with_forward(2, 0x00c8_9cf0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ca_bf30, forward::adjust_and_forward_31(Ptr, u32) -> u32))
        .with_forward(2, 0x00ca_c120, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_bf40, forward::adjust_and_forward_32(Ptr, u32) -> u32))
        .with_forward(2, 0x00ca_c120, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_fea0, forward::adjust_and_forward_33(Ptr, u32) -> u32))
        .with_forward(2, 0x00ca_c120, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_feb0, forward::adjust_and_forward_34(Ptr, u32) -> u32))
        .with_forward(2, 0x00ca_c120, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0f50, forward::hk_string_vsnprintf(Ptr, u32, Ptr, u32) -> i32))
        .with_forward(4, 0x00ec_ddf1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0fd0, forward::hkstring_forward_crt_strncmp(Ptr, Ptr, u32) -> i32))
        .with_forward(3, 0x00ec_8a19, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_10f0, forward::hk_string_atoi(Ptr, i32) -> i32))
        .with_forward(2, 0x00ec_8d33, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1130, forward::hk_string_str_str(Ptr, Ptr) -> Ptr))
        .with_forward(2, 0x00ec_7750, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1140, forward::hk_string_str_chr(Ptr, i32) -> Ptr))
        .with_forward(2, 0x00ec_7690, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1150, forward::hk_string_str_rchr(u32, u32) -> u32))
        .with_forward(2, 0x00ec_6e30, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_1190,
        forward::hkstring_forward_easy_free(Ptr, u32)
    ))
    .with_forward(2, 0x00c8_56c0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_1260, forward::hk_string_mem_cpy(Ptr, Ptr, u32) -> Ptr))
        .with_forward(3, 0x00ec_44d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1270, forward::hk_string_mem_move(Ptr, Ptr, u32) -> Ptr))
        .with_forward(3, 0x00ec_7230, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1280, forward::hk_string_mem_set(Ptr, i32, u32) -> Ptr))
        .with_forward(3, 0x00ec_61c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_75f0,
        forward::bhk_sp_collision_object_load_binary(Ptr, Ptr)
    ))
    .with_forward(2, 0x00c8_7f60, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00cb7600() {
    Diff::new(entry!(
        0x00cb_7600,
        forward::bhk_sp_collision_object_link_object(Ptr, Ptr)
    ))
    .with_forward(2, 0x00c8_7f80, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_7620,
        forward::bhk_sp_collision_object_save_binary(Ptr, Ptr)
    ))
    .with_forward(2, 0x00c6_5820, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_7630, forward::bhk_sp_collision_object_is_equal(Ptr, Ptr) -> u32))
        .with_forward(2, 0x00c8_7fb0, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_8470,
        forward::bhk_orient_hinged_body_action_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_forward(3, 0x00c8_6800, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_9910,
        forward::bhk_ragdoll_template_copy_members(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00a7_b330, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_9920, forward::bhkragdolltemplate_forward_extra_data_is_equal(Ptr, Ptr) -> u8)).with_forward(2, 0x00a7_b3d0, false).goes_by_address(&[0x00a7_d5e0]).run().assert_same();
    Diff::new(entry!(
        0x00cb_e210,
        forward::hkp_hinge_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_1960, forward::bhk_extra_data_process_clone(Ptr, u32) -> u32))
        .with_forward(2, 0x00a5_d430, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cc_5080,
        forward::bhkprismaticconstraint_forward_cinfo_get_viewer_strings(Ptr, Ptr)
    ))
    .with_forward(2, 0x00c8_a560, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_7ce0, forward::hk_fixed_constraint_cinfo_load_binary(Ptr, u32) -> u32))
        .with_forward(2, 0x00d5_0000, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_7cf0, forward::hk_fixed_constraint_cinfo_save_binary(Ptr, u32) -> u32))
        .with_forward(2, 0x00d5_0010, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cc_9cd0,
        forward::bhk_mopp_bv_tree_shape_link_object(Ptr, u32)
    ))
    .with_forward(2, 0x00ca_4f00, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cc_9ce0, forward::bhk_mopp_bv_tree_shape_register_streamables(Ptr, u32) -> u32),
    )
    .with_forward(2, 0x00ca_4f40, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_9cf0, forward::bhk_mopp_bv_tree_shape_is_equal(Ptr, u32) -> u32))
        .with_forward(2, 0x00c8_bf40, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cd_2460,
        forward::hkpphysicscontext_adjust_and_forward(Ptr, u32)
    ))
    .with_forward(2, 0x00cd_2260, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_8040,
        forward::hkp_sphere_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_dcf0,
        forward::hka_skeleton_utils_transform_local_pose_to_model_pose(i32, u32, u32, u32)
    ))
    .with_forward(4, 0x00cd_dad0, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_def0,
        forward::hka_skeleton_utils_transform_model_pose_to_local_pose(i32, u32, u32, u32)
    ))
    .with_forward(4, 0x00cd_dd20, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_e940,
        forward::hkaskeletonutils_forward_array_insert(Ptr, u32, u32, u32)
    ))
    .with_forward(4, 0x00cd_e920, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ce_18d0,
        forward::hkaragdollinstance_forward_pose_from_rigid_bodies(Ptr, Ptr)
    ))
    .with_forward(2, 0x00ce_1760, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ce_2f30,
        forward::hkaskeletonmapper_forward_place_pose(Ptr, Ptr, Ptr, i32, Ptr)
    ))
    .with_forward(5, 0x00ce_2d10, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_87a0,
        forward::hkpsimulation_forward_invalidate_tim_in_agent(u32, u32, u32, u32)
    ))
    .with_forward(4, 0x00cf_dbe0, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_a400,
        forward::hkpsimulation_forward(Ptr, u32, i32, u32, u32)
    ))
    .with_forward(5, 0x00cf_9480, false)
    .goes_by_address(&[0x00a7_d5e0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_43b0, forward::hkjobqueue_forward_semaphore_acquire(Ptr) -> u32))
        .with_forward(1, 0x00d0_4380, false)
        .goes_by_address(&[0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn forward_from_00d043c0() {
    Diff::new(entry!(0x00d0_43c0, forward::forward_semaphore_release(Ptr, u32) -> u32))
        .with_forward(2, 0x00d0_4390, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_4420,
        forward::hk_job_queue_unlock_queue(Ptr, u32)
    ))
    .with_forward(2, 0x00fd_f100, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_f2e0,
        forward::hkpcontinuoussimulation_forward_base_simulation_callback_function(
            u32, u32, u32, u32
        )
    ))
    .with_forward(4, 0x00cf_9480, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_0710,
        forward::hkpcontinuoussimulation_forward_array_insert_at(u32, u32, u32, u32)
    ))
    .with_forward(4, 0x00cd_1e20, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_f1c0, forward::jmp_forward(Ptr) -> u32))
        .with_forward(1, 0x00c9_d340, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_fee0,
        forward::hkp_triangle_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_7f50,
        forward::hkpworldconstraintutil_forward_array_insert(Ptr, u32, Ptr)
    ))
    .with_forward(3, 0x00d2_7ec0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_a600,
        forward::hkp_multi_sphere_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_b3d0,
        forward::hk_default_error_enable_all(Ptr)
    ))
    .with_forward(1, 0x00cb_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_caa0, forward::hk_mem_util_mem_cpy(Ptr, Ptr, u32) -> u32))
        .with_forward(3, 0x00ec_44d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_cab0, forward::hk_mem_util_mem_set(Ptr, i32, u32) -> u32))
        .with_forward(3, 0x00ec_61c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_dd30,
        forward::hkp_bv_tree_stream_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_forward(5, 0x00d3_12f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_dd50,
        forward::hkp_bv_tree_stream_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_forward(5, 0x00d3_1110, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_dd70,
        forward::hkp_bv_tree_stream_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .with_forward(6, 0x00d3_0f50, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_ddd0,
        forward::hkp_bv_tree_stream_agent_invalidate_tim(Ptr, u32)
    ))
    .with_forward(2, 0x00da_3510, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_ed70, forward::hkp_symmetric_agent_linear_cast_shape_collection_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).with_forward(5, 0x00d4_3f10, false).run().assert_same();
    Diff::new(entry!(
        0x00d2_f3d0,
        forward::hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter(
            u32, u32, u32, u32, u32
        )
    ))
    .with_forward(5, 0x00d2_f760, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_2bd0, forward::hkpconvexlistagent3_forward_predicate_cleanup(u32, u32, u32, u32) -> u32)).with_forward(4, 0x00d4_1860, false).run().assert_same();
    Diff::new(
        entry!(0x00d3_4d60, forward::hkpcollectioncollectionagent3_forward(u32, u32, u32) -> u32),
    )
    .with_forward(3, 0x00da_3510, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_4d80, forward::hkpcollectioncollectionagent3_forward_2(u32, u32, f32, f32, u32) -> u32)).with_forward(5, 0x00da_35f0, true).run().assert_same();
    Diff::new(entry!(
        0x00d3_6850,
        forward::hkp_list_agent_invalidate_tim(Ptr, u32)
    ))
    .with_forward(2, 0x00da_3510, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6870,
        forward::hkp_list_agent_warp_time(Ptr, f32, f32, u32)
    ))
    .with_forward(4, 0x00da_35f0, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6930,
        forward::hkplistagent_forward_linear_cast_body(u32, u32, u32, u32, u32)
    ))
    .with_forward(5, 0x00d3_4810, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6940,
        forward::hkp_list_agent_get_closest_points(Ptr, u32, u32, u32, u32)
    ))
    .with_forward(5, 0x00d3_6920, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00d36b00() {
    Diff::new(entry!(
        0x00d3_6b00,
        forward::hkp_list_agent_get_penetrations(Ptr, u32, u32, u32, u32)
    ))
    .with_forward(5, 0x00d3_6990, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_18b0, forward::hkppredgskagent3_forward(u32, u32, u32, u32) -> u32))
        .with_forward(4, 0x00d4_1860, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_79e0, forward::hk_type_info_registry_get_type_info(Ptr, u32) -> u32))
        .with_forward(2, 0x00d8_7800, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7a80, forward::hk_dynamic_class_name_registry_get_class_by_name(Ptr, u32) -> u32)).with_forward(2, 0x00d8_7800, false).run().assert_same();
    Diff::new(entry!(0x00d4_b380, forward::forward_38(Ptr) -> u32))
        .with_forward(1, 0x00d5_6800, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_de30,
        forward::hkpbreakableconstraintdata_forward_build_atoms(u32, u32)
    ))
    .with_forward(2, 0x00d6_f2b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_e560,
        forward::hkp_wheel_constraint_data_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_f070,
        forward::hkp_stiff_spring_constraint_data_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_f880,
        forward::prismatic_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_2f10,
        forward::hkp_hinge_limits_data_get_constraint_info(Ptr, Ptr)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_4210,
        forward::hkp_ball_and_socket_constraint_data_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d5_4f80, forward::plane_shape_calc_content_statistics(Ptr, u32, u32) -> u32),
    )
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_71c0,
        forward::hkp_cylinder_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c9_0360, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_a6a0, forward::hk_geometry_utility_create_vertices_from_plane_equations(u32, u32) -> u32)).with_forward(2, 0x00dd_6270, false).run().assert_same();
    Diff::new(entry!(
        0x00d5_eda0,
        forward::hksolverallocator_forward_array_insert_at(Ptr, u32, u32, u32)
    ))
    .with_forward(4, 0x00d5_ed80, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_f950,
        forward::hk_free_list_allocator_print_statistics(Ptr, u32)
    ))
    .with_forward(2, 0x00cc_0410, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_2630,
        forward::hkstringbuf_forward_array_splice(Ptr, u32, i32, Ptr, i32)
    ))
    .with_forward(5, 0x00d6_25a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_5fb0,
        forward::adjust_and_forward_world_added(Ptr, Ptr)
    ))
    .with_forward(2, 0x00d6_5970, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d7_3380,
        forward::forward_decompose_4x4_col_transform(u32, u32)
    ))
    .with_forward(2, 0x00d7_2e90, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d8_4760,
        forward::point_to_plane_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_7a70, forward::hk_thread_dtor(Ptr)))
        .with_forward(1, 0x00d8_7920, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_4900,
        forward::forward_visit_all_agents(u32, u32)
    ))
    .with_forward(2, 0x00da_44d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_6dc0, forward::forward_39(u32, u32, u32, u32, u32) -> u32))
        .with_forward(5, 0x00da_42b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_6e10, forward::forward_40(u32, u32, u32) -> u32))
        .with_forward(3, 0x00da_3510, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_00da6e30() {
    Diff::new(entry!(0x00da_6e30, forward::forward_41(u32, u32, f32, f32, u32) -> u32))
        .with_forward(5, 0x00da_35f0, true)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_da20, forward::hkp_packfile_writer_get_current_version(u32, u32) -> u32),
    )
    .with_forward(2, 0x00cb_0f60, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_cb10, forward::jmp_forward_to_member(Ptr) -> u32))
        .with_forward(1, 0x00cb_0c00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_e8d0, forward::entity_selector_listed_is_entity_ok(Ptr, u32) -> u32))
        .with_forward(2, 0x00cb_1930, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_a730, forward::hkdisplayserializeostream_forward_write_array_float32(Ptr, u32) -> u32)).with_forward(2, 0x00d6_0b00, false).run().assert_same();
    Diff::new(entry!(
        0x00dd_f030,
        forward::hkstreamstatisticscollector_forward_to_member_map_clear(Ptr, u32)
    ))
    .with_forward(2, 0x00cb_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_f040,
        forward::hkstreamstatisticscollector_forward_to_member_map_clear_2(Ptr)
    ))
    .with_forward(1, 0x00cb_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_e820,
        forward::point_to_path_calc_pivot(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00c7_f640, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_ef40,
        forward::pulley_get_constraint_info(Ptr, u32)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_0680,
        forward::hk_export_impulses_and_rhs(u32, u32, u32, u32)
    ))
    .with_forward(4, 0x00de_f570, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b980, forward::forward_42(Ptr) -> u32))
        .with_forward(1, 0x00ce_5370, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bc20, forward::jmp_forward_2(Ptr) -> u32))
        .with_forward(1, 0x00cb_0c00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bc70, forward::jmp_forward_to_member_2(Ptr) -> u32))
        .with_forward(1, 0x00cb_0c00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bca0, forward::jmp_forward_3(Ptr) -> u32))
        .with_forward(1, 0x00df_b5a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c3a0, forward::jmp_forward_4(Ptr) -> u32))
        .with_forward(1, 0x00e0_5c20, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c3b0, forward::jmp_forward_5(Ptr) -> u32))
        .with_forward(1, 0x00e0_5c20, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cdb0, forward::forward_43(Ptr)))
        .with_forward(1, 0x00d5_1620, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d7c0, forward::forward_to_member_12(Ptr)))
        .with_forward(1, 0x00cb_0c00, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_db40, forward::forward_to_member_13(Ptr) -> u32))
        .with_forward(1, 0x00cb_0c00, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_dd50,
        forward::hkx_attribute_group_cleanup_loaded_object(Ptr)
    ))
    .with_forward(1, 0x00df_d840, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_df90,
        forward::hk_monitor_stream_string_map_string_map_cleanup_loaded_object(Ptr)
    ))
    .with_forward(1, 0x00cb_0c00, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dfa0,
        forward::hk_monitor_stream_color_table_color_pair_cleanup_loaded_object(Ptr)
    ))
    .with_forward(1, 0x00cb_0c00, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dfd0,
        forward::hk_monitor_stream_string_map_cleanup_loaded_object(Ptr)
    ))
    .with_forward(1, 0x00dd_c870, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e0c0,
        forward::hk_geometry_cleanup_loaded_object(Ptr)
    ))
    .with_forward(1, 0x00cc_e530, false)
    .run()
    .assert_same();
}

#[test]
fn forward_from_00e2df10() {
    Diff::new(entry!(0x00e2_df10, forward::hk_memory_resource_handle_set_name(Ptr, u32) -> u32))
        .with_forward(2, 0x00cb_0c10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_df20, forward::hk_memory_resource_handle_get_class(Ptr) -> u32))
        .with_forward(1, 0x00d4_77a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e2_df30,
        forward::hk_memory_resource_handle_set_object(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00d4_7770, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_6aa0,
        forward::wheel_collide_callback(Ptr, Ptr, u32, Ptr)
    ))
    .with_forward(4, 0x00e3_6900, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_92f0,
        forward::hkp_vehicle_instance_apply_action(Ptr, u32)
    ))
    .with_forward(2, 0x00e3_9190, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_b500,
        forward::hkp_rotational_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .with_forward(2, 0x00d2_1a60, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_c9c0,
        forward::forward_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_forward(3, 0x00d2_13e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_ae00,
        forward::forward_splice_elements(Ptr, u32, u32, u32, u32)
    ))
    .with_forward(5, 0x00e4_aaa0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_e3f0, forward::forward_memory_router() -> u32))
        .with_forward(0, 0x00c8_5750, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_c650, forward::forward_find_attribute_object(Ptr, u32) -> u32))
        .with_forward(2, 0x00e5_c540, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_c670, forward::hkxattributegroup_forward_find_attribute_object_by_name(Ptr, u32) -> u32)).with_forward(2, 0x00e5_c540, false).run().assert_same();
    Diff::new(entry!(0x00e5_c690, forward::hkxattributegroup_forward_find_attribute_object_by_name_2(Ptr, u32) -> u32)).with_forward(2, 0x00e5_c540, false).run().assert_same();
    Diff::new(entry!(0x00e7_52a0, forward::forward_add_to_batch(Ptr, u32) -> u32))
        .with_forward(2, 0x00e7_4a40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_0570, forward::forward_shader_interface_initialize(u32) -> u32))
        .with_forward(1, 0x00e8_1a90, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e9_8e10,
        forward::forward_to_member_clear_array(Ptr, u32)
    ))
    .with_forward(2, 0x00e9_8cb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_3241, forward::forward_44() -> u32))
        .with_forward(0, 0x00ec_e56e, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3acf, forward::mtxinit(u32)))
        .with_forward(1, 0x00fd_f054, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ec_3adf,
        forward::forward_delete_critical_section_2(u32)
    ))
    .with_forward(1, 0x00fd_f058, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_3aef, forward::mtxlock(u32)))
        .with_forward(1, 0x00fd_f05c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3aff, forward::mtxunlock(u32)))
        .with_forward(1, 0x00fd_f100, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3d33, forward::cxx_frame_handler(u32, Ptr, Ptr, Ptr, Ptr) -> u32))
        .with_forward(5, 0x00ec_eeb8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d44, forward::forward_45(u32) -> i32))
        .with_forward(1, 0x00fd_f33c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d4a, forward::forward_46(u32, u32, u32) -> u32))
        .with_forward(3, 0x00fd_f340, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d50, forward::forward_47() -> i32))
        .with_forward(0, 0x00fd_f344, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_00ee6d56() {
    Diff::new(entry!(0x00ee_6d56, forward::forward_48(u32, Ptr, u32, u32) -> i32))
        .with_forward(4, 0x00fd_f348, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d5c, forward::forward_49(u32, Ptr, u32, u32) -> i32))
        .with_forward(4, 0x00fd_f34c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d62, forward::forward_50(u32, Ptr, u32) -> i32))
        .with_forward(3, 0x00fd_f350, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d68, forward::forward_51(Ptr) -> Ptr))
        .with_forward(1, 0x00fd_f354, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d6e, forward::forward_52(Ptr) -> u32))
        .with_forward(1, 0x00fd_f358, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d74, forward::forward_53(u16) -> u16))
        .with_forward(1, 0x00fd_f35c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d7a, forward::forward_54(u32, u32, u32, u32) -> i32))
        .with_forward(4, 0x00fd_f38c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d86, forward::forward_55(u16, Ptr) -> i32))
        .with_forward(2, 0x00fd_f364, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d8c, forward::forward_56(Ptr, u32) -> i32))
        .with_forward(2, 0x00fd_f368, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d92, forward::forward_57(u32, u32) -> i32))
        .with_forward(2, 0x00fd_f36c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d98, forward::forward_58(u32, Ptr, u32) -> i32))
        .with_forward(3, 0x00fd_f370, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d9e, forward::forward_59(u32, u32, u32, Ptr, u32) -> i32))
        .with_forward(5, 0x00fd_f374, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6da4, forward::forward_60(u32) -> Ptr))
        .with_forward(1, 0x00fd_f378, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6daa, forward::forward_61(u16) -> u16))
        .with_forward(1, 0x00fd_f388, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6db0, forward::forward_62(u32, Ptr, Ptr) -> u32))
        .with_forward(3, 0x00fd_f384, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6db6, forward::forward_63(u32, Ptr) -> i32))
        .with_forward(2, 0x00fd_f380, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6dbc, forward::forward_64(u32, Ptr, Ptr, Ptr, Ptr) -> i32))
        .with_forward(5, 0x00fd_f37c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6dc2, forward::forward_65(Ptr, u32, u32, u32) -> u32))
        .with_forward(4, 0x00fd_f3d4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e04, forward::d3dxmath_forward(Ptr, u32, u32, u32) -> Ptr))
        .with_forward(4, 0x00fd_f40c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e10, forward::forward_66(u32, u32, u32, u32) -> u32))
        .with_forward(4, 0x00fd_f404, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e16, forward::forward_67(u32, u32, u32, u32) -> u32))
        .with_forward(4, 0x00fd_f400, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e1c, forward::forward_68(u32, u32, u32, u32) -> u32))
        .with_forward(4, 0x00fd_f3fc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e22, forward::forward_69(u32, u32, Ptr) -> i32))
        .with_forward(3, 0x00fd_f3f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e28, forward::forward_70(u32) -> Ptr))
        .with_forward(1, 0x00fd_f3f4, false)
        .run()
        .assert_same();
}

#[test]
fn forward_from_00ee6e34() {
    Diff::new(entry!(0x00ee_6e34, forward::forward_71(Ptr, Ptr, Ptr) -> Ptr))
        .with_forward(3, 0x00fd_f3ec, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e3a, forward::forward_72(u32, Ptr) -> i32))
        .with_forward(2, 0x00fd_f3e8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e4c, forward::forward_73(u32, u32, u32, u32, u32, u32) -> i32))
        .with_forward(6, 0x00fd_f3dc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e52, forward::forward_74(u32, u32, u32, u32, u32, u32, u32) -> i32))
        .with_forward(7, 0x00fd_f3d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_7f10, forward::forward_75(u32, u32, u32, Ptr, u32) -> i32))
        .with_forward(5, 0x00fd_f02c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_81e0, forward::forward_76(u32, Ptr, u32) -> i32))
        .with_forward(3, 0x00fd_f034, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_81e6, forward::forward_77(Ptr) -> i32))
        .with_forward(1, 0x00fd_f43c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_81ec, forward::forward_78(Ptr, i32) -> u32))
        .with_forward(2, 0x00fd_f440, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_81f2, forward::forward_79(Ptr) -> u32))
        .with_forward(1, 0x00fd_f444, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_81f8, forward::forward_80(Ptr, i32) -> u32))
        .with_forward(2, 0x00fd_f44c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_8204, forward::forward_81(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> i32))
        .with_forward(7, 0x00fd_f448, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_8210, forward::forward_82(Ptr, Ptr, Ptr, Ptr)))
        .with_forward(4, 0x00fd_f174, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_56c0, forward::forward_ni_main_sdm_construct() -> u32))
        .with_forward(0, 0x00a8_a5f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5860, forward::forward_ni_pixel_format_construct() -> u32))
        .with_forward(0, 0x00a7_cca0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_97d0, forward::forward_ni_plane_construct() -> u32))
        .with_forward(0, 0x00a6_9940, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_72d0, forward::forward_renderer_sdm_construct() -> u32))
        .with_forward(0, 0x00e9_1e30, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_791c, forward::forward_83()))
        .with_forward(0, 0x00ec_3a1b, false)
        .goes_by_address(&[0x00ec_3a1b])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_9bf0, forward::forward_84()))
        .with_forward(0, 0x0096_d290, false)
        .goes_by_address(&[0x00a8_1fe0])
        .run()
        .assert_same();
}

#[test]
fn virtual_from_0043c610() {
    Diff::new(entry!(0x0043_c610, forward::modelloader_call_slot_28(Ptr)))
        .with_virtual(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_d730,
        forward::queued_tree_billboard_post_process(Ptr)
    ))
    .with_virtual(1, 0, 0x30, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_4a10, forward::call_slot_10(Ptr, u32, u32)))
        .with_virtual(3, 0, 0x10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_85a0, forward::exteriorcellloader_call_slot_44(Ptr) -> u32))
        .with_virtual(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_1cb0, forward::tesobjectcell_call_slot_94(Ptr) -> u32))
        .with_virtual(1, 0, 0x94, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_3150, forward::tesobjectrefr_call_slot_1e8(Ptr) -> u32))
        .with_virtual(1, 0, 0x1e8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_63f0, forward::tesobjectrefr_call_slot_1b0(Ptr, u32) -> u32))
        .with_virtual(2, 0, 0x1b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_4c20,
        forward::tesscriptfunctions_call_slot_144(Ptr, f32)
    ))
    .with_virtual(2, 0, 0x144, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_aa50,
        forward::bgs_entry_point_perk_entry_apply_perk_entry(Ptr, Ptr, u8)
    ))
    .with_virtual(3, 1, 0x4a4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_aa80,
        forward::bgs_entry_point_perk_entry_remove_perk_entry(Ptr, Ptr, u8)
    ))
    .with_virtual(3, 1, 0x4a8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_5800, forward::call_slot_48(Ptr)))
        .with_virtual(1, 0, 0x48, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_89a0, forward::tes_form_call_slot_28(Ptr, u32) -> u8))
        .with_virtual(2, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_5360,
        forward::playercharacter_call_slot_20(Ptr)
    ))
    .with_virtual(1, 0, 0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_aef0,
        forward::high_process_free_up_special_idle(Ptr, u32)
    ))
    .with_virtual(2, 0, 0x614, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_60f0,
        forward::lipsyncbackgroundmanager_call_slot_14(Ptr, u32)
    ))
    .with_virtual(2, 0, 0x14, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_77a0,
        forward::middle_high_process_process_accompany(Ptr, u32)
    ))
    .with_virtual(2, 0, 0x298, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_f100,
        forward::middle_high_process_process_steal(Ptr, u32)
    ))
    .with_virtual(2, 0, 0x7c8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_9680,
        forward::playercharacter_call_slot_20_2(Ptr)
    ))
    .with_virtual(1, 0, 0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_c9a0, forward::explosion_call_slot_c4(Ptr)))
        .with_virtual(1, 0, 0xc4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c8_76d0,
        forward::bhk_serializable_post_init(Ptr, u32)
    ))
    .with_virtual(2, 0, 0xa4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_f1d0,
        forward::hk_memory_allocator_buf_free(Ptr, u32, u32)
    ))
    .with_virtual(3, 0, 8, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cb_f260, forward::hk_memory_allocator_can_alloc_single_block(Ptr, u32) -> u32),
    )
    .with_virtual(2, 0, 0x24, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_1cc0, forward::call_slot_30(u32, u32, u32) -> u32))
        .with_virtual(3, 0, 0x30, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_c020,
        forward::hk_thread_memory_buf_free(Ptr, u32, u32)
    ))
    .with_virtual(3, 0, 8, false)
    .run()
    .assert_same();
}

#[test]
fn virtual_from_00d2c7d0() {
    Diff::new(entry!(0x00d2_c7d0, forward::call_slot_0(Ptr) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_2710,
        forward::hkp_phantom_agent_get_penetrations(u32, u32, u32, u32, u32)
    ))
    .with_virtual(5, 4, 4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_2730, forward::hkpphantomagent_call_slot_4(u32, u32, u32, Ptr) -> u32))
        .with_virtual(4, 3, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_fc30, forward::hk_free_list_allocator_release_unused_pages_to_system_memory(Ptr) -> u32)).with_virtual(1, 0, 0x40, false).run().assert_same();
    Diff::new(entry!(0x00d9_f6b0, forward::call_slot_0_2(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_f020,
        forward::hk_stream_statistics_collector_add_known(Ptr)
    ))
    .with_virtual(1, 0, 0x1c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_bdd0, forward::call_slot_0_3(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e4e0, forward::call_slot_0_4(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e590, forward::call_slot_0_5(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e670, forward::call_slot_0_6(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f870, forward::call_slot_0_7(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_17d0, forward::call_slot_0_8(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1c10, forward::call_slot_0_9(u32) -> u32))
        .with_virtual(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_63c0, forward::hkp_first_person_gun_quit_gun(Ptr, u32) -> u32))
        .with_virtual(2, 0, 0x20, false)
        .run()
        .assert_same();
}
