//! The phantoms' callbacks and serialisation: `bhkAabbPhantom` (its destructor, constructor,
//! clone, binary load and save, cinfo copy, init, viewer strings and cinfo creation),
//! `bhkAcousticSpacePhantomCallbackShape`'s enter and leave events and `hkpPhantom`'s
//! collidable added and removed notifications.
//!
//! **Threads.** The phantom callbacks and serialisation run on the thread that loads or
//! simulates the world: `Threads::Both` as the family. **Floats.** None of these do
//! float arithmetic; the viewer strings and AABB words are moved as words, as the exe does.

use super::actions::count_up;
use super::actions::enter_scope;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`, `(size)`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// Writes the two AABB corners of the phantom (`this`) to the 32 bytes at its argument
/// (`006288c0`, unnamed in the engine map).
/// `hkpAabbPhantom::hkpAabbPhantom` (Xbox PDB): `(this, aabb, collisionFilterInfo)`.
const HKP_AABB_PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;
/// `hkReferencedObject` release (`00c905b0`, `this` only).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `NiGetViewerString` and the two array helpers of the viewer-string array.
const STRINGS_GROW: u32 = 0x0096_ad30;
/// The word the class passes to `NiGetViewerString`.
const CLASS_NAME_POINTER: u32 = 0x0126_8248;

/// Class vtable and the two base-class vtables the inlined constructors store before it.
const VTABLE_CLASS: u32 = 0x0103_0864;
const VTABLE_PHANTOM: u32 = 0x0103_078c;
const VTABLE_SERIALIZABLE: u32 = 0x0103_0394;
/// Object counters of the three constructors (`bhkSerializable`, `bhkPhantom`,
/// `bhkAabbPhantom`).
const COUNT_SERIALIZABLE: u32 = 0x0126_810c;
const COUNT_PHANTOM: u32 = 0x0126_8238;
const COUNT_CLASS: u32 = 0x0126_8244;

/// The byte swap of the eight cinfo words (`+0x30..+0x3C`, then `+0x20..+0x2C`) that
/// `LoadBinary` and `SaveBinary` apply when the stream's flag byte is not 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [0x30u32, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c] {
        let word = e.mem.u32(cinfo.wrapping_add(offset));
        e.mem.set_u32(cinfo.wrapping_add(offset), word.swap_bytes());
    }
}

/// The inlined `new bhkAabbPhantom`: a 0x18-byte block from the game heap, the base
/// constructors and the three counters; 0 when the allocation fails.
fn construct_aabb_phantom(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_SERIALIZABLE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    count_up(e, COUNT_SERIALIZABLE);
    e.mem.set_u32(object, VTABLE_PHANTOM);
    count_up(e, COUNT_PHANTOM);
    e.mem.set_u32(object, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    e.mem.set_u8(object + 0x14, 0);
    object
}

// Typed from 00c9f530
pub fn bhk_aabb_phantom_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_f3b0,
        crate::havok::world_shapes::bhk_phantom_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c9f5a0
pub fn fn_00c9f5a0(e: &mut Engine) -> u32 {
    construct_aabb_phantom(e)
}

// Typed from 00c9f640
pub fn bhk_aabb_phantom_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = construct_aabb_phantom(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_5900,
        crate::havok::world_object::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    clone
}

// Typed from 00c9f700
pub fn bhk_aabb_phantom_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_5f20,
        crate::havok::world_object::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9f770
pub fn bhk_aabb_phantom_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_6060,
        crate::havok::world_object::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9f830
pub fn bhk_aabb_phantom_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_5880,
        crate::havok::world_object::copy_cinfo(e, crate::word_as(this), crate::word_as(cinfo))
    );
    e.with_stack(0x20, |e, aabb| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_88c0, crate::havok::unplaced_a_006::proxy_get_aabb(e, crate::word_as(this), crate::word_as(aabb)); registers this, aabb);
        for lane in 0..8u32 {
            let word = e.mem.u32(aabb.addr() + 4 * lane);
            e.mem.set_u32(cinfo.addr() + 0x20 + 4 * lane, word);
        }
    });
}

// Typed from 00c9f890
pub fn bhk_aabb_phantom_init(e: &mut Engine, this: Ptr, info: Ptr) {
    let (word, saved) = enter_scope(e);
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let phantom = e.vcall(allocator, 4, &args![0xe0u32]).u32();
    e.mem.set_u16(phantom + 4, 0xe0);
    let collision_info = e.mem.u32(info.addr());
    let phantom = e
        .call(
            HKP_AABB_PHANTOM_CONSTRUCT,
            &args![phantom, info.addr() + 0x20, collision_info],
        )
        .u32();
    e.vcall(this.addr(), 0x8c, &args![phantom]);
    e.call(REMOVE_REFERENCE, &args![phantom]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c9f970
pub fn bhk_aabb_phantom_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_f480, crate::havok::shapes_objects_and_actions::bhkphantom_object::bhk_phantom_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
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
    e.mem.set_u32(word, saved);
}

// Typed from 00c9fa20
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn bhk_aabb_phantom_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x50u32])
            .u32();
        let pad = 0x10 - (block & 0xf);
        let cinfo = block.wrapping_add(pad);
        e.mem.set_u8(cinfo.wrapping_sub(1), pad as u8);
        e.mem.set_u32(cinfo + 0xc, 0);
        e.mem.set_u32(cinfo + 0x10, 0);
        e.mem.set_u32(cinfo + 0x14, 0x8000_0000);
        e.mem.set_u32(cinfo, 0);
        e.mem.set_u32(cinfo + 4, 0);
        e.mem.set_u8(cinfo + 8, 2);
        for lane in 0..8u32 {
            e.mem.set_u32(cinfo + 0x20 + 4 * lane, 0);
        }
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_f830,
                bhk_aabb_phantom_copy_cinfo(e, this, Ptr::new(cinfo))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

/// Size of the local block whose address the acoustic-space callbacks pass on.
const EVENT_BLOCK_SIZE: u32 = 0x80;

/// The object the event is forwarded to: from the second collidable (`other`) take the signed
/// byte at `+0x10` (its owner offset), read the word `+8` of the object at `other + offset`;
/// when that is not 0, the word at `+0x350` of it. Answers 0 when the word is 0.
pub(super) fn event_world(e: &mut Engine, other: u32) -> u32 {
    let owner_offset = e.mem.i8(other.wrapping_add(0x10)) as i32 as u32;
    let owner_word = e.mem.u32(other.wrapping_add(owner_offset).wrapping_add(8));
    if owner_word == 0 {
        0
    } else {
        e.mem.u32(owner_word.wrapping_add(0x350))
    }
}

/// Runs virtual slot `slot` of the object at `+0x28` of `world` on the event block built from
/// the two collidables.
fn forward_event(e: &mut Engine, world: u32, slot: u32, first: u32, other: u32) {
    let target = e.mem.u32(world.wrapping_add(0x28));
    e.with_stack(EVENT_BLOCK_SIZE, |e, block| {
        e.mem.set_u32(block.addr() + 0x20, first);
        e.mem.set_u32(block.addr() + 0x48, other);
        e.vcall(target, slot, &args![block]);
    });
}

// Typed from 00ca0b70
pub fn bhk_acoustic_space_phantom_callback_shape_phantom_enter_event(
    e: &mut Engine,
    _this: u32,
    first: u32,
    other: u32,
    _unused_3: u32,
) {
    let world = event_world(e, other);
    forward_event(e, world, 0x1c, first, other);
}

// Typed from 00ca0bd0
pub fn bhk_acoustic_space_phantom_callback_shape_phantom_leave_event(
    e: &mut Engine,
    _this: u32,
    first: u32,
    other: u32,
) {
    let world = event_world(e, other);
    if world != 0 {
        forward_event(e, world, 0x20, first, other);
    }
}

/// `hkpPhantom` (Xbox PDB) as far as the phantom listener loops read it (PC offsets): the
/// overlap-listener array's data pointer at `+0x8C` and its size at `+0x90`.
const PHANTOM_LISTENERS: u32 = 0x8c;
const PHANTOM_LISTENER_COUNT: u32 = 0x90;

/// The listener at `index` of the phantom's overlap-listener array (data read afresh, as the
/// game's loop does after every callback).
fn listener_at(e: &Engine, this: Ptr, index: i32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(PHANTOM_LISTENERS));
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00ca94c0
pub fn hkp_phantom_fire_collidable_added(e: &mut Engine, this: Ptr, collidable: u32) -> u32 {
    e.with_stack(12, |e, event| {
        e.mem.set_u32(event.addr(), this.addr());
        e.mem.set_u32(event.addr() + 4, collidable);
        e.mem.set_u32(event.addr() + 8, 0);
        let mut index = e.mem.i32(this.addr() + PHANTOM_LISTENER_COUNT);
        loop {
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
            let listener = listener_at(e, this, index);
            if listener != 0 {
                e.vcall(listener, 0, &args![event]);
            }
        }
        e.mem.u32(event.addr() + 8)
    })
}

// Typed from 00ca9520
pub fn hkp_phantom_fire_collidable_removed(e: &mut Engine, this: Ptr, collidable: u32, flag: u8) {
    e.with_stack(12, |e, event| {
        e.mem.set_u32(event.addr(), this.addr());
        e.mem.set_u32(event.addr() + 4, collidable);
        e.mem.set_u8(event.addr() + 8, flag);
        let mut index = e.mem.i32(this.addr() + PHANTOM_LISTENER_COUNT);
        loop {
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
            let listener = listener_at(e, this, index);
            if listener != 0 {
                e.vcall(listener, 4, &args![event]);
            }
        }
    });
}
