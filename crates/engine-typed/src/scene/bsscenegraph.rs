//! `BSMain/bsscenegraph.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSSceneGraph` is an `NiNode` (0xC0 bytes on PC) that owns a camera, a
//! culling process and a visible array. Its constructor builds the root
//! node, a camera node under it and (unless one is passed) a camera;
//! `SetCameraFOV` builds the camera's view frustum from a field of view, the
//! far distance and the viewport (or the renderer's target) proportions;
//! `SetViewDistanceBasedOnFrameRate` moves the far plane by the frame time
//! when the `bAutoViewDistance` setting is on.
//!
//! The settings the code reads are `Setting` objects whose value is the word
//! at +4 (their names are in the exe's static initializers, e.g.
//! `00fbbf80` for `fNearDistance:Display`). The code tests each setting's
//! address for null before reading it; the addresses are constants, so only
//! the non-null branch runs and the other one is left out.
//!
//! x87: values are computed in `f64` (the game's 53-bit precision) and
//! rounded to `f32` at each `float` store; every `FLD` of a `float` goes
//! through `x87_quiet`.
//!
//! Not translated: the C++ exception-unwinding frames (constructor,
//! destructor, `SetViewDistanceBasedOnFrameRate`) and the constructor's
//! stack cookie check; those functions carry the `Translation incomplete`
//! marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiAVObject;
crate::image! {pub struct NiCamera / NiCameraImage: 0x114 {
0 prefix:[u8;248], 0xf8 m_fMinNearPlaneDist:f32,0xfc m_fMaxFarNearRatio:f32,0x100 m_kPort_m_left:f32,0x104 m_kPort_m_right:f32,0x108 m_kPort_m_top:f32,0x10c m_kPort_m_bottom:f32,0x110 m_fLODAdjust:f32,
}}

/// Address of the `BSSceneGraph` vtable.
pub(crate) const BS_SCENE_GRAPH_VTABLE: u32 = 0x010c_2714;
/// Address of `BSSceneGraph`'s run-time type information.
pub(crate) const BS_SCENE_GRAPH_RTTI: u32 = 0x0120_3180;
/// Size of a `BSSceneGraph` on PC (the Xbox build is 0xF0).
pub(crate) const BS_SCENE_GRAPH_SIZE: u32 = 0xc0;

// Settings (the value word of each `Setting`).

/// `fNearDistance:Display` (`float`; setting at `01203144`).
const NEAR_DISTANCE: u32 = 0x0120_3148;
/// `fDefaultFOV:Display` (`float`; setting at `01203150`).
const DEFAULT_FOV: u32 = 0x0120_3154;

// Constants read from the exe.

// Other globals.

/// The memory manager instance (`this` of the allocator `00aa3e40`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The handle the constructor compares a new name string with before
/// releasing it (read from memory as the code does).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// `"%sRoot Node"`, `"%sRoot CameraNode"` and `"%sRoot Camera"`.
const ROOT_NODE_FORMAT: u32 = 0x010c_2700;
const ROOT_CAMERA_NODE_FORMAT: u32 = 0x010c_26ec;
const ROOT_CAMERA_FORMAT: u32 = 0x010c_26dc;

// Callees.
/// The memory manager's allocation (`00aa3e40`, thiscall, size).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// The memory manager's free (`00aa4060`, thiscall, block).
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

/// Makes an `NiFixedString` handle from a C string (`00a5b690`, cdecl).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;

/// Imported `InterlockedDecrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Vtable slots (byte offsets).
const SLOT_DELETE_THIS: u32 = 0x04;
/// The culling process's slot called with 1 by the destructor (its
/// deleting destructor in the Xbox PDB).
const SLOT_CULLER_DELETE: u32 = 0x40;

/// `NiAVObject::m_kLocal.m_Rotate` on PC (nine floats).
const LOCAL_ROTATE: u32 = 0x34;

crate::image! {
    /// `BSSceneGraph` (Xbox PDB), 0xC0 bytes on PC (members 0x24 lower than
    /// in the Xbox PDB).
    pub struct BSSceneGraph / BSSceneGraphImage: 0xc0 {
0x0 reserved_0: [u8; 172],
0xAC spCamera: Ptr = u32,
0xB0 pVisArray: Ptr = u32,
0xB4 pCuller: Ptr = u32,
0xB8 bMenuSceneGraph: bool,
0xb9 reserved_b9: [u8; 3],
0xBC fCurrentFOV: f32,
}
}

type Graph = Ptr<BSSceneGraph>;

