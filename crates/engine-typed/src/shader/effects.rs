//! Image-space effects: the constructors and destructors of an effect and of a shader property, the
//! effect's `Setup` and `UpdateParams`, its pass selection and fog constants, and the passes' walk.
//!
//! Floats: the fog constants and the reciprocal sizes do the exe's operations in its order over
//! [`Real`], so each rounds as the running thread's x87 does; the copies through the x87 stack are
//! `x87_quiet_bits`, which quiets a signalling NaN as `FLD`/`FSTP` does.

use crate::scene::{self, frame};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

const EFFECT_VTABLE: u32 = 0x010b_895c;
/// The shader property's vtable (`010b8488`), `FreeRenderPasses` (`00baa000`) and the base
/// destructor (`00a5c240`).
const PROPERTY_VTABLE: u32 = 0x010b_8488;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The memory manager's allocate (`00aa3e40`, `thiscall` on the manager, one word).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const TWO_TO_32: u32 = 0x0109_9378;

/// Element `index` of the `NiTPrimitiveArray` at `array` set to `value` through `00ba3aa0`
/// (the word in a local).
pub(super) fn set_at(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                crate::word_as(index),
                crate::word_as(local.addr())
            )
        );
    });
}

// Typed from 00baa160
/// An image-space effect's constructor: the base constructor, then the vtable. Answers `this`.
pub fn effect_new(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), EFFECT_VTABLE);
    this
}

// Typed from 00baa0e0
/// A shader property's destructor: stores the vtable, clears +0x20 and +0x24, frees the render
/// passes and runs the base destructor.
pub fn property_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PROPERTY_VTABLE);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a000,
        crate::shader::pass_list::free_lists(e, crate::word_as(base))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c240, crate::nimain::object_net::destruct(e, crate::word_as(base)); registers base);
}

// Typed from 00baa180
/// The destructor of the effect [`effect_new`] builds: stores the vtable; the first effect
/// parameter (+0x1c) is deleted through its slot +0 with 1 (tested twice) and its element set to
/// null; then the effect's own destructor.
pub fn effect_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, EFFECT_VTABLE);
    delete_parameters(e, base, 1);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

pub(super) fn effect_and_param(e: &Engine, base: u32, index: u32) -> (u32, u32) {
    let effect = e.mem.u32(e.mem.u32(base + 0xc).wrapping_add(4 * index));
    let param = e.mem.u32(e.mem.u32(base + 0x1c).wrapping_add(4 * index));
    (if effect == 0x6c { 0 } else { effect }, param)
}

pub(super) fn delete_parameters(e: &mut Engine, base: u32, count: u32) {
    for index in 0..count {
        let element = e.mem.u32(base + 0x1c).wrapping_add(4 * index);
        if e.mem.u32(element) != 0 {
            let param = e.mem.u32(element);
            if param != 0 {
                e.vcall(param, 0, &args![1u32]);
            }
            set_at(e, base + 0x18, index, 0);
        }
    }
}

// Typed from 00baa220
/// The effect's scalar deleting destructor: [`effect_destroy`], then the memory freed when bit 0
/// of `flags` is set. Answers `this`.
pub fn effect_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ba_a180, effect_destroy(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00baa140
/// The shader property's scalar deleting destructor: [`property_destroy`], then the 0x60-byte
/// free when bit 0 of `flags` is set. Answers `this`.
pub fn property_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ba_a0e0, property_destroy(e, this));
    if super::low8(flags) & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x60u32)
        );
    }
    this
}

fn size_arrays(e: &mut Engine, base: u32, textures: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 1)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, Ptr::new(base + 0x28), textures)
    );
}

fn single_parameter(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    let param = if block != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(param), 0, 1)
    );
    param
}

// Typed from 00baa240
/// The effect's `Setup` slot: sizes the arrays to 1 and `pTextures` to 2; one 0x88-byte parameter
/// (constructed on a block) with `InitConstantMap(0, 1)`, pixel constant 0 = (1, 1, 1, 1) and
/// render state 0xa8 = 0x0f, stored as parameter 0; input 0 is texture 1 (filter 0) and effect 0
/// the manager's +0xc0.
pub fn effect_setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    size_arrays(e, base, 2);
    let param = single_parameter(e);
    let one = 0x3f80_0000u32;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(one),
            crate::word_as(one),
            crate::word_as(one),
            crate::word_as(one)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a8d0,
        crate::shader::effect_parameters::set_entry(e, crate::word_as(param), 0xa8, 0xf)
    );
    set_at(e, base + 0x18, 0, param);
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0u32, 1u32, 0u32)
    );
    let effect = e.mem.u32(e.mem.u32(manager + 8) + 0xc0);
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0u32,
            crate::word_as(effect),
            crate::word_as(param),
            0u32
        )
    );
}

