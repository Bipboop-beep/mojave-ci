//! The blend collision object: `bhkBlendCollisionObject`'s RTTI, member copy, equality,
//! constructor, deleting destructor, clone and constructor-by-heap, the world-data updates it
//! forces, its binary load and save, link object, motion-type synchronisation, motion
//! notification, counter step, named-object blend lookup, first collision object search,
//! recursive value store, bip blend value, motion type change, register streamables and
//! viewer strings.
//!
//! **Threads.** The collision object is updated on the main thread and simulated on the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** The blend values are moved through
//! `FLD`/`FSTP` pairs ([`x87_quiet_bits`]) and multiplied with the exe's SSE single-precision
//! `MULPS`, in the exe's operand order.

use super::actions::enter_scope;
use super::agents::copy_float;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

const TLS_UPDATE_STATE: u32 = 0x2c0;
/// The RTTI structure of this class (next to its object counter) and of the other types the
/// functions cast to.
const RTTI_CLASS: u32 = 0x0126_7e64;
const RTTI_CHILD_OWNER: u32 = 0x011f_4428;
const RTTI_UPDATE_TARGET: u32 = 0x0120_43f8;
const RTTI_MOTION_OBJECT: u32 = 0x0126_81c0;
const RTTI_CONTROLLER: u32 = 0x0126_81f0;
/// `bhkRigidBody::GetPosition` and `GetRotation` (Xbox PDB, `00560bc0` and `00560c20`,
/// `this` = the Havok object, `(out)`), the predicate `008cffa0` (`this` = the Havok object,
/// answers a byte), `NiQuaternion::ToRotation` (Xbox PDB, `004f0180`, `this` = the
/// quaternion, `(matrix out)`), `NiQuaternion::FromRotation` (Xbox PDB, `00a6df40`, `this` =
/// the quaternion out, `(matrix)`) and the vector subtraction `004578c0` (`this -= argument`
/// for three floats).
const RIGID_BODY_GET_POSITION: u32 = 0x0056_0bc0;
const INTERN_STRING: u32 = 0x00a5_b690;
const EMPTY_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The table of float pairs indexed by bits 8 to 12 of the Havok object's word at `+0x2c`.
const FLOAT_PAIR_TABLE: u32 = 0x011b_06d8;
/// Class vtable and object counter.
const VTABLE_CLASS: u32 = 0x010c_53dc;
const COUNT_CLASS: u32 = 0x0126_7e60;

/// The word at `+0x2c` of the Havok object at `object + 8` (`[[object + 8] + 0x2c]`), 0 when
/// there is no such object.
fn havok_word(e: &Engine, object: u32) -> u32 {
    let body = e.mem.u32(object + 8);
    if body == 0 {
        return 0;
    }
    let member = body.wrapping_add(0x10);
    if member == 0 {
        0
    } else {
        e.mem.u32(member + 0x1c)
    }
}

/// The state the constructor leaves: base constructor, vtable and counter, the two floats
/// 0.0 and 1.0 at `+0x18` and `+0x1C`, bit 8 of the word at `+0xC` cleared, `+0x20` = 8 and
/// the rest zero.
fn construct_blend(e: &mut Engine, object: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_b910,
        crate::havok::components::bhknicollisionobject_construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_CLASS);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_add(1));
    e.mem.set_f32(object + 0x18, 0.0);
    e.mem.set_f32(object + 0x1c, 1.0);
    let flags = e.mem.u16(object + 0xc);
    e.mem.set_u16(object + 0xc, flags & 0xfeff);
    e.mem.set_u32(object + 0x20, 8);
    e.mem.set_u32(object + 0x24, 0);
    e.mem.set_u32(object + 0x28, 0);
    e.mem.set_u8(object + 0x14, 0);
}

/// One stream transfer: calls the function at `+function` of the file at `[stream + file_slot]`
/// (`(file, buffer, size, &size, 1)`) and adds the count it answers to the file position at
/// `+4`.
pub(super) fn transfer(
    e: &mut Engine,
    stream: u32,
    file_slot: u32,
    function: u32,
    buffer: u32,
    size: u32,
) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}

