//! Differential tests for `NiScreenElementsData` (`gamebryo-031`, 12 functions).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{screen_elements_data, NIMAIN};

const DATA_RTTI: u32 = 0x011f_5b50;
const DATA_SIZE: u32 = 0x70;
const NORMAL_DEFAULT: u32 = 0x011a_9484;
const HALF_DOUBLE: u32 = 0x0101_1588;

const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const GEOM_DATA_CONSTRUCT: u32 = 0x00a6_68f0;
const TEXTURE_SET: u32 = 0x00a6_6960;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const COMPUTE_BOUND: u32 = 0x00a7_ee30;
const TRI_BASED_DESTRUCT: u32 = 0x00a8_a990;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;

const FAKE_RTTI: u32 = 0x0357_0ff0;
const FAKE_READ: u32 = 0x0357_1000;
const FAKE_WRITE: u32 = 0x0357_1004;
const FAKE_SAVE_LINK: u32 = 0x0357_1008;
const STREAM_BUF: u32 = 0x0357_8000;

fn setup_sed_world(e: &mut Engine, alloc_ok: bool) {
    object_world(e);
    all_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x011a_9000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x0109_e000, 0x1000);
    e.map(STREAM_BUF, 0x1000);
    e.mem.set_cstr(0x5151_0360, b"NiScreenElementsData");
    e.mem.set_u32(DATA_RTTI, 0x5151_0360);
    e.mem.set_cstr(0x0109_ebc8, b"m_akPolygon");
    e.mem.set_cstr(0x0109_ebb8, b"m_ausPIndexer");
    for (i, addr) in [
        0x0109_eba4u32,
        0x0109_eb98,
        0x0109_eb88,
        0x0109_eb74,
        0x0109_eb68,
        0x0109_eb54,
        0x0109_eb48,
    ]
    .iter()
    .enumerate()
    {
        let label = format!("c{i}");
        e.mem.set_cstr(*addr, label.as_bytes());
    }
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f32(NORMAL_DEFAULT, 1.0);
    e.mem.set_f32(NORMAL_DEFAULT + 4, -2.0);
    e.mem.set_u32(NORMAL_DEFAULT + 8, 0x7f80_0001);
    e.register(GEOM_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
    e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
    e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
    e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
    e.register(CONSTRUCT_ARRAY, |_, _| Ret::default());
    e.register_double(NI_NEW, move |e, a| {
        if alloc_ok {
            e.mem.alloc(a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(MEMORY_FREE, |_, _| Ret::default());
    e.register(COMPUTE_BOUND, |_, _| Ret::default());
    e.register(MARK_AS_CHANGED, |_, _| Ret::default());
    e.register(TEXTURE_SET, |e, a| e.mem.u32(a[0] + 0x2c).into_ret());
    e.register(MEMCPY, |e, a| {
        if a[2] != 0 {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
        }
        a[0].into_ret()
    });
    e.register(MEMSET, |e, a| {
        let byte = a[1].to_le_bytes()[0];
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, byte);
        }
        a[0].into_ret()
    });
    e.register(FAKE_READ, |e, a| {
        let pos = e.mem.u32(a[0] + 4);
        let bytes = e.mem.bytes(STREAM_BUF + pos, a[2]);
        e.mem.write(a[1], &bytes);
        a[2].into_ret()
    });
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

fn make_populated_data(e: &mut Engine, with_attrs: bool) -> u32 {
    let this = e.mem.alloc(DATA_SIZE);
    let polys = e.mem.alloc(16);
    let indexer = e.mem.alloc(4);
    e.mem.set_u16(indexer, 0);
    e.mem.set_u16(indexer + 2, 0xffff);
    e.mem.set_u16(polys, 4);
    e.mem.set_u16(polys + 2, 0);
    e.mem.set_u16(polys + 4, 2);
    e.mem.set_u16(polys + 6, 0);
    e.mem.set_u32(this + 0x58, polys);
    e.mem.set_u32(this + 0x5c, indexer);
    e.mem.set_u16(this + 0x60, 2);
    e.mem.set_u16(this + 0x62, 2);
    e.mem.set_u16(this + 0x64, 1);
    e.mem.set_u16(this + 0x08, 4);
    e.mem.set_u16(this + 0x66, 4);
    e.mem.set_u16(this + 0x68, 2);
    e.mem.set_u16(this + 0x40, 2);
    e.mem.set_u32(this + 0x44, 6);
    e.mem.set_u16(this + 0x6a, 6);
    e.mem.set_u16(this + 0x6c, 3);
    let verts = e.mem.alloc(4 * 0x0c);
    e.mem.set_u32(this + 0x20, verts);
    let list = e.mem.alloc(6 * 2);
    e.mem.set_u32(this + 0x48, list);
    if with_attrs {
        let norms = e.mem.alloc(4 * 0x0c);
        let cols = e.mem.alloc(4 * 0x10);
        let uvs = e.mem.alloc(4 * 8);
        e.mem.set_u32(this + 0x24, norms);
        e.mem.set_u32(this + 0x28, cols);
        e.mem.set_u32(this + 0x2c, uvs);
        e.mem.set_u16(this + 0x0c, 1);
    }
    this
}

#[test]
fn screen_elements_data_lifecycle_and_io() {
    Diff::new(entry!(0x00a8_7a90, screen_elements_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_7900, screen_elements_data::update_bound(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[COMPUTE_BOUND])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, c| {
            setup_sed_world(e, true);
            let this = make_populated_data(e, false);
            e.mem
                .set_u16(this + 8, u16::try_from(c.word(0)).unwrap_or(0));
            e.mem.set_u8(this + 0x6e, 1);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_7920,
        screen_elements_data::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, GEOM_DATA_CONSTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sed_world(e, c.word(0) != 0);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_7aa0,
        screen_elements_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE, TRI_BASED_DESTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, false);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_81e0,
        screen_elements_data::construct(Ptr, u8, u8, u16, i32, i32, i32, i32, i32, i32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, MEMSET, GEOM_DATA_CONSTRUCT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = e.mem.alloc(DATA_SIZE);
        match c.word(0) {
            0 => vec![this, 1, 1, 3, 4, 2, 5, 6, 7, 8],
            1 => vec![this, 0, 0, 0, 0, 0xffff_ffff, 0, 0, 0, 0xffff_fffb],
            _ => vec![this, 1, 1, 0, 1, 1, 0x1_0000, 1, 1, 1],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_7980,
        screen_elements_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_UNEQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .family(&engine_typed::cell_refs::CELL_REFS)
    .setup(|e, c| {
        setup_sed_world(e, true);
        let rtti = make_rtti(e, b"NiScreenElementsData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = make_populated_data(e, false);
        let b = make_populated_data(e, false);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        match c.word(0) {
            0 => {}
            1 => e.mem.set_u16(b + 0x62, 9),
            2 => {
                let p = e.mem.u32(b + 0x58);
                e.mem.set_u16(p, 5);
            }
            _ => {
                let idx = e.mem.u32(b + 0x5c);
                e.mem.set_u16(idx, 1);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_8410,
        screen_elements_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, GEOM_DATA_LOAD, CONSTRUCT_ARRAY])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_sed_world(e, true);
        let this = e.mem.alloc(DATA_SIZE);
        // Base NiTriShapeData::LoadBinary reads: u16 triangles (0), u32 list_len (0),
        // u8 has_list (0), u16 shared_normals (0) = 9 bytes; then max_polygons = 2 at +9.
        e.mem.set_u16(STREAM_BUF + 9, 2);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_8590,
        screen_elements_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GEOM_DATA_SAVE])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, false);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_86f0,
        screen_elements_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, false);
        let strings = make_viewer_strings(e, if c.word(0) != 0 { 0 } else { 20 }, 20);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn screen_elements_data_insert_rectangle_and_textures() {
    Diff::new(entry!(
        0x00a8_7ae0,
        screen_elements_data::insert(Ptr, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMCPY, MEMSET, MARK_AS_CHANGED])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, c.word(1) != 0);
        match c.word(0) {
            0 => vec![this, 2, 0, 0],
            1 => vec![this, 4, 2, 0],
            2 => {
                e.mem.set_u16(this + 0x64, 2);
                vec![this, 5, 0, 0]
            }
            3 => {
                let idx = e.mem.alloc(12);
                for (i, v) in [0u16, 1, 2, 0, 2, 3].iter().enumerate() {
                    e.mem.set_u16(idx + 2 * u32::try_from(i).unwrap_or(0), *v);
                }
                vec![this, 4, 2, idx]
            }
            _ => vec![this, 3, 0, 0],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_8020,
        screen_elements_data::set_rectangle(Ptr, i32, f32, f32, f32, f32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MARK_AS_CHANGED])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0xffff_ffff, 0, 1, 5]), Input::Flag])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, false);
        let x = if c.word(1) != 0 {
            0x7f80_0001u32
        } else {
            0.125f32.to_bits()
        };
        vec![
            this,
            c.word(0),
            x,
            (-0.33333334f32).to_bits(),
            0.6666667f32.to_bits(),
            0.7777778f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_8130,
        screen_elements_data::set_textures(Ptr, i32, u32, f32, f32, f32, f32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_SET, MARK_AS_CHANGED])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        setup_sed_world(e, true);
        let this = make_populated_data(e, c.word(2) != 0);
        let handle = match c.word(0) {
            0 => 0u32,
            1 => 1,
            _ => 0xffff_ffff,
        };
        vec![
            this,
            handle,
            c.word(1),
            0.1f32.to_bits(),
            0.2f32.to_bits(),
            0.9f32.to_bits(),
            0x7f80_0001u32,
        ]
    })
    .run()
    .assert_same();
}
