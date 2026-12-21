use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// ---- The scene-graph tree window (n039) ---------------------------------------------------
//
// The functions below build and drive a Win32 tree-view window over a scene graph: the window
// class is the string at `01189338` ("NiTreeCtrl"), the view is a "SysTreeView32" child. The
// object they work on (`this`) holds the module handle at +0x0, a word at +0x4, the frame
// window at +0x8, the tree view at +0xC, the root item at +0x10, the image list at +0x14, a map
// of objects to tree items at +0x18 (its vtable `01020fe4`, built by `004d8fa0`), the root
// object at +0x28 and the window title (a heap copy) at +0x2C. The engine map gives none of
// them a name, so the class is unconfirmed. Windows functions are called through their import
// slots (names from the executable's import table).

/// `SendMessageA` (import slot).
const SEND_MESSAGE_A: u32 = 0x00fd_f28c;
/// `ShowWindow` (import slot).
const SHOW_WINDOW: u32 = 0x00fd_f288;
/// `ShowCursor` (import slot).
const SHOW_CURSOR: u32 = 0x00fd_f2ac;
/// `GetWindow` (import slot).
const GET_WINDOW: u32 = 0x00fd_f2a8;
/// `SetWindowPos` (import slot).
const SET_WINDOW_POS: u32 = 0x00fd_f2a4;
/// `DefWindowProcA` (import slot).
const DEF_WINDOW_PROC_A: u32 = 0x00fd_f2e0;

/// Tree-view messages (Windows SDK values).
const TVM_INSERTITEMA: u32 = 0x1100;
const TVM_EXPAND: u32 = 0x1102;
const TVM_GETNEXTITEM: u32 = 0x110a;
const TVM_SELECTITEM: u32 = 0x110b;
const TVM_GETITEMA: u32 = 0x110c;
const TVI_LAST: u32 = 0xffff_0002;

/// `00464f30` (cdecl, two words pushed): the string the tree items show.
const ITEM_TEXT: u32 = 0x0046_4f30;
/// `00401000` (cdecl): the game's `operator new`.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00658930` (thiscall): the number of strings in a string list.
const STRING_COUNT: u32 = 0x0065_8930;
/// `005e03d0` (thiscall): empties a string list.
const STRING_CLEAR: u32 = 0x005e_03d0;
/// `004add50` (cdecl: destination, source, count): copies a name.
const COPY_NAME: u32 = 0x004a_dd50;
/// `00653270` (cdecl: type record, object): the object when it is of that type, else null.
const IS_KIND_OF: u32 = 0x0065_3270;
/// `0057cbe0` (thiscall, `RET 4`): steps a list position, returns the node it passed.
const LIST_NEXT: u32 = 0x0057_cbe0;
/// `00406d00` (cdecl, variable): `sprintf_s`.
const SPRINTF_S: u32 = 0x0040_6d00;
/// `00406d50` (cdecl: destination, size, source): appends a string.
const STRCAT_S: u32 = 0x0040_6d50;
/// The window procedure's callback (a function pointer the tree's user installs).
const TREE_CALLBACK: u32 = 0x011c_6f18;
/// The two words the tree window clears on close and shifts when it lists a controller
/// manager (`011f36f4` is the newest, `011f36f8` the one before).
const LAST_MANAGER: u32 = 0x011f_36f4;
const PREVIOUS_MANAGER: u32 = 0x011f_36f8;

/// `SendMessageA(window, message, wparam, lparam)`.
fn send_message(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    e.call(SEND_MESSAGE_A, &args![window, message, wparam, lparam])
        .u32()
}

/// `TVM_INSERTITEMA` on the tree view (`this` +0xC) with the insert block at `item`.
fn insert_item(e: &mut Engine, this: u32, item: u32) -> u32 {
    let tree = e.mem.u32(this + 0xc);
    send_message(e, tree, TVM_INSERTITEMA, 0, item)
}

/// The string list the tree lists an object's attributes into: `operator new(0x10)` and the
/// list constructor `004d9100` (0x80, 0x80), or null when the allocation fails.
fn new_string_list(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_9100,
            crate::forms::operations::construct_4(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(0x80u32),
                crate::word_as(0x80u32)
            )
        )
        .addr()
    }
}

/// Deletes a string list through its vtable slot 0 (with 1) unless it is null.
fn delete_string_list(e: &mut Engine, list: u32) {
    if list != 0 {
        e.vcall(list, 0, &args![1u32]);
    }
}

/// The loop every lister ends with: each string of `list` becomes a child item (image 6) under
/// the insert block's parent, then the list is emptied (`005e03d0`).
fn insert_list_strings(e: &mut Engine, this: u32, item: u32, list: u32) {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
    {
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let string = e.mem.u32(entry);
        let text = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(string)); words string ; unused 0u32);
        e.mem.set_u32(item + 0x18, text);
        e.mem.set_u32(item + 0x20, 6);
        e.mem.set_u32(item + 0x24, 6);
        insert_item(e, this, item);
        index += 1;
    }
    e.call(STRING_CLEAR, &args![list]);
}

/// The name an object shows: vtable slot 8, then `00559450`, copied (at most 0x3F bytes,
/// `004add50`) into the 0x40-byte `buffer`, whose last byte is cleared.
fn copy_object_name(e: &mut Engine, object: u32, buffer: u32) {
    let named = e.vcall(object, 8, &args![]).u32();
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, named));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_dd50,
        crate::dispatch::forward::bipedanim_forward_to_member_strncpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(name),
            crate::word_as(0x3fu32)
        )
    );
    e.mem.set_u8(buffer + 0x3f, 0);
}

/// The group item the listers start with: an item `text` (image 5) under `parent`.
fn insert_group(e: &mut Engine, this: u32, item: u32, parent: u32, text: u32) -> u32 {
    let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text ; unused 0u32);
    e.mem.set_u32(item + 0x18, shown);
    e.mem.set_u32(item + 0x20, 5);
    e.mem.set_u32(item + 0x24, 5);
    e.mem.set_u32(item, parent);
    insert_item(e, this, item)
}

