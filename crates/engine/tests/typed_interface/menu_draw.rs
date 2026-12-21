use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::menu_draw;

// Isolate the render pass from the device and scene graph implementations.
const CALLS: &[u32] = &[
    0x0041_4430,
    0x0043_c4b0,
    0x0045_0f90,
    0x0045_6610,
    0x0045_bbe0,
    0x0045_cec0,
    0x004a_0ea0,
    0x004a_0fd0,
    0x004b_7210,
    0x004e_3270,
    0x004e_9510,
    0x004e_9bb0,
    0x0056_c7f0,
    0x005e_3fc0,
    0x0063_3c90,
    0x0064_4640,
    0x0066_29f0,
    0x0066_b0d0,
    0x0070_5990,
    0x0070_6d10,
    0x0071_2e60,
    0x007f_a950,
    0x007f_beb0,
    0x007f_c790,
    0x007f_c8d0,
    0x008d_80e0,
    0x00a0_3d40,
    0x00a6_faf0,
    0x00b6_b260,
    0x00b6_b790,
    0x00b6_b8d0,
    0x00b6_bee0,
    0x00b6_c0d0,
    0x00b6_da10,
    0x00b6_e110,
];
#[test]
fn draw_restores_visibility_and_frustum_and_returns_only_borrowed_textures() {
    Diff::new(entry!(
        0x007f_ba00,
        menu_draw::draw_menu(Ptr, u32, u32, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(CALLS)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let mode = c.word(0);
        let extra = c.word(1);
        let supplied = c.word(2);
        let active = c.word(3);
        for page in [0x011d_9000, 0x0106_e000, 0x0106_f000, 0x0102_2000] {
            e.map(page, 4096);
        }
        for (address, value) in [
            (0x0106_ec38, 0x3f80_0000),
            (0x0106_f2dc, 0x7f80_0021),
            (0x0102_2958, 0x4280_0000),
        ] {
            e.mem.set_u32(address, value);
        }
        let menu = e.mem.alloc(0xd8);
        let renderer = e.mem.alloc(4);
        let interface = e.mem.alloc(0x80);
        let list = e.mem.alloc(8);
        let frustum = e.mem.alloc(28);
        for i in 0..7 {
            e.mem.set_u32(frustum + i * 4, 0x1122_3344 + i);
        }
        e.mem.set_u32(0x011d_96c0, list);
        e.mem.set_u32(list + 4, 0x200);
        e.mem.set_u32(interface + 0x28, extra * 0x300);
        e.mem.set_u8(menu + 0x28, u8::from(mode != 0));
        e.mem.set_u8(menu + 0x2a, extra as u8);
        e.mem
            .set_u32(menu + 0x14, if mode == 1 { 0 } else { 0x400 });
        e.mem.set_u32(menu + 0xd4, 0x500);
        for (object, slots) in [(menu, [0x10, 0x50]), (renderer, [0xac, 0xb4])] {
            let table = e.mem.alloc(0xb8);
            e.mem.set_u32(object, table);
            for slot in slots {
                let address = 0x4567_0000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, |_, _| Ret::default());
            }
        }
        for &address in CALLS.iter().chain(&[0x00c4_f270, 0x00c4_f2d0]) {
            e.register_double(address, move |e, a| {
                let eax = match address {
                    0x0043_c4b0 => renderer,
                    0x004b_7210 => interface,
                    0x0045_bbe0 => frustum,
                    0x0070_5990 => {
                        if extra != 0 {
                            menu
                        } else {
                            0
                        }
                    }
                    0x0070_6d10 => extra * 0x600,
                    0x0064_4640 => extra,
                    0x004e_9510 => active,
                    0x0066_b0d0 | 0x0063_3c90 => {
                        e.mem.set_u32(a[0], a[1]);
                        a[0]
                    }
                    0x0056_c7f0 => a[0] + 4,
                    0x0045_6610 => u32::from(a[0] == 0x304),
                    0x00a0_3d40 => 0x700,
                    0x00b6_e110 => 0x800,
                    0x0066_29f0 => 0x900,
                    0x007f_a950 => 0xa00,
                    0x008d_80e0 => 0xb00,
                    _ => 0,
                };
                Ret {
                    eax,
                    ..Default::default()
                }
            });
        }
        vec![menu, 0x1234, 3, supplied * 0xc00]
    })
    .goes_by_address(&[0x00c4_f270, 0x00c4_f2d0])
    .run()
    .assert_same();
}
