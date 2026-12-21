//! The Havok actions: `bhkAction` (its destructor, back-pointer accessor, link, add, remove and
//! viewer strings), `bhkBinaryAction` (its destructor, binary load and save, member copy, link,
//! equality, entity accessors, streamable registration, add, remove and viewer strings) and
//! `bhkAngularDashpotAction` (its cinfo size and RTTI, destructor, deleting destructor, cinfo
//! copy, constructor, clone, binary load and save, cinfo constructor, cinfo creation, init and
//! viewer strings).
//!
//! **Threads.** Actions are added, removed and streamed on the thread that owns the world and
//! simulated on the Havok threads: [`Threads::Both`] as the family. **Floats.** The dashpot's
//! cinfo copies go through `FLD`/`FSTP` pairs, quieted as the x87 does; no arithmetic is done
//! on them.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word (`TLS + 0x2b4`) that the allocating functions set to 0x10 around their work.
const SCOPE_WORD: u32 = 0x2b4;

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
pub(in crate::havok) fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

pub(in crate::havok) fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

// ---- bhkAction ----

/// `bhkWorld` functions: `Add_ov3` (Xbox PDB, `(world, action)`) and the unnamed
/// `bhkworld.obj` function `00c69580` (`(world, action)`, answers a byte).
/// `bhkAction` class vtable and object counter.
const VTABLE_ACTION: u32 = 0x0102_016c;
const COUNT_ACTION: u32 = 0x0126_8154;
/// Offset of the `bhkWorld` pointer in the Havok world object.
const WORLD_BHK_WORLD: u32 = 0x350;

// Typed from 00c87970
pub fn bhk_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_ACTION);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_ACTION);
    e.set_global(COUNT_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_77b0,
        crate::havok::world_shapes::bhk_serializable_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c879e0
pub fn fn_00c879e0(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let mut value = 0;
    if this.addr() != 0 {
        let action = e.mem.u32(this.addr() + 8);
        if action != 0 {
            value = e.mem.u32(action + 0x10);
        }
    }
    e.mem.set_u32(out.addr(), value);
    value
}

// Typed from 00c87a10
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn bhk_action_link(e: &mut Engine, this: Ptr, link: u32) {
    if this.addr() != 0 {
        let action = e.mem.u32(this.addr() + 8);
        if action != 0 {
            let back_pointer = if link as u8 != 0 { this.addr() } else { 0 };
            e.mem.set_u32(action + 0x10, back_pointer);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c90,
        crate::havok::world_shapes::bhk_ref_object_link(
            e,
            crate::word_as(this),
            crate::word_as(link)
        );
        words this, link
    );
}

// Typed from 00c87a70
pub fn bhk_action_add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let (word, saved) = enter_scope(e);
    let mut added = false;
    let action = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if action != 0 {
        if world.addr() == 0 {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let current = e.vcall(this.addr(), 0x94, &args![]).u32();
            if current != e.mem.u32(world.addr() + 8) {
                e.vcall(this.addr(), 0xa0, &args![]);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_b3c0,
                    crate::havok::world_queries::bhk_world_add_ov3(
                        e,
                        crate::word_as(world),
                        crate::word_as(action)
                    )
                );
                added = true;
            }
        }
    }
    e.mem.set_u32(word, saved);
    added
}

// Typed from 00c87b40
pub fn bhk_action_remove(e: &mut Engine, this: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let hk_world = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if hk_world == 0 {
        0
    } else {
        e.mem.u32(hk_world + WORLD_BHK_WORLD)
    };
    let removed = if world == 0 {
        0
    } else {
        let action = e.mem.u32(this.addr() + 8);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_9580,
            crate::havok::world_queries::remove_action(
                e,
                crate::word_as(world),
                crate::word_as(action)
            )
        ))
        .u8()
    };
    e.mem.set_u32(word, saved);
    removed
}

/// `NiGetViewerString` and the two array helpers of the viewer-string array.
const STRINGS_GROW: u32 = 0x0096_ad30;
/// The word the `bhkAction` class passes to `NiGetViewerString`.
const ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8158;

// Typed from 00c87be0
pub fn bhk_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_78c0,
        crate::havok::world_shapes::bhk_serializable_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(ACTION_CLASS_NAME_POINTER);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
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
}

// ---- bhkBinaryAction ----

/// `NiObject::RegisterStreamables` thunk (`00a81fe0`, a jump to `00a5d2f0`; `(this, stream)`).
/// The word the `bhkBinaryAction` class passes to `NiGetViewerString`.
const BINARY_ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8198;
/// `bhkBinaryAction` class vtable and object counter.
const VTABLE_BINARY_ACTION: u32 = 0x010c_5ef4;
const COUNT_BINARY_ACTION: u32 = 0x0126_8194;

