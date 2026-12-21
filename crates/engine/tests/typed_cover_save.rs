use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::cover_save;

fn cover_world(e: &mut Engine, tag: u32, bits: u32, cover: bool) -> Vec<u32> {
    for page in [0x011d_e000, 0x0108_e000, 0x011f_1000] {
        e.map(page, 0x1000);
    }
    let mode = e.mem.alloc(32);
    e.mem.set_u32(0x011d_e134, mode);
    e.mem.set_f32(0x0108_e360, f32::MAX);
    e.mem.set_f32(0x011f_1bf0, 12.5);
    let buffer = e.mem.alloc(0x30);
    let data = e.mem.alloc(256);
    let p = e.mem.alloc(0x80);
    let owner = e.mem.alloc(0x100);
    let state = e.mem.alloc(0x100);
    e.mem.set_u32(buffer + 4, data);
    e.mem.set_u32(buffer + 8, 256);
    e.mem.set_u32(p + 4, owner);
    e.mem.set_u32(owner + 0x9c, state);
    e.mem.set_u32(state + 0xe4, 0x1122);
    e.mem.set_u32(state + 0xe8, 0x3344);
    e.mem.set_u32(
        p + 0x38,
        match tag {
            0 => 0,
            1 => 0x1122,
            2 => 0x3344,
            _ => 0x5555,
        },
    );
    e.mem.set_u32(p + 0x18, bits);
    e.mem.set_u32(p + 0x1c, 3.0f32.to_bits());
    e.mem.set_u32(p + 0x10, 0x1234);
    e.mem.set_u8(p + 0x3c, 1);
    e.mem.set_f32(p + 0x20, 14.25);
    let mut at = data;
    let mut field = |value: u32, size: u32| {
        for byte in 0..size {
            e.mem
                .set_u8(at + byte, value.to_le_bytes()[(byte % 4) as usize]);
        }
        at += size;
        e.mem.set_u8(at, b'|');
        at += 1;
    };
    field(1, 4);
    field(2, 4);
    if cover {
        field(tag, 1);
        for i in 1..=3 {
            field(i, 12);
        }
        for i in 0..6 {
            field(bits, 4);
            field(i, 4);
        }
    } else {
        field(3, 4);
        field(bits, 4);
        field(4, 4);
        field(5, 12);
        field(6, 12);
        field(1, 1);
        field(0, 1);
        field(tag, 1);
    }
    vec![p, buffer]
}

#[test]
fn load_cover() {
    Diff::new(entry!(0x009d_38f0, cover_save::load_cover(Ptr, Ptr)))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .inputs(&[
            Input::Of(&[0, 1, 2, 255]),
            Input::Of(&[0, 0x40b0_0000, 0x7f7f_ffff, 0xff7f_ffff, 0x7f80_1234]),
        ])
        .setup(|e, c| cover_world(e, c.word(0), c.word(1), true))
        .run()
        .assert_same();
}

#[test]
fn save_hiding() {
    Diff::new(entry!(0x009d_6820, cover_save::save_hiding(Ptr, Ptr)))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .inputs(&[
            Input::Of(&[0, 1, 2, 255]),
            Input::Of(&[0, 0x40b0_0000, 0x7f7f_ffff, 0xff7f_ffff, 0x7f80_1234]),
        ])
        .setup(|e, c| cover_world(e, c.word(0), c.word(1), false))
        .run()
        .assert_same();
}

#[test]
fn load_hiding() {
    Diff::new(entry!(0x009d_6900, cover_save::load_hiding(Ptr, Ptr)))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .inputs(&[
            Input::Of(&[0, 1, 2, 255]),
            Input::Of(&[0, 0x40b0_0000, 0x7f7f_ffff, 0xff7f_ffff, 0x7f80_1234]),
        ])
        .setup(|e, c| cover_world(e, c.word(0), c.word(1), false))
        .run()
        .assert_same();
}
