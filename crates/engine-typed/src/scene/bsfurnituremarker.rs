//! `BSMain/bsfurnituremarker.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! Heading normalization stores single-precision angles. The final multiplication follows
//! the active x87 precision before the result is truncated to a signed integer.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c54130
/// Use extra data linking for furniture markers.
pub fn fn_00c54130(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3b0,
        crate::nimain::extra_data::link_object(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00c54150
/// Propagate the marker's base registration byte.
pub fn bs_furniture_marker_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b290,
        crate::nimain::extra_data::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8()
}

/// The full circle in radians (`float`, `012031cc`): the range the heading
/// is wrapped into.
const FULL_CIRCLE: u32 = 0x0120_31cc;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `1000.0` (`double`): the scale of the stored heading.
const HEADING_SCALE: u32 = 0x0101_7b70;

crate::image! {
    /// `FurnitureMark` (Xbox PDB), 0x10 bytes.
    pub struct FurnitureMark / FurnitureMarkImage: 0x10 {
0x0 reserved_0: [u8; 12],
0x0c sHeading: u16,
0x0e cNumber: u8,
0xf reserved_f: [u8; 1],
}
}

#[allow(clippy::cast_possible_truncation)]
fn low_word(value: u32) -> u16 {
    value as u16
}
fn low_signed(value: i32) -> u16 {
    let [a, b, _, _] = value.to_le_bytes();
    u16::from_le_bytes([a, b])
}

// Typed from 00c54550
/// Wrap the heading into a single revolution.
pub fn furniture_mark_set_heading(e: &mut Engine, this: Ptr<FurnitureMark>, heading: f32) {
    let mut heading = heading.to_bits();
    while x87_load32(heading) < e.global::<f64>(ZERO) {
        heading = x87_store32(x87_add(
            x87_load32(heading),
            x87_m32(e.mem.u32(FULL_CIRCLE)),
        ));
    }
    while x87_load32(heading) >= x87_load32(e.mem.u32(FULL_CIRCLE)) {
        heading = x87_store32(x87_sub(
            x87_load32(heading),
            x87_m32(e.mem.u32(FULL_CIRCLE)),
        ));
    }
    let scale: f64 = e.global(HEADING_SCALE);
    let scaled =
        engine_core::x87::fistp_chop(engine_core::x87::x87_mul(x87_load32(heading), scale));
    e.set(this, FurnitureMark::sHeading, low_signed(scaled));
}

// Typed from 00c54d60
/// Return the furniture marker descriptor at 0x012031c4.
pub fn fn_00c54d60(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_31c4
}

/// `BSFurnitureMarker` vtable (RTTI).
const VTABLE_FURNITURE_MARKER: u32 = 0x010c_2a94;
/// `NiTObjectArray<FurnitureMark>` vtable (RTTI), the marker's array at +0xc.
const VTABLE_OBJECT_ARRAY: u32 = 0x010c_2a8c;
/// `NiTArray<FurnitureMark, NiTNewInterface<FurnitureMark>>` vtable (RTTI).
const VTABLE_TARRAY: u32 = 0x010c_2b2c;
/// The word whose address the factory passes to `00a5b950`.
const CREATED_NAME: u32 = 0x011f_49e0;
/// `BSFurnitureMarker::ms_RTTI` (the address `00c54d60` returns).
const FURNITURE_MARKER_RTTI: u32 = 0x0120_31c4;
/// The global holding `BSFurnitureMarker`'s extra-data name (an allocated `NiFixedString`).
const FURNITURE_MARKER_NAME: u32 = 0x0120_31c0;
/// `"FRN"`.
const FURNITURE_MARKER_NAME_TEXT: u32 = 0x010c_2b5c;
/// `NiTArray<FurnitureMark>::SetAt`'s function-local `static FurnitureMark` (the empty
/// element) and its initialization guard (bit 0).
const EMPTY_MARK: u32 = 0x0120_31d0;
const EMPTY_MARK_GUARD: u32 = 0x0120_31e0;
/// The `MemoryManager` singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager` allocation (`00aa3e40`, thiscall on the singleton: size).
const ALLOCATE: u32 = 0x00aa_3e40;
/// `MemoryManager` deallocation (`00aa4060`, thiscall on the singleton: the block).
const DEALLOCATE: u32 = 0x00aa_4060;
/// The `NiFixedString` maker (`00a5b690`, cdecl: the text; returns the handle).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
/// The empty `NiFixedString` handle.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
/// `InterlockedDecrement` import slot (`kernel32`, stdcall: address of the count).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Copies the 16 bytes of a `FurnitureMark` as four words.
fn copy_mark(e: &mut Engine, to: u32, from: u32) {
    for i in 0..4u32 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A `FurnitureMark` temporary on the stack as its default constructor leaves it: heading
/// and number 0, the offset (and the padding byte) whatever the stack slot holds.
fn default_mark(e: &mut Engine, mark: u32) {
    e.mem.set_u16(mark + 0xc, 0);
    e.mem.set_u8(mark + 0xe, 0);
}

// Typed from 00c54cc0
/// Compare the mark offsets and remaining placement fields.
pub fn furniture_mark_operator_eq(e: &mut Engine, this: Ptr<FurnitureMark>, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    for i in 0..3u32 {
        let left = f32::from_bits(e.mem.u32(a + 4 * i));
        let right = f32::from_bits(e.mem.u32(b + 4 * i));
        if left != right {
            return false;
        }
    }
    e.mem.u8(a + 0xe) == e.mem.u8(b + 0xe) && e.mem.u16(a + 0xc) == e.mem.u16(b + 0xc)
}

// Typed from 00c54bc0
/// Reserve sixteen bytes per furniture mark.
pub fn fn_00c54bc0(e: &mut Engine, count: u32) -> u32 {
    let bytes = count.saturating_mul(0x10);
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
    if block == 0 {
        return 0;
    }
    let mut left = count as i32;
    let mut mark = block;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        e.mem.set_u16(mark + 0xc, 0);
        e.mem.set_u8(mark + 0xe, 0xff);
        mark = mark.wrapping_add(0x10);
    }
    block
}

// Typed from 00c54c50
/// Initialize the furniture mark array and its storage.
pub fn ni_t_array_furniture_mark_constructor(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TARRAY);
    e.mem.set_u16(base + 8, max_size);
    e.mem.set_u16(base + 0xe, grow_by);
    e.mem.set_u16(base + 0xa, 0);
    e.mem.set_u16(base + 0xc, 0);
    if e.mem.u16(base + 8) == 0 {
        e.mem.set_u32(base + 4, 0);
    } else {
        let count = u32::from(e.mem.u16(base + 8));
        let block = typed_call!(FAMILY, 0x00c5_4bc0, fn_00c54bc0(e, count));
        e.mem.set_u32(base + 4, block);
    }
    this
}

