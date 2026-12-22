//! Debug text queues, projected labels and floating text lifetimes.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

use engine_core::types::{BSSimpleArray, BSStringT, NiColorA, NiTPointerList};
use engine_core::units::platform::MEMORY_MANAGER;

crate::image! {
    /// `DebugTextData` (Xbox PDB), using PC field offsets.
    pub struct DebugTextData / DebugTextDataImage: 0x2c {
        0x00 fX: f32,
        0x04 fY: f32,
        0x08 iJustify: i32,
        0x0c spNode: Ptr,
        0x10 pText: Inline<BSStringT> = [u8; 8],
        0x18 fDie: f32,
        0x1c Color: Inline<NiColorA> = [u8; 16],
    }
}
crate::image! {
    /// `SPrintData` (Xbox PDB), using PC field offsets.
    pub struct SPrintData / SPrintDataImage: 0x18 {
        0x00 pTextData: Ptr<DebugTextData>,
        0x04 eType: u32,
        0x08 iIndex: i32,
        0x0c iLineNumber: i32,
        0x10 fDie: f32,
        0x14 iFont: i32,
    }
}
crate::image! {
    /// `DebugText` (Xbox PDB), using PC field offsets.
    pub struct DebugText / DebugTextImage: 0x229c {
        0x00 vtable: u32,
        0x04 pDebugTextList: Inline<DebugTextData> = [u8; 44],
        0x30 bytes_30: [u8; 8756],
        0x2264 xFloatingTextList: Inline<NiTPointerList> = [u8; 12],
        0x2270 xPrintData: Inline<BSSimpleArray> = [u8; 16],
        0x2280 iFontHeight: i32,
        0x2284 iHeight: i32,
        0x2288 bytes_2288: [u8; 8],
        0x2290 iXLocation: i32,
        0x2294 bytes_2294: [u8; 8],
    }
}
crate::image! {
    /// `DebugTextExtraData` (Xbox PDB), using PC field offsets.
    pub struct DebugTextExtraData / DebugTextExtraDataImage: 0x20 {
        0x00 bytes_00: [u8; 12],
        0x0c pBillboard: Ptr,
        0x10 xString: Inline<BSStringT> = [u8; 8],
        0x18 iHeight: i32,
        0x1c iOldCenter: i32,
    }
}

const ENTRY_COUNT: u32 = 200;
const ENTRY_SIZE: u32 = 0x2c;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const REPORT_ERROR: u32 = 0x005b_5e40;
const TOO_MANY_ITEMS_TEXT: u32 = 0x0109_4f60;
const FLOATING_TEXT_NAME: u32 = 0x0109_4f9c;
const MINUS_ONE: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const COLOR_DIVISOR: u32 = 0x0101_e568;
const SCREEN_HALF_WIDTH: u32 = 0x0107_4b88;
const WIDE_SCALE: u32 = 0x0109_4f98;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TEXT_DEPTH: u32 = 0x0104_f7c4;
const ANGLE_FIRST: u32 = 0x0101_ff38;
const ANGLE_SECOND: u32 = 0x0101_6b78;
const ANGLE_THIRD: u32 = 0x0102_b3c8;
const HALF: u32 = 0x0101_6248;
const LINE_HEIGHT_BIAS: u32 = 0x0102_1928;
const WRAP_WIDTH_SCALE: u32 = 0x0109_4f90;
const FRAME_TIME: u32 = 0x011f_63a0;
const FONT_SETTING_VALUE: u32 = 0x011f_33cc;
const COLOR_SETTING_VALUE: u32 = 0x011f_33c0;
const LINE_HEIGHT_SETTING_VALUE: u32 = 0x011d_ebb0;
const LEFT_MARGIN_SETTING_VALUE: u32 = 0x011d_eec4;
const FONT_MANAGER: u32 = 0x011f_33f8;
const WIDE_FLAG: u32 = 0x011c_70eb;
const DEFAULT_BOUND: u32 = 0x011f_4288;
const FLOATING_TEXT_COLOR: u32 = 0x011a_9be0;
const ALLOCATION_TAG_OFFSET: u32 = 0x2b4;
const ALLOCATION_TAG: u32 = 0xd;
fn entry_at(this: Ptr<DebugText>, index: u32) -> Ptr<DebugTextData> {
    this.at(DebugText::pDebugTextList).index(index, ENTRY_SIZE)
}

fn height_address(this: Ptr<DebugText>, column: i32) -> u32 {
    this.addr()
        .wrapping_add(DebugText::iHeight.off)
        .wrapping_add((u32::from_ne_bytes(column.to_ne_bytes())).wrapping_mul(4))
}

fn x_location_address(this: Ptr<DebugText>, column: i32) -> u32 {
    this.addr()
        .wrapping_add(DebugText::iXLocation.off)
        .wrapping_add((u32::from_ne_bytes(column.to_ne_bytes())).wrapping_mul(4))
}

fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn free_block(e: &mut Engine, block: u32) {
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

fn set_node(e: &mut Engine, slot: u32, node: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(node))
    );
}

fn string_set(e: &mut Engine, string: u32, text: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(string),
            crate::word_as(text),
            0
        )
    );
}

fn string_length(e: &mut Engine, string: Ptr<BSStringT>) -> u32 {
    let length = e.get(string, BSStringT::sLen);
    if length == 0xffff {
        let text = e.get(string, BSStringT::pString);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        )
    } else {
        u32::from(length)
    }
}

fn debug_text_root(e: &mut Engine) -> u32 {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6d10,
        crate::interface::interface_cpp_p2::interface_get_debug_text_root(e)
    )
}

fn remove_from_root(e: &mut Engine, root: u32, node: u32) {
    e.vcall(root, 0xe8, &args![node]);
}

fn attach_child(e: &mut Engine, node: u32, child: u32) {
    e.vcall(node, 0xdc, &args![child, 1u32]);
}