/// An object's own item: its copied name (image `image`) under the item at `item` +0, which becomes
/// that new item; then its attribute strings (vtable slot 0x60 into `list`) under it.
#[allow(clippy::too_many_arguments)]
fn insert_named_object(
    e: &mut Engine,
    this: u32,
    item: u32,
    buffer: u32,
    object: u32,
    image: u32,
    list: u32,
) -> u32 {
    copy_object_name(e, object, buffer);
    let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(buffer)); words buffer ; unused 0u32);
    e.mem.set_u32(item + 0x18, shown);
    e.mem.set_u32(item + 0x20, image);
    e.mem.set_u32(item + 0x24, image);
    let created = insert_item(e, this, item);
    e.mem.set_u32(item, created);
    e.vcall(object, 0x60, &args![list]);
    insert_list_strings(e, this, item, list);
    created
}

// Typed from 004d65a0
/// Shows `object` in the tree (`RET 4`; nothing for null): finds its item in the object map
/// (`00853130` on +0x18), collects the item and each parent (`TVM_GETNEXTITEM` 3) in a local
/// list (constructor `0096a2d0`, add `005ae3d0`), expands each collected item
/// (`TVM_EXPAND` 2; the walk `006815c0`/`00726070` from the list itself), selects the last
/// item (`TVM_SELECTITEM` 5 and 9; the walk leaves it null, so this never runs) and destroys
/// the list (`0046ffb0`).
pub fn fn_004d65a0(e: &mut Engine, this: Ptr, object: u32) {
    let base = this.addr();
    if object == 0 {
        return;
    }
    // EBP-0x1C: the item; EBP-0x18: the list (8 bytes).
    e.with_stack(0xc, |e, frame| {
        let found = frame.addr();
        let list = found + 4;
        e.mem.set_u32(found, 0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(base + 0x18),
                crate::word_as(object),
                crate::word_as(found)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        while e.mem.u32(found) != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(found)
                )
            );
            let tree = e.mem.u32(base + 0xc);
            let item = e.mem.u32(found);
            let parent = send_message(e, tree, TVM_GETNEXTITEM, 3, item);
            e.mem.set_u32(found, parent);
        }
        let mut node = list;
        while node != 0 {
            let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(entry) == 0 {
                break;
            }
            let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(entry);
            let tree = e.mem.u32(base + 0xc);
            send_message(e, tree, TVM_EXPAND, 2, item);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        if e.mem.u32(found) != 0 {
            let tree = e.mem.u32(base + 0xc);
            let item = e.mem.u32(found);
            send_message(e, tree, TVM_SELECTITEM, 5, item);
            let tree = e.mem.u32(base + 0xc);
            let item = e.mem.u32(found);
            send_message(e, tree, TVM_SELECTITEM, 9, item);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
}

// Typed from 004d66d0
/// Lists `object` and everything under it into the tree (`RET 8`), under the item `parent`:
/// the object's item (text `"%s \"%s\" (%.0f,%.0f,%.0f)"` from its vtable slot 8 name, its
/// name `00413f40` and the three floats `0043c490` points at, plus `" Scale %.1f"` when
/// `009cdae0` is not 1.0 and `" Culled"` when `00456610` says so; image 3 when vtable slot 0xC
/// answers, else 1 or 2 by the type tests `0043b300` with `011f4a18`/`011f4a28`, else 4),
/// recorded in the object map (`00844700` on +0x18); under it "Attributes" with the object's
/// strings (slot 0x60), "Controllers" (`0043b230` and the chain `004a8a90`, also the
/// controllers of the property list's entries when one has any, each with its strings and,
/// for `011f36ac` kinds, the sequences `004d8690`, for `011f36bc` kinds the interpolators
/// `004d8830`), the modifiers (`004d7ab0`), "Properties" (the property list `00430830`
/// unless `0076b610` says it is empty), "SkinInstance" (slot 0x18 and `0043fad0`) and the
/// collision object (`006838b0`, `004d7df0`); then, when slot 0xC answers, each child
/// (`0043b480`/`0043b4a0`) recursively.
pub fn fn_004d66d0(e: &mut Engine, this: Ptr, parent: u32, object: Ptr) {
    let base = this.addr();
    let object = object.addr();
    e.with_stack(0x3c0, |e, frame| {
        let ebp = frame.addr() + 0x3c0;
        let item = ebp - 0x274;
        let text = ebp - 0x234;
        let scale_text = ebp - 0x124;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item, parent);
        e.mem.set_u32(item + 0x2c, object);
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(object))
        )
        .addr();
        let z = x87_load32(e.mem.u32(position + 8));
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(object))
        )
        .addr();
        let y = x87_load32(e.mem.u32(position + 4));
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(object))
        )
        .addr();
        let x = x87_load32(e.mem.u32(position));
        let named = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        let name = e.mem.u32(named);
        let kind = e.vcall(object, 8, &args![]).u32();
        let kind_name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, kind));
        e.call(
            SPRINTF_S,
            &args![text, 0x104u32, 0x0102_0e7cu32, kind_name, name, x, y, z],
        );
        let scale = typed_call!(
            crate::ai::FAMILY,
            0x009c_dae0,
            crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(object))
        )
        .into_ret()
        .f64();
        // FCOMP with 1.0 (`01012070`), `TEST AH,0x44`, `JNP`: skipped only when equal.
        if scale.partial_cmp(&e.global::<f64>(0x0101_2070)) != Some(std::cmp::Ordering::Equal) {
            let scale = typed_call!(
                crate::ai::FAMILY,
                0x009c_dae0,
                crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(
                    e,
                    crate::word_as(object)
                )
            )
            .into_ret()
            .f64();
            e.call(
                SPRINTF_S,
                &args![scale_text, 0x104u32, 0x0102_0e70u32, scale],
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(text),
                    crate::word_as(0x104u32),
                    crate::word_as(scale_text)
                )
            );
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(text),
                    crate::word_as(0x104u32),
                    crate::word_as(0x0102_0e68u32)
                )
            );
        }
        let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text ; unused 0u32);
        e.mem.set_u32(item + 0x18, shown);
        let image = if e.vcall(object, 0xc, &args![]).u32() != 0 {
            3
        } else if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(0x011f_4a18u32),
                crate::word_as(object)
            )
        )
        .into_ret()
        .bool()
        {
            1
        } else if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(0x011f_4a28u32),
                crate::word_as(object)
            )
        )
        .into_ret()
        .bool()
        {
            2
        } else {
            4
        };
        e.mem.set_u32(item + 0x20, image);
        e.mem.set_u32(item + 0x24, image);
        let created = insert_item(e, base, item);
        e.mem.set_u32(item, created);
        e.mem.set_u32(item + 0x2c, 0);
        let created = e.mem.u32(item);
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(base + 0x18),
                crate::word_as(object),
                crate::word_as(created)
            )
        );
        // [EBP+8]: the parent item, replaced by the object's own item.
        let own_item = e.mem.u32(item);
        let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(0x0102_0e5cu32)); words 0x0102_0e5cu32 ; unused 0u32);
        e.mem.set_u32(item + 0x18, shown);
        e.mem.set_u32(item + 0x20, 5);
        e.mem.set_u32(item + 0x24, 5);
        let attributes = insert_item(e, base, item);
        e.mem.set_u32(item, attributes);
        let list = new_string_list(e);
        e.vcall(object, 0x60, &args![list]);
        insert_list_strings(e, base, item, list);

        // Whether an entry of the property list has controllers ([EBP-0x125]).
        let mut entry_has_controllers = false;
        let properties = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(properties))
        )
        .into_ret()
        .bool()
        {
            let properties = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            let position = ebp - 0x278;
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, properties));
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                let properties = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                let node = typed_call!(
                    crate::scene::FAMILY,
                    0x0057_cbe0,
                    crate::scene::frame::list_step(
                        e,
                        crate::word_as(properties),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .u32();
                let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
                let controllers = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b230,
                    crate::dispatch::scene::first_controller(e, crate::word_as(property))
                )
                .addr();
                if controllers != 0 {
                    entry_has_controllers = true;
                    break;
                }
            }
        }
        let mut controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(object))
        )
        .addr();
        if controller != 0 || entry_has_controllers {
            let group = insert_group(e, base, item, own_item, 0x0102_0e50);
            while controller != 0 {
                e.mem.set_u32(item, group);
                insert_named_object(e, base, item, ebp - 0x2cc, controller, 6, list);
                list_controller_detail(e, this, item, controller);
                controller = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_8a90,
                    crate::dispatch::scene::next_controller(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
            }
            if entry_has_controllers {
                let properties = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                let position = ebp - 0x2d4;
                let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, properties));
                e.mem.set_u32(position, first);
                while e.mem.u32(position) != 0 {
                    let properties = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_0830,
                        crate::extra_data::objects::angles_of(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32();
                    let node = typed_call!(
                        crate::scene::FAMILY,
                        0x0057_cbe0,
                        crate::scene::frame::list_step(
                            e,
                            crate::word_as(properties),
                            crate::word_as(position)
                        )
                    )
                    .into_ret()
                    .u32();
                    let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
                    let mut controller = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b230,
                        crate::dispatch::scene::first_controller(e, crate::word_as(property))
                    )
                    .addr();
                    while controller != 0 {
                        e.mem.set_u32(item, group);
                        insert_named_object(e, base, item, ebp - 0x324, controller, 6, list);
                        list_controller_detail(e, this, item, controller);
                        controller = typed_call!(
                            crate::dispatch::FAMILY,
                            0x004a_8a90,
                            crate::dispatch::scene::next_controller(e, crate::word_as(controller))
                        )
                        .into_ret()
                        .u32();
                    }
                }
            }
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004d_7ab0,
            crate::forms::run_004d61b0::fn_004d7ab0(
                e,
                crate::word_as(this),
                crate::word_as(own_item),
                crate::word_as(object)
            )
        );
        let properties = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(properties))
        )
        .into_ret()
        .bool()
        {
            let group = insert_group(e, base, item, own_item, 0x0102_0e44);
            let properties = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            let position = ebp - 0x32c;
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, properties));
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                let properties = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                let node = typed_call!(
                    crate::scene::FAMILY,
                    0x0057_cbe0,
                    crate::scene::frame::list_step(
                        e,
                        crate::word_as(properties),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .u32();
                let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
                e.mem.set_u32(item, group);
                insert_named_object(e, base, item, ebp - 0x37c, property, 6, list);
            }
        }
        if e.vcall(object, 0x18, &args![]).u32() != 0 {
            let skin = e.vcall(object, 0x18, &args![]).u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fad0,
                crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(skin))
            )
            .addr()
                != 0
            {
                let group = insert_group(e, base, item, own_item, 0x0102_0e34);
                e.mem.set_u32(item, group);
                let skin_list = new_string_list(e);
                let skin = e.vcall(object, 0x18, &args![]).u32();
                let skin_data = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fad0,
                    crate::cell_refs::operations::ni_pointer_address_of_offset(
                        e,
                        crate::word_as(skin)
                    )
                )
                .addr();
                e.vcall(skin_data, 0x60, &args![skin_list]);
                insert_list_strings(e, base, item, skin_list);
            }
        }
        let collision = typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        if collision != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_7df0,
                crate::forms::run_004d61b0::fn_004d7df0(
                    e,
                    crate::word_as(this),
                    crate::word_as(own_item),
                    crate::word_as(Ptr::<()>::new(collision))
                )
            );
        }
        delete_string_list(e, list);
        if e.vcall(object, 0xc, &args![]).u32() != 0 {
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b480,
                    crate::dispatch::scene::child_count(e, crate::word_as(object))
                )
                .into_ret()
                .u32()
            {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(object), crate::word_as(index))
                )
                .addr();
                if child != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004d_66d0,
                        crate::forms::run_004d61b0::fn_004d66d0(
                            e,
                            crate::word_as(this),
                            crate::word_as(own_item),
                            crate::word_as(Ptr::<()>::new(child))
                        )
                    );
                }
                index += 1;
            }
        }
    });
}

