//! Native conversions for `unplaced-a-006`'s form, topic, array and matrix helpers (`005f9820`
//! through `0061f440`, plus `00642660`).
//!
//! **Threads.** Both main and worker threads run form and topic accessors, so these join
//! [`super::FORMS`] (`Threads::Both`).
//! **Floats.** Creature copy and compare pass and compare `f32`/`f64` values exactly as the
//! executable's `FLD`/`FSTP`/`FUCOMPP` instructions do; the float setters (`005f9b10` and
//! `00642660`) quiet signaling NaNs via [`x87_quiet_bits`].

use super::{
    actor_base_data, ai_form, animation, attributes, component_queries, components, fields,
    form_components, impact_records, lifecycle, methods, record_values, run_005e, tesform, FAMILY,
};
use crate::havok::blend_controller::NiTLargeArray;
use crate::shader::layout::NiTArray;
use crate::{
    ai, cell_refs, crt, dispatch, draw_f, interface, magic, multibound, scene, scripts, word_as,
};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// RTTI type descriptors for `TESForm` and `TESCreature`.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_CREATURE: u32 = 0x0118_3a00;

/// Unconverted callees retained as address calls.
const PLUS_FOUR: u32 = 0x0071_7e50;
const NPC_CLEAN_UP: u32 = 0x0060_1750;
const TOPIC_QUEST_LIST: u32 = 0x005d_8a70;
const ENTRY_INFO: u32 = 0x0061_9f20;
const DATA_HANDLER_TOPICS: u32 = 0x0046_12e0;
const LIST_COUNT: u32 = 0x005a_e380;
const CLEAR_RESPONSES: u32 = 0x0061_cad0;

/// Globals read by topic, form and NPC helpers.
const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
const EDITOR_ID_MAP_GLOBAL: u32 = 0x011c_54c8;
const NPC_REGISTRY_OBJECT: u32 = 0x011c_b764;
const TOPIC_COUNTS: u32 = 0x0119_a41c;
const TOPIC_ARRAYS: u32 = 0x0119_a43c;
const TOPIC_KINDS: u32 = 8;
const TESTOPIC_SOURCE_FILE: u32 = 0x0104_d398;
const EMPTY_STRING: u32 = 0x0101_1584;
const REDIRECT_KIND: u32 = 1;
const REDIRECT_INDEX: i32 = 5;

/// Vtables written by destructors in this batch.
const IDLE_ARRAY_VTABLE: u32 = 0x0104_a060;
const TOPIC_INFO_LARGE_ARRAY_VTABLE: u32 = 0x0104_d448;
const INFO_LINK_ARRAY_VTABLE: u32 = 0x0104_d458;

/// `TESNPC` vtable offsets and addresses written at destructor entry.
const TESNPC_VTABLES: [(u32, u32); 15] = [
    (0x000, 0x0104_a2f4),
    (0x030, 0x0104_a284),
    (0x064, 0x0104_a270),
    (0x070, 0x0104_a25c),
    (0x07c, 0x0104_a23c),
    (0x090, 0x0104_a21c),
    (0x0b0, 0x0104_a204),
    (0x0b8, 0x0104_a1f0),
    (0x0c4, 0x0104_a1dc),
    (0x0d0, 0x0104_a1c8),
    (0x0dc, 0x0104_a1a4),
    (0x0f4, 0x0104_a190),
    (0x100, 0x0104_a160),
    (0x104, 0x0104_a14c),
    (0x10c, 0x0104_a138),
];

/// Address of default-topic entry `(kind, index)`.
fn default_topic_entry(e: &Engine, kind: u32, index: u32) -> u32 {
    let table = e.mem.u32(TOPIC_ARRAYS + 4 * kind);
    index.wrapping_mul(0xc).wrapping_add(table)
}

/// Signed count of default-topic entries for `kind`.
fn default_topic_count(e: &Engine, kind: u32) -> i32 {
    e.mem.i32(TOPIC_COUNTS + 4 * kind)
}

/// Quest sort key for `topic_sort_quest_entries`: `005c3bd0` on `*entry` or -1 when null.
fn quest_entry_key(e: &mut Engine, entry: u32) -> i32 {
    let quest = e.mem.u32(entry);
    if quest == 0 {
        return -1;
    }
    i32::from(typed_call!(
        scripts::FAMILY,
        0x005c_3bd0,
        scripts::methods::tesscriptfunctions_query_quest_flags_address(e, Ptr::new(quest))
    ))
}

