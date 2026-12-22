//! The character controller's velocity modifier, its constraint callback (planes, supports, the
//! support probe, damage impacts, the feet of a lying shape), the shapes it builds and `Init`.
use super::answers::*;
use super::Hk;
use engine_core::extend::{jip_patches, Hook};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::havok::character_controller_steps as steps;

const SIZE: u32 = 0x650;
const FLAGS: u32 = 0x414;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const CALLEES: &[u32] = &[
    0x0045_8620,
    0x0056_e0b0,
    0x0056_e120,
    0x0056_e180,
    0x0056_e270,
    0x0066_b0d0,
    0x0068_15c0,
    0x00aa_13e0,
    0x00c5_5170,
    0x00ca_9600,
    0x00ec_6040,
];

/// The controller's callees by address, under every rounding.
trait ControllerDiff {
    fn steps(self) -> Diff;
}

impl ControllerDiff for Diff {
    fn steps(self) -> Diff {
        self.hk()
            .goes_by_address(CALLEES)
            .control_words(super::ROUNDING_BY_THREAD.as_slice())
    }
}

/// The constants and statics the four read, the memory router with an allocator that logs, the
/// thread's stream.
fn world(e: &mut Engine) {
    for page in [
        0x0101_1000_u32,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_d000,
        0x0102_4000,
        0x0102_e000,
        0x0103_5000,
        0x0104_f000,
        0x010a_5000,
        0x010c_4000,
        0x010c_7000,
        0x011b_0000,
        0x011f_4000,
        0x011f_6000,
        0x0126_7000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_1d78_u32, 0.0_f32),
        (0x0101_2068, 1.0),
        (0x0101_7718, 3.0),
        (0x0101_6248, 0.5),
        (0x010c_72bc, 0.1),
        (0x011b_0128, 95.0),
        (0x0126_7bcc, 0.142_875),
        (0x011b_0194, 6.999_125),
        (0x0102_efc4, f32::MIN_POSITIVE),
        (0x010a_5898, 0.577),
        (0x010c_4a98, 5.77),
        (0x010c_4aa0, 36.0),
        (0x010c_4a9c, 54.0),
        (0x0101_5f5c, -3.402_823_5e38),
        (0x011f_426c, 0.317),
        (0x011f_4270, -0.713),
        (0x011f_4274, 0.0931),
        (0x011f_4294, 17.31),
    ] {
        e.mem.set_f32(address, value);
    }
    for (address, value) in [
        (0x0101_1588_u32, 0.5_f64),
        (0x0101_a6b0, -1.0),
        (0x0104_f2f0, 25.0),
        (0x0103_5838, 23.0),
        (0x010c_4ab8, 17.5),
        (0x0102_40c0, 64.0),
        (0x0101_1590, 2.0),
        (0x0101_de30, 0.75),
        (0x0101_2060, 0.0),
        (0x0102_40b0, 8.0),
        (0x0101_2070, 1.0),
        (0x010c_4ab0, 0.333),
        (0x010c_4aa8, 0.985),
        (0x0101_8a90, 0.2),
    ] {
        e.mem.set_f64(address, value);
    }
    let allocator = block(e, 0x10, &[]);
    vtable(e, allocator, 9, &[(4, 0), (0x10, 0)]);
    e.register_double(slot_address(9, 4), |e, a| {
        let at = block(e, a[1] + 0x10, &[]);
        ret(at)
    });
    let router = block(e, 0x20, &[]);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(0x0126_8108, 7);
    let stream = block(e, 0x10, &[]);
    e.mem.set_u32(stream + 4, stream);
    e.mem.set_u32(stream + 0xc, stream);
    e.register_double(TLS_GET_VALUE, move |_, a| {
        ret(if a[0] == 7 { router } else { stream })
    });
    // The square root the C runtime takes from ST0.
    e.register_double(0x00ec_6040, |_, a| {
        ret_f(f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt())
    });
    stand_ins(
        e,
        &[
            0x00c8_9720,
            0x00c9_0510,
            0x00c9_05b0,
            0x00ca_bb30,
            0x00fd_f1c0,
        ],
        0,
    );
}

