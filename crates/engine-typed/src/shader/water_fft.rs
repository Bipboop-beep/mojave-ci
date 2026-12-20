//! BSShader: water fft.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B7F10: u32 = 0x010b_7f10;

const CONSTANT_0101712C: u32 = 0x0101_712c;

const CONSTANT_010249D8: u32 = 0x0102_49d8;

const HALF_01016248: u32 = 0x0101_6248;

const PARAMETER_0120005C: u32 = 0x0120_005c;

const PARAMETER_01200060: u32 = 0x0120_0060;

const PARAMETER_01200064: u32 = 0x0120_0064;

const PARAMETER_01200068: u32 = 0x0120_0068;

const EFFECT_0120006C: u32 = 0x0120_006c;

const LARGE_GRID_01200059: u32 = 0x0120_0059;

const GRID_SIZE_01200054: u32 = 0x0120_0054;

const GRID_SHIFT_01200050: u32 = 0x0120_0050;

const FLAG_01200058: u32 = 0x0120_0058;

const INVERSE_SIZE_0120004C: u32 = 0x0120_004c;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const SPEED_011F940C: u32 = 0x011f_940c;

const DIVISOR_0104F2F0: u32 = 0x0104_f2f0;

const RAND_MAX_01029790: u32 = 0x0102_9790;

const TABLE_VALUES_011ADA18: u32 = 0x011a_da18;

const TABLE_THRESHOLDS_011ADA24: u32 = 0x011a_da24;

const PI_0101FF40: u32 = 0x0101_ff40;

const DEGREES_0104ED58: u32 = 0x0104_ed58;

const AMPLITUDE_DIVISOR_0108C160: u32 = 0x0108_c160;

const GRAVITY_010B7F30: u32 = 0x010b_7f30;

const DIVISOR_010731A8: u32 = 0x0107_31a8;

const MINUS_ONE_0101A6B0: u32 = 0x0101_a6b0;

const ZERO_01012060: u32 = 0x0101_2060;

const QUARTER_010290B0: u32 = 0x0102_90b0;

const HALF_DOUBLE_01011588: u32 = 0x0101_1588;

const WORD_SCALE_010217D0: u32 = 0x0102_17d0;

const MINUS_TWO_PI_010B7F38: u32 = 0x010b_7f38;

const MINUS_TWO_0106D4C8: u32 = 0x0106_d4c8;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const WAVE_STEP_010B7F40: u32 = 0x010b_7f40;

const PASS_STEP_010B7E98: u32 = 0x010b_7e98;

const PASS_OFFSET_010B7F48: u32 = 0x010b_7f48;

const FOUR_0101E570: u32 = 0x0101_e570;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::effects::set_at;

fn table_index(e: &Engine, r: f64) -> u32 {
    let threshold = |k: u32| x87_load32(e.global::<u32>(TABLE_THRESHOLDS_011ADA24 + 8 * k));
    let mut k = 0u32;
    if threshold(0) < r {
        loop {
            k += 1;
            if !(threshold(k) < r) {
                break;
            }
        }
    }
    k
}

fn double_at(e: &Engine, addr: u32) -> f64 {
    f64::from_bits(e.global::<u64>(addr))
}

fn array_bytes(count: u32, size: u32) -> u32 {
    count.checked_mul(size).unwrap_or(u32::MAX)
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn d3d_texture(e: &mut Engine, holder: u32) -> u32 {
    let texture = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let renderer_data = e.mem.u32(texture + 0x24);
    e.vcall(renderer_data, 0x9c, &args![]).u32()
}

fn with_locked(e: &mut Engine, texture: u32, body: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(8, |e, locked| {
        engine_core::native_draw::lock_rect(e, texture, 0, locked.addr(), 0, 0);
        let bits = e.mem.u32(locked.addr() + 4);
        body(e, bits);
    });
    engine_core::native_draw::unlock_rect(e, texture, 0);
}

fn wave_number(e: &Engine, index: i32, n: i32) -> u32 {
    let half = f64::from_bits(e.global::<u64>(HALF_DOUBLE_01011588));
    let step = f64::from_bits(e.global::<u64>(WAVE_STEP_010B7F40));
    x87_store32(x87_mul(
        x87_sub(f64::from(index), x87_mul(f64::from(n), half)),
        step,
    ))
}

fn dispersion(e: &mut Engine, kx_squared: f64, ky_bits: u32) -> u32 {
    let ky = x87_load32(ky_bits);
    let k2_bits = x87_store32(x87_add(x87_mul(ky, ky), kx_squared));
    let k = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(k2_bits))
    );
    let k_bits = x87_store32(k);
    let gravity = f64::from_bits(e.global::<u64>(GRAVITY_010B7F30));
    let scaled_bits = x87_store32(x87_mul(x87_load32(k_bits), gravity));
    let omega = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(scaled_bits))
    );
    x87_quiet_bits(x87_store32(omega))
}