// Typed from 005f9820
/// Copies `TESCreature` state and its 13 components from `source` when `source` casts to `TESCreature`.
pub fn creature_copy(e: &mut Engine, this: Ptr, source: u32) {
    let t = this.addr();
    let creature = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, source, 0, RTTI_TES_FORM, RTTI_TES_CREATURE, 0)
    );
    if creature == 0 {
        return;
    }
    if typed_call!(
        FAMILY,
        0x005f_91d0,
        methods::tescreature_query_form_flags_test_2(e, this)
    ) != 0
    {
        let old = e.mem.u32(t + 0x128);
        if old != 0 {
            typed_call!(
                FAMILY,
                0x005f_7bf0,
                methods::tescreature_destruct(e, Ptr::new(old), 1)
            );
        }
    }
    e.mem.set_u32(t + 0x128, 0);

    typed_call!(
        FAMILY,
        0x0047_f190,
        ai_form::copy_component(e, t + 0x90, source)
    );
    typed_call!(
        FAMILY,
        0x0048_d630,
        component_queries::tes_spell_list_copy_component(e, Ptr::new(t + 0x7c), source)
    );
    typed_call!(
        FAMILY,
        0x0047_bdd0,
        methods::bgs_touch_spell_form_invoke_rt_cast(e, Ptr::new(t + 0x70), Ptr::new(source))
    );
    typed_call!(
        FAMILY,
        0x0047_d220,
        actor_base_data::copy_component(e, t + 0x30, source)
    );
    typed_call!(
        FAMILY,
        0x0048_7240,
        methods::tes_health_form_copy_component(e, Ptr::new(t + 0xb0), Ptr::new(source))
    );
    typed_call!(
        FAMILY,
        0x0048_0000,
        attributes::copy_component(e, t + 0xb8, source)
    );
    typed_call!(
        FAMILY,
        0x0048_70f0,
        form_components::copy_full_name(e, t + 0xd0, source)
    );
    typed_call!(
        FAMILY,
        0x0048_9430,
        components::tes_model_copy_component(e, Ptr::new(t + 0xdc), source)
    );
    typed_call!(
        FAMILY,
        0x0048_9db0,
        record_values::tes_model_list_copy_component(e, Ptr::new(t + 0x114), source)
    );
    typed_call!(
        FAMILY,
        0x0048_cce0,
        methods::tesscriptableform_invoke_rt_cast(e, Ptr::new(t + 0xf4), Ptr::new(source))
    );
    typed_call!(
        FAMILY,
        0x0048_1c80,
        record_values::tes_container_copy_component(e, Ptr::new(t + 0x64), Ptr::new(source))
    );
    typed_call!(
        FAMILY,
        0x0047_fb50,
        animation::copy_component(e, t + 0xc4, source)
    );
    typed_call!(
        FAMILY,
        0x0047_86e0,
        impact_records::copy_destructible_data(e, word_as(t + 0x104), Ptr::new(source))
    );

    let from = typed_call!(
        FAMILY,
        0x005f_9b70,
        creature_member_12c(e, Ptr::new(creature))
    );
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(t + 0x12c), from, 4)
    );
    let ptr_30 = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(creature + 0x30))
    );
    let word_34 = e.mem.u32(ptr_30);
    e.mem.set_u32(t + 0x34, word_34);

    let byte_130 = typed_call!(
        FAMILY,
        0x005f_9ad0,
        creature_byte_130(e, Ptr::new(creature))
    );
    typed_call!(
        FAMILY,
        0x005f_9af0,
        creature_set_byte_130(e, this, byte_130)
    );

    let f_134 = typed_call!(
        magic::FAMILY,
        0x0082_1640,
        magic::fields::magicshaderhiteffect_read_f32_at_134(e, Ptr::new(creature))
    );
    typed_call!(
        FAMILY,
        0x0050_7780,
        super::unplaced_a_005::weapons::set_float_134(e, this, f_134)
    );

    let f_13c = typed_call!(
        cell_refs::FAMILY,
        0x0056_7470,
        cell_refs::refr_ownership::base_scale(e, creature)
    );
    typed_call!(
        magic::FAMILY,
        0x0080_3a90,
        magic::absorb_effect::fn_00803a90(e, this, f_13c)
    );

    let f_138 = typed_call!(
        magic::FAMILY,
        0x0082_1660,
        magic::fields::magicshaderhiteffect_read_f32_at_138(e, Ptr::new(creature))
    );
    typed_call!(FAMILY, 0x005f_9b10, creature_set_float_138(e, this, f_138));

    let v58 = e.vcall(creature + 0x30, 0x58, &[]).u32();
    e.vcall(t + 0x30, 0x5c, &args![v58]);

    if typed_call!(
        FAMILY,
        0x005f_91d0,
        methods::tescreature_query_form_flags_test_2(e, Ptr::new(creature))
    ) != 0
    {
        let object = typed_call!(
            FAMILY,
            0x005f_9210,
            methods::tescreature_update_form_flags_test(e, this)
        );
        let sounds = typed_call!(
            FAMILY,
            0x005f_91d0,
            methods::tescreature_query_form_flags_test_2(e, Ptr::new(creature))
        );
        typed_call!(
            FAMILY,
            0x005f_0640,
            run_005e::creature_sounds_copy(e, word_as(object), sounds)
        );
    } else {
        let word = typed_call!(
            FAMILY,
            0x005f_9100,
            methods::tescreature_query_form_flags_test(e, Ptr::new(creature))
        );
        typed_call!(
            FAMILY,
            0x005f_9140,
            super::operations::tescreature_update_form_flags_test(e, this, word)
        );
    }

    let word_154 = typed_call!(
        ai::FAMILY,
        0x009c_0070,
        ai::projectile::fn_009c0070(e, Ptr::new(creature))
    );
    e.mem.set_u32(t + 0x154, word_154);

    let word_14c = typed_call!(
        FAMILY,
        0x005f_9b30,
        creature_word_14c(e, Ptr::new(creature))
    );
    typed_call!(
        FAMILY,
        0x005f_8bb0,
        super::unplaced_a_005::creature_notes_misc::set_word_14c(e, this, word_14c)
    );

    let paired = typed_call!(
        ai::FAMILY,
        0x005f_9b50,
        ai::fields::middle_high_process_get_commanding_actor(e, Ptr::new(creature))
    );
    typed_call!(
        ai::FAMILY,
        0x005f_8bd0,
        ai::fields::middle_high_process_set_commanding_actor(e, this, paired)
    );

    let v188 = e.vcall(creature, 0x188, &[]).u32();
    e.vcall(t, 0x18c, &args![v188]);
    let v180 = e.vcall(creature, 0x180, &[]).u32();
    e.vcall(t, 0x184, &args![v180]);
}

// Typed from 005f9ad0
/// Reads the creature byte field at `+0x130`.
pub fn creature_byte_130(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x130)
}

// Typed from 005f9af0
/// Writes `value` to the creature byte field at `+0x130`.
pub fn creature_set_byte_130(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x130, value);
}

// Typed from 005f9b10
/// Writes `value` to the float at `+0x138`, quieting a signaling NaN as `FLD`/`FSTP` does.
pub fn creature_set_float_138(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x138, x87_quiet_bits(value.to_bits()));
}

// Typed from 005f9b30
/// Reads the 32-bit field at `+0x14c`.
pub fn creature_word_14c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x14c)
}

// Typed from 005f9b70
/// Returns the address of the member at `this + 0x12c`.
pub fn creature_member_12c(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x12c))
}

