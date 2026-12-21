//! `BSDistantTreeShaderProperty`'s methods the linker placed in its source unit: its RTTI
//! getter, `CreateClone`, the instance filler, the create function, the deleting destructor,
//! `GetRenderPasses` and `GetViewerStrings`.
//!
//! The class is 0x68 bytes on PC: the base `BSShaderProperty`'s fields at its own offsets, then
//! `uiInstanceCount` +0x60 and `pInstancesA` +0x64. An instance is 0x20 bytes (`InstanceData`:
//! position +0, `fScale` +0xc, `fzrot1` +0x10, `fzrot2` +0x14).
//!
//! Floats: the instance filler stores the exe's float copies (through the x87 stack) and the
//! `sin`/`cos` results the C runtime answers as doubles; `GetRenderPasses`' alpha product is one
//! x87 multiply over [`Real`]. Each rounds as the running thread's x87 does.

use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The RTTI record (`012007c8`) and the vtable (`010b9c40`).
const RTTI: u32 = 0x0120_07c8;
const VTABLE: u32 = 0x010b_9c40;
/// `BSShaderNoLightingProperty::ms_RTTI` (`011fa05c`), whose name the viewer strings add.
const NO_LIGHTING_RTTI: u32 = 0x011f_a05c;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `GetViewerStrings` (`00ba9890`), `NiGetViewerString` (`00a7d330`) and the string array's
/// grow (`0096ad30`) and set (`0096ae90`).
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;

/// `BSShaderProperty`'s fields this file reads: `fFadeAlpha` +0x2c, `iLastRenderPassState`
/// +0x38, `pRenderPassList` +0x3c, `pSilhouettePassList` +0x54.
const FADE_ALPHA: u32 = 0x2c;
const LAST_RENDER_PASS_STATE: u32 = 0x38;
const RENDER_PASS_LIST: u32 = 0x3c;
const SILHOUETTE_PASS_LIST: u32 = 0x54;
/// `pInstancesA` +0x64.
const INSTANCES: u32 = 0x64;

/// 0x68 bytes from `00aa13e0` constructed as the class, or null when the allocation gave none.
fn new_distant_tree(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x68u32)
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_7170,
        crate::shader::distant_tree_property::construct(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 00bb7200
/// `GetRTTI` (vtable slot +8): the RTTI record `012007c8`.
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 00bb7210
/// `CreateClone` (slot +0x48), one word (the cloning process): a new distant-tree property (null
/// when the allocation gave none) gets `BSShaderProperty`'s members. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let clone = new_distant_tree(e);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    clone
}

/// `FLD`/`FSTP` of a float: the exe's copy, which quiets a signalling NaN.
fn copy(bits: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(bits)
}

// Typed from 00bb7290
/// Six words (an instance index, the position, an angle and a scale): fills instance `index` of
/// `pInstancesA` with the position, the scale (+0xc), and the angle's cosine (+0x10) and sine
/// (+0x14) from the C runtime, each stored as a float.
#[allow(clippy::too_many_arguments)]
pub fn fill_instance(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    x: f32,
    y: f32,
    z: f32,
    angle: f32,
    scale: f32,
) {
    let base = this.addr();
    let offset = index << 5;
    let put = |e: &mut Engine, field: u32, bits: u32| {
        let instances = e.mem.u32(base + INSTANCES);
        e.mem
            .set_u32(instances.wrapping_add(offset).wrapping_add(field), bits);
    };
    put(e, 0, copy(x.to_bits()));
    put(e, 4, copy(y.to_bits()));
    put(e, 8, copy(z.to_bits()));
    put(e, 0xc, copy(scale.to_bits()));
    let angle = engine_core::x87::x87_load32(angle.to_bits());
    let cosine = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f70,
        crate::crt::trig::ci_cos(e, angle)
    );
    put(e, 0x10, copy(crate::native::to_float(cosine).to_bits()));
    let sine = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_a0a0,
        crate::crt::trig::ci_sin(e, angle)
    );
    put(e, 0x14, copy(crate::native::to_float(sine).to_bits()));
}

// Typed from 00bb7300
/// The create function the stream's registration records: a new property, or null when the
/// allocation gave none.
pub fn create_object(e: &mut Engine) -> u32 {
    new_distant_tree(e)
}

