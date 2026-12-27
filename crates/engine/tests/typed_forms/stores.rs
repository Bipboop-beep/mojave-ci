use super::guest_writes::{answer, compare};
use engine_typed::forms::FORMS;

fn check_actor_name(at: u32) {
    compare(&FORMS, at, |e| {
        let actor = e.mem.alloc(0x200);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(buffer + 0x17, 0x20);
        for call in [
            0x0048_4d60,
            0x0047_ea30,
            0x0048_e040,
            0x0048_0270,
            0x0047_f940,
            0x0086_5e70,
            0x0048_4da0,
            0x0047_ea70,
            0x0048_e140,
            0x0048_02b0,
            0x0047_f980,
            0x0086_49a0,
            0x0048_9100,
        ] {
            answer(e, call, 0);
        }
        let slot = if at == 0x005f_1f30 {
            e.next_stack_local(4)
        } else {
            e.next_stack_local(0x118) + 4
        };
        (vec![actor, buffer], slot, 4)
    });
}

#[test]
fn actor_base_save_name_flags() {
    check_actor_name(0x005f_1f30);
}

#[test]
fn actor_base_load_name_flags() {
    check_actor_name(0x005f_1fd0);
}

#[test]
fn default_worn_change_flags() {
    compare(&FORMS, 0x005f_1590, |e| {
        e.map(0x011d_d000, 4096);
        let game = e.mem.alloc(0x250);
        e.mem.set_u32(0x011d_df38, game);
        let reference = e.mem.alloc(0x80);
        let table = e.mem.alloc(0x230);
        e.mem.set_u32(reference, table);
        e.mem.set_u32(table + 0x22c, 0x1234_5678);
        answer(e, 0x1234_5678, 1);
        answer(e, 0x0084_a6d0, 0);
        (vec![0, reference], e.next_stack_local(4), 4)
    });
}

#[test]
fn construct_reset_3d_iterator_sets_base_vtable() {
    compare(&FORMS, 0x005f_2150, |e| {
        let it = e.mem.alloc(16);
        e.mem.set_u32(it + 4, 1);
        (vec![it], it, 8)
    });
}

#[test]
fn set_flag_bit_builds_change_mask() {
    compare(&FORMS, 0x0047_dd50, |e| {
        e.map(0x011d_d000, 4096);
        let actor = e.mem.alloc(0x200);
        answer(e, 0x00ec_43fb, actor);
        answer(e, 0x0084_a6d0, 0);
        answer(e, 0x0047_e2a0, 0);
        (vec![actor + 0x30, 1, 1, 1], e.next_stack_local(4), 4)
    });
}

fn check_actor_kind(at: u32) {
    compare(&FORMS, at, |e| {
        let actor = e.mem.alloc(0x100);
        let buffer = e.mem.alloc(64);
        e.mem.set_u32(buffer + 0x17, 0x20);
        (vec![actor, buffer], e.next_stack_local(4), 4)
    });
}

#[test]
fn actor_data_save_kind() {
    check_actor_kind(0x0047_ea30);
}

#[test]
fn actor_data_load_kind() {
    check_actor_kind(0x0047_ea70);
}

#[test]
fn type_9_data_construct_sets_base_vtable() {
    compare(&FORMS, 0x0067_acf0, |e| {
        let data = e.mem.alloc(8);
        (vec![data], data, 8)
    });
}

#[test]
fn copy_flags_from_interleaves_style_and_bits() {
    compare(&FORMS, 0x0067_a1b0, |e| {
        let target = e.mem.alloc(0x80);
        let source = e.mem.alloc(0x80);
        e.mem.set_u32(source + 0x1c, 0x1cfe_3000);
        e.mem.set_u16(source + 0x22, 0x1ff);
        e.mem.set_u32(source + 0x48, 0x1234);
        (vec![target, source], target, 0x4c)
    });
}

fn check_form_word(at: u32) {
    compare(&FORMS, at, |e| {
        e.map(0x011d_d000, 4096);
        let form = e.mem.alloc(64);
        let buffer = e.mem.alloc(64);
        e.mem.set_u32(buffer + 0x17, 0x20);
        answer(e, 0x0084_a690, 0);
        answer(e, 0x0084_a780, 0);
        let arg = if at >= 0x0048_4d60 { buffer } else { 1 };
        (vec![form, arg], e.next_stack_local(8), 8)
    });
}

#[test]
fn tes_form_add_change_word() {
    check_form_word(0x0048_4b60);
}

#[test]
fn tes_form_force_change_word() {
    check_form_word(0x0048_4b90);
}

#[test]
fn tes_form_change_sibling_word() {
    check_form_word(0x0048_4bc0);
}

#[test]
fn tes_form_write_flags_word() {
    check_form_word(0x0048_4d60);
}

#[test]
fn tes_form_read_flags_word() {
    check_form_word(0x0048_4da0);
}

#[test]
fn tes_form_read_float_word() {
    compare(&FORMS, 0x0048_61f0, |e| {
        super::world(e);
        let form = super::form(e, 0x28, 0, 1);
        super::components(e, form, 8);
        e.mem.set_u32(super::CHUNK_FLOAT, 1f32.to_bits());
        e.mem.set_u32(super::CHUNK_FLOAT_AT, 0);
        let file = super::file(e, false);
        e.mem
            .set_u32(file + super::chunks::TAG, u32::from_le_bytes(*b"DATA"));
        e.mem.set_u32(file + super::FILE_CHUNK_SIZE_AT, 4);
        let dest = e.mem.alloc(4);
        let work = e.with_stack(4, |e, _| e.next_stack_local(8) + 4);
        (vec![form, file, dest, 0], work, 4)
    });
}