// Typed from 005f9b90
/// Compares two `TESCreature` forms field by field; returns `true` on the first mismatch.
pub fn creature_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let creature = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0, RTTI_TES_FORM, RTTI_TES_CREATURE, 0)
    );
    if creature == 0 {
        return true;
    }
    let base = this.addr();
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, creature)
    ) != 0
    {
        return true;
    }
    let theirs = typed_call!(
        FAMILY,
        0x005f_9b70,
        creature_member_12c(e, Ptr::new(creature))
    )
    .addr();
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, base + 0x12c, theirs, 4)
    ) != 0
    {
        return true;
    }
    let mine = typed_call!(FAMILY, 0x005f_9ad0, creature_byte_130(e, this));
    if mine
        != typed_call!(
            FAMILY,
            0x005f_9ad0,
            creature_byte_130(e, Ptr::new(creature))
        )
    {
        return true;
    }

    // Three float getters compared via `FSTP QWORD` + `FLD QWORD` + `FUCOMPP` (unordered = different).
    let mine_134 = f64::from(typed_call!(
        magic::FAMILY,
        0x0082_1640,
        magic::fields::magicshaderhiteffect_read_f32_at_134(e, this)
    ));
    let theirs_134 = f64::from(typed_call!(
        magic::FAMILY,
        0x0082_1640,
        magic::fields::magicshaderhiteffect_read_f32_at_134(e, Ptr::new(creature))
    ));
    #[allow(clippy::float_cmp)]
    if mine_134 != theirs_134 {
        return true;
    }

    let mine_13c = f64::from(typed_call!(
        cell_refs::FAMILY,
        0x0056_7470,
        cell_refs::refr_ownership::base_scale(e, base)
    ));
    let theirs_13c = f64::from(typed_call!(
        cell_refs::FAMILY,
        0x0056_7470,
        cell_refs::refr_ownership::base_scale(e, creature)
    ));
    #[allow(clippy::float_cmp)]
    if mine_13c != theirs_13c {
        return true;
    }

    let mine_138 = f64::from(typed_call!(
        magic::FAMILY,
        0x0082_1660,
        magic::fields::magicshaderhiteffect_read_f32_at_138(e, this)
    ));
    let theirs_138 = f64::from(typed_call!(
        magic::FAMILY,
        0x0082_1660,
        magic::fields::magicshaderhiteffect_read_f32_at_138(e, Ptr::new(creature))
    ));
    #[allow(clippy::float_cmp)]
    if mine_138 != theirs_138 {
        return true;
    }

    let v58_mine = e.vcall(base + 0x30, 0x58, &args![]).u32();
    if v58_mine != e.vcall(creature + 0x30, 0x58, &args![]).u32() {
        return true;
    }
    for slot in [0x188u32, 0x180] {
        let v_mine = e.vcall(base, slot, &args![]).u32();
        if v_mine != e.vcall(creature, slot, &args![]).u32() {
            return true;
        }
    }
    let w9c_mine = typed_call!(
        ai::FAMILY,
        0x009c_0070,
        ai::projectile::fn_009c0070(e, this)
    );
    if w9c_mine
        != typed_call!(
            ai::FAMILY,
            0x009c_0070,
            ai::projectile::fn_009c0070(e, Ptr::new(creature))
        )
    {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0046_1580,
        methods::tesdatahandler_get_offset(e, Ptr::new(base + 0x30), 0x100)
    ) {
        let mine_obj = typed_call!(
            FAMILY,
            0x005f_91d0,
            methods::tescreature_query_form_flags_test_2(e, this)
        );
        let theirs_obj = typed_call!(
            FAMILY,
            0x005f_91d0,
            methods::tescreature_query_form_flags_test_2(e, Ptr::new(creature))
        );
        if mine_obj != 0 {
            if theirs_obj == 0 {
                return true;
            }
            if typed_call!(
                FAMILY,
                0x005f_06f0,
                run_005e::creature_sounds_compare(e, word_as(mine_obj), theirs_obj)
            ) {
                return true;
            }
        } else if theirs_obj != 0 {
            return true;
        }
    } else {
        let w_mine = typed_call!(
            FAMILY,
            0x005f_9100,
            methods::tescreature_query_form_flags_test(e, this)
        );
        if w_mine
            != typed_call!(
                FAMILY,
                0x005f_9100,
                methods::tescreature_query_form_flags_test(e, Ptr::new(creature))
            )
        {
            return true;
        }
    }
    let w14c_mine = typed_call!(FAMILY, 0x005f_9b30, creature_word_14c(e, this));
    if w14c_mine
        != typed_call!(
            FAMILY,
            0x005f_9b30,
            creature_word_14c(e, Ptr::new(creature))
        )
    {
        return true;
    }
    let paired_mine = typed_call!(
        ai::FAMILY,
        0x005f_9b50,
        ai::fields::middle_high_process_get_commanding_actor(e, this)
    );
    paired_mine
        != typed_call!(
            ai::FAMILY,
            0x005f_9b50,
            ai::fields::middle_high_process_get_commanding_actor(e, Ptr::new(creature))
        )
}

// Typed from 00600ab0
/// Writes `value` into the 32-bit field at `this + 0x14`.
pub fn set_word_14(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x14, value);
}

// Typed from 00600b90
/// Destroys a `NiTArray<TESIdleForm*>` by setting vtable `0104a060` and freeing `m_pBase`.
pub fn idle_array_destruct(e: &mut Engine, this: Ptr<NiTArray>) {
    e.mem.set_u32(this.addr(), IDLE_ARRAY_VTABLE);
    let base = e.get(this, NiTArray::m_pBase);
    typed_call!(
        dispatch::FAMILY,
        0x004e_de70,
        dispatch::forward::forward_free(e, base)
    );
}

