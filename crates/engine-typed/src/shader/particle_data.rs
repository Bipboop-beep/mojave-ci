//! BSShader: particle data.
use super::{layout::BSShaderProperty, FAMILY};
use engine_core::prelude::*;

use engine_core::types::NiTArray;
crate::image! {
    /// `ParticleShaderProperty` (Xbox PDB), using PC field offsets.
    pub struct ParticleShaderProperty / ParticleShaderPropertyImage: 0x14c {
        0x00 bytes_00: [u8; 96],
        0x60 pInstanceData: u32,
        0x64 eEmitterType: u32,
        0x68 fRayLength: u32,
        0x6c bWorldspace: u8,
        0x6d bytes_6d: [u8; 3],
        0x70 iParticleCount: i32,
        0x74 fGenerateRemainder: u32,
        0x78 fMaxParticleRatio: u32,
        0x7c fLifetime: u32,
        0x80 fLifeVar: u32,
        0x84 fNormalSpeed: u32,
        0x88 fNormalSpeedVar: u32,
        0x8c bytes_8c: [u8; 28],
        0xa8 fRotate: u32,
        0xac fRotateVar: u32,
        0xb0 fRotateSpeed: u32,
        0xb4 fRotateSpeedVar: u32,
        0xb8 bytes_b8: [u8; 76],
        0x104 fTimer: u32,
        0x108 bytes_108: [u8; 16],
        0x118 spBaseTexture: u32,
        0x11c TargetArray: u32,
        0x120 bytes_120: [u8; 12],
        0x12c pMyGeometry: u32,
        0x130 bytes_130: [u8; 4],
        0x134 fTextureCountX: u32,
        0x138 fTextureCountY: u32,
        0x13c bytes_13c: [u8; 16],
    }
}

const PARTICLE_PROPERTY_VTABLE: u32 = 0x010b_8250;

const PARTICLE_PROPERTY_RTTI: u32 = 0x0120_0434;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const TARGET_ARRAY_COMPACT: u32 = 0x004a_fc80;

const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;

const TARGET_ARRAY_VTABLE: u32 = 0x0101_fbcc;

const POINTER_DESTRUCT: u32 = 0x0045_cec0;

const BIP_PREFIX: u32 = 0x0102_05ac;

const NULL_NAME: u32 = 0x0109_b220;

const BIP01_NAME: u32 = 0x0101_e460;

const TRI_BASED_GEOM_RTTI: u32 = 0x011f_5b70;

const LIGHTING_PROPERTY_RTTI: u32 = 0x011f_a560;

const INSTANCE_INDEX: u32 = 0x0120_0420;

const INSTANCE_USERS: u32 = 0x0120_0424;

const BS_RANDOM: u32 = 0x011c_4180;

const BS_RANDOM_GUARD: u32 = 0x011c_4b4c;

const FLOAT_MAX: u32 = 0x0101_6970;

const UNUSED_BIRTH: u32 = 0x0107_cc20;

const TWO_TO_MINUS_32: u32 = 0x0102_29c0;

const DEGREES_TO_RADIANS: u32 = 0x0102_3128;

const HUNDRED: u32 = 0x0101_7a40;

const RAND_MAX: u32 = 0x0102_9790;

const ONE: u32 = 0x0101_2070;

const DOUBLE_MAX: u32 = 0x0102_31b0;

const ZERO_POINT: u32 = 0x011f_426c;

pub(super) type Particles = ParticleShaderProperty;

use super::bs_shader::release_reference as release;

fn particle_count(e: &mut Engine) -> u32 {
    typed_call!(
        FAMILY,
        0x00ba_52d0,
        crate::shader::effect_passes::element_count(e)
    )
}

fn rand(e: &mut Engine) -> i32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
}

fn signed_unit(e: &mut Engine, r: i32) -> u32 {
    let k: f64 = e.mem.f64(RAND_MAX);
    let one: f64 = e.mem.f64(ONE);
    let v = f64::from(r);
    x87_store32(x87_sub(x87_div(x87_add(v, v), k), one))
}

fn unit(e: &mut Engine, r: i32) -> u32 {
    let k: f64 = e.mem.f64(RAND_MAX);
    x87_store32(x87_div(f64::from(r), k))
}

use super::splatter_property::rtti_chain_has;

