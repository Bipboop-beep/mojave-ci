//! `NiCollision` startup/shutdown (`00e98ff0`, `00e99260`, `00e99300`), pick record pool
//! (`00e99330`), scene-graph pick traversal (`00e9c490`, `00e9c680`, `00e9c6f0`), ray-bound test
//! (`00eada70`) and oriented box fit from points (`00eadf30`).

use super::bv_common::{
    class_chain_contains, copy_point, copy_words, dbl, load_r, spill_r, store_r, use_x87,
    HALF_DOUBLE, MEMORY_ALLOCATE, MEMORY_MANAGER,
};
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{crt, dispatch, draw_f, geometry, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Startup/shutdown globals and loader registration addresses.
const SDM_USE_COUNT: u32 = 0x0126_fa60;
const OBJECTS_BUILT: u32 = 0x0126_fa5c;
const SDM_EXIT_HANDLER: u32 = 0x00e9_8ff0;
const SDM_EXIT_HANDLER_ARGUMENT: u32 = 0x00e9_9260;
const NI_COLLISION_DATA_CLASS_NAME: u32 = 0x0109_b0e8;
const NI_COLLISION_DATA_CREATE: u32 = 0x00ea_d090;

/// Pick RTTI records, flags and float constants.
const PICK_TRISTRIPS_CLASS_FLAG: u32 = 0x0126_fa65;
const PICK_TRISHAPE_CLASS_FLAG: u32 = 0x0126_fa64;
const PICK_TRISTRIPS_RTTI: u32 = 0x011f_4a48;
const PICK_TRISHAPE_RTTI: u32 = 0x011f_5f64;
const SWITCH_NODE_RTTI: u32 = 0x011f_5eb4;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const DEFAULT_SPHERE: u32 = 0x011f_4288;
const ZERO_MATRIX: u32 = 0x011f_4248;
const SMALLEST_EXTENT: u32 = 0x0101_e2bc;

const FUNCTION_GLOBALS: [(u32, u32); 6] = [
    (0x0126_fa80, 0x00ea_7490),
    (0x0126_fa84, 0x00ea_04b0),
    (0x0126_fa90, 0x00e9_e780),
    (0x0126_fa88, 0x00ea_cb00),
    (0x0126_fa7c, 0x00ea_c170),
    (0x0126_fa8c, 0x00e9_efe0),
];

const FIRST_OBJECT: [(u32, u32); 36] = [
    (0x0, 0x00ea_b9d0),
    (0x4, 0x0000_0000),
    (0x8, 0x0000_0000),
    (0xc, 0x0000_0000),
    (0x10, 0x0000_0000),
    (0x14, 0x0000_0000),
    (0x18, 0x00ea_7530),
    (0x1c, 0x00ea_0ad0),
    (0x20, 0x00ea_2030),
    (0x24, 0x0000_0000),
    (0x28, 0x0000_0000),
    (0x2c, 0x0000_0000),
    (0x30, 0x00e9_f620),
    (0x34, 0x0000_0000),
    (0x38, 0x00e9_f760),
    (0x3c, 0x0000_0000),
    (0x40, 0x0000_0000),
    (0x44, 0x0000_0000),
    (0x48, 0x0000_0000),
    (0x4c, 0x0000_0000),
    (0x50, 0x0000_0000),
    (0x54, 0x0000_0000),
    (0x58, 0x0000_0000),
    (0x5c, 0x0000_0000),
    (0x60, 0x00e9_e980),
    (0x64, 0x00e9_e980),
    (0x68, 0x00e9_e980),
    (0x6c, 0x0000_0000),
    (0x70, 0x00e9_e9e0),
    (0x74, 0x00e9_e980),
    (0x78, 0x00e9_cd10),
    (0x7c, 0x00e9_cde0),
    (0x80, 0x00e9_cf50),
    (0x84, 0x0000_0000),
    (0x88, 0x0000_0000),
    (0x8c, 0x00e9_d070),
];

const SECOND_OBJECT: [(u32, u32); 36] = [
    (0x0, 0x00ea_bb20),
    (0x4, 0x0000_0000),
    (0x8, 0x0000_0000),
    (0xc, 0x0000_0000),
    (0x10, 0x0000_0000),
    (0x14, 0x0000_0000),
    (0x18, 0x00ea_3950),
    (0x1c, 0x00ea_7d40),
    (0x20, 0x00ea_3c50),
    (0x24, 0x0000_0000),
    (0x28, 0x0000_0000),
    (0x2c, 0x0000_0000),
    (0x30, 0x00e9_f400),
    (0x34, 0x0000_0000),
    (0x38, 0x00e9_f510),
    (0x3c, 0x0000_0000),
    (0x40, 0x0000_0000),
    (0x44, 0x0000_0000),
    (0x48, 0x0000_0000),
    (0x4c, 0x0000_0000),
    (0x50, 0x0000_0000),
    (0x54, 0x0000_0000),
    (0x58, 0x0000_0000),
    (0x5c, 0x0000_0000),
    (0x60, 0x00e9_eae0),
    (0x64, 0x00e9_eae0),
    (0x68, 0x00e9_eae0),
    (0x6c, 0x00e9_eae0),
    (0x70, 0x00e9_eb60),
    (0x74, 0x00e9_eae0),
    (0x78, 0x00e9_d2c0),
    (0x7c, 0x00e9_d540),
    (0x80, 0x00e9_da30),
    (0x84, 0x0000_0000),
    (0x88, 0x0000_0000),
    (0x8c, 0x00e9_dfa0),
];

const THIRD_OBJECT: [(u32, u32); 6] = [
    (0x0, 0x00ea_c240),
    (0x4, 0x00ea_2190),
    (0x8, 0x00e9_f8c0),
    (0xc, 0x0000_0000),
    (0x10, 0x00e9_ea70),
    (0x14, 0x00e9_d150),
];

const FOURTH_OBJECT: [(u32, u32); 6] = [
    (0x0, 0x00ea_c3f0),
    (0x4, 0x00ea_3d60),
    (0x8, 0x00e9_fdc0),
    (0xc, 0x0000_0000),
    (0x10, 0x00e9_ec10),
    (0x14, 0x00e9_e2c0),
];

const LAST_GLOBALS: [(u32, u32); 3] = [
    (0x0126_faa4, 0x00e9_c7d0),
    (0x0126_faa8, 0x00e9_c800),
    (0x0126_faac, 0x00e9_c850),
];

const OBJECT_GLOBALS: [u32; 4] = [0x0126_fa94, 0x0126_fa98, 0x0126_fa9c, 0x0126_faa0];

fn make_dispatch_table(e: &mut Engine, size: u32, words: &[(u32, u32)]) -> u32 {
    let block = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, size)
    )
    .addr();
    for &(offset, value) in words {
        e.mem.set_u32(block.wrapping_add(offset), value);
    }
    block
}

