//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::Reached;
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