fn controller(e: &mut Engine, flags: u32) -> u32 {
    let this = floats(e, SIZE);
    for offset in [
        0x8_u32, 0xc, 0x3e0, 0x3ec, 0x3f0, 0x594, 0x598, 0x5a4, 0x5a8, 0x5ac, 0x60c, 0x630, 0x638,
        0x63c, 0x640, 0x644, 0x648, 0x64c,
    ] {
        e.mem.set_u32(this + offset, 0);
    }
    e.mem.set_u32(this + FLAGS, flags);
    this
}

#[test]
fn velocity_modifier_keeps_the_longer() {
    Diff::new(entry!(
        0x00c6_d4d0,
        steps::bhk_character_controller_set_velocity_modifier(Ptr<_>, Ptr, f32)
    ))
    .steps()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32Swept(1.713_f32.to_bits()),
        Input::F32Swept(0.0313_f32.to_bits()),
        Input::Of(&[0, 1, 2]),
    ])
    .float_sweep(256)
    .setup(|e, case| {
        world(e);
        let this = controller(e, 0);
        // JIP's ApplyActorVelocity: not used, used with an answer, used without one.
        e.mem.set_u32(this + 0x3ec, case.word(4));
        if case.word(4) != 0 {
            e.add_hook_user(Hook::ApplyActorVelocity, true);
        }
        e.on_site_for_test(0x00c6_d4e4, |e, a| {
            (e.mem.u32(a[0] + 0x3ec) == 1).then_some(0)
        });
        let velocity = block(e, 0x10, &[]);
        for k in 0..3 {
            e.mem.set_u32(
                velocity + 4 * k,
                case.f32(1 + (k as usize + 1) % 3).to_bits(),
            );
        }
        e.mem.set_u32(velocity, case.f32(1).to_bits());
        vec![this, velocity, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

/// One contact of the manifold, with its plane.
#[derive(Clone, Copy)]
struct Contact {
    layer: u32,
    /// The collidable's type: 1 a body, 2 a character's phantom.
    kind: u8,
    motion: u8,
    normal_z: f32,
    /// The collision object behind the body, or 0.
    reference: u32,
}

const LEVEL: Contact = Contact {
    layer: 1,
    kind: 1,
    motion: 4,
    normal_z: 0.917,
    reference: 0,
};

/// A collidable whose owner starts 0x20 before it, with a shape of its own.
fn collidable(e: &mut Engine, contact: Contact) -> u32 {
    let owner = floats(e, 0x200);
    let shape = block(e, 0x20, &[]);
    let shape_object = block(e, 0x20, &[]);
    e.mem.set_u32(shape + 8, shape_object);
    e.mem.set_u32(shape_object + 0x10, 0x0301_000f);
    let at = owner + 0x20;
    e.mem.set_u32(at, shape);
    e.mem.set_u8(at + 0x10, 0xe0);
    e.mem.set_u8(at + 0x18, contact.kind);
    e.mem.set_u32(at + 0x1c, contact.layer | 0x0305_0000);
    e.mem.set_u32(owner + 0xc, contact.reference);
    e.mem.set_u8(owner + 0xe8, contact.motion);
    at
}

/// The manifold and the solver's input with room for the planes the callback adds.
fn contacts(e: &mut Engine, list: &[Contact], planes: u32) -> [u32; 2] {
    let points = floats(e, 0x70 * list.len() as u32 + 4);
    let plane = floats(e, 0x40 * 16);
    for (k, &contact) in list.iter().enumerate() {
        let point = points + 0x70 * k as u32;
        e.mem.set_f32(point + 0x18, contact.normal_z);
        let at = collidable(e, contact);
        e.mem.set_u32(point + 0x48, at);
    }
    let manifold = block(e, 0xc, &[points, list.len() as u32, 0x8000_0000]);
    let input = block(e, 0x60, &[]);
    e.mem.set_u32(input + 0x48, plane);
    e.mem.set_u32(input + 0x4c, planes);
    [manifold, input]
}

/// The callees of the callback, `answer` for those that decide something.
fn callback_callees(e: &mut Engine, answer: u32) {
    stand_ins(e, &[0x00c6_eb00, 0x00c8_cce0, 0x00c6_def0], answer);
    stand_ins(
        e,
        &[
            0x00c6_c890,
            0x00c6_cca0,
            0x00c6_e980,
            0x00c9_08c0,
            0x00cb_c7b0,
            0x0066_b0d0,
        ],
        0,
    );
    stand_ins(e, &[0x00ca_9600], 0);
    floats_in_turn(e, 0x00c8_6430, &[f64::from(94.9_f32), f64::from(95.1_f32)]);
    e.register_double(0x00c6_d670, |e, a| {
        for k in 0..16 {
            let word = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, word);
        }
        ret(a[0])
    });
    e.register_double(0x0045_8620, |e, a| {
        for k in 0..3 {
            let word = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, word);
        }
        ret(a[0])
    });
}

/// The words of the call for `this`.
fn call(this: u32, [manifold, input]: [u32; 2]) -> Vec<u32> {
    vec![this + 0x410, 0x0301_0bad, manifold, input]
}

/// One contact by layer, kind, slope and the controller's flags.
#[test]
fn one_contact_by_layer_and_slope() {
    for flags in [
        0_u32,
        1,
        8,
        0x800,
        0x1000,
        0x1_0000,
        0x1_0001,
        0x800_0000,
        0x2000_0025,
    ] {
        Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
            .steps()
            .inputs(&[
                Input::Of(&[
                    0, 1, 2, 4, 5, 6, 7, 10, 12, 14, 16, 22, 23, 24, 27, 30, 41, 0x7f,
                ]),
                Input::Of(&[0x0101, 0x0401, 0x0501, 0x0402]),
                Input::Of(&[0, 1, 2, 3, 4]),
                Input::Flag,
            ])
            .max_cases(720)
            .setup(move |e, case: &Case| {
                world(e);
                callback_callees(e, case.word(3));
                let this = controller(e, flags);
                e.mem.set_f32(this + 0x430, 0.707);
                e.mem.set_u32(this + 0x60c, case.word(3) * 0x0301_060c);
                let other = block(e, 0x420, &[]);
                e.mem.set_u32(other + 0x414, case.word(3) << 27);
                stand_ins(e, &[0x00c6_d900], other);
                // The probe is another test's.
                e.mem.set_u32(0x0126_7bb4, 0x0301_7bb4);
                let words = contacts(
                    e,
                    &[Contact {
                        layer: case.word(0),
                        kind: case.word(1) as u8,
                        motion: (case.word(1) >> 8) as u8,
                        normal_z: [-0.113, 0.0, 0.1973, 0.6137, 0.917][case.word(2) as usize],
                        reference: 0,
                    }],
                    1,
                );
                call(this, words)
            })
            .run()
            .assert_same();
    }
}

/// Another character's contact whose plane is upright already, and planes of any float.
#[test]
fn character_contact_made_horizontal() {
    Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
        .steps()
        .inputs(&[Input::F32, Input::F32])
        .float_sweep(128)
        .setup(|e, case| {
            world(e);
            callback_callees(e, 0);
            let this = controller(e, 0);
            let other = block(e, 0x420, &[]);
            e.mem.set_u32(other + 0x414, 0);
            stand_ins(e, &[0x00c6_d900], other);
            let contact = Contact {
                layer: 30,
                kind: 2,
                ..LEVEL
            };
            let words = contacts(e, &[contact], 1);
            let plane = e.mem.u32(words[1] + 0x48);
            e.mem.set_u32(plane, case.f32(0).to_bits());
            e.mem.set_u32(plane + 4, case.f32(1).to_bits());
            call(this, words)
        })
        .run()
        .assert_same();
}

/// Several contacts: the summed normal, the planes added for steep ground (four at most), the
/// supports that count, and fewer planes than points or the other way round.
#[test]
fn several_contacts() {
    Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 5, 7, 9]),
            Input::Of(&[0, 0x800, 0x1_0000]),
            Input::Of(&[0, 1]),
            Input::F32Swept(0.317_f32.to_bits()),
        ])
        .float_sweep(128)
        .setup(|e, case| {
            world(e);
            callback_callees(e, case.word(3));
            let this = controller(e, case.word(2));
            e.mem.set_f32(this + 0x430, 0.707);
            e.mem.set_u32(this + 0x568, case.f32(4).to_bits());
            e.mem.set_u32(0x0126_7bb4, 0x0301_7bb4);
            let steep = Contact {
                normal_z: 0.313,
                ..LEVEL
            };
            let steeper = Contact {
                normal_z: 0.113,
                ..LEVEL
            };
            let list = match case.word(0) {
                0 => vec![LEVEL; 7],
                1 => vec![steep; 7],
                2 => vec![steeper, LEVEL, steep, steeper, LEVEL, steep, steep],
                _ => vec![
                    Contact { layer: 2, ..steep },
                    LEVEL,
                    Contact { layer: 10, ..LEVEL },
                    steep,
                    Contact { layer: 5, ..LEVEL },
                    Contact { layer: 5, ..LEVEL },
                    Contact {
                        normal_z: -0.3,
                        ..LEVEL
                    },
                ],
            };
            let words = contacts(e, &list, case.word(1));
            let plane = e.mem.u32(words[1] + 0x48);
            e.mem.set_u32(plane + 0x40, case.f32(4).to_bits());
            call(this, words)
        })
        .run()
        .assert_same();
}

