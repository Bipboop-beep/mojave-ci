use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0049db60
/// `BGSAutoWater::GeneratePolygons` (Xbox PDB): joins the accumulated line
/// segments into polygons and removes overlapping polygons from the list.
pub fn bg_auto_water_generate_polygons(e: &mut Engine, cell: Ptr) {
    e.with_stack(0x50, |e, scratch| {
        let timer = scratch;
        let first: Ptr = Ptr::new(scratch.addr() + 4);
        let second: Ptr = Ptr::new(scratch.addr() + 16);
        let offset: Ptr = Ptr::new(scratch.addr() + 28);
        let cursor: Ptr = Ptr::new(scratch.addr() + 40);
        let polygon_slot: Ptr = Ptr::new(scratch.addr() + 44);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(timer),
                crate::word_as(0x1d),
                crate::word_as(1),
                crate::word_as(0x0101_e018),
                crate::word_as(0x20a)
            )
        );
        loop {
            let points = e.mem.u32(0x011c_57ac);
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, points)) == 0 {
                break;
            }
            let allocation = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x10))
            )
            .into_ret()
            .u32();
            let chain = if allocation == 0 {
                0
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0049_f1c0,
                    crate::scene::containers::point_array_new(e, crate::word_as(allocation))
                )
                .addr()
            };
            for index in [0, 1] {
                let points = e.mem.u32(0x011c_57ac);
                let point = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7af0,
                    crate::pathing::navmesh::entry_12_of(
                        e,
                        crate::word_as(points),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0049_f210,
                    crate::pathing::pathfind_array_entries::parent_space_node_add(
                        e,
                        crate::word_as(chain),
                        crate::word_as(point)
                    )
                );
            }
            let points = e.mem.u32(0x011c_57ac);
            e.inline_helper()
                .call(0x0049_f3c0, &args![points, 0u32, 2u32, 1u8]);
            let mut extended = true;
            let mut closed = false;
            while extended {
                extended = false;
                let mut index = 0i32;
                loop {
                    let points = e.mem.u32(0x011c_57ac);
                    if index
                        >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, points)) as i32
                    {
                        break;
                    }
                    for (destination, point_index) in
                        [(first, index), (second, index.wrapping_add(1))]
                    {
                        let points = e.mem.u32(0x011c_57ac);
                        let point = typed_call!(
                            crate::pathing::FAMILY,
                            0x006a_7af0,
                            crate::pathing::navmesh::entry_12_of(
                                e,
                                crate::word_as(points),
                                crate::word_as(point_index)
                            )
                        )
                        .into_ret()
                        .u32();
                        copy_point(e, destination, Ptr::new(point));
                    }
                    // The four extension cases are ordered: tail in either direction,
                    // then head in either direction. Every comparison reloads tolerance.
                    for (endpoint, candidate, end, opposite) in [
                        (first, second, 0x006c_ed90, 0x006c_ed70),
                        (second, first, 0x006c_ed90, 0x006c_ed70),
                        (first, second, 0x006c_ed70, 0x006c_ed90),
                        (second, first, 0x006c_ed70, 0x006c_ed90),
                    ] {
                        if !polygon_endpoint_equal(e, endpoint, chain, end) {
                            continue;
                        }
                        if polygon_endpoint_equal(e, candidate, chain, opposite) {
                            continue;
                        }
                        let tolerance = e.global::<f32>(0x0101_3ea4);
                        let neighbor = if end == 0x006c_ed90 {
                            let count =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, chain));
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006a_7af0,
                                crate::pathing::navmesh::entry_12_of(
                                    e,
                                    crate::word_as(chain),
                                    crate::word_as(count.wrapping_sub(2))
                                )
                            )
                            .into_ret()
                            .u32()
                        } else {
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006a_7af0,
                                crate::pathing::navmesh::entry_12_of(
                                    e,
                                    crate::word_as(chain),
                                    crate::word_as(1)
                                )
                            )
                            .into_ret()
                            .u32()
                        };
                        if typed_call!(
                            crate::dispatch::FAMILY,
                            0x0049_e2f0,
                            crate::dispatch::math::points_close(
                                e,
                                crate::word_as(candidate),
                                crate::word_as(neighbor),
                                crate::word_as(tolerance)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            continue;
                        }
                        if end == 0x006c_ed90 {
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x0049_f210,
                                crate::pathing::pathfind_array_entries::parent_space_node_add(
                                    e,
                                    crate::word_as(chain),
                                    crate::word_as(candidate)
                                )
                            );
                        } else {
                            e.inline_helper()
                                .call(0x0049_f270, &args![chain, 0u32, candidate]);
                        }
                        let points = e.mem.u32(0x011c_57ac);
                        e.inline_helper()
                            .call(0x0049_f3c0, &args![points, index as u32, 2u32, 1u8]);
                        extended = true;
                        break;
                    }
                    if extended {
                        break;
                    }
                    let forward = polygon_endpoint_equal(e, first, chain, 0x006c_ed90)
                        && polygon_endpoint_equal(e, second, chain, 0x006c_ed70);
                    if forward
                        || (polygon_endpoint_equal(e, first, chain, 0x006c_ed70)
                            && polygon_endpoint_equal(e, second, chain, 0x006c_ed90))
                    {
                        closed = true;
                    }
                    index = index.wrapping_add(2);
                }
            }
            auto_water_cell_offset(e, cell, offset);
            if !closed {
                if chain != 0 {
                    e.vcall(chain, 0, &args![1]);
                }
                continue;
            }
            let allocation = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x40))
            )
            .into_ret()
            .u32();
            let polygon = if allocation == 0 {
                0
            } else {
                typed_call!(
                    crate::geometry::FAMILY,
                    0x00c4_cba0,
                    crate::geometry::polygon::with_points(
                        e,
                        crate::word_as(allocation),
                        crate::word_as(chain)
                    )
                )
                .addr()
            };
            if typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(polygon)
                )
            )
            .into_ret()
            .u32() as i32
                <= 2
            {
                if polygon != 0 {
                    typed_call!(
                        crate::geometry::FAMILY,
                        0x0049_e3e0,
                        crate::geometry::polygon::delete(
                            e,
                            crate::word_as(polygon),
                            crate::word_as(1)
                        )
                    );
                }
            } else {
                typed_call!(
                    crate::geometry::FAMILY,
                    0x00c4_cf00,
                    crate::geometry::polygon::flatten(e, crate::word_as(polygon))
                );
                typed_call!(
                    crate::geometry::FAMILY,
                    0x00c4_cf80,
                    crate::geometry::polygon::triangulate(e, crate::word_as(polygon))
                );
                if e.mem.u32(0x011c_57b0) == 0 {
                    let allocation = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(12))
                    )
                    .into_ret()
                    .u32();
                    let list = if allocation == 0 {
                        0
                    } else {
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0048_f200,
                            crate::animation::anim_object::list_construct(
                                e,
                                crate::word_as(allocation)
                            )
                        )
                        .addr()
                    };
                    e.mem.set_u32(0x011c_57b0, list);
                }
                e.mem.set_u32(polygon_slot.addr(), polygon);
                let list = e.mem.u32(0x011c_57b0);
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0076_b660,
                    crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                        e,
                        crate::word_as(list),
                        crate::word_as(polygon_slot)
                    )
                );
            }
        }
        if e.mem.u32(0x011c_57b0) != 0 {
            let list = e.mem.u32(0x011c_57b0);
            let mut outer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
            while outer != 0 {
                let list = e.mem.u32(0x011c_57b0);
                let next_outer = typed_call!(
                    crate::multibound::FAMILY,
                    0x007b_52d0,
                    crate::multibound::getters::next_position(
                        e,
                        crate::word_as(list),
                        crate::word_as(outer)
                    )
                )
                .into_ret()
                .u32();
                let list = e.mem.u32(0x011c_57b0);
                let payload = typed_call!(
                    crate::multibound::FAMILY,
                    0x0063_17a0,
                    crate::multibound::getters::item_address(
                        e,
                        crate::word_as(list),
                        crate::word_as(outer)
                    )
                )
                .into_ret()
                .u32();
                let first_polygon = e.mem.u32(payload);
                let list = e.mem.u32(0x011c_57b0);
                let mut inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
                while inner != 0 {
                    let list = e.mem.u32(0x011c_57b0);
                    let next_inner = typed_call!(
                        crate::multibound::FAMILY,
                        0x007b_52d0,
                        crate::multibound::getters::next_position(
                            e,
                            crate::word_as(list),
                            crate::word_as(inner)
                        )
                    )
                    .into_ret()
                    .u32();
                    let list = e.mem.u32(0x011c_57b0);
                    let payload = typed_call!(
                        crate::multibound::FAMILY,
                        0x0063_17a0,
                        crate::multibound::getters::item_address(
                            e,
                            crate::word_as(list),
                            crate::word_as(inner)
                        )
                    )
                    .into_ret()
                    .u32();
                    let second_polygon = e.mem.u32(payload);
                    if first_polygon != second_polygon
                        && typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0049_eed0,
                            crate::cell_refs::auto_water::fn_0049eed0(
                                e,
                                crate::word_as(Ptr::<()>::new(first_polygon)),
                                crate::word_as(Ptr::<()>::new(second_polygon))
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        e.mem.set_u32(cursor.addr(), outer);
                        let list = e.mem.u32(0x011c_57b0);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0049_f590,
                            crate::cell_refs::methods::bgsautowater_update_step_2(
                                e,
                                crate::word_as(Ptr::<()>::new(list)),
                                crate::word_as(cursor)
                            )
                        );
                        break;
                    }
                    inner = next_inner;
                }
                outer = next_outer;
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(timer))
        );
    });
}

