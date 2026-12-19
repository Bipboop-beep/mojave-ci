use engine_core::prelude::*;
type Vec4 = [f32; 4];

use crate::havok::contacts::shufps;

// Typed from 00de4e20
pub fn hk_display_plane_create_plane_points(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let a = load_vec(e, me + 0x60);
    let b = load_vec(e, me + 0x70);
    let c = load_vec(e, me + 0x80);
    let d = load_vec(e, me + 0x90);
    use engine_core::sse::{addps, mulps, subps};
    // `MULPS`/`SUBPS`/`ADDPS` with the SSE NaN rules, the destination first.
    let cross = subps(
        mulps(shufps(c, c, 0xd2), shufps(a, a, 0xc9)),
        mulps(shufps(c, c, 0xc9), shufps(a, a, 0xd2)),
    );
    let across = mulps(d, cross);
    let along = mulps(d, c);
    let corners: [Vec4; 4] = [
        addps(addps(b, across), along),
        subps(addps(b, across), along),
        addps(subps(b, across), along),
        subps(subps(b, across), along),
    ];
    for (index, corner) in corners.into_iter().enumerate() {
        store_vec(
            e,
            out.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word"),
            corner,
        );
    }
    out
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