// Typed from 00c54850
/// Resize the mark array only when its capacity changes.
pub fn ni_t_array_furniture_mark_set_size(e: &mut Engine, this: Ptr, new_size: u32) {
    let base = this.addr();
    if new_size == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    // The 0x5c-byte frame: the temporaries at EBP-0x18, -0x28 and -0x38.
    e.with_stack(0x5c, |e, frame| {
        let compared = frame.addr() + 0x44;
        let shrunk = frame.addr() + 0x34;
        let filled = frame.addr() + 0x24;
        if new_size < u32::from(e.mem.u16(base + 0xa)) {
            let mut index = low_word(new_size);
            while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
                default_mark(e, compared);
                let slot = (u32::from(index) << 4).wrapping_add(e.mem.u32(base + 4));
                if !typed_call!(
                    FAMILY,
                    0x00c5_4cc0,
                    furniture_mark_operator_eq(e, Ptr::new(slot), Ptr::new(compared))
                ) {
                    default_mark(e, shrunk);
                    let slot = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                    copy_mark(e, slot, shrunk);
                    let count = e.mem.u16(base + 0xc);
                    e.mem.set_u16(base + 0xc, count.wrapping_sub(1));
                }
                index = index.wrapping_add(1);
            }
            e.mem.set_u16(base + 0xa, low_word(new_size));
        }
        let old = e.mem.u32(base + 4);
        e.mem.set_u16(base + 8, low_word(new_size));
        if new_size != 0 {
            let capacity = u32::from(e.mem.u16(base + 8));
            let block = typed_call!(FAMILY, 0x00c5_4bc0, fn_00c54bc0(e, capacity));
            e.mem.set_u32(base + 4, block);
            let mut index = 0u16;
            while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
                let from = (u32::from(index) << 4).wrapping_add(old);
                let to = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                copy_mark(e, to, from);
                index = index.wrapping_add(1);
            }
            let mut index = e.mem.u16(base + 0xa);
            while u32::from(index) < u32::from(e.mem.u16(base + 8)) {
                default_mark(e, filled);
                let to = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                copy_mark(e, to, filled);
                index = index.wrapping_add(1);
            }
        } else {
            e.mem.set_u32(base + 4, 0);
        }
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    });
}