/// The cinfo: virtual slot 0xB4 (`CreateCinfo`) given a scratch out-pointer.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32())
}

/// `this ? [this + 8] : 0`: the Havok action.
pub(super) fn havok_action(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        0
    } else {
        e.mem.u32(this + 8)
    }
}

/// The entity at `offset` (0x18 or 0x1C) of the Havok action of `this`, 0 when there is none.
fn entity_of(e: &Engine, this: u32, offset: u32) -> u32 {
    let action = havok_action(e, this);
    if action == 0 {
        0
    } else {
        e.mem.u32(action + offset)
    }
}

/// `[entity + 0xC]`, 0 for no entity.
fn entity_owner(e: &Engine, entity: u32) -> u32 {
    if entity == 0 {
        0
    } else {
        e.mem.u32(entity + 0xc)
    }
}

// Typed from 00c8a720
pub fn bhk_binary_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_BINARY_ACTION);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_BINARY_ACTION);
    e.set_global(COUNT_BINARY_ACTION, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x00c8_7970, bhk_action_destructor(e, this));
}

// Typed from 00c8a7a0
pub fn bhk_binary_action_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7650,
        crate::havok::methods::bhk_serializable_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 0);
}

// Typed from 00c8a850
pub fn bhk_binary_action_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    let cinfo = cinfo_of(e, this);
    let first = e.mem.u32(cinfo + 4);
    let owner_a = entity_owner(e, first);
    let second = e.mem.u32(cinfo + 8);
    let owner_b = entity_owner(e, second);
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 0);
    let map = e.mem.u32(process.addr());
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), process.addr());
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), owner_a, slot)
        ) {
            let found = e.mem.u32(slot.addr());
            let body = if found == 0 { 0 } else { e.mem.u32(found + 8) };
            e.mem.set_u32(cinfo + 4, body);
        }
        if owner_b != 0 {
            let object = if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), owner_b, slot)
            ) {
                e.mem.u32(slot.addr())
            } else {
                e.vcall(owner_b, 0x48, &args![process]).u32()
            };
            let body = if object == 0 {
                0
            } else {
                e.mem.u32(object + 8)
            };
            e.mem.set_u32(cinfo + 8, body);
        }
    });
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7600, crate::havok::rigid_body_serialization::bhkserializable_object::bhk_serializable_copy_members(e,crate::word_as(this),crate::word_as(clone),crate::word_as(process)));
}

// Typed from 00c8a910
pub fn bhk_binary_action_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let first = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let second = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let cinfo = cinfo_of(e, this);
    if first != 0 {
        let body = e.mem.u32(first + 8);
        e.mem.set_u32(cinfo + 4, body);
        let other = if second == 0 {
            0
        } else {
            e.mem.u32(second + 8)
        };
        e.mem.set_u32(cinfo + 8, other);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7670,
        crate::havok::methods::bhk_serializable_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c8a980
pub fn bhk_binary_action_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00ba_87d0,
        crate::dispatch::forward::forward_34(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    let same_a = entity_of(e, this.addr(), 0x18) == entity_of(e, other.addr(), 0x18);
    let same_b = entity_of(e, this.addr(), 0x1c) == entity_of(e, other.addr(), 0x1c);
    same_a && same_b
}

// Typed from 00c8aa00
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn fn_00c8aa00(e: &mut Engine, this: Ptr, which: u32) -> u32 {
    let offset = if which as u8 == b'A' || which as u8 == b'a' {
        0x18
    } else {
        0x1c
    };
    let entity = entity_of(e, this.addr(), offset);
    entity_owner(e, entity)
}

// Typed from 00c8aa40
pub fn bhk_binary_action_set_rigid_body_a(e: &mut Engine, this: Ptr, body: Ptr) {
    let action = havok_action(e, this.addr());
    if action != 0 {
        let hk_body = e.mem.u32(body.addr() + 8);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_4ce0,
            crate::havok::methods::hkp_binary_action_set_entity_a(
                e,
                crate::word_as(action),
                crate::word_as(hk_body)
            )
        );
    }
}

// Typed from 00c8aa60
pub fn bhk_binary_action_set_rigid_body_b(e: &mut Engine, this: Ptr, body: Ptr) {
    let action = havok_action(e, this.addr());
    if action != 0 {
        let hk_body = e.mem.u32(body.addr() + 8);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_4d30,
            crate::havok::methods::hkp_binary_action_set_entity_b(
                e,
                crate::word_as(action),
                crate::word_as(hk_body)
            )
        );
    }
}

// Typed from 00c8aa80
pub fn bhk_binary_action_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let entity = entity_of(e, this.addr(), 0x1c);
    let owner = entity_owner(e, entity);
    if owner != 0 {
        e.vcall(owner, 0x54, &args![stream]);
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_1fe0,
        crate::nimain::skin_partition::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        );
        registers this, stream
    )
    .u32()
}

