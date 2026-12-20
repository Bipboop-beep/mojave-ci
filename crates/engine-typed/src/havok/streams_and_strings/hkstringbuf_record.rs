use super::HkStringBuf;
use crate::havok::resource_lookup::resources::temporary_allocator as temp_allocator;
use crate::havok::streams_and_strings::hkstringbuf_dispatch::store_empty;
use crate::havok::streams_and_strings::hkstringbuf_dispatch::store_text;
use engine_core::prelude::*;

fn init_inplace(e: &mut Engine, this: Ptr<HkStringBuf>) {
    e.set(this, HkStringBuf::m_data, Ptr::new(this.addr() + 0xc));
    e.set(this, HkStringBuf::m_size, 0);
    e.set(this, HkStringBuf::m_capacityAndFlags, INPLACE_CAPACITY_WORD);
}

const INPLACE_CAPACITY_WORD: u32 = 0x8000_0080;

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00d61a50
pub fn hk_string_buf_hk_string_buf(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    text: Ptr,
) -> Ptr<HkStringBuf> {
    init_inplace(e, this);
    if text.is_null() {
        store_empty(e, this);
        return this;
    }
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e, crate::word_as(text)); registers text).i32();
    store_text(e, this, text, length);
    this
}

// Typed from 00d61b80
pub fn copy_constructor_allocates_a_block_for_a_large_buffer(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    other: Ptr<HkStringBuf>,
) -> Ptr<HkStringBuf> {
    init_inplace(e, this);
    let allocator = temp_allocator(e);
    let word = e.get(this, HkStringBuf::m_capacityAndFlags);
    let other_size = e.get(other, HkStringBuf::m_size);
    if ((word & CAPACITY_MASK) as i32) < other_size {
        if (word as i32) >= 0 {
            // Unreachable in the exe: the capacity word was just set with bit 31.
            let data = e.get(this, HkStringBuf::m_data);
            e.vcall(allocator, 0x10, &args![data, word & CAPACITY_MASK]);
        }
        let granted = e.with_stack(4, |e, request| {
            e.mem.set_i32(request.addr(), other_size);
            let block = e.vcall(allocator, 0xc, &args![request]).ptr::<()>();
            e.set(this, HkStringBuf::m_data, block);
            e.mem.u32(request.addr())
        });
        e.set(this, HkStringBuf::m_capacityAndFlags, granted);
    }
    let count = e.get(other, HkStringBuf::m_size);
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, count);
    let source = e.get(other, HkStringBuf::m_data);
    if count > 0 {
        for index in 0..count as u32 {
            let byte = e.mem.u8(source.addr().wrapping_add(index));
            e.mem.set_u8(data.addr().wrapping_add(index), byte);
        }
    }
    this
}
