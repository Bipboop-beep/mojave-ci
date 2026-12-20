//! `bhkBvTreeShape`: its destructor, Cinfo copy, member copy, binary load and save, link
//! object, register streamables, display geometry build and destroy, can-share, the wrapped
//! shape release, link and viewer strings.
//!
//! **Threads.** Shapes are built and streamed on the thread that owns the world: `Threads::Both`
//! as the family. **Floats.** None of these do float arithmetic; words are moved as words.

use super::blend_controller::enter_scope;
use super::blend_controller::leave_scope;
use super::breakable_constraint::store_text;
use engine_core::ptr::Ptr;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `bhkShape` base functions: destructor body, `LinkObject`, `LoadBinary`, `SaveBinary`,
/// `CopyMembers`, `CopyCinfo`, `Link`, `CanShare` and `GetViewerStrings`.
/// `NiStream` read at the start of `LoadBinary` (`00a645b0`) and the stream's link-object
/// lookup (`00a63430`).
const STREAM_READ: u32 = 0x00a6_45b0;
const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
/// `NiGetViewerString` and the string array's resize and store.
/// `kernel32` `InterlockedIncrement` / `InterlockedDecrement` import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The vtable of `bhkBvTreeShape`, the object counter the destructor lowers and its RTTI
/// (whose first word is the class name).
const BV_TREE_SHAPE_VTABLE: u32 = 0x0104_dbac;
const BV_TREE_SHAPE_COUNT: u32 = 0x0126_82cc;
const BV_TREE_SHAPE_RTTI: u32 = 0x0126_82d0;
layout! {
    /// `bhkBvTreeShape` (Xbox PDB, 0x14 bytes): a `bhkShape`.
    pub struct BhkBvTreeShape: 0x14 {
        /// `phkObject` (Xbox PDB): the Havok bounding-volume tree.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB): the Cinfo, as `CreateCinfo` (virtual `+0xb4`) answers it.
        0x0C pInfo: Ptr,
        /// `eMaterial` (Xbox PDB).
        0x10 eMaterial: u32,
    }

    /// `hkBvTreeShapeCinfo` (Xbox PDB, 8 bytes).
    pub struct HkBvTreeShapeCinfo: 0x08 {
        /// `m_userData` (Xbox PDB).
        0x00 m_userData: u32,
        /// `m_shapeCollection` (Xbox PDB): the Havok shape collection.
        0x04 m_shapeCollection: Ptr,
    }
}

/// The container the tree's Havok object answers (virtual `+0x10`), or 0 when `this` or its
/// Havok object is null.
fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let tree = e.mem.u32(this + 8);
    if tree == 0 {
        return 0;
    }
    e.vcall(tree, 0x10, &args![]).u32()
}

/// The `bhkShape` that wraps the tree's shape collection: the collection is the container
/// minus 0x10 and the wrapper is its `+8`. Answers 0 when any link of the chain is null.
fn wrapped_shape(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    let collection = container.wrapping_sub(0x10);
    if collection == 0 {
        return 0;
    }
    e.mem.u32(collection + 8)
}

/// Calls `CreateCinfo` (virtual `+0xb4`, with the address of a scratch bool) and answers the
/// Cinfo.
fn create_cinfo(e: &mut Engine, this: u32) -> Ptr<HkBvTreeShapeCinfo> {
    let cinfo = e.with_stack(4, |e, created| e.vcall(this, 0xb4, &args![created]).u32());
    Ptr::new(cinfo)
}