// Typed from 00c54a30
/// Track occupied entries against the empty mark when replacing a slot.
pub fn ni_t_array_furniture_mark_set_at(e: &mut Engine, this: Ptr, index: u32, item: Ptr) {
    let base = this.addr();
    if e.global::<u32>(EMPTY_MARK_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(EMPTY_MARK_GUARD);
        e.set_global::<u32>(EMPTY_MARK_GUARD, guard | 1);
        e.set_global::<u16>(EMPTY_MARK + 0xc, 0);
        e.set_global::<u8>(EMPTY_MARK + 0xe, 0);
    }
    let empty = Ptr::new(EMPTY_MARK);
    let count_by = |e: &mut Engine, delta: i16| {
        let count = e.mem.u16(base + 0xc);
        e.mem.set_u16(base + 0xc, count.wrapping_add(delta as u16));
    };
    if index >= u32::from(e.mem.u16(base + 0xa)) {
        e.mem.set_u16(base + 0xa, low_word(index.wrapping_add(1)));
        if !typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(item.addr()), empty)
        ) {
            count_by(e, 1);
        }
    } else {
        let item_empty = typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(item.addr()), empty)
        );
        let slot = (index << 4).wrapping_add(e.mem.u32(base + 4));
        let slot_empty = typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(slot), empty)
        );
        if item_empty != slot_empty {
            count_by(e, if item_empty { -1 } else { 1 });
        }
    }
    let slot = e.mem.u32(base + 4).wrapping_add(index << 4);
    copy_mark(e, slot, item.addr());
}

// Typed from 00c54b70
/// Grow the mark array as needed before appending.
pub fn ni_t_array_furniture_mark_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let base = this.addr();
    let index = u32::from(e.mem.u16(base + 0xa));
    if index >= u32::from(e.mem.u16(base + 8)) {
        let grown = u32::from(e.mem.u16(base + 0xe)).wrapping_add(index);
        typed_call!(
            FAMILY,
            0x00c5_4850,
            ni_t_array_furniture_mark_set_size(e, this, grown)
        );
    }
    typed_call!(
        FAMILY,
        0x00c5_4a30,
        ni_t_array_furniture_mark_set_at(e, this, index, item)
    );
    index
}