// Typed from 00600bc0
/// Compacts a `NiTArray<TESIdleForm*>`, packing non-null pointers into a shrunk allocation.
pub fn idle_array_compact(e: &mut Engine, this: Ptr<NiTArray>) {
    let used = e.get(this, NiTArray::m_usESize);
    if used == e.get(this, NiTArray::m_usSize) {
        return;
    }
    if used != 0 {
        let mut to: u16 = 0;
        let mut from: u16 = 0;
        while from < e.get(this, NiTArray::m_usSize) {
            let base = e.get(this, NiTArray::m_pBase);
            let element = e.mem.u32(base + u32::from(from) * 4);
            if element != 0 {
                let target = base + u32::from(to) * 4;
                if e.mem.u32(target) != element {
                    e.mem.set_u32(target, element);
                }
                to = to.wrapping_add(1);
            }
            from = from.wrapping_add(1);
        }
    }
    let old = e.get(this, NiTArray::m_pBase);
    let used = e.get(this, NiTArray::m_usESize);
    e.set(this, NiTArray::m_usSize, used);
    let size = e.get(this, NiTArray::m_usSize);
    e.set(this, NiTArray::m_usMaxSize, size);
    let capacity = e.get(this, NiTArray::m_usMaxSize);
    if capacity > 0 {
        let block = typed_call!(
            FAMILY,
            0x0096_afc0,
            methods::allocate_words(e, u32::from(capacity))
        )
        .addr();
        e.set(this, NiTArray::m_pBase, block);
        let mut index: u16 = 0;
        while index < e.get(this, NiTArray::m_usSize) {
            let element = e.mem.u32(old + u32::from(index) * 4);
            let base = e.get(this, NiTArray::m_pBase);
            e.mem.set_u32(base + u32::from(index) * 4, element);
            index = index.wrapping_add(1);
        }
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    typed_call!(
        dispatch::FAMILY,
        0x004e_de70,
        dispatch::forward::forward_free(e, old)
    );
}

// Typed from 00601370
/// `TESNPC` scalar deleting destructor: runs `006013c0` and frees `this` when bit 0 of `flags` is set.
pub fn tesnpc_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0060_13c0, tesnpc_destruct_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 006013a0
/// Destroys the `FaceGenUndo` `NiTArray` member at `this` via `0060b9b0`.
pub fn tesnpc_facegen_array_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0060_b9b0, lifecycle::tesnpc_destruct(e, this));
}

// Typed from 006013c0
/// `TESNPC` destructor: restores 15 vtables, tears down members and runs base destructor `005f77b0`.
pub fn tesnpc_destruct_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, vtable) in TESNPC_VTABLES {
        e.mem.set_u32(base + offset, vtable);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1750,
        crate::forms::actor_inventory::clear_npc_face(e, crate::word_as(this))
    );
    if typed_call!(
        FAMILY,
        0x0046_1580,
        methods::tesdatahandler_get_offset(e, Ptr::new(base + 0x30), 4)
    ) {
        e.with_stack(4, |e, form| {
            e.mem.set_u32(form.addr(), base);
            typed_call!(
                ai::FAMILY,
                0x0090_5330,
                ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    Ptr::new(NPC_REGISTRY_OBJECT),
                    form
                )
            );
        });
    }
    typed_call!(
        FAMILY,
        0x0060_13a0,
        tesnpc_facegen_array_destruct(e, Ptr::new(base + 0x1fc))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + 0x1dc))
    );
    for offset in [0x1ccu32, 0x1c8, 0x1c4] {
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(base + offset))
        );
    }
    typed_call!(
        crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(base + 0x134),
            0x20,
            4,
            0x0044_9680
        )
    );
    typed_call!(
        FAMILY,
        0x005f_77b0,
        component_queries::tes_actor_base_destruct(e, this)
    );
}

// Typed from 00602170
/// Returns `this + 0x1dc`.
pub fn member_at_1dc(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x1dc)
}

// Typed from 00619a70
/// Reads the 16-bit word at `this + 0x20`.
pub fn topic_info_word_20(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0x20)
}

// Typed from 00619a90
/// Resets each non-null info in `this`'s quest array whose flag bit 2 and `00619b40` both hold.
pub fn topic_reset_quest_infos(e: &mut Engine, this: Ptr, quest: u32) {
    let array = typed_call!(FAMILY, 0x0061_9f70, topic_quest_infos(e, this, quest));
    if array == 0 {
        return;
    }
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    let mut index = 0u32;
    while index < count {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let info = e.mem.u32(element);
        if info != 0
            && typed_call!(
                FAMILY,
                0x0061_9b20,
                topic_info_flag_bit_2(e, Ptr::new(info))
            )
            && typed_call!(
                magic::FAMILY,
                0x0061_9b40,
                magic::fields::bs_temp_effect_debris_get_is_foreground_effect(e, Ptr::new(info))
            ) != 0
        {
            typed_call!(
                FAMILY,
                0x0061_f280,
                topic_info_clear_said_once(e, Ptr::new(info))
            );
        }
        index += 1;
    }
}

// Typed from 00619b20
/// Tests bit 2 (`0x04`) of the byte at `this + 0x25`.
pub fn topic_info_flag_bit_2(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x25) & 4 != 0
}

// Typed from 00619b60
/// Runs `topic_reset_quest_infos` for `quest` across every topic in `TESDataHandler`'s topic list.
pub fn reset_all_topics_for_quest(e: &mut Engine, quest: u32) {
    if quest == 0 {
        return;
    }
    let handler: u32 = e.global(DATA_HANDLER_GLOBAL);
    let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0046_12e0,
        engine_core::typed::shared::address_plus_108(e, crate::word_as(handler))
    ))
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let topic = e.mem.u32(item);
        typed_call!(
            FAMILY,
            0x0061_9a90,
            topic_reset_quest_infos(e, Ptr::new(topic), quest)
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00619bc0
/// Checks whether `this` has a per-quest entry for `quest` (requiring non-empty infos when `flag != 0`).
pub fn topic_has_quest_entry(e: &mut Engine, this: Ptr, quest: u32, flag: u8) -> bool {
    if quest == 0 {
        return false;
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    loop {
        if node == 0 {
            return false;
        }
        if actor_base_data::node_item(e, node) == 0 {
            return false;
        }
        let entry = actor_base_data::node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if e.mem.u32(entry) == quest {
            let infos = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
            );
            let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos));
            return count > 0 || flag == 0;
        }
    }
}

// Typed from 00619c50
/// Finds the per-quest entry in `this` whose info array contains `info`, or 0.
pub fn topic_find_entry_for_info(e: &mut Engine, this: Ptr, info: u32) -> u32 {
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    loop {
        if node == 0 {
            return 0;
        }
        if actor_base_data::node_item(e, node) == 0 {
            return 0;
        }
        let entry = actor_base_data::node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let infos = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
        );
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos));
        let mut index = 0u32;
        while index < count {
            if e.call(ENTRY_INFO, &args![entry, index]).u32() == info {
                return entry;
            }
            index += 1;
        }
    }
}

