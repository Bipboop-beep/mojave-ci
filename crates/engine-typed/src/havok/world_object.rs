//! `bhkWorldObject`: its destructor, equality thunk, Add, cinfo copy, member copy, link
//! object/link, the AV object property get/set, the filter word setters, the display
//! geometry's create/destroy, the binary stream functions and the viewer strings.
//! A `bhkWorldObject` keeps its Havok object at `+8`; most functions reach, through its
//! `+0x10` area, a linked object (`[[hk + 0x10] + 8]`) and a 32-bit word at `hk + 0x10 +
//! 0x1C` whose upper half and bit 14 the setters change.
//! Runs on the main and AI threads; no floats of its own.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope};
use super::character_controller::release_ni_object;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The key used when the caller passes none (an address in `.data`, used as the key value
/// itself).
const DEFAULT_PROPERTY_KEY: u32 = 0x011f_4280;
/// `00c6d840`: thiscall on the Havok world object, (output pair, key, flag) with `RET 0xc`;
/// returns the output pair, whose first word is the value.
const GET_PROPERTY: u32 = 0x00c6_d840;
/// `hkpWorldObject::removeProperty` (`00cd2a50`, `this` = the Havok object, `(out, key)`) and
/// `addProperty` (`00cd2be0`, `(key, value, 0)`), Xbox PDB names.
/// The vtable `bhkSerializable` stores, its live-object counter and its destructor body
/// (`00c877b0`), which `~bhkWorldObject` runs.
const SERIALIZABLE_VTABLE: u32 = 0x0103_0394;
const SERIALIZABLE_COUNT: u32 = 0x0126_810c;
/// `bhkWorld::Add` (`00c6b0a0`, `this` = the world, `(havok object)`).
/// `NiStream::GetObjectFromLinkID` (`00a63430`, `this` = the stream, no further argument) as
/// `LinkObject` calls it, and the dynamic-cast test `00653290` (`this` = an object, `(rtti)`,
/// answers `this` or 0).
const STREAM_GET_LINKED_OBJECT: u32 = 0x00a6_3430;
/// The RTTI records `LinkObject` tests the object and the linked object against.
const RTTI_THIS: u32 = 0x0126_81c0;
const RTTI_LINKED_FIRST: u32 = 0x0126_82e8;
const RTTI_LINKED_SECOND: u32 = 0x0126_82dc;
/// The stream call `LoadBinary` makes first (`00a645b0`, `this` = the stream, no argument).
const STREAM_PREPARE: u32 = 0x00a6_45b0;
/// The display node `CreateDisplayGeometry` builds: its size, constructor (`00a5ecb0`,
/// `(this, 0)`), the string it names it with (`00a5b690`, cdecl, answers a string handle,
/// whose reference count sits 8 bytes before it), the name setter (`00a5b950`, `(this,
/// &handle)`) and the word holding the empty string's handle (`0109b220`).
const DISPLAY_NODE_SIZE: u32 = 0xac;
const STRING_CREATE: u32 = 0x00a5_b690;
const DISPLAY_NODE_NAME: u32 = 0x010c_4420;
const EMPTY_STRING_HANDLE: u32 = 0x0109_b220;
/// The word `GetViewerStrings` passes to `NiGetViewerString` first, the format and name of
/// the second string.
const CLASS_NAME_POINTER: u32 = 0x0126_8110;
const LINKED_FORMAT: u32 = 0x010c_59e4;
const LINKED_NAME: u32 = 0x0105_c390;
/// `NiGetViewerString` of a word (`00a7d330`) and of text (`00a7d5e0`, `(name, text)`);
/// `sprintf_s` (`00406d00`).
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// `kernel32` `InterlockedIncrement` / `InterlockedDecrement` import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// `[[[this + 8] + 0x10] + 8]`: the object linked through the Havok object's `+0x10` area,
/// 0 when `this` or any link of the chain is 0.
fn linked_object(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let havok = e.mem.u32(this + 8);
    if havok == 0 || havok.wrapping_add(0x10) == 0 {
        return 0;
    }
    let holder = e.mem.u32(havok + 0x10);
    if holder == 0 {
        return 0;
    }
    e.mem.u32(holder + 8)
}

/// The filter word at `+0x1C` of the area at `havok + 0x10` of the Havok object at
/// `this + 8`; 0 when there is none.
fn filter_word(e: &Engine, this: u32) -> u32 {
    let havok = e.mem.u32(this + 8);
    if havok != 0 && havok.wrapping_add(0x10) != 0 {
        e.mem.u32(havok + 0x2c)
    } else {
        0
    }
}

/// Stores the filter word when the Havok object exists.
fn set_filter_word(e: &mut Engine, this: u32, value: u32) {
    let havok = e.mem.u32(this + 8);
    if havok != 0 && havok.wrapping_add(0x10) != 0 {
        e.mem.set_u32(havok + 0x2c, value);
    }
}

/// Frees the array the cinfo at `cinfo + 0xC` owns (`LoadBinary` and `SaveBinary` both do
/// it after the byte swap): clears `+0x10`, hands the pointer and the byte size (the low 30
/// bits of the word at `+0x14`, times 8) to the current Havok allocator's slot 0x10 when
/// the sign bit of that word is clear, then clears `+0xC` and sets `+0x14` to 0x80000000.
fn free_cinfo_array(e: &mut Engine, cinfo: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(cinfo + 0x14);
    e.mem.set_u32(cinfo + 0x10, 0);
    if capacity as i32 >= 0 {
        let size = (capacity & 0x3fff_ffff).wrapping_mul(8);
        let array = e.mem.u32(cinfo + 0xc);
        e.vcall(allocator, 0x10, &args![array, size]);
    }
    e.mem.set_u32(cinfo + 0xc, 0);
    e.mem.set_u32(cinfo + 0x14, 0x8000_0000);
}

// Typed from 00c85790
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SERIALIZABLE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_77b0,
        crate::havok::world_shapes::bhk_serializable_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c85800
pub fn is_equal(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    u8::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ba_87d0,
        crate::dispatch::forward::forward_34(e, crate::word_as(this), crate::word_as(other))
    ))
}