// Typed from 00e99300
/// `NiCollisionSDM::NiCollisionSDM`: registers startup/shutdown once on first increment.
pub fn sdm_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let count = e.mem.u32(SDM_USE_COUNT);
    e.mem.set_u32(SDM_USE_COUNT, count.wrapping_add(1));
    if count == 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_2080,
            crt::ni_system::register_startup(e, SDM_EXIT_HANDLER, SDM_EXIT_HANDLER_ARGUMENT)
        );
    }
    this
}

// Typed from 00e98ff0
/// `NiCollisionSDM::Init`: registers `NiCollisionData` loader and populates BV dispatch tables.
pub fn sdm_init(e: &mut Engine) {
    if e.mem.u8(OBJECTS_BUILT) != 0 {
        return;
    }
    e.mem.set_u8(OBJECTS_BUILT, 1);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4900,
        crate::nimain::stream::register_loader(
            e,
            NI_COLLISION_DATA_CLASS_NAME,
            NI_COLLISION_DATA_CREATE
        )
    );
    for (address, function) in FUNCTION_GLOBALS {
        e.mem.set_u32(address, function);
    }
    let first = make_dispatch_table(e, 0x90, &FIRST_OBJECT);
    let second = make_dispatch_table(e, 0x90, &SECOND_OBJECT);
    let third = make_dispatch_table(e, 0x18, &THIRD_OBJECT);
    let fourth = make_dispatch_table(e, 0x18, &FOURTH_OBJECT);
    e.mem.set_u32(0x0126_fa98, second);
    e.mem.set_u32(0x0126_fa94, first);
    e.mem.set_u32(0x0126_fa9c, third);
    e.mem.set_u32(0x0126_faa0, fourth);
    for (address, function) in LAST_GLOBALS {
        e.mem.set_u32(address, function);
    }
}

