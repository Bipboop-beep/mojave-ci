//! BSShader: water property.
use super::FAMILY;
use engine_core::prelude::*;

use engine_core::types::NiTArray;

const TLS_CONTEXT: u32 = 0x2b4;

const WATER_PASSES_ENABLED: u32 = 0x011a_d86e;

const GLOBAL_FLAG: u32 = 0x011f_f101;

const WATER_SHADER_PROPERTY_VTABLE: u32 = 0x010a_e438;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const RENDERED_TEXTURE_RTTI: u32 = 0x011f_4ac4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const WATER_SHADER_PROPERTY_RTTI: u32 = 0x011f_a018;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

#[allow(clippy::too_many_arguments)]
fn pass_for(w: u8, f: bool, d: u8, l: u8, g: u8, a: u8, b: u8, c: u8) -> u32 {
    let z = u32::from(c == 0);
    let (a, b) = (a != 0, b != 0);
    if w != 0 {
        return 0x2bd;
    }
    if d != 0 {
        let start = match (f, g != 0, a, b) {
            (true, true, false, false) => 0x2a6,
            (true, true, false, true) => 0x2a4,
            (true, true, true, false) => 0x2a5,
            (true, true, true, true) => 0x2a3,
            (true, false, false, false) => 0x29e,
            (true, false, false, true) => 0x29c,
            (true, false, true, false) => 0x29d,
            (true, false, true, true) => 0x29b,
            (false, true, false, false) => 0x293,
            (false, true, false, true) => 0x295,
            (false, true, true, false) => 0x294,
            (false, true, true, true) => 0x292,
            (false, false, false, false) => 0x28b,
            (false, false, false, true) => 0x28d,
            (false, false, true, false) => 0x28c,
            (false, false, true, true) => 0x28a,
        };
        return z * 4 + start;
    }
    if l != 0 {
        return u32::from(!a) + 0x23f;
    }

    let minus_ten = if c != 0 { 0xffff_fff6u32 } else { 0 };
    let minus_six = if c != 0 { 0xffff_fffau32 } else { 0 };
    match (f, g != 0, a, b) {
        (true, true, false, false) => z * 8 + 0x2c3,
        (true, true, false, true) => z * 8 + 0x2c5,
        (true, true, true, false) => z * 8 + 0x2c4,
        (true, true, true, true) => z * 8 + 0x2c2,
        (true, false, false, false) => minus_ten.wrapping_add(0x2c9),
        (true, false, false, true) => minus_six.wrapping_add(0x2c7),
        (true, false, true, false) => z * 8 + 0x2c0,
        (true, false, true, true) => z * 8 + 0x2be,
        (false, true, false, false) => z * 8 + 0x2b1,
        (false, true, false, true) => z * 8 + 0x2b3,
        (false, true, true, false) => z * 8 + 0x2b2,
        (false, true, true, true) => z * 8 + 0x2b0,
        (false, false, false, false) => minus_ten.wrapping_add(0x2b7),
        (false, false, false, true) => minus_six.wrapping_add(0x2b5),
        (false, false, true, false) => z * 8 + 0x2ae,
        (false, false, true, true) => z * 8 + 0x2ac,
    }
}

fn add_pass(e: &mut Engine, list: u32, geometry: u32, pass: u32) {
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
}

fn release(e: &mut Engine, object: u32) {
    if object != 0 && e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}

use super::splatter_property::rtti_chain_has;