fn wave_amplitude(e: &mut Engine, this: Ptr, kx_bits: u32, ky_slot: &mut u32) -> u32 {
    let kx = x87_load32(kx_bits);
    let zero_ky = x87_m32(*ky_slot) == 0.0;
    if kx == 0.0 && zero_ky {
        *ky_slot = x87_store32(0.0);
    } else {
        let ky = f32::from_bits(x87_quiet_bits(*ky_slot));
        let kx = f32::from_bits(x87_quiet_bits(kx_bits));
        let spectrum = typed_call!(FAMILY, 0x00ba_1480, spectrum(e, this, kx, ky));
        let root = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, f64::from(spectrum))
        );
        *ky_slot = x87_quiet_bits(x87_store32(root));
    }
    let random = typed_call!(FAMILY, 0x00ba_13d0, random(e, 0.0, 1.0));
    let random_bits = x87_store32(f64::from(random));
    let value = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    let divisor = f64::from_bits(e.global::<u64>(RAND_MAX_01029790));
    let unit_bits = x87_store32(x87_div(f64::from(value), divisor));
    let unit = x87_load32(unit_bits);
    let pi = f64::from_bits(e.global::<u64>(PI_0101FF40));
    let angle_bits = x87_store32(x87_mul(x87_add(unit, unit), pi));
    let sine = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a0a0,
        crate::crt::trig::ci_sin(e, x87_load32(angle_bits))
    );
    let sine_bits = x87_quiet_bits(x87_store32(sine));
    let product = x87_mul(
        x87_mul(x87_load32(random_bits), x87_m32(*ky_slot)),
        x87_m32(sine_bits),
    );
    x87_quiet_bits(x87_store32(product))
}

fn cell(e: &Engine, this: u32, rows: u32, row: i32, column: i32) -> u32 {
    let row = e
        .mem
        .u32(e.mem.u32(this + rows).wrapping_add(4 * row.cast_unsigned()));
    row.wrapping_add(4 * column.cast_unsigned())
}

fn effect_and_param(e: &Engine, this: u32, index: u32) -> (u32, u32) {
    let effect = e.mem.u32(e.mem.u32(this + 0xc) + 4 * index);
    let effect = if effect == 0 || effect.wrapping_sub(0x6c) == 0 {
        0
    } else {
        effect
    };
    (effect, e.mem.u32(e.mem.u32(this + 0x1c) + 4 * index))
}

fn set_textures(e: &mut Engine, effect: u32, textures: [u32; 3]) {
    for (index, texture) in textures.iter().enumerate() {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3cb0,
            crate::scene::frame::effect_set_texture(
                e,
                crate::word_as(effect),
                u32::try_from(index).unwrap(),
                crate::word_as(*texture),
                0
            )
        );
    }
}

fn rotate(e: &mut Engine, b: u32, c: u32, d: u32) {
    typed_call!(
        FAMILY,
        0x00ba_3940,
        crate::shader::effect_texture::assign(e, crate::word_as(d), crate::word_as(b))
    );
    typed_call!(
        FAMILY,
        0x00ba_3940,
        crate::shader::effect_texture::assign(e, crate::word_as(b), crate::word_as(c))
    );
    typed_call!(
        FAMILY,
        0x00ba_3940,
        crate::shader::effect_texture::assign(e, crate::word_as(c), crate::word_as(d))
    );
}

fn set_pass_constant(e: &mut Engine, this: u32, param: u32, index: i32) {
    let step = f64::from_bits(e.global::<u64>(PASS_STEP_010B7E98));
    let offset = f64::from_bits(e.global::<u64>(PASS_OFFSET_010B7F48));
    let value_bits = x87_store32(x87_add(x87_mul(f64::from(index), step), offset));
    let value = x87_quiet_bits(value_bits);
    e.mem.set_u32(this + 0xb4, value);
    let four = x87_quiet_bits(e.global::<u32>(FOUR_0101E570));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            1,
            crate::word_as(value),
            crate::word_as(four),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}