fn default_color(e: &mut Engine) -> [f32; 4] {
    let packed: u32 = e.global(COLOR_SETTING_VALUE);
    let divisor: f64 = e.global(COLOR_DIVISOR);
    [
        (packed >> 24) & 0xff,
        (packed >> 16) & 0xff,
        (packed >> 8) & 0xff,
        packed & 0xff,
    ]
    .map(|byte| (x87_step(f64::from(byte)) / divisor).single())
}

fn store_color(e: &mut Engine, data: Ptr<DebugTextData>, color: Ptr) {
    let target = data.at(DebugTextData::Color).addr();
    if color.is_null() {
        let value = default_color(e);
        for (i, lane) in (0u32..).zip(value.iter()) {
            e.mem.set_f32(target + 4 * i, *lane);
        }
    } else {
        for i in 0..4u32 {
            let word = e.mem.u32(color.addr() + 4 * i);
            e.mem.set_u32(target + 4 * i, word);
        }
    }
}

fn color_or_default(e: &mut Engine, color: Ptr) -> [f32; 4] {
    if color.is_null() {
        default_color(e)
    } else {
        let mut value = [0.0f32; 4];
        for (i, lane) in (0u32..).zip(value.iter_mut()) {
            *lane = e.mem.f32(color.addr() + 4 * i);
        }
        value
    }
}

fn font_object(e: &mut Engine, number: i32) -> u32 {
    let fonts: u32 = e.global(FONT_MANAGER);
    e.mem.u32(
        fonts
            .wrapping_add((u32::from_ne_bytes(number.to_ne_bytes())).wrapping_mul(4))
            .wrapping_sub(4),
    )
}

fn sin_cos(angle: f32) -> (f32, f32) {
    let angle = f64::from(angle);
    (
        crate::native::to_float(angle.sin()),
        crate::native::to_float(angle.cos()),
    )
}

fn rotation_about_first_axis(angle: f32) -> [f32; 9] {
    let (sin, cos) = sin_cos(angle);
    [1.0, 0.0, 0.0, 0.0, cos, sin, 0.0, -sin, cos]
}

fn rotation_about_second_axis(angle: f32) -> [f32; 9] {
    let (sin, cos) = sin_cos(angle);
    [cos, 0.0, -sin, 0.0, 1.0, 0.0, sin, 0.0, cos]
}

fn put_matrix(e: &mut Engine, address: u32, matrix: &[f32; 9]) {
    for (i, lane) in (0u32..).zip(matrix.iter()) {
        e.mem.set_f32(address + 4 * i, *lane);
    }
}

fn rotate_into(e: &mut Engine, target: u32, chain: &[[f32; 9]]) {
    let mut blocks = Vec::new();
    let mut accumulated = 0u32;
    let mut right = Vec::new();
    for matrix in chain {
        let block = e.mem.alloc(36);
        put_matrix(e, block, matrix);
        blocks.push(block);
        right.push(block);
    }
    right.push(target);
    for (i, next) in (0u32..).zip(right.iter()) {
        if i == 0 {
            accumulated = *next;
            continue;
        }
        let output = e.mem.alloc(36);
        blocks.push(output);
        accumulated = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(accumulated),
                crate::word_as(output),
                crate::word_as(*next)
            )
        )
        .addr();
    }
    for i in 0..9u32 {
        let word = e.mem.u32(accumulated + 4 * i);
        e.mem.set_u32(target + 4 * i, word);
    }
    for block in blocks {
        e.mem.free(block);
    }
}

fn with_allocation_tag<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let tls = e.tls();
    let saved = e.mem.u32(tls + ALLOCATION_TAG_OFFSET);
    e.mem.set_u32(tls + ALLOCATION_TAG_OFFSET, ALLOCATION_TAG);
    let result = body(e);
    e.mem.set_u32(tls + ALLOCATION_TAG_OFFSET, saved);
    result
}

fn release_entry(e: &mut Engine, entry: Ptr<DebugTextData>) {
    let root = debug_text_root(e);
    let node = e.get(entry, DebugTextData::spNode);
    remove_from_root(e, root, node.addr());
    set_node(e, entry.addr() + DebugTextData::spNode.off, 0);
    e.set(entry, DebugTextData::iJustify, 0);
    e.set(entry, DebugTextData::fX, 0.0);
    e.set(entry, DebugTextData::fY, 0.0);
    string_set(e, entry.at(DebugTextData::pText).addr(), 0);
    let never = e.global(MINUS_ONE);
    e.set(entry, DebugTextData::fDie, never);
}

fn new_floating_text_node(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb4)
    );
    if block != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0051_cf00,
            crate::forms::inventory_updates::ni_node_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

fn remove_floating_text(e: &mut Engine, list: Ptr<NiTPointerList>, element: Ptr<DebugTextData>) {
    let removed = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1c40,
            crate::dispatch::templates::remove_text_item(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        )
    });
    if removed != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_19d0,
            crate::dispatch::debug_text::destroy_debug_entry(e, crate::word_as(removed))
        );
        free_block(e, removed);
    }
}

fn handle_text_update(e: &mut Engine, this: Ptr<DebugText>, print_data: Ptr<SPrintData>) {
    let index = e.get(print_data, SPrintData::iIndex);
    let entry = entry_at(this, u32::from_ne_bytes(index.to_ne_bytes()));
    let data = e.get(print_data, SPrintData::pTextData);
    if !e.get(entry, DebugTextData::spNode).is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1820,
            crate::dispatch::debug_text::lock_text(e)
        );
        release_entry(e, entry);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1840,
            crate::dispatch::debug_text::unlock_text(e)
        );
    }
    let mut same_text = false;
    if !e.get(entry, DebugTextData::spNode).is_null() {
        let shown = e.get(entry.at(DebugTextData::pText), BSStringT::pString);
        let wanted = e.get(data.at(DebugTextData::pText), BSStringT::pString);
        same_text = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6da0,
            crate::crt::string::strcmp(e, crate::word_as(shown), crate::word_as(wanted))
        ) == 0;
    }
    if !same_text {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1820,
            crate::dispatch::debug_text::lock_text(e)
        );
        let text = e.get(data.at(DebugTextData::pText), BSStringT::pString);
        let x = e.get(entry, DebugTextData::fX);
        let y = e.get(entry, DebugTextData::fY);
        let justify = e.get(entry, DebugTextData::iJustify);
        let node = typed_call!(
            FAMILY,
            0x00a0_fe20,
            create(e, this, text, x, y, justify, 0, Ptr::NULL)
        );
        set_node(e, entry.addr() + DebugTextData::spNode.off, node.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1840,
            crate::dispatch::debug_text::unlock_text(e)
        );
    }
}

