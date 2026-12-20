//! BSShader: leaf programs.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const LEAF_SHADER_VTABLE_010B9190: u32 = 0x010b_9190;

const FLOATS_01200638: u32 = 0x0120_0638;

const ONE_BITS: u32 = 0x3f80_0000;

const PASS_STATE_0126F74C: u32 = 0x0126_f74c;

const FULL_BRIGHT_011F91A7: u32 = 0x011f_91a7;

const MODE_011F91B8: u32 = 0x011f_91b8;

const DIFFUSE_VALUE_010231A8: u32 = 0x0102_31a8;

const AMBIENT_011FA0C0: u32 = 0x011f_a0c0;

const DIFFUSE_011FA0D0: u32 = 0x011f_a0d0;

const SCALE_01200608: u32 = 0x0120_0608;

const SCALE_0120060C: u32 = 0x0120_060c;

const LEAF_0120065C: u32 = 0x0120_065c;

const LEAF_0120066C: u32 = 0x0120_066c;

const LEAF_01200660: u32 = 0x0120_0660;

const LEAF_01200670: u32 = 0x0120_0670;

const TREE_DATA_01200678: u32 = 0x0120_0678;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const AMBIENT_COLOR_010AF568: u32 = 0x010a_f568;

const DIFF_COLOR_0_010B92F8: u32 = 0x010b_92f8;

const DIFF_COLOR_1_010B92E8: u32 = 0x010b_92e8;

const FOG_PARAM_010AF60C: u32 = 0x010a_f60c;

const FOG_COLOR_010AF5E4: u32 = 0x010a_f5e4;

const TREE_DIMMER_010B92DC: u32 = 0x010b_92dc;

const GROUPED_CONSTANTS_010B8C34: u32 = 0x010b_8c34;

const LEAF_DATA_010B92D0: u32 = 0x010b_92d0;

const DIFFUSE_1_011FA0E0: u32 = 0x011f_a0e0;

const FOG_PARAM_011FA280: u32 = 0x011f_a280;

const FOG_COLOR_011FA290: u32 = 0x011f_a290;

const TREE_DIMMER_011F918C: u32 = 0x011f_918c;

const GROUPED_01200618: u32 = 0x0120_0618;

const DIMMER_SWITCH_011F941E: u32 = 0x011f_941e;

const FOG_INDEX_011F91C4: u32 = 0x011f_91c4;

const EYE_011FA2A0: u32 = 0x011f_a2a0;

const RENDER_FLAGS_011F941C: u32 = 0x011f_941c;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

use super::bs_shader::pass_render_state;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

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

