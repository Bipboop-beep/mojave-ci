//! The hide search's steps (`006a9d80`, `006a9f60`, `006aa000`, `006aa470`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

/// The globals (a `NiPoint3`, `011f426c`) the search copies as its avoid
/// center before it has one.
const ORIGIN_011F426C: u32 = 0x011f_426c;
/// The cost factor (float, `01016410`) of a minimal-use door.
const DOOR_COST: u32 = 0x0101_6410;
/// `00403e20` (unnamed in the engine map): the address of a setting's
/// value; the setting at `011d6ef0`.
const SETTING_011D6EF0: u32 = 0x011d_6ef0;
/// The `double` the distance to the threat is divided by.
const THREAT_RANGE: u32 = 0x0102_8338;
/// `0.0` (double).
const ZERO: u32 = 0x0101_2060;

/// `NavMeshSearch` and `NavMeshSearchHide` fields (Xbox PDB names, PC
/// offsets).
const CURRENT_REQUEST: u32 = 0x2058;
const CURRENT_HIDE_REQUEST: u32 = 0x20a4;
const HIDE_START_NODE: u32 = 0x20a8;
const AVOID_NODE_CENTER: u32 = 0x20bc;
const DISTANCE_UPPER_BOUND: u32 = 0x20c8;
const THREAT_LOCATION: u32 = 0x20cc;

fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The heuristic of `006a9d80` and `006a9f60`: the distance upper bound
/// minus the distance from `center` to the avoid center (`00439ef0` into
/// `temp`, `00457990`), stored at `value` and clamped to `[0, bound]`
/// (`005330e0`).
fn bounded_distance(e: &mut Engine, this: u32, center: u32, temp: u32, value: u32) {
    let difference = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(center),
            crate::word_as(temp),
            crate::word_as(this + AVOID_NODE_CENTER)
        )
    )
    .addr();
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )
    .into_ret()
    .f64();
    let bound = e.mem.u32(this + DISTANCE_UPPER_BOUND);
    e.mem
        .set_u32(value, x87_store32(x87_sub(x87_m32(bound), length)));
    let bound = x87_quiet_bits(e.mem.u32(this + DISTANCE_UPPER_BOUND));
    typed_call!(
        crate::game_update::FAMILY,
        0x0053_30e0,
        crate::game_update::image_space::clamp(
            e,
            crate::word_as(value),
            crate::word_as(x87_store32(0.0)),
            crate::word_as(bound)
        )
    );
}

// Typed from 006a9f60
/// `NavMeshSearchHide::SetNodeData`. The heuristic is the bound less the distance to the avoided
/// centre, kept within `0..=bound`.
pub fn navmesh_search_hide_set_node_data(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    navmesh: u32,
    triangle: u32,
) {
    let base = this.addr();
    let node = node.addr();
    e.with_stack(0x20, |e, locals| {
        let ebp = locals.addr() + 0x20;
        e.mem.set_u32(node + 8, navmesh);
        e.mem.set_u16(node + 0xc, triangle as u16);
        let center = ebp - 0xc;
        typed_call!(
            crate::pathing::FAMILY,
            0x0055_8220,
            crate::pathing::navmesh::center(
                e,
                crate::word_as(navmesh),
                crate::word_as(center),
                crate::word_as(triangle & 0xffff)
            )
        );
        for i in 0..3 {
            let word = x87_quiet_bits(e.mem.u32(center + 4 * i));
            e.mem.set_u32(node + 0x10 + 4 * i, word);
        }
        bounded_distance(e, base, center, ebp - 0x1c, ebp - 0x10);
        let heuristic = x87_quiet_bits(e.mem.u32(ebp - 0x10));
        e.mem.set_u32(node + 4, heuristic);
    });
}

