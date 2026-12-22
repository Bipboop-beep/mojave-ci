//! Array emitters from FalloutNV.exe 1.4.0.525. Selection rounds the random
//! fraction on store and the index multiplication at the current thread precision.
use super::{data::quiet, volume_emitter, FAMILY};
use crate::native::{float_precision, to_float, Real};
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiTArray;
use engine_core::x87::fistp_chop64;
use engine_core::x87::x87_step;
#[allow(clippy::cast_possible_truncation)]
fn low_word(n: u32) -> u16 {
    n as u16
}
#[allow(clippy::cast_possible_truncation)]
fn low_dword(n: i64) -> u32 {
    n as u32
}

// Typed from 00c61f10
/// Resolve the stream's emitter object through the volume emitter.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b40,
        volume_emitter::link_object(e, this, stream)
    );
}

// Typed from 00c61f60
/// Forward registration to the modifier's stream thunk and preserve its low byte.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    u8::from(engine_core::typed_call!(
        super::FAMILY,
        0x00c2_f4f0,
        super::air_field::register_streamables(e, this, stream)
    ))
}

// Typed from 00c61f80
/// Save the volume emitter and its linked object.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b60,
        volume_emitter::save_binary(e, this, stream)
    );
}

// Typed from 00c61fa0
/// Return the base comparison as an AL result.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    u8::from(typed_call!(
        FAMILY,
        0x00c3_1b80,
        volume_emitter::is_equal(e, this, other)
    ))
}

// Typed from 00c632e0
/// The extra data class has a separate RTTI record.
pub fn extra_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43b8
}

// Typed from 00c63320
/// Return the emitter's RTTI record.
pub fn emitter_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

/// `BSPSysArrayEmitter` (Xbox PDB, 0x6C bytes on PC): vtable `010c36c4`;
/// `NiPSysModifier::m_pkTarget` +0x10, `NiPSysVolumeEmitter::m_pkEmitterObj` +0x54, `eType`
/// +0x58 (0 vertices, 1 specific objects, 2 nodes, by the viewer strings) and `aObjects`
/// (`NiTPrimitiveArray<NiPointer<NiAVObject>>`, the shared `NiTArray` layout) +0x5C.
const VTABLE: u32 = 0x010c_36c4;
const EMITTER_SIZE: u32 = 0x6c;
const TARGET: u32 = 0x10;
const EMITTER_OBJECT: u32 = 0x54;
const ARRAY_TYPE: u32 = 0x58;
const OBJECTS: u32 = 0x5c;
/// The vtable the emitter's constructor gives its array (`010c36b8`) and the
/// `NiTPrimitiveArray` vtable (`010c377c`).
const OBJECTS_VTABLE: u32 = 0x010c_36b8;
const PRIMITIVE_ARRAY_VTABLE: u32 = 0x010c_377c;
/// The cloning process's object map lookup (`00a53c30`, `thiscall` on the map, `(key,
/// The global memory manager (`011f6238`), its `Allocate` (`00aa3e40`, `(size)`) and
/// `Deallocate` (`00aa4060`, `(block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// The imported `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The null pointer `SetAt` compares with (`012043c0`), its guard (`012043c4`, bit 0) and
/// the `atexit` registration (`_atexit` `00ec658f` with `00fddce0`).
const NULL_POINTER: u32 = 0x0120_43c0;
const NULL_POINTER_GUARD: u32 = 0x0120_43c4;
const NULL_POINTER_EXIT: u32 = 0x00fd_dce0;
const SPECIFIC_OBJECT_NAME: u32 = 0x0120_43ac;
const RAND_SCALE: u32 = 0x0102_9790;
/// `NiPoint3::ZERO` (`011f426c`) and the doubles 1.0 (`01012070`) and 0.0 (`01012060`).
const POINT_ZERO: u32 = 0x011f_426c;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `NiAVObject` (PC offsets): parent +0x18, world rotation +0x68, world translation +0x8C,
/// world scale +0x98; a geometry's data +0xB8 (its vertices +0x20, normals +0x24, and the
/// active vertex count through vtable slot 0x90).
const PARENT: u32 = 0x18;
const WORLD_ROTATE: u32 = 0x68;
const WORLD_TRANSLATE: u32 = 0x8c;
const WORLD_SCALE: u32 = 0x98;
const GEOMETRY_DATA: u32 = 0xb8;
/// `NiNode`'s children (`m_pBase` +0xA0, `m_usSize` +0xA6).
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// `NiGetViewerString` (`00a7d330`, `(name)`), its `(label, text)` form `00a7d5e0`, the
/// viewer-string array's add (`0096a610`, `thiscall`, `(&string)`), `strlen` and the
/// formatter `00406d00` (`cdecl`, `(buffer, size, format, text)`).
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const FORMAT: u32 = 0x0040_6d00;
/// `BSPSysArrayEmitter::ms_RTTI` (its first word is the class name), `"ArrayType"`, the
/// object label (`01063e84`) and the three type formats (`"%s = AT_VERTICES"`,
/// `"%s = AT_SPECIFICOBJS"`, `"%s = AT_NODES"`).
const RTTI: u32 = 0x0120_43b0;
const ARRAY_TYPE_LABEL: u32 = 0x010c_3780;
const OBJECT_LABEL: u32 = 0x0106_3e84;
const VERTICES_FORMAT: u32 = 0x010c_37b4;
const SPECIFIC_OBJECTS_FORMAT: u32 = 0x010c_379c;
const NODES_FORMAT: u32 = 0x010c_378c;

