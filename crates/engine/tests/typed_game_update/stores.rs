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

#[test]
fn update_player_copies_position_inside_current_cell() {
    for place in [2, 0, 1] {
        compare(&GAME_UPDATE, 0x0086_f940, |e| {
            // (9000, -10000, 55) is still in grid cell (2, -3).
            let main = super::player_scene(e, 0, place, 0, 1f32.to_bits());
            (vec![main], e.next_stack_local(12), 12)
        });
    }
}
