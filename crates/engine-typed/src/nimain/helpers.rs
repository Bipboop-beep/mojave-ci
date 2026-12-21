//! Shared helpers for the `nimain` family: reference counting, pooled string handles,
//! Gamebryo allocators, viewer-string appends and 4-byte binary stream transfers.

use super::layout::{NiTListItem, NiTPointerList};
use super::particle_meshes_data::release;
use super::particles_data::append_viewer_string;
use super::persistent_src_texture_renderer_data::stream_transfer;
use super::viewer_strings;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Import slots for reference counting and critical sections (`stdcall`, one word).
pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
pub(super) const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
pub(super) const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
pub(super) const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
pub(super) const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// Global `NiRefObject::ms_uiObjects` count and `NiRefObject` vtable.
pub(crate) const REF_OBJECT_COUNT: u32 = 0x011f_4400;
pub(crate) const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
/// The handle of the empty `NiFixedString` (not reference-counted).
pub(super) const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

/// `NiSprintf` and `NiTArray::SetSize`.
pub(crate) const NI_SPRINTF: u32 = 0x00a3_05b0;
pub(super) const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

/// Low 8 bits of a 32-bit guest word without a narrowing cast.
#[inline]
pub(crate) fn low_u8(word: u32) -> u8 {
    word.to_le_bytes()[0]
}

/// Low 16 bits of a 32-bit guest word without a narrowing cast.
#[inline]
pub(crate) fn low_u16(word: u32) -> u16 {
    let [b0, b1, _, _] = word.to_le_bytes();
    u16::from_le_bytes([b0, b1])
}

/// Shared `NiTListItem` node pool (`011c5f80` lock, `011c5f84` count, `011c5f58` free list).
pub(super) const POOL_LOCK: u32 = 0x011c_5f80;
pub(super) const POOL_LOCK_COUNT: u32 = 0x011c_5f84;
pub(super) const POOL_FREE_LIST: u32 = 0x011c_5f58;

/// `InterlockedIncrement` of a counted object's reference count at +4.
pub(crate) fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// The handle of the empty `NiFixedString`.
pub(crate) fn empty_fixed_string(e: &Engine) -> u32 {
    e.global::<u32>(EMPTY_FIXED_STRING)
}

/// Increments a pooled `NiFixedString` handle's count (8 bytes before the characters) unless empty.
pub(crate) fn name_add_ref(e: &mut Engine, handle: u32) {
    if handle != empty_fixed_string(e) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Decrements a pooled `NiFixedString` handle's count (8 bytes before the characters) unless empty.
pub(crate) fn name_release(e: &mut Engine, handle: u32) {
    if handle != empty_fixed_string(e) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Releases the non-null object at `object` (`InterlockedDecrement` at +4, `DeleteThis` at zero).
pub(crate) fn release_ref(e: &mut Engine, object: u32) {
    release(e, object);
}

/// Assigns `new` into the ref-counted `NiPointer` slot at `slot`: releases the old object
/// (calling its vtable `+4` at zero), stores `new`, and increments `new` when non-null.
pub(crate) fn assign_ref_counted(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 {
        release_ref(e, old);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        add_ref(e, new);
    }
}

/// Releases the ref-counted object in `slot` (if non-null) and clears `slot` to 0.
pub(crate) fn release_and_clear(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        release_ref(e, object);
        e.mem.set_u32(slot, 0);
    }
}

/// Assigns pooled `NiFixedString` handle `new` into `slot`, updating ref counts unless equal.
pub(crate) fn assign_fixed_string(e: &mut Engine, slot: u32, new: u32) {
    if e.mem.u32(slot) != new {
        name_add_ref(e, new);
        let old = e.mem.u32(slot);
        name_release(e, old);
        e.mem.set_u32(slot, new);
    }
}

/// Enters a Gamebryo spin lock (`0040fbf0` with spin limit 0).
pub(super) fn enter_spin_lock(e: &mut Engine, lock: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(lock), 0)
    );
}

/// Leaves a Gamebryo spin lock: decrements its recursion count and clears the owner at zero.
pub(super) fn leave_spin_lock(e: &mut Engine, lock: u32, count_addr: u32) {
    let count = e.mem.u32(count_addr).wrapping_sub(1);
    e.mem.set_u32(count_addr, count);
    if count == 0 {
        e.mem.set_u32_release(lock, 0);
    }
}