fn add_target(e: &mut Engine, this: Ptr<Particles>, object: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_eb20,
            crate::scene::children::add_first_empty(
                e,
                crate::word_as(this.addr() + 0x11c),
                crate::word_as(slot)
            )
        );
        if object != 0 {
            release(e, object);
        }
    });
}

fn store_particle(
    e: &mut Engine,
    this: Ptr<Particles>,
    index: u32,
    position: [u32; 3],
    velocity: [u32; 3],
) {
    let offset = index.wrapping_mul(0x30);
    let words = [
        position[0],
        position[1],
        position[2],
        e.get(this, Particles::fTimer),
        velocity[0],
        velocity[1],
        velocity[2],
    ];
    for (slot, word) in (0u32..).zip(words) {
        let data = e.get(this, Particles::pInstanceData);
        e.mem.set_u32(
            data.wrapping_add(offset).wrapping_add(4 * slot),
            x87_quiet_bits(word),
        );
    }
}

fn zero_point(e: &Engine) -> [u32; 3] {
    [
        e.mem.u32(ZERO_POINT),
        e.mem.u32(ZERO_POINT + 4),
        e.mem.u32(ZERO_POINT + 8),
    ]
}

fn read_point(e: &Engine, at: u32) -> [u32; 3] {
    [
        e.mem.u32(at),
        e.mem.u32(at.wrapping_add(4)),
        e.mem.u32(at.wrapping_add(8)),
    ]
}

fn write_point(e: &mut Engine, at: u32, point: [u32; 3]) {
    for (i, word) in (0u32..).zip(point) {
        e.mem.set_u32(at + 4 * i, word);
    }
}

fn random_target(
    e: &mut Engine,
    this: Ptr<Particles>,
    accept: impl Fn(&Engine, u32) -> bool,
) -> u32 {
    loop {
        let r = u32::from_ne_bytes(rand(e).to_ne_bytes());
        let count = u32::from(e.mem.u16(this.addr() + 0x126));
        let array = e.mem.u32(this.addr() + 0x120);
        let target = e.mem.u32(array.wrapping_add((r % count).wrapping_mul(4)));
        if target != 0 && accept(e, target) {
            return target;
        }
    }
}

fn blend_translations(e: &mut Engine, node: u32, parent: u32) -> [u32; 3] {
    let r = rand(e);
    let t_bits = unit(e, r);
    let t = x87_load32(t_bits);
    let u_bits = x87_store32(x87_sub(1.0, t));
    let u = x87_load32(u_bits);
    let px = x87_store32(x87_mul(x87_load32(e.mem.u32(parent + 0x8c)), u));
    let py = x87_store32(x87_mul(x87_load32(e.mem.u32(parent + 0x90)), u));
    let pz = x87_store32(x87_mul(u, x87_m32(e.mem.u32(parent + 0x94))));
    let qx = x87_store32(x87_mul(x87_load32(e.mem.u32(node + 0x8c)), t));
    let qy = x87_store32(x87_mul(x87_load32(e.mem.u32(node + 0x90)), t));
    let qz = x87_store32(x87_mul(t, x87_m32(e.mem.u32(node + 0x94))));
    [
        x87_store32(x87_add(x87_load32(qx), x87_m32(px))),
        x87_store32(x87_add(x87_load32(qy), x87_m32(py))),
        x87_store32(x87_add(x87_load32(qz), x87_m32(pz))),
    ]
}

enum Transform {
    Position,
    Direction,
}

fn transform_point(e: &mut Engine, kind: Transform, object: u32, point: [u32; 3]) -> [u32; 3] {
    e.with_stack(0x18, |e, block| {
        let input = block.addr();
        let output = block.addr() + 0xc;
        write_point(e, input, point);
        let matrix = object.wrapping_add(0x68);
        let result = match kind {
            Transform::Position => typed_call!(
                crate::forms::FAMILY,
                0x0052_4c40,
                crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                    e,
                    Ptr::new(matrix),
                    Ptr::new(output),
                    input
                )
            )
            .addr(),
            Transform::Direction => typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(
                    e,
                    Ptr::new(matrix),
                    Ptr::new(output),
                    Ptr::new(input)
                )
            )
            .addr(),
        };
        read_point(e, result)
    })
}

