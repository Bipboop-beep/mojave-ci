//! `NiCollisionData` (26 functions): lifecycle, bounding-volume ownership,
//! world velocity and vertex updates, OBB root construction, binary streaming and viewer strings.

use super::bv_common::{
    add_viewer_string, c_string_length, class_chain_contains, load_r, stream_transfer, use_x87,
    NiCollisionData, BINARY_STREAM_READ, BINARY_STREAM_WRITE, MEMORY_ALLOCATE, MEMORY_DEALLOCATE,
    MEMORY_MANAGER, NI_GET_VIEWER_STRING, NI_SPRINTF, STREAM_INPUT, STREAM_OUTPUT, ZERO_POINT,
};
use super::{bounding_volume, obb_tree, FAMILY};
use crate::native::{Main24, Real};
use crate::{animation, crt, dispatch, geometry, nimain, scene};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_COLLISION_DATA_RTTI: u32 = 0x0126_fab4;
const NI_COLLISION_DATA_VTABLE: u32 = 0x010f_18bc;
const COMPUTE_WORLD_VELOCITY: u32 = 0x0126_fab0;
const TRANSFORM_POINTS_POINTER: u32 = 0x011a_a050;

const NI_COLLISION_OBJECT_IS_EQUAL: u32 = 0x00a8_1060;

const RTTI_TRIANGLES_TRI_LIST: u32 = 0x011f_4a40;
const RTTI_TRIANGLES_INDEXED: u32 = 0x011f_4a20;

const PROPAGATION_MODE_NAME: u32 = 0x010f_1a68;
const COLLISION_MODE_NAME: u32 = 0x010f_1a54;
const MODEL_ABV_TYPE_NAME: u32 = 0x010f_1a40;
const LOCAL_VELOCITY_NAME: u32 = 0x010f_1a2c;
const WORLD_VELOCITY_NAME: u32 = 0x010f_1a18;
const UNKNOWN_FORMAT: u32 = 0x0109_b2ec;
const COLLISION_MODE_FORMATS: [u32; 5] = [
    0x010f_19a0,
    0x010f_1990,
    0x010f_1980,
    0x010f_1974,
    0x010f_1960,
];
const PROPAGATION_MODE_FORMATS: [u32; 4] = [0x010f_19fc, 0x010f_19e0, 0x010f_19c8, 0x010f_19b0];

/// Tail shared by `SetSceneGraphObject`, `Convert` and `LinkObject`: when `scene` is a geometry
/// (slot `+0x18`) with data (`+0xb8`) and `mode` is 0 or 1, sets bits `0x33` at `data + 0x38`.
fn set_geometry_data_flags(e: &mut Engine, scene: u32, mode: u32) {
    if scene == 0 {
        return;
    }
    if e.vcall(scene, 0x18, &args![]).u32() == 0 {
        return;
    }
    let data = e.mem.u32(scene.wrapping_add(0xb8));
    if data == 0 {
        return;
    }
    if mode == 0 || mode == 1 {
        let flags = e.mem.u8(data.wrapping_add(0x38));
        e.mem.set_u8(data.wrapping_add(0x38), flags | 0x33);
    }
}

fn sum_velocities_in<R: Real>(e: &Engine, ancestor_data: u32, result: u32) -> (u32, u32, u32) {
    let mut sums = [0u32; 3];
    for (axis, sum) in (0u32..).zip(sums.iter_mut()) {
        let offset = 4 * axis;
        let ancestor = load_r::<R>(e, ancestor_data.wrapping_add(0x18 + offset));
        let moved = load_r::<R>(e, result.wrapping_add(offset));
        *sum = (ancestor + moved).store();
    }
    (sums[0], sums[1], sums[2])
}

// Typed from 00ead0b0
/// `NiCollisionData::_scalar_deleting_destructor_` (Xbox PDB).
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ea_cde0,
        destruct(e, Ptr::<NiCollisionData>::new(this.addr()))
    );
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x50u32)
        );
    }
    this
}

// Typed from 00eacd00
/// `NiCollisionData::RegisterStreamables` (Xbox PDB).
pub fn register_streamables(e: &mut Engine, this: Ptr<NiCollisionData>, stream: Ptr) -> bool {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_1010, crate::nimain::collision_object::register_streamables(e, crate::word_as(this), crate::word_as(stream)); registers this, stream)
    .bool()
}