const REFRACTION_VTABLE: u32 = 0x010b_c560;
const TEXTURE_MANAGER: u32 = 0x011f_91a8;
const BORROW_FLAG: u32 = 0x011b_f400;

// Typed from 00bd93d0
pub fn refraction_new(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), REFRACTION_VTABLE);
    init_texture(e, this.addr() + 0x58);
    this
}

pub(super) fn init_texture(e: &mut Engine, texture: u32) {
    for offset in 0..3 {
        e.mem.set_u8(texture + offset, 0);
    }
    for offset in [4, 8, 12] {
        e.mem.set_u32(texture + offset, 0);
    }
}

fn return_normals(e: &mut Engine, normals: Ptr) {
    let manager = e.mem.u32(TEXTURE_MANAGER);
    let rendered = typed_call!(
        scene::FAMILY,
        0x00ba_3770,
        frame::rendered_texture_of(e, normals)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_da10,
        crate::shader::texture_pool::give_back(
            e,
            crate::word_as(manager),
            crate::word_as(rendered)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_38b0,
        crate::shader::effect_texture::clear(e, crate::word_as(normals))
    );
}

// Typed from 00bd9160
pub fn refraction_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REFRACTION_VTABLE);
    delete_parameters(e, this.addr(), 1);
    let normals = this.byte_add(0x58);
    if engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(normals))
    ) != 0
    {
        return_normals(e, normals);
    }
    typed_call!(
        scene::FAMILY,
        0x00ba_3a00,
        frame::image_space_texture_destruct(e, normals)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(this))
    );
}

// Typed from 00bd9400
pub fn refraction_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bd_9160, refraction_destroy(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00bd9230
pub fn has_normals(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(this.addr() + 0x58))
        ) != 0,
    )
}

// Typed from 00bd9380
pub fn normals_texture(e: &mut Engine, this: Ptr, create: bool) -> u32 {
    let normals = this.byte_add(0x58);
    if engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(normals))
    ) == 0
        && create
    {
        let manager = e.mem.u32(TEXTURE_MANAGER);
        e.mem.set_u32(BORROW_FLAG, 0);
        let argument = e.mem.u32(0x011f_4748);
        let borrowed = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(manager),
                crate::word_as(argument),
                0x1f,
                0,
                0,
                0
            )
        );
        typed_call!(
            scene::FAMILY,
            0x00ba_37a0,
            frame::set_texture(e, normals, borrowed)
        );
        e.mem.set_u32(BORROW_FLAG, 1);
    }
    typed_call!(
        scene::FAMILY,
        0x00ba_3770,
        frame::rendered_texture_of(e, normals)
    )
}

fn refraction_constants(e: &Engine, source: u32) -> [u32; 4] {
    [0, 4, 8, 12]
        .map(|offset| engine_core::x87::x87_quiet_bits(e.mem.u32(source.wrapping_add(offset))))
}

// Typed from 00bd9420
pub fn refraction_setup(e: &mut Engine, this: Ptr, manager: u32, _unused: u32) {
    size_arrays(e, this.addr(), 3);
    let param = single_parameter(e);
    let [x, y, z, w] = refraction_constants(e, 0x011f_a0c0);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(w)
        )
    );
    setup_pair(e, this, manager, param, 0, 0xa4);
}