// Typed from 006a9d80
/// Starts a hide search from the request and the start node; true when it found a place.
pub fn fn_006a9d80(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    start: Ptr,
    first: u32,
    second: u32,
) -> bool {
    let base = this.addr();
    e.with_stack(0x58, |e, locals| {
        let ebp = locals.addr() + 0x58;
        e.mem.set_u32(base + CURRENT_REQUEST, request);
        e.mem.set_u32(base + CURRENT_HIDE_REQUEST, request);
        copy_words(e, base + HIDE_START_NODE, start.addr(), 5);
        let location = typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(request))
        )
        .addr();
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(location),
                crate::word_as(ebp - 0x3c)
            )
        );
        copy_words(e, base + AVOID_NODE_CENTER, ORIGIN_011F426C, 3);
        e.mem.set_u32(base + DISTANCE_UPPER_BOUND, x87_store32(0.0));
        let hide_request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_e390,
            crate::pathing::search::first_word_at_94(e, crate::word_as(hide_request))
        )
        .into_ret()
        .u32()
            != 0
        {
            let hide_request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
            let nodes = typed_call!(
                crate::pathing::FAMILY,
                0x0069_e390,
                crate::pathing::search::first_word_at_94(e, crate::word_as(hide_request))
            )
            .into_ret()
            .u32();
            let radius = typed_call!(
                crate::pathing::FAMILY,
                0x006d_c9f0,
                crate::pathing::weighted_point::fn_006dc9f0(
                    e,
                    crate::word_as(nodes),
                    crate::word_as(ebp - 0x3c),
                    crate::word_as(base + AVOID_NODE_CENTER)
                )
            )
            .into_ret()
            .f64();
            e.mem
                .set_u32(base + DISTANCE_UPPER_BOUND, x87_store32(radius));
        }
        let data = ebp - 0x30;
        let navmesh = e.mem.u32(start.addr());
        e.mem.set_u32(data, navmesh);
        let triangle = e.mem.u16(start.addr() + 4);
        e.mem.set_u16(data + 4, triangle);
        let center = ebp - 0xc;
        typed_call!(
            crate::pathing::FAMILY,
            0x0055_8220,
            crate::pathing::navmesh::center(
                e,
                crate::word_as(navmesh),
                crate::word_as(center),
                crate::word_as(u32::from(e.mem.u16(data + 4)))
            )
        );
        for i in 0..3 {
            let word = x87_quiet_bits(e.mem.u32(center + 4 * i));
            e.mem.set_u32(data + 8 + 4 * i, word);
        }
        let node_center = typed_call!(
            crate::pathing::FAMILY,
            0x006a_6eb0,
            crate::pathing::search::location_center(
                e,
                crate::word_as(data),
                crate::word_as(ebp - 0x48)
            )
        )
        .addr();
        bounded_distance(e, base, node_center, ebp - 0x1c, ebp - 0x10);
        let heuristic = x87_quiet_bits(e.mem.u32(ebp - 0x10));
        let navmesh = e.mem.u32(data);
        let triangle = u32::from(e.mem.u16(data + 4));
        let key = typed_call!(
            crate::pathing::FAMILY,
            0x006a_94f0,
            crate::pathing::search::node_key(
                e,
                crate::word_as(this),
                crate::word_as(navmesh),
                crate::word_as(triangle)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_7c90,
            crate::pathing::navmesh_search::add_start_node(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(data),
                crate::word_as(heuristic)
            )
        );
        let hide_request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
        let threat = typed_call!(
            crate::ai::FAMILY,
            0x0098_4230,
            crate::ai::fields::run_member_address_at_b0(e, crate::word_as(hide_request))
        )
        .addr();
        let position = typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(threat),
                crate::word_as(ebp - 0x54)
            )
        )
        .addr();
        copy_words(e, base + THREAT_LOCATION, position, 3);
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_7d60,
            crate::pathing::navmesh_search::search(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(first))
        )
        .into_ret()
        .u8()
            == 0
    })
}