// Typed from 00eacd20
/// `NiCollisionData::GetRTTI` (Xbox PDB).
pub fn get_rtti(_e: &mut Engine, _this: Ptr<NiCollisionData>) -> u32 {
    NI_COLLISION_DATA_RTTI
}

// Typed from 00eacd30
/// `NiCollisionData::GetVelocity` (Xbox PDB): copies default velocity (`011f426c`) to `out`.
pub fn get_velocity(e: &mut Engine, _this: Ptr<NiCollisionData>, out: Ptr) -> Ptr {
    let x = e.mem.u32(ZERO_POINT);
    let y = e.mem.u32(ZERO_POINT + 4);
    e.mem.set_u32(out.addr(), x);
    let z = e.mem.u32(ZERO_POINT + 8);
    e.mem.set_u32(out.addr().wrapping_add(4), y);
    e.mem.set_u32(out.addr().wrapping_add(8), z);
    out
}

// Typed from 00eacd60
/// `NiCollisionData` constructor.
pub fn construct(e: &mut Engine, this: Ptr<NiCollisionData>) -> Ptr<NiCollisionData> {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_10d0,
        crate::nimain::collision_object::construct(e, crate::word_as(this), crate::word_as(0u32))
    );
    e.set(this, NiCollisionData::m_pkWorldVertex, 0);
    e.set(this, NiCollisionData::m_pkWorldNormal, 0);
    e.set(this, NiCollisionData::m_bWorldVerticesNeedUpdate, 0);
    e.set(this, NiCollisionData::m_bWorldNormalsNeedUpdate, 0);
    e.set(this, NiCollisionData::m_vtable, NI_COLLISION_DATA_VTABLE);
    let x = e.mem.u32(ZERO_POINT);
    e.set(this, NiCollisionData::m_kLocalVelocity_x, x);
    let y = e.mem.u32(ZERO_POINT + 4);
    e.set(this, NiCollisionData::m_kLocalVelocity_y, y);
    let z = e.mem.u32(ZERO_POINT + 8);
    e.set(this, NiCollisionData::m_kLocalVelocity_z, z);
    let x = e.mem.u32(ZERO_POINT);
    e.set(this, NiCollisionData::m_kWorldVelocity_x, x);
    let y = e.mem.u32(ZERO_POINT + 4);
    e.set(this, NiCollisionData::m_kWorldVelocity_y, y);
    let z = e.mem.u32(ZERO_POINT + 8);
    e.set(this, NiCollisionData::m_usNumTriangles, 0);
    e.set(this, NiCollisionData::m_pkModelABV, 0);
    e.set(this, NiCollisionData::m_pkWorldABV, 0);
    e.set(this, NiCollisionData::m_pkOBBRoot, 0);
    e.set(this, NiCollisionData::m_pfnCollideCallback, 0);
    e.set(this, NiCollisionData::m_pvCollideCallbackData, 0);
    e.set(this, NiCollisionData::m_bAuxCallbacks, 0);
    e.set(this, NiCollisionData::m_kWorldVelocity_z, z);
    e.set(this, NiCollisionData::m_ePropagationMode, 2);
    e.set(this, NiCollisionData::m_eCollisionMode, 3);
    this
}

// Typed from 00ead090
/// `NiCollisionData::CreateObject` factory: allocates 0x50 bytes (`00aa13e0`) and constructs.
pub fn create_object(e: &mut Engine) -> Ptr<NiCollisionData> {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x50u32));
    if block != 0 {
        return typed_call!(FAMILY, 0x00ea_cd60, construct(e, Ptr::new(block)));
    }
    Ptr::NULL
}

// Typed from 00eacde0
/// `NiCollisionData` destructor body.
pub fn destruct(e: &mut Engine, this: Ptr<NiCollisionData>) {
    e.set(this, NiCollisionData::m_vtable, NI_COLLISION_DATA_VTABLE);
    let world_vertex = e.get(this, NiCollisionData::m_pkWorldVertex);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, world_vertex]);
    let world_normal = e.get(this, NiCollisionData::m_pkWorldNormal);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, world_normal]);
    let model = e.get(this, NiCollisionData::m_pkModelABV);
    if model != 0 {
        e.vcall(model, 8, &args![1u32]);
    }
    let world = e.get(this, NiCollisionData::m_pkWorldABV);
    if world != 0 {
        e.vcall(world, 8, &args![1u32]);
    }
    let root = e.get(this, NiCollisionData::m_pkOBBRoot);
    if root != 0 {
        e.vcall(root, 0, &args![1u32]);
    }
    e.set(this, NiCollisionData::m_pkOBBRoot, 0);
    typed_call!(
        geometry::FAMILY,
        0x00a8_0fc0,
        geometry::nimain_objects::collision_object_destruct(e, Ptr::new(this.addr()))
    );
}