// Typed from 00c8aac0
pub fn bhk_binary_action_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    for offset in [0x18u32, 0x1c] {
        let entity = entity_of(e, this.addr(), offset);
        let owner = entity_owner(e, entity);
        e.vcall(stream.addr(), 0x30, &args![owner]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7850,
        crate::havok::rigid_body_serialization::bhkserializable_state::bhk_serializable_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c8ab30
pub fn bhk_binary_action_add(e: &mut Engine, this: Ptr, world: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let mut added = 0;
    if havok_action(e, this.addr()) != 0 {
        if world.addr() == 0 {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let entity = entity_of(e, this.addr(), 0x1c);
            let owner = entity_owner(e, entity);
            let accepted = owner == 0 || e.vcall(owner, 0x9c, &args![world]).bool();
            if accepted {
                added = u8::from(typed_call!(
                    FAMILY,
                    0x00c8_7a70,
                    bhk_action_add(e, this, world)
                ));
            }
        }
    }
    e.mem.set_u32(word, saved);
    added
}

// Typed from 00c8ac00
pub fn bhk_binary_action_remove(e: &mut Engine, this: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let hk_world = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if hk_world == 0 {
        0
    } else {
        e.mem.u32(hk_world + WORLD_BHK_WORLD)
    };
    let mut removed = 0;
    if world != 0 {
        removed = typed_call!(FAMILY, 0x00c8_7b40, bhk_action_remove(e, this));
        let entity = entity_of(e, this.addr(), 0x1c);
        let fixed_world = e.vcall(world, 0x94, &args![]).u32();
        let fixed_entity = if fixed_world == 0 {
            0
        } else {
            e.mem.u32(fixed_world + 0x24)
        };
        if entity == fixed_entity {
            let action = havok_action(e, this.addr());
            if action != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_4d30,
                    crate::havok::methods::hkp_binary_action_set_entity_b(
                        e,
                        crate::word_as(action),
                        0u32
                    )
                );
            }
        }
    }
    e.mem.set_u32(word, saved);
    removed
}

// Typed from 00c8ad40
pub fn bhk_binary_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_7be0,
        bhk_action_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(BINARY_ACTION_CLASS_NAME_POINTER);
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

// ---- bhkAngularDashpotAction ----