// Typed from 00e99260
/// `NiCollisionSDM::Shutdown`: unregisters `NiCollisionData` loader and frees dispatch tables.
pub fn sdm_shutdown(e: &mut Engine) {
    if e.mem.u8(OBJECTS_BUILT) == 0 {
        return;
    }
    e.mem.set_u8(OBJECTS_BUILT, 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3520,
        crate::nimain::stream::unregister_loader(e, NI_COLLISION_DATA_CLASS_NAME)
    );
    let first = e.mem.u32(OBJECT_GLOBALS[0]);
    for (address, _) in FUNCTION_GLOBALS {
        e.mem.set_u32(address, 0);
    }
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(first))
    );
    for &address in &OBJECT_GLOBALS[1..] {
        let block = e.mem.u32(address);
        typed_call!(
            dispatch::FAMILY,
            0x00aa_10f0,
            dispatch::object_callbacks::release(e, Ptr::new(block))
        );
    }
    for address in OBJECT_GLOBALS {
        e.mem.set_u32(address, 0);
    }
    for (address, _) in LAST_GLOBALS {
        e.mem.set_u32(address, 0);
    }
}

// Typed from 00e99330
/// `NiPick::Results::Add`: reuses an existing pooled `NiPick::Record` or allocates a new 0x44-byte
/// one, initializes its fields, and returns it.
pub fn pick_record_add(e: &mut Engine, this: u32, value: u32) -> u32 {
    let length = u32::from(e.mem.u16(this + 0xa));
    let handed_out = e.mem.u32(this + 0x10);
    if handed_out < length {
        let array = e.mem.u32(this + 0x4);
        let element = e.mem.u32(array.wrapping_add(handed_out.wrapping_mul(4)));
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00e9_8aa0,
            crate::collision::unplaced_b_g5::pick_record_set_primary(
                e,
                crate::word_as(element),
                crate::word_as(value)
            )
        );
        let count = e.mem.u32(this + 0x10);
        e.mem.set_u32(this + 0x10, count.wrapping_add(1));
        return element;
    }
    let element = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x44u32])
        .u32();
    if element != 0 {
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + 0x4, 0);
        for offset in [0x34, 0x38, 0x3c, 0x40] {
            e.mem.set_u32(element + offset, 0);
        }
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00e9_8aa0,
            crate::collision::unplaced_b_g5::pick_record_set_primary(
                e,
                crate::word_as(element),
                crate::word_as(value)
            )
        );
    }
    let capacity = u32::from(e.mem.u16(this + 0x8));
    let length = u32::from(e.mem.u16(this + 0xa));
    if length >= capacity {
        let step = u32::from(e.mem.u16(this + 0xe));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a9_0180,
            crate::nimain::old_screen_space::element_array_set_size(
                e,
                crate::word_as(this),
                crate::word_as(step + length)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        typed_call!(
            scene::FAMILY,
            0x00ba_3aa0,
            scene::frame::texture_array_set_at(e, Ptr::new(this), length, slot)
        );
    });
    let count = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0x10, count.wrapping_add(1));
    element
}

