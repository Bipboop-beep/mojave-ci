//! `NiD3DPass`, its texture-stage array, pool initialization, and chain node destructors
//! (`gamebryo-051`, 23 functions).

use super::bs_shader::stage_release;
use crate::nimain::helpers::{low_u16, ni_free, ni_sized_delete, release_and_clear, release_ref};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

const PASS_VTABLE: u32 = 0x010e_f364;
const PASS_SIZE: u32 = 0x68;
const PASS_POOL_SIZE: u32 = 0x18;
const STAGE_ARRAY_BASE_VTABLE: u32 = 0x010e_f35c;
const STAGE_ARRAY_VTABLE: u32 = 0x010e_f378;

const PASS_DEVICE_GLOBAL: u32 = 0x0126_f720;
const PASS_RENDERER_GLOBAL: u32 = 0x0126_f724;
const PASS_RENDER_STATE_GLOBAL: u32 = 0x0126_f728;
const PASS_POOL_GLOBAL: u32 = 0x0126_f72c;
const NULL_STAGE_STATIC: u32 = 0x0126_f730;
const NULL_STAGE_GUARD: u32 = 0x0126_f734;
const NULL_STAGE_DESTRUCT: u32 = 0x00fd_e350;

const STAGE_LIMIT_BLEND: u32 = 0x011b_f558;
const STAGE_LIMIT_TEXTURES: u32 = 0x011b_f55c;
const STAGE_LIMIT_SAMPLERS: u32 = 0x011b_f560;

const FIELD_CURRENT_STAGE: u32 = 0x14;
const FIELD_STAGE_COUNT: u32 = 0x18;
const FIELD_TEXTURES_PER_PASS: u32 = 0x1c;
const FIELD_STAGES_ARRAY: u32 = 0x20;
const FIELD_STAGES_BASE: u32 = 0x24;
const FIELD_STAGES_MAX_SIZE: u32 = 0x28;
const FIELD_STAGES_SIZE: u32 = 0x2a;
const FIELD_STAGES_GROW_BY: u32 = 0x2e;
const FIELD_RENDER_STATE_GROUP: u32 = 0x30;
const FIELD_SOFTWARE_VP: u32 = 0x60;
const FIELD_RENDERER_OWNED: u32 = 0x61;

fn render_state_call(
    e: &mut Engine,
    slot: u32,
    argument: impl FnOnce(&mut Engine) -> u32,
    second: Option<u32>,
) {
    let vtable = e.mem.u32(e.mem.u32(PASS_RENDER_STATE_GLOBAL));
    let value = argument(e);
    let function = e.mem.u32(vtable.wrapping_add(slot));
    let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
    match second {
        Some(word) => e.call(function, &args![state, value, word]),
        None => e.call(function, &args![state, value]),
    };
}

// Typed from 00e7f7d0
pub fn post_process_rendering_pass(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let group = e.mem.u32(this.addr() + FIELD_RENDER_STATE_GROUP);
    if group != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_ef40,
            super::d3d_default_shader::render_state_group_restore_render_states(e, Ptr::new(group))
        );
    }
    0
}

// Typed from 00e7f7f0
pub fn check_free_stages(e: &mut Engine, this: Ptr, stages: u32, textures: u32) -> bool {
    let base = this.addr();
    let current = e.mem.u32(base + FIELD_CURRENT_STAGE);
    if e.mem.u32(STAGE_LIMIT_BLEND) < current.wrapping_add(stages) {
        return false;
    }
    let limit = e.mem.u32(STAGE_LIMIT_TEXTURES);
    let used = e.mem.u32(base + FIELD_TEXTURES_PER_PASS);
    if limit < used.wrapping_add(textures) {
        return false;
    }
    limit >= current.wrapping_add(textures)
}

// Typed from 00e7f830
pub fn set_max_blend_stages(e: &mut Engine, value: u32) {
    e.mem.set_u32(STAGE_LIMIT_BLEND, value);
}

// Typed from 00e7f840
pub fn set_max_textures(e: &mut Engine, value: u32) {
    e.mem.set_u32(STAGE_LIMIT_TEXTURES, value);
}

// Typed from 00e7f850
pub fn set_max_samplers(e: &mut Engine, value: u32) {
    e.mem.set_u32(STAGE_LIMIT_SAMPLERS, value);
}

