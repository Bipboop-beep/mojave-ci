//! `NiPSysCollider` base class methods: lifecycle, resolve/update chain, cloning, streaming,
//! equality and viewer strings (`gamebryo-042`: 13 functions).

use super::shared::{
    copy_global_point3, copy_words, push_viewer_class_name, push_viewer_string,
    same_optional_object, stream_read, stream_write,
};
use crate::nimain::helpers::{
    assign_ref_counted, ni_sized_delete, release_ref, viewer_bool_raw, viewer_f32_bits, viewer_ptr,
    viewer_str,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiPSysCollider` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010c_0c4c;
const OBJECT_SIZE: u32 = 0x2c;
const RTTI: u32 = 0x0120_27e8;
const BOUNCE: u32 = 0x08;
const SPAWN_ON_COLLIDE: u32 = 0x0c;
const DIE_ON_COLLIDE: u32 = 0x0d;
const SPAWN_MODIFIER: u32 = 0x10;
const COLLISION_POINT: u32 = 0x14;
const COLLISION_TIME: u32 = 0x20;
const MANAGER: u32 = 0x24;
const NEXT: u32 = 0x28;

/// External offsets and globals.
const POINT_ZERO: u32 = 0x011f_426c;
const DATA_VERTICES: u32 = 0x20;
const MANAGER_TARGET: u32 = 0x10;
const OBJECT_NAME: u32 = 0x08;

/// Vtable slots.
const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const GET_VIEWER_STRINGS_SLOT: u32 = 0x60;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const RESOLVE_SLOT: u32 = 0x8c;
const SPAWN_SLOT: u32 = 0xa4;
const DATA_REMOVE_SLOT: u32 = 0xa4;

/// Viewer-string labels and `"None"` text.
const LABEL_BOUNCE: u32 = 0x010c_0d10;
const LABEL_SPAWN_ON_COLLIDE: u32 = 0x010c_0cfc;
const LABEL_DIE_ON_COLLIDE: u32 = 0x010c_0cec;
const LABEL_SPAWN_MODIFIER: u32 = 0x010c_03a8;
const LABEL_MANAGER: u32 = 0x010c_0ce4;
const TEXT_NONE: u32 = 0x0102_909c;

// Typed from 00c327e0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c32450
pub fn resolve(
    e: &mut Engine,
    this: Ptr,
    start: f32,
    collision_time: u32,
    data: u32,
    index: u32,
) -> u32 {
    let next = e.mem.u32(this.addr().wrapping_add(NEXT));
    if next == 0 {
        return 0;
    }
    let start = x87_quiet_bits(start.to_bits());
    e.vcall(
        next,
        RESOLVE_SLOT,
        &args![start, collision_time, data, index],
    )
    .u32()
}

// Typed from 00c32490
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: u32, index: u32) {
    let base = this.addr();
    let vertex = e
        .mem
        .u32(data.wrapping_add(DATA_VERTICES))
        .wrapping_add((index & 0xffff) * 12);
    copy_words(e, vertex, base.wrapping_add(COLLISION_POINT), 3);
    let spawn = e.mem.u32(base.wrapping_add(SPAWN_MODIFIER));
    if e.mem.u8(base.wrapping_add(SPAWN_ON_COLLIDE)) != 0 && spawn != 0 {
        let manager = e.mem.u32(base.wrapping_add(MANAGER));
        let collision_time = x87_quiet_bits(e.mem.u32(base.wrapping_add(COLLISION_TIME)));
        let system = e.mem.u32(manager.wrapping_add(MANAGER_TARGET));
        let time = x87_quiet_bits(time.to_bits());
        e.vcall(
            spawn,
            SPAWN_SLOT,
            &args![time, collision_time, index, system],
        );
    }
    if e.mem.u8(base.wrapping_add(DIE_ON_COLLIDE)) != 0 {
        e.vcall(data, DATA_REMOVE_SLOT, &args![index]);
    }
}

// Typed from 00c32510
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d450,
        crate::nimain::object::copy_members(e, this, clone, process)
    );
    let (src, dst) = (this.addr(), clone.addr());
    let bounce = x87_quiet_bits(e.mem.u32(src.wrapping_add(BOUNCE)));
    e.mem.set_u32(dst.wrapping_add(BOUNCE), bounce);
    e.mem.set_u8(
        dst.wrapping_add(SPAWN_ON_COLLIDE),
        e.mem.u8(src.wrapping_add(SPAWN_ON_COLLIDE)),
    );
    e.mem.set_u8(
        dst.wrapping_add(DIE_ON_COLLIDE),
        e.mem.u8(src.wrapping_add(DIE_ON_COLLIDE)),
    );
    let next = e.mem.u32(src.wrapping_add(NEXT));
    if next == 0 {
        return;
    }
    let copy = e.vcall(next, CREATE_CLONE_SLOT, &args![process]).u32();
    assign_ref_counted(e, dst.wrapping_add(NEXT), copy);
}

// Typed from 00c32580
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d430,
        crate::nimain::object::process_clone(e, this, process)
    );
    let base = this.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(slot)));
        let clone = e.mem.u32(slot.addr());
        for off in [SPAWN_MODIFIER, MANAGER] {
            let object = e.mem.u32(base.wrapping_add(off));
            if object != 0 {
                let map = e.mem.u32(process.addr());
                let value = if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(object), crate::word_as(slot)); registers map, object, slot).bool() {
                    e.mem.u32(slot.addr())
                } else {
                    e.mem.u32(base.wrapping_add(off))
                };
                e.mem.set_u32(clone.wrapping_add(off), value);
            }
        }
    });
    let next = e.mem.u32(base.wrapping_add(NEXT));
    if next != 0 {
        e.vcall(next, PROCESS_CLONE_SLOT, &args![process]);
    }
}

// Typed from 00c32610
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let base = this.addr();
    let spawn = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    e.mem.set_u32(base.wrapping_add(SPAWN_MODIFIER), spawn);
    let manager = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    e.mem.set_u32(base.wrapping_add(MANAGER), manager);
    let next = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, base.wrapping_add(NEXT), next);
}

// Typed from 00c32680
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d2f0,
        crate::nimain::object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let next = e.mem.u32(this.addr().wrapping_add(NEXT));
    if next != 0 {
        e.vcall(next, REGISTER_STREAMABLES_SLOT, &args![stream]);
    }
    true
}

// Typed from 00c326b0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d470,
        crate::nimain::object::is_equal(e, this, other)
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    if x87_m32(e.mem.u32(b.wrapping_add(BOUNCE))) != x87_m32(e.mem.u32(a.wrapping_add(BOUNCE))) {
        return false;
    }
    if e.mem.u8(a.wrapping_add(SPAWN_ON_COLLIDE)) != e.mem.u8(b.wrapping_add(SPAWN_ON_COLLIDE))
        || e.mem.u8(a.wrapping_add(DIE_ON_COLLIDE)) != e.mem.u8(b.wrapping_add(DIE_ON_COLLIDE))
    {
        return false;
    }
    if !same_optional_object(
        e,
        e.mem.u32(a.wrapping_add(SPAWN_MODIFIER)),
        e.mem.u32(b.wrapping_add(SPAWN_MODIFIER)),
    ) {
        return false;
    }
    if (e.mem.u32(a.wrapping_add(MANAGER)) == 0) != (e.mem.u32(b.wrapping_add(MANAGER)) == 0) {
        return false;
    }
    same_optional_object(
        e,
        e.mem.u32(a.wrapping_add(NEXT)),
        e.mem.u32(b.wrapping_add(NEXT)),
    )
}

// Typed from 00c32780
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    bounce: f32,
    spawn_on_collide: u8,
    die_on_collide: u8,
    spawn_modifier: u32,
) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem
        .set_u32(base.wrapping_add(BOUNCE), x87_quiet_bits(bounce.to_bits()));
    e.mem
        .set_u8(base.wrapping_add(SPAWN_ON_COLLIDE), spawn_on_collide);
    e.mem.set_u32(base, VTABLE);
    e.mem
        .set_u8(base.wrapping_add(DIE_ON_COLLIDE), die_on_collide);
    e.mem
        .set_u32(base.wrapping_add(SPAWN_MODIFIER), spawn_modifier);
    copy_global_point3(e, base.wrapping_add(COLLISION_POINT), POINT_ZERO);
    e.mem.set_u32(base.wrapping_add(COLLISION_TIME), 0);
    e.mem.set_u32(base.wrapping_add(MANAGER), 0);
    e.mem.set_u32(base.wrapping_add(NEXT), 0);
    this
}

// Typed from 00c327f0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let next = e.mem.u32(this.addr().wrapping_add(NEXT));
    if next != 0 {
        release_ref(e, next);
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c32840
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, this, stream)
    );
    let base = this.addr();
    let s = stream.addr();
    e.with_stack(0x0c, |e, frame| {
        let f = frame.addr();
        let count_slot = f + 8;
        e.mem.set_u32(f, s);
        stream_read(e, s, base.wrapping_add(BOUNCE), 4, 4, count_slot);
        stream_read(e, s, f, 1, 1, count_slot);
        let spawn = u8::from(e.mem.u8(f) != 0);
        e.mem.set_u8(base.wrapping_add(SPAWN_ON_COLLIDE), spawn);
        stream_read(e, s, f + 7, 1, 1, count_slot);
        let die = u8::from(e.mem.u8(f + 7) != 0);
        e.mem.set_u8(base.wrapping_add(DIE_ON_COLLIDE), die);
    });
    for _ in 0..3 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, stream.cast())
        );
    }
}

// Typed from 00c32900
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let s = stream.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, s)
    );
    e.with_stack(8, |e, locals| {
        let (byte, slot) = (locals.addr(), locals.addr() + 4);
        stream_write(e, s, base.wrapping_add(BOUNCE), 4, slot);
        e.mem
            .set_u8(byte, e.mem.u8(base.wrapping_add(SPAWN_ON_COLLIDE)));
        stream_write(e, s, byte, 1, slot);
        e.mem
            .set_u8(byte, e.mem.u8(base.wrapping_add(DIE_ON_COLLIDE)));
        stream_write(e, s, byte, 1, slot);
    });
    for off in [SPAWN_MODIFIER, MANAGER, NEXT] {
        let link = e.mem.u32(base.wrapping_add(off));
        e.vcall(s, STREAM_SAVE_LINK_ID_SLOT, &args![link]);
    }
}

// Typed from 00c329c0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d6e0,
        crate::nimain::object::get_viewer_strings(e, this, strings.cast())
    );
    push_viewer_class_name(e, strings, RTTI);
    let bounce = x87_quiet_bits(e.mem.u32(base.wrapping_add(BOUNCE)));
    let text = viewer_f32_bits(e, LABEL_BOUNCE, bounce);
    push_viewer_string(e, strings, text);
    for (label, off) in [
        (LABEL_SPAWN_ON_COLLIDE, SPAWN_ON_COLLIDE),
        (LABEL_DIE_ON_COLLIDE, DIE_ON_COLLIDE),
    ] {
        let flag = e.mem.u8(base.wrapping_add(off));
        let text = viewer_bool_raw(e, label, flag);
        push_viewer_string(e, strings, text);
    }
    let spawn = e.mem.u32(base.wrapping_add(SPAWN_MODIFIER));
    let spawn_name = if spawn != 0 {
        e.mem.u32(spawn.wrapping_add(OBJECT_NAME))
    } else {
        TEXT_NONE
    };
    let text = viewer_str(e, LABEL_SPAWN_MODIFIER, Ptr::new(spawn_name));
    push_viewer_string(e, strings, text);
    let manager = e.mem.u32(base.wrapping_add(MANAGER));
    let text = viewer_ptr(e, LABEL_MANAGER, manager);
    push_viewer_string(e, strings, text);
    let next = e.mem.u32(base.wrapping_add(NEXT));
    if next != 0 {
        e.vcall(next, GET_VIEWER_STRINGS_SLOT, &args![strings]);
    }
}