/// The end of each controller's entry in `004d66d0`: a controller of the kind `011f36ac`
/// becomes the newest manager (`011f36f4`, the one before moving to `011f36f8`) and has its
/// sequences listed (`004d8690`); else one of the kind `011f36bc` has its interpolators
/// listed (`004d8830`), both under the controller's item (the insert block's parent).
fn list_controller_detail(e: &mut Engine, this: Ptr, item: u32, controller: u32) {
    let manager = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(0x011f_36acu32),
            crate::word_as(controller)
        )
    )
    .into_ret()
    .u32();
    if manager != 0 {
        let previous = e.global::<u32>(LAST_MANAGER);
        e.set_global::<u32>(PREVIOUS_MANAGER, previous);
        e.set_global::<u32>(LAST_MANAGER, manager);
        let parent = e.mem.u32(item);
        e.inline_helper()
            .call(0x004d_8690, &args![this, parent, manager]);
    } else {
        let interpolators = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(0x011f_36bcu32),
                crate::word_as(controller)
            )
        )
        .into_ret()
        .u32();
        if interpolators != 0 {
            let parent = e.mem.u32(item);
            typed_call!(
                crate::forms::FAMILY,
                0x004d_8830,
                crate::forms::run_004d61b0::fn_004d8830(
                    e,
                    crate::word_as(this),
                    crate::word_as(parent),
                    crate::word_as(interpolators)
                )
            );
        }
    }
}

