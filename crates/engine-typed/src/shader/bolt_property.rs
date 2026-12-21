//! BSShader: bolt property.
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `BoltShaderProperty` (Xbox PDB), using PC field offsets.
    pub struct BoltShaderProperty / BoltShaderPropertyImage: 0x190 {
        0x00 bytes_00: [u8; 96],
        0x60 pSegmentData: u32,
        0x64 TargetLocation_x: u32,
        0x68 TargetLocation_y: u32,
        0x6c TargetLocation_z: u32,
        0x70 fTimer: u32,
        0x74 iLookBack: i32,
        0x78 iBoltStartSegment: i32,
        0x7c iBoltEndSegment: i32,
        0x80 iTotalSegmentCount: i32,
        0x84 fDistanceLong: u32,
        0x88 fTortuosity: u32,
        0x8c bytes_8c: [u8; 156],
        0x128 iNumBolts: i32,
        0x12c fBoltLength: u32,
        0x130 fBoltsRadius: u32,
        0x134 fBoltsRadiusStrength: u32,
        0x138 fBoltSmallWidth: u32,
        0x13c fBoltGrowWidth: u32,
        0x140 iSegmentsPerBolt: i32,
        0x144 fSegmentLength: u32,
        0x148 fSegmentVariance: u32,
        0x14c iSubSegments: u32,
        0x150 fSubSegmentVariance: u32,
        0x154 CoreColor: u32,
        0x158 bytes_158: [u8; 12],
        0x164 GlowColor: u32,
        0x168 bytes_168: [u8; 12],
        0x174 bWrapped: u8,
        0x175 bMoving: u8,
        0x176 bGuided: u8,
        0x177 bStartFromPoint: u8,
        0x178 pMyGeometry: u32,
        0x17c iBoltMidSegment: i32,
        0x180 fDistanceShort: u32,
        0x184 iBoltCurrentSegmentCount: i32,
        0x188 iTotalAddedSegments: i32,
        0x18c fAlpha: u32,
    }
}

const BOLT_SHADER_PROPERTY_VTABLE: u32 = 0x010b_a528;

const BOLT_SHADER_PROPERTY_RTTI: u32 = 0x0120_1f68;

const INSTANCE_COUNT: u32 = 0x0120_1f64;

const BOLT_SHADER_PROPERTY_SIZE: u32 = 0x190;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

const RAND_MAX: u32 = 0x0102_9790;

const HALF: u32 = 0x0101_1588;

const ONE: u32 = 0x0101_2070;

const ZERO: u32 = 0x0101_2060;

const STEP_LIMIT: u32 = 0x0101_ffa0;

const STEP_LIMIT_F32: u32 = 0x0101_e2bc;

const BOLT_LENGTH: u32 = 0x0101_8bfc;

const BOLTS_RADIUS: u32 = 0x0101_6410;

const RADIUS_STRENGTH: u32 = 0x0101_7718;

const SUB_SEGMENTS: u32 = 0x011a_e61c;

const COLOUR: u32 = 0x011a_9be0;

const POINT: u32 = 0x011f_426c;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
fn segment(e: &Engine, this: Ptr<BoltShaderProperty>, index: i32) -> u32 {
    e.get(this, BoltShaderProperty::pSegmentData)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(0x10))
}

fn random_fraction(e: &mut Engine) -> u32 {
    let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    let divisor = f64::from_bits(e.global::<u64>(RAND_MAX));
    x87_store32(x87_div(f64::from(random), divisor))
}

fn float_to_int(e: &mut Engine, value: f64) -> i32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, value); registers value).i32()
}
// Typed from 00bc1b90
pub fn setup_geometry(e: &mut Engine, this: Ptr<BoltShaderProperty>, geometry: u32) -> u32 {
    e.set(this, BoltShaderProperty::pMyGeometry, geometry);
    (geometry & 0xffff_ff00) | 1
}

