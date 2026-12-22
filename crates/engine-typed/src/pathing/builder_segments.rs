//! Parts of the `PathBuilder`'s detailed path: a segment end's flag test (`006cac70`), the
//! ray-cast request and the straight path built with it (`006cb3a0`, `006cb4c0`), the pulled
//! segment end (`006cb6a0`) and the edge location's copy constructor (`006cb900`). The builders
//! that use them are in [`super::pathbuilder_rest`].

use super::builder_build::{
    copy_point, location_point, node_location, request, solution, virtual_node, with_frame,
};
use super::layout::{MeshEdge, SimpleArray};
use super::pathbuilder::PathBuilder;
use super::raycast::{RayCastPath, RayCastPathRequest};
use super::FAMILY;
use crate::archives;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

/// Callees.
const EDGE_TRIANGLE: u32 = 0x4;
const HEIGHT_LOW: u32 = 0x0106_b9f0;
const POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
const EDGE_ARRAY_CONSTRUCT: u32 = 0x006c_f200;
const LOCATION_ARRAY_COPY_TO: u32 = 0x006c_f940;
const APPEND_LOCATION: u32 = 0x006c_f1b0;
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
const SETTING_RAY_CAST: u32 = 0x011d_7404;
const TASKLET_MANAGER_SLOT_0C: u32 = 0x0c;
const CURRENT_THREAD_QUERY: u32 = 0x0040_fc90;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;

/// `double`: lowest and highest height difference accepted for a ray-cast edge point.
const HEIGHT_HIGH: u32 = 0x0104_ed58;
/// `float`: the weight of the triangle centre when a point is pulled into a triangle.
const CENTER_WEIGHT: u32 = 0x0101_e2bc;
/// The `NavMeshEdgeLocation`'s triangle offset (+4).
/// The `NavMeshEdgeLocation`'s edge index offset (+8).
const EDGE_INDEX: u32 = 0x8;

/// A `float` constant as `FLD`/`FSTP` pushes it.
fn float_constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

/// `00408d60` on a bool setting, then the byte at the returned address.
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    let value = e.call(SETTING_BOOL_ADDRESS, &args![setting]).u32();
    e.mem.u8(value) != 0
}

/// Whether the tasklet manager reports the current thread.
fn on_tasklet_thread(e: &mut Engine) -> bool {
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    let thread = e.call(CURRENT_THREAD_QUERY, &args![]).u32();
    e.vcall(manager, TASKLET_MANAGER_SLOT_0C, &[thread]).bool()
}

/// Whether bit 1 (`2`) of the node's `iFlags` (Xbox PDB, +0) is set.
// Typed from 006cac70
pub fn node_has_flag_2(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this) & 2 == 2
}

// Typed from 006cb3a0
/// `RayCastPathRequest::RayCastPathRequest` (Xbox PDB): constructs `StartLocation`,
/// `GoalLocation` and `Edges`; returns `this`.
pub fn ray_cast_request_new(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, Ptr::new(this + 0x08))
    );
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, Ptr::new(this + 0x30))
    );
    e.call(EDGE_ARRAY_CONSTRUCT, &args![this + 0x58]);
    this
}

// Typed from 006cb4c0
/// `PathBuilder::BuildStraightPathUsingRayCasts` (Xbox PDB): with the ray-cast setting
/// (`011d7404`) on, ray-casts from `start` to `goal` (queued on the path manager when on the
/// tasklet thread, otherwise one run of a type-2 `RayCastPathRequest`); on result 1 the path's
/// nodes are copied to `out`. Returns 1 on success, 2 otherwise (also with the setting off).
pub fn build_straight_path_using_ray_casts(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    out: u32,
) -> i32 {
    with_frame(e, 0x138, |e, f| {
        if !setting_bool(e, SETTING_RAY_CAST) {
            return 2;
        }
        if on_tasklet_thread(e) {
            let manager = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
            let req = request(e, this);
            return typed_call!(
                FAMILY,
                0x006e_bc20,
                super::ray_query::get_ray_path(
                    e,
                    Ptr::new(manager),
                    req,
                    Ptr::new(start),
                    Ptr::new(goal),
                    out
                )
            );
        }
        let ray_request = f.at(-0x74);
        typed_call!(FAMILY, 0x006c_b3a0, ray_cast_request_new(e, ray_request));
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(ray_request + 0x08), Ptr::new(start))
        );
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(ray_request + 0x30), Ptr::new(goal))
        );
        let ray_request_ptr = Ptr::<RayCastPathRequest>::new(ray_request);
        e.set(ray_request_ptr, RayCastPathRequest::e_type, 2);
        let req = request(e, this);
        e.set(
            ray_request_ptr,
            RayCastPathRequest::initial_request,
            Ptr::new(req),
        );
        let path = f.at(-0x124);
        let _: u32 = typed_call!(
            FAMILY,
            0x006c_b480,
            super::builder_accessors::ray_cast_path_new(e, path)
        );
        let search = f.at(-0x10c);
        typed_call!(
            FAMILY,
            0x006e_61a0,
            super::raycast::construct(e, Ptr::new(search))
        );
        let result = typed_call!(
            FAMILY,
            0x006e_6320,
            super::raycast::build_path(
                e,
                Ptr::new(search),
                Ptr::new(ray_request),
                Ptr::<RayCastPath>::new(path)
            )
        ) as i32;
        let built = if result == 1 {
            e.call(LOCATION_ARRAY_COPY_TO, &args![path + 8, out]);
            1
        } else {
            2
        };
        typed_call!(
            FAMILY,
            0x006e_62b0,
            super::raycast::destruct(e, Ptr::new(search))
        );
        typed_call!(
            FAMILY,
            0x006c_b4a0,
            super::builder_accessors::ray_cast_path_drop(e, path)
        );
        typed_call!(
            FAMILY,
            0x006c_b410,
            super::builder_accessors::ray_cast_request_drop(e, ray_request)
        );
        built
    })
}

