//! `BSShaderPPLightingProperty`-derived class (`010b9910`) methods the linker placed in
//! `run_00bb4520`: the constructor and destructor, the RTTI getter, the create function, the pass
//! list set-up and the small vtable jumps.
//!
//! The class is 0x108 bytes: the base `BSShaderPPLightingProperty`'s fields, then its own pass at
//! +0x100. Floats: one compare of a float with 0.0, exact in `f64`.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The class's vtable (`010b9910`) and RTTI record (`012007b0`).
const VTABLE: u32 = 0x010b_9910;
const RTTI: u32 = 0x0120_07b0;
/// The class's own pass word (+0x100).
const OWN_PASS: u32 = 0x100;
/// The pass list's maker (`00ba97b0`) at +0x50, and `RenderPassArray::Add` (`00ba9ee0`).
const PASSES: u32 = 0x50;
/// The flags word at +0x20 (bit 1 read).
const FLAGS: u32 = 0x20;

// Typed from 00bb4520
/// The default constructor: the base constructor, the vtable, then the pass at +0x100 cleared.
/// Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6f50,
        crate::shader::lighting_textures::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OWN_PASS, 0);
    this
}

// Typed from 00bb44f0
/// A vtable entry: a jump to `00b68dc0` with the same `this` and word.
pub fn jump_68dc0(e: &mut Engine, this: Ptr, word: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_8dc0,
        crate::shader::lighting_textures::load(e, crate::word_as(this), crate::word_as(word))
    );
}

// Typed from 00bb4500
/// A vtable entry: a jump to `00b667e0` with the same `this` and word; answers its bool.
pub fn jump_667e0(e: &mut Engine, this: Ptr, word: u32) -> bool {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_67e0,
        crate::shader::lighting_links::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    )
}

// Typed from 00bb4510
/// A vtable entry: a jump to `BSShaderPPLightingProperty::PostLinkObject` with the same `this`
/// and word.
pub fn post_link_object(e: &mut Engine, this: Ptr, word: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_8fe0,
        crate::shader::lighting_textures::post_link(e, crate::word_as(this), crate::word_as(word))
    );
}

// Typed from 00bb45b0
/// The destructor: the vtable, then the base `BSShaderPPLightingProperty` destructor.
pub fn destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_7380,
        crate::shader::lighting_textures::destroy(e, crate::word_as(this))
    );
}

// Typed from 00bb45c0
/// A vtable entry (`ECX` unread): answers the address `012007b0`.
pub fn rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00bb45d0
/// The creator the stream's registration holds, no arguments: 0x108 bytes allocated; when that
/// succeeds the constructor's body runs on them. Answers the block or null.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x108u32)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00bb_4520, construct(e, Ptr::new(block)));
    block
}

// Typed from 00bb5c90
/// One word (a geometry): answers 0 when 0.0 is below the float at +0xe0 (a NaN goes on). Else
/// makes the pass list at +0x50; when it is empty, adds one pass for the geometry: by whether the
/// geometry's +0xb8 block has +0x28 set, bit 9 of its +0x9c block's `u16` +0x18 (false without
/// one) and bit 1 of the flags at +0x20: 0x2ec/0x2ed, 0x2e6/0x2e7 with +0x28; 0x2e0/0x2e1,
/// 0x2da/0x2db without. Answers the pass list.
pub fn setup_passes(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    let value = f64::from(f32::from_bits(e.mem.u32(base + 0xe0)));
    if 0.0 < value {
        return 0;
    }
    let block = e.mem.u32(geometry + 0x9c);
    let mut bit9 = false;
    if block != 0 {
        bit9 = (e.mem.u16(block + 0x18) >> 9) & 1 != 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let set = e.mem.u32(data + 0x28) != 0;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_97b0,
        crate::shader::pass_list::ensure_water_fog(e, crate::word_as(base), 1u32)
    );
    let list = e.mem.u32(base + PASSES);
    if e.mem.u32(list + 0x10) != 0 {
        return e.mem.u32(base + PASSES);
    }
    let bit1 = e.mem.u8(base + FLAGS) & 2 != 0;
    let pass: u32 = match (set, bit9, bit1) {
        (true, true, true) => 0x2ed,
        (true, true, false) => 0x2ec,
        (true, false, true) => 0x2e7,
        (true, false, false) => 0x2e6,
        (false, true, true) => 0x2e1,
        (false, true, false) => 0x2e0,
        (false, false, true) => 0x2db,
        (false, false, false) => 0x2da,
    };
    typed_call!(
        super::FAMILY,
        0x00ba_9ee0,
        super::pass_list::add(e, list, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    e.mem.u32(base + PASSES)
}

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// The thread block's allocation context (+0x2b4).
const TLS_CONTEXT: u32 = 0x2b4;
/// `iShader` +0x58, `iShaderPropertyType` +0x1c, the depth bias +0x5c and the first flags word
/// +0x20.
const SHADER: u32 = 0x58;
const SHADER_PROPERTY_TYPE: u32 = 0x1c;
const DEPTH_BIAS: u32 = 0x5c;
const FLAGS0: u32 = 0x20;

// Typed from 00bb4540
/// The constructor that takes an object, one word: the base constructor, the vtable, the
/// object's vtable slot +0xcc with `this`, then `iShader` 0x1d and `iShaderPropertyType` 0xc.
/// Answers `this`.
pub fn construct_with_object(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6f50,
        crate::shader::lighting_textures::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.vcall(object, 0xcc, &args![this]);
    e.mem.set_u32(this.addr() + SHADER, 0x1d);
    e.mem.set_u32(this.addr() + SHADER_PROPERTY_TYPE, 0xc);
    this
}

// Typed from 00bb4650
/// The scalar deleting destructor: the vtable, the base destructor, then the 0x108-byte free
/// when bit 0 of `flags` is set. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_7380,
        crate::shader::lighting_textures::destroy(e, crate::word_as(this))
    );
    if super::low8(flags) & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x108u32)
        );
    }
    this
}

