//! `NiBoxBV::BoxTriFindIntersect` (`00ea3d60`), separated from [`super::box_bv`] because the 13
//! separating axes and 14 contact-configuration cases are self-contained.

use super::bv_common::{
    abs_stored, copy_words, load_r as ld, spill_r as spill, store_r as fst, use_x87,
};
use crate::native::{Main24, Real};
use crate::{dispatch, forms, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `1.0 / 3.0` (`float` in the image) for the initial-overlap triangle centroid.
const THIRD_FLOAT: u32 = 0x011c_1340;
/// `0.5` (`float` in the image) for the initial-overlap midpoint.
const HALF_FLOAT: u32 = 0x0101_6248;

/// Box layout offsets inside `NiBoxBV` (`m_kBox` at `+0x04`).
const BOX_CENTER: u32 = 0x04;
const BOX_AXES: u32 = 0x10;
const BOX_EXTENTS: u32 = 0x34;

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00ea_3d60,
            box_tri_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr) -> bool
        ),
    ]
}

fn dot_yxz<R: Real>(a: [R; 3], b: [R; 3]) -> R {
    spill(a[1].mul(b[1]).add(a[0].mul(b[0])).add(a[2].mul(b[2])))
}

fn cross_r<R: Real>(a: [R; 3], b: [R; 3]) -> [R; 3] {
    [
        spill(a[1].mul(b[2]).sub(a[2].mul(b[1]))),
        spill(a[2].mul(b[0]).sub(a[0].mul(b[2]))),
        spill(a[0].mul(b[1]).sub(a[1].mul(b[0]))),
    ]
}

fn store_vec<R: Real>(e: &mut Engine, at: u32, v: [R; 3]) {
    for (k, c) in (0u32..).zip(v.iter()) {
        fst(e, at + 4 * k, *c);
    }
}

fn signed_extent<R: Real>(proj: R, side: i32, extent: R, negate_positive: bool) -> R {
    let zero = R::ZERO;
    let sign = if proj > zero {
        if negate_positive {
            -side
        } else {
            side
        }
    } else if proj < zero {
        if negate_positive {
            side
        } else {
            -side
        }
    } else {
        return zero;
    };
    spill(R::load((sign as f32).to_bits()).mul(extent))
}

struct ContactState {
    axis: u32,
    side: i32,
    subcase: u32,
}

/// Edge-edge separating-axis check (`A_i x E_j`): mirrors the exact x87 comparisons and NaN
/// tie-breaking of `00ea45b3..00ea5d55`. Returns `true` when separated (no collision).
#[allow(clippy::too_many_arguments, clippy::neg_cmp_op_on_partial_ord)]
fn test_edge_axis<R: Real>(
    e: &mut Engine,
    out_time: u32,
    axis_id: u32,
    d: R,
    w: R,
    r: R,
    k: R,
    time: R,
    state: &mut ContactState,
) -> bool {
    let zero = R::ZERO;
    if r < d {
        if k >= zero {
            if w.mul(time).add(d) > r {
                return true;
            }
            let cand = spill(r.sub(d).div(w));
            if ld::<R>(e, out_time) < cand {
                fst(e, out_time, cand);
                state.axis = axis_id;
                state.side = 1;
                state.subcase = 0;
            }
        } else {
            let lowest = spill(d.add(k));
            if !(lowest > r) {
                return false;
            }
            if w.mul(time).add(lowest) > r {
                return true;
            }
            let cand = spill(r.sub(lowest).div(w));
            if ld::<R>(e, out_time) < cand {
                fst(e, out_time, cand);
                state.axis = axis_id;
                state.side = 1;
                state.subcase = 1;
            }
        }
        return false;
    }

    let neg_r = spill(r.neg());
    if !(neg_r > d) {
        return false;
    }
    if k <= zero {
        if w.mul(time).add(d) < neg_r {
            return true;
        }
        let cand = spill(d.add(r).div(w).neg());
        if ld::<R>(e, out_time) < cand {
            fst(e, out_time, cand);
            state.axis = axis_id;
            state.side = -1;
            state.subcase = 0;
        }
    } else {
        let highest = spill(d.add(k));
        if !(highest < neg_r) {
            return false;
        }
        if w.mul(time).add(highest) < neg_r {
            return true;
        }
        let cand = spill(highest.add(r).div(w).neg());
        if ld::<R>(e, out_time) < cand {
            fst(e, out_time, cand);
            state.axis = axis_id;
            state.side = -1;
            state.subcase = 1;
        }
    }
    false
}

