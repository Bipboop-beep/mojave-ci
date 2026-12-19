//! Sparse, shrunk and reused render pass arrays and their owned light lists.
use super::{ret, set, Common};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::shader::pass_list;

pub(super) fn heap(e: &mut Engine, fail: bool) {
    e.register_double(0x00aa_3e40, move |e, a| {
        assert_eq!(a[0], 0x011f_6238);
        if fail {
            return ret(0);
        }
        let block = e.mem.alloc(a[1].max(4));
        e.mem.write(block, &vec![0x65; a[1] as usize]);
        ret(block)
    });
    e.register(0x00aa_4060, |_, a| {
        assert_eq!(a[0], 0x011f_6238);
        ret(0)
    });
}
fn pass(e: &mut Engine, light: bool) -> u32 {
    let p = e.mem.alloc(16);
    e.mem.write(p, &[0xa2; 16]);
    let lights = if light { e.mem.alloc(8) } else { 0 };
    set(e, p + 12, lights);
    p
}
pub(super) fn empty(e: &mut Engine, capacity: u16) -> u32 {
    let array = e.mem.alloc(20);
    let items = e.mem.alloc(4 * u32::from(capacity));
    set(e, array, 0x010b_8480);
    set(e, array + 4, items);
    e.mem.set_u16(array + 8, capacity);
    e.mem.set_u16(array + 14, 2);
    array
}
fn list(e: &mut Engine, used: u16) -> u32 {
    let p = empty(e, 4);
    let items = e.mem.u32(p + 4);
    e.mem.set_u16(p + 10, used);
    e.mem.set_u16(p + 12, used);
    set(e, p + 16, 1);
    for i in 0..u32::from(used) {
        if i != 1 {
            let item = pass(e, i == 0);
            set(e, items + 4 * i, item);
        }
    }
    p
}
trait ListCase {
    fn ensuring(self, offset: u32) -> Self;
    fn releasing(self) -> Self;
}
impl ListCase for Diff {
    fn ensuring(self, offset: u32) -> Self {
        self.common()
            .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 5])])
            .setup(move |e, c| {
                heap(e, c.word(1) != 0);
                let property = e.mem.alloc(0x60);
                set(e, property + offset, c.word(0));
                vec![property, c.word(2)]
            })
    }
    fn releasing(self) -> Self {
        self.common().inputs(&[Input::Flag]).setup(|e, c| {
            heap(e, false);
            vec![pass(e, c.word(0) != 0)]
        })
    }
}

