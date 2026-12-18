use super::HkStringBuf;
pub(super) use crate::havok::resource_lookup::resources::temporary_allocator as temp_allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

pub(in crate::havok) fn store_empty(e: &mut Engine, this: Ptr<HkStringBuf>) {
    let allocator = temp_allocator(e);
    let current = capacity(e, this);
    if current < 1 {
        let doubled = current.wrapping_add(current);
        let count = if doubled > 1 { doubled } else { 1 };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this.cast(), count, 1i32)
        );
    }
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, 1);
    e.mem.set_u8(data.addr(), 0);
}

pub(in crate::havok) fn store_text(e: &mut Engine, this: Ptr<HkStringBuf>, text: Ptr, length: i32) {
    let wanted = length.wrapping_add(1);
    let allocator = temp_allocator(e);
    reserve_for(e, allocator, this, wanted);
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, wanted);
    e.mem.set_u8(data.addr().wrapping_add(length as u32), 0);
    let data = e.get(this, HkStringBuf::m_data);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e, crate::word_as(data), crate::word_as(text), crate::word_as(length)); words data, text, length);
}

pub(crate) fn capacity(e: &Engine, this: Ptr<HkStringBuf>) -> i32 {
    (e.get(this, HkStringBuf::m_capacityAndFlags) & CAPACITY_MASK) as i32
}

pub(crate) fn reserve_for(e: &mut Engine, allocator: u32, this: Ptr<HkStringBuf>, wanted: i32) {
    let current = capacity(e, this);
    if current < wanted {
        let doubled = current.wrapping_add(current);
        let count = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this.cast(), count, 1i32)
        );
    }
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00d61c10
pub fn hk_string_buf_operator_assign(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    text: Ptr,
) -> Ptr<HkStringBuf> {
    if text.is_null() {
        store_empty(e, this);
        return this;
    }
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e, text)
    );
    store_text(e, this, text, length);
    this
}
