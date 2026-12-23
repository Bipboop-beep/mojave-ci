//! `NiScreenLODData`: lifecycle, LOD level/index selection, automatic bound setup, cloning,
//! binary I/O and viewer strings (`00a95c80`..`00a96270`, 15 functions).

use super::bound;
use super::helpers::{
    append_slot_viewer_text, copy_words, ni_alloc, ni_free, ni_new, ni_sized_delete,
    read_u32_stream, resize_lod_array, store_viewer_string_inline, viewer_class_name,
    write_u32_stream, NI_SPRINTF,
};
use super::{lod_data, lod_node};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SCREEN_LOD_DATA_RTTI: u32 = 0x011f_5ee8;
const SCREEN_LOD_DATA_VTABLE: u32 = 0x010a_051c;
const SCREEN_LOD_DATA_SIZE: u32 = 0x30;
const PROPORTION_SIZE: u32 = 4;

const FIELD_BOUND: u32 = 0x08;
const FIELD_BOUND_RADIUS: u32 = 0x14;
const FIELD_WORLD_BOUND: u32 = 0x18;
const FIELD_WORLD_RADIUS: u32 = 0x24;
const FIELD_NUM_PROPORTIONS: u32 = 0x28;
const FIELD_PROPORTIONS: u32 = 0x2c;

const NODE_WORLD_TRANSFORM: u32 = 0x68;
const NODE_WORLD_TRANSLATE: u32 = 0x8c;
const NODE_CHILDREN_DATA: u32 = 0xa0;
const NODE_CHILDREN_COUNT: u32 = 0xa6;
const CHILD_WORLD_BOUND: u32 = 0x20;

const CAMERA_FRUSTUM_LEFT: u32 = 0xdc;
const CAMERA_FRUSTUM_RIGHT: u32 = 0xe0;
const CAMERA_FRUSTUM_TOP: u32 = 0xe4;
const CAMERA_FRUSTUM_BOTTOM: u32 = 0xe8;
const CAMERA_FRUSTUM_ORTHO: u32 = super::camera::FIELD_FRUSTUM_ORTHO;
const CAMERA_LOD_ADJUST: u32 = super::camera::FIELD_LOD_ADJUST;

const BOUND_CENTER_DEFAULT: u32 = 0x011f_426c;
const EMPTY_BOUND: u32 = 0x011f_4288;
const DISTANCE_EPSILON: u32 = 0x0109_59f4;
const TWO_DOUBLE: u32 = 0x0101_1590;

const NAME_BOUND: u32 = 0x010a_05d8;
const NAME_WORLD_BOUND: u32 = 0x010a_05cc;
const FORMAT_PROPORTION: u32 = 0x010a_05b8;
const VIEWER_BUFFER_SIZE: u32 = 0x80;
const TRANSFORM_STACK_SIZE: u32 = 0x34;

fn duplicate_body(e: &mut Engine, this: Ptr) -> Ptr {
    let block = ni_new(e, SCREEN_LOD_DATA_SIZE);
    let copy = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(super::FAMILY, 0x00a9_5cc0, construct(e, Ptr::new(block)))
    };
    let me = this.addr();
    let to = copy.addr();
    let x = e.mem.u32(me + FIELD_BOUND);
    let radius = x87_quiet_bits(e.mem.u32(me + FIELD_BOUND_RADIUS));
    e.mem.set_u32(to.wrapping_add(FIELD_BOUND), x);
    let y = e.mem.u32(me + FIELD_BOUND + 4);
    e.mem.set_u32(to.wrapping_add(FIELD_BOUND + 4), y);
    let z = e.mem.u32(me + FIELD_BOUND + 8);
    e.mem.set_u32(to.wrapping_add(FIELD_BOUND_RADIUS), radius);
    e.mem.set_u32(to.wrapping_add(FIELD_BOUND + 8), z);
    let count = i32::from_ne_bytes(e.mem.u32(me + FIELD_NUM_PROPORTIONS).to_ne_bytes());
    typed_call!(
        super::FAMILY,
        0x00a9_5d60,
        set_num_proportions(e, copy, count)
    );
    let count = e.mem.u32(me + FIELD_NUM_PROPORTIONS);
    let from = e.mem.u32(me + FIELD_PROPORTIONS);
    let into = e.mem.u32(to.wrapping_add(FIELD_PROPORTIONS));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, into, from, count.wrapping_mul(PROPORTION_SIZE))
    );
    copy
}