// Typed from 00e7f860
#[allow(clippy::too_many_arguments)]
pub fn setup_rendering_pass(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> u8 {
    let base = this.addr();
    let shader = e.mem.u32(base.wrapping_add(0x5c));
    if shader != 0 {
        render_state_call(
            e,
            0xe8,
            |e| u32::from(e.vcall(shader, 0x94, &args![]).u8()),
            None,
        );
    } else {
        let software = u32::from(e.mem.u8(base + FIELD_SOFTWARE_VP));
        let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
        e.vcall(state, 0xe8, &args![software]);
    }
    let group = e.mem.u32(base + FIELD_RENDER_STATE_GROUP);
    if group != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_eed0,
            super::d3d_render_state_group::render_state_group_apply(e, Ptr::new(group))
        );
    }
    let mut result = 0u8;
    let count = u32::from(e.mem.u16(base.wrapping_add(FIELD_STAGES_SIZE)));
    let mut stage_index = 0u32;
    while stage_index < count {
        let stages = e.mem.u32(base + FIELD_STAGES_BASE);
        let stage = e.mem.u32(stages.wrapping_add(stage_index.wrapping_mul(4)));
        if stage == 0 {
            break;
        }
        if e.mem.u8(stage.wrapping_add(0x64)) != 0 {
            result = u8::from(typed_call!(
                crate::render::FAMILY,
                0x00e7_eb00,
                crate::render::stage::bind(e, Ptr::new(stage), 0)
            ));
        }
        stage_index += 1;
    }
    if stage_index < e.mem.u32(STAGE_LIMIT_SAMPLERS) {
        typed_call!(
            crate::render::FAMILY,
            0x00e7_dd50,
            crate::render::dx9_buffer_data::disable_unused_stages(e, stage_index)
        );
    }
    result
}

// Typed from 00e7f900
pub fn chain_node_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(super::FAMILY, 0x00e7_fc80, chain_node_destruct(e, this));
    if flags & 1 != 0 {
        e.call(
            MEMORY_MANAGER_DEALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, this],
        );
    }
    this
}

// Typed from 00e7f920
pub fn set_renderer(e: &mut Engine, renderer: u32) {
    e.mem.set_u32(PASS_RENDERER_GLOBAL, renderer);
    if renderer != 0 {
        let device = e.mem.u32(renderer.wrapping_add(0x288));
        let held = e.mem.u32(PASS_DEVICE_GLOBAL);
        if held != 0 {
            e.vcall(held, 8, &args![]);
        }
        e.mem.set_u32(PASS_DEVICE_GLOBAL, device);
        if device != 0 {
            e.vcall(device, 4, &args![]);
        }
        let renderer = e.mem.u32(PASS_RENDERER_GLOBAL);
        let library = e.mem.u32(renderer.wrapping_add(0x8b8));
        e.mem.set_u32(PASS_RENDER_STATE_GLOBAL, library);
    } else {
        let held = e.mem.u32(PASS_DEVICE_GLOBAL);
        if held != 0 {
            e.vcall(held, 8, &args![]);
        }
        e.mem.set_u32(PASS_DEVICE_GLOBAL, 0);
        e.mem.set_u32(PASS_RENDER_STATE_GLOBAL, 0);
    }
}