/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`, `(size)`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `bhkRefObject` constructor (`00c87c30`).
/// `bhkBinaryAction`: the unnamed cinfo copy (`00c8a800`, `(this, cinfo)`) and clone lock.
/// `hkpAngularDashpotAction::hkpAngularDashpotAction` (Xbox PDB):
/// `(this, bodyA, bodyB, 0)`; answers the constructed object.
/// `hkReferencedObject` release (`00c905b0`, `this` only).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The word the `bhkAngularDashpotAction` class passes to `NiGetViewerString`.
const DASHPOT_CLASS_NAME_POINTER: u32 = 0x0126_85d4;

/// Class vtable and the two base-class vtables the inlined constructors store before it, with
/// the object counters of the three constructors (`bhkAction`, `bhkBinaryAction`,
/// `bhkAngularDashpotAction`).
const VTABLE_DASHPOT_CLASS: u32 = 0x010c_97e4;
const VTABLE_DASHPOT_BINARY_ACTION: u32 = 0x010c_5ef4;
const VTABLE_DASHPOT_ACTION: u32 = 0x0102_016c;
const COUNT_DASHPOT_ACTION: u32 = 0x0126_8154;
const COUNT_DASHPOT_BINARY_ACTION: u32 = 0x0126_8194;
const COUNT_DASHPOT_CLASS: u32 = 0x0126_85d0;
/// The default vector (four floats) the cinfo copy uses when there is no Havok action, and the
/// two float constants of the cinfo constructor (`+0x20`, `+0x24`).
const DEFAULT_VECTOR: u32 = 0x0126_83b0;
const DEFAULT_STRENGTH: u32 = 0x0101_e2bc;
const DEFAULT_DAMPING: u32 = 0x0101_3ea4;

/// The byte swap of the six cinfo words `+0x10..+0x24` that `LoadBinary` and `SaveBinary` apply
/// when the stream's flag byte is not 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [0x10u32, 0x14, 0x18, 0x1c, 0x20, 0x24] {
        let word = e.mem.u32(cinfo.wrapping_add(offset));
        e.mem.set_u32(cinfo.wrapping_add(offset), word.swap_bytes());
    }
}

/// The inlined `new bhkAngularDashpotAction`: a 0x10-byte block from the game heap, the base
/// constructors and the three counters; 0 when the allocation fails.
fn construct_dashpot_action(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_DASHPOT_ACTION);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_DASHPOT_ACTION);
    e.mem.set_u32(object, VTABLE_DASHPOT_BINARY_ACTION);
    count_up(e, COUNT_DASHPOT_BINARY_ACTION);
    e.mem.set_u32(object, VTABLE_DASHPOT_CLASS);
    count_up(e, COUNT_DASHPOT_CLASS);
    object
}

// Typed from 00cc32f0
pub fn bhk_angular_dashpot_action_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x30
}

// Typed from 00cc4180
pub fn bhk_angular_dashpot_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_DASHPOT_CLASS);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_DASHPOT_CLASS);
    e.set_global(COUNT_DASHPOT_CLASS, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x00c8_a720, bhk_binary_action_destructor(e, this));
}

// Typed from 00cc41f0
pub fn bhk_angular_dashpot_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85d4
}

// Typed from 00cc4200
pub fn bhk_angular_dashpot_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cc_4180,
        bhk_angular_dashpot_action_destructor(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x10u32)
        );
    }
    this
}

// Typed from 00cc4220
pub fn bhk_angular_dashpot_action_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a800, crate::havok::triangle_and_weapon_shapes::support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(e,crate::word_as(this),crate::word_as(cinfo)));
    let action = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let single = |e: &Engine, offset: u32| {
        if action == 0 {
            0
        } else {
            x87_quiet_bits(e.mem.u32(action + offset))
        }
    };
    let damping = single(e, 0x34);
    e.mem.set_u32(cinfo.addr() + 0x24, damping);
    let vector = if action == 0 {
        DEFAULT_VECTOR
    } else {
        action + 0x20
    };
    for lane in 0..4u32 {
        let word = x87_quiet_bits(e.mem.u32(vector + 4 * lane));
        e.mem.set_u32(cinfo.addr() + 0x10 + 4 * lane, word);
    }
    let strength = single(e, 0x30);
    e.mem.set_u32(cinfo.addr() + 0x20, strength);
}

// Typed from 00cc42a0
pub fn fn_00cc42a0(e: &mut Engine) -> u32 {
    construct_dashpot_action(e)
}

// Typed from 00cc4340
pub fn bhk_angular_dashpot_action_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = construct_dashpot_action(e);
    e.vcall(this.addr(), 0xd0, &args![clone, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    clone
}

// Typed from 00cc4400
pub fn bhk_angular_dashpot_action_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_a7a0,
        bhk_binary_action_load_binary(e, this, stream)
    );
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc4460
pub fn bhk_angular_dashpot_action_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    typed_call!(
        FAMILY,
        0x00c8_aac0,
        bhk_binary_action_save_binary(e, this, stream)
    );
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc4500
pub fn fn_00cc4500(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for offset in [0u32, 4, 8, 0x10, 0x14, 0x18, 0x1c] {
        e.mem.set_u32(me + offset, 0);
    }
    let strength = x87_quiet_bits(e.global::<u32>(DEFAULT_STRENGTH));
    e.mem.set_u32(me + 0x20, strength);
    let damping = x87_quiet_bits(e.global::<u32>(DEFAULT_DAMPING));
    e.mem.set_u32(me + 0x24, damping);
    for lane in 0..4u32 {
        let word = x87_quiet_bits(e.global::<u32>(DEFAULT_VECTOR + 4 * lane));
        e.mem.set_u32(me + 0x10 + 4 * lane, word);
    }
    this
}

// Typed from 00cc4560
pub fn bhk_angular_dashpot_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00cc_4500, fn_00cc4500(e, Ptr::new(block))).addr()
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            typed_call!(
                FAMILY,
                0x00cc_4220,
                bhk_angular_dashpot_action_copy_cinfo(e, this, Ptr::new(cinfo))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc4610
pub fn bhk_angular_dashpot_action_init(e: &mut Engine, this: Ptr, info: Ptr) {
    let (word, saved) = enter_scope(e);
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let body_a = e.mem.u32(info.addr() + 4);
    let body_b = e.mem.u32(info.addr() + 8);
    let action = typed_call!(
        FAMILY,
        0x00d4_dbe0,
        super::geometry_vectors::hkp_angular_dashpot_action_construct(
            e,
            crate::word_as(block),
            body_a,
            body_b,
            0
        )
    )
    .addr();
    let strength = x87_quiet_bits(e.mem.u32(info.addr() + 0x20));
    e.mem.set_u32(action + 0x30, strength);
    let damping = x87_quiet_bits(e.mem.u32(info.addr() + 0x24));
    e.mem.set_u32(action + 0x34, damping);
    for lane in 0..4u32 {
        let word = e.mem.u32(info.addr() + 0x10 + 4 * lane);
        e.mem.set_u32(action + 0x20 + 4 * lane, word);
    }
    e.vcall(this.addr(), 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc4740
pub fn bhk_angular_dashpot_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_ad40,
        bhk_binary_action_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(DASHPOT_CLASS_NAME_POINTER);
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