// Typed from 00c545d0
/// Read the three offset coordinates and remaining placement data.
pub fn furniture_mark_load_binary(e: &mut Engine, this: Ptr<FurnitureMark>, stream: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, crate::word_as(base), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_0370,
        crate::dispatch::object_callbacks::ni_stream_update(
            e,
            crate::word_as(stream),
            crate::word_as(base + 0xc)
        )
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x00a6_43b0, crate::scene::value_node::read_byte(e, crate::word_as(stream), crate::word_as(base + 0xe)); registers stream, base + 0xe);
    e.with_stack(4, |e, dropped| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a6_43b0, crate::scene::value_node::read_byte(e, crate::word_as(stream), crate::word_as(dropped)); registers stream, dropped);
    });
    let heading = e.mem.u16(base + 0xc) as i16;
    if heading < 0 {
        let radians = x87_div(f64::from(heading), e.global::<f64>(HEADING_SCALE));
        let stored = x87_quiet_bits(x87_store32(radians));
        typed_call!(
            FAMILY,
            0x00c5_4550,
            furniture_mark_set_heading(e, this, f32::from_bits(stored))
        );
    }
}

// Typed from 00c543e0
/// Apply the shared furniture marker name to the extra data.
pub fn fn_00c543e0(e: &mut Engine, this: Ptr) {
    let name = e.global::<u32>(FURNITURE_MARKER_NAME);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(e, crate::word_as(this), crate::word_as(name))
    );
}

// Typed from 00c53f10
// Translation incomplete: 00c53f10 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f553, state variable) is not translated
/// Construct marker extra data with its embedded mark array.
pub fn bs_furniture_marker_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE_FURNITURE_MARKER);
    typed_call!(
        FAMILY,
        0x00c5_4c50,
        ni_t_array_furniture_mark_constructor(e, Ptr::new(base + 0xc), 0, 1)
    );
    e.mem.set_u32(base + 0xc, VTABLE_OBJECT_ARRAY);
    typed_call!(FAMILY, 0x00c5_43e0, fn_00c543e0(e, this));
    this
}

// Typed from 00c53fa0
// Translation incomplete: 00c53fa0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f576, state variable) is not translated
/// Dispose of the mark array before base extra data cleanup.
pub fn bs_furniture_marker_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_FURNITURE_MARKER);
    e.mem.set_u32(base + 0xc, VTABLE_TARRAY);
    let block = e.mem.u32(base + 0x10);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, crate::word_as(this))
    );
}

// Typed from 00c547e0
/// Destroy the furniture marker and conditionally release its storage.
pub fn bs_furniture_marker_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00c5_3fa0, bs_furniture_marker_destructor(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(0x1cu32))
        );
    }
    this
}

// Typed from 00c540a0
/// Load the extra data header and rebuild the mark collection.
pub fn bs_furniture_marker_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b4a0,
        crate::nimain::extra_data::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    // The 0xcc-byte frame: the count at EBP-4, the mark at EBP-0x14.
    e.with_stack(0xcc, |e, frame| {
        let count = frame.addr() + 0xc8;
        let mark = frame.addr() + 0xb8;
        engine_core::typed_call!(
            crate::anim_keys::FAMILY,
            0x00a2_6df0,
            crate::anim_keys::key_ops::stream_read_u32(
                e,
                crate::word_as(stream),
                crate::word_as(count)
            )
        );
        if e.mem.u32(count) == 0 {
            return;
        }
        let total = e.mem.u32(count);
        typed_call!(
            FAMILY,
            0x00c5_4850,
            ni_t_array_furniture_mark_set_size(e, Ptr::new(base + 0xc), total)
        );
        e.mem.set_u16(mark + 0xc, 0);
        e.mem.set_u8(mark + 0xe, 0xff);
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            typed_call!(
                FAMILY,
                0x00c5_45d0,
                furniture_mark_load_binary(e, Ptr::new(mark), stream)
            );
            typed_call!(
                FAMILY,
                0x00c5_4b70,
                ni_t_array_furniture_mark_add(e, Ptr::new(base + 0xc), Ptr::new(mark))
            );
            index += 1;
        }
    });
}

// Typed from 00c54210
// Translation incomplete: 00c54210 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5a0, state variable) is not translated
/// Construct a furniture marker in a 28-byte allocation.
pub fn fn_00c54210(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x1cu32)); registers 0x1cu32).u32();
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00c5_3f10,
            bs_furniture_marker_constructor(e, Ptr::new(block))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(
            e,
            crate::word_as(object),
            crate::word_as(CREATED_NAME)
        )
    );
    object
}