// Typed from 00ba1250
pub fn free_texture_memory(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [0x78u32, 0x88, 0x58, 0x68, 0x98] {
        let holder = base + offset;
        if typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(holder))
        ) != 0
        {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_39a0,
                crate::scene::frame::return_rendered_texture(e, crate::word_as(holder))
            );
        }
    }
    e.mem.set_u8(base + 0xb8, 0);
}

// Typed from 00ba12d0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B7F10);
    for index in 0..0xcu32 {
        let element = e.mem.u32(base + 0x1c).wrapping_add(4 * index);
        if e.mem.u32(element) != 0 {
            let param = e.mem.u32(element);
            if param != 0 {
                e.vcall(param, 0, &args![1u32]);
            }
            set_at(e, base + 0x18, index, 0);
        }
    }
    for offset in [0x98u32, 0x88, 0x78, 0x68, 0x58] {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + offset))
        );
    }
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba13b0
pub fn active(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let speed = x87_load32(e.global::<u32>(SPEED_011F940C));
    let divisor = f64::from_bits(e.global::<u64>(DIVISOR_0104F2F0));
    let scale = x87_m32(e.global::<u32>(PARAMETER_0120005C));
    let value = x87_mul(x87_div(speed, divisor), scale);
    e.mem.set_u32(this.addr() + 0xb0, x87_store32(value));
    true
}

// Typed from 00ba13d0
pub fn random(e: &mut Engine, offset: f32, scale: f32) -> f32 {
    let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    let divisor = f64::from_bits(e.global::<u64>(RAND_MAX_01029790));
    let r_bits = x87_store32(x87_div(f64::from(random), divisor));
    let half = x87_load32(e.global::<u32>(HALF_01016248));
    let r = x87_load32(r_bits);
    let value = if !(r >= half) {
        let q_bits = x87_store32(x87_sub(1.0, r));
        let k = table_index(e, x87_load32(q_bits));
        x87_sub(1.0, x87_m32(e.global::<u32>(TABLE_VALUES_011ADA18 + 8 * k)))
    } else {
        let k = table_index(e, r);
        x87_load32(e.global::<u32>(TABLE_VALUES_011ADA18 + 8 * k))
    };
    let value_bits = x87_store32(value);
    let result = x87_add(
        x87_mul(x87_load32(value_bits), x87_m32(scale.to_bits())),
        x87_m32(offset.to_bits()),
    );
    f32::from_bits(x87_quiet_bits(x87_store32(result)))
}

// Typed from 00ba1480
pub fn spectrum(e: &mut Engine, _this: Ptr, x: f32, y: f32) -> f32 {
    let ld = x87_load32;
    let angle_bits = x87_store32(x87_div(
        x87_mul(
            ld(e.global::<u32>(PARAMETER_01200064)),
            double_at(e, PI_0101FF40),
        ),
        double_at(e, DEGREES_0104ED58),
    ));
    let amplitude_bits = x87_store32(x87_div(
        ld(e.global::<u32>(PARAMETER_01200060)),
        double_at(e, AMPLITUDE_DIVISOR_0108C160),
    ));
    let wind = ld(e.global::<u32>(PARAMETER_01200068));
    let length_bits = x87_store32(x87_div(x87_mul(wind, wind), double_at(e, GRAVITY_010B7F30)));
    let small_bits = x87_store32(x87_div(ld(length_bits), double_at(e, DIVISOR_010731A8)));
    let a = ld(x.to_bits());
    let b = ld(y.to_bits());
    let bb = x87_mul(b, b);
    let aa = x87_mul(a, a);
    let k2_bits = x87_store32(x87_add(aa, bb));
    let cosine = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f70,
        crate::crt::trig::ci_cos(e, ld(angle_bits))
    );
    let cosine_bits = x87_store32(cosine);
    let along_x = x87_mul(ld(cosine_bits), x87_m32(x.to_bits()));
    let sine = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a0a0,
        crate::crt::trig::ci_sin(e, ld(angle_bits))
    );
    let sine_bits = x87_store32(sine);
    let dot = x87_add(x87_mul(ld(sine_bits), x87_m32(y.to_bits())), along_x);
    let mut dot_bits = x87_store32(dot);
    if ld(dot_bits) < double_at(e, ZERO_01012060) {
        dot_bits = x87_store32(0.0);
    }
    let length = ld(length_bits);
    let dot = ld(dot_bits);
    let k2 = ld(k2_bits);
    let product = x87_mul(x87_mul(length, length), k2);
    let exponent_bits = x87_store32(x87_div(double_at(e, MINUS_ONE_0101A6B0), product));
    let falloff = typed_call!(
        crate::crt::FAMILY,
        0x00ec_ae6c,
        crate::crt::math_a::ci_exp(e, ld(exponent_bits))
    );
    let falloff_bits = x87_store32(falloff);
    let spectrum = x87_mul(
        x87_mul(ld(falloff_bits), x87_mul(dot, dot)),
        x87_m32(amplitude_bits),
    );
    let cube = x87_mul(x87_mul(k2, k2), ld(k2_bits));
    let mut spectrum_bits = x87_store32(x87_div(spectrum, cube));
    let small = ld(small_bits);
    let damping_bits = x87_store32(x87_mul(x87_mul(-ld(k2_bits), small), small));
    let damping = typed_call!(
        crate::crt::FAMILY,
        0x00ec_ae6c,
        crate::crt::math_a::ci_exp(e, ld(damping_bits))
    );
    let damping_bits = x87_quiet_bits(x87_store32(damping));

    if 0.0 > x87_m32(dot_bits) {
        spectrum_bits = x87_store32(x87_mul(ld(spectrum_bits), double_at(e, QUARTER_010290B0)));
    }
    let result = x87_mul(ld(damping_bits), x87_m32(spectrum_bits));
    f32::from_bits(x87_quiet_bits(x87_store32(result)))
}

