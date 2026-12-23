//! Unlit shader properties: base map ownership, falloff and geometry flags.
use super::{
    bs_shader::release_reference,
    sky_property::{add_viewer_string, copy_pointer, stream_read_word, stream_write},
    FAMILY,
};
use crate::{cell_refs, crt, dispatch, nimain};
use engine_core::prelude::*;
use engine_core::x87::x87_quiet_bits;
const VTABLE: u32 = 0x010a_e670;

const RTTI: u32 = 0x011f_a05c;

const STRIP_PARTICLE_SYSTEM_RTTI: u32 = 0x0120_2560;

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_FREE: u32 = 0x00aa_4060;

pub(super) fn set_flag(e: &mut Engine, this: u32, offset: u32, bit: u32) {
    let flags = e.mem.u32(this + offset);
    if flags & bit == 0 {
        e.mem.set_u32(this + 0x38, 0);
    }
    let flags = e.mem.u32(this + offset);
    e.mem.set_u32(this + offset, flags | bit);
}

// Typed from 00b6f4f0
pub fn post_link(e: &mut Engine, this: Ptr, stream: u32) {
    let this = this.addr();
    typed_call!(
        nimain::FAMILY,
        0x00a5_c6a0,
        nimain::object_net::post_link_object(e, crate::word_as(this), crate::word_as(stream))
    );
    let name = e.mem.u32(this + 0x64);
    if name != 0 {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(name), crate::word_as(1u32), crate::word_as(this + 0x60), crate::word_as(0u32), crate::word_as(0u32)); words name, 1u32, this + 0x60, 0u32, 0u32);
    }
}

// Typed from 00b6f540
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: u32) {
    let this = this.addr();
    let clone = clone.addr();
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
    copy_pointer(e, this + 0x60, clone + 0x60);
    for offset in [0x6cu32, 0x70, 0x74, 0x78, 0x7c] {
        let word = e.mem.u32(this + offset);
        e.mem.set_u32(clone + offset, word);
    }
}

// Typed from 00b6fb20
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let this = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_92c0,
        crate::shader::base_property::load(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(8, |e, frame| {
        let count = frame.addr();
        let slot = count + 4;
        e.mem.set_u32(slot, stream);
        e.mem.set_u32(count, 4);
        stream_read_word(e, stream, this + 0x6c, count);
        e.mem.set_u32(slot, 0);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4ce0,
            crate::nimain::stream::load_c_string(e, Ptr::new(stream), Ptr::new(slot))
        );
        let text = e.mem.u32(slot);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this + 0x64),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
        let text = e.mem.u32(slot);
        typed_call!(
            dispatch::FAMILY,
            0x00aa_10f0,
            dispatch::object_callbacks::release(e, crate::word_as(text))
        );
        if e.mem.u32(stream + 4) >= 0x1f {
            for offset in [0x70u32, 0x74, 0x78, 0x7c] {
                e.mem.set_u32(count, 4);
                stream_read_word(e, stream, this + offset, count);
            }
        }
    });
}

// Typed from 00b6fc90
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x64, 0);
    e.mem.set_u16(base + 0x68, 0);
    e.mem.set_u16(base + 0x6a, 0);
    e.mem.set_u32(base + 0x6c, 3);
    for offset in [0x70u32, 0x74, 0x78, 0x7c] {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x58, 0x21);
    e.mem.set_u32(base + 0x1c, 0x15);
    set_flag(e, base, 0x20, 0x8000_0000);
    set_flag(e, base, 0x24, 1);
    this
}

// Typed from 00b6fd00
pub fn rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 00b6fd20
pub fn base_map(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x60)
}

// Typed from 00b6fd30
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let map = e.mem.u32(base + 0x60);
    if map != 0 {
        release_reference(e, map);
        e.mem.set_u32(base + 0x60, 0);
    }
    let text = e.mem.u32(base + 0x64);
    if text != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, text]);
    }
    e.mem.set_u32(base + 0x64, 0);
    e.mem.set_u16(base + 0x6a, 0);
    e.mem.set_u16(base + 0x68, 0);
    let map = e.mem.u32(base + 0x60);
    if map != 0 {
        release_reference(e, map);
    }
    typed_call!(
        super::FAMILY,
        0x00ba_a0e0,
        super::effects::property_destroy(e, crate::word_as(base))
    );
}

