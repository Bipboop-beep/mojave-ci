//! `NiString` buffer allocation, constructor, destructor, `ToFloat` and `strpbrk`.

use super::helpers::{ni_alloc, ni_free, INTERLOCKED_DECREMENT};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Header layout of an `NiString` heap block (`[size, refcount, len, chars...]`).
const HEADER_SIZE: u32 = 0x0c;
const HEADER_PLUS_NUL: u32 = 0x0d;
const FIELD_REF_COUNT: u32 = 0x04;
const FIELD_LENGTH: u32 = 0x08;
const NEG_REF_COUNT: u32 = 0x08;
const NEG_LENGTH: u32 = 0x04;

/// `"-0"` in `.rdata`, used by `ToFloat` to distinguish explicit zero from parse failure.
const MINUS_OR_ZERO: u32 = 0x0109_ec00;

pub(crate) fn cstr_len(e: &Engine, text: u32) -> u32 {
    u32::try_from(e.mem.cstr(text).len()).unwrap_or(u32::MAX)
}

// Typed from 00ecbf20
pub fn strpbrk(e: &mut Engine, string: Ptr, characters: Ptr) -> Ptr {
    let mut set = [false; 256];
    let mut p = characters.addr();
    loop {
        let byte = e.mem.u8(p);
        if byte == 0 {
            break;
        }
        p = p.wrapping_add(1);
        set[usize::from(byte)] = true;
    }
    let mut p = string.addr();
    loop {
        let byte = e.mem.u8(p);
        if byte == 0 {
            return Ptr::NULL;
        }
        p = p.wrapping_add(1);
        if set[usize::from(byte)] {
            return Ptr::new(p.wrapping_sub(1));
        }
    }
}

// Typed from 00a88b10
pub fn alloc_buffer(e: &mut Engine, text: Ptr) -> Ptr {
    if text.is_null() {
        return Ptr::NULL;
    }
    let length = cstr_len(e, text.addr());
    let asked = if length == 0 { 1 } else { length };
    let size = typed_call!(
        crate::geometry::FAMILY,
        0x00a8_8ac0,
        crate::geometry::nimain_lifecycle::growth_size(e, asked.wrapping_add(HEADER_PLUS_NUL))
    );
    let block = ni_alloc(e, size);
    e.mem.set_u32(block, size);
    let data = block.wrapping_add(HEADER_SIZE);
    e.mem.set_u32(block.wrapping_add(FIELD_REF_COUNT), 1);
    e.mem.set_u32(block.wrapping_add(FIELD_LENGTH), 0);
    if data == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, data, text.addr(), length.wrapping_add(1))
    );
    e.mem.set_u32(data.wrapping_sub(NEG_LENGTH), length);
    Ptr::new(data)
}

// Typed from 00a88b80
pub fn construct(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    let data = typed_call!(super::FAMILY, 0x00a8_8b10, alloc_buffer(e, text)).addr();
    e.mem.set_u32(this.addr(), data);
    if data != 0 {
        let length = cstr_len(e, data);
        e.mem.set_u32(data.wrapping_sub(NEG_LENGTH), length);
    }
    this
}

// Typed from 00a88bc0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr());
    if data == 0 {
        return;
    }
    let count = data.wrapping_sub(NEG_REF_COUNT);
    e.call(INTERLOCKED_DECREMENT, &args![count]);
    if e.mem.u32(count) == 0 {
        let data = e.mem.u32(this.addr());
        if data != 0 {
            ni_free(e, data.wrapping_sub(HEADER_SIZE));
            e.mem.set_u32(this.addr(), 0);
        }
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00a88c00
pub fn to_float(e: &mut Engine, this: Ptr, result: Ptr) -> bool {
    let text = e.mem.u32(this.addr());
    if text == 0 {
        return false;
    }
    let parsed = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a573,
        crate::crt::str2::atof(e, Ptr::new(text))
    );
    let value = x87_store32(parsed);
    e.mem.set_u32(result.addr(), x87_quiet_bits(value));
    if x87_load32(value) != 0.0 {
        return true;
    }
    let text = e.mem.u32(this.addr());
    if text == 0 {
        return false;
    }
    let found = typed_call!(
        super::FAMILY,
        0x00ec_bf20,
        strpbrk(e, Ptr::new(text), Ptr::new(MINUS_OR_ZERO))
    )
    .addr();
    if found == 0 {
        return false;
    }
    let offset = found.wrapping_sub(e.mem.u32(this.addr()));
    i32::from_ne_bytes(offset.to_ne_bytes()) >= 0 && offset != u32::MAX
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_bf20, strpbrk(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_8b10, alloc_buffer(Ptr) -> Ptr),
        entry!(0x00a8_8b80, construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_8bc0, destruct(Ptr)),
        entry!(0x00a8_8c00, to_float(Ptr, Ptr) -> bool),
    ]
}