#[inline]
fn pick_is_done(e: &Engine, pick: u32) -> bool {
    e.mem.u32(pick) == 1 && e.mem.u32(pick + 4) == 1 && e.mem.u32(pick + 0x28) != 0
}

// Typed from 00e9c490
/// `NiPick::FindIntersections` recursive dispatch for one `NiAVObject`.
pub fn pick_object(e: &mut Engine, origin: Ptr, direction: Ptr, pick: Ptr, object: Ptr) -> bool {
    if object.is_null() {
        return false;
    }
    let p = pick.addr();
    let o = object.addr();
    if e.mem.u8(p + 0x11) != 0 && e.mem.u8(o + 0x30) & 1 != 0 {
        return false;
    }
    let node = e.vcall(o, 0xc, &args![]).u32();
    if node != 0 && (e.mem.u32(node + 0x30) >> 21) & 1 != 0 {
        return false;
    }
    let hit = typed_call!(
        FAMILY,
        0x00ea_da70,
        ray_hits_bound(e, object, origin, direction)
    );
    if !hit && !(node != 0 && (e.mem.u32(node + 0x30) >> 13) & 1 != 0) {
        return false;
    }
    if node != 0 {
        return typed_call!(
            FAMILY,
            0x00e9_c6f0,
            pick_node(e, origin, direction, pick, object)
        );
    }
    if e.vcall(o, 0x1c, &args![]).u32() != 0 {
        return typed_call!(
            geometry::FAMILY,
            0x00e9_b4f0,
            geometry::pick::pick_geometry(e, origin, direction, pick, object)
        );
    }
    let first_class = e.mem.u8(PICK_TRISTRIPS_CLASS_FLAG) != 0
        && typed_call!(
            draw_f::FAMILY,
            0x0043_b300,
            draw_f::helpers::is_kind_of(e, PICK_TRISTRIPS_RTTI, object)
        );
    let second_class = !first_class
        && e.mem.u8(PICK_TRISHAPE_CLASS_FLAG) != 0
        && typed_call!(
            draw_f::FAMILY,
            0x0043_b300,
            draw_f::helpers::is_kind_of(e, PICK_TRISHAPE_RTTI, object)
        );
    if !first_class && !second_class {
        return false;
    }
    e.with_stack(0x18, |e, locals| {
        let offset = locals.addr();
        let sum = offset + 0xc;
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                Ptr::new(o.wrapping_add(0x8c)),
                Ptr::new(offset),
                Ptr::new(origin.addr())
            )
        );
        let along = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, direction.addr(), offset)
        );
        if f64::from(along) < f64::from(e.mem.f32(ZERO_FLOAT)) {
            return false;
        }
        if first_class {
            let length = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            )
            .to_bits();
            let record = typed_call!(FAMILY, 0x00e9_9330, pick_record_add(e, p + 0x18, o));
            e.mem
                .set_u32(record.wrapping_add(0x14), x87_quiet_bits(length));
            return false;
        }
        let record = typed_call!(FAMILY, 0x00e9_9330, pick_record_add(e, p + 0x18, o));
        let length = x87_quiet_bits(
            typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            )
            .to_bits(),
        );
        e.mem.set_u32(record.wrapping_add(0x14), length);
        if e.mem.u32(p + 8) == 1 {
            let scaled = typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(
                    e,
                    Ptr::new(direction.addr()),
                    Ptr::new(offset),
                    f32::from_bits(length)
                )
            );
            let point = typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(e, Ptr::new(origin.addr()), Ptr::new(sum), scaled)
            )
            .addr();
            copy_point(e, record.wrapping_add(8), point);
        }
        false
    })
}