fn assemble_box_point<R: Real>(
    e: &mut Engine,
    t_contact: R,
    center: u32,
    box_vel: u32,
    axes: u32,
    k: [R; 3],
    out_point: u32,
) {
    for c in 0..3u32 {
        let base = t_contact
            .mul(ld::<R>(e, box_vel + 4 * c))
            .add(ld::<R>(e, center + 4 * c));
        let p = base
            .add(k[0].mul(ld::<R>(e, axes + 4 * c)))
            .add(k[1].mul(ld::<R>(e, axes + 0xc + 4 * c)))
            .add(k[2].mul(ld::<R>(e, axes + 0x18 + 4 * c)));
        fst(e, out_point + 4 * c, p);
    }
}

#[allow(clippy::too_many_arguments)]
fn box_tri_find_in<R: Real>(
    e: &mut Engine,
    time: f32,
    bx: Ptr,
    box_vel: Ptr,
    v0: Ptr,
    v1: Ptr,
    v2: Ptr,
    tri_vel: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: u32,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    let (b, bv, tv) = (bx.addr(), box_vel.addr(), tri_vel.addr());
    let (v0a, v1a, v2a) = (v0.addr(), v1.addr(), v2.addr());
    let (ot, op) = (out_time.addr(), out_point.addr());
    let center = b + BOX_CENTER;
    let axes_addr = b + BOX_AXES;
    let ext_addr = b + BOX_EXTENTS;

    let zero = R::ZERO;
    let t_max = R::load(time.to_bits());

    let w_vec = [0u32, 4, 8].map(|k| spill(ld::<R>(e, tv + k).sub(ld::<R>(e, bv + k))));
    let e0_vec = [0u32, 4, 8].map(|k| spill(ld::<R>(e, v1a + k).sub(ld::<R>(e, v0a + k))));
    let e1_vec = [0u32, 4, 8].map(|k| spill(ld::<R>(e, v2a + k).sub(ld::<R>(e, v0a + k))));
    let n_vec = cross_r(e0_vec, e1_vec);
    let d_vec = [0u32, 4, 8].map(|k| spill(ld::<R>(e, v0a + k).sub(ld::<R>(e, center + k))));

    fst(e, ot, zero);

    let axes = [0u32, 1, 2].map(|i| {
        let a = axes_addr + 0xc * i;
        [ld::<R>(e, a), ld::<R>(e, a + 4), ld::<R>(e, a + 8)]
    });
    let ext = [0u32, 1, 2].map(|i| ld::<R>(e, ext_addr + 4 * i));

    let na = [0usize, 1, 2].map(|i| dot_yxz(axes[i], n_vec));
    let mut state = ContactState {
        axis: 0,
        side: 0,
        subcase: 0,
    };

    // Axis 1: triangle normal N.
    {
        let r = spill(
            abs_stored(na[0])
                .mul(ext[0])
                .add(abs_stored(na[1]).mul(ext[1]))
                .add(abs_stored(na[2]).mul(ext[2])),
        );
        let d = dot_yxz(d_vec, n_vec);
        if r < d {
            let w = dot_yxz(w_vec, n_vec);
            if w.mul(t_max).add(d) > r {
                return false;
            }
            let cand = spill(r.sub(d).div(w));
            if cand > zero {
                fst(e, ot, cand);
                state.axis = 1;
                state.side = 1;
            }
        } else {
            let neg_r = spill(r.neg());
            if neg_r > d {
                let w = dot_yxz(w_vec, n_vec);
                if w.mul(t_max).add(d) < neg_r {
                    return false;
                }
                let cand = spill(d.add(r).div(w).neg());
                if cand > zero {
                    fst(e, ot, cand);
                    state.axis = 1;
                    state.side = -1;
                }
            }
        }
    }

    // Axes 2..=4: box axes A_0, A_1, A_2.
    let mut e0_proj = [zero; 3];
    let mut e1_proj = [zero; 3];
    for i in 0..3u32 {
        let iu = i as usize;
        let a = axes[iu];
        let p = dot_yxz(d_vec, a);
        let q0 = dot_yxz(e0_vec, a);
        let q1 = dot_yxz(e1_vec, a);
        e0_proj[iu] = q0;
        e1_proj[iu] = q1;
        let w = dot_yxz(w_vec, a);
        let axis_id = 2 + i;
        if ext[iu] < p {
            if zero < q0 && q1 >= zero {
                if ext[iu] < w.mul(t_max).add(p) {
                    return false;
                }
                let cand = spill(ext[iu].sub(p).div(w));
                if ld::<R>(e, ot) < cand {
                    fst(e, ot, cand);
                    state.axis = axis_id;
                    state.side = 1;
                    state.subcase = 0;
                }
            } else {
                let (lowest, subcase) = if zero < q0 || q1 <= q0 {
                    (spill(p.add(q1)), 2u32)
                } else {
                    (spill(p.add(q0)), 1u32)
                };
                if ext[iu] < lowest {
                    if ext[iu] < w.mul(t_max).add(lowest) {
                        return false;
                    }
                    let cand = spill(ext[iu].sub(lowest).div(w));
                    if ld::<R>(e, ot) < cand {
                        fst(e, ot, cand);
                        state.axis = axis_id;
                        state.side = 1;
                        state.subcase = subcase;
                    }
                }
            }
        } else {
            let neg_ext = spill(ext[iu].neg());
            if neg_ext > p {
                if q0 <= zero && q1 <= zero {
                    if w.mul(t_max).add(p) < neg_ext {
                        return false;
                    }
                    let cand = spill(p.add(ext[iu]).div(w).neg());
                    if ld::<R>(e, ot) < cand {
                        fst(e, ot, cand);
                        state.axis = axis_id;
                        state.side = -1;
                        state.subcase = 0;
                    }
                } else {
                    let (highest, subcase) = if q0 <= zero || q1 >= q0 {
                        (spill(p.add(q1)), 2u32)
                    } else {
                        (spill(p.add(q0)), 1u32)
                    };
                    if highest < neg_ext {
                        if w.mul(t_max).add(highest) < neg_ext {
                            return false;
                        }
                        let cand = spill(highest.add(ext[iu]).div(w).neg());
                        if ld::<R>(e, ot) < cand {
                            fst(e, ot, cand);
                            state.axis = axis_id;
                            state.side = -1;
                            state.subcase = subcase;
                        }
                    }
                }
            }
        }
    }

    // Axes 5..=13: edge-edge products A_i x E_j (j = 0: E0, j = 1: E1, j = 2: E1 - E0).
    let mut e2_proj = [zero; 3];
    let mut l_e0 = [[zero; 3]; 3];
    let mut l_e1 = [[zero; 3]; 3];
    for i_u32 in 0..3u32 {
        let i = i_u32 as usize;
        let (p_idx, q_idx) = match i {
            0 => (1usize, 2usize),
            1 => (0, 2),
            _ => (0, 1),
        };
        let axis_base = 5 + 3 * i_u32;

        // j = 0: A_i x E0
        let l0 = cross_r(axes[i], e0_vec);
        l_e0[i] = l0;
        let d0 = dot_yxz(l0, d_vec);
        let w0 = dot_yxz(l0, w_vec);
        let r0 = spill(
            ext[p_idx]
                .mul(abs_stored(e0_proj[q_idx]))
                .add(abs_stored(e0_proj[p_idx]).mul(ext[q_idx])),
        );
        if test_edge_axis(e, ot, axis_base, d0, w0, r0, na[i], t_max, &mut state) {
            return false;
        }

        // j = 1: A_i x E1
        let l1 = cross_r(axes[i], e1_vec);
        l_e1[i] = l1;
        let d1 = dot_yxz(l1, d_vec);
        let w1 = dot_yxz(l1, w_vec);
        let r1 = spill(
            ext[p_idx]
                .mul(abs_stored(e1_proj[q_idx]))
                .add(abs_stored(e1_proj[p_idx]).mul(ext[q_idx])),
        );
        let neg_na = spill(na[i].neg());
        if test_edge_axis(e, ot, axis_base + 1, d1, w1, r1, neg_na, t_max, &mut state) {
            return false;
        }

        // j = 2: A_i x (E1 - E0)
        if i == 0 {
            e2_proj[1] = spill(e1_proj[1].sub(e0_proj[1]));
            e2_proj[2] = spill(e1_proj[2].sub(e0_proj[2]));
        } else if i == 1 {
            e2_proj[0] = spill(e1_proj[0].sub(e0_proj[0]));
        }
        let d2 = spill(d1.sub(d0));
        let w2 = spill(w1.sub(w0));
        let r2 = spill(
            abs_stored(e2_proj[p_idx])
                .mul(ext[q_idx])
                .add(ext[p_idx].mul(abs_stored(e2_proj[q_idx]))),
        );
        if test_edge_axis(e, ot, axis_base + 2, d2, w2, r2, neg_na, t_max, &mut state) {
            return false;
        }
    }

    // Contact point calculation (14-entry jump table at 00ea7454).
    // Stack layout: 18 `NiPoint3` temporaries (18 * 12 = 0xd8 bytes).
    e.with_stack(0xd8, |e, frame| {
        let base = frame.addr();
        let slot = |idx: u32| base + 0xc * idx;
        let (s_w, s_d, s_n, s_e0, s_e1, s_e2) =
            (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
        let (s_tmp0, s_tmp1, s_tmp2, s_tmp3, s_tmp4) =
            (slot(6), slot(7), slot(8), slot(9), slot(14));
        let s_l = [slot(10), slot(11), slot(12)];

        store_vec(e, s_w, w_vec);
        store_vec(e, s_d, d_vec);
        store_vec(e, s_n, n_vec);
        store_vec(e, s_e0, e0_vec);
        store_vec(e, s_e1, e1_vec);

        match state.axis {
            0 => {
                // Initially overlapping: 0.5 * (box_center + (1/3) * (v0 + v1 + v2)).
                let sum01 = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, Ptr::new(v0a), Ptr::new(s_tmp0), Ptr::new(v1a))
                );
                let sum012 = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, sum01, Ptr::new(s_tmp1), Ptr::new(v2a))
                );
                let third = e.mem.f32(THIRD_FLOAT);
                let centroid = typed_call!(
                    pathing::FAMILY,
                    0x004a_3760,
                    pathing::point::scaled(e, Ptr::new(s_tmp2), third, sum012)
                );
                let both = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, centroid, Ptr::new(s_tmp3), Ptr::new(center))
                );
                let half = e.mem.f32(HALF_FLOAT);
                let mid = typed_call!(
                    pathing::FAMILY,
                    0x004a_3760,
                    pathing::point::scaled(e, Ptr::new(s_tmp4), half, both)
                );
                copy_words(e, op, mid.addr(), 3);
            }
            1 => {
                let k = [0usize, 1, 2].map(|i| signed_extent(na[i], state.side, ext[i], false));
                let t_contact = ld::<R>(e, ot);
                assemble_box_point(e, t_contact, center, bv, axes_addr, k, op);
            }
            2..=4 => {
                let t_contact = e.mem.f32(ot);
                match state.subcase {
                    0 => {
                        let disp = typed_call!(
                            pathing::FAMILY,
                            0x004a_3760,
                            pathing::point::scaled(e, Ptr::new(s_tmp0), t_contact, Ptr::new(tv))
                        );
                        let moved = typed_call!(
                            pathing::FAMILY,
                            0x0043_9e90,
                            pathing::point::add(e, Ptr::new(v0a), Ptr::new(s_tmp1), disp)
                        );
                        copy_words(e, op, moved.addr(), 3);
                    }
                    1 => {
                        let disp = typed_call!(
                            pathing::FAMILY,
                            0x004a_3760,
                            pathing::point::scaled(e, Ptr::new(s_tmp0), t_contact, Ptr::new(tv))
                        );
                        let moved = typed_call!(
                            pathing::FAMILY,
                            0x0043_9e90,
                            pathing::point::add(e, Ptr::new(v0a), Ptr::new(s_tmp1), disp)
                        );
                        let ma = moved.addr();
                        for c in 0..3u32 {
                            fst(
                                e,
                                op + 4 * c,
                                ld::<R>(e, ma + 4 * c).add(e0_vec[c as usize]),
                            );
                        }
                    }
                    _ => {
                        let disp = typed_call!(
                            pathing::FAMILY,
                            0x004a_3760,
                            pathing::point::scaled(e, Ptr::new(s_tmp0), t_contact, Ptr::new(tv))
                        );
                        let moved = typed_call!(
                            pathing::FAMILY,
                            0x0043_9e90,
                            pathing::point::add(e, Ptr::new(v0a), Ptr::new(s_tmp1), disp)
                        );
                        let sum = typed_call!(
                            pathing::FAMILY,
                            0x0043_9e90,
                            pathing::point::add(e, moved, Ptr::new(s_tmp2), Ptr::new(s_e1))
                        );
                        copy_words(e, op, sum.addr(), 3);
                    }
                }
            }
            5..=13 => {
                let idx = (state.axis - 5) as usize;
                let i = idx / 3;
                let j = idx % 3;
                let (p_idx, q_idx) = match i {
                    0 => (1usize, 2usize),
                    1 => (0, 2),
                    _ => (0, 1),
                };

                let (edge_ptr, edge_proj) = match j {
                    0 => {
                        for m in 0..3 {
                            store_vec(e, s_l[m], l_e0[m]);
                        }
                        (s_e0, &e0_proj)
                    }
                    1 => {
                        for m in 0..3 {
                            store_vec(e, s_l[m], l_e1[m]);
                        }
                        (s_e1, &e1_proj)
                    }
                    _ => {
                        let e2_vec = [0usize, 1, 2].map(|c| spill(e1_vec[c].sub(e0_vec[c])));
                        store_vec(e, s_e2, e2_vec);
                        let cross_tmps = [s_tmp0, s_tmp1, s_tmp2];
                        for m in 0..3u32 {
                            let cross_out = typed_call!(
                                forms::FAMILY,
                                0x004b_3800,
                                forms::impact_records::compute_cross_product(
                                    e,
                                    Ptr::new(axes_addr + 0xc * m),
                                    Ptr::new(cross_tmps[m as usize]),
                                    Ptr::new(s_e2),
                                )
                            );
                            copy_words(e, s_l[m as usize], cross_out.addr(), 3);
                        }
                        (s_e2, &e2_proj)
                    }
                };

                let mut k = [zero; 3];
                match i {
                    0 => {
                        k[1] = signed_extent(edge_proj[2], state.side, ext[1], true);
                        k[2] = signed_extent(edge_proj[1], state.side, ext[2], false);
                    }
                    1 => {
                        k[0] = signed_extent(edge_proj[2], state.side, ext[0], false);
                        k[2] = signed_extent(edge_proj[0], state.side, ext[2], true);
                    }
                    _ => {
                        k[0] = signed_extent(edge_proj[1], state.side, ext[0], true);
                        k[1] = signed_extent(edge_proj[0], state.side, ext[1], false);
                    }
                }

                let t_contact_f32 = e.mem.f32(ot);
                let scaled_w = typed_call!(
                    pathing::FAMILY,
                    0x004a_3760,
                    pathing::point::scaled(e, Ptr::new(s_tmp3), t_contact_f32, Ptr::new(s_w))
                );
                typed_call!(
                    pathing::FAMILY,
                    0x0063_c8a0,
                    pathing::point::add_to(e, Ptr::new(s_d), scaled_w)
                );
                let c_out = typed_call!(
                    forms::FAMILY,
                    0x004b_3800,
                    forms::impact_records::compute_cross_product(
                        e,
                        Ptr::new(s_d),
                        Ptr::new(s_tmp4),
                        Ptr::new(edge_ptr),
                    )
                );
                copy_words(e, edge_ptr, c_out.addr(), 3);

                let li = s_l[i];
                let d_l = [0usize, 1, 2].map(|m| {
                    let v = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, li, s_l[m]));
                    R::load(v.to_bits())
                });
                let c_dot_f =
                    typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, li, edge_ptr));
                let c_dot = R::load(c_dot_f.to_bits());
                let num = spill(
                    c_dot
                        .sub(k[p_idx].mul(d_l[p_idx]))
                        .sub(k[q_idx].mul(d_l[q_idx])),
                );
                k[i] = if state.subcase == 0 {
                    spill(num.div(d_l[i]))
                } else {
                    let ln_f = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, li, s_n));
                    let ln = R::load(ln_f.to_bits());
                    let adj = if j == 0 { num.sub(ln) } else { ln.add(num) };
                    spill(adj.div(d_l[i]))
                };

                let t_contact = ld::<R>(e, ot);
                assemble_box_point(e, t_contact, center, bv, axes_addr, k, op);
            }
            _ => {}
        }

        if want_normals & 0xff != 0 {
            let neg_n = out_normal_negated.addr();
            store_vec(e, neg_n, n_vec);
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(neg_n))
            );
            let out_n = out_normal.addr();
            for c in 0..3u32 {
                fst(e, out_n + 4 * c, ld::<R>(e, neg_n + 4 * c).neg());
            }
        }
    });

    true
}

// Typed from 00ea3d60
/// `NiBoxBV::BoxTriFindIntersect`: moving box-triangle intersection finder. Tests the triangle
/// normal, the three box axes and the nine edge-edge cross products, then computes the earliest
/// contact time, contact point and (when `want_normals != 0`) unit contact normals.
#[allow(clippy::too_many_arguments)]
pub fn box_tri_find_intersect(
    e: &mut Engine,
    time: f32,
    bx: Ptr,
    box_vel: Ptr,
    v0: Ptr,
    v1: Ptr,
    v2: Ptr,
    tri_vel: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: u32,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    if use_x87() {
        box_tri_find_in::<Main24>(
            e,
            time,
            bx,
            box_vel,
            v0,
            v1,
            v2,
            tri_vel,
            out_time,
            out_point,
            want_normals,
            out_normal,
            out_normal_negated,
        )
    } else {
        box_tri_find_in::<f64>(
            e,
            time,
            bx,
            box_vel,
            v0,
            v1,
            v2,
            tri_vel,
            out_time,
            out_point,
            want_normals,
            out_normal,
            out_normal_negated,
        )
    }
}
