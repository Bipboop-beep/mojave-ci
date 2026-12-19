use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Ptr, Ret};
use engine_typed::havok::{collision_listener, HAVOK};
trait ListenerCases {
    fn listener_cases(self, deleting: bool) -> Self;
}
impl ListenerCases for Diff {
    fn listener_cases(self, deleting: bool) -> Self {
        self.family(&HAVOK)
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