type Objects = Ptr<NiTArray>;

/// `InterlockedIncrement` of the count at +4.
fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// Releases a counted reference held in a local: when set, `InterlockedDecrement` of its
/// count and its delete slot (+4) at zero.
fn release(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

/// The emitter's object array.
fn objects(this: Ptr) -> Objects {
    Ptr::new(this.addr().wrapping_add(OBJECTS))
}

/// The address of slot `index` of an array.
fn slot(e: &Engine, array: Objects, index: u32) -> u32 {
    e.get(array, NiTArray::m_pBase)
        .wrapping_add(index.wrapping_mul(4))
}

/// A float drawn as `rand() / 32767.0` (x87 `FILD`, `FDIV`, `FSTP dword`).
fn random_fraction(e: &mut Engine) -> u32 {
    let drawn = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    let scale = e.mem.f64(RAND_SCALE);
    (x87_step(f64::from(drawn)) / scale).single().to_bits()
}

/// The stored fraction is single precision, but the product is rounded at thread precision.
fn scaled_index(fraction: u32, count: f64) -> u32 {
    fn product<R: Real>(fraction: u32, count: f64) -> f64 {
        (R::load(fraction) * R::narrow(count)).wide()
    }
    let value = if float_precision() {
        product::<f32>(fraction, count)
    } else {
        product::<f64>(fraction, count)
    };
    low_dword(fistp_chop64(value))
}

// Typed from 00c61a10
#[allow(clippy::too_many_arguments)]
pub fn construct_with_settings(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    object: u32,
    kind: u32,
    speed: f32,
    speed_variation: f32,
    declination: f32,
    declination_variation: f32,
    angle: f32,
    angle_variation: f32,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    radius: f32,
    radius_variation: f32,
    lifespan: f32,
    lifespan_variation: f32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1bd0,
        volume_emitter::constructor(
            e,
            this,
            name,
            object,
            quiet(speed.to_bits()),
            quiet(speed_variation.to_bits()),
            quiet(declination.to_bits()),
            quiet(declination_variation.to_bits()),
            quiet(angle.to_bits()),
            quiet(angle_variation.to_bits()),
            red,
            green,
            blue,
            alpha,
            quiet(radius.to_bits()),
            quiet(radius_variation.to_bits()),
            quiet(lifespan.to_bits()),
            quiet(lifespan_variation.to_bits())
        )
    );
    init_objects(e, this, kind);
    typed_call!(FAMILY, 0x00c6_2140, setup_array(e, this));
    this
}

// Typed from 00c61b10
/// Install the emitter and embedded array vtables, with a growth step of one.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1af0,
        super::volume_emitter::construct(e, this)
    );
    init_objects(e, this, 2);
    this
}

