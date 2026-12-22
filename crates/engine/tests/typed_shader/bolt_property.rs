use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{bolt_property, SHADER};

use bolt_property::BoltShaderProperty;
use std::cell::Cell;
use std::rc::Rc;
const MEMSET: u32 = 0x00ec_61c0;

const BOLT_SHADER_PROPERTY_RTTI: u32 = 0x0120_1f68;

const INSTANCE_COUNT: u32 = 0x0120_1f64;

const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;

const SHADER_PROPERTY_DESTRUCT: u32 = 0x00ba_a0e0;

const SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00ba_8b10;

const SHADER_PROPERTY_GET_VIEWER_STRINGS: u32 = 0x00ba_9890;

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const BOLT_SEGMENT_COUNT_00BC0B40: u32 = 0x00bc_0b40;

const BOLT_GET_SEGMENT_INDICES: u32 = 0x00bc_0b70;

const BOLT_RELEASE_00BC0C50: u32 = 0x00bc_0c50;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const NI_FREE_SIZED: u32 = 0x00aa_1460;

const RAND: u32 = 0x00ec_adb8;

const FTOL: u32 = 0x00ec_62c0;

const CEIL: u32 = 0x00ec_9e10;

const CRT_SQRT: u32 = 0x00ec_6040;

const POINT_NORMALIZE: u32 = 0x004a_0c10;

const RAND_MAX_01029790: u32 = 0x0102_9790;

const HALF_01011588: u32 = 0x0101_1588;

const ONE_01012070: u32 = 0x0101_2070;

const ZERO_01012060: u32 = 0x0101_2060;

const STEP_LIMIT_0101FFA0: u32 = 0x0101_ffa0;

const STEP_LIMIT_F32_0101E2BC: u32 = 0x0101_e2bc;

const BOLT_LENGTH_01018BFC: u32 = 0x0101_8bfc;

const BOLTS_RADIUS_01016410: u32 = 0x0101_6410;

const RADIUS_STRENGTH_01017718: u32 = 0x0101_7718;

const SUB_SEGMENTS_011AE61C: u32 = 0x011a_e61c;

const COLOUR_011A9BE0: u32 = 0x011a_9be0;

const POINT_011F426C: u32 = 0x011f_426c;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

fn arg_f64(a: &[u32]) -> f64 {
    f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32))
}

fn engine(e: &mut Engine) {
    for (address, value) in [
        (RAND_MAX_01029790, 32767.0f64),
        (HALF_01011588, 0.5),
        (ONE_01012070, 1.0),
        (ZERO_01012060, 0.0),
        (STEP_LIMIT_0101FFA0, 0.1),
    ] {
        e.mem.map(address, 8);
        e.mem.set_u64(address, value.to_bits());
    }
    e.mem.map(STEP_LIMIT_F32_0101E2BC, 4);
    e.mem.set_f32(STEP_LIMIT_F32_0101E2BC, 0.1);
    e.mem.map(POINT_011F426C, 12);
    e.register(RAND, |_, _| 0u32.into_ret());
    e.register(FTOL, |_, a| (arg_f64(a) as i32).into_ret());
    e.register(CEIL, |_, a| arg_f64(a).ceil().into_ret());
    e.register(CRT_SQRT, |_, a| arg_f64(a).sqrt().into_ret());
    e.register(POINT_NORMALIZE, |e, a| {
        let v: Vec<f32> = (0..3).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
        let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        for (i, value) in v.iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * i as u32, value / length);
        }
        Ret::default()
    });
}

fn bolt(e: &mut Engine, bolts: i32, per_bolt: i32) -> Ptr<BoltShaderProperty> {
    let this = Ptr::<BoltShaderProperty>::new(e.mem.alloc(0x190));
    let segments = e.mem.alloc(0x10 * (bolts * per_bolt).max(1) as u32);
    e.set(this, BoltShaderProperty::pSegmentData, segments);
    e.set(this, BoltShaderProperty::iNumBolts, bolts);
    e.set(this, BoltShaderProperty::iSegmentsPerBolt, per_bolt);
    e.set(this, BoltShaderProperty::iLookBack, 2);
    e.set(this, BoltShaderProperty::fSegmentLength, 1.0f32.to_bits());
    e.set(this, BoltShaderProperty::fBoltsRadius, 10.0f32.to_bits());
    this
}

