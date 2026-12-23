//! `NiXenonErrorString` (1), `NiD3DShaderConstantMap` constructor/RTTI/destructors (4), and
//! `NiDX9FragmentShader` + instance descriptors (27) (`gamebryo-058`, 32 functions).

use super::bs_shader::stage_release;
use super::d3d_shader_declaration::bits_to_i32;
use crate::nimain::helpers::{low_u16, low_u8, name_release, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const UNKNOWN_ERROR_TEXT: u32 = 0x010a_094c;
const ERR_WRONG_TEXTURE_FORMAT: u32 = 0x8876_0818;
const ERR_INVALID_ARG: u32 = 0x8007_0057;
const ERR_FAIL: u32 = 0x8000_4005;
const ERR_OUT_OF_MEMORY: u32 = 0x8007_000e;
const ERR_OUT_OF_VIDEO_MEMORY: u32 = 0x8876_017c;
const ERR_SWITCH_BASE: u32 = 0x8876_0819;

const CONSTANT_MAP_VTABLE: u32 = 0x010e_f544;
const ENTRY_ARRAY_VTABLE: u32 = 0x010f_003c;
const OBJECT_ARRAY_VTABLE: u32 = 0x010e_f53c;
const CONSTANT_MAP_RTTI: u32 = 0x0126_f7c4;
const CONSTANT_MAP_SIZE: u32 = 0x44;

const FRAGMENT_SHADER_VTABLE: u32 = 0x010e_ff44;
const INSTANCE_DESCRIPTOR_VTABLE: u32 = 0x010e_feb4;
const FRAGMENT_SHADER_RTTI: u32 = 0x0126_f9d8;
const INSTANCE_DESCRIPTOR_RTTI: u32 = 0x011f_5d10;
const FRAGMENT_INSTANCE_DESCRIPTOR_RTTI: u32 = 0x0127_0918;
const FRAGMENT_SHADER_SIZE: u32 = 0x54;

const CURRENT_PASS_GLOBAL: u32 = 0x0126_f74c;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const PACKER_TABLE_GLOBAL: u32 = 0x0126_f738;

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;

const SLOT_RENDER_STATE_2C: u32 = 0x2c;
const SLOT_SET_SHADER_DECL: u32 = 0xc0;

const D3DRS_ALPHABLENDENABLE: u32 = 0x1b;
const D3DRS_SRCBLEND: u32 = 0x13;
const D3DRS_DESTBLEND: u32 = 0x14;
const D3DTSS_TEXCOORDINDEX: u32 = 0x0b;

const FIELD_PASS_CURRENT_STAGE: u32 = 0x14;
const FIELD_PASS_STAGE_COUNT: u32 = 0x18;
const FIELD_PASS_STAGES_BASE: u32 = 0x24;
const FIELD_PASS_RENDER_STATE_GROUP: u32 = 0x30;
const FIELD_PASS_PIXEL_CONSTANT_MAP: u32 = 0x34;
const FIELD_PASS_VERTEX_CONSTANT_MAP: u32 = 0x48;
const FIELD_PASS_REF_COUNT: u32 = 0x64;

fn construct_empty_entry_array(e: &mut Engine, array: u32) {
    e.mem.set_u16(array.wrapping_add(0x0e), 1);
    e.mem.set_u16(array.wrapping_add(0x08), 0);
    e.mem.set_u16(array.wrapping_add(0x0a), 0);
    e.mem.set_u16(array.wrapping_add(0x0c), 0);
    e.mem.set_u32(array.wrapping_add(0x04), 0);
    e.mem.set_u32(array, ENTRY_ARRAY_VTABLE);
}

fn ensure_pass_render_state_group(e: &mut Engine, pass: u32) -> u32 {
    let slot = pass.wrapping_add(FIELD_PASS_RENDER_STATE_GROUP);
    if e.mem.u32(slot) == 0 {
        let group = typed_call!(
            super::FAMILY,
            0x00e7_f5d0,
            super::d3d_render_state_group::render_state_group_get_free(e)
        );
        e.mem.set_u32(slot, group);
    }
    e.mem.u32(slot)
}

// Typed from 00b7e2b0
pub fn constant_map_entry_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    let array = e.mem.u32(base.wrapping_add(4));
    e.mem.set_u32(base, OBJECT_ARRAY_VTABLE);
    if array != 0 {
        let header = array.wrapping_sub(4);
        let count = e.mem.u32(header);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                Ptr::new(array),
                4,
                bits_to_i32(count),
                NI_POINTER_DESTRUCT,
            )
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, header]);
    }
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, base]);
    }
    this
}