fn handle_print(e: &mut Engine, this: Ptr<DebugText>, print_data: Ptr<SPrintData>) -> bool {
    with_allocation_tag(e, |e| {
        if debug_text_root(e) == 0 {
            return false;
        }
        let mut font = e.get(print_data, SPrintData::iFont);
        if font == 0 {
            font = e.global(FONT_SETTING_VALUE);
        }
        e.with_stack(8, |e, text| {
            let keep_going = handle_print_item(e, this, print_data, text.cast(), font);
            string_set(e, text.addr(), 0);
            keep_going
        })
    })
}

fn handle_print_item(
    e: &mut Engine,
    this: Ptr<DebugText>,
    print_data: Ptr<SPrintData>,
    text: Ptr<BSStringT>,
    font: i32,
) -> bool {
    let data = e.get(print_data, SPrintData::pTextData);
    let source = data.at(DebugTextData::pText);
    let mut is_empty = false;
    let mut have_same = false;
    if e.get(source, BSStringT::pString) == 0 || string_length(e, source) == 0 {
        is_empty = true;
        e.set(print_data, SPrintData::iLineNumber, 0);
    } else {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(text),
                crate::word_as(source)
            )
        );
        let font_object = font_object(e, font);
        e.with_stack(8, |e, sizes| {
            let mut width = 0x4b0i32;
            if e.mem.u8(WIDE_FLAG) != 0 {
                let scale: f64 = e.global(WRAP_WIDTH_SCALE);
                width = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(
                        e,
                        (x87_step(f64::from(width)) * scale).value()
                    );
                    registers f64::from(width) * scale
                )
                .i32();
            }
            e.mem.set_i32(sizes.addr(), width);
            e.mem.set_i32(sizes.addr() + 4, 0);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_60c0, crate::dispatch::text_layout::line_break_text(e, crate::word_as(font_object), crate::word_as(text), crate::word_as(sizes), crate::word_as(sizes.addr() + 4), 0, crate::word_as(10u32)); words font_object, text, sizes, sizes.addr() + 4, 0u32, 10u32);
        });
    }
    let first_line = e.get(print_data, SPrintData::iLineNumber);
    if first_line > 0 {
        let length = string_length(e, text);
        let mut lines = 0i32;
        let mut position = 0u32;
        while position < length && lines < first_line - 1 {
            if char_at(e, text, position) == b'\n' {
                lines += 1;
            }
            position += 1;
        }
        if position == length {
            return false;
        }
        let mut copied = 0u32;
        loop {
            let c = char_at(e, text, position);
            if c == b'\n' || c == 0 {
                break;
            }
            set_char_at(e, text, copied, c);
            copied += 1;
            position += 1;
        }
        set_char_at(e, text, copied, 0);
    }

    let wanted_x = e.get(data, DebugTextData::fX);
    let wanted_y = e.get(data, DebugTextData::fY);
    let wanted_justify = e.get(data, DebugTextData::iJustify);
    let mut slot = 0u32;
    while slot < ENTRY_COUNT {
        let entry = entry_at(this, slot);
        if e.get(entry, DebugTextData::fX) == wanted_x
            && e.get(entry, DebugTextData::fY) == wanted_y
            && e.get(entry, DebugTextData::iJustify) == wanted_justify
        {
            break;
        }
        slot += 1;
    }
    if slot == ENTRY_COUNT {
        slot = 0;
        while slot < ENTRY_COUNT && e.get(entry_at(this, slot), DebugTextData::iJustify) != 0 {
            slot += 1;
        }
        if slot == ENTRY_COUNT {
            e.call(REPORT_ERROR, &args![TOO_MANY_ITEMS_TEXT]);
            return false;
        }
    } else {
        let entry = entry_at(this, slot);
        if !is_empty {
            if !e.get(entry, DebugTextData::spNode).is_null() {
                let shown = entry.at(DebugTextData::pText);
                let text_pointer = e.get(text, BSStringT::pString);
                let equal = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_8a80,
                    crate::magic::effect_setting::str_cmp(
                        e,
                        crate::word_as(shown),
                        crate::word_as(text_pointer),
                        crate::word_as(1u32)
                    );
                    words shown, text_pointer, 1u32
                ) == 0;
                if equal {
                    let mut same_color = true;
                    for lane in 0..4u32 {
                        let new = e.mem.f32(data.at(DebugTextData::Color).addr() + 4 * lane);
                        let old = e.mem.f32(entry.at(DebugTextData::Color).addr() + 4 * lane);
                        if old != new {
                            same_color = false;
                            break;
                        }
                    }
                    if same_color {
                        have_same = true;
                    }
                }
            }
        } else {
            have_same = false;
        }
        if !have_same && !e.get(entry, DebugTextData::spNode).is_null() {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1820,
                crate::dispatch::debug_text::lock_text(e)
            );
            let root = debug_text_root(e);
            let node = e.get(entry, DebugTextData::spNode);
            remove_from_root(e, root, node.addr());
            set_node(e, entry.addr() + DebugTextData::spNode.off, 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1840,
                crate::dispatch::debug_text::unlock_text(e)
            );
        }
    }

    if !have_same {
        let entry = entry_at(this, slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1820,
            crate::dispatch::debug_text::lock_text(e)
        );
        if !is_empty {
            let text_pointer = e.get(text, BSStringT::pString);
            let x = e.get(data, DebugTextData::fX);
            let y = e.get(data, DebugTextData::fY);
            let justify = e.get(data, DebugTextData::iJustify);
            let color = data.at(DebugTextData::Color).cast();
            let node = typed_call!(
                FAMILY,
                0x00a0_fe20,
                create(e, this, text_pointer, x, y, justify, font, color)
            );
            set_node(e, entry.addr() + DebugTextData::spNode.off, node.addr());
        } else {
            set_node(e, entry.addr() + DebugTextData::spNode.off, 0);
        }
        let node = e.get(entry, DebugTextData::spNode);
        if node.is_null() {
            e.set(entry, DebugTextData::iJustify, 0);
            e.set(entry, DebugTextData::fX, 0.0);
            e.set(entry, DebugTextData::fY, 0.0);
            let never = e.global(MINUS_ONE);
            e.set(entry, DebugTextData::fDie, never);
        } else {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8470,
                crate::extra_data::object_templates::bs_string_t_set(
                    e,
                    crate::word_as(entry.at(DebugTextData::pText)),
                    crate::word_as(text)
                )
            );
            let text_pointer = e.get(text, BSStringT::pString);
            let handle = if text_pointer == 0 {
                e.global(EMPTY_FIXED_STRING)
            } else {
                e.call(FIXED_STRING_CREATE, &args![text_pointer]).u32()
            };
            e.with_stack(4, |e, slot_for_handle| {
                e.mem.set_u32(slot_for_handle.addr(), handle);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_b950,
                    crate::nimain::object_net::set_name(
                        e,
                        crate::word_as(node),
                        crate::word_as(slot_for_handle)
                    )
                );
            });
            if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
                e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
            }
            let x = e.get(data, DebugTextData::fX);
            let y = e.get(data, DebugTextData::fY);
            let justify = e.get(data, DebugTextData::iJustify);
            e.set(entry, DebugTextData::fX, x);
            e.set(entry, DebugTextData::fY, y);
            e.set(entry, DebugTextData::iJustify, justify);
            let die = e.get(print_data, SPrintData::fDie);
            e.set(entry, DebugTextData::fDie, die);
            for lane in 0..4u32 {
                let word = e.mem.u32(data.at(DebugTextData::Color).addr() + 4 * lane);
                e.mem
                    .set_u32(entry.at(DebugTextData::Color).addr() + 4 * lane, word);
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1840,
            crate::dispatch::debug_text::unlock_text(e)
        );
    }
    true
}