// Typed from 00b6fe00
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, crate::word_as(0x80u32))
    );
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00b6_fc90, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00b6_f540,
        copy_members(e, this, Ptr::new(clone), process)
    );
    clone
}

// Typed from 00b6fe80
pub fn create(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, crate::word_as(0x80u32))
    );
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00b6_fc90, construct(e, Ptr::new(block))).addr()
}

// Typed from 00b6fef0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b6_fd30, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(0x80u32))
        );
    }
    this
}

// Typed from 00b700d0
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let this = this.addr();
    let data = e.mem.u32(geometry + 0xb8);
    if e.mem.u32(data + 0x28) != 0 && e.mem.u8(this + 0x24) & 0x20 == 0 {
        e.mem.set_u32(this + 0x38, 0);
        let flags = e.mem.u32(this + 0x24);
        e.mem.set_u32(this + 0x24, flags | 0x20);
    }
    if e.mem.u32(geometry + 0xbc) != 0 {
        set_flag(e, this, 0x20, 2);
    }
    if e.vcall(geometry, 0x30, &args![]).u32() == 0 {
        return true;
    }
    if e.vcall(geometry, 8, &args![]).u32() == STRIP_PARTICLE_SYSTEM_RTTI {
        return true;
    }
    let old = e.mem.u32(geometry + 0x9c);
    if old == 0 {
        return true;
    }
    let flags = e.mem.u16(old + 0x18);
    if flags & 0x1e != 0xc || flags & 0x1e0 != 0 {
        return true;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, crate::word_as(geometry), 0i32)
    ) != 0
    {
        typed_call!(
            nimain::FAMILY,
            0x00a5_b230,
            nimain::av_object::remove_property_discard(e, crate::word_as(geometry), 0i32)
        );
    }
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, crate::word_as(0x1cu32))
    );
    let alpha = if block != 0 {
        typed_call!(
            cell_refs::FAMILY,
            0x0043_91c0,
            cell_refs::operations::ni_alpha_property_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let bit0 = e.mem.u8(old + 0x18) & 1;
    typed_call!(
        dispatch::FAMILY,
        0x0049_ed90,
        dispatch::forward::bgsautowater_forward(
            e,
            crate::word_as(alpha),
            crate::word_as(u32::from(bit0))
        )
    );
    let bit9 = super::low8(u32::from(e.mem.u16(old + 0x18)) >> 9) & 1;
    typed_call!(
        dispatch::FAMILY,
        0x0043_93c0,
        dispatch::forward::ni_alpha_property_set_flag_9(
            e,
            crate::word_as(alpha),
            crate::word_as(u32::from(bit9))
        )
    );
    let bits5 = (u32::from(e.mem.u16(old + 0x18)) >> 5) & 0xf;
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9390,
        cell_refs::operations::ni_alpha_property_set_field_5(
            e,
            crate::word_as(alpha),
            crate::word_as(bits5)
        )
    );
    let cleared = e.mem.u16(alpha + 0x18) & 0xffe1;
    e.mem.set_u16(alpha + 0x18, cleared);
    let bits10 = (u32::from(e.mem.u16(old + 0x18)) >> 10) & 7;
    typed_call!(
        cell_refs::FAMILY,
        0x0043_93e0,
        cell_refs::operations::ni_alpha_property_set_field_10(
            e,
            crate::word_as(alpha),
            crate::word_as(bits10)
        )
    );
    let reference = e.mem.u8(old + 0x1a);
    e.mem.set_u8(alpha + 0x1a, reference);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(geometry),
            crate::word_as(alpha)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(geometry))
    );
    set_flag(e, this, 0x24, 0x80000);
    true
}

const UNSET: u32 = 0x0101_2054;

const SLOT_IS_TRI_BASED_GEOM: u32 = 0x1c;
const SLOT_IS_NODE: u32 = 0x0c;

const SCENE_RENDERER: u32 = 0x011f_4748;

const LABEL_BASE_TEXTURE: u32 = 0x010a_e79c;
const FALLOFF_LABELS: [u32; 4] = [0x010a_e788, 0x010a_e774, 0x010a_e75c, 0x010a_e744];

fn differs_from_unset(e: &Engine, field: u32) -> bool {
    let unset = e.mem.f32(UNSET);
    let value = e.mem.f32(field);
    unset != value
}

