use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::rigid_body_serialization::bhkprismaticconstraint_record::enter_context;
use crate::havok::shape_resources::BhkNiCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: u32 = 0x0101_6248;

fn combine(a: [f32; 4], b: [f32; 4], f: impl Fn(f32, f32) -> f32) -> [f32; 4] {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn read_lanes(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}

fn write_lanes(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(index).expect("index fits in a game word"),
            lane,
        );
    }
}

const BOX_FACTOR: u32 = 0x0101_2054;

const HAVOK_SCALE: u32 = 0x0126_8170;

const LOCK: u32 = 0x0126_7b80;

const CLASS_RTTI: u32 = 0x0126_8168;

// Typed from 00c88020
pub fn bhk_p_collision_object_hk_to_ni_transform(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let world = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if world == 0 {
        return;
    }
    let havok = e.mem.u32(world + 8);
    if havok == 0 {
        return;
    }
    // The transform (0x34 bytes) sits right below the box, which is aligned to 16.
    e.with_stack(0x70, |e, frame| {
        let aabb = (frame.addr() + 0x34 + 0xf) & !0xf;
        let transform = aabb - 0x34;
        for (offset, value) in [(0u32, 1.0f32), (0x10, 1.0), (0x20, 1.0), (0x30, 1.0)] {
            e.mem.set_f32(transform + offset, value);
        }
        for offset in [4u32, 8, 0xc, 0x14, 0x18, 0x1c, 0x24] {
            e.mem.set_f32(transform + offset, 0.0);
        }
        e.vcall(havok, 0x18, &args![aabb]);
        let min = read_lanes(e, aabb);
        let max = read_lanes(e, aabb + 0x10);
        let half = e.mem.f32(HALF);
        let half_extent = combine(max, min, |high, low| half * (high - low));
        let center = combine(half_extent, min, |h, low| h + low);
        write_lanes(e, aabb + 0x10, half_extent);
        write_lanes(e, aabb, center);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(transform + 0x24), crate::word_as(aabb + 0x10)); words transform + 0x24, aabb + 0x10);
        e.vcall(this.addr(), 0xb8, &args![transform]);
    });
}

// Typed from 00c880f0
pub fn bhk_p_collision_object_ni_to_hk_transform(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let world = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    if scene == 0 {
        return;
    }
    engine_core::typed_call!(crate::culling::FAMILY, 0x00a6_8bf0, crate::culling::update::update_world_transform(e, crate::word_as(scene)); words scene);
    if world == 0 {
        return;
    }
    let havok = e.mem.u32(world + 8);
    if havok == 0 {
        return;
    }
    // The copy of the transform (0x34 bytes) is followed by the vector `t` (16-byte aligned) and
    // the box (two vectors), as on the exe's frame.
    e.with_stack(0xa0, |e, frame| {
        let vector = (frame.addr() + 0x34 + 0xf) & !0xf;
        let local = vector - 0x34;
        for word in 0..13 {
            let value = e.mem.u32(scene + 0x68 + 4 * word);
            e.mem.set_u32(local + 4 * word, value);
        }
        let aabb = vector + 0x10;
        e.vcall(havok, 0x18, &args![aabb]);
        let min = read_lanes(e, aabb);
        let max = read_lanes(e, aabb + 0x10);
        let half = e.mem.f32(HALF);
        let half_extent = combine(max, min, |high, low| half * (high - low));
        let scale = e.mem.f32(HAVOK_SCALE);
        let factor = e.mem.f32(BOX_FACTOR);
        let translation = [
            scale * e.mem.f32(local + 0x24),
            scale * e.mem.f32(local + 0x28),
            scale * e.mem.f32(local + 0x2c),
            0.0,
        ];
        let first = combine(half_extent, translation, |h, t| factor * h + t);
        let second = combine(translation, half_extent, |t, h| t + h);
        write_lanes(e, vector, translation);
        write_lanes(e, aabb, first);
        write_lanes(e, aabb + 0x10, second);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_fbf0, crate::dispatch::refs::lock(e, crate::word_as(LOCK), crate::word_as(0u32)); words LOCK, 0u32);
        let havok = e.mem.u32(world + 8);
        if havok != 0 {
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words world);
            typed_call!(
                FAMILY,
                0x00cf_24a0,
                crate::havok::inertia_vectors::hkp_aabb_phantom_set_aabb(
                    e,
                    Ptr::new(havok),
                    Ptr::new(aabb)
                )
            );
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words world);
        }
        let count = e.mem.u32(LOCK + 4).wrapping_sub(1);
        e.mem.set_u32(LOCK + 4, count);
        if count == 0 {
            e.mem.set_u32(LOCK, 0);
        }
    });
}

// Typed from 00c882c0
pub fn bhk_p_collision_object_add_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c6_c430,
        crate::havok::shape_resources::bhk_ni_collision_object_add_viewer_strings(e, this, strings)
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