// Typed from 00eace50
/// `NiCollisionData::SetModelSpaceABV` (Xbox PDB).
pub fn set_model_space_abv(e: &mut Engine, this: Ptr<NiCollisionData>, volume: Ptr) {
    let model = e.get(this, NiCollisionData::m_pkModelABV);
    if model != 0 {
        e.vcall(model, 8, &args![1u32]);
    }
    let world = e.get(this, NiCollisionData::m_pkWorldABV);
    if world != 0 {
        e.vcall(world, 8, &args![1u32]);
    }
    e.set(this, NiCollisionData::m_pkModelABV, volume.addr());
    if volume.is_null() {
        e.set(this, NiCollisionData::m_pkWorldABV, 0);
        return;
    }
    let created = e.vcall(volume.addr(), 0x18, &args![]).u32();
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    e.set(this, NiCollisionData::m_pkWorldABV, created);
    if scene != 0 {
        let model = e.get(this, NiCollisionData::m_pkModelABV);
        e.vcall(created, 0x14, &args![model, scene.wrapping_add(0x68)]);
    }
}

// Typed from 00eaceb0
/// `NiCollisionData::Initialize` (Xbox PDB).
pub fn initialize(e: &mut Engine, this: Ptr<NiCollisionData>, init: Ptr) {
    let scene = e.mem.u32(init.addr());
    e.vcall(this.addr(), 0x8c, &args![scene]);
    let propagation = e.mem.u32(init.addr().wrapping_add(4));
    e.set(this, NiCollisionData::m_ePropagationMode, propagation);
    if e.mem.u32(init.addr().wrapping_add(8)) != 0 {
        let stream = e.mem.u32(init.addr().wrapping_add(0xc));
        let volume = typed_call!(
            FAMILY,
            0x00e9_cab0,
            bounding_volume::create_from_stream(e, Ptr::new(stream))
        );
        typed_call!(
            FAMILY,
            0x00ea_ce50,
            set_model_space_abv(e, this, Ptr::new(volume))
        );
    }
}

// Typed from 00eacef0
/// `NiCollisionData::GetViewerString` (Xbox PDB, collision mode).
pub fn get_viewer_string_collision(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let size = c_string_length(e, name.addr()).wrapping_add(0x11);
    let block = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, size)
    );
    let format = COLLISION_MODE_FORMATS
        .get(mode as usize)
        .copied()
        .unwrap_or(UNKNOWN_FORMAT);
    e.call(NI_SPRINTF, &args![block, size, format, name]);
    block
}

// Typed from 00eacfd0
/// `NiCollisionData::GetViewerString_ov2` (Xbox PDB, propagation mode).
pub fn get_viewer_string_propagation(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let size = c_string_length(e, name.addr()).wrapping_add(0x20);
    let block = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, size)
    );
    let format = PROPAGATION_MODE_FORMATS
        .get(mode as usize)
        .copied()
        .unwrap_or(UNKNOWN_FORMAT);
    e.call(NI_SPRINTF, &args![block, size, format, name]);
    block
}

// Typed from 00ead0d0
/// Walks parent links (`+0x18`) for the first ancestor with a non-null collision object (`+0x1c`).
pub fn find_ancestor_with_collision(e: &mut Engine, _this: Ptr<NiCollisionData>, node: Ptr) -> Ptr {
    let mut current = node.addr();
    if current == 0 {
        return Ptr::NULL;
    }
    loop {
        current = e.mem.u32(current.wrapping_add(0x18));
        if current == 0 {
            return Ptr::NULL;
        }
        if e.mem.u32(current.wrapping_add(0x1c)) != 0 {
            return Ptr::new(current);
        }
    }
}