fn init_objects(e: &mut Engine, this: Ptr, kind: u32) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ARRAY_TYPE), kind);
    let array = objects(this);
    typed_call!(FAMILY, 0x00c6_3260, init_array(e, array, 0, 1));
    e.mem.set_u32(array.addr(), OBJECTS_VTABLE);
}

// Typed from 00c61ba0
/// The volume argument is unused for array emission.
pub fn compute_volume_initial_position_and_velocity(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    velocity: u32,
) {
    typed_call!(
        FAMILY,
        0x00c6_2390,
        get_a_point(e, this, position, velocity)
    );
}

// Typed from 00c61bc0
/// Copy members even when the allocator returns null, as in the translation.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, EMITTER_SIZE)
    );
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c6_1b10, construct(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c6_1c50, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c61c50
/// Resize the destination once, then copy slots from the end, preserving holes.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1b10,
        super::volume_emitter::copy_members(e, this, destination, Ptr::new(cloning))
    );
    let mut count = u32::from(e.get(objects(this), NiTArray::m_usSize));
    if count == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c6_28c0,
        resize_objects(e, objects(destination), count)
    );
    loop {
        let current = count;
        count = count.wrapping_sub(1);
        if current == 0 {
            break;
        }
        let source = slot(e, objects(this), count);
        typed_call!(
            FAMILY,
            0x00c6_2b90,
            set_at(e, objects(destination), count, source)
        );
    }
}

// Typed from 00c61cc0
/// Remap cloned objects in reverse so a removal cannot shift the next lookup.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    typed_call!(
        FAMILY,
        0x00c3_1c90,
        volume_emitter::process_clone(e, this, crate::word_as(cloning))
    );
    // Locals: the emitter's clone (+0), an object's clone (+4), the counted pointer (+8)
    // and the removed pointer (+0xC).
    e.with_stack(0x10, |e, locals| {
        let clone_slot = locals.addr();
        let object_clone = clone_slot.wrapping_add(4);
        let held = clone_slot.wrapping_add(8);
        let removed = clone_slot.wrapping_add(0xc);
        let map = e.mem.u32(cloning);
        if !engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                Ptr::new(map),
                this.addr(),
                Ptr::new(clone_slot)
            )
        ) {
            return;
        }
        let clone = Ptr::new(e.mem.u32(clone_slot));
        let array = objects(clone);
        let mut count = u32::from(e.get(array, NiTArray::m_usSize));
        let mut cloned = 0u32;
        loop {
            let current = count;
            count = count.wrapping_sub(1);
            if current == 0 {
                break;
            }
            let object = e.mem.u32(slot(e, array, count));
            let map = e.mem.u32(cloning);
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(
                    e,
                    Ptr::new(map),
                    object,
                    Ptr::new(object_clone)
                )
            ) {
                cloned = cloned.wrapping_add(1);
                let replacement = e.mem.u32(object_clone);
                e.mem.set_u32(held, replacement);
                if replacement != 0 {
                    add_ref(e, replacement);
                }
                typed_call!(FAMILY, 0x00c6_2b90, set_at(e, array, count, held));
                let pointer = e.mem.u32(held);
                release(e, pointer);
            } else {
                typed_call!(FAMILY, 0x00c6_2d10, remove_at(e, array, removed, count));
                let pointer = e.mem.u32(removed);
                release(e, pointer);
            }
        }
        if cloned != u32::from(e.get(array, NiTArray::m_usSize)) {
            typed_call!(FAMILY, 0x00c6_3030, compact(e, array));
        }
    });
}

// Typed from 00c61e70
/// Allocate an emitter and construct it only on success.
pub fn create(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, EMITTER_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c6_1b10, construct(e, Ptr::new(block)))
}

// Typed from 00c61ef0
/// Only the volume emitter reads the stream here.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b20,
        volume_emitter::load_binary(e, this, stream)
    );
}

// Typed from 00c61f30
/// Rebuild the list before handing the stream to the base object.
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(FAMILY, 0x00c6_2140, setup_array(e, this));
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
}

