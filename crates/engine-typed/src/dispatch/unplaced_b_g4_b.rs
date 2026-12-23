//! Native implementations for `unplaced-b-017` (29 functions): tall-grass render dispatch,
//! particle loader registration, `Setting` size queries, `BSAttachPoints`, `bhkRagdollController`
//! construction, float quicksort, Havok character/pose/vector utilities, and constraint setup.

use engine_core::ptr::Ptr;
use engine_core::sse::{self, Xmm};
use engine_core::x87::{
    rsqrt_estimate, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;

// ---------------------------------------------------------------------------
// Tall-grass render slots and loader table init/teardown (00c1a500..00c1aa00)
// ---------------------------------------------------------------------------

const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const LOADERS_REGISTERED: u32 = 0x0120_24d0;
const START_THREAD: u32 = 0x0120_24dc;
const INSTANCE_COUNT: u32 = 0xc4;
const LOCAL_BOUND: u32 = 0xc8;
const WORLD_BOUND: u32 = 0x20;

const PARTICLE_LOADERS: [(u32, u32); 53] = [
    (0x010b_d404, 0x00c2_1e90),
    (0x010b_d3f4, 0x00c3_0ca0),
    (0x010b_d3e0, 0x00c1_b7f0),
    (0x010b_d3c0, 0x00c3_0790),
    (0x010b_d39c, 0x00c3_0600),
    (0x010b_d384, 0x00c2_f630),
    (0x010b_d368, 0x00c2_f3a0),
    (0x010b_d350, 0x00c2_ef20),
    (0x010b_d33c, 0x00c2_e4c0),
    (0x010b_d320, 0x00c2_d690),
    (0x010b_d30c, 0x00c2_0350),
    (0x010b_d2f4, 0x00c2_d5b0),
    (0x010b_d2e0, 0x00c2_d180),
    (0x010b_d2c8, 0x00c1_fbf0),
    (0x010b_d2bc, 0x00c2_4da0),
    (0x010b_d2a4, 0x00c2_c7b0),
    (0x010b_d290, 0x00c2_c080),
    (0x010b_d27c, 0x00c1_c5e0),
    (0x010b_d264, 0x00c2_ba60),
    (0x010b_d244, 0x00c2_b970),
    (0x010b_d224, 0x00c2_b870),
    (0x010b_d204, 0x00c2_b720),
    (0x010b_d1e8, 0x00c2_b620),
    (0x010b_d1c8, 0x00c2_b520),
    (0x010b_d1a8, 0x00c2_b420),
    (0x010b_d190, 0x00c2_b330),
    (0x010b_d174, 0x00c2_b200),
    (0x010b_d158, 0x00c2_b110),
    (0x010b_d13c, 0x00c2_b010),
    (0x010b_d124, 0x00c2_2ad0),
    (0x010b_d108, 0x00c2_aa50),
    (0x010b_d0ec, 0x00c2_a870),
    (0x010b_d0d4, 0x00c2_a2b0),
    (0x010b_d0b8, 0x00c2_a160),
    (0x010b_d098, 0x00c2_a050),
    (0x010b_d07c, 0x00c2_9f50),
    (0x010b_d05c, 0x00c2_9e50),
    (0x010b_d048, 0x00c1_f970),
    (0x010b_d02c, 0x00c2_17f0),
    (0x010b_d010, 0x00c2_9d00),
    (0x010b_cff8, 0x00c2_9af0),
    (0x010b_cfe0, 0x00c2_8b20),
    (0x010b_cfc4, 0x00c2_8570),
    (0x010b_cfac, 0x00c2_83b0),
    (0x010b_cf94, 0x00c2_0640),
    (0x010b_cf80, 0x00c2_3b20),
    (0x010b_cf6c, 0x00c1_fff0),
    (0x010b_cf54, 0x00c2_82a0),
    (0x010b_cf34, 0x00c2_7350),
    (0x010b_cf20, 0x00c2_70f0),
    (0x010b_cf04, 0x00c2_6790),
    (0x010b_d42c, 0x00c2_5820),
    (0x010b_d41c, 0x00c2_5ca0),
];

fn copy_local_bound_to_world(e: &mut Engine, this: u32) -> u32 {
    let x = e.mem.u32(this + LOCAL_BOUND);
    let radius = x87_quiet_bits(e.mem.u32(this + LOCAL_BOUND + 0xc));
    let world = e.mem.u32(this + WORLD_BOUND);
    e.mem.set_u32(world, x);
    let y = e.mem.u32(this + LOCAL_BOUND + 4);
    e.mem.set_u32(world + 4, y);
    let z = e.mem.u32(this + LOCAL_BOUND + 8);
    e.mem.set_u32(world + 0xc, radius);
    e.mem.set_u32(world + 8, z);
    world
}

// Typed from 00c1a500
/// Copies the tall-grass local bound to the world bound and renders via `NiTriStrips::RenderImmediate` if instances exist.
pub fn fn_00c1a500(e: &mut Engine, this: Ptr, renderer: u32) -> u32 {
    let world = copy_local_bound_to_world(e, this.addr());
    if e.mem.u16(this.addr() + INSTANCE_COUNT) != 0 {
        return typed_call!(
            crate::nimain::FAMILY,
            0x00a7_1d30,
            crate::nimain::tri_strips::render_immediate(e, this, Ptr::new(renderer));
            registers this, renderer
        )
        .u32();
    }
    world
}

// Typed from 00c1a550
/// Copies the tall-grass local bound to the world bound and renders via `NiTriStrips::OnlyRenderImmediate` if instances exist.
pub fn fn_00c1a550(e: &mut Engine, this: Ptr, renderer: u32) -> u32 {
    let world = copy_local_bound_to_world(e, this.addr());
    if e.mem.u16(this.addr() + INSTANCE_COUNT) != 0 {
        return typed_call!(
            FAMILY,
            0x00a7_1d70,
            super::scene::tri_strips_render_immediate(e, this, Ptr::new(renderer));
            registers this, renderer
        )
        .u32();
    }
    world
}

// Typed from 00c1a6a0
/// Copies the tall-grass local bound to the world bound and renders via `NiTriShape::RenderImmediate` if instances exist.
pub fn fn_00c1a6a0(e: &mut Engine, this: Ptr, renderer: u32) -> u32 {
    let world = copy_local_bound_to_world(e, this.addr());
    if e.mem.u16(this.addr() + INSTANCE_COUNT) != 0 {
        return typed_call!(
            crate::nimain::FAMILY,
            0x00a7_45c0,
            crate::nimain::tri_shape::render_immediate(e, this, Ptr::new(renderer));
            registers this, renderer
        )
        .u32();
    }
    world
}

// Typed from 00c1a6f0
/// Copies the tall-grass local bound to the world bound and renders via `NiTriShape::OnlyRenderImmediate` if instances exist.
pub fn fn_00c1a6f0(e: &mut Engine, this: Ptr, renderer: u32) -> u32 {
    let world = copy_local_bound_to_world(e, this.addr());
    if e.mem.u16(this.addr() + INSTANCE_COUNT) != 0 {
        return typed_call!(
            crate::draw::FAMILY,
            0x00a7_4600,
            crate::draw::shapes::tri_shape_render_immediate(e, this.cast(), Ptr::new(renderer));
            registers this, renderer
        )
        .u32();
    }
    world
}

// Typed from 00c1a7d0
/// Unregisters the 51 particle stream loaders when registered and cleans up the particle pool.
pub fn fn_00c1a7d0(e: &mut Engine) {
    if e.global::<u8>(LOADERS_REGISTERED) == 0 {
        return;
    }
    e.set_global::<u8>(LOADERS_REGISTERED, 0);
    for (name, _) in &PARTICLE_LOADERS[..51] {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3520,
            crate::nimain::stream::unregister_loader(e, *name)
        );
    }
    typed_call!(
        crate::particles::FAMILY,
        0x00c2_5ac0,
        crate::particles::update_task::pool_cleanup(e)
    );
}