// Typed from 00a95c80
pub fn get_lod_index(e: &mut Engine, this: Ptr, lod: i32) -> i32 {
    if lod < 0 {
        return 0;
    }
    let count = i32::from_ne_bytes(e.mem.u32(this.addr() + FIELD_NUM_PROPORTIONS).to_ne_bytes());
    lod.min(count)
}

// Typed from 00a95cb0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SCREEN_LOD_DATA_RTTI)
}

// Typed from 00a95cc0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x00aa_09a0, lod_data::construct(e, this));
    e.mem.set_u32(base, SCREEN_LOD_DATA_VTABLE);
    for bound_offset in [FIELD_BOUND, FIELD_WORLD_BOUND] {
        copy_words(e, base + bound_offset, BOUND_CENTER_DEFAULT, 3);
        e.mem.set_u32(base + bound_offset + 0x0c, x87_store32(0.0));
    }
    e.mem.set_u32(base + FIELD_NUM_PROPORTIONS, 0);
    e.mem.set_u32(base + FIELD_PROPORTIONS, 0);
    this
}

// Typed from 00a95d20
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let proportions = e.mem.u32(this.addr() + FIELD_PROPORTIONS);
    e.mem.set_u32(this.addr(), SCREEN_LOD_DATA_VTABLE);
    ni_free(e, proportions);
    typed_call!(super::FAMILY, 0x00aa_09c0, lod_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SCREEN_LOD_DATA_SIZE);
    }
    this
}

// Typed from 00a95d60
pub fn set_num_proportions(e: &mut Engine, this: Ptr, count: i32) {
    resize_lod_array(
        e,
        this.addr() + FIELD_NUM_PROPORTIONS,
        this.addr() + FIELD_PROPORTIONS,
        PROPORTION_SIZE,
        count,
    );
}

// Typed from 00a95de0
pub fn get_lod_level(e: &mut Engine, this: Ptr, camera: Ptr, _unused_1: u32) -> u32 {
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let op = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let me = this.addr();
    let cam = camera.addr();
    let d0 = x87_store32(x87_sub(
        ld(e, me + FIELD_WORLD_BOUND),
        op(e, cam + NODE_WORLD_TRANSLATE),
    ));
    let d1 = x87_store32(x87_sub(
        ld(e, me + FIELD_WORLD_BOUND + 4),
        op(e, cam + NODE_WORLD_TRANSLATE + 4),
    ));
    let d2 = x87_store32(x87_sub(
        ld(e, me + FIELD_WORLD_BOUND + 8),
        op(e, cam + NODE_WORLD_TRANSLATE + 8),
    ));
    let (d0, d1, d2) = (x87_load32(d0), x87_load32(d1), x87_load32(d2));
    let sum = x87_add(x87_mul(d1, d1), x87_mul(d0, d0));
    let length_squared = x87_load32(x87_store32(x87_add(sum, x87_mul(d2, d2))));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, length_squared)
    );
    let distance = x87_load32(x87_store32(x87_load32(x87_store32(root))));
    let radius = ld(e, me + FIELD_WORLD_RADIUS);
    if radius > distance {
        return 0;
    }
    if !PartialOrd::lt(&ld(e, DISTANCE_EPSILON), &distance) && !distance.is_nan() {
        return 0;
    }
    let scale = if e.mem.u8(cam + CAMERA_FRUSTUM_ORTHO) != 0 {
        ld(e, me + FIELD_WORLD_RADIUS)
    } else {
        x87_div(op(e, me + FIELD_WORLD_RADIUS), distance)
    };
    let scale = x87_store32(scale);
    let two = e.mem.f64(TWO_DOUBLE);
    let width = x87_sub(
        ld(e, cam + CAMERA_FRUSTUM_RIGHT),
        op(e, cam + CAMERA_FRUSTUM_LEFT),
    );
    let across = x87_store32(x87_div(two, width));
    let height = x87_sub(
        ld(e, cam + CAMERA_FRUSTUM_TOP),
        op(e, cam + CAMERA_FRUSTUM_BOTTOM),
    );
    let up = x87_store32(x87_div(two, height));
    let (across, up) = (x87_load32(across), x87_load32(up));
    let size = if up < across { across } else { up };
    let size = x87_load32(x87_store32(size));
    let size = x87_mul(size, x87_m32(scale));
    let lod_adjust = e.mem.u32(cam + CAMERA_LOD_ADJUST);
    let size = x87_load32(x87_store32(x87_mul(size, x87_m32(lod_adjust))));
    let count = e.mem.u32(me + FIELD_NUM_PROPORTIONS);
    let mut index = 0u32;
    if count != 0 {
        let mut proportion = e.mem.u32(me + FIELD_PROPORTIONS);
        loop {
            if ld(e, proportion) <= size {
                break;
            }
            index += 1;
            proportion = proportion.wrapping_add(PROPORTION_SIZE);
            if index >= count {
                break;
            }
        }
    }
    index
}