/// The notification the motion functions end with: when the Havok object (`this + 0x10`)
/// exists and its word's low seven bits are 8 or 0x1D, runs its virtual slot 0x9C on `+0x24`
/// when that is not 0.
fn notify_object(e: &mut Engine, this: u32) {
    let object = e.mem.u32(this + 0x10);
    if object == 0 {
        return;
    }
    let kind = havok_word(e, object) & 0x7f;
    if kind == 8 || kind == 0x1d {
        let argument = e.mem.u32(this + 0x24);
        if argument != 0 {
            e.vcall(object, 0x9c, &args![argument]);
        }
    }
}

/// `[object + 0x1C]` cast to this class's RTTI (`00653290`), 0 when the field is 0.
fn cast_field(e: &mut Engine, object: u32) -> u32 {
    let field = e.mem.u32(object + 0x1c);
    if field == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(field), crate::word_as(RTTI_CLASS))
        )
        .addr()
    }
}

/// `NiGetViewerString` and its overloads for a float, a bool and a string, `sprintf`-style
/// formatting (`00406d00`, cdecl `(buffer, size, format, value)`), the base
/// `bhkCollisionObject::AddViewerStrings` (`00c66060`, `(this, strings)`) and the array
/// helpers of the viewer-string array.
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const STRINGS_GROW: u32 = 0x0096_ad30;
/// The prefix texts of the five lines (`010c54e0`, `010c54d4`, `010c54c8`, `010c54b8`,
/// `010c54a0`) and the format of the sixth (`010c54b0`).
const PREFIX_FIRST_FLOAT: u32 = 0x010c_54e0;
const PREFIX_SECOND_FLOAT: u32 = 0x010c_54d4;
const PREFIX_FIRST_BOOL: u32 = 0x010c_54c8;
const PREFIX_SECOND_BOOL: u32 = 0x010c_54b8;
const PREFIX_TEXT: u32 = 0x010c_54a0;
const FORMAT_WORD: u32 = 0x010c_54b0;

/// Appends `text` to the viewer-string array: grown by the step at `+0xE` plus the size when
/// the 16-bit size at `+0xA` has reached the capacity at `+0x8`, then stored at the old size.
pub(super) fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00c81570
pub fn bhk_blend_collision_object_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_7e64
}

// Typed from 00c81580
pub fn fn_00c81580(e: &mut Engine, this: Ptr, destination: Ptr, process: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c6_57f0,
        crate::dispatch::forward::forward_37(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(process)
        )
    );
    copy_float(e, this.addr() + 0x1c, destination.addr() + 0x1c);
    copy_float(e, this.addr() + 0x18, destination.addr() + 0x18);
    let word = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u32(destination.addr() + 0x24, word);
}

// Typed from 00c815b0
pub fn bhk_blend_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !(typed_call!(
        crate::havok::FAMILY,
        0x00c8_7fb0,
        crate::havok::collision_object::bhk_collision_object_is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return false;
    }
    let same_1c = e.mem.f32(other.addr() + 0x1c) == e.mem.f32(this.addr() + 0x1c);
    let same_18 = e.mem.f32(other.addr() + 0x18) == e.mem.f32(this.addr() + 0x18);
    same_1c && same_18
}

// Typed from 00c81600
pub fn fn_00c81600(e: &mut Engine, this: Ptr) -> Ptr {
    construct_blend(e, this.addr());
    this
}

// Typed from 00c81640
pub fn bhk_blend_collision_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_c290,
        crate::havok::components::bhknicollisionobject_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x2cu32)
        );
    }
    this
}

// Typed from 00c81670
pub fn bhk_blend_collision_object_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let clone = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x2cu32)
    );
    if clone != 0 {
        construct_blend(e, clone);
    }
    typed_call!(
        FAMILY,
        0x00c8_1580,
        fn_00c81580(e, this, Ptr::new(clone), process)
    );
    clone
}

// Typed from 00c81730
pub fn fn_00c81730(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x2cu32)
    );
    if object == 0 {
        return 0;
    }
    construct_blend(e, object);
    object
}