/// The support probe under a level contact: too far below the contact, the statics made once, no
/// overlaps, and rays that miss, hit without a shape key, with one, with eight, on another material
/// or on terrain.
#[test]
fn support_probe() {
    Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::F32Swept(0.4137_f32.to_bits()),
            Input::F32Swept(31.37_f32.to_bits()),
        ])
        .float_sweep(128)
        .setup(|e, case| {
            world(e);
            callback_callees(e, 0);
            let kind = case.word(0);
            let this = controller(e, 0);
            e.mem.set_u32(0x0126_7c10, case.word(2));
            if case.word(2) & 1 != 0 {
                e.mem.set_f32(0x0126_7c08, 35.3);
            }
            if case.word(2) & 2 != 0 {
                e.mem.set_f32(0x0126_7bf8, 53.9);
            }
            let position = [0x3f12_3456, 0xbf12_3456, case.f32(4).to_bits(), 0];
            writes(e, 0x00c6_e300, 1, &position, 0);
            let shape_with_keys = block(e, 0x20, &[]);
            e.mem.set_u32(shape_with_keys + 0x10, 0x0302_000f);
            stand_ins(e, &[0x00c7_ffd0], u32::from(kind != 5) * shape_with_keys);
            keeps(e, 0x00c7_f690, &[(2, 4)], 0);
            // The overlapping collidables: a body that moves, a fixed one, one of no body, a body.
            let layer = if kind == 6 { 0x11 } else { 0x0b };
            let ray = slot_address(8, 0x20);
            let mut overlaps = Vec::new();
            for (k, (of, motion)) in [(1, 4), (1, 5), (2, 4), (1, 4)].into_iter().enumerate() {
                let at = collidable(
                    e,
                    Contact {
                        layer,
                        kind: of,
                        motion,
                        ..LEVEL
                    },
                );
                e.mem.set_u32(at - 0x20 + 0x2c, 0x0305_0000 | layer);
                let shape = e.mem.u32(at);
                vtable(e, shape, 8, &[]);
                let table = e.mem.u32(shape);
                e.mem.set_u32(table + 0x20, ray);
                if kind == 7 && k == 0 {
                    e.mem.set_u32(shape + 8, 0);
                }
                overlaps.push(at);
            }
            let fraction = case.f32(3).to_bits();
            let mut casts = 0;
            e.register_double(ray, move |e, a| {
                casts += 1;
                let output = a[3];
                e.mem.set_u32(output + 0x10, fraction);
                if casts == 2 {
                    e.mem.set_f32(output + 0x10, 0.2713);
                }
                let keys = match kind {
                    0 => return ret(0),
                    1 | 7 => 0,
                    2 => 8,
                    _ => 2,
                };
                for k in 0..keys {
                    e.mem.set_u32(output + 0x20 + 4 * k, 0x40 + k);
                }
                if kind == 3 {
                    // Another material.
                    e.mem.set_u32(shape_with_keys + 0x10, 0x0302_000e);
                }
                ret(1)
            });
            // Room for the copy, made by the reserve the callback asks for.
            let room = block(e, 0x40, &[]);
            e.register_double(0x00c9_08c0, move |e, a| {
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 8);
                ret(0)
            });
            let list = block(e, 0x10, &overlaps);
            let phantom_object = block(e, 0x170, &[]);
            e.mem.set_u32(phantom_object + 0x160, list);
            e.mem
                .set_u32(phantom_object + 0x164, [0, 1, 0, 4][case.word(1) as usize]);
            let phantom = block(e, 0x10, &[]);
            e.mem.set_u32(phantom + 8, phantom_object);
            e.mem.set_u32(this + 0x594, phantom);
            let words = contacts(
                e,
                &[
                    Contact {
                        normal_z: 0.984,
                        ..LEVEL
                    },
                    Contact {
                        normal_z: 0.9931,
                        motion: 5,
                        ..LEVEL
                    },
                    Contact {
                        normal_z: 0.9931,
                        ..LEVEL
                    },
                    Contact {
                        normal_z: 0.9971,
                        ..LEVEL
                    },
                ],
                4,
            );
            let points = e.mem.u32(words[0]);
            for k in 0..4 {
                e.mem
                    .set_f32(points + 0x70 * k + 8, 30.0 + k as f32 * 0.313);
            }
            call(this, words)
        })
        .run()
        .assert_same();
}

