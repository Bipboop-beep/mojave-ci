//! `bhkUnaryAction`: the destructor, the binary stream functions, the cinfo fill, the copy of
//! its members (the target looked up in the cloning process's map), the equality test, the
//! entity processing (with its warning), the add to the world, and the viewer strings.
//! A `bhkUnaryAction` is a `bhkAction`: its Havok action is at `+8` and keeps its target entity
//! at `+0x18`; the construction info (slot `0xB4`) keeps the target at `+4`.
//! Runs on the main and AI threads; no floats of its own.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope};
use super::convex_shape::cinfo_of;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiStream` methods (`this` is the stream): `00a645b0` (unnamed, no arguments, result unused
/// by `LoadBinary`) and `GetObjectFromLinkID` (`00a63430`).
const STREAM_UNNAMED_READ: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// The map lookup `CopyMembers` finds the copy of the target with (`00a53c30`, `ECX` = the
/// `bhkWorld::Add_ov3` (Xbox PDB, `00c6b3c0`, `ECX` = the world, one word).
const ERROR_HANDLER: u32 = 0x0126_8360;
/// The message text, the source file name and the error id of the warning `ProcessEntity` logs
/// (the line is 200).
const WARNING_TEXT: u32 = 0x010c_5aa0;
const WARNING_FILE: u32 = 0x010c_5a5c;
const WARNING_ID: u32 = 0x234f_24fc;
/// `NiGetViewerString` for a string (`00a7d5e0`, cdecl `(name, text)`) and for a float-like
/// word (`00a7d330`, cdecl `(text)`); `sprintf_s` (`00406d00`, cdecl).
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// The vtable of `bhkUnaryAction` and its live-object count.
const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
/// The global holding the text `GetViewerStrings` starts with (read as a word), the format
/// of the target address and the name of its viewer string.
const CLASS_TEXT: u32 = 0x0126_811c;
const POINTER_FORMAT: u32 = 0x010c_54b0;
const TARGET_NAME: u32 = 0x010c_5ae8;

/// The Havok action's target entity: `this`, its Havok action (`+8`), that action's `+0x18`;
/// 0 when `this` or the Havok action is missing.
fn target_entity(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let action = e.mem.u32(this.addr() + 8);
    if action == 0 {
        return 0;
    }
    e.mem.u32(action + 0x18)
}

// Typed from 00c86720
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_UNARY_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.global::<u32>(COUNT_UNARY_ACTION);
    e.set_global(COUNT_UNARY_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7970,
        crate::havok::actions::bhk_action_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c86790
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_UNNAMED_READ, &args![stream]);
    engine_core::typed_call!(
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
}

// Typed from 00c867d0
pub fn fill_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_79e0,
        crate::havok::actions::fn_00c879e0(e, crate::word_as(this), crate::word_as(cinfo))
    );
    let entity = target_entity(e, this);
    e.mem.set_u32(cinfo + 4, entity);
}

// Typed from 00c86800
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let entity = e.mem.u32(cinfo + 4);
    let object = if entity != 0 {
        e.mem.u32(entity + 0xc)
    } else {
        0
    };
    e.mem.set_u32(cinfo + 4, 0);
    if object != 0 {
        let map = e.mem.u32(process);
        let found = e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), process);
            let hit = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), object, out)
            );
            (hit, e.mem.u32(out.addr()))
        });
        if found.0 {
            let target = if found.1 != 0 {
                e.mem.u32(found.1 + 8)
            } else {
                0
            };
            e.mem.set_u32(cinfo + 4, target);
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7600, crate::havok::rigid_body_serialization::bhkserializable_object::bhk_serializable_copy_members(e,crate::word_as(this),crate::word_as(source),crate::word_as(process)));
}

// Typed from 00c86870
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    if linked != 0 {
        let object = e.mem.u32(linked + 8);
        e.mem.set_u32(cinfo + 4, object);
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

// Typed from 00c868b0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let entity = target_entity(e, this);
    let object = if entity != 0 {
        e.mem.u32(entity + 0xc)
    } else {
        0
    };
    e.vcall(stream, 0x30, &args![object]);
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

// Typed from 00c868f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ba_87d0,
        crate::dispatch::forward::forward_34(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    target_entity(e, this) == target_entity(e, other)
}

// Typed from 00c86940
/// `bhkUnaryAction::ProcessEntity` (Xbox PDB), `(this, world)`: in the Havok allocation
/// scope, when the Havok action has a target entity with a `bhk` object `target` (the
/// entity's `+0xC`) whose virtual slot `0x94` answers 0 and the world's `+0x18` is 0: calls
/// `target`'s virtual slot `0x9c` with the world, and, when `target`'s flag byte `+0x10` has
/// neither bit 4 nor bit 5, logs a warning and calls `target`'s virtual slot `0xC8` with the
/// world. The warning is written to an `hkOstream` (`00cc0500`) of 0x200 bytes on the stack and
/// handed to the error handler object at `01268360` (virtual slot `0xC`).
pub fn process_entity(e: &mut Engine, this: Ptr, world: u32) {
    let saved = enter_scope(e);
    let entity = target_entity(e, this);
    if entity != 0 {
        let target = e.mem.u32(entity + 0xc);
        if target != 0 {
            let answer = e.vcall(target, 0x94, &args![]).u32();
            if answer == 0 && e.mem.u32(world + 0x18) == 0 {
                e.vcall(target, 0x9c, &args![world]);
                if e.mem.u8(target + 0x10) & 0x30 == 0 {
                    e.with_stack(0x210, |e, memory| {
                        let stream = memory.addr();
                        let buffer = stream + 0x10;
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00cc_0500,
                            crate::havok::components::hk_ostream_constructor(
                                e,
                                crate::word_as(stream),
                                crate::word_as(buffer),
                                0x200u32,
                                1u32
                            )
                        );
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00cc_01c0,
                            crate::havok::operations::hkostream_query_offset(
                                e,
                                crate::word_as(stream),
                                crate::word_as(WARNING_TEXT)
                            )
                        );
                        let handler = e.global::<u32>(ERROR_HANDLER);
                        e.vcall(
                            handler,
                            0xc,
                            &args![1u32, WARNING_ID, buffer, WARNING_FILE, 200u32],
                        );
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00cc_00e0,
                            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
                        );
                    });
                    e.vcall(target, 0xc8, &args![world]);
                }
            }
        }
    }
    leave_scope(e, saved);
}

// Typed from 00c86ab0
/// `bhkUnaryAction::Add` (Xbox PDB), `(this, world)` (a `bhkWorld`, from the callee
/// `00c6b3c0`): in the Havok allocation scope, when `this` has a Havok action (`+8`): with no
/// world calls virtual slot `0xA0` and answers false; otherwise, unless virtual slot `0x94`
/// already answers the world's `+8`, calls virtual slot `0xA0`, [`process_entity`] with the
/// world and the world's `Add_ov3` (`00c6b3c0`) with the Havok action, and answers true.
pub fn add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let saved = enter_scope(e);
    let action = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let mut added = false;
    if action != 0 {
        if world.is_null() {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let current = e.vcall(this.addr(), 0x94, &args![]).u32();
            if current != e.mem.u32(world.addr() + 8) {
                e.vcall(this.addr(), 0xa0, &args![]);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_6940,
                    process_entity(e, this, world.addr())
                );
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
    leave_scope(e, saved);
    added
}

// Typed from 00c86b80
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7be0,
        crate::havok::actions::bhk_action_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(list)
        )
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_text)); registers class_text).u32();
    add_viewer_string(e, list, text);
    let entity = target_entity(e, this);
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x20u32, POINTER_FORMAT, entity]);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5e0, crate::nimain::viewer_strings::str_value(e, crate::word_as(TARGET_NAME), crate::word_as(buffer)); registers TARGET_NAME, buffer)
            .u32()
    });
    add_viewer_string(e, list, text);
    leave_scope(e, saved);
}
