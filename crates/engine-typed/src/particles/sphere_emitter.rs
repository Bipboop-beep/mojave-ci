//! `NiPSysSphereEmitter`'s functions other than its `ComputeVolumeInitialPositionAndVelocity`
//! (already native): the deleting destructor and RTTI, the clone, the creation function, the stream
//! load and save, equality and viewer strings.
//!
//! **Floats.** Copies and comparisons only: the radius is re-stored through the x87 (`FLD`/`FSTP`),
//! quieting a signalling NaN, and compared as a float (NaN unequal).

use super::shared::{push_viewer_string, stream_read, stream_write};
use super::volume_emitter;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysSphereEmitter`'s `m_fEmitterRadius` (Xbox PDB), +0x58.
const RADIUS: u32 = 0x58;
/// The class's vtable and `NiRTTI` record.
const VTABLE: u32 = 0x010b_d974;
const RTTI: u32 = 0x0120_2510;
/// `NiGetViewerString` (`00a7d330`) and its float overload (`00a7d550`), and "Radius".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const RADIUS_NAME: u32 = 0x0101_5a9c;

/// The inlined constructor: the volume emitter part, the radius 0 and the vtable.
fn construct(e: &mut Engine, block: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1af0,
        super::volume_emitter::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block + RADIUS, 0);
    e.mem.set_u32(block, VTABLE);
    Ptr::new(block)
}

// Typed from 00c20020
/// `NiPSysSphereEmitter::_scalar_deleting_destructor_`: the destructor body, then, with bit 0 of
/// `flags`, the sized delete of 0x5c bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1750,
        super::modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x5cu32)
        );
    }
    this
}

// Typed from 00c1fe10
/// `NiPSysSphereEmitter::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c1ffa0
/// `NiPSysSphereEmitter::CreateClone`: 0x5c bytes constructed as a sphere emitter (null when the
/// allocation fails, then used anyway as the exe does), the emitter members copied, the radius
/// copied (quieted). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5cu32)
    );
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        construct(e, block)
    };
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1b10,
        super::volume_emitter::copy_members(e, this, clone, process)
    );
    let radius = super::data::quiet(e.mem.u32(this.addr() + RADIUS));
    e.mem.set_u32(clone.addr() + RADIUS, radius);
    clone
}

// Typed from 00c1fff0
/// The class's creation function: 0x5c bytes constructed as a sphere emitter, or null.
pub fn factory(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5cu32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block)
}

// Typed from 00c20040
/// `NiPSysSphereEmitter::LoadBinary`: the volume-emitter part, then the radius, four bytes from
/// the stream's input file (the count word in the argument slot).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b20,
        volume_emitter::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_read(e, stream.addr(), this.addr() + RADIUS, 4, 4, count.addr());
    });
}

// Typed from 00c1fde0
/// `NiPSysSphereEmitter::IsEqual`: the volume-emitter comparison, then the radii (NaN unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1b80,
        volume_emitter::is_equal(e, this, other)
    ) {
        return false;
    }
    e.mem.f32(other.addr() + RADIUS) == e.mem.f32(this.addr() + RADIUS)
}

// Typed from 00c20080
/// `NiPSysSphereEmitter::SaveBinary`: the volume-emitter part, then the radius through the
/// stream's output (the count word in the argument slot).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b60,
        volume_emitter::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_write(e, stream.addr(), this.addr() + RADIUS, 4, count.addr());
    });
}

// Typed from 00c200c0
/// `NiPSysSphereEmitter::GetViewerStrings`: the volume-emitter strings, then the class name and
/// "Radius" with the radius (quieted).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1db0,
        volume_emitter::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    let radius = super::data::quiet(e.mem.u32(this.addr() + RADIUS));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![RADIUS_NAME, radius])
        .u32();
    push_viewer_string(e, strings, text);
}
