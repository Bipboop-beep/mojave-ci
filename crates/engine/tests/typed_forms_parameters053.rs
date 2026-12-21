use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::parameters;
const CASES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
fn command(e: &mut Engine, mode: u32) -> u32 {
    if mode == 0 {
        return 0;
    }
    let data = e.mem.alloc(16);
    let opcode = if mode == 1 { 0x198u16 } else { 2 };
    let entry = e.script_tables().start + 0x28 * u32::from(opcode);
    e.map(entry, 0x28);
    e.map(0x0118_cdd0, 0x100);
    let list = e.mem.alloc(36);
    e.mem.set_u16(data, opcode);
    e.mem.set_u16(entry + 0x12, if mode == 2 { 0 } else { 3 });
    e.mem.set_u32(entry + 0x14, list);
    for (index, kind) in [(0, 3), (1, 0x16), (2, 0xb)] {
        e.mem.set_u32(list + 12 * index + 4, kind);
        e.mem.set_u32(
            data + 4 + 4 * index,
            if mode == 3 { 0 } else { 0x120 + index },
        );
        let row = 0x0118_cdd0 + kind * 8;
        e.mem.set_u32(row, kind);
        e.mem.set_u8(row + 5, if kind == 0x16 { 0 } else { 0x80 });
    }
    data
}
#[test]
fn command_count_uses_the_active_opcode_table() {
    Diff::new(entry!(0x0068_2270,parameters::parameter_count(Ptr)->u32))
        .inputs(&[CASES])
        .setup(|e, c| vec![command(e, c.word(0))])
        .run()
        .assert_same();
}
const INDICES: Input = Input::Of(&[0, 1, 2, 3, u32::MAX]);
#[test]
fn form_parameters_preserve_flag_bytes_and_special_opcode_dispatch() {
    Diff::new(entry!(0x0068_22a0,parameters::form_parameter(Ptr,u32)->u8))
        .goes_by_address(&[0x0068_2270, 0x0059_4d60])
        .inputs(&[CASES, INDICES])
        .setup(|e, c| {
            let data = command(e, c.word(0));
            e.register_double(0x0059_4d60, |_, a| (0x180 | (a[1] & 1)).into_ret());
            vec![data, c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn variable_parameters_match_type_22_only_in_range() {
    Diff::new(entry!(0x0068_2380,parameters::variable_parameter(Ptr,u32)->u8))
        .goes_by_address(&[0x0068_2270])
        .inputs(&[CASES, INDICES])
        .setup(|e, c| vec![command(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}
#[test]
fn resolve_forms_and_check_the_previous_scripts_variable() {
    const HELPERS: &[u32] = &[
        0x0068_2270,
        0x0068_22a0,
        0x0068_2380,
        0x0048_4e60,
        0x0048_5d50,
        0x0048_39c0,
        0x00ec_43fb,
        0x0068_23d0,
        0x005a_bed0,
        0x0040_37b0,
        0x0040_37d0,
    ];
    Diff::new(entry!(0x0068_1fb0, parameters::init_parameters(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(HELPERS)
        .inputs(&[CASES])
        .setup(|e, c| {
            let mode = c.word(0);
            let data = command(e, mode);
            let owner = e.mem.alloc(4);
            let script = e.mem.alloc(4);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(script, table);
            e.mem.set_u32(table + 0x90, 0x00ab_0090);
            e.mem.set_u32(table + 0x130, 0x00ab_0130);
            e.register_double(0x00ab_0090, |e, a| {
                e.mem.set_u32(a[1], 0x1234);
                Ret::default()
            });
            e.register_double(0x00ab_0130, |_, _| 0x789u32.into_ret());
            for addr in [0x0048_4e60, 0x0040_37b0, 0x0040_37d0, 0x005b_5e40] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0048_5d50, |e, a| {
                let v = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], v | 0x1000000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                if mode == 4 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                assert_eq!(a[3], 0x0118_3140);
                if mode == 5 { 0u32 } else { 0x3333 }.into_ret()
            });
            e.register_double(0x0068_23d0, move |_, a| {
                assert_eq!(a[0], 0);
                if mode == 6 { 0 } else { script }.into_ret()
            });
            e.register_double(0x005a_bed0, move |_, _| u32::from(mode == 7).into_ret());
            vec![if mode == 1 { 0 } else { owner }, data]
        })
        .run()
        .assert_same();
}