/// A damage impact: how the body's velocity stands to the proxy's, and what is missing.
#[test]
fn damage_impacts() {
    Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::F32,
            Input::F32Swept(3.171_f32.to_bits()),
            Input::F32Swept((-0.913_f32).to_bits()),
        ])
        .float_sweep(256)
        .setup(|e, case| {
            world(e);
            let missing = case.word(0);
            callback_callees(e, u32::from(missing != 1));
            let this = controller(e, 0x21_0000);
            e.mem.set_u32(0x0126_7bb4, 0x0301_7bb4);
            let velocity = [case.f32(1), case.f32(2), 0.4137].map(f32::to_bits);
            let moving = block(e, 0x1c0, &[]);
            for (k, word) in velocity.into_iter().enumerate() {
                e.mem.set_u32(moving + 0x1b0 + 4 * k as u32, word);
            }
            let reference = block(e, 0x10, &[]);
            e.mem
                .set_u32(reference + 8, u32::from(missing != 2) * moving);
            e.mem
                .set_u32(this + 8, u32::from(missing != 3) * 0x0301_0008);
            let own = [case.f32(3), 1.317, -0.0713].map(f32::to_bits);
            let own = block(e, 0x10, &own);
            stand_ins(e, &[0x00ca_c950], own);
            let item = block(e, 0x28, &[]);
            stand_ins(e, &[0x00aa_3e40, 0x00c6_d9f0], item);
            keeps(e, 0x00cb_c7b0, &[(1, 1)], 0);
            let contact = Contact {
                reference: u32::from(missing != 4) * reference,
                ..LEVEL
            };
            let words = contacts(e, &[contact], 1);
            call(this, words)
        })
        .run()
        .assert_same();
}