/// Allocates `bytes` through the Ni allocator (`00aa1070`).
pub(crate) fn ni_alloc(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, bytes)
    )
    .addr()
}

/// Frees `block` through the Ni allocator (`00aa10f0`).
pub(crate) fn ni_free(e: &mut Engine, block: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(block))
    );
}

/// Allocates `bytes` through `operator new` (`00aa13e0`).
pub(crate) fn ni_new(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, bytes)
    )
}

/// Frees `block` of `size` bytes through sized `operator delete` (`00aa1460`).
pub(crate) fn ni_sized_delete(e: &mut Engine, block: u32, size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1460,
        crate::crt::ni_file::free_sized(e, block, size)
    );
}

/// Appends one viewer-string pointer `text` to the `NiTArray<char *>` at `strings`.
pub(crate) fn append_viewer_text(e: &mut Engine, strings: Ptr, text: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot.addr());
    });
}

/// Formats a class heading via `NiGetViewerString(const char*)` (`00a7d330`).
pub(crate) fn viewer_class_name(e: &mut Engine, name: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d330,
        viewer_strings::class_name(e, name)
    )
    .addr()
}

/// Formats a boolean field via `NiGetViewerString(const char*, bool)` (`00a7d370`).
pub(crate) fn viewer_bool(e: &mut Engine, label: u32, value: bool) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d370,
        viewer_strings::bool_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats a raw guest boolean byte via `NiGetViewerString(const char*, bool)` (`00a7d370`),
/// preserving the raw zero-extended byte word when dispatched by address.
pub(crate) fn viewer_bool_raw(e: &mut Engine, label: u32, raw_byte: u8) -> u32 {
    let raw = u32::from(raw_byte);
    typed_call!(
        super::FAMILY,
        0x00a7_d370,
        viewer_strings::bool_value(e, Ptr::new(label), crate::word_as(raw));
        words label, raw
    )
    .addr()
}

/// Formats an unsigned byte field via `NiGetViewerString(const char*, unsigned char)` (`00a7d410`).
pub(super) fn viewer_u8(e: &mut Engine, label: u32, value: u8) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d410,
        viewer_strings::u8_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats the low byte of `word` via `NiGetViewerString(const char*, unsigned char)` (`00a7d410`).
pub(super) fn viewer_u8_word(e: &mut Engine, label: u32, word: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d410,
        viewer_strings::u8_value(e, Ptr::new(label), crate::word_as(word));
        words label, word
    )
    .addr()
}

/// Formats an unsigned short field via `NiGetViewerString(const char*, unsigned short)` (`00a7d490`).
pub(crate) fn viewer_u16(e: &mut Engine, label: u32, value: u16) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d490,
        viewer_strings::u16_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats a signed short field via `NiGetViewerString(const char*, short)` (`00a7d450`).
pub(crate) fn viewer_i16(e: &mut Engine, label: u32, value: i16) -> u32 {
    let raw = u32::from(u16::from_ne_bytes(value.to_ne_bytes()));
    typed_call!(
        super::FAMILY,
        0x00a7_d450,
        viewer_strings::i16_value(e, Ptr::new(label), crate::word_as(raw));
        words label, raw
    )
    .addr()
}

/// Formats the low 16 bits of `word` via `NiGetViewerString(const char*, unsigned short)` (`00a7d490`).
pub(super) fn viewer_u16_word(e: &mut Engine, label: u32, word: u32) -> u32 {
    viewer_u16(e, label, low_u16(word))
}