#[test]
fn init_storage() {
    Diff::new(entry!(0x00ba_8b80,pass_list::init_storage(Ptr,u16,u16)->Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 3]), Input::Flag])
        .setup(|e, c| {
            heap(e, c.word(1) != 0);
            vec![list(e, 3), c.word(0), 7]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_lights() {
    Diff::new(entry!(0x00ba_8c00, pass_list::allocate_lights(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 2, 0x103]), Input::Flag])
        .setup(|e, c| {
            heap(e, c.word(1) != 0);
            vec![pass(e, false), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn free_lights() {
    Diff::new(entry!(0x00ba_8c30, pass_list::free_lights(Ptr)))
        .releasing()
        .run()
        .assert_same();
}

#[test]
fn destroy_pass() {
    Diff::new(entry!(0x00ba_8cd0, pass_list::destroy_pass(Ptr)))
        .releasing()
        .run()
        .assert_same();
}

#[test]
fn resize() {
    Diff::new(entry!(0x00ba_8d30, pass_list::resize_pass_list(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 8, 0x10005]), Input::Of(&[0, 3])])
        .setup(|e, c| {
            heap(e, false);
            vec![list(e, c.word(1) as u16), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_storage() {
    Diff::new(entry!(0x00ba_8e20,pass_list::delete_storage(Ptr,u32)->Ptr))
        .common()
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, c| {
            heap(e, false);
            vec![list(e, 3), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x00ba_94b0,pass_list::construct(Ptr,u32)->Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 2, 0x10003])])
        .setup(|e, c| {
            heap(e, false);
            vec![list(e, 3), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_9520, pass_list::destroy(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            heap(e, false);
            vec![list(e, c.word(0) as u16)]
        })
        .run()
        .assert_same();
}

#[test]
fn ensure_depth_map() {
    Diff::new(entry!(0x00ba_9660, pass_list::ensure_depth_map(Ptr, u32)))
        .ensuring(0x40)
        .run()
        .assert_same();
}

#[test]
fn ensure_local_map() {
    Diff::new(entry!(0x00ba_96d0, pass_list::ensure_local_map(Ptr, u32)))
        .ensuring(0x48)
        .run()
        .assert_same();
}

#[test]
fn ensure_const_alpha() {
    Diff::new(entry!(0x00ba_9740, pass_list::ensure_const_alpha(Ptr, u32)))
        .ensuring(0x44)
        .run()
        .assert_same();
}

#[test]
fn ensure_water_fog() {
    Diff::new(entry!(0x00ba_97b0, pass_list::ensure_water_fog(Ptr, u32)))
        .ensuring(0x50)
        .run()
        .assert_same();
}

#[test]
fn ensure_silhouette() {
    Diff::new(entry!(0x00ba_9820, pass_list::ensure_silhouette(Ptr, u32)))
        .ensuring(0x54)
        .run()
        .assert_same();
}

#[test]
fn free_lists() {
    Diff::new(entry!(0x00ba_a000, pass_list::free_lists(Ptr)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            heap(e, false);
            let property = e.mem.alloc(0x60);
            set(e, property + 0x38, 0x1234);
            if c.word(0) != 0 {
                for offset in (0x3c..=0x54).step_by(4) {
                    let p = list(e, 3);
                    set(e, property + offset, p);
                }
            }
            vec![property]
        })
        .run()
        .assert_same();
}

use engine_typed::{scene, varargs::Arguments};

#[test]
fn construct_pass() {
    Diff::new(
        entry!(0x00ba_8ec0, pass_list::construct_pass(Ptr, u32, u16, u8, u8, Arguments) -> Ptr),
    )
    .common()
    .inputs(&[Input::Of(&[0, 1, 3, 5])])
    .setup(|e, c| {
        heap(e, false);
        let mut args = vec![pass(e, true), 0x5321, 0x1234_5678, 0x101, c.word(0)];
        args.extend(0x423..0x423 + c.word(0));
        args
    })
    .run()
    .assert_same();
}
fn with_capacity(e: &mut Engine, capacity: u8) -> u32 {
    let p = pass(e, capacity > 0);
    e.mem.set_u8(p + 10, capacity);
    p
}
#[test]
fn set_lights() {
    Diff::new(entry!(
        0x00ba_8c50,
        pass_list::set_lights(Ptr, u8, Arguments)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        heap(e, false);
        let mut args = vec![with_capacity(e, c.word(1) as u8), c.word(0)];
        args.extend(0x51..0x51 + c.word(0));
        args
    })
    .run()
    .assert_same();
}
#[test]
fn add() {
    Diff::new(entry!(
        0x00ba_9ee0,
        pass_list::add(u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 4])])
    .setup(|e, c| {
        heap(e, c.word(0) == 3);
        let l = list(e, 1);
        let p = e.mem.u32(e.mem.u32(l + 4));
        e.mem.set_u8(p + 10, 2);
        match c.word(0) {
            0 => set(e, l + 16, 0),
            1 => e.mem.set_u16(l + 8, 1),
            _ => {}
        }
        vec![
            l,
            0x6633,
            0x1234_6789,
            0x100,
            0x100 + c.word(1),
            0x11,
            0x33,
            0x55,
            0x77,
        ]
    })
    .run()
    .assert_same();
}
