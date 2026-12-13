use engine_core::typed::{
    diff::{Case, Diff, Input},
    leaf,
};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::pathing::{
    layout::NavMeshGrid,
    path_messages::{self, MeshRecord},
};

const WORD: u32 = 4;
const PAGE: u32 = 0x1000;
const AREA: u32 = 3 * PAGE;
const TASK_INDEX: u32 = 0x1480;
const COMPLETIONS: u32 = 0xc10;
const PENDING: u32 = 0xc50;
const REMOVED: u32 = 0x1064;
const STATE: u32 = 0xc24;
const CANCEL_KEY: u32 = 0x1234_5678;
const REQUEST: u32 = 0x18;
const LISTENER: u32 = 0x60;
const NAV_MESH: u32 = 0x54;
const BOUNDS: u32 = 0x58;
const ADJACENT: u32 = 0x24;
const PREFERRED: u32 = 0x34;
const DOORS: u32 = 0x44;
const TASK_REQUESTS: u32 = 0x40;
const TASK_RESULTS: u32 = 0x50;
const KIND: u32 = 0x20;
const GRID_DATA: u32 = 0x24;
const LINK_COUNT: u32 = 0xc;
const HEAD: u32 = 0x10;
const TABLE_BYTES: u32 = 0x100;
const PATH_LISTENER: u32 = 0x011d_6e5c;
const TES: u32 = 0x011d_ea10;
const QUEUE_POP: u32 = 0x0370_1010;
const TASK_INSERT: u32 = 0x0370_2010;
const TASK_REMOVE: u32 = 0x0370_2014;
const OBJECT_EVENT: u32 = 0x0370_3000;
const INPUTS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
const DOUBLES: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1080,
    0x0040_1460,
    0x0040_1680,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_7a90,
    0x0040_fba0,
    0x0040_fbf0,
    0x0043_d410,
    0x0044_9f80,
    0x0044_c480,
    0x0044_c640,
    0x0044_d240,
    0x0044_dee0,
    0x0044_f3e0,
    0x0044_fae0,
    0x0044_fb00,
    0x0045_37b0,
    0x0045_38a0,
    0x0045_38c0,
    0x0045_af00,
    0x0045_cec0,
    0x0048_3630,
    0x0048_3710,
    0x0048_39c0,
    0x0048_5d50,
    0x005b_5e40,
    0x005d_c980,
    0x005e_04f0,
    0x0060_d4b0,
    0x0063_3c90,
    0x0068_efb0,
    0x0069_1800,
    0x0069_3d70,
    0x0069_af10,
    0x0069_b240,
    0x0069_bcf0,
    0x0069_cc80,
    0x006a_7b10,
    0x006a_7bc0,
    0x006b_4850,
    0x006b_6b20,
    0x006b_7fd0,
    0x006b_80d0,
    0x006b_f8f0,
    0x006c_08e0,
    0x006c_09d0,
    0x006c_5e40,
    0x006c_5e70,
    0x006c_5ec0,
    0x006c_7850,
    0x006c_9900,
    0x006d_3100,
    0x006e_5330,
    0x006e_5cc0,
    0x006e_9c00,
    0x006e_9f60,
    0x006e_9f90,
    0x006e_a350,
    0x006e_a490,
    0x006e_a9d0,
    0x006e_abe0,
    0x006e_ac40,
    0x006e_b670,
    0x006e_bda0,
    0x006e_bdc0,
    0x006e_bde0,
    0x006e_be90,
    0x006e_bec0,
    0x006e_bee0,
    0x006e_bf10,
    0x006e_bf30,
    0x006e_bf60,
    0x006e_bf90,
    0x006e_bfb0,
    0x006e_c1c0,
    0x006e_c1e0,
    0x006e_c390,
    0x006e_c410,
    0x006e_c660,
    0x006e_c870,
    0x006e_c970,
    0x006e_cb40,
    0x006e_cb70,
    0x006e_cc40,
    0x006e_cc70,
    0x006e_cce0,
    0x006e_cd40,
    0x006e_cd60,
    0x006e_ce00,
    0x006e_d040,
    0x006f_2290,
    0x0086_4980,
    0x0086_5e50,
    0x0087_ac00,
    0x0087_ac60,
    0x0087_ad50,
    0x008c_7aa0,
    0x0096_a2d0,
    0x00a5_9c60,
    0x00aa_5fc0,
    0x00aa_6060,
    0x00aa_6220,
    0x00aa_62e0,
    0x00b0_0ec0,
    0x00ec_5fce,
    0x00ec_782f,
];
const INDIRECT: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1080,
    0x0040_1460,
    0x0040_1680,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_7a90,
    0x0040_fba0,
    0x0040_fbf0,
    0x0043_d410,
    0x0044_9f80,
    0x0044_c480,
    0x0044_c640,
    0x0044_d240,
    0x0044_dee0,
    0x0044_f3e0,
    0x0044_fae0,
    0x0044_fb00,
    0x0045_37b0,
    0x0045_38a0,
    0x0045_38c0,
    0x0045_af00,
    0x0045_cec0,
    0x0048_3630,
    0x0048_3710,
    0x0048_39c0,
    0x0048_5d50,
    0x005b_5e40,
    0x005d_c980,
    0x005e_04f0,
    0x0060_d4b0,
    0x0063_3c90,
    0x0068_efb0,
    0x0069_1800,
    0x0069_3d70,
    0x0069_af10,
    0x0069_b240,
    0x0069_bcf0,
    0x0069_cc80,
    0x0069_dee0,
    0x0069_df10,
    0x006a_7b10,
    0x006a_7bc0,
    0x006a_8b40,
    0x006b_4790,
    0x006b_4850,
    0x006b_5d00,
    0x006b_6b20,
    0x006b_7fd0,
    0x006b_80d0,
    0x006b_f8f0,
    0x006c_08e0,
    0x006c_09d0,
    0x006c_5e40,
    0x006c_5e70,
    0x006c_5ec0,
    0x006c_75f0,
    0x006c_7610,
    0x006c_7850,
    0x006c_9900,
    0x006d_3100,
    0x006e_5330,
    0x006e_5cc0,
    0x006e_9c00,
    0x006e_9cc0,
    0x006e_9db0,
    0x006e_9f60,
    0x006e_9f90,
    0x006e_a350,
    0x006e_a490,
    0x006e_a9d0,
    0x006e_aa30,
    0x006e_ab30,
    0x006e_abe0,
    0x006e_ac40,
    0x006e_ae40,
    0x006e_b440,
    0x006e_b670,
    0x006e_b6b0,
    0x006e_b890,
    0x006e_bd30,
    0x006e_bda0,
    0x006e_bdc0,
    0x006e_bde0,
    0x006e_be90,
    0x006e_bec0,
    0x006e_bee0,
    0x006e_bf10,
    0x006e_bf30,
    0x006e_bf60,
    0x006e_bf90,
    0x006e_bfb0,
    0x006e_c000,
    0x006e_c090,
    0x006e_c130,
    0x006e_c1c0,
    0x006e_c1e0,
    0x006e_c340,
    0x006e_c390,
    0x006e_c3f0,
    0x006e_c410,
    0x006e_c660,
    0x006e_c870,
    0x006e_c970,
    0x006e_cb40,
    0x006e_cb70,
    0x006e_cc40,
    0x006e_cc70,
    0x006e_cce0,
    0x006e_cd40,
    0x006e_cd60,
    0x006e_ce00,
    0x006e_d040,
    0x006f_2290,
    0x0080_0190,
    0x0086_4980,
    0x0086_5e50,
    0x0087_ac00,
    0x0087_ac60,
    0x0087_ad50,
    0x008c_7aa0,
    0x0096_a2d0,
    0x00a5_9c60,
    0x00aa_5fc0,
    0x00aa_6060,
    0x00aa_6220,
    0x00aa_62e0,
    0x00b0_0ec0,
    0x00ec_5fce,
    0x00ec_782f,
];

