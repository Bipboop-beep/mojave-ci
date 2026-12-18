//! Differential tests for `engine_typed::shader::program_creator_hlsl` (`gamebryo-053`, 44
//! functions).
//!
//! Reuses `program_factory`'s world setup and enables every reached native family (`shader`,
//! `crt`, `dispatch`, `draw`, `draw_f`, `game_update`, `magic`, `scene_node`, `LEAVES`).

use super::program_factory::{alloc_cstr, log_word, setup_world as setup_factory_world};
use super::{ret, set, vtable};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::shader::program_creator_hlsl as hlsl;
use engine_typed::{crt, dispatch, draw, draw_f, game_update, magic, scene_node, shader};

const FACTORY_INSTANCE: u32 = 0x0126_fa10;
const UNIVERSAL_CREATION_FLAGS: u32 = 0x0126_fa24;
const CREATOR_DEVICE: u32 = 0x0126_fa28;
const CREATOR_RENDERER: u32 = 0x0126_fa2c;
const FILE_ACCESS_CELL: u32 = 0x011a_c228;
const FILE_ACCESS_FN: u32 = 0x00ff_9000;
const DEFAULT_ENTRY_POINT: u32 = 0x0109_4d90;

const D3DX_COMPILE_SHADER: u32 = 0x00ee_6e0a;
const D3DX_GET_SHADER_CONSTANT_TABLE: u32 = 0x00ee_6e40;
const IMPORT_COMPILE_FROM_FILE: u32 = 0x00fd_f3e0;
const IMPORT_VS_PROFILE: u32 = 0x00fd_f3f0;
const IMPORT_PS_PROFILE: u32 = 0x00fd_f3f4;

const HLSL_PIXEL_SHADER_VTABLE: u32 = 0x010f_10f4;
const HLSL_VERTEX_SHADER_VTABLE: u32 = 0x010f_119c;

/// Synthetic test callback addresses past `.text`.
const COM_ADD_REF: u32 = 0x00ff_9200;
const COM_RELEASE: u32 = 0x00ff_9204;
const BUF_GET_PTR: u32 = 0x00ff_9208;
const BUF_GET_SIZE: u32 = 0x00ff_920c;
const SHADER_DELETE: u32 = 0x00ff_9210;
const SHADER_SET_SLOT: u32 = 0x00ff_9214;
const SHADER_GET_CODE: u32 = 0x00ff_9218;
const SHADER_GET_USAGE: u32 = 0x00ff_921c;
const SHADER_GET_DECL: u32 = 0x00ff_9220;
const DEVICE_CREATE_VERTEX_SHADER: u32 = 0x00ff_9224;
const DEVICE_CREATE_PIXEL_SHADER: u32 = 0x00ff_9228;

trait HlslDiff {
    fn hlsl_families(self) -> Diff;
}

impl HlslDiff for Diff {
    fn hlsl_families(self) -> Diff {
        self.family(&shader::SHADER)
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&draw::DRAW)
            .family(&draw_f::DRAW_F)
            .family(&game_update::GAME_UPDATE)
            .family(&magic::MAGIC)
            .family(&scene_node::SCENE_NODE)
            .family(&engine_core::typed::leaf::LEAVES)
            .max_calls(4_000)
            .stack_bytes(0x600)
    }
}

