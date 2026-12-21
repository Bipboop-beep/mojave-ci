use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `CombatAction`'s vtable (`0108cab8`, named by its RTTI locator).
const COMBAT_ACTION_VTABLE: u32 = 0x0108_cab8;
/// Removes the head of a list (`0063f7b0`, `thiscall`).
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The list destructor (`007b9000`, `thiscall`).
const LIST_DESTRUCT: u32 = 0x007b_9000;
/// `operator delete` (`00401030`, `cdecl(block)`).
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// Frees the entry at the head of the list at `list` and removes the head
/// until the list is empty.
fn drain(e: &mut Engine, list: u32) {
    // The exe tests `list != 0` before every step; the address never
    // changes, so one test is the same.
    if list == 0 {
        return;
    }
    loop {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let entry = e.mem.u32(slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 00979c80
/// `CombatAction` destructor body (by its vtable, `0108cab8`): frees every
/// entry of the lists at +0x14, +0x04, +0x0C and +0x1C (in that order),
/// then destroys the lists (+0x1C, +0x14, +0x0C, +0x04, `007b9000`).
pub fn fn_00979c80(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, COMBAT_ACTION_VTABLE);
    for offset in [0x14u32, 0x04, 0x0c, 0x1c] {
        drain(e, base.wrapping_add(offset));
    }
    for offset in [0x1cu32, 0x14, 0x0c, 0x04] {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_9000,
            crate::interface::roulette_menu::fn_007b9000(
                e,
                crate::word_as(base.wrapping_add(offset))
            )
        );
    }
}

/// The three-float vector at `011f426c` (zero in the file's data).
const ZERO_POINT: u32 = 0x011f_426c;
/// The `double` 0.0 the code compares with (`.rdata`).
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `0043b300` (cdecl `(type, object)`): whether `object` is of the kind of
/// the `NiRTTI` record at `type`; the records at `01202558`, `012024e0`,
/// `01202508` and `011f4acc` are used here.
const IS_KIND: u32 = 0x0043_b300;
/// `005495f0` (`thiscall`): the geometry data of a node; `004a8a90`
/// (`thiscall`): its skin data; `00a67360` (`thiscall(word)`) / `00a67410`
/// (`thiscall(out)`) / `00a673d0` (`thiscall`) lock, read and unlock it;
/// `00534550` / `00534570` (`thiscall(index, out)`) / `0065b390`
/// (`thiscall(index, source)`) construct, read and write a vertex accessor;
/// `0047d370` (`thiscall`): the 16-bit vertex count of the skin data;
/// `007af430` (`thiscall`): the vertex array (12-byte entries), `004a8ae0`
/// (`thiscall`) its 16-bit count, `0055b980` (`thiscall`): the second array
/// (8-byte entries).
const GEOMETRY_DATA: u32 = 0x0054_95f0;
const SKIN_DATA: u32 = 0x004a_8a90;
const LOCK_DATA: u32 = 0x00a6_7360;
const READ_DATA: u32 = 0x00a6_7410;
const UNLOCK_DATA: u32 = 0x00a6_73d0;
const ACCESSOR_CONSTRUCT: u32 = 0x0053_4550;
const ACCESSOR_GET: u32 = 0x0053_4570;
const ACCESSOR_SET: u32 = 0x0065_b390;
const SKIN_VERTEX_COUNT: u32 = 0x0047_d370;
const VERTEX_COUNT: u32 = 0x004a_8ae0;
const SECOND_ARRAY: u32 = 0x0055_b980;
/// `004d7d50` (`thiscall`): the number of children of a node; `004d7d70`
/// (`thiscall(index)`): one child; `00639b20` (`thiscall`, a float in ST0) and
/// `004ee4b0` (`thiscall(float)`): a child's length getter and setter.
const CHILD_COUNT: u32 = 0x004d_7d50;
const CHILD_AT: u32 = 0x004d_7d70;
const CHILD_LENGTH: u32 = 0x0063_9b20;
const CHILD_SET_LENGTH: u32 = 0x004e_e4b0;

// Typed from 009795e0
/// Scales the beam geometry `node` by `scale` (`RET 8`; `this` is not read):
/// the node's scale (`00537b10` +0xC) and the vector `00537b10` gives
/// (`00439180`); then, for geometry data (`005495f0`) of the `01202558` kind,
/// the length of every child of the `01202508` kind of a node of the
/// `012024e0` kind (`00639b20`, `004ee4b0`); for skinned data whose slot
/// 0x8C holds, the y of each vertex through the accessor (`00534570`,
/// `0065b390`) while the data is locked (`00a67360(1)` ... `00a673d0`);
/// otherwise the y of each vertex (+4 of 12-byte entries) and of each entry
/// of the second array (+4 of 8-byte entries).
pub fn fn_009795e0(e: &mut Engine, _this: Ptr, node: u32, scale: f32) {
    let scale_bits = scale.to_bits();
    if node == 0 {
        return;
    }
    let scaled = |value: u32| x87_store32(x87_mul(x87_load32(value), x87_m32(scale_bits)));
    let transform = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b10,
        crate::cell_refs::tesland::fn_00537b10(e, crate::word_as(node))
    )
    .into_ret()
    .u32()
        + 0xc;
    let value = scaled(e.mem.u32(transform));
    e.mem.set_u32(transform, value);
    let vector = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b10,
        crate::cell_refs::tesland::fn_00537b10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(
            e,
            crate::word_as(vector),
            crate::word_as(x87_quiet_bits(scale_bits))
        )
    );
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(node))
    )
    .addr();
    if data == 0 {
        return;
    }
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(0x0120_2558u32), crate::word_as(data))
    )
    .into_ret()
    .bool()
    {
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(0x0120_24e0u32),
                crate::word_as(node)
            )
        )
        .into_ret()
        .bool()
        {
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d50,
                    crate::forms::methods::get_offset_3(e, crate::word_as(node))
                )
                .into_ret()
                .u32()
            {
                let child = typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d70,
                    crate::forms::inventory_updates::update_list_next(
                        e,
                        crate::word_as(node),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(
                        e,
                        crate::word_as(0x0120_2508u32),
                        crate::word_as(child)
                    )
                )
                .into_ret()
                .bool()
                {
                    let length = typed_call!(
                        crate::sky::FAMILY,
                        0x0063_9b20,
                        crate::sky::precipitation::float_at_5c(e, crate::word_as(child))
                    )
                    .into_ret()
                    .f64();
                    let length = x87_store32(x87_mul(length, x87_m32(scale_bits)));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004e_e4b0,
                        crate::dispatch::decal_node::set_property_float(
                            e,
                            crate::word_as(child),
                            crate::word_as(x87_quiet_bits(length))
                        )
                    );
                }
                index += 1;
            }
        }
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, crate::word_as(data))
    )
    .into_ret()
    .u32()
        != 0
    {
        let skin = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        if e.vcall(skin, 0x8c, &[]).bool() {
            e.with_stack(0x18, |e, frame| {
                // The accessor (EBP-0x20) and the vertex (EBP-0x34).
                let accessor = frame.addr();
                let vertex = frame.addr() + 0xc;
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_4550,
                    crate::cell_refs::tesland::fn_00534550(e, crate::word_as(accessor))
                );
                let skin = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_8a90,
                    crate::dispatch::scene::next_controller(e, crate::word_as(data))
                )
                .into_ret()
                .u32();
                if !typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_7360,
                    crate::nimain::geometry_data::lock_vertex_buffers(
                        e,
                        crate::word_as(data),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    return;
                }
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_7410,
                    crate::nimain::geometry_data::get_locked_vertices(
                        e,
                        crate::word_as(data),
                        crate::word_as(accessor)
                    )
                );
                let mut index = 0i32;
                while index
                    < i32::from(
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_d370,
                            crate::forms::actor_base_data::level(e, crate::word_as(skin))
                        )
                        .into_ret()
                        .u16(),
                    )
                {
                    for i in 0..3 {
                        let word = e.mem.u32(ZERO_POINT + 4 * i);
                        e.mem.set_u32(vertex + 4 * i, word);
                    }
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(accessor),
                            crate::word_as(index),
                            crate::word_as(vertex)
                        )
                    );
                    let value = scaled(e.mem.u32(vertex + 4));
                    e.mem.set_u32(vertex + 4, value);
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0065_b390,
                        crate::facegen::model::strided_set(
                            e,
                            crate::word_as(accessor),
                            crate::word_as(index),
                            crate::word_as(vertex)
                        )
                    );
                    index += 1;
                }
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_73d0,
                    crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
                );
            });
            return;
        }
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data)) == 0 {
        return;
    }
    let mut index = 0i32;
    while index
        < i32::from(
            typed_call!(
                crate::forms::FAMILY,
                0x004a_8ae0,
                crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
            )
            .into_ret()
            .u16(),
        )
    {
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        let y = vertices.wrapping_add((index as u32).wrapping_mul(0xc)) + 4;
        let value = scaled(e.mem.u32(y));
        e.mem.set_u32(y, value);
        let second = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        let y = second.wrapping_add((index as u32).wrapping_mul(8)) + 4;
        let value = scaled(e.mem.u32(y));
        e.mem.set_u32(y, value);
        index += 1;
    }
}