// Typed from 00c81890
pub fn bhk_blend_collision_object_force_update_world_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let slot = e.tls() + TLS_UPDATE_STATE;
    let state = e.mem.u32(slot);
    if state == 3 {
        return;
    }
    let flags = e.mem.u8(me + 0xc);
    if (flags >> 6) & 1 != 0 {
        if state != 2 {
            typed_call!(
                crate::collision::FAMILY,
                0x00c6_5b00,
                crate::collision::body::ni_to_hk(e, crate::word_as(this))
            );
            let word = e.mem.u16(me + 0xc);
            e.mem.set_u16(me + 0xc, word & 0xffbf);
            return;
        }
    } else if flags & 1 != 0 {
        e.vcall(me, 0xa4, &args![]);
        return;
    }
    let target = e.mem.u32(me + 8);
    if target != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_8bf0,
            crate::culling::update::update_world_transform(e, crate::word_as(target))
        );
    }
}

// Typed from 00c818f0
pub fn bhk_blend_collision_object_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_5800,
        crate::havok::collision_object::bhk_collision_object_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    transfer(e, stream.addr(), 0x24c, 8, this.addr() + 0x18, 4);
    transfer(e, stream.addr(), 0x24c, 8, this.addr() + 0x1c, 4);
    if e.mem.u32(stream.addr() + 4) < 8 {
        e.with_stack(8, |e, scratch| {
            transfer(e, stream.addr(), 0x24c, 8, scratch.addr(), 4);
            transfer(e, stream.addr(), 0x24c, 8, scratch.addr() + 4, 4);
        });
    }
}

// Typed from 00c819a0
pub fn bhk_blend_collision_object_link_object(e: &mut Engine, this: Ptr, source: u32) {
    let me = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_5810,
        crate::havok::collision_object::bhk_collision_object_link_object(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    let flags = e.mem.u16(me + 0xc);
    e.mem.set_u16(me + 0xc, flags | 0x28);
    let object = e.mem.u32(me + 0x10);
    let index = (havok_word(e, object) >> 8) & 0x1f;
    copy_float(e, FLOAT_PAIR_TABLE + index * 8, me + 0x18);
    copy_float(e, FLOAT_PAIR_TABLE + index * 8 + 4, me + 0x1c);
}

// Typed from 00c819f0
pub fn bhk_blend_collision_object_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_5820,
        crate::havok::collision_object::bhk_collision_object_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    transfer(e, stream.addr(), 0x250, 0xc, this.addr() + 0x18, 4);
    transfer(e, stream.addr(), 0x250, 0xc, this.addr() + 0x1c, 4);
}

// Typed from 00c81a50
pub fn bhk_blend_collision_object_synchronize_motion_type(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr() + 0x10);
    if object == 0 {
        return;
    }
    let mode = e.mem.u32(this.addr() + 0x20);
    let body = e.mem.u32(object + 8);
    let byte = if body == 0 {
        None
    } else {
        Some(e.mem.u8(body + 0xe8))
    };
    let call = match mode {
        4 => byte != Some(4),
        1 => matches!(byte, None | Some(4) | Some(5)),
        _ => false,
    };
    if call {
        e.vcall(object, 0xe4, &args![mode]);
    }
}

// Typed from 00c81aa0
pub fn fn_00c81aa0(e: &mut Engine, this: Ptr) {
    notify_object(e, this.addr());
}

// Typed from 00c81ae0
pub fn fn_00c81ae0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let counter = e.mem.u32(me + 0x28);
    e.mem.set_u32(me + 0x28, counter.wrapping_add(1));
    if counter == 0 {
        typed_call!(
            FAMILY,
            0x00c8_1890,
            bhk_blend_collision_object_force_update_world_data(e, this)
        );
        notify_object(e, me);
    }
}

// Typed from 00c81b40
/// No name in the engine map (the class is unconfirmed): `this` in `ECX`, no stack words. Counts
/// the word at `+0x28` down; while it is still positive that is all. Otherwise it is reset to 0
/// and, when the object at `+0x10` exists and its kind is 8 or 0x1d, the virtual function at
/// +0x9c of that object is called with the word at `+0x24` (when it is not null).
pub fn fn_00c81b40(e: &mut Engine, this: u32) {
    let count = (e.mem.u32(this + 0x28) as i32).wrapping_sub(1);
    e.mem.set_u32(this + 0x28, count as u32);
    if count > 0 {
        return;
    }
    let owner = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0x28, 0);
    if owner == 0 {
        return;
    }
    let inner = e.mem.u32(owner + 8);
    let kind = if inner != 0 {
        // `ADD EDX, 0x10` followed by `JZ`: a sum that wraps to zero counts as no object.
        let block = inner.wrapping_add(0x10);
        if block != 0 {
            e.mem.u32(block.wrapping_add(0x1c))
        } else {
            0
        }
    } else {
        0
    } & 0x7f;
    if kind == 8 || kind == 0x1d {
        let target = e.mem.u32(this + 0x24);
        if target != 0 {
            e.vcall(owner, 0x9c, &args![target]);
        }
    }
}