// Typed from 00c54400
/// Find furniture marker data by name on a non-null object.
pub fn bs_furniture_marker_find(e: &mut Engine, object: Ptr) -> u32 {
    if object.addr() == 0 {
        return 0;
    }
    let name = e.global::<u32>(FURNITURE_MARKER_NAME);
    let data = engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_bdd0, crate::scene::extra::get_extra_data(e,crate::word_as(object),crate::word_as(name)); registers object, name).u32();
    if data == 0 {
        return 0;
    }
    let mut rtti = e.vcall(data, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == FURNITURE_MARKER_RTTI {
            return data;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    0
}

// Typed from 00c546c0
// Translation incomplete: 00c546c0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5c6, state variable) is not translated
/// Intern the furniture marker name during startup.
pub fn fn_00c546c0(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    let stored = if block == 0 {
        0
    } else {
        let text = std::hint::black_box(FURNITURE_MARKER_NAME_TEXT);
        let handle = if text != 0 {
            e.call(FIXED_STRING_CREATE, &args![FURNITURE_MARKER_NAME_TEXT])
                .u32()
        } else {
            e.global::<u32>(FIXED_STRING_EMPTY)
        };
        e.mem.set_u32(block, handle);
        block
    };
    e.set_global::<u32>(FURNITURE_MARKER_NAME, stored);
}

// Typed from 00c54760
/// Release the interned marker name at exit.
pub fn fn_00c54760(e: &mut Engine) {
    let string = e.global::<u32>(FURNITURE_MARKER_NAME);
    if string != 0 {
        if e.mem.u32(string) != e.global::<u32>(FIXED_STRING_EMPTY) {
            let handle = e.mem.u32(string);
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
        if std::hint::black_box(1u32) & 1 != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, string]);
        }
    }
    e.set_global::<u32>(FURNITURE_MARKER_NAME, 0);
}

/// The viewer-string names: "iMarks" (`010c2b54`), "Mark" (`010c2b4c`), "
/// Number" (`010c2b44`), " Pos" (`010c2b3c`) and " Heading" (`010c2b30`).
const NAME_MARKS: u32 = 0x010c_2b54;
const NAME_MARK: u32 = 0x010c_2b4c;
const NAME_NUMBER: u32 = 0x010c_2b44;
const NAME_POSITION: u32 = 0x010c_2b3c;
const NAME_HEADING: u32 = 0x010c_2b30;
/// `BSFurnitureMarker`'s mark array (`NiTObjectArray<FurnitureMark>` at
/// +0xC): its elements (+0x10, 16 bytes each) and its 16-bit element count
/// (+0x18).
const MARKS: u32 = 0x0c;
const MARK_DATA: u32 = 0x10;
const MARK_COUNT: u32 = 0x18;
/// `NiStream`'s output stream (+0x250); its write function is at +0xC
/// (`cdecl (stream, source, size, &count, 1)`), its position at +4.
const STREAM_OUTPUT: u32 = 0x250;

// Typed from 00a303a0
/// Send two bytes from the supplied integer to the stream.
pub fn ni_stream_save_binary_unsigned_short(e: &mut Engine, stream: Ptr, value: Ptr) {
    let output = e.mem.u32(stream.addr() + STREAM_OUTPUT);
    let write = e.mem.u32(output + 0xc);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 2);
        let put = e
            .call(write, &args![output, value, 2u32, count, 1u32])
            .u32();
        let position = e.mem.u32(output + 4);
        e.mem.set_u32(output + 4, position.wrapping_add(put));
    });
}

