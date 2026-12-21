use engine_core::prelude::*;

pub(super) const CALLEES: &[u32] = &[
    0x0043_b300,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_b4d0,
    0x0043_b4f0,
    0x0043_b610,
    0x004a_3e00,
    0x004a_e6a0,
    0x004a_e750,
    0x0062_40b0,
    0x006f_a820,
];

/// An object of `size` whose vtable (0x100 bytes) has `base + slot` in every slot.
pub(super) fn node_object(e: &mut Engine, size: u32, base: u32) -> u32 {
    let this = e.mem.alloc(size);
    let table = e.mem.alloc(0x100);
    for slot in (0..0x100).step_by(4) {
        e.mem.set_u32(table + slot, base + slot);
    }
    e.mem.set_u32(this, table);
    this
}

pub(super) fn ray_tree(e: &mut Engine, variant: u32) -> u32 {
    let root = node_object(e, 0x10, 0x7100_0000);
    let child = node_object(e, 0x10, 0x7200_0000);
    let node = if variant & 2 != 0 { 0 } else { root };
    const DISTANCE_TRAVELED: u32 = 0x18;
    const SECOND_DISTANCE: u32 = 256;
    let collision = e.mem.alloc(DISTANCE_TRAVELED + 4);
    let distance = if variant & SECOND_DISTANCE != 0 {
        2.0
    } else {
        1.0
    };
    e.mem.set_f32(collision + DISTANCE_TRAVELED, distance);
    e.register_double(0x0043_b610, move |_, a| Ret {
        eax: if a[0] == child { collision } else { 0 },
        ..Ret::default()
    });
    let body = node_object(e, 0x10, 0x7300_0000);
    e.register_double(0x006f_a820, move |_, _| Ret {
        eax: body,
        ..Ret::default()
    });
    e.register(0x004a_e6a0, |_, _| Ret {
        eax: 0x5a00,
        ..Ret::default()
    });
    e.register(0x0043_b4f0, |_, a| Ret {
        eax: a[1],
        ..Ret::default()
    });
    e.register_double(0x0043_b4d0, move |_, _| Ret {
        eax: if variant & 4 != 0 { 7 } else { 8 },
        ..Ret::default()
    });
    e.register_double(0x0062_40b0, move |_, _| Ret {
        eax: if variant & 8 != 0 {
            0x12
        } else if variant & 16 != 0 {
            0x13
        } else if variant & 32 != 0 {
            1
        } else {
            2
        },
        ..Ret::default()
    });
    e.register(0x7100_000c, |_, _| Ret {
        eax: 0x1c00,
        ..Ret::default()
    });
    e.register(0x7200_000c, |_, _| Ret::default());
    e.register(0x0043_b480, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0043_b4a0, move |_, _| Ret {
        eax: child,
        ..Ret::default()
    });
    e.register(0x0045_bb20, |_, a| Ret {
        eax: a[1],
        ..Ret::default()
    });
    e.register(0x0043_9e90, |_, a| Ret {
        eax: a[1],
        ..Ret::default()
    });
    e.register_double(0x0063_2ca0, |_, _| Ret::default());
    e.register_double(0x0063_2c30, |_, _| Ret::default());
    for address in [0x004a_3e00, 0x004a_3d20, 0x0056_ded0, 0x00c7_f690] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x7300_00f4, |_, _| Ret::default());
    e.register_double(0x0043_b300, move |_, a| Ret {
        eax: u32::from(
            (variant & 64 != 0 && a[0] == 0x0126_7e64)
                || (variant & 128 != 0 && a[0] == 0x0126_83c8),
        ),
        ..Ret::default()
    });
    e.register(0x0046_1130, |_, _| Ret {
        eax: 0x7070,
        ..Ret::default()
    });
    for address in [
        0x0056_df80,
        0x0063_2b40,
        0x00cb_2d90,
        0x004a_3f10,
        0x00cb_2240,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x0043_6aa0, |_, _| Ret {
        eax: 0x0e00,
        ..Ret::default()
    });
    e.register(0x0089_1170, |_, _| Ret {
        eax: 0x0e01,
        ..Ret::default()
    });
    e.register(0x004a_e750, |_, _| Ret {
        eax: 0x5a01,
        ..Ret::default()
    });
    e.register_double(0x0063_2c60, |e, a| {
        e.mem.set_f32(a[0] + 0x10, 0.25);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(0x0056_09f0, move |_, _| Ret {
        eax: u32::from(variant & 512 == 0),
        ..Ret::default()
    });
    node
}