// Typed from 00ca4da0
pub fn bhk_bv_tree_shape_destructor(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    e.mem.set_u32(this.addr(), BV_TREE_SHAPE_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(BV_TREE_SHAPE_COUNT);
    e.mem.set_u32(BV_TREE_SHAPE_COUNT, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4c50,
        crate::havok::lifecycle::bhk_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca4e10
pub fn bhk_bv_tree_shape_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    cinfo: Ptr<HkBvTreeShapeCinfo>,
) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    let container = container_of(e, this.addr());
    let collection = if container != 0 {
        container.wrapping_sub(0x10)
    } else {
        0
    };
    e.set(
        cinfo,
        HkBvTreeShapeCinfo::m_shapeCollection,
        Ptr::new(collection),
    );
}

// Typed from 00ca4e50
pub fn bhk_bv_tree_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    clone: Ptr,
    process: Ptr,
) {
    let cinfo = create_cinfo(e, this.addr());
    let collection = e.get(cinfo, HkBvTreeShapeCinfo::m_shapeCollection).addr();
    if collection != 0 {
        let wrapped = e.mem.u32(collection + 8);
        if wrapped != 0 && !e.vcall(wrapped, 0xd0, &args![process]).bool() {
            let copy = e.vcall(wrapped, 0x48, &args![process]).u32();
            let havok = if copy != 0 { e.mem.u32(copy + 8) } else { 0 };
            e.set(
                cinfo,
                HkBvTreeShapeCinfo::m_shapeCollection,
                Ptr::new(havok),
            );
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
}

// Typed from 00ca4ec0
pub fn bhk_bv_tree_shape_load_binary(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    e.call(STREAM_READ, &args![stream]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d00,
        crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let cinfo = create_cinfo(e, this.addr());
    e.set(cinfo, HkBvTreeShapeCinfo::m_shapeCollection, Ptr::new(0));
}

// Typed from 00ca4f00
pub fn bhk_bv_tree_shape_link_object(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    let cinfo = create_cinfo(e, this.addr());
    let linked = e.call(STREAM_GET_LINK_OBJECT, &args![stream]).u32();
    if linked != 0 {
        let havok = e.mem.u32(linked + 8);
        e.set(
            cinfo,
            HkBvTreeShapeCinfo::m_shapeCollection,
            Ptr::new(havok),
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_4cc0,
        crate::dispatch::forward::bhk_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ca4f40
pub fn bhk_bv_tree_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    stream: Ptr,
) -> u8 {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0x54, &args![stream]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0ad0,
        crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u8()
}

// Typed from 00ca4f80
pub fn bhk_bv_tree_shape_save_binary(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    let wrapped = wrapped_shape(e, this.addr());
    e.vcall(stream.addr(), 0x30, &args![wrapped]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d50,
        crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ca4fd0
pub fn bhk_bv_tree_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    first: u32,
    second: u32,
) {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0xd4, &args![first, second]);
    }
}

// Typed from 00ca5010
pub fn bhk_bv_tree_shape_destroy_display_geometry(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0xd8, &args![]);
    }
}

// Typed from 00ca5040
pub fn bhk_bv_tree_shape_can_share(e: &mut Engine, this: Ptr<BhkBvTreeShape>, other: Ptr) -> u8 {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        return e.vcall(wrapped, 0xd0, &args![other]).u8();
    }
    u8::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4ec0,
        crate::havok::world_shapes::bhk_shape_can_share(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ))
}

// Typed from 00ca5080
pub fn fn_00ca5080(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    let scope = enter_scope(e);
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 && e.call(INTERLOCKED_DECREMENT, &args![wrapped + 4]).u32() == 0 {
        e.vcall(wrapped, 4, &args![]);
    }
    leave_scope(e, scope);
}

// Typed from 00ca5130
pub fn bhk_bv_tree_shape_link(e: &mut Engine, this: Ptr<BhkBvTreeShape>, link: u32) {
    if link & 0xff != 0 {
        let wrapped = wrapped_shape(e, this.addr());
        if wrapped != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![wrapped + 4]);
        }
    } else {
        typed_call!(FAMILY, 0x00ca_5080, fn_00ca5080(e, this));
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e50,
        crate::havok::methods::bhk_shape_link(e, crate::word_as(this), crate::word_as(link))
    );
}

// Typed from 00ca5190
pub fn bhk_bv_tree_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_51c0,
        crate::havok::shape_queries_and_streams::bhkshape_object::bhk_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(BV_TREE_SHAPE_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    store_text(e, strings.addr(), text);
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0x60, &args![strings]);
    }
    leave_scope(e, scope);
}
