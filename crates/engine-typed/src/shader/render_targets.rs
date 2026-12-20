//! BSShader: render targets.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010AE500: u32 = 0x010a_e500;

const DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const GLOBAL_011F4748: u32 = 0x011f_4748;

const RENDERED_CUBE_MAP_RTTI_012708E4: u32 = 0x0127_08e4;

const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const D3D_RENDERER_011F9508: u32 = 0x011f_9508;

const TARGET_COUNT_011FA020: u32 = 0x011f_a020;

const TARGETS_011FA024: u32 = 0x011f_a024;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const NI_POINTER_CONSTRUCT_00B54620: u32 = 0x00b5_4620;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

pub(super) fn construct_pointer_array(e: &mut Engine, array: u32, count: u32, destructor: u32) {
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            array,
            4u32,
            count,
            NI_POINTER_CONSTRUCT_00B54620,
            destructor
        ],
    );
}

fn begin_group_in(e: &mut Engine, group: u32, flags: u32) {
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    let group = if group != 0 {
        group
    } else {
        e.vcall(renderer, 0xc8, &args![]).u32()
    };
    if e.mem.u8(renderer + 0x208) != 0 {
        typed_call!(FAMILY, 0x00b6_b330, leave_section(e, Ptr::new(renderer)));
    }
    let begun = if group != 0 {
        group
    } else {
        let renderer = e.global::<u32>(GLOBAL_011F4748);
        e.vcall(renderer, 0xc8, &args![]).u32()
    };
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_b2a0,
        crate::shader::rendered_group::begin(
            e,
            crate::word_as(renderer),
            crate::word_as(begun),
            crate::word_as(flags)
        )
    );
    typed_call!(
        FAMILY,
        0x00b6_b050,
        crate::shader::target_stack::push(e, crate::word_as(group))
    );
}

fn begin_targets(e: &mut Engine, mode: u32, flags: u32, group: u32) {
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    if e.mem.u32(renderer + 0x200) == 0 && e.vcall(renderer, 0x17c, &args![]).bool() {
        e.mem.set_u32(renderer + 0x200, mode);
    }
    typed_call!(FAMILY, 0x00b6_b7d0, begin(e, group, flags));
}

fn begin_held_in(e: &mut Engine) {
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    typed_call!(FAMILY, 0x00b6_b330, leave_section(e, Ptr::new(renderer)));
    typed_call!(FAMILY, 0x00b6_b0b0, crate::shader::target_stack::pop(e));
    let mut group = typed_call!(FAMILY, 0x00b6_b100, crate::shader::target_stack::top(e));
    if group == 0 {
        let renderer = e.global::<u32>(GLOBAL_011F4748);
        group = e.vcall(renderer, 0xc8, &args![]).u32();
    }
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_b2a0,
        crate::shader::rendered_group::begin(e, crate::word_as(renderer), crate::word_as(group), 0)
    );
}
// Typed from 00b6b330
pub fn leave_section(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mode = e.mem.u32(base + 0x200);
    if (mode == 1 || mode == 2)
        && e.mem.u8(base + 0x208) == 1
        && e.vcall(base, 0x198, &args![]).bool()
    {
        e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![base + 0x80]);
        e.mem.set_u8(base + 0x208, 0);
        return true;
    }
    false
}

// Typed from 00b6b380
pub fn construct(e: &mut Engine, this: Ptr, texture: Ptr, make_value: u8, word: u32) -> Ptr {
    let base = this.addr();
    let texture = texture.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010AE500);
    construct_pointer_array(e, base + 8, 6, DESTRUCT_00B66F20);
    for offset in [0x20u32, 0x24, 0x28] {
        e.mem.set_u32(base + offset, 0);
    }
    construct_pointer_array(e, base + 0x30, 4, DESTRUCT_0045CEC0);
    super::bs_shader::assign_pointer(e, base + 0x30, texture);
    let value = if make_value != 0 {
        typed_call!(
            FAMILY,
            0x00b6_b180,
            crate::shader::target_stack::select_target(
                e,
                crate::word_as(texture),
                crate::word_as(word)
            )
        )
    } else {
        0
    };
    let mut cube_map = false;
    if texture != 0 {
        let mut rtti = e.vcall(texture, 8, &args![]).u32();
        while rtti != 0 {
            if rtti == RENDERED_CUBE_MAP_RTTI_012708E4 {
                cube_map = true;
                break;
            }
            rtti = e.mem.u32(rtti + 4);
        }
    }
    if cube_map {
        for index in 0..6u32 {
            let buffer = e.mem.u32(texture + 0x4c + 4 * index);
            let renderer = e.global::<u32>(GLOBAL_011F4748);
            let target = typed_call!(
                crate::nimain::FAMILY,
                0x00ee_8760,
                crate::nimain::render_target_group::create_with_buffer(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(renderer),
                    crate::word_as(value)
                )
            )
            .addr();
            super::bs_shader::assign_pointer(e, base + 8 + 4 * index, target);
        }
    } else {
        let renderer = e.global::<u32>(GLOBAL_011F4748);
        let buffer = e.vcall(texture, 0xa4, &args![]).u32();
        let target = typed_call!(
            crate::nimain::FAMILY,
            0x00ee_8760,
            crate::nimain::render_target_group::create_with_buffer(
                e,
                crate::word_as(buffer),
                crate::word_as(renderer),
                crate::word_as(value)
            )
        )
        .addr();
        super::bs_shader::assign_pointer(e, base + 8, target);
        for index in 1..6u32 {
            super::bs_shader::clear_pointer(e, base + 8 + 4 * index);
        }
    }
    for offset in [0x20u32, 0x24, 0x28] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    e.mem.set_u32(base + 0x2c, 0xffff_ffff);
    this
}