// Typed from 00ba15e0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B7F10);
    for block in (0x58u32..=0x98).step_by(0x10) {
        for byte in 0..3u32 {
            e.mem.set_u8(base + block + byte, 0);
        }
        for word in [4u32, 8, 0xc] {
            e.mem.set_u32(base + block + word, 0);
        }
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 10)
    );
    let five = x87_quiet_bits(e.global::<u32>(CONSTANT_0101712C));
    e.set_global(PARAMETER_01200068, five);
    e.set_global(EFFECT_0120006C, base);
    let ninety = x87_quiet_bits(e.global::<u32>(CONSTANT_010249D8));
    e.set_global(PARAMETER_01200064, ninety);
    let half = x87_quiet_bits(e.global::<u32>(HALF_01016248));
    e.set_global(PARAMETER_01200060, half);
    e.set_global(PARAMETER_0120005C, 0x3f80_0000u32);
    e.mem.set_u32(base + 0xb0, 0);
    e.mem.set_u32(base + 0xb4, 0);
    if e.global::<u8>(LARGE_GRID_01200059) != 0 {
        e.set_global(GRID_SIZE_01200054, 0x100u32);
        e.set_global(GRID_SHIFT_01200050, 8u32);
    } else {
        e.set_global(GRID_SIZE_01200054, 0x80u32);
        e.set_global(GRID_SHIFT_01200050, 7u32);
    }
    let size = f64::from(e.global::<i32>(GRID_SIZE_01200054));
    e.set_global(FLAG_01200058, 1u8);
    let inverse = x87_store32(x87_div(1.0, size));
    e.set_global(INVERSE_SIZE_0120004C, inverse);
    this
}

// Typed from 00ba1770
pub fn setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 0xc)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            crate::word_as(base + 0x28),
            0xa
        )
    );
    for index in 0..7u32 {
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
            crate::shader::effect_parameters::init_map(e, crate::word_as(param), 2, 3)
        );
        e.mem.set_u8(param + 0x55, 0);
        set_at(e, base + 0x18, index, param);
        let effect = e.mem.u32(e.mem.u32(manager + 8) + 0x174 + 4 * index);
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