// Typed from 00bc1ba0
pub fn shift_segments(e: &mut Engine, this: Ptr<BoltShaderProperty>, delta: f32) {
    let delta = x87_load32(delta.to_bits());
    let mut wrapped = e.get(this, BoltShaderProperty::bWrapped);
    let mut index = e.get(this, BoltShaderProperty::iBoltStartSegment);
    let mut from_top = true;
    loop {
        let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
        let runs = from_top && wrapped != 0 && index < per_bolt;
        if !runs && index > e.get(this, BoltShaderProperty::iBoltEndSegment) {
            break;
        }
        let mut bolt = 0i32;
        while bolt < e.get(this, BoltShaderProperty::iNumBolts) {
            let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
            let y =
                segment(e, this, per_bolt.wrapping_mul(bolt).wrapping_add(index)).wrapping_add(4);
            bolt = bolt.wrapping_add(1);
            let value = x87_store32(x87_add(x87_load32(e.mem.u32(y)), delta));
            e.mem.set_u32(y, value);
        }
        index = index.wrapping_add(1);
        if index < e.get(this, BoltShaderProperty::iSegmentsPerBolt) {
            from_top = true;
            continue;
        }
        if wrapped == 0 {
            from_top = false;
            continue;
        }
        index = 0;
        wrapped = 0;
        from_top = true;
    }
}

// Typed from 00bc1c10
pub fn cut_back(e: &mut Engine, this: Ptr<BoltShaderProperty>, count: i32) -> i32 {
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let quotient = count.wrapping_div(per_bolt);
    let remainder = count.wrapping_rem(per_bolt);
    let end = e
        .get(this, BoltShaderProperty::iBoltEndSegment)
        .wrapping_sub(remainder);
    e.set(this, BoltShaderProperty::iBoltEndSegment, end);
    let current = |e: &mut Engine| {
        let left = e
            .get(this, BoltShaderProperty::iBoltCurrentSegmentCount)
            .wrapping_sub(remainder);
        e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, left);
    };
    if e.get(this, BoltShaderProperty::bWrapped) != 0 {
        if end < 0 {
            let start = e
                .get(this, BoltShaderProperty::iBoltStartSegment)
                .wrapping_add(per_bolt);
            e.set(this, BoltShaderProperty::iBoltStartSegment, start);
            e.set(this, BoltShaderProperty::bWrapped, 0);
        }
        if e.get(this, BoltShaderProperty::bWrapped) != 0 {
            current(e);
            return quotient;
        }
    }
    let start = e.get(this, BoltShaderProperty::iBoltStartSegment);
    current(e);
    if end > start {
        return start;
    }
    e.set(this, BoltShaderProperty::iBoltEndSegment, start);
    start
}

// Typed from 00bc1c70
pub fn drop_front(e: &mut Engine, this: Ptr<BoltShaderProperty>, count: i32) {
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let remainder = count.wrapping_rem(per_bolt);
    let start = e
        .get(this, BoltShaderProperty::iBoltStartSegment)
        .wrapping_add(remainder);
    e.set(this, BoltShaderProperty::iBoltStartSegment, start);
    if e.get(this, BoltShaderProperty::bWrapped) != 0 && start >= per_bolt {
        e.set(
            this,
            BoltShaderProperty::iBoltStartSegment,
            start.wrapping_sub(per_bolt),
        );
        e.set(this, BoltShaderProperty::bWrapped, 0);
    }
    let left = e
        .get(this, BoltShaderProperty::iBoltCurrentSegmentCount)
        .wrapping_sub(remainder);
    e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, left);
    if e.get(this, BoltShaderProperty::bWrapped) == 0 {
        let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
        if e.get(this, BoltShaderProperty::iBoltStartSegment) >= end {
            e.set(this, BoltShaderProperty::iBoltStartSegment, end);
        }
    }
}

// Typed from 00bc1cc0
pub fn timed_drop(e: &mut Engine, this: Ptr<BoltShaderProperty>, a: f32, b: f32) {
    let a = x87_load32(a.to_bits());
    let product = x87_store32(x87_mul(a, x87_m32(b.to_bits())));
    let added = f64::from(e.get(this, BoltShaderProperty::iTotalAddedSegments));
    let rate = x87_div(added, x87_m32(e.get(this, BoltShaderProperty::fTimer)));
    let mut count = float_to_int(e, x87_mul(a, rate));
    if count <= 0 {
        count = 1;
    }
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let remainder = count.wrapping_rem(per_bolt);
    let start = e
        .get(this, BoltShaderProperty::iBoltStartSegment)
        .wrapping_add(remainder);
    e.set(this, BoltShaderProperty::iBoltStartSegment, start);
    let mut clamp = true;
    if e.get(this, BoltShaderProperty::bWrapped) != 0 {
        if start >= per_bolt {
            e.set(
                this,
                BoltShaderProperty::iBoltStartSegment,
                start.wrapping_sub(per_bolt),
            );
            e.set(this, BoltShaderProperty::bWrapped, 0);
        }
        clamp = e.get(this, BoltShaderProperty::bWrapped) == 0;
    }
    if clamp {
        let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
        if e.get(this, BoltShaderProperty::iBoltStartSegment) >= end {
            e.set(this, BoltShaderProperty::iBoltStartSegment, end);
        }
    }
    let distance = x87_load32(e.get(this, BoltShaderProperty::fDistanceShort));
    let left = e
        .get(this, BoltShaderProperty::iBoltCurrentSegmentCount)
        .wrapping_sub(remainder);
    e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, left);
    let distance = x87_store32(x87_add(distance, x87_m32(product)));
    e.set(this, BoltShaderProperty::fDistanceShort, distance);
}