fn set_segment(e: &mut Engine, this: Ptr<BoltShaderProperty>, index: i32, xyz: [f32; 3]) {
    let at = e.get(this, BoltShaderProperty::pSegmentData)
        + 0x10 * u32::from_ne_bytes(index.to_ne_bytes());
    for (i, value) in xyz.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *value);
    }
}

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(
        0x00bc_1b90,
        bolt_property::setup_geometry(Ptr<BoltShaderProperty>, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 2);
        args![this, 0x1234_5678u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn shift_segments() {
    Diff::new(entry!(
        0x00bc_1ba0,
        bolt_property::shift_segments(Ptr<BoltShaderProperty>, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 2, 3);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 2);
        args![this, 0.5f32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1ba0,
        bolt_property::shift_segments(Ptr<BoltShaderProperty>, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 2, 3);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 2);

        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 2);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
        args![this, 0.25f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn cut_back() {
    Diff::new(entry!(
        0x00bc_1c10,
        bolt_property::cut_back(Ptr<BoltShaderProperty>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, 10);
        args![this, 5u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1c10,
        bolt_property::cut_back(Ptr<BoltShaderProperty>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, 10);
        args![this, 2u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1c10,
        bolt_property::cut_back(Ptr<BoltShaderProperty>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, 10);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 3);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1c10,
        bolt_property::cut_back(Ptr<BoltShaderProperty>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, 10);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 3);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        args![this, 9u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn drop_front() {
    Diff::new(entry!(
        0x00bc_1c70,
        bolt_property::drop_front(Ptr<BoltShaderProperty>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        args![this, 6u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1c70,
        bolt_property::drop_front(Ptr<BoltShaderProperty>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        args![this, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1c70,
        bolt_property::drop_front(Ptr<BoltShaderProperty>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 1);
        args![this, 2u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn timed_drop() {
    Diff::new(entry!(
        0x00bc_1cc0,
        bolt_property::timed_drop(Ptr<BoltShaderProperty>, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 7);
        e.set(this, BoltShaderProperty::iTotalAddedSegments, 6);
        e.set(this, BoltShaderProperty::fTimer, 2.0f32.to_bits());
        e.set(this, BoltShaderProperty::fDistanceShort, 1.0f32.to_bits());
        args![this, 1.0f32, 4.0f32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_1cc0,
        bolt_property::timed_drop(Ptr<BoltShaderProperty>, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 7);
        e.set(this, BoltShaderProperty::iTotalAddedSegments, 6);
        e.set(this, BoltShaderProperty::fTimer, 2.0f32.to_bits());
        e.set(this, BoltShaderProperty::fDistanceShort, 1.0f32.to_bits());
        args![this, 0.1f32, 0.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00bc_1d40,
        bolt_property::construct(Ptr<BoltShaderProperty>) -> Ptr<BoltShaderProperty>
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(SHADER_PROPERTY_CONSTRUCT, |_, _| Ret::default());
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 6u32.into_ret());
        e.register(BOLT_GET_SEGMENT_INDICES, |_, _| Ret::default());
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(MEMSET, |_, _| Ret::default());
        let counter = Rc::new(Cell::new(0u32));
        let seen = counter.clone();
        e.register_double(RAND, move |_, _| {
            seen.set(seen.get() + 1);
            (32767 * (seen.get() % 2)).into_ret()
        });
        for (address, value) in [
            (BOLT_LENGTH_01018BFC, 2048.0f32),
            (BOLTS_RADIUS_01016410, 100.0),
            (RADIUS_STRENGTH_01017718, 3.0),
        ] {
            e.mem.map(address, 4);
            e.mem.set_f32(address, value);
        }
        e.mem.map(SUB_SEGMENTS_011AE61C, 4);
        e.mem.set_u32(SUB_SEGMENTS_011AE61C, 7);
        e.mem.map(COLOUR_011A9BE0, 16);
        for i in 0..4 {
            e.mem.set_u32(COLOUR_011A9BE0 + 4 * i, 0x100 + i);
        }
        e.mem.map(INSTANCE_COUNT, 4);
        let this = Ptr::<BoltShaderProperty>::new(e.mem.alloc(0x190));
        e.set(this, BoltShaderProperty::fBoltLength, 9.0f32.to_bits());
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(
        0x00bc_1fa0,
        bolt_property::destroy(Ptr<BoltShaderProperty>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
        e.register(BOLT_RELEASE_00BC0C50, |_, _| Ret::default());
        e.register(SHADER_PROPERTY_DESTRUCT, |_, _| Ret::default());
        e.mem.map(INSTANCE_COUNT, 4);
        e.mem.set_u32(INSTANCE_COUNT, 2);
        let this = bolt(e, 1, 2);
        let _array = e.get(this, BoltShaderProperty::pSegmentData);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(
        0x00bc_2020,
        bolt_property::clone_property(Ptr<BoltShaderProperty>, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        for address in [
            SHADER_PROPERTY_CONSTRUCT,
            BOLT_GET_SEGMENT_INDICES,
            MEMSET,
            SHADER_PROPERTY_COPY_MEMBERS,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 2u32.into_ret());
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        for address in [
            BOLT_LENGTH_01018BFC,
            BOLTS_RADIUS_01016410,
            RADIUS_STRENGTH_01017718,
            SUB_SEGMENTS_011AE61C,
            INSTANCE_COUNT,
        ] {
            e.mem.map(address, 4);
        }
        e.mem.map(COLOUR_011A9BE0, 16);
        args![0x1000u32, 0x2000u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2020,
        bolt_property::clone_property(Ptr<BoltShaderProperty>, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        for address in [
            SHADER_PROPERTY_CONSTRUCT,
            BOLT_GET_SEGMENT_INDICES,
            MEMSET,
            SHADER_PROPERTY_COPY_MEMBERS,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 2u32.into_ret());
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        for address in [
            BOLT_LENGTH_01018BFC,
            BOLTS_RADIUS_01016410,
            RADIUS_STRENGTH_01017718,
            SUB_SEGMENTS_011AE61C,
            INSTANCE_COUNT,
        ] {
            e.mem.map(address, 4);
        }
        e.mem.map(COLOUR_011A9BE0, 16);
        e.register(NI_ALLOCATE, |_, _| Ret::default());
        args![0x1000u32, 0x2000u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn place_segment() {
    Diff::new(entry!(
        0x00bc_20a0,
        bolt_property::place_segment(Ptr<BoltShaderProperty>, i32, i32, i32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        e.set(
            this,
            BoltShaderProperty::TargetLocation_x,
            16.0f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 1.0f32.to_bits());
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.5f32.to_bits(),
        );
        args![this, 0u32, 2u32, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_20a0,
        bolt_property::place_segment(Ptr<BoltShaderProperty>, i32, i32, i32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        e.set(
            this,
            BoltShaderProperty::TargetLocation_x,
            16.0f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 1.0f32.to_bits());
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.5f32.to_bits(),
        );
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.0625f32.to_bits(),
        );
        args![this, 0u32, 2u32, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_20a0,
        bolt_property::place_segment(Ptr<BoltShaderProperty>, i32, i32, i32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        e.set(
            this,
            BoltShaderProperty::TargetLocation_x,
            16.0f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 1.0f32.to_bits());
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.5f32.to_bits(),
        );
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.0625f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 10.0f32.to_bits());
        set_segment(e, this, 1, [0.0, -1.0, 0.0]);
        args![this, 0u32, 2u32, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_20a0,
        bolt_property::place_segment(Ptr<BoltShaderProperty>, i32, i32, i32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        e.set(
            this,
            BoltShaderProperty::TargetLocation_x,
            16.0f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 1.0f32.to_bits());
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.5f32.to_bits(),
        );
        e.set(
            this,
            BoltShaderProperty::fBoltsRadiusStrength,
            0.0625f32.to_bits(),
        );
        e.set(this, BoltShaderProperty::fBoltsRadius, 10.0f32.to_bits());
        set_segment(e, this, 1, [0.0, -1.0, 0.0]);
        e.set(this, BoltShaderProperty::fSegmentVariance, 1.0f32.to_bits());
        args![this, 0u32, 2u32, 1u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(
        0x00bc_2360,
        bolt_property::reset(Ptr<BoltShaderProperty>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 8u32.into_ret());
        let this = bolt(e, 3, 4);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 2);
        e.set(this, BoltShaderProperty::bStartFromPoint, 1);
        set_segment(e, this, 1, [1.0, 1.0, 1.0]);
        set_segment(e, this, 2, [2.0, 2.0, 2.0]);
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2360,
        bolt_property::reset(Ptr<BoltShaderProperty>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 8u32.into_ret());
        let this = bolt(e, 3, 4);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 2);
        e.set(this, BoltShaderProperty::bStartFromPoint, 1);
        set_segment(e, this, 1, [1.0, 1.0, 1.0]);
        set_segment(e, this, 2, [2.0, 2.0, 2.0]);
        e.set(this, BoltShaderProperty::bStartFromPoint, 0);
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2360,
        bolt_property::reset(Ptr<BoltShaderProperty>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(BOLT_SEGMENT_COUNT_00BC0B40, |_, _| 8u32.into_ret());
        let this = bolt(e, 3, 4);
        e.set(this, BoltShaderProperty::bWrapped, 1);
        e.set(this, BoltShaderProperty::iBoltStartSegment, 2);
        e.set(this, BoltShaderProperty::bStartFromPoint, 1);
        set_segment(e, this, 1, [1.0, 1.0, 1.0]);
        set_segment(e, this, 2, [2.0, 2.0, 2.0]);
        e.set(this, BoltShaderProperty::bStartFromPoint, 0);
        e.set(this, BoltShaderProperty::iSegmentsPerBolt, 3);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(
        0x00bc_2510,
        bolt_property::delete(Ptr<BoltShaderProperty>, u8) -> Ptr<BoltShaderProperty>
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        for address in [
            MEMORY_MANAGER_DEALLOCATE,
            BOLT_RELEASE_00BC0C50,
            SHADER_PROPERTY_DESTRUCT,
            NI_FREE_SIZED,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.map(INSTANCE_COUNT, 4);
        e.mem.set_u32(INSTANCE_COUNT, 5);
        let this = bolt(e, 1, 2);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2510,
        bolt_property::delete(Ptr<BoltShaderProperty>, u8) -> Ptr<BoltShaderProperty>
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        for address in [
            MEMORY_MANAGER_DEALLOCATE,
            BOLT_RELEASE_00BC0C50,
            SHADER_PROPERTY_DESTRUCT,
            NI_FREE_SIZED,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.map(INSTANCE_COUNT, 4);
        e.mem.set_u32(INSTANCE_COUNT, 5);
        let this = bolt(e, 1, 2);
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn passes() {
    Diff::new(entry!(
        0x00bc_2540,
        bolt_property::passes(Ptr<BoltShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
        e.register(RENDER_PASS_ARRAY_ADD, |e, a| {
            let pass = e.mem.alloc(0x10);
            let count = e.mem.u32(a[0] + 0x10);
            let buffer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(buffer + 4 * count, pass);
            e.mem.set_u32(a[0] + 0x10, count + 1);
            Ret::default()
        });
        let this = bolt(e, 1, 2);
        let list = e.mem.alloc(0x14);
        let buffer = e.mem.alloc(0x10);
        e.mem.set_u32(list + 4, buffer);
        e.mem.set_u32(this.addr() + 0x3c, list);
        let words = args![this, 0x5000u32, 1u32, 2u32, 3u32, 4u32, 5u32];
        words.to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn grow() {
    Diff::new(entry!(
        0x00bc_2590,
        bolt_property::grow(Ptr<BoltShaderProperty>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        set_segment(e, this, 2, [0.0, 2.0, 0.0]);
        set_segment(e, this, 3, [0.0, 3.0, 0.0]);
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2590,
        bolt_property::grow(Ptr<BoltShaderProperty>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 4);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
        e.set(this, BoltShaderProperty::iBoltEndSegment, 3);
        set_segment(e, this, 2, [0.0, 2.0, 0.0]);
        set_segment(e, this, 3, [0.0, 3.0, 0.0]);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn grow_by_distance() {
    Diff::new(entry!(
        0x00bc_2660,
        bolt_property::grow_by_distance(Ptr<BoltShaderProperty>, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::fTimer, 1.0f32.to_bits());
        e.set(this, BoltShaderProperty::fDistanceLong, 1.0f32.to_bits());
        args![this, 0.5f32, 3.5f32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2660,
        bolt_property::grow_by_distance(Ptr<BoltShaderProperty>, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::fTimer, 1.0f32.to_bits());
        e.set(this, BoltShaderProperty::fDistanceLong, 1.0f32.to_bits());
        e.set(this, BoltShaderProperty::fDistanceLong, 12.0f32.to_bits());
        args![this, 0.0f32, 12.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(
        0x00bc_2740,
        bolt_property::update(Ptr<BoltShaderProperty>, f32, f32, f32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltEndSegment, 1);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        args![this, 0.5f32, 3.5f32, 2.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2740,
        bolt_property::update(Ptr<BoltShaderProperty>, f32, f32, f32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltEndSegment, 1);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        args![this, 0.0f32, 0.5f32, 0.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_2740,
        bolt_property::update(Ptr<BoltShaderProperty>, f32, f32, f32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltEndSegment, 1);
        set_segment(e, this, 0, [0.0, 0.0, 0.0]);
        set_segment(e, this, 1, [0.0, 1.0, 0.0]);
        set_segment(e, this, 0, [0.0, -2.5, 0.0]);
        args![this, 0.0f32, 2.5f32, 0.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn dispatch() {
    Diff::new(entry!(
        0x00bc_28b0,
        bolt_property::dispatch(Ptr<BoltShaderProperty>, f32, f32, f32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::fTimer, 1.0f32.to_bits());
        args![this, 0.5f32, 0.0f32, 9.0f32, 0x100u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bc_28b0,
        bolt_property::dispatch(Ptr<BoltShaderProperty>, f32, f32, f32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = bolt(e, 1, 8);
        e.set(this, BoltShaderProperty::fBoltsRadius, 0.0f32.to_bits());
        e.set(this, BoltShaderProperty::fTimer, 1.0f32.to_bits());
        e.set(this, BoltShaderProperty::iBoltEndSegment, 7);
        args![this, 1.0f32, 0.0f32, 2.0f32, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(
        0x00bc_28f0,
        bolt_property::viewer_strings(Ptr<BoltShaderProperty>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.mem.map(BOLT_SHADER_PROPERTY_RTTI, 4);
        e.mem.set_u32(BOLT_SHADER_PROPERTY_RTTI, 0x0109_0000);
        e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(VIEWER_STRING_NAME, |_, a| (a[0] + 1).into_ret());
        e.register(STRING_ARRAY_SET_SIZE, |e, a| {
            let base = e.mem.alloc(4 * a[1]);
            e.mem.set_u32(a[0] + 4, base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(STRING_ARRAY_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 0xe, 4);
        let this = bolt(e, 1, 2);
        args![this, strings].to_vec()
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
