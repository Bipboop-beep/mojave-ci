use engine_core::prelude::*;
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

fn mulps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::mulps(dst, src)
}

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}

type Lanes = [f32; 4];

fn addps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::addps(dst, src)
}

// Typed from 00cd4c70
pub fn columns_scaled_by_lane_zero_of_a_vector(e: &mut Engine, this: Ptr, scale: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, mulps(factor, mine));
    }
}

// Typed from 00cd4d40
pub fn hk_matrix3_set_mul(e: &mut Engine, this: Ptr, scale: Ptr, b: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let theirs = load_lanes(e, b.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, mulps(factor, theirs));
    }
}

// Typed from 00cd4d90
pub fn add_mul_adds_the_scaled_columns(e: &mut Engine, this: Ptr, scale: Ptr, b: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let theirs = load_lanes(e, b.addr() + 0x10 * column);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(
            e,
            this.addr() + 0x10 * column,
            addps(mulps(factor, theirs), mine),
        );
    }
}

// Typed from 00cd5140
pub fn hk_matrix3_add(e: &mut Engine, this: Ptr, other: Ptr) {
    for column in 0..3u32 {
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        let theirs = load_lanes(e, other.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, addps(theirs, mine));
    }
}