// Typed from 00bc1d40
pub fn construct(e: &mut Engine, this: Ptr<BoltShaderProperty>) -> Ptr<BoltShaderProperty> {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(this))
    );
    let zero = x87_store32(0.0);
    e.mem.set_u32(base, BOLT_SHADER_PROPERTY_VTABLE);
    for word in 0..8u32 {
        e.mem.set_u32(base + 0x154 + 4 * word, zero);
    }
    e.set(this, BoltShaderProperty::fDistanceLong, zero);
    e.set(this, BoltShaderProperty::iTotalSegmentCount, 0);
    e.set(this, BoltShaderProperty::fDistanceShort, zero);
    e.set(this, BoltShaderProperty::iBoltCurrentSegmentCount, 0);
    e.set(this, BoltShaderProperty::fTimer, zero);
    e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
    e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
    let length = x87_quiet_bits(e.get(this, BoltShaderProperty::fBoltLength));
    e.set(this, BoltShaderProperty::TargetLocation_x, zero);
    e.set(this, BoltShaderProperty::TargetLocation_y, length);
    e.set(this, BoltShaderProperty::bWrapped, 0);
    e.set(this, BoltShaderProperty::bGuided, 1);
    e.set(this, BoltShaderProperty::bStartFromPoint, 1);
    e.set(this, BoltShaderProperty::TargetLocation_z, zero);
    e.set(this, BoltShaderProperty::iLookBack, 4);
    let segments = i32::from_ne_bytes(
        typed_call!(
            FAMILY,
            0x00bc_0b40,
            crate::shader::bolt_effect::segment_count(e)
        )
        .to_ne_bytes(),
    );
    let one = x87_store32(1.0);
    e.set(this, BoltShaderProperty::fSegmentLength, one);
    e.set(this, BoltShaderProperty::iSegmentsPerBolt, segments);
    e.set(this, BoltShaderProperty::fSegmentVariance, one);
    let sub_segments = e.global::<u32>(SUB_SEGMENTS);
    e.set(this, BoltShaderProperty::fSubSegmentVariance, one);
    let bolt_length = x87_quiet_bits(e.global::<u32>(BOLT_LENGTH));
    e.set(this, BoltShaderProperty::iSubSegments, sub_segments);
    e.set(this, BoltShaderProperty::fBoltLength, bolt_length);
    e.set(this, BoltShaderProperty::iNumBolts, 1);
    let radius = x87_quiet_bits(e.global::<u32>(BOLTS_RADIUS));
    e.set(this, BoltShaderProperty::iTotalAddedSegments, 0);
    e.set(this, BoltShaderProperty::fBoltsRadius, radius);
    let strength = x87_quiet_bits(e.global::<u32>(RADIUS_STRENGTH));
    e.set(this, BoltShaderProperty::fBoltsRadiusStrength, strength);
    e.set(this, BoltShaderProperty::fBoltSmallWidth, strength);
    e.set(this, BoltShaderProperty::fBoltGrowWidth, one);
    for colour in [0x154u32, 0x164] {
        for word in 0..4u32 {
            let value = e.global::<u32>(COLOUR + 4 * word);
            e.mem.set_u32(base + colour + 4 * word, value);
        }
    }
    e.set(this, BoltShaderProperty::bMoving, 1);
    typed_call!(FAMILY, 0x00bc_0b70, crate::shader::bolt::segment_indices(e));
    e.set(this, BoltShaderProperty::pMyGeometry, 0);
    let count = typed_call!(
        FAMILY,
        0x00bc_0b40,
        crate::shader::bolt_effect::segment_count(e)
    );
    let bytes = count.saturating_mul(0x10);
    let array = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    e.set(this, BoltShaderProperty::pSegmentData, array);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(array),
            0,
            crate::word_as(count.wrapping_shl(4))
        )
    );
    for index in 0..40u32 {
        let value = random_fraction(e);
        e.mem.set_u32(base + 0x88 + 4 * index, value);
    }
    let instances = e.global::<u32>(INSTANCE_COUNT).wrapping_add(1);
    e.set_global(INSTANCE_COUNT, instances);
    e.set(this, BoltShaderProperty::fAlpha, one);
    e.set(this, BoltShaderProperty::iTotalAddedSegments, 0);

    e.mem.set_u32(base + 0x58, 0x19);
    e.mem.set_u32(base + 0x1c, 0xf);
    this
}

