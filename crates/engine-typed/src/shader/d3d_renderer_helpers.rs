//! D3D shader creator registration (`run_00e91ae0`, 4), renderer SDM startup/shutdown
//! (`run_00e91d50`, 4), VB entry lifecycle (`run_00e95b60`, 2), `NiD3DHLSLVertexShader`
//! destructor (`run_00e971d0`, 1), shader constant buffer lifecycle (`run_00e97790`, 3;
//! `run_00e98910`, 2), and path split helper (`run_00e983f0`, 1)
//! (`gamebryo-064`, 17 functions).

use crate::nimain::helpers::{
    ni_free, ni_new, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const CREATOR_SINGLE_SLOT: u32 = 0x0126_fa3c;
const CREATOR_SINGLE_VTABLE: u32 = 0x010f_0a90;
const CREATOR_SINGLE_NAME: u32 = 0x010f_0054;
const CREATOR_SINGLE_SIZE: u32 = 8;

const CREATOR_PAIR_A_SLOT: u32 = 0x0126_fa50;
const CREATOR_PAIR_A_VTABLE: u32 = 0x010f_0ac0;
const CREATOR_PAIR_A_NAMES: [u32; 2] = [0x010f_0aec, 0x0103_a464];

const CREATOR_PAIR_B_SLOT: u32 = 0x0126_fa54;
const CREATOR_PAIR_B_VTABLE: u32 = 0x010f_0af4;
const CREATOR_PAIR_B_NAMES: [u32; 2] = [0x010b_c868, 0x010b_c8a0];
const CREATOR_PAIR_SIZE: u32 = 0x10;

const LIST_HEAD_GLOBAL: u32 = 0x0126_f0f8;
const LIST_TAIL_GLOBAL: u32 = 0x0126_f0fc;
const LIST_COUNT_GLOBAL: u32 = 0x0126_f100;
const SETUP_STARTED_GLOBAL: u32 = 0x0126_fa00;
const REGISTRAR_COUNT_GLOBAL: u32 = 0x0126_fa04;
const STARTUP_INIT_FN: u32 = 0x00e9_1dc0;
const STARTUP_SHUTDOWN_FN: u32 = 0x00e9_1c80;
const STARTUP_KEYS: [u32; 5] = [0x15, 0x16, 0x19, 0x18, 0x17];

const SHUTDOWN_OBJECTS: [u32; 3] = [
    CREATOR_SINGLE_SLOT,
    CREATOR_PAIR_B_SLOT,
    CREATOR_PAIR_A_SLOT,
];

const HLSL_VERTEX_SHADER_VTABLE: u32 = 0x010f_119c;

const CONSTANT_DESC_SIZE: u32 = 0x8c;
const CONSTANT_DESC_VTABLE: u32 = 0x010f_1550;
const CONSTANT_DESC_BASE_VTABLE: u32 = 0x010f_16cc;
const CONSTANT_DESC_DEFAULT_SIZE: u32 = 0x2000;
const CONSTANT_DESC_FREED_OFFSETS: [u32; 12] = [
    0x8, 0xc, 0x10, 0x14, 0x30, 0x34, 0x38, 0x3c, 0x58, 0x5c, 0x60, 0x64,
];

const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const OBJECT_COUNT_GLOBAL: u32 = 0x011f_4400;

const SLOT_DELETE: u32 = 0;
const SLOT_COM_ADD_REF: u32 = 4;
const SLOT_COM_RELEASE: u32 = 8;

const SPLITPATH_DRIVE_LEN: u32 = 3;
const SPLITPATH_DIR_LEN: u32 = 0x104;
const SPLITPATH_NAME_LEN: u32 = 0x104;
const SPLITPATH_EXT_LEN: u32 = 0x100;

fn register_pair_creator(
    e: &mut Engine,
    vtable: u32,
    slot: u32,
    names: [u32; 2],
    vtable_first: bool,
) {
    let block = ni_new(e, CREATOR_PAIR_SIZE);
    if block != 0 {
        if vtable_first {
            e.mem.set_u32(block, vtable);
        }
        e.mem.set_u32(block.wrapping_add(4), 0);
        e.mem.set_u32(block.wrapping_add(8), 0);
        e.mem.set_u32(block.wrapping_add(0xc), 0);
        if !vtable_first {
            e.mem.set_u32(block, vtable);
        }
    }
    e.mem.set_u32(slot, block);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_3e70,
        crate::shader::program_factory::register_shader_creator(
            e,
            crate::word_as(names[0]),
            crate::word_as(block)
        )
    );
    let kept = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_3e70,
        crate::shader::program_factory::register_shader_creator(
            e,
            crate::word_as(names[1]),
            crate::word_as(kept)
        )
    );
}

