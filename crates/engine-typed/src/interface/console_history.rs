//! Console output file and the history list of owned strings.
use super::FAMILY;
use engine_core::{
    prelude::*,
    typed_call,
    types::{NiTListItem, NiTPointerList},
};
const FILE_NAME: u32 = 0x810;
const FILE_NAME_SIZE: u32 = 0x104;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const LOG_SEEK_ORIGIN: u32 = 0x010a_2488;
const LINE_END: u32 = 0x0101_f520;
const BS_FILE_LOCAL_SIZE: u32 = 0x158;
const NODE_SIZE: u32 = 0x10;
const NODE_STRING: u32 = 0x08;
// Typed from 0071dd50
pub fn set_log_path(e: &mut Engine, this: Ptr, name: Ptr) {
    if name.is_null() {
        e.mem.set_u8(this.addr() + FILE_NAME, 0);
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                Ptr::new(this.addr() + FILE_NAME),
                FILE_NAME_SIZE,
                name
            )
        );
    }
}

// Typed from 0071dd90
pub fn append_line(e: &mut Engine, this: Ptr, text: Ptr) {
    if e.mem.u8(this.addr() + FILE_NAME) == 0 {
        return;
    }
    let length = if text.is_null() {
        0
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, text.addr())
        )
    };
    if length == 0 {
        return;
    }
    e.with_stack(BS_FILE_LOCAL_SIZE, |e, file| {
        typed_call!(
            crate::archives::FAMILY,
            0x00b0_0260,
            crate::archives::files::construct(
                e,
                file,
                Ptr::new(this.addr() + FILE_NAME),
                1u32,
                0x2800u32,
                1u8
            )
        );
        if e.call(BS_FILE_OPEN, &args![file, 0u32, 1u32]).bool() {
            let origin: u32 = e.global(LOG_SEEK_ORIGIN);
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_0590,
                crate::archives::files::seek(e, file, 0u32, origin)
            );
            typed_call!(
                crate::archives::FAMILY,
                0x00af_f950,
                crate::archives::files::write_f(e, file, text, length)
            );
            typed_call!(
                crate::archives::FAMILY,
                0x00af_f950,
                crate::archives::files::write_f(e, file, Ptr::new(LINE_END), 2u32)
            );
        }
        typed_call!(
            crate::archives::FAMILY,
            0x00af_fd10,
            crate::archives::files::close(e, file)
        );
        typed_call!(
            crate::archives::FAMILY,
            0x00af_f240,
            crate::archives::files::destruct(e, file)
        );
    });
}

// Typed from 0071dec0
pub fn destroy_list(e: &mut Engine, this: Ptr<NiTPointerList>) {
    typed_call!(FAMILY,0x0071_e070,clear(e, this); inline);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, this.addr())
    );
}

// Typed from 0071df20
pub fn push_front(e: &mut Engine, this: Ptr<NiTPointerList>, text: Ptr) {
    let node = typed_call!(FAMILY,0x0071_e0d0,allocate_node(e, this); inline);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_1c10,
        crate::forms::lifecycle::query(e, Ptr::new(node.addr() + NODE_STRING), text.addr())
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0049_fa20,
        crate::forms::inventory_updates::initialize_offset(e, Ptr::new(this.addr()), node)
    );
}

// Typed from 0071df60
pub fn push_back(e: &mut Engine, this: Ptr<NiTPointerList>, text: Ptr) {
    let node = typed_call!(FAMILY,0x0071_e0d0,allocate_node(e, this); inline);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_1c10,
        crate::forms::lifecycle::query(e, Ptr::new(node.addr() + NODE_STRING), text.addr())
    );
    e.call(0x0055_9a70, &args![this, node]);
}