// Typed from 00bc1fa0
pub fn destroy(e: &mut Engine, this: Ptr<BoltShaderProperty>) {
    e.mem.set_u32(this.addr(), BOLT_SHADER_PROPERTY_VTABLE);
    let array = e.get(this, BoltShaderProperty::pSegmentData);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, array]);
    let instances = e.global::<u32>(INSTANCE_COUNT).wrapping_sub(1);
    e.set_global(INSTANCE_COUNT, instances);
    if instances == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00bc_0c50,
            crate::dispatch::callbacks::release_bolt_indices(e)
        );
    }
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(this))
    );
}

// Typed from 00bc2020
pub fn clone_property(e: &mut Engine, this: Ptr<BoltShaderProperty>, cloning: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(BOLT_SHADER_PROPERTY_SIZE))
    );
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00bc_1d40, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    clone
}

// Typed from 00bc20a0
pub fn place_segment(
    e: &mut Engine,
    this: Ptr<BoltShaderProperty>,
    bolt: i32,
    index: i32,
    previous: i32,
    back: i32,
) {
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let row = per_bolt.wrapping_mul(bolt);
    let target = row.wrapping_add(index);
    let from = segment(e, this, row.wrapping_add(previous));
    let p = [e.mem.u32(from), e.mem.u32(from + 4), e.mem.u32(from + 8)];
    let per_bolt_now = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let to = segment(e, this, per_bolt_now.wrapping_mul(bolt).wrapping_add(back));
    let q = [e.mem.u32(to), e.mem.u32(to + 4), e.mem.u32(to + 8)];
    let mut d = [0u32; 3];
    for i in 0..3 {
        d[i] = x87_store32(x87_sub(x87_load32(p[i]), x87_m32(q[i])));
    }

    if 0.0 > x87_m32(d[1]) {
        d = [
            e.global::<u32>(POINT),
            e.global::<u32>(POINT + 4),
            e.global::<u32>(POINT + 8),
        ];
    }
    let one = f64::from_bits(e.global::<u64>(ONE));
    d[1] = x87_store32(x87_add(x87_load32(d[1]), one));
    let d = e.with_stack(0xc, |e, local| {
        let local = local.addr();
        for (i, word) in d.iter().enumerate() {
            e.mem.set_u32(local + 4 * u32::try_from(i).unwrap(), *word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(local))
        );
        [e.mem.u32(local), e.mem.u32(local + 4), e.mem.u32(local + 8)]
    });
    let length = x87_load32(x87_store32(x87_load32(
        e.get(this, BoltShaderProperty::fSegmentLength),
    )));
    let step = [
        x87_store32(x87_mul(length, x87_m32(d[0]))),
        x87_store32(x87_mul(length, x87_m32(d[1]))),
        x87_store32(x87_mul(length, x87_m32(d[2]))),
    ];
    let fraction = x87_store32(x87_div(f64::from(index), f64::from(per_bolt_now)));
    let half = f64::from_bits(e.global::<u64>(HALF));
    let offset = (u32::from_ne_bytes(target.to_ne_bytes())).wrapping_mul(0x10);
    let scatter = |e: &mut Engine, step: u32, base: u32| {
        let random = random_fraction(e);
        let variance = e.get(this, BoltShaderProperty::fSegmentVariance);
        let spread = x87_mul(x87_load32(variance), x87_m32(random));
        let moved = x87_add(x87_load32(step), x87_m32(base));
        let sum = x87_add(spread, moved);
        let variance = e.get(this, BoltShaderProperty::fSegmentVariance);
        x87_quiet_bits(x87_store32(x87_sub(
            sum,
            x87_mul(x87_load32(variance), half),
        )))
    };
    let x = scatter(e, step[0], p[0]);
    let buffer = e.get(this, BoltShaderProperty::pSegmentData);
    e.mem.set_u32(buffer.wrapping_add(offset), x);
    let y = x87_quiet_bits(x87_store32(x87_add(x87_load32(step[1]), x87_m32(p[1]))));
    let buffer = e.get(this, BoltShaderProperty::pSegmentData);
    e.mem
        .set_u32(buffer.wrapping_add(offset).wrapping_add(4), y);
    let z = scatter(e, step[2], p[2]);
    let buffer = e.get(this, BoltShaderProperty::pSegmentData);
    e.mem
        .set_u32(buffer.wrapping_add(offset).wrapping_add(8), z);
    let placed = e
        .get(this, BoltShaderProperty::pSegmentData)
        .wrapping_add(offset);
    let target_x = x87_load32(e.get(this, BoltShaderProperty::TargetLocation_x));
    let f = x87_load32(fraction);
    let reach_x = x87_store32(x87_sub(x87_mul(target_x, f), x87_load32(e.mem.u32(placed))));
    let reach_z = x87_store32(x87_sub(
        x87_mul(
            f,
            x87_m32(e.get(this, BoltShaderProperty::TargetLocation_z)),
        ),
        x87_m32(e.mem.u32(placed.wrapping_add(8))),
    ));
    let rz = x87_load32(reach_z);
    let rx = x87_load32(reach_x);
    let squared = x87_store32(x87_add(x87_mul(rz, rz), x87_mul(rx, rx)));
    let root = typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(squared)); registers x87_load32(squared)).st0;
    let distance = x87_load32(x87_store32(x87_load32(x87_store32(root))));
    let radius = x87_load32(e.get(this, BoltShaderProperty::fBoltsRadius));

    if radius.partial_cmp(&distance) != Some(std::cmp::Ordering::Less) {
        return;
    }
    let beyond = x87_sub(
        distance,
        x87_m32(e.get(this, BoltShaderProperty::fBoltsRadius)),
    );
    let strength = x87_load32(e.get(this, BoltShaderProperty::fBoltsRadiusStrength));
    let pull = x87_load32(x87_store32(x87_div(x87_mul(strength, beyond), distance)));
    let reach = x87_load32(x87_quiet_bits(x87_store32(
        x87_load32(x87_store32(x87_mul(pull, distance))).abs(),
    )));
    let radius = x87_load32(e.get(this, BoltShaderProperty::fBoltsRadius));
    let factor = if radius < reach {
        x87_load32(x87_store32(x87_div(beyond, distance)))
    } else {
        pull
    };
    let move_x = x87_store32(x87_mul(x87_load32(reach_x), factor));
    let move_z = x87_store32(x87_mul(factor, x87_m32(reach_z)));
    let placed = e
        .get(this, BoltShaderProperty::pSegmentData)
        .wrapping_add(offset);
    let x = x87_store32(x87_add(x87_load32(e.mem.u32(placed)), x87_m32(move_x)));
    e.mem.set_u32(placed, x);
    let placed = e
        .get(this, BoltShaderProperty::pSegmentData)
        .wrapping_add(offset)
        .wrapping_add(8);
    let z = x87_store32(x87_add(x87_load32(e.mem.u32(placed)), x87_m32(move_z)));
    e.mem.set_u32(placed, z);
}

