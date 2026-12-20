//! BSShader: splatter property.
use super::layout::BSShaderProperty;
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `BSShaderBloodSplatterProperty` (Xbox PDB), using PC field offsets.
    pub struct BSShaderBloodSplatterProperty / BSShaderBloodSplatterPropertyImage: 0x70 {
        0x00 bytes_00: [u8; 96],
        0x60 spTexture0: u32,
        0x64 spTexture1: u32,
        0x68 TextureClampMode: u32,
        0x6c pfFadeAlpha: u32,
    }
}

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const BLOOD_SPLATTER_VTABLE: u32 = 0x010a_f8e8;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const POINTER_CONSTRUCT_006694E0: u32 = 0x0066_94e0;

const POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const PASS_LOG_011FEDD0: u32 = 0x011f_edd0;

const PASS_LOG_COUNT_011FF0F0: u32 = 0x011f_f0f0;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const RENDERED_TEXTURE_RTTI: u32 = 0x011f_4ac4;
pub type Splatter = BSShaderBloodSplatterProperty;

fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

pub(super) fn rtti_chain_has(e: &Engine, rtti: u32, wanted: u32) -> bool {
    let mut rtti = rtti;
    while rtti != 0 {
        if rtti == wanted {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}
// Typed from 00b81110
pub fn reset_clamp(e: &mut Engine, this: Ptr<Splatter>, mode: u32) {
    let value = if mode.wrapping_sub(3) != 0 { 3 } else { 0 };
    e.set(this, Splatter::TextureClampMode, value);
}

// Typed from 00b81130
pub fn destroy(e: &mut Engine, this: Ptr<Splatter>) {
    let base = this.addr();
    e.mem.set_u32(base, BLOOD_SPLATTER_VTABLE);
    for index in 0..2u32 {
        let slot = base + 0x60 + 4 * index;
        let texture = e.mem.u32(slot);
        if texture != 0 {
            release(e, texture);
            e.mem.set_u32(slot, 0);
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x60),
            4,
            crate::word_as(2u32),
            crate::word_as(POINTER_DESTRUCT_0045CEC0)
        )
    );
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(base))
    );
}

// Typed from 00b811f0
pub fn set_clamp(e: &mut Engine, this: Ptr<Splatter>, mode: u32) {
    e.set(this, Splatter::TextureClampMode, mode);
}

// Typed from 00b81200
pub fn construct(e: &mut Engine, this: Ptr<Splatter>) -> Ptr<Splatter> {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, BLOOD_SPLATTER_VTABLE);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x60,
            4u32,
            2u32,
            POINTER_CONSTRUCT_006694E0,
            POINTER_DESTRUCT_0045CEC0
        ],
    );
    e.set(this, Splatter::TextureClampMode, 0);
    e.set(this, Splatter::pfFadeAlpha, 0);
    let property: Ptr<BSShaderProperty> = this.cast();
    e.mem.set_i32(property.addr() + 0x58, 7);
    e.set(property, BSShaderProperty::unknown_1c, 0x17);
    this
}

// Typed from 00b81290
pub fn delete(e: &mut Engine, this: Ptr<Splatter>, flags: u8) -> Ptr<Splatter> {
    typed_call!(FAMILY, 0x00b8_1130, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x70)
        );
    }
    this
}

// Typed from 00b812b0
pub fn copy_members(e: &mut Engine, this: Ptr<Splatter>, clone: u32, process: u32) {
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    for index in 0..2u32 {
        let target = clone.wrapping_add(0x60 + 4 * index);
        let source = this.addr() + 0x60 + 4 * index;
        let old = e.mem.u32(target);
        if old == e.mem.u32(source) {
            continue;
        }
        if old != 0 {
            release(e, old);
        }
        let texture = e.mem.u32(source);
        e.mem.set_u32(target, texture);
        if texture != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![texture.wrapping_add(4)]);
        }
    }
    let mode = e.get(this, Splatter::TextureClampMode);
    e.mem.set_u32(clone.wrapping_add(0x68), mode);
}

// Typed from 00b81330
pub fn passes(
    e: &mut Engine,
    this: Ptr<BSShaderProperty>,
    geometry: u32,
    state_word: u32,
    _unused_2: u32,
    state_high: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let key = (state_high << 8) | state_word;
    if e.get(this, BSShaderProperty::iLastRenderPassState) != key {
        typed_call!(
            FAMILY,
            0x00ba_95e0,
            crate::shader::accumulator::check_create_pass_array(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        let list = e.get(this, BSShaderProperty::pRenderPassList);
        e.mem.set_u32(list.wrapping_add(0x10), 0);
        let list = e.get(this, BSShaderProperty::pRenderPassList);
        let second = e.mem.u32(this.addr() + 0x64) != 0;
        let pass = u32::from(second) + 0x2f0;
        typed_call!(
            FAMILY,
            0x00ba_9ee0,
            crate::shader::pass_list::add(
                e,
                crate::word_as(list),
                crate::word_as(geometry),
                crate::word_as(pass),
                1,
                0,
                0,
                0,
                0,
                0
            )
        );
        e.set(this, BSShaderProperty::iLastRenderPassState, key);
    }
    let count = e.mem.u32(PASS_LOG_COUNT_011FF0F0);
    if count.cast_signed() < 100 {
        let entry = PASS_LOG_011FEDD0.wrapping_add(count.wrapping_mul(8));
        e.mem.set_u32(entry, geometry);
        let list = e.get(this, BSShaderProperty::pRenderPassList);
        let passes = e.mem.u32(list.wrapping_add(4));
        let first = e.mem.u32(passes);
        e.mem.set_u32(entry.wrapping_add(4), first);
        e.mem
            .set_u32(PASS_LOG_COUNT_011FF0F0, count.wrapping_add(1));
    }
    e.get(this, BSShaderProperty::pRenderPassList)
}

// Typed from 00b813b0
pub fn visit_textures(e: &mut Engine, this: Ptr<Splatter>, callback: u32, data: u32) {
    for index in 0..2u32 {
        let slot = this.addr() + 0x60 + 4 * index;
        let texture = e.mem.u32(slot);
        if texture == 0 {
            continue;
        }
        let rtti = e.vcall(texture, 8, &args![]).u32();
        if !rtti_chain_has(e, rtti, SOURCE_TEXTURE_RTTI) {
            let texture = e.mem.u32(slot);
            if texture != 0 {
                let rtti = e.vcall(texture, 8, &args![]).u32();
                rtti_chain_has(e, rtti, RENDERED_TEXTURE_RTTI);
            }
        }
        let texture = e.mem.u32(slot);
        e.call(callback, &args![texture, 0u32, data]);
    }
}

// Typed from 00b81420
pub fn set_fade(e: &mut Engine, object: u32, fade_alpha: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, 0x18, &args![]).u32() != 0 {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
        if property != 0 && e.mem.u32(property + 0x1c) == 0x17 {
            e.mem.set_u32(property + 0x6c, fade_alpha);
        }
        return;
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node + 0xa6));
    let mut index = 0u32;
    while index < count {
        let children = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(FAMILY, 0x00b8_1420, set_fade(e, child, fade_alpha));
        }
        index += 1;
    }
}

// Typed from 00b814a0
pub fn clone_property(e: &mut Engine, this: Ptr<Splatter>, process: u32) -> u32 {
    let block: Ptr<Splatter> = Ptr::new(typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    ));
    let clone = if block.is_null() {
        0
    } else {
        typed_call!(FAMILY, 0x00b8_1200, construct(e, block)).addr()
    };
    typed_call!(FAMILY, 0x00b8_12b0, copy_members(e, this, clone, process));
    clone
}