fn vector_entry(name: u32, register: u32, data: u32) -> [u32; 10] {
    [
        name,
        0x1000_0007,
        0,
        register,
        1,
        CONSTANT_EMPTY_NAME_01011584,
        0x10,
        4,
        data,
        0,
    ]
}
// Typed from 00bb1c10
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, LEAF_SHADER_VTABLE_010B9190);
    for index in 0..4u32 {
        super::bs_shader::clear_pointer(e, base + 0x36c + 4 * index);
    }
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x37c + 4 * index);
    }
    for (offset, count, destructor) in [
        (0x384u32, 2u32, DESTRUCT_00B79930),
        (0x37c, 2, DESTRUCT_00B66F20),
        (0x36c, 4, DESTRUCT_00B66F20),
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
    let index = u32::from(e.global::<u8>(FOG_INDEX_011F91C4));
    let fog = typed_call!(
        crate::draw::FAMILY,
        0x00b5_5520,
        crate::draw::passes::fog_property(e, crate::word_as(index))
    );
    if fog != 0 {
        let near = x87_quiet_bits(e.mem.u32(fog + 0x2c));
        let far = x87_quiet_bits(e.mem.u32(fog + 0x30));
        let eye: Vec<u32> = (0..3)
            .map(|i| x87_quiet_bits(e.global::<u32>(EYE_011FA2A0 + 4 * i)))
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
            e.set_global::<u32>(FOG_PARAM_011FA280, far);
            e.set_global::<u32>(FOG_PARAM_011FA280 + 4, range);
            e.set_global::<u32>(FOG_PARAM_011FA280 + 8, 0);
            e.set_global::<u32>(FOG_PARAM_011FA280 + 0xc, 0);
            for (word, value) in colour.iter().enumerate() {
                e.set_global::<u32>(
                    FOG_COLOR_011FA290 + 4 * u32::try_from(word).unwrap(),
                    *value,
                );
            }
            e.set_global::<u32>(FOG_COLOR_011FA290 + 0xc, 0);
        }
    }
    if e.global::<u8>(FULL_BRIGHT_011F91A7) != 0 {
        let nine = e.global::<u32>(MODE_011F91B8) == 9;
        for word in 0..4u32 {
            e.set_global::<u32>(AMBIENT_011FA0C0 + 4 * word, ONE_BITS);
        }
        if nine {
            let value = x87_quiet_bits(e.global::<u32>(DIFFUSE_VALUE_010231A8));
            e.set_global::<u32>(DIFFUSE_011FA0D0, 0);
            e.set_global::<u32>(DIFFUSE_011FA0D0 + 4, value);
            e.set_global::<u32>(DIFFUSE_011FA0D0 + 8, 0);
            e.set_global::<u32>(DIFFUSE_011FA0D0 + 0xc, 0);
        } else {
            for word in 0..4u32 {
                e.set_global::<u32>(DIFFUSE_011FA0D0 + 4 * word, 0);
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
        x87_m32(e.global::<u32>(SCALE_01200608)),
    );
    e.set_global::<u32>(LEAF_0120065C, x87_store32(value));
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_mul(
        x87_load32(x87_quiet_bits(e.mem.u32(data + 0x1c))),
        x87_m32(e.global::<u32>(SCALE_0120060C)),
    );
    e.set_global::<u32>(LEAF_0120066C, x87_store32(value));
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0x14));
    e.set_global::<u32>(LEAF_01200660, value);
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0x10));
    e.set_global::<u32>(LEAF_01200670, value);
    for word in 0..4u32 {
        e.set_global::<u32>(TREE_DATA_01200678 + 4 * word, 0);
    }
    let data = e.vcall(object, 0xfc, &args![]).u32();
    let value = x87_quiet_bits(e.mem.u32(data + 0xc));
    e.set_global::<u32>(TREE_DATA_01200678 + 4, value);
    let pass = e.mem.u32(base + 0x384);
    let stages = e.mem.u32(pass + 0x24);
    let stage = e.mem.u32(stages);
    if stage != 0 {
        let count = e.mem.u32(stage + 0x60).wrapping_add(1);
        e.mem.set_u32(stage + 0x60, count);
    }
    let texture = e.vcall(object, 0xb4, &args![]).u32();
    e.mem.set_u32(stage.wrapping_add(8), texture);
    if e.global::<u8>(FULL_BRIGHT_011F91A7) != 0 {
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
    let states: &[(u32, u32)] = if e.global::<u32>(MODE_011F91B8) == 6 {
        &[(0x34, 1), (0x38, 8), (0x37, 7), (0x35, 1), (0x36, 1)]
    } else {
        &[(0x34, 0)]
    };
    for &(state, value) in states {
        let pass = e.mem.u32(base + 0x384);
        pass_render_state(e, pass, state, value);
    }
    let flagged = e.global::<u8>(RENDER_FLAGS_011F941C) & 1 != 0;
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
    e.set_global(PASS_STATE_0126F74C, pass);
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
    e.mem.set_u32(base, LEAF_SHADER_VTABLE_010B9190);
    construct_pointer_array(e, base + 0x36c, 4, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x37c, 2, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x384, 2, DESTRUCT_00B79930);
    e.mem.set_u32(base + 0x68, 9);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x6c), 0, 0x300)
    );
    for index in 0..16u32 {
        let value = if index < 8 { 1.0f32 } else { 0.0 };
        e.set_global::<f32>(FLOATS_01200638 + 4 * index, value);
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
    let renderer = e.global::<u32>(RENDERER_011F9508);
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
    let empty = CONSTANT_EMPTY_NAME_01011584;
    let entries = [
        [
            WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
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
        vector_entry(AMBIENT_COLOR_010AF568, 5, AMBIENT_011FA0C0),
        vector_entry(DIFF_COLOR_0_010B92F8, 6, DIFFUSE_011FA0D0),
        vector_entry(DIFF_COLOR_1_010B92E8, 7, DIFFUSE_1_011FA0E0),
        vector_entry(FOG_PARAM_010AF60C, 8, FOG_PARAM_011FA280),
        vector_entry(FOG_COLOR_010AF5E4, 9, FOG_COLOR_011FA290),
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
    if e.global::<u8>(DIMMER_SWITCH_011F941E) != 0 {
        add_constant_entry(
            e,
            base,
            0x34,
            [
                TREE_DIMMER_010B92DC,
                0x1000_0004,
                0,
                0xa,
                1,
                empty,
                4,
                4,
                TREE_DIMMER_011F918C,
                0,
            ],
        );
    }
    add_constant_entry(
        e,
        base,
        0x34,
        [
            GROUPED_CONSTANTS_010B8C34,
            0x1000_0009,
            0,
            0xb,
            6,
            empty,
            0x60,
            4,
            GROUPED_01200618,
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
            LEAF_DATA_010B92D0,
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
