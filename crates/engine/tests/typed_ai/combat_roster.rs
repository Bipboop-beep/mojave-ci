use engine_core::typed::{
    diff::{Case, Diff, Input},
    leaf,
};
use engine_core::types::BSSimpleArray;
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::ai::combat_roster::{
    self, CombatGroup, CombatMember, CombatSearchLocation, CombatTarget,
};

const WORD: u32 = 4;
const BUFFER: u32 = WORD;
const COUNT: u32 = 2 * WORD;
const RESERVE: u32 = 3 * WORD;
const SLOTS: u32 = 6;
const TARGET_BYTES: u32 = 0x68;
const MEMBER_BYTES: u32 = 0x14;
const LOCATION_BYTES: u32 = 0x1c;
const DOOR_BYTES: u32 = 0xc;
const ACTOR_BYTES: u32 = 0x600;
const GROUP_BYTES: u32 = 0x15c;
const TARGETS: u32 = 0x08;
const MEMBERS: u32 = 0x18;
const LOCATIONS: u32 = 0x110;
const DOORS: u32 = 0x120;
const CLUSTERS: u32 = 0x138;
const FORM_ID: u32 = 0xc;
const PROCESS_SLOT: u32 = 0x428;
const STRATEGY: u32 = 4;
const REFERENCE: u32 = 0x0012_3456;
const ALLOCATE: u32 = 0x0360_0040;
const METHOD: u32 = 0x0360_0044;
const FORM_NAME: u32 = 0x0360_0048;
const MATRIX: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
const FLOATS: &[u32] = &[0x3f80_0001, 0x8000_0000, 0x7f80_1234];
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const DOUBLES: &[u32] = &[
    0x0040_1050,
    0x0040_3e20,
    0x0040_8d60,
    0x0041_4430,
    0x0042_f5a0,
    0x0043_00a0,
    0x0043_5dd0,
    0x0043_5de0,
    0x0043_5e00,
    0x0043_8b90,
    0x0043_9e90,
    0x0043_9ef0,
    0x0045_79e0,
    0x0047_4cb0,
    0x0047_a110,
    0x0049_f210,
    0x004a_51b0,
    0x004a_7290,
    0x004b_6630,
    0x0053_d280,
    0x0055_d520,
    0x0056_8e50,
    0x0057_5650,
    0x005a_4320,
    0x005b_5e40,
    0x0066_b0d0,
    0x0069_15d0,
    0x0069_cea0,
    0x006a_1440,
    0x006a_7ad0,
    0x006a_7af0,
    0x006a_7f50,
    0x006b_f670,
    0x006b_fd40,
    0x006b_ff60,
    0x006c_0010,
    0x006d_ad90,
    0x006e_3850,
    0x006f_2290,
    0x0071_9b20,
    0x0072_ba80,
    0x0076_b610,
    0x0078_81d0,
    0x0084_54f0,
    0x0086_48e0,
    0x0086_4980,
    0x008b_3840,
    0x008d_0600,
    0x0090_3600,
    0x0090_5450,
    0x0091_0b10,
    0x0096_8630,
    0x0096_a2b0,
    0x0096_a330,
    0x0097_8bc0,
    0x0097_ede0,
    0x0098_1420,
    0x0098_65b0,
    0x0098_65d0,
    0x0098_6a80,
    0x0098_f840,
    0x0098_f960,
    0x0098_fa00,
    0x0098_fb40,
    0x0098_fc70,
    0x0099_0890,
    0x0099_26c0,
    0x0099_26e0,
    0x009a_3910,
    0x009a_3b20,
    0x009a_3c50,
    0x00aa_13e0,
];
const PLAIN: &[u32] = &[
    0x0098_5410,
    0x0098_5bb0,
    0x0098_6560,
    0x0098_66d0,
    0x0098_71c0,
    0x0098_9eb0,
    0x0098_9f40,
    0x0098_a110,
    0x0098_bbc0,
    0x0098_c590,
    0x0098_ed80,
    0x0098_f7b0,
];