// Typed from 00c54170
/// Write the widened mark count followed by the mark records.
pub fn bs_furniture_marker_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2c0,
        crate::nimain::extra_data::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    let count = u32::from(e.mem.u16(this.addr() + MARK_COUNT));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), count);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_adf0,
            crate::cell_refs::lifecycle::ni_stream_save_binary_u32(
                e,
                crate::word_as(stream),
                crate::word_as(local)
            )
        );
        // SaveBinary passes the loop bound by address to the stream.
        let mut index = 0u32;
        while index < e.mem.u32(local.addr()) {
            let mark = (index << 4).wrapping_add(e.mem.u32(this.addr() + MARK_DATA));
            typed_call!(
                FAMILY,
                0x00c5_4660,
                furniture_mark_save_binary(e, Ptr::new(mark), stream)
            );
            index += 1;
        }
    });
}

// Typed from 00c541e0
/// Return the extra data equality byte unchanged.
pub fn bs_furniture_marker_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3d0,
        crate::nimain::extra_data::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other
    )
    .u8()
}

// Typed from 00c542a0
/// List the mark count and individual placements in the viewer.
pub fn bs_furniture_marker_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b580,
        crate::nimain::extra_data::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(0x18, |e, slots| {
        let add = |e: &mut Engine, offset: u32, text: u32| {
            let slot = Ptr::<()>::new(slots.addr() + offset);
            e.mem.set_u32(slot.addr(), text);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(strings),
                    crate::word_as(slot)
                )
            );
        };
        let class_name = e.global::<u32>(FURNITURE_MARKER_RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(class_name)); registers class_name).u32();
        add(e, 0x14, text);
        let count = u32::from(e.mem.u16(this.addr() + MARK_COUNT));
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d510, crate::nimain::viewer_strings::u32_value(e,crate::word_as(NAME_MARKS),crate::word_as(count)); registers NAME_MARKS, count)
            .u32();
        add(e, 0x10, text);
        for index in 0..count {
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d510, crate::nimain::viewer_strings::u32_value(e,crate::word_as(NAME_MARK),crate::word_as(index)); registers NAME_MARK, index)
                .u32();
            add(e, 0xc, text);
            let mark = (index << 4).wrapping_add(e.mem.u32(this.addr() + MARK_DATA));
            let number = u32::from(e.mem.u8(mark + 0xe));
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d510, crate::nimain::viewer_strings::u32_value(e,crate::word_as(NAME_NUMBER),crate::word_as(number)); registers NAME_NUMBER, number)
                .u32();
            add(e, 8, text);
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(mark),crate::word_as(NAME_POSITION)); registers mark, NAME_POSITION)
                .u32();
            add(e, 4, text);
            let heading = f64::from(i32::from(e.mem.u16(mark + 0xc)));
            let scale: f64 = e.global(HEADING_SCALE);
            let heading = x87_store32(x87_div(heading, scale));
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e,crate::word_as(NAME_HEADING),crate::word_as(heading)); registers NAME_HEADING, heading)
                .u32();
            add(e, 0, text);
        }
    });
}

// Typed from 00c54490
/// Insert a placement into the marker's array.
pub fn fn_00c54490(e: &mut Engine, this: Ptr, mark: Ptr) {
    let t = this.addr();
    let mut count = u32::from(e.mem.u16(t + MARK_COUNT));
    let mut position = 0u32;
    while position < count {
        let existing = (position << 4).wrapping_add(e.mem.u32(t + MARK_DATA));
        if e.mem.u8(existing + 0xe) > e.mem.u8(mark.addr() + 0xe) {
            break;
        }
        position += 1;
    }
    let array = Ptr::new(t + MARKS);
    typed_call!(
        FAMILY,
        0x00c5_4b70,
        ni_t_array_furniture_mark_add(e, array, mark)
    );
    if position < count {
        while count > position {
            let previous = ((count - 1) << 4).wrapping_add(e.mem.u32(t + MARK_DATA));
            typed_call!(
                FAMILY,
                0x00c5_4a30,
                ni_t_array_furniture_mark_set_at(e, array, count, Ptr::new(previous))
            );
            count -= 1;
        }
        typed_call!(
            FAMILY,
            0x00c5_4a30,
            ni_t_array_furniture_mark_set_at(e, array, position, mark)
        );
    }
}