fn char_at(e: &mut Engine, string: Ptr<BSStringT>, index: u32) -> u8 {
    let base = e.get(string, BSStringT::pString);
    let at = if base != 0 { index } else { 0 };
    e.mem.u8(base.wrapping_add(at))
}

fn set_char_at(e: &mut Engine, string: Ptr<BSStringT>, index: u32, value: u8) {
    let base = e.get(string, BSStringT::pString);
    let at = if base != 0 { index } else { 0 };
    e.mem.set_u8(base.wrapping_add(at), value);
}

fn name_node(e: &mut Engine, node: u32) {
    let handle = e
        .call(FIXED_STRING_CREATE, &args![FLOATING_TEXT_NAME])
        .u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(slot))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81d0,
            crate::cell_refs::operations::fixed_string_release(e, crate::word_as(slot))
        );
    });
}

fn name_node_release_by_hand(e: &mut Engine, node: u32) {
    let handle = e
        .call(FIXED_STRING_CREATE, &args![FLOATING_TEXT_NAME])
        .u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(slot))
        );
    });
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

fn attach_alpha_property(e: &mut Engine, node: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1c)
    );
    let property = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_91c0,
            crate::cell_refs::operations::ni_alpha_property_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::sky::FAMILY,
        0x0063_3ba0,
        crate::sky::runs::set_flag_bits(
            e,
            crate::word_as(property),
            crate::word_as(1u32),
            crate::word_as(1u32)
        );
        words property, 1u32, 1u32
    );
    typed_call!(
        crate::sky::FAMILY,
        0x0063_3ba0,
        crate::sky::runs::set_flag_bits(
            e,
            crate::word_as(property),
            crate::word_as(0u32),
            crate::word_as(0x2000u32)
        );
        words property, 0u32, 0x2000u32
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(node),
            crate::word_as(property)
        )
    );
    property
}