fn copy_point(e: &mut Engine, destination: Ptr, source: Ptr) {
    for offset in [0, 4, 8] {
        let word = e.mem.u32(source.addr().wrapping_add(offset));
        e.mem.set_u32(destination.addr().wrapping_add(offset), word);
    }
}

fn polygon_endpoint_equal(e: &mut Engine, first: Ptr, chain: u32, getter: u32) -> bool {
    // PC pushes the tolerance before calling the endpoint getter.
    let tolerance = e.global::<f32>(0x0101_3ea4);
    let second = e.call(getter, &args![chain]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_e2f0,
        crate::dispatch::math::points_close(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(tolerance)
        )
    )
    .into_ret()
    .bool()
}

// The PC callers leave water height and Y on the stack across GetLand calls;
// GetWorldOffsetForBlock takes only (land, output, 0), then 00416870 consumes XYZ.
fn auto_water_cell_offset(e: &mut Engine, cell: Ptr, output: Ptr) {
    let height = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_71e0,
        crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
            e,
            crate::word_as(cell)
        )
    )
    .into_ret()
    .f32();
    e.with_stack(24, |e, points| {
        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        let first = typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_5b30,
            crate::cell_refs::tesland::tes_object_land_get_world_offset_for_block(
                e,
                crate::word_as(land),
                crate::word_as(points),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32();
        let y = e.mem.f32(first + 4);
        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        let second = typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_5b30,
            crate::cell_refs::tesland::tes_object_land_get_world_offset_for_block(
                e,
                crate::word_as(land),
                crate::word_as(points.addr() + 12),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32();
        let x = e.mem.f32(second);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, output, x, y, height)
        );
    });
}