fn block(e: &mut Engine) -> u32 {
    let area = e.mem.alloc(AREA);
    e.mem.set_u32(area, 0xdead_beef);
    area
}

fn table(e: &mut Engine, method: u32) -> u32 {
    let methods = e.mem.alloc(TABLE_BYTES);
    for offset in (0..TABLE_BYTES).step_by(WORD as usize) {
        e.mem.set_u32(methods + offset, method);
    }
    methods
}

fn put_slots(e: &mut Engine, head: u32, count: u32, first: u32, second: u32) {
    let slots = e.mem.alloc(4 * WORD);
    e.mem.set_u32(slots, first);
    e.mem.set_u32(slots + WORD, second);
    e.mem.set_u32(head + WORD, slots);
    e.mem.set_u32(head + 2 * WORD, count);
    e.mem.set_u32(head + 3 * WORD, 4);
}

fn path_manager(e: &mut Engine, manager: u32, task: u32, seed: u32) {
    const REMOVE: u32 = 0x14;
    const INSERT: u32 = 0x10;
    let queue = table(e, QUEUE_POP);
    for offset in [COMPLETIONS, PENDING, REMOVED] {
        e.mem.set_u32(manager + offset, queue);
    }
    let tasks = table(e, TASK_INSERT);
    e.mem.set_u32(manager + TASK_INDEX, tasks);
    e.mem.set_u32(tasks + REMOVE, TASK_REMOVE);
    e.mem
        .set_u32(manager + STATE, [0, 1, 1, 3][seed as usize % 4]);
    let mut popped = [0u32; 3];
    e.register(QUEUE_POP, move |e, a| {
        let i = match a[0] - manager {
            COMPLETIONS => 0,
            PENDING => 1,
            REMOVED => 2,
            _ => unreachable!(),
        };
        let success = popped[i] < seed % 3;
        if success {
            if i == 0 {
                e.mem.set_u32(a[1], (popped[i] + seed) % 3);
                e.mem.set_u32(a[1] + WORD, task);
            } else {
                e.mem.set_u32(a[1], task);
            }
            popped[i] += 1;
        }
        Ret {
            eax: u32::from(success),
            ..Ret::default()
        }
    });
    e.register(TASK_INSERT, move |e, a| {
        if seed == 5 {
            e.mem.set_u32(a[2], 0);
        }
        Ret {
            eax: INSERT,
            ..Ret::default()
        }
    });
    e.register(TASK_REMOVE, |_, _| Ret::default());
}