// Typed from 00bc2360
pub fn reset(e: &mut Engine, this: Ptr<BoltShaderProperty>) {
    let available = i32::from_ne_bytes(
        typed_call!(
            FAMILY,
            0x00bc_0b40,
            crate::shader::bolt_effect::segment_count(e)
        )
        .to_ne_bytes(),
    );
    let zero = x87_store32(0.0);
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    e.set(this, BoltShaderProperty::fTimer, zero);
    let wanted = e
        .get(this, BoltShaderProperty::iNumBolts)
        .wrapping_mul(per_bolt);
    e.set(this, BoltShaderProperty::bWrapped, 0);
    if available < wanted {
        let excess = wanted.wrapping_sub(available);
        let share = x87_store32(x87_div(f64::from(excess), f64::from(per_bolt)));
        let rounded = typed_call!(crate::crt::FAMILY, 0x00ec_9e10, crate::crt::arith::ceil(e, x87_load32(share)); registers x87_load32(share)).st0;
        let rounded = x87_load32(x87_store32(x87_load32(x87_store32(rounded))));
        let drop = float_to_int(e, rounded);
        let bolts = e
            .get(this, BoltShaderProperty::iNumBolts)
            .wrapping_sub(drop);
        e.set(this, BoltShaderProperty::iNumBolts, bolts);
    }
    let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
    let look_back = if per_bolt > 4 { 4 } else { per_bolt };
    e.set(this, BoltShaderProperty::iLookBack, look_back);
    let bolts = e.get(this, BoltShaderProperty::iNumBolts);
    e.set(
        this,
        BoltShaderProperty::iTotalSegmentCount,
        bolts.wrapping_mul(per_bolt),
    );
    let half = f64::from_bits(e.global::<u64>(HALF));
    let mut index = 0i32;
    while index < e.get(this, BoltShaderProperty::iNumBolts) {
        let offset = (u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(0x10);
        if e.get(this, BoltShaderProperty::bStartFromPoint) != 0 {
            for word in [0u32, 4, 8] {
                let buffer = e.get(this, BoltShaderProperty::pSegmentData);
                e.mem.set_u32(buffer.wrapping_add(offset + word), zero);
            }
        } else {
            for word in [0u32, 4, 8] {
                let random = random_fraction(e);
                let radius = e.get(this, BoltShaderProperty::fBoltsRadius);
                let spread = x87_mul(x87_load32(radius), x87_m32(random));
                let radius = e.get(this, BoltShaderProperty::fBoltsRadius);
                let value = x87_quiet_bits(x87_store32(x87_sub(
                    spread,
                    x87_mul(x87_load32(radius), half),
                )));
                let buffer = e.get(this, BoltShaderProperty::pSegmentData);
                e.mem.set_u32(buffer.wrapping_add(offset + word), value);
            }
        }
        index = index.wrapping_add(1);
    }
    e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
    e.set(this, BoltShaderProperty::iBoltStartSegment, 0);
}

// Typed from 00bc2510
pub fn delete(e: &mut Engine, this: Ptr<BoltShaderProperty>, flags: u8) -> Ptr<BoltShaderProperty> {
    typed_call!(FAMILY, 0x00bc_1fa0, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(
                e,
                crate::word_as(this),
                crate::word_as(BOLT_SHADER_PROPERTY_SIZE)
            )
        );
    }
    this
}