// Typed from 00ba1ac0
pub fn fill_utility(e: &mut Engine, this: Ptr, size: u32, passes: u32) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1d);
    let n = size.cast_signed();
    let positions = allocate(e, array_bytes(size, 4));
    let words = allocate(e, array_bytes(size, 2));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(positions),
            0,
            crate::word_as(size.wrapping_mul(4))
        )
    );
    let texture = d3d_texture(e, this.addr() + 0x88);
    let half = x87_load64(e.global::<u64>(HALF_DOUBLE_01011588));
    if n > 0 {
        let count_bits = x87_store32(f64::from(n));
        let count = x87_load32(count_bits);
        for index in 0..n {
            let shifted_bits = x87_store32(x87_add(f64::from(index), half));
            let position = x87_div(x87_load32(shifted_bits), count);
            e.mem
                .set_u32(positions + 4 * index.cast_unsigned(), x87_store32(position));
        }
    }
    if n > 0 {
        let half_count = n >> 1;
        let mut j = 0i32;
        for i in 0..n {
            if i > j {
                let first = positions.wrapping_add(4 * j.cast_unsigned());
                let second = positions.wrapping_add(4 * i.cast_unsigned());
                let kept = x87_quiet_bits(e.mem.u32(first));
                let moved = x87_quiet_bits(e.mem.u32(second));
                e.mem.set_u32(first, moved);
                e.mem.set_u32(second, x87_quiet_bits(kept));
            }
            let mut m = half_count;
            while j >= m && m >= 2 {
                j -= m;
                m >>= 1;
            }
            j = j.wrapping_add(m);
        }
    }
    if n > 0 {
        let scale = x87_load64(e.global::<u64>(WORD_SCALE_010217D0));
        for index in 0..n.cast_unsigned() {
            let value = x87_load32(e.mem.u32(positions + 4 * index));
            let word = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_mul(value, scale)); registers x87_mul(value, scale)).u32();
            e.mem
                .set_u16(words + 2 * index, u16::try_from(word & 0xffff).unwrap());
        }
    }
    with_locked(e, texture, |e, bits| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(bits),
                crate::word_as(words),
                crate::word_as(size.wrapping_add(size))
            )
        );
    });
    e.call(
        MEMORY_DEALLOCATE_00AA4060,
        &args![MEMORY_MANAGER, positions],
    );
    e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, words]);
    let texture = d3d_texture(e, this.addr() + 0x78);
    let buffer = allocate(e, array_bytes(size << 6, 4));
    let bytes = size << 8;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(buffer), 0, crate::word_as(bytes))
    );
    let mut step = 1i32;
    let mut base = 0i32;
    for _ in 0..(if (passes.cast_signed()) > 0 {
        passes
    } else {
        0
    }) {
        let span = step.wrapping_add(step);
        let theta_bits = x87_store32(x87_div(
            f64::from_bits(e.global::<u64>(MINUS_TWO_PI_010B7F38)),
            f64::from(span.wrapping_neg()),
        ));
        let half_angle_bits = x87_store32(x87_mul(half, x87_m32(theta_bits)));
        let sine = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a0a0,
            crate::crt::trig::ci_sin(e, x87_load32(half_angle_bits))
        );
        let sine_bits = x87_quiet_bits(x87_store32(sine));
        let s = x87_load32(sine_bits);
        let factor = x87_load64(e.global::<u64>(MINUS_TWO_0106D4C8));
        let alpha_bits = x87_store32(x87_mul(s, x87_mul(factor, s)));
        let beta = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a0a0,
            crate::crt::trig::ci_sin(e, x87_load32(theta_bits))
        );
        let beta_bits = x87_quiet_bits(x87_store32(beta));
        let mut real_bits = x87_store32(1.0);
        let mut imaginary_bits = x87_store32(0.0);
        let alpha = x87_load32(alpha_bits);
        let beta = x87_load32(beta_bits);
        for m in 0..step.max(0) {
            let real = x87_load32(real_bits);
            let imaginary = x87_load32(imaginary_bits);
            if m < n {
                let count = x87_load32(x87_store32(f64::from(n)));
                let mut k = m;
                let mut low = buffer.wrapping_add((m.wrapping_add(base).cast_unsigned()) << 4);
                let mut high = buffer
                    .wrapping_add((m.wrapping_add(base).wrapping_add(step).cast_unsigned()) << 4);
                loop {
                    let far = x87_div(x87_add(f64::from(step.wrapping_add(k)), half), count);
                    e.mem.set_u32(high, x87_store32(-far));
                    let near_bits = x87_store32(x87_div(x87_add(f64::from(k), half), count));
                    let near = x87_quiet_bits(near_bits);
                    e.mem.set_u32(high + 4, near);
                    e.mem.set_u32(low + 4, near);
                    e.mem.set_u32(low, x87_store32(far));
                    e.mem.set_u32(high + 8, x87_store32(real));
                    e.mem.set_u32(high + 0xc, x87_store32(imaginary));
                    e.mem.set_u32(low + 8, x87_store32(real));
                    e.mem.set_u32(low + 0xc, x87_store32(imaginary));
                    let stride = (span.cast_unsigned()) << 4;
                    high = high.wrapping_add(stride);
                    low = low.wrapping_add(stride);
                    k = k.wrapping_add(span);
                    if k >= n {
                        break;
                    }
                }
            }

            real_bits = x87_store32(real);
            let turned = x87_add(
                real,
                x87_sub(x87_mul(real, alpha), x87_mul(imaginary, beta)),
            );
            let next_real_bits = x87_store32(turned);
            let next_imaginary = x87_add(
                imaginary,
                x87_add(x87_mul(imaginary, alpha), x87_mul(beta, x87_m32(real_bits))),
            );
            imaginary_bits = x87_store32(next_imaginary);
            real_bits = next_real_bits;
        }
        base = base.wrapping_add(n);
        step = span;
    }
    with_locked(e, texture, |e, bits| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(bits),
                crate::word_as(buffer),
                crate::word_as(bytes)
            )
        );
    });
    e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, buffer]);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
}

