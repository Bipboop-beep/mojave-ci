//! `NiParticleMeshesData`: binary load and save, the active vertex count, streamables, equality,
//! RTTI, the constructor and destructor body, particle removal, the mesh update, creation, link
//! and viewer strings.

use super::{lines_data, particles_data};
use crate::native::float_precision;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiParticleMeshesData::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLE_MESHES_DATA_RTTI: u32 = 0x011f_5f0c;

layout! {
    /// `NiParticleMeshesData` (Xbox PDB), 0x78 bytes (the sized delete frees 0x78): its own
    /// fields at the PC offsets the code uses, and the inherited ones this unit reads.
    pub struct NiParticleMeshesData: 0x78 {
        /// `NiGeometryData::m_usVertices` (Xbox PDB), 16 bits.
        0x08 m_usVertices: u16,
        /// `NiGeometryData::m_pkVertex` (Xbox PDB).
        0x20 m_pkVertex: u32,
        /// `NiParticlesData::m_bIsOldRotatingParticlesObject` (Xbox PDB).
        0x40 m_bIsOldRotatingParticlesObject: u8,
        /// `NiParticlesData::m_pfRadii` (Xbox PDB).
        0x4c m_pfRadii: u32,
        /// `NiParticlesData::m_usActive` (Xbox PDB), 16 bits.
        0x50 m_usActive: u16,
        /// `NiParticlesData::m_pfSizes` (Xbox PDB).
        0x54 m_pfSizes: u32,
        /// `NiParticlesData::m_pkRotations` (Xbox PDB).
        0x58 m_pkRotations: u32,
        /// `m_spParticleMeshes` (Xbox PDB): the `NiNode` holding one mesh per particle.
        0x70 m_spParticleMeshes: u32,
        /// `m_bNeedsPropertyEffectUpdate` (Xbox PDB).
        0x74 m_bNeedsPropertyEffectUpdate: u8,
    }
}

/// `NiNode`'s children array (`m_kChildren` base, +0xa0) and the node's virtuals used here:
/// +0xec detaches the child at an index into a pointer out-parameter, +0xf0 detaches the child
/// at an index, +0xf8 sets the child at an index.
const NODE_CHILDREN: u32 = 0xa0;
const NODE_DETACH_CHILD_AT_OUT: u32 = 0xec;
const NODE_DETACH_CHILD_AT: u32 = 0xf0;
const NODE_SET_AT: u32 = 0xf8;
/// `NiParticleMeshesData`'s vtable (its RTTI names `NiParticleMeshesData`).
const NI_PARTICLE_MESHES_DATA_VTABLE: u32 = 0x010a_09bc;
/// The import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word); the viewer-string array's set-size
/// (`0096ad30`) and set-at (`0096ae90`).
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;

/// `value`'s low 16 bits, as the exe keeps an index.
fn low16(value: u32) -> u32 {
    value & 0xffff
}

/// Drops one reference of the counted object at `object` (`InterlockedDecrement` of its
/// count at +4; at zero its virtual +4).
pub(super) fn release(e: &mut Engine, object: u32) {
    if object != 0 {
        let count = e
            .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32();
        if count == 0 {
            e.vcall(object, 4, &args![]);
        }
    }
}

/// The counted assignment of `object` to the pointer at `slot`: nothing when it is already
/// there; otherwise the old one released, `object` stored and counted.
pub(super) fn assign(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    release(e, old);
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

// Typed from 00a98a10
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6cf0,
        crate::nimain::particles_data::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00a98a30
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr<NiParticleMeshesData>, count: u16) {
    let base = this.addr();
    let mut index = count;
    if count < e.mem.u16(base + 0x50) {
        loop {
            let node = e.mem.u32(base + 0x70);
            e.vcall(node, NODE_DETACH_CHILD_AT, &args![u32::from(index)]);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(base + 0x50) {
                break;
            }
        }
    }
    let vertices = e.mem.u16(base + 0x08);
    let active = if count > vertices { vertices } else { count };
    e.mem.set_u16(base + 0x50, active);
}

// Typed from 00a98a80
pub fn register_streamables(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a8_a9b0,
        lines_data::register_streamables(e, this.cast(), stream)
    ) {
        return false;
    }
    let node = e.mem.u32(this.addr() + 0x70);
    e.vcall(node, 0x54, &args![stream]);
    true
}

// Typed from 00a98ab0
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_7290,
        crate::nimain::particles_data::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    let node = e.mem.u32(this.addr() + 0x70);
    e.vcall(stream.addr(), 0x30, &args![node]);
}