// Typed from 00a95f20
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, SCREEN_LOD_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a9_5cc0, construct(e, Ptr::new(block)))
}

// Typed from 00a95f40
pub fn duplicate(e: &mut Engine, this: Ptr) -> Ptr {
    duplicate_body(e, this)
}

// Typed from 00a95fb0
pub fn auto_set_bound(e: &mut Engine, this: Ptr, node: Ptr) {
    let me = this.addr();
    let n = node.addr();
    typed_call!(
        super::FAMILY,
        0x00a9_91d0,
        lod_node::update_all_children(e, node)
    );
    e.mem.set_u32(me + FIELD_WORLD_RADIUS, x87_store32(0.0));
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(n + NODE_CHILDREN_COUNT)) {
        let children = e.mem.u32(n + NODE_CHILDREN_DATA);
        let child = e.mem.u32(children.wrapping_add(4 * i));
        if child != 0 {
            let child_bound = e.mem.u32(child.wrapping_add(CHILD_WORLD_BOUND));
            let child_bound = if child_bound == 0 {
                EMPTY_BOUND
            } else {
                child_bound
            };
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_f3f0,
                crate::culling::bound::merge(
                    e,
                    Ptr::new(me + FIELD_WORLD_BOUND),
                    Ptr::new(child_bound)
                )
            );
        }
        i += 1;
    }
    e.with_stack(TRANSFORM_STACK_SIZE, |e, inverse| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4880,
            crate::dispatch::math::invert_non_uniform(
                e,
                Ptr::new(n + NODE_WORLD_TRANSFORM),
                inverse.cast()
            )
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_fdd0,
            crate::culling::update::bound_update(
                e,
                Ptr::new(me + FIELD_BOUND),
                Ptr::new(me + FIELD_WORLD_BOUND),
                inverse.cast()
            )
        );
    });
}

// Typed from 00a96030
pub fn create_clone(e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    duplicate_body(e, this)
}

// Typed from 00a960a0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::particles::FAMILY,
        0x00a7_24d0,
        crate::particles::emitter_ctlr_data::link_object(e, this, stream)
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00eb_5410,
        crate::collision::primitives::sphere_save_binary(e, Ptr::new(me + FIELD_BOUND), stream)
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00eb_5410,
        crate::collision::primitives::sphere_save_binary(
            e,
            Ptr::new(me + FIELD_WORLD_BOUND),
            stream,
        )
    );
    e.with_stack(4, |e, count| {
        let count = count.addr();
        write_u32_stream(e, stream, me + FIELD_NUM_PROPORTIONS, count);
        let mut i = 0u32;
        while i < e.mem.u32(me + FIELD_NUM_PROPORTIONS) {
            let at = e.mem.u32(me + FIELD_PROPORTIONS).wrapping_add(4 * i);
            write_u32_stream(e, stream, at, count);
            i += 1;
        }
    });
}

// Typed from 00a96130
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let me = this.addr();
    let them = other.addr();
    if typed_call!(
        crate::geometry::FAMILY,
        0x00a9_26b0,
        crate::geometry::vectors::unequal(
            e,
            Ptr::new(me + FIELD_BOUND),
            Ptr::new(them + FIELD_BOUND)
        )
    ) & 0xff
        != 0
    {
        return false;
    }
    if typed_call!(
        crate::geometry::FAMILY,
        0x00a9_26b0,
        crate::geometry::vectors::unequal(
            e,
            Ptr::new(me + FIELD_WORLD_BOUND),
            Ptr::new(them + FIELD_WORLD_BOUND)
        )
    ) & 0xff
        != 0
    {
        return false;
    }
    let count = e.mem.u32(me + FIELD_NUM_PROPORTIONS);
    if count != e.mem.u32(them + FIELD_NUM_PROPORTIONS) {
        return false;
    }
    let mut mine = e.mem.u32(me + FIELD_PROPORTIONS);
    let gap = e.mem.u32(them + FIELD_PROPORTIONS).wrapping_sub(mine);
    for _ in 0..count {
        let theirs = x87_load32(e.mem.u32(gap.wrapping_add(mine)));
        let value = x87_load32(e.mem.u32(mine));
        if value != theirs {
            return false;
        }
        mine = mine.wrapping_add(PROPORTION_SIZE);
    }
    true
}