fn work_list(e: &mut Engine, this: u32, owner: u32, seed: u32) {
    let first = block(e);
    let next = block(e);
    e.mem.set_u32(first + WORD, next);
    e.mem.set_u32(next + WORD, 0);
    e.mem.set_u32(this, owner);
    e.mem
        .set_u32(this + LINK_COUNT, if seed == 0 { 0 } else { 2 });
    e.mem
        .set_u32(this + HEAD, if seed == 0 { 0 } else { first });
    let keep = e.mem.alloc(2 * WORD);
    e.mem.set_u32(owner + HEAD, keep);
    e.mem.set_u32(keep, if seed & 1 == 0 { first } else { 0 });
    e.mem
        .set_u32(keep + WORD, if seed & 2 == 0 { next } else { 0 });
}

fn portal(e: &mut Engine, bytes: u32, seed: u32) {
    const LIST_WORDS: u32 = 3;
    let count = if seed == 0 { 0 } else { 2 };
    for group in 0..3 {
        let start = bytes + group * LIST_WORDS * WORD;
        e.mem.set_u32(start, count);
        e.mem.set_u32(start + WORD, 0);
        e.mem.set_u32(start + 2 * WORD, CANCEL_KEY + group);
    }
}

fn doubles(e: &mut Engine, task: u32, referent: u32, table: u32, seed: u32) {
    let cancel_data = block(e);
    e.mem.set_u32(
        cancel_data + WORD,
        if seed & 1 == 0 {
            CANCEL_KEY
        } else {
            CANCEL_KEY + 1
        },
    );
    for &address in DOUBLES {
        let mut calls = 0;
        e.register_double(address, move |e, a| {
            calls += 1;
            let response = match address {
                0x0040_1000 => {
                    if seed == 0 && matches!(a[0], 0x14c0 | 0x80 | 0x38) {
                        0
                    } else {
                        let fresh = block(e);
                        e.mem.set_u32(fresh, table);
                        fresh
                    }
                }
                0x0040_1460 => {
                    for offset in (0..a[2]).step_by(WORD as usize) {
                        let value = e.mem.u32(a[1] + offset);
                        e.mem.set_u32(a[0] + offset, value);
                    }
                    a[0]
                }
                0x0044_f3e0 => u32::from(calls == 1),
                0x006e_cd40 => {
                    e.mem.set_u32(a[0] + WORD, a[1]);
                    a[0]
                }
                0x006e_c390 => u32::from(calls <= seed % 3),
                0x006e_bde0 => u32::from(calls > seed % 3),
                0x0044_c640 => {
                    e.mem.set_u32(a[2], task);
                    e.mem.set_u32(a[3], task);
                    u32::from(seed != 1)
                }
                0x006c_9900 => cancel_data,
                0x006e_a350 => {
                    if seed == 5 {
                        11
                    } else {
                        3
                    }
                }
                0x006e_a490 => u32::from(seed > 3),
                0x005d_c980 => u32::from(seed > 2),
                0x006e_bf30 => {
                    let word = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0], word);
                    a[0]
                }
                0x006e_cd60 => {
                    e.mem.set_u32(a[1], referent);
                    seed & 1
                }
                0x0069_b240 => {
                    if seed & 1 == 0 {
                        u32::MAX
                    } else {
                        2
                    }
                }
                0x0086_4980 => {
                    if a[2] == 1 {
                        e.mem.set_u8(a[1], (seed % 3) as u8);
                    } else {
                        e.mem.set_u32(a[1], calls + CANCEL_KEY);
                    }
                    0
                }
                0x0048_39c0 => {
                    if a[0] == 0 {
                        0
                    } else {
                        referent
                    }
                }
                0x006b_f8f0 => {
                    let slots = e.mem.u32(a[0] + WORD);
                    let after = e.mem.u32(slots + WORD);
                    e.mem.set_u32(slots, after);
                    1
                }
                0x0069_3d70 | 0x0045_af00 | 0x0045_37b0 | 0x0044_9f80 => referent,
                0x0069_bcf0 => a[0],
                0x0068_efb0 => a[0].rotate_left(11),
                _ => seed & 1,
            };
            Ret {
                eax: response,
                ..Ret::default()
            }
        });
    }
}

