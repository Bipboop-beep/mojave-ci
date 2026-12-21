use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Ptr, Ret};
use engine_typed::havok::{collision_listener, HAVOK};
trait ListenerCases {
    fn listener_cases(self, deleting: bool) -> Self;
}
impl ListenerCases for Diff {
    fn listener_cases(self, deleting: bool) -> Self {
        self.family_with_doubles(&HAVOK)
            .goes_by_address(&[0x0096_a2d0, 0x0047_0470, 0x0040_1030])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                e.map(0x011c_c000, 4096);
                let object = e.mem.alloc(32);
                e.mem.set_u32(object, 0xdead_beef);
                e.mem.set_u32(object + 4, c.word(0));
                for address in [
                    0x0096_a2d0,
                    0x0047_0470,
                    0x0040_1030,
                    0x0061_f580,
                    0x0062_4230,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                if deleting {
                    vec![object, c.word(0)]
                } else {
                    vec![object]
                }
            })
    }
}
#[test]
fn construct_listener() {
    Diff::new(entry!(0x0062_3430, collision_listener::construct_listener(Ptr) -> Ptr))
        .listener_cases(false)
        .run()
        .assert_same();
}
#[test]
fn construct_listener_base() {
    Diff::new(entry!(0x0062_34b0, collision_listener::construct_listener_base(Ptr) -> Ptr))
        .listener_cases(false)
        .run()
        .assert_same();
}
#[test]
fn destroy_listener_base() {
    Diff::new(entry!(
        0x0062_34d0,
        collision_listener::destroy_listener_base(Ptr)
    ))
    .listener_cases(false)
    .run()
    .assert_same();
}
#[test]
fn destroy_contact() {
    Diff::new(entry!(
        0x0062_34f0,
        collision_listener::destroy_contact(Ptr)
    ))
    .listener_cases(false)
    .run()
    .assert_same();
}
#[test]
fn construct_cell_listener() {
    Diff::new(entry!(0x0062_4150, collision_listener::construct_cell_listener(Ptr) -> Ptr))
        .listener_cases(false)
        .run()
        .assert_same();
}
#[test]
fn delete_cell_listener() {
    Diff::new(entry!(0x0062_4190, collision_listener::delete_cell_listener(Ptr, u32) -> Ptr))
        .listener_cases(true)
        .run()
        .assert_same();
}
#[test]
fn construct_cell_listener_base() {
    Diff::new(entry!(0x0062_41c0, collision_listener::construct_cell_listener_base(Ptr) -> Ptr))
        .listener_cases(false)
        .run()
        .assert_same();
}

#[test]
fn collidable_root() {
    Diff::new(entry!(0x0062_4020,collision_listener::collidable_root(u32)->u32))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 5])])
        .setup(|e, c| {
            let mut root = 0;
            for _ in 0..=c.word(0) {
                let child = e.mem.alloc(16);
                e.mem.set_u32(child + 12, root);
                root = child;
            }
            vec![root]
        })
        .run()
        .assert_same();
}
#[test]
fn filter_kind() {
    Diff::new(entry!(0x0062_40b0,collision_listener::filter_kind(Ptr)->u32))
        .family_with_doubles(&HAVOK)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1100, 0x201f, 0xffff_ffff])])
        .setup(|e, c| {
            let flags = e.mem.alloc(4);
            e.mem.set_u32(flags, c.word(0));
            vec![flags]
        })
        .run()
        .assert_same();
}