// Typed from 00b6b610
pub fn create(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    make_value: u32,
    word: u32,
    eighth: u32,
    ninth: u32,
) -> Ptr {
    let renderer = e.global::<u32>(D3D_RENDERER_011F9508);
    let texture = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_fc00,
        crate::nimain::rendered_texture::create(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(renderer),
            crate::word_as(fourth),
            crate::word_as(fifth),
            crate::word_as(eighth),
            crate::word_as(ninth)
        )
    )
    .addr();
    if texture == 0 {
        return Ptr::NULL;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x40)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00b6_b380,
        construct(
            e,
            Ptr::new(block),
            Ptr::new(texture),
            super::low8(make_value),
            word
        )
    )
}

// Typed from 00b6b6c0
pub fn release_all(e: &mut Engine) {
    let mut count = e.global::<u32>(TARGET_COUNT_011FA020);
    while count != 0 {
        count = count.wrapping_sub(1);
        let slot = TARGETS_011FA024.wrapping_add(count.wrapping_mul(4));
        let target = e.mem.u32(slot);
        e.set_global(TARGET_COUNT_011FA020, count);
        if target != 0 {
            super::bs_shader::release_reference(e, target);
            count = e.global::<u32>(TARGET_COUNT_011FA020);
            e.mem.set_u32(slot, 0);
        }
    }
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    if e.mem.u8(renderer + 0x208) != 0 {
        typed_call!(FAMILY, 0x00b6_b330, leave_section(e, Ptr::new(renderer)));
    }
}

// Typed from 00b6b730
pub fn switch_mode(e: &mut Engine) {
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    typed_call!(FAMILY, 0x00b6_b6c0, release_all(e));
    if e.mem.u32(renderer + 0x200) == 1 && e.vcall(renderer, 0x180, &args![]).bool() {
        e.mem.set_u32(renderer + 0x200, 3);
    }
    if e.mem.u32(renderer + 0x200) == 3 && e.vcall(renderer, 0x184, &args![]).bool() {
        let frames = e.mem.u32(renderer + 0x204).wrapping_add(1);
        e.mem.set_u32(renderer + 0x204, frames);
        e.mem.set_u32(renderer + 0x200, 0);
    }
}

// Typed from 00b6b790
pub fn leave_mode(e: &mut Engine) {
    let renderer = e.global::<u32>(GLOBAL_011F4748);
    typed_call!(FAMILY, 0x00b6_b6c0, release_all(e));
    if e.mem.u32(renderer + 0x200) == 2 && e.vcall(renderer, 0x180, &args![]).bool() {
        e.mem.set_u32(renderer + 0x200, 0);
    }
}

// Typed from 00b6b7d0
pub fn begin(e: &mut Engine, group: u32, flags: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Frame, |e| {
        begin_group_in(e, group, flags);
    });
}

// Typed from 00b6b840
pub fn begin_held(e: &mut Engine) {
    if e.global::<u32>(TARGET_COUNT_011FA020) == 0 {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Frame, begin_held_in);
}

// Typed from 00b6b890
pub fn begin_group(e: &mut Engine, flags: u32, group: u32) {
    begin_targets(e, 1, flags, group);
}

// Typed from 00b6b8d0
pub fn begin_default(e: &mut Engine, flags: u32, group: u32) {
    begin_targets(e, 2, flags, group);
}