// Typed from 00c1aa00
/// Registers the 53 particle stream loaders once and records the current thread ID.
pub fn fn_00c1aa00(e: &mut Engine) {
    if e.mem.u8(LOADERS_REGISTERED) != 0 {
        return;
    }
    e.mem.set_u8(LOADERS_REGISTERED, 1);
    for (name, creator) in PARTICLE_LOADERS {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4900,
            crate::nimain::stream::register_loader(e, name, creator)
        );
    }
    let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    e.mem.set_u32(START_THREAD, thread);
}

// ---------------------------------------------------------------------------
// Setting value size (00c32fb0) and BSAttachPoints (00c64c40..00c655d0)
// ---------------------------------------------------------------------------

// Typed from 00c32fb0
/// Returns the byte size of a `Setting` value determined by its key prefix character.
pub fn fn_00c32fb0(e: &mut Engine, this: Ptr) -> u32 {
    let key = e.mem.u32(this.addr() + 8);
    if key == 0 {
        return 0;
    }
    let first = i32::from(e.mem.u8(key) as i8);
    match first.wrapping_sub(0x53) as u32 {
        0x00 | 0x20 => {
            let text = if this.is_null() {
                0
            } else {
                e.mem.u32(this.addr() + 4)
            };
            if text == 0 {
                return 0;
            }
            let text = if this.is_null() {
                0
            } else {
                e.mem.u32(this.addr() + 4)
            };
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, text)
            )
            .wrapping_add(1)
        }
        0x0e | 0x13 | 0x16 | 0x1f | 0x22 => 4,
        0x0f | 0x10 | 0x15 => 1,
        _ => 0,
    }
}

const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const ATTACH_POINTS_NAME: u32 = 0x010c_3a18;
const ATTACH_POINTS_STRING: u32 = 0x0120_43ec;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const ATTACH_POINTS_VTABLE: u32 = 0x010c_396c;
const ARRAY_BASE_VTABLE: u32 = 0x010c_3a08;
const ATTACH_POINTS_ARRAY: u32 = 0x0c;

fn release_fixed_string_handle(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

// Typed from 00c64c40
/// Appends `object` to `this + 8` when it is an `NiAVObject` whose owner handle is found in `stream + 0x5c4`.
pub fn fn_00c64c40(e: &mut Engine, this: Ptr, stream: Ptr, object: Ptr) -> bool {
    let object_addr = object.addr();
    let candidate = if object_addr == 0 {
        0
    } else {
        let mut rtti = e.vcall(object_addr, 0x8, &args![]).u32();
        let is_kind = loop {
            if rtti == 0 {
                break false;
            }
            if rtti == NI_AV_OBJECT_RTTI {
                break true;
            }
            rtti = e.mem.u32(rtti + 4);
        };
        if is_kind {
            object_addr
        } else {
            0
        }
    };
    if candidate == 0 {
        return false;
    }
    let owner = e.mem.u32(candidate + 0x18);
    if owner == 0 {
        return false;
    }
    let handle = e.mem.u32(owner + 8);
    e.with_stack(8, |e, locals| {
        let cast = locals.addr();
        let found = cast + 4;
        e.mem.set_u32(cast, candidate);
        e.mem.set_u32(found, 0);
        let map = e.mem.u32(stream.addr() + 0x5c4);
        if map != 0 && handle != 0 {
            typed_call!(
                FAMILY,
                0x0085_3130,
                super::refs::map_lookup(e, Ptr::new(map), handle, Ptr::new(found))
            );
        }
        if e.mem.u32(found) != 0 {
            typed_call!(
                crate::geometry::FAMILY,
                0x00c4_c8d0,
                crate::geometry::polygon::append(e, Ptr::new(this.addr() + 8), cast)
            );
            true
        } else {
            false
        }
    })
}

// Typed from 00c64e70
/// Destroys all attach-point pairs, releases the pointer array buffer, and runs `NiExtraData` teardown.
pub fn bs_attach_points_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ATTACH_POINTS_VTABLE);
    let array = base + ATTACH_POINTS_ARRAY;
    let count = u32::from(e.mem.u16(base + 0x18));
    for index in 0..count {
        let buf = e.mem.u32(array + 4);
        let pair = e.mem.u32(buf.wrapping_add(index.wrapping_mul(4)));
        if pair != 0 {
            typed_call!(
                FAMILY,
                0x00c6_56b0,
                super::components::attach_point_pair_dtor(e, Ptr::new(pair))
            );
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, pair]);
        }
    }
    let mut index: u16 = 0;
    while index < e.mem.u16(array + 0xa) {
        let buf = e.mem.u32(array + 4);
        e.mem.set_u32(buf.wrapping_add(u32::from(index) * 4), 0);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(array + 0xa, 0);
    e.mem.set_u16(array + 0xc, 0);
    e.mem.set_u32(array, ARRAY_BASE_VTABLE);
    let buf = e.mem.u32(array + 4);
    typed_call!(
        FAMILY,
        0x00aa_10f0,
        super::object_callbacks::release(e, Ptr::new(buf))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
}

// Typed from 00c65040
/// Loads `BSAttachPoints` base data, resizes the pair array, and streams each fixed-string pair.
pub fn bs_attach_points_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b4a0,
        crate::nimain::extra_data::load_binary(e, this, stream)
    );
    e.with_stack(12, |e, locals| {
        let count = locals.addr();
        let first = count + 4;
        let second = count + 8;
        e.mem.set_u32(count, 0);
        typed_call!(
            crate::anim_keys::FAMILY,
            0x00a2_6df0,
            crate::anim_keys::key_ops::stream_read_u32(e, stream, Ptr::new(count))
        );
        let total = e.mem.u32(count);
        typed_call!(
            crate::geometry::FAMILY,
            0x00c4_c920,
            crate::geometry::polygon::resize(e, Ptr::new(this.addr() + ATTACH_POINTS_ARRAY), total)
        );
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            let empty = e.global::<u32>(FIXED_STRING_EMPTY);
            e.mem.set_u32(first, empty);
            let empty = e.global::<u32>(FIXED_STRING_EMPTY);
            e.mem.set_u32(second, empty);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_4df0,
                crate::nimain::stream::load_fixed_string(e, stream.cast(), Ptr::new(first))
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_4df0,
                crate::nimain::stream::load_fixed_string(e, stream.cast(), Ptr::new(second))
            );
            typed_call!(
                FAMILY,
                0x00c6_5490,
                super::runtime_objects::bs_attach_points_add_pair(
                    e,
                    this,
                    Ptr::new(first),
                    Ptr::new(second),
                );
                inline
            );
            let handle = e.mem.u32(second);
            release_fixed_string_handle(e, handle);
            let handle = e.mem.u32(first);
            release_fixed_string_handle(e, handle);
            index += 1;
        }
    });
}