// Typed from 00bc2540
#[allow(clippy::too_many_arguments)]
pub fn passes(
    e: &mut Engine,
    this: Ptr<BoltShaderProperty>,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );

    let list = e.mem.u32(this.addr() + 0x3c);
    if e.mem.u32(list.wrapping_add(0x10)) != 0 {
        return list;
    }
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(geometry),
            0x242,
            1,
            0,
            0,
            0,
            0,
            0
        )
    );
    let list = e.mem.u32(this.addr() + 0x3c);
    let count = e.mem.u32(list.wrapping_add(0x10));
    let buffer = e.mem.u32(list.wrapping_add(4));
    let last = e
        .mem
        .u32(buffer.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
    e.mem.set_u8(last.wrapping_add(6), 1);
    e.mem.u32(this.addr() + 0x3c)
}

// Typed from 00bc2590
pub fn grow(e: &mut Engine, this: Ptr<BoltShaderProperty>, count: i32) {
    if count <= 0 {
        return;
    }
    let mut left = count;
    loop {
        let end = e
            .get(this, BoltShaderProperty::iBoltEndSegment)
            .wrapping_add(1);
        e.set(this, BoltShaderProperty::iBoltEndSegment, end);
        let per_bolt = e.get(this, BoltShaderProperty::iSegmentsPerBolt);
        if end >= per_bolt {
            e.set(this, BoltShaderProperty::iBoltEndSegment, 0);
        }
        let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
        let start = e.get(this, BoltShaderProperty::iBoltStartSegment);
        if end == start {
            let start = start.wrapping_add(1);
            e.set(this, BoltShaderProperty::iBoltStartSegment, start);
            if start >= per_bolt {
                e.set(
                    this,
                    BoltShaderProperty::iBoltStartSegment,
                    start.wrapping_sub(per_bolt),
                );
            }
        }
        let wrapped = e.get(this, BoltShaderProperty::iBoltStartSegment) > end;
        e.set(this, BoltShaderProperty::bWrapped, u8::from(wrapped));
        let mut bolt = 0i32;
        while bolt < e.get(this, BoltShaderProperty::iNumBolts) {
            let wrapped = e.get(this, BoltShaderProperty::bWrapped) != 0;
            let previous = if end != 0 {
                end.wrapping_sub(1)
            } else if wrapped {
                e.get(this, BoltShaderProperty::iSegmentsPerBolt)
                    .wrapping_sub(1)
            } else {
                0
            };
            let look_back = e.get(this, BoltShaderProperty::iLookBack);
            let back = if end >= look_back {
                end.wrapping_sub(look_back)
            } else if wrapped {
                e.get(this, BoltShaderProperty::iSegmentsPerBolt)
                    .wrapping_sub(look_back)
                    .wrapping_add(end)
            } else {
                0
            };
            typed_call!(
                FAMILY,
                0x00bc_20a0,
                place_segment(e, this, bolt, end, previous, back)
            );
            bolt = bolt.wrapping_add(1);
        }
        left = left.wrapping_sub(1);
        if left == 0 {
            break;
        }
    }
}