// Typed from 00619d00
/// Finds the quest owning `info` under `this`, redirecting through `GetTopic(1, 5)` when flag bit 0 is set.
pub fn topic_find_quest_for_info(e: &mut Engine, this: Ptr, info: u32) -> u32 {
    if info == 0 {
        return 0;
    }
    if typed_call!(FAMILY, 0x0061_9df0, topic_flag_bit_0(e, this)) {
        let topic = typed_call!(
            FAMILY,
            0x0061_a2d0,
            record_values::tes_topic_get_topic(e, REDIRECT_KIND, REDIRECT_INDEX)
        );
        return typed_call!(
            FAMILY,
            0x0061_9d00,
            topic_find_quest_for_info(e, topic, info)
        );
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    loop {
        if node == 0 {
            return 0;
        }
        if actor_base_data::node_item(e, node) == 0 {
            return 0;
        }
        let entry = actor_base_data::node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let infos = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
        );
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos));
        let mut index = 0u32;
        while index < count {
            if e.call(ENTRY_INFO, &args![entry, index]).u32() == info {
                return e.mem.u32(entry);
            }
            index += 1;
        }
    }
}

// Typed from 00619df0
/// Tests bit 0 (`0x01`) of the byte at `this + 0x25`.
pub fn topic_flag_bit_0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x25)) & 1 != 0
}

// Typed from 00619f70
/// Returns the info array (`+4`) of `this`'s first per-quest entry matching `quest` (with `+0x2c == 0` when null).
pub fn topic_quest_infos(e: &mut Engine, this: Ptr, quest: u32) -> u32 {
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    while node != 0 {
        if actor_base_data::node_item(e, node) == 0 {
            break;
        }
        let entry = actor_base_data::node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if e.mem.u32(entry) == quest && (quest != 0 || e.mem.u32(entry + 0x2c) == 0) {
            return engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
            );
        }
    }
    0
}

// Typed from 00619fe0
/// Assigns each non-null info in `array` its low 16-bit array index via `0061f340`.
pub fn topic_index_infos(e: &mut Engine, array: Ptr) {
    if array.is_null() {
        return;
    }
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    let mut index = 0u32;
    while index < count {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let element = e.mem.u32(at);
        if element != 0 {
            #[allow(clippy::cast_possible_truncation)]
            let low = index as u16;
            typed_call!(
                FAMILY,
                0x0061_f340,
                topic_info_set_word_20(e, Ptr::new(element), low)
            );
        }
        index += 1;
    }
}

// Typed from 0061a040
/// Populates missing default `TESTopic` entries across all 8 kind tables, honoring JohnnyGuitar seam `0061a243`.
pub fn create_default_topics(e: &mut Engine) {
    e.with_stack(4, |e, timer| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, timer, 0x35, 1, TESTOPIC_SOURCE_FILE, 0x1573)
        );
        for kind in 0..TOPIC_KINDS {
            let mut index = 0i32;
            while index < default_topic_count(e, kind) {
                let entry = default_topic_entry(e, kind, index as u32);
                if e.mem.u32(entry) == 0 {
                    let block =
                        typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x48))
                            .addr();
                    let topic = if block != 0 {
                        typed_call!(
                            FAMILY,
                            0x0061_8580,
                            lifecycle::tes_form_construct(e, Ptr::new(block), kind)
                        )
                        .addr()
                    } else {
                        0
                    };
                    e.mem
                        .set_u32(default_topic_entry(e, kind, index as u32), topic);

                    let entry = default_topic_entry(e, kind, index as u32);
                    let word = e.mem.u32(entry + 4);
                    let topic = e.mem.u32(entry);
                    e.vcall(topic, 0x128, &args![word, 1u32]);

                    let entry = default_topic_entry(e, kind, index as u32);
                    let name = e.mem.u32(entry + 8);
                    let topic = e.mem.u32(entry);
                    e.vcall(topic, 0x134, &args![name]);

                    let entry = default_topic_entry(e, kind, index as u32);
                    let name = e.mem.u32(entry + 8);
                    let text = typed_call!(
                        FAMILY,
                        0x0046_4f30,
                        fields::tesdatahandler_return_self(e, name);
                        words name;
                        unused 0u32
                    );
                    let entry = default_topic_entry(e, kind, index as u32);
                    let topic = e.mem.u32(entry);
                    typed_call!(
                        FAMILY,
                        0x0048_9100,
                        lifecycle::tessoundfile_set_sound_file(
                            e,
                            Ptr::new(topic + 0x18),
                            Ptr::new(text)
                        )
                    );

                    let entry = default_topic_entry(e, kind, index as u32);
                    let topic = e.mem.u32(entry);
                    let handler = e.mem.u32(DATA_HANDLER_GLOBAL);
                    typed_call!(
                        FAMILY,
                        0x0046_1780,
                        lifecycle::tesdatahandler_query_topic_list_function(
                            e,
                            Ptr::new(handler),
                            topic
                        )
                    );

                    if e.site(0x0061_a243, &[]).is_none() {
                        let entry = default_topic_entry(e, kind, index as u32);
                        let topic = e.mem.u32(entry);
                        let name = e.mem.u32(entry + 8);
                        let map = e.mem.u32(EDITOR_ID_MAP_GLOBAL);
                        typed_call!(
                            scene::FAMILY,
                            0x0047_0200,
                            scene::string_maps::set_at(e, Ptr::new(map), name, topic)
                        );
                    }
                }
                index += 1;
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, timer)
        );
    });
}

// Typed from 0061a270
/// Nulls the topic pointer slot of every entry in all 8 default-topic tables.
pub fn clear_default_topics(e: &mut Engine) {
    for kind in 0..TOPIC_KINDS {
        let mut index = 0i32;
        while index < default_topic_count(e, kind) {
            let entry = default_topic_entry(e, kind, index as u32);
            e.mem.set_u32(entry, 0);
            index += 1;
        }
    }
}