// Typed from 00ead0f0
/// `NiCollisionData::UpdateWorldData` (Xbox PDB).
pub fn update_world_data(e: &mut Engine, this: Ptr<NiCollisionData>, _unused_1: u32) {
    let model = e.get(this, NiCollisionData::m_pkModelABV);
    if model != 0 {
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        let world = e.get(this, NiCollisionData::m_pkWorldABV);
        e.vcall(world, 0x14, &args![model, scene.wrapping_add(0x68)]);
    }
    if e.mem.u8(COMPUTE_WORLD_VELOCITY) != 0 {
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        let parent = e.mem.u32(scene.wrapping_add(0x18));
        if parent == 0 {
            let x = e.get(this, NiCollisionData::m_kLocalVelocity_x);
            let y = e.get(this, NiCollisionData::m_kLocalVelocity_y);
            let z = e.get(this, NiCollisionData::m_kLocalVelocity_z);
            e.set(this, NiCollisionData::m_kWorldVelocity_x, x);
            e.set(this, NiCollisionData::m_kWorldVelocity_y, y);
            e.set(this, NiCollisionData::m_kWorldVelocity_z, z);
        } else {
            let mut owner = if scene == 0 { 0 } else { parent };
            if owner != 0 && e.mem.u32(owner.wrapping_add(0x1c)) == 0 {
                owner = typed_call!(
                    FAMILY,
                    0x00ea_d0d0,
                    find_ancestor_with_collision(e, this, Ptr::new(owner))
                )
                .addr();
            }
            let ancestor_data = if owner == 0 {
                0
            } else {
                e.mem.u32(owner.wrapping_add(0x1c))
            };
            let local = this.addr().wrapping_add(0xc);
            e.with_stack(12, |e, out| {
                let result = typed_call!(
                    dispatch::FAMILY,
                    0x004b_4500,
                    dispatch::math::rotate(
                        e,
                        Ptr::new(parent.wrapping_add(0x68)),
                        Ptr::new(out.addr()),
                        Ptr::new(local)
                    )
                )
                .addr();
                let (x, y, z) = if ancestor_data != 0 {
                    if use_x87() {
                        sum_velocities_in::<Main24>(e, ancestor_data, result)
                    } else {
                        sum_velocities_in::<f64>(e, ancestor_data, result)
                    }
                } else {
                    (
                        e.mem.u32(result),
                        e.mem.u32(result.wrapping_add(4)),
                        e.mem.u32(result.wrapping_add(8)),
                    )
                };
                e.set(this, NiCollisionData::m_kWorldVelocity_x, x);
                e.set(this, NiCollisionData::m_kWorldVelocity_y, y);
                e.set(this, NiCollisionData::m_kWorldVelocity_z, z);
            });
        }
    }
    e.set(this, NiCollisionData::m_bWorldNormalsNeedUpdate, 1);
    e.set(this, NiCollisionData::m_bWorldVerticesNeedUpdate, 1);
}

// Typed from 00ead1e0
/// Allocates `m_pkWorldVertex` (`count * 12`) for a triangle-based geometry scene object.
pub fn create_world_vertices(e: &mut Engine, this: Ptr<NiCollisionData>) {
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    if scene == 0 {
        return;
    }
    let geometry = e.vcall(scene, 0x1c, &args![]).u32();
    if geometry == 0 {
        return;
    }
    if e.get(this, NiCollisionData::m_pkWorldVertex) != 0 {
        return;
    }
    let data = e.mem.u32(geometry.wrapping_add(0xb8));
    let count = e.mem.u16(data.wrapping_add(8));
    if count == 0 {
        return;
    }
    e.set(this, NiCollisionData::m_usNumVertices, count);
    let size = u32::from(count).saturating_mul(12);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.set(this, NiCollisionData::m_pkWorldVertex, block);
    e.set(this, NiCollisionData::m_bWorldVerticesNeedUpdate, 1);
    let data = e.mem.u32(geometry.wrapping_add(0xb8));
    let triangles = e.mem.u16(data.wrapping_add(0x40));
    e.set(this, NiCollisionData::m_usNumTriangles, triangles);
}

// Typed from 00ead250
/// Transforms active vertices into `m_pkWorldVertex` via `TRANSFORM_POINTS_POINTER`.
pub fn update_world_vertices(e: &mut Engine, this: Ptr<NiCollisionData>) {
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    if scene == 0 {
        return;
    }
    let geometry = e.vcall(scene, 0x18, &args![]).u32();
    if geometry == 0 {
        return;
    }
    if e.get(this, NiCollisionData::m_pkWorldVertex) == 0 {
        return;
    }
    if e.get(this, NiCollisionData::m_bWorldVerticesNeedUpdate) == 0 {
        return;
    }
    let data = e.mem.u32(geometry.wrapping_add(0xb8));
    let vertices = e.mem.u32(data.wrapping_add(0x20));
    let count = u32::from(e.vcall(data, 0x90, &args![]).u16());
    let world_vertices = e.get(this, NiCollisionData::m_pkWorldVertex);
    let function = e.mem.u32(TRANSFORM_POINTS_POINTER);
    e.call(
        function,
        &args![count, vertices, world_vertices, geometry.wrapping_add(0x68)],
    );
    e.set(this, NiCollisionData::m_bWorldVerticesNeedUpdate, 0);
}