fn copy_pointer(e: &mut Engine, source: u32, target: u32) {
    let old = e.mem.u32(target);
    let new = e.mem.u32(source);
    if old == new {
        return;
    }
    release(e, old);
    let new = e.mem.u32(source);
    e.mem.set_u32(target, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
    }
}
// Typed from 00b69e10
pub fn visit_textures(e: &mut Engine, this: Ptr, callback: u32, data: u32) {
    let base = this.addr();
    let noise = e.mem.u32(base + 0x134);
    if noise != 0 {
        let rtti = e.vcall(noise, 8, &args![]).u32();
        if !rtti_chain_has(e, rtti, SOURCE_TEXTURE_RTTI) {
            let noise = e.mem.u32(base + 0x134);
            if noise != 0 {
                let rtti = e.vcall(noise, 8, &args![]).u32();
                rtti_chain_has(e, rtti, RENDERED_TEXTURE_RTTI);
            }
        }
        let noise = e.mem.u32(base + 0x134);
        e.call(callback, &args![noise, 0u32, data]);
    }
    for offset in [0x138u32, 0x13c, 0x140, 0x144] {
        let rendered = e.mem.u32(base + offset);
        if rendered == 0 {
            continue;
        }
        if typed_call!(
            crate::scene::FAMILY,
            0x004b_c320,
            crate::scene::helpers::rendered_texture(e, crate::word_as(rendered), 0)
        ) == 0
        {
            continue;
        }
        let rendered = e.mem.u32(base + offset);
        let texture = typed_call!(
            crate::scene::FAMILY,
            0x004b_c320,
            crate::scene::helpers::rendered_texture(e, crate::word_as(rendered), 0)
        );
        e.call(callback, &args![texture, 0u32, data]);
    }
}

// Typed from 00b69f30
pub fn second_pass(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    if e.mem.u32(base + 0x14c) == 0 {
        let data = e.mem.u32(geometry.wrapping_add(0xb8));
        let pass_number: u32 = if e.mem.u32(data.wrapping_add(0x28)) != 0 {
            0x289
        } else {
            0x288
        };
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        let pass = if block != 0 {
            typed_call!(FAMILY, 0x00ba_8ec0, crate::shader::pass_list::construct_pass(e, crate::word_as(block), crate::word_as(geometry), crate::word_as(pass_number), crate::word_as(1u32), crate::word_as(0u32), 0u32); words block, geometry, pass_number, 1u32, 0u32, 0u32).addr()
        } else {
            0
        };
        e.mem.set_u32(base + 0x14c, pass);
    }
    e.mem.u32(base + 0x14c)
}

// Typed from 00b69ff0
#[allow(clippy::too_many_arguments)]
pub fn passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, 0x1d);
    if e.global::<u8>(WATER_PASSES_ENABLED) == 0 {
        e.mem.set_u32(tls + TLS_CONTEXT, saved);
        return 0;
    }
    let data = e.mem.u32(geometry.wrapping_add(0xb8));
    let flag = e.mem.u32(data.wrapping_add(0x28)) != 0;
    if e.global::<u8>(0x011f_f104u32) != e.mem.u8(base + 0x7e) {
        let list = e.mem.u32(base + 0x3c);
        if list != 0 {
            e.mem.set_u32(list + 0x10, 0);
        }
        let value: u8 = e.global(0x011f_f104u32);
        e.mem.set_u8(base + 0x7e, value);
    }
    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(base),
            crate::word_as(0xffff_ffffu32)
        )
    );
    let list = e.mem.u32(base + 0x3c);
    if e.mem.u32(list.wrapping_add(0x10)) == 0 {
        let pass = pass_for(
            e.mem.u8(base + 0x7e),
            flag,
            e.mem.u8(base + 0x60),
            e.mem.u8(base + 0x61),
            e.global(GLOBAL_FLAG),
            e.mem.u8(base + 0x80),
            e.mem.u8(base + 0x81),
            e.mem.u8(base + 0x63),
        );
        add_pass(e, list, geometry, pass);
        if e.mem.u8(base + 0x60) == 0 && e.mem.u8(base + 0x61) == 0 {
            let second = typed_call!(
                FAMILY,
                0x00b6_9f30,
                crate::shader::water_property::second_pass(
                    e,
                    crate::word_as(base),
                    crate::word_as(geometry)
                )
            );
            let pass = u32::from(e.mem.u16(second + 4));
            let second_geometry = e.mem.u32(second);
            let list = e.mem.u32(base + 0x3c);
            add_pass(e, list, second_geometry, pass);
        }
        if e.mem.u8(base + 0x83) != 0 && e.mem.u32(base + 0x130) != 0 {
            let list = e.mem.u32(base + 0x3c);
            let pass = match (e.mem.u8(base + 0x60) != 0, flag) {
                (true, true) => 0x2ab,
                (true, false) => 0x29a,
                (false, true) => 0x2ce,
                (false, false) => 0x2bc,
            };
            add_pass(e, list, geometry, pass);
        }
    }
    let list = e.mem.u32(base + 0x3c);
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    list
}