// Typed from 00a98ad0
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticleMeshesData>, other: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6a30,
        crate::nimain::particles_data::is_equal(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    let node = e.mem.u32(this.addr() + 0x70);
    let other_node = e.mem.u32(other.addr() + 0x70);
    e.vcall(node, 0x5c, &args![other_node]).bool()
}

// Typed from 00a98b00
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLE_MESHES_DATA_RTTI)
}

// Typed from 00a98b10
pub fn constructor(e: &mut Engine, this: Ptr<NiParticleMeshesData>) -> Ptr<NiParticleMeshesData> {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a9_63f0,
        particles_data::construct(e, this.cast())
    );
    e.mem.set_u32(base, NI_PARTICLE_MESHES_DATA_VTABLE);
    e.mem.set_u32(base + 0x70, 0);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let node = if block == 0 {
        0
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    };
    assign(e, base + 0x70, node);
    e.mem.set_u8(base + 0x74, 0);
    this
}

// Typed from 00a98b90
pub fn destructor_body(e: &mut Engine, this: Ptr<NiParticleMeshesData>) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base, NI_PARTICLE_MESHES_DATA_VTABLE);
    let node = e.mem.u32(base + 0x70);
    if node != 0 {
        release(e, node);
        e.mem.set_u32(base + 0x70, 0);
    }
    let node = e.mem.u32(base + 0x70);
    release(e, node);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_6800,
        crate::dispatch::runtime_objects::destruct_2(e, crate::word_as(this))
    ))
    .u32()
}

// Typed from 00a98bf0
pub fn remove_particle(e: &mut Engine, this: Ptr<NiParticleMeshesData>, index: u32) {
    let base = this.addr();
    let last = u32::from(e.mem.u16(base + 0x50).wrapping_sub(1));
    let node = e.mem.u32(base + 0x70);
    if low16(index) == last {
        e.vcall(node, NODE_DETACH_CHILD_AT, &args![last]);
        typed_call!(
            crate::particles::FAMILY,
            0x00a9_64c0,
            crate::particles::data::particles_remove_particle(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        return;
    }
    e.with_stack(4, |e, temporary| {
        e.mem.set_u32(temporary.addr(), 0);
        e.vcall(node, NODE_DETACH_CHILD_AT_OUT, &args![last, temporary]);
        let node = e.mem.u32(base + 0x70);
        let short_index = low16(index);
        e.vcall(node, NODE_DETACH_CHILD_AT, &args![short_index]);
        let node = e.mem.u32(base + 0x70);
        let mesh = e.mem.u32(temporary.addr());
        e.vcall(node, NODE_SET_AT, &args![short_index, mesh]);
        let mesh = e.mem.u32(temporary.addr());
        release(e, mesh);
    });
    typed_call!(
        crate::particles::FAMILY,
        0x00a9_64c0,
        crate::particles::data::particles_remove_particle(
            e,
            crate::word_as(this),
            crate::word_as(index)
        )
    );
}

// Typed from 00a98c90
/// Unnamed in the engine map (`thiscall`, no stack word): by its body the update of the
/// particle meshes from the data. For each active particle with a mesh (the node's
/// children array, +0xa0): the mesh's local translation (+0x58) becomes the particle's
/// vertex, its local rotation (+0x34) the particle's rotation when there are rotations
/// (`NiQuaternion::ToRotation`), and its local scale (+0x64) `|size * radius|` (each step
/// stored as a float).
pub fn meshes_update(e: &mut Engine, this: Ptr<NiParticleMeshesData>) {
    let base = this.addr();
    let mut i = 0u32;
    let mut vertex = 0u32;
    let mut rotation = 0u32;
    while i < u32::from(e.mem.u16(base + 0x50)) {
        let node = e.mem.u32(base + 0x70);
        let children = e.mem.u32(node.wrapping_add(NODE_CHILDREN));
        let mesh = e.mem.u32(children.wrapping_add(4 * i));
        if mesh != 0 {
            let vertices = e.mem.u32(base + 0x20).wrapping_add(vertex);
            for word in 0..3 {
                let value = e.mem.u32(vertices.wrapping_add(4 * word));
                e.mem.set_u32(mesh.wrapping_add(0x58 + 4 * word), value);
            }
            let rotations = e.mem.u32(base + 0x58);
            if rotations != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x004f_0180,
                    crate::animation::bip::to_rotation(
                        e,
                        crate::word_as(rotations.wrapping_add(rotation)),
                        crate::word_as(mesh.wrapping_add(0x34))
                    )
                );
            }
            let sizes = e.mem.u32(base + 0x54);
            let size = e.mem.u32(sizes.wrapping_add(4 * i));
            let radii = e.mem.u32(base + 0x4c);
            let radius = e.mem.u32(radii.wrapping_add(4 * i));
            e.mem
                .set_u32(mesh.wrapping_add(0x64), scale_of(size, radius));
        }
        rotation = rotation.wrapping_add(0x10);
        i += 1;
        vertex = vertex.wrapping_add(0xc);
    }
}