#[derive(Clone, Copy)]
enum Arg {
    OptionalManager,
    Destination,
    Edge,
    Flags,
    Grid,
    Index,
    Info,
    Key,
    Manager,
    Object,
    Other,
    Owner,
    Portal,
    Record,
    Source,
    Task,
    Triangle,
    TriangleArray,
    Version,
    WorkList,
}

fn path_case(e: &mut Engine, c: &Case, args: &[Arg]) -> Vec<u32> {
    const DESTRUCT_COUNT: u32 = 3;
    let seed = c.word(0);
    let count = seed % 3;
    let object_table = table(e, OBJECT_EVENT);
    e.register(OBJECT_EVENT, |_, _| Ret::default());
    let owner = block(e);
    let manager = block(e);
    let task = block(e);
    let listener = block(e);
    let source = block(e);
    let other = block(e);
    let destination = block(e);
    for o in [task, listener, other, source, destination] {
        e.mem.set_u32(o, object_table);
    }
    for (address, value) in [(PATH_LISTENER, listener), (TES, other)] {
        e.map(address & !(PAGE - 1), PAGE);
        e.mem.set_u32(address, value);
    }
    e.mem.set_u32(owner, manager);
    e.mem.set_u32(source + WORD, 0xaa55_cc77);
    e.mem.set_u32(source + 2 * WORD, 0x3254_6987);
    e.mem.set_u32(task + REQUEST, CANCEL_KEY);
    e.mem.set_u32(task + LISTENER, listener);
    put_slots(e, task + TASK_REQUESTS, count, 0, other);
    put_slots(e, task + TASK_RESULTS, count, source, 0);
    path_manager(e, manager, task, seed);
    doubles(e, task, other, object_table, seed);
    args.iter()
        .map(|arg| match arg {
            Arg::Object => block(e),
            Arg::Owner => owner,
            Arg::OptionalManager => {
                if seed == 0 {
                    e.mem.set_u32(owner, 0);
                }
                owner
            }
            Arg::Manager => manager,
            Arg::WorkList => {
                let list = block(e);
                work_list(e, list, owner, seed);
                list
            }
            Arg::Info => {
                let info = block(e);
                e.mem
                    .set_u32(info + NAV_MESH, if seed & 1 == 0 { 0 } else { source });
                e.mem
                    .set_u32(info + BOUNDS, if seed & 2 == 0 { 0 } else { other });
                for offset in [ADJACENT, PREFERRED, DOORS] {
                    put_slots(e, info + offset, count, 0, CANCEL_KEY);
                }
                info
            }
            Arg::Task => task,
            Arg::TriangleArray => {
                let start = block(e);
                e.mem.set_u32(start, DESTRUCT_COUNT);
                start + WORD
            }
            Arg::Grid => {
                let grid = block(e);
                e.mem.set_u32(grid + GRID_DATA, other);
                grid
            }
            Arg::Record => {
                let r = block(e);
                e.mem.set_u32(r + KIND, count);
                r
            }
            Arg::Flags => seed | 0x8000_0000,
            Arg::Version => 10 + (seed & 1),
            Arg::Destination => {
                e.mem
                    .set_u32(destination + BOUNDS, if seed & 4 == 0 { 0 } else { task });
                destination
            }
            Arg::Portal => {
                let data = block(e);
                portal(e, data, seed);
                data
            }
            Arg::Edge => {
                e.mem
                    .set_u32(source, if seed & 2 == 0 { 0 } else { CANCEL_KEY });
                source
            }
            Arg::Key => CANCEL_KEY,
            Arg::Index => seed,
            Arg::Triangle => 0xaaaa_0123,
            Arg::Other => other,
            Arg::Source => source,
        })
        .collect()
}

