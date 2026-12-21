//! BSShader: leaf programs.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER: u32 = 0x011f_9508;

const LEAF_SHADER_VTABLE: u32 = 0x010b_9190;

const FLOATS: u32 = 0x0120_0638;

const ONE_BITS: u32 = 0x3f80_0000;

const PASS_STATE: u32 = 0x0126_f74c;

const FULL_BRIGHT: u32 = 0x011f_91a7;

const MODE: u32 = 0x011f_91b8;

const DIFFUSE_VALUE: u32 = 0x0102_31a8;

const AMBIENT: u32 = 0x011f_a0c0;

const DIFFUSE: u32 = 0x011f_a0d0;

const SCALE: u32 = 0x0120_0608;

const LEAF: u32 = 0x0120_065c;

const TREE_DATA: u32 = 0x0120_0678;

const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;

const AMBIENT_COLOR: u32 = 0x010a_f568;

const DIFF_COLOR_0: u32 = 0x010b_92f8;

const DIFF_COLOR_1: u32 = 0x010b_92e8;

const FOG_PARAM: u32 = 0x010a_f60c;

const FOG_COLOR: u32 = 0x010a_f5e4;

const TREE_DIMMER: u32 = 0x010b_92dc;

const GROUPED_CONSTANTS: u32 = 0x010b_8c34;

const LEAF_DATA: u32 = 0x010b_92d0;

const DIFFUSE_1: u32 = 0x011f_a0e0;

const GROUPED: u32 = 0x0120_0618;

const DIMMER_SWITCH: u32 = 0x011f_941e;

const FOG_INDEX: u32 = 0x011f_91c4;

const EYE: u32 = 0x011f_a2a0;

const RENDER_FLAGS: u32 = 0x011f_941c;

const DESTRUCT: u32 = 0x00b6_6f20;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

use super::bs_shader::pass_render_state;

const CONSTANT_EMPTY_NAME: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

fn renew_render_states(e: &mut Engine, pass: u32) {
    let block = typed_call!(
        FAMILY,
        0x00e7_f5d0,
        crate::shader::d3d_render_state_group::render_state_group_get_free(e)
    );
    let old = e.mem.u32(pass + 0x30);
    if old != block {
        typed_call!(
            FAMILY,
            0x00e7_f6b0,
            crate::shader::d3d_render_state_group::render_state_group_release(
                e,
                crate::word_as(old)
            )
        );
    }
    e.mem.set_u32(pass + 0x30, block);
}

use super::property::vector_entry;
// Typed from 00bb1c10
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, LEAF_SHADER_VTABLE);
    for index in 0..4u32 {
        super::bs_shader::clear_pointer(e, base + 0x36c + 4 * index);
    }
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x37c + 4 * index);
    }
    for (offset, count, destructor) in [
        (0x384u32, 2u32, 0x00b7_9930u32),
        (0x37c, 2, DESTRUCT),
        (0x36c, 4, DESTRUCT),
    ] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base + offset),
                4,
                crate::word_as(count),
                crate::word_as(destructor)
            )
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bb1d40
pub fn load_passes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (pass_offset, vertex) in [(0x384u32, 0x370u32), (0x388, 0x378)] {
            let slot = base + pass_offset;
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(slot)));
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 1, 2, crate::word_as(1u32)); words stage, 0u32, 1u32, 2u32, 1u32);
            let pass = e.mem.u32(slot);
            let stage = e.mem.u32(local);
            let position = e.mem.u32(pass + 0x14);
            typed_call!(
                FAMILY,
                0x00e8_02b0,
                crate::shader::d3d_pass::set_stage(
                    e,
                    crate::word_as(pass),
                    crate::word_as(position),
                    crate::word_as(stage)
                )
            );
            let pass = e.mem.u32(slot);
            renew_render_states(e, pass);
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + vertex);
            super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + 0x380);
            super::bs_shader::assign_pointer(e, pass + 0x44, shader);
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
}