// Typed from 0049c930
/// `BGSAutoWater::GatherLineSegments` (Xbox PDB): intersects each terrain
/// triangle with water, collects corner and boundary points, then sorts and
/// pairs the four boundary arrays into the global line-segment array.
pub fn bg_auto_water_gather_line_segments(e: &mut Engine, cell: Ptr) {
    let land = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6fb0,
        crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(cell))
    )
    .addr();
    let height = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_71e0,
        crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
            e,
            crate::word_as(cell)
        )
    )
    .into_ret()
    .f32();
    if e.mem.u32(0x011c_57ac) == 0 {
        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x10))
        )
        .into_ret()
        .u32();
        let array = if allocation == 0 {
            0
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x0049_f1c0,
                crate::scene::containers::point_array_new(e, crate::word_as(allocation))
            )
            .addr()
        };
        e.mem.set_u32(0x011c_57ac, array);
    } else {
        let array = e.mem.u32(0x011c_57ac);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, crate::word_as(array), crate::word_as(1))
        );
    }
    if land == 0 {
        return;
    }
    let loaded = typed_call!(
        crate::game_update::FAMILY,
        0x0045_cb90,
        crate::game_update::tes_settings::held_word_set(e, crate::word_as(land))
    )
    .into_ret()
    .bool();
    if !loaded {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_5b90,
            crate::cell_refs::tesland::tes_object_land_load_vertices(
                e,
                crate::word_as(land),
                crate::word_as(0)
            )
        );
    }
    e.with_stack(0xa0, |e, scratch| {
        let boundaries = scratch;
        let temporary: Ptr = Ptr::new(scratch.addr() + 16);
        let vertices: [Ptr; 3] = [
            Ptr::new(scratch.addr() + 32),
            Ptr::new(scratch.addr() + 44),
            Ptr::new(scratch.addr() + 56),
        ];
        let water_point: Ptr = Ptr::new(scratch.addr() + 68);
        let normal: Ptr = Ptr::new(scratch.addr() + 80);
        let plane: Ptr = Ptr::new(scratch.addr() + 92);
        let intersection: Ptr = Ptr::new(scratch.addr() + 108);
        typed_call!(crate::cell_refs::FAMILY, 0x0049_f640, crate::cell_refs::operations::bgsautowater_construct_2(e, crate::word_as(boundaries)));
        for side in 0..4 {
            typed_call!(crate::scene::FAMILY, 0x0049_f1c0, crate::scene::containers::point_array_new(e, crate::word_as(temporary)));
            e.inline_helper()
                .call(0x0049_f690, &args![boundaries, side, temporary]);
            typed_call!(crate::scene::FAMILY, 0x0049_f1f0, crate::scene::containers::point_array_destruct(e, crate::word_as(temporary)));
        }
        let mut adjust_height = false;
        let mut land_height = 0.0;
        if typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))).into_ret().u32() != 0 {
            let world = typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))).into_ret().u32();
            if typed_call!(crate::cell_refs::FAMILY, 0x0058_6300, crate::cell_refs::records::tes_world_space_c_flags_bit_7_set(e, crate::word_as(world))).into_ret().bool() {
                land_height = typed_call!(crate::cell_refs::FAMILY, 0x0049_db00, crate::cell_refs::methods::bgsautowater_get_step(e, crate::word_as(Ptr::<()>::new(land)))).into_ret().f32();
                adjust_height = true;
            }
        }
        let vertex_blocks = typed_call!(crate::cell_refs::FAMILY, 0x0049_db30, crate::cell_refs::methods::bgsautowater_get_step_2(e, crate::word_as(Ptr::<()>::new(land)))).addr();
        for block in 0..4 {
            for triangle in 0..0x3fb {
                for (vertex, index_offset) in vertices.into_iter().zip([0, 2, 4]) {
                    let vertex_index = e.mem.u16(0x0118_ae90 + triangle * 2 + index_offset) as u32;
                    let buffer = e.mem.u32(vertex_blocks.wrapping_add(block * 4));
                    copy_point(e, vertex, Ptr::new(buffer.wrapping_add(vertex_index * 12)));
                }
                if adjust_height {
                    for vertex in vertices {
                        let z = (e.mem.f32(vertex.addr() + 8) as f64 + land_height as f64) as f32;
                        e.mem.set_f32(vertex.addr() + 8, z);
                    }
                }
                if !typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(vertices[0]), crate::word_as(vertices[1]))).into_ret().bool()
                    || !typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(vertices[0]), crate::word_as(vertices[2]))).into_ret().bool()
                    || !typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(vertices[1]), crate::word_as(vertices[2]))).into_ret().bool()
                {
                    continue;
                }
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, water_point, 0.0f32, 0.0f32, height)
                );
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, normal, 0.0f32, 0.0f32, 1.0f32)
                );
                typed_call!(crate::culling::FAMILY, 0x00a6_9990, crate::culling::update::plane_through(e, crate::word_as(plane), crate::word_as(normal), crate::word_as(water_point)));
                let mut edge_bits = [0; 3];
                for (vertex, bits) in vertices.into_iter().zip(edge_bits.iter_mut()) {
                    let x = e.mem.f32(vertex.addr());
                    let y = e.mem.f32(vertex.addr() + 4);
                    let z = e.mem.f32(vertex.addr() + 8);
                    *bits = typed_call!(crate::cell_refs::FAMILY, 0x0049_ef60, crate::cell_refs::auto_water::bg_auto_water_which_cell_edge(e, crate::word_as(cell), crate::word_as(x), crate::word_as(y), crate::word_as(z))).into_ret().u32();
                }
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, intersection));
                let mut count = 0u16;
                let mut endpoint_seen = false;
                let mut coplanar_seen = false;
                for (edge_index, (a, b)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
                    let result = typed_call!(crate::pathing::FAMILY, 0x006b_9a10, crate::pathing::geometry::segment_plane(e, crate::word_as(vertices[a]), crate::word_as(vertices[b]), crate::word_as(water_point), crate::word_as(normal), crate::word_as(intersection))).into_ret().u32() as i32;
                    if result == 1 {
                        let first_equal = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(vertices[a]), crate::word_as(intersection)));
                        // The third edge's first-endpoint match rejects unconditionally;
                        // the second-endpoint test is conditional on previous matches.
                        let mut accepted = true;
                        if edge_index == 2 {
                            if first_equal
                                || (engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(vertices[b]), crate::word_as(intersection)))
                                    && (endpoint_seen || coplanar_seen))
                            {
                                accepted = false;
                            }
                        } else {
                            let endpoint_equal = first_equal
                                || engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(vertices[b]), crate::word_as(intersection)));
                            if endpoint_equal {
                                if edge_index == 0 {
                                    endpoint_seen = true;
                                } else if endpoint_seen || coplanar_seen {
                                    accepted = false;
                                } else {
                                    endpoint_seen = true;
                                }
                            }
                        }
                        if accepted {
                            let points = e.mem.u32(0x011c_57ac);
                            typed_call!(crate::pathing::FAMILY, 0x0049_f210, crate::pathing::pathfind_array_entries::parent_space_node_add(e, crate::word_as(points), crate::word_as(intersection)));
                            count = count.wrapping_add(1);
                            for side in 0..4 {
                                let mask = 1 << side;
                                if edge_bits[a] & mask != 0 && edge_bits[b] & mask != 0 {
                                    let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                                    typed_call!(crate::pathing::FAMILY, 0x0049_f210, crate::pathing::pathfind_array_entries::parent_space_node_add(e, crate::word_as(array), crate::word_as(intersection)));
                                    break;
                                }
                            }
                        }
                    } else if result == -1 {
                        coplanar_seen = true;
                        if edge_index != 0 {
                            for _ in 0..count {
                                let points = e.mem.u32(0x011c_57ac);
                                typed_call!(crate::cell_refs::FAMILY, 0x0049_f510, crate::cell_refs::methods::bgsautowater_update_step(e, crate::word_as(Ptr::<()>::new(points))));
                            }
                        }
                        for vertex in [vertices[a], vertices[b]] {
                            let points = e.mem.u32(0x011c_57ac);
                            typed_call!(crate::pathing::FAMILY, 0x0049_f210, crate::pathing::pathfind_array_entries::parent_space_node_add(e, crate::word_as(points), crate::word_as(vertex)));
                        }
                        count = if edge_index == 0 {
                            count.wrapping_add(2)
                        } else {
                            2
                        };
                    }
                }
                if count != 2 {
                    for _ in 0..count {
                        let points = e.mem.u32(0x011c_57ac);
                        typed_call!(crate::cell_refs::FAMILY, 0x0049_f510, crate::cell_refs::methods::bgsautowater_update_step(e, crate::word_as(Ptr::<()>::new(points))));
                    }
                }
                for (vertex, bits) in vertices.into_iter().zip(edge_bits) {
                    let sides = match bits {
                        9 => [0, 3],
                        10 => [1, 3],
                        5 => [0, 2],
                        6 => [1, 2],
                        _ => continue,
                    };
                    if e.call(0x0049_da80, &args![plane, vertex]).u32() != 2 {
                        continue;
                    }
                    e.mem.set_f32(vertex.addr() + 8, height);
                    for side in sides {
                        let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                        if !typed_call!(crate::cell_refs::FAMILY, 0x0049_f190, crate::cell_refs::operations::bgsautowater_test_argument_4(e, crate::word_as(Ptr::<()>::new(array)), crate::word_as(vertex.addr()))).into_ret().bool()
                        {
                            let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                            typed_call!(crate::pathing::FAMILY, 0x0049_f210, crate::pathing::pathfind_array_entries::parent_space_node_add(e, crate::word_as(array), crate::word_as(vertex)));
                        }
                    }
                }
            }
        }
        if !loaded {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_6d80, crate::cell_refs::tesland::tes_object_land_un_load_vertices(e, crate::word_as(land)));
        }
        for side in 0..4 {
            let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
            typed_call!(crate::cell_refs::FAMILY, 0x0049_f560, crate::cell_refs::lifecycle::bgsautowater_invoke_field_4(e, crate::word_as(Ptr::<()>::new(array)), crate::word_as(if side < 2 { 0x0049_c800 } else { 0x0049_c7b0 })));
            let mut index = 0i32;
            loop {
                let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) as i32;
                if index >= size {
                    break;
                }
                let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) as i32;
                if index.wrapping_add(1) < size {
                    for point_index in [index, index.wrapping_add(1)] {
                        let array = typed_call!(crate::pathing::FAMILY, 0x0055_8dd0, crate::pathing::navmesh::triangle_at(e, crate::word_as(boundaries), crate::word_as(side))).addr();
                        let point = typed_call!(crate::pathing::FAMILY, 0x006a_1440, crate::pathing::navmesh::entry_12(e, crate::word_as(array), crate::word_as(point_index))).into_ret().u32();
                        let points = e.mem.u32(0x011c_57ac);
                        typed_call!(crate::pathing::FAMILY, 0x0049_f210, crate::pathing::pathfind_array_entries::parent_space_node_add(e, crate::word_as(points), crate::word_as(point)));
                    }
                }
                index = index.wrapping_add(2);
            }
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0049_f670, crate::cell_refs::lifecycle::bgsautowater_destruct(e, crate::word_as(boundaries)));
    });
}