/// The feet: every part of the three-part shape missing in turn, then contacts near the one foot,
/// the other, and neither.
#[test]
fn contact_near_a_foot() {
    Diff::new(entry!(0x00c7_11d0, steps::fn_00c711d0(Ptr, u32, u32, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x20, 1]),
            Input::F32Swept(3.137_f32.to_bits()),
            Input::F32Swept(0.317_f32.to_bits()),
        ])
        .float_sweep(256)
        .setup(|e, case| {
            world(e);
            callback_callees(e, 0);
            let missing = case.word(0);
            let this = controller(e, case.word(2));
            e.mem.set_u32(0x0126_7bb4, 0x0301_7bb4);
            let there = |step: u32, value: u32| if missing == step { 0 } else { value };
            let phantom_object = floats(e, 0x100);
            let phantom = block(e, 0x10, &[]);
            e.mem.set_u32(phantom + 8, there(2, phantom_object));
            e.mem.set_u32(this + 0x594, there(1, phantom));
            let mut capsules = [0; 2];
            for (k, capsule) in capsules.iter_mut().enumerate() {
                *capsule = floats(e, 0x20);
                e.mem
                    .set_u32(*capsule + 0xc, if missing == 9 + k as u32 { 4 } else { 5 });
            }
            e.mem.set_u32(capsules[1] + 0x10, case.f32(3).to_bits());
            let children = block(e, 0x30, &[]);
            e.mem.set_u32(children + 0x10, there(7, capsules[0]));
            e.mem.set_u32(children + 0x20, there(8, capsules[1]));
            let list = block(e, 0x30, &[]);
            e.mem.set_u32(list + 0xc, there(5, 9));
            vtable(e, list + 0x10, 7, &[(4, there(6, 3))]);
            e.mem.set_u32(list + 0x18, children);
            let shape = block(e, 0x10, &[]);
            e.mem.set_u32(shape + 8, there(4, list));
            e.mem.set_u32(this + 0x5a4, there(3, shape));
            let words = contacts(e, &[LEVEL, LEVEL], 2);
            let point = e.mem.u32(words[0]);
            let near: Vec<u32> = (0..4)
                .map(|k| (e.mem.f32(point + 4 * k) + case.f32(4)).to_bits())
                .collect();
            let far = [0x4312_3456; 4];
            let which = case.word(1);
            let first = capsules[0];
            e.register_double(0x00c6_d620, move |e, a| {
                let close = which == u32::from(a[0] != first);
                for k in 0..4 {
                    let word = if close { near[k] } else { far[k] };
                    e.mem.set_u32(a[2] + 4 * k as u32, word);
                }
                ret(0)
            });
            call(this, words)
        })
        .run()
        .assert_same();
}