// Typed from 00c65530
/// Allocates and initializes the global `"BSAttachPoints"` `NiFixedString` singleton at `012043ec`.
pub fn fn_00c65530(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    let stored = if block == 0 {
        0
    } else {
        let handle = e
            .call(FIXED_STRING_CREATE, &args![ATTACH_POINTS_NAME])
            .u32();
        e.mem.set_u32(block, handle);
        block
    };
    e.set_global::<u32>(ATTACH_POINTS_STRING, stored);
}

// Typed from 00c655d0
/// Releases and frees the global `"BSAttachPoints"` `NiFixedString` singleton at `012043ec`.
pub fn fn_00c655d0(e: &mut Engine) {
    let string = e.global::<u32>(ATTACH_POINTS_STRING);
    if string != 0 {
        let handle = e.mem.u32(string);
        release_fixed_string_handle(e, handle);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, string]);
    }
    e.set_global::<u32>(ATTACH_POINTS_STRING, 0);
}

// ---------------------------------------------------------------------------
// Ragdoll controller ctor, 8-byte mover, float quicksort (00c7f060..00c852c0)
// ---------------------------------------------------------------------------

const RAGDOLL_CONTROLLER_VTABLE: u32 = 0x010c_4ddc;
const MEMBER_VTABLE: u32 = 0x0107_1aec;
const BONE_TRANSFORM_ARRAY_VTABLE: u32 = 0x010c_4db8;
const BONE_TRANSFORM_ARRAY_DEALLOCATE_CELL: u32 = 0x010c_4dc0;
const RECORD_FLOAT: u32 = 0x010c_4df8;
const FLOAT_AT_280: u32 = 0x0102_2958;
const FLOAT_AT_27C: u32 = 0x0101_7868;
const FLOAT_AT_30: u32 = 0x0101_2068;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const SLOT_RAGDOLL_DATA: u32 = 0x0c;