// Typed from 00a961a0
pub fn update_world_data(e: &mut Engine, this: Ptr, node: Ptr) {
    let me = this.addr();
    let radius = x87_m32(e.mem.u32(me + FIELD_BOUND_RADIUS));
    if 0.0 == radius {
        typed_call!(super::FAMILY, 0x00a9_5fb0, auto_set_bound(e, this, node));
        return;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_fdd0,
        crate::culling::update::bound_update(
            e,
            Ptr::new(me + FIELD_WORLD_BOUND),
            Ptr::new(me + FIELD_BOUND),
            Ptr::new(node.addr() + NODE_WORLD_TRANSFORM)
        )
    );
}

// Typed from 00a961d0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a8_8a40,
        crate::animation::forwarding::ni_interpolator_load_binary(e, this, stream)
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00a6_9ac0,
        crate::collision::primitives::sphere_load_binary(e, Ptr::new(me + FIELD_BOUND), stream)
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00a6_9ac0,
        crate::collision::primitives::sphere_load_binary(
            e,
            Ptr::new(me + FIELD_WORLD_BOUND),
            stream,
        )
    );
    e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let count = argument + 4;
        read_u32_stream(e, stream, argument, count);
        let proportions = i32::from_ne_bytes(e.mem.u32(argument).to_ne_bytes());
        typed_call!(
            super::FAMILY,
            0x00a9_5d60,
            set_num_proportions(e, this, proportions)
        );
        let mut i = 0u32;
        while i < e.mem.u32(argument) {
            let at = e.mem.u32(me + FIELD_PROPORTIONS).wrapping_add(4 * i);
            read_u32_stream(e, stream, at, count);
            i += 1;
        }
    });
}

// Typed from 00a96270
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(SCREEN_LOD_DATA_RTTI);
        let first_text = viewer_class_name(e, Ptr::new(class_name));
        for step in 0..3 {
            let text = match step {
                0 => first_text,
                1 => typed_call!(
                    super::FAMILY,
                    0x00a7_fb20,
                    bound::get_viewer_string(e, Ptr::new(me + FIELD_BOUND), Ptr::new(NAME_BOUND))
                )
                .addr(),
                _ => typed_call!(
                    super::FAMILY,
                    0x00a7_fb20,
                    bound::get_viewer_string(
                        e,
                        Ptr::new(me + FIELD_WORLD_BOUND),
                        Ptr::new(NAME_WORLD_BOUND)
                    )
                )
                .addr(),
            };
            append_slot_viewer_text(e, strings, slot, text);
        }
    });
    let mut i = 0u32;
    while i < e.mem.u32(me + FIELD_NUM_PROPORTIONS) {
        let text = ni_alloc(e, VIEWER_BUFFER_SIZE);
        let proportions = e.mem.u32(me + FIELD_PROPORTIONS);
        let value = x87_load32(e.mem.u32(proportions.wrapping_add(4 * i)));
        e.call(
            NI_SPRINTF,
            &args![text, VIEWER_BUFFER_SIZE, FORMAT_PROPORTION, i, value],
        );
        store_viewer_string_inline(e, strings.addr(), text);
        i += 1;
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_5c80, get_lod_index(Ptr, i32) -> i32),
        entry!(0x00a9_5cb0, get_rtti() -> Ptr),
        entry!(0x00a9_5cc0, construct(Ptr) -> Ptr),
        entry!(0x00a9_5d20, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_5d60, set_num_proportions(Ptr, i32)),
        entry!(0x00a9_5de0, get_lod_level(Ptr, Ptr, u32) -> u32),
        entry!(0x00a9_5f20, create_object() -> Ptr),
        entry!(0x00a9_5f40, duplicate(Ptr) -> Ptr),
        entry!(0x00a9_5fb0, auto_set_bound(Ptr, Ptr)),
        entry!(0x00a9_6030, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a9_60a0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_6130, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_61a0, update_world_data(Ptr, Ptr)),
        entry!(0x00a9_61d0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_6270, get_viewer_strings(Ptr, Ptr)),
    ]
}