// Typed from 0071dfa0
pub fn pop_front(e: &mut Engine, this: Ptr<NiTPointerList>, result: Ptr) -> Ptr {
    let head = e.get(this, NiTPointerList::m_pkHead);
    let next = e.mem.u32(head);
    e.set(this, NiTPointerList::m_pkHead, next);
    if next == 0 {
        e.set(this, NiTPointerList::m_pkTail, 0);
    } else {
        e.set(Ptr::<NiTListItem>::new(next), NiTListItem::m_pkPrev, 0);
    }
    e.with_stack(8, |e, temporary| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_47f0,
            crate::magic::methods::effectitem_query_in_order(
                e,
                temporary,
                Ptr::new(head + NODE_STRING)
            )
        );
        typed_call!(FAMILY,0x0071_e0f0,release_node(e, this, Ptr::new(head)); inline);
        let count = e.get(this, NiTPointerList::m_uiCount);
        e.set(this, NiTPointerList::m_uiCount, count.wrapping_sub(1));
        typed_call!(
            crate::magic::FAMILY,
            0x0040_47f0,
            crate::magic::methods::effectitem_query_in_order(e, result, temporary)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, temporary)
        );
    });
    result
}

// Typed from 0071e070
pub fn clear(e: &mut Engine, this: Ptr<NiTPointerList>) {
    let mut node = e.get(this, NiTPointerList::m_pkHead);
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        typed_call!(FAMILY,0x0071_e0f0,release_node(e, this, Ptr::new(current)); inline);
    }
    e.set(this, NiTPointerList::m_uiCount, 0);
    e.set(this, NiTPointerList::m_pkHead, 0);
    e.set(this, NiTPointerList::m_pkTail, 0);
}

// Typed from 0071e0d0
pub fn allocate_node(e: &mut Engine, this: Ptr<NiTPointerList>) -> Ptr {
    typed_call!(FAMILY,0x0071_e120,allocate(e, Ptr::new(this.addr() + 8)); inline)
}

// Typed from 0071e0f0
pub fn release_node(e: &mut Engine, this: Ptr<NiTPointerList>, node: Ptr) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(e, node.addr() + NODE_STRING, 0u32)
    );
    typed_call!(FAMILY,0x0071_e1a0,release(e, Ptr::new(this.addr() + 8), node); inline);
}

// Typed from 0071e120
pub fn allocate(e: &mut Engine, _this: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, NODE_SIZE)
    );
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY,0x0071_e1e0,construct_node(e, block); inline)
    }
}

// Typed from 0071e1a0
pub fn release(e: &mut Engine, _this: Ptr, node: Ptr) {
    if !node.is_null() {
        typed_call!(FAMILY,0x0071_e200,delete_node(e, node, 1u32); inline);
    }
}

// Typed from 0071e1e0
pub fn construct_node(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY,0x0071_e230,construct_string(e, this); inline);
    this
}

// Typed from 0071e200
pub fn delete_node(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0071_e250,destroy_node(e, this); inline);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0071e230
pub fn construct_string(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, Ptr::new(this.addr() + NODE_STRING))
    );
    this
}

// Typed from 0071e250
pub fn destroy_node(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY,0x0071_e270,destroy_string(e, this); inline);
}

// Typed from 0071e270
pub fn destroy_string(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, Ptr::new(this.addr() + NODE_STRING))
    );
}

/// This unit's translated functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_dd50, set_log_path(Ptr, Ptr)),
        entry!(0x0071_dd90, append_line(Ptr, Ptr)),
        entry!(0x0071_dec0, destroy_list(Ptr<NiTPointerList>)),
        entry!(0x0071_df20, push_front(Ptr<NiTPointerList>, Ptr)),
        entry!(0x0071_df60, push_back(Ptr<NiTPointerList>, Ptr)),
        entry!(0x0071_dfa0, pop_front(Ptr<NiTPointerList>, Ptr) -> Ptr),
        entry!(0x0071_e070, clear(Ptr<NiTPointerList>)),
        entry!(0x0071_e0d0, allocate_node(Ptr<NiTPointerList>) -> Ptr),
        entry!(0x0071_e0f0, release_node(Ptr<NiTPointerList>, Ptr)),
        entry!(0x0071_e120, allocate(Ptr) -> Ptr),
        entry!(0x0071_e1a0, release(Ptr, Ptr)),
        entry!(0x0071_e1e0, construct_node(Ptr) -> Ptr),
        entry!(0x0071_e200, delete_node(Ptr, u32) -> Ptr),
        entry!(0x0071_e230, construct_string(Ptr) -> Ptr),
        entry!(0x0071_e250, destroy_node(Ptr)),
        entry!(0x0071_e270, destroy_string(Ptr)),
    ]
}