// Typed from 00bc2660
pub fn grow_by_distance(e: &mut Engine, this: Ptr<BoltShaderProperty>, step: f32, distance: f32) {
    let timer = x87_store32(x87_add(
        x87_load32(step.to_bits()),
        x87_m32(e.get(this, BoltShaderProperty::fTimer)),
    ));
    e.set(this, BoltShaderProperty::fTimer, timer);
    let ahead = x87_store32(x87_sub(
        x87_load32(distance.to_bits()),
        x87_m32(e.get(this, BoltShaderProperty::fDistanceLong)),
    ));
    let share = x87_store32(x87_div(
        x87_load32(ahead),
        x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
    ));
    let rounded = typed_call!(crate::crt::FAMILY, 0x00ec_9e10, crate::crt::arith::ceil(e, x87_load32(share)); registers x87_load32(share)).st0;
    let rounded = x87_load32(x87_store32(x87_load32(x87_store32(rounded))));
    let long = x87_store32(x87_add(
        x87_mul(
            rounded,
            x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
        ),
        x87_m32(e.get(this, BoltShaderProperty::fDistanceLong)),
    ));
    e.set(this, BoltShaderProperty::fDistanceLong, long);
    let added = float_to_int(e, rounded);
    typed_call!(FAMILY, 0x00bc_2590, grow(e, this, added));
    let long = x87_quiet_bits(e.get(this, BoltShaderProperty::fDistanceLong));
    let ring = x87_store32(x87_mul(
        f64::from(e.get(this, BoltShaderProperty::iSegmentsPerBolt)),
        x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
    ));
    let long_value = x87_load32(long);
    let ring_value = x87_load32(ring);

    let smaller = x87_store32(if ring_value > long_value {
        long_value
    } else {
        ring_value
    });
    let short = x87_store32(x87_sub(
        x87_load32(e.get(this, BoltShaderProperty::fDistanceLong)),
        x87_m32(smaller),
    ));
    let short_value = x87_load32(short);
    let zero = f64::from_bits(e.global::<u64>(ZERO));
    let short_value = if short_value < zero { 0.0 } else { short_value };
    let total = e
        .get(this, BoltShaderProperty::iTotalAddedSegments)
        .wrapping_add(added);
    e.set(this, BoltShaderProperty::iTotalAddedSegments, total);
    let short = x87_quiet_bits(x87_store32(short_value));
    e.set(this, BoltShaderProperty::fDistanceShort, short);
}