// Typed from 00b6a520
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, WATER_SHADER_PROPERTY_VTABLE);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base + 0x128)
        )
    );
    for offset in [0x148u32, 0x144, 0x140, 0x13c, 0x138, 0x134] {
        let object = e.mem.u32(base + offset);
        release(e, object);
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base + 0x128)
        )
    );
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(base))
    );
}

// Typed from 00b6a670
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(
        FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(WATER_SHADER_PROPERTY_RTTI);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(name))
    )
    .addr();
    let array: Ptr<NiTArray> = Ptr::new(strings);
    let size = u32::from(e.get(array, NiTArray::m_usSize));
    let capacity = u32::from(e.get(array, NiTArray::m_usMaxSize));
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), text);
        if size >= capacity {
            let grow = u32::from(e.get(array, NiTArray::m_usGrowBy));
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
        typed_call!(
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

// Typed from 00b6a6c0
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, process: u32) {
    let source = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(source),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    copy_pointer(e, source + 0x148, clone.wrapping_add(0x148));
    let copy_byte = |e: &mut Engine, offset: u32| {
        let value = e.mem.u8(source + offset);
        e.mem.set_u8(clone.wrapping_add(offset), value);
    };
    let copy_word = |e: &mut Engine, offset: u32| {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(clone.wrapping_add(offset), value);
    };
    let copy_float = |e: &mut Engine, offset: u32| {
        let value = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(clone.wrapping_add(offset), value);
    };
    for offset in [0x61u32, 0x62, 0x63] {
        copy_byte(e, offset);
    }
    copy_word(e, 0x64);
    copy_word(e, 0x68);
    copy_float(e, 0x6c);
    copy_float(e, 0x70);
    for offset in [0x7du32, 0x7c, 0x7f, 0x80, 0x81] {
        copy_byte(e, offset);
    }
    for offset in (0x88u32..=0x114).step_by(4) {
        copy_word(e, offset);
    }
    for offset in [0x118u32, 0x124, 0x11c, 0x120, 0x74, 0x78] {
        copy_float(e, offset);
    }
    copy_byte(e, 0x82);
    for offset in [0x13cu32, 0x140, 0x138, 0x144] {
        copy_pointer(e, source + offset, clone.wrapping_add(offset));
    }
    copy_word(e, 0x84);
    copy_byte(e, 0x83);

    let list = clone.wrapping_add(0x128);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(list)
        )
    );
    let mut item = e.mem.u32(source + 0x128);
    while item != 0 {
        let element = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if element == 0 {
            continue;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, crate::word_as(NODE_POOL_LOCK), 0)
        );
        let mut node = e.mem.u32(NODE_POOL_FREE_LIST);
        if node == 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0043a080,
                crate::forms::forms_016::refill(e)
            );
            node = e.mem.u32(NODE_POOL_FREE_LIST);
        }
        let next = e.mem.u32(node);
        e.mem.set_u32(NODE_POOL_FREE_LIST, next);
        e.mem.set_u32(node + 8, 0);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0);
        let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
        if count == 0 {
            e.mem.set_u32_release(NODE_POOL_LOCK, 0);
        }
        e.mem.set_u32(node + 8, element);
        e.mem.set_u32(node, 0);
        let tail = e.mem.u32(list.wrapping_add(4));
        e.mem.set_u32(node + 4, tail);
        let tail = e.mem.u32(list.wrapping_add(4));
        if tail != 0 {
            e.mem.set_u32(tail, node);
        } else {
            e.mem.set_u32(list, node);
        }
        let items = e.mem.u32(list.wrapping_add(8)).wrapping_add(1);
        e.mem.set_u32(list.wrapping_add(8), items);
        e.mem.set_u32(list.wrapping_add(4), node);
    }
}

// Typed from 00b6ab20
pub fn clone_property(e: &mut Engine, this: Ptr, clone: u32) {
    e.with_stack(0x10, |e, process| {
        let process = process.addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d0c0,
            crate::cell_refs::methods::bipedanim_initialize(e, crate::word_as(process), 0x101)
        );
        typed_call!(FAMILY, 0x00b6_a6c0, copy_members(e, this, clone, process));
        for offset in [0u32, 4] {
            let object = e.mem.u32(process + offset);
            if object != 0 {
                e.vcall(object, 0, &args![1u32]);
            }
        }
    });
}
