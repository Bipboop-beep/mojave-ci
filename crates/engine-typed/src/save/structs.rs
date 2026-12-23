//! `BGSSaveLoadStatsMap` and the save structs around it (`fallout_misc/bgssaveloadstructs.rs`):
//! the form-type index tables, the stats map's constructor/destructor and report, the
//! `SavedFormData` records and the `NiTMap` that holds them.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`. Integer and pointer work only: the one float
//! (the report's average) is worked out in `f64` and rounded to `f32`, as the x87 stores it.

use super::FAMILY;
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, Engine};

/// The byte table `008535e0` fills: `0x79` bytes at `011de360`, indexed by
/// the values of the dword table at `011a2428`.
const INDEX_BYTES: u32 = 0x011d_e360;
/// The number of entries of the dword table, kept in a global the loop
/// re-reads every pass.
const INDEX_COUNT: u32 = 0x011d_e3e0;
/// The dword table at `011a2428`.
const INDEX_OFFSETS: u32 = 0x011a_2428;

// Typed from 008535e0
#[allow(clippy::cast_possible_truncation)] // The index byte, as the exe stores it.
pub fn fn_008535e0(e: &mut Engine) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(INDEX_BYTES),
            crate::word_as(0xffu32),
            0x79u32
        )
    );
    e.set_global::<u32>(INDEX_COUNT, 0x37);
    let mut i = 0u32;
    while i < e.global::<u32>(INDEX_COUNT) {
        let offset = e.mem.u32(INDEX_OFFSETS.wrapping_add(i.wrapping_mul(4)));
        e.mem.set_u8(offset.wrapping_add(INDEX_BYTES), i as u8);
        i += 1;
    }
}

// Typed from 00853640
pub fn fn_00853640(e: &mut Engine, this: Ptr) -> u32 {
    let index = (e.mem.u8(this.addr()) & 0x3f) as u32;
    e.mem.u32(INDEX_OFFSETS.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00853670
pub fn bgs_save_load_form_info_set_form_type(e: &mut Engine, this: Ptr, form_type: u32) {
    let index = e.mem.u8(INDEX_BYTES.wrapping_add(form_type));
    if index as u32 >= e.global::<u32>(INDEX_COUNT) {
        let name = typed_call!(
            crate::forms::FAMILY,
            0x0046_12b0,
            crate::forms::unplaced_members::form_type_name(e, crate::word_as(form_type & 0xff))
        );
        e.call(0x00845cc0, &args![0x0108_0124u32, form_type, name]);
    }
    let old = e.mem.u8(this.addr());
    e.mem.set_u8(this.addr(), (old & 0xc0) | index);
}

// Typed from 00853dc0
pub fn fn_00853dc0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(0xc))
        .wrapping_sub(e.mem.u32(this.addr().wrapping_add(0x10)))
}

// Typed from 00853de0
pub fn fn_00853de0(e: &mut Engine, index: u32) -> u32 {
    let table = if index >= 1000 {
        0x011a_11fcu32
    } else {
        0x011a_216c
    };
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 008547f0
pub fn fn_008547f0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(8))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0xc)))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0x10)))
}

// Typed from 00854810
pub fn fn_00854810(e: &mut Engine, this: Ptr) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(0x104))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0x108)))
}

// Typed from 00854830
pub fn fn_00854830(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    for offset in [0, 4, 8, 0xc] {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    e.mem.set_u32(t.wrapping_add(0x10), 0xffff_ffff);
    e.mem.set_u32(t.wrapping_add(0x14), 0);
    this
}

// Typed from 00854880
pub fn fn_00854880(e: &mut Engine, this: Ptr, data: u32, overhead: u32, debug: u32) {
    let t = this.addr();
    for (offset, add) in [(4u32, data), (8, overhead), (0xc, debug)] {
        let sum = e.mem.u32(t.wrapping_add(offset)).wrapping_add(add);
        e.mem.set_u32(t.wrapping_add(offset), sum);
    }
    let count = e.mem.u32(t).wrapping_add(1);
    e.mem.set_u32(t, count);
    let all = data.wrapping_add(overhead).wrapping_add(debug);
    if all < e.mem.u32(t.wrapping_add(0x10)) {
        e.mem.set_u32(t.wrapping_add(0x10), all);
    }
    if all > e.mem.u32(t.wrapping_add(0x14)) {
        e.mem.set_u32(t.wrapping_add(0x14), all);
    }
}

// Typed from 00854900
pub fn fn_00854900(e: &mut Engine, this: Ptr) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(4))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(8)))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0xc)))
}