fn globals(e: &mut Engine, manager: u32) {
    const GLOBAL_PAGES: &[u32] = &[
        0x0101_6000,
        0x0101_d000,
        0x0101_e000,
        0x0102_3000,
        0x0108_d000,
        0x011c_f000,
        0x011f_1000,
        0x011f_4000,
    ];
    const PAGE: u32 = 0x1000;
    const MANAGER: u32 = 0x011f_1958;
    const CORNERS: u32 = 0x0108_d57c;
    const FLAGS_PER_CORNER: u32 = 3;
    const HALF: u32 = 0x0101_6248;
    const TWO: u32 = 0x0101_62c0;
    const FOUR: u32 = 0x0101_db80;
    const EIGHT: u32 = 0x0101_db88;
    const UPPER: u32 = 0x0101_e2c0;
    const MIN_RADIUS: u32 = 0x0102_36e0;
    const MAX_FLOAT: u32 = 0x0108_d540;
    for &p in GLOBAL_PAGES {
        e.map(p, PAGE);
    }
    e.mem.set_u32(MANAGER, manager);
    e.mem.set_f32(HALF, 0.5);
    e.mem.set_f32(TWO, 2.0);
    e.mem.set_f64(FOUR, 4.0);
    e.mem.set_f64(EIGHT, 8.0);
    e.mem.set_f64(UPPER, 1.0);
    e.mem.set_f32(MIN_RADIUS, 0.25);
    e.mem.set_f32(MAX_FLOAT, f32::MAX);
    for corner in 0..8 {
        for axis in 0..FLAGS_PER_CORNER {
            e.mem.set_u8(
                CORNERS + corner * FLAGS_PER_CORNER + axis,
                ((corner >> axis) & 1) as u8,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum Arg {
    Group,
    Target,
    Member,
    Location,
    Array,
    Actor,
    MaybeActor,
    OtherActor,
    Block,
    Index,
    SignedIndex,
    Length,
    NewSize,
    Switch,
    FormId,
    Float,
    Word,
    SecondTarget,
}
fn array_header(e: &mut Engine, head: u32, table: u32, buffer: u32, count: u32, capacity: u32) {
    e.mem.set_u32(head, table);
    e.mem.set_u32(head + BUFFER, buffer);
    e.mem.set_u32(head + COUNT, count);
    e.mem.set_u32(head + RESERVE, capacity);
}
fn put_actor(e: &mut Engine, table: u32, id: u32, sample: u32) -> u32 {
    const POSITION: u32 = 0x30;
    let actor = e.mem.alloc(ACTOR_BYTES);
    e.mem.set_u32(actor, table);
    e.mem.set_u32(actor + FORM_ID, id);
    e.mem.set_u32(actor + POSITION, sample);
    e.mem.set_f32(actor + POSITION + WORD, 1.5);
    e.mem.set_f32(actor + POSITION + 2 * WORD, -1.25);
    actor
}

fn group_case(e: &mut Engine, c: &Case, args: &[Arg]) -> Vec<u32> {
    const NAME_SLOT: u32 = 0x130;
    const TIME_STAMP: u32 = 0x4c;
    const DETECTION: u32 = WORD;
    const CLUSTER: u32 = 0x10;
    const BLOCK_BYTES: u32 = 0x400;
    const ARRAY_BUFFER: u32 = TARGET_BYTES * SLOTS;
    let seed = c.word(0);
    let sample = c.word(1);
    let table = e.mem.alloc(PROCESS_SLOT + WORD);
    for slot in (0..=PROCESS_SLOT).step_by(WORD as usize) {
        e.mem.set_u32(table + slot, METHOD);
    }
    e.mem.set_u32(table + NAME_SLOT, FORM_NAME);
    e.mem.set_u32(table + WORD, ALLOCATE);
    let manager = e.mem.alloc(BLOCK_BYTES);
    globals(e, manager);
    let workspace = e.mem.alloc(BLOCK_BYTES);
    let actor = put_actor(e, table, REFERENCE, sample);
    let other = put_actor(e, table, REFERENCE + 1, sample ^ 0x8000_0000);
    let setting = e.mem.alloc(WORD);
    e.mem.set_u32(setting, sample);
    let count = [0, 1, 2, 3, 2, 1, 2, 0][seed as usize];
    let capacity = if seed == 0 {
        0
    } else if seed & 1 != 0 {
        count
    } else {
        SLOTS
    };
    let targets = e.mem.alloc(TARGET_BYTES * SLOTS);
    let members = e.mem.alloc(MEMBER_BYTES * SLOTS);
    let locations = e.mem.alloc(LOCATION_BYTES * SLOTS);
    let doors = e.mem.alloc(DOOR_BYTES * SLOTS);
    let cluster_slot = e.mem.alloc(WORD * SLOTS);
    let location = e.mem.alloc(BLOCK_BYTES);
    for index in 0..SLOTS {
        let owner = if index == 0 { actor } else { other };
        let m = members + index * MEMBER_BYTES;
        let t = targets + index * TARGET_BYTES;
        e.mem.set_u32(m, owner);
        e.mem.set_u32(m + STRATEGY, index + 1);
        e.mem.set_u32(m + CLUSTER, workspace);
        e.mem.set_u32(t, owner);
        e.mem.set_u32(t + DETECTION, seed + index);
        e.mem.set_u32(t + TIME_STAMP, sample);
        e.mem
            .set_u32(locations + index * LOCATION_BYTES + CLUSTER, sample);
        e.mem.set_u32(doors + index * DOOR_BYTES, owner);
        e.mem.set_u32(cluster_slot + WORD * index, workspace);
    }
    for index in 0..4 {
        e.mem
            .set_u32(location + index * WORD, sample.wrapping_add(index));
    }
    let buffer = e.mem.alloc(ARRAY_BUFFER);
    e.register_double(ALLOCATE, move |_, _| Ret {
        eax: buffer,
        ..Ret::default()
    });
    e.register_double(FORM_NAME, move |_, _| Ret {
        eax: workspace,
        ..Ret::default()
    });
    e.register_double(METHOD, move |_, _| Ret {
        eax: if seed & 1 == 0 { workspace } else { 0 },
        ..Ret::default()
    });
    for &address in DOUBLES {
        e.register_double(address, move |_, a| {
            let eax = match address {
                0x0040_3e20 => setting,
                0x0040_8d60 => setting,
                0x0042_f5a0 => u32::from(seed & 1 == 0),
                0x0043_8b90 => u32::from(seed % 3 == 0),
                0x0043_9e90 => a[0],
                0x0043_9ef0 => a[0],
                0x004a_51b0 => a[0] + WORD * a[1],
                0x0053_d280 => a[0],
                0x0056_8e50 => other,
                0x0057_5650 => location,
                0x005a_4320 => count,
                0x0066_b0d0 => a[0],
                0x0069_15d0 => a[0],
                0x006a_1440 => doors + DOOR_BYTES * (a[1] % SLOTS),
                0x006a_7ad0 => cluster_slot,
                0x006a_7af0 => doors + DOOR_BYTES * (a[1] % SLOTS),
                0x006b_f670 => locations + LOCATION_BYTES * (a[1] % SLOTS),
                0x006b_fd40 => count,
                0x006d_ad90 => members + MEMBER_BYTES * (a[1] % SLOTS),
                0x006e_3850 => a[0],
                0x0071_9b20 => {
                    if seed & 1 == 0 {
                        u32::MAX
                    } else {
                        0
                    }
                }
                0x0076_b610 => u32::from(count == 0),
                0x0078_81d0 => count,
                0x0086_48e0 => actor,
                0x0090_3600 => {
                    if a[1] == 0 {
                        actor
                    } else {
                        other
                    }
                }
                0x0096_8630 => {
                    if a[1] == 0 {
                        actor
                    } else {
                        other
                    }
                }
                0x0096_a2b0 => targets + TARGET_BYTES * (a[1] % SLOTS),
                0x0097_ede0 => a[0],
                0x0098_65d0 => {
                    if seed & 1 == 0 {
                        targets
                    } else {
                        0
                    }
                }
                0x0099_0890 => count,
                0x009a_3910 => SLOTS,
                0x00aa_13e0 => {
                    if seed == 1 {
                        0
                    } else {
                        workspace
                    }
                }
                _ => seed & 1,
            };
            Ret {
                eax,
                st0: f64::from(f32::from_bits(sample)),
                ..Ret::default()
            }
        });
    }
    args.iter()
        .map(|arg| match arg {
            Arg::Group => {
                let group = e.mem.alloc(GROUP_BYTES);
                for (offset, block) in [
                    (TARGETS, targets),
                    (MEMBERS, members),
                    (LOCATIONS, locations),
                    (DOORS, doors),
                    (CLUSTERS, cluster_slot),
                ] {
                    array_header(e, group + offset, table, block, count, capacity);
                }
                group
            }
            Arg::Array => {
                let head = e.mem.alloc(RESERVE + WORD);
                let block = e.mem.alloc(ARRAY_BUFFER);
                array_header(e, head, table, block, count, capacity);
                head
            }
            Arg::Target => targets,
            Arg::SecondTarget => targets + TARGET_BYTES,
            Arg::Member => members,
            Arg::Location => locations,
            Arg::Actor => actor,
            Arg::MaybeActor if seed == 0 => 0,
            Arg::MaybeActor | Arg::OtherActor => {
                if seed & 1 == 0 {
                    other
                } else {
                    actor
                }
            }
            Arg::Block => e.mem.alloc(BLOCK_BYTES),
            Arg::Index => u32::from(count > 1),
            Arg::SignedIndex => [u32::MAX, 0, 1, 2][(seed % 4) as usize],
            Arg::Length => seed % 3,
            Arg::NewSize => [0, 0, 1, 5, 4, 2, 3, 4][seed as usize],
            Arg::Switch => seed & 1,
            Arg::FormId => REFERENCE + seed % 3,
            Arg::Float | Arg::Word => sample,
        })
        .collect()
}

#[test]
fn group_copy_search_doors() {
    Diff::new(entry!(
        0x0069_cfe0,
        combat_roster::copy_search_doors(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Array]))
    .run()
    .assert_same();
}

#[test]
fn group_initialize_target() {
    Diff::new(entry!(
        0x0098_5410,
        combat_roster::initialize_target(Ptr<CombatTarget>, Ptr, u16) -> Ptr<CombatTarget>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Target, Arg::Actor, Arg::Word]))
    .run()
    .assert_same();
}

#[test]
fn group_merge_target() {
    Diff::new(entry!(
        0x0098_5520,
        combat_roster::merge_target(Ptr<CombatTarget>, Ptr<CombatTarget>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Target, Arg::SecondTarget]))
    .run()
    .assert_same();
}

#[test]
fn group_load_member() {
    Diff::new(entry!(
        0x0098_5a50,
        combat_roster::load_member(Ptr<CombatMember>, Ptr, Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Member, Arg::Block, Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_search_location_color() {
    Diff::new(entry!(
        0x0098_5be0,
        combat_roster::search_location_color(Ptr<CombatSearchLocation>, Ptr) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Location, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_add_target() {
    Diff::new(entry!(
        0x0098_6410,
        combat_roster::add_target(Ptr<CombatGroup>, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::MaybeActor]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_target() {
    Diff::new(entry!(
        0x0098_6500,
        combat_roster::remove_target(Ptr<CombatGroup>, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Actor]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_target_at() {
    Diff::new(entry!(
        0x0098_6560,
        combat_roster::remove_target_at(Ptr<CombatGroup>, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Index]))
    .run()
    .assert_same();
}

#[test]
fn group_target_by_form_id() {
    Diff::new(entry!(
        0x0098_6610,
        combat_roster::target_by_form_id(Ptr<CombatGroup>, u32) -> Ptr<CombatTarget>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::FormId]))
    .run()
    .assert_same();
}

#[test]
fn group_member_by_form_id() {
    Diff::new(entry!(
        0x0098_6670,
        combat_roster::member_by_form_id(Ptr<CombatGroup>, u32) -> Ptr<CombatMember>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::FormId]))
    .run()
    .assert_same();
}

#[test]
fn group_copy_group_targets() {
    Diff::new(entry!(
        0x0098_6740,
        combat_roster::copy_group_targets(Ptr<CombatGroup>, Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_list_target_addresses() {
    Diff::new(entry!(
        0x0098_6760,
        combat_roster::list_target_addresses(Ptr<CombatGroup>, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_member() {
    Diff::new(entry!(
        0x0098_69a0,
        combat_roster::remove_member(Ptr<CombatGroup>, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Actor]))
    .run()
    .assert_same();
}

#[test]
fn group_list_member_addresses() {
    Diff::new(entry!(
        0x0098_6b00,
        combat_roster::list_member_addresses(Ptr<CombatGroup>, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_unregister_members() {
    Diff::new(entry!(
        0x0098_6bd0,
        combat_roster::unregister_members(Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_members_empty() {
    Diff::new(entry!(
        0x0098_6c40,
        combat_roster::members_empty(Ptr<CombatGroup>) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_target_at() {
    Diff::new(entry!(
        0x0098_71c0,
        combat_roster::target_at(Ptr<CombatGroup>, u32) -> Ptr<CombatTarget>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Index]))
    .run()
    .assert_same();
}

#[test]
fn group_cluster_count() {
    Diff::new(entry!(
        0x0098_77c0,
        combat_roster::cluster_count(Ptr<CombatGroup>) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_release_clusters() {
    Diff::new(entry!(
        0x0098_77e0,
        combat_roster::release_clusters(Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_last_detected_location() {
    Diff::new(entry!(
        0x0098_90e0,
        combat_roster::last_detected_location(Ptr<CombatGroup>, Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Actor, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_advance_last_seen_time() {
    Diff::new(entry!(
        0x0098_9140,
        combat_roster::advance_last_seen_time(Ptr<CombatGroup>, u32, Ptr, f32) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Index, Arg::Block, Arg::Float]))
    .run()
    .assert_same();
}

#[test]
fn group_record_member_attacked() {
    Diff::new(entry!(
        0x0098_9230,
        combat_roster::record_member_attacked(Ptr<CombatGroup>, u32, Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Word, Arg::Actor]))
    .run()
    .assert_same();
}

#[test]
fn group_avoid_group_bounds() {
    Diff::new(entry!(
        0x0098_9490,
        combat_roster::avoid_group_bounds(Ptr<CombatGroup>, u32, u32, u32, Ptr) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| {
        group_case(
            e,
            c,
            &[Arg::Group, Arg::Word, Arg::Word, Arg::Word, Arg::Block],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn group_member_bounds_center() {
    Diff::new(entry!(
        0x0098_9e20,
        combat_roster::member_bounds_center(Ptr<CombatGroup>, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_target_bounds_center() {
    Diff::new(entry!(
        0x0098_9eb0,
        combat_roster::target_bounds_center(Ptr<CombatGroup>, Ptr) -> f32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_expand_bounds_for_members() {
    Diff::new(entry!(
        0x0098_9f40,
        combat_roster::expand_bounds_for_members(Ptr<CombatGroup>, Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block, Arg::Switch]))
    .run()
    .assert_same();
}

#[test]
fn group_expand_bounds_for_targets() {
    Diff::new(entry!(
        0x0098_a110,
        combat_roster::expand_bounds_for_targets(Ptr<CombatGroup>, Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block, Arg::Switch]))
    .run()
    .assert_same();
}

#[test]
fn group_member_strategy() {
    Diff::new(entry!(
        0x0098_a340,
        combat_roster::member_strategy(Ptr<CombatGroup>, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Index]))
    .run()
    .assert_same();
}

#[test]
fn group_set_member_strategy() {
    Diff::new(entry!(
        0x0098_a390,
        combat_roster::set_member_strategy(Ptr<CombatGroup>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Index, Arg::Word]))
    .run()
    .assert_same();
}

#[test]
fn group_reset_member_strategies() {
    Diff::new(entry!(
        0x0098_a3c0,
        combat_roster::reset_member_strategies(Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_end_search() {
    Diff::new(entry!(
        0x0098_bae0,
        combat_roster::end_search(Ptr<CombatGroup>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group]))
    .run()
    .assert_same();
}

#[test]
fn group_add_search_location() {
    Diff::new(entry!(
        0x0098_bfb0,
        combat_roster::add_search_location(Ptr<CombatGroup>, Ptr, f32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::Block, Arg::Float, Arg::Word]))
    .run()
    .assert_same();
}

#[test]
fn group_find_search_door() {
    Diff::new(entry!(
        0x0098_c590,
        combat_roster::find_search_door(Ptr<CombatGroup>, u32) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::OtherActor]))
    .run()
    .assert_same();
}

#[test]
fn group_remember_search_door() {
    Diff::new(entry!(
        0x0098_c600,
        combat_roster::remember_search_door(Ptr<CombatGroup>, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::OtherActor]))
    .run()
    .assert_same();
}

#[test]
fn group_search_ignore_locations() {
    Diff::new(entry!(
        0x0098_c7b0,
        combat_roster::search_ignore_locations(Ptr<CombatGroup>, Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::OtherActor, Arg::Block]))
    .run()
    .assert_same();
}

#[test]
fn group_find_cluster() {
    Diff::new(entry!(
        0x0098_de30,
        combat_roster::find_cluster(Ptr<CombatGroup>, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::OtherActor]))
    .run()
    .assert_same();
}

#[test]
fn group_cluster_at() {
    Diff::new(entry!(
        0x0098_de60,
        combat_roster::cluster_at(Ptr<CombatGroup>, i8) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Group, Arg::SignedIndex]))
    .run()
    .assert_same();
}

#[test]
fn group_resize_targets() {
    Diff::new(entry!(
        0x0098_ed80,
        combat_roster::resize_targets(Ptr<BSSimpleArray>, u32, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Switch]))
    .run()
    .assert_same();
}

#[test]
fn group_append_target() {
    Diff::new(entry!(
        0x0098_eec0,
        combat_roster::append_target(Ptr<BSSimpleArray>, Ptr<CombatTarget>) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Target]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_targets() {
    Diff::new(entry!(
        0x0098_ef10,
        combat_roster::remove_targets(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Index, Arg::Length]))
    .run()
    .assert_same();
}

#[test]
fn group_resize_members() {
    Diff::new(entry!(
        0x0098_f040,
        combat_roster::resize_members(Ptr<BSSimpleArray>, u32, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Switch]))
    .run()
    .assert_same();
}

#[test]
fn group_append_member() {
    Diff::new(entry!(
        0x0098_f180,
        combat_roster::append_member(Ptr<BSSimpleArray>, Ptr<CombatMember>) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Member]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_members() {
    Diff::new(entry!(
        0x0098_f1f0,
        combat_roster::remove_members(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Index, Arg::Length]))
    .run()
    .assert_same();
}

#[test]
fn group_resize_search_locations() {
    Diff::new(entry!(
        0x0098_f2f0,
        combat_roster::resize_search_locations(Ptr<BSSimpleArray>, u32, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Switch]))
    .run()
    .assert_same();
}

#[test]
fn group_remove_search_locations() {
    Diff::new(entry!(
        0x0098_f430,
        combat_roster::remove_search_locations(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Index, Arg::Length]))
    .run()
    .assert_same();
}

#[test]
fn group_copy_target_array() {
    Diff::new(entry!(
        0x0098_f580,
        combat_roster::copy_target_array(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::Array]))
    .run()
    .assert_same();
}

#[test]
fn group_reserve_target_slot() {
    Diff::new(entry!(
        0x0098_f7b0,
        combat_roster::reserve_target_slot(Ptr<BSSimpleArray>) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array]))
    .run()
    .assert_same();
}

#[test]
fn group_initialize_targets() {
    Diff::new(entry!(
        0x0098_fab0,
        combat_roster::initialize_targets(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Length]))
    .run()
    .assert_same();
}

#[test]
fn group_initialize_members() {
    Diff::new(entry!(
        0x0098_fbe0,
        combat_roster::initialize_members(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Length]))
    .run()
    .assert_same();
}

#[test]
fn group_initialize_search_locations() {
    Diff::new(entry!(
        0x0098_fd10,
        combat_roster::initialize_search_locations(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DOUBLES)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(MATRIX), Input::Of(FLOATS)])
    .max_calls(512)
    .setup(|e, c| group_case(e, c, &[Arg::Array, Arg::NewSize, Arg::Length]))
    .run()
    .assert_same();
}
