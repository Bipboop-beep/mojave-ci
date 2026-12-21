//! The extra data objects unit's part 3 templates (`004382a0` to `00438a60`): the two `ExtraSpecialRenderFlags` methods, `BSStringT<char>::Set`,
//! and the compiler-emitted constructors, destructors and scalar deleting destructors of the
//! hash maps (`NiTMap<WaterZone *,int>`, `BSMap<TESFaction *,bool>` and their bases) and of the
//! `BSSimpleArray` instances (`DismemberedLimb *`, `CombatTimeStamp`, `unsigned int`) that the
//! unit holds.
//!
//! A hash map is vtable, bucket count (+4), bucket array (+8), item count (+0xc). The bucket
//! release (`00438af0`, another unit's helper) walks every chain and calls vtable slots `0x10`
//! and `0x18` on each node. Each scalar deleting destructor runs its destructor and then
//! `operator delete` for bit 0 of `flags`; each destructor stores its class's vtable first.
//! The functions call one another as typed calls; the leaves (the map's allocation and free,
//! the array's clear, `memset`, the memory manager's copy and set) are by address, as the
//! translation calls them.

use super::FAMILY;
use engine_core::{args, typed_call, Engine};

const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
const EXTRA_SPECIAL_RENDER_FLAGS_TYPE: u32 = 0x0118_4078;

/// The vtables of the template classes.
const WATER_ZONE_MAP_VTABLE: u32 = 0x0101_5fbc;
const FACTION_MAP_VTABLE: u32 = 0x0101_5fdc;
const DISMEMBERED_LIMB_ARRAY_VTABLE: u32 = 0x0101_5ffc;
const COMBAT_TIME_STAMP_ARRAY_VTABLE: u32 = 0x0101_6010;
const UINT_ARRAY_VTABLE: u32 = 0x0101_6024;
const NI_T_MAP_BASE_VTABLE: u32 = 0x0101_6038;
const BS_MAP_BASE_VTABLE: u32 = 0x0101_6058;

/// `ExtraSpecialRenderFlags` (Xbox PDB), 0x14 bytes: the fade distance (+0x10).
const RENDER_FLAGS_DISTANCE: u32 = 0x10;

/// The map's words: bucket count, bucket array, item count.
const MAP_HASH_SIZE: u32 = 0x4;
const MAP_BUCKETS: u32 = 0x8;
const MAP_COUNT: u32 = 0xc;

/// The array's words: buffer, size, capacity; its vtable's allocate slot.
const ARRAY_BUFFER: u32 = 0x4;
const ARRAY_SIZE: u32 = 0x8;
const ARRAY_CAPACITY: u32 = 0xc;
const ARRAY_SLOT_ALLOCATE: u32 = 4;

/// `operator delete(this)` when bit 0 of `flags` is set (the tail of every scalar deleting
/// destructor).
fn delete_when_asked(e: &mut Engine, this: u32, flags: u32) {
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
}

/// `__RTDynamicCast(other, 0, BSExtraData, ExtraSpecialRenderFlags, 0)`.
fn cast_to_special_render_flags(e: &mut Engine, other: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(BS_EXTRA_DATA_TYPE),
            crate::word_as(EXTRA_SPECIAL_RENDER_FLAGS_TYPE),
            0u32
        )
    )
}

// Typed from 004382a0
pub fn extra_special_render_flags_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_to_special_render_flags(e, other);
    if cast == 0 {
        return true;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_f700,
        crate::cell_refs::extra_list::extra_compare(e, crate::word_as(this), crate::word_as(other))
    ) {
        return true;
    }
    let ours = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    let theirs = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, cast)
    );
    if ours != theirs {
        return true;
    }
    // `FUCOMPP`: unordered (NaN) floats count as different.
    e.mem.f32(this + RENDER_FLAGS_DISTANCE) != e.mem.f32(cast + RENDER_FLAGS_DISTANCE)
}

// Typed from 00438330
pub fn extra_special_render_flags_copy(e: &mut Engine, this: u32, other: u32) {
    let cast = cast_to_special_render_flags(e, other);
    if cast == 0 {
        return;
    }
    let flags = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, cast)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this),
            crate::word_as(flags)
        )
    );
    let distance = e.mem.u32(cast + RENDER_FLAGS_DISTANCE);
    e.mem.set_u32(this + RENDER_FLAGS_DISTANCE, distance);
}