// Typed from 00ead2b0
/// `NiCollisionData::IsEqual` (Xbox PDB).
pub fn is_equal(e: &mut Engine, this: Ptr<NiCollisionData>, other: Ptr<NiCollisionData>) -> bool {
    let base_equal = e
        .call(NI_COLLISION_OBJECT_IS_EQUAL, &args![this, other])
        .bool();
    if !base_equal || other.is_null() {
        return false;
    }
    if !class_chain_contains(e, other.addr(), NI_COLLISION_DATA_RTTI) {
        return false;
    }
    if e.get(other, NiCollisionData::m_eCollisionMode)
        != e.get(this, NiCollisionData::m_eCollisionMode)
    {
        return false;
    }
    if e.get(other, NiCollisionData::m_ePropagationMode)
        != e.get(this, NiCollisionData::m_ePropagationMode)
    {
        return false;
    }
    let other_volume = e.get(other, NiCollisionData::m_pkModelABV);
    if other_volume != 0 {
        let this_volume = e.get(this, NiCollisionData::m_pkModelABV);
        if this_volume != 0 {
            let other_type = e.vcall(other_volume, 0xc, &args![]).u32();
            let this_type = e.vcall(this_volume, 0xc, &args![]).u32();
            return other_type == this_type;
        }
    }
    other_volume == e.get(this, NiCollisionData::m_pkModelABV)
}

// Typed from 00ead330
/// `NiCollisionData::SetSceneGraphObject` (Xbox PDB).
pub fn set_scene_graph_object(e: &mut Engine, this: Ptr<NiCollisionData>, scene: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_10b0,
        crate::nimain::collision_object::set_scene_graph_object(
            e,
            crate::word_as(this),
            crate::word_as(scene)
        )
    );
    let mode = e.get(this, NiCollisionData::m_eCollisionMode);
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    set_geometry_data_flags(e, scene, mode);
}