// Typed from 00c7f060
/// Constructs a `bhkRagdollController`, initializes its pose records, copies/resets pose, and returns `this`.
pub fn fn_00c7f060(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr, word: u32) -> Ptr {
    let base = this.addr();
    let set_u32 = |e: &mut Engine, off: u32, v: u32| e.mem.set_u32(base.wrapping_add(off), v);
    let set_u16 = |e: &mut Engine, off: u32, v: u16| e.mem.set_u16(base.wrapping_add(off), v);
    let set_u8 = |e: &mut Engine, off: u32, v: u8| e.mem.set_u8(base.wrapping_add(off), v);

    set_u32(e, 0, RAGDOLL_CONTROLLER_VTABLE);
    set_u32(e, 0x84, 0);
    set_u32(e, 0x94, 0);
    set_u32(e, 0x98, 0);
    set_u32(e, 0x9c, 0x8000_0000);
    set_u32(e, 0xa0, MEMBER_VTABLE);
    set_u32(e, 0xa4, 0);
    set_u32(e, 0xa8, 0);
    set_u32(e, 0xac, 0);
    set_u32(e, 0x22c, 0);
    set_u32(e, 0x230, 0);
    set_u32(e, 0x234, 0x8000_0000);
    let empty = e.mem.u32(FIXED_STRING_EMPTY);
    set_u32(e, 0x24c, empty);
    set_u32(e, 0x250, 0);
    set_u32(e, 0x260, 0);
    set_u32(e, 0x264, 0);
    set_u32(e, 0x268, 0);
    set_u32(e, 0x26c, 0);
    let empty = e.mem.u32(FIXED_STRING_EMPTY);
    set_u32(e, 0x2a0, empty);
    set_u32(e, 0x2a4, 0);
    set_u32(e, 0x2a8, 0);
    set_u32(e, 0x2ac, 0);
    set_u32(e, 0x2b0, 0);
    set_u32(e, 0x2b4, 0);
    set_u32(e, 0x23c, 0);
    let record_float = x87_quiet_bits(e.mem.u32(RECORD_FLOAT));
    set_u32(e, 0x48, 0);
    set_u32(e, 0x4c, 0);
    set_u8(e, 0x50, 0);
    set_u32(e, 0x54, 0);
    set_u32(e, 0x58, 0);
    set_u32(e, 0x5c, 0);
    set_u8(e, 0x240, 0);
    set_u8(e, 0x241, 1);
    set_u8(e, 0x242, 1);
    let identity = e.mem.bytes(IDENTITY_QUATERNION, 16);
    for record in 0..2u32 {
        let at = 0xf6 + 0x50 * record;
        set_u16(e, at - 2, 0xffff);
        set_u32(e, at + 2, record_float);
        set_u16(e, at, 0xffff);
        e.mem.write(base.wrapping_add(at + 0xa), &[0; 16]);
        e.mem.write(base.wrapping_add(at + 0x1a), &[0; 16]);
        set_u8(e, at + 0x3b, 0);
        set_u8(e, at + 0x3a, 1);
        e.mem.write(base.wrapping_add(at + 0x2a), &identity);
        set_u32(e, at + 0x3e, 0);
        set_u32(e, at + 0x42, 0);
    }
    e.mem.write(base.wrapping_add(0xd0), &[0; 16]);
    e.mem.write(base.wrapping_add(0xe0), &[0; 16]);
    set_u8(e, 0xb4, 0);
    set_u32(e, 0x1a0, 0);
    set_u32(e, 0x19c, 0);
    e.mem.write(base.wrapping_add(0xc0), &identity);
    set_u32(e, 0x1a8, 0);
    for offset in [
        0x1a4, 0x1a5, 0x42, 0xb0, 0x21f, 0x21c, 0x41, 0xb1, 0x220, 0x21d, 0x255, 0x43, 0xb2, 0x221,
        0xb3, 0x222, 0x21e, 0x256, 0x1bd, 0x1ed,
    ] {
        set_u8(e, offset, 0);
    }
    set_u32(e, 0x228, 0);
    set_u8(e, 0x254, 0);
    set_u8(e, 0x190, 0);
    set_u32(e, 0x194, 0);
    set_u32(e, 0x248, 0);
    set_u32(e, 0x258, 0xffff_ffff);
    set_u32(e, 0x88, 0);
    set_u32(e, 0x290, 0x3f80_0000);
    set_u8(e, 0x8c, 0);
    set_u8(e, 0x28c, 0);
    set_u8(e, 0x28d, 0);
    set_u32(e, 0x244, 0);
    set_u8(e, 0x28e, 0);
    let float_at_280 = x87_quiet_bits(e.mem.u32(FLOAT_AT_280));
    set_u8(e, 0x28f, 0);
    set_u32(e, 0x294, 0);
    set_u8(e, 0x243, 0);
    set_u8(e, 0x223, 0);
    set_u32(e, 0x90, 0);
    set_u32(e, 0xc, 2);
    e.mem.write(base.wrapping_add(0x10), &[0; 16]);
    e.mem.write(base.wrapping_add(0x20), &identity);
    let broadcast = e.mem.u32(FLOAT_AT_30);
    for lane in 0..4 {
        set_u32(e, 0x30 + 4 * lane, broadcast);
    }
    set_u32(e, 0x280, float_at_280);
    let float_at_27c = x87_quiet_bits(e.mem.u32(FLOAT_AT_27C));
    set_u16(e, 0x23a, 0);
    set_u32(e, 0x27c, float_at_27c);
    set_u32(e, 0x8, 0);
    set_u8(e, 0x40, 0);
    set_u8(e, 0x284, 1);
    set_u32(e, 0x288, 0xffff_ffff);
    set_u8(e, 0x44, 0);
    set_u8(e, 0x4, 0);
    set_u8(e, 0x198, 0);
    set_u8(e, 0x224, 1);
    set_u16(e, 0x238, 0);

    let skeleton = if first.is_null() {
        0
    } else {
        e.vcall(first.addr(), SLOT_RAGDOLL_DATA, &args![]).u32()
    };
    let pose = if second.is_null() {
        0
    } else {
        e.vcall(second.addr(), SLOT_RAGDOLL_DATA, &args![]).u32()
    };
    let array = e.mem.alloc(0x10);
    let byte_slot = e.mem.alloc(4);
    let dword_slot = e.mem.alloc(4);
    e.mem.set_u32(byte_slot, second.addr() & 0xffff_ff00);
    e.mem.set_u32(dword_slot, 0);
    e.mem.set_u32(array, BONE_TRANSFORM_ARRAY_VTABLE);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0);
    e.mem.set_u32(array + 0xc, 0);
    if skeleton != 0 && pose != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_d3b0,
            crate::havok::ragdoll_motion::copy_pose_to_3d(
                e,
                skeleton,
                pose,
                Ptr::new(array),
                byte_slot,
                dword_slot,
            )
        );
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_e9a0,
        crate::havok::ragdoll_motion::initialize_controller(e, this, first.addr(), word)
    );
    let slot_word = e.mem.u32(byte_slot);
    let slot_dword = e.mem.u32(dword_slot);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_5c00,
        crate::havok::entity_simulation::bhk_ragdoll_controller_reset_pose(
            e, skeleton, array, slot_word, slot_dword
        )
    );
    set_u32(e, 0x2b8, 0);
    e.mem.set_u32(array, BONE_TRANSFORM_ARRAY_VTABLE);
    let buffer = e.mem.u32(array + 4);
    if buffer != 0 {
        let deallocate = e.mem.u32(BONE_TRANSFORM_ARRAY_DEALLOCATE_CELL);
        e.call(deallocate, &args![array, buffer]);
    }
    e.mem.free(dword_slot);
    e.mem.free(byte_slot);
    e.mem.free(array);
    this
}

// Typed from 00c7f900
/// Moves `count` 8-byte elements between `source` and `destination` using per-element `memmove`.
pub fn fn_00c7f900(e: &mut Engine, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    let distance = source.wrapping_sub(destination);
    if destination < source {
        let mut target = destination;
        let mut remaining = count;
        loop {
            let src = distance.wrapping_add(target);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(e, target, src, 8u32)
            );
            target = target.wrapping_add(8);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
        return;
    }
    if destination == source {
        return;
    }
    let mut index = count.wrapping_sub(1) as i32;
    if index < 0 {
        return;
    }
    let mut target = destination.wrapping_add((index as u32).wrapping_mul(8));
    while index >= 0 {
        let src = target.wrapping_add(distance);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7230,
            crate::crt::mem::memmove(e, target, src, 8u32)
        );
        index = index.wrapping_sub(1);
        target = target.wrapping_sub(8);
    }
}

const SORT_ELEMENT_SIZE: u32 = 0x60;
const SORT_KEY_OFFSET: u32 = 0x10;

fn sort_elem_addr(base: u32, index: i32) -> u32 {
    (index as u32)
        .wrapping_mul(SORT_ELEMENT_SIZE)
        .wrapping_add(base)
}