// Typed from 004d74c0
/// Expands or collapses (`code`, `TVM_EXPAND`) every descendant of `parent` in the tree view
/// `window` (cdecl) whose item parameter's vtable slot 0xC answers an object that `00453470`
/// accepts: walks the children (`TVM_GETNEXTITEM` 4, then 1), reads each item into a cleared
/// 0x38-byte item block (`TVM_GETITEMA`, mask 0xD, text buffer `011c6e10` of 0x104 bytes) and
/// recurses into the ones it expands.
pub fn fn_004d74c0(e: &mut Engine, window: u32, parent: u32, code: u32) {
    // EBP-0x38: the item block (its handle at +0x4, its parameter at +0x24).
    e.with_stack(0x38, |e, block| {
        let block = block.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(0u32),
                crate::word_as(0x38u32)
            )
        );
        e.mem.set_u32(block, 0xd);
        e.mem.set_u32(block + 0x10, 0x011c_6e10);
        e.mem.set_u32(block + 0x14, 0x104);
        let first = send_message(e, window, TVM_GETNEXTITEM, 4, parent);
        e.mem.set_u32(block + 0x4, first);
        while e.mem.u32(block + 0x4) != 0 {
            if send_message(e, window, TVM_GETITEMA, 0, block) != 0 {
                let parameter = e.mem.u32(block + 0x24);
                let mut object = 0;
                if parameter != 0 {
                    object = e.vcall(parameter, 0xc, &args![]).u32();
                }
                if object != 0
                    && typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_3470,
                        crate::dispatch::scene::esize_of_children(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    let child = e.mem.u32(block + 0x4);
                    send_message(e, window, TVM_EXPAND, code, child);
                    let child = e.mem.u32(block + 0x4);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004d_74c0,
                        crate::forms::run_004d61b0::fn_004d74c0(
                            e,
                            crate::word_as(window),
                            crate::word_as(child),
                            crate::word_as(code)
                        )
                    );
                }
            }
            let current = e.mem.u32(block + 0x4);
            let next = send_message(e, window, TVM_GETNEXTITEM, 1, current);
            e.mem.set_u32(block + 0x4, next);
        }
    });
}