fn unitize(e: &mut Engine, point: [u32; 3]) -> [u32; 3] {
    e.with_stack(0xc, |e, at| {
        write_point(e, at.addr(), point);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(at))
        );
        read_point(e, at.addr())
    })
}

fn bs_random(e: &mut Engine, bound: u32) -> u32 {
    let guard = e.mem.u32(BS_RANDOM_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(BS_RANDOM_GUARD, guard | 1);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_5140,
            crate::bs_core::bsrandom::bs_random_bs_random(e, crate::word_as(BS_RANDOM))
        );
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY, 0x00aa_5230,
        crate::bs_core::bsrandom::bs_random_unsigned_int(e,
            crate::word_as(BS_RANDOM),
            crate::word_as(bound)
        ); registers BS_RANDOM, bound
    )
    .u32()
}

use super::menu_unpack::load_unsigned;

fn random_between(e: &Engine, low: u32, high: u32, random: u32) -> f64 {
    let high = x87_load32(high);
    let low = x87_load32(low);
    let span = x87_sub(high, low);
    let scaled = x87_mul(span, load_unsigned(e, random));
    let scaled = x87_mul(scaled, e.mem.f64(TWO_TO_MINUS_32));
    x87_add(low, scaled)
}

fn is_bip01(e: &Engine, name: u32) -> bool {
    let mut offset = 0u32;
    loop {
        let a = e.mem.u8(name.wrapping_add(offset));
        let b = e.mem.u8(BIP01_NAME + offset);
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
        offset += 1;
    }
}
// Typed from 00ba6e00
pub fn init(e: &mut Engine, this: Ptr<Particles>, time: f32) {
    let count = particle_count(e);
    let a = x87_store32(x87_div(
        x87_load32(e.get(this, Particles::fLifeVar)),
        x87_m32(e.get(this, Particles::fLifetime)),
    ));
    let b = x87_store32(x87_div(
        x87_load32(e.get(this, Particles::fNormalSpeedVar)),
        x87_m32(e.get(this, Particles::fNormalSpeed)),
    ));
    e.set(this, Particles::fTimer, x87_quiet_bits(time.to_bits()));
    if count == 0 {
        e.set(this, Particles::iParticleCount, 0);
        return;
    }

    let a = x87_load32(a);
    let life_low = x87_store32(x87_sub(1.0, a));
    let life_high = x87_store32(x87_add(a, 1.0));
    let b = x87_load32(b);
    let speed_low = x87_store32(x87_sub(1.0, b));
    let speed_high = x87_store32(x87_add(1.0, b));
    let max = x87_store32(x87_load32(e.mem.u32(FLOAT_MAX)));
    let unused_birth = x87_store32(x87_load32(e.mem.u32(UNUSED_BIRTH)));
    let degrees: f64 = e.mem.f64(DEGREES_TO_RADIANS);
    let hundred: f64 = e.mem.f64(HUNDRED);
    let mut offset = 0u32;
    for _ in 0..count {
        let set = |e: &mut Engine, field: u32, value: u32| {
            let data = e.get(this, Particles::pInstanceData);
            e.mem
                .set_u32(data.wrapping_add(offset).wrapping_add(field), value);
        };
        set(e, 0, max);
        set(e, 4, max);
        set(e, 8, max);
        set(e, 0xc, unused_birth);
        set(e, 0x10, 0);
        set(e, 0x14, 0);
        set(e, 0x18, 0);

        let random = bs_random(e, 0xffff_ffff);
        let life = x87_store32(random_between(e, life_low, life_high, random));
        set(e, 0x1c, x87_quiet_bits(life));

        for (field, value, variance) in [
            (0x20u32, Particles::fRotate, Particles::fRotateVar),
            (0x24, Particles::fRotateSpeed, Particles::fRotateSpeedVar),
        ] {
            let middle = e.get(this, value);
            let spread = e.get(this, variance);
            let low = x87_store32(x87_sub(x87_load32(middle), x87_m32(spread)));
            let high = x87_store32(x87_add(x87_load32(spread), x87_m32(middle)));
            let random = bs_random(e, 0xffff_ffff);
            let angle = x87_store32(random_between(e, low, high, random));
            let radians = x87_store32(x87_mul(x87_load32(angle), degrees));
            set(e, field, x87_quiet_bits(radians));
        }

        let random = bs_random(e, 0xffff_ffff);
        let speed = x87_store32(random_between(e, speed_low, speed_high, random));
        set(e, 0x28, x87_quiet_bits(speed));

        let count_x = e.get(this, Particles::fTextureCountX);
        let bound_x = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(count_x)); registers x87_load32(count_x)).u32();
        let x = bs_random(e, bound_x);
        let x = x87_store32(f64::from(i32::from_ne_bytes(x.to_ne_bytes())));
        let count_y = e.get(this, Particles::fTextureCountY);
        let bound_y = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(count_y)); registers x87_load32(count_y)).u32();
        let y = bs_random(e, bound_y);
        let y = x87_store32(f64::from(i32::from_ne_bytes(y.to_ne_bytes())));
        let y = x87_store32(x87_div(
            x87_load32(y),
            x87_m32(e.get(this, Particles::fTextureCountY)),
        ));
        let row = x87_mul(x87_load32(y), hundred);
        let column = x87_store32(x87_div(
            x87_load32(x),
            x87_m32(e.get(this, Particles::fTextureCountX)),
        ));
        let coords = x87_store32(x87_add(row, x87_m32(column)));
        set(e, 0x2c, x87_quiet_bits(coords));
        offset = offset.wrapping_add(0x30);
    }
    e.set(this, Particles::iParticleCount, 0);
}