/// Formats a signed 32-bit integer via `NiGetViewerString(const char*, int)` (`00a7d4d0`).
pub(super) fn viewer_i32(e: &mut Engine, label: u32, value: i32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d4d0,
        viewer_strings::i32_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats a raw 32-bit word as signed `int` via `NiGetViewerString(const char*, int)` (`00a7d4d0`).
pub(crate) fn viewer_i32_word(e: &mut Engine, label: u32, word: u32) -> u32 {
    viewer_i32(e, label, i32::from_ne_bytes(word.to_ne_bytes()))
}

/// Formats an unsigned 32-bit integer via `NiGetViewerString(const char*, unsigned int)` (`00a7d510`).
pub(crate) fn viewer_u32(e: &mut Engine, label: u32, value: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d510,
        viewer_strings::u32_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats a float field via `NiGetViewerString(const char*, float)` (`00a7d550`).
pub(crate) fn viewer_f32(e: &mut Engine, label: u32, value: f32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d550,
        viewer_strings::f32_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats raw float bits via `NiGetViewerString(const char*, float)` (`00a7d550`).
pub(crate) fn viewer_f32_bits(e: &mut Engine, label: u32, bits: u32) -> u32 {
    viewer_f32(e, label, f32::from_bits(bits))
}

/// Formats a pointer field via `NiGetViewerString(const char*, void*)` (`00a7d5a0`).
pub(crate) fn viewer_ptr(e: &mut Engine, label: u32, value: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d5a0,
        viewer_strings::ptr_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Formats a string field via `NiGetViewerString(const char*, const char*)` (`00a7d5e0`).
pub(crate) fn viewer_str(e: &mut Engine, label: u32, value: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a7_d5e0,
        viewer_strings::str_value(e, Ptr::new(label), value)
    )
    .addr()
}

/// Appends the class name stored at `rtti_name_addr` to `strings` via `NiGetViewerString`.
pub(super) fn append_viewer_class_name(e: &mut Engine, rtti_name_addr: u32, strings: Ptr) {
    let class_name = e.global::<u32>(rtti_name_addr);
    let text = viewer_class_name(e, Ptr::new(class_name));
    append_viewer_text(e, strings, text);
}

/// Writes `text` into the reused stack word `slot` and appends it to `strings`.
pub(crate) fn append_slot_viewer_text(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    e.mem.set_u32(slot, text);
    append_viewer_string(e, strings, slot);
}

/// Writes a byte flag into the low byte of the reused stack word `slot` (preserving upper bytes),
/// formats with `NiGetViewerString(label, bool)` and appends to `strings`.
pub(crate) fn append_slot_bool_viewer(
    e: &mut Engine,
    strings: Ptr,
    slot: u32,
    label: u32,
    value: u8,
) {
    e.mem.set_u8(slot, value);
    let word = e.mem.u32(slot);
    let text = typed_call!(
        super::FAMILY,
        0x00a7_d370,
        viewer_strings::bool_value(e, Ptr::new(label), crate::word_as(word));
        words label, word
    )
    .addr();
    append_slot_viewer_text(e, strings, slot, text);
}

/// Appends `text` to `strings` with `NiTArray<char *>::SetAt` inlined, growing when full.
pub(crate) fn store_viewer_string_inline(e: &mut Engine, strings: u32, text: u32) {
    let index = e.mem.u16(strings + 0xa);
    if index >= e.mem.u16(strings + 8) {
        let grow = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(grow.wrapping_add(u32::from(index)))
            )
        );
    }
    let element = |e: &Engine| {
        e.mem
            .u32(strings + 4)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    let bump = |e: &mut Engine, delta: u16| {
        let used = e.mem.u16(strings + 0xc).wrapping_add(delta);
        e.mem.set_u16(strings + 0xc, used);
    };
    if index >= e.mem.u16(strings + 0xa) {
        e.mem.set_u16(strings + 0xa, index.wrapping_add(1));
        if text != 0 {
            bump(e, 1);
        }
    } else if text != 0 {
        if e.mem.u32(element(e)) == 0 {
            bump(e, 1);
        }
    } else if e.mem.u32(element(e)) != 0 {
        bump(e, 0xffff);
    }
    let at = element(e);
    e.mem.set_u32(at, text);
}

/// Allocates `strlen(name) + extra_bytes` bytes and formats `format` with `name` via `NiSprintf`.
pub(crate) fn format_viewer_string(
    e: &mut Engine,
    name: Ptr,
    extra_bytes: u32,
    format: Option<u32>,
) -> Ptr {
    let size = u32::try_from(e.mem.cstr(name.addr()).len())
        .unwrap_or(u32::MAX)
        .wrapping_add(extra_bytes);
    let text = ni_alloc(e, size);
    if let Some(format) = format {
        e.call(NI_SPRINTF, &args![text, size, format, name]);
    }
    Ptr::new(text)
}

/// Allocates `strlen(name) + 0x16` bytes and formats `format` with `name` via `NiSprintf`.
pub(super) fn enum_viewer_string(e: &mut Engine, name: Ptr, format: Option<u32>) -> Ptr {
    format_viewer_string(e, name, 0x16, format)
}

/// Byte-wise C string equality.
pub(super) fn cstr_equal(e: &Engine, mut a: u32, mut b: u32) -> bool {
    loop {
        let byte = e.mem.u8(a);
        if byte != e.mem.u8(b) {
            return false;
        }
        if byte == 0 {
            return true;
        }
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
    }
}

/// Moves `size` bytes through a binary stream channel (`position +4`, `read +8`, `write +0xc`)
/// with element sizes at `sizes_slot` (`count` entries), advancing its position by the returned count.
pub(crate) fn binary_stream_transfer(
    e: &mut Engine,
    channel: u32,
    write: bool,
    buffer: u32,
    size: u32,
    sizes_slot: u32,
    count: u32,
) {
    let function = e.mem.u32(channel.wrapping_add(if write { 0xc } else { 8 }));
    let moved = e
        .call(function, &args![channel, buffer, size, sizes_slot, count])
        .u32();
    let position = e.mem.u32(channel.wrapping_add(4)).wrapping_add(moved);
    e.mem.set_u32(channel.wrapping_add(4), position);
}

/// Single-element `binary_stream_transfer`, storing `element_size` into `size_slot` first.
pub(crate) fn binary_stream_io_one(
    e: &mut Engine,
    channel: u32,
    write: bool,
    buffer: u32,
    size: u32,
    size_slot: u32,
    element_size: u32,
) {
    e.mem.set_u32(size_slot, element_size);
    binary_stream_transfer(e, channel, write, buffer, size, size_slot, 1);
}

/// Moves `size` bytes through `stream`'s binary input (`+0x24c`) or output (`+0x250`) with
/// element sizes at `sizes_slot` (`count` entries), advancing the binary stream position (+4).
pub(super) fn stream_io(
    e: &mut Engine,
    stream: Ptr,
    write: bool,
    buffer: u32,
    size: u32,
    sizes_slot: u32,
    count: u32,
) {
    let channel = e.mem.u32(stream.addr() + if write { 0x250 } else { 0x24c });
    binary_stream_transfer(e, channel, write, buffer, size, sizes_slot, count);
}

/// Single-element `stream_io` storing `element_size` into `size_slot` first.
pub(super) fn stream_io_one(
    e: &mut Engine,
    stream: Ptr,
    write: bool,
    buffer: u32,
    size: u32,
    size_slot: u32,
    element_size: u32,
) {
    e.mem.set_u32(size_slot, element_size);
    stream_io(e, stream, write, buffer, size, size_slot, 1);
}

/// Transfers `size` bytes of `buffer` through `stream`'s input/output channel using a 4-byte stack size slot.
pub(crate) fn stream_io_stack(e: &mut Engine, stream: Ptr, write: bool, buffer: u32, size: u32) {
    e.with_stack(4, |e, slot| {
        stream_io_one(e, stream, write, buffer, size, slot.addr(), size);
    });
}

/// Drains every node from `list` back to the shared node pool (`011c5f58`) under lock `011c5f80`.
pub(super) fn drain_pointer_list_to_pool(e: &mut Engine, list: Ptr<NiTPointerList>) {
    while e.get(list, NiTPointerList::m_uiCount) != 0 {
        let node: Ptr<NiTListItem> = Ptr::new(e.get(list, NiTPointerList::m_pkHead));
        let next = e.get(node, NiTListItem::m_pkNext);
        e.set(list, NiTPointerList::m_pkHead, next);
        if next == 0 {
            e.set(list, NiTPointerList::m_pkTail, 0);
        } else {
            e.set(Ptr::<NiTListItem>::new(next), NiTListItem::m_pkPrev, 0);
        }
        e.set(node, NiTListItem::m_element, 0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, Ptr::new(POOL_LOCK), 0)
        );
        e.set(node, NiTListItem::m_pkPrev, 0);
        let free_head = e.mem.u32(POOL_FREE_LIST);
        e.set(node, NiTListItem::m_pkNext, free_head);
        let lock_count = e.mem.u32(POOL_LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(POOL_LOCK_COUNT, lock_count);
        e.mem.set_u32(POOL_FREE_LIST, node.addr());
        if lock_count == 0 {
            e.mem.set_u32_release(POOL_LOCK, 0);
        }
        let count = e.get(list, NiTPointerList::m_uiCount).wrapping_sub(1);
        e.set(list, NiTPointerList::m_uiCount, count);
    }
}

/// Reads one 4-byte word from `stream`'s input (`NiStream +0x24c`) into `destination`, setting
/// the byte-count local at `count_slot` to 4.
pub(super) fn read_u32_stream(e: &mut Engine, stream: Ptr, destination: u32, count_slot: u32) {
    stream_transfer(e, stream, false, destination, 4, count_slot, 4);
}

/// Copies `count` 32-bit words from `from` to `to` (`REP MOVSD`).
pub(crate) fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(i.wrapping_mul(4)));
        e.mem.set_u32(to.wrapping_add(i.wrapping_mul(4)), word);
    }
}