// Typed from 00438390
pub fn fn_00438390(e: &mut Engine, this: u32, arg: u32) -> u32 {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this),
            crate::word_as(arg),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 004383b0
/// The constructor of the map whose scalar deleting destructor the engine map calls
/// `NiTMap<WaterZone *,int>`: builds the hash map base (with the bucket count) and then stores
/// the derived vtable. Returns `this`.
pub fn fn_004383b0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_86b0, fn_004386b0(e, this, hash_size));
    e.mem.set_u32(this, WATER_ZONE_MAP_VTABLE);
    this
}

// Typed from 004383e0
/// The constructor of the map whose scalar deleting destructor the engine map calls
/// `BSMap<TESFaction *,bool>`: builds the base (with the bucket count) and then stores the
/// derived vtable. Returns `this`.
pub fn fn_004383e0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8820, fn_00438820(e, this, hash_size));
    e.mem.set_u32(this, FACTION_MAP_VTABLE);
    this
}

// Typed from 00438410
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8720, fn_00438720(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438440
pub fn bs_map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_88a0, fn_004388a0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438470
pub fn bs_string_t_set(e: &mut Engine, this: u32, other: u32) -> bool {
    let mut length = typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(other))
    );
    let capacity = typed_call!(
        crate::magic::FAMILY,
        0x0040_39a0,
        crate::magic::records::get_bs_string_t_s_max_len(e, crate::word_as(this))
    );
    if length > capacity {
        let old = e.mem.u32(this);
        let buffer = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(length + 1))
        )
        .addr();
        e.mem.set_u32(this, buffer);
        let text = typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, other)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(text),
                crate::word_as(length + 1)
            )
        );
        if old != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(old))
            );
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3a00,
            crate::magic::records::set_string_capacity(
                e,
                crate::word_as(this),
                crate::word_as(length)
            )
        );
    } else if length == 0 {
        let buffer = e.mem.u32(this);
        if buffer != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
            );
        }
        e.mem.set_u32(this, 0);
        length = 0;
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3a00,
            crate::magic::records::set_string_capacity(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    } else {
        let text = typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, other)
        );
        let buffer = e.mem.u32(this);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(text),
                crate::word_as(length + 1)
            )
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_39c0,
        crate::magic::records::set_string_length(e, crate::word_as(this), crate::word_as(length))
    );
    length != 0
}

// Typed from 00438570
/// The constructor of the array whose scalar deleting destructor the engine map calls
/// `BSSimpleArray<DismemberedLimb *,1024>`: stores the vtable and runs the array constructor
/// `006b3eb0(this, 0, 0)` (an empty array). Returns `this`.
pub fn fn_00438570(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, DISMEMBERED_LIMB_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 004385a0
pub fn fn_004385a0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, DISMEMBERED_LIMB_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 004385c0
/// The constructor of the `BSSimpleArray<CombatTimeStamp,1024>`: stores the vtable and builds an
/// empty array (`00438a60(this, 0, 0)`). Returns `this`.
pub fn fn_004385c0(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, COMBAT_TIME_STAMP_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x0043_8a60, fn_00438a60(e, this, 0, 0));
    this
}

// Typed from 004385f0
pub fn fn_004385f0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, COMBAT_TIME_STAMP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 00438610
pub fn fn_00438610(e: &mut Engine, this: u32, value: u32) -> u32 {
    let index = typed_call!(
        crate::scene::FAMILY,
        0x0076_1540,
        crate::scene::helpers::array_add_slot(e, crate::word_as(this))
    );
    let buffer = e.mem.u32(this + ARRAY_BUFFER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_0000,
        crate::forms::file_records::invoke_placement_new(
            e,
            crate::word_as(this),
            crate::word_as(buffer + index * 4),
            crate::word_as(1u32)
        )
    );
    let word = e.mem.u32(value);
    // The buffer is read again: the slot request can have moved it.
    let buffer = e.mem.u32(this + ARRAY_BUFFER);
    e.mem.set_u32(buffer + index * 4, word);
    index
}