// Typed from 00c81b90
pub fn fn_00c81b90(e: &mut Engine, root: Ptr, name: u32) -> f32 {
    let mut value = 1.0f32;
    if root.addr() == 0 {
        return value;
    }
    let mut found = root.addr();
    if name != 0 {
        let handle = e.call(INTERN_STRING, &args![name]).u32();
        let (object, released) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            let object = engine_core::typed_call!(
                crate::geometry::FAMILY,
                0x00c4_b470,
                crate::geometry::utilities::lookup_handle(
                    e,
                    crate::word_as(root),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                );
                words root, slot, 0u32
            )
            .addr();
            (object, e.mem.u32(slot.addr()))
        });
        if released != e.global::<u32>(EMPTY_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![released.wrapping_sub(8)]);
        }
        if object != 0 {
            found = object;
        }
    }
    let field = e.mem.u32(found + 0x1c);
    if field != 0 {
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(field), crate::word_as(RTTI_CLASS))
        )
        .addr();
        if cast != 0 {
            value = x87_quiet(e.mem.f32(cast + 0x18));
        }
    }
    value
}

// Typed from 00c81c50
pub fn bhk_blend_collision_object_get_first_collision_object(e: &mut Engine, node: Ptr) -> u32 {
    let node = node.addr();
    if node == 0 {
        return 0;
    }
    let own = cast_field(e, node);
    if own != 0 {
        return own;
    }
    let mut result = 0;
    let mut child = 0;
    if e.mem.u16(node + 0xa6) != 0 {
        let first = e.mem.u32(e.mem.u32(node + 0xa0));
        if first != 0 {
            child = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(
                    e,
                    crate::word_as(first),
                    crate::word_as(RTTI_CHILD_OWNER)
                )
            )
            .addr();
            if child != 0 {
                result = cast_field(e, child);
            }
        }
    }
    if result == 0 {
        child = 0;
        if e.mem.u16(node + 0xa6) != 0 {
            let first = e.mem.u32(e.mem.u32(node + 0xa0));
            if first != 0 {
                child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3290,
                    crate::dispatch::scene::cast(
                        e,
                        crate::word_as(first),
                        crate::word_as(RTTI_CHILD_OWNER)
                    )
                )
                .addr();
                if child != 0 {
                    result = cast_field(e, child);
                }
            }
        }
    }
    let cursor = if child == 0 { node } else { child };
    if result != 0 {
        return result;
    }
    let count = u32::from(e.mem.u16(cursor + 0xa6));
    let index = u32::from(e.mem.u16(cursor + 0xa8) != 1);
    if count <= index {
        return 0;
    }
    let candidate = e.mem.u32(e.mem.u32(cursor + 0xa0) + index * 4);
    if candidate == 0 {
        return 0;
    }
    let found = cast_field(e, candidate);
    if found != 0 {
        return found;
    }
    let list = e.vcall(candidate, 0xc, &args![]).u32();
    if list == 0 || e.mem.u16(list + 0xa6) == 0 {
        return 0;
    }
    let mut position = 0u32;
    loop {
        let element = e.mem.u32(e.mem.u32(list + 0xa0) + position * 4);
        let found = cast_field(e, element);
        if found != 0 {
            return found;
        }
        position += 1;
        if position >= u32::from(e.mem.u16(list + 0xa6)) {
            return 0;
        }
    }
}

// Typed from 00c81db0
pub fn fn_00c81db0(e: &mut Engine, node: Ptr, value: u32) {
    let node = node.addr();
    if node == 0 {
        return;
    }
    let field = e.mem.u32(node + 0x1c);
    if field != 0 {
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(field),
                crate::word_as(RTTI_UPDATE_TARGET)
            )
        )
        .addr();
        if cast != 0 {
            let target = e.vcall(cast, 0x3c, &args![]).u32();
            if target != 0 {
                e.mem.set_u32(target + 0x24, value);
            }
        }
    }
    let list = e.vcall(node, 0xc, &args![]).u32();
    if list == 0 || e.mem.u16(list + 0xa6) == 0 {
        return;
    }
    let mut position = 0u32;
    loop {
        let child = e.mem.u32(e.mem.u32(list + 0xa0) + position * 4);
        typed_call!(FAMILY, 0x00c8_1db0, fn_00c81db0(e, Ptr::new(child), value));
        position += 1;
        if position >= u32::from(e.mem.u16(list + 0xa6)) {
            return;
        }
    }
}