// Typed from 00e7f990
#[allow(clippy::too_many_arguments)]
pub fn setup_shader_programs(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
    eighth: u32,
    ninth: u32,
) -> u32 {
    let base = this.addr();
    let words = [
        first, second, third, fourth, fifth, sixth, seventh, eighth, ninth,
    ];
    let program_maps = |e: &mut Engine, map_at: u32, shader_at: u32| {
        let map = e.mem.u32(base.wrapping_add(map_at));
        if map != 0 {
            let shader = e.mem.u32(base.wrapping_add(shader_at));
            let mut call = vec![shader];
            call.extend_from_slice(&words);
            call.push(0);
            e.vcall(map, 0x78, &call);
        }
    };
    let pixel_shader = e.mem.u32(base.wrapping_add(0x44));
    if pixel_shader != 0 {
        render_state_call(
            e,
            0x7c,
            |e| e.vcall(pixel_shader, 0x7c, &args![]).u32(),
            Some(0),
        );
        program_maps(e, 0x34, 0x44);
    } else {
        let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
        e.vcall(state, 0x7c, &args![0u32, 0u32]);
    }
    let vertex_shader = e.mem.u32(base.wrapping_add(0x5c));
    if vertex_shader == 0 {
        let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
        e.vcall(state, 0x8c, &args![0u32, 0u32]);
        let buffer = if fourth != 0 {
            fourth
        } else if third != 0 {
            e.mem.u32(third.wrapping_add(0x28))
        } else {
            let data = e.mem.u32(first.wrapping_add(0xb8));
            e.mem.u32(data.wrapping_add(0x34))
        };
        let declaration = e.mem.u32(buffer.wrapping_add(0xc));
        let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
        if declaration != 0 {
            e.vcall(state, 0x9c, &args![declaration, 0u32]);
        } else {
            let format = e.mem.u32(buffer.wrapping_add(0x10));
            e.vcall(state, 0xac, &args![format, 0u32]);
        }
        return 0;
    }
    render_state_call(
        e,
        0x8c,
        |e| e.vcall(vertex_shader, 0x84, &args![]).u32(),
        Some(0),
    );
    program_maps(e, 0x48, 0x5c);
    e.with_stack(8, |e, slots| {
        let byte_word = slots.addr();
        let word = byte_word + 4;
        e.mem.set_u32(byte_word, first);
        e.mem.set_u32(word, ninth);
        let mut sampler = 0u32;
        while sampler < e.mem.u32(STAGE_LIMIT_BLEND) {
            let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
            e.vcall(state, 0xc0, &args![sampler, 0xbu32, sampler, 0u32]);
            let mut value = 0u32;
            if sampler < e.mem.u32(base + FIELD_STAGE_COUNT) {
                let stages = e.mem.u32(base + FIELD_STAGES_BASE);
                let stage = e.mem.u32(stages.wrapping_add(sampler.wrapping_mul(4)));
                if stage != 0 {
                    let texture = e.mem.u32(stage.wrapping_add(0x10));
                    if texture != 0 {
                        e.mem.set_u32(word, 0);
                        e.mem.set_u8(byte_word, 0);
                        let answered = typed_call!(
                            super::FAMILY,
                            0x00e8_9060,
                            super::state::cached_stage_state(
                                e,
                                Ptr::new(texture),
                                0x18,
                                word,
                                byte_word,
                            )
                        );
                        if answered && e.mem.u32(word) & 0x100 != 0 {
                            value = 0x100;
                        }
                    }
                }
            }
            let state = e.mem.u32(PASS_RENDER_STATE_GLOBAL);
            e.vcall(state, 0xc0, &args![sampler, 0x18u32, value, 0u32]);
            sampler += 1;
        }
    });
    0
}

// Typed from 00e7fb80
pub fn stage_array_set_at(e: &mut Engine, this: Ptr, index: u32, stage: Ptr) {
    let base = this.addr();
    let stage = stage.addr();
    let guard = e.global::<u32>(NULL_STAGE_GUARD);
    if guard & 1 == 0 {
        e.set_global(NULL_STAGE_GUARD, guard | 1);
        e.set_global(NULL_STAGE_STATIC, 0u32);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, Ptr::new(NULL_STAGE_DESTRUCT))
        );
    }
    let size = u32::from(e.mem.u16(base + 0xa));
    if index >= size {
        e.mem.set_u16(base + 0xa, low_u16(index.wrapping_add(1)));
        if e.mem.u32(stage) != e.global::<u32>(NULL_STAGE_STATIC) {
            let count = e.mem.u16(base + 0xc).wrapping_add(1);
            e.mem.set_u16(base + 0xc, count);
        }
    } else {
        let null = e.global::<u32>(NULL_STAGE_STATIC);
        let elements = e.mem.u32(base + 4);
        let held = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
        if e.mem.u32(stage) != null {
            if held == null {
                let count = e.mem.u16(base + 0xc).wrapping_add(1);
                e.mem.set_u16(base + 0xc, count);
            }
        } else if held != null {
            let count = e.mem.u16(base + 0xc).wrapping_add(0xffff);
            e.mem.set_u16(base + 0xc, count);
        }
    }
    let slot = e.mem.u32(base + 4).wrapping_add(index.wrapping_mul(4));
    let old = e.mem.u32(slot);
    if old != e.mem.u32(stage) {
        if old != 0 {
            stage_release(e, old);
        }
        let new = e.mem.u32(stage);
        e.mem.set_u32(slot, new);
        if new != 0 {
            let held = e.mem.u32(new + 0x60).wrapping_add(1);
            e.mem.set_u32(new + 0x60, held);
        }
    }
}

