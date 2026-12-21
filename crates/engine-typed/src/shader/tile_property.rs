//! BSShader: tile property.
use super::layout::BSShaderProperty;
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `TileShaderProperty` (Xbox PDB), using PC field offsets.
    pub struct TileShaderProperty / TileShaderPropertyImage: 0xb0 {
        0x00 bytes_00: [u8; 96],
        0x60 spTileTexture: u32,
        0x64 spAlphaMap: u32,
        0x68 TintColor_r: u32,
        0x6c TintColor_g: u32,
        0x70 TintColor_b: u32,
        0x74 TintColor_a: u32,
        0x78 fAlpha: u32,
        0x7c fTexScrollX: u32,
        0x80 fTexScrollY: u32,
        0x84 fTexScaleX: u32,
        0x88 fTexScaleY: u32,
        0x8c TexClampMode: u32,
        0x90 bNoBlend: u8,
        0x91 bUseTexScroll: u8,
        0x92 bUseVertexColors: u8,
        0x93 bUseTexturingProperty: u8,
        0x94 TextureFilename_pString: u32,
        0x98 TextureFilename_sLen: u16,
        0x9a TextureFilename_sMaxLen: u16,
        0x9c bytes_9c: [u8; 16],
        0xac bUseScissor: u8,
        0xad bytes_ad: [u8; 3],
    }
}

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const TILE_SHADER_PROPERTY_VTABLE: u32 = 0x010b_9d28;

// Typed from 00bb7a10
pub fn set_texture(e: &mut Engine, this: Ptr<TileShaderProperty>, texture: u32) {
    let old = e.get(this, TileShaderProperty::spTileTexture);
    if old == texture {
        return;
    }
    if old != 0 {
        super::bs_shader::release_reference(e, old);
    }
    e.set(this, TileShaderProperty::spTileTexture, texture);
    if texture != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![texture.wrapping_add(4)]);
    }
}

// Typed from 00bb7a60
#[allow(clippy::too_many_arguments)]
pub fn passes(
    e: &mut Engine,
    this: Ptr<TileShaderProperty>,
    geometry: u32,
    pass_word: u32,
    _unused_3: u32,
    pass_type: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let property = Ptr::<BSShaderProperty>::new(this.addr());
    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    let list = e.get(property, BSShaderProperty::pRenderPassList);

    if e.mem.u32(list.wrapping_add(0x10)) != 0 {
        return list;
    }
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(geometry),
            0x42,
            1,
            0,
            0,
            0,
            0,
            0
        )
    );
    let list = e.get(property, BSShaderProperty::pRenderPassList);
    let count = e.mem.u32(list.wrapping_add(0x10));
    let buffer = e.mem.u32(list.wrapping_add(4));
    let last = e
        .mem
        .u32(buffer.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
    let key = (pass_type << 8) | pass_word;
    e.mem.set_u8(last.wrapping_add(6), 1);
    let list = e.get(property, BSShaderProperty::pRenderPassList);
    e.set(property, BSShaderProperty::iLastRenderPassState, key);
    list
}

// Typed from 00bb7ac0
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<TileShaderProperty>,
    destination: Ptr<TileShaderProperty>,
    word: u32,
) {
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(word)
        )
    );
    let old = e.get(destination, TileShaderProperty::spTileTexture);
    if old != e.get(this, TileShaderProperty::spTileTexture) {
        if old != 0 {
            super::bs_shader::release_reference(e, old);
        }
        let texture = e.get(this, TileShaderProperty::spTileTexture);
        e.set(destination, TileShaderProperty::spTileTexture, texture);
        if texture != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![texture.wrapping_add(4)]);
        }
    }
    for field in [
        TileShaderProperty::TintColor_r,
        TileShaderProperty::TintColor_g,
        TileShaderProperty::TintColor_b,
        TileShaderProperty::TintColor_a,
        TileShaderProperty::TexClampMode,
    ] {
        let value = e.get(this, field);
        e.set(destination, field, value);
    }
    let alpha = x87_quiet_bits(e.get(this, TileShaderProperty::fAlpha));
    e.set(destination, TileShaderProperty::fAlpha, alpha);
    let texturing = e.get(this, TileShaderProperty::bUseTexturingProperty);
    e.set(
        destination,
        TileShaderProperty::bUseTexturingProperty,
        texturing,
    );
    let no_blend = e.get(this, TileShaderProperty::bNoBlend);
    e.set(destination, TileShaderProperty::bNoBlend, no_blend);
}