#[allow(clippy::too_many_arguments)]
fn build_floating_text(
    e: &mut Engine,
    node: u32,
    text: u32,
    height: i32,
    die: f32,
    billboard: u32,
    extra: u32,
    reuse_extra: bool,
) -> bool {
    let anchor = e
        .mem
        .i32(extra + DebugTextExtraData::iOldCenter.off)
        .wrapping_add(height);
    e.with_stack(8 + 4, |e, locals| {
        let string = locals.addr();
        let width_slot = locals.addr() + 8;
        e.mem.set_u32(width_slot, 10000);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(e, crate::word_as(string), crate::word_as(text))
        );
        let fonts: u32 = e.global(FONT_MANAGER);
        let font_object = e.mem.u32(fonts.wrapping_add(4));
        let geometry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_2460, crate::dispatch::text_layout::make_string(e, crate::word_as(font_object), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(string), crate::word_as(width_slot), 2, crate::word_as(FLOATING_TEXT_COLOR), crate::word_as(0u32), crate::word_as(1u32)); words font_object, 0.0f32, 0.0f32, 0.0f32, string, width_slot, 2u32, FLOATING_TEXT_COLOR, 0u32, 1u32);
        if geometry == 0 {
            string_set(e, string, 0);
            return false;
        }
        attach_child(e, billboard, geometry);
        string_set(e, extra + DebugTextExtraData::xString.off, text);
        let first = rotation_about_first_axis(e.global(ANGLE_FIRST));
        rotate_into(e, geometry + 0x34, &[first]);
        e.mem.set_f32(billboard + 0x58, 0.0);
        e.mem.set_f32(billboard + 0x5c, 0.0);
        e.mem
            .set_f32(billboard + 0x60, crate::native::to_float(f64::from(anchor)));
        let second = rotation_about_first_axis(e.global(ANGLE_SECOND));
        let third = rotation_about_second_axis(e.global(ANGLE_THIRD));
        rotate_into(e, billboard + 0x34, &[second, third]);
        let half: f32 = e.global(HALF);
        let scale = crate::native::to_float(typed_call!(
            crate::crt::FAMILY,
            0x00ec_6cde,
            crate::crt::math::fabs(e, f64::from(half))
        ));
        e.mem.set_f32(billboard + 0x64, scale);

        e.mem
            .set_u32(extra + DebugTextExtraData::pBillboard.off, billboard);
        attach_alpha_property(e, billboard);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(geometry), crate::word_as(0u32), crate::word_as(0u32)); words geometry, 0u32, 0u32);
        if !reuse_extra {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_bca0,
                crate::nimain::object_net::add_extra_data_unnamed(
                    e,
                    crate::word_as(node),
                    crate::word_as(extra)
                )
            );
        }
        attach_child(e, node, billboard);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(billboard))
        );
        e.with_stack(12, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                );
                words update_data, 0.0f32, 0u32, 0u32
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(
                    e,
                    crate::word_as(billboard),
                    crate::word_as(update_data)
                )
            );
        });
        let block = allocate_block(e, 0x2c);
        let element = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1880,
                crate::dispatch::debug_text::init_debug_entry(e, crate::word_as(block))
            )
            .cast::<DebugTextData>()
        } else {
            Ptr::NULL
        };
        e.set(
            element,
            DebugTextData::fX,
            crate::native::to_float(f64::from(anchor)),
        );
        e.set(
            element,
            DebugTextData::fY,
            crate::native::to_float(f64::from(anchor)),
        );
        e.set(element, DebugTextData::fDie, x87_quiet(die));
        string_set(e, element.at(DebugTextData::pText).addr(), text);
        set_node(e, element.addr() + DebugTextData::spNode.off, billboard);
        let this = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_d9e0,
            crate::dispatch::debug_text::instance(
                e,
                crate::word_as(1u32)
            );
            words 1u32
        )
        .cast::<DebugText>();
        let list = this.at(DebugText::xFloatingTextList);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), element.addr());
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1c00,
                crate::dispatch::templates::append_text_item(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        });
        string_set(e, string, 0);
        true
    })
}

// Typed from 00a0df80
pub fn tick(e: &mut Engine) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) {
        return;
    }
    let this = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(
            e,
            crate::word_as(1u32)
        );
        words 1u32
    )
    .cast::<DebugText>();
    let zero: f64 = e.global(ZERO_DOUBLE);
    for index in 0..ENTRY_COUNT {
        let entry = entry_at(this, index);
        if f64::from(e.get(entry, DebugTextData::fDie)) > zero {
            let frame: f32 = e.global(FRAME_TIME);
            let left = crate::native::to_float(
                f64::from(e.get(entry, DebugTextData::fDie)) - f64::from(frame),
            );
            e.set(entry, DebugTextData::fDie, left);

            if (f64::from(left)) <= zero && !e.get(entry, DebugTextData::spNode).is_null() {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1820,
                    crate::dispatch::debug_text::lock_text(e)
                );
                release_entry(e, entry);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1840,
                    crate::dispatch::debug_text::unlock_text(e)
                );
            }
        }
    }
    let list = this.at(DebugText::xFloatingTextList);
    let mut cursor = e.get(list, NiTPointerList::m_pkHead);
    while cursor != 0 {
        let element_slot = cursor + 8;
        cursor = e.mem.u32(cursor);
        let element = Ptr::<DebugTextData>::new(e.mem.u32(element_slot));
        let node = e.get(element, DebugTextData::spNode);
        if e.mem.u32(node.addr() + 4) < 2 {
            remove_floating_text(e, list, element);
        } else if f64::from(e.get(element, DebugTextData::fDie)) > zero {
            let frame: f32 = e.global(FRAME_TIME);
            let left = crate::native::to_float(
                f64::from(e.get(element, DebugTextData::fDie)) - f64::from(frame),
            );
            e.set(element, DebugTextData::fDie, left);
            if (f64::from(left)) < zero {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1820,
                    crate::dispatch::debug_text::lock_text(e)
                );
                let parent = e.mem.u32(node.addr() + 0x18);
                remove_from_root(e, parent, node.addr());
                set_node(e, element.addr() + DebugTextData::spNode.off, 0);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1840,
                    crate::dispatch::debug_text::unlock_text(e)
                );
                remove_floating_text(e, list, element);
            }
        }
    }
}

// Typed from 00a0e2a0
pub fn reset(e: &mut Engine, this: Ptr<DebugText>) {
    let font_number: i32 = e.global(FONT_SETTING_VALUE);
    let font = font_object(e, font_number);
    let metrics = e.mem.u32(font + 0x38);
    let line_height = if metrics != 0 {
        e.mem.f32(metrics)
    } else {
        0.0
    };
    let bias: f64 = e.global(LINE_HEIGHT_BIAS);
    let font_height = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            (x87_step(f64::from(line_height)) + bias).value()
        );
        registers f64::from(line_height) + bias
    )
    .i32();
    e.set(this, DebugText::iFontHeight, font_height);
    for column in 0..3 {
        let rows: i32 = if (typed_call!(
            crate::interface::FAMILY,
            0x0070_3150,
            crate::interface::interface_cpp::interface_get_full_help(e)
        ) != 0)
        {
            4
        } else {
            1
        };
        let margin: i32 = e.global(LINE_HEIGHT_SETTING_VALUE);
        e.mem.set_i32(
            height_address(this, column),
            rows.wrapping_mul(font_height).wrapping_add(margin),
        );
    }
    let left: i32 = e.global(LEFT_MARGIN_SETTING_VALUE);
    let right = 0x500i32.wrapping_sub(left);
    e.mem.set_i32(x_location_address(this, 1), right);
    e.mem.set_i32(x_location_address(this, 0), left);
    let middle = (right.wrapping_sub(left) >> 1).wrapping_add(left);
    e.mem.set_i32(x_location_address(this, 2), middle);
}