#[test]
fn messages_delete_triangle_array() {
    Diff::new(entry!(0x0069_d9a0, path_messages::delete_triangle_array(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::TriangleArray, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_cell_includes_triangle() {
    Diff::new(entry!(
        0x0069_da10,
        path_messages::cell_includes_triangle(Ptr<NavMeshGrid>, u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Grid, Arg::Triangle, Arg::Index]))
    .run()
    .assert_same();
}

#[test]
fn messages_has_triangle_key() {
    Diff::new(entry!(0x0069_dee0, path_messages::has_triangle_key(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Key]))
        .run()
        .assert_same();
}

#[test]
fn messages_copy_triangle_cell() {
    Diff::new(entry!(0x0069_df10, path_messages::copy_triangle_cell(Ptr, Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Source]))
        .run()
        .assert_same();
}

#[test]
fn messages_copy_triangle_point() {
    Diff::new(entry!(0x0069_df60, path_messages::copy_triangle_point(Ptr, Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x0069_df10])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Source]))
        .run()
        .assert_same();
}

#[test]
fn messages_nav_mesh_triangle_edge_portal_load() {
    Diff::new(entry!(
        0x0069_dfd0,
        path_messages::nav_mesh_triangle_edge_portal_load(Ptr, u32, Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Index, Arg::Other, Arg::Edge]))
    .run()
    .assert_same();
}

#[test]
fn messages_new_close_point_search() {
    Diff::new(entry!(0x006a_8a80, path_messages::new_close_point_search(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_delete_close_point_search() {
    Diff::new(entry!(0x006a_8b10, path_messages::delete_close_point_search(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006a_8b40])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_destroy_close_point_search() {
    Diff::new(entry!(
        0x006a_8b40,
        path_messages::destroy_close_point_search(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}

#[test]
fn messages_destroy_mesh_info() {
    Diff::new(entry!(
        0x006b_4790,
        path_messages::destroy_mesh_info(Ptr<MeshRecord>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Info]))
    .run()
    .assert_same();
}

#[test]
fn messages_nav_mesh_info_set_from_portal_chunk() {
    Diff::new(entry!(
        0x006b_51a0,
        path_messages::nav_mesh_info_set_from_portal_chunk(Ptr<MeshRecord>, u32, Ptr, i32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Info, Arg::Portal, Arg::Other, Arg::Version]))
    .run()
    .assert_same();
}

#[test]
fn messages_nav_mesh_info_init_door_pointers() {
    Diff::new(entry!(
        0x006b_5490,
        path_messages::nav_mesh_info_init_door_pointers(Ptr<MeshRecord>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Info]))
    .run()
    .assert_same();
}

#[test]
fn messages_bounds_array_count() {
    Diff::new(entry!(0x006b_5a90, path_messages::bounds_array_count(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_copy_mesh_info() {
    Diff::new(entry!(0x006b_5ab0, path_messages::copy_mesh_info(Ptr, Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Info, Arg::Destination]))
        .run()
        .assert_same();
}

#[test]
fn messages_delete_info_map() {
    Diff::new(entry!(0x006b_5cd0, path_messages::delete_info_map(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006b_5d00])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_destroy_info_map() {
    Diff::new(entry!(0x006b_5d00, path_messages::destroy_info_map(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_nav_mesh_info_destructor() {
    Diff::new(entry!(
        0x006b_6390,
        path_messages::nav_mesh_info_destructor(Ptr<MeshRecord>, u32) -> Ptr<MeshRecord>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x006b_4790])
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Info, Arg::Flags]))
    .run()
    .assert_same();
}

#[test]
fn messages_delete_work_list() {
    Diff::new(entry!(0x006c_75c0, path_messages::delete_work_list(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006c_75f0, 0x006c_7610])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::WorkList, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_clear_work_list() {
    Diff::new(entry!(0x006c_75f0, path_messages::clear_work_list(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006c_7610])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::WorkList]))
        .run()
        .assert_same();
}

#[test]
fn messages_prune_work_list() {
    Diff::new(entry!(0x006c_7610, path_messages::prune_work_list(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::WorkList]))
        .run()
        .assert_same();
}

#[test]
fn messages_save_path_record() {
    Diff::new(entry!(
        0x006d_c890,
        path_messages::save_path_record(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Record, Arg::Other]))
    .run()
    .assert_same();
}

#[test]
fn messages_load_path_record() {
    Diff::new(entry!(
        0x006d_c910,
        path_messages::load_path_record(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Record, Arg::Other]))
    .run()
    .assert_same();
}

#[test]
fn messages_actor_pathing_message_construct() {
    Diff::new(entry!(0x006e_9bd0, path_messages::actor_pathing_message_construct(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_pathing_task_data_construct() {
    Diff::new(
        entry!(0x006e_9cc0, path_messages::pathing_task_data_construct(Ptr, u32, u32) -> Ptr),
    )
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x006e_9db0])
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Other, Arg::Source]))
    .run()
    .assert_same();
}

#[test]
fn messages_assign_task_data() {
    Diff::new(entry!(
        0x006e_9db0,
        path_messages::assign_task_data(Ptr, Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Other, Arg::Source]))
    .run()
    .assert_same();
}

#[test]
fn messages_release_task_data() {
    Diff::new(entry!(0x006e_9e20, path_messages::release_task_data(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Task]))
        .run()
        .assert_same();
}

#[test]
fn messages_path_manager_impl_construct() {
    Diff::new(entry!(0x006e_aa30, path_messages::path_manager_impl_construct(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_path_manager_impl_destruct() {
    Diff::new(entry!(
        0x006e_ab30,
        path_messages::path_manager_impl_destruct(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}

#[test]
fn messages_submit_task() {
    Diff::new(entry!(0x006e_ac70, path_messages::submit_task(Ptr, u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_9cc0, 0x006e_9db0])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Manager, Arg::Other, Arg::Source]))
        .run()
        .assert_same();
}

#[test]
fn messages_update_requests() {
    Diff::new(entry!(0x006e_ae40, path_messages::update_requests(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Manager]))
        .run()
        .assert_same();
}

#[test]
fn messages_cancel_requests() {
    Diff::new(entry!(0x006e_b440, path_messages::cancel_requests(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Manager]))
        .run()
        .assert_same();
}

#[test]
fn messages_clear_task_matches() {
    Diff::new(entry!(
        0x006e_b6b0,
        path_messages::clear_task_matches(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Manager, Arg::Key]))
    .run()
    .assert_same();
}

#[test]
fn messages_delete_manager_impl() {
    Diff::new(entry!(0x006e_b890, path_messages::delete_manager_impl(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_ab30])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_initialize_manager() {
    Diff::new(entry!(0x006e_b8c0, path_messages::initialize_manager(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_aa30])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_stop_manager() {
    Diff::new(entry!(0x006e_b980, path_messages::stop_manager(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_ab30, 0x006e_b890])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::OptionalManager]))
        .run()
        .assert_same();
}

#[test]
fn messages_update_manager() {
    Diff::new(entry!(0x006e_bc50, path_messages::update_manager(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_ae40])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Owner]))
        .run()
        .assert_same();
}

#[test]
fn messages_cancel_manager() {
    Diff::new(entry!(0x006e_bcf0, path_messages::cancel_manager(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_b440])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Owner]))
        .run()
        .assert_same();
}

#[test]
fn messages_clear_request_references() {
    Diff::new(entry!(
        0x006e_bd10,
        path_messages::clear_request_references(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x006e_b6b0])
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Owner, Arg::Key]))
    .run()
    .assert_same();
}

#[test]
fn messages_destroy_message_pool() {
    Diff::new(entry!(
        0x006e_bd30,
        path_messages::destroy_message_pool(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}

#[test]
fn messages_delete_message_pool() {
    Diff::new(entry!(0x006e_be00, path_messages::delete_message_pool(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x006e_bd30])
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_new_message_pool() {
    Diff::new(entry!(0x006e_c000, path_messages::new_message_pool(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_new_linked_queue() {
    Diff::new(entry!(0x006e_c090, path_messages::new_linked_queue(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Other]))
        .run()
        .assert_same();
}

#[test]
fn messages_destroy_linked_queue() {
    Diff::new(entry!(
        0x006e_c130,
        path_messages::destroy_linked_queue(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}

#[test]
fn messages_delete_queue_base() {
    Diff::new(entry!(0x006e_c230, path_messages::delete_queue_base(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
        .run()
        .assert_same();
}

#[test]
fn messages_new_static_queue() {
    Diff::new(entry!(0x006e_c340, path_messages::new_static_queue(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Object]))
        .run()
        .assert_same();
}

#[test]
fn messages_destroy_static_queue() {
    Diff::new(entry!(
        0x006e_c3f0,
        path_messages::destroy_static_queue(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}

#[test]
fn messages_evaluate_request() {
    Diff::new(entry!(0x006e_c7e0, path_messages::evaluate_request(Ptr, u32, u32, u32, u8) -> u8))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| {
            path_case(
                e,
                c,
                &[Arg::Object, Arg::Other, Arg::Other, Arg::Source, Arg::Index],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn messages_linked_message_queue_deleting_destructor() {
    Diff::new(entry!(0x006e_ca80, path_messages::linked_message_queue_deleting_destructor(Ptr, u32) -> Ptr))
     .family(&leaf::LEAVES)
     .goes_by_address(INDIRECT)
     .translation_calls_plainly(&[0x006e_c130])
     .inputs(&[Input::Of(INPUTS)])
     .max_calls(512)
     .setup(|e,c|path_case(e,c,&[Arg::Object, Arg::Flags]))
     .run().assert_same();
}

#[test]
fn messages_static_message_queue_deleting_destructor() {
    Diff::new(entry!(0x006e_cab0, path_messages::static_message_queue_deleting_destructor(Ptr, u32) -> Ptr))
     .family(&leaf::LEAVES)
     .goes_by_address(INDIRECT)
     .translation_calls_plainly(&[0x006e_c3f0])
     .inputs(&[Input::Of(INPUTS)])
     .max_calls(512)
     .setup(|e,c|path_case(e,c,&[Arg::Object, Arg::Flags]))
     .run().assert_same();
}

#[test]
fn messages_path_manager_deleting_destructor() {
    Diff::new(
        entry!(0x006e_cae0, path_messages::path_manager_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Flags]))
    .run()
    .assert_same();
}

#[test]
fn messages_recycle_message_node() {
    Diff::new(entry!(
        0x006e_cb10,
        path_messages::recycle_message_node(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object, Arg::Source]))
    .run()
    .assert_same();
}

#[test]
fn messages_allocate_message_node() {
    Diff::new(entry!(0x006e_cd00, path_messages::allocate_message_node(Ptr, Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(INPUTS)])
        .max_calls(512)
        .setup(|e, c| path_case(e, c, &[Arg::Other, Arg::Source, Arg::Other]))
        .run()
        .assert_same();
}

#[test]
fn messages_actor_pathing_message_destruct() {
    Diff::new(entry!(
        0x0080_0190,
        path_messages::actor_pathing_message_destruct(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(INPUTS)])
    .max_calls(512)
    .setup(|e, c| path_case(e, c, &[Arg::Object]))
    .run()
    .assert_same();
}