// Typed from 00c82580
pub fn bhk_blend_collision_object_get_bip_blend_value(e: &mut Engine, node: Ptr) -> f32 {
    let found = typed_call!(
        FAMILY,
        0x00c8_1c50,
        bhk_blend_collision_object_get_first_collision_object(e, node)
    );
    if found == 0 {
        1.0
    } else {
        x87_quiet(e.mem.f32(found + 0x18))
    }
}

// Typed from 00c821b0
pub fn bhk_blend_collision_object_set_bip_transform(
    e: &mut Engine,
    node: Ptr,
    position: Ptr,
    update: u32,
) {
    let update = update & 0xff != 0;
    if node.addr() == 0 {
        return;
    }
    let a = e.vcall(node.addr(), 0xc, &args![]).u32();
    if a == 0 || e.mem.u16(a + 0xa6) == 0 {
        return;
    }
    let list = e.mem.u32(a + 0xa0);
    let child = e.mem.u32(list);
    if child == 0 {
        return;
    }
    let b = e.vcall(child, 0xc, &args![]).u32();
    if b == 0 || e.mem.u16(b + 0xa6) == 0 {
        return;
    }
    let list = e.mem.u32(b + 0xa0);
    let child = e.mem.u32(list);
    if child == 0 {
        return;
    }
    let c = e.vcall(child, 0xc, &args![]).u32();
    if c == 0 {
        return;
    }
    let object = typed_call!(
        crate::havok::FAMILY,
        0x00c8_1c50,
        crate::havok::blend::bhk_blend_collision_object_get_first_collision_object(
            e,
            crate::word_as(b)
        )
    );
    if object == 0 {
        return;
    }
    let zero_blend = 0.0f32 == e.mem.f32(object + 0x18);
    if e.mem.u32(c + 0x1c) == 0 && !zero_blend {
        return;
    }
    let body = e.mem.u32(object + 0x10);
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let quaternion = f;
        let matrix = f + 0x10;
        let new_position = f + 0x34;
        let copy = f + 0x44;
        let mut rebuilt = false;
        if body != 0
            && (typed_call!(
                crate::ai::FAMILY,
                0x008c_ffa0,
                crate::ai::run_008cfbc0::object_byte(e, crate::word_as(body))
            ) != 0)
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0bc0,
                crate::cell_refs::object_refr::bhk_rigid_body_get_position(
                    e,
                    crate::word_as(body),
                    crate::word_as(new_position)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0c20,
                crate::cell_refs::reference_lifecycle::bhk_rigid_body_get_rotation(
                    e,
                    crate::word_as(body),
                    crate::word_as(quaternion)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x004f_0180,
                crate::animation::bip::to_rotation(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(matrix)
                )
            );
        } else if zero_blend {
            for lane in 0..3u32 {
                let value = e.mem.u32(a + 0x58 + 4 * lane);
                e.mem.set_u32(new_position + 4 * lane, value);
            }
            rebuilt = true;
            typed_call!(
                crate::collision::FAMILY,
                0x00a6_df40,
                crate::collision::body::quaternion_from_rotation(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(a + 0x34)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x004f_0180,
                crate::animation::bip::to_rotation(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(matrix)
                )
            );
        } else {
            for lane in 0..13u32 {
                let value = e.mem.u32(c + 0x68 + 4 * lane);
                e.mem.set_u32(matrix + 4 * lane, value);
            }
        }
        for lane in 0..13u32 {
            let value = e.mem.u32(a + 0x34 + 4 * lane);
            e.mem.set_u32(copy + 4 * lane, value);
        }
        if update || !zero_blend {
            let value = x87_quiet_bits(e.mem.u32(copy + 0x2c));
            e.mem.set_u32(new_position + 8, value);
        }
        let x = e.mem.u32(new_position);
        let y = e.mem.u32(new_position + 4);
        let z = e.mem.u32(new_position + 8);
        if !rebuilt {
            e.mem.set_u32(position.addr(), x);
            e.mem.set_u32(position.addr() + 4, y);
            e.mem.set_u32(position.addr() + 8, z);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_78c0,
                crate::cell_refs::tes::fn_004578c0(
                    e,
                    crate::word_as(position),
                    crate::word_as(a + 0x58)
                )
            );
        }
        e.mem.set_u32(a + 0x58, x);
        e.mem.set_u32(a + 0x5c, y);
        e.mem.set_u32(a + 0x60, z);
        if zero_blend {
            for lane in 0..9u32 {
                let value = e.mem.u32(matrix + 4 * lane);
                e.mem.set_u32(a + 0x34 + 4 * lane, value);
            }
        }
    });
    if update {
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_8bf0,
            crate::culling::update::update_world_transform(e, crate::word_as(a))
        );
        e.with_stack(0x10, |e, record| {
            e.mem.set_f32(record.addr(), 0.0);
            for offset in 4..9u32 {
                e.mem.set_u8(record.addr() + offset, 0);
            }
            e.vcall(a, 0xb8, &args![record]);
        });
    }
}