// Typed from 00bb4680
/// `CreateClone`, one word (the process): with the thread's allocation context at 0x28 (put back
/// at the end), a 0x108-byte object through the base constructor, this class's vtable and the
/// pass at +0x100 cleared (0 when the allocation fails), then the base member copy into it
/// (which still runs for a null clone). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, 0x28);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x108u32)
    );
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_6f50,
            crate::shader::lighting_textures::construct(e, crate::word_as(block))
        );
        e.mem.set_u32(block, VTABLE);
        e.mem.set_u32(block + OWN_PASS, 0);
        Ptr::new(block)
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_65d0,
        crate::shader::lighting_slots::copy_and_apply(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    clone
}

// Typed from 00bb5dd0
/// The class's single pass for `geometry`, made once and kept at +0x100: 0 when bit 26 or 27 of
/// the first flag word is set; otherwise the kept pass, or a new 0x10-byte `RenderPass` from the
/// memory manager for `geometry` (pass 0x1da with bit 1 of the flags and vertex colours on the
/// geometry data, 0x1d9 with bit 1 only, 0x1d8 with colours only, else 0x1d7; first pass, no
/// lights), stored and answered (a failed allocation stores and answers 0).
pub fn own_pass(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let flags = e.mem.u32(this.addr() + FLAGS0);
    if flags & 0x0400_0000 != 0 || flags & 0x0800_0000 != 0 {
        return 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let colours = e.mem.u32(data + 0x28) != 0;
    if e.mem.u32(this.addr() + OWN_PASS) != 0 {
        return e.mem.u32(this.addr() + OWN_PASS);
    }
    let pass_enum: u32 = match (super::low8(flags) & 2 != 0, colours) {
        (true, true) => 0x1da,
        (true, false) => 0x1d9,
        (false, true) => 0x1d8,
        (false, false) => 0x1d7,
    };
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if block == 0 {
        e.mem.set_u32(this.addr() + OWN_PASS, 0);
        return e.mem.u32(this.addr() + OWN_PASS);
    }
    let pass = typed_call!(super::FAMILY, 0x00ba_8ec0, super::pass_list::construct_pass(e, crate::word_as(block), geometry, crate::word_as(pass_enum), crate::word_as(1u32), 0u8, 0u32); words block, geometry, pass_enum, 1u32, 0u32, 0u32).addr();
    e.mem.set_u32(this.addr() + OWN_PASS, pass);
    pass
}

// Typed from 00bb5ff0
/// The class's `SetupGeometry` on `geometry`; with bit 19 of the first flag word set the depth
/// bias becomes 1.0; then the geometry's property 10, when it has one, goes to `00654640` on the
/// geometry. Answers what `SetupGeometry` answered.
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let set_up = engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_7a40, crate::shader::lighting_textures::setup_geometry(e, crate::word_as(this), crate::word_as(geometry)); registers this, geometry)
        .u8();
    if e.mem.u32(this.addr() + FLAGS0) & 0x0008_0000 != 0 {
        e.mem.set_u32(this.addr() + DEPTH_BIAS, 1.0f32.to_bits());
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(0xau32)
        )
    );
    if property != 0 {
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_4640,
            crate::facegen::unplaced_a_009::replace_property_holder(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
    }
    set_up != 0
}

const ARRAY_SET_SIZE: u32 = 0x0096_ad30;

// Typed from 00bb5fa0
/// `GetViewerStrings`, one word (the string array; `this` only passed in `ECX`): the base's
/// viewer strings run, then the class name is added at the array's end (grown first when full).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_90d0,
        crate::shader::lighting_textures::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let rtti = e.mem.u32(RTTI);
    let string = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(rtti)); registers rtti).u32();
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let grow = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(grow.wrapping_add(index))
            )
        );
    }
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), string);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(index),
                crate::word_as(element.addr())
            )
        );
    });
}