// Typed from 00bb1f60
#[allow(clippy::too_many_arguments)]
pub fn update_pipeline(
    e: &mut Engine,
    this: Ptr,
    positioned: u32,
    _unused_1: u32,
    _unused_2: u32,
    instance: u32,
    _unused_4: u32,
    _unused_5: u32,
    widening: u32,
) {
    let base = this.addr();
    let first = e.mem.u32(instance);
    let target = e.mem.u32(base + 0x1c);
    e.vcall(target, 0xc, &args![first]);
    let mut fog_on = false;
    let index = u32::from(e.global::<u8>(FOG_INDEX));
    let fog = typed_call!(
        crate::draw::FAMILY,
        0x00b5_5520,
        crate::draw::passes::fog_property(e, crate::word_as(index))
    );
    if fog != 0 {
        let near = x87_quiet_bits(e.mem.u32(fog + 0x2c));
        let far = x87_quiet_bits(e.mem.u32(fog + 0x30));
        let eye: Vec<u32> = (0..3)
            .map(|i| x87_quiet_bits(e.global::<u32>(EYE + 4 * i)))
            .collect();
        let delta: Vec<u32> = (0..3u32)
            .map(|i| {
                let position = x87_load32(e.mem.u32(positioned + 0x8c + 4 * i));
                x87_store32(x87_sub(position, x87_m32(eye[usize::try_from(i).unwrap()])))
            })
            .collect();
        let dx = x87_load32(delta[0]);
        let dy = x87_load32(delta[1]);
        let dz = x87_load32(delta[2]);
        let squares = x87_add(x87_mul(dx, dx), x87_mul(dy, dy));
        let total = x87_store32(x87_add(squares, x87_mul(dz, dz)));
        let root = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, x87_load32(total))
        );
        let distance = x87_load32(x87_store32(root));
        let near_value = x87_load32(near);

        let mut inside = near_value < distance;
        if !inside {
            let extra = x87_load32(x87_quiet_bits(e.mem.u32(widening + 0xc)));
            inside = near_value < x87_add(distance, extra);
        }
        if inside {
            let colour: Vec<u32> = (0..3)
                .map(|i| x87_quiet_bits(e.mem.u32(fog + 0x20 + 4 * i)))
                .collect();
            let range = x87_store32(x87_sub(x87_load32(far), near_value));
            fog_on = true;
            e.set_global::<u32>(0x011f_a280u32, far);
            e.set_global::<u32>(0x011f_a280u32 + 4, range);
            e.set_global::<u32>(0x011f_a280u32 + 8, 0);
            e.set_global::<u32>(0x011f_a280u32 + 0xc, 0);
            for (word, value) in colour.iter().enumerate() {
                e.set_global::<u32>(0x011f_a290u32 + 4 * u32::try_from(word).unwrap(), *value);
            }
            e.set_global::<u32>(0x011f_a290u32 + 0xc, 0);
        }
    }
    if e.global::<u8>(FULL_BRIGHT) != 0 {
        let nine = e.global::<u32>(MODE) == 9;
        for word in 0..4u32 {
            e.set_global::<u32>(AMBIENT + 4 * word, ONE_BITS);
        }
        if nine {
            let value = x87_quiet_bits(e.global::<u32>(DIFFUSE_VALUE));
            e.set_global::<u32>(DIFFUSE, 0);
            e.set_global::<u32>(DIFFUSE + 4, value);
            e.set_global::<u32>(DIFFUSE + 8, 0);
            e.set_global::<u32>(DIFFUSE + 0xc, 0);
        } else {
            for word in 0..4u32 {
                e.set_global::<u32>(DIFFUSE + 4 * word, 0);
            }
        }
    }
    let candidate = e.mem.u32(instance + 0xc);
    let object = if candidate != 0 && e.mem.u32(candidate + 0x1c) == 6 {
        candidate
    } else {
        0
    };
    let leaves = e.vcall(object, 0x100, &args![]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(base + 0x6c),
            crate::word_as(leaves),
            0x300
        )
    );
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_mul(
        x87_load32(x87_quiet_bits(e.mem.u32(data + 0x18))),
        x87_m32(e.global::<u32>(SCALE)),
    );
    e.set_global::<u32>(LEAF, x87_store32(value));
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_mul(
        x87_load32(x87_quiet_bits(e.mem.u32(data + 0x1c))),
        x87_m32(e.global::<u32>(0x0120_060cu32)),
    );
    e.set_global::<u32>(0x0120_066cu32, x87_store32(value));
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0x14));
    e.set_global::<u32>(0x0120_0660u32, value);
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0x10));
    e.set_global::<u32>(0x0120_0670u32, value);
    for word in 0..4u32 {
        e.set_global::<u32>(TREE_DATA + 4 * word, 0);
    }
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0xc));
    e.set_global::<u32>(TREE_DATA + 4, value);
    let pass = e.mem.u32(base + 0x384);
    let stages = e.mem.u32(pass + 0x24);
    let stage = e.mem.u32(stages);
    if stage != 0 {
        let count = e.mem.u32(stage + 0x60).wrapping_add(1);
        e.mem.set_u32(stage + 0x60, count);
    }
    let texture = e.vcall(object, 0xb4, &args![]).u32();
    e.mem.set_u32(stage.wrapping_add(8), texture);
    if e.global::<u8>(FULL_BRIGHT) != 0 {
        let pass = e.mem.u32(base + 0x384);
        let shader = e.mem.u32(base + 0x36c);
        super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
        let pass = e.mem.u32(base + 0x384);
        let shader = e.mem.u32(base + 0x37c);
        super::bs_shader::assign_pointer(e, pass + 0x44, shader);
    } else {
        let lights = u16::try_from(
            typed_call!(
                crate::draw::FAMILY,
                0x00b7_0790,
                crate::draw::lights::active_light_count(e, crate::word_as(object))
            ) & 0xffff,
        )
        .unwrap();
        let pass = e.mem.u32(base + 0x384);
        let (vertex, pixel) = match (lights == 0, fog_on) {
            (true, false) => (0x36cu32, 0x37cu32),
            (true, true) => (0x370, 0x380),
            (false, true) => (0x378, 0x380),
            (false, false) => (0x374, 0x37c),
        };
        let shader = e.mem.u32(base + vertex);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b7_9950,
            crate::dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                e,
                crate::word_as(pass),
                crate::word_as(shader)
            )
        );
        let pixel_shader = e.mem.u32(base + pixel);
        let pass = e.mem.u32(base + 0x384);
        typed_call!(
            FAMILY,
            0x00b8_0600,
            crate::shader::splatter::set_pixel_shader(
                e,
                crate::word_as(pass),
                crate::word_as(pixel_shader)
            )
        );
    }
    let states: &[(u32, u32)] = if e.global::<u32>(MODE) == 6 {
        &[(0x34, 1), (0x38, 8), (0x37, 7), (0x35, 1), (0x36, 1)]
    } else {
        &[(0x34, 0)]
    };
    for &(state, value) in states {
        let pass = e.mem.u32(base + 0x384);
        pass_render_state(e, pass, state, value);
    }
    let flagged = e.global::<u8>(RENDER_FLAGS) & 1 != 0;
    let pass = e.mem.u32(base + 0x384);
    pass_render_state(e, pass, 0xa8, if flagged { 0 } else { 7 });
    let pass = e.mem.u32(base + 0x384);
    pass_render_state(e, pass, 0x1c, 0);
    let left = e.mem.u32(stage + 0x60).wrapping_sub(1);
    e.mem.set_u32(stage + 0x60, left);
    if left == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00e7_ecd0,
            crate::dispatch::runtime_objects::ni_fixed_string_update_body(e, crate::word_as(stage))
        );
    }
}