// Typed from 00c04730
pub fn menu_setup(e: &mut Engine, this: Ptr, manager: u32, _unused: u32) {
    let base = this.addr();
    size_arrays(e, base, 3);
    let texture = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if texture != 0 {
        init_texture(e, texture);
    }
    e.mem.set_u32(base + 0x58, texture);
    if e.mem.u8(0x011f_941e) == 0 {
        e.with_stack(4, |e, local| {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, Ptr::new(0x010b_ca84), crate::word_as(1u32), crate::word_as(local), crate::word_as(0u32), crate::word_as(0u32)); words 0x010b_ca84u32, 1u32, local, 0u32, 0u32);
            let loaded = e.mem.u32(local.addr());
            let texture = e.mem.u32(base + 0x58);
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_37f0,
                crate::shader::effect_texture::set_texture(
                    e,
                    crate::word_as(texture),
                    crate::word_as(loaded)
                )
            );
            let held = e.mem.u32(local.addr());
            if held != 0 {
                super::bs_shader::release_reference(e, held);
            }
        });
    }
    typed_call!(
        scene::FAMILY,
        0x00ba_3aa0,
        frame::texture_array_set_at(e, this.byte_add(0x28), 2u32, this.byte_add(0x58))
    );
    let param = single_parameter(e);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    setup_pair(e, this, manager, param, 1, 0xc4);
}

fn setup_pair(e: &mut Engine, this: Ptr, manager: u32, param: u32, filter: u32, offset: u32) {
    set_at(e, this.addr() + 0x18, 0, param);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        set_two_inputs(e, this, 0, 1, 2, filter, 0)
    );
    let effect = e.mem.u32(e.mem.u32(manager + 8) + offset);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        set_effect_words(e, this, 0, effect, param, 0)
    );
}

// Typed from 00bd9240
pub fn refraction_update(e: &mut Engine, this: Ptr, _unused: u32) -> bool {
    let manager = e.mem.u32(0x011f_91ac);
    let [x, y, z, w] = refraction_constants(e, manager.wrapping_add(0x2f8));
    let param = e.mem.u32(e.mem.u32(this.addr() + 0x1c));
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(w)
        )
    );
    true
}

// Typed from 00bd92b0
pub fn refraction_render(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    _unused: u32,
) {
    let base = this.addr();
    if e.mem.u8(base + 5) != 0 {
        let changed = e.vcall(base, 0x1c, &args![third]).u8();
        e.mem.set_u8(base + 5, changed);
    }
    let effect = e.mem.u32(e.mem.u32(base + 0xc));
    // The cast to the shader base leaves a null effect at the subobject offset.
    let shader = Ptr::new(if effect == 0 { 0x6c } else { effect });
    let textures = e.mem.u32(base + 0x2c);
    let params = e.mem.u32(base + 0x1c);
    let input = e.mem.u32(textures);
    let param = e.mem.u32(params);
    let bind = |e: &mut Engine, index: u32, texture: u32| {
        typed_call!(
            scene::FAMILY,
            0x00ba_3cb0,
            frame::effect_set_texture(e, shader, index, texture, 0)
        );
    };
    bind(e, 0, input);
    let input = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
    bind(e, 1, input);
    let normals = this.byte_add(0x58);
    bind(e, 2, normals.addr());
    e.vcall(shader.addr(), 4, &args![first, second, param, 1u32]);
    for index in 0..3 {
        bind(e, index, 0);
    }
    return_normals(e, normals);
}

// Typed from 00baa210
/// Slot 6 of the effect's vtable: a tail jump to slot 6 (+0x18) of effect 0 of the array at +0xc;
/// its registers are this function's result. The uniform form takes `this`.
pub fn forward_to_effect_0(e: &mut Engine, a: &[u32]) -> engine_core::abi::Ret {
    let this: Ptr = Ptr::new(a[0]);
    let effect = e.mem.u32(e.mem.u32(this.addr() + 0xc));
    e.vcall(effect, 0x18, &args![])
}

/// `1 / size`, the size read unsigned (`FILD`, plus 2^32 when negative), stored as a `float`:
/// the exe's arithmetic in its order, each step rounded as the running thread's x87 does.
fn reciprocal_size(e: &Engine, size: u32) -> u32 {
    let main = crate::native::float_precision();
    let mut value = f64::from(size as i32);
    if (size as i32) < 0 {
        let two_to_32 = f64::from(f32::from_bits(e.mem.u32(TWO_TO_32)));
        value = if main {
            crate::native::round_to_24_bits((x87_step(value) + two_to_32).value())
        } else {
            (x87_step(value) + two_to_32).value()
        };
    }
    let quotient = (x87_step(1.0) / value).value();
    let quotient = if main {
        crate::native::round_to_24_bits(quotient)
    } else {
        quotient
    };
    engine_core::x87::x87_quiet_bits(crate::native::to_float(quotient).to_bits())
}