fn swap_sort_elements(e: &mut Engine, a: u32, b: u32) {
    let first = e.mem.u32(a + 0x18);
    let a_key = x87_quiet_bits(e.mem.u32(a + SORT_KEY_OFFSET));
    let a_head: [u32; 4] = std::array::from_fn(|i| e.mem.u32(a + 4 * u32::try_from(i).unwrap()));
    let payload: [u32; 10] =
        std::array::from_fn(|i| e.mem.u32(a + 0x1c + 4 * u32::try_from(i).unwrap()));
    let tail = e.mem.u32(a + 0x50);

    let b_head: [u32; 4] = std::array::from_fn(|i| e.mem.u32(b + 4 * u32::try_from(i).unwrap()));
    for (i, word) in b_head.into_iter().enumerate() {
        e.mem.set_u32(a + 4 * u32::try_from(i).unwrap(), word);
    }
    let b_key = x87_quiet_bits(e.mem.u32(b + SORT_KEY_OFFSET));
    e.mem.set_u32(a + SORT_KEY_OFFSET, b_key);
    let b_field = e.mem.u32(b + 0x14);
    let a_field = e.mem.u32(a + 0x14);
    e.mem.set_u32(a + 0x14, b_field);
    for off in (0x18..=0x40).step_by(4).chain([0x50]) {
        let word = e.mem.u32(b + off);
        e.mem.set_u32(a + off, word);
    }

    e.mem.set_u32(b + SORT_KEY_OFFSET, a_key);
    for (i, word) in a_head.into_iter().enumerate() {
        e.mem.set_u32(b + 4 * u32::try_from(i).unwrap(), word);
    }
    e.mem.set_u32(b + 0x14, a_field);
    e.mem.set_u32(b + 0x18, first);
    for (i, word) in payload.into_iter().enumerate() {
        e.mem
            .set_u32(b + 0x1c + 4 * u32::try_from(i).unwrap(), word);
    }
    e.mem.set_u32(b + 0x50, tail);
}

// Typed from 00c852c0
/// Quicksorts 0x60-byte elements in `low..=high` at `base` ascending by their float key at `+0x10`.
pub fn fn_00c852c0(e: &mut Engine, base: u32, low: i32, high: i32, extra: u32) {
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let center = sort_elem_addr(base, middle);
        // The pivot copy reads these fields even though only the key drives the scans.
        let _ = e.mem.u32(center + 0x18);
        let pivot = x87_load32(x87_quiet_bits(e.mem.u32(center + SORT_KEY_OFFSET)));
        for offset in (0x1c..=0x3c).step_by(4) {
            let _ = e.mem.u32(center + offset);
        }
        let mut i = low;
        let mut j = high;
        loop {
            while x87_load32(e.mem.u32(sort_elem_addr(base, i) + SORT_KEY_OFFSET)) < pivot {
                i = i.wrapping_add(1);
            }
            while x87_load32(e.mem.u32(sort_elem_addr(base, j) + SORT_KEY_OFFSET)) > pivot {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                swap_sort_elements(e, sort_elem_addr(base, j), sort_elem_addr(base, i));
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if low < j {
            typed_call!(FAMILY, 0x00c8_52c0, fn_00c852c0(e, base, low, j, extra));
        }
        if i >= high {
            return;
        }
        low = i;
    }
}

// ---------------------------------------------------------------------------
// Havok stubs, float vectors, character context, pose arrays, frames (00c90330..00d53060)
// ---------------------------------------------------------------------------

// Typed from 00c90330
/// Empty Havok no-op stub.
pub fn fn_00c90330(_e: &mut Engine) {}

// Typed from 00c90340
/// Empty Havok no-op stub.
pub fn fn_00c90340(_e: &mut Engine) {}

fn three_floats_match(e: &Engine, a: u32, b: u32) -> bool {
    (0..3).all(|i| {
        let left = x87_load32(e.mem.u32(a + 4 * i));
        let right = x87_load32(e.mem.u32(b + 4 * i));
        left == right
    })
}

// Typed from 00c9a620
/// Returns whether all three `f32` components at `this` and `other` compare equal.
pub fn fn_00c9a620(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    three_floats_match(e, this.addr(), other.addr())
}

// Typed from 00c9a660
/// Returns whether any of the three `f32` components at `this` and `other` differ or are NaN.
pub fn fn_00c9a660(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    !three_floats_match(e, this.addr(), other.addr())
}

const MINUS_ONE_F32: u32 = 0x0101_2054;
const HUNDRED_F64: u32 = 0x0101_7a40;

// Typed from 00c9a6c0
/// Initializes a 12-byte hit element to `-1.0f` and two copies of `0.0 / [01017a40]` via x87.
pub fn fn_00c9a6c0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let first = x87_quiet_bits(e.mem.u32(MINUS_ONE_F32));
    e.mem.set_u32(base, first);
    let divisor = f64::from_bits(e.mem.u64(HUNDRED_F64));
    let local = x87_store32(x87_div(0.0, divisor));
    let rest = x87_quiet_bits(local);
    e.mem.set_u32(base + 4, rest);
    e.mem.set_u32(base + 8, rest);
}

const CONTEXT_STATE_MANAGER: u32 = 0x0c;
const CONTEXT_CURRENT_STATE: u32 = 0x10;
const CONTEXT_PREVIOUS_STATE: u32 = 0x14;
const CONTEXT_FILTER_ENABLE: u32 = 0x18;
const CONTEXT_MAX_LINEAR_ACCELERATION: u32 = 0x1c;
const CONTEXT_MAX_LINEAR_VELOCITY: u32 = 0x20;
const CONTEXT_GAIN: u32 = 0x24;
const INPUT_DELTA_TIME: u32 = 0x88;
const INPUT_INV_DELTA_TIME: u32 = 0x8c;
const INPUT_VELOCITY: u32 = 0xa0;

fn load_xmm(e: &Engine, addr: u32) -> Xmm {
    std::array::from_fn(|lane| e.mem.f32(addr + 4 * (u32::try_from(lane).unwrap())))
}

fn store_xmm(e: &mut Engine, addr: u32, v: Xmm) {
    for (lane, x) in v.iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * (u32::try_from(lane).unwrap()), x.to_bits());
    }
}

fn xmm_length3(v: Xmm) -> f32 {
    let squares = sse::mulps(v, v);
    sse::sqrt(sse::add(squares[2], sse::add(squares[1], squares[0])))
}

