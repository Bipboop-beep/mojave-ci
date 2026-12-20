//! Texture loading, exchange and mesh streams.
use super::{obj, ret, set, sky_property::stand_ins, vtable, Common, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::texture_set;

#[test]
fn replace_or_keep_texture() {
    Diff::new(entry!(
        0x00ba_87f0,
        texture_set::resolve_texture(Ptr, u32, Ptr)
    ))
    .with_shader_doubles()
    .inputs(&[
        Input::Of(&[0, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        stand_ins(e);
        let vt = vtable(e, &[]);
        let source = obj(e, 0x38, vt);
        let result = e.mem.alloc(4);
        let old = obj(e, 8, vt);
        let new = obj(e, 8, vt);
        set(e, old + 4, 1);
        set(e, new + 4, 2);
        set(e, result, [0, old, new][c.word(1) as usize]);
        let name = if c.word(2) == 0 { 0 } else { 0x1000 };
        let loaded = if c.word(2) == 2 { new } else { 0 };
        e.register_double(VT_FN + 0x8c, move |_, _| ret(name));
        e.register_double(0x00b5_5840, move |e, a| {
            set(e, a[2], loaded);
            ret(0)
        });
        vec![source, c.word(0), result]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_names() {
    Diff::new(entry!(0x00ba_88d0, texture_set::load(Ptr, Ptr)))
        .with_stream_names()
        .goes_by_address(&[0x00a6_4ce0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8970, texture_set::save(Ptr, u32)))
        .with_stream_names()
        .goes_by_address(&[0x00a6_4160])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ba_89e0,
        texture_set::set_filename(Ptr, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x0040_37f0])
    .inputs(&[Input::Of(&[0, 5, u32::MAX]), Input::Flag])
    .setup(|e, c| {
        stand_ins(e);
        vec![e.mem.alloc(0x38), c.word(0), c.word(1) * 0x8172]
    })
    .run()
    .assert_same();
}

trait Fixtures {
    fn with_stream_names(self) -> Diff;
}
impl Fixtures for Diff {
    fn with_stream_names(self) -> Diff {
        self.common()
            .goes_by_address(&[0x00a5_d610, 0x00a8_9af0, 0x0040_37f0, 0x00aa_10f0])
            .inputs(&[Input::Of(&[u32::MAX, 0, 1, 6])])
            .setup(|e, c| {
                stand_ins(e);
                e.register(0x00a5_d610, |_, _| ret(0));
                e.register(0x00a8_9af0, |_, _| ret(0));
                let stream = e.mem.alloc(0x254);
                let file = e.mem.alloc(16);
                set(e, stream + 0x24c, file);
                set(e, stream + 0x250, file);
                set(e, file + 4, u32::MAX - 1);
                set(e, file + 8, VT_FN + 8);
                set(e, file + 12, VT_FN + 12);
                let count = c.word(0);
                e.register_double(VT_FN + 8, move |e, a| {
                    set(e, a[1], count);
                    ret(3)
                });
                e.register(VT_FN + 12, |e, a| {
                    assert_eq!(e.mem.u32(a[1]), 6);
                    ret(4)
                });
                e.register(0x00a6_4ce0, |e, a| {
                    let text = e.mem.alloc(8);
                    set(e, a[1], text);
                    ret(0)
                });
                e.register(0x0040_37f0, |e, a| {
                    set(e, a[0], a[1]);
                    ret(1)
                });
                let source = e.mem.alloc(0x38);
                for slot in 0..6 {
                    set(e, source + 8 + slot * 8, 0x1000 + slot * 13);
                }
                vec![source, stream]
            })
    }
}