/// Writes one 4-byte word from `source` to `stream`'s output (`NiStream +0x250`), setting the
/// byte-count local at `count_slot` to 4.
pub(super) fn write_u32_stream(e: &mut Engine, stream: Ptr, source: u32, count_slot: u32) {
    stream_transfer(e, stream, true, source, 4, count_slot, 4);
}

/// Reads `bytes` from `stream` with one element-size slot on a fresh 4-byte stack frame.
pub(super) fn stream_read(e: &mut Engine, stream: Ptr, buffer: u32, bytes: u32, element_size: u32) {
    e.with_stack(4, |e, sizes| {
        stream_io_one(e, stream, false, buffer, bytes, sizes.addr(), element_size);
    });
}

/// Allocates `strlen(name) + extra_bytes` bytes and formats `count` floats at `this` (widened via
/// `x87_load32`) with `format` and `name` via `NiSprintf`.
pub(super) fn format_float_viewer_string(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    count: u32,
    extra_bytes: u32,
    format: u32,
) -> Ptr {
    let size = u32::try_from(e.mem.cstr(name.addr()).len())
        .unwrap_or(u32::MAX)
        .wrapping_add(extra_bytes);
    let text = ni_alloc(e, size);
    let mut words = args![text, size, format, name];
    for component in 0..count {
        let value =
            engine_core::x87::x87_load32(e.mem.u32(this.addr().wrapping_add(4 * component)));
        words.extend(args![value]);
    }
    e.call(NI_SPRINTF, &words);
    Ptr::new(text)
}