// Typed from 00ead380
/// Builds `m_pkOBBRoot` from the scene object's `NiTriShape` or `NiTriStrips` triangles.
pub fn create_obb(e: &mut Engine, this: Ptr<NiCollisionData>, argument: u32) {
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    if scene != 0 && class_chain_contains(e, scene, RTTI_TRIANGLES_TRI_LIST) {
        if e.get(this, NiCollisionData::m_pkOBBRoot) != 0 {
            return;
        }
        if e.get(this, NiCollisionData::m_pkWorldVertex) == 0 {
            typed_call!(FAMILY, 0x00ea_d1e0, create_world_vertices(e, this));
            typed_call!(FAMILY, 0x00ea_d250, update_world_vertices(e, this));
        }
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x54u32])
            .u32();
        if block == 0 {
            e.set(this, NiCollisionData::m_pkOBBRoot, 0);
            return;
        }
        let data = e.mem.u32(scene.wrapping_add(0xb8));
        let vertices = e.mem.u32(data.wrapping_add(0x20));
        let triangle_list = typed_call!(
            scene::FAMILY,
            0x00a7_b850,
            scene::helpers::tri_list(e, Ptr::new(data))
        );
        let data = e.mem.u32(scene.wrapping_add(0xb8));
        let triangles = u32::from(e.mem.u16(data.wrapping_add(0x40)));
        let world_vertices = e.get(this, NiCollisionData::m_pkWorldVertex);
        let root = typed_call!(
            FAMILY,
            0x00eb_5f10,
            obb_tree::obb_root_construct(
                e,
                Ptr::new(block),
                triangles,
                triangle_list,
                vertices,
                world_vertices,
                argument
            )
        )
        .addr();
        e.set(this, NiCollisionData::m_pkOBBRoot, root);
        return;
    }
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    if scene == 0 || !class_chain_contains(e, scene, RTTI_TRIANGLES_INDEXED) {
        return;
    }
    if e.get(this, NiCollisionData::m_pkOBBRoot) != 0 {
        return;
    }
    if e.get(this, NiCollisionData::m_pkWorldVertex) == 0 {
        typed_call!(FAMILY, 0x00ea_d1e0, create_world_vertices(e, this));
        typed_call!(FAMILY, 0x00ea_d250, update_world_vertices(e, this));
    }
    let scene = e.get(this, NiCollisionData::m_pkSceneObject);
    let data = e.mem.u32(scene.wrapping_add(0xb8));
    let triangles = u32::from(e.mem.u16(data.wrapping_add(0x40)));
    let list_size = triangles.wrapping_mul(3).wrapping_mul(2);
    let list = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, list_size)
    )
    .addr();
    let mut valid = 0u32;
    let mut cursor = list.wrapping_add(2);
    for index in 0..triangles {
        let data = e.mem.u32(scene.wrapping_add(0xb8));
        e.vcall(
            data,
            0xac,
            &args![
                index,
                cursor.wrapping_sub(2),
                cursor,
                cursor.wrapping_add(2)
            ],
        );
        let first = e.mem.u16(cursor.wrapping_sub(2));
        let second = e.mem.u16(cursor);
        let third = e.mem.u16(cursor.wrapping_add(2));
        if first != second && first != third && second != third {
            cursor = cursor.wrapping_add(6);
            valid = valid.wrapping_add(1);
        }
    }
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x54u32])
        .u32();
    let root = if block != 0 {
        let data = e.mem.u32(scene.wrapping_add(0xb8));
        let vertices = e.mem.u32(data.wrapping_add(0x20));
        let world_vertices = e.get(this, NiCollisionData::m_pkWorldVertex);
        typed_call!(
            FAMILY,
            0x00eb_5f10,
            obb_tree::obb_root_construct(
                e,
                Ptr::new(block),
                valid,
                list,
                vertices,
                world_vertices,
                argument
            )
        )
        .addr()
    } else {
        0
    };
    e.set(this, NiCollisionData::m_pkOBBRoot, root);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, list]);
}

// Typed from 00ead550
/// `NiCollisionData::Convert` (Xbox PDB): migrates propagation/collision modes for versions < `0x0a000106`.
pub fn convert_version(e: &mut Engine, this: Ptr<NiCollisionData>, version: u32, _unused_2: u32) {
    if version >= 0x0a00_0106 {
        return;
    }
    match e.get(this, NiCollisionData::m_ePropagationMode) {
        0 => e.set(this, NiCollisionData::m_ePropagationMode, 3),
        1 => {
            e.set(this, NiCollisionData::m_ePropagationMode, 3);
            return;
        }
        2 => e.set(this, NiCollisionData::m_ePropagationMode, 0),
        3 => e.set(this, NiCollisionData::m_ePropagationMode, 2),
        4 => {
            e.set(this, NiCollisionData::m_ePropagationMode, 2);
            return;
        }
        _ => return,
    }
    if e.get(this, NiCollisionData::m_pkModelABV) == 0 {
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        e.set(this, NiCollisionData::m_eCollisionMode, 0);
        set_geometry_data_flags(e, scene, 0);
    } else {
        e.set(this, NiCollisionData::m_eCollisionMode, 2);
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        if scene != 0 {
            e.vcall(scene, 0x18, &args![]);
        }
    }
}

// Typed from 00ead610
/// `NiCollisionData::CopyMembers`.
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiCollisionData>,
    dest: Ptr<NiCollisionData>,
    clone_process: u32,
) {
    typed_call!(
        animation::FAMILY,
        0x00aa_1000,
        animation::forwarding::ni_key_based_interpolator_copy_members(
            e,
            Ptr::new(this.addr()),
            Ptr::new(dest.addr()),
            Ptr::new(clone_process)
        )
    );
    let propagation = e.get(this, NiCollisionData::m_ePropagationMode);
    e.set(dest, NiCollisionData::m_ePropagationMode, propagation);
    let collision = e.get(this, NiCollisionData::m_eCollisionMode);
    e.set(dest, NiCollisionData::m_eCollisionMode, collision);
    let model = e.get(this, NiCollisionData::m_pkModelABV);
    if model != 0 {
        let clone = e.vcall(model, 0x1c, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00ea_ce50,
            set_model_space_abv(e, dest, Ptr::new(clone))
        );
    }
    if e.get(this, NiCollisionData::m_pkOBBRoot) != 0 {
        if e.get(dest, NiCollisionData::m_pkWorldVertex) == 0 {
            typed_call!(FAMILY, 0x00ea_d1e0, create_world_vertices(e, dest));
            typed_call!(FAMILY, 0x00ea_d250, update_world_vertices(e, dest));
        }
        typed_call!(FAMILY, 0x00ea_d380, create_obb(e, dest, 1u32));
    }
}

