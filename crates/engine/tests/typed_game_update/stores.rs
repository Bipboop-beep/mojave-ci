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

fn check_far(at: u32) {
    compare(&GAME_UPDATE, at, |e| {
        super::step_world(e);
        let manager = super::manager(e, 0);
        e.mem.set_f32(manager + 0x2a4, 0.5);
        e.mem.set_f32(manager + 0x2b4, 1.0);
        e.mem.set_u32(manager + 0x2c8, 3);
        e.mem.set_u8(manager + 0x2cc, 1);
        let mut args = vec![manager];
        if at == 0x00b8_b0d0 {
            args.extend([1f32.to_bits(), 3, 0, 0, 0]);
        }
        (args, manager + 0x2cc, 1)
    });
}

#[test]
fn manager_dof_clear_far() {
    check_far(0x00b8_b0d0);
}

#[test]
fn manager_settle_clear_far() {
    check_far(0x00b8_ccb0);
}
