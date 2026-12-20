//! `NiSortAdjustNode` (`gamebryo-033`, 10 functions):
//! construction, cloning, visibility sorting-flag adjustment, equality, and binary streaming.

use super::helpers::{ni_new, ni_sized_delete, stream_io_one, stream_io_stack};
use super::node;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_SORT_ADJUST_NODE_RTTI: u32 = 0x011f_5ed8;
const NI_SORT_ADJUST_NODE_VTABLE: u32 = 0x010a_0384;
const NI_SORT_ADJUST_NODE_SIZE: u32 = 0xb0;
const FIELD_SORTING_MODE: u32 = 0xac;

const STREAM_VERSION: u32 = 0xd8;
const VERSION_20_0_0_4: u32 = 0x1400_0004;

const CULLER_VISIBLE: u32 = 0x08;
const OBJECT_FLAGS: u32 = 0x30;
const SORT_FLAG: u32 = 0x40;

fn init_sort_adjust_node(e: &mut Engine, block: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, Ptr::new(block), 0)
    );
    e.mem.set_u32(block, NI_SORT_ADJUST_NODE_VTABLE);
    e.mem.set_u32(block + FIELD_SORTING_MODE, 0);
}

// Typed from 00a95290
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_dce0,
        node::process_clone(e, this, process.addr())
    );
}

// Typed from 00a952a0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_SORT_ADJUST_NODE_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    init_sort_adjust_node(e, block);
    Ptr::new(block)
}

// Typed from 00a952e0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_e600,
        node::is_equal(e, this, other.addr())
    ) {
        return false;
    }
    e.mem.u32(this.addr() + FIELD_SORTING_MODE) == e.mem.u32(other.addr() + FIELD_SORTING_MODE)
}

// Typed from 00a95310
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SORT_ADJUST_NODE_RTTI)
}

// Typed from 00a95320
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_SORT_ADJUST_NODE_VTABLE);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SORT_ADJUST_NODE_SIZE);
    }
    this
}

// Typed from 00a95350
pub fn on_visible(e: &mut Engine, this: Ptr, culler: Ptr) {
    let off = e.mem.u32(this.addr() + FIELD_SORTING_MODE) != 1;
    let before = e.mem.u32(e.mem.u32(culler.addr() + CULLER_VISIBLE) + 4);
    typed_call!(
        crate::culling::FAMILY,
        0x00a5_dbe0,
        crate::culling::visible::node_on_visible(e, this.cast(), culler.cast())
    );
    let visible = e.mem.u32(culler.addr() + CULLER_VISIBLE);
    let after = e.mem.u32(visible + 4);
    let mut index = before;
    while index < after {
        let object = e
            .mem
            .u32(e.mem.u32(visible).wrapping_add(index.wrapping_mul(4)));
        let flags = e.mem.u32(object + OBJECT_FLAGS);
        let flags = if off {
            flags & !SORT_FLAG
        } else {
            flags | SORT_FLAG
        };
        e.mem.set_u32(object + OBJECT_FLAGS, flags);
        index += 1;
    }
}

// Typed from 00a953b0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, NI_SORT_ADJUST_NODE_SIZE);
    let clone = if block != 0 {
        init_sort_adjust_node(e, block);
        block
    } else {
        0
    };
    typed_call!(
        super::FAMILY,
        0x00a5_dc80,
        node::copy_members(e, this, clone, cloning.addr())
    );
    let mode = e.mem.u32(this.addr() + FIELD_SORTING_MODE);
    e.mem.set_u32(clone.wrapping_add(FIELD_SORTING_MODE), mode);
    Ptr::new(clone)
}

// Typed from 00a95410
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_e9d0,
        node::link_object(e, this, stream.addr())
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION) < VERSION_20_0_0_4 {
        typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
    }
}

// Typed from 00a95440
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    typed_call!(super::FAMILY, 0x00a5_dd40, node::load_binary(e, this, s));
    let mode = e.with_stack(8, |e, frame| {
        let (value, sizes) = (frame.addr(), frame.addr() + 4);
        stream_io_one(e, stream, false, value, 4, sizes, 4);
        e.mem.u32(value)
    });
    e.mem.set_u32(this.addr() + FIELD_SORTING_MODE, mode);
    if i32::from_ne_bytes(mode.to_ne_bytes()) >= 2 {
        e.mem.set_u32(this.addr() + FIELD_SORTING_MODE, 0);
    }
    if e.mem.u32(s + STREAM_VERSION) < VERSION_20_0_0_4 {
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
    }
}

// Typed from 00a954b0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_e880,
        node::save_binary(e, this, stream.addr())
    );
    stream_io_stack(e, stream, true, this.addr() + FIELD_SORTING_MODE, 4);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_5290, process_clone(Ptr, Ptr)),
        entry!(0x00a9_52a0, create_object() -> Ptr),
        entry!(0x00a9_52e0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_5310, get_rtti() -> Ptr),
        entry!(0x00a9_5320, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_5350, on_visible(Ptr, Ptr)),
        entry!(0x00a9_53b0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_5410, link_object(Ptr, Ptr)),
        entry!(0x00a9_5440, load_binary(Ptr, Ptr)),
        entry!(0x00a9_54b0, save_binary(Ptr, Ptr)),
    ]
}