// Typed from 00c61fc0
/// Append the class, array type and names of the populated slots.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1db0,
        volume_emitter::get_viewer_strings(e, this, strings)
    );
    e.with_stack(0xc, |e, slots| {
        let first = slots.addr().wrapping_add(8);
        let name = e.global::<u32>(RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
        e.mem.set_u32(first, text);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(e, strings, crate::word_as(first))
        );
        let kind = e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE));
        let text = typed_call!(
            FAMILY,
            0x00c6_2090,
            get_viewer_string(e, this, ARRAY_TYPE_LABEL, kind)
        );
        let second = slots.addr().wrapping_add(4);
        e.mem.set_u32(second, text);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(e, strings, crate::word_as(second))
        );
        for count in (0..u32::from(e.get(objects(this), NiTArray::m_usSize))).rev() {
            let object = e.mem.u32(slot(e, objects(this), count));
            if object != 0 {
                let object_name = e.mem.u32(object.wrapping_add(8));
                let text = e
                    .call(NI_GET_VIEWER_STRING_TEXT, &args![OBJECT_LABEL, object_name])
                    .u32();
                e.mem.set_u32(slots.addr(), text);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a610,
                    crate::ai::playercharacter_p4::fn_0096a610(e, strings, crate::word_as(slots))
                );
            }
        }
    });
}

// Typed from 00c62090
/// Allocate space for the label and type suffix, even for an unknown type.
pub fn get_viewer_string(e: &mut Engine, _this: Ptr, label: u32, kind: u32) -> u32 {
    let size = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, label)
    )
    .wrapping_add(0x10);
    let buffer = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let format = match kind {
        0 => Some(VERTICES_FORMAT),
        1 => Some(SPECIFIC_OBJECTS_FORMAT),
        2 => Some(NODES_FORMAT),
        _ => None,
    };
    if let Some(format) = format {
        e.call(FORMAT, &args![buffer, size, format, label]);
    }
    buffer
}

// Typed from 00c62140
/// Clear the old slots, update the emitter node and visit its children backwards.
pub fn setup_array(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00c6_2f40, ni_t_array_remove_all(e, objects(this)));
    let emitter_object = e.mem.u32(this.addr().wrapping_add(EMITTER_OBJECT));
    let node = if emitter_object != 0 {
        e.vcall(emitter_object, 0xc, &[]).u32()
    } else {
        0
    };
    if node == 0 {
        return;
    }
    e.with_stack(0xc, |e, update| {
        e.mem.set_u32(update.addr(), 0);
        for k in 4..9 {
            e.mem.set_u8(update.addr().wrapping_add(k), 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
        );
    });
    for count in (0..u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE)))).rev() {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(children.wrapping_add(count.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00c6_2200, set_object_pointers(e, this, child));
    }
}

// Typed from 00c62200
/// Filter by geometry, named extra data or node, then descend into children.
pub fn set_object_pointers(e: &mut Engine, this: Ptr, object: u32) {
    if object == 0 {
        return;
    }
    let node = e.vcall(object, 0xc, &[]).u32();
    if object == e.mem.u32(this.addr().wrapping_add(EMITTER_OBJECT)) {
        return;
    }
    let keep = match e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) {
        0 => e.vcall(object, 0x18, &[]).u32() != 0,
        1 => {
            let name = e.global::<u32>(SPECIFIC_OBJECT_NAME);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_bdd0,
                crate::scene::extra::get_extra_data(
                    e,
                    crate::word_as(object),
                    crate::word_as(name)
                )
            )
            .addr()
                != 0
        }
        _ => node != 0,
    };
    if keep {
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), object);
            add_ref(e, object);
            typed_call!(FAMILY, 0x00c6_2cc0, append(e, objects(this), held.addr()));
            let pointer = e.mem.u32(held.addr());
            release(e, pointer);
        });
    }
    if node == 0 {
        return;
    }
    for count in (0..u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE)))).rev() {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(children.wrapping_add(count.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00c6_2200, set_object_pointers(e, this, child));
    }
}