// Typed from 00ca96a0
/// Updates `hkpCharacterContext` state and optionally filters output velocity and acceleration.
pub fn fn_00ca96a0(e: &mut Engine, this: Ptr, input: Ptr, output: Ptr) {
    let this_addr = this.addr();
    let input_addr = input.addr();
    let output_addr = output.addr();
    let velocity = load_xmm(e, input_addr + INPUT_VELOCITY);
    store_xmm(e, output_addr, velocity);
    let manager = e.mem.u32(this_addr + CONTEXT_STATE_MANAGER);
    let current = e.mem.u32(this_addr + CONTEXT_CURRENT_STATE);
    let state = typed_call!(
        crate::ai::FAMILY,
        0x00cb_c510,
        crate::ai::mobile_object_dialogue::controller_current_state(e, Ptr::new(manager), current)
    );
    e.vcall(state, 0x1c, &args![this_addr, input_addr, output_addr]);
    let current = e.mem.u32(this_addr + CONTEXT_CURRENT_STATE);
    if current == e.mem.u32(this_addr + CONTEXT_PREVIOUS_STATE) {
        let manager = e.mem.u32(this_addr + CONTEXT_STATE_MANAGER);
        let state = typed_call!(
            crate::ai::FAMILY,
            0x00cb_c510,
            crate::ai::mobile_object_dialogue::controller_current_state(
                e,
                Ptr::new(manager),
                current
            )
        );
        e.vcall(state, 0x18, &args![this_addr, input_addr, output_addr]);
    }
    let filter = e.mem.u8(this_addr + CONTEXT_FILTER_ENABLE);
    let current = e.mem.u32(this_addr + CONTEXT_CURRENT_STATE);
    e.mem.set_u32(this_addr + CONTEXT_PREVIOUS_STATE, current);
    if filter == 0 {
        return;
    }
    let wanted = load_xmm(e, output_addr);
    let length = x87_load32(xmm_length3(wanted).to_bits());
    let max_velocity_bits = e.mem.u32(this_addr + CONTEXT_MAX_LINEAR_VELOCITY);
    let max_velocity = x87_load32(max_velocity_bits);
    if max_velocity < length {
        let scale = x87_div(x87_m32(max_velocity_bits), length);
        let scale = f32::from_bits(x87_store32(scale));
        store_xmm(e, output_addr, sse::mulps([scale; 4], wanted));
    }
    let inv_delta = x87_quiet(e.mem.f32(input_addr + INPUT_INV_DELTA_TIME));
    let velocity = load_xmm(e, input_addr + INPUT_VELOCITY);
    let filtered = load_xmm(e, output_addr);
    let acceleration = sse::mulps([inv_delta; 4], sse::subps(filtered, velocity));
    let accel_length = x87_load32(xmm_length3(acceleration).to_bits());
    let max_accel = e.mem.u32(this_addr + CONTEXT_MAX_LINEAR_ACCELERATION);
    let ratio = x87_div(accel_length, x87_m32(max_accel));
    store_xmm(e, output_addr, velocity);
    let ratio = x87_load32(x87_store32(ratio));
    let delta = x87_load32(e.mem.u32(input_addr + INPUT_DELTA_TIME));
    let gain = x87_m32(e.mem.u32(this_addr + CONTEXT_GAIN));
    let step = if ratio > 1.0 && e.mem.u32(this_addr + CONTEXT_CURRENT_STATE) != 1 {
        x87_div(x87_mul(delta, gain), ratio)
    } else {
        x87_mul(delta, gain)
    };
    let step = f32::from_bits(x87_store32(step));
    let result = sse::addps(sse::mulps([step; 4], acceleration), velocity);
    store_xmm(e, output_addr, result);
}

const ABS_MASK: u32 = 0x0101_7d10;
const VECTOR_TOLERANCE: u32 = 0x0101_7d00;

// Typed from 00cbb150
/// Activates the entity at `+0x18` when `vector` differs from `+0x30` beyond tolerance in xyz, then stores `vector`.
pub fn fn_00cbb150(e: &mut Engine, this: Ptr, vector: Ptr) {
    let base = this.addr();
    let source = vector.addr();
    let new = load_xmm(e, source);
    let stored = load_xmm(e, base + 0x30);
    let difference = sse::subps(new, stored);
    let absolute: Xmm = std::array::from_fn(|i| {
        f32::from_bits(
            difference[i].to_bits() & e.mem.u32(ABS_MASK + (u32::try_from(i).unwrap()) * 4),
        )
    });
    let tolerance = e.global::<f32>(VECTOR_TOLERANCE);
    let within = sse::cmpps(absolute, [tolerance; 4], 2);
    let mask = (0..4).fold(0u32, |mask, i| mask | ((within[i].to_bits() >> 31) << i));
    if mask & 7 != 7 {
        let object = e.mem.u32(base + 0x18);
        if object != 0 && e.mem.u32(object + 8) != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(object))
            );
        }
    }
    let bytes = e.mem.bytes(source, 16);
    e.mem.write(base + 0x30, &bytes);
}

const POSE_ARRAY_NUM_BONES: u32 = 0x08;
const POSE_ARRAY_BONE_NAMES: u32 = 0x0c;
const POSE_ARRAY_NUM_POSES: u32 = 0x10;
const POSE_ARRAY_POSES: u32 = 0x14;

fn pose_cstrs_equal(e: &Engine, a: u32, b: u32) -> bool {
    let mut offset = 0u32;
    loop {
        let byte = e.mem.u8(a.wrapping_add(offset));
        if byte != e.mem.u8(b.wrapping_add(offset)) {
            return false;
        }
        if byte == 0 {
            return true;
        }
        offset += 1;
    }
}

fn pose_find_bone(e: &Engine, this: u32, name: u32) -> Option<u32> {
    let count = e.mem.u32(this + POSE_ARRAY_NUM_BONES);
    let mut found = false;
    let mut index = 0u32;
    while index < count {
        if found {
            break;
        }
        let names = e.mem.u32(this + POSE_ARRAY_BONE_NAMES);
        let bone = e.mem.u32(names.wrapping_add(index.wrapping_mul(4)));
        if pose_cstrs_equal(e, name, bone) {
            found = true;
        }
        index += 1;
    }
    found.then_some(index)
}