// Typed from 00ba71d0
pub fn emit_second(e: &mut Engine, this: Ptr<Particles>, index: u32) {
    let mut position = [0u32; 3];
    let mut velocity = [0u32; 3];
    if e.mem.u16(this.addr() + 0x126) == 0 {
        position = zero_point(e);
        velocity = position;
    } else {
        let targets = e.mem.u32(this.addr() + 0x120);
        let first = e.mem.u32(targets);
        if first != 0 {
            let r = rand(e);
            let fraction = unit(e, r);
            let zero = x87_store32(0.0);
            let ray = x87_mul(
                x87_load32(e.get(this, Particles::fRayLength)),
                x87_m32(fraction),
            );
            position = [zero, x87_store32(ray), zero];
            let r = rand(e);
            let z = signed_unit(e, r);
            let r = rand(e);
            let x = signed_unit(e, r);
            velocity = unitize(e, [x87_quiet_bits(x), zero, x87_quiet_bits(z)]);
            if e.get(this, Particles::bWorldspace) != 0 {
                position = transform_point(e, Transform::Position, first, position);
                velocity = transform_point(e, Transform::Direction, first, velocity);
            }
        }
    }
    store_particle(e, this, index, position, velocity);
}

// Typed from 00ba73a0
pub fn instance_index(e: &mut Engine) -> u32 {
    let block = e.mem.u32(INSTANCE_INDEX);
    if block != 0 {
        return block;
    }
    let count = particle_count(e);
    let block = super::effect_passes::allocate_array(e, count.wrapping_mul(4), 4);
    e.mem.set_u32(INSTANCE_INDEX, block);
    let mut at = block.wrapping_add(8);
    let mut index = 0u32;
    while index < count {
        let value = x87_store32(load_unsigned(e, index));
        index += 1;
        at = at.wrapping_add(0x10);
        for back in [0x18u32, 0x14, 0x10, 0xc] {
            e.mem.set_u32(at.wrapping_sub(back), x87_quiet_bits(value));
        }
    }
    e.mem.u32(INSTANCE_INDEX)
}

// Typed from 00ba7420
#[allow(clippy::too_many_arguments)]
pub fn update_geometry(
    e: &mut Engine,
    this: Ptr<BSShaderProperty>,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(this),
            crate::word_as(0xffff_ffffu32)
        )
    );
    let list = e.get(this, BSShaderProperty::pRenderPassList);
    if e.mem.u32(list.wrapping_add(0x10)) != 0 {
        return list;
    }
    for (pass, mark) in [(0x41u32, 0xeu8), (0x241, 1)] {
        let list = e.get(this, BSShaderProperty::pRenderPassList);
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
        let list = e.get(this, BSShaderProperty::pRenderPassList);
        let size = e.mem.u32(list.wrapping_add(0x10));
        let passes = e.mem.u32(list.wrapping_add(4));
        let last = e
            .mem
            .u32(passes.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
        e.mem.set_u8(last.wrapping_add(6), mark);
    }
    e.get(this, BSShaderProperty::pRenderPassList)
}