// Typed from 00bc2740
pub fn update(
    e: &mut Engine,
    this: Ptr<BoltShaderProperty>,
    step: f32,
    distance: f32,
    speed: f32,
    _unused_4: u32,
) {
    let step_value = x87_load32(step.to_bits());
    let limit = f64::from_bits(e.global::<u64>(STEP_LIMIT));

    let step = if step_value > limit {
        x87_store32(x87_load32(e.global::<u32>(STEP_LIMIT_F32)))
    } else {
        x87_store32(step_value)
    };
    let moved = x87_store32(x87_mul(x87_load32(step), x87_m32(speed.to_bits())));
    let moved = x87_quiet_bits(x87_store32(x87_load32(moved)));
    typed_call!(
        FAMILY,
        0x00bc_1ba0,
        shift_segments(e, this, f32::from_bits(moved))
    );
    let length = x87_load32(x87_store32(x87_load32(
        e.get(this, BoltShaderProperty::fSegmentLength),
    )));
    let distance_value = x87_load32(distance.to_bits());

    let wanted = if distance_value < length {
        x87_load32(x87_store32(length))
    } else {
        distance_value
    };
    let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
    let start = e.get(this, BoltShaderProperty::iBoltStartSegment);
    let long = x87_quiet_bits(e.mem.u32(segment(e, this, end).wrapping_add(4)));
    e.set(this, BoltShaderProperty::fDistanceLong, long);
    let short = x87_load32(x87_store32(x87_load32(
        e.mem.u32(segment(e, this, start).wrapping_add(4)),
    )));
    e.set(this, BoltShaderProperty::fDistanceShort, x87_store32(short));
    let negative_length = -x87_load32(e.get(this, BoltShaderProperty::fSegmentLength));

    let unordered = negative_length.is_nan() || short.is_nan();
    if !(unordered || negative_length < short) {
        let segments = x87_store32(x87_div(
            -short,
            x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
        ));
        let drop = float_to_int(e, x87_load32(segments));
        typed_call!(FAMILY, 0x00bc_1c70, drop_front(e, this, drop));
        let start = e.get(this, BoltShaderProperty::iBoltStartSegment);
        let short = x87_quiet_bits(e.mem.u32(segment(e, this, start).wrapping_add(4)));
        e.set(this, BoltShaderProperty::fDistanceShort, short);
    }
    let long = x87_load32(e.get(this, BoltShaderProperty::fDistanceLong));

    if long < wanted {
        let segments = x87_store32(x87_div(
            x87_sub(
                wanted,
                x87_m32(e.get(this, BoltShaderProperty::fDistanceLong)),
            ),
            x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
        ));
        let count = float_to_int(e, x87_load32(segments));
        typed_call!(FAMILY, 0x00bc_2590, grow(e, this, count));
        let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
        let long = x87_quiet_bits(e.mem.u32(segment(e, this, end).wrapping_add(4)));
        e.set(this, BoltShaderProperty::fDistanceLong, long);
        return;
    }
    let reach = x87_add(
        wanted,
        x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
    );
    let long = x87_load32(e.get(this, BoltShaderProperty::fDistanceLong));

    if long.is_nan() || reach.is_nan() || long < reach {
        return;
    }
    let segments = x87_store32(x87_div(
        x87_sub(
            x87_m32(e.get(this, BoltShaderProperty::fDistanceLong)),
            reach,
        ),
        x87_m32(e.get(this, BoltShaderProperty::fSegmentLength)),
    ));
    let cut = float_to_int(e, x87_load32(segments));
    typed_call!(FAMILY, 0x00bc_1c10, cut_back(e, this, cut));
    let end = e.get(this, BoltShaderProperty::iBoltEndSegment);
    let long = x87_quiet_bits(e.mem.u32(segment(e, this, end).wrapping_add(4)));
    e.set(this, BoltShaderProperty::fDistanceLong, long);
}

// Typed from 00bc28b0
pub fn dispatch(
    e: &mut Engine,
    this: Ptr<BoltShaderProperty>,
    first: f32,
    second: f32,
    third: f32,
    flag: u32,
) {
    let first = f32::from_bits(x87_quiet_bits(first.to_bits()));
    if super::low8(flag) == 0 {
        let second = f32::from_bits(x87_quiet_bits(second.to_bits()));
        typed_call!(
            FAMILY,
            0x00bc_2660,
            grow_by_distance(e, this, first, second)
        );
    } else {
        let third = f32::from_bits(x87_quiet_bits(third.to_bits()));
        typed_call!(FAMILY, 0x00bc_1cc0, timed_drop(e, this, first, third));
    }
}

// Typed from 00bc28f0
pub fn viewer_strings(e: &mut Engine, this: Ptr<BoltShaderProperty>, strings: u32) {
    typed_call!(
        FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(BOLT_SHADER_PROPERTY_RTTI);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name))
    )
    .addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        let index = u32::from(e.mem.u16(strings + 0xa));
        if index >= u32::from(e.mem.u16(strings + 8)) {
            let grow = u32::from(e.mem.u16(strings + 0xe));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_ad30,
                crate::ai::run_0096ad00::fn_0096ad30(
                    e,
                    crate::word_as(strings),
                    crate::word_as(grow.wrapping_add(index))
                )
            );
        }
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(index),
                crate::word_as(slot)
            )
        );
    });
}