// Typed from 00c62390
/// Clamp a draw of exactly one to the last slot before selecting the point source.
pub fn get_a_point(e: &mut Engine, this: Ptr, position: u32, velocity: u32) {
    let count = u32::from(e.get(objects(this), NiTArray::m_usSize));
    let object = if count != 0 {
        let fraction = random_fraction(e);
        let mut index = scaled_index(fraction, f64::from(count));
        if index == count {
            index = index.wrapping_sub(1);
        }
        e.mem.u32(slot(e, objects(this), index))
    } else {
        0
    };
    if e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) == 0 {
        typed_call!(
            FAMILY,
            0x00c6_25f0,
            vertex_point(e, this, object, position, velocity)
        );
    } else {
        typed_call!(
            FAMILY,
            0x00c6_2470,
            object_point(e, this, object, position, velocity)
        );
    }
}

/// Copies three words (an `NiPoint3`).
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for k in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), word);
    }
}

// Typed from 00c62470
/// Type one rotates velocity. Other types can interpolate from the parent and undo target scale.
pub fn object_point(e: &mut Engine, this: Ptr, object: u32, position: u32, velocity: u32) {
    if object == 0 {
        copy_point(e, position, POINT_ZERO);
        return;
    }
    let parent = e.mem.u32(object.wrapping_add(PARENT));
    let kind = e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE));
    if kind == 1 || parent == 0 {
        copy_point(e, position, object.wrapping_add(WORLD_TRANSLATE));
        if e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) == 1 {
            e.with_stack(0xc, |e, rotated| {
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        crate::word_as(object.wrapping_add(WORLD_ROTATE)),
                        crate::word_as(rotated),
                        crate::word_as(velocity)
                    )
                )
                .addr();
                copy_point(e, velocity, result);
            });
        }
        return;
    }
    e.with_stack(0x24, |e, points| {
        let difference = points.addr();
        let scaled = difference.wrapping_add(0xc);
        let sum = difference.wrapping_add(0x18);
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(object.wrapping_add(WORLD_TRANSLATE)),
                crate::word_as(difference),
                crate::word_as(parent.wrapping_add(WORLD_TRANSLATE))
            )
        )
        .addr();
        copy_point(e, position, result);
        let fraction = quiet(random_fraction(e));
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(position),
                crate::word_as(scaled),
                crate::word_as(fraction)
            )
        )
        .addr();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(parent.wrapping_add(WORLD_TRANSLATE)),
                crate::word_as(sum),
                crate::word_as(product)
            )
        )
        .addr();
        copy_point(e, position, result);
    });
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return;
    }
    let scale = quiet(e.mem.u32(target.wrapping_add(WORLD_SCALE)));
    let value = f64::from(f32::from_bits(scale));
    // FCOMP; TEST AH,0x44; JNP: only an ordered equal skips.
    if value == e.mem.f64(ONE_DOUBLE) || value == e.mem.f64(ZERO_DOUBLE) {
        return;
    }
    let inverse = to_float(1.0 / value).to_bits();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(
            e,
            crate::word_as(position),
            crate::word_as(quiet(inverse))
        )
    );
}

// Typed from 00c625f0
/// Draw an active vertex and rotate its normal while preserving velocity length.
pub fn vertex_point(e: &mut Engine, _this: Ptr, object: u32, position: u32, velocity: u32) {
    let geometry = if object != 0 {
        e.vcall(object, 0x18, &[]).u32()
    } else {
        0
    };
    if geometry == 0 {
        copy_point(e, position, POINT_ZERO);
        return;
    }
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    let count = e.vcall(data, 0x90, &[]).u16();
    let fraction = random_fraction(e);
    let mut index = scaled_index(fraction, f64::from(count));
    if index == u32::from(count) {
        index = index.wrapping_sub(1);
    }
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    let vertices = e.mem.u32(data.wrapping_add(0x20));
    copy_point(e, position, vertices.wrapping_add(index.wrapping_mul(0xc)));
    let scale = quiet(e.mem.u32(object.wrapping_add(WORLD_SCALE)));
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(position), crate::word_as(scale))
    );
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    if e.mem.u32(data.wrapping_add(0x24)) == 0 {
        return;
    }
    let normals = e.mem.u32(data.wrapping_add(0x24));
    e.with_stack(0x24, |e, points| {
        let normal = points.addr();
        let rotated = normal.wrapping_add(0xc);
        let scaled = normal.wrapping_add(0x18);
        copy_point(e, normal, normals.wrapping_add(index.wrapping_mul(0xc)));
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(object.wrapping_add(WORLD_ROTATE)),
                crate::word_as(rotated),
                crate::word_as(normal)
            )
        )
        .addr();
        copy_point(e, normal, result);
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(velocity))
        ));
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(normal),
                crate::word_as(scaled),
                crate::word_as(to_float(length).to_bits())
            )
        )
        .addr();
        copy_point(e, velocity, result);
    });
}

