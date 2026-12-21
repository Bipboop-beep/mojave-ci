use super::configure::Configure;
use super::post_process::vobject;
const VIEWER_STRING: u32 = 0x00a7_d330;

const VIEWER_STRING_FLAG: u32 = 0x00a7_d370;

const STRINGS_SET_SIZE: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{beam, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

fn loader_rig(e: &mut Engine) {
    rig(e);
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MAKE_PATH, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register(FORMAT_00406D00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    fn compile(e: &mut Engine, a: &[u32], pixel: bool) -> Ret {
        let shader = object(e, 0);
        let file = e.mem.u32(a[1]);
        e.mem.set_u32(shader + 8, file);
        let output = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, output);
        e.mem.set_u32(shader + 0x10, a[3]);
        e.mem.set_u32(shader + 0x14, u32::from(pixel));
        for index in 0..8 {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(shader + 0x18 + 4 * index, word);
        }
        shader.into_ret()
    }
    e.register(COMPILE_VERTEX_SHADER, |e, a| compile(e, a, false));
    e.register(COMPILE_PIXEL_SHADER, |e, a| compile(e, a, true));
}

pub(super) fn pass_rig(e: &mut Engine) {
    loader_rig(e);
    e.register(NEW_PASS_00E804D0, |e, a| {
        let pass = e.mem.alloc(0x70);
        e.mem.set_u32(pass + 0x64, 1);
        e.mem.set_u32(a[0], pass);
        Ret::default()
    });
    e.register(CREATE_NEW_STAGE, |e, a| {
        let stage = e.mem.alloc(0x70);
        e.mem.set_u32(stage + 0x60, 1);
        e.mem.set_u32(a[0], stage);
        Ret::default()
    });
    e.register(SETUP_DEFAULT_STAGE, |_, _| Ret::default());
    e.register(SET_FILTER_MODE, |_, _| Ret::default());
    e.register(PASS_SET_STAGE, |e, a| {
        let stages = e.mem.u32(a[0] + 0x14) + 1;
        e.mem.set_u32(a[0] + 0x14, stages);
        let held = e.mem.u32(a[2] + 0x60) + 1;
        e.mem.set_u32(a[2] + 0x60, held);
        Ret::default()
    });
    e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
        e.mem.alloc(0x10).into_ret()
    });
    e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
}

const GLOBAL_POINTER_01201FC4: u32 = 0x0120_1fc4;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const STAGE_CALL_00E890C0: u32 = 0x00e8_90c0;

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const PROPERTY_CONSTRUCT_00BC3BB0: u32 = 0x00bc_3bb0;

const PROPERTY_COPY_00BC3DB0: u32 = 0x00bc_3db0;

const PP_LIGHTING_VIEWER_STRINGS: u32 = 0x00b6_90d0;

const VIEWER_STRING_POINTER_00A7D5A0: u32 = 0x00a7_d5a0;

const RTTI_01201FB8: u32 = 0x0120_1fb8;

const PP_LIGHTING_SETUP_GEOMETRY: u32 = 0x00b6_7a40;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const USE_PROPERTY_00654640: u32 = 0x0065_4640;