/// The cinfo `Init` and the shapes read, with the sizes of `scale`.
fn cinfo(e: &mut Engine) -> u32 {
    let info = floats(e, 0xc0);
    for offset in [0x80_u32, 0x84, 0x88, 0x94, 0x9c, 0xa0, 0xb0, 0xb4] {
        e.mem.set_u32(info + offset, 0);
    }
    e.mem.set_u32(info + 0x84, 0x0305_1234);
    e.mem.set_f32(info + 0xac, 1.137);
    info
}

/// The callees that make objects: each answers a block, one after the other, and keeps the vertices.
fn makers(e: &mut Engine) {
    let mut blocks = Vec::new();
    for _ in 0..4 {
        let at = block(e, 0x20, &[]);
        e.mem.set_u32(at + 8, 0x0302_0000 + at);
        blocks.push(at);
    }
    in_turn(e, 0x00aa_13e0, &blocks);
    let mut at = block(e, 0x100, &[]);
    e.register_double(0x00ca_b710, move |e, a| {
        for vertex in [a[1], a[2]] {
            for k in 0..3 {
                let word = e.mem.u32(vertex + 4 * k);
                e.mem.set_u32(at, word);
                at += 4;
            }
        }
        ret(a[0])
    });
    keeps(e, 0x00c7_0de0, &[(0, 3), (1, 3)], blocks[3]);
    e.register_double(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    stand_ins(e, &[0x00c6_63d0, 0x00c7_0830, 0x00c7_1120], 0);
    let list = blocks[2];
    e.register_double(0x00c6_d290, move |e, a| {
        // The list's shapes, through the array the callback filled.
        let data = e.mem.u32(a[1] + 4);
        for k in 0..3 {
            let word = e.mem.u32(data + 4 * k);
            e.mem.set_u32(list + 0x10 + 4 * k, word);
        }
        ret(a[0])
    });
    let mut room = block(e, 0x80, &[]);
    e.register_double(0x00c9_0940, move |e, a| {
        e.mem.set_u32(a[1], room);
        e.mem.set_u32(a[1] + 8, 0x8000_0008);
        room += 0x40;
        ret(0)
    });
    e.register_double(0x00cd_8160, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        ret(a[0])
    });
    let box_ = block(e, 0x100, &[]);
    stand_ins(e, &[0x00aa_3e40], box_ + 3);
    keeps(e, 0x00c6_d1e0, &[(1, 2)], box_ + 0x40);
    stand_ins(e, &[0x00fd_f1c4], 1);
    stand_ins(e, &[0x00ca_c910], 0x0301_c910);
}