// Typed from 00bb2580
#[allow(clippy::too_many_arguments)]
pub fn bind(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) -> u32 {
    e.vcall(this.addr(), 0xec, &args![]);
    typed_call!(
        FAMILY,
        0x00bb_1f60,
        update_pipeline(e, this, first, second, third, fourth, fifth, sixth, seventh)
    );
    let pass = e.mem.u32(this.addr() + 0x384);
    e.set_global(PASS_STATE, pass);
    0
}

// Typed from 00bb2a00
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, LEAF_SHADER_VTABLE);
    construct_pointer_array(e, base + 0x36c, 4, DESTRUCT);
    construct_pointer_array(e, base + 0x37c, 2, DESTRUCT);
    construct_pointer_array(e, base + 0x384, 2, 0x00b7_9930u32);
    e.mem.set_u32(base + 0x68, 9);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x6c), 0, 0x300)
    );
    for index in 0..16u32 {
        let value = if index < 8 { 1.0f32 } else { 0.0 };
        e.set_global::<f32>(FLOATS + 4 * index, value);
    }
    this
}

// Typed from 00bb2be0
pub fn reload(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x13c, &args![]);
    typed_call!(FAMILY, 0x00bb_1d40, load_passes(e, this));
}

// Typed from 00bb2c00
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            4,
            1
        )
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 3, 3, 2, 0], [2, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 3u32, 8u32, 0x8000_0000u32, 3u32, 2u32, 0u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x38c)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bb_2a00,
            crate::shader::leaf_programs::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    e.vcall(shader, 0x13c, &args![]);
    typed_call!(
        FAMILY,
        0x00bb_1d40,
        crate::shader::leaf_programs::load_passes(e, crate::word_as(shader))
    );
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bb2d10
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) != 0 {
        return;
    }
    make_constant_map(e, base, 0x34, 0);
    let empty = CONSTANT_EMPTY_NAME;
    let entries = [
        [
            WORLD_VIEW_PROJ_TRANSPOSE,
            0x2000_0009,
            0,
            0,
            4,
            0,
            0,
            0,
            0,
            0,
        ],
        vector_entry(AMBIENT_COLOR, 5, AMBIENT),
        vector_entry(DIFF_COLOR_0, 6, DIFFUSE),
        vector_entry(DIFF_COLOR_1, 7, DIFFUSE_1),
        vector_entry(FOG_PARAM, 8, 0x011f_a280u32),
        vector_entry(FOG_COLOR, 9, 0x011f_a290u32),
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
    if e.global::<u8>(DIMMER_SWITCH) != 0 {
        add_constant_entry(
            e,
            base,
            0x34,
            [
                TREE_DIMMER,
                0x1000_0004,
                0,
                0xa,
                1,
                empty,
                4,
                4,
                0x011f_918cu32,
                0,
            ],
        );
    }
    add_constant_entry(
        e,
        base,
        0x34,
        [
            GROUPED_CONSTANTS,
            0x1000_0009,
            0,
            0xb,
            6,
            empty,
            0x60,
            4,
            GROUPED,
            0,
        ],
    );
    let map = e.mem.u32(base + 0x34);
    typed_call!(
        FAMILY,
        0x00bb_2f50,
        crate::shader::tree_constants::set(e, crate::word_as(map), 0x11)
    );
    add_constant_entry(
        e,
        base,
        0x34,
        [
            LEAF_DATA,
            0x1000_0009,
            0,
            0x22,
            0x30,
            empty,
            0x300,
            4,
            base + 0x6c,
            0,
        ],
    );
}