// Typed from 00ba1f20
pub fn copy_spectrum(e: &mut Engine, this: Ptr, refill: Ptr) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1d);
    let grid = |e: &Engine| e.global::<u32>(GRID_SIZE_01200054).cast_signed();
    let element = |e: &Engine, rows: u32, row: i32, column: i32| {
        let row = e
            .mem
            .u32(e.mem.u32(base + rows).wrapping_add(4 * row.cast_unsigned()));
        x87_quiet_bits(e.mem.u32(row.wrapping_add(4 * column.cast_unsigned())))
    };
    if e.mem.u8(refill.addr()) != 0 {
        let texture = d3d_texture(e, base + 0x58);
        with_locked(e, texture, |e, bits| {
            let mut out = bits;
            let mut row = 0;
            while row < grid(e) {
                let mut column = 0;
                while column < grid(e) {
                    let word = element(e, 0xa8, row, column);
                    column += 1;
                    e.mem.set_u32(out, word);
                    out = out.wrapping_add(4);
                }
                row += 1;
            }
        });
        e.mem.set_u8(refill.addr(), 0);
    }
    let texture = d3d_texture(e, base + 0x68);
    with_locked(e, texture, |e, bits| {
        let mut out = bits;
        let mut row = 0;
        while row < grid(e) {
            let mut column = 0;
            while column < grid(e) {
                for _ in 0..2 {
                    let n = grid(e);
                    let word = element(e, 0xac, n - row, n - column);
                    e.mem.set_u32(out, word);
                    out = out.wrapping_add(4);
                }
                for _ in 0..2 {
                    let word = element(e, 0xac, row, column);
                    e.mem.set_u32(out, word);
                    out = out.wrapping_add(4);
                }
                column += 1;
            }
            row += 1;
        }
    });
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
}