// Typed from 00cc1190
/// Collects sorted collision entries for `first + 0x10`, dispatches per-kind handlers from `second`, and frees the temp array.
pub fn fn_00cc1190(e: &mut Engine, first: Ptr, second: Ptr) {
    let second_addr = second.addr();
    e.with_stack(12, |e, array| {
        let array_addr = array.addr();
        e.mem.set_u32(array_addr, 0);
        e.mem.set_u32(array_addr + 4, 0);
        e.mem.set_u32(array_addr + 8, 0x8000_0000);
        typed_call!(
            crate::havok::FAMILY,
            0x00d0_8260,
            crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(
                e,
                Ptr::new(first.addr() + 0x10),
                array.cast(),
            )
        );
        let mut index: i32 = 0;
        if e.mem.i32(array_addr + 4) > 0 {
            loop {
                let data = e.mem.u32(array_addr);
                let entry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8)));
                let kind = u32::from(e.mem.u8(entry + 1));
                let table = e.mem.u32(second_addr);
                let function = e
                    .mem
                    .u32(table.wrapping_add(kind * 0x50).wrapping_add(0x16c8));
                if function != 0 {
                    let object_a = e.mem.u32(entry + 0x10);
                    let sub_a = object_a.wrapping_add(e.mem.i8(object_a + 0x10) as u32);
                    let object_b = e.mem.u32(entry + 0x14);
                    let word = if e.mem.u8(sub_a + 0xe8) == 5 {
                        let sub_b = object_b.wrapping_add(e.mem.i8(object_b + 0x10) as u32);
                        e.mem.u32(sub_b + 0xcc)
                    } else {
                        e.mem.u32(sub_a + 0xcc)
                    };
                    let target = if e.mem.u8(entry) == 4 {
                        entry + 0x30
                    } else {
                        entry + 0x20
                    };
                    let extra = e.mem.u32(entry + 8);
                    e.call(
                        function,
                        &args![entry, target, object_a, object_b, second_addr, extra, word],
                    );
                }
                index += 1;
                if index >= e.mem.i32(array_addr + 4) {
                    break;
                }
            }
        }
        let router = typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.i32(array_addr + 8);
        e.mem.set_u32(array_addr + 4, 0);
        if capacity >= 0 {
            let bytes = (capacity as u32 & 0x3fff_ffff).wrapping_mul(8);
            let data = e.mem.u32(array_addr);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00cc1360
/// Returns whether every bone name in `skeleton` matches a bone name in this `bhkPoseArray`.
pub fn bhk_pose_array_matches_skeleton(e: &mut Engine, this: Ptr, skeleton: Ptr) -> bool {
    let count = e.mem.i32(skeleton.addr() + 0x1c);
    let mut matches = true;
    let mut index: i32 = 0;
    if count > 0 {
        loop {
            if !matches {
                break;
            }
            let bones = e.mem.u32(skeleton.addr() + 0x18);
            let name = e
                .mem
                .u32(bones.wrapping_add((index as u32).wrapping_mul(8)))
                & 0xffff_fffe;
            if pose_find_bone(e, this.addr(), name).is_none() {
                matches = false;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    matches
}

// Typed from 00cc1420
/// Copies matched 0x30-byte bone transforms for `pose` from this `bhkPoseArray` into `output`.
pub fn bhk_pose_array_copy_pose(e: &mut Engine, this: Ptr, output: Ptr, skeleton: Ptr, pose: u32) {
    let this_addr = this.addr();
    let count = e.mem.i32(skeleton.addr() + 0x1c);
    if count <= 0 {
        return;
    }
    let mut slot = output.addr();
    let mut index: i32 = 0;
    loop {
        let bones = e.mem.u32(skeleton.addr() + 0x18);
        let name = e
            .mem
            .u32(bones.wrapping_add((index as u32).wrapping_mul(8)))
            & 0xffff_fffe;
        if let Some(after) = pose_find_bone(e, this_addr, name) {
            let poses = e.mem.u32(this_addr + POSE_ARRAY_POSES);
            let entry = e.mem.u32(poses.wrapping_add(pose.wrapping_mul(4)));
            let transforms = e.mem.u32(entry + 4);
            let source = transforms
                .wrapping_add(after.wrapping_mul(0x30))
                .wrapping_sub(0x30);
            let bytes = e.mem.bytes(source, 0x30);
            e.mem.write(slot, &bytes);
        }
        slot = slot.wrapping_add(0x30);
        index += 1;
        if index >= count {
            break;
        }
    }
}

fn save_binary_word(e: &mut Engine, stream: u32, source: u32, sizes: u32) {
    let binary = e.mem.u32(stream + 0x250);
    let write = e.mem.u32(binary + 0xc);
    e.mem.set_u32(sizes, 4);
    let written = e
        .call(write, &args![binary, source, 4u32, sizes, 1u32])
        .u32();
    let total = e.mem.u32(binary + 4);
    e.mem.set_u32(binary + 4, total.wrapping_add(written));
}

// Typed from 00cc1610
/// Serializes a `bhkPoseArray`'s bone names and pose transforms to `stream`.
pub fn bhk_pose_array_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let this_addr = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream_addr)
    );
    e.with_stack(4, |e, sizes| {
        let sizes_addr = sizes.addr();
        save_binary_word(e, stream_addr, this_addr + POSE_ARRAY_NUM_BONES, sizes_addr);
        let mut index = 0u32;
        while index < e.mem.u32(this_addr + POSE_ARRAY_NUM_BONES) {
            let names = e.mem.u32(this_addr + POSE_ARRAY_BONE_NAMES);
            let slot = names.wrapping_add(index.wrapping_mul(4));
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_41f0,
                crate::nimain::stream::save_fixed_string(e, stream.cast(), Ptr::new(slot))
            );
            index += 1;
        }
        save_binary_word(e, stream_addr, this_addr + POSE_ARRAY_NUM_POSES, sizes_addr);
        let mut pose_index = 0u32;
        while pose_index < e.mem.u32(this_addr + POSE_ARRAY_NUM_POSES) {
            let poses = e.mem.u32(this_addr + POSE_ARRAY_POSES);
            let pose = e.mem.u32(poses.wrapping_add(pose_index.wrapping_mul(4)));
            save_binary_word(e, stream_addr, pose, sizes_addr);
            let mut transform = 0u32;
            while transform < e.mem.u32(pose) {
                let transforms = e.mem.u32(pose + 4);
                let src = transforms.wrapping_add(transform.wrapping_mul(0x30));
                typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_09a0,
                    crate::havok::shape_queries_and_streams::bhkstream_shape_actions::writes_ten_words_skipping_the_fourth(
                        e,
                        stream_addr,
                        src,
                    )
                );
                transform += 1;
            }
            pose_index += 1;
        }
    });
}

// Typed from 00cf08c0
/// Returns whether two 16-byte vector arrays have equal length and match lane-wise within tolerance.
pub fn fn_00cf08c0(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    let first_addr = first.addr();
    let second_addr = second.addr();
    let count = e.mem.i32(first_addr + 4);
    let mut equal = count == e.mem.i32(second_addr + 4);
    if !equal || count <= 0 {
        return equal;
    }
    let mask: [u32; 4] =
        std::array::from_fn(|lane| e.mem.u32(ABS_MASK + 4 * (u32::try_from(lane).unwrap())));
    let tolerance = e.mem.f32(VECTOR_TOLERANCE);
    let mut index: i32 = 0;
    let mut offset = 0u32;
    loop {
        if !equal {
            break;
        }
        let a_data = e.mem.u32(first_addr);
        let a = load_xmm(e, a_data.wrapping_add(offset));
        let b_data = e.mem.u32(second_addr);
        let b = load_xmm(e, b_data.wrapping_add(offset));
        let difference = sse::subps(a, b);
        equal = (0..4).all(|lane| {
            let magnitude = f32::from_bits(difference[lane].to_bits() & mask[lane]);
            sse::compare(magnitude, tolerance, 2)
        });
        index += 1;
        offset = offset.wrapping_add(0x10);
        if index >= count {
            break;
        }
    }
    equal
}