// Typed from 00e7fc30
pub fn stage_array_remove_all(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u16;
    while index < e.mem.u16(base + 0xa) {
        let slot = e.mem.u32(base + 4).wrapping_add(u32::from(index) * 4);
        let stage = e.mem.u32(slot);
        if stage != 0 {
            stage_release(e, stage);
            e.mem.set_u32(slot, 0);
        }
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(base + 0xa, 0);
    e.mem.set_u16(base + 0xc, 0);
}

// Typed from 00e7fc80
pub fn chain_node_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let array = e.mem.u32(base);
    if array != 0 {
        if e.mem.u32(array.wrapping_sub(4)) == 0 {
            e.call(
                MEMORY_MANAGER_DEALLOCATE,
                &args![MEMORY_MANAGER_OBJECT, array.wrapping_sub(4)],
            );
        } else {
            e.vcall(array, 0, &args![3u32]);
        }
    }
    let next = e.mem.u32(base.wrapping_add(8));
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_fc80,
            chain_node_destruct(e, Ptr::new(next))
        );
        e.call(
            MEMORY_MANAGER_DEALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, next],
        );
    }
}

// Typed from 00e7fcd0
pub fn stage_pointer_array_delete(e: &mut Engine, array: Ptr) {
    let array = array.addr();
    if array == 0 {
        return;
    }
    let count = e.mem.u32(array.wrapping_sub(4));
    let mut index = i32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes());
    while index >= 0 {
        let u_index = u32::from_ne_bytes(index.to_ne_bytes());
        let stage = e.mem.u32(array.wrapping_add(u_index.wrapping_mul(4)));
        if stage != 0 {
            stage_release(e, stage);
        }
        index = index.wrapping_sub(1);
    }
    e.call(
        MEMORY_MANAGER_DEALLOCATE,
        &args![MEMORY_MANAGER_OBJECT, array.wrapping_sub(4)],
    );
}

// Typed from 00e7fd20
pub fn stage_array_set_size(e: &mut Engine, this: Ptr, size: u32) {
    let base = this.addr();
    if size == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    let narrow = low_u16(size);
    if size < u32::from(e.mem.u16(base + 0xa)) {
        let mut index = narrow;
        if index < e.mem.u16(base + 0xa) {
            loop {
                let slot = e.mem.u32(base + 4).wrapping_add(u32::from(index) * 4);
                if e.mem.u32(slot) != 0 {
                    let stage = e.mem.u32(slot);
                    if stage != 0 {
                        stage_release(e, stage);
                        e.mem.set_u32(slot, 0);
                    }
                    let count = e.mem.u16(base + 0xc).wrapping_add(0xffff);
                    e.mem.set_u16(base + 0xc, count);
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(base + 0xa) {
                    break;
                }
            }
        }
        e.mem.set_u16(base + 0xa, narrow);
    }
    let old = e.mem.u32(base + 4);
    e.mem.set_u16(base + 8, narrow);
    if size == 0 {
        e.mem.set_u32(base + 4, 0);
        typed_call!(
            super::FAMILY,
            0x00e7_fcd0,
            stage_pointer_array_delete(e, Ptr::new(old))
        );
        return;
    }
    let array = typed_call!(
        crate::particles::FAMILY,
        0x00c1_d790,
        crate::particles::mesh_emitter_ops::alloc_ref_array_elements(e, u32::from(narrow))
    )
    .addr();
    e.mem.set_u32(base + 4, array);
    let mut index = 0u16;
    while index < e.mem.u16(base + 0xa) {
        let offset = u32::from(index) * 4;
        let slot = e.mem.u32(base + 4).wrapping_add(offset);
        let held = e.mem.u32(slot);
        if held != e.mem.u32(old.wrapping_add(offset)) {
            if held != 0 {
                stage_release(e, held);
            }
            let stage = e.mem.u32(old.wrapping_add(offset));
            e.mem.set_u32(slot, stage);
            if stage != 0 {
                let count = e.mem.u32(stage + 0x60).wrapping_add(1);
                e.mem.set_u32(stage + 0x60, count);
            }
        }
        index = index.wrapping_add(1);
    }
    let mut index = e.mem.u16(base + 0xa);
    while index < e.mem.u16(base + 8) {
        let slot = e.mem.u32(base + 4).wrapping_add(u32::from(index) * 4);
        let stage = e.mem.u32(slot);
        if stage != 0 {
            stage_release(e, stage);
            e.mem.set_u32(slot, 0);
        }
        index = index.wrapping_add(1);
    }
    typed_call!(
        super::FAMILY,
        0x00e7_fcd0,
        stage_pointer_array_delete(e, Ptr::new(old))
    );
}

// Typed from 00e7fe70
pub fn stage_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let stages = e.mem.u32(base.wrapping_add(4));
    e.mem.set_u32(base, STAGE_ARRAY_BASE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e7_fcd0,
        stage_pointer_array_delete(e, Ptr::new(stages))
    );
    if flags & 1 != 0 {
        e.call(
            MEMORY_MANAGER_DEALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, base],
        );
    }
    this
}