// Typed from 00c627e0
/// Changing the source invalidates the collected object list.
pub fn set_emitter_obj(e: &mut Engine, this: Ptr, object: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(EMITTER_OBJECT), object);
    typed_call!(FAMILY, 0x00c6_2140, setup_array(e, this));
}

// Typed from 00c62800
/// Release the array before the modifier and optionally free the emitter.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = objects(this);
    e.mem.set_u32(array.addr(), PRIMITIVE_ARRAY_VTABLE);
    let base = e.get(array, NiTArray::m_pBase);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(base))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1750,
        super::modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), EMITTER_SIZE)
        );
    }
    this
}

/// Restore the base vtable before releasing the slot storage without dispatching `00c62890`.
fn destroy_array_body(e: &mut Engine, this: Objects) {
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    let base = e.get(this, NiTArray::m_pBase);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(base))
    );
}

// Typed from 00c62890
/// Restore the base vtable before releasing the slot storage.
pub fn destroy_array(e: &mut Engine, this: Objects) {
    destroy_array_body(e, this);
}

/// The slot holds a pointer other than null (the code compares it with a null local
/// pointer whose construction and release do nothing).
fn slot_set(e: &Engine, array: Objects, index: u32) -> bool {
    e.mem.u32(slot(e, array, index)) != 0
}

/// `NiPointer::operator=` of the slot with a null local pointer.
fn clear_slot(e: &mut Engine, array: Objects, index: u32) {
    e.with_stack(4, |e, null| {
        e.mem.set_u32(null.addr(), 0);
        let target = slot(e, array, index);
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(target), crate::word_as(null))
        );
        let pointer = e.mem.u32(null.addr());
        release(e, pointer);
    });
}

// Typed from 00c628c0
/// Drop truncated references before copying surviving slots to the new allocation.
pub fn resize_objects(e: &mut Engine, this: Objects, new_max: u32) {
    if new_max == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    if new_max < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = low_word(new_max);
        while index < e.get(this, NiTArray::m_usSize) {
            if slot_set(e, this, u32::from(index)) {
                clear_slot(e, this, u32::from(index));
                let present = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, low_word(new_max));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low_word(new_max));
    if new_max == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let storage = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, capacity << 2)
        )
        .addr();
        e.set(this, NiTArray::m_pBase, storage);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let source = old.wrapping_add(u32::from(index) * 4);
            let target = slot(e, this, u32::from(index));
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(target),
                    crate::word_as(source)
                )
            );
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            clear_slot(e, this, u32::from(index));
            index = index.wrapping_add(1);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00c62b90
/// Track the logical end and the number of occupied slots independently.
pub fn set_at(e: &mut Engine, this: Objects, index: u32, pointer: u32) {
    let guard = e.global::<u32>(NULL_POINTER_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(NULL_POINTER_GUARD, guard | 1);
        e.set_global::<u32>(NULL_POINTER, 0);
        let null = e.global::<u32>(NULL_POINTER);
        if null != 0 {
            add_ref(e, null);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(NULL_POINTER_EXIT))
        );
    }
    let wanted = e.mem.u32(pointer);
    let null = e.global::<u32>(NULL_POINTER);
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.set(this, NiTArray::m_usSize, low_word(index.wrapping_add(1)));
        if wanted != null {
            let present = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, present.wrapping_add(1));
        }
    } else if wanted != null {
        if e.mem.u32(slot(e, this, index)) == e.global::<u32>(NULL_POINTER) {
            let present = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, present.wrapping_add(1));
        }
    } else if e.mem.u32(slot(e, this, index)) != e.global::<u32>(NULL_POINTER) {
        let present = e.get(this, NiTArray::m_usESize);
        e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
    }
    let target = slot(e, this, index);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, crate::word_as(target), crate::word_as(pointer))
    );
}