// Typed from 00b6f4a0
pub fn falloff(e: &mut Engine, this: Ptr, values: u32) {
    copy_falloff(e, this.addr(), values);
}

pub(super) fn copy_falloff(e: &mut Engine, property: u32, values: u32) {
    for k in 0..4u32 {
        let field = property + 0x70 + 4 * k;
        if differs_from_unset(e, field) {
            let v = x87_quiet_bits(e.mem.u32(values.wrapping_add(4 * k)));
            e.mem.set_u32(field, v);
        }
    }
}

// Typed from 00b6f520
pub fn preload(e: &mut Engine, this: Ptr) {
    let texture = e.mem.u32(this.addr() + 0x60);
    if texture == 0 {
        return;
    }
    let renderer = e.mem.u32(SCENE_RENDERER);
    e.vcall(renderer, 0xe0, &args![texture, 0u32, 0u32]);
}

// Typed from 00b6fa40
pub fn falloff_tree(e: &mut Engine, object: u32, values: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, SLOT_IS_TRI_BASED_GEOM, &args![]).u32() != 0 {
        let property = typed_call!(
            cell_refs::FAMILY,
            0x00a5_9d30,
            cell_refs::scenegraph::get_property(e, crate::word_as(object), 3i32)
        );
        if property == 0 || e.mem.u32(property + 0x1c) != 0x15 {
            return;
        }
        if differs_from_unset(e, values) {
            if e.mem.u8(property + 0x20) & 0x40 == 0 {
                e.mem.set_u32(property + 0x38, 0);
            }
            let flags = e.mem.u32(property + 0x20);
            e.mem.set_u32(property + 0x20, flags | 0x40);
            typed_call!(FAMILY, 0x00b6_f4a0, falloff(e, Ptr::new(property), values));
        } else {
            if e.mem.u8(property + 0x20) & 0x40 != 0 {
                e.mem.set_u32(property + 0x38, 0);
            }
            let flags = e.mem.u32(property + 0x20);
            e.mem.set_u32(property + 0x20, flags & 0xffff_ffbf);
        }
        let list = e.mem.u32(property + 0x3c);
        if list != 0 {
            e.mem.set_u32(list + 0x10, 0);
        }
        return;
    }
    let node = e.vcall(object, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node + 0xa6));
    let mut index = 0u32;
    while index < count {
        let buffer = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(FAMILY, 0x00b6_fa40, falloff_tree(e, child, values));
        }
        index += 1;
    }
}

// Typed from 00b6fc20
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9380,
        crate::shader::base_property::save(e, crate::word_as(this), crate::word_as(stream))
    );
    stream_write(e, stream, this.addr() + 0x6c, 4);

    let name = e.mem.u32(this.addr() + 0x64);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4160,
        crate::nimain::stream::save_c_string(e, Ptr::new(stream), name)
    );
    stream_write(e, stream, this.addr() + 0x70, 0x10);
}

// Typed from 00b6fd10
pub fn set_clamp(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem.set_u32(this.addr() + 0x6c, mode);
}

fn class_string(e: &mut Engine, this: Ptr, strings: u32, rtti: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(e, crate::word_as(this), strings)
    );
    append_class(e, strings, rtti);
}

fn append_class(e: &mut Engine, strings: u32, rtti: u32) {
    let class_name = e.mem.u32(rtti);
    let text = typed_call!(
        nimain::FAMILY,
        0x00a7_d330,
        nimain::viewer_strings::class_name(e, crate::word_as(class_name))
    )
    .addr();
    e.with_stack(4, |e, slot| {
        add_viewer_string(e, strings, slot.addr(), text)
    });
}

fn texture_string(e: &mut Engine, strings: u32, field: u32) {
    let texture = e.mem.u32(field);
    let name = engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_bb40,
        crate::geometry::utilities::texture_name(e, crate::word_as(texture))
    );
    let text = if name != 0 {
        typed_call!(
            nimain::FAMILY,
            0x00a7_d5e0,
            nimain::viewer_strings::str_value(e, Ptr::new(LABEL_BASE_TEXTURE), Ptr::new(name))
        )
        .addr()
    } else {
        let texture = e.mem.u32(field);
        typed_call!(
            nimain::FAMILY,
            0x00a7_d5a0,
            nimain::viewer_strings::ptr_value(
                e,
                crate::word_as(LABEL_BASE_TEXTURE),
                crate::word_as(texture)
            )
        )
        .addr()
    };
    e.with_stack(4, |e, slot| {
        add_viewer_string(e, strings, slot.addr(), text)
    });
}

