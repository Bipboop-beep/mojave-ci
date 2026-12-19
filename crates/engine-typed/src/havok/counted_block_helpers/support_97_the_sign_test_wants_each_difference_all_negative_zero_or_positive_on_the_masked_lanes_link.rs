use engine_core::prelude::*;
type Vec4 = [f32; 4];

fn cmpeqps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] == source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}

fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}

fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}

fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}

// Typed from 00d98630
pub fn the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes(
    e: &mut Engine,
    out: u32,
    b: u32,
    a: u32,
    mask: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    let zero: Vec4 = [0.0; 4];
    let mut all = true;
    for index in 0..3u32 {
        let b_vector = load_vec(e, b.wrapping_add(16 * index));
        let a_vector = load_vec(e, a.wrapping_add(16 * index));
        let difference = subps(a_vector, b_vector);
        let negative = movmskps(cmpltps(difference, zero)) & mask == mask;
        let same = negative
            || movmskps(cmpeqps(difference, zero)) & mask == mask
            || movmskps(cmpltps(zero, difference)) & mask == mask;
        all = all && same;
    }
    e.mem.set_u8(out, u8::from(all));
    out
}

// Typed from 00d99fc0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_wrapper_scans_with_the_bounds_of_its_object(
    e: &mut Engine,
    p: u32,
    a1: u32,
    a2: u32,
    f3: f32,
    f4: f32,
    f5: f32,
    a6: u32,
) {
    let object = e.mem.u32(p);
    let copy_words: Vec<u32> = (0..4u32).map(|i| e.mem.u32(p + 0x30 + 4 * i)).collect();
    let far = load_vec(e, p + 0x40);
    let near = load_vec(e, p + 0x30);
    let held = e.mem.u32(p + 0x1c);
    let direction = subps(far, near);
    e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        for (i, word) in copy_words.iter().enumerate() {
            e.mem.set_u32(
                frame + 4 * u32::try_from(i).expect("index fits in a game word"),
                *word,
            );
        }
        store_vec(e, frame + 0x10, direction);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_86c0, crate::havok::counted_block_helpers::support_97_the_loop_walk_finds_what_the_recursive_walk_finds_numeric::the_loop_walk_finds_what_the_recursive_walk_finds(e,crate::word_as(object),crate::word_as(object),crate::word_as(held),crate::word_as(frame + 0x10),crate::word_as(frame),crate::word_as(a1),crate::word_as(a2),crate::word_as(f32::from_bits(x87_quiet_bits(f3.to_bits()))),crate::word_as(f32::from_bits(x87_quiet_bits(f4.to_bits()))),crate::word_as(f32::from_bits(x87_quiet_bits(f5.to_bits()))),crate::word_as(a6)));
    });
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}

fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