// Typed from 00b7e330
pub fn constant_map_construct(e: &mut Engine, this: Ptr, renderer: Ptr, program_type: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_be80,
        crate::dispatch::lifecycle::ni_shader_constant_map_construct(e, this, program_type)
    );
    e.mem.set_u32(base, CONSTANT_MAP_VTABLE);
    construct_empty_entry_array(e, base.wrapping_add(0x0c));
    construct_empty_entry_array(e, base.wrapping_add(0x1c));
    for offset in [0x30u32, 0x34, 0x38, 0x3c, 0x40] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(0x2c), 1);
    typed_call!(
        super::FAMILY,
        0x00e8_1d00,
        super::constant_map::set_renderer(e, this, renderer)
    );
    typed_call!(
        super::FAMILY,
        0x00b7_99c0,
        super::d3d_renderer_misc::pointer_array_remove_all(e, Ptr::new(base.wrapping_add(0x0c)))
    );
    this
}

// Typed from 00b7e400
pub fn constant_map_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    CONSTANT_MAP_RTTI
}

// Typed from 00b7e410
pub fn constant_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e8_7690,
        super::constant_map::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), CONSTANT_MAP_SIZE);
    }
    this
}

// Typed from 00e89d50
pub fn xenon_error_string(_e: &mut Engine, code: u32) -> u32 {
    if code <= ERR_WRONG_TEXTURE_FORMAT {
        if code == ERR_WRONG_TEXTURE_FORMAT {
            return 0x010e_fb1c;
        }
        if code <= ERR_INVALID_ARG {
            return match code {
                ERR_INVALID_ARG => 0x010e_fb50,
                ERR_FAIL => 0x010e_fb60,
                ERR_OUT_OF_MEMORY => 0x010e_fb68,
                _ => UNKNOWN_ERROR_TEXT,
            };
        }
        if code == ERR_OUT_OF_VIDEO_MEMORY {
            return 0x010e_fb38;
        }
        return UNKNOWN_ERROR_TEXT;
    }
    match code.wrapping_sub(ERR_SWITCH_BASE) {
        0 => 0x010e_f974,
        1 => 0x010e_f998,
        2 => 0x010e_f9b4,
        3 => 0x010e_f9d8,
        4 => 0x010e_f9f4,
        5 => 0x010e_fadc,
        6 => 0x010e_f954,
        8 => 0x010e_fafc,
        9 => 0x010e_f934,
        13 => 0x010e_fab8,
        14 => 0x010e_fa70,
        77 => 0x010e_fa10,
        78 => 0x010e_fa34,
        79 => 0x010e_faa4,
        80 => 0x010e_fa8c,
        81 => 0x010e_fa20,
        82 => 0x010e_fa44,
        83 => 0x010e_fa5c,
        _ => UNKNOWN_ERROR_TEXT,
    }
}

// Typed from 00bd16e0
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_pre_process_pipeline(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_1170,
        super::d3d_render_state_group::d3d_shader_pre_process_pipeline(
            e, this, a1, a2, a3, a4, a5, a6, a7,
        )
    )
}

// Typed from 00e8d230
pub fn fragment_shader_initialize(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    if e.mem.u8(this.addr().wrapping_add(0x10)) != 0 {
        return true;
    }
    let result = typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_0570,
        crate::dispatch::forward::forward_shader_interface_initialize(e, this.addr())
    );
    low_u8(result) != 0
}

// Typed from 00e8d250
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_setup_rendering_pass(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_05b0,
        crate::dispatch::components::get_global_object(e, this.addr(), a1, a2, a3, a4, a5, a6, a7)
    )
}