// Typed from 00979840
/// The length of the beam geometry `node` (`RET 4`; `this` is not read):
/// 0.0 without geometry data; for data of the `01202558` kind the first
/// nonzero length (`00639b20`) of a child of the `01202508` kind (nodes of
/// the `012024e0` kind only); otherwise the largest vertex y above 0.0,
/// through the accessor while skinned data is locked, else from the vertex
/// array.
pub fn fn_00979840(e: &mut Engine, _this: Ptr, node: u32) -> f32 {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(node))
    )
    .addr();
    let mut longest = 0.0f32.to_bits();
    if data == 0 {
        return f32::from_bits(longest);
    }
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(0x0120_2558u32), crate::word_as(data))
    )
    .into_ret()
    .bool()
    {
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(0x0120_24e0u32),
                crate::word_as(node)
            )
        )
        .into_ret()
        .bool()
        {
            let mut index = 0u32;
            // `FCOMP 0.0; TEST AH,0x44; JP`: only while still exactly 0.0.
            while x87_load32(longest) == e.mem.f64(DOUBLE_ZERO)
                && index
                    < typed_call!(
                        crate::forms::FAMILY,
                        0x004d_7d50,
                        crate::forms::methods::get_offset_3(e, crate::word_as(node))
                    )
                    .into_ret()
                    .u32()
            {
                let child = typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d70,
                    crate::forms::inventory_updates::update_list_next(
                        e,
                        crate::word_as(node),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(
                        e,
                        crate::word_as(0x0120_2508u32),
                        crate::word_as(child)
                    )
                )
                .into_ret()
                .bool()
                {
                    longest = x87_store32(
                        typed_call!(
                            crate::sky::FAMILY,
                            0x0063_9b20,
                            crate::sky::precipitation::float_at_5c(e, crate::word_as(child))
                        )
                        .into_ret()
                        .f64(),
                    );
                }
                index += 1;
            }
        }
        return f32::from_bits(x87_quiet_bits(longest));
    }
    // `FCOMPP; TEST AH,0x41; JNZ`: only a larger y (ordered) is taken.
    let take = |longest: &mut u32, y: u32| {
        if x87_load32(y) > x87_load32(*longest) {
            *longest = x87_quiet_bits(y);
        }
    };
    if typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, crate::word_as(data))
    )
    .into_ret()
    .u32()
        != 0
    {
        let skin = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        if e.vcall(skin, 0x8c, &[]).bool() {
            e.with_stack(0x18, |e, frame| {
                // The accessor (EBP-0x24) and the vertex (EBP-0x38).
                let accessor = frame.addr();
                let vertex = frame.addr() + 0xc;
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_4550,
                    crate::cell_refs::tesland::fn_00534550(e, crate::word_as(accessor))
                );
                let skin = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_8a90,
                    crate::dispatch::scene::next_controller(e, crate::word_as(data))
                )
                .into_ret()
                .u32();
                if !typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_7360,
                    crate::nimain::geometry_data::lock_vertex_buffers(
                        e,
                        crate::word_as(data),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    return;
                }
                let mut index = 0i32;
                while index
                    < i32::from(
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_d370,
                            crate::forms::actor_base_data::level(e, crate::word_as(skin))
                        )
                        .into_ret()
                        .u16(),
                    )
                {
                    for i in 0..3 {
                        let word = e.mem.u32(ZERO_POINT + 4 * i);
                        e.mem.set_u32(vertex + 4 * i, word);
                    }
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_7410,
                        crate::nimain::geometry_data::get_locked_vertices(
                            e,
                            crate::word_as(data),
                            crate::word_as(accessor)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(accessor),
                            crate::word_as(index),
                            crate::word_as(vertex)
                        )
                    );
                    take(&mut longest, e.mem.u32(vertex + 4));
                    index += 1;
                }
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_73d0,
                    crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
                );
            });
            return f32::from_bits(x87_quiet_bits(longest));
        }
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data)) != 0 {
        let mut index = 0i32;
        while index
            < i32::from(
                typed_call!(
                    crate::forms::FAMILY,
                    0x004a_8ae0,
                    crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
                )
                .into_ret()
                .u16(),
            )
        {
            let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
            let entry = vertices.wrapping_add((index as u32).wrapping_mul(0xc));
            take(&mut longest, e.mem.u32(entry + 4));
            index += 1;
        }
    }
    f32::from_bits(x87_quiet_bits(longest))
}