// Typed from 00c62cc0
/// Grow a full array by its configured step and return the inserted index.
pub fn append(e: &mut Engine, this: Objects, pointer: u32) -> u32 {
    let index = u32::from(e.get(this, NiTArray::m_usSize));
    if index >= u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x00c6_28c0,
            resize_objects(e, this, grow_by.wrapping_add(index))
        );
    }
    typed_call!(FAMILY, 0x00c6_2b90, set_at(e, this, index, pointer));
    index
}

// Typed from 00c62d10
/// Keep the removed object alive across assignment of the null slot.
pub fn remove_at(e: &mut Engine, this: Objects, out: u32, index: u32) -> u32 {
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.mem.set_u32(out, 0);
        let pointer = e.mem.u32(out);
        if pointer != 0 {
            add_ref(e, pointer);
        }
        return out;
    }
    let held = e.mem.u32(slot(e, this, index));
    if held != 0 {
        add_ref(e, held);
    }
    clear_slot(e, this, index);
    if held != 0 {
        let present = e.get(this, NiTArray::m_usESize);
        e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
    }
    let last = u32::from(e.get(this, NiTArray::m_usSize).wrapping_sub(1));
    if index == last {
        let size = e.get(this, NiTArray::m_usSize);
        e.set(this, NiTArray::m_usSize, size.wrapping_sub(1));
    }
    e.mem.set_u32(out, held);
    if held != 0 {
        add_ref(e, held);
    }
    release(e, held);
    out
}

// Typed from 00c62f40
/// Clear each occupied slot and reset both counts.
pub fn ni_t_array_remove_all(e: &mut Engine, this: Objects) {
    let mut index = 0u16;
    while index < e.get(this, NiTArray::m_usSize) {
        clear_slot(e, this, u32::from(index));
        index = index.wrapping_add(1);
    }
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

// Typed from 00c63030
/// Pack occupied slots in order and shrink the allocation to fit.
pub fn compact(e: &mut Engine, this: Objects) {
    if e.get(this, NiTArray::m_usESize) == e.get(this, NiTArray::m_usSize) {
        return;
    }
    if e.get(this, NiTArray::m_usESize) != 0 {
        let mut index = 0u16;
        let mut next = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            if slot_set(e, this, u32::from(index)) {
                let source = slot(e, this, u32::from(index));
                let target = slot(e, this, u32::from(next));
                if e.mem.u32(target) != e.mem.u32(source) {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_5cc0,
                        crate::ai::movement::ni_pointer_assign(
                            e,
                            crate::word_as(target),
                            crate::word_as(source)
                        )
                    );
                }
                next = next.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
    }
    let old = e.get(this, NiTArray::m_pBase);
    let present = e.get(this, NiTArray::m_usESize);
    e.set(this, NiTArray::m_usSize, present);
    e.set(this, NiTArray::m_usMaxSize, present);
    let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if capacity == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let storage = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, capacity << 2)
        )
        .addr();
        e.set(this, NiTArray::m_pBase, storage);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let source = old.wrapping_add(u32::from(index) * 4);
            let target = slot(e, this, u32::from(index));
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(target),
                    crate::word_as(source)
                )
            );
            index = index.wrapping_add(1);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00c63210
/// Destroy the array before the optional memory manager release.
pub fn ni_t_primitive_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Objects,
    flags: u32,
) -> Objects {
    destroy_array_body(e, this);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c63260
/// Initialize the array header and clear all allocated slots.
pub fn init_array(e: &mut Engine, this: Objects, max: u16, grow_by: u16) -> Objects {
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    e.set(this, NiTArray::m_usMaxSize, max);
    e.set(this, NiTArray::m_usGrowBy, grow_by);
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
    let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if capacity == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let storage = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, capacity << 2)
        )
        .addr();
        e.set(this, NiTArray::m_pBase, storage);
    }
    this
}

// Typed from 00c632f0
/// Run the extra data destructor and optionally free its twelve bytes.
pub fn delete_extra(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), crate::word_as(0xcu32))
        );
    }
    this
}
