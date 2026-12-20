//! BSShader: displacement.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B7EC8: u32 = 0x010b_7ec8;

const EFFECT_011FFFF8: u32 = 0x011f_fff8;

const FLAG_011F4AC0: u32 = 0x011f_4ac0;

const CONSTANT_0101E2BC: u32 = 0x0101_e2bc;

const CONSTANT_01018180: u32 = 0x0101_8180;

const CONSTANT_010231A4: u32 = 0x0102_31a4;

const CONSTANT_01013EA4: u32 = 0x0101_3ea4;

const CONSTANT_010231A8: u32 = 0x0102_31a8;

const CONSTANT_010181BC: u32 = 0x0101_81bc;

const PARAMETER_011FFFF4: u32 = 0x011f_fff4;

const FLOATS_01200004: u32 = 0x0120_0004;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::effects::set_at;
// Typed from 00ba02f0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B7EC8);
    e.mem.set_u32(base + 0x58, 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 2)
    );
    e.set_global(EFFECT_011FFFF8, base);
    e.set_global(FLAG_011F4AC0, 0u8);
    let loaded = |e: &Engine, constant: u32| x87_quiet_bits(e.global::<u32>(constant));
    let tenth = loaded(e, CONSTANT_0101E2BC);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x64, tenth);
    e.mem.set_u32(base + 0x68, tenth);
    e.mem.set_u32(base + 0x6c, 0x3f80_0000);
    e.mem.set_u32(base + 0x70, 0);
    e.set_global(PARAMETER_011FFFF4, 0u32);
    let second = loaded(e, CONSTANT_01018180);
    let third = loaded(e, CONSTANT_010231A4);
    let words = [
        tenth,
        second,
        third,
        loaded(e, CONSTANT_01013EA4),
        loaded(e, CONSTANT_010231A8),
        second,
        third,
        loaded(e, CONSTANT_010181BC),
    ];
    for (index, word) in (0u32..).zip(words) {
        e.set_global(FLOATS_01200004 + 4 * index, word);
    }
    super::bs_shader::clear_pointer(e, base + 0x58);
    this
}

// Typed from 00ba0400
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B7EC8);
    for index in 0..9u32 {
        let element = e.mem.u32(base + 0x1c).wrapping_add(4 * index);
        if e.mem.u32(element) != 0 {
            let param = e.mem.u32(element);
            if param != 0 {
                e.vcall(param, 0, &args![1u32]);
            }
            set_at(e, base + 0x18, index, 0);
        }
    }
    let pointer = e.mem.u32(base + 0x58);
    if pointer != 0 {
        super::bs_shader::release_reference(e, pointer);
    }
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba04c0
pub fn setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 9)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 2)
    );
    for index in 0..9u32 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
            .u32();
        let param = if block != 0 {
            typed_call!(
                FAMILY,
                0x00b8_a9e0,
                crate::shader::effect_parameters::construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00b8_ab10,
            crate::shader::effect_parameters::init_map(e, crate::word_as(param), 2, 6)
        );
        e.mem.set_u8(param + 0x55, 0);
        if matches!(index, 0 | 1 | 6 | 7 | 8) {
            typed_call!(
                FAMILY,
                0x00b8_a7c0,
                crate::shader::effect_parameters::select_map(e, crate::word_as(param))
            );
        }
        set_at(e, base + 0x18, index, param);
        let effect = e.mem.u32(e.mem.u32(manager + 8) + 0x1a4 + 4 * index);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(effect),
                crate::word_as(param),
                0
            )
        );
    }
}