// Typed from 00438660
/// The constructor of the `BSSimpleArray<unsigned int,1024>`: stores the vtable and runs the
/// array constructor `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn fn_00438660(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, UINT_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00438690
pub fn fn_00438690(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, UINT_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 004386b0
/// The `NiTMapBase` constructor (the engine map has no name for it): stores the base vtable and
/// the bucket count, zeroes the item count, allocates the bucket array (`hash_size * 4` bytes,
/// `00aa1070`) and zeroes it. Returns `this`.
pub fn fn_004386b0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    e.mem.set_u32(this + MAP_HASH_SIZE, hash_size);
    e.mem.set_u32(this + MAP_COUNT, 0);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(hash_size << 2))
    ))
    .u32();
    e.mem.set_u32(this + MAP_BUCKETS, buckets);
    let size = e.mem.u32(this + MAP_HASH_SIZE) << 2;
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 00438720
/// The destructor of the `NiTMap<WaterZone *,int>` (the engine map names the body after a
/// library function): stores the derived vtable, releases every node (`00438af0`) and runs the
/// base destructor (`00438780`). The exception-unwinding frame is not translated.
pub fn fn_00438720(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, WATER_ZONE_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x0043_8780, fn_00438780(e, this));
}

// Typed from 00438780
pub fn fn_00438780(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this + MAP_BUCKETS);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 004387b0
pub fn bs_simple_array_compare_buffer(e: &mut Engine, this: u32, other: u32) -> bool {
    let other_size = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, other)
    );
    let our_size = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if other_size != our_size {
        return false;
    }
    let mut index = 0u32;
    while index < e.mem.u32(this + ARRAY_SIZE) {
        let theirs = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(other), crate::word_as(index))
        );
        let ours = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(this), crate::word_as(index))
        );
        if e.mem.u32(theirs) != e.mem.u32(ours) {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00438820
/// The `BSMapBase` constructor (the engine map has no name for it): stores the base vtable and
/// the bucket count, zeroes the item count and, for a non-zero count, allocates the bucket array
/// (`operator new`) and zeroes it (`memset`). With a zero count the bucket pointer is left as it
/// was. Returns `this`.
pub fn fn_00438820(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    e.mem.set_u32(this, BS_MAP_BASE_VTABLE);
    e.mem.set_u32(this + MAP_HASH_SIZE, hash_size);
    e.mem.set_u32(this + MAP_COUNT, 0);
    if hash_size != 0 {
        let bytes = e.mem.u32(this + MAP_HASH_SIZE) << 2;
        let buckets = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .addr();
        e.mem.set_u32(this + MAP_BUCKETS, buckets);
        let bytes = e.mem.u32(this + MAP_HASH_SIZE) << 2;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(buckets), 0u32, crate::word_as(bytes))
        );
    }
    this
}

// Typed from 004388a0
/// The destructor of the `BSMap<TESFaction *,bool>` (the engine map names the body after a
/// folded library function): stores the derived vtable, releases every node (`00438af0`) and
/// runs the base destructor (`00438900`). The exception-unwinding frame is not translated.
pub fn fn_004388a0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, FACTION_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x0043_8900, fn_00438900(e, this));
}

// Typed from 00438900
pub fn fn_00438900(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, BS_MAP_BASE_VTABLE);
    let buckets = e.mem.u32(this + MAP_BUCKETS);
    if buckets != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(buckets))
        );
    }
}

// Typed from 00438940
pub fn fn_00438940(e: &mut Engine, _this: u32, node: u32) {
    e.mem.set_u8(node + 8, 0);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(node))
    );
}

// Typed from 00438970
pub fn bs_simple_array_dismembered_limb_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_85a0, fn_004385a0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 004389a0
pub fn bs_simple_array_combat_time_stamp_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_85f0, fn_004385f0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 004389d0
pub fn bs_simple_array_uint_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_8690, fn_00438690(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a00
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8780, fn_00438780(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a30
pub fn bs_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8900, fn_00438900(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a60
pub fn fn_00438a60(e: &mut Engine, this: u32, reserve: u32, size: u32) {
    e.mem.set_u32(this + ARRAY_BUFFER, 0);
    e.mem.set_u32(this + ARRAY_SIZE, 0);
    e.mem.set_u32(this + ARRAY_CAPACITY, 0);
    let reserve = reserve.max(size);
    if reserve != 0 {
        let buffer = e.vcall(this, ARRAY_SLOT_ALLOCATE, &args![reserve]).u32();
        e.mem.set_u32(this + ARRAY_BUFFER, buffer);
        e.mem.set_u32(this + ARRAY_CAPACITY, reserve);
    }
    if size != 0 {
        let buffer = e.mem.u32(this + ARRAY_BUFFER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_0000,
            crate::forms::file_records::invoke_placement_new(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this + ARRAY_SIZE, size);
    }
}