/// Writes `bytes` to `stream` with one element-size slot on a fresh 4-byte stack frame.
pub(super) fn stream_write(
    e: &mut Engine,
    stream: Ptr,
    buffer: u32,
    bytes: u32,
    element_size: u32,
) {
    e.with_stack(4, |e, sizes| {
        stream_io_one(e, stream, true, buffer, bytes, sizes.addr(), element_size);
    });
}

/// Resizes a raw LOD array `(count_addr, array_addr)` of `element_bytes`-byte elements.
pub(super) fn resize_lod_array(
    e: &mut Engine,
    count_addr: u32,
    array_addr: u32,
    element_bytes: u32,
    count: i32,
) {
    let target = u32::from_ne_bytes(count.to_ne_bytes());
    if target == e.mem.u32(count_addr) {
        return;
    }
    if count == 0 {
        let old = e.mem.u32(array_addr);
        ni_free(e, old);
        e.mem.set_u32(array_addr, 0);
        e.mem.set_u32(count_addr, 0);
        return;
    }
    let array = ni_alloc(e, target.wrapping_mul(element_bytes));
    let old = e.mem.u32(array_addr);
    if old != 0 {
        let current = i32::from_ne_bytes(e.mem.u32(count_addr).to_ne_bytes());
        let kept = u32::from_ne_bytes(current.min(count).to_ne_bytes());
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, array, old, kept.wrapping_mul(element_bytes))
        );
    }
    let old = e.mem.u32(array_addr);
    ni_free(e, old);
    e.mem.set_u32(array_addr, array);
    e.mem.set_u32(count_addr, target);
}