// Typed from 0049e410
/// `BGSAutoWater::GeneratePlaceableWater` (Xbox PDB): creates references and
/// water/stencil properties for polygons with scene geometry, derives bounds
/// from mesh vertices, attaches multibounds and initializes Havok once.
pub fn bg_auto_water_generate_placeable_water(e: &mut Engine, cell: Ptr) {
    e.with_stack(0x80, |e, scratch| {
        let timer = scratch;
        let offset: Ptr = Ptr::new(scratch.addr() + 4);
        let cursor: Ptr = Ptr::new(scratch.addr() + 16);
        let names: [Ptr; 2] = [Ptr::new(scratch.addr() + 20), Ptr::new(scratch.addr() + 24)];
        let extent: Ptr = Ptr::new(scratch.addr() + 28);
        let center: Ptr = Ptr::new(scratch.addr() + 40);
        let update: Ptr = Ptr::new(scratch.addr() + 52);
        typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(timer), crate::word_as(0x1d), crate::word_as(1), crate::word_as(0x0101_e018), crate::word_as(0x2cd)));
        if e.mem.u32(0x011c_57b0) != 0 {
            auto_water_cell_offset(e, cell, offset);
            let mut havok_initialized = false;
            let list = e.mem.u32(0x011c_57b0);
            let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
            while node != 0 {
                let list = e.mem.u32(0x011c_57b0);
                let next = typed_call!(crate::multibound::FAMILY, 0x007b_52d0, crate::multibound::getters::next_position(e, crate::word_as(list), crate::word_as(node))).into_ret().u32();
                let list = e.mem.u32(0x011c_57b0);
                let payload = typed_call!(crate::multibound::FAMILY, 0x0063_17a0, crate::multibound::getters::item_address(e, crate::word_as(list), crate::word_as(node))).into_ret().u32();
                let polygon = e.mem.u32(payload);
                if typed_call!(crate::scene::FAMILY, 0x0056_c7f0, crate::scene::helpers::held_at_2c(e, crate::word_as(polygon))).into_ret().u32() != 0
                    && typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(polygon))).into_ret().u32() != 0
                {
                    for ((getter, string_address), name) in
                        [(0x0056_c7f0, 0x0101_e068), (0x004a_8a90, 0x0101_e05c)]
                            .into_iter()
                            .zip(names)
                    {
                        let string = typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(name), crate::word_as(string_address))).addr();
                        let object = e.call(getter, &args![polygon]).u32();
                        typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(string)));
                        typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name)));
                    }
                    let allocation = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x68))).into_ret().u32();
                    let reference = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::cell_refs::FAMILY, 0x0055_a2f0, crate::cell_refs::operations::tes_object_refr_tes_object_refr(e, crate::word_as(allocation))).addr()
                    };
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x150))).into_ret().u32();
                    let water_property = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::shader::FAMILY, 0x00b6_abb0, crate::shader::water_init::construct(e, crate::word_as(allocation))).addr()
                    };
                    let mesh = typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(polygon))).into_ret().u32();
                    typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(mesh), crate::word_as(water_property)));
                    let object = typed_call!(crate::scene::FAMILY, 0x0056_c7f0, crate::scene::helpers::held_at_2c(e, crate::word_as(polygon))).into_ret().u32();
                    typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(object), crate::word_as(0), crate::word_as(0)));
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x24))).into_ret().u32();
                    let stencil: Ptr = if allocation == 0 {
                        Ptr::new(0)
                    } else {
                        typed_call!(crate::cell_refs::FAMILY, 0x0049_ec80, crate::cell_refs::operations::bgsautowater_construct(e, crate::word_as(Ptr::<()>::new(allocation)))).into_ret().ptr()
                    };
                    typed_call!(crate::dispatch::FAMILY, 0x0049_ee30, crate::dispatch::forward::bgsautowater_forward_5(e, crate::word_as(stencil), crate::word_as(3u16)));
                    let mesh = typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(polygon))).into_ret().u32();
                    typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(mesh), crate::word_as(stencil)));
                    let water_type = typed_call!(crate::cell_refs::FAMILY, 0x0054_7770, crate::cell_refs::components::tes_object_cell_get_water_type(e, crate::word_as(cell))).addr();
                    let form = typed_call!(crate::forms::FAMILY, 0x0058_0130, crate::forms::water_form::placeable_auto_water(e, crate::word_as(water_type))).into_ret().u32();
                    typed_call!(crate::cell_refs::FAMILY, 0x0057_5690, crate::cell_refs::operations::tes_object_refr_set_object_reference(e, crate::word_as(reference), crate::word_as(form)));
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0xe4))).into_ret().u32();
                    let fade = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::culling::FAMILY, 0x00b4_e150, crate::culling::fade::construct(e, crate::word_as(allocation))).addr()
                    };
                    typed_call!(crate::cell_refs::FAMILY, 0x0049_ee60, crate::cell_refs::operations::bgsautowater_invoke(e, crate::word_as(Ptr::<()>::new(fade)), crate::word_as(1u8)));
                    e.vcall(reference, 0x1cc, &args![fade, 1]);
                    typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(fade), crate::word_as(offset)));
                    e.inline_helper()
                        .call(0x0049_eea0, &args![Ptr::<()>::new(reference), offset]);
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x24))).into_ret().u32();
                    let bounds = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::multibound::FAMILY, 0x00c3_7ec0, crate::multibound::bsmultiboundaabb::bs_multi_bound_aabb_bs_multi_bound_aabb(e, crate::word_as(allocation))).addr()
                    };
                    let mut minimum = [0.0f32; 3];
                    let mut maximum = [0.0f32; 3];
                    let mesh = typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(polygon))).into_ret().u32();
                    let buffer = typed_call!(crate::cell_refs::FAMILY, 0x0049_ec60, crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(Ptr::<()>::new(mesh)))).into_ret().u32();
                    let mut index = 0i32;
                    loop {
                        let count = typed_call!(crate::forms::FAMILY, 0x0045_6650, crate::forms::unplaced_members::member_fatigue(e, crate::word_as(mesh))).into_ret().u32() & 0xffff;
                        if index >= count as i32 {
                            break;
                        }
                        let point = buffer.wrapping_add((index as u32).wrapping_mul(12));
                        let values = [e.mem.f32(point), e.mem.f32(point + 4), e.mem.f32(point + 8)];
                        if index > 0 {
                            // Six calls run in XYZ minimum, then XYZ maximum order.
                            for axis in 0..3 {
                                minimum[axis] = typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(minimum[axis]), crate::word_as(values[axis]))).into_ret().f32();
                            }
                            for axis in 0..3 {
                                maximum[axis] = typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(maximum[axis]), crate::word_as(values[axis]))).into_ret().f32();
                            }
                        } else {
                            minimum = values;
                            maximum = values;
                        }
                        index = index.wrapping_add(1);
                    }
                    let mut half_extents = [0.0f32; 3];
                    for axis in [2, 1, 0] {
                        let divisor = e.global::<f64>(0x0101_1590);
                        let half = ((x87_step(maximum[axis] as f64) - minimum[axis] as f64) / divisor).single();
                        half_extents[axis] = typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(half))).into_ret().f32();
                    }
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(
                            e,
                            extent,
                            half_extents[0],
                            half_extents[1],
                            half_extents[2]
                        )
                    );
                    let center_z = (maximum[2] as f64 - e.mem.f32(extent.addr() + 8) as f64) as f32;
                    let center_y = (maximum[1] as f64 - e.mem.f32(extent.addr() + 4) as f64) as f32;
                    let center_x = (maximum[0] as f64 - e.mem.f32(extent.addr()) as f64) as f32;
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, center, center_x, center_y, center_z)
                    );
                    typed_call!(crate::pathing::FAMILY, 0x0063_c8a0, crate::pathing::point::add_to(e, crate::word_as(center), crate::word_as(offset)));
                    e.vcall(bounds, 0xb8, &args![center]);
                    typed_call!(crate::multibound::FAMILY, 0x0043_9680, crate::multibound::getters::set_center(e, crate::word_as(bounds), crate::word_as(extent)));
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10))).into_ret().u32();
                    let multibound = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::multibound::FAMILY, 0x00c3_5e00, crate::multibound::bsmultibound::bs_multi_bound_bs_multi_bound(e, crate::word_as(allocation))).addr()
                    };
                    typed_call!(crate::cell_refs::FAMILY, 0x004a_ddc0, crate::cell_refs::components::ni_pointer_call_member_offset(e, crate::word_as(multibound), crate::word_as(bounds)));
                    let allocation = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0xb4))).into_ret().u32();
                    let bound_node = if allocation == 0 {
                        0
                    } else {
                        typed_call!(crate::multibound::FAMILY, 0x00c4_6970, crate::multibound::node::construct(e, crate::word_as(allocation))).addr()
                    };
                    typed_call!(crate::facegen::FAMILY, 0x0043_9920, crate::facegen::ninode::set_animation_data(e, crate::word_as(bound_node), crate::word_as(multibound)));
                    e.vcall(fade, 0xdc, &args![bound_node, 1]);
                    let object = typed_call!(crate::scene::FAMILY, 0x0056_c7f0, crate::scene::helpers::held_at_2c(e, crate::word_as(polygon))).into_ret().u32();
                    e.vcall(bound_node, 0xdc, &args![object, 1]);
                    typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), crate::word_as(0.0f32), crate::word_as(0), crate::word_as(0)));
                    typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(fade), crate::word_as(update)));
                    typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(0)));
                    typed_call!(crate::forms::FAMILY, 0x0048_4490, crate::forms::tesform::set_temporary(e, crate::word_as(reference)));
                    let enabled = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(0x011c_c5a8))).into_ret().u32();
                    if e.mem.u8(enabled) != 0 && !havok_initialized {
                        typed_call!(crate::cell_refs::FAMILY, 0x0056_c8f0, crate::cell_refs::placeable_water::init_havok_for_placeable_water(e, crate::word_as(reference)));
                        havok_initialized = true;
                    }
                    if polygon != 0 {
                        typed_call!(crate::geometry::FAMILY, 0x0049_e3e0, crate::geometry::polygon::delete(e, crate::word_as(polygon), crate::word_as(1)));
                    }
                    e.mem.set_u32(cursor.addr(), node);
                    let list = e.mem.u32(0x011c_57b0);
                    typed_call!(crate::cell_refs::FAMILY, 0x0049_f590, crate::cell_refs::methods::bgsautowater_update_step_2(e, crate::word_as(Ptr::<()>::new(list)), crate::word_as(cursor)));
                }
                node = next;
            }
        }
        typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(timer)));
    });
}