// Typed from 00ead670
/// `NiCollisionData::LoadBinary` (Xbox PDB).
pub fn load_binary(e: &mut Engine, this: Ptr<NiCollisionData>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0fd0,
        crate::nimain::collision_object::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let version = e.mem.u32(stream.addr().wrapping_add(0xd8));
    let reader = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    e.with_stack(8, |e, buffer| {
        if version < 0x0a00_0106 {
            stream_transfer(e, reader, BINARY_STREAM_READ, buffer.addr(), 4);
            let mode = e.mem.u32(buffer.addr());
            e.set(this, NiCollisionData::m_ePropagationMode, mode);
        } else {
            stream_transfer(e, reader, BINARY_STREAM_READ, buffer.addr(), 4);
            let propagation = e.mem.u32(buffer.addr());
            e.set(this, NiCollisionData::m_ePropagationMode, propagation);
            let reader = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
            stream_transfer(e, reader, BINARY_STREAM_READ, buffer.addr(), 4);
            let collision = e.mem.u32(buffer.addr());
            e.set(this, NiCollisionData::m_eCollisionMode, collision);
        }
        let reader = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
        stream_transfer(e, reader, BINARY_STREAM_READ, buffer.addr(), 1);
        if e.mem.u8(buffer.addr()) != 0 {
            let volume = typed_call!(
                FAMILY,
                0x00e9_cab0,
                bounding_volume::create_from_stream(e, stream)
            );
            e.set(this, NiCollisionData::m_pkModelABV, volume);
            let world = e.vcall(volume, 0x18, &args![]).u32();
            e.set(this, NiCollisionData::m_pkWorldABV, world);
        }
    });
}

// Typed from 00ead760
/// `NiCollisionData::LinkObject` (Xbox PDB).
pub fn link_object(e: &mut Engine, this: Ptr<NiCollisionData>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0ff0,
        crate::nimain::collision_object::link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u32(stream.addr().wrapping_add(0xd8)) < 0x0a00_0110 {
        let mode = e.get(this, NiCollisionData::m_eCollisionMode);
        let scene = e.get(this, NiCollisionData::m_pkSceneObject);
        set_geometry_data_flags(e, scene, mode);
    }
}

// Typed from 00ead7b0
/// `NiCollisionData::SaveBinary` (Xbox PDB).
pub fn save_binary(e: &mut Engine, this: Ptr<NiCollisionData>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_1040,
        crate::nimain::collision_object::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    stream_transfer(
        e,
        writer,
        BINARY_STREAM_WRITE,
        this.addr().wrapping_add(0x24),
        4,
    );
    let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    stream_transfer(
        e,
        writer,
        BINARY_STREAM_WRITE,
        this.addr().wrapping_add(0x28),
        4,
    );
    let volume = e.get(this, NiCollisionData::m_pkModelABV);
    e.with_stack(4, |e, flag| {
        if volume != 0 {
            let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
            e.mem.set_u8(flag.addr(), 1);
            stream_transfer(e, writer, BINARY_STREAM_WRITE, flag.addr(), 1);
            e.vcall(volume, 4, &args![stream]);
        } else {
            let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
            e.mem.set_u8(flag.addr(), 0);
            stream_transfer(e, writer, BINARY_STREAM_WRITE, flag.addr(), 1);
        }
    });
}

// Typed from 00ead870
/// `NiCollisionData::GetViewerStrings` (Xbox PDB).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiCollisionData>, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_1100,
        crate::nimain::collision_object::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(NI_COLLISION_DATA_RTTI);
    let line = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add_viewer_string(e, strings, line);
    e.vcall(this.addr(), 0x64, &args![strings]);
}