// Typed from 004d75b0
/// The tree window's window procedure (`RET 0x10`): `WM_SIZE` (5) resizes the first child
/// (`GetWindow` 5, `SetWindowPos` to the low and high words of `lparam`, flags 2, then
/// `ShowWindow` 1); `WM_ACTIVATE` (6) with the low word of `wparam` 1 or 2 shows the cursor
/// (`ShowCursor(1)`); `WM_NOTIFY` (0x4E) handles three tree notifications through the
/// callback `004d7890`: `TVN_KEYDOWN` (-0x19C: the caret item's parameter, 3, the key and the
/// flags; answers 1 when the callback does), `TVN_SELCHANGEDA` (-0x192: with a callback
/// installed, the old item's parameter with 1 and the new one's with 0; answers 1) and
/// `NM_RCLICK` (-5: the highlighted item's parameter with 2; then the highlighted or caret
/// item is selected and it and its children expanded or collapsed by its `TVIS_EXPANDED`
/// state, `004d74c0`; answers 1). Everything else goes to `DefWindowProcA`.
pub fn fn_004d75b0(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    // The frame below EBP (0x7C bytes): the 0x38-byte item block at EBP-0x3C and the
    // 0x28-byte one at EBP-0x74.
    let handled = e.with_stack(0x7c, |e, frame| {
        let ebp = frame.addr() + 0x7c;
        let block = ebp - 0x3c;
        let key_item = ebp - 0x74;
        match message {
            5 => {
                let child = e.call(GET_WINDOW, &args![window, 5u32]).u32();
                if child != 0 {
                    let height = (lparam >> 16) & 0xffff;
                    let width = lparam & 0xffff;
                    e.call(
                        SET_WINDOW_POS,
                        &args![child, 0u32, 0u32, 0u32, width, height, 2u32],
                    );
                    e.call(SHOW_WINDOW, &args![child, 1u32]);
                }
                false
            }
            6 => {
                if wparam & 0xffff == 1 || wparam & 0xffff == 2 {
                    e.call(SHOW_CURSOR, &args![1u32]);
                }
                false
            }
            0x4e => {
                let header = lparam;
                match e.mem.u32(header + 8) {
                    0xffff_fe64 => {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crate::crt::mem::memset_wrapper(
                                e,
                                crate::word_as(block),
                                crate::word_as(0u32),
                                crate::word_as(0x38u32)
                            )
                        );
                        let tree = e.mem.u32(header);
                        let caret = send_message(e, tree, TVM_GETNEXTITEM, 9, 0);
                        e.mem.set_u32(key_item + 0x4, caret);
                        if e.mem.u32(key_item + 0x4) == 0 {
                            return false;
                        }
                        e.mem.set_u32(key_item, 4);
                        let tree = e.mem.u32(header);
                        send_message(e, tree, TVM_GETITEMA, 0, key_item);
                        let flags = e.mem.u32(header + 0xe);
                        let key = u32::from(e.mem.u16(header + 0xc));
                        let parameter = e.mem.u32(key_item + 0x24);
                        e.inline_helper()
                            .call(0x004d_7890, &args![parameter, 3u32, key, flags])
                            .u32()
                            != 0
                    }
                    0xffff_fe6e => {
                        if e.global::<u32>(TREE_CALLBACK) != 0 {
                            let old_parameter = e.mem.u32(header + 0x34);
                            e.inline_helper()
                                .call(0x004d_7890, &args![old_parameter, 1u32, 0u32, 0u32]);
                            let new_parameter = e.mem.u32(header + 0x5c);
                            e.inline_helper()
                                .call(0x004d_7890, &args![new_parameter, 0u32, 0u32, 0u32]);
                        }
                        true
                    }
                    0xffff_fffb => {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crate::crt::mem::memset_wrapper(
                                e,
                                crate::word_as(block),
                                crate::word_as(0u32),
                                crate::word_as(0x38u32)
                            )
                        );
                        e.mem.set_u32(block, 0x14);
                        let tree = e.mem.u32(header);
                        let current = e.mem.u32(block + 0x4);
                        let highlighted = send_message(e, tree, TVM_GETNEXTITEM, 8, current);
                        e.mem.set_u32(block + 0x4, highlighted);
                        let parameter = e.mem.u32(block + 0x24);
                        e.inline_helper()
                            .call(0x004d_7890, &args![parameter, 2u32, 0u32, 0u32]);
                        if e.mem.u32(block + 0x4) == 0 {
                            let tree = e.mem.u32(header);
                            let current = e.mem.u32(block + 0x4);
                            let caret = send_message(e, tree, TVM_GETNEXTITEM, 9, current);
                            e.mem.set_u32(block + 0x4, caret);
                        }
                        e.mem.set_u32(block, 0xd);
                        e.mem.set_u32(block + 0x10, 0x011c_6e10);
                        e.mem.set_u32(block + 0x14, 0x104);
                        if e.mem.u32(block + 0x4) == 0 {
                            return false;
                        }
                        let tree = e.mem.u32(header);
                        if send_message(e, tree, TVM_GETITEMA, 0, block) == 0 {
                            return false;
                        }
                        let tree = e.mem.u32(header);
                        let selected = e.mem.u32(block + 0x4);
                        send_message(e, tree, TVM_SELECTITEM, 9, selected);
                        let code = if e.mem.u32(block + 0x8) & 0x20 != 0 {
                            1
                        } else {
                            2
                        };
                        let tree = e.mem.u32(header);
                        let selected = e.mem.u32(block + 0x4);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004d_74c0,
                            crate::forms::run_004d61b0::fn_004d74c0(
                                e,
                                crate::word_as(tree),
                                crate::word_as(selected),
                                crate::word_as(code)
                            )
                        );
                        let tree = e.mem.u32(header);
                        let selected = e.mem.u32(block + 0x4);
                        send_message(e, tree, TVM_EXPAND, code, selected);
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    });
    if handled {
        return 1;
    }
    e.call(DEF_WINDOW_PROC_A, &args![window, message, wparam, lparam])
        .u32()
}

// Typed from 004d78c0
/// A tree callback (cdecl: object, event, key; the shape `004d7890` calls): answers 1 for
/// events 0 and 1; for event 3 with an object, key 0x70 or 0x71 hands 1 or 0 to `00450f90`
/// and answers 1, key 0x72 updates it (`00a5a040`, then `00a59c60` with the update block
/// `0043d410` makes of 0.0, 0, 0) and answers 1, key 0x7A saves it to `"c:\<name>.nif"`
/// through a local stream (constructor `00a66150`, `NiStream::InsertObject` `00a66370`, the
/// name `0043b1b0` of `00413f40` or `"NullObject"`, `NiStream::Save` `00a640b0`, destructor
/// `00a65300`) and answers 1. Anything else answers 0.
pub fn fn_004d78c0(e: &mut Engine, object: u32, event: u32, key: u32) -> u32 {
    let mut result = 0;
    match event {
        0 | 1 => result = 1,
        3 if object != 0 => match key {
            0x70 => {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(object),
                        crate::word_as(1u32)
                    )
                );
                result = 1;
            }
            0x71 => {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(object),
                        crate::word_as(0u32)
                    )
                );
                result = 1;
            }
            0x72 => {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_a040,
                    crate::scene::properties::update_properties(e, crate::word_as(object))
                );
                e.with_stack(0xc, |e, update| {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(update),
                            crate::word_as(0.0f32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9c60,
                        crate::scene::walk::update(
                            e,
                            crate::word_as(object),
                            crate::word_as(update)
                        )
                    );
                });
                result = 1;
            }
            0x7a => {
                // The frame below EBP: the stream at EBP-0x6F4, the path at EBP-0x12C.
                e.with_stack(0x6f8, |e, frame| {
                    let ebp = frame.addr() + 0x6f8;
                    let stream = ebp - 0x6f4;
                    let path = ebp - 0x12c;
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_6150,
                        crate::nimain::stream::construct(e, crate::word_as(stream))
                    );
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_6370,
                        crate::nimain::stream::insert_object(
                            e,
                            crate::word_as(stream),
                            crate::word_as(object)
                        )
                    );
                    let named = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32();
                    let mut name = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b1b0,
                        crate::dispatch::forward::modelloader_forward(e, crate::word_as(named))
                    )
                    .into_ret()
                    .u32();
                    if name == 0 {
                        name = 0x0102_0ea4;
                    }
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(path),
                            crate::word_as(0x104u32),
                            crate::word_as(0x0102_0ea0u32)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path),
                            crate::word_as(0x104u32),
                            crate::word_as(name)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path),
                            crate::word_as(0x104u32),
                            crate::word_as(0x0102_0e98u32)
                        )
                    );
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_40b0,
                        crate::nimain::stream::save_to_file(
                            e,
                            crate::word_as(stream),
                            crate::word_as(path)
                        )
                    );
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_5300,
                        crate::nimain::stream::destruct(e, crate::word_as(stream))
                    );
                });
                result = 1;
            }
            _ => {}
        },
        _ => {}
    }
    result
}