// Typed from 00e7fea0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let group = e.mem.u32(base + FIELD_RENDER_STATE_GROUP);
    e.mem.set_u32(base, PASS_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e7_f6b0,
        super::d3d_render_state_group::render_state_group_release(e, Ptr::new(group))
    );
    release_and_clear(e, base + 0x34);
    for offset in [0x38u32, 0x3c, 0x40] {
        let text = e.mem.u32(base + offset);
        ni_free(e, text);
    }
    release_and_clear(e, base + 0x44);
    release_and_clear(e, base + 0x48);
    for offset in [0x50u32, 0x54, 0x58] {
        let text = e.mem.u32(base + offset);
        ni_free(e, text);
    }
    release_and_clear(e, base + 0x5c);
    typed_call!(
        super::FAMILY,
        0x00e7_fc30,
        stage_array_remove_all(e, Ptr::new(base + FIELD_STAGES_ARRAY))
    );
    e.mem.set_u32(base + FIELD_CURRENT_STAGE, 0);
    e.mem.set_u32(base + FIELD_STAGE_COUNT, 0);
    e.mem.set_u32(base + FIELD_TEXTURES_PER_PASS, 0);
    for offset in [0x5cu32, 0x48, 0x44, 0x34] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            release_ref(e, object);
        }
    }
    let stages = e.mem.u32(base + FIELD_STAGES_BASE);
    e.mem
        .set_u32(base + FIELD_STAGES_ARRAY, STAGE_ARRAY_BASE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e7_fcd0,
        stage_pointer_array_delete(e, Ptr::new(stages))
    );
}

// Typed from 00e80020
pub fn stage_array_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    let base = this.addr();
    let max_narrow = low_u16(max_size);
    e.mem.set_u16(base + 0xe, low_u16(grow_by));
    e.mem.set_u32(base, STAGE_ARRAY_BASE_VTABLE);
    e.mem.set_u16(base + 8, max_narrow);
    e.mem.set_u16(base + 0xa, 0);
    e.mem.set_u16(base + 0xc, 0);
    let elements = if max_narrow != 0 {
        typed_call!(
            crate::particles::FAMILY,
            0x00c1_d790,
            crate::particles::mesh_emitter_ops::alloc_ref_array_elements(e, u32::from(max_narrow))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base + 4, elements);
    e.mem.set_u32(base, STAGE_ARRAY_VTABLE);
    this
}