fn setup_hlsl_world(e: &mut Engine) {
    setup_factory_world(e);
    e.map(0x0109_4000, 0x1000);
    e.mem.set_cstr(DEFAULT_ENTRY_POINT, b"main");
    set(e, UNIVERSAL_CREATION_FLAGS, 0x0002);
    let device = e.mem.alloc(4);
    let slots = vtable(
        e,
        &[
            (4, COM_ADD_REF),
            (8, COM_RELEASE),
            (0x16c, DEVICE_CREATE_VERTEX_SHADER),
            (0x1a8, DEVICE_CREATE_PIXEL_SHADER),
        ],
    );
    set(e, device, slots);
    set(e, CREATOR_DEVICE, device);
    for create in [DEVICE_CREATE_VERTEX_SHADER, DEVICE_CREATE_PIXEL_SHADER] {
        e.register(create, |e, a| {
            log_word(e, a[1]);
            let shader = make_com_obj(e);
            set(e, a[2], shader);
            ret(0)
        });
    }
    set(e, CREATOR_RENDERER, 0x0abc_0000);
    e.map(0x0abc_0000, 0x1000);
    set(e, 0x0abc_0288, device);

    e.register(COM_ADD_REF, |e, a| {
        log_word(e, 0xB000_0001);
        log_word(e, a[0]);
        Ret::default()
    });
    e.register(COM_RELEASE, |e, a| {
        log_word(e, 0xB000_0002);
        log_word(e, a[0]);
        Ret::default()
    });
    e.register(BUF_GET_PTR, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(BUF_GET_SIZE, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(SHADER_DELETE, |e, a| {
        log_word(e, 0xB100_0000 | a[1]);
        log_word(e, a[0]);
        Ret::default()
    });
    e.register(SHADER_SET_SLOT, |e, a| {
        log_word(e, 0xB200_0000 | (a.len() as u32));
        if a.len() > 1 {
            log_word(e, a[1]);
        }
        Ret::default()
    });
    e.register(SHADER_GET_CODE, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(SHADER_GET_USAGE, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    e.register(SHADER_GET_DECL, |e, a| ret(e.mem.u32(a[0] + 0x38)));

    let mut shader_slots = [SHADER_SET_SLOT; 0x30];
    shader_slots[0] = SHADER_DELETE;
    shader_slots[0x64 / 4] = SHADER_GET_CODE;
    shader_slots[0x7c / 4] = SHADER_GET_USAGE;
    shader_slots[0x8c / 4] = SHADER_GET_DECL;
    e.put_vtable(HLSL_PIXEL_SHADER_VTABLE, &shader_slots);
    e.put_vtable(HLSL_VERTEX_SHADER_VTABLE, &shader_slots);
    e.put_vtable(0x010e_f7d4, &shader_slots[..0x2a]);
    e.put_vtable(0x010e_f87c, &shader_slots);
    let state = e.mem.alloc(4);
    set(e, state, HLSL_PIXEL_SHADER_VTABLE);
    set(e, 0x0abc_08b8, state);

    e.register(IMPORT_VS_PROFILE, |e, a| {
        log_word(e, 0xB500_0001);
        log_word(e, a[0]);
        ret(0x0abc_0010)
    });
    e.register(IMPORT_PS_PROFILE, |e, a| {
        log_word(e, 0xB500_0002);
        log_word(e, a[0]);
        ret(0x0abc_0020)
    });

    e.register(D3DX_GET_SHADER_CONSTANT_TABLE, |_, _| ret(0));
}

fn make_com_obj(e: &mut Engine) -> u32 {
    let vt = vtable(
        e,
        &[
            (4, COM_ADD_REF),
            (8, COM_RELEASE),
            (0xc, BUF_GET_PTR),
            (0x10, BUF_GET_SIZE),
        ],
    );
    let o = e.mem.alloc(0x10);
    set(e, o, vt);
    o
}

fn make_d3dx_buf(e: &mut Engine, data: &[u8]) -> u32 {
    let buf = make_com_obj(e);
    let ptr = alloc_cstr(e, data);
    set(e, buf + 4, ptr);
    set(e, buf + 8, (data.len() + 1) as u32);
    buf
}

fn make_shader_obj(e: &mut Engine) -> u32 {
    let obj = e.mem.alloc(0x48);
    for off in (0..0x48u32).step_by(4) {
        set(e, obj + off, 0x2000 + off);
    }
    let device = make_com_obj(e);
    let shader = make_com_obj(e);
    let table = make_com_obj(e);
    set(e, obj + 0x44, table);
    set(e, obj + 0x20, device);
    set(e, obj + 0x24, 0x0abc_0000);
    set(e, obj + 0x30, shader);
    obj
}

fn setup_program_string(e: &mut Engine, case: &Case, field_off: u32) -> Vec<u32> {
    setup_hlsl_world(e);
    let obj = e.mem.alloc(0x20);
    let mode = case.word(0);
    match mode {
        0 | 1 => {
            let held = alloc_cstr(e, b"existing");
            set(e, obj + field_off, held);
        }
        2 => {
            let held = alloc_cstr(e, b"very_long_buffer");
            set(e, obj + field_off, held);
        }
        3 => {
            let held = alloc_cstr(e, b"hi");
            set(e, obj + field_off, held);
        }
        _ => {}
    }
    let name = match mode {
        0 => 0,
        1 => alloc_cstr(e, b""),
        2 => alloc_cstr(e, b"short"),
        _ => alloc_cstr(e, b"shader_name"),
    };
    vec![obj, name]
}

fn setup_shader_getter(e: &mut Engine, _: &Case) -> Vec<u32> {
    setup_hlsl_world(e);
    vec![make_shader_obj(e)]
}

fn setup_shader_word_arg(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_hlsl_world(e);
    vec![make_shader_obj(e), case.word(0)]
}

fn setup_empty(e: &mut Engine, _: &Case) -> Vec<u32> {
    setup_hlsl_world(e);
    Vec::new()
}

fn setup_hlsl_string(e: &mut Engine, case: &Case, field_off: u32) -> Vec<u32> {
    setup_hlsl_world(e);
    let s = e.mem.alloc(0x48);
    let held = alloc_cstr(e, b"old_val");
    set(e, s + field_off, held);
    let arg = match case.word(0) {
        0 => held,
        1 => 0,
        2 => alloc_cstr(e, b""),
        _ => alloc_cstr(e, b"new_val"),
    };
    vec![s, arg]
}

fn setup_constant_table(e: &mut Engine, case: &Case, field_off: u32) -> Vec<u32> {
    setup_hlsl_world(e);
    let s = e.mem.alloc(0x48);
    let old_tbl = make_com_obj(e);
    let new_tbl = make_com_obj(e);
    let mode = case.word(0);
    if mode != 2 {
        set(e, s + field_off, old_tbl);
    }
    let arg = match mode {
        0 => old_tbl,
        1 => 0,
        _ => new_tbl,
    };
    vec![s, arg]
}

fn setup_recreate(e: &mut Engine, case: &Case, is_vertex: bool) -> Vec<u32> {
    setup_hlsl_world(e);
    let mode = case.word(0);
    let creator = e.mem.alloc(0x8);
    let shader = e.mem.alloc(0x48);
    let mut slots = [SHADER_SET_SLOT; 0x30];
    slots[8 / 4] = COM_RELEASE;
    slots[0x64 / 4] = SHADER_GET_CODE;
    slots[0x7c / 4] = SHADER_GET_USAGE;
    slots[0x8c / 4] = SHADER_GET_DECL;
    let vt = e.mem.alloc(0xc0);
    for (i, &f) in slots.iter().enumerate() {
        set(e, vt + (i as u32) * 4, f);
    }
    set(e, shader, vt);
    set(e, shader + 0x18, if mode == 0 { 0 } else { 0x4400_2000 });
    set(e, shader + 0x30, 7);
    set(e, shader + 0x38, 0x99);
    if mode == 1 {
        if is_vertex {
            e.register(DEVICE_CREATE_VERTEX_SHADER, |_, _| ret(0x8000_4005));
        } else {
            e.register(DEVICE_CREATE_PIXEL_SHADER, |_, _| ret(0x8000_4005));
        }
    }
    let table_obj = make_com_obj(e);
    e.register_double(D3DX_GET_SHADER_CONSTANT_TABLE, move |e, a| {
        if mode == 2 {
            set(e, a[1], table_obj);
            ret(0)
        } else {
            ret(0x8000_4005u32)
        }
    });
    vec![creator, shader]
}

#[test]
fn program_name_and_code_and_simple_getters_setters() {
    Diff::new(entry!(0x00be_0920, hlsl::set_name(Ptr<_>, u32)))
        .hlsl_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| setup_program_string(e, case, 0x0c))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00be_09e0,
        hlsl::set_shader_program_name(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| setup_program_string(e, case, 0x10))
    .run()
    .assert_same();

    Diff::new(entry!(0x00be_0aa0, hlsl::get_code(Ptr<_>) -> u32))
        .hlsl_families()
        .setup(setup_shader_getter)
        .run()
        .assert_same();

    Diff::new(entry!(0x00be_0ad0, hlsl::get_creator(Ptr<_>) -> u32))
        .hlsl_families()
        .setup(setup_shader_getter)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00be_0b10,
        hlsl::pixel_shader_get_handle(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0b90,
        hlsl::vertex_shader_get_usage(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0bc0,
        hlsl::vertex_shader_get_declaration(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(0x00cc_0760, hlsl::get_name(Ptr<_>) -> u32))
        .hlsl_families()
        .setup(setup_shader_getter)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_bf90,
        hlsl::hlsl_vertex_shader_get_entry_point(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5d50,
        hlsl::hlsl_pixel_shader_get_shader_target(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5ee0,
        hlsl::hlsl_vertex_shader_get_constant_table(Ptr<_>) -> u32
    ))
    .hlsl_families()
    .setup(setup_shader_getter)
    .run()
    .assert_same();

    Diff::new(entry!(0x00be_0ae0, hlsl::pixel_shader_get_rtti() -> u32))
        .hlsl_families()
        .setup(setup_empty)
        .run()
        .assert_same();

    Diff::new(entry!(0x00be_0b60, hlsl::vertex_shader_get_rtti() -> u32))
        .hlsl_families()
        .setup(setup_empty)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_5cc0,
        hlsl::hlsl_pixel_shader_get_rtti() -> u32
    ))
    .hlsl_families()
    .setup(setup_empty)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5df0,
        hlsl::hlsl_vertex_shader_get_rtti() -> u32
    ))
    .hlsl_families()
    .setup(setup_empty)
    .run()
    .assert_same();

    Diff::new(entry!(0x00be_0ab0, hlsl::set_code(Ptr<_>, u32, u32)))
        .hlsl_families()
        .setup(|e, _| {
            setup_hlsl_world(e);
            vec![make_shader_obj(e), 0x80, 0x4400_1000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00be_0b20,
        hlsl::pixel_shader_set_handle(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 0xabcd_1234])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0ba0,
        hlsl::vertex_shader_set_usage(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 0xabcd_1234])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0bb0,
        hlsl::vertex_shader_set_handle(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 0xabcd_1234])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0bd0,
        hlsl::vertex_shader_set_declaration(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 0xabcd_1234])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0be0,
        hlsl::vertex_shader_get_software_vp(Ptr<_>) -> u8
    ))
    .hlsl_families()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let s = make_shader_obj(e);
        e.mem.set_u8(s + 0x2c, case.word(0) as u8);
        vec![s]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0bf0,
        hlsl::vertex_shader_set_software_vp(Ptr<_>, u8)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 0x101])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_6e2e,
        hlsl::d3dx_get_vertex_shader_profile(u32) -> u32
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 0x0abc_0004])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructors_and_hlsl_pixel_destructor() {
    Diff::new(entry!(
        0x00be_0af0,
        hlsl::pixel_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00be_0b70,
        hlsl::vertex_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5e00,
        hlsl::hlsl_vertex_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(setup_shader_word_arg)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6c90,
        hlsl::hlsl_pixel_shader_destruct(Ptr<_>)
    ))
    .hlsl_families()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let s = e.mem.alloc(0x3c);
        let ep = alloc_cstr(e, b"main");
        let target = alloc_cstr(e, b"ps_3_0");
        set(e, s + 0x30, ep);
        set(e, s + 0x34, target);
        if case.word(0) != 0 {
            let tbl = make_com_obj(e);
            set(e, s + 0x38, tbl);
        }
        vec![s]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5cd0,
        hlsl::hlsl_pixel_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let s = e.mem.alloc(0x3c);
        let ep = alloc_cstr(e, b"ep");
        let target = alloc_cstr(e, b"ps_2_0");
        let tbl = make_com_obj(e);
        set(e, s + 0x30, ep);
        set(e, s + 0x34, target);
        set(e, s + 0x38, tbl);
        vec![s, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hlsl_string_and_constant_table_setters() {
    Diff::new(entry!(
        0x00e9_5cf0,
        hlsl::hlsl_pixel_shader_set_entry_point(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_hlsl_string(e, case, 0x30))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5d60,
        hlsl::hlsl_pixel_shader_set_shader_target(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_hlsl_string(e, case, 0x34))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5e20,
        hlsl::hlsl_vertex_shader_set_entry_point(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_hlsl_string(e, case, 0x3c))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5e80,
        hlsl::hlsl_vertex_shader_set_shader_target(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_hlsl_string(e, case, 0x40))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5dc0,
        hlsl::hlsl_pixel_shader_set_constant_table(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_constant_table(e, case, 0x38))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5ef0,
        hlsl::hlsl_vertex_shader_set_constant_table(Ptr<_>, u32)
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_constant_table(e, case, 0x44))
    .run()
    .assert_same();
}

#[test]
fn recreate_vertex_and_pixel_shader() {
    Diff::new(entry!(
        0x00e9_5ba0,
        hlsl::recreate_vertex_shader(Ptr<_>, Ptr) -> bool
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_recreate(e, case, true))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5c40,
        hlsl::recreate_pixel_shader(Ptr<_>, Ptr) -> bool
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setup_recreate(e, case, false))
    .run()
    .assert_same();
}

#[test]
fn load_shader_code_from_file_and_buffer() {
    Diff::new(entry!(
        0x00e9_62a0,
        hlsl::load_shader_code_from_file(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        set(e, creator + 4, 0x0010);
        let factory = e.mem.alloc(0x1c);
        set(e, FACTORY_INSTANCE, factory);
        let dir = alloc_cstr(e, b"shaders");
        let node = e.mem.alloc(0xc);
        set(e, node + 8, dir);
        set(e, factory + 8, node);
        set(e, factory + 0xc, node);
        set(e, factory + 0x10, 1);

        let file = match mode {
            0 => 0,
            1 => alloc_cstr(e, b""),
            _ => alloc_cstr(e, b"fx.hlsl"),
        };
        set(e, FILE_ACCESS_CELL, FILE_ACCESS_FN);
        e.register_double(FILE_ACCESS_FN, move |e, a| {
            let p = e.mem.cstr(a[0]);
            ret(u32::from(mode >= 3 && p == b"shaders\\fx.hlsl"))
        });

        let shader_buf = make_d3dx_buf(e, b"BYTECODE");
        let err_with_text = make_d3dx_buf(e, b"syntax error");
        let err_null_text = make_com_obj(e);
        set(e, err_null_text + 4, 0);
        set(e, err_null_text + 8, 0);
        e.register_double(IMPORT_COMPILE_FROM_FILE, move |e, a| {
            log_word(e, a[5]);
            match mode {
                3 => {
                    set(e, a[6], shader_buf);
                    set(e, a[7], err_with_text);
                    ret(0)
                }
                4 => {
                    set(e, a[6], 0);
                    set(e, a[7], err_with_text);
                    ret(0x8000_4005u32)
                }
                5 => {
                    set(e, a[6], shader_buf);
                    set(e, a[7], err_null_text);
                    ret(0x8000_4005u32)
                }
                _ => {
                    set(e, a[6], 0);
                    set(e, a[7], 0);
                    ret(0x8000_4005u32)
                }
            }
        });

        let ep = alloc_cstr(e, b"main");
        let target = alloc_cstr(e, b"vs_3_0");
        let code_out = e.mem.alloc(4);
        let size_out = e.mem.alloc(4);
        let table_out = e.mem.alloc(4);
        vec![creator, file, ep, target, code_out, size_out, table_out, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_64a0,
        hlsl::load_shader_code_from_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        set(e, creator + 4, 0x0020);
        let shader_buf = make_d3dx_buf(e, b"BUF_CODE");
        let err_buf = make_d3dx_buf(e, b"asm fail");
        e.register_double(D3DX_COMPILE_SHADER, move |e, a| {
            log_word(e, a[6]);
            match mode {
                2 => {
                    set(e, a[7], shader_buf);
                    set(e, a[8], 0);
                    ret(0)
                }
                3 => {
                    set(e, a[7], shader_buf);
                    set(e, a[8], err_buf);
                    ret(0x8000_4005u32)
                }
                _ => {
                    set(e, a[7], 0);
                    set(e, a[8], 0);
                    ret(0x8000_4005u32)
                }
            }
        });
        let src = if mode == 0 {
            0
        } else {
            alloc_cstr(e, b"float4 main():POSITION{return 0;}")
        };
        let src_len = if mode == 1 { 0 } else { 33 };
        let ep = alloc_cstr(e, b"main");
        let target = alloc_cstr(e, b"ps_3_0");
        let code_out = e.mem.alloc(4);
        let size_out = e.mem.alloc(4);
        let table_out = e.mem.alloc(4);
        vec![
            creator, src, src_len, ep, target, code_out, size_out, table_out, 1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn create_vertex_and_pixel_shader_from_d3dx_buffer() {
    Diff::new(entry!(
        0x00e9_5f20,
        hlsl::create_vertex_shader_from_d3dx_buffer(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let buf = make_d3dx_buf(e, b"VS_BIN");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(D3DX_GET_SHADER_CONSTANT_TABLE, move |e, a| {
            if mode == 1 {
                ret(0x8000_4005u32)
            } else {
                set(e, a[1], table_obj);
                ret(0)
            }
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_VERTEX_SHADER, |_, _| ret(0x8000_4005));
        }
        let name = alloc_cstr(e, b"vs_buf");
        let ep = if mode == 3 {
            alloc_cstr(e, b"vs_main")
        } else {
            0
        };
        let target = if mode == 3 {
            alloc_cstr(e, b"vs_3_0")
        } else {
            0
        };
        vec![creator, buf, 7, name, ep, target, 0x11, 0x22, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6100,
        hlsl::create_pixel_shader_from_d3dx_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let buf = make_d3dx_buf(e, b"PS_BIN");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(D3DX_GET_SHADER_CONSTANT_TABLE, move |e, a| {
            if mode == 1 {
                ret(0x8000_4005u32)
            } else {
                set(e, a[1], table_obj);
                ret(0)
            }
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_PIXEL_SHADER, |_, _| ret(0x8000_4005));
        }
        let name = alloc_cstr(e, b"ps_buf");
        let ep = if mode == 3 {
            alloc_cstr(e, b"ps_main")
        } else {
            0
        };
        let target = if mode == 3 {
            alloc_cstr(e, b"ps_3_0")
        } else {
            0
        };
        vec![creator, buf, 7, name, ep, target, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn create_vertex_and_pixel_shader_from_file_and_buffer() {
    Diff::new(entry!(
        0x00e9_6610,
        hlsl::create_vertex_shader_from_file(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let shader_buf = make_d3dx_buf(e, b"VS_FILE");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(FILE_ACCESS_FN, move |_, _| ret(u32::from(mode >= 2)));
        e.register_double(IMPORT_COMPILE_FROM_FILE, move |e, a| {
            set(e, a[6], shader_buf);
            set(e, a[7], 0);
            set(e, a[8], table_obj);
            ret(0)
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_VERTEX_SHADER, |_, _| ret(0x8000_4005));
        }
        let file = alloc_cstr(e, b"a.hlsl");
        let name = alloc_cstr(e, b"vs_f");
        let ep = if mode == 4 { alloc_cstr(e, b"ep") } else { 0 };
        let target = if mode == 4 {
            alloc_cstr(e, b"vs_3_0")
        } else {
            0
        };
        vec![creator, file, name, ep, target, 0x10, 0x20, 0, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_67d0,
        hlsl::create_vertex_shader_from_buffer(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let shader_buf = make_d3dx_buf(e, b"VS_MEM");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(D3DX_COMPILE_SHADER, move |e, a| {
            if mode == 1 {
                set(e, a[7], 0);
                set(e, a[8], 0);
                ret(0x8000_4005u32)
            } else {
                set(e, a[7], shader_buf);
                set(e, a[8], 0);
                set(e, a[9], table_obj);
                ret(0)
            }
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_VERTEX_SHADER, |_, _| ret(0x8000_4005));
        }
        let src = alloc_cstr(e, b"vs_src");
        let name = alloc_cstr(e, b"vs_b");
        let ep = if mode == 4 { alloc_cstr(e, b"ep") } else { 0 };
        let target = if mode == 4 {
            alloc_cstr(e, b"vs_3_0")
        } else {
            0
        };
        vec![creator, src, 6, name, ep, target, 0x10, 0x20, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6990,
        hlsl::create_pixel_shader_from_file(Ptr<_>, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let shader_buf = make_d3dx_buf(e, b"PS_FILE");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(FILE_ACCESS_FN, move |_, _| ret(u32::from(mode >= 2)));
        e.register_double(IMPORT_COMPILE_FROM_FILE, move |e, a| {
            set(e, a[6], shader_buf);
            set(e, a[7], 0);
            set(e, a[8], table_obj);
            ret(0)
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_PIXEL_SHADER, |_, _| ret(0x8000_4005));
        }
        let file = alloc_cstr(e, b"p.hlsl");
        let name = alloc_cstr(e, b"ps_f");
        let ep = if mode == 4 { alloc_cstr(e, b"ep") } else { 0 };
        let target = if mode == 4 {
            alloc_cstr(e, b"ps_3_0")
        } else {
            0
        };
        vec![creator, file, name, ep, target, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6b10,
        hlsl::create_pixel_shader_from_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .hlsl_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_hlsl_world(e);
        let mode = case.word(0);
        let creator = e.mem.alloc(8);
        let shader_buf = make_d3dx_buf(e, b"PS_MEM");
        let table_obj = make_com_obj(e);
        if mode == 0 {
            e.register(0x00ff_e100, |_, _| ret(0));
        }
        e.register_double(D3DX_COMPILE_SHADER, move |e, a| {
            if mode == 1 {
                set(e, a[7], 0);
                set(e, a[8], 0);
                ret(0x8000_4005u32)
            } else {
                set(e, a[7], shader_buf);
                set(e, a[8], 0);
                set(e, a[9], table_obj);
                ret(0)
            }
        });
        if mode == 2 {
            e.register(DEVICE_CREATE_PIXEL_SHADER, |_, _| ret(0x8000_4005));
        }
        let src = alloc_cstr(e, b"ps_src");
        let name = alloc_cstr(e, b"ps_b");
        let ep = if mode == 4 { alloc_cstr(e, b"ep") } else { 0 };
        let target = if mode == 4 {
            alloc_cstr(e, b"ps_3_0")
        } else {
            0
        };
        vec![creator, src, 6, name, ep, target, 1]
    })
    .run()
    .assert_same();
}