// Typed from 0061b9d0
/// Forwards `time` to CRT `__time64` (`00ecadda`) and returns the 64-bit timestamp.
pub fn time64_wrapper(e: &mut Engine, time: Ptr) -> u64 {
    typed_call!(crt::FAMILY, 0x00ec_adda, crt::runtime::time64(e, time))
}

// Typed from 0061ba10
/// Sorts per-quest entries across matching topics in `TESDataHandler`'s list, stopping on false.
pub fn sort_topics_for_quest(e: &mut Engine, filter: u32) -> bool {
    let mut ok = true;
    let owner: u32 = e.global(DATA_HANDLER_GLOBAL);
    let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0046_12e0,
        engine_core::typed::shared::address_plus_108(e, crate::word_as(owner))
    ))
    .u32();
    while node != 0 {
        if actor_base_data::node_item(e, node) == 0 || !ok {
            break;
        }
        let runs = if filter != 0 {
            let item = actor_base_data::node_item(e, node);
            typed_call!(
                FAMILY,
                0x0061_9bc0,
                topic_has_quest_entry(e, Ptr::new(item), filter, 0)
            )
        } else {
            true
        };
        if runs {
            let item = actor_base_data::node_item(e, node);
            ok = typed_call!(
                FAMILY,
                0x0061_ba90,
                topic_sort_quest_entries(e, Ptr::new(item))
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    ok
}

// Typed from 0061ba90
/// Calls vtable `+0x88` on `this`, then bubble-sorts its per-quest list descending by `005c3bd0` key.
pub fn topic_sort_quest_entries(e: &mut Engine, this: Ptr) -> bool {
    e.vcall(this.addr(), 0x88, &args![]);
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    let count = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    );
    let mut pass = 0i32;
    while pass < count.wrapping_sub(1) {
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x005d_8a70,
            engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
        );
        while node != 0 && actor_base_data::node_item(e, node) != 0 {
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) != 0 {
                let first = actor_base_data::node_item(e, node);
                let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let second = actor_base_data::node_item(e, next);
                if first != 0 && second != 0 {
                    let first_key = quest_entry_key(e, first);
                    let second_key = quest_entry_key(e, second);
                    if second_key > first_key {
                        e.with_stack(8, |e, locals| {
                            e.mem.set_u32(locals.addr(), second);
                            e.mem.set_u32(locals.addr() + 4, first);
                            typed_call!(
                                interface::FAMILY,
                                0x0072_6c60,
                                interface::small_units::fn_00726c60(
                                    e,
                                    Ptr::new(node),
                                    locals.addr()
                                )
                            );
                            let next =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                            typed_call!(
                                interface::FAMILY,
                                0x0072_6c60,
                                interface::small_units::fn_00726c60(
                                    e,
                                    Ptr::new(next),
                                    locals.addr() + 4
                                )
                            );
                        });
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        pass = pass.wrapping_add(1);
    }
    true
}

// Typed from 0061bbd0
/// Virtual wrapper forwarding `kind` to `0061bbf0`.
pub fn form_kind_is_46_member(e: &mut Engine, _this: Ptr, kind: u8) -> bool {
    typed_call!(FAMILY, 0x0061_bbf0, form_kind_is_46(e, kind))
}

// Typed from 0061bbf0
/// Returns `true` iff `kind == 0x46`.
pub fn form_kind_is_46(_e: &mut Engine, kind: u8) -> bool {
    kind == 0x46
}

// Typed from 0061bc10
/// Compacts a `NiTLargeArray` and inserts `value` at `index`, growing via `SetAtGrow` or `SetSize`.
pub fn large_array_insert(e: &mut Engine, this: Ptr<NiTLargeArray>, index: u32, value: u32) {
    typed_call!(FAMILY, 0x0061_bdc0, large_array_compact(e, this));
    if index > e.get(this, NiTLargeArray::m_uiSize) {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), value);
            typed_call!(
                dispatch::FAMILY,
                0x0086_4240,
                dispatch::operations::set_at_grow_query_array_set_at(
                    e,
                    Ptr::new(this.addr()),
                    index,
                    slot
                )
            );
        });
        return;
    }
    let needed = e.get(this, NiTLargeArray::m_uiSize).wrapping_add(1);
    if e.get(this, NiTLargeArray::m_uiMaxSize) < needed {
        let grow_by = e.get(this, NiTLargeArray::m_uiGrowBy);
        typed_call!(
            dispatch::FAMILY,
            0x0086_4280,
            dispatch::unplaced_b_g2::large_array_set_size(
                e,
                Ptr::new(this.addr()),
                needed.wrapping_add(grow_by)
            )
        );
    }
    let size = e.get(this, NiTLargeArray::m_uiSize);
    let base = e.get(this, NiTLargeArray::m_pBase);
    let from = base.wrapping_add(index.wrapping_mul(4));
    typed_call!(
        crt::FAMILY,
        0x00ec_7230,
        crt::mem::memmove(
            e,
            from.wrapping_add(4),
            from,
            size.wrapping_sub(index).wrapping_mul(4)
        )
    );
    let size = e.get(this, NiTLargeArray::m_uiSize).wrapping_add(1);
    e.set(this, NiTLargeArray::m_uiSize, size);
    e.set(this, NiTLargeArray::m_uiESize, size);
    let base = e.get(this, NiTLargeArray::m_pBase);
    e.mem
        .set_u32(base.wrapping_add(index.wrapping_mul(4)), value);
}

// Typed from 0061bcd0
/// Runs empty body `00483710` on `this`, then assigns the empty string `01011584` via `00619010`.
pub fn topic_clear_text(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr())
    );
    typed_call!(
        dispatch::FAMILY,
        0x0061_9010,
        dispatch::forward::run_forward_to_member_string_set(e, this, Ptr::new(EMPTY_STRING))
    );
}