// Typed from 00854920
#[allow(clippy::cast_possible_truncation)] // The average stored as a float, as the x87 stores it.
pub fn fn_00854920(e: &mut Engine, this: Ptr) -> f32 {
    let total = typed_call!(FAMILY, 0x0085_4900, fn_00854900(e, this)) as f64;
    let count = e.mem.u32(this.addr()) as f64;
    if count == 0.0 {
        if total == 0.0 {
            return f32::from_bits(0xffc0_0000);
        }
        return f32::INFINITY;
    }
    (total / count) as f32
}

// Typed from 00854960
pub fn fn_00854960(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = typed_call!(FAMILY, 0x0085_47f0, fn_008547f0(e, first));
    let b = typed_call!(FAMILY, 0x0085_47f0, fn_008547f0(e, second));
    if a > b {
        -1
    } else {
        i32::from(a < b)
    }
}

// Typed from 00854af0
pub fn fn_00854af0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(this.addr().wrapping_add(4)))
    );
    this
}

// Typed from 00854b80
pub fn fn_00854b80(e: &mut Engine, this: Ptr, text: Ptr) {
    let file = e.mem.u32(this.addr().wrapping_add(0x18));
    if file != 0 {
        let length = typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(text))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(
                e,
                crate::word_as(file),
                crate::word_as(text),
                crate::word_as(length)
            )
        );
    }
}

// Typed from 00854bc0
pub fn fn_00854bc0(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = typed_call!(FAMILY, 0x0085_4810, fn_00854810(e, first));
    let b = typed_call!(FAMILY, 0x0085_4810, fn_00854810(e, second));
    if a > b {
        -1
    } else {
        i32::from(a < b)
    }
}

// Typed from 00854ce0
pub fn fn_00854ce0(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, FORM_MAP_BASE_VTABLE);
    e.mem.set_u32(t.wrapping_add(4), count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(count << 2))
    ))
    .u32();
    e.mem.set_u32(t.wrapping_add(8), buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(count << 2)
        )
    );
    this
}

// Typed from 00854d50
pub fn fn_00854d50(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FORM_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x0085_4db0, fn_00854db0(e, this));
}

// Typed from 00854db0
pub fn fn_00854db0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FORM_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr().wrapping_add(8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00854c80
pub fn fn_00854c80(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_4ce0, fn_00854ce0(e, this, count));
    e.mem.set_u32(this.addr(), FORM_MAP_VTABLE);
    this
}

// Typed from 00854cb0
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_4d50, fn_00854d50(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00854de0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_4db0, fn_00854db0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The vtable of `BGSSaveLoadStatsMap` (RTTI `.?AVBGSSaveLoadStatsMap@@`).
const STATS_MAP_VTABLE: u32 = 0x0108_0174;
/// The vtable of `NiTMap<ENUM_FORM_ID, BSSimpleList<SavedFormData*>*>`.
const FORM_MAP_VTABLE: u32 = 0x0108_0434;
/// The vtable of the `NiTMapBase<..>` that class derives from.
const FORM_MAP_BASE_VTABLE: u32 = 0x0108_0454;

/// Frees what a stats-map node list holds: each node's item is released
/// with `operator delete` (`00401030`), node after node (`00726070`).
fn free_list_items(e: &mut Engine, first_node: u32) {
    let mut node = first_node;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00853810
pub fn fn_00853810(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_4c80, fn_00854c80(e, this, 0x25));
    e.mem.set_u32(this.addr(), STATS_MAP_VTABLE);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.addr().wrapping_add(0x10))
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(0x18), 0);
    this
}

// Typed from 008538b0
pub fn fn_008538b0(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, STATS_MAP_VTABLE);
    let file = e.mem.u32(t.wrapping_add(0x18));
    if file != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
    e.with_stack(12, |e, locals| {
        let iter = locals.addr();
        let key = iter + 4;
        let list = iter + 8;
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        );
        e.mem.set_u32(iter, first);
        while e.mem.u32(iter) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(list, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(iter),
                    crate::word_as(key),
                    crate::word_as(list)
                )
            );
            let first_node = e.mem.u32(list);
            free_list_items(e, first_node);
        }
    });
    free_list_items(e, t.wrapping_add(0x10));
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(t.wrapping_add(0x10)))
    );
    typed_call!(FAMILY, 0x0085_4d50, fn_00854d50(e, this));
}

// Typed from 00853880
pub fn bgs_save_load_stats_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0085_38b0, fn_008538b0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008539e0
pub fn fn_008539e0(e: &mut Engine, this: Ptr) {
    let file = e.mem.u32(this.addr().wrapping_add(0x18));
    if file != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
    e.mem.set_u32(this.addr().wrapping_add(0x18), 0);
}