// Typed from 00a0e770
pub fn drain(e: &mut Engine, this: Ptr<DebugText>) {
    let queue = this.at(DebugText::xPrintData);
    let mut index = 0u32;
    while index < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * index));
        match e.get(print_data, SPrintData::eType) {
            0 => handle_text_update(e, this, print_data),
            1 if !handle_print(e, this, print_data) => return,
            _ => {}
        }
        index += 1;
    }
    let mut index = 0u32;
    while index < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * index));
        let data = e.get(print_data, SPrintData::pTextData);
        if !data.is_null() {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_19d0,
                crate::dispatch::debug_text::destroy_debug_entry(e, crate::word_as(data))
            );
            free_block(e, data.addr());
        }
        free_block(e, print_data.addr());
        index += 1;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_bfa0,
        crate::dispatch::menu_arrays::clear_icons(
            e,
            crate::word_as(queue.addr()),
            crate::word_as(1u32)
        );
        words queue.addr(), 1u32
    );
}

// Typed from 00a0f730
pub fn queue_update(e: &mut Engine, this: Ptr<DebugText>, text: u32, index: i32) -> i32 {
    let queue = this.at(DebugText::xPrintData);
    let mut found = false;
    let mut position = 0u32;
    while !found && position < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * position));
        if e.get(print_data, SPrintData::iIndex) == index {
            let data = e.get(print_data, SPrintData::pTextData);
            string_set(e, data.at(DebugTextData::pText).addr(), text);
            e.set(print_data, SPrintData::eType, 0);
            found = true;
        }
        position += 1;
    }
    if !found {
        let block = allocate_block(e, 0x2c);
        let data = if block == 0 {
            Ptr::NULL
        } else {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1880,
                crate::dispatch::debug_text::init_debug_entry(e, crate::word_as(block))
            )
            .cast::<DebugTextData>()
        };
        string_set(e, data.at(DebugTextData::pText).addr(), text);
        let print_block = allocate_block(e, 0x18);
        let print_data = Ptr::<SPrintData>::new(print_block);
        e.set(print_data, SPrintData::iIndex, index);
        e.set(print_data, SPrintData::pTextData, data);
        e.set(print_data, SPrintData::eType, 0);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), print_block);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1d20,
                crate::dispatch::menu_arrays::append_pointer(
                    e,
                    crate::word_as(queue),
                    crate::word_as(slot)
                )
            );
        });
    }
    index
}

// Typed from 00a0f8b0
#[allow(clippy::too_many_arguments)]
pub fn print(
    e: &mut Engine,
    this: Ptr<DebugText>,
    text: u32,
    x: f32,
    y: f32,
    justify: i32,
    line_number: i32,
    die: f32,
    font: i32,
    color: Ptr,
) -> u32 {
    let queue = this.at(DebugText::xPrintData);
    let mut found = false;
    let mut position = 0u32;
    while !found && position < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * position));
        let data = e.get(print_data, SPrintData::pTextData);
        if x == e.get(data, DebugTextData::fX)
            && y == e.get(data, DebugTextData::fY)
            && e.get(data, DebugTextData::iJustify) == justify
        {
            string_set(e, data.at(DebugTextData::pText).addr(), text);
            e.set(print_data, SPrintData::eType, 1);
            e.set(print_data, SPrintData::iLineNumber, line_number);
            e.set(print_data, SPrintData::fDie, x87_quiet(die));
            e.set(print_data, SPrintData::iFont, font);
            store_color(e, data, color);
            found = true;
        }
        position += 1;
    }
    if !found {
        let block = allocate_block(e, 0x2c);
        let data = if block == 0 {
            Ptr::NULL
        } else {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1880,
                crate::dispatch::debug_text::init_debug_entry(e, crate::word_as(block))
            )
            .cast::<DebugTextData>()
        };
        string_set(e, data.at(DebugTextData::pText).addr(), text);
        e.set(data, DebugTextData::fX, x87_quiet(x));
        e.set(data, DebugTextData::fY, x87_quiet(y));
        e.set(data, DebugTextData::iJustify, justify);
        store_color(e, data, color);
        let print_block = allocate_block(e, 0x18);
        let print_data = Ptr::<SPrintData>::new(print_block);
        e.set(print_data, SPrintData::pTextData, data);
        e.set(print_data, SPrintData::eType, 1);
        e.set(print_data, SPrintData::iLineNumber, line_number);
        e.set(print_data, SPrintData::fDie, x87_quiet(die));
        e.set(print_data, SPrintData::iFont, font);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), print_block);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1d20,
                crate::dispatch::menu_arrays::append_pointer(
                    e,
                    crate::word_as(queue),
                    crate::word_as(slot)
                )
            );
        });
    }
    0
}