const RENDERER_CALL_00E814B0: u32 = 0x00e8_14b0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bc_4830, beam::construct(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(MEMSET, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xc0);
            e.mem.write(this, &[0xcc; 0xc0]);
            let old = object(e, 1);
            e.mem.set_u32(this + 0x28, old);
            let declaration = object(e, 0);
            args![this, declaration].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_global() {
    Diff::new(entry!(0x00bc_4610, beam::clear_global()))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            let held = object(e, 1);
            e.set_global(GLOBAL_POINTER_01201FC4, held);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn compile() {
    Diff::new(entry!(0x00bc_4680, beam::compile(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0e55_0000u32.into_ret());
            let this = e.mem.alloc(0xc0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bc_49a0, beam::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            noop(e, &[BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0xc0);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0xb4, pass);
            let vertex = object(e, 1);
            e.mem.set_u32(this + 0xb8, vertex);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00bc_4ea0, beam::setup(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            noop(e, &[STAGE_CALL_00E890C0]);
            let this = e.mem.alloc(0xc0);
            let shaders = [object(e, 1), object(e, 1)];
            e.mem.set_u32(this + 0xb8, shaders[0]);
            e.mem.set_u32(this + 0xbc, shaders[1]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4ea0, beam::setup(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            noop(e, &[STAGE_CALL_00E890C0]);
            let this = e.mem.alloc(0xc0);
            let shaders = [object(e, 1), object(e, 1)];
            e.mem.set_u32(this + 0xb8, shaders[0]);
            e.mem.set_u32(this + 0xbc, shaders[1]);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(this + 0xb4, pass);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(pass + 0x18, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_pass() {
    Diff::new(entry!(0x00bc_4c00, beam::create_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0xc0);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x18, 1);
            e.mem.set_u32(this + 0xb4, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bc_4ed0, beam::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_SLOTS: u32 = 0x0e30_0000;
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[MAP_SLOTS + 8]);
            let this = e.mem.alloc(0xc0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_property() {
    Diff::new(entry!(0x00bc_4340, beam::create_property() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(PROPERTY_CONSTRUCT_00BC3BB0, |_, a| (a[0] + 1).into_ret());
            e.register(PROPERTY_COPY_00BC3DB0, |e, _| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), 0x28);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4340, beam::create_property() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(PROPERTY_CONSTRUCT_00BC3BB0, |_, a| (a[0] + 1).into_ret());
            e.register(PROPERTY_COPY_00BC3DB0, |e, _| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), 0x28);
                Ret::default()
            });
            e.register(NI_ALLOCATE, |_, _| 0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(0x00bc_43b0, beam::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(PROPERTY_CONSTRUCT_00BC3BB0, |_, a| (a[0] + 1).into_ret());
            e.register(PROPERTY_COPY_00BC3DB0, |e, _| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), 0x28);
                Ret::default()
            });
            args![0x500u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_43b0, beam::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(PROPERTY_CONSTRUCT_00BC3BB0, |_, a| (a[0] + 1).into_ret());
            e.register(PROPERTY_COPY_00BC3DB0, |e, _| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), 0x28);
                Ret::default()
            });
            e.register(NI_ALLOCATE, |_, _| 0u32.into_ret());
            args![0x500u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00bc_4460, beam::viewer_strings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.set_global(RTTI_01201FB8, 0xfb8u32);
            e.register(PP_LIGHTING_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING, |_, _| 0x1111_1100u32.into_ret());
            e.register(VIEWER_STRING_POINTER_00A7D5A0, |_, _| {
                0x2222_2200u32.into_ret()
            });
            e.register(VIEWER_STRING_FLAG, |_, a| (a[0] << 8).into_ret());
            e.register(STRINGS_SET_SIZE, |_, _| Ret::default());
            e.register(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x20 + 4 * a[1], word);
                Ret::default()
            });
            let strings = e.mem.alloc(0x40);
            e.mem.set_u16(strings + 8, 8);
            let this = e.mem.alloc(0x180);
            e.mem.set_u32(this + 0x17c, 0x17c);
            e.mem.set_u32(this + 0x24, 0x280);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(0x00bc_45d0, beam::setup_geometry(Ptr, u32) -> bool))
        .with(check)
        .goes_by_address(&[USE_PROPERTY_00654640])
        .setup(|e, _| {
            rig(e);
            e.register(PP_LIGHTING_SETUP_GEOMETRY, |_, _| 1u32.into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            e.register(USE_PROPERTY_00654640, |_, _| Ret::default());
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_45d0, beam::setup_geometry(Ptr, u32) -> bool))
        .with(check)
        .goes_by_address(&[USE_PROPERTY_00654640])
        .setup(|e, _| {
            rig(e);
            e.register(USE_PROPERTY_00654640, |_, _| Ret::default());
            e.register(GET_PROPERTY, |_, _| 0x99u32.into_ret());
            e.register(PP_LIGHTING_SETUP_GEOMETRY, |_, _| 0u32.into_ret());
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00bc_4640, beam::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = vobject(e, 0x200, &[]);
            let first = vobject(e, 8, &[]);
            let second = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0xb8, first);
            e.mem.set_u32(this + 0xbc, second);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4640, beam::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = vobject(e, 0x200, &[]);
            let first = vobject(e, 8, &[]);
            let second = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0xb8, first);
            e.mem.set_u32(this + 0xbc, second);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind_fog_passes() {
    Diff::new(entry!(0x00bc_52f0, beam::bind_fog_passes(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = vobject(e, 0x200, &[]);
            for index in 0..3 {
                e.mem.set_u32(this + 0x6c + 4 * index, 0x6c + index);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

const DECLARATION_CREATE: u32 = 0x00e7_6700;

const RENDERER_GLOBAL: u32 = 0x011f_9508;

const RENDERER: u32 = 0x0f50_0000;

const DECLARATION_0: u32 = 0x0f60_0000;

const SHADER_OBJECT: u32 = 0x0f70_0000;

const CONTEXT_SEEN: u32 = 0x0f80_0000;

const DECLARATION_VTABLE: u32 = 0x0f10_0000;

const SHADER_VTABLE: u32 = 0x0f20_0000;

const DECLARATION_SLOTS: u32 = 0x0f30_0000;

const SHADER_SLOTS: u32 = 0x0f40_0000;

const SLOTS: u32 = 0x100;
pub(super) fn creator(e: &mut Engine, constructor: u32, direct: &[u32]) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(RENDERER_GLOBAL, RENDERER);
    e.map(DECLARATION_0, 0x1000);
    e.map(SHADER_OBJECT, 0x1000);
    e.map(CONTEXT_SEEN, 4);
    let declaration_slots: Vec<u32> = (0..SLOTS).map(|i| DECLARATION_SLOTS + 4 * i).collect();
    let shader_slots: Vec<u32> = (0..SLOTS).map(|i| SHADER_SLOTS + 4 * i).collect();
    e.put_vtable(DECLARATION_VTABLE, &declaration_slots);
    e.put_vtable(SHADER_VTABLE, &shader_slots);
    for target in declaration_slots.iter().chain(&shader_slots).chain(direct) {
        e.register(*target, |_, _| Ret::default());
    }
    let mut made = 0u32;
    e.register_double(DECLARATION_CREATE, move |e, _| {
        let declaration = DECLARATION_0 + 0x100 * made;
        made += 1;
        e.mem.set_u32(declaration, DECLARATION_VTABLE);
        declaration.into_ret()
    });
    e.register(NI_ALLOCATE, |_, _| SHADER_OBJECT.into_ret());
    e.register(constructor, |e, a| {
        e.mem.set_u32(a[0], SHADER_VTABLE);
        let tls = e.tls();
        let context = e.mem.u32(tls + 0x2b4);
        e.mem.set_u32(CONTEXT_SEEN, context);
        a[0].into_ret()
    });
    let tls = e.tls();
    e.mem.set_u32(tls + 0x2b4, 0x99);
}
#[test]
fn load_fog_vertex() {
    Diff::new(entry!(0x00bc_5070, beam::load_fog_vertex(Ptr)))
        .with(check)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, c| {
            loader_rig(e);
            e.map(0x011a_d000, 0x1000);
            e.mem.set_u8(0x011a_d80e, c.word(0) as u8);
            vec![e.mem.alloc(0x90)]
        })
        .run()
        .assert_same();
}
#[test]
fn load_fog_pixel() {
    Diff::new(entry!(0x00bc_51a0, beam::load_fog_pixel(Ptr)))
        .with(check)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, c| {
            loader_rig(e);
            e.map(0x011a_d000, 0x1000);
            e.mem.set_u8(0x011a_d80e, c.word(0) as u8);
            vec![e.mem.alloc(0x90)]
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00bc_4af0,beam::create()->Ptr))
        .with(check)
        .setup(|e, _| {
            super::beam::creator(e, 0x00bc_4830, &[]);
            vec![]
        })
        .run()
        .assert_same();
}
