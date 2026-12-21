use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::ai::cover;

fn reservation_input(e: &mut Engine, c: &Case) -> Vec<u32> {
    let location = e.mem.alloc(0x20);
    let buffer = e.mem.alloc(32);
    let request = e.mem.alloc(0x80);
    let owner = 0x1234;
    let count = c.word(0);
    e.mem.set_u32(location + 4, buffer);
    e.mem.set_u32(location + 8, count);
    e.mem.set_u32(location + 12, 4);
    e.mem.set_u32(location + 16, c.word(1));
    e.mem.set_u8(location + 0x15, c.word(2) as u8);
    e.mem.set_u32(buffer, 0x3456);
    e.mem.set_u32(buffer + 8, owner);
    e.mem.set_u8(request + 0x70, 1);
    e.mem.set_u8(request + 0x71, 8);
    e.mem.set_u8(request + 0x72, 2);
    e.mem.set_u8(request + 0x73, 3);
    vec![location, owner, request]
}

#[test]
fn reserve_slots() {
    Diff::new(entry!(0x0098_2e70, cover::reserve_slots(Ptr, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family(&engine_typed::main_unit::MAIN)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 8, 24]),
            Input::Flag,
        ])
        .setup(reservation_input)
        .run()
        .assert_same();
}

#[test]
fn try_reserve_slots() {
    Diff::new(entry!(0x0098_2f40,cover::try_reserve_slots(Ptr,u32,u32)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family(&engine_typed::main_unit::MAIN)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 8, 24]),
            Input::Flag,
        ])
        .setup(reservation_input)
        .run()
        .assert_same();
}

#[test]
fn find_slots() {
    Diff::new(entry!(0x0098_27c0,cover::find_slots(Ptr,u32,u32,f32,u32,u8,u8)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family(&engine_typed::main_unit::MAIN)
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 3, 12, 0x3c, 0xff]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 1.0);
            e.map(0x0101_6000, 0x1000);
            e.mem.set_f64(0x0101_6ff0, 1.5);
            let search = e.mem.alloc(8);
            let node = e.mem.alloc(0x50);
            let location = e.mem.alloc(0x20);
            let scenario = c.word(0);
            let flags = c.word(2);
            e.mem.set_u8(node + 0x4e, u8::from(scenario == 5));
            e.mem.set_u8(node + 0x4f, (flags & 1) as u8);
            e.mem.set_u32(location + 16, c.word(1));
            e.mem.set_u8(location + 20, u8::from(scenario != 1));
            e.mem.set_u8(
                location + 21,
                match scenario {
                    2 => 0,
                    3 => 4,
                    4 => 7,
                    _ => 8,
                },
            );
            e.mem.set_u8(
                search + 2,
                match scenario {
                    6 => 0,
                    7 => 20,
                    _ => 2,
                },
            );
            e.mem.set_u8(search + 3, if scenario == 8 { 3 } else { 0 });
            e.register_double(0x0098_2630, |_, _| ().into_ret());
            vec![
                search,
                node,
                0,
                1.0f32.to_bits(),
                if scenario == 0 { 0 } else { location },
                flags & 1,
                flags >> 1,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_cover_map() {
    Diff::new(entry!(0x0098_3130, cover::destroy_cover_map(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            e.map(0x011f_6000, 0x1000);
            e.map(0x0108_d000, 0x1000);
            e.register_double(0x00fd_f1c4, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            let map = e.mem.alloc(0x30);
            let object = e.mem.alloc(32);
            let owner = e.mem.alloc(4);
            let vt = e.mem.alloc(0xf0);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(0x011f_6080, allocator);
            e.mem.set_u32(allocator, owner);
            e.mem.set_u32(owner, vt);
            e.mem.set_u32(vt + 8, 0x1008);
            e.mem.set_u32(vt + 0xe8, 0x10e8);
            e.mem.set_u32(object + 4, 2);
            if c.word(0) != 0 {
                e.mem.set_u32(map + 16, object);
            }
            if c.word(0) == 2 {
                e.mem.set_u32(object + 24, owner);
            }
            if c.word(1) != 0 {
                let buckets = e.mem.alloc(4);
                let entry = e.mem.alloc(12);
                e.mem.set_u32(map + 4, 1);
                e.mem.set_u32(map + 8, buckets);
                e.mem.set_u32(buckets, entry);
                e.mem.set_u32(0x0108_d0e8, 0x1004);
            }
            e.register_double(0x1004, |_, _| 0u32.into_ret());
            e.register_double(0x1008, |_, _| ().into_ret());
            e.register_double(0x10e8, |_, _| ().into_ret());
            e.register_double(0x0043_8af0, |_, _| ().into_ret());
            vec![map]
        })
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn release_slots() {
    Diff::new(entry!(0x0098_3520, cover::release_slots(Ptr, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::main_unit::MAIN)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let map = e.mem.alloc(0x30);
            let vt = e.mem.alloc(0x20);
            let request = e.mem.alloc(0x90);
            let buckets = e.mem.alloc(4);
            let entry = e.mem.alloc(12);
            let location = e.mem.alloc(32);
            let data = e.mem.alloc(16);
            let scenario = c.word(0);
            e.mem.set_u32(map, vt);
            e.mem.set_u32(vt + 4, 0x1004);
            e.mem.set_u32(vt + 8, 0x1008);
            e.mem.set_u32(map + 4, 1);
            e.mem.set_u32(map + 8, buckets);
            if scenario != 0 {
                e.mem.set_u32(request + 0x68, 123);
            }
            if scenario >= 2 {
                e.mem.set_u32(buckets, entry);
            }
            e.mem.set_u32(entry + 4, 123);
            e.mem.set_u32(entry + 8, location);
            e.mem.set_u32(location + 4, data);
            e.mem.set_u32(location + 8, 2);
            e.mem.set_u32(location + 16, 0xff);
            e.mem.set_u8(request + 0x72, 2);
            e.mem.set_u8(request + 0x73, 1);
            if scenario >= 3 {
                e.mem.set_u32(data + 8 * (scenario - 3), 99);
            }
            e.register_double(0x1004, |_, _| 0u32.into_ret());
            e.register_double(0x1008, |_, a| (a[1] == a[2]).into_ret());
            e.register_double(0x00aa_6060, |_, _| ().into_ret());
            e.register_double(0x00aa_62e0, |_, _| ().into_ret());
            vec![map, 99, request]
        })
        .goes_by_address(&[0x00aa_6060, 0x00aa_62e0])
        .run()
        .assert_same();
}