// Typed from 00e9c680
/// `NiPick::FindIntersections` for an `NiSwitchNode`.
pub fn pick_switch_node(e: &mut Engine, origin: Ptr, direction: Ptr, pick: Ptr, node: Ptr) -> bool {
    let n = node.addr();
    let index = e.mem.u32(n + 0xb0) as i32;
    if index < 0 {
        return false;
    }
    if pick_is_done(e, pick.addr()) {
        return true;
    }
    if index >= i32::from(e.mem.u16(n + 0xa6)) {
        return false;
    }
    let children = e.mem.u32(n + 0xa0);
    let child = e
        .mem
        .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
    if child == 0 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x00e9_c490,
        pick_object(e, origin, direction, pick, Ptr::new(child))
    )
}

// Typed from 00e9c6f0
/// `NiPick::FindIntersections` for an `NiNode`.
pub fn pick_node(e: &mut Engine, origin: Ptr, direction: Ptr, pick: Ptr, node: Ptr) -> bool {
    let p = pick.addr();
    if e.mem.u32(p + 8) == 0 && e.mem.u32(p) == 1 {
        typed_call!(
            FAMILY,
            0x00e9_9330,
            pick_record_add(e, p + 0x18, node.addr())
        );
        return true;
    }
    let n = node.addr();
    if n != 0 && class_chain_contains(e, n, SWITCH_NODE_RTTI) {
        return typed_call!(
            FAMILY,
            0x00e9_c680,
            pick_switch_node(e, origin, direction, pick, node)
        );
    }
    let mut found = false;
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(n.wrapping_add(0xa6))) {
        if pick_is_done(e, p) {
            return true;
        }
        let children = e.mem.u32(n.wrapping_add(0xa0));
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        if child != 0
            && typed_call!(
                FAMILY,
                0x00e9_c490,
                pick_object(e, origin, direction, pick, Ptr::new(child))
            )
        {
            found = true;
        }
        index += 1;
    }
    found
}

fn ray_hits_bound_in<R: Real>(e: &Engine, holder: Ptr, point: Ptr, direction: Ptr) -> bool {
    let mut sphere = e.mem.u32(holder.addr() + 0x20);
    if sphere == 0 {
        sphere = DEFAULT_SPHERE;
    }
    let centre = [
        e.mem.u32(sphere),
        e.mem.u32(sphere + 4),
        e.mem.u32(sphere + 8),
    ];
    let radius = e.mem.u32(sphere + 0xc);
    let p = point.addr();
    let dx = spill_r(load_r::<R>(e, p) - R::load(centre[0]));
    let dy = spill_r(load_r::<R>(e, p + 4) - R::load(centre[1]));
    let dz = spill_r(load_r::<R>(e, p + 8) - R::load(centre[2]));
    let r = R::load(radius);
    let s3 = spill_r((dx * dx + dy * dy) + dz * dz);
    let k = spill_r(s3 - r * r);
    if k <= R::ZERO {
        return true;
    }
    let d = direction.addr();
    let dot =
        spill_r(dz * load_r::<R>(e, d + 8) + (dy * load_r::<R>(e, d + 4) + dx * load_r::<R>(e, d)));
    if dot >= R::ZERO {
        return false;
    }
    let y = load_r::<R>(e, d + 4);
    let x = load_r::<R>(e, d);
    let z = load_r::<R>(e, d + 8);
    let dot2 = dot * dot;
    let n = spill_r(z * z + (x * x + y * y));
    dot2 >= k * n
}

// Typed from 00eada70
/// `NiCollisionUtils::BoundingVolumeTestIntersect` ray-against-bounding-sphere test.
pub fn ray_hits_bound(e: &mut Engine, holder: Ptr, point: Ptr, direction: Ptr) -> bool {
    if use_x87() {
        ray_hits_bound_in::<Main24>(e, holder, point, direction)
    } else {
        ray_hits_bound_in::<f64>(e, holder, point, direction)
    }
}