// Typed from 00bb44a0
pub fn decal_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(FAMILY, 0x00b7_1450, lighting_strings(e, this, strings));
    append_class(e, strings, 0x0120_05b8);
}

// Typed from 00b81520
pub fn splatter_strings(e: &mut Engine, this: Ptr, strings: u32) {
    class_string(e, this, strings, 0x011f_f0f4);
    for offset in [0x60, 0x64] {
        texture_string(e, strings, this.addr() + offset);
    }
}

// Typed from 00b71450
pub fn lighting_strings(e: &mut Engine, this: Ptr, strings: u32) {
    class_string(e, this, strings, 0x011f_a560);
    let count_string = |e: &mut Engine, label: u32, count: u32| {
        let text = typed_call!(
            nimain::FAMILY, 0x00a7_d490,
            nimain::viewer_strings::u16_value(
                e, Ptr::new(label), crate::word_as(count)
            );
            words label, count
        );
        e.with_stack(4, |e, slot| {
            add_viewer_string(e, strings, slot.addr(), text.addr())
        });
    };
    let count = e.mem.u32(this.addr() + 0x68);
    count_string(e, 0x010a_e89c, count);
    let active = typed_call!(
        crate::draw::FAMILY,
        0x00b7_0790,
        crate::draw::lights::active_light_count(e, this)
    );
    count_string(e, 0x010a_e88c, u32::from(crate::crt::low_half(active)));
    let reference = e.mem.u32(this.addr() + 0x70);
    let text = typed_call!(
        nimain::FAMILY,
        0x00a7_d510,
        nimain::viewer_strings::u32_value(e, Ptr::new(0x010a_e87c), reference)
    );
    e.with_stack(4, |e, slot| {
        add_viewer_string(e, strings, slot.addr(), text.addr())
    });
}

// Typed from 00b6ff20
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    class_string(e, this, strings, RTTI);
    texture_string(e, strings, base + 0x60);
    if e.mem.u8(base + 0x20) & 0x40 == 0 {
        return;
    }
    for (offset, label) in [0x70, 0x74, 0x78, 0x7c].into_iter().zip(FALLOFF_LABELS) {
        let value = x87_quiet_bits(e.mem.u32(base + offset));
        let text = typed_call!(
            nimain::FAMILY,
            0x00a7_d550,
            nimain::viewer_strings::f32_value(e, Ptr::new(label), f32::from_bits(value))
        )
        .addr();
        e.with_stack(4, |e, slot| {
            add_viewer_string(e, strings, slot.addr(), text)
        });
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bb_44a0, decal_strings(Ptr, u32)),
        entry!(0x00b7_1450, lighting_strings(Ptr, u32)),
        entry!(0x00b8_1520, splatter_strings(Ptr, u32)),
        entry!(0x00b6_f4f0, post_link(Ptr, u32)),
        entry!(0x00b6_f540, copy_members(Ptr, Ptr, u32)),
        entry!(0x00b6_fb20, load_binary(Ptr, u32)),
        entry!(0x00b6_fc90, construct(Ptr) -> Ptr),
        entry!(0x00b6_fd00, rtti(Ptr) -> u32),
        entry!(
            0x00b6_fd20,
            base_map(Ptr) -> u32
        ),
        entry!(0x00b6_fd30, destroy(Ptr)),
        entry!(0x00b6_fe00, create_clone(Ptr, u32) -> u32),
        entry!(0x00b6_fe80, create() -> u32),
        entry!(0x00b6_fef0, delete(Ptr, u32) -> Ptr),
        entry!(0x00b7_00d0, setup_geometry(Ptr, u32) -> bool),
        entry!(0x00b6_f4a0, falloff(Ptr, u32)),
        entry!(0x00b6_f520, preload(Ptr)),
        entry!(0x00b6_fa40, falloff_tree(u32, u32)),
        entry!(0x00b6_fc20, save_binary(Ptr, u32)),
        entry!(0x00b6_fd10, set_clamp(Ptr, u32)),
        entry!(0x00b6_ff20, viewer_strings(Ptr, u32)),
    ]
}