const VTABLE_BREAKABLE_CONSTRAINT_DATA: u32 = 0x010d_0a1c;

// Typed from 00d4dfc0
/// Constructs `hkpBreakableConstraintData` and initializes its bridge atom twice when `flag != 0`.
pub fn fn_00d4dfc0(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_BREAKABLE_CONSTRAINT_DATA);
    let atom = base + 0xc;
    if flag != 0 {
        let data = e.mem.u32(atom + 8);
        typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(data),
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(e, Ptr::new(atom), this)
        );
    }
    this
}

const ZERO_LENGTH: u32 = 0x0101_1d78;
const NEWTON_THREE: u32 = 0x0101_7718;
const NEWTON_HALF: u32 = 0x0101_6248;

fn shuf_self(v: Xmm, imm: u8) -> Xmm {
    std::array::from_fn(|lane| v[usize::from((imm >> (2 * lane)) & 3)])
}

// Typed from 00d53060
/// Builds an orthonormal frame around `axis` and transforms it into both constraint bodies' local spaces.
pub fn fn_00d53060(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr, axis: Ptr) -> u32 {
    let this_addr = this.addr();
    let axis_addr = axis.addr();
    let magnitude = |e: &Engine, lane: u32| x87_quiet(e.mem.f32(axis_addr + 4 * lane)).abs();
    let x = magnitude(e, 0);
    let y = magnitude(e, 1);
    let z = magnitude(e, 2);
    let (mut smallest, mut kept, mut fallback) = (x, 1u8, 0u8);
    if x > y {
        smallest = y;
        kept = 0;
        fallback = 1;
    }
    let negated = if smallest > z { fallback } else { 2 };
    e.with_stack(0x20, |e, locals| {
        let normal_at = locals.addr();
        let cross_at = normal_at + 0x10;
        let mut v = [0.0f32; 4];
        v[usize::from(kept)] = x87_quiet(e.mem.f32(axis_addr + 4 * u32::from(negated)));
        let flipped = x87_quiet(e.mem.f32(axis_addr + 4 * u32::from(kept))).to_bits() ^ 0x8000_0000;
        v[usize::from(negated)] = f32::from_bits(flipped);
        let zero_length = e.mem.f32(ZERO_LENGTH);
        let three = e.mem.f32(NEWTON_THREE);
        let half = e.mem.f32(NEWTON_HALF);
        let squares = sse::mulps(v, v);
        let length2 = sse::add(squares[2], sse::add(squares[1], squares[0]));
        let estimate = rsqrt_estimate(length2);
        let scaled = sse::mul(sse::mul(length2, estimate), estimate);
        let step = sse::mul(sse::mul(half, estimate), sse::sub(three, scaled));
        let scale = if sse::compare(length2, zero_length, 0) {
            0.0
        } else {
            step
        };
        let normal = sse::mulps([scale; 4], v);
        let a = load_xmm(e, axis_addr);
        let cross = sse::subps(
            sse::mulps(shuf_self(a, 0xc9), shuf_self(normal, 0xd2)),
            sse::mulps(shuf_self(a, 0xd2), shuf_self(normal, 0xc9)),
        );
        store_xmm(e, normal_at, normal);
        store_xmm(e, cross_at, cross);
        let mut last = 0;
        for (body, base) in [(first, 0x20u32), (second, 0x50)] {
            for (offset, source) in [(0u32, axis_addr), (0x10, normal_at), (0x20, cross_at)] {
                let dst = this_addr + base + offset;
                last = typed_call!(
                    crate::havok::FAMILY,
                    0x004b_4ab0,
                    crate::havok::maths::rows_times_vector(e, Ptr::new(dst), body, Ptr::new(source));
                    registers dst, body, source
                )
                .u32();
            }
        }
        last
    })
}

/// Registered native functions for `unplaced-b-017` (29 entries).
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c1_a500, fn_00c1a500(Ptr, u32) -> u32),
        entry!(0x00c1_a550, fn_00c1a550(Ptr, u32) -> u32),
        entry!(0x00c1_a6a0, fn_00c1a6a0(Ptr, u32) -> u32),
        entry!(0x00c1_a6f0, fn_00c1a6f0(Ptr, u32) -> u32),
        entry!(0x00c1_a7d0, fn_00c1a7d0()),
        entry!(0x00c1_aa00, fn_00c1aa00()),
        entry!(0x00c3_2fb0, fn_00c32fb0(Ptr) -> u32),
        entry!(0x00c6_4c40, fn_00c64c40(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c6_4e70, bs_attach_points_dtor(Ptr)),
        entry!(0x00c6_5040, bs_attach_points_load_binary(Ptr, Ptr)),
        entry!(0x00c6_5530, fn_00c65530()),
        entry!(0x00c6_55d0, fn_00c655d0()),
        entry!(0x00c7_f060, fn_00c7f060(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c7_f900, fn_00c7f900(u32, u32, u32)),
        entry!(0x00c8_52c0, fn_00c852c0(u32, i32, i32, u32)),
        entry!(0x00c9_0330, fn_00c90330()),
        entry!(0x00c9_0340, fn_00c90340()),
        entry!(0x00c9_a620, fn_00c9a620(Ptr, Ptr) -> bool),
        entry!(0x00c9_a660, fn_00c9a660(Ptr, Ptr) -> bool),
        entry!(0x00c9_a6c0, fn_00c9a6c0(Ptr)),
        entry!(0x00ca_96a0, fn_00ca96a0(Ptr, Ptr, Ptr)),
        entry!(0x00cb_b150, fn_00cbb150(Ptr, Ptr)),
        entry!(0x00cc_1190, fn_00cc1190(Ptr, Ptr)),
        entry!(0x00cc_1360, bhk_pose_array_matches_skeleton(Ptr, Ptr) -> bool),
        entry!(0x00cc_1420, bhk_pose_array_copy_pose(Ptr, Ptr, Ptr, u32)),
        entry!(0x00cc_1610, bhk_pose_array_save_binary(Ptr, Ptr)),
        entry!(0x00cf_08c0, fn_00cf08c0(Ptr, Ptr) -> bool),
        entry!(0x00d4_dfc0, fn_00d4dfc0(Ptr, u32) -> Ptr),
        entry!(0x00d5_3060, fn_00d53060(Ptr, Ptr, Ptr, Ptr) -> u32),
    ]
}