// Typed from 00c823b0
pub fn bhk_blend_collision_object_set_motion_type(
    e: &mut Engine,
    this: Ptr,
    mode: u32,
    object: u32,
    flag: bool,
) {
    let me = this.addr();
    let mut target = if object == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(object),
                crate::word_as(RTTI_MOTION_OBJECT)
            )
        )
        .addr()
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), mode);
        let special = typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(slot)));
        let start = if special { 0.0f32 } else { 1.0 };
        // The floats for `+0x18` (`low`) and `+0x1C` (`high`).
        let mut low = start;
        let mut high = start;
        if target == 0 {
            target = e.mem.u32(me + 0x10);
        }
        if target != 0 {
            let word = havok_word(e, target);
            let kind = word & 0x7f;
            if kind == 8 || kind == 0x1d {
                let index = (word >> 8) & 0x1f;
                let first = x87_quiet(f32::from_bits(
                    e.global::<u32>(FLOAT_PAIR_TABLE + index * 8),
                ));
                if first > 1.0 {
                    low = 1.0;
                    high = 1.0;
                } else {
                    let second = x87_quiet(f32::from_bits(
                        e.global::<u32>(FLOAT_PAIR_TABLE + index * 8 + 4),
                    ));
                    high = second * start;
                    low = first * start;
                }
                let flags = e.mem.u16(me + 0xc);
                e.mem.set_u16(me + 0xc, flags & 0xfdff);
                if typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(slot))) {
                    if flag {
                        let entity = e.mem.u32(target + 8);
                        if entity != 0 {
                            typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words target);
                            typed_call!(crate::havok::FAMILY, 0x00c9_c1d0, crate::havok::bodies::activate(e, crate::word_as(entity)));
                            typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words target);
                        }
                    }
                    let owner = e.mem.u32(me + 8);
                    if owner != 0 {
                        let controller =
                            typed_call!(crate::scene::FAMILY, 0x00a5_c570, crate::scene::passes::get_controller(e, crate::word_as(owner), crate::word_as(RTTI_CONTROLLER))).addr();
                        if controller != 0 {
                            let bits = e.mem.u16(controller + 8);
                            e.mem.set_u16(controller + 8, bits & 0xfff7);
                        }
                    }
                }
            } else {
                let current = e.mem.u32(slot.addr());
                let accepted = e.vcall(target, 0xe4, &args![current]).bool();
                if !accepted && typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(slot))) {
                    low = 1.0;
                    high = 1.0;
                }
            }
        }
        let previous = e.mem.u32(me + 0x20);
        e.mem.set_u32(me + 0x1c, x87_quiet(high).to_bits());
        e.mem.set_u32(me + 0x18, x87_quiet(low).to_bits());
        let current = e.mem.u32(slot.addr());
        if previous != current
            && (e.mem.u8(me + 0xc) >> 6) & 1 == 0
            && (e.mem.u32(target + 0x10) >> 6) & 1 == 0
        {
            typed_call!(
                FAMILY,
                0x00c8_1890,
                bhk_blend_collision_object_force_update_world_data(e, this)
            );
        }
    });
    typed_call!(
        FAMILY,
        0x00c8_1a50,
        bhk_blend_collision_object_synchronize_motion_type(e, this)
    );
    notify_object(e, me);
}

