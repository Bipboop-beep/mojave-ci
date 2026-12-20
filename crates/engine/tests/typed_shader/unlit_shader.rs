//! The unlit program table, its declaration variants and pass ownership.
use super::{gamebryo_heap, loaders, obj, set, tile, vtable, world, Common, VT_FN};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{crt, shader::unlit_shader as unlit};

fn constructor(e: &mut Engine) {
    tile::constructor(e);
    for i in 0..4 {
        set(e, 0x011a_9be0 + 4 * i, 0x3f10_0001 + i);
    }
}

#[test]
fn construct() {
    Diff::new(entry!(0x00bc_8f80,unlit::construct(Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr)->Ptr))
        .with_shader_doubles().inputs(&[Input::Flag]).setup(|e,c| {
            world(e);
            constructor(e);
            let shader=e.mem.alloc(0x1b4);
            e.mem.write(shader,&[0x6b;0x1b4]);
            let mut args=vec![shader];
            for index in 0..12 {
                args.push(if index%2==c.word(0) {e.mem.alloc(0x10)} else {0});
            }
            args
        }).run().assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00bc_93c0,unlit::create()->Ptr))
        .with_shader_doubles()
        .goes_by_address(&[
            0x00aa_13e0,
            0x00aa_1420,
            0x0040_1050,
            0x00ee_88b0,
            0x00ec_61c0,
            0x00e7_ecd0,
            0x00ec_658f,
            0x0040_6d00,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let w = world(e);
            constructor(e);
            loaders::stand_ins(e);
            tile::pass_pool(e, 30, 2);
            tile::declarations(e, w.renderer, 0x010b_b230, 0x1b4, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
}

fn populated(e: &mut Engine, count: u32) -> u32 {
    let shader = e.mem.alloc(0x1b4);
    if count != 0 {
        for offset in (0xe4..0x170).step_by(4) {
            let program = loaders::counted(e, count);
            set(e, shader + offset, program);
        }
    }
    shader
}

#[test]
fn load_and_reload() {
    Diff::new(entry!(0x00bc_5c40, unlit::load_shaders(Ptr)))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_77e0,unlit::load_passes(Ptr)->bool))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_8d30,unlit::reload(Ptr)->bool))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
}

#[test]
fn publish_and_destroy() {
    Diff::new(entry!(0x00bc_6940, unlit::publish(Ptr)))
        .with_publish_and_destroy(0x00bc_6940)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_7220, unlit::destroy(Ptr)))
        .with_publish_and_destroy(0x00bc_7220)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_9390,unlit::delete(Ptr,u32)->Ptr))
        .with_publish_and_destroy(0x00bc_9390)
        .run()
        .assert_same();
}

#[test]
fn declarations() {
    Diff::new(entry!(0x00bc_7710,unlit::unlit_record(Ptr)->u32))
        .goes_by_address(&[0x0040_6d00])
        .common()
        .setup(|e, _| vec![e.mem.alloc(0x1b4)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_7720,unlit::declaration(Ptr,u32,Ptr)->u32))
        .goes_by_address(&[0x0040_6d00])
        .common()
        .inputs(&[
            Input::Of(&[0, 2, 0x40, 0x42]),
            Input::Of(&[0, 0x20]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let shader = e.mem.alloc(0x1b4);
            let property = e.mem.alloc(0x64);
            for i in 0..12 {
                set(e, shader + 0x184 + 4 * i, 0x5700 + i);
            }
            set(e, property + 0x20, c.word(0));
            set(e, property + 0x24, c.word(1));
            set(e, property + 0x60, c.word(2));
            vec![shader, 77, property]
        })
        .run()
        .assert_same();
}

trait Fixtures {
    fn with_load_and_reload(self) -> Diff;
    fn with_publish_and_destroy(self, address: u32) -> Diff;
}
impl Fixtures for Diff {
    fn with_load_and_reload(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[
                0x00ec_61c0,
                0x00e7_ecd0,
                0x00ec_658f,
                0x00aa_1420,
                0x0040_1050,
            ])
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                world(e);
                loaders::stand_ins(e);
                tile::pass_pool(e, 30, 2);
                vec![populated(e, c.word(0))]
            })
    }
    fn with_publish_and_destroy(self, address: u32) -> Diff {
        self.with_shader_doubles()
            .family(&crt::CRT)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(move |e, c| {
                loaders::counted_objects(e);
                gamebryo_heap(
                    e,
                    |_, _| Ret::default(),
                    |_, a| {
                        assert_eq!(a[3], 0x1b4);
                        Ret::default()
                    },
                );
                for address in [0x00be_0f10, 0x00b7_9930, 0x00b6_6f20, VT_FN, VT_FN + 0x128] {
                    e.register(address, |_, _| Ret::default());
                }
                let count = c.word(0);
                let shader = populated(e, count);
                let vt = vtable(e, &[]);
                set(e, shader, vt);
                set(e, shader + 0x170, 0xfeed);
                if count != 0 {
                    for index in 0..30 {
                        let pass = obj(e, 0x68, vt);
                        set(e, pass + 0x64, count);
                        set(e, shader + 0x6c + 4 * index, pass);
                    }
                    for index in 0..12 {
                        let decl = loaders::counted(e, count);
                        set(e, shader + 0x184 + 4 * index, decl);
                    }
                }
                let mut args = vec![shader];
                if address == 0x00bc_9390 {
                    args.push(c.word(1));
                }
                args
            })
    }
}