// Typed from 00e8d260
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_setup_transformations(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> u32 {
    if a3 == 0 {
        return typed_call!(
            super::FAMILY,
            0x00e8_07d0,
            super::d3d_shader::setup_transform(e, this, a1, a2, 0, a4, a5, a6, a7, a8)
        );
    }
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x38)) == 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x18));
        typed_call!(
            crate::draw::FAMILY,
            0x00e6_fe30,
            crate::draw::skin::bone_matrices(
                e,
                Ptr::new(renderer),
                Ptr::new(a2),
                Ptr::new(a7),
                1,
                3,
                1,
            )
        );
    }
    let render_state = e.mem.u32(base.wrapping_add(0x1c));
    let word = u32::from(e.mem.u16(a3.wrapping_add(0x24)));
    e.vcall(render_state, SLOT_RENDER_STATE_2C, &args![word]);
    let renderer = e.mem.u32(base.wrapping_add(0x18));
    typed_call!(
        super::FAMILY,
        0x00e6_fbb0,
        super::accumulator::set_world_transform(e, crate::word_as(renderer), crate::word_as(a7), 0,)
    );
    0
}

// Typed from 00e8d2e0
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_setup_shader_programs(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_11d0,
        super::d3d_render_state_group::d3d_shader_setup_programs(
            e, this, a1, a2, a3, a4, a5, a6, a7, a8,
        )
    )
}

// Typed from 00e8d2f0
pub fn fragment_shader_prepare_geometry(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
) -> u32 {
    typed_call!(
        crate::render::FAMILY,
        0x00e8_12f0,
        crate::render::stream::prepare_streams(e, this, a1, a2, a3, a4)
    )
}

// Typed from 00e8d300
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_post_render(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> u32 {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f3f0,
        crate::nimain::shader::stub_ret_0_8(e, this, a1, a2, a3, a4, a5, a6, a7, a8)
    )
}

// Typed from 00e8d310
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_post_process_pipeline(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_05f0,
        crate::dispatch::components::ni_d3_d_render_state_group_query_restore_render_states(
            e,
            this.addr(),
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            a7,
        )
    )
}

// Typed from 00e8d320
pub fn fragment_shader_first_pass(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::render::FAMILY,
        0x00e8_0580,
        crate::render::draw::pass_is_set(e, this.addr())
    )
}

// Typed from 00e8d330
pub fn fragment_shader_next_pass(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::draw::FAMILY,
        0x00e8_0590,
        crate::draw::passes::pass_hand_word(e, this.addr())
    )
}

// Typed from 00e8d340
pub fn fragment_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00e8_1470,
        super::d3d_render_state_group::d3d_shader_destroy_renderer_data(e, this)
    );
}

// Typed from 00e8d350
pub fn fragment_shader_get_instance_desc(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x3c))
}

// Typed from 00e8d360
pub fn instance_descriptor_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(INSTANCE_DESCRIPTOR_RTTI)
}

// Typed from 00e8d370
pub fn instance_descriptor_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), INSTANCE_DESCRIPTOR_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e8d3a0
pub fn stage_query_texcoord_save_flag(e: &mut Engine, this: Ptr) -> u8 {
    let state_group = e.mem.u32(this.addr().wrapping_add(0x10));
    e.with_stack(8, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame.wrapping_add(4), 0);
        e.mem.set_u8(frame.wrapping_add(3), 0);
        let found = typed_call!(
            super::FAMILY,
            0x00e8_9060,
            super::state::cached_stage_state(
                e,
                crate::word_as(state_group),
                D3DTSS_TEXCOORDINDEX,
                frame.wrapping_add(4),
                frame.wrapping_add(3),
            )
        );
        let flag = e.mem.u8(frame.wrapping_add(3));
        if found {
            flag
        } else {
            0
        }
    })
}

// Typed from 00e8d3d0
pub fn fragment_shader_invoke_matrix_packer(
    e: &mut Engine,
    owner: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
) -> u32 {
    let owner = owner.addr();
    let index = e.mem.u32(owner.wrapping_add(0x134));
    let function = e
        .mem
        .u32(PACKER_TABLE_GLOBAL.wrapping_add(index.wrapping_mul(4)));
    e.call(
        function,
        &args![
            owner.wrapping_add(0xf4),
            owner.wrapping_add(0x118),
            a2,
            a3,
            a4
        ],
    )
    .u32()
}