// Typed from 00854b10
pub fn fn_00854b10(e: &mut Engine, _this: Ptr, form: Ptr, mask: u32, buffer: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_7db0,
        crate::save::misc_small::fn_00847db0(e, crate::word_as(buffer))
    );
    let current = e.mem.u32(0x011d_e134);
    let version = typed_call!(
        crate::save::FAMILY,
        0x0085_1110,
        crate::save::manager::fn_00851110(e, crate::word_as(current))
    );
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ));
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ad0,
        crate::save::save_form_buffer::fn_00865ad0(
            e,
            crate::word_as(buffer),
            crate::word_as(form_id),
            crate::word_as(mask),
            crate::word_as(form_type),
            crate::word_as(version)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9c0,
        crate::forms::object::set_word_20(e, crate::word_as(buffer), crate::word_as(form))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_eb80,
        crate::save::initial_data::bgs_save_load_initial_data_save_initial_data(
            e,
            crate::word_as(buffer),
            crate::word_as(form),
            crate::word_as(mask)
        )
    );
    e.vcall(form.addr(), 0x54, &args![buffer]);
}

// Typed from 00854c10
pub fn fn_00854c10(e: &mut Engine, this: Ptr, name: u32, data_size: u32, debug_size: u32) {
    let record = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10cu32)
    )
    .addr();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(record),
            0x104u32,
            crate::word_as(name)
        )
    );
    e.mem.set_u32(record.wrapping_add(0x104), data_size);
    e.mem.set_u32(record.wrapping_add(0x108), debug_size);
    typed_call!(
        crate::magic::FAMILY,
        0x007a_7eb0,
        crate::magic::active_effect::bs_simple_list_active_effect_insert(
            e,
            crate::word_as(this.addr().wrapping_add(0x10)),
            crate::word_as(record),
            0x0085_4bc0u32
        )
    );
}

// Typed from 008536d0
pub fn saved_form_data_get_form_name(e: &mut Engine, this: Ptr, dst: Ptr, size: u32) {
    let form = e.mem.u32(this.addr().wrapping_add(0x14));
    if form == 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(dst),
                crate::word_as(size),
                engine_core::Ptr::new(0x0108_0164)
            )
        );
        return;
    }
    let object = if e.vcall(form, 0xf0, &args![]).bool() {
        form
    } else {
        0
    };
    let name = if object != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(object))
        )
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
        )
        .addr()
    };
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(dst),
            crate::word_as(size),
            crate::word_as(name)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(dst))
    ) == 0
    {
        let name = e.vcall(form, 0x130, &args![]).u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(dst),
                crate::word_as(size),
                crate::word_as(name)
            )
        );
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(dst))
    ) == 0
        && u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) == 0x46
    {
        let location = typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(form))
        );
        let name = e.vcall(location, 0x138, &args![]).u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(dst),
                crate::word_as(size),
                crate::word_as(name)
            )
        );
    }
}

// Typed from 008549b0
#[allow(clippy::too_many_arguments)]
pub fn fn_008549b0(
    e: &mut Engine,
    this: Ptr,
    form_id: u32,
    form: u32,
    map_key: u32,
    word_04: u32,
    data_size: u32,
    overhead_size: u32,
    debug_size: u32,
    version: u8,
) {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x19u32)
    )
    .addr();
    let record = if object != 0 {
        typed_call!(FAMILY, 0x0085_4af0, fn_00854af0(e, Ptr::new(object))).addr()
    } else {
        0
    };
    e.mem.set_u32(record, form_id);
    e.mem.set_u32(record.wrapping_add(0x14), form);
    e.mem.set_u32(record.wrapping_add(4), word_04);
    e.mem.set_u32(record.wrapping_add(8), data_size);
    e.mem.set_u32(record.wrapping_add(0xc), overhead_size);
    e.mem.set_u32(record.wrapping_add(0x10), debug_size);
    e.mem.set_u8(record.wrapping_add(0x18), version);
    let list = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, this, map_key, slot.cast::<u32>())
        ) == 0
        {
            let object = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 8u32)
            )
            .addr();
            let created = if object != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a2d0,
                    crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(object))
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), created);
            typed_call!(
                FAMILY,
                0x0084_4700,
                super::refs::set_at(e, this, map_key, created)
            );
        }
        e.mem.u32(slot.addr())
    });
    typed_call!(
        crate::magic::FAMILY,
        0x007a_7eb0,
        crate::magic::active_effect::bs_simple_list_active_effect_insert(
            e,
            crate::word_as(list),
            crate::word_as(record),
            0x0085_4960u32
        )
    );
}

/// The size of the report buffers (`sprintf_s` size argument, 0x3e8).
const LINE_SIZE: u32 = 1000;
/// The size of the save form buffer (`008659c0` constructs it on the
/// stack): the largest offset used is `+0x20` (`0050f9c0`).
const SAVE_BUFFER_SIZE: u32 = 0x24;
/// The save manager global whose map the report walks (`[011ddf38]`).
const SAVE_MANAGER: u32 = 0x011d_df38;
/// The table of the name of each form type: three words per entry, the
/// first the name (`01187004`).
const FORM_TYPE_NAMES: u32 = 0x0118_7004;
/// The empty string the report fills its buffers from (`01011584`).
const EMPTY_STRING: u32 = 0x0101_1584;

