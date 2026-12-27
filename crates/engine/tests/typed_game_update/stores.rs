use super::guest_writes::compare;
use engine_typed::game_update::GAME_UPDATE;

#[test]
fn add_change_flags_copies_open_record_argument() {
    compare(&GAME_UPDATE, 0x0084_57b0, |e| {
        let record = e.mem.alloc(8);
        let flags = e.next_stack_local(4);
        e.register_double(0x009a_4250, move |e, _| {
            assert_eq!(e.mem.u32(flags), 4);
            engine_core::Ret {
                eax: record,
                ..Default::default()
            }
        });
        (vec![0, 1, 4], e.next_stack_local(4), 4)
    });
}