// Typed from 00c85810
pub fn add(e: &mut Engine, this: Ptr, world: u32) -> bool {
    let havok = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if havok == 0 {
        return false;
    }
    if world == 0 {
        e.vcall(this.addr(), 0xa0, &args![]);
        return false;
    }
    let current = e.vcall(this.addr(), 0x94, &args![]).u32();
    if current == e.mem.u32(world + 8) {
        return false;
    }
    e.vcall(this.addr(), 0xa0, &args![]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_b0a0,
        crate::havok::world_queries::bhk_world_add(e, crate::word_as(world), crate::word_as(havok))
    );
    true
}

// Typed from 00c85880
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let havok = e.mem.u32(this.addr() + 8);
    if havok != 0 {
        let area = havok.wrapping_add(0x10);
        if area != 0 {
            let first = e.mem.u32(area);
            e.mem.set_u32(cinfo + 4, first);
            let flag = e.mem.u8(area.wrapping_add(0x18));
            e.mem.set_u8(cinfo + 8, flag);
        }
    }
    e.mem.set_u32(cinfo + 0x10, 0);
    let havok = e.mem.u32(this.addr() + 8);
    let area = havok.wrapping_add(0x10);
    if havok != 0 && area != 0 {
        let value = e.mem.u32(area.wrapping_add(0x1c));
        e.mem.set_u32(cinfo, value);
    } else {
        e.mem.set_u32(cinfo, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00c85900
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, context: u32) {
    let saved = enter_scope(e);
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    e.mem.set_u32(cinfo + 0x10, 0);
    let entry = e.mem.u32(cinfo + 4);
    let target = if entry != 0 { e.mem.u32(entry + 8) } else { 0 };
    if target != 0 && !e.vcall(target, 0xd0, &args![context]).bool() {
        let converted = e.vcall(target, 0x48, &args![context]).u32();
        let value = if converted != 0 {
            e.mem.u32(converted + 8)
        } else {
            0
        };
        e.mem.set_u32(cinfo + 4, value);
    }
    e.mem.set_u16(cinfo + 2, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7600, crate::havok::rigid_body_serialization::bhkserializable_object::bhk_serializable_copy_members(e,crate::word_as(this),crate::word_as(clone),crate::word_as(context)));
    leave_scope(e, saved);
}

// Typed from 00c859e0
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let linked = e.call(STREAM_GET_LINKED_OBJECT, &args![stream]).u32();
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if linked != 0 {
        let shape = e.mem.u32(linked + 8);
        e.mem.set_u32(cinfo + 4, shape);
        let wrap = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(this), crate::word_as(RTTI_THIS))
        )
        .addr()
            != 0
            && (engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(
                    e,
                    crate::word_as(linked),
                    crate::word_as(RTTI_LINKED_FIRST)
                )
            )
            .addr()
                != 0
                || engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3290,
                    crate::dispatch::scene::cast(
                        e,
                        crate::word_as(linked),
                        crate::word_as(RTTI_LINKED_SECOND)
                    )
                )
                .addr()
                    != 0);
        if wrap {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x14u32)
            );
            let wrapper = if block != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_a4e0,
                    crate::havok::operations::bhk_mopp_bv_tree_shape_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(linked)
                    )
                )
                .addr()
            } else {
                0
            };
            if wrapper != 0 {
                let inner = e.mem.u32(wrapper + 8);
                e.mem.set_u32(cinfo + 4, inner);
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7670,
        crate::havok::methods::bhk_serializable_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c85ac0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        e.vcall(linked, 0x54, &args![stream]);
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

// Typed from 00c85b00
pub fn release_linked(e: &mut Engine, this: Ptr) {
    let saved = enter_scope(e);
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        release_ni_object(e, linked);
    }
    leave_scope(e, saved);
}