// Typed from 00853a30
pub fn fn_00853a30(e: &mut Engine, path: Ptr) {
    e.with_stack(0x1c + 0x104, |e, frame| {
        let stats = frame;
        let file_name = frame.addr() + 0x1c;
        typed_call!(FAMILY, 0x0085_3810, fn_00853810(e, stats));
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(file_name),
                0x104u32,
                crate::word_as(path)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(file_name),
                0x104u32,
                engine_core::Ptr::new(0x0103_9788)
            )
        );
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_bf05,
            crate::crt::stdio::access(e, crate::word_as(file_name), 0u32)
        ))
        .u32()
            != 0xffff_ffff
        {
            e.call(0x00fd_f0d4, &args![file_name]);
        }
        let object = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x158u32)
        )
        .addr();
        let file = if object != 0 {
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_0260,
                crate::archives::files::construct(
                    e,
                    crate::word_as(object),
                    crate::word_as(file_name),
                    1u32,
                    0x4000u32,
                    0u8
                )
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0098_4f60,
            crate::ai::fields::write_u32_at_18(e, crate::word_as(stats), crate::word_as(file))
        );
        typed_call!(FAMILY, 0x0085_3b90, fn_00853b90(e, stats));
        typed_call!(
            FAMILY,
            0x0085_3e10,
            bgs_save_load_stats_map_output_stats(e, stats)
        );
        typed_call!(FAMILY, 0x0085_39e0, fn_008539e0(e, stats));
        e.call(
            0x00fd_f278,
            &args![0u32, 0x0108_0190u32, file_name, 0u32, 0u32, 5u32],
        );
        typed_call!(FAMILY, 0x0085_38b0, fn_008538b0(e, stats));
    });
}

/// One pass of the global-data loops of `00853b90`: resets the buffer
/// (`00847db0`), and when `SaveGlobalData` (`0084bcd0`, cdecl) fills it for
/// `index`, records it in the misc list (`00854c10`).
fn collect_global_data(e: &mut Engine, this: Ptr, buffer: u32, index: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_7db0,
        crate::save::misc_small::fn_00847db0(e, crate::word_as(buffer))
    );
    if typed_call!(
        crate::save::FAMILY,
        0x0084_bcd0,
        crate::save::global_data::bgs_save_load_global_data_save_global_data(
            e,
            crate::word_as(index),
            crate::word_as(buffer)
        )
    ) {
        let debug_size = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
        );
        let data_size = typed_call!(FAMILY, 0x0085_3dc0, fn_00853dc0(e, Ptr::new(buffer)));
        let name = typed_call!(FAMILY, 0x0085_3de0, fn_00853de0(e, index));
        typed_call!(
            FAMILY,
            0x0085_4c10,
            fn_00854c10(e, this, name, data_size, debug_size)
        );
    }
}