/// `|size * radius|`: the product as the x87 computes it at the running thread's precision
/// (24 bits on main, 53 on the others) and stores it as a float, then the float's magnitude
/// (`FABS`, a NaN quieted by the store).
fn scale_of(size: u32, radius: u32) -> u32 {
    let product = f64::from(f32::from_bits(size)) * f64::from(f32::from_bits(radius));
    let stored = if float_precision() {
        crate::native::to_float(crate::native::round_to_24_bits(product))
    } else {
        crate::native::to_float(product)
    };
    engine_core::x87::x87_quiet_bits(stored.to_bits()) & 0x7fff_ffff
}

// Typed from 00a98d30
/// Unnamed in the engine map (a function Ghidra did not create; the creation function the
/// stream registers for `NiParticleMeshesData`, `0109f0e0`): a new particle meshes data
/// (0x78 bytes from `00aa13e0`, [`constructor`]) with `m_bIsOldRotatingParticlesObject`
/// (+0x40) set. When the allocation fails the exe still writes that byte at address 0x40.
pub fn create(e: &mut Engine) -> Ptr<NiParticleMeshesData> {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x78u32)
    );
    let object = if block == 0 {
        0
    } else {
        let constructed: Ptr<NiParticleMeshesData> =
            typed_call!(super::FAMILY, 0x00a9_8b10, constructor(e, Ptr::new(block)));
        constructed.addr()
    };
    e.mem.set_u8(object.wrapping_add(0x40), 1);
    Ptr::new(object)
}

// Typed from 00a98d60
pub fn link_object(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_a9a0,
        lines_data::link_object(e, this.cast(), stream)
    );
    let node = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign(e, this.addr() + 0x70, node);
}

// Typed from 00a98dc0
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiParticleMeshesData>,
    flags: u32,
) -> Ptr<NiParticleMeshesData> {
    typed_call!(super::FAMILY, 0x00a9_8b90, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x78u32)
        );
    }
    this
}

// Typed from 00a98de0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticleMeshesData>, strings: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_7420,
        crate::nimain::particles_data::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(NI_PARTICLE_MESHES_DATA_RTTI);
    let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        let count = u32::from(e.mem.u16(strings.addr() + 0xa));
        if count >= u32::from(e.mem.u16(strings.addr() + 8)) {
            let grow_by = u32::from(e.mem.u16(strings.addr() + 0xe));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_ad30,
                crate::ai::run_0096ad00::fn_0096ad30(
                    e,
                    crate::word_as(strings),
                    crate::word_as(grow_by + count)
                )
            );
        }
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(count),
                crate::word_as(slot)
            )
        );
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_8a10, load_binary(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8a30,
            set_active_vertex_count(Ptr<NiParticleMeshesData>, u16)
        ),
        entry!(
            0x00a9_8a80,
            register_streamables(Ptr<NiParticleMeshesData>, Ptr) -> bool
        ),
        entry!(0x00a9_8ab0, save_binary(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8ad0,
            is_equal(Ptr<NiParticleMeshesData>, Ptr) -> bool
        ),
        entry!(0x00a9_8b00, get_rtti() -> Ptr),
        entry!(
            0x00a9_8b10,
            constructor(Ptr<NiParticleMeshesData>) -> Ptr<NiParticleMeshesData>
        ),
        entry!(
            0x00a9_8b90,
            destructor_body(Ptr<NiParticleMeshesData>) -> u32
        ),
        entry!(0x00a9_8bf0, remove_particle(Ptr<NiParticleMeshesData>, u32)),
        entry!(0x00a9_8c90, meshes_update(Ptr<NiParticleMeshesData>)),
        entry!(0x00a9_8d30, create() -> Ptr<NiParticleMeshesData>),
        entry!(0x00a9_8d60, link_object(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8dc0,
            scalar_deleting_destructor(Ptr<NiParticleMeshesData>, u32) -> Ptr<NiParticleMeshesData>
        ),
        entry!(
            0x00a9_8de0,
            get_viewer_strings(Ptr<NiParticleMeshesData>, Ptr)
        ),
    ]
}