// Typed from 004d7ab0
/// Lists the modifiers of `object` (`RET 8`) when it is of the kind `012024e0`
/// (`00653270`): a "Modifiers" group under `parent`, then for each modifier
/// (`004d7d50`/`004d7d70`) its name item (image 0) with its strings (vtable slot 0x60).
pub fn fn_004d7ab0(e: &mut Engine, this: Ptr, parent: u32, object: u32) {
    let base = this.addr();
    let owner = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(0x0120_24e0u32), crate::word_as(object))
    )
    .into_ret()
    .u32();
    if owner == 0 {
        return;
    }
    let list = new_string_list(e);
    // EBP-0x5C: the insert block; EBP-0xAC: the name buffer.
    e.with_stack(0xc0, |e, frame| {
        let ebp = frame.addr() + 0xc0;
        let item = ebp - 0x5c;
        let buffer = ebp - 0xac;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, object);
        let group = insert_group(e, base, item, parent, 0x0102_0eb0);
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::forms::FAMILY,
                0x004d_7d50,
                crate::forms::methods::get_offset_3(e, crate::word_as(Ptr::<()>::new(owner)))
            )
            .into_ret()
            .u32()
        {
            let modifier = e
                .inline_helper()
                .call(0x004d_7d70, &args![owner, index])
                .u32();
            if modifier != 0 {
                e.mem.set_u32(item, group);
                insert_named_object(e, base, item, buffer, modifier, 0, list);
            }
            index += 1;
        }
    });
    delete_string_list(e, list);
}

// Typed from 004d7df0
/// Lists the collision object `object` (`RET 8`) when it is of the kind `01267b70`
/// (`00653270`): a "Havok" group under `parent`, the object's name item (image 0) with its
/// strings (vtable slot 0x60), then its body (`006fa820`) through `004d80b0`.
pub fn fn_004d7df0(e: &mut Engine, this: Ptr, parent: u32, object: Ptr) {
    let base = this.addr();
    let object = object.addr();
    let collision = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(0x0126_7b70u32), crate::word_as(object))
    )
    .into_ret()
    .u32();
    if collision == 0 {
        return;
    }
    let list = new_string_list(e);
    // EBP-0xAC: the insert block; EBP-0x64: the name buffer.
    e.with_stack(0xc0, |e, frame| {
        let ebp = frame.addr() + 0xc0;
        let item = ebp - 0xac;
        let buffer = ebp - 0x64;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, object);
        let group = insert_group(e, base, item, parent, 0x0102_0ebc);
        copy_object_name(e, collision, buffer);
        let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(buffer)); words buffer ; unused 0u32);
        e.mem.set_u32(item + 0x18, shown);
        e.mem.set_u32(item + 0x20, 0);
        e.mem.set_u32(item + 0x24, 0);
        e.mem.set_u32(item, group);
        let created = insert_item(e, base, item);
        e.mem.set_u32(item, created);
        e.vcall(object, 0x60, &args![list]);
        insert_list_strings(e, base, item, list);
        let body = typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_80b0,
            crate::forms::run_004d61b0::fn_004d80b0(
                e,
                crate::word_as(this),
                crate::word_as(created),
                crate::word_as(body)
            )
        );
    });
    delete_string_list(e, list);
}