// Typed from 00baa330
/// Slot 7 of the effect's vtable (`UpdateParams`), one unread word: with T the texture of
/// `pTextures[1]`, parameter 0 takes pixel constant 0 = (1 / T's slot +0x94, 1 / T's slot +0x98,
/// 0, 0), the slots asked +0x98 first and their answers read unsigned. Answers true.
pub fn update_params(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let param = e.mem.u32(e.mem.u32(base + 0x1c));
    let holder = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
    let texture = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let second = e.vcall(texture, 0x98, &args![]).u32();
    let second = reciprocal_size(e, second);
    let first = e.vcall(texture, 0x94, &args![]).u32();
    let first = reciprocal_size(e, first);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 00baa3c0
/// Gives each of the 0x2c passes at +0x6c to +0x118 to the object's vtable slot +0x128.
pub fn pass_each(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..0x2cu32 {
        let pass = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![pass]);
    }
}

/// `pairs` inputs allocated in one block (`8 * pairs` bytes), input `i` taking `textures[i]` and
/// `filters[i]`, then stored at `index` of the array at `this + 0x38` through a local holding the
/// block's address.
fn set_inputs(e: &mut Engine, this: Ptr, index: u32, textures: &[u32], filters: &[u32]) {
    let count = u32::try_from(textures.len()).expect("a small input list");
    let size = 8 * count;
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    for (i, (texture, filter)) in textures.iter().zip(filters).enumerate() {
        let i = u32::try_from(i).expect("a small input list");
        e.mem.set_u32(block + 8 * i, *texture);
        e.mem.set_u32(block + 8 * i + 4, *filter);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), block);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                Ptr::new(this.addr() + 0x38),
                index,
                Ptr::new(local.addr())
            )
        );
    });
}

// Typed from 00ba3b10
/// `thiscall(effect, index, texture, filter)`: one input for the effect's input `index`.
pub fn set_one_input(e: &mut Engine, this: Ptr, index: u32, texture: u32, filter: u32) {
    set_inputs(e, this, index, &[texture], &[filter]);
}

// Typed from 00ba3b50
/// `thiscall(effect, index, texture 0, texture 1, filter 0, filter 1)`: two inputs for the
/// effect's input `index`, the two textures first, then the two filter modes.
pub fn set_two_inputs(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    texture_0: u32,
    texture_1: u32,
    filter_0: u32,
    filter_1: u32,
) {
    set_inputs(
        e,
        this,
        index,
        &[texture_0, texture_1],
        &[filter_0, filter_1],
    );
}

// Typed from 00ba3ba0
#[allow(clippy::too_many_arguments)]
/// `thiscall(effect, index, three textures, three filters)`: three inputs for the effect's input
/// `index`.
pub fn set_three_inputs(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    texture_0: u32,
    texture_1: u32,
    texture_2: u32,
    filter_0: u32,
    filter_1: u32,
    filter_2: u32,
) {
    set_inputs(
        e,
        this,
        index,
        &[texture_0, texture_1, texture_2],
        &[filter_0, filter_1, filter_2],
    );
}

// Typed from 00ba3c00
#[allow(clippy::too_many_arguments)]
/// `thiscall(effect, index, four textures, four filters)`: four inputs for the effect's input
/// `index`.
pub fn set_four_inputs(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    texture_0: u32,
    texture_1: u32,
    texture_2: u32,
    texture_3: u32,
    filter_0: u32,
    filter_1: u32,
    filter_2: u32,
    filter_3: u32,
) {
    set_inputs(
        e,
        this,
        index,
        &[texture_0, texture_1, texture_2, texture_3],
        &[filter_0, filter_1, filter_2, filter_3],
    );
}

// Typed from 00ba3c70
/// `thiscall(effect, index, effect word, parameter, output)`: stores them at `index` of the
/// arrays at +0x08, +0x18 and +0x48 (the exe passes the addresses of its three stack arguments;
/// here three consecutive words on the stack).
pub fn set_effect_words(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    effect: u32,
    parameter: u32,
    output: u32,
) {
    let base = this.addr();
    e.with_stack(0xc, |e, words| {
        let words = words.addr();
        e.mem.set_u32(words, effect);
        e.mem.set_u32(words + 4, parameter);
        e.mem.set_u32(words + 8, output);
        for (array, value) in [
            (base + 0x8, words),
            (base + 0x18, words + 4),
            (base + 0x48, words + 8),
        ] {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    Ptr::new(array),
                    index,
                    Ptr::new(value)
                )
            );
        }
    });
}