// Typed from 00ba74a0
pub fn copy_streams(e: &mut Engine, this: Ptr<Particles>, index: u32) {
    let mut position = zero_point(e);
    let mut velocity = position;
    if e.mem.u16(this.addr() + 0x126) == 0 {
        store_particle(e, this, index, position, velocity);
        return;
    }
    let target = random_target(e, this, |e, target| e.mem.u32(target + 0xb8) != 0);
    let skin = e.mem.u32(target + 0xbc);
    if skin != 0 {
        let bones = e.mem.u32(e.mem.u32(skin + 8) + 0x44);
        let r = u32::from_ne_bytes(rand(e).to_ne_bytes());
        let bone_list = e.mem.u32(skin + 0x14);
        let bone = e
            .mem
            .u32(bone_list.wrapping_add((r % bones).wrapping_mul(4)));
        let parent = e.mem.u32(bone + 0x18);
        position = blend_translations(e, bone, parent);
        let r = rand(e);
        let z = signed_unit(e, r);
        let r = rand(e);
        let x = signed_unit(e, r);
        let direction = unitize(e, [x87_quiet_bits(x), x87_store32(0.0), x87_quiet_bits(z)]);
        velocity = transform_point(e, Transform::Direction, target, direction);
        store_particle(e, this, index, position, velocity);
        return;
    }
    let vertices = u32::from(e.mem.u16(e.mem.u32(target + 0xb8) + 8));
    let r = u32::from_ne_bytes(rand(e).to_ne_bytes());
    let vertex = r % vertices;
    let data = e.mem.u32(target + 0xb8);
    if data == 0 {
        store_particle(e, this, index, position, velocity);
        return;
    }
    let streams = e.mem.u32(data + 0x30);
    if streams != 0 && e.vcall(streams, 0x8c, &args![]).bool() {
        e.with_stack(0x18, |e, blocks| {
            let positions = blocks.addr();
            let normals = blocks.addr() + 0xc;
            if typed_call!(
                crate::nimain::FAMILY,
                0x00a6_7360,
                crate::nimain::geometry_data::lock_vertex_buffers(e, crate::word_as(data), 1)
            ) {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_7410,
                    crate::nimain::geometry_data::get_locked_vertices(
                        e,
                        crate::word_as(data),
                        crate::word_as(positions)
                    )
                );
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_75b0,
                    crate::nimain::geometry_data::get_locked_normals(
                        e,
                        crate::word_as(data),
                        crate::word_as(normals)
                    )
                );
                let at = e
                    .mem
                    .u32(positions + 4)
                    .wrapping_mul(vertex)
                    .wrapping_add(e.mem.u32(positions));
                position = read_point(e, at);
                let at = e
                    .mem
                    .u32(normals + 4)
                    .wrapping_mul(vertex)
                    .wrapping_add(e.mem.u32(normals));
                velocity = read_point(e, at);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_73d0,
                    crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
                );
            }
        });
    } else {
        let from = |array: u32| {
            if array != 0 {
                array.wrapping_add(vertex.wrapping_mul(0xc))
            } else {
                ZERO_POINT
            }
        };
        let at = from(e.mem.u32(data + 0x20));
        position = read_point(e, at);
        let at = from(e.mem.u32(data + 0x24));
        velocity = read_point(e, at);
    }
    if e.get(this, Particles::bWorldspace) != 0 {
        position = transform_point(e, Transform::Position, target, position);
        velocity = transform_point(e, Transform::Direction, target, velocity);
    }
    store_particle(e, this, index, position, velocity);
}