// Typed from 00ead8d0
/// `NiCollisionData::AddViewerStrings` (Xbox PDB).
pub fn add_viewer_strings(e: &mut Engine, this: Ptr<NiCollisionData>, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_1160,
        crate::nimain::collision_object::add_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(NI_COLLISION_DATA_RTTI);
    let line = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add_viewer_string(e, strings, line);
    let propagation = e.get(this, NiCollisionData::m_ePropagationMode);
    let line = typed_call!(
        FAMILY,
        0x00ea_cfd0,
        get_viewer_string_propagation(e, Ptr::new(PROPAGATION_MODE_NAME), propagation)
    );
    add_viewer_string(e, strings, line.addr());
    let collision = e.get(this, NiCollisionData::m_eCollisionMode);
    let line = typed_call!(
        FAMILY,
        0x00ea_cef0,
        get_viewer_string_collision(e, Ptr::new(COLLISION_MODE_NAME), collision)
    );
    add_viewer_string(e, strings, line.addr());
    let volume = e.get(this, NiCollisionData::m_pkModelABV);
    if volume != 0 {
        e.vcall(volume, 0x2c, &args![MODEL_ABV_TYPE_NAME, strings]);
    }
    let line = typed_call!(
        nimain::FAMILY,
        0x00a5_9af0,
        nimain::point3::get_viewer_string(
            e,
            Ptr::new(this.addr().wrapping_add(0xc)),
            Ptr::new(LOCAL_VELOCITY_NAME)
        )
    )
    .addr();
    add_viewer_string(e, strings, line);
    let line = typed_call!(
        nimain::FAMILY,
        0x00a5_9af0,
        nimain::point3::get_viewer_string(
            e,
            Ptr::new(this.addr().wrapping_add(0x18)),
            Ptr::new(WORLD_VELOCITY_NAME)
        )
    )
    .addr();
    add_viewer_string(e, strings, line);
}

// Typed from 00eada20
/// `NiCollisionData::CreateClone` (Xbox PDB).
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiCollisionData>,
    clone_process: u32,
) -> Ptr<NiCollisionData> {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x50u32));
    if block != 0 {
        let clone = typed_call!(FAMILY, 0x00ea_cd60, construct(e, Ptr::new(block)));
        typed_call!(
            FAMILY,
            0x00ea_d610,
            copy_members(e, this, clone, clone_process)
        );
        return clone;
    }
    typed_call!(
        FAMILY,
        0x00ea_d610,
        copy_members(e, this, Ptr::NULL, clone_process)
    );
    Ptr::NULL
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ea_d0b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ea_cd00, register_streamables(Ptr<NiCollisionData>, Ptr) -> bool),
        entry!(0x00ea_cd20, get_rtti(Ptr<NiCollisionData>) -> u32),
        entry!(0x00ea_cd30, get_velocity(Ptr<NiCollisionData>, Ptr) -> Ptr),
        entry!(0x00ea_cd60, construct(Ptr<NiCollisionData>) -> Ptr<NiCollisionData>),
        entry!(0x00ea_cde0, destruct(Ptr<NiCollisionData>)),
        entry!(0x00ea_ce50, set_model_space_abv(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_ceb0, initialize(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_cef0, get_viewer_string_collision(Ptr, u32) -> Ptr),
        entry!(0x00ea_cfd0, get_viewer_string_propagation(Ptr, u32) -> Ptr),
        entry!(0x00ea_d090, create_object() -> Ptr<NiCollisionData>),
        entry!(0x00ea_d0d0, find_ancestor_with_collision(Ptr<NiCollisionData>, Ptr) -> Ptr),
        entry!(0x00ea_d0f0, update_world_data(Ptr<NiCollisionData>, u32)),
        entry!(0x00ea_d1e0, create_world_vertices(Ptr<NiCollisionData>)),
        entry!(0x00ea_d250, update_world_vertices(Ptr<NiCollisionData>)),
        entry!(0x00ea_d2b0, is_equal(Ptr<NiCollisionData>, Ptr<NiCollisionData>) -> bool),
        entry!(0x00ea_d330, set_scene_graph_object(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_d380, create_obb(Ptr<NiCollisionData>, u32)),
        entry!(0x00ea_d550, convert_version(Ptr<NiCollisionData>, u32, u32)),
        entry!(0x00ea_d610, copy_members(Ptr<NiCollisionData>, Ptr<NiCollisionData>, u32)),
        entry!(0x00ea_d670, load_binary(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_d760, link_object(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_d7b0, save_binary(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_d870, get_viewer_strings(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_d8d0, add_viewer_strings(Ptr<NiCollisionData>, Ptr)),
        entry!(0x00ea_da20, create_clone(Ptr<NiCollisionData>, u32) -> Ptr<NiCollisionData>),
    ]
}