/// Overflow-guarded byte count matching the exe's `MUL; SETO; NEG; OR` allocation size check.
#[inline]
pub(super) fn guarded_alloc_size(count: u32, element_size: u32) -> u32 {
    count.saturating_mul(element_size)
}

pub(crate) fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    let bytes = guarded_alloc_size(count, size);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32()
}

/// Word-then-byte equality matching the compiler's inlined `memcmp`.
pub(super) fn same_bytes(e: &Engine, mut left: u32, mut right: u32, mut size: u32) -> bool {
    while size >= 4 {
        if e.mem.u32(left) != e.mem.u32(right) {
            return false;
        }
        size -= 4;
        right = right.wrapping_add(4);
        left = left.wrapping_add(4);
    }
    if size == 0 {
        return true;
    }
    if e.mem.u8(right) != e.mem.u8(left) {
        return false;
    }
    if size <= 1 {
        return true;
    }
    if e.mem.u8(right.wrapping_add(1)) != e.mem.u8(left.wrapping_add(1)) {
        return false;
    }
    if size <= 2 {
        return true;
    }
    e.mem.u8(right.wrapping_add(2)) == e.mem.u8(left.wrapping_add(2))
}

/// Initializes the `NiTexture` base fields shared by `NiRenderedTexture` and `NiRenderedCubeMap`.
pub(super) fn init_texture_base(e: &mut Engine, this: Ptr) {
    const TEXTURE_VTABLE: u32 = 0x0109_b944;
    let at = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        super::object_net::construct(e, this.cast())
    );
    e.mem.set_u32(at, TEXTURE_VTABLE);
    e.mem.set_u32(at + 0x18, 6);
    e.mem.set_u32(at + 0x1c, 3);
    e.mem.set_u32(at + 0x20, 2);
    e.mem.set_u32(at + 0x24, 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f7b0,
        crate::dispatch::methods::ni_source_texture_construct(e, this)
    );
}

/// Destroys the `NiTexture` and `NiObjectNET` base shared by `NiRenderedTexture` and
/// `NiRenderedCubeMap` after releasing any subclass buffer fields.
pub(super) fn destruct_texture_base(e: &mut Engine, this: Ptr) {
    const TEXTURE_VTABLE: u32 = 0x0109_b944;
    const FIELD_RENDERER_DATA: u32 = 0x24;
    const FIELD_BUFFER: u32 = 0x30;
    let at = this.addr();
    let buffer = e.mem.u32(at + FIELD_BUFFER);
    if buffer != 0 {
        release_ref(e, buffer);
    }
    let renderer_data = e.mem.u32(at + FIELD_RENDERER_DATA);
    e.mem.set_u32(at, TEXTURE_VTABLE);
    if renderer_data != 0 {
        e.vcall(renderer_data, 0, &args![1u32]);
    }
    typed_call!(
        crate::shader::FAMILY,
        0x00a5_f800,
        crate::shader::d3d_xenon_decl::texture_destructor(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x00a5_c240,
        super::object_net::destruct(e, this.cast())
    );
}

pub(crate) const CREATED_NAME: u32 = 0x011f_49e0;
const POOL: u32 = 0x011f_6238;

pub(crate) fn set_tag_name(e: &mut Engine, object: Ptr, cell: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_b950,
        super::object_net::set_name(e, object.cast(), Ptr::new(cell))
    );
}
pub(crate) fn create_tag(e: &mut Engine, global: u32, text: u32) {
    let cell = e.call(0x00aa_3e40, &args![POOL, 4u32]).u32();
    if cell != 0 {
        let handle = e.call(0x00a5_b690, &args![text]).u32();
        e.mem.set_u32(cell, handle);
    }
    e.set_global(global, cell);
}
pub(crate) fn destroy_tag(e: &mut Engine, global: u32) {
    let cell = e.global::<u32>(global);
    if cell != 0 {
        let handle = e.mem.u32(cell);
        name_release(e, handle);
        e.call(0x00aa_4060, &args![POOL, cell]);
    }
    e.set_global(global, 0u32);
}