// Typed from 00e8d410
pub fn fragment_shader_create_declaration(e: &mut Engine, this: Ptr, a1: u32, a2: u32) -> u32 {
    let renderer = e.mem.u32(RENDERER_GLOBAL);
    let declaration = typed_call!(
        super::FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), a1, a2)
    )
    .addr();
    e.vcall(this.addr(), SLOT_SET_SHADER_DECL, &args![declaration]);
    declaration
}

// Typed from 00e8d450
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_set_alpha_override(
    e: &mut Engine,
    _unused_this: Ptr,
    pass_number: u32,
    enable: u8,
    keep_source: u8,
    source: u32,
    keep_destination: u8,
    destination: u32,
) -> bool {
    if pass_number >= 1 {
        return false;
    }
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass == 0 {
        return false;
    }
    if enable == 0 {
        let group = ensure_pass_render_state_group(e, pass);
        typed_call!(
            super::FAMILY,
            0x00e7_f430,
            super::d3d_render_state_group::render_state_group_set_state(
                e,
                Ptr::new(group),
                D3DRS_ALPHABLENDENABLE,
                0u32,
                1u8,
            )
        );
        return true;
    }
    let group = ensure_pass_render_state_group(e, pass);
    typed_call!(
        super::FAMILY,
        0x00e7_f430,
        super::d3d_render_state_group::render_state_group_set_state(
            e,
            Ptr::new(group),
            D3DRS_ALPHABLENDENABLE,
            1u32,
            1u8,
        )
    );
    // Exe leaves `pass` (`ESI`) in `ECX` for `00e7f7c0`.
    let table = typed_call!(
        super::FAMILY,
        0x00e7_f7c0,
        super::d3d_render_state_group::pass_get_render_state(e, Ptr::new(pass))
    );
    for (state, keep, index) in [
        (D3DRS_SRCBLEND, keep_source, source),
        (D3DRS_DESTBLEND, keep_destination, destination),
    ] {
        if keep == 0 {
            let value = e
                .mem
                .u32(table.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x20));
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b7_1a10,
                crate::shader::pass_settings::set_render_state(
                    e,
                    crate::word_as(pass),
                    crate::word_as(state),
                    crate::word_as(value),
                    0
                )
            );
        } else {
            let group = e.mem.u32(pass.wrapping_add(FIELD_PASS_RENDER_STATE_GROUP));
            if group != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e7_f550,
                    super::d3d_render_state_group::render_state_group_remove_state(
                        e,
                        Ptr::new(group),
                        state,
                    )
                );
            }
        }
    }
    true
}

// Typed from 00e8d530
pub fn fragment_instance_descriptor_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(FRAGMENT_INSTANCE_DESCRIPTOR_RTTI)
}

// Typed from 00e8d540
pub fn fragment_instance_descriptor_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    let name = e.mem.u32(base.wrapping_add(4));
    name_release(e, name);
    e.mem.set_u32(base, INSTANCE_DESCRIPTOR_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e8d580
pub fn fragment_shader_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(FRAGMENT_SHADER_RTTI)
}

// Typed from 00e8d590
pub fn fragment_shader_append_render_pass(
    e: &mut Engine,
    _unused_this: Ptr,
    pass_number: Ptr,
) -> bool {
    if e.mem.u32(CURRENT_PASS_GLOBAL) != 0 {
        return false;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, crate::word_as(local))
        );
        let pass = e.mem.u32(local.addr());
        e.mem.set_u32(CURRENT_PASS_GLOBAL, pass);
        e.mem.set_u32(pass_number.addr(), 0);
        if pass != 0 {
            let count = e
                .mem
                .u32(pass.wrapping_add(FIELD_PASS_REF_COUNT))
                .wrapping_sub(1);
            e.mem
                .set_u32(pass.wrapping_add(FIELD_PASS_REF_COUNT), count);
            if count == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e8_0190,
                    super::d3d_pass::delete_or_recycle(e, Ptr::new(pass))
                );
            }
        }
    });
    true
}

