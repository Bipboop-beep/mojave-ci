//! `BSMain/bsbound.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00c54e70
/// Pass bound linking through to the extra data base.
pub fn fn_00c54e70(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3b0,
        crate::nimain::extra_data::link_object(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00c55320
/// Return the bound descriptor at 0x012031e8.
pub fn fn_00c55320(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_31e8
}

/// The word whose address `BSBound::CreateObject` passes to `00a5b950`.
const CREATED_NAME: u32 = 0x011f_49e0;
/// `BSBound` vtable (RTTI).
const VTABLE_BS_BOUND: u32 = 0x010c_2b64;
/// `BSBound::ms_RTTI` (the address `00c55320` returns).
const BS_BOUND_RTTI: u32 = 0x0120_31e8;
/// The global holding `BSBound`'s extra-data name (an allocated `NiFixedString`).
const BS_BOUND_NAME: u32 = 0x0120_31e4;
/// `"BBX"`.
const BS_BOUND_NAME_TEXT: u32 = 0x010c_2c00;
/// The three words every new bound's center and extents start from.
const ZERO_POINT: u32 = 0x011f_426c;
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

// Typed from 00c54e30
/// Read the bound center and extents after extra data.
pub fn bs_bound_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b4a0,
        crate::nimain::extra_data::load_binary(e, crate::word_as(base), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            crate::word_as(base + 0xc),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            crate::word_as(base + 0x18),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c55010
// Translation incomplete: 00c55010 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5ff, state variable) is not translated
/// Build the extra data base for a new 36-byte bound.
pub fn fn_00c55010(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x24u32)); registers 0x24u32).u32();
    let object = if block == 0 {
        0
    } else {
        let name = e.global::<u32>(BS_BOUND_NAME);
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b440,
            crate::nimain::extra_data::construct_with_name(
                e,
                crate::word_as(block),
                crate::word_as(name)
            )
        );
        e.mem.set_u32(block, VTABLE_BS_BOUND);
        for start in [0x0cu32, 0x18] {
            for i in 0..3u32 {
                let word = e.mem.u32(ZERO_POINT + 4 * i);
                e.mem.set_u32(block + start + 4 * i, word);
            }
        }
        block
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

// Typed from 00c55170
/// Look up named bound data when the object exists.
pub fn fn_00c55170(e: &mut Engine, object: Ptr) -> u32 {
    if object.addr() == 0 {
        return 0;
    }
    let name = e.global::<u32>(BS_BOUND_NAME);
    let data = engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_bdd0, crate::scene::extra::get_extra_data(e,crate::word_as(object),crate::word_as(name)); registers object, name).u32();
    if data == 0 {
        return 0;
    }
    let mut rtti = e.vcall(data, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == BS_BOUND_RTTI {
            return data;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    0
}

// Typed from 00c55200
// Translation incomplete: 00c55200 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f625, state variable) is not translated
/// Allocate and intern the shared bound name at startup.
pub fn fn_00c55200(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    let stored = if block == 0 {
        0
    } else {
        let text = std::hint::black_box(BS_BOUND_NAME_TEXT);
        let handle = if text != 0 {
            e.call(FIXED_STRING_CREATE, &args![BS_BOUND_NAME_TEXT])
                .u32()
        } else {
            e.global::<u32>(FIXED_STRING_EMPTY)
        };
        e.mem.set_u32(block, handle);
        block
    };
    e.set_global::<u32>(BS_BOUND_NAME, stored);
}

// Typed from 00c552a0
/// Release the shared bound name during process exit.
pub fn fn_00c552a0(e: &mut Engine) {
    let string = e.global::<u32>(BS_BOUND_NAME);
    if string != 0 {
        let handle = e.mem.u32(string);
        if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
        if std::hint::black_box(1u32) & 1 != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, string]);
        }
    }
    e.set_global::<u32>(BS_BOUND_NAME, 0);
}

// Typed from 00c55330
/// Destroy bound extra data and apply the deletion flags.
pub fn bs_bound_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(0x24u32))
        );
    }
    this
}

/// `Center` (+0xC) and `Extents` (+0x18), `NiPoint3`s (Xbox PDB), and the
/// names "Center" (`010c1040`) and "Extents" (`010c2bf8`).
const CENTER: u32 = 0x0c;
const EXTENTS: u32 = 0x18;
const CENTER_NAME: u32 = 0x010c_1040;
const EXTENTS_NAME: u32 = 0x010c_2bf8;

// Typed from 00c54e90
/// Invert the base extra data registration result.
pub fn bs_bound_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let registered = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b290,
        crate::nimain::extra_data::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8();
    u32::from(registered == 0)
}

// Typed from 00c54ec0
/// Serialize the bound center and extents after extra data.
pub fn bs_bound_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2c0,
        crate::nimain::extra_data::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            crate::word_as(this.addr() + CENTER),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            crate::word_as(this.addr() + EXTENTS),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c54f00
/// Compare both bound vectors after checking base equality.
pub fn bs_bound_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    let base = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3d0,
        crate::nimain::extra_data::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .u8();
    if base == 0 {
        return base;
    }
    let same = |e: &Engine, off: u32| {
        (0..3).all(|i| {
            let mine = e.mem.f32(this.addr() + off + 4 * i);
            let theirs = e.mem.f32(other.addr() + off + 4 * i);
            mine == theirs
        })
    };
    let centers = u8::from(same(e, CENTER));
    let extents = u8::from(same(e, EXTENTS));
    centers & extents
}

// Typed from 00c550f0
/// Describe center and extents in the bound viewer output.
pub fn bs_bound_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b580,
        crate::nimain::extra_data::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let add = |e: &mut Engine, text: u32| {
        e.with_stack(4, |e, slot| {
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
        });
    };
    let class_name = e.global::<u32>(BS_BOUND_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(class_name)); registers class_name).u32();
    add(e, text);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(this.addr() + CENTER),crate::word_as(CENTER_NAME)); registers this.addr() + CENTER, CENTER_NAME)
        .u32();
    add(e, text);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(this.addr() + EXTENTS),crate::word_as(EXTENTS_NAME)); registers this.addr() + EXTENTS, EXTENTS_NAME)
        .u32();
    add(e, text);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c5_4e90, bs_bound_register_streamables(Ptr, Ptr)-> u32),
        entry!(0x00c5_4ec0, bs_bound_save_binary(Ptr, Ptr)),
        entry!(0x00c5_4f00, bs_bound_is_equal(Ptr, Ptr)-> u8),
        entry!(0x00c5_50f0, bs_bound_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c5_5320, fn_00c55320(Ptr)-> u32),
        entry!(0x00c5_4e70, fn_00c54e70(Ptr, Ptr)),
        entry!(0x00c5_4e30, bs_bound_load_binary(Ptr, Ptr)),
        entry!(0x00c5_5010, fn_00c55010()-> u32),
        entry!(0x00c5_5170, fn_00c55170(Ptr)-> u32),
        entry!(0x00c5_5200, fn_00c55200()),
        entry!(0x00c5_52a0, fn_00c552a0()),
        entry!(0x00c5_5330, bs_bound_scalar_deleting_destructor(Ptr, u32)-> Ptr),
    ]
}