// Typed from 00e80080
pub fn vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> u32 {
    let base = this.addr();
    if flags & 2 != 0 {
        let block = base.wrapping_sub(4);
        let mut left = e.mem.u32(block);
        let mut pass = base.wrapping_add(left.wrapping_mul(PASS_SIZE));
        loop {
            left = left.wrapping_sub(1);
            if i32::from_ne_bytes(left.to_ne_bytes()) < 0 {
                break;
            }
            pass = pass.wrapping_sub(PASS_SIZE);
            typed_call!(super::FAMILY, 0x00e7_fea0, destruct(e, Ptr::new(pass)));
        }
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1490,
                crate::crt::ni_file::free(e, block);
                words block;
                unused PASS_SIZE
            );
        }
        return block;
    }
    typed_call!(super::FAMILY, 0x00e7_fea0, destruct(e, Ptr::new(base)));
    if flags & 1 != 0 {
        ni_sized_delete(e, base, PASS_SIZE);
    }
    base
}

// Typed from 00e800f0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, PASS_VTABLE);
    e.mem.set_u32(base + FIELD_CURRENT_STAGE, 0);
    e.mem.set_u32(base + FIELD_STAGE_COUNT, 0);
    e.mem.set_u32(base + FIELD_TEXTURES_PER_PASS, 0);
    let max = e.global::<u32>(STAGE_LIMIT_BLEND);
    typed_call!(
        super::FAMILY,
        0x00e8_0020,
        stage_array_construct(e, Ptr::new(base + FIELD_STAGES_ARRAY), max, 4)
    );
    for offset in (0x30u32..=0x48).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + 0x4c, 0);
    for offset in [0x50u32, 0x54, 0x58, 0x5c] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + FIELD_SOFTWARE_VP, 0);
    e.mem.set_u8(base + FIELD_RENDERER_OWNED, 0);
    e.mem.set_u32(base + 0x64, 0);
    e.mem.set_u8(base + 4, 0);
    this
}

// Typed from 00e80150
pub fn init_pass_pool(e: &mut Engine) {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, PASS_POOL_SIZE],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(PASS_POOL_GLOBAL, 0);
        return;
    }
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(block + offset, 0);
    }
    e.mem.set_u32(block + 0x10, 8);
    e.mem.set_u32(block + 0x14, 8);
    e.mem.set_u32(PASS_POOL_GLOBAL, block);
}

// Typed from 00e80190
pub fn delete_or_recycle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_RENDERER_OWNED) == 0 {
        e.vcall(base, 0, &args![1u32]);
        return;
    }
    for offset in [0x34u32, 0x44, 0x48, 0x5c] {
        release_and_clear(e, base + offset);
    }
    let group = e.mem.u32(base + FIELD_RENDER_STATE_GROUP);
    typed_call!(
        super::FAMILY,
        0x00e7_f6b0,
        super::d3d_render_state_group::render_state_group_release(e, Ptr::new(group))
    );
    let mut cleared = FIELD_RENDER_STATE_GROUP;
    for offset in [0x38u32, 0x3c, 0x40, 0x50, 0x54, 0x58] {
        let text = e.mem.u32(base + offset);
        e.mem.set_u32(base + cleared, 0);
        ni_free(e, text);
        cleared = offset;
    }
    e.mem.set_u32(base + cleared, 0);
    typed_call!(
        super::FAMILY,
        0x00e7_fc30,
        stage_array_remove_all(e, Ptr::new(base + FIELD_STAGES_ARRAY))
    );
    e.mem.set_u32(base + FIELD_CURRENT_STAGE, 0);
    e.mem.set_u32(base + FIELD_STAGE_COUNT, 0);
    e.mem.set_u32(base + FIELD_TEXTURES_PER_PASS, 0);
    e.mem.set_u8(base + FIELD_SOFTWARE_VP, 0);
    let pool = e.global::<u32>(PASS_POOL_GLOBAL);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        typed_call!(
            crate::animation::FAMILY,
            0x00e7_ec00,
            crate::animation::sequence_update::add_unique(e, Ptr::new(pool), slot)
        );
    });
}