/// One edge `edge` of `006aa000`; adds a connection unless the edge is
/// skipped.
fn hide_connection(e: &mut Engine, this: u32, ebp: u32, node: u32, connections: u32, edge: u32) {
    let navmesh = e.mem.u32(node + 8);
    let triangle = u32::from(e.mem.u16(node + 0xc));
    let next_navmesh = ebp - 0x28;
    let next_triangle = ebp - 0x20;
    let next_edge = ebp - 0x24;
    let matched = typed_call!(
        crate::pathing::FAMILY,
        0x0068_f460,
        crate::pathing::navmesh::matching_edge(
            e,
            crate::word_as(navmesh),
            crate::word_as(triangle),
            crate::word_as(edge),
            crate::word_as(next_navmesh),
            crate::word_as(next_triangle),
            crate::word_as(next_edge)
        )
    )
    .into_ret()
    .u8();
    if matched == 0 {
        return;
    }
    let navmesh = e.mem.u32(node + 8);
    let triangle = u32::from(e.mem.u16(node + 0xc));
    let info = typed_call!(
        crate::pathing::FAMILY,
        0x0068_f230,
        crate::pathing::navmesh::edge_info(
            e,
            crate::word_as(navmesh),
            crate::word_as(triangle),
            crate::word_as(edge)
        )
    )
    .into_ret()
    .u32();
    if info != 0 && e.mem.u32(info) == 1 {
        return;
    }
    e.mem.set_u32(ebp - 0x70, x87_store32(1.0));
    let record = typed_call!(
        crate::pathing::FAMILY,
        0x0055_82f0,
        crate::pathing::navmesh::triangle(
            e,
            crate::word_as(e.mem.u32(next_navmesh)),
            crate::word_as(u32::from(e.mem.u16(next_triangle)))
        )
    )
    .addr();
    if typed_call!(
        crate::pathing::FAMILY,
        0x0069_1140,
        crate::pathing::navmesh::has_flags(e, crate::word_as(record), crate::word_as(0x1000u32))
    )
    .into_ret()
    .u8()
        != 0
    {
        let request = e.mem.u32(this + CURRENT_HIDE_REQUEST);
        if typed_call!(
            crate::interface::FAMILY,
            0x0073_cb80,
            crate::interface::caravan_menu::fn_0073cb80(e, crate::word_as(request))
        )
        .into_ret()
        .u8()
            != 0
        {
            return;
        }
        let info = typed_call!(
            crate::pathing::FAMILY,
            0x0069_9af0,
            crate::pathing::navmesh_util_doors::nav_mesh_get_closed_door_info_for_triangle(
                e,
                crate::word_as(e.mem.u32(next_navmesh)),
                crate::word_as(u32::from(e.mem.u16(next_triangle)))
            )
        )
        .addr();
        let door = e.mem.u32(info);
        e.mem.set_u32(ebp - 0x7c, door);
        let lock = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(door))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(ebp - 0x78, lock);
        if lock != 0 {
            let temp_lock = ebp - 0x9c;
            typed_call!(
                crate::door_lock::FAMILY,
                0x0050_1d20,
                crate::door_lock::door_lock_door_lock(
                    e,
                    crate::word_as(temp_lock),
                    crate::word_as(lock)
                )
            );
            let request = e.mem.u32(this + CURRENT_REQUEST);
            let actor = typed_call!(
                crate::pathing::FAMILY,
                0x006c_9900,
                crate::pathing::search::at_5c(e, crate::word_as(request))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(ebp - 0x80, actor);
            let can = typed_call!(
                crate::door_lock::FAMILY,
                0x0050_2450,
                crate::door_lock::door_lock_can_actor_unlock_door_lock(
                    e,
                    crate::word_as(temp_lock),
                    crate::word_as(actor),
                    crate::word_as(lock),
                    crate::word_as(ebp - 0x81)
                )
            )
            .into_ret()
            .u8();
            if can == 0 {
                typed_call!(
                    crate::door_lock::FAMILY,
                    0x0050_1e50,
                    crate::door_lock::door_lock_destructor(e, crate::word_as(temp_lock))
                );
                return;
            }
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, lock));
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_8000,
                crate::forms::operations::tes_object_door_is_minimal_use(e, crate::word_as(form))
            )
            .into_ret()
            .u8()
                != 0
            {
                let factor = x87_quiet_bits(e.global::<u32>(DOOR_COST));
                e.mem.set_u32(ebp - 0x70, factor);
            }
            typed_call!(
                crate::door_lock::FAMILY,
                0x0050_1e50,
                crate::door_lock::door_lock_destructor(e, crate::word_as(temp_lock))
            );
        }
    }
    let request = e.mem.u32(this + CURRENT_HIDE_REQUEST);
    let limit = typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(request))
    )
    .into_ret()
    .f64();
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011D6EF0))
    )
    .into_ret()
    .u32();
    if x87_load32(e.mem.u32(setting)) < limit {
        let record = typed_call!(
            crate::pathing::FAMILY,
            0x0055_82f0,
            crate::pathing::navmesh::triangle(
                e,
                crate::word_as(e.mem.u32(next_navmesh)),
                crate::word_as(u32::from(e.mem.u16(next_triangle)))
            )
        )
        .addr();
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_1140,
            crate::pathing::navmesh::has_flags(e, crate::word_as(record), crate::word_as(0x10u32))
        )
        .into_ret()
        .u8()
            != 0
        {
            return;
        }
    }
    let center = ebp - 0x4c;
    typed_call!(
        crate::pathing::FAMILY,
        0x0055_8220,
        crate::pathing::navmesh::center(
            e,
            crate::word_as(e.mem.u32(next_navmesh)),
            crate::word_as(center),
            crate::word_as(u32::from(e.mem.u16(next_triangle)))
        )
    );
    let step = ebp - 0x38;
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(center),
            crate::word_as(step),
            crate::word_as(ebp - 0x18)
        )
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, crate::word_as(step))
    )
    .into_ret()
    .f64();
    let cost = x87_mul(length, x87_m32(e.mem.u32(ebp - 0x70)));
    let cost = x87_add(cost, x87_m32(e.mem.u32(node)));
    e.mem.set_u32(ebp - 0x58, x87_store32(cost));
    e.mem.set_u32(ebp - 0x40, x87_store32(0.0));
    let request = e.mem.u32(this + CURRENT_HIDE_REQUEST);
    if typed_call!(
        crate::pathing::FAMILY,
        0x0069_e390,
        crate::pathing::search::first_word_at_94(e, crate::word_as(request))
    )
    .into_ret()
    .u32()
        != 0
    {
        let request = e.mem.u32(this + CURRENT_HIDE_REQUEST);
        let nodes = typed_call!(
            crate::pathing::FAMILY,
            0x0069_e390,
            crate::pathing::search::first_word_at_94(e, crate::word_as(request))
        )
        .into_ret()
        .u32();
        let avoid = typed_call!(
            crate::pathing::FAMILY,
            0x006d_c990,
            crate::pathing::avoid_node::array_cost_for_point(
                e,
                crate::word_as(nodes),
                crate::word_as(center)
            )
        )
        .into_ret()
        .f64();
        e.mem.set_u32(ebp - 0x40, x87_store32(avoid));
    }
    let threat = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(center),
            crate::word_as(ebp - 0xc4),
            crate::word_as(this + THREAT_LOCATION)
        )
    )
    .addr();
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, crate::word_as(threat))
    )
    .into_ret()
    .f64();
    e.mem.set_u32(ebp - 0x6c, x87_store32(distance));
    let range: f64 = e.global(THREAT_RANGE);
    let near = x87_sub(1.0, x87_div(x87_load32(e.mem.u32(ebp - 0x6c)), range));
    e.mem.set_u32(ebp - 0x74, x87_store32(near));
    let near = x87_quiet_bits(e.mem.u32(ebp - 0x74));
    let term = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(near),
            crate::word_as(x87_store32(0.0))
        )
    )
    .into_ret()
    .f64();
    e.mem.set_u32(
        ebp - 0x40,
        x87_store32(x87_add(term, x87_m32(e.mem.u32(ebp - 0x40)))),
    );
    let away = ebp - 0x64;
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(this + THREAT_LOCATION),
            crate::word_as(away),
            crate::word_as(ebp - 0x18)
        )
    );
    let dot = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, away, step))
        .into_ret()
        .f64();
    e.mem.set_u32(ebp - 0x3c, x87_store32(dot));
    let away_length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(away))
    )
    .into_ret()
    .f64();
    e.mem.set_u32(ebp - 0x50, x87_store32(away_length));
    let step_length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(step))
    )
    .into_ret()
    .f64();
    e.mem.set_u32(ebp - 0x2c, x87_store32(step_length));
    let zero: f64 = e.global(ZERO);
    if x87_load32(e.mem.u32(ebp - 0x50)) == zero || x87_load32(e.mem.u32(ebp - 0x2c)) == zero {
        e.mem.set_u32(ebp - 0x3c, x87_store32(0.0));
    } else {
        let product = x87_mul(
            x87_load32(e.mem.u32(ebp - 0x50)),
            x87_m32(e.mem.u32(ebp - 0x2c)),
        );
        let cosine = x87_div(x87_m32(e.mem.u32(ebp - 0x3c)), product);
        e.mem.set_u32(ebp - 0x3c, x87_store32(cosine));
    }
    let cosine = x87_quiet_bits(e.mem.u32(ebp - 0x3c));
    let term = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(cosine),
            crate::word_as(x87_store32(0.0))
        )
    )
    .into_ret()
    .f64();
    e.mem.set_u32(
        ebp - 0x40,
        x87_store32(x87_add(term, x87_m32(e.mem.u32(ebp - 0x40)))),
    );
    let factor = x87_add(x87_load32(e.mem.u32(ebp - 0x40)), 1.0);
    let total = x87_mul(factor, x87_m32(e.mem.u32(ebp - 0x58)));
    e.mem.set_u32(ebp - 0x58, x87_store32(total));
    let cost = x87_quiet_bits(e.mem.u32(ebp - 0x58));
    let next = ebp - 0x54;
    let key = typed_call!(
        crate::pathing::FAMILY,
        0x006a_94f0,
        crate::pathing::search::node_key(
            e,
            crate::word_as(this),
            crate::word_as(e.mem.u32(next_navmesh)),
            crate::word_as(u32::from(e.mem.u16(next_triangle)))
        )
    )
    .into_ret()
    .u32();
    match typed_call!(
        crate::pathing::FAMILY,
        0x006a_7e00,
        crate::pathing::navmesh_search::get_or_create_node(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(cost),
            crate::word_as(next)
        )
    )
    .into_ret()
    .u32()
    {
        0 => {
            let new_node = e.mem.u32(next);
            typed_call!(
                crate::pathing::FAMILY,
                0x006a_9f60,
                crate::pathing::search_hide::navmesh_search_hide_set_node_data(
                    e,
                    crate::word_as(Ptr::<()>::new(this)),
                    crate::word_as(Ptr::<()>::new(new_node)),
                    crate::word_as(e.mem.u32(next_navmesh)),
                    crate::word_as(u32::from(e.mem.u16(next_triangle)))
                )
            );
        }
        1 => {}
        _ => return,
    }
    let new_node = e.mem.u32(next);
    let navmesh = e.mem.u32(node + 8);
    e.mem.set_u32(new_node + 0x1c, navmesh);
    let triangle = e.mem.u16(node + 0xc);
    e.mem.set_u16(new_node + 0x20, triangle);
    e.mem.set_u32(new_node + 0x24, edge);
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(connections),
            crate::word_as(next)
        )
    );
}