// Typed from 00ba20e0
pub fn update_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1d);
    let grid = |e: &Engine| e.global::<u32>(GRID_SIZE_01200054).cast_signed();
    let mut n = grid(e);
    let mut row = 0i32;
    while row < n.wrapping_add(1) {
        let heights = e
            .mem
            .u32(e.mem.u32(base + 0xa8).wrapping_add(4 * row.cast_unsigned()));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(heights),
                0,
                crate::word_as((n.cast_unsigned()).wrapping_mul(4).wrapping_add(1))
            )
        );
        let n2 = grid(e);
        let amplitudes = e
            .mem
            .u32(e.mem.u32(base + 0xac).wrapping_add(4 * row.cast_unsigned()));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(amplitudes),
                0,
                crate::word_as((n2.cast_unsigned()).wrapping_mul(4).wrapping_add(1))
            )
        );
        n = grid(e);
        if row < n {
            let heights = e
                .mem
                .u32(e.mem.u32(base + 0xa8).wrapping_add(4 * row.cast_unsigned()));
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(heights),
                    0,
                    crate::word_as((n.cast_unsigned()).wrapping_mul(4))
                )
            );
            n = grid(e);
        }
        row += 1;
    }
    let large = e.global::<u8>(LARGE_GRID_01200059) != 0;
    if n >= 0 {
        let mut x = 0i32;
        loop {
            let kx_bits = wave_number(e, x, grid(e));
            let mut y = 0i32;
            if n >= 0 {
                let kx = x87_load32(kx_bits);
                let kx_squared = x87_mul(kx, kx);
                loop {
                    let mut ky_slot = wave_number(e, y, grid(e));
                    let omega = dispersion(e, kx_squared, ky_slot);
                    e.mem.set_u32(cell(e, base, 0xa8, x, y), omega);
                    let computed = if !large {
                        true
                    } else if x < 0x20 && y < 0x20 {
                        false
                    } else {
                        let size = grid(e);
                        let edge = size - 0x20;
                        if x > edge && y < 0x20 {
                            let from = cell(e, base, 0xac, x - size + 0x40, y);
                            let word = x87_quiet_bits(e.mem.u32(from));
                            e.mem.set_u32(cell(e, base, 0xac, x, y), word);
                            false
                        } else if x < 0x20 && y > edge {
                            let from = cell(e, base, 0xac, x, y - size + 0x40);
                            let word = x87_quiet_bits(e.mem.u32(from));
                            e.mem.set_u32(cell(e, base, 0xac, x, y), word);
                            false
                        } else if x > edge && y > edge {
                            let shift = 0x40 - size;
                            let from = cell(e, base, 0xac, shift + x, shift + y);
                            let word = x87_quiet_bits(e.mem.u32(from));
                            e.mem.set_u32(cell(e, base, 0xac, x, y), word);
                            false
                        } else {
                            true
                        }
                    };
                    if computed {
                        let amplitude = wave_amplitude(e, this, kx_bits, &mut ky_slot);
                        e.mem.set_u32(cell(e, base, 0xac, x, y), amplitude);
                    }
                    n = grid(e);
                    y += 1;
                    if y > n {
                        break;
                    }
                }
            }
            x += 1;
            if x > n {
                break;
            }
        }
    }
    e.with_stack(4, |e, refill| {
        e.mem.set_u8(refill.addr(), 1);
        typed_call!(FAMILY, 0x00ba_1f20, copy_spectrum(e, this, refill));
    });
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
}

// Typed from 00ba2590
pub fn update_buffers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let grid = |e: &Engine| e.global::<u32>(GRID_SIZE_01200054);
    let heights = allocate(e, array_bytes(grid(e).wrapping_add(1), 4));
    e.mem.set_u32(base + 0xa8, heights);
    let amplitudes = allocate(e, array_bytes(grid(e).wrapping_add(1), 4));
    e.mem.set_u32(base + 0xac, amplitudes);
    let mut row = 0i32;
    while row < grid(e).wrapping_add(1).cast_signed() {
        let block = allocate(e, array_bytes(grid(e).wrapping_add(1), 4));
        let rows = e.mem.u32(base + 0xa8);
        e.mem
            .set_u32(rows.wrapping_add(4 * row.cast_unsigned()), block);
        let block = allocate(e, array_bytes(grid(e).wrapping_add(1), 4));
        let rows = e.mem.u32(base + 0xac);
        e.mem
            .set_u32(rows.wrapping_add(4 * row.cast_unsigned()), block);
        row += 1;
    }
    typed_call!(FAMILY, 0x00ba_20e0, update_constants(e, this));
    let size = grid(e);
    let shift = e.global::<u32>(GRID_SHIFT_01200050);
    typed_call!(FAMILY, 0x00ba_1ac0, fill_utility(e, this, size, shift));
    let mut row = 0i32;
    while row < grid(e).wrapping_add(1).cast_signed() {
        for rows in [0xa8u32, 0xac] {
            let block = e
                .mem
                .u32(e.mem.u32(base + rows).wrapping_add(4 * row.cast_unsigned()));
            e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, block]);
        }
        row += 1;
    }
    for rows in [0xa8u32, 0xac] {
        let block = e.mem.u32(base + rows);
        e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, block]);
    }
    e.mem.set_u32(base + 0xa8, 0);
    e.mem.set_u32(base + 0xac, 0);
    e.mem.set_u8(base + 0xb8, 1);
}

// Typed from 00ba26f0
pub fn initialize(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, kind) in [(0x88u32, 0xdu32), (0x78, 0xe), (0x58, 0xf), (0x68, 0x10)] {
        let holder = base + offset;
        if typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(holder))
        ) == 0
        {
            typed_call!(
                FAMILY,
                0x00ba_3840,
                crate::shader::effect_texture::borrow(
                    e,
                    crate::word_as(holder),
                    crate::word_as(kind)
                )
            );
        }
    }
    typed_call!(FAMILY, 0x00ba_2590, update_buffers(e, this));
}