// Typed from 00e8d5f0
pub fn fragment_shader_set_gpu_program(
    e: &mut Engine,
    _unused_this: Ptr,
    pass_number: u32,
    program: Ptr,
    _unused_3: u32,
) -> bool {
    if pass_number >= 1 {
        return false;
    }
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass == 0 {
        return false;
    }
    match e.mem.u32(program.addr().wrapping_add(8)) {
        0 => {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b7_9950,
                crate::dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                    e,
                    Ptr::new(pass),
                    program,
                )
            );
        }
        2 => {
            typed_call!(
                super::FAMILY,
                0x00b8_0600,
                super::splatter::set_pixel_shader(e, Ptr::new(pass), program)
            );
        }
        _ => {}
    }
    true
}

// Typed from 00e8d630
pub fn fragment_shader_append_texture_sampler(
    e: &mut Engine,
    _unused_this: Ptr,
    pass_number: u32,
    stage_number: Ptr,
    name: u32,
    _unused_4: u32,
    extra: u32,
) -> bool {
    if pass_number >= 1 {
        return false;
    }
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass == 0 {
        return false;
    }
    e.with_stack(8, |e, frame| {
        let stage_slot = frame.addr();
        let index_slot = stage_slot.wrapping_add(4);
        e.mem.set_u32(stage_slot, 0);
        typed_call!(
            super::FAMILY,
            0x00e7_edf0,
            super::d3d_shader_declaration::create_new_stage(e, Ptr::new(stage_slot))
        );
        let stage = e.mem.u32(stage_slot);
        let current_stage = e.mem.u32(pass.wrapping_add(FIELD_PASS_CURRENT_STAGE));
        let set_err = typed_call!(
            super::FAMILY,
            0x00e8_02b0,
            super::d3d_pass::set_stage(e, Ptr::new(pass), current_stage, Ptr::new(stage))
        );
        if set_err != 0 {
            stage_release(e, stage);
            return false;
        }
        let stage_count = e.mem.u32(pass.wrapping_add(FIELD_PASS_STAGE_COUNT));
        e.mem
            .set_u32(stage_number.addr(), stage_count.wrapping_sub(1));
        e.mem.set_u32(index_slot, 0);
        if typed_call!(
            crate::nimain::FAMILY,
            0x00a6_9d80,
            crate::nimain::texturing_property::find_map_index_from_name(e, name, index_slot)
        ) {
            let index = e.mem.u32(index_slot);
            let flags = e.mem.u32(stage.wrapping_add(0x0c));
            let flags = match index {
                0..=7 => (flags & 0xf0ff_ffff) | ((index + 2) << 20),
                8 => (flags & 0xf00f_ffff) | extra | 0x0100_0000,
                9 => (flags & 0xf00f_ffff) | extra | 0x0200_0000,
                _ => {
                    stage_release(e, stage);
                    return false;
                }
            };
            e.mem.set_u32(stage.wrapping_add(0x0c), flags);
        } else if typed_call!(
            crate::nimain::FAMILY,
            0x00a9_2960,
            crate::nimain::texture_effect::find_texture_type(e, name, index_slot)
        ) {
            let filter: u32 = match e.mem.u32(index_slot) {
                0 => 0x0700,
                1 => 0x0600,
                2 => 0x0500,
                3 => 0x0800,
                _ => 0,
            };
            e.mem
                .set_u16(stage.wrapping_add(0x5c), low_u16((filter & 0xff00) | extra));
        }
        stage_release(e, stage);
        true
    })
}

// Typed from 00e8dbe0
pub fn fragment_shader_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, FRAGMENT_SHADER_VTABLE);
    let name = e.mem.u32(base.wrapping_add(0x40));
    name_release(e, name);
    e.mem
        .set_u32(base.wrapping_add(0x3c), INSTANCE_DESCRIPTOR_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e8_06c0,
        super::d3d_shader::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, FRAGMENT_SHADER_SIZE);
    }
    this
}

// Typed from 00e8dc30
#[allow(clippy::too_many_arguments)]
pub fn fragment_shader_update_pipeline(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass != 0 {
        let mut index = 0u32;
        while index < e.mem.u32(pass.wrapping_add(FIELD_PASS_STAGE_COUNT)) {
            let stages = e.mem.u32(pass.wrapping_add(FIELD_PASS_STAGES_BASE));
            let stage = e.mem.u32(stages.wrapping_add(index.wrapping_mul(4)));
            if stage != 0 {
                let word = e.mem.u32(a4.wrapping_add(0x14));
                typed_call!(
                    super::FAMILY,
                    0x00e8_d890,
                    super::d3d_stage_state_pool::fragment_shader_setup_texture_stage(
                        e, this, stage, word, a5
                    )
                );
            }
            index += 1;
        }
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f3e0,
        crate::nimain::shader::stub_ret_0_7(e, this, a1, a2, a3, a4, a5, a6, a7)
    )
}