// Typed from 006aa000
/// `NavMeshSearchHide::GetNodeConnections`. A step costs its length, more near the threat, towards
/// it and near avoided places.
pub fn navmesh_search_hide_get_node_connections(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    connections: Ptr,
) -> bool {
    let base = this.addr();
    let node = node.addr();
    e.with_stack(0xd8, |e, locals| {
        let ebp = locals.addr() + 0xd8;
        let position = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, node)) != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006a_6eb0,
                crate::pathing::search::location_center(
                    e,
                    crate::word_as(node + 8),
                    crate::word_as(ebp - 0xac)
                )
            )
            .addr()
        } else {
            let request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
            let location = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(request))
            )
            .addr();
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(location),
                    crate::word_as(ebp - 0xb8)
                )
            )
            .addr()
        };
        copy_words(e, ebp - 0x18, position, 3);
        let mut edge = 0i32;
        while edge < 3 {
            hide_connection(e, base, ebp, node, connections.addr(), edge as u32);
            edge = edge.wrapping_add(1);
        }
        true
    })
}

// Typed from 006aa470
/// `NavMeshSearchHide::IsGoalNode`: cover on a side that faces away from the threat, at least the
/// request's distance from it.
pub fn navmesh_search_hide_is_goal_node(e: &mut Engine, this: Ptr, node: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(0x50, |e, locals| {
        let ebp = locals.addr() + 0x50;
        let data = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        let triangle = typed_call!(
            crate::pathing::FAMILY,
            0x006a_78d0,
            crate::pathing::navmesh::referenced_triangle(e, crate::word_as(data))
        )
        .addr();
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_0770,
            crate::pathing::triangle::has_cover_flags(e, crate::word_as(triangle))
        )
        .into_ret()
        .u8()
            == 0
        {
            return false;
        }
        let center = ebp - 0x18;
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_6eb0,
            crate::pathing::search::location_center(
                e,
                crate::word_as(node.addr() + 8),
                crate::word_as(center)
            )
        );
        let threat = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(base + THREAT_LOCATION),
                crate::word_as(ebp - 0x48),
                crate::word_as(center)
            )
        )
        .addr();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(threat))
        )
        .into_ret()
        .f64();
        e.mem.set_u32(ebp - 0x2c, x87_store32(distance));
        let request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
        let limit = typed_call!(
            crate::ai::FAMILY,
            0x0088_5bd0,
            crate::ai::actor_p2_speed::float_d8(e, crate::word_as(request))
        )
        .into_ret()
        .f64();
        if x87_load32(e.mem.u32(ebp - 0x2c)) < limit {
            return false;
        }
        let navmesh = e.mem.u32(data);
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_5b30,
            crate::pathing::navmeshrender::triangle_vertices(
                e,
                crate::word_as(triangle),
                crate::word_as(ebp - 0x3c),
                crate::word_as(ebp - 0xc),
                crate::word_as(ebp - 0x20)
            )
        );
        let result = ebp - 0x38;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, result));
        let third = typed_call!(
            crate::pathing::FAMILY,
            0x0068_f0a0,
            crate::pathing::navmesh::vertex_point(
                e,
                crate::word_as(navmesh),
                crate::word_as(u32::from(e.mem.u16(ebp - 0x20)))
            )
        )
        .addr();
        let second = typed_call!(
            crate::pathing::FAMILY,
            0x0068_f0a0,
            crate::pathing::navmesh::vertex_point(
                e,
                crate::word_as(navmesh),
                crate::word_as(u32::from(e.mem.u16(ebp - 0xc)))
            )
        )
        .addr();
        let first = typed_call!(
            crate::pathing::FAMILY,
            0x0068_f0a0,
            crate::pathing::navmesh::vertex_point(
                e,
                crate::word_as(navmesh),
                crate::word_as(u32::from(e.mem.u16(ebp - 0x3c)))
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_9790,
            crate::pathing::geometry::barycentric_copied(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(base + THREAT_LOCATION),
                crate::word_as(result)
            )
        );
        let zero: f64 = e.global(ZERO);
        let facing = (x87_load32(e.mem.u32(result)) < zero
            && typed_call!(
                crate::pathing::FAMILY,
                0x0069_8030,
                crate::pathing::mesh_util::packed_edge_bits(
                    e,
                    crate::word_as(triangle),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u16()
                != 0)
            || (x87_load32(e.mem.u32(result + 8)) < zero
                && typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_8030,
                    crate::pathing::mesh_util::packed_edge_bits(
                        e,
                        crate::word_as(triangle),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u16()
                    != 0);
        if !facing {
            return false;
        }
        e.mem.set_u32(ebp - 0x28, x87_store32(0.0));
        let request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_e390,
            crate::pathing::search::first_word_at_94(e, crate::word_as(request))
        )
        .into_ret()
        .u32()
            != 0
        {
            let request = e.mem.u32(base + CURRENT_HIDE_REQUEST);
            let nodes = typed_call!(
                crate::pathing::FAMILY,
                0x0069_e390,
                crate::pathing::search::first_word_at_94(e, crate::word_as(request))
            )
            .into_ret()
            .u32();
            let cost = typed_call!(
                crate::pathing::FAMILY,
                0x006d_c990,
                crate::pathing::avoid_node::array_cost_for_point(
                    e,
                    crate::word_as(nodes),
                    crate::word_as(center)
                )
            )
            .into_ret()
            .f64();
            e.mem.set_u32(ebp - 0x28, x87_store32(cost));
        }
        x87_load32(e.mem.u32(ebp - 0x28)) <= zero
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006a_9d80, fn_006a9d80(Ptr, u32, Ptr, u32, u32) -> bool),
        entry!(
            0x006a_9f60,
            navmesh_search_hide_set_node_data(Ptr, Ptr, u32, u32)
        ),
        entry!(0x006a_a000, navmesh_search_hide_get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006a_a470, navmesh_search_hide_is_goal_node(Ptr, Ptr) -> bool),
    ]
}