// Typed from 00cb7610
pub fn bhk_s_p_collision_object_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7fa0,
        crate::havok::collision_object::bhk_collision_object_register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00c825b0
pub fn bhk_blend_collision_object_add_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    let list = strings.addr();
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_6060,
        crate::havok::collision_object::bhk_collision_object_add_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(RTTI_CLASS);
    let mut text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    append_viewer_string(e, list, text);
    for (offset, prefix) in [(0x18u32, PREFIX_FIRST_FLOAT), (0x1c, PREFIX_SECOND_FLOAT)] {
        let value = x87_quiet_bits(e.mem.u32(me + offset));
        text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![prefix, value])
            .u32();
        append_viewer_string(e, list, text);
    }
    let first_bit = u32::from(e.mem.u8(me + 0xd) & 1);
    let second_bit = u32::from((e.mem.u16(me + 0xc) >> 9) & 1);
    for (bit, prefix) in [
        (first_bit, PREFIX_FIRST_BOOL),
        (second_bit, PREFIX_SECOND_BOOL),
    ] {
        let argument = (text & 0xffff_ff00) | bit;
        text = e
            .call(NI_GET_VIEWER_STRING_BOOL, &args![prefix, argument])
            .u32();
        append_viewer_string(e, list, text);
    }
    let value = e.mem.u32(me + 0x24);
    let text = e.with_stack(0x40, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x40u32, FORMAT_WORD, value]);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5e0, crate::nimain::viewer_strings::str_value(e, crate::word_as(PREFIX_TEXT), crate::word_as(buffer)); registers PREFIX_TEXT, buffer)
            .u32()
    });
    append_viewer_string(e, list, text);
    e.mem.set_u32(word, saved);
}

// ---- havok-002: bhkBlendCollisionObjectAddRotation (00c8ff70-00c90240) ----

/// The matrix product at `0043f8d0` (`this` = the left operand, `(result, right)`; answers
/// the result).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `NiMatrix3::GetViewerString` (Xbox PDB, `00a598f0`, `this` = the matrix, `(prefix)`).
const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
/// `InterlockedIncrement` (import slot; the decrement is `INTERLOCKED_DECREMENT` above).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// Class vtable, the nine floats (a 3x3 matrix) the constructor copies to `+0x2c`, the word
/// the class passes to `NiGetViewerString` and the prefix text of the rotation matrix.
const ADD_ROTATION_VTABLE: u32 = 0x010c_6234;
const ADD_ROTATION_DEFAULT_MATRIX: u32 = 0x011a_9448;
const ADD_ROTATION_CLASS_NAME: u32 = 0x0126_81cc;
const ADD_ROTATION_MATRIX_PREFIX: u32 = 0x010c_62f8;

/// Copies the nine words (`REP MOVSD`) of a matrix.
fn copy_matrix_words(e: &mut Engine, from: u32, to: u32) {
    for index in 0..9u32 {
        let value = e.mem.u32(from + 4 * index);
        e.mem.set_u32(to + 4 * index, value);
    }
}

// Typed from 00c8ff70
pub fn bhk_blend_collision_object_add_rotation_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_81cc
}

// Typed from 00c8ff80
/// `bhkBlendCollisionObjectAddRotation::LoadBinary` (Xbox PDB): a jump to `00c818f0`,
/// passing on `this` and its one argument.
pub fn bhk_blend_collision_object_add_rotation_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_18f0,
        crate::havok::blend::bhk_blend_collision_object_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c8ff90
pub fn bhk_blend_collision_object_add_rotation_link_object(e: &mut Engine, this: Ptr, source: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_19a0,
        crate::havok::blend::bhk_blend_collision_object_link_object(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
}

// Typed from 00c8ffa0
pub fn bhk_blend_collision_object_add_rotation_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_7610,
        crate::havok::blend::bhk_s_p_collision_object_register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00c8ffb0
pub fn bhk_blend_collision_object_add_rotation_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_19f0,
        crate::havok::blend::bhk_blend_collision_object_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c8ffc0
pub fn bhk_blend_collision_object_add_rotation_is_equal(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> u8 {
    u8::from(typed_call!(
        crate::havok::FAMILY,
        0x00c8_15b0,
        crate::havok::blend::bhk_blend_collision_object_is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ))
}

// Typed from 00c8ffd0
pub fn fn_00c8ffd0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_1600,
        crate::havok::blend::fn_00c81600(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), ADD_ROTATION_VTABLE);
    copy_matrix_words(e, ADD_ROTATION_DEFAULT_MATRIX, this.addr() + 0x2c);
    this
}