// Typed from 0049eed0
/// Converts each indexed point through 00452dc0 and returns on the first match.
pub fn fn_0049eed0(e: &mut Engine, collection: Ptr, target: Ptr) -> bool {
    let mut index = 0i32;
    loop {
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(collection)
            )
        )
        .into_ret()
        .u32() as i32;
        if index >= count {
            return false;
        }
        let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collection));
        let point = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7af0,
            crate::pathing::navmesh::entry_12_of(
                e,
                crate::word_as(array),
                crate::word_as(index as u32)
            )
        )
        .into_ret()
        .u32();
        let equal = e.with_stack(0x18, |e, scratch| {
            for offset in [0, 4, 8] {
                let word = e.mem.u32(point.wrapping_add(offset));
                e.mem.set_u32(scratch.addr().wrapping_add(offset), word);
            }
            let pair: Ptr = Ptr::new(scratch.addr().wrapping_add(0xc));
            // 0049ef1a-0049ef24: y and x go out through FLD/FSTP float (a
            // signalling NaN is quieted).
            let x = x87_quiet_bits(e.mem.u32(scratch.addr()));
            let y = x87_quiet_bits(e.mem.u32(scratch.addr().wrapping_add(4)));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(pair),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            );
            let x_word = e.mem.u32(pair.addr());
            let y_word = e.mem.u32(pair.addr().wrapping_add(4));
            typed_call!(
                crate::geometry::FAMILY,
                0x00c4_e0a0,
                crate::geometry::polygon::contains(
                    e,
                    crate::word_as(target),
                    crate::word_as(x_word),
                    crate::word_as(y_word)
                )
            )
            .into_ret()
            .bool()
        });
        if equal {
            return true;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0049f7d0
/// Finds the first 12-byte point accepted by the callback, starting at index.
pub fn fn_0049f7d0(
    e: &mut Engine,
    this: Ptr,
    comparison_value: u32,
    start: u32,
    compare: u32,
) -> u32 {
    let mut index = start;
    loop {
        if e.mem.u32(this.addr().wrapping_add(8)) <= index {
            return u32::MAX;
        }
        let buffer = e.mem.u32(this.addr().wrapping_add(4));
        if buffer != 0
            && e.call(
                compare,
                &args![
                    buffer.wrapping_add(index.wrapping_mul(12)),
                    comparison_value
                ],
            )
            .bool()
        {
            return index;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0049ef60
/// `BGSAutoWater::WhichCellEdge` (Xbox PDB): returns edge bits for a point
/// equal to a cell corner or boundary. Its cdecl ABI is `(cell, x, y, z)`;
/// the decompiler omitted the fourth stack word, which callers clean up.
pub fn bg_auto_water_which_cell_edge(e: &mut Engine, cell: Ptr, x: f32, y: f32, z: f32) -> u32 {
    e.with_stack(0x50, |e, scratch| {
        let offset: Ptr = Ptr::new(scratch.addr());
        let point: Ptr = Ptr::new(scratch.addr().wrapping_add(0x10));
        let corners: [Ptr; 4] = [
            Ptr::new(scratch.addr().wrapping_add(0x20)),
            Ptr::new(scratch.addr().wrapping_add(0x2c)),
            Ptr::new(scratch.addr().wrapping_add(0x38)),
            Ptr::new(scratch.addr().wrapping_add(0x44)),
        ];

        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_5b30,
            crate::cell_refs::tesland::tes_object_land_get_world_offset_for_block(
                e,
                crate::word_as(land),
                crate::word_as(offset),
                crate::word_as(0)
            )
        );
        for (address, value) in [
            (point.addr(), x),
            (point.addr().wrapping_add(4), y),
            (point.addr().wrapping_add(8), z),
        ] {
            e.mem.set_f32(address, value);
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(point), crate::word_as(offset))
        );

        for (corner_index, corner) in corners.into_iter().enumerate() {
            let y_index = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            let y_units = y_index
                .wrapping_mul(0x1000)
                .wrapping_add(if corner_index >= 2 { 0x1000 } else { 0 });
            let y_coordinate = y_units as i32 as f32;
            let x_index = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            let x_units = x_index
                .wrapping_mul(0x1000)
                .wrapping_add(if corner_index & 1 != 0 { 0x1000 } else { 0 });
            let x_coordinate = x_units as i32 as f32;
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(corner),
                    crate::word_as(x_coordinate),
                    crate::word_as(y_coordinate)
                )
            );
        }

        let corner_matches = |e: &Engine, corner: Ptr| {
            e.mem.f32(corner.addr()) == e.mem.f32(point.addr())
                && e.mem.f32(corner.addr().wrapping_add(4))
                    == e.mem.f32(point.addr().wrapping_add(4))
        };
        if corner_matches(e, corners[0]) {
            9
        } else if corner_matches(e, corners[1]) {
            10
        } else if corner_matches(e, corners[2]) {
            5
        } else if corner_matches(e, corners[3]) {
            6
        } else if e.mem.f32(corners[0].addr()) == e.mem.f32(point.addr()) {
            1
        } else if e.mem.f32(corners[1].addr()) == e.mem.f32(point.addr()) {
            2
        } else if e.mem.f32(corners[0].addr().wrapping_add(4))
            == e.mem.f32(point.addr().wrapping_add(4))
        {
            8
        } else if e.mem.f32(corners[3].addr().wrapping_add(4))
            == e.mem.f32(point.addr().wrapping_add(4))
        {
            4
        } else {
            0
        }
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0049_c930, bg_auto_water_gather_line_segments(Ptr)),
        entry!(0x0049_db60, bg_auto_water_generate_polygons(Ptr)),
        entry!(0x0049_e410, bg_auto_water_generate_placeable_water(Ptr)),
        entry!(0x0049_eed0, fn_0049eed0(Ptr, Ptr) -> bool),
        entry!(0x0049_ef60, bg_auto_water_which_cell_edge(Ptr, f32, f32, f32) -> u32),
        entry!(0x0049_f7d0, fn_0049f7d0(Ptr, u32, u32, u32) -> u32),
    ]
}