// Typed from 006cb6a0
/// Pulls the end of a segment onto the first edge of `edges`: the point of the edge closest to
/// virtual node `index` (`006b9c20`), accepted when it is within the target radius (planar) and
/// the height limits, is moved towards its triangle's centre and becomes the only location of
/// `out`.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn pull_end_onto_edge(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: u32,
    edges: u32,
    out: u32,
) -> bool {
    with_frame(e, 0xe0, |e, f| {
        let first = typed_call!(
            FAMILY,
            0x006c_edf0,
            super::builder_arrays::first_edge(e, Ptr::<SimpleArray>::new(edges))
        );
        let edge = f.at(-0x40);
        typed_call!(FAMILY, 0x006c_b900, edge_copy(e, edge, first));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x18)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x28)));
        let holder = f.at(-0x1c);
        e.call(0x0042_fb00, &args![holder]);
        let info = e.mem.u32(edge);
        if typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::new(info), Ptr::new(holder))
        ) {
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
            let edge_index = e.mem.u32(edge + EDGE_INDEX);
            typed_call!(
                FAMILY,
                0x0068_f0c0,
                super::navmesh::edge_points(
                    e,
                    Ptr::new(navmesh),
                    triangle as u16,
                    edge_index as i32,
                    Ptr::new(f.at(-0x18)),
                    Ptr::new(f.at(-0x28))
                )
            );
            let sol = solution(e, this);
            let node = virtual_node(e, sol, index);
            let location = node_location(e, node);
            location_point(e, location, f.at(-0x58));
            typed_call!(
                FAMILY,
                0x006b_9c20,
                super::geometry::closest_on_segment(
                    e,
                    Ptr::new(f.at(-0x4c)),
                    Ptr::new(f.at(-0x58)),
                    Ptr::new(f.at(-0x18)),
                    Ptr::new(f.at(-0x28))
                )
            );
            let offset = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::new(f.at(-0x4c)),
                    Ptr::new(f.at(-0x98)),
                    Ptr::new(f.at(-0x58))
                )
            )
            .addr();
            let planar = f64::from(typed_call!(
                FAMILY,
                0x0059_5c80,
                super::point::length_xy_squared(e, Ptr::new(offset))
            ));
            let req = request(e, this);
            let first_radius = f64::from(typed_call!(
                crate::ai::FAMILY,
                0x009b_0bd0,
                crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(req))
            ));
            let second_radius = f64::from(typed_call!(
                crate::ai::FAMILY,
                0x009b_0bd0,
                crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(req))
            ));
            if (x87_step(second_radius) * first_radius).value() > planar {
                let offset = typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::new(f.at(-0x4c)),
                        Ptr::new(f.at(-0xa4)),
                        Ptr::new(f.at(-0x58))
                    )
                )
                .addr();
                let height = f64::from(e.mem.f32(offset + 8));
                if height > e.global::<f64>(HEIGHT_LOW) {
                    let offset = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(f.at(-0x4c)),
                            Ptr::new(f.at(-0xb0)),
                            Ptr::new(f.at(-0x58))
                        )
                    )
                    .addr();
                    let height = f64::from(e.mem.f32(offset + 8));
                    if height < e.global::<f64>(HEIGHT_HIGH) {
                        let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
                        let navmesh =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                        typed_call!(
                            FAMILY,
                            0x0055_8220,
                            super::navmesh::center(
                                e,
                                Ptr::new(navmesh),
                                Ptr::new(f.at(-0x64)),
                                triangle as u16
                            )
                        );
                        let weight = float_constant_bits(e, CENTER_WEIGHT);
                        let toward = typed_call!(
                            FAMILY,
                            0x0043_9ef0,
                            super::point::subtract(
                                e,
                                Ptr::new(f.at(-0x64)),
                                Ptr::new(f.at(-0xbc)),
                                Ptr::new(f.at(-0x4c))
                            )
                        )
                        .addr();
                        let scaled = e
                            .call(POINT3_TIMES_SCALAR, &[toward, f.at(-0xc8), weight])
                            .u32();
                        typed_call!(
                            FAMILY,
                            0x0063_c8a0,
                            super::point::add_to(e, Ptr::new(f.at(-0x4c)), Ptr::new(scaled))
                        );
                        typed_call!(
                            FAMILY,
                            0x006a_c010,
                            super::search::array_clear_sized(e, Ptr::<SimpleArray>::new(out), 0)
                        );
                        let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
                        let info = e.mem.u32(edge);
                        let local = f.at(-0x8c);
                        engine_core::typed_call!(FAMILY, 0x006d_d010, super::location::new_in_triangle(e, crate::word_as(local), crate::word_as(f.at(-0x4c)), crate::word_as(info), crate::word_as(triangle)); words local, f.at(-0x4c), info, triangle);
                        e.call(APPEND_LOCATION, &args![out, local]);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004f_f7e0,
                            crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
                        );
                        e.call(0x0042_fa40, &args![holder]);
                        return true;
                    }
                }
            }
        }
        e.call(0x0042_fa40, &args![holder]);
        false
    })
}

// Typed from 006cb900
/// `NavMeshEdgeLocation` copy constructor: the edge handle (`006c4350`), then `Location`
/// (+0x0C); returns `this`.
pub fn edge_copy(e: &mut Engine, this: u32, source: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006c_4350,
        super::pov::mesh_edge_new(e, Ptr::<MeshEdge>::new(this), Ptr::<MeshEdge>::new(source))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this + 0xc));
    copy_point(e, this + 0xc, source + 0xc);
    this
}