fn widen_in<R: Real>(minimum: &mut u32, maximum: &mut u32, value: R) {
    if R::load(*minimum) > value {
        *minimum = value.store();
    } else if value > R::load(*maximum) {
        *maximum = value.store();
    }
}

fn fit_box_from_points_in<R: Real>(e: &mut Engine, this: Ptr, count: u32, points: Ptr) {
    let b = this.addr();
    let pts = points.addr();
    let count = count & 0xffff;
    let first = [0u32, 4, 8].map(|i| spill_r(load_r::<R>(e, pts.wrapping_add(i))));
    let mut low = first.map(R::store);
    let mut high = low;
    copy_point(e, b, pts);
    for k in 1..count {
        let p = pts.wrapping_add(12 * k);
        store_r(e, b, load_r::<R>(e, p) + load_r::<R>(e, b));
        store_r(e, b + 4, load_r::<R>(e, b + 4) + load_r::<R>(e, p + 4));
        store_r(e, b + 8, load_r::<R>(e, b + 8) + load_r::<R>(e, p + 8));
        for (axis, offset) in [(0usize, 0u32), (1, 4), (2, 8)] {
            let value = load_r::<R>(e, p.wrapping_add(offset));
            widen_in(&mut low[axis], &mut high[axis], value);
        }
    }
    let inverse = spill_r(R::ONE / R::narrow(f64::from(count)));
    store_r(e, b, inverse * load_r::<R>(e, b));
    store_r(e, b + 4, load_r::<R>(e, b + 4) * inverse);
    store_r(e, b + 8, inverse * load_r::<R>(e, b + 8));
    let half = dbl::<R>(e, HALF_DOUBLE);
    let flat = (0..3).any(|axis| R::load(high[axis]) == R::load(low[axis]));
    if flat {
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        for (i, v) in (0u32..).zip(identity) {
            e.mem.set_u32(b + 0xc + 4 * i, v.to_bits());
        }
        let ex = (R::load(high[0]) - R::load(low[0])) * half;
        let ey = (R::load(high[1]) - R::load(low[1])) * half;
        let ez = half * (R::load(high[2]) - R::load(low[2]));
        let smallest = load_r::<R>(e, SMALLEST_EXTENT).store();
        for (i, extent) in (0u32..).zip([ex, ey, ez]) {
            let mut word = extent.store();
            if R::load(word) <= R::ZERO {
                word = smallest;
            }
            e.mem.set_u32(b + 0x30 + 4 * i, word);
        }
        return;
    }
    e.with_stack(0x6c, |e, frame| {
        let f = frame.addr();
        let matrix = f + 0x48;
        copy_words(e, matrix, ZERO_MATRIX, 9);
        if count > 0 {
            let cx = load_r::<R>(e, b);
            let xx = cx * cx;
            let xy = load_r::<R>(e, b + 4) * load_r::<R>(e, b);
            let xz = load_r::<R>(e, b) * load_r::<R>(e, b + 8);
            let cy = load_r::<R>(e, b + 4);
            let yy = cy * cy;
            let yz = load_r::<R>(e, b + 4) * load_r::<R>(e, b + 8);
            let cz = load_r::<R>(e, b + 8);
            let zz = cz * cz;
            for _ in 0..count {
                for (slot, product) in [(0u32, xx), (1, xy), (2, xz), (4, yy), (5, yz), (8, zz)] {
                    let at = matrix + 4 * slot;
                    store_r(e, at, load_r::<R>(e, at) + product);
                }
            }
        }
        for (from, to) in [(1u32, 3u32), (2, 6), (5, 7)] {
            let word = x87_quiet_bits(e.mem.u32(matrix + 4 * from));
            e.mem.set_u32(matrix + 4 * to, word);
        }
        let axes = b + 0xc;
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9980,
            crate::nimain::matrix3::eigen_solve_symmetric(
                e,
                Ptr::new(matrix),
                Ptr::new(f + 0x3c),
                Ptr::new(axes)
            )
        );
        let a = |e: &Engine, i: u32| load_r::<R>(e, axes + 4 * i);
        low = [0u32, 4, 8]
            .map(|i| (load_r::<R>(e, pts.wrapping_add(i)) - load_r::<R>(e, b + i)).store());
        high = low;
        for k in 1..count {
            let p = pts.wrapping_add(12 * k);
            let [dx, dy, dz] = [0u32, 4, 8]
                .map(|i| spill_r(load_r::<R>(e, p.wrapping_add(i)) - load_r::<R>(e, b + i)));
            let p0 = spill_r(a(e, 2) * dz + (a(e, 1) * dy + dx * a(e, 0)));
            widen_in(&mut low[0], &mut high[0], p0);
            let p1 = spill_r((a(e, 3) * dx + dy * a(e, 4)) + a(e, 5) * dz);
            widen_in(&mut low[1], &mut high[1], p1);
            let p2 = spill_r(dz * a(e, 8) + (dy * a(e, 7) + dx * a(e, 6)));
            widen_in(&mut low[2], &mut high[2], p2);
        }
        let middle = |axis: usize| R::load(high[axis]) + R::load(low[axis]);
        let m0 = spill_r(middle(0) * half);
        let t0 = [
            spill_r(a(e, 0) * m0),
            spill_r(a(e, 1) * m0),
            spill_r(m0 * a(e, 2)),
        ];
        let cx = spill_r(t0[0] + load_r::<R>(e, b));
        store_r(e, b, cx);
        let cy = spill_r(load_r::<R>(e, b + 4) + t0[1]);
        store_r(e, b + 4, cy);
        let cz = spill_r(t0[2] + load_r::<R>(e, b + 8));
        store_r(e, b + 8, cz);

        let m1 = spill_r(middle(1) * half);
        let t1 = [
            spill_r(a(e, 3) * m1),
            spill_r(a(e, 4) * m1),
            spill_r(m1 * a(e, 5)),
        ];
        let cx = spill_r(cx + t1[0]);
        store_r(e, b, cx);
        let cy = spill_r(cy + t1[1]);
        store_r(e, b + 4, cy);
        let cz = spill_r(cz + t1[2]);
        store_r(e, b + 8, cz);

        let m2 = spill_r(middle(2) * half);
        let t2 = [
            spill_r(m2 * a(e, 6)),
            spill_r(a(e, 7) * m2),
            spill_r(m2 * a(e, 8)),
        ];
        store_r(e, b, cx + t2[0]);
        store_r(e, b + 4, cy + t2[1]);
        store_r(e, b + 8, cz + t2[2]);

        store_r(e, b + 0x30, (R::load(high[0]) - R::load(low[0])) * half);
        store_r(e, b + 0x34, (R::load(high[1]) - R::load(low[1])) * half);
        store_r(e, b + 0x38, half * (R::load(high[2]) - R::load(low[2])));
    });
}

// Typed from 00eadf30
/// `NiBox::CreateFromData`: fits an oriented `NiBox` around `count` 3D points.
pub fn fit_box_from_points(e: &mut Engine, this: Ptr, count: u32, points: Ptr) {
    if use_x87() {
        fit_box_from_points_in::<Main24>(e, this, count, points);
    } else {
        fit_box_from_points_in::<f64>(e, this, count, points);
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_8ff0, sdm_init()),
        entry!(0x00e9_9260, sdm_shutdown()),
        entry!(0x00e9_9300, sdm_construct(Ptr) -> Ptr),
        entry!(0x00e9_9330, pick_record_add(u32, u32) -> u32),
        entry!(0x00e9_c490, pick_object(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_c680, pick_switch_node(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_c6f0, pick_node(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_da70, ray_hits_bound(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_df30, fit_box_from_points(Ptr, u32, Ptr)),
    ]
}