// Typed from 00853b90
pub fn fn_00853b90(e: &mut Engine, this: Ptr) {
    e.with_stack(SAVE_BUFFER_SIZE + 12, |e, frame| {
        let buffer = frame.addr();
        let iter = buffer + SAVE_BUFFER_SIZE;
        let key = iter + 4;
        let item = iter + 8;
        typed_call!(
            crate::save::FAMILY,
            0x0086_59c0,
            crate::save::save_form_buffer::construct(e, crate::word_as(buffer))
        );
        let manager = e.mem.u32(SAVE_MANAGER);
        let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, manager));
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(iter, first);
        while e.mem.u32(iter) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(item, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(iter),
                    crate::word_as(key),
                    crate::word_as(item)
                )
            );
            let form_id = e.mem.u32(key);
            let entry = e.mem.u32(item);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 4)) != 0 {
                let version = typed_call!(
                    crate::save::FAMILY,
                    0x0084_b450,
                    crate::save::game::fn_0084b450(e, crate::word_as(entry + 4))
                );
                let overhead = typed_call!(
                    crate::save::FAMILY,
                    0x0086_6450,
                    crate::save::unloaded_form_buffer::fn_00866450(e, crate::word_as(entry + 4))
                );
                let data = typed_call!(
                    crate::save::FAMILY,
                    0x0086_63e0,
                    crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_get_size(
                        e,
                        crate::word_as(entry + 4)
                    )
                );
                let flags_word = e.mem.u32(entry);
                let map_key = typed_call!(
                    crate::save::FAMILY,
                    0x0084_9220,
                    crate::save::game::fn_00849220(e, crate::word_as(entry + 4))
                );
                typed_call!(
                    FAMILY,
                    0x0085_49b0,
                    fn_008549b0(
                        e, this, form_id, 0, map_key, flags_word, data, overhead, 0, version,
                    )
                );
            } else {
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                );
                if form != 0 {
                    let mask = e.mem.u32(entry);
                    typed_call!(
                        FAMILY,
                        0x0085_4b10,
                        fn_00854b10(e, this, Ptr::new(form), mask, Ptr::new(buffer))
                    );
                    let version = typed_call!(
                        crate::save::FAMILY,
                        0x008a_81c0,
                        crate::save::load_form_buffer::get_version(e, crate::word_as(buffer))
                    );
                    let debug = typed_call!(
                        crate::facegen::FAMILY,
                        0x0044_edb0,
                        crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
                    );
                    let overhead = engine_core::abi::RetVal::into_ret(typed_call!(
                        crate::save::FAMILY,
                        0x0086_5b10,
                        crate::save::save_form_buffer::bgs_save_form_buffer_get_overhead(
                            e,
                            crate::word_as(buffer)
                        )
                    ))
                    .u32();
                    let data = typed_call!(FAMILY, 0x0085_3dc0, fn_00853dc0(e, Ptr::new(buffer)));
                    // 853cb8: read again, after the form's Save (slot 0x54 from 00854b78).
                    let flags_word = e.mem.u32(entry);
                    let map_key = u32::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    ));
                    typed_call!(
                        FAMILY,
                        0x0085_49b0,
                        fn_008549b0(
                            e, this, form_id, form, map_key, flags_word, data, overhead, debug,
                            version,
                        )
                    );
                }
            }
        }
        for index in 0..0xc {
            collect_global_data(e, this, buffer, index);
        }
        for index in 1000..0x3e9 {
            collect_global_data(e, this, buffer, index);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0084_7dd0,
            crate::save::manager_ops::fn_00847dd0(e, crate::word_as(buffer))
        );
    });
}

// Frame of `OutputStats`: the exe's locals, in one block.
const OUT_SAVE_BUFFER: u32 = 0;
const OUT_TOTAL_STATS: u32 = OUT_SAVE_BUFFER + SAVE_BUFFER_SIZE;
const OUT_TYPE_STATS: u32 = OUT_TOTAL_STATS + 0x18;
const OUT_MISC_STATS: u32 = OUT_TYPE_STATS + 0x18;
const OUT_ITER: u32 = OUT_MISC_STATS + 0x18;
const OUT_KEY: u32 = OUT_ITER + 4;
const OUT_LIST: u32 = OUT_KEY + 4;
const OUT_MASK_SLOT: u32 = OUT_LIST + 4;
const OUT_LINE: u32 = OUT_MASK_SLOT + 4;
const OUT_NAME: u32 = OUT_LINE + 0x400;
const OUT_FLAGS_TEXT: u32 = OUT_NAME + 0x400;
const OUT_PIECE: u32 = OUT_FLAGS_TEXT + 0x400;
const OUT_PADDED: u32 = OUT_PIECE + 0x400;
const OUT_FRAME: u32 = OUT_PADDED + 0x400;

/// The name of form type `key` in the table at `01187004`.
fn form_type_name(e: &Engine, key: u32) -> u32 {
    e.mem
        .u32(FORM_TYPE_NAMES.wrapping_add(key.wrapping_mul(12)))
}

/// `sprintf_s(line, 1000, format, ...)` (`00406d00`, cdecl).
fn format_line(e: &mut Engine, dest: u32, format: u32, rest: &[u32]) {
    let mut words = vec![dest, LINE_SIZE, format];
    words.extend_from_slice(rest);
    e.call(0x00406d00, &words);
}

/// The six words of the statistics block at `stats` (count, three sums,
/// minimum, maximum) the report lines print.
fn stats_summary_words(e: &Engine, stats: Ptr) -> [u32; 6] {
    let s = stats.addr();
    [
        e.mem.u32(s),
        e.mem.u32(s + 4),
        e.mem.u32(s + 8),
        e.mem.u32(s + 0xc),
        e.mem.u32(s + 0x10),
        e.mem.u32(s + 0x14),
    ]
}

// Typed from 00853e10
pub fn bgs_save_load_stats_map_output_stats(e: &mut Engine, this: Ptr) {
    e.with_stack(OUT_FRAME, |e, frame| {
        output_stats_in(e, this, frame.addr());
    });
}