/// A `float` from memory as `FLD` loads it.
fn load_float(e: &Engine, address: u32) -> f64 {
    x87_quiet(e.mem.f32(address)) as f64
}

/// Formats `"<prefix><suffix>"` into a 0x200-byte stack buffer and makes an
/// `NiFixedString` of it; returns the handle (the buffer is on the stack,
/// so the code's null-buffer branch never runs).
fn root_name(e: &mut Engine, buffer: Ptr, format: u32, prefix: u32) -> u32 {
    engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0x200u32, format, prefix]); words buffer, 0x200u32, format, prefix);
    e.call(FIXED_STRING_CREATE, &args![buffer]).u32()
}

// Typed from 00c517b0
/// Initialize a scene graph with no camera or visible entries.
// Translation incomplete: 00c517b0 - C++ exception unwinding frame and the stack cookie check (00ec408c) are not translated.
pub fn bs_scene_graph_bs_scene_graph(
    e: &mut Engine,
    this: Graph,
    name: u32,
    menu_scene_graph: bool,
    camera: Ptr,
) -> Graph {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(this), crate::word_as(0u32))
    );
    e.mem.set_u32(this.addr(), BS_SCENE_GRAPH_VTABLE);
    // `NiPointer` initialised to null (its reference increment is skipped
    // since the pointer just stored is null).
    e.set(this, BSSceneGraph::spCamera, Ptr::NULL);
    e.set(this, BSSceneGraph::bMenuSceneGraph, menu_scene_graph);
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 200u32])
        .u32();
    let culler = if block == 0 {
        0
    } else {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0eb0, crate::cell_refs::lifecycle::culling_process_construct(e,crate::word_as(block),crate::word_as(0u32)); registers block, 0u32).u32()
    };
    e.set(this, BSSceneGraph::pCuller, Ptr::new(culler));
    e.set(this, BSSceneGraph::pVisArray, Ptr::NULL);

    // The three name handles have distinct addresses below one reused format buffer.
    e.with_stack(0x258, |e, frame| {
        let buffer: Ptr = Ptr::new(frame.addr() + 0x58);
        // "<name>Root Node": the temporary handle is released inline unless it
        // is the value at `0109b220`.
        let handle = root_name(e, buffer, ROOT_NODE_FORMAT, name);
        {
            let slot: Ptr = Ptr::new(frame.addr() + 0x18);
            e.mem.set_u32(slot.addr(), handle);
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b950,
                crate::nimain::object_net::set_name(e, crate::word_as(this), crate::word_as(slot))
            );
            let handle = e.mem.u32(slot.addr());
            if handle != e.mem.u32(EMPTY_FIXED_STRING) {
                e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
            }
        }

        // The camera node.
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0xacu32)); registers 0xacu32).u32();
        let camera_node = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e,crate::word_as(block),crate::word_as(0u32)); registers block, 0u32).u32()
        };
        let handle = root_name(e, buffer, ROOT_CAMERA_NODE_FORMAT, name);
        {
            let slot: Ptr = Ptr::new(frame.addr() + 0x0c);
            e.mem.set_u32(slot.addr(), handle);
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b950,
                crate::nimain::object_net::set_name(
                    e,
                    crate::word_as(camera_node),
                    crate::word_as(slot)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81d0,
                crate::cell_refs::operations::fixed_string_release(e, crate::word_as(slot))
            );
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ed10,
            crate::scene::children::attach_child(
                e,
                crate::word_as(this),
                crate::word_as(camera_node),
                crate::word_as(1u32)
            )
        );

        let holder = this.addr() + 0xac;
        if !camera.is_null() {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(holder),
                    crate::word_as(camera)
                )
            );
        } else {
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x114u32)); registers 0x114u32).u32();
            let new_camera = if block == 0 {
                0
            } else {
                engine_core::typed_call!(crate::culling::FAMILY, 0x00a7_12f0, crate::culling::camera::camera_new(e,crate::word_as(block)); registers block).u32()
            };
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(holder),
                    crate::word_as(new_camera)
                )
            );
            let handle = root_name(e, buffer, ROOT_CAMERA_FORMAT, name);
            {
                let slot: Ptr = frame;
                e.mem.set_u32(slot.addr(), handle);
                let camera = e.get(this, BSSceneGraph::spCamera);
                engine_core::typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_b950,
                    crate::nimain::object_net::set_name(
                        e,
                        crate::word_as(camera),
                        crate::word_as(slot)
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81d0,
                    crate::cell_refs::operations::fixed_string_release(e, crate::word_as(slot))
                );
            }

            let camera = e.get(this, BSSceneGraph::spCamera).cast::<NiCamera>();
            e.set(camera, NiCamera::m_kPort_m_left, 0.0);
            e.set(camera, NiCamera::m_kPort_m_right, 1.0);
            e.set(camera, NiCamera::m_kPort_m_top, 1.0);
            e.set(camera, NiCamera::m_kPort_m_bottom, 0.0);
            let rotation: [f32; 9] = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
            let camera = e.get(this, BSSceneGraph::spCamera);
            for (i, value) in rotation.iter().enumerate() {
                e.mem.set_f32(
                    camera.addr() + LOCAL_ROTATE + 4 * u32::try_from(i).unwrap(),
                    *value,
                );
            }
            let camera = e.get(this, BSSceneGraph::spCamera).cast::<NiCamera>();
            e.set(camera, NiCamera::m_fMinNearPlaneDist, 1.0);
            let near = load_float(e, NEAR_DISTANCE);
            let far = engine_core::typed_call!(crate::culling::FAMILY, 0x00c5_2450, crate::culling::scene_graph::far_distance(e,crate::word_as(this)); registers this).f32();
            e.set(
                camera,
                NiCamera::m_fMaxFarNearRatio,
                f32::from_bits(x87_store32(x87_div(x87_load32(far.to_bits()), near))),
            );
            let fov = x87_quiet(e.mem.f32(DEFAULT_FOV));
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00c5_2020,
                crate::culling::scene_graph::set_camera_fov(
                    e,
                    crate::word_as(this),
                    crate::word_as(fov),
                    crate::word_as(true),
                    crate::word_as(0u32),
                    crate::word_as(false)
                )
            );
        }

        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00c5_1f20,
            crate::culling::scene_graph::camera_under_first_child(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6780,
            crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    });
    let flags_field = this.cast::<NiAVObject>();
    let flags = e.get(flags_field, NiAVObject::m_uFlags);
    e.set(flags_field, NiAVObject::m_uFlags, flags | 0x2000);
    this
}