// Typed from 004d80b0
/// Lists a Havok object (`RET 8`; nothing for null): its name item (image 0) under `parent`
/// with its strings (vtable slot 0x60), then by its kind (`00653270`): `01268110` lists the
/// object `004ae6a0` gives and, for kind `012681c0` with `00c8d0d0` set, every entry of the
/// list `007d6bb0` gives; `01268100` with `012681b4` lists `004d8630`'s object, with `012681a8`
/// each of `004d8560`'s objects (`004d85a0`); `01268198` lists `004d8510`'s object and
/// `0126818c` lists `004d8530`'s object, each recursively under the new item.
pub fn fn_004d80b0(e: &mut Engine, this: Ptr, parent: u32, object: u32) {
    let base = this.addr();
    if object == 0 {
        return;
    }
    let list = new_string_list(e);
    // EBP-0x9C: the insert block; EBP-0x5C: the name buffer.
    let created = e.with_stack(0xa0, |e, frame| {
        let ebp = frame.addr() + 0xa0;
        let item = ebp - 0x9c;
        let buffer = ebp - 0x5c;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, object);
        e.mem.set_u32(item, parent);
        insert_named_object(e, base, item, buffer, object, 0, list)
    });
    let shape = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(0x0126_8110u32), crate::word_as(object))
    )
    .into_ret()
    .u32();
    if shape != 0 {
        let inner = typed_call!(
            crate::scene::FAMILY,
            0x004a_e6a0,
            crate::scene::containers::proxy_list_count(e, crate::word_as(shape))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_80b0,
            crate::forms::run_004d61b0::fn_004d80b0(
                e,
                crate::word_as(this),
                crate::word_as(created),
                crate::word_as(inner)
            )
        );
        let compound = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(0x0126_81c0u32),
                crate::word_as(object)
            )
        )
        .into_ret()
        .u32();
        if compound != 0
            && typed_call!(
                crate::havok::FAMILY,
                0x00c8_d0d0,
                crate::havok::inertia_vectors::bhkrigidbody_get_action_constraint(
                    e,
                    crate::word_as(compound)
                )
            )
            .into_ret()
            .u32()
                != 0
        {
            let mut node = typed_call!(
                crate::scene::FAMILY,
                0x007d_6bb0,
                crate::scene::frame::member_at_14(e, crate::word_as(compound))
            )
            .addr();
            while node != 0 {
                let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) == 0 {
                    break;
                }
                let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let child = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                typed_call!(
                    crate::forms::FAMILY,
                    0x004d_80b0,
                    crate::forms::run_004d61b0::fn_004d80b0(
                        e,
                        crate::word_as(this),
                        crate::word_as(created),
                        crate::word_as(child)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    } else {
        let wrapper = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(0x0126_8100u32),
                crate::word_as(object)
            )
        )
        .into_ret()
        .u32();
        if wrapper != 0 {
            let single = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(0x0126_81b4u32),
                    crate::word_as(wrapper)
                )
            )
            .into_ret()
            .u32();
            if single != 0 {
                let inner = typed_call!(
                    crate::forms::FAMILY,
                    0x004d_8630,
                    crate::forms::operations::query_in_order_3(
                        e,
                        crate::word_as(Ptr::<()>::new(single))
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004d_80b0,
                    crate::forms::run_004d61b0::fn_004d80b0(
                        e,
                        crate::word_as(this),
                        crate::word_as(created),
                        crate::word_as(inner)
                    )
                );
            } else {
                let several = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(0x0126_81a8u32),
                        crate::word_as(wrapper)
                    )
                )
                .into_ret()
                .u32();
                if several != 0 {
                    let count = e.inline_helper().call(0x004d_8560, &args![several]).u32();
                    if count != 0 {
                        let mut index = 0u32;
                        while index < count {
                            let inner = typed_call!(
                                crate::forms::FAMILY,
                                0x004d_85a0,
                                crate::forms::operations::query_in_order(
                                    e,
                                    crate::word_as(Ptr::<()>::new(several)),
                                    crate::word_as(index)
                                )
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::forms::FAMILY,
                                0x004d_80b0,
                                crate::forms::run_004d61b0::fn_004d80b0(
                                    e,
                                    crate::word_as(this),
                                    crate::word_as(created),
                                    crate::word_as(inner)
                                )
                            );
                            index += 1;
                        }
                    }
                }
            }
        } else {
            let first = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(0x0126_8198u32),
                    crate::word_as(object)
                )
            )
            .into_ret()
            .u32();
            if first != 0 {
                let inner = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004d_8510,
                    crate::dispatch::forward::forward_2(e, crate::word_as(Ptr::<()>::new(first)))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004d_80b0,
                    crate::forms::run_004d61b0::fn_004d80b0(
                        e,
                        crate::word_as(this),
                        crate::word_as(created),
                        crate::word_as(inner)
                    )
                );
            } else {
                let last = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(0x0126_818cu32),
                        crate::word_as(object)
                    )
                )
                .into_ret()
                .u32();
                if last != 0 {
                    let inner = typed_call!(
                        crate::forms::FAMILY,
                        0x004d_8530,
                        crate::forms::methods::query_slot(e, crate::word_as(Ptr::<()>::new(last)))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004d_80b0,
                        crate::forms::run_004d61b0::fn_004d80b0(
                            e,
                            crate::word_as(this),
                            crate::word_as(created),
                            crate::word_as(inner)
                        )
                    );
                }
            }
        }
    }
    delete_string_list(e, list);
}

// Typed from 004d8830
/// Lists an interpolator controller's interpolators (`RET 8`; nothing for null): a
/// "NiBlendTransformInterps" item (image 5) under `parent`, then for each index below
/// `004d8a00` with an entry (`004d8a20`) and an interpolator (`004b5b00`) an item
/// `"Interp: %d, Target:%s"` (the name `00413f40` of the entry) under it with the
/// interpolator's strings (`004d8a40`).
pub fn fn_004d8830(e: &mut Engine, this: Ptr, parent: u32, controller: u32) {
    let base = this.addr();
    if controller == 0 {
        return;
    }
    // EBP-0x150: the insert block; EBP-0x108: the text buffer.
    e.with_stack(0x154, |e, frame| {
        let ebp = frame.addr() + 0x154;
        let item = ebp - 0x150;
        let text = ebp - 0x108;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, controller);
        let group = insert_group(e, base, item, parent, 0x0102_0f14);
        e.mem.set_u32(item, group);
        let mut index = 0u16;
        while index
            < typed_call!(
                crate::forms::FAMILY,
                0x004d_8a00,
                crate::forms::fields::read_u16_at_3c(e, crate::word_as(Ptr::<()>::new(controller)))
            )
            .into_ret()
            .u16()
        {
            let entry = e
                .inline_helper()
                .call(0x004d_8a20, &engine_core::args![controller, index])
                .u32();
            if entry != 0 {
                let interpolator = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5b00,
                    crate::forms::methods::globalfunc_get_step_3(
                        e,
                        crate::word_as(controller),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if interpolator != 0 {
                    e.mem.set_u32(item + 0x2c, interpolator);
                    let named = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(entry))
                    )
                    .into_ret()
                    .u32();
                    let name = e.mem.u32(named);
                    e.call(
                        SPRINTF_S,
                        &args![text, 0x100u32, 0x0102_0efcu32, u32::from(index), name],
                    );
                    let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text ; unused 0u32);
                    e.mem.set_u32(item + 0x18, shown);
                    let created = insert_item(e, base, item);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004d_8a40,
                        crate::forms::run_004d61b0::fn_004d8a40(
                            e,
                            crate::word_as(this),
                            crate::word_as(created),
                            crate::word_as(interpolator)
                        )
                    );
                }
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 004d8a40
/// Lists an object's strings (`RET 8`; nothing for null): vtable slot 0x60 into a new string
/// list, each string an item (image 6) under `parent`, then the list deleted.
pub fn fn_004d8a40(e: &mut Engine, this: Ptr, parent: u32, object: u32) {
    let base = this.addr();
    if object == 0 {
        return;
    }
    let list = new_string_list(e);
    // EBP-0x54: the insert block.
    e.with_stack(0x30, |e, item| {
        let item = item.addr();
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, object);
        e.mem.set_u32(item, parent);
        e.vcall(object, 0x60, &args![list]);
        insert_list_strings(e, base, item, list);
    });
    delete_string_list(e, list);
}