// Typed from 00ba7860
pub fn emit_first(e: &mut Engine, this: Ptr<Particles>, index: u32) {
    let position;
    let velocity;
    if e.mem.u16(this.addr() + 0x126) == 0 {
        position = zero_point(e);
        velocity = position;
    } else {
        let target = random_target(e, this, |_, _| true);
        let parent = e.mem.u32(target + 0x18);
        if e.mem.u16(target + 0xa8) != 0 && parent != 0 {
            position = blend_translations(e, target, parent);
            let r = rand(e);
            let z = signed_unit(e, r);
            let r = rand(e);
            let x = signed_unit(e, r);
            let direction = unitize(e, [x87_quiet_bits(x), x87_store32(0.0), x87_quiet_bits(z)]);
            velocity = transform_point(e, Transform::Direction, target, direction);
        } else {
            position = read_point(e, target + 0x8c);
            let r = rand(e);
            let z = signed_unit(e, r);
            let r = rand(e);
            let y = signed_unit(e, r);
            let r = rand(e);
            let x = signed_unit(e, r);
            velocity = unitize(e, [x87_quiet_bits(x), x87_quiet_bits(y), x87_quiet_bits(z)]);
        }
    }
    store_particle(e, this, index, position, velocity);
}

// Typed from 00ba7b60
pub fn update(e: &mut Engine, this: Ptr<Particles>, time: f32, follow: u8, emit: u8) {
    let time_bits = time.to_bits();
    let dt = x87_store32(x87_sub(
        x87_load32(time_bits),
        x87_m32(e.get(this, Particles::fTimer)),
    ));
    let dt = x87_store32(x87_load32(dt).abs());
    let dt = x87_quiet_bits(dt);
    let count = i32::from_ne_bytes(particle_count(e).to_ne_bytes());
    let ratio = x87_mul(
        x87_load32(e.get(this, Particles::fMaxParticleRatio)),
        f64::from(count),
    );
    let ratio_count = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, ratio); registers ratio).i32();
    let most = if count < ratio_count {
        count
    } else {
        ratio_count
    };
    let generate = x87_div(x87_load32(dt), x87_m32(e.get(this, Particles::fLifetime)));
    let generate = x87_mul(generate, f64::from(most));
    let generate = x87_add(
        generate,
        x87_m32(e.get(this, Particles::fGenerateRemainder)),
    );
    let generate = x87_load32(x87_store32(generate));
    let mut to_make = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, generate); registers generate).i32();
    let remainder = x87_store32(x87_sub(generate, f64::from(to_make)));
    e.set(this, Particles::fGenerateRemainder, remainder);

    let mut offset = zero_point(e);
    if follow != 0 {
        let geometry = e.get(this, Particles::pMyGeometry);
        let mut node = e.mem.u32(geometry + 0x18);
        while node != 0 {
            let name = e.mem.u32(node + 8);
            if is_bip01(e, name) {
                let parent = e.mem.u32(node + 0x18);
                for (i, field) in [0x8cu32, 0x90, 0x94].into_iter().enumerate() {
                    let difference = x87_sub(
                        x87_load32(e.mem.u32(node + field)),
                        x87_m32(e.mem.u32(parent + field)),
                    );
                    offset[i] = x87_store32(difference);
                }
                break;
            }
            node = e.mem.u32(node + 0x18);
        }
    }

    let max = x87_load32(e.mem.u32(FLOAT_MAX));
    let unused_birth = x87_store32(x87_load32(e.mem.u32(UNUSED_BIRTH)));
    let double_max: f64 = e.mem.f64(DOUBLE_MAX);
    let mut index = 0i32;
    let mut at = 0u32;
    while index < count {
        let data = e.get(this, Particles::pInstanceData);
        let particle = data.wrapping_add(at);
        let age = x87_store32(x87_sub(
            x87_load32(time_bits),
            x87_m32(e.mem.u32(particle + 0xc)),
        ));
        let age = x87_load32(age);

        let dies = if age < 0.0 {
            true
        } else {
            let adjusted = x87_mul(age, x87_m32(e.mem.u32(particle + 0x1c)));
            let lifetime = x87_load32(e.get(this, Particles::fLifetime));
            lifetime < adjusted
        };
        if dies {
            if x87_load32(e.mem.u32(particle)) != double_max {
                let max_bits = x87_store32(max);
                e.mem.set_u32(particle, max_bits);
                for (field, value) in [
                    (4u32, max_bits),
                    (8, max_bits),
                    (0xc, unused_birth),
                    (0x10, 0),
                    (0x14, 0),
                    (0x18, 0),
                ] {
                    let data = e.get(this, Particles::pInstanceData);
                    e.mem
                        .set_u32(data.wrapping_add(at).wrapping_add(field), value);
                }
                let alive = e.get(this, Particles::iParticleCount);
                e.set(this, Particles::iParticleCount, alive.wrapping_sub(1));
            }
            if emit != 0 && to_make > 0 && e.get(this, Particles::iParticleCount) < most {
                match e.get(this, Particles::eEmitterType) {
                    0 => typed_call!(
                        FAMILY,
                        0x00ba_74a0,
                        copy_streams(e, this, u32::from_ne_bytes(index.to_ne_bytes()))
                    ),
                    1 => typed_call!(
                        FAMILY,
                        0x00ba_7860,
                        emit_first(e, this, u32::from_ne_bytes(index.to_ne_bytes()))
                    ),
                    2 => typed_call!(
                        FAMILY,
                        0x00ba_71d0,
                        emit_second(e, this, u32::from_ne_bytes(index.to_ne_bytes()))
                    ),
                    _ => {}
                }
                to_make = to_make.wrapping_sub(1);
                let alive = e.get(this, Particles::iParticleCount);
                e.set(this, Particles::iParticleCount, alive.wrapping_add(1));
                if follow != 0 {
                    for (i, word) in offset.into_iter().enumerate() {
                        let data = e.get(this, Particles::pInstanceData);
                        let slot = data
                            .wrapping_add(at)
                            .wrapping_add(4 * u32::try_from(i).unwrap());
                        let moved = x87_sub(x87_load32(e.mem.u32(slot)), x87_m32(word));
                        e.mem.set_u32(slot, x87_store32(moved));
                    }
                }
            }
        }
        index += 1;
        at = at.wrapping_add(0x30);
    }
    e.set(this, Particles::fTimer, x87_quiet_bits(time_bits));
}