// Typed from 00e91ae0
pub fn creator_set_word(e: &mut Engine, this: Ptr, word: u32) {
    e.mem.set_u32(this.addr().wrapping_add(4), word);
}

// Typed from 00e91af0
pub fn register_single_shader_creator(e: &mut Engine) {
    let block = ni_new(e, CREATOR_SINGLE_SIZE);
    if block != 0 {
        e.mem.set_u32(block, CREATOR_SINGLE_VTABLE);
        e.mem.set_u32(block.wrapping_add(4), 0);
        e.mem.set_u32(CREATOR_SINGLE_SLOT, block);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e9_3e70,
            crate::shader::program_factory::register_shader_creator(
                e,
                crate::word_as(CREATOR_SINGLE_NAME),
                crate::word_as(block)
            )
        );
    } else {
        e.mem.set_u32(CREATOR_SINGLE_SLOT, 0);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e9_3e70,
            crate::shader::program_factory::register_shader_creator(
                e,
                crate::word_as(CREATOR_SINGLE_NAME),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00e91b40
pub fn register_pair_a_shader_creator(e: &mut Engine) {
    register_pair_creator(
        e,
        CREATOR_PAIR_A_VTABLE,
        CREATOR_PAIR_A_SLOT,
        CREATOR_PAIR_A_NAMES,
        true,
    );
}

// Typed from 00e91b90
pub fn register_pair_b_shader_creator(e: &mut Engine) {
    register_pair_creator(
        e,
        CREATOR_PAIR_B_VTABLE,
        CREATOR_PAIR_B_SLOT,
        CREATOR_PAIR_B_NAMES,
        false,
    );
}

// Typed from 00e91c80
pub fn renderer_sdm_shutdown(e: &mut Engine) {
    if e.mem.u8(SETUP_STARTED_GLOBAL) == 0 {
        return;
    }
    e.mem.set_u8(SETUP_STARTED_GLOBAL, 0);
    typed_call!(
        super::FAMILY,
        0x00e8_0690,
        super::d3d_shader::sdm_shutdown(e)
    );
    for word in SHUTDOWN_OBJECTS {
        let object = e.mem.u32(word);
        if object != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e9_3260,
                crate::shader::program_factory::unregister_shader_creator(
                    e,
                    crate::word_as(object)
                )
            );
            let object = e.mem.u32(word);
            if object != 0 {
                e.vcall(object, SLOT_DELETE, &args![1u32]);
            }
        }
        e.mem.set_u32(word, 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e9_3f50,
        super::d3d_vb_blocks::set_active_renderer(e, 0u32)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_33d0,
        crate::shader::program_factory::destroy_shader_creator_map(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e9_2080,
        super::d3d_shader_factory::sdm_shutdown(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_a6a0,
        super::d3d_system_desc::packer_table_shutdown(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_0630,
        crate::dispatch::lifecycle::invoke_release_first(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_f610,
        super::d3d_render_state_group::render_state_pools_shutdown(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e8_9740,
        super::d3d_stage_state_pool::stage_state_pool_shutdown(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e6_ec20,
        super::d3d_renderer_lifecycle::shutdown_direct3d_globals(e)
    );
}

// Typed from 00e91d50
pub fn format_list_add_unique(e: &mut Engine, key: u32) {
    let mut node = e.mem.u32(LIST_HEAD_GLOBAL);
    if node != 0 {
        loop {
            let current = node;
            node = e.mem.u32(current);
            if key == e.mem.u32(current.wrapping_add(8)) {
                if current != 0 {
                    return;
                }
                break;
            }
            if node == 0 {
                break;
            }
        }
    }
    let new = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(LIST_COUNT_GLOBAL))
    )
    .addr();
    e.mem.set_u32(new.wrapping_add(8), key);
    e.mem.set_u32(new, 0);
    let tail = e.mem.u32(LIST_TAIL_GLOBAL);
    e.mem.set_u32(new.wrapping_add(4), tail);
    let tail = e.mem.u32(LIST_TAIL_GLOBAL);
    let count = e.mem.u32(LIST_COUNT_GLOBAL);
    if tail != 0 {
        e.mem.set_u32(tail, new);
        e.mem.set_u32(LIST_COUNT_GLOBAL, count.wrapping_add(1));
        e.mem.set_u32(LIST_TAIL_GLOBAL, new);
    } else {
        e.mem.set_u32(LIST_COUNT_GLOBAL, count.wrapping_add(1));
        e.mem.set_u32(LIST_HEAD_GLOBAL, new);
        e.mem.set_u32(LIST_TAIL_GLOBAL, new);
    }
}

// Typed from 00e91dc0
pub fn renderer_sdm_init(e: &mut Engine) {
    if e.mem.u8(SETUP_STARTED_GLOBAL) != 0 {
        return;
    }
    e.mem.set_u8(SETUP_STARTED_GLOBAL, 1);
    for key in STARTUP_KEYS {
        typed_call!(super::FAMILY, 0x00e9_1d50, format_list_add_unique(e, key));
    }
    typed_call!(
        super::FAMILY,
        0x00e7_f2b0,
        super::d3d_render_state_group::render_state_pools_init(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e8_95f0,
        super::d3d_stage_state_pool::stage_state_pool_init(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e8_0620,
        super::d3d_pass::init_pass_and_stage_pools(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_a860,
        super::d3d_system_desc::packer_table_init(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e9_2e60,
        super::d3d_shader_factory::sdm_init(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_3df0,
        crate::shader::program_factory::ensure_shader_creator_map(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e9_1b40,
        register_pair_a_shader_creator(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e9_1b90,
        register_pair_b_shader_creator(e)
    );
    typed_call!(
        super::FAMILY,
        0x00e9_1af0,
        register_single_shader_creator(e)
    );
    typed_call!(super::FAMILY, 0x00e8_1100, super::d3d_shader::sdm_init(e));
}

// Typed from 00e91e30
pub fn renderer_sdm_register(e: &mut Engine, this: Ptr) -> Ptr {
    let count = e.mem.u32(REGISTRAR_COUNT_GLOBAL);
    e.mem.set_u32(REGISTRAR_COUNT_GLOBAL, count.wrapping_add(1));
    if count == 0 {
        let _: u32 = typed_call!(
            crate::crt::FAMILY,
            0x00aa_2080,
            crate::crt::ni_system::register_startup(e, STARTUP_INIT_FN, STARTUP_SHUTDOWN_FN)
        );
    }
    this
}

// Typed from 00e95b60
pub fn vb_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, u32::MAX);
    e.mem.set_u32(base.wrapping_add(4), 0xffff);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    this
}

// Typed from 00e95b80
pub fn vb_entry_cleanup(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let held = e.mem.u32(base.wrapping_add(0x10));
    if held != 0 {
        engine_core::native_draw::release(e, held);
        e.mem.set_u32(base.wrapping_add(0x10), 0);
    }
}

// Typed from 00e971d0
pub fn hlsl_vertex_shader_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let first = e.mem.u32(base.wrapping_add(0x3c));
    e.mem.set_u32(base, HLSL_VERTEX_SHADER_VTABLE);
    ni_free(e, first);
    let second = e.mem.u32(base.wrapping_add(0x40));
    ni_free(e, second);
    let held = e.mem.u32(base.wrapping_add(0x44));
    if held != 0 {
        e.vcall(held, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(0x44), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e8_9b70,
        super::d3d_shader_interface::vertex_shader_destruct(e, Ptr::new(base))
    );
}

// Typed from 00e97790
pub fn constant_desc_construct(e: &mut Engine, this: Ptr, renderer: u32, record: u32) -> Ptr {
    let base = this.addr();
    let set =
        |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(base.wrapping_add(offset), value);
    let flag_0x10 = |word: u32| if word != 0 { 0x10u32 } else { 0 };
    let _: Ptr = typed_call!(
        super::FAMILY,
        0x00e9_8910,
        constant_desc_base_construct(e, Ptr::new(base), renderer)
    );
    set(e, 0, CONSTANT_DESC_VTABLE);
    let size = e.mem.u32(record.wrapping_add(0xc8));
    set(e, 0x28, size);
    match e.mem.u8(record.wrapping_add(0xc5)) {
        1 => {
            set(e, 0x78, 0);
            set(e, 0x50, 0);
        }
        2 => {
            let word = e.mem.u32(record.wrapping_add(0xfc));
            set(e, 0x7c, flag_0x10(word));
            set(e, 0x50, 0x10);
        }
        3 => {
            set(e, 0x78, 0x10);
            set(e, 0x50, 0x10);
        }
        _ => {}
    }
    if e.mem.u32(base.wrapping_add(0x28)) == 0 && e.mem.u8(renderer.wrapping_add(0x5d4)) != 0 {
        e.mem.set_u8(base.wrapping_add(0x88), 1);
        set(e, 0x28, CONSTANT_DESC_DEFAULT_SIZE);
    } else {
        e.mem.set_u8(base.wrapping_add(0x88), 0);
    }
    match e.mem.u8(record.wrapping_add(0xcd)) {
        1 => {
            set(e, 0x2c, 8);
            set(e, 0x7c, 0);
            set(e, 0x54, 0);
        }
        2 => {
            set(e, 0x2c, 0x20);
            let word = e.mem.u32(record.wrapping_add(0x10c));
            set(e, 0x54, 0x10);
            set(e, 0x7c, flag_0x10(word));
        }
        3 => {
            set(e, 0x2c, 0xe0);
            set(e, 0x7c, 0x10);
            set(e, 0x54, 0x10);
        }
        _ => {}
    }
    this
}

// Typed from 00e97870
pub fn constant_desc_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, CONSTANT_DESC_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e9_89c0,
        constant_desc_base_destruct(e, Ptr::new(base))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, CONSTANT_DESC_SIZE);
    }
    this
}

// Typed from 00e978a0
pub fn constant_desc_create(e: &mut Engine, first: u32, second: u32) -> u32 {
    let block = ni_new(e, CONSTANT_DESC_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_7790,
        constant_desc_construct(e, Ptr::new(block), first, second)
    )
    .addr()
}

// Typed from 00e983f0
pub fn split_shader_path(
    e: &mut Engine,
    path: u32,
    drive: u32,
    directory: u32,
    name: u32,
    extension: u32,
) -> bool {
    let _: i32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7f1e,
        crate::crt::ni_path::splitpath_s(
            e,
            path,
            drive,
            SPLITPATH_DRIVE_LEN,
            directory,
            SPLITPATH_DIR_LEN,
            name,
            SPLITPATH_NAME_LEN,
            extension,
            SPLITPATH_EXT_LEN
        )
    );
    true
}

// Typed from 00e98910
pub fn constant_desc_base_construct(e: &mut Engine, this: Ptr, renderer: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![OBJECT_COUNT_GLOBAL]);
    e.mem.set_u32(base, CONSTANT_DESC_BASE_VTABLE);
    for offset in (8..=0x7cu32).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base.wrapping_add(0x84), renderer);
    if renderer != 0 {
        let object = e.mem.u32(renderer.wrapping_add(0x288));
        e.mem.set_u32(base.wrapping_add(0x80), object);
    }
    let object = e.mem.u32(base.wrapping_add(0x80));
    if object != 0 {
        e.vcall(object, SLOT_COM_ADD_REF, &args![]);
    }
    this
}

// Typed from 00e989c0
pub fn constant_desc_base_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, CONSTANT_DESC_BASE_VTABLE);
    for offset in CONSTANT_DESC_FREED_OFFSETS {
        let buffer = e.mem.u32(base.wrapping_add(offset));
        ni_free(e, buffer);
    }
    let object = e.mem.u32(base.wrapping_add(0x80));
    if object != 0 {
        e.vcall(object, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(0x80), 0);
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![OBJECT_COUNT_GLOBAL]);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_1ae0, creator_set_word(Ptr, u32)),
        entry!(0x00e9_1af0, register_single_shader_creator()),
        entry!(0x00e9_1b40, register_pair_a_shader_creator()),
        entry!(0x00e9_1b90, register_pair_b_shader_creator()),
        entry!(0x00e9_1c80, renderer_sdm_shutdown()),
        entry!(0x00e9_1d50, format_list_add_unique(u32)),
        entry!(0x00e9_1dc0, renderer_sdm_init()),
        entry!(0x00e9_1e30, renderer_sdm_register(Ptr) -> Ptr),
        entry!(0x00e9_5b60, vb_entry_construct(Ptr) -> Ptr),
        entry!(0x00e9_5b80, vb_entry_cleanup(Ptr)),
        entry!(0x00e9_71d0, hlsl_vertex_shader_destruct(Ptr)),
        entry!(0x00e9_7790, constant_desc_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00e9_7870, constant_desc_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_78a0, constant_desc_create(u32, u32) -> u32),
        entry!(0x00e9_83f0, split_shader_path(u32, u32, u32, u32, u32) -> bool),
        entry!(0x00e9_8910, constant_desc_base_construct(Ptr, u32) -> Ptr),
        entry!(0x00e9_89c0, constant_desc_base_destruct(Ptr)),
    ]
}