// Typed from 00e8dca0
pub fn fragment_shader_create_constant_map(
    e: &mut Engine,
    _unused_this: Ptr,
    pass_number: u32,
    kind: u32,
) -> u32 {
    if pass_number >= 1 {
        return 0;
    }
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass == 0 {
        return 0;
    }
    let (slot, map_type) = match kind {
        0 => (FIELD_PASS_VERTEX_CONSTANT_MAP, 0u32),
        1 => (FIELD_PASS_PIXEL_CONSTANT_MAP, 2u32),
        _ => return 0,
    };
    let existing = e.mem.u32(pass.wrapping_add(slot));
    if existing != 0 {
        return existing;
    }
    let block = ni_new(e, CONSTANT_MAP_SIZE);
    let map = if block != 0 {
        let renderer = e.mem.u32(RENDERER_GLOBAL);
        typed_call!(
            super::FAMILY,
            0x00b7_e330,
            constant_map_construct(e, Ptr::new(block), Ptr::new(renderer), map_type)
        )
        .addr()
    } else {
        0
    };
    if kind == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c0_6f30,
            crate::dispatch::object_callbacks::update_offset_3(e, Ptr::new(pass), map)
        );
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c0_6ee0,
            crate::dispatch::object_callbacks::update_offset_2(e, Ptr::new(pass), map)
        );
    }
    map
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00b7_e2b0,
            constant_map_entry_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00b7_e330, constant_map_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00b7_e400, constant_map_get_rtti(Ptr) -> u32),
        entry!(
            0x00b7_e410,
            constant_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00bd_16e0,
            fragment_shader_pre_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_9d50, xenon_error_string(u32) -> u32),
        entry!(0x00e8_d230, fragment_shader_initialize(Ptr, u32) -> bool),
        entry!(
            0x00e8_d250,
            fragment_shader_setup_rendering_pass(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_d260,
            fragment_shader_setup_transformations(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
                -> u32
        ),
        entry!(
            0x00e8_d2e0,
            fragment_shader_setup_shader_programs(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
                -> u32
        ),
        entry!(
            0x00e8_d2f0,
            fragment_shader_prepare_geometry(Ptr, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_d300,
            fragment_shader_post_render(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_d310,
            fragment_shader_post_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_d320, fragment_shader_first_pass(Ptr) -> u32),
        entry!(0x00e8_d330, fragment_shader_next_pass(Ptr) -> u32),
        entry!(0x00e8_d340, fragment_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e8_d350, fragment_shader_get_instance_desc(Ptr) -> Ptr),
        entry!(0x00e8_d360, instance_descriptor_get_rtti() -> Ptr),
        entry!(
            0x00e8_d370,
            instance_descriptor_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e8_d3a0, stage_query_texcoord_save_flag(Ptr) -> u8),
        entry!(
            0x00e8_d3d0,
            fragment_shader_invoke_matrix_packer(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_d410,
            fragment_shader_create_declaration(Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00e8_d450,
            fragment_shader_set_alpha_override(Ptr, u32, u8, u8, u32, u8, u32) -> bool
        ),
        entry!(0x00e8_d530, fragment_instance_descriptor_get_rtti() -> Ptr),
        entry!(
            0x00e8_d540,
            fragment_instance_descriptor_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e8_d580, fragment_shader_get_rtti() -> Ptr),
        entry!(0x00e8_d590, fragment_shader_append_render_pass(Ptr, Ptr) -> bool),
        entry!(
            0x00e8_d5f0,
            fragment_shader_set_gpu_program(Ptr, u32, Ptr, u32) -> bool
        ),
        entry!(
            0x00e8_d630,
            fragment_shader_append_texture_sampler(Ptr, u32, Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e8_dbe0,
            fragment_shader_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e8_dc30,
            fragment_shader_update_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_dca0,
            fragment_shader_create_constant_map(Ptr, u32, u32) -> u32
        ),
    ]
}