// Typed from 00ba7df0
pub fn destroy(e: &mut Engine, this: Ptr<Particles>) {
    let base = this.addr();
    e.mem.set_u32(base, PARTICLE_PROPERTY_VTABLE);
    let texture = e.get(this, Particles::spBaseTexture);
    if texture != 0 {
        release(e, texture);
        e.set(this, Particles::spBaseTexture, 0);
    }
    let array = base + 0x11c;
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(array)
        )
    );
    let data = e.get(this, Particles::pInstanceData);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, data]);
    let users = e.mem.u32(INSTANCE_USERS).wrapping_sub(1);
    e.mem.set_u32(INSTANCE_USERS, users);
    if users == 0 {
        let block = e.mem.u32(INSTANCE_INDEX);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
        e.mem.set_u32(INSTANCE_INDEX, 0);
    }
    e.mem.set_u32(array, TARGET_ARRAY_VTABLE);
    let elements = e.mem.u32(array + 4);
    if elements != 0 {
        let count = e.mem.u32(elements.wrapping_sub(4));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(elements),
                4,
                crate::word_as(count),
                crate::word_as(POINTER_DESTRUCT)
            )
        );
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, elements.wrapping_sub(4)],
        );
    }
    let texture = e.get(this, Particles::spBaseTexture);
    if texture != 0 {
        release(e, texture);
    }
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba7f20
pub fn viewer_strings(e: &mut Engine, this: Ptr<Particles>, strings: u32) {
    typed_call!(
        FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(PARTICLE_PROPERTY_RTTI);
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

// Typed from 00ba7f70
pub fn construct(e: &mut Engine, this: Ptr<Particles>) -> Ptr<Particles> {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(base))
    );
    let zero = x87_store32(0.0);
    let one = x87_store32(1.0);
    e.mem.set_u32(base, PARTICLE_PROPERTY_VTABLE);
    for offset in (0xc4u32..=0xf0).step_by(4) {
        e.mem.set_u32(base + offset, zero);
    }
    e.set(this, Particles::spBaseTexture, 0);
    let array = base + 0x11c;
    e.mem.set_u16(array + 8, 10);
    e.mem.set_u32(array, TARGET_ARRAY_VTABLE);
    e.mem.set_u16(array + 0xe, 10);
    e.mem.set_u16(array + 0xa, 0);
    e.mem.set_u16(array + 0xc, 0);
    let elements = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x005e_0ba0,
        crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(10u32))
    )
    .addr();
    e.mem.set_u32(array + 4, elements);
    e.mem.set_u32(array, 0x0101_fbd4u32);
    let texture = e.get(this, Particles::spBaseTexture);
    if texture != 0 {
        release(e, texture);
        e.set(this, Particles::spBaseTexture, 0);
    }
    e.set(this, Particles::iParticleCount, 0);
    e.set(this, Particles::fGenerateRemainder, zero);
    e.set(this, Particles::eEmitterType, 0);
    e.set(this, Particles::bWorldspace, 1);
    e.set(this, Particles::fMaxParticleRatio, one);
    e.set(this, Particles::fTimer, zero);
    for offset in (0x7cu32..=0xb4).step_by(4) {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in (0xc4u32..=0xf0).step_by(4) {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in [0x130u32, 0x134, 0x138] {
        e.mem.set_u32(base + offset, one);
    }
    for offset in [0x13cu32, 0x140, 0x144, 0x148] {
        e.mem.set_u32(base + offset, zero);
    }
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(array)
        )
    );
    typed_call!(FAMILY, 0x00ba_73a0, instance_index(e));
    e.set(this, Particles::pMyGeometry, 0);
    let count = particle_count(e);
    let data = super::effect_passes::allocate_array(e, count, 0x30);
    e.set(this, Particles::pInstanceData, data);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(data),
            0,
            crate::word_as(count.wrapping_mul(0x30))
        )
    );
    let users = e.mem.u32(INSTANCE_USERS).wrapping_add(1);
    e.mem.set_u32(INSTANCE_USERS, users);
    let property: Ptr<BSShaderProperty> = this.cast();
    e.mem.set_u32(property.addr() + 0x58, 0x18);
    e.set(property, BSShaderProperty::unknown_1c, 0x11);
    this
}