// Typed from 00e802b0
pub fn set_stage(e: &mut Engine, this: Ptr, index: u32, stage: Ptr) -> u32 {
    let base = this.addr();
    if index >= e.global::<u32>(STAGE_LIMIT_SAMPLERS) {
        return 1;
    }
    let stage = stage.addr();
    let growing = index >= e.global::<u32>(STAGE_LIMIT_BLEND);
    if stage != 0 {
        let held = e.mem.u32(stage + 0x60).wrapping_add(1);
        e.mem.set_u32(stage + 0x60, held);
    }
    if growing && index >= u32::from(e.mem.u16(base + FIELD_STAGES_MAX_SIZE)) {
        let grow_by = u32::from(e.mem.u16(base + FIELD_STAGES_GROW_BY));
        typed_call!(
            super::FAMILY,
            0x00e7_fd20,
            stage_array_set_size(
                e,
                Ptr::new(base + FIELD_STAGES_ARRAY),
                grow_by.wrapping_add(index),
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stage);
        typed_call!(
            super::FAMILY,
            0x00e7_fb80,
            stage_array_set_at(e, Ptr::new(base + FIELD_STAGES_ARRAY), index, slot)
        );
    });
    if stage != 0 {
        stage_release(e, stage);
        e.mem.set_u32(stage + 4, index);
        let current = e.mem.u32(base + FIELD_CURRENT_STAGE);
        if current == index {
            e.mem
                .set_u32(base + FIELD_CURRENT_STAGE, current.wrapping_add(1));
        }
        let count = e.mem.u32(base + FIELD_STAGE_COUNT).wrapping_add(1);
        e.mem.set_u32(base + FIELD_STAGE_COUNT, count);
        if e.mem.u32(stage + 8) != 0 {
            let textures = e.mem.u32(base + FIELD_TEXTURES_PER_PASS).wrapping_add(1);
            e.mem.set_u32(base + FIELD_TEXTURES_PER_PASS, textures);
        }
        return 0;
    }
    let current = e.mem.u32(base + FIELD_CURRENT_STAGE);
    if current == index.wrapping_add(1) && current != 0 {
        let array = e.mem.u32(base + FIELD_STAGES_BASE);
        let last = e
            .mem
            .u32(array.wrapping_add(current.wrapping_mul(4)).wrapping_sub(4));
        // Matches exe's `TEST ECX,ECX / JZ / TEST EAX,EAX / JNZ` loop when slot is cleared.
        loop {
            if last == 0 {
                e.mem
                    .set_u32(base + FIELD_CURRENT_STAGE, current.wrapping_sub(1));
                return 0;
            }
            if current == 0 {
                return 0;
            }
        }
    }
    0
}

// Typed from 00e80620
pub fn init_pass_and_stage_pools(e: &mut Engine) {
    typed_call!(super::FAMILY, 0x00e8_0150, init_pass_pool(e));
    typed_call!(
        crate::render::FAMILY,
        0x00e7_ec90,
        crate::render::dx9_buffer_data::init_texture_stage_pool(e)
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_f7d0, post_process_rendering_pass(Ptr, u32) -> u32),
        entry!(0x00e7_f7f0, check_free_stages(Ptr, u32, u32) -> bool),
        entry!(0x00e7_f830, set_max_blend_stages(u32)),
        entry!(0x00e7_f840, set_max_textures(u32)),
        entry!(0x00e7_f850, set_max_samplers(u32)),
        entry!(
            0x00e7_f860,
            setup_rendering_pass(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u8
        ),
        entry!(
            0x00e7_f900,
            chain_node_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ),
        entry!(0x00e7_f920, set_renderer(u32)),
        entry!(
            0x00e7_f990,
            setup_shader_programs(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e7_fb80, stage_array_set_at(Ptr, u32, Ptr)),
        entry!(0x00e7_fc30, stage_array_remove_all(Ptr)),
        entry!(0x00e7_fc80, chain_node_destruct(Ptr)),
        entry!(0x00e7_fcd0, stage_pointer_array_delete(Ptr)),
        entry!(0x00e7_fd20, stage_array_set_size(Ptr, u32)),
        entry!(
            0x00e7_fe70,
            stage_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e7_fea0, destruct(Ptr)),
        entry!(0x00e8_0020, stage_array_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00e8_0080, vector_deleting_destructor(Ptr, u8) -> u32),
        entry!(0x00e8_00f0, construct(Ptr) -> Ptr),
        entry!(0x00e8_0150, init_pass_pool()),
        entry!(0x00e8_0190, delete_or_recycle(Ptr)),
        entry!(0x00e8_02b0, set_stage(Ptr, u32, Ptr) -> u32),
        entry!(0x00e8_0620, init_pass_and_stage_pools()),
    ]
}
