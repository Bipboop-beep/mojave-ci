use super::guest_writes::{answer, compare};
use engine_core::Ret;
use engine_typed::dispatch::DISPATCH;

#[test]
fn value_change_event_advances_lookup_cursor() {
    compare(&DISPATCH, 0x00a0_a220, |e| {
        let value = e.mem.alloc(0x20);
        let dependent = e.mem.alloc(0x20);
        let reaction = e.mem.alloc(8);
        e.mem.set_u32(reaction, dependent);
        e.register_double(0x00a1_e380, move |e, args| {
            assert_eq!(args[1], value);
            e.mem.set_u32(args[2], reaction);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        answer(e, 0x00a0_9410, 0);
        (vec![value], e.next_stack_local(4), 4)
    });
}