// Typed from 00c54660
/// Serialize the offset vector and placement fields of one mark.
pub fn furniture_mark_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    typed_call!(
        FAMILY,
        0x00a3_03a0,
        ni_stream_save_binary_unsigned_short(e, stream, Ptr::new(this.addr() + 0xc))
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x00a2_9550, crate::scene::value_node::write_byte(e, crate::word_as(stream), crate::word_as(this.addr() + 0xe)); registers stream, this.addr() + 0xe);
    engine_core::typed_call!(crate::scene::FAMILY, 0x00a2_9550, crate::scene::value_node::write_byte(e, crate::word_as(stream), crate::word_as(this.addr() + 0xe)); registers stream, this.addr() + 0xe);
}

// Typed from 00c54810
/// Release the elements owned by the mark array.
pub fn fn_00c54810(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TARRAY);
    let block = e.mem.u32(this.addr() + 4);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00c54d70
/// Free mark storage and optionally the array object itself.
pub fn ni_t_object_array_furniture_mark_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_TARRAY);
    let block = e.mem.u32(this.addr() + 4);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a3_03a0, ni_stream_save_binary_unsigned_short(Ptr, Ptr)),
        entry!(0x00c5_4170, bs_furniture_marker_save_binary(Ptr, Ptr)),
        entry!(0x00c5_41e0, bs_furniture_marker_is_equal(Ptr, Ptr)-> u8),
        entry!(
            0x00c5_42a0,
            bs_furniture_marker_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c5_4490, fn_00c54490(Ptr, Ptr)),
        entry!(0x00c5_4660, furniture_mark_save_binary(Ptr, Ptr)),
        entry!(0x00c5_4810, fn_00c54810(Ptr)),
        entry!(0x00c5_4d70, ni_t_object_array_furniture_mark_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c5_4d60, fn_00c54d60(Ptr)-> u32),
        entry!(0x00c5_4130, fn_00c54130(Ptr, Ptr)),
        entry!(0x00c5_4150, bs_furniture_marker_register_streamables(Ptr, Ptr)-> u8),
        entry!(
            0x00c5_4550,
            furniture_mark_set_heading(Ptr<FurnitureMark>, f32)
        ),
        entry!(
            0x00c5_4cc0,
            furniture_mark_operator_eq(Ptr<FurnitureMark>, Ptr) -> bool
        ),
        entry!(0x00c5_4bc0, fn_00c54bc0(u32)-> u32),
        entry!(0x00c5_4c50, ni_t_array_furniture_mark_constructor(Ptr, u16, u16)-> Ptr),
        entry!(0x00c5_4850, ni_t_array_furniture_mark_set_size(Ptr, u32)),
        entry!(0x00c5_4a30, ni_t_array_furniture_mark_set_at(Ptr, u32, Ptr)),
        entry!(0x00c5_4b70, ni_t_array_furniture_mark_add(Ptr, Ptr)-> u32),
        entry!(
            0x00c5_45d0,
            furniture_mark_load_binary(Ptr<FurnitureMark>, Ptr)
        ),
        entry!(0x00c5_43e0, fn_00c543e0(Ptr)),
        entry!(0x00c5_3f10, bs_furniture_marker_constructor(Ptr)-> Ptr),
        entry!(0x00c5_3fa0, bs_furniture_marker_destructor(Ptr)),
        entry!(0x00c5_47e0, bs_furniture_marker_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c5_40a0, bs_furniture_marker_load_binary(Ptr, Ptr)),
        entry!(0x00c5_4210, fn_00c54210()-> u32),
        entry!(0x00c5_4400, bs_furniture_marker_find(Ptr)-> u32),
        entry!(0x00c5_46c0, fn_00c546c0()),
        entry!(0x00c5_4760, fn_00c54760()),
    ]
}
