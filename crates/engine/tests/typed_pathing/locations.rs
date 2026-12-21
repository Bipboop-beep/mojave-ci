use engine_core::{
    entry,
    typed::diff::{Case, Diff, Input},
    Engine, Ptr, Ret,
};
use engine_typed::pathing::{layout::SimpleArray, locations as loc, PATHING};

trait ArrayCases {
    fn array_cases(self) -> Diff;
}
impl ArrayCases for Diff {
    fn array_cases(self) -> Diff {
        self.family_with_doubles(&PATHING)
            .goes_by_address(&[0x0043_8b90, 0x009a_3910, 0x0086_9600, 0x0040_1020])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 3, 4]),
                Input::Of(&[0, 1, 0x80]),
            ])
    }
}
fn array(e: &mut Engine, c: &Case) -> u32 {
    let array = e.mem.alloc(0x14);
    let table = e.mem.alloc(8);
    let old = e.mem.alloc(0x28 * 16);
    let fresh = e.mem.alloc(0x28 * 16);
    e.mem.set_u32(array, table);
    e.mem.set_u32(table + 4, 0x0320_0100);
    e.mem.set_u32(array + 4, old);
    e.mem.set_u32(array + 8, 4);
    e.mem
        .set_u32(array + 12, if c.word(0) == 0 { 4 } else { 16 });
    for i in 0..4 {
        e.mem.set_u32(old + 40 * i, 0x100 + i);
    }
    for (addr, answer) in [
        (0x0320_0100, fresh),
        (0x0040_1020, 0x1234),
        (0x00aa_42e0, 0x5678),
        (0x009a_3910, 8),
        (0x0086_9600, 8),
    ] {
        e.register_double(addr, move |_, _| Ret {
            eax: answer,
            ..Ret::default()
        });
    }
    for addr in [
        0x006c_f1b0,
        0x006d_00a0,
        0x006a_c070,
        0x006a_8500,
        0x006a_c010,
        0x006c_f180,
        0x006a_bfc0,
        0x006d_0140,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0069_28a0, |e, a| {
        let data: Vec<_> = (0..a[3]).map(|i| e.mem.u32(a[2] + 40 * i)).collect();
        for (i, value) in data.into_iter().enumerate() {
            e.mem.set_u32(a[1] + 40 * i as u32, value);
        }
        Ret::default()
    });
    e.register_double(0x006d_cce0, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    array
}
#[test]
fn insert_location() {
    Diff::new(entry!(
        0x006f_28a0,
        loc::insert_location(Ptr<SimpleArray>, u32, Ptr)
    ))
    .array_cases()
    .setup(|e, c| {
        let base = array(e, c);
        let item = e.mem.alloc(40);
        e.mem.set_u32(item, 0xdead_beef);
        vec![base, c.word(1), item]
    })
    .run()
    .assert_same();
}
#[test]
fn remove_locations() {
    Diff::new(entry!(
        0x006f_29e0,
        loc::remove_locations(Ptr<SimpleArray>, u32, u32, u8)
    ))
    .array_cases()
    .setup(|e, c| {
        let count = c.word(1);
        vec![array(e, c), c.word(0).min(4 - count), count, c.word(2)]
    })
    .run()
    .assert_same();
}
#[test]
fn construct_scratch() {
    Diff::new(entry!(
        0x006f_2b30,
        loc::construct_scratch(Ptr<SimpleArray>) -> Ptr<SimpleArray>
    ))
    .array_cases()
    .setup(|e, c| vec![array(e, c)])
    .run()
    .assert_same();
}
#[test]
fn destroy_scratch() {
    Diff::new(entry!(0x006f_2bb0, loc::destroy_scratch(Ptr<SimpleArray>)))
        .array_cases()
        .setup(|e, c| vec![array(e, c)])
        .run()
        .assert_same();
}

#[test]
fn construct_smoother() {
    Diff::new(entry!(0x006e_d100,loc::construct_smoother(Ptr)->Ptr))
        .array_cases()
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, c| {
            array(e, c);
            e.map(0x0101_e000, 4096);
            e.mem.set_u32(
                0x0101_e340,
                [0x8000_0000, 0x3f80_0001, 0x7f80_0001, 0xffc0_1234][c.word(0) as usize],
            );
            for address in [0x00aa_53f0, 0x006f_2630, 0x006f_2750, 0x006f_2510] {
                e.register_double(address, |_, _| Ret::default());
            }
            vec![e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
}