// Typed from 00979a70
/// Stretches the beam's 3D `node` to `length` (`RET 0xC`): with a positive
/// `current` length the node's translation is scaled by `length / current`
/// (`0043c490`, `00439180`, `00440460`). A node of the `011f4acc` kind gets
/// its geometry scaled by `length` over `current` (or, when `current` is not
/// positive, over its own length `fn_00979840`) unless that is 0.0
/// (`fn_009795e0`); any other node passes both on to its children (slot 0xC,
/// `0043b480`, `0043b4a0`).
pub fn fn_00979a70(e: &mut Engine, this: Ptr, node: u32, length: f32, current: f32) {
    if node == 0 {
        return;
    }
    let length_bits = length.to_bits();
    let current_bits = current.to_bits();
    let zero = e.mem.f64(DOUBLE_ZERO);
    // `FCOMP 0.0; TEST AH,0x41; JNZ`: only above zero (ordered).
    let positive = x87_load32(current_bits) > zero;
    if positive {
        let ratio = x87_store32(x87_div(x87_load32(length_bits), x87_m32(current_bits)));
        e.with_stack(0xc, |e, translation| {
            let source = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
            )
            .addr();
            for i in 0..3 {
                let word = e.mem.u32(source + 4 * i);
                e.mem.set_u32(translation.addr() + 4 * i, word);
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(translation),
                    crate::word_as(x87_quiet_bits(ratio))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(translation)
                )
            );
        });
    }
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(0x011f_4accu32), crate::word_as(node))
    )
    .into_ret()
    .bool()
    {
        let own = if positive {
            x87_quiet_bits(current_bits)
        } else {
            x87_store32(f64::from(
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_9840,
                    crate::ai::run_00979510::fn_00979840(
                        e,
                        crate::word_as(this),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .f32(),
            ))
        };
        let own = x87_quiet_bits(own);
        // `FCOMP 0.0; TEST AH,0x44; JNP`: anything but exactly 0.0.
        if x87_load32(own) != zero {
            let scale = x87_store32(x87_div(x87_load32(length_bits), x87_m32(own)));
            typed_call!(
                crate::ai::FAMILY,
                0x0097_95e0,
                crate::ai::run_00979510::fn_009795e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(node),
                    crate::word_as(f32::from_bits(x87_quiet_bits(scale)))
                )
            );
        }
        return;
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(children))
        )
        .into_ret()
        .u32()
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
        )
        .addr();
        typed_call!(
            crate::ai::FAMILY,
            0x0097_9a70,
            crate::ai::run_00979510::fn_00979a70(
                e,
                crate::word_as(this),
                crate::word_as(child),
                crate::word_as(f32::from_bits(x87_quiet_bits(length_bits))),
                crate::word_as(f32::from_bits(x87_quiet_bits(current_bits)))
            )
        );
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0097_95e0, fn_009795e0(Ptr, u32, f32)),
        entry!(0x0097_9840, fn_00979840(Ptr, u32) -> f32),
        entry!(0x0097_9a70, fn_00979a70(Ptr, u32, f32, f32)),
        entry!(0x0097_9c80, fn_00979c80(Ptr)),
    ]
}