// Typed from 00c90000
pub fn bhk_blend_collision_object_add_rotation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), ADD_ROTATION_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_1550,
        crate::havok::lifecycle::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x50u32)
        );
    }
    this
}

// Typed from 00c90030
pub fn bhk_blend_collision_object_add_rotation_update_world_data(
    e: &mut Engine,
    this: Ptr,
    word: u32,
) {
    let me = this.addr();
    if e.mem.u32(me + 0x10) != 0 {
        typed_call!(
            crate::collision::FAMILY,
            0x00c8_17d0,
            crate::collision::blend::update_world_data(
                e,
                crate::word_as(this),
                crate::word_as(word)
            )
        );
    } else {
        let target = e.mem.u32(me + 8);
        if target != 0 {
            typed_call!(
                crate::culling::FAMILY,
                0x00a6_8bf0,
                crate::culling::update::update_world_transform(e, crate::word_as(target))
            );
        }
    }
    let node = e.mem.u32(me + 8);
    let parent = e.mem.u32(node + 0x18);
    e.with_stack(0x48, |e, area| {
        let second = area.addr() + 0x24;
        let first = e
            .call(MATRIX_MULTIPLY, &args![parent + 0x68, area, node + 0x34])
            .u32();
        let product = e
            .call(MATRIX_MULTIPLY, &args![first, second, me + 0x2c])
            .u32();
        copy_matrix_words(e, product, node + 0x68);
    });
}

// Typed from 00c90090
pub fn bhk_blend_collision_object_add_rotation_copy_from(e: &mut Engine, this: Ptr, other: Ptr) {
    let me = this.addr();
    let other = other.addr();
    let held = e.mem.u32(other + 0x10);
    if held != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![held + 4]);
    }
    typed_call!(
        super::FAMILY,
        0x00c6_b980,
        super::shape_resources::bhk_ni_collision_object_set_world_object(
            e,
            crate::word_as(other),
            Ptr::NULL
        )
    );
    typed_call!(
        super::FAMILY,
        0x00c6_b980,
        super::shape_resources::bhk_ni_collision_object_set_world_object(
            e,
            crate::word_as(this),
            Ptr::new(held)
        )
    );
    copy_float(e, other + 0x1c, me + 0x1c);
    copy_float(e, other + 0x18, me + 0x18);
    let word = e.mem.u32(other + 0x24);
    e.mem.set_u32(me + 0x24, word);
    let world = e.mem.u32(other + 8);
    e.vcall(me, 0x8c, &args![world]);
    if held != 0 && e.call(INTERLOCKED_DECREMENT, &args![held + 4]).u32() == 0 {
        e.vcall(held, 4, &args![]);
    }
}

// Typed from 00c90160
pub fn bhk_blend_collision_object_add_rotation_create_clone(
    e: &mut Engine,
    this: Ptr,
    process: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let clone = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x50u32)
    );
    if clone != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_1600,
            crate::havok::blend::fn_00c81600(e, crate::word_as(clone))
        );
        copy_matrix_words(e, ADD_ROTATION_DEFAULT_MATRIX, clone + 0x2c);
        e.mem.set_u32(clone, ADD_ROTATION_VTABLE);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_1580,
        crate::havok::blend::fn_00c81580(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    copy_matrix_words(e, this.addr() + 0x2c, clone + 0x2c);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c90240
pub fn bhk_blend_collision_object_add_rotation_add_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_25b0,
        crate::havok::blend::bhk_blend_collision_object_add_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(ADD_ROTATION_CLASS_NAME);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    append_viewer_string(e, strings.addr(), text);
    let matrix_text = e
        .call(
            MATRIX_GET_VIEWER_STRING,
            &args![this.addr() + 0x2c, ADD_ROTATION_MATRIX_PREFIX],
        )
        .u32();
    append_viewer_string(e, strings.addr(), matrix_text);
    e.mem.set_u32(word, saved);
}