// Typed from 00c85ba0
pub fn link(e: &mut Engine, this: Ptr, flag: u32) {
    let owner = if flag & 0xff != 0 {
        let linked = linked_object(e, this.addr());
        if linked != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![linked + 4]);
        }
        this.addr()
    } else {
        e.vcall(this.addr(), 0xa0, &args![]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5b00, release_linked(e, this));
        0
    };
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            e.mem.set_u32(havok + 0xc, owner);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c90,
        crate::havok::world_shapes::bhk_ref_object_link(
            e,
            crate::word_as(this),
            crate::word_as(flag)
        );
        words this, flag
    );
}

// Typed from 00c85c10
pub fn set_av_object(e: &mut Engine, this: Ptr, object: u32, key: u32) {
    let key = if key == 0 { DEFAULT_PROPERTY_KEY } else { key };
    let havok = e.mem.u32(this.addr() + 8);
    if havok != 0 {
        let count = e.mem.i32(havok + 0x7c);
        let table = e.mem.u32(havok + 0x78);
        let found = count > 0 && (0..count as u32).any(|i| e.mem.u32(table + 0x10 * i) == key);
        if found {
            e.with_stack(8, |e, out| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2a50, crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_remove_property(e,crate::word_as(havok),crate::word_as(out),crate::word_as(key)));
            });
        }
    }
    if object != 0 {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_2be0,
                crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_add_property(
                    e,
                    crate::word_as(havok),
                    crate::word_as(key),
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 00c85c80
pub fn get_av_object(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let key = if key == 0 { DEFAULT_PROPERTY_KEY } else { key };
    let world_object = e.mem.u32(this.addr() + 8);
    if world_object == 0 {
        return 0;
    }
    let count = e.mem.i32(world_object + 0x7c);
    if count <= 0 {
        return 0;
    }
    let table = e.mem.u32(world_object + 0x78);
    let found = (0..count as u32).any(|i| e.mem.u32(table + 0x10 * i) == key);
    if !found {
        return 0;
    }
    e.with_stack(8, |e, out| {
        let property = e
            .call(GET_PROPERTY, &args![world_object, out, key, 0u32])
            .u32();
        e.mem.u32(property)
    })
}

// Typed from 00c85ce0
pub fn set_filter_group(e: &mut Engine, this: Ptr, group: u32) {
    let current = filter_word(e, this.addr());
    let value = (current & 0xffff) | (group << 16);
    set_filter_word(e, this.addr(), value);
    e.vcall(this.addr(), 0xc4, &args![]);
}

// Typed from 00c85d20
/// Unnamed (`thiscall`, one word whose low byte is the flag): sets bit 14 of the filter word
/// (see [`set_filter_group`]) when the byte is 0 and clears it otherwise, stores the word back
/// when there is a Havok object, then runs virtual slot 0xC4 of `this`.
pub fn set_filter_flag(e: &mut Engine, this: Ptr, flag: u32) {
    let current = filter_word(e, this.addr());
    let value = if flag & 0xff == 0 {
        current | 0x4000
    } else {
        current & 0xffff_bfff
    };
    set_filter_word(e, this.addr(), value);
    e.vcall(this.addr(), 0xc4, &args![]);
}

// Typed from 00c85d70
pub fn create_display_geometry(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    let target = linked_object(e, this.addr());
    if target == 0 {
        return node;
    }
    let node = if node == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(DISPLAY_NODE_SIZE))
        );
        if block != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), 0u32)
            )
            .addr()
        } else {
            block
        }
    } else {
        node
    };
    if e.mem.u32(node + 8) == 0 {
        let handle = e.call(STRING_CREATE, &args![DISPLAY_NODE_NAME]).u32();
        let handle = e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), handle);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(cell)); registers node, cell);
            e.mem.u32(cell.addr())
        });
        if handle != e.mem.u32(EMPTY_STRING_HANDLE) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    }
    e.with_stack(12, |e, vector| {
        let word = filter_word(e, this.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4470,
            crate::havok::collision_filter::bhk_collision_filter_get_debug_color(
                e,
                crate::word_as(word),
                crate::word_as(vector)
            )
        );
        e.vcall(target, 0xd4, &args![node, vector]);
    });
    node
}