// Typed from 00a0fe20
#[allow(clippy::too_many_arguments)]
pub fn create(
    e: &mut Engine,
    _this: Ptr<DebugText>,
    text: u32,
    x: f32,
    y: f32,
    justify: i32,
    font: i32,
    color: Ptr,
) -> Ptr {
    with_allocation_tag(e, |e| {
        if e.mem.i8(text) == 0 {
            return Ptr::NULL;
        }
        if !typed_call!(
            crate::interface::FAMILY,
            0x0070_3d50,
            crate::interface::interface_cpp::interface_is_console_visible(e)
        ) && !typed_call!(
            crate::interface::FAMILY,
            0x0070_2fc0,
            crate::interface::interface_cpp::interface_is_debug_text_visible(e)
        ) {
            return Ptr::NULL;
        }
        let mut scale = 1.0f32;
        if e.mem.u8(WIDE_FLAG) != 0 {
            scale = e.global(WIDE_SCALE);
        }
        let half_width: f64 = e.global(SCREEN_HALF_WIDTH);
        let offset = x87_sub(f64::from(x), half_width);
        let x = f32::from_bits(x87_store32(x87_mul(offset, f64::from(scale))));
        let screen = typed_call!(
            crate::interface::FAMILY,
            0x0070_6df0,
            crate::interface::interface_cpp_p2::interface_get_screen_height(e)
        );
        let up = x87_sub(f64::from(screen), f64::from(y));
        let half = typed_call!(
            crate::interface::FAMILY,
            0x0070_6df0,
            crate::interface::interface_cpp_p2::interface_get_screen_height(e)
        );
        let divisor: f64 = e.global(TWO_DOUBLE);
        let y = f32::from_bits(x87_store32(x87_sub(up, x87_div(f64::from(half), divisor))));
        let alignment = match justify {
            3 => 4u32,
            2 => 2u32,
            _ => 1u32,
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xac)
        );
        let node = if block != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), 0)
            )
            .addr()
        } else {
            0
        };
        let color = color_or_default(e, color);
        let font = if font == 0 {
            e.global(FONT_SETTING_VALUE)
        } else {
            font
        };
        let font_object = font_object(e, font);
        e.with_stack(8 + 4 + 16, |e, locals| {
            let string = locals.addr();
            let size_slot = locals.addr() + 8;
            let color_block = locals.addr() + 12;
            typed_call!(
                crate::magic::FAMILY,
                0x0040_c0e0,
                crate::magic::lifecycle::construct(e, crate::word_as(string), crate::word_as(text))
            );
            for (i, lane) in (0u32..).zip(color.iter()) {
                e.mem.set_f32(color_block + 4 * i, *lane);
            }
            let geometry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_2460, crate::dispatch::text_layout::make_string(e, crate::word_as(font_object), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(string), crate::word_as(size_slot), crate::word_as(alignment), crate::word_as(color_block), crate::word_as(1u32), crate::word_as(1u32)); words font_object, 0.0f32, 0.0f32, 0.0f32, string, size_slot, alignment, color_block, 1u32, 1u32);
            for lane in 0..3u32 {
                e.mem.set_f32(geometry + 0x58 + 4 * lane, 0.0);
            }
            attach_child(e, node, geometry);
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(3u32)
                )
            );
            if property != 0 {
                for lane in 0..4u32 {
                    let word = e.mem.u32(color_block + 4 * lane);
                    e.mem.set_u32(property + 0x68 + 4 * lane, word);
                }
            }
            let flags = e.mem.u32(node + 0x30);
            e.mem.set_u32(node + 0x30, flags & !1);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1820,
                crate::dispatch::debug_text::lock_text(e)
            );
            if debug_text_root(e) != 0 {
                let root = debug_text_root(e);
                attach_child(e, root, node);
            }
            let depth: f32 = e.global(TEXT_DEPTH);
            e.mem.set_f32(node + 0x58, x);
            e.mem.set_f32(node + 0x5c, depth);
            e.mem.set_f32(node + 0x60, y);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(node))
            );
            e.with_stack(12, |e, update_data| {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(
                        e,
                        crate::word_as(node),
                        crate::word_as(update_data)
                    )
                );
            });
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_1840,
                crate::dispatch::debug_text::unlock_text(e)
            );
            string_set(e, string, 0);
            Ptr::new(node)
        })
    })
}

// Typed from 00a103e0
pub fn copy_at(
    e: &mut Engine,
    this: Ptr<DebugText>,
    out: u32,
    x: f32,
    y: f32,
    justify: i32,
) -> bool {
    let mut found = false;
    e.mem.set_u8(out, 0);
    let queue = this.at(DebugText::xPrintData);
    let mut position = 0u32;
    while !found && position < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * position));
        let data = e.get(print_data, SPrintData::pTextData);
        if x == e.get(data, DebugTextData::fX)
            && y == e.get(data, DebugTextData::fY)
            && e.get(data, DebugTextData::iJustify) == justify
        {
            if out != 0 {
                let text = data.at(DebugTextData::pText);
                if string_length(e, text) != 0 {
                    let source = e.get(text, BSStringT::pString);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_c7b0,
                        crate::crt::text::strncpy(
                            e,
                            crate::word_as(out),
                            crate::word_as(source),
                            0x7fe
                        )
                    );
                }
            }
            found = true;
        }
        position += 1;
    }
    let mut slot = 0u32;
    while !found && slot < ENTRY_COUNT {
        let entry = entry_at(this, slot);
        if x == e.get(entry, DebugTextData::fX)
            && y == e.get(entry, DebugTextData::fY)
            && e.get(entry, DebugTextData::iJustify) == justify
        {
            if out != 0 {
                let text = entry.at(DebugTextData::pText);
                if string_length(e, text) != 0 {
                    let source = e.get(text, BSStringT::pString);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_c7b0,
                        crate::crt::text::strncpy(
                            e,
                            crate::word_as(out),
                            crate::word_as(source),
                            0x7fe
                        )
                    );
                }
            }
            found = true;
        }
        slot += 1;
    }
    found
}