fn output_stats_in(e: &mut Engine, this: Ptr, frame: u32) {
    let t = this.addr();
    let buffer = frame + OUT_SAVE_BUFFER;
    let total = Ptr::new(frame + OUT_TOTAL_STATS);
    let type_stats = Ptr::new(frame + OUT_TYPE_STATS);
    let misc = Ptr::new(frame + OUT_MISC_STATS);
    let (iter, key, list) = (frame + OUT_ITER, frame + OUT_KEY, frame + OUT_LIST);
    let slot = frame + OUT_MASK_SLOT;
    let line = frame + OUT_LINE;
    let name = frame + OUT_NAME;
    let flags_text = frame + OUT_FLAGS_TEXT;
    let piece = frame + OUT_PIECE;
    let padded = frame + OUT_PADDED;

    typed_call!(
        crate::save::FAMILY,
        0x0086_59c0,
        crate::save::save_form_buffer::construct(e, crate::word_as(buffer))
    );
    typed_call!(FAMILY, 0x0085_4830, fn_00854830(e, total));
    format_line(
        e,
        line,
        0x0108_03f0,
        &[
            0x0108_0414,
            0x0108_041c,
            0x0104_4aec,
            0x0108_0424,
            0x0105_ac4c,
            0x0108_0428,
        ],
    );
    typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
    let first = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(this))
    );
    e.mem.set_u32(iter, first);
    while e.mem.u32(iter) != 0 {
        typed_call!(FAMILY, 0x0085_4830, fn_00854830(e, type_stats));
        e.mem.set_u32(key, 0);
        e.mem.set_u32(list, 0);
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(this),
                crate::word_as(iter),
                crate::word_as(key),
                crate::word_as(list)
            )
        );
        let form_type = e.mem.u32(key);
        let type_name = form_type_name(e, form_type);
        format_line(e, line, 0x0108_03e4, &[type_name]);
        typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
        let mut node = e.mem.u32(list);
        while node != 0 {
            let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(item_slot);
            if entry != 0 {
                let form = e.mem.u32(entry + 0x14);
                // The combined text starts as the byte at 01011584 followed
                // by 999 zero bytes.
                let first_byte = e.mem.u8(EMPTY_STRING);
                e.mem.set_u8(flags_text, first_byte);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, crate::word_as(flags_text + 1), 0u32, 999u32)
                );
                let mut base_size = 0u32;
                if form != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x008c_71b0,
                        crate::dispatch::refs::store_word(e, crate::word_as(slot), 0u32)
                    );
                    let mask = e.mem.u32(slot);
                    typed_call!(
                        FAMILY,
                        0x0085_4b10,
                        fn_00854b10(e, this, Ptr::new(form), mask, Ptr::new(buffer))
                    );
                    base_size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
                    if base_size != 0 {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                crate::word_as(name),
                                crate::word_as(LINE_SIZE),
                                engine_core::Ptr::new(0x0108_03dc)
                            )
                        );
                        if e.vcall(form, 0xf0, &args![]).bool()
                            && e.vcall(form, 0xfc, &args![]).bool()
                        {
                            let mut kind = 0xffff_ffffu32;
                            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, form))
                                != 0
                            {
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, form)
                                );
                                kind = typed_call!(
                                    leaf::FAMILY,
                                    0x0045_cd60,
                                    leaf::word_at_28(e, process)
                                );
                            }
                            // Jump table at 008547d0, indexed by kind + 1.
                            let text = match kind.wrapping_add(1) {
                                0 => Some(0x0102_909cu32),
                                1 => Some(0x0105_a010),
                                2 => Some(0x0108_03c8),
                                3 => Some(0x0108_03d4),
                                4 => Some(0x0105_a004),
                                _ => None,
                            };
                            if let Some(text) = text {
                                typed_call!(
                                    crate::crt::FAMILY,
                                    0x0040_6d30,
                                    crate::crt::game_wrappers::strcpy_s(
                                        e,
                                        crate::word_as(name),
                                        crate::word_as(LINE_SIZE),
                                        crate::word_as(text)
                                    )
                                );
                            }
                        }
                        format_line(e, piece, 0x0108_03c0, &[name, base_size]);
                        format_line(e, padded, 0x0108_03b8, &[piece]);
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d50,
                            crate::crt::game_wrappers::strcat_s(
                                e,
                                crate::word_as(flags_text),
                                crate::word_as(LINE_SIZE),
                                crate::word_as(padded)
                            )
                        );
                    }
                }
                for bit_index in 0..0x20u32 {
                    let bit = 1u32 << bit_index;
                    if typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_80f0,
                        crate::extra_data::classes::has_any(
                            e,
                            crate::word_as(entry + 4),
                            crate::word_as(bit)
                        )
                    ) {
                        let flag_name = typed_call!(
                            crate::save::FAMILY,
                            0x0083_fef0,
                            crate::save::change_flags::bgs_change_flags_get_flag_name(
                                e,
                                crate::word_as(bit),
                                crate::word_as(form_type),
                                1u8
                            )
                        );
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                crate::word_as(name),
                                crate::word_as(LINE_SIZE),
                                crate::word_as(flag_name)
                            )
                        );
                        if e.mem.u32(entry + 0x14) != 0 {
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x008c_71b0,
                                crate::dispatch::refs::store_word(
                                    e,
                                    crate::word_as(slot),
                                    crate::word_as(bit)
                                )
                            );
                            let mask = e.mem.u32(slot);
                            let form = e.mem.u32(entry + 0x14);
                            typed_call!(
                                FAMILY,
                                0x0085_4b10,
                                fn_00854b10(e, this, Ptr::new(form), mask, Ptr::new(buffer))
                            );
                            let size =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer))
                                    .wrapping_sub(base_size);
                            format_line(e, piece, 0x0108_03c0, &[name, size]);
                        } else {
                            format_line(e, piece, 0x0101_9f08, &[name]);
                        }
                        format_line(e, padded, 0x0108_03b8, &[piece]);
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d50,
                            crate::crt::game_wrappers::strcat_s(
                                e,
                                crate::word_as(flags_text),
                                crate::word_as(LINE_SIZE),
                                crate::word_as(padded)
                            )
                        );
                    }
                }
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(name),
                        crate::word_as(LINE_SIZE),
                        crate::word_as(EMPTY_STRING)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x0085_36d0,
                    saved_form_data_get_form_name(e, Ptr::new(entry), Ptr::new(name), LINE_SIZE)
                );
                let flags = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 4));
                let size = typed_call!(FAMILY, 0x0085_47f0, fn_008547f0(e, Ptr::new(entry)));
                let id = e.mem.u32(entry);
                let version = e.mem.u8(entry + 0x18) as u32;
                format_line(
                    e,
                    line,
                    0x0108_0398,
                    &[id, size, flags, version, name, flags_text],
                );
                typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
            }
            // Outside the null test: a null entry reads address 8 here, as
            // the exe does.
            let (a, b, c) = (
                e.mem.u32(entry + 8),
                e.mem.u32(entry + 0xc),
                e.mem.u32(entry + 0x10),
            );
            typed_call!(FAMILY, 0x0085_4880, fn_00854880(e, type_stats, a, b, c));
            typed_call!(FAMILY, 0x0085_4880, fn_00854880(e, total, a, b, c));
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let average = typed_call!(FAMILY, 0x0085_4920, fn_00854920(e, type_stats));
        let words = stats_summary_words(e, type_stats);
        let total_size = typed_call!(FAMILY, 0x0085_4900, fn_00854900(e, type_stats));
        let mut message = vec![
            line,
            LINE_SIZE,
            0x0108_0310,
            type_name,
            words[0],
            type_name,
            total_size,
            words[1],
            words[2],
            words[3],
            type_name,
            words[4],
            type_name,
            words[5],
            type_name,
        ];
        average_words(&mut message, average);
        e.call(0x00406d00, &message);
        typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
    }

    summary_line(e, this, total, line, 0x0108_0278);
    typed_call!(FAMILY, 0x0085_4830, fn_00854830(e, misc));
    typed_call!(
        FAMILY,
        0x0085_4b80,
        fn_00854b80(e, this, Ptr::new(0x0108_0264))
    );
    let mut node = t.wrapping_add(0x10);
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item_slot);
        if entry != 0 {
            let size = typed_call!(FAMILY, 0x0085_4810, fn_00854810(e, Ptr::new(entry)));
            format_line(e, line, 0x0108_0254, &[size, entry]);
            typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
            let (a, c) = (e.mem.u32(entry + 0x104), e.mem.u32(entry + 0x108));
            typed_call!(FAMILY, 0x0085_4880, fn_00854880(e, misc, a, 0, c));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    summary_line(e, this, misc, line, 0x0108_01c0);

    let manager = e.mem.u32(SAVE_MANAGER);
    let history = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(manager))
    );
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(history))
    );
    let mut depth = 0i32;
    if count != 0 {
        typed_call!(
            FAMILY,
            0x0085_4b80,
            fn_00854b80(e, this, Ptr::new(0x0108_01a0))
        );
        for index in 0..count {
            let text = typed_call!(
                crate::save::FAMILY,
                0x0084_e320,
                crate::save::misc_small::fn_0084e320(
                    e,
                    crate::word_as(history),
                    crate::word_as(index)
                )
            );
            let mut kind = 0i32;
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_64f0,
                crate::game_update::tes_helpers::strnicmp(
                    e,
                    crate::word_as(text),
                    engine_core::Ptr::new(0x0108_019c),
                    3u32
                )
            ))
            .u32()
                == 0
            {
                kind = 1;
            } else if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_64f0,
                crate::game_update::tes_helpers::strnicmp(
                    e,
                    crate::word_as(text),
                    engine_core::Ptr::new(0x0107_7dc0),
                    3u32
                )
            ))
            .u32()
                == 0
            {
                kind = -1;
                depth = depth.wrapping_sub(1);
            }
            let mut indent = 0i32;
            while indent < depth {
                typed_call!(
                    FAMILY,
                    0x0085_4b80,
                    fn_00854b80(e, this, Ptr::new(0x0108_0198))
                );
                indent += 1;
            }
            let shown = if kind != 0 {
                text.wrapping_add(3)
            } else {
                text
            };
            typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(shown)));
            typed_call!(
                FAMILY,
                0x0085_4b80,
                fn_00854b80(e, this, Ptr::new(0x0101_f520))
            );
            if kind == 1 {
                depth = depth.wrapping_add(1);
            }
        }
    }
    typed_call!(
        crate::save::FAMILY,
        0x0084_7dd0,
        crate::save::manager_ops::fn_00847dd0(e, crate::word_as(buffer))
    );
}