// Typed from 00ba8270
pub fn delete(e: &mut Engine, this: Ptr<Particles>, flags: u8) -> Ptr<Particles> {
    typed_call!(FAMILY, 0x00ba_7df0, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14c)
        );
    }
    this
}

// Typed from 00ba82a0
pub fn clone_property(e: &mut Engine, this: Ptr<Particles>, process: u32) -> u32 {
    let block: Ptr<Particles> = Ptr::new(typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14c)
    ));
    let clone = if block.is_null() {
        0
    } else {
        typed_call!(FAMILY, 0x00ba_7f70, construct(e, block)).addr()
    };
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
    clone
}

// Typed from 00ba8320
pub fn collect_geometry(e: &mut Engine, this: Ptr<Particles>, object: u32) {
    if object == 0 {
        return;
    }
    let rtti = e.vcall(object, 8, &args![]).u32();
    if rtti_chain_has(e, rtti, TRI_BASED_GEOM_RTTI) {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
        if property == 0 {
            return;
        }
        let rtti = e.vcall(property, 8, &args![]).u32();
        if rtti_chain_has(e, rtti, LIGHTING_PROPERTY_RTTI) {
            add_target(e, this, object);
        }
        return;
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let name = e.mem.u32(node + 8);
    if name != e.mem.u32(NULL_NAME)
        && u32::from_ne_bytes(
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_8a19,
                crate::crt::string::strncmp(e, crate::word_as(name), crate::word_as(BIP_PREFIX), 3)
            )
            .to_ne_bytes(),
        ) == 0
    {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let children = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00ba_8320, collect_geometry(e, this, child));
        index += 1;
    }
}

// Typed from 00ba8480
pub fn collect_target(e: &mut Engine, this: Ptr<Particles>, object: u32) {
    if object == 0 {
        return;
    }
    let flagged = e.mem.u32(object + 0x1c);
    let node = e.vcall(object, 0xc, &args![]).u32();
    if flagged != 0 {
        if node == 0 {
            return;
        }
        add_target(e, this, object);
    }
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let children = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00ba_8480, collect_target(e, this, child));
        index += 1;
    }
}

// Typed from 00ba8560
pub fn collect_targets(e: &mut Engine, this: Ptr<Particles>, object: u32) {
    let array = this.addr() + 0x11c;
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(array)
        )
    );
    match e.get(this, Particles::eEmitterType) {
        0 => typed_call!(FAMILY, 0x00ba_8320, collect_geometry(e, this, object)),
        1 => typed_call!(FAMILY, 0x00ba_8480, collect_target(e, this, object)),
        2 => add_target(e, this, object),
        _ => {}
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc80,
        crate::cell_refs::biped_anim::fn_004afc80(e, crate::word_as(array))
    );
}