// Typed from 00a10630
pub fn text_at(e: &mut Engine, this: Ptr<DebugText>, x: f32, y: f32, justify: i32) -> u32 {
    let queue = this.at(DebugText::xPrintData);
    let mut position = 0u32;
    while position < e.get(queue, BSSimpleArray::iSize) {
        let buffer = e.get(queue, BSSimpleArray::pBuffer);
        let print_data = Ptr::<SPrintData>::new(e.mem.u32(buffer + 4 * position));
        let data = e.get(print_data, SPrintData::pTextData);
        if x == e.get(data, DebugTextData::fX)
            && y == e.get(data, DebugTextData::fY)
            && e.get(data, DebugTextData::iJustify) == justify
        {
            return e.get(data.at(DebugTextData::pText), BSStringT::pString);
        }
        position += 1;
    }
    let mut slot = 0u32;
    while slot < ENTRY_COUNT {
        let entry = entry_at(this, slot);
        if x == e.get(entry, DebugTextData::fX)
            && y == e.get(entry, DebugTextData::fY)
            && e.get(entry, DebugTextData::iJustify) == justify
        {
            return e.get(entry.at(DebugTextData::pText), BSStringT::pString);
        }
        slot += 1;
    }
    0
}

// Typed from 00a10770
#[allow(clippy::too_many_arguments)]
pub fn create_floating(
    e: &mut Engine,
    text: u32,
    x: f32,
    y: f32,
    height: f32,
    font: u32,
    alignment: u32,
    color: u32,
    flag: u8,
) -> Ptr {
    let node = new_floating_text_node(e);
    name_node(e, node);
    e.with_stack(8 + 4, |e, locals| {
        let string = locals.addr();
        let width_slot = locals.addr() + 8;
        e.mem.set_u32(width_slot, 10000);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(e, crate::word_as(string), crate::word_as(text))
        );
        let fonts: u32 = e.global(FONT_MANAGER);
        let font_object = e.mem.u32(fonts.wrapping_add(font.wrapping_mul(4)));
        let geometry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_2460, crate::dispatch::text_layout::make_string(e, crate::word_as(font_object), crate::word_as(x), crate::word_as(y), crate::word_as(0.0f32), crate::word_as(string), crate::word_as(width_slot), crate::word_as(alignment), crate::word_as(color), crate::word_as(0u32), crate::word_as(u32::from(flag))); words font_object, x, y, 0.0f32, string, width_slot, alignment, color, 0u32, u32::from(flag));
        if geometry == 0 {
            string_set(e, string, 0);
            return Ptr::NULL;
        }
        attach_child(e, node, geometry);
        let first = rotation_about_first_axis(e.global(ANGLE_FIRST));
        rotate_into(e, geometry + 0x34, &[first]);
        for lane in 0..3u32 {
            e.mem.set_f32(node + 0x58 + 4 * lane, 0.0);
        }
        let second = rotation_about_first_axis(e.global(ANGLE_SECOND));
        let third = rotation_about_second_axis(e.global(ANGLE_THIRD));
        rotate_into(e, node + 0x34, &[second, third]);
        let scale = crate::native::to_float(typed_call!(
            crate::crt::FAMILY,
            0x00ec_6cde,
            crate::crt::math::fabs(e, f64::from(height))
        ));
        e.mem.set_f32(node + 0x64, scale);
        attach_alpha_property(e, node);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        e.with_stack(12, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                );
                words update_data, 0.0f32, 0u32, 0u32
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
        string_set(e, string, 0);
        Ptr::new(node)
    })
}

// Typed from 00a10c00
pub fn update_floating(e: &mut Engine, node: Ptr, text: u32, height: i32, die: f32) -> bool {
    if node.is_null() {
        return false;
    }
    let bound = e.mem.u32(node.addr() + 0x20);
    let bound = if bound != 0 { bound } else { DEFAULT_BOUND };
    let center = e.mem.f32(bound + 8);
    let old_center = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            f64::from(center)
        );
        registers f64::from(center)
    )
    .i32();

    e.with_stack(4, |e, old_center_slot| {
        e.mem.set_i32(old_center_slot.addr(), old_center);
        let found: Ptr = typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_1740,
            crate::dispatch::debug_text::text_at_height(
                e,
                crate::word_as(node),
                0,
                crate::word_as(height),
                crate::word_as(old_center_slot)
            )
        )
        .cast();
        let billboard;
        let extra;
        let mut reuse_extra = false;
        if found.is_null() {
            billboard = new_floating_text_node(e);
            name_node_release_by_hand(e, billboard);
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x20)
            );
            let old_center = e.mem.i32(old_center_slot.addr());
            extra = if block != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1a80,
                    crate::dispatch::debug_text::init_text_extra(
                        e,
                        crate::word_as(block),
                        crate::word_as(billboard),
                        crate::word_as(text),
                        crate::word_as(height),
                        crate::word_as(old_center)
                    )
                )
                .addr()
            } else {
                0
            };
        } else {
            let this = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_d9e0,
                crate::dispatch::debug_text::instance(
                    e,
                    crate::word_as(1u32)
                );
                words 1u32
            )
            .cast::<DebugText>();
            let list = this.at(DebugText::xFloatingTextList);
            let wanted = e.mem.u32(found.addr() + DebugTextExtraData::pBillboard.off);
            let mut cursor = e.get(list, NiTPointerList::m_pkHead);
            while cursor != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_d9e0,
                    crate::dispatch::debug_text::instance(
                        e,
                        crate::word_as(1u32)
                    );
                    words 1u32
                );
                let element = e.mem.u32(cursor + 8);
                cursor = e.mem.u32(cursor);
                if e.mem.u32(element + DebugTextData::spNode.off) == wanted {
                    e.mem
                        .set_f32(element + DebugTextData::fDie.off, x87_quiet(die));
                    return true;
                }
            }

            e.vcall(node.addr(), 0xe8, &args![wanted]);
            billboard = new_floating_text_node(e);
            name_node_release_by_hand(e, billboard);
            reuse_extra = true;
            extra = found.addr();
        }
        build_floating_text(
            e,
            node.addr(),
            text,
            height,
            die,
            billboard,
            extra,
            reuse_extra,
        )
    })
}