/// Pushes the average as the `double` the exe's `FSTP qword [ESP]` leaves
/// on the stack: the `float` result widened, low word first.
fn average_words(words: &mut Vec<u32>, average: f32) {
    let bytes = (average as f64).to_bits().to_le_bytes();
    words.push(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    words.push(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]));
}

/// The "Total ... Count ..." line of a stats block with no form-type name:
/// count, total, data, overhead, debug, minimum, maximum, average.
fn summary_line(e: &mut Engine, this: Ptr, stats: Ptr, line: u32, format: u32) {
    let average = typed_call!(FAMILY, 0x0085_4920, fn_00854920(e, stats));
    let words = stats_summary_words(e, stats);
    let total = typed_call!(FAMILY, 0x0085_4900, fn_00854900(e, stats));
    let mut message = vec![
        line, LINE_SIZE, format, words[0], total, words[1], words[2], words[3], words[4], words[5],
    ];
    average_words(&mut message, average);
    e.call(0x00406d00, &message);
    typed_call!(FAMILY, 0x0085_4b80, fn_00854b80(e, this, Ptr::new(line)));
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0085_35e0, fn_008535e0()),
        entry!(0x0085_3640, fn_00853640(Ptr) -> u32),
        entry!(0x0085_3670, bgs_save_load_form_info_set_form_type(Ptr, u32)),
        entry!(0x0085_36d0, saved_form_data_get_form_name(Ptr, Ptr, u32)),
        entry!(0x0085_3810, fn_00853810(Ptr) -> Ptr),
        entry!(0x0085_3880, bgs_save_load_stats_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_38b0, fn_008538b0(Ptr)),
        entry!(0x0085_39e0, fn_008539e0(Ptr)),
        entry!(0x0085_3a30, fn_00853a30(Ptr)),
        entry!(0x0085_3b90, fn_00853b90(Ptr)),
        entry!(0x0085_3e10, bgs_save_load_stats_map_output_stats(Ptr)),
        entry!(0x0085_3dc0, fn_00853dc0(Ptr) -> u32),
        entry!(0x0085_3de0, fn_00853de0(u32) -> u32),
        entry!(0x0085_47f0, fn_008547f0(Ptr) -> u32),
        entry!(0x0085_4810, fn_00854810(Ptr) -> u32),
        entry!(0x0085_4830, fn_00854830(Ptr) -> Ptr),
        entry!(0x0085_4880, fn_00854880(Ptr, u32, u32, u32)),
        entry!(0x0085_4900, fn_00854900(Ptr) -> u32),
        entry!(0x0085_4920, fn_00854920(Ptr) -> f32),
        entry!(0x0085_4960, fn_00854960(Ptr, Ptr) -> i32),
        entry!(
            0x0085_49b0,
            fn_008549b0(Ptr, u32, u32, u32, u32, u32, u32, u32, u8)
        ),
        entry!(0x0085_4af0, fn_00854af0(Ptr) -> Ptr),
        entry!(0x0085_4b10, fn_00854b10(Ptr, Ptr, u32, Ptr)),
        entry!(0x0085_4b80, fn_00854b80(Ptr, Ptr)),
        entry!(0x0085_4bc0, fn_00854bc0(Ptr, Ptr) -> i32),
        entry!(0x0085_4c10, fn_00854c10(Ptr, u32, u32, u32)),
        entry!(0x0085_4c80, fn_00854c80(Ptr, u32) -> Ptr),
        entry!(0x0085_4cb0, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_4ce0, fn_00854ce0(Ptr, u32) -> Ptr),
        entry!(0x0085_4d50, fn_00854d50(Ptr)),
        entry!(0x0085_4db0, fn_00854db0(Ptr)),
        entry!(0x0085_4de0, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
