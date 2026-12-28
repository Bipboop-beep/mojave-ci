//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::{Call, Reached};
use super::*;
use engine_core::typed::leaf;

trait ReplacedCase {
    fn replaced_case(self) -> Diff;
}

impl ReplacedCase for Diff {
    /// [`Geometry::set_ups`]'s comparison with stand-ins allowed over the shader family's members.
    fn replaced_case(self) -> Diff {
        self.family_with_doubles(&shader::SHADER)
            .family(&leaf::LEAVES)
            .family(&pathing::PATHING)
            .family(&render::RENDER)
            .ignore_calls(&[0x00b4_f5d0])
            .translation_calls_plainly(SET_UP_PLAIN)
            .max_calls(MAX_CALLS)
            .main_thread(1)
            .float_sweep(0)
    }
}

const VERTEX_ENTRY_12: u32 = 0x00b7_9050;
const VERTEX_ENTRY_15: u32 = 0x00b7_90d0;
const VERTEX_ENTRY_16: u32 = 0x00b7_9100;
const VERTEX_ENTRY_17: u32 = 0x00b7_9180;
const VERTEX_ENTRY_21: u32 = 0x00b7_91f0;
const PIXEL_ENTRY_2: u32 = 0x00b7_9410;
const TOGGLES: u32 = 0x00b7_95b0;
const PIXEL_ENTRY_16: u32 = 0x00b7_96f0;
const PIXEL_ENTRY_19: u32 = 0x00b7_9730;
const PIXEL_ENTRY_20: u32 = 0x00b7_98c0;
const OBJ_TO_CUBE: u32 = 0x00b7_b730;
const SHADOW_PROJ: u32 = 0x00b7_b930;
const AMBIENT_EMITTANCE: u32 = 0x00b7_ba70;
const CLIP_PLANES: u32 = 0x00b7_be00;