// Typed from 00bb7b60
pub fn load(e: &mut Engine, this: Ptr<TileShaderProperty>, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ba_92c0,
        crate::shader::base_property::load(e, crate::word_as(this), crate::word_as(stream))
    );
    super::base_property::read(e, stream, this.addr().wrapping_add(0x8c));
    e.with_stack(4, |e, text| {
        e.mem.set_u32(text.addr(), 0);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4ce0,
            crate::nimain::stream::load_c_string(e, Ptr::new(stream), text)
        );
        let loaded = e.mem.u32(text.addr());
        let name = this.addr().wrapping_add(0x94);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(name),
                crate::word_as(loaded),
                0
            )
        );
        let loaded = e.mem.u32(text.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(loaded))
        );
    });
}

// Typed from 00bb7be0
pub fn save(e: &mut Engine, this: Ptr<TileShaderProperty>, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ba_9380,
        crate::shader::base_property::save(e, crate::word_as(this), crate::word_as(stream))
    );
    let output = e.mem.u32(stream.wrapping_add(0x250));
    let write = e.mem.u32(output.wrapping_add(0xc));
    let wrote = e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 4);
        e.call(
            write,
            &args![output, this.addr().wrapping_add(0x8c), 4u32, sizes, 1u32],
        )
        .u32()
    });
    let position = e.mem.u32(output.wrapping_add(4)).wrapping_add(wrote);
    e.mem.set_u32(output.wrapping_add(4), position);
    let text = e.get(this, TileShaderProperty::TextureFilename_pString);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4160,
        crate::nimain::stream::save_c_string(e, Ptr::new(stream), text)
    );
}

// Typed from 00bb7c30
pub fn construct(
    e: &mut Engine,
    this: Ptr<TileShaderProperty>,
    use_texturing_property: u8,
) -> Ptr<TileShaderProperty> {
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(this))
    );
    let zero = 0.0f32.to_bits();
    let one = 1.0f32.to_bits();
    e.mem.set_u32(this.addr(), TILE_SHADER_PROPERTY_VTABLE);
    e.set(this, TileShaderProperty::spTileTexture, 0);
    e.set(this, TileShaderProperty::spAlphaMap, 0);
    e.set(this, TileShaderProperty::TintColor_r, zero);
    e.set(this, TileShaderProperty::TintColor_g, zero);
    e.set(this, TileShaderProperty::TintColor_b, zero);
    e.set(this, TileShaderProperty::TintColor_a, zero);
    e.set(this, TileShaderProperty::TextureFilename_pString, 0);
    e.set(this, TileShaderProperty::TextureFilename_sLen, 0);
    e.set(this, TileShaderProperty::TextureFilename_sMaxLen, 0);
    let texture = e.get(this, TileShaderProperty::spTileTexture);
    if texture != 0 {
        super::bs_shader::release_reference(e, texture);
        e.set(this, TileShaderProperty::spTileTexture, 0);
    }
    let alpha_map = e.get(this, TileShaderProperty::spAlphaMap);
    if alpha_map != 0 {
        super::bs_shader::release_reference(e, alpha_map);
        e.set(this, TileShaderProperty::spAlphaMap, 0);
    }
    e.set(this, TileShaderProperty::TintColor_r, one);
    e.set(this, TileShaderProperty::TexClampMode, 3);
    e.set(this, TileShaderProperty::TintColor_g, one);
    e.set(
        this,
        TileShaderProperty::bUseTexturingProperty,
        use_texturing_property,
    );
    e.set(this, TileShaderProperty::TintColor_b, one);
    e.set(this, TileShaderProperty::bNoBlend, 0);
    e.set(this, TileShaderProperty::TintColor_a, one);
    e.set(this, TileShaderProperty::bUseTexScroll, 0);
    e.set(this, TileShaderProperty::fAlpha, one);

    e.mem.set_u32(this.addr().wrapping_add(0x58), 0x20);
    e.mem.set_u32(this.addr().wrapping_add(0x1c), 0x13);
    e.set(this, TileShaderProperty::fTexScrollY, zero);
    e.set(this, TileShaderProperty::bUseScissor, 0);
    e.set(this, TileShaderProperty::fTexScrollX, zero);
    e.set(this, TileShaderProperty::bUseVertexColors, 0);
    e.set(this, TileShaderProperty::fTexScaleY, one);
    e.set(this, TileShaderProperty::fTexScaleX, one);
    this
}