// Typed from 00c85ec0
pub fn destroy_display_geometry(e: &mut Engine, this: Ptr) {
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        e.vcall(linked, 0xd8, &args![]);
    }
}

// Typed from 00c85f20
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let saved = enter_scope(e);
    e.call(STREAM_PREPARE, &args![stream]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7650,
        crate::havok::methods::bhk_serializable_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    let native_order = e.mem.u8(stream.addr() + 0x1e5) == 1;
    if !native_order {
        let description = e.vcall(this.addr(), 0xa8, &args![]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(cinfo),
                crate::word_as(description),
                crate::word_as(cinfo + 0xc)
            )
        );
    }
    free_cinfo_array(e, cinfo);
    if !native_order {
        let first = e.mem.u32(cinfo);
        e.mem.set_u32(cinfo, first.swap_bytes());
    }
    if e.mem.u32(stream.addr() + 4) < 9 {
        let first = e.mem.u32(cinfo);
        if first & 0x20 != 0 {
            e.mem.set_u32(cinfo, (first & 0xffff_ffdf) | 0x8000);
        }
    }
    let first = e.mem.u32(cinfo);
    if matches!(first & 0x7f, 8 | 0x1d) {
        e.mem.set_u32(cinfo, first & 0xffff_bfff);
    }
    leave_scope(e, saved);
}

// Typed from 00c86060
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let saved = enter_scope(e);
    e.with_stack(4, |e, flag| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![flag]).u32();
        let created = u32::from(e.mem.u8(flag.addr()));
        if e.mem.u8(stream.addr() + 0x1e4) != 1 {
            let description = e.vcall(this.addr(), 0xa8, &args![]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_0930,
                crate::havok::methods::bhk_stream_swap_hk_array(
                    e,
                    crate::word_as(cinfo),
                    crate::word_as(description),
                    crate::word_as(cinfo + 0xc)
                )
            );
            let first = e.mem.u32(cinfo);
            e.mem.set_u32(cinfo, first.swap_bytes());
        }
        free_cinfo_array(e, cinfo);
        let object = e.mem.u32(cinfo + 4);
        let value = if object != 0 {
            e.mem.u32(object + 8)
        } else {
            0
        };
        e.vcall(stream.addr(), 0x30, &args![value]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7850, crate::havok::rigid_body_serialization::bhkserializable_state::bhk_serializable_save_binary(e,crate::word_as(this),crate::word_as(stream)));
        e.vcall(this.addr(), 0xa4, &args![created]);
    });
    leave_scope(e, saved);
}

// Typed from 00c86190
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let saved = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_78c0,
        crate::havok::world_shapes::bhk_serializable_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    add_viewer_string(e, strings, text);
    let filter = filter_word(e, this.addr());
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), filter);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_49b0,
            crate::havok::collision_filter::c_filter_get_viewer_strings(
                e,
                crate::word_as(cell),
                crate::word_as(strings)
            )
        );
    });
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        let rtti = e.vcall(linked, 8, &args![]).u32();
        let name = e.mem.u32(rtti);
        e.with_stack(0x80, |e, buffer| {
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, LINKED_FORMAT, name, linked],
            );
            let text = e
                .call(NI_GET_VIEWER_STRING_TEXT, &args![LINKED_NAME, buffer])
                .u32();
            add_viewer_string(e, strings, text);
        });
    }
    leave_scope(e, saved);
}