/// The shapes from a bound of any size: standing, lying along either axis, the list of three, the
/// sizes from the vector without a bound, and the default ones.
#[test]
fn shapes_from_the_bound() {
    Diff::new(entry!(0x00c7_2410, steps::fn_00c72410(Ptr<_>, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::F32Swept(1.137_f32.to_bits()),
            Input::F32Swept(0.0713_f32.to_bits()),
            Input::F32Swept(0.0_f32.to_bits()),
        ])
        .float_sweep(256)
        .setup(|e, case| {
            world(e);
            makers(e);
            let this = controller(e, case.word(1));
            e.mem
                .set_f32(this + 0x470, [0.0, 91.7][usize::from(case.word(2) == 1)]);
            let info = cinfo(e);
            e.mem.set_u32(info + 0xac, case.f32(3).to_bits());
            e.mem.set_u32(info + 0x4c, case.f32(4).to_bits());
            e.mem.set_u32(info + 0x50, case.f32(5).to_bits());
            e.mem.set_u32(info + 0xb0, 1);
            let vector = floats(e, 0x10);
            let object = block(e, 0x30, &[]);
            let bound = floats(e, 0x30);
            let size: [f32; 3] = [
                [13.7, 17.3, 63.1],
                [71.3, 17.3, 23.9],
                [17.3, 71.3, 23.9],
                [71.3, 27.3, 23.9],
                [27.3, 71.3, 23.9],
                [31.3, 30.9, 29.7],
                [0.0; 3],
                [0.0; 3],
            ][case.word(0) as usize];
            for (k, value) in size.into_iter().enumerate() {
                e.mem.set_f32(bound + 0x18 + 4 * k as u32, value);
            }
            stand_ins(e, &[0x00c5_5170], u32::from(case.word(0) < 6) * bound);
            e.mem
                .set_u32(object + 0x20, u32::from(case.word(2) != 2) * vector);
            e.mem
                .set_u32(info + 0x80, u32::from(case.word(0) != 7) * object);
            vec![this, info]
        })
        .run()
        .assert_same();
}

/// A shape brought along, the shared one with JIP's own in its place, blocks that cannot be had,
/// and the collision box.
#[test]
fn shapes_shared_or_given() {
    Diff::new(entry!(0x00c7_2410, steps::fn_00c72410(Ptr<_>, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 0x100]),
            Input::F32Swept(3.171_f32.to_bits()),
        ])
        .float_sweep(64)
        .setup(|e, case| {
            world(e);
            makers(e);
            let this = controller(e, 0);
            let info = cinfo(e);
            // The shape given: none, new, the one there already, one without a Havok object.
            let shape = block(e, 0x20, &[]);
            let hk = floats(e, 0x20);
            e.mem.set_u32(hk + 0x10, case.f32(4).to_bits());
            e.mem.set_u32(shape + 8, u32::from(case.word(0) != 3) * hk);
            stand_ins(e, &[0x00c6_d960], shape);
            e.mem
                .set_u32(info + 0xa0, u32::from(case.word(0) != 0) * shape);
            let old = block(e, 0x20, &[]);
            vtable(e, old, 6, &[(4, 0)]);
            match case.word(0) {
                1 => e.mem.set_u32(this + 0x5a4, old),
                2 => e.mem.set_u32(this + 0x5a4, shape),
                _ => {}
            }
            // The shared shape: not used, made, made already, JIP's, JIP's patch without an answer.
            let shared = case.word(1);
            e.mem.set_u8(info + 0x96, u8::from(shared != 0));
            e.mem
                .set_u32(0x0126_7be0, u32::from(shared == 2) * 0x0301_7be0);
            if shared > 2 {
                e.set_jip_patches(jip_patches::SNEAK_BOUNDING_BOX_FIX);
            }
            e.mem.set_u32(0x0126_7be4, shared);
            e.on_site_for_test(0x00c7_2ea3, |e, _| {
                (e.mem.u32(0x0126_7be4) == 3).then_some(0x0301_2ea3)
            });
            // The collision box: around the bound's vector, around the proxy, around nothing.
            e.mem.set_u8(info + 0x95, u8::from(case.word(2) != 0));
            let vector = floats(e, 0x10);
            e.mem.set_u32(vector + 0xc, case.f32(4).to_bits());
            let object = block(e, 0x30, &[]);
            e.mem.set_u32(object + 0x20, vector);
            e.mem
                .set_u32(info + 0x80, u32::from(case.word(2) == 1) * object);
            stand_ins(e, &[0x00c5_5170], 0);
            e.mem
                .set_u32(this + 8, u32::from(case.word(2) == 2) * 0x0301_0008);
            e.mem.set_u8(info + 0x94, u8::from(case.word(2) == 3));
            e.mem
                .set_u32(this + 0x598, u32::from(case.word(3) == 1) * old);
            // Its old box dies with the last reference; the cinfo's array is freed when it owns one.
            stand_ins(e, &[0x00fd_f1c4], u32::from(case.word(0) == 0));
            if case.word(3) == 0x100 {
                writes(
                    e,
                    0x0056_e0b0,
                    0,
                    &[0, 0, 0, 0x0301_e0bc, 3, 0x4000_0005],
                    0,
                );
                if case.word(0) == 0 {
                    stand_ins(e, &[0x00aa_13e0], 0);
                }
            }
            vec![this, info]
        })
        .run()
        .assert_same();
}