// Typed from 00bb7370
/// The scalar deleting destructor (slot 0), one word (the flags): the vtable; `pInstancesA` given
/// back to the memory manager; the shader property's destructor body; with bit 0 of the flags the
/// 0x68 bytes freed. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let instances = e.mem.u32(base + INSTANCES);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instances]);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(base))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(base), 0x68u32)
        );
    }
    this
}

fn alpha_body<R: Real>(e: &mut Engine, geometry: u32, fade: u32) -> u32 {
    let modifier = e.mem.u32(geometry.wrapping_add(0xa4));
    let alpha = if modifier != 0 {
        R::load(e.mem.u32(modifier + 0x3c)) * R::load(fade)
    } else {
        R::load(fade)
    };
    engine_core::x87::x87_quiet_bits(alpha.store())
}

// Typed from 00bb73f0
/// `GetRenderPasses` (slot +0xa0), six words: null for state 7. Unless the geometry is at -0x9c,
/// the alpha is set to `fFadeAlpha` times the geometry's +0xa4 object's float +0x3c (when there
/// is one). For state 0xf the silhouette list gets pass 0x237 when empty (its first pass's
/// byte +6 cleared) and is answered. Otherwise, when the key (`state << 8 | word`) differs from
/// the last state, the pass list is made, emptied and given pass 0x236 (its first pass's byte +6
/// set to 10), and the key kept; the pass list is answered.
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    state_word: u32,
    _unused_2: u32,
    state: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let base = this.addr();
    let key = (state << 8) | state_word;
    if state == 7 {
        return 0;
    }
    if geometry.wrapping_add(0x9c) != 0 {
        let fade = e.mem.u32(base + FADE_ALPHA);
        let alpha = if crate::native::float_precision() {
            alpha_body::<f32>(e, geometry, fade)
        } else {
            alpha_body::<f64>(e, geometry, fade)
        };
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_8ab0,
            crate::shader::accumulator::set_alpha(e, crate::word_as(this), crate::word_as(alpha))
        );
    }
    if state == 0xf {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_9820,
            crate::shader::pass_list::ensure_silhouette(e, crate::word_as(this), 1u32)
        );
        let list = e.mem.u32(base + SILHOUETTE_PASS_LIST);
        if e.mem.u32(list.wrapping_add(0x10)) == 0 {
            typed_call!(
                super::FAMILY,
                0x00ba_9ee0,
                super::pass_list::add(
                    e, list, geometry, 0x237u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32
                )
            );
            let list = e.mem.u32(base + SILHOUETTE_PASS_LIST);
            let first = e.mem.u32(e.mem.u32(list.wrapping_add(4)));
            e.mem.set_u8(first.wrapping_add(6), 0);
        }
        return e.mem.u32(base + SILHOUETTE_PASS_LIST);
    }
    if e.mem.u32(base + LAST_RENDER_PASS_STATE) != key {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_95e0,
            crate::shader::accumulator::check_create_pass_array(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        e.mem.set_u32(list.wrapping_add(0x10), 0);
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        typed_call!(
            super::FAMILY,
            0x00ba_9ee0,
            super::pass_list::add(e, list, geometry, 0x236u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        let first = e.mem.u32(e.mem.u32(list.wrapping_add(4)));
        e.mem.set_u8(first.wrapping_add(6), 10);
        e.mem.set_u32(base + LAST_RENDER_PASS_STATE, key);
    }
    e.mem.u32(base + RENDER_PASS_LIST)
}

// Typed from 00bb74e0
/// `GetViewerStrings` (slot +0x60), one word (the string array): the base's strings run; then the
/// viewer string of the name at `BSShaderNoLightingProperty`'s RTTI is added at the array's end
/// (grown by `m_usGrowBy` first when full).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(e, crate::word_as(this), strings)
    );
    let name = e.mem.u32(NO_LIGHTING_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), text);
        if size >= capacity {
            let grow = u32::from(e.mem.u16(strings + 0xe));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_ad30,
                crate::ai::run_0096ad00::fn_0096ad30(
                    e,
                    crate::word_as(strings),
                    crate::word_as(grow.wrapping_add(size))
                )
            );
        }
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(element)
            )
        );
    });
}
