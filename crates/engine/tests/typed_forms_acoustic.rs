use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::{
    ai, ai_queries, forms::acoustic, interface, magic, multibound, sky, task_queue,
};

trait AcousticDiff {
    fn fields(self) -> Diff;
}
impl AcousticDiff for Diff {
    fn fields(self) -> Diff {
        self.family(&leaf::LEAVES)
            .family(&ai::AI)
            .family(&ai_queries::AI_QUERIES)
            .family(&interface::INTERFACE)
            .family(&magic::MAGIC)
            .family(&multibound::MULTIBOUND)
            .family(&sky::SKY)
            .family(&task_queue::TASK_QUEUE)
    }
}

fn pair(e: &mut Engine, case: u32) -> Vec<u32> {
    let space = e.mem.alloc(0x54);
    let other = e.mem.alloc(0x54);
    for offset in (0x30..=0x50).step_by(4) {
        e.mem.set_u32(space + offset, offset + 0x100);
        e.mem
            .set_u32(other + offset, offset + 0x100 + u32::from(case == offset));
    }
    e.register(0x00ec_43fb, |_, a| a[0].into_ret());
    e.register_double(0x0048_5270, move |_, _| (case == 1).into_ret());
    e.register(0x0048_51b0, |_, _| Ret::default());
    vec![space, if case == 0 { 0 } else { other }]
}

#[test]
fn acoustic_comparison_stops_at_first_difference() {
    Diff::new(entry!(0x0058_a220,acoustic::differs(Ptr,u32)->bool))
        .fields()
        .goes_by_address(&[0x00ec_43fb, 0x0048_5270])
        .inputs(&[Input::Of(&[
            0, 1, 2, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50,
        ])])
        .setup(|e, c| pair(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn acoustic_copy_preserves_raw_interior_byte() {
    Diff::new(entry!(0x0058_a120, acoustic::copy(Ptr, u32)))
        .fields()
        .goes_by_address(&[0x00ec_43fb, 0x0058_e430, 0x0058_9f50, 0x0048_51b0])
        .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| {
            let objects = pair(e, c.word(0));
            if objects[1] != 0 {
                e.mem.set_u8(objects[1] + 0x30, c.word(0) as u8);
                for offset in (0x34..=0x50).step_by(4) {
                    e.mem.set_u32(objects[0] + offset, 0);
                }
            }
            objects
        })
        .run()
        .assert_same();
}

#[test]
fn acoustic_save_emits_five_sounds_and_optional_region() {
    Diff::new(entry!(0x0058_9f70, acoustic::save(Ptr)))
        .fields()
        .goes_by_address(&[0x0048_55a0, 0x0048_5910, 0x0048_5680])
        .inputs(&[Input::Of(&[0, 0x15, 0x2a, 0x3f]), Input::Of(&[0, 2])])
        .setup(|e, c| {
            let space = e.mem.alloc(0x54);
            for index in 0..6 {
                if c.word(0) & (1 << index) != 0 {
                    let form = e.mem.alloc(16);
                    e.mem.set_u32(form + 12, 0x800 + index);
                    e.mem.set_u32(space + 0x34 + index * 4, form);
                }
            }
            e.mem.set_u32(space + 0x4c, 19);
            e.mem.set_u32(space + 0x50, 81);
            e.mem.set_u8(space + 0x30, c.word(1) as u8);
            for address in [0x0048_55a0, 0x0048_5910, 0x0048_5680] {
                e.register(address, |_, _| Ret::default());
            }
            vec![space]
        })
        .run()
        .assert_same();
}

#[test]
fn acoustic_load_repeated_sounds_short_reads_and_unknown_chunks() {
    const TAGS: [&[u8; 4]; 13] = [
        b"EDID", b"OBND", b"INAM", b"SNAM", b"SNAM", b"SNAM", b"SNAM", b"SNAM", b"SNAM", b"ANAM",
        b"WNAM", b"RDAT", b"XXXX",
    ];
    Diff::new(entry!(0x0058_9d30,acoustic::load(Ptr,Ptr)->bool))
        .fields()
        .goes_by_address(&[
            0x0048_5110,
            0x0048_4ab0,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0047_27f0,
            0x0047_26f0,
            0x0058_9f50,
        ])
        .inputs(&[Input::Of(&[0, 3, 8, 13]), Input::Flag])
        .setup(|e, c| {
            let space = e.mem.alloc(0x54);
            let vt = e.mem.alloc(0x138);
            e.mem.set_u32(space, vt);
            e.mem.set_u32(vt + 0xe0, 0x0650_0100);
            e.mem.set_u32(vt + 0x134, 0x0650_0104);
            for address in [0x0048_5110, 0x0048_4ab0, 0x0650_0100, 0x0650_0104] {
                e.register(address, |_, _| Ret::default());
            }
            let file = e.mem.alloc(12);
            e.mem.set_u32(file + 4, c.word(0));
            e.mem.set_u32(file + 8, c.word(1));
            e.register(0x0047_26b0, |e, a| {
                let i = e.mem.u32(a[0]);
                if i >= e.mem.u32(a[0] + 4) {
                    return 0u32.into_ret();
                }
                u32::from_le_bytes(*TAGS[i as usize]).into_ret()
            });
            e.register(0x0047_26f0, |e, a| {
                let i = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], i);
                (i < e.mem.u32(a[0] + 4)).into_ret()
            });
            e.register(0x0040_1660, |_, _| 8u32.into_ret());
            e.register(0x0047_2890, |e, a| {
                assert_eq!(a[2], 0x200);
                e.mem.set_u32(a[1], 0x0063_6261);
                true.into_ret()
            });
            e.register(0x0047_27f0, |e, a| {
                let i = e.mem.u32(a[0]);
                if e.mem.u32(a[0] + 8) != 0 && matches!(i, 9 | 11) {
                    e.mem.set_u8(a[1], 0xaa);
                } else {
                    e.mem.set_u32(a[1], 0x1234_0000 + i);
                }
                true.into_ret()
            });
            vec![space, file]
        })
        .run()
        .assert_same();
}
