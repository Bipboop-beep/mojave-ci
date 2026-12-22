use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::havok::decal_caster as decal;

fn cache_world(e: &mut Engine, n: u32) -> u32 {
    for page in [0x0101_e000, 0x0103_2000, 0x011c_c000] {
        e.map(page, 4096);
    }
    e.mem.set_f32(0x0101_e340, 1.5);
    e.mem.set_f32(0x0103_2adc, 5.25);
    let block = e.mem.alloc(944);
    if n == 1 || n == 3 {
        e.mem.set_u32(0x011c_c1fc, block);
    }
    if n == 2 || n == 3 {
        let large = e.mem.alloc(944);
        e.mem.set_u32(0x011c_c200, large);
    }
    e.register_double(0x0055_3300, move |_, _| Ret {
        eax: if n == 4 { 0 } else { block },
        ..Ret::default()
    });
    e.register(0x005d_be10, |e, _| {
        e.mem.set_f32(0x0101_e340, 1.75);
        Ret {
            eax: 0x1234,
            ..Ret::default()
        }
    });
    for addr in [
        0x0062_0ff0,
        0x0063_3c90,
        0x0062_2d60,
        0x0045_cec0,
        0x0062_11b0,
        0x0087_e9b0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    block
}

#[test]
fn cached_caster() {
    Diff::new(entry!(0x0062_2a70,decal::cached_caster(f32,u8)->u32))
        .goes_by_address(&[
            0x0062_2ba0,
            0x0062_2bb0,
            0x0055_3300,
            0x005d_be10,
            0x0062_2c80,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 0x3fc00000, 0x3fc00001, 0x7f801234]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_caster() {
    Diff::new(entry!(0x0062_2c80,decal::construct_caster(Ptr,f32,u32)->Ptr))
        .goes_by_address(&[0x0062_0ff0, 0x0063_3c90, 0x0062_2d60])
        .inputs(&[Input::Of(&[0, 0x3fc00000, 0x7f801234])])
        .setup(|e, c| vec![cache_world(e, 0), c.word(0), 0x4455])
        .run()
        .assert_same();
}

#[test]
fn clear_cached_casters() {
    Diff::new(entry!(0x0062_2bc0, decal::clear_cached_casters()))
        .goes_by_address(&[0x0062_2c50])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_caster() {
    Diff::new(entry!(0x0062_2c50,decal::delete_caster(Ptr,u32)->Ptr))
        .goes_by_address(&[0x0062_2d00, 0x0087_e9b0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![cache_world(e, 0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn destroy_caster() {
    Diff::new(entry!(0x0062_2d00, decal::destroy_caster(Ptr)))
        .goes_by_address(&[0x0045_cec0, 0x0062_11b0])
        .max_cases(1)
        .setup(|e, _| vec![cache_world(e, 0)])
        .run()
        .assert_same();
}

fn radius_word(e: &mut Engine, addr: u32, bits: u32) -> Vec<u32> {
    e.map(addr & !4095, 4096);
    e.mem.set_u32(addr, bits);
    vec![]
}
#[test]
fn small_radius() {
    Diff::new(entry!(0x0062_2ba0,decal::small_radius()->f64))
        .inputs(&[Input::Of(&[0, 1, 0x80000000, 0x7f801234, 0xff800000])])
        .setup(|e, c| radius_word(e, 0x0101_e340, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn large_radius() {
    Diff::new(entry!(0x0062_2bb0,decal::large_radius()->f64))
        .inputs(&[Input::Of(&[0, 1, 0x80000000, 0x7f801234, 0xff800000])])
        .setup(|e, c| radius_word(e, 0x0103_2adc, c.word(0)))
        .run()
        .assert_same();
}

fn hit_data(e: &mut Engine, n: u32) -> Vec<u32> {
    let caster = e.mem.alloc(32);
    let records = e.mem.alloc(336);
    let property = e.mem.alloc(12);
    e.mem.set_u32(caster + 16, records);
    e.mem.set_u32(property + 8, 0x9123);
    if n != 0 {
        e.mem.set_u32(records + 112 * n + 72, property);
    }
    e.register(0x004b_59d0, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(0x004b_5a50, move |_, a| Ret {
        eax: if n == 1 { 0 } else { a[0] },
        ..Ret::default()
    });
    vec![caster, n]
}
#[test]
fn hit_object() {
    Diff::new(entry!(0x0062_3290,decal::hit_object(Ptr,u32)->u32))
        .family(&engine_typed::havok::HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::magic::MAGIC)
        .goes_by_address(&[0x004b_59d0, 0x004b_5a50])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| hit_data(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn hit_record() {
    Diff::new(entry!(0x0062_32f0,decal::hit_record(Ptr,u32)->u32))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, c| {
            let caster = e.mem.alloc(32);
            e.mem.set_u32(caster + 16, 0x2000);
            vec![caster, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn copy_hit_vectors() {
    Diff::new(entry!(
        0x0062_3370,
        decal::copy_hit_vectors(Ptr, u32, u32, u32)
    ))
    .family(&engine_typed::havok::HAVOK)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::magic::MAGIC)
    .goes_by_address(&[0x0045_8620])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mut args = hit_data(e, c.word(0));
        let base = e.mem.u32(args[0] + 16) + 112 * args[1];
        for i in 0..8 {
            e.mem.set_u32(base + 4 * i, i + 1);
        }
        e.register(0x0045_8620, |e, a| {
            for off in [0, 4, 8] {
                let value = e.mem.u32(a[1] + off);
                e.mem.set_u32(a[0] + off, value);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        args.extend([e.mem.alloc(12), e.mem.alloc(12)]);
        args
    })
    .run()
    .assert_same();
}
#[test]
fn choose_layers() {
    Diff::new(entry!(0x0062_33c0, decal::choose_layers(Ptr, u32)))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, c| {
            e.map(0x0126_7000, 8192);
            vec![0, c.word(0)]
        })
        .goes_by_address(&[0x00ec_7810])
        .run()
        .assert_same();
}