// Typed from 00c51df0
/// Clear the graph's camera reference during node teardown.
// Translation incomplete: 00c51df0 - C++ exception unwinding frame is not translated.
pub fn fn_00c51df0(e: &mut Engine, this: Graph) {
    e.mem.set_u32(this.addr(), BS_SCENE_GRAPH_VTABLE);
    let holder = this.addr() + 0xac;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(holder), crate::word_as(0u32))
    );
    let culler = e.get(this, BSSceneGraph::pCuller);
    if !culler.is_null() {
        e.vcall(culler.addr(), SLOT_CULLER_DELETE, &args![1u32]);
    }
    let visible = e.get(this, BSSceneGraph::pVisArray);
    if !visible.is_null() {
        let first = e.mem.u32(visible.addr());
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(first))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, visible]);
    }
    let camera = e.mem.u32(holder);
    if camera != 0 && e.call(INTERLOCKED_DECREMENT, &args![camera + 4]).u32() == 0 {
        e.vcall(camera, SLOT_DELETE_THIS, &args![]);
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, crate::word_as(this))
    );
}

// Typed from 00c52830
/// Destroy the scene graph and optionally free its 192 bytes.
pub fn bs_scene_graph_scalar_deleting_destructor(e: &mut Engine, this: Graph, flags: u32) -> Graph {
    typed_call!(FAMILY, 0x00c5_1df0, fn_00c51df0(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(
                e,
                crate::word_as(this),
                crate::word_as(BS_SCENE_GRAPH_SIZE)
            )
        );
    }
    this
}

// Typed from 00c52870
/// Return the scene graph type descriptor.
pub fn bs_scene_graph_get_rtti(_e: &mut Engine, _this: Graph) -> u32 {
    BS_SCENE_GRAPH_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_17b0,
            bs_scene_graph_bs_scene_graph(Ptr<BSSceneGraph>, u32, bool, Ptr) -> Ptr<BSSceneGraph>
        ),
        entry!(0x00c5_1df0, fn_00c51df0(Ptr<BSSceneGraph>)),
        entry!(
            0x00c5_2830,
            bs_scene_graph_scalar_deleting_destructor(Ptr<BSSceneGraph>, u32) -> Ptr<BSSceneGraph>
        ),
        entry!(
            0x00c5_2870,
            bs_scene_graph_get_rtti(Ptr<BSSceneGraph>) -> u32
        ),
    ]
}