/// `Init`: with a phantom or not, a world that shows its shapes or not, a collision box, a proxy
/// to listen to, and the switches of the cinfo.
#[test]
fn controller_init() {
    Diff::new(entry!(
        0x00c7_3ed0,
        steps::bhk_character_controller_init(Ptr<_>, u32)
    ))
    .steps()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 0x100, 0x101]),
        Input::F32,
        Input::F32Swept(0.713_f32.to_bits()),
    ])
    .float_sweep(64)
    .setup(|e, case| {
        world(e);
        let this = controller(e, 0x0600_0000 * case.word(2));
        vtable(e, this, 5, &[(0xd0, 0)]);
        let info = cinfo(e);
        e.mem.set_u32(info + 0xa8, case.f32(4).to_bits());
        e.mem.set_u32(info + 0xac, case.f32(5).to_bits());
        e.mem.set_u32(info + 0x8c, case.f32(4).to_bits());
        e.mem.set_u32(info + 0x90, case.f32(5).to_bits());
        e.mem.set_u32(info + 0x9c, 0x0301_009c);
        e.mem.set_u32(info + 0xb4, 0x0301_00b4);
        e.mem.set_u8(info + 0x97, case.word(3) as u8);
        e.mem.set_u8(info + 0x98, (case.word(3) >> 8) as u8);
        stand_ins(e, &[0x00c7_2410, 0x00ca_c110, 0x00ca_da30, 0x00c6_8e30], 0);
        let shape = block(e, 0x10, &[]);
        e.mem.set_u32(shape + 8, 0x0301_5a08);
        stand_ins(e, &[0x00c6_d960], u32::from(case.word(2) != 0) * shape);
        // The phantom: there, made, no block for one, made with an array to free.
        let phantom = block(e, 0x20, &[]);
        vtable(e, phantom, 6, &[(0x9c, 0)]);
        e.mem.set_u32(phantom + 8, 0x0301_0f08);
        let state = case.word(0);
        e.mem.set_u32(this + 0x594, u32::from(state == 0) * phantom);
        stand_ins(e, &[0x00aa_13e0], u32::from(state != 2) * phantom);
        keeps(e, 0x00c6_d040, &[(1, 2)], phantom);
        if state == 3 {
            writes(
                e,
                0x0056_e0b0,
                0,
                &[0, 0, 0, 0x0301_e0bc, 3, 0x4000_0005],
                0,
            );
        }
        let world_ = block(e, 0x20, &[]);
        e.mem.set_u8(world_ + 0x16, u8::from(case.word(1) == 2));
        e.mem
            .set_u32(info + 0x88, u32::from(case.word(1) != 0) * world_);
        let collision_box = block(e, 0x20, &[]);
        vtable(e, collision_box, 4, &[(0x9c, 0)]);
        e.mem.set_u32(this + 0x598, case.word(2) * collision_box);
        // The proxy's own `Init` makes the Havok proxy.
        let proxy = block(e, 0xc0, &[]);
        e.register_double(0x00ca_c300, move |e, a| {
            e.mem.set_u32(a[0] + 8, proxy);
            ret(0)
        });
        vec![this, info]
    })
    .run()
    .assert_same();
}