// Typed from 004d8b90
/// Lists an animation sequence (`RET 8`; nothing for null): an item `"%s: %s, Count: %d"`
/// (its name `00413f40`, its state `008041a0` as INACTIVE, ANIMATING, EASEIN, EASEOUT,
/// TRANSSOURCE, TRANSDEST or MORPHSOURCE, a null string above 6, the count `0084e3a0`), with
/// `", Blend: %0.2f"` or `", BlendIn: %0.2f, BlendOut: %0.2f"` (the frame counts over the
/// double at `0101db88`) when the sequence casts (`__RTDynamicCast` to `011878c8`) to one
/// whose `0048f7f0` part has a blend (`00759d80`) or blend-in/out (`004954e0`, `00495520`)
/// byte, under `parent`, with its strings (vtable slot 0x60) under it.
pub fn fn_004d8b90(e: &mut Engine, this: Ptr, parent: u32, sequence: u32) {
    let base = this.addr();
    if sequence == 0 {
        return;
    }
    let list = new_string_list(e);
    // EBP-0x16C: the insert block; EBP-0x124: the text buffer.
    e.with_stack(0x170, |e, frame| {
        let ebp = frame.addr() + 0x170;
        let item = ebp - 0x16c;
        let text = ebp - 0x124;
        e.mem.set_u32(item + 0x4, TVI_LAST);
        e.mem.set_u32(item + 0x8, 0x27);
        e.mem.set_u32(item + 0x2c, sequence);
        // The jump table at 004d8f7c: states 0..6 to the seven names.
        let state = match typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
        )
        .into_ret()
        .u32()
        {
            0 => 0x0102_0fd4,
            1 => 0x0102_0fc8,
            2 => 0x0102_0fc0,
            3 => 0x0102_0fb8,
            4 => 0x0102_0fac,
            5 => 0x0102_0fa0,
            6 => 0x0102_0f94,
            _ => 0u32,
        };
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(sequence),
                crate::word_as(0u32),
                crate::word_as(0x0118_78ecu32),
                crate::word_as(0x0118_78c8u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let mut blend = 0u8;
        let mut blend_in = 0u8;
        let mut blend_out = 0u8;
        if cast != 0 {
            let part = typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(cast))
            )
            .addr();
            blend = typed_call!(
                crate::interface::FAMILY,
                0x0075_9d80,
                crate::interface::fields::computersmenu_read_u8_at_29(e, crate::word_as(part))
            )
            .into_ret()
            .u8();
            let part = typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(cast))
            )
            .addr();
            blend_in = typed_call!(
                crate::animation::FAMILY,
                0x0049_54e0,
                crate::animation::anim_object::max_blend_byte_a(e, crate::word_as(part))
            )
            .into_ret()
            .u8();
            let part = typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(cast))
            )
            .addr();
            blend_out = typed_call!(
                crate::animation::FAMILY,
                0x0049_5520,
                crate::animation::anim_object::max_blend_byte_b(e, crate::word_as(part))
            )
            .into_ret()
            .u8();
        }
        let frames = e.global::<f64>(0x0101_db88);
        if blend != 0 {
            let seconds = x87_div(f64::from(blend), frames);
            let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
            let named = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(sequence))
            )
            .into_ret()
            .u32();
            let name = e.mem.u32(named);
            e.call(
                SPRINTF_S,
                &args![text, 0x100u32, 0x0102_0f74u32, name, state, count, seconds],
            );
        } else if blend_in != 0 || blend_out != 0 {
            let out_seconds = x87_div(f64::from(blend_out), frames);
            let in_seconds = x87_div(f64::from(blend_in), frames);
            let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
            let named = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(sequence))
            )
            .into_ret()
            .u32();
            let name = e.mem.u32(named);
            e.call(
                SPRINTF_S,
                &args![
                    text,
                    0x100u32,
                    0x0102_0f40u32,
                    name,
                    state,
                    count,
                    in_seconds,
                    out_seconds
                ],
            );
        } else {
            let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
            let named = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(sequence))
            )
            .into_ret()
            .u32();
            let name = e.mem.u32(named);
            e.call(
                SPRINTF_S,
                &args![text, 0x100u32, 0x0102_0f2cu32, name, state, count],
            );
        }
        let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text ; unused 0u32);
        e.mem.set_u32(item + 0x18, shown);
        e.mem.set_u32(item + 0x20, 5);
        e.mem.set_u32(item + 0x24, 5);
        e.mem.set_u32(item, parent);
        let created = insert_item(e, base, item);
        e.mem.set_u32(item, created);
        e.vcall(sequence, 0x60, &args![list]);
        insert_list_strings(e, base, item, list);
    });
    delete_string_list(e, list);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_65a0, fn_004d65a0(Ptr, u32)),
        entry!(0x004d_66d0, fn_004d66d0(Ptr, u32, Ptr)),
        entry!(0x004d_74c0, fn_004d74c0(u32, u32, u32)),
        entry!(0x004d_75b0, fn_004d75b0(u32, u32, u32, u32) -> u32),
        entry!(0x004d_78c0, fn_004d78c0(u32, u32, u32) -> u32),
        entry!(0x004d_7ab0, fn_004d7ab0(Ptr, u32, u32)),
        entry!(0x004d_7df0, fn_004d7df0(Ptr, u32, Ptr)),
        entry!(0x004d_80b0, fn_004d80b0(Ptr, u32, u32)),
        entry!(0x004d_8830, fn_004d8830(Ptr, u32, u32)),
        entry!(0x004d_8a40, fn_004d8a40(Ptr, u32, u32)),
        entry!(0x004d_8b90, fn_004d8b90(Ptr, u32, u32)),
    ]
}