// Typed from 0061bcf0
/// Destroys a `NiTLargeArray<TESTopicInfo*>` by restoring vtable `0104d448` and freeing `m_pBase`.
pub fn large_array_destruct(e: &mut Engine, this: Ptr<NiTLargeArray>) {
    e.mem.set_u32(this.addr(), TOPIC_INFO_LARGE_ARRAY_VTABLE);
    let base = e.get(this, NiTLargeArray::m_pBase);
    typed_call!(
        dispatch::FAMILY,
        0x004e_de70,
        dispatch::forward::forward_free(e, base)
    );
}

// Typed from 0061bd20
/// `NiTLargeArray::SetAt`: writes `*element` at `index` and updates `m_uiSize` and `m_uiESize`.
pub fn large_array_set_at(e: &mut Engine, this: Ptr<NiTLargeArray>, index: u32, element: Ptr) {
    let slot_of = |e: &Engine| {
        e.get(this, NiTLargeArray::m_pBase)
            .wrapping_add(index.wrapping_mul(4))
    };
    if index < e.get(this, NiTLargeArray::m_uiSize) {
        if e.mem.u32(element.addr()) == 0 {
            if e.mem.u32(slot_of(e)) != 0 {
                let present = e.get(this, NiTLargeArray::m_uiESize);
                e.set(this, NiTLargeArray::m_uiESize, present.wrapping_sub(1));
            }
        } else if e.mem.u32(slot_of(e)) == 0 {
            let present = e.get(this, NiTLargeArray::m_uiESize);
            e.set(this, NiTLargeArray::m_uiESize, present.wrapping_add(1));
        }
    } else {
        e.set(this, NiTLargeArray::m_uiSize, index.wrapping_add(1));
        if e.mem.u32(element.addr()) != 0 {
            let present = e.get(this, NiTLargeArray::m_uiESize);
            e.set(this, NiTLargeArray::m_uiESize, present.wrapping_add(1));
        }
    }
    let value = e.mem.u32(element.addr());
    let slot = slot_of(e);
    e.mem.set_u32(slot, value);
}

// Typed from 0061bdc0
/// Compacts a `NiTLargeArray` to `m_uiESize` words, reallocating when non-empty and freeing the old buffer.
pub fn large_array_compact(e: &mut Engine, this: Ptr<NiTLargeArray>) {
    if e.get(this, NiTLargeArray::m_uiESize) == e.get(this, NiTLargeArray::m_uiSize) {
        return;
    }
    if e.get(this, NiTLargeArray::m_uiESize) != 0 {
        let mut kept = 0u32;
        let mut i = 0u32;
        while i < e.get(this, NiTLargeArray::m_uiSize) {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let word = e.mem.u32(base.wrapping_add(i.wrapping_mul(4)));
            if word != 0 {
                let target = base.wrapping_add(kept.wrapping_mul(4));
                if e.mem.u32(target) != word {
                    e.mem.set_u32(target, word);
                }
                kept = kept.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    let old = e.get(this, NiTLargeArray::m_pBase);
    let present = e.get(this, NiTLargeArray::m_uiESize);
    e.set(this, NiTLargeArray::m_uiSize, present);
    e.set(this, NiTLargeArray::m_uiMaxSize, present);
    let capacity = e.get(this, NiTLargeArray::m_uiMaxSize);
    if capacity == 0 {
        e.set(this, NiTLargeArray::m_pBase, 0);
    } else {
        let block = typed_call!(FAMILY, 0x0096_afc0, methods::allocate_words(e, capacity)).addr();
        e.set(this, NiTLargeArray::m_pBase, block);
        let mut i = 0u32;
        while i < e.get(this, NiTLargeArray::m_uiSize) {
            let word = e.mem.u32(old.wrapping_add(i.wrapping_mul(4)));
            let base = e.get(this, NiTLargeArray::m_pBase);
            e.mem.set_u32(base.wrapping_add(i.wrapping_mul(4)), word);
            i = i.wrapping_add(1);
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x004e_de70,
        dispatch::forward::forward_free(e, old)
    );
}

// Typed from 0061bf50
/// Destroys `BSSimpleArray<INFO_LINK_ELEMENT, 1024>` by setting vtable `0104d458` and releasing buffer.
pub fn info_link_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), INFO_LINK_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 0061c090
/// Scalar deleting destructor for `NiTLargeArray<TESTopicInfo*>`: runs `0061bcf0` and deletes if bit 0 set.
pub fn large_array_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_bcf0, large_array_destruct(e, word_as(this)));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0061c0c0
/// Scalar deleting destructor for `NiTLargePrimitiveArray<TESTopicInfo*>`: runs `00618940` and deletes if bit 0 set.
pub fn large_primitive_array_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0061_8940,
        dispatch::forward::run_forward(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0061f220
/// Marks a topic info said (`+0x22 = 1`, vtable `+0x48(0x80000000)`) unless flag bit 4 is set.
pub fn topic_info_mark_said(e: &mut Engine, this: Ptr) {
    if !typed_call!(FAMILY, 0x0061_f260, topic_info_flag_bit_4(e, this)) {
        e.mem.set_u8(this.addr().wrapping_add(0x22), 1);
        e.vcall(this.addr(), 0x48, &args![0x8000_0000u32]);
    }
}

// Typed from 0061f260
/// Tests bit 4 (`0x10`) of the byte at `this + 0x25`.
pub fn topic_info_flag_bit_4(e: &mut Engine, this: Ptr) -> bool {
    i32::from(e.mem.i8(this.addr().wrapping_add(0x25))) & 0x10 != 0
}

// Typed from 0061f280
/// Clears byte `+0x22` and invokes vtable `+0x4c` with `0x80000000`.
pub fn topic_info_clear_said_once(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x22, 0);
    e.vcall(this.addr(), 0x4c, &args![0x8000_0000u32]);
}

// Typed from 0061f2b0
/// Looks up the difficulty game setting word for `*(this + 0x44)` in `1..=5`, or `u32::MAX`.
pub fn topic_info_difficulty_threshold(e: &mut Engine, this: Ptr) -> u32 {
    let setting = match e.mem.u32(this.addr() + 0x44).wrapping_sub(1) {
        0 => 0x011c_c06c,
        1 => 0x011c_c03c,
        2 => 0x011c_c058,
        3 => 0x011c_c024,
        4 => 0x011c_bf54,
        _ => return u32::MAX,
    };
    let slot = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.u32(slot)
}

// Typed from 0061f340
/// Writes `value` to the 16-bit field at `this + 0x20`.
pub fn topic_info_set_word_20(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr().wrapping_add(0x20), value);
}

// Typed from 0061f360
/// Inserts `value` into `list` in descending unsigned order without duplicates.
pub fn list_insert_ordered(e: &mut Engine, value: u32, list: Ptr) {
    if value == 0 || list.is_null() {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            super::unplaced_a_005::prepend(e, list, slot);
            return;
        }
        let mut node = list.addr();
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                return;
            }
            let item = actor_base_data::node_item(e, node);
            let current = e.mem.u32(slot.addr());
            if item == current {
                return;
            }
            if typed_call!(FAMILY, 0x0061_f420, u32_less(e, item, current)) {
                super::unplaced_a_005::prepend(e, node, slot);
                return;
            }
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) == 0 {
                typed_call!(
                    ai::FAMILY,
                    0x0090_5820,
                    ai::actor_state::highprocess_update_operator_new(e, Ptr::new(node), slot)
                );
                return;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 0061f420
/// Returns `a < b` (unsigned 32-bit comparison).
pub fn u32_less(_e: &mut Engine, a: u32, b: u32) -> bool {
    a < b
}

// Typed from 0061f440
/// Forwards `this` to `0061cad0` to clear a topic info response list.
pub fn topic_info_clear_responses(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_cad0,
        crate::forms::topic_info::clear_responses(e, crate::word_as(this))
    );
}