// Typed from 00ba2760
pub fn render(e: &mut Engine, this: Ptr, first: u32, second: u32, active: u32, _unused_3: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0xb8) == 0 {
        typed_call!(FAMILY, 0x00ba_26f0, initialize(e, this));
    }
    let passes = e.global::<u32>(GRID_SHIFT_01200050).cast_signed();
    if e.mem.u8(base + 5) != 0 {
        let value = e.vcall(base, 0x1c, &args![active]).u8();
        e.mem.set_u8(base + 5, value);
    }
    e.with_stack(0x40, |e, frame| {
        let c = frame.addr();
        let b = c + 0x10;
        let d = c + 0x20;
        let a = c + 0x30;
        let clear = |e: &mut Engine, texture: u32| {
            for offset in 0..3 {
                e.mem.set_u8(texture + offset, 0);
            }
            for offset in [4u32, 8, 0xc] {
                e.mem.set_u32(texture + offset, 0);
            }
        };
        clear(e, a);
        clear(e, b);
        clear(e, c);
        for texture in [a, c, b] {
            typed_call!(
                FAMILY,
                0x00ba_3840,
                crate::shader::effect_texture::borrow(e, crate::word_as(texture), 7)
            );
        }
        clear(e, d);
        let render = |e: &mut Engine, effect: u32, param: u32| {
            e.vcall(effect, 4, &args![first, second, param, 1u32]);
        };
        let (effect, param) = effect_and_param(e, base, 0);
        let scale = x87_quiet_bits(e.mem.u32(base + 0xb0));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(param),
                0,
                crate::word_as(scale),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        set_textures(e, effect, [a, base + 0x68, base + 0x58]);
        render(e, effect, param);
        let (effect, param) = effect_and_param(e, base, 3);
        set_textures(e, effect, [c, base + 0x88, a]);
        render(e, effect, param);
        rotate(e, b, c, d);
        let (effect, param) = effect_and_param(e, base, 1);
        let mut pass = 0;
        while pass < passes {
            set_pass_constant(e, base, param, pass);
            set_textures(e, effect, [c, base + 0x78, b]);
            render(e, effect, param);
            rotate(e, b, c, d);
            pass += 1;
        }
        let (effect, param) = effect_and_param(e, base, 4);
        set_textures(e, effect, [c, base + 0x88, b]);
        render(e, effect, param);
        rotate(e, b, c, d);
        let (effect, param) = effect_and_param(e, base, 2);
        let mut pass = 0;
        while pass < passes {
            set_pass_constant(e, base, param, pass);
            let last = pass == passes - 1;
            let first_texture = if last {
                e.mem.u32(e.mem.u32(base + 0x2c) + 4)
            } else {
                c
            };
            set_textures(e, effect, [first_texture, base + 0x78, b]);
            render(e, effect, param);
            if !last {
                rotate(e, b, c, d);
            }
            pass += 1;
        }
        let (effect, param) = if e.global::<u8>(FLAG_01200058) != 0 {
            let (effect, param) = effect_and_param(e, base, 5);
            let four = x87_quiet_bits(e.global::<u32>(FOUR_0101E570));
            let inverse = x87_quiet_bits(e.global::<u32>(INVERSE_SIZE_0120004C));
            typed_call!(
                FAMILY,
                0x00b8_a790,
                crate::shader::effect_parameters::set_pixel(
                    e,
                    crate::word_as(param),
                    2,
                    crate::word_as(inverse),
                    crate::word_as(four),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            (effect, param)
        } else {
            effect_and_param(e, base, 6)
        };
        let textures = e.mem.u32(base + 0x2c);
        let texture_0 = e.mem.u32(textures);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3cb0,
            crate::scene::frame::effect_set_texture(
                e,
                crate::word_as(effect),
                0,
                crate::word_as(texture_0),
                0
            )
        );
        let texture_1 = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3cb0,
            crate::scene::frame::effect_set_texture(
                e,
                crate::word_as(effect),
                1,
                crate::word_as(texture_1),
                0
            )
        );
        render(e, effect, param);
        for texture in [a, c, b] {
            if typed_call!(
                FAMILY,
                0x00ba_3780,
                crate::shader::effect_texture::texture(e, crate::word_as(texture))
            ) != 0
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_39a0,
                    crate::scene::frame::return_rendered_texture(e, crate::word_as(texture))
                );
            }
        }
        for texture in [d, c, b, a] {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture))
            );
        }
    });
}