/// Every set-up of the usual path, vertex entry 17 before 16; none for the four pass types with a
/// set-up of their own. The first entry's stand-in changes what the caller read at its start, so
/// the words after it are the ones it kept.
#[test]
fn geometry_constants_reach_the_replaced_set_ups() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b7_dab0,
        geometry::setup_geometry_constants(Ptr<_>, Ptr<_>)
    ))
    .replaced_case()
    .inputs(&[
        Input::Of(&[0x10, 6, 8, 0x93, 0xfe, 0x231, 4, 5, 0x250, 0x251]),
        // Skinned; the block's word that the ambient set-up and the toggles get, with a pixel map or
        // none.
        Input::Of(TWO_WAYS),
        Input::Of(&[0, 4, 3]),
    ])
    .setup(move |e, c| {
        let mut s = Shape::plain();
        s.pass_type = c.word(0);
        s.kind = c.word(0) as u16;
        s.skinned = c.word(1) != 0;
        s.misc = c.word(2);
        let g = geometry_shape(e, &s);
        let (shader, geometry, property, kind) = (g.shader, g.geometry, g.property, g.pass_type);
        let transform = g.transform();
        let calls: Vec<Call> = vec![
            (
                AMBIENT_EMITTANCE,
                vec![shader, property, g.rendering, geometry, g.fog],
            ),
            (
                OBJ_TO_CUBE,
                vec![shader, g.rendering, kind, g.skin, transform],
            ),
            (SHADOW_PROJ, vec![shader, g.block, g.skin, transform]),
            (VERTEX_ENTRY_12, vec![shader, g.skin]),
            (VERTEX_ENTRY_15, vec![shader, property]),
            (VERTEX_ENTRY_17, vec![shader, geometry]),
            (VERTEX_ENTRY_16, vec![shader, geometry]),
            (VERTEX_ENTRY_21, vec![shader, kind, property, geometry]),
            (PIXEL_ENTRY_2, vec![shader, kind, g.rendering]),
            (
                TOGGLES,
                vec![
                    shader,
                    kind,
                    geometry,
                    property,
                    g.fog,
                    g.rendering,
                    g.first_property,
                ],
            ),
            (PIXEL_ENTRY_16, vec![shader, property]),
            (PIXEL_ENTRY_19, vec![]),
            (CLIP_PLANES, vec![shader, kind]),
            (PIXEL_ENTRY_20, vec![shader, property]),
        ];
        let own_set_up = matches!(kind, 4 | 5 | 0x250 | 0x251);
        seen.expect(e, if own_set_up { vec![] } else { calls.clone() });
        for (addr, _) in calls {
            seen.stand_in(e, addr, |_, _| ret(0x5a5a_5a5a));
        }
        let other = e.mem.alloc(0x100);
        let block = g.block;
        seen.stand_in(e, VERTEX_ENTRY_12, move |e, _| {
            for at in [0x011f_91e0, geometry + 0xbc, block, block + 8, block + 0xc] {
                set(e, at, other);
            }
            set(e, 0x011f_91e4, 4);
            ret(0x5a5a_5a5a)
        });
        vec![g.shader, g.block]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// A stage set-up the texture set-up calls: the stage and, for the property's textures, the index.
#[derive(Clone, Copy)]
enum StageSetUp {
    First(u32, u32),
    Second(u32, u32),
    Light(u32),
    Shared(u32),
    Fourth(u32),
    Fifth(u32),
}
use StageSetUp::*;

/// The index is the rendering object's selector byte.
const SELECTOR: u32 = u32::MAX;

const STAGE_TEXTURE: u32 = 0x00b7_c0a0;
const STAGE_SECOND_TEXTURE: u32 = 0x00b7_c0e0;
const STAGE_LIGHT_TEXTURE: u32 = 0x00b7_c120;
const STAGE_SHARED_TEXTURE: u32 = 0x00b7_c190;
const STAGE_FOURTH_TEXTURE: u32 = 0x00b7_c290;
const STAGE_FIFTH_TEXTURE: u32 = 0x00b7_c2c0;

/// A type of each body of the original's jump table that has stage set-ups, and its calls.
const BODIES: &[(u32, &[StageSetUp])] = &[
    (0x2, &[First(0, 0)]),
    (0x59, &[First(0, 0)]),
    (0x64, &[Second(1, 0), First(0, 0)]),
    (0x66, &[Second(1, 0), First(0, 0)]),
    (
        0x68,
        &[First(0, 0), Second(1, 0), First(2, 1), Second(3, 1)],
    ),
    (0x7c, &[Second(0, 0)]),
    (0x93, &[First(0, SELECTOR), Second(1, SELECTOR)]),
    (0x95, &[First(0, 0), Second(1, 0)]),
    (0x96, &[First(0, 0), Second(1, 0)]),
    (0x97, &[First(0, 0), Second(1, 0), First(4, 1)]),
    (0xc4, &[First(0, 0), Second(1, 0)]),
    (0xd8, &[First(0, 0), Second(1, 0)]),
    (
        0xfe,
        &[
            First(0, 0),
            Second(1, 0),
            First(4, 1),
            Second(6, 1),
            Shared(7),
        ],
    ),
    (0x14b, &[First(0, 0), First(1, 1), Second(2, 1)]),
    (0x14c, &[First(0, 0), First(1, 1)]),
    (0x155, &[Second(0, 0)]),
    (0x230, &[First(0, SELECTOR), Second(1, SELECTOR), Shared(2)]),
    (0x231, &[First(0, 0), Light(6)]),
    (0x244, &[Fifth(2), Fourth(3), Second(0, 0)]),
    (0x248, &[Fifth(3), Fourth(1), Second(0, 0)]),
    // Bodies without one, and a type outside the table.
    (0x4, &[]),
    (0x1fe, &[]),
    (0x2d6, &[]),
    (0x22f, &[]),
];

/// Every body's stage set-ups, in its order. The first stage's stand-in changes the selector byte:
/// both stages get the one the set-up read.
#[test]
fn geometry_textures_reach_the_replaced_stage_set_ups() {
    let kinds: Vec<u32> = BODIES.iter().map(|b| b.0).collect();
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b7_d200,
        textures::setup_geometry_textures(Ptr<_>, Ptr<_>)
    ))
    .replaced_case()
    .inputs(&[
        Input::Of(Box::leak(kinds.into_boxed_slice())),
        Input::Of(&[3, 0, 0x83]),
    ])
    .setup(move |e, c| {
        let (kind, selector) = (c.word(0), c.word(1));
        let g = geometry_shape(e, &texture_shape(kind, selector, 0, true));
        let (property, rendering) = (g.property, g.rendering);
        let body = BODIES.iter().find(|b| b.0 == kind).expect("a body").1;
        let index = |i: u32| if i == SELECTOR { selector } else { i };
        let call = |set_up: &StageSetUp| match *set_up {
            First(stage, i) => (STAGE_TEXTURE, vec![property, stage, index(i)]),
            Second(stage, i) => (STAGE_SECOND_TEXTURE, vec![property, stage, index(i)]),
            Light(stage) => (STAGE_LIGHT_TEXTURE, vec![stage]),
            Shared(stage) => (STAGE_SHARED_TEXTURE, vec![stage]),
            Fourth(stage) => (STAGE_FOURTH_TEXTURE, vec![property, stage, 0]),
            Fifth(stage) => (STAGE_FIFTH_TEXTURE, vec![property, stage, 0]),
        };
        seen.expect(e, body.iter().map(call).collect());
        for addr in [
            STAGE_SECOND_TEXTURE,
            STAGE_LIGHT_TEXTURE,
            STAGE_SHARED_TEXTURE,
            STAGE_FOURTH_TEXTURE,
            STAGE_FIFTH_TEXTURE,
        ] {
            seen.stand_in(e, addr, |_, _| ret(0x5a5a_5a5a));
        }
        seen.stand_in(e, STAGE_TEXTURE, move |e, _| {
            e.mem.set_u8(rendering + 0xb, 0x55);
            ret(0x5a5a_5a5a)
        });
        vec![g.shader, g.block]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn geometry_reaches_world_lights_and_eye() {
    const WORLD: u32 = 0x00b7_c750;
    const LIGHTS: u32 = 0x00b7_8a90;
    const EYE: u32 = 0x00b7_8ef0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b7_dab0,
        geometry::setup_geometry_constants(Ptr<_>, Ptr<_>)
    ))
    .replaced_case()
    .inputs(&[Input::Of(&[0x10, 4, 5, 0x250, 0x251]), Input::Flag])
    .setup(move |e, c| {
        let mut shape = Shape::plain();
        shape.pass_type = c.word(0);
        shape.kind = c.word(0) as u16;
        shape.skinned = c.word(1) != 0;
        let g = geometry_shape(e, &shape);
        let transform = g.transform();
        let matrix: [u32; 16] = std::array::from_fn(|i| 0x3f00_1000 + i as u32);
        e.register_double(0x00c4_c2d0, move |e, a| {
            for (i, word) in matrix.iter().enumerate() {
                e.mem.set_u32(a[2] + 4 * i as u32, *word);
            }
            ret(0)
        });
        let mut calls = Vec::new();
        if g.skin == 0 {
            calls.push((WORLD, vec![g.shader, g.geometry, transform]));
        }
        if g.pass_type == 0x10 {
            let mut lights = vec![g.property, g.rendering];
            lights.extend(matrix);
            lights.extend([transform, g.pass_type, g.skin]);
            calls.push((LIGHTS, lights));
            let mut eye = vec![g.pass_type, transform];
            eye.extend(matrix);
            calls.push((EYE, eye));
        }
        seen.expect(e, calls);
        for address in [WORLD, LIGHTS, EYE] {
            seen.stand_in(e, address, |_, _| ret(0x5a5a_5a5a));
        }
        vec![g.shader, g.block]
    })
    .run();
    reached.check();
    report.assert_same();
}