// Typed from 00642660
/// Writes `value` into `(row, column)` of a 3x3 row-major float matrix at `this`, quieting sNaNs.
pub fn matrix3_set_entry(e: &mut Engine, this: Ptr, row: u32, column: u32, value: f32) {
    let address = row
        .wrapping_mul(0xc)
        .wrapping_add(this.addr())
        .wrapping_add(column.wrapping_mul(4));
    e.mem.set_u32(address, x87_quiet_bits(value.to_bits()));
}

/// The 48 `unplaced-a-006` functions registered in the `forms` family.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_9820, creature_copy(Ptr, u32)),
        entry!(0x005f_9ad0, creature_byte_130(Ptr) -> u8),
        entry!(0x005f_9af0, creature_set_byte_130(Ptr, u8)),
        entry!(0x005f_9b10, creature_set_float_138(Ptr, f32)),
        entry!(0x005f_9b30, creature_word_14c(Ptr) -> u32),
        entry!(0x005f_9b70, creature_member_12c(Ptr) -> Ptr),
        entry!(0x005f_9b90, creature_compare(Ptr, Ptr) -> bool),
        entry!(0x0060_0ab0, set_word_14(Ptr, u32)),
        entry!(0x0060_0b90, idle_array_destruct(Ptr<NiTArray>)),
        entry!(0x0060_0bc0, idle_array_compact(Ptr<NiTArray>)),
        entry!(0x0060_1370, tesnpc_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0060_13a0, tesnpc_facegen_array_destruct(Ptr)),
        entry!(0x0060_13c0, tesnpc_destruct_body(Ptr)),
        entry!(0x0060_2170, member_at_1dc(Ptr) -> u32),
        entry!(0x0061_9a70, topic_info_word_20(Ptr) -> u16),
        entry!(0x0061_9a90, topic_reset_quest_infos(Ptr, u32)),
        entry!(0x0061_9b20, topic_info_flag_bit_2(Ptr) -> bool),
        entry!(0x0061_9b60, reset_all_topics_for_quest(u32)),
        entry!(0x0061_9bc0, topic_has_quest_entry(Ptr, u32, u8) -> bool),
        entry!(0x0061_9c50, topic_find_entry_for_info(Ptr, u32) -> u32),
        entry!(0x0061_9d00, topic_find_quest_for_info(Ptr, u32) -> u32),
        entry!(0x0061_9df0, topic_flag_bit_0(Ptr) -> bool),
        entry!(0x0061_9f70, topic_quest_infos(Ptr, u32) -> u32),
        entry!(0x0061_9fe0, topic_index_infos(Ptr)),
        entry!(0x0061_a040, create_default_topics()),
        entry!(0x0061_a270, clear_default_topics()),
        entry!(0x0061_b9d0, time64_wrapper(Ptr) -> u64),
        entry!(0x0061_ba10, sort_topics_for_quest(u32) -> bool),
        entry!(0x0061_ba90, topic_sort_quest_entries(Ptr) -> bool),
        entry!(0x0061_bbd0, form_kind_is_46_member(Ptr, u8) -> bool),
        entry!(0x0061_bbf0, form_kind_is_46(u8) -> bool),
        entry!(0x0061_bc10, large_array_insert(Ptr<NiTLargeArray>, u32, u32)),
        entry!(0x0061_bcd0, topic_clear_text(Ptr)),
        entry!(0x0061_bcf0, large_array_destruct(Ptr<NiTLargeArray>)),
        entry!(0x0061_bd20, large_array_set_at(Ptr<NiTLargeArray>, u32, Ptr)),
        entry!(0x0061_bdc0, large_array_compact(Ptr<NiTLargeArray>)),
        entry!(0x0061_bf50, info_link_array_destruct(Ptr)),
        entry!(0x0061_c090, large_array_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0061_c0c0, large_primitive_array_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0061_f220, topic_info_mark_said(Ptr)),
        entry!(0x0061_f260, topic_info_flag_bit_4(Ptr) -> bool),
        entry!(0x0061_f280, topic_info_clear_said_once(Ptr)),
        entry!(0x0061_f2b0, topic_info_difficulty_threshold(Ptr) -> u32),
        entry!(0x0061_f340, topic_info_set_word_20(Ptr, u16)),
        entry!(0x0061_f360, list_insert_ordered(u32, Ptr)),
        entry!(0x0061_f420, u32_less(u32, u32) -> bool),
        entry!(0x0061_f440, topic_info_clear_responses(Ptr)),
        entry!(0x0064_2660, matrix3_set_entry(Ptr, u32, u32, f32)),
    ]
}
