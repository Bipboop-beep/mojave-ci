//! DirectShow base-classes COM/filter/pin/allocator/async-reader routines (`009f9980`..`009fe960`).
//! `009f996e`, the `XInputGetState` thunk before them, is the wrapped family's.

use engine_core::x87::x87_load64;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::super::components::{component_enter, component_leave};
use super::super::{copy_words, FAMILY};

// Windows / COM import slots.
const CO_TASK_MEM_ALLOC: u32 = 0x00fd_f460;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SET_EVENT: u32 = 0x00fd_f0d0;
const RESET_EVENT: u32 = 0x00fd_f1cc;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const CO_INITIALIZE: u32 = 0x00fd_f454;
const CO_CREATE_INSTANCE: u32 = 0x00fd_f46c;
const CO_FREE_UNUSED_LIBRARIES: u32 = 0x00fd_f468;
const CO_UNINITIALIZE: u32 = 0x00fd_f464;
const CREATE_THREAD: u32 = 0x00fd_f124;
const GET_LAST_ERROR: u32 = 0x00fd_f094;

// HRESULTs.
const E_POINTER: u32 = 0x8000_4003;
const E_OUTOFMEMORY: u32 = 0x8007_000e;
const E_INVALIDARG: u32 = 0x8007_0057;
const E_NOINTERFACE: u32 = 0x8000_4002;
const E_FAIL: u32 = 0x8000_4005;
const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
const VFW_E_NO_ACCEPTABLE_TYPES: u32 = 0x8004_0207;
const VFW_E_INVALID_DIRECTION: u32 = 0x8004_0208;
const VFW_E_BADALIGN: u32 = 0x8004_020e;
const VFW_E_ALREADY_COMMITTED: u32 = 0x8004_020f;
const VFW_E_BUFFERS_OUTSTANDING: u32 = 0x8004_0210;
const VFW_E_NOT_COMMITTED: u32 = 0x8004_0211;
const VFW_E_WRONG_STATE: u32 = 0x8004_0227;
const VFW_E_TYPE_NOT_ACCEPTED: u32 = 0x8004_022a;
const VFW_E_TIMEOUT: u32 = 0x8004_022e;
const VFW_E_SAMPLE_TIME_NOT_SET: u32 = 0x8004_0249;
const VFW_S_NO_STOP_TIME: u32 = 0x0004_0270;
const HRESULT_FILE_NOT_FOUND: u32 = 0x8007_0002;

// GUIDs and static addresses.
const IID_FILTER_SINK: u32 = 0x0109_3b6c;
const IID_FILTER_MAPPER: u32 = 0x0109_3b8c;
const IID_MEM_ALLOCATOR: u32 = 0x0109_3bbc;
const GUID_NULL: u32 = 0x0109_3f04;
const CLSID_FILTER_MAPPER: u32 = 0x0107_cb08;
const THREAD_ROUTINE: u32 = 0x009f_e560;
const TIME_UNITS: u64 = 10_000_000;

#[inline]
fn split_u64(v: u64) -> (u32, u32) {
    let b = v.to_le_bytes();
    (
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
    )
}

#[inline]
fn hr_failed(hr: u32) -> bool {
    (hr as i32) < 0
}

#[inline]
fn is_generic_connect_error(hr: u32) -> bool {
    hr == E_FAIL || hr == E_INVALIDARG || hr == VFW_E_TYPE_NOT_ACCEPTED
}

#[inline]
fn ds_allocator_lock(this: Ptr) -> u32 {
    if this.addr().wrapping_sub(0xc) != 0 {
        this.addr().wrapping_add(0x4)
    } else {
        0
    }
}

#[inline]
fn read_guid(e: &Engine, at: u32) -> [u32; 4] {
    [
        e.mem.u32(at),
        e.mem.u32(at.wrapping_add(4)),
        e.mem.u32(at.wrapping_add(8)),
        e.mem.u32(at.wrapping_add(0xc)),
    ]
}

fn ds_duplicate_wide(e: &mut Engine, name: Ptr, slot: u32) {
    let count = typed_call!(FAMILY, 0x009f_d080, wide_string_len(e, name)).wrapping_add(1);
    let alloc_bytes = count.saturating_mul(2);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, alloc_bytes)
    )
    .addr();
    e.mem.set_u32(slot, block);
    if block != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, block, name.addr(), count.wrapping_add(count))
        );
    }
}

fn ds_register_via_mapper(e: &mut Engine, this: Ptr, register: u32) -> Option<u32> {
    let setup = e
        .vcall(this.addr().wrapping_sub(0x10), 0x20, &args![])
        .u32();
    if setup == 0 {
        return None;
    }
    e.call(CO_INITIALIZE, &args![0u32]);
    let hr = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), this.addr());
        let hr = e
            .call(
                CO_CREATE_INSTANCE,
                &args![CLSID_FILTER_MAPPER, 0u32, 1u32, IID_FILTER_MAPPER, slot],
            )
            .u32();
        if hr_failed(hr) {
            return hr;
        }
        let mapper = e.mem.u32(slot.addr());
        let hr = typed_call!(
            FAMILY,
            0x009f_b290,
            filter_mapper_apply(e, Ptr::new(setup), Ptr::new(mapper), register)
        );
        let mapper = e.mem.u32(slot.addr());
        e.vcall(mapper, 0x8, &args![]);
        hr
    });
    e.call(CO_FREE_UNUSED_LIBRARIES, &args![]);
    e.call(CO_UNINITIALIZE, &args![]);
    Some(hr)
}

// Typed from 009f9980
/// Compares two 16-byte GUIDs word-by-word then byte-by-byte, returning 1 if equal and 0 otherwise.
pub fn guid_equal(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    let mut a = first.addr();
    let mut b = second.addr();
    let mut left: u32 = 0x10;
    let mut word_differs = false;
    loop {
        if e.mem.u32(a) != e.mem.u32(b) {
            word_differs = true;
            break;
        }
        left -= 4;
        b = b.wrapping_add(4);
        a = a.wrapping_add(4);
        if left < 4 {
            break;
        }
    }
    if !word_differs && left == 0 {
        return 1;
    }
    let mut difference: i32 = 0;
    for step in 0..4 {
        difference = i32::from(e.mem.u8(a)) - i32::from(e.mem.u8(b));
        if difference != 0 || step == 3 {
            break;
        }
        left -= 1;
        b = b.wrapping_add(1);
        a = a.wrapping_add(1);
        if left == 0 {
            break;
        }
    }
    u32::from(difference == 0)
}

// Typed from 009f9a80
/// Checks whether `CMediaType` `this` matches partial type `other` (wildcarding `GUID_NULL` fields).
pub fn media_type_matches_partial(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let any = Ptr::new(GUID_NULL);
    if typed_call!(FAMILY, 0x009f_9980, guid_equal(e, other, any)) == 0
        && typed_call!(FAMILY, 0x009f_9980, guid_equal(e, this, other)) == 0
    {
        return 0;
    }
    let other_sub = Ptr::new(other.addr().wrapping_add(0x10));
    if typed_call!(FAMILY, 0x009f_9980, guid_equal(e, other_sub, any)) == 0
        && typed_call!(
            FAMILY,
            0x009f_9980,
            guid_equal(e, Ptr::new(this.addr().wrapping_add(0x10)), other_sub)
        ) == 0
    {
        return 0;
    }
    let other_format = Ptr::new(other.addr().wrapping_add(0x2c));
    if typed_call!(FAMILY, 0x009f_9980, guid_equal(e, other_format, any)) != 0 {
        return 1;
    }
    if typed_call!(
        FAMILY,
        0x009f_9980,
        guid_equal(e, Ptr::new(this.addr().wrapping_add(0x2c)), other_format)
    ) == 0
    {
        return 0;
    }
    let mut left = e.mem.u32(this.addr().wrapping_add(0x40));
    if left != e.mem.u32(other.addr().wrapping_add(0x40)) {
        return 0;
    }
    if left == 0 {
        return 1;
    }
    let mut b = e.mem.u32(other.addr().wrapping_add(0x44));
    let mut a = e.mem.u32(this.addr().wrapping_add(0x44));
    let mut word_differs = false;
    while left >= 4 {
        if e.mem.u32(a) != e.mem.u32(b) {
            word_differs = true;
            break;
        }
        left -= 4;
        b = b.wrapping_add(4);
        a = a.wrapping_add(4);
    }
    if !word_differs && left == 0 {
        return 1;
    }
    let mut difference: i32 = 0;
    for step in 0..4 {
        difference = i32::from(e.mem.u8(a)) - i32::from(e.mem.u8(b));
        if difference != 0 || step == 3 {
            break;
        }
        left -= 1;
        b = b.wrapping_add(1);
        a = a.wrapping_add(1);
        if left == 0 {
            break;
        }
    }
    u32::from(difference == 0)
}

// Typed from 009f9e50
/// `CBaseFilter::JoinFilterGraph`: updates graph pointer (+0x34), queries/releases event sink (+0x38), and copies name (+0x30).
pub fn base_filter_join_graph(e: &mut Engine, this: Ptr, owner: Ptr, name: Ptr) -> u32 {
    let base = this.addr();
    let section = e.mem.u32(base.wrapping_add(0x2c));
    component_enter(e, section);
    e.mem.set_u32(base.wrapping_add(0x34), owner.addr());
    if owner.is_null() {
        e.mem.set_u32(base.wrapping_add(0x38), 0);
    } else {
        let slot = base.wrapping_add(0x38);
        let hr = e
            .vcall(owner.addr(), 0x0, &args![IID_FILTER_SINK, slot])
            .u32();
        if !hr_failed(hr) {
            let sink = e.mem.u32(base.wrapping_add(0x38));
            e.vcall(sink, 0x8, &args![]);
        }
    }
    let old = e.mem.u32(base.wrapping_add(0x30));
    if old != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(old))
        );
        e.mem.set_u32(base.wrapping_add(0x30), 0);
    }
    if !name.is_null() {
        ds_duplicate_wide(e, name, this.addr().wrapping_add(0x30));
    }
    component_leave(e, section);
    0
}

// Typed from 009fa350
/// `CBasePin::CheckConnect`: rejects connecting to a pin with the same direction (`VFW_E_INVALID_DIRECTION`).
pub fn base_pin_check_connect(e: &mut Engine, this: Ptr, pin: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), pin.addr());
        e.vcall(pin.addr(), 0x24, &args![slot]);
        if e.mem.u32(slot.addr()) != e.mem.u32(this.addr().wrapping_add(0x1c)) {
            0
        } else {
            VFW_E_INVALID_DIRECTION
        }
    })
}

// Typed from 009fa520
/// `CBasePin::NewSegment`: stores start/stop segment bounds at +0x74..+0x80 and quieted double rate at +0x84.
pub fn base_pin_new_segment(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    rate: f64,
) -> u32 {
    let base = this.addr();
    let loaded = x87_load64(rate.to_bits());
    e.mem.set_u32(base.wrapping_add(0x74), word_1);
    e.mem.set_u32(base.wrapping_add(0x78), word_2);
    e.mem.set_u32(base.wrapping_add(0x7c), word_3);
    e.mem.set_u32(base.wrapping_add(0x80), word_4);
    e.mem.set_u64(base.wrapping_add(0x84), loaded.to_bits());
    0
}

// Typed from 009fa5f0
/// `CMediaSample::Release`: decrements refcount (+0x44) and returns the sample to its allocator when zero.
pub fn media_sample_release(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let remaining = if e.mem.u32(base.wrapping_add(0x44)) == 1 {
        e.mem.set_u32(base.wrapping_add(0x44), 0);
        0
    } else {
        let count = e
            .call(INTERLOCKED_DECREMENT, &args![base.wrapping_add(0x44)])
            .u32();
        if count != 0 {
            return count;
        }
        0
    };
    if e.mem.u8(base.wrapping_add(0x4)) & 0x8 != 0 {
        e.vcall(base, 0x38, &args![0u32]);
    }
    let allocator = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(0xc);
    e.mem.set_u32(base.wrapping_add(0x4), 0);
    e.mem.set_u32(base.wrapping_add(0x8), 0);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
    e.vcall(allocator, 0x20, &args![this]);
    remaining
}

// Typed from 009fa680
/// `CMediaSample::GetTime`: returns sample start and end times according to flags 0x100 and 0x10 at +4.
pub fn media_sample_get_time(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) -> u32 {
    let base = this.addr();
    let flags = e.mem.u32(base.wrapping_add(0x4));
    let s = start.addr();
    let t = end.addr();
    if flags & 0x100 == 0 {
        if flags & 0x10 == 0 {
            return VFW_E_SAMPLE_TIME_NOT_SET;
        }
        let low = e.mem.u32(base.wrapping_add(0x20));
        e.mem.set_u32(s, low);
        let high = e.mem.u32(base.wrapping_add(0x24));
        e.mem.set_u32(s.wrapping_add(4), high);
        let low = e.mem.u32(base.wrapping_add(0x20));
        let high = e.mem.u32(base.wrapping_add(0x24));
        let next = (u64::from(high) << 32 | u64::from(low)).wrapping_add(1);
        let (nlo, nhi) = split_u64(next);
        e.mem.set_u32(t, nlo);
        e.mem.set_u32(t.wrapping_add(4), nhi);
        return VFW_S_NO_STOP_TIME;
    }
    let low = e.mem.u32(base.wrapping_add(0x20));
    e.mem.set_u32(s, low);
    let high = e.mem.u32(base.wrapping_add(0x24));
    e.mem.set_u32(s.wrapping_add(4), high);
    let low = e.mem.u32(base.wrapping_add(0x28));
    e.mem.set_u32(t, low);
    let high = e.mem.u32(base.wrapping_add(0x2c));
    e.mem.set_u32(t.wrapping_add(4), high);
    0
}

// Typed from 009faa20
/// `CMediaSample::SetProperties`: validates and applies `AM_SAMPLE2_PROPERTIES` fields up to `size`.
pub fn media_sample_set_properties(e: &mut Engine, this: Ptr, size: u32, properties: Ptr) -> u32 {
    if size < 4 {
        return 0;
    }
    if properties.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    let prop = properties.addr();
    let declared = e.mem.u32(prop);
    let size = size.min(declared);
    if size > 0x30 || declared > 0x30 {
        return E_INVALIDARG;
    }
    if size >= 0xc {
        let flags = e.mem.u32(prop.wrapping_add(0x8));
        if flags & 0xffff_fe20 != 0 {
            return E_INVALIDARG;
        }
        if flags & 0x10 != 0 && e.mem.u8(base.wrapping_add(0x4)) & 0x10 == 0 && size < 0x20 {
            return E_INVALIDARG;
        }
    }
    if size >= 0x2c {
        let buffer = e.mem.u32(prop.wrapping_add(0x28));
        if buffer != 0 && buffer != e.mem.u32(base.wrapping_add(0xc)) {
            return E_INVALIDARG;
        }
    }
    if size >= 0x30 {
        let buffer_size = e.mem.u32(prop.wrapping_add(0x2c));
        if buffer_size != 0 && buffer_size != e.mem.u32(base.wrapping_add(0x14)) {
            return E_INVALIDARG;
        }
        if size >= 0x10 && (buffer_size as i32) < e.mem.u32(prop.wrapping_add(0xc)) as i32 {
            return E_INVALIDARG;
        }
    }
    let mut copy = 0u32;
    if size >= 0x28 && e.mem.u8(prop.wrapping_add(0x8)) & 0x8 != 0 {
        let media_type = e.mem.u32(prop.wrapping_add(0x24));
        if media_type == 0 {
            return E_POINTER;
        }
        copy = typed_call!(
            FAMILY,
            0x009f_9cd0,
            crate::dispatch::components::co_task_mem_alloc_query_co_task_mem_alloc(
                e,
                Ptr::new(media_type)
            )
        )
        .addr();
        if copy == 0 {
            return E_OUTOFMEMORY;
        }
    }
    if size >= 0x24 {
        let stream = e.mem.u32(prop.wrapping_add(0x20));
        e.mem.set_u32(base.wrapping_add(0x40), stream);
    }
    if size >= 0xc {
        let flags = (e.mem.u32(base.wrapping_add(0x4)) & 0x20) | e.mem.u32(prop.wrapping_add(0x8));
        e.mem.set_u32(base.wrapping_add(0x4), flags);
        let specific = e.mem.u32(prop.wrapping_add(0x4));
        e.mem.set_u32(base.wrapping_add(0x8), specific);
    } else if size >= 0x8 {
        let specific = e.mem.u32(prop.wrapping_add(0x4));
        e.mem.set_u32(base.wrapping_add(0x8), specific);
    }
    if size >= 0x10 {
        let length = e.mem.u32(prop.wrapping_add(0xc));
        e.mem.set_u32(base.wrapping_add(0x10), length);
    }
    if size >= 0x20 {
        let low = e.mem.u32(prop.wrapping_add(0x18));
        e.mem.set_u32(base.wrapping_add(0x28), low);
        let high = e.mem.u32(prop.wrapping_add(0x1c));
        e.mem.set_u32(base.wrapping_add(0x2c), high);
    }
    if size >= 0x18 {
        let low = e.mem.u32(prop.wrapping_add(0x10));
        e.mem.set_u32(base.wrapping_add(0x20), low);
        let high = e.mem.u32(prop.wrapping_add(0x14));
        e.mem.set_u32(base.wrapping_add(0x24), high);
    }
    if size >= 0x28 && e.mem.u8(prop.wrapping_add(0x8)) & 0x8 != 0 {
        let held = e.mem.u32(base.wrapping_add(0x3c));
        if held != 0 {
            typed_call!(
                FAMILY,
                0x009f_9cb0,
                crate::dispatch::operations::co_task_mem_free_invoke_co_task_mem_free(
                    e,
                    Ptr::new(held)
                )
            );
        }
        e.mem.set_u32(base.wrapping_add(0x3c), copy);
    }
    let has_type = e.mem.u32(base.wrapping_add(0x3c)) != 0;
    let flags = e.mem.u32(base.wrapping_add(0x4));
    let flags = if has_type {
        flags | 0x8
    } else {
        flags & 0xffff_fff7
    };
    e.mem.set_u32(base.wrapping_add(0x4), flags);
    0
}

// Typed from 009faca0
/// `CBaseAllocator::GetProperties`: copies allocator buffer count, size, alignment, and prefix under lock.
pub fn base_allocator_get_properties(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    let dst = out.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    for (to, from) in [(0x4u32, 0x34u32), (0x0, 0x2c), (0x8, 0x38), (0xc, 0x3c)] {
        let value = e.mem.u32(base.wrapping_add(from));
        e.mem.set_u32(dst.wrapping_add(to), value);
    }
    component_leave(e, lock);
    0
}

// Typed from 009fad00
/// `CBaseAllocator::GetBuffer`: pops a free sample under lock or waits on the semaphore event until available.
pub fn base_allocator_get_buffer(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    flags: u32,
) -> u32 {
    let base = this.addr();
    e.mem.set_u32(out.addr(), 0);
    loop {
        let lock = ds_allocator_lock(this);
        component_enter(e, lock);
        if e.mem.u32(base.wrapping_add(0x44)) == 0 {
            component_leave(e, lock);
            return VFW_E_NOT_COMMITTED;
        }
        let sample = e.mem.u32(base.wrapping_add(0x1c));
        if sample != 0 {
            let next = e.mem.u32(sample.wrapping_add(0x1c));
            let free = e.mem.u32(base.wrapping_add(0x20)).wrapping_sub(1);
            e.mem.set_u32(base.wrapping_add(0x20), free);
            e.mem.set_u32(base.wrapping_add(0x1c), next);
        } else {
            let waiting = e.mem.u32(base.wrapping_add(0x28)).wrapping_add(1);
            e.mem.set_u32(base.wrapping_add(0x28), waiting);
        }
        component_leave(e, lock);
        if sample != 0 {
            e.mem.set_u32(sample.wrapping_add(0x44), 1);
            e.mem.set_u32(out.addr(), sample);
            return 0;
        }
        if flags & 0x4 != 0 {
            return VFW_E_TIMEOUT;
        }
        let event = e.mem.u32(base.wrapping_add(0x24));
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, 0xffff_ffffu32]);
    }
}

// Typed from 009fada0
/// `CBaseAllocator::SetNotify`: AddRefs the new notify callback, Releases the previous one, and stores it at +0x4C.
pub fn base_allocator_set_notify(e: &mut Engine, this: Ptr, notify: Ptr) -> u32 {
    let base = this.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    if !notify.is_null() {
        e.vcall(notify.addr(), 0x4, &args![]);
    }
    let held = e.mem.u32(base.wrapping_add(0x4c));
    if held != 0 {
        e.vcall(held, 0x8, &args![]);
    }
    e.mem.set_u32(base.wrapping_add(0x4c), notify.addr());
    component_leave(e, lock);
    0
}

// Typed from 009fae30
/// `CBaseAllocator::GetFreeCount`: computes `count - allocated + free` under lock and writes it to `out`.
pub fn base_allocator_get_free_count(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let base = this.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    let value = e
        .mem
        .u32(base.wrapping_add(0x2c))
        .wrapping_sub(e.mem.u32(base.wrapping_add(0x30)))
        .wrapping_add(e.mem.u32(base.wrapping_add(0x20)));
    e.mem.set_u32(out.addr(), value);
    component_leave(e, lock);
    0
}

// Typed from 009fae90
/// `CBaseAllocator::Commit`: marks committed (+0x44), clears pending decommit or allocates buffers and AddRefs self.
pub fn base_allocator_commit(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    if e.mem.u32(base.wrapping_add(0x44)) == 0 {
        let pending = e.mem.u32(base.wrapping_add(0x48));
        e.mem.set_u32(base.wrapping_add(0x44), 1);
        if pending != 0 {
            e.mem.set_u32(base.wrapping_add(0x48), 0);
        } else {
            let hr = e.vcall(base.wrapping_sub(0xc), 0x14, &args![]).u32();
            if hr_failed(hr) {
                e.mem.set_u32(base.wrapping_add(0x44), 0);
                component_leave(e, lock);
                return hr;
            }
            e.vcall(base, 0x4, &args![]);
        }
    }
    component_leave(e, lock);
    0
}

// Typed from 009faf50
/// `CBaseAllocator::Decommit`: clears committed flag, defers or frees buffers, wakes waiters, and releases self.
pub fn base_allocator_decommit(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    if e.mem.u32(base.wrapping_add(0x44)) == 0 && e.mem.u32(base.wrapping_add(0x48)) == 0 {
        component_leave(e, lock);
        return 0;
    }
    let free = e.mem.u32(base.wrapping_add(0x20)) as i32;
    let allocated = e.mem.u32(base.wrapping_add(0x30)) as i32;
    e.mem.set_u32(base.wrapping_add(0x44), 0);
    let release = if free < allocated {
        e.mem.set_u32(base.wrapping_add(0x48), 1);
        false
    } else {
        e.mem.set_u32(base.wrapping_add(0x48), 0);
        e.vcall(base.wrapping_sub(0xc), 0x10, &args![]);
        true
    };
    typed_call!(
        FAMILY,
        0x009f_ae70,
        crate::dispatch::operations::release_semaphore_update_release_semaphore(
            e,
            Ptr::new(base.wrapping_sub(0xc))
        )
    );
    component_leave(e, lock);
    if release {
        e.vcall(base, 0x8, &args![]);
    }
    0
}

// Typed from 009fb050
/// `CBaseAllocator::SetProperties`: checks system granularity and allocator state, rounds size, and updates properties.
pub fn base_allocator_set_properties(e: &mut Engine, this: Ptr, request: Ptr, actual: Ptr) -> u32 {
    if actual.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    let req = request.addr();
    let act = actual.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    for at in [0x0u32, 0x4, 0x8, 0xc] {
        e.mem.set_u32(act.wrapping_add(at), 0);
    }
    e.with_stack(0x24, |e, info| {
        e.call(GET_SYSTEM_INFO, &args![info]);
        let alignment = e.mem.u32(req.wrapping_add(0x8));
        if alignment == 0
            || e.mem.u32(info.addr().wrapping_add(0x1c)) & alignment.wrapping_sub(1) != 0
        {
            component_leave(e, lock);
            return VFW_E_BADALIGN;
        }
        if e.mem.u32(base.wrapping_add(0x44)) == 1 {
            component_leave(e, lock);
            return VFW_E_ALREADY_COMMITTED;
        }
        if (e.mem.u32(base.wrapping_add(0x20)) as i32) < e.mem.u32(base.wrapping_add(0x30)) as i32 {
            component_leave(e, lock);
            return VFW_E_BUFFERS_OUTSTANDING;
        }
        let mut size = e
            .mem
            .u32(req.wrapping_add(0x4))
            .wrapping_add(e.mem.u32(req.wrapping_add(0xc)));
        let remainder = (size as i32).wrapping_rem(alignment as i32) as u32;
        if remainder != 0 {
            size = size.wrapping_add(alignment.wrapping_sub(remainder));
        }
        let buffer = size.wrapping_sub(e.mem.u32(req.wrapping_add(0xc)));
        e.mem.set_u32(base.wrapping_add(0x34), buffer);
        e.mem.set_u32(act.wrapping_add(0x4), buffer);
        for (from, to) in [(0x0u32, 0x2cu32), (0x8, 0x38), (0xc, 0x3c)] {
            let value = e.mem.u32(req.wrapping_add(from));
            e.mem.set_u32(base.wrapping_add(to), value);
            e.mem.set_u32(act.wrapping_add(from), value);
        }
        e.mem.set_u32(base.wrapping_add(0x40), 1);
        component_leave(e, lock);
        0
    })
}

// Typed from 009fb290
/// Registers or unregisters a filter setup block, its pins, and each pin's media types via `IFilterMapper`.
pub fn filter_mapper_apply(e: &mut Engine, setup: Ptr, mapper: Ptr, register: u32) -> u32 {
    if setup.is_null() {
        return 1;
    }
    let s = setup.addr();
    let m = mapper.addr();
    let id = read_guid(e, e.mem.u32(s));
    let mut hr = e.vcall(m, 0x1c, &args![id[0], id[1], id[2], id[3]]).u32();
    if register != 0 {
        let merit = e.mem.u32(s.wrapping_add(0x8));
        let name = e.mem.u32(s.wrapping_add(0x4));
        let id = read_guid(e, e.mem.u32(s));
        hr = e
            .vcall(m, 0xc, &args![id[0], id[1], id[2], id[3], name, merit])
            .u32();
        if !hr_failed(hr) && e.mem.u32(s.wrapping_add(0xc)) != 0 {
            let mut pin_index: u32 = 0;
            let mut pin_offset: u32 = 0;
            'pins: loop {
                let pin = e.mem.u32(s.wrapping_add(0x10)).wrapping_add(pin_offset);
                let connects_pin = e.mem.u32(pin.wrapping_add(0x18));
                let connects = read_guid(e, e.mem.u32(pin.wrapping_add(0x14)));
                let many = e.mem.u32(pin.wrapping_add(0x10));
                let zero = e.mem.u32(pin.wrapping_add(0xc));
                let output = e.mem.u32(pin.wrapping_add(0x8));
                let rendered = e.mem.u32(pin.wrapping_add(0x4));
                let name = e.mem.u32(pin);
                let id = read_guid(e, e.mem.u32(s));
                hr = e
                    .vcall(
                        m,
                        0x14,
                        &args![
                            id[0],
                            id[1],
                            id[2],
                            id[3],
                            name,
                            rendered,
                            output,
                            zero,
                            many,
                            connects[0],
                            connects[1],
                            connects[2],
                            connects[3],
                            connects_pin
                        ],
                    )
                    .u32();
                if hr_failed(hr) {
                    break;
                }
                let pins = e.mem.u32(s.wrapping_add(0x10));
                if e.mem.u32(pin_offset.wrapping_add(pins).wrapping_add(0x1c)) != 0 {
                    let mut type_index: u32 = 0;
                    loop {
                        let pins = e.mem.u32(s.wrapping_add(0x10));
                        let types = e.mem.u32(pin_offset.wrapping_add(pins).wrapping_add(0x20));
                        let entry = types.wrapping_add(type_index.wrapping_mul(8));
                        let minor = read_guid(e, e.mem.u32(entry.wrapping_add(4)));
                        let major = read_guid(e, e.mem.u32(entry));
                        let name = e.mem.u32(pin_offset.wrapping_add(pins));
                        let id = read_guid(e, e.mem.u32(s));
                        hr = e
                            .vcall(
                                m,
                                0x18,
                                &args![
                                    id[0], id[1], id[2], id[3], name, major[0], major[1], major[2],
                                    major[3], minor[0], minor[1], minor[2], minor[3]
                                ],
                            )
                            .u32();
                        if hr_failed(hr) {
                            break 'pins;
                        }
                        type_index = type_index.wrapping_add(1);
                        let pins = e.mem.u32(s.wrapping_add(0x10));
                        if type_index >= e.mem.u32(pin_offset.wrapping_add(pins).wrapping_add(0x1c))
                        {
                            break;
                        }
                    }
                }
                pin_index = pin_index.wrapping_add(1);
                pin_offset = pin_offset.wrapping_add(0x24);
                if pin_index >= e.mem.u32(s.wrapping_add(0xc)) {
                    break;
                }
            }
        }
    }
    if hr == HRESULT_FILE_NOT_FOUND {
        0
    } else {
        hr
    }
}

// Typed from 009fb860
/// `CBaseFilter::Run`: saves start time, pauses from stopped state if needed, runs connected pins, and sets state 2.
pub fn base_filter_run(e: &mut Engine, this: Ptr, start: u64) -> u32 {
    let base = this.addr();
    let section = e.mem.u32(base.wrapping_add(0x2c));
    component_enter(e, section);
    let (lo, hi) = split_u64(start);
    e.mem.set_u32(base.wrapping_add(0x14), lo);
    e.mem.set_u32(base.wrapping_add(0x18), hi);
    if e.mem.u32(base.wrapping_add(0x8)) == 0 {
        let hr = e.vcall(base, 0x14, &args![]).u32();
        if hr_failed(hr) {
            component_leave(e, section);
            return hr;
        }
    }
    if e.mem.u32(base.wrapping_add(0x8)) != 2 {
        let filter = base.wrapping_sub(0xc);
        let count = e.vcall(filter, 0x18, &args![]).i32();
        let mut index: i32 = 0;
        while index < count {
            let pin = e.vcall(filter, 0x1c, &args![index]).u32();
            if e.mem.u32(pin.wrapping_add(0x18)) != 0 {
                let hr = e.vcall(pin, 0x1c, &args![start]).u32();
                if hr_failed(hr) {
                    component_leave(e, section);
                    return hr;
                }
            }
            index += 1;
        }
    }
    e.mem.set_u32(base.wrapping_add(0x8), 2);
    component_leave(e, section);
    0
}

// Typed from 009fba40
/// `CBaseFilter::Register`: registers the filter through `IFilterMapper`, returning 1 if no setup info or 0 otherwise.
pub fn base_filter_register(e: &mut Engine, this: Ptr) -> u32 {
    match ds_register_via_mapper(e, this, 1) {
        None => 1,
        Some(_) => 0,
    }
}

// Typed from 009fbab0
/// `CBaseFilter::Unregister`: unregisters the filter through `IFilterMapper`, mapping `0x80070002` to 0.
pub fn base_filter_unregister(e: &mut Engine, this: Ptr) -> u32 {
    match ds_register_via_mapper(e, this, 0) {
        None => 1,
        Some(hr) if hr == HRESULT_FILE_NOT_FOUND => 0,
        Some(hr) => hr,
    }
}

// Typed from 009fbcc0
/// `CEnumMediaTypes::Next`: allocates and copies up to `count` media types from the owning pin into `types`.
pub fn enum_media_types_next(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    types: Ptr,
    fetched: Ptr,
) -> u32 {
    if types.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    let pin = e.mem.u32(base.wrapping_add(0x8));
    let version = e.vcall(pin, 0x10, &args![]).u32();
    if version != e.mem.u32(base.wrapping_add(0xc)) {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    let mut left = count;
    if !fetched.is_null() {
        e.mem.set_u32(fetched.addr(), 0);
    } else if left > 1 {
        return E_INVALIDARG;
    }
    let mut handed: u32 = 0;
    let mut cursor = types.addr();
    while left != 0 {
        let more = e.with_stack(0x48, |e, local| {
            typed_call!(
                FAMILY,
                0x009f_9c70,
                crate::dispatch::operations::construct_2(e, local)
            );
            let position = e.mem.u32(base.wrapping_add(0x4));
            e.mem
                .set_u32(base.wrapping_add(0x4), position.wrapping_add(1));
            let pin = e.mem.u32(base.wrapping_add(0x8));
            let hr = e.vcall(pin, 0x34, &args![position, local]).u32();
            if hr != 0 {
                typed_call!(
                    FAMILY,
                    0x009f_9c60,
                    crate::dispatch::operations::destruct_3(e, local)
                );
                return false;
            }
            let block = e.call(CO_TASK_MEM_ALLOC, &args![0x48u32]).u32();
            e.mem.set_u32(cursor, block);
            if block == 0 {
                typed_call!(
                    FAMILY,
                    0x009f_9c60,
                    crate::dispatch::operations::destruct_3(e, local)
                );
                return false;
            }
            cursor = cursor.wrapping_add(4);
            handed = handed.wrapping_add(1);
            copy_words(e, local.addr(), block, 0x12);
            e.mem.set_u32(local.addr().wrapping_add(0x44), 0);
            e.mem.set_u32(local.addr().wrapping_add(0x40), 0);
            e.mem.set_u32(local.addr().wrapping_add(0x3c), 0);
            left = left.wrapping_sub(1);
            typed_call!(
                FAMILY,
                0x009f_9c60,
                crate::dispatch::operations::destruct_3(e, local)
            );
            true
        });
        if !more {
            break;
        }
    }
    if !fetched.is_null() {
        e.mem.set_u32(fetched.addr(), handed);
    }
    u32::from(left != 0)
}

// Typed from 009fbfc0
/// `CBasePin::TryMediaTypes`: resets `enumerator` and tries each compatible media type via `AttemptConnection`.
pub fn base_pin_try_media_types(
    e: &mut Engine,
    this: Ptr,
    receiver: Ptr,
    media_type: Ptr,
    enumerator: Ptr,
) -> u32 {
    let hr = e.vcall(enumerator.addr(), 0x14, &args![]).u32();
    if hr_failed(hr) {
        return hr;
    }
    e.with_stack(8, |e, locals| {
        let fetched_count = locals;
        let type_slot = Ptr::<()>::new(locals.addr().wrapping_add(0x4));
        e.mem.set_u32(type_slot.addr(), 0);
        e.mem.set_u32(fetched_count.addr(), 0);
        let mut kept: u32 = 0;
        let mut hr = e
            .vcall(
                enumerator.addr(),
                0xc,
                &args![1u32, type_slot, fetched_count],
            )
            .u32();
        while hr == 0 {
            let matches = if media_type.is_null() {
                true
            } else {
                let fetched = Ptr::<()>::new(e.mem.u32(type_slot.addr()));
                typed_call!(FAMILY, 0x009f_9a80, media_type_matches_partial(e, fetched, media_type)) != 0
            };
            let result;
            if !matches {
                result = VFW_E_NO_ACCEPTABLE_TYPES;
            } else {
                let fetched = Ptr::<()>::new(e.mem.u32(type_slot.addr()));
                result = typed_call!(
                    FAMILY,
                    0x009f_bf00,
                    crate::dispatch::object_callbacks::e_fail_get_slot(e, this, receiver, fetched); inline);
                if hr_failed(result) && !hr_failed(kept) && !is_generic_connect_error(result) {
                    kept = result;
                }
            }
            let fetched = Ptr::<()>::new(e.mem.u32(type_slot.addr()));
            typed_call!(
                FAMILY,
                0x009f_9cb0,
                crate::dispatch::operations::co_task_mem_free_invoke_co_task_mem_free(e, fetched)
            );
            if result == 0 {
                return 0;
            }
            hr = e
                .vcall(
                    enumerator.addr(),
                    0xc,
                    &args![1u32, type_slot, fetched_count],
                )
                .u32();
        }
        if kept == 0 {
            kept = VFW_E_NO_ACCEPTABLE_TYPES;
        }
        kept
    })
}

// Typed from 009fc0b0
/// `CBasePin::AgreeMediaType`: attempts a full media type directly or enumerates receiver and self across two passes.
pub fn base_pin_agree_media_type(e: &mut Engine, this: Ptr, receiver: Ptr, media_type: Ptr) -> u32 {
    if !media_type.is_null()
        && typed_call!(
            FAMILY,
            0x009f_9a50,
            crate::dispatch::operations::query_interface_id(e, media_type)
        ) == 0
    {
        return typed_call!(
            FAMILY,
            0x009f_bf00,
            crate::dispatch::object_callbacks::e_fail_get_slot(e, this, receiver, media_type); inline);
    }
    e.with_stack(4, |e, enumerator_slot| {
        e.mem.set_u32(enumerator_slot.addr(), 0);
        let mut result = VFW_E_NO_ACCEPTABLE_TYPES;
        let mut pass: u32 = 0;
        while pass < 2 {
            // Re-read `[this + 0x26]` on every iteration to match the executable.
            let first_pass = u32::from(e.mem.u8(this.addr().wrapping_add(0x26)));
            let hr = if pass == first_pass {
                e.vcall(receiver.addr(), 0x30, &args![enumerator_slot])
                    .u32()
            } else {
                let interface = this.addr().wrapping_add(0xc);
                e.vcall(interface, 0x30, &args![enumerator_slot]).u32()
            };
            if !hr_failed(hr) {
                let enumerator = Ptr::new(e.mem.u32(enumerator_slot.addr()));
                let tried = typed_call!(
                    FAMILY,
                    0x009f_bfc0,
                    base_pin_try_media_types(e, this, receiver, media_type, enumerator)
                );
                let enumerator = e.mem.u32(enumerator_slot.addr());
                e.vcall(enumerator, 0x8, &args![]);
                if !hr_failed(tried) {
                    return 0;
                }
                if !is_generic_connect_error(tried) {
                    result = tried;
                }
            }
            pass += 1;
        }
        result
    })
}

// Typed from 009fc480
/// `CBaseAllocator::ReleaseBuffer`: returns `sample` to the free list, wakes waiters, and finishes pending decommit.
pub fn base_allocator_release_buffer(e: &mut Engine, this: Ptr, sample: Ptr) -> u32 {
    if sample.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    let lock = ds_allocator_lock(this);
    component_enter(e, lock);
    let first = e.mem.u32(base.wrapping_add(0x1c));
    e.mem.set_u32(sample.addr().wrapping_add(0x1c), first);
    e.mem.set_u32(base.wrapping_add(0x1c), sample.addr());
    let free = e.mem.u32(base.wrapping_add(0x20)).wrapping_add(1);
    e.mem.set_u32(base.wrapping_add(0x20), free);
    if e.mem.u32(base.wrapping_add(0x28)) != 0 {
        typed_call!(
            FAMILY,
            0x009f_ae70,
            crate::dispatch::operations::release_semaphore_update_release_semaphore(
                e,
                Ptr::new(base.wrapping_sub(0xc))
            )
        );
    }
    let pending = e.mem.u32(base.wrapping_add(0x48)) != 0;
    let free = e.mem.u32(base.wrapping_add(0x20));
    let release = if pending && free == e.mem.u32(base.wrapping_add(0x30)) {
        e.vcall(base.wrapping_sub(0xc), 0x10, &args![]);
        e.mem.set_u32(base.wrapping_add(0x48), 0);
        true
    } else {
        false
    };
    component_leave(e, lock);
    let notify = e.mem.u32(base.wrapping_add(0x4c));
    if notify != 0 {
        e.vcall(notify, 0xc, &args![]);
    }
    if release {
        e.vcall(base, 0x8, &args![]);
    }
    0
}

// Typed from 009fc890
/// `CBasePin::CBasePin`: initializes base object, direction, lock, filter, media type, defaults, and wide name copy.
#[allow(clippy::too_many_arguments)] // The constructor receives all seven ABI words.
pub fn base_pin_construct(
    e: &mut Engine,
    this: Ptr,
    object_name: Ptr,
    filter: Ptr,
    lock: Ptr,
    _unused_4: u32,
    name: Ptr,
    direction: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x009f_cee0,
        crate::dispatch::operations::construct_3(e, this, object_name, Ptr::NULL)
    );
    e.mem.set_u32(base.wrapping_add(0x1c), direction);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u32(base.wrapping_add(0x20), lock.addr());
    e.mem.set_u8(base.wrapping_add(0x24), 0);
    e.mem.set_u8(base.wrapping_add(0x25), 0);
    e.mem.set_u8(base.wrapping_add(0x26), 0);
    e.mem.set_u32(base.wrapping_add(0x28), filter.addr());
    e.mem.set_u32(base.wrapping_add(0x2c), 0);
    e.mem.set_u32(base.wrapping_add(0x30), 1);
    typed_call!(
        FAMILY,
        0x009f_9c70,
        crate::dispatch::operations::construct_2(e, Ptr::new(base.wrapping_add(0x34)))
    );
    e.mem.set_u32(base.wrapping_add(0x80), 0);
    e.mem.set_u32(base.wrapping_add(0x84), 0);
    e.mem.set_u32(base.wrapping_add(0x88), 0xffff_ffff);
    e.mem.set_u32(base.wrapping_add(0x8c), 0x7fff_ffff);
    e.mem.set_f64(base.wrapping_add(0x90), 1.0);
    if !name.is_null() {
        ds_duplicate_wide(e, name, this.addr().wrapping_add(0x14));
    }
    this
}

// Typed from 009fcc60
/// `CMemAllocator::Alloc`: commits a contiguous `VirtualAlloc` block and populates `CMediaSample` wrappers.
pub fn mem_allocator_alloc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let lock = if !this.is_null() {
        base.wrapping_add(0x10)
    } else {
        0
    };
    e.with_stack(4, |e, lock_slot| {
        e.mem.set_u32(lock_slot.addr(), lock);
        component_enter(e, lock);
        let hr = typed_call!(
            FAMILY,
            0x009f_b020,
            crate::dispatch::operations::vfw_e_sizenotset_get_u32(e, this)
        );
        if hr_failed(hr) {
            component_leave(e, lock);
            return hr;
        }
        if hr == 1 {
            component_leave(e, lock);
            return 0;
        }
        if e.mem.u32(base.wrapping_add(0x60)) != 0 {
            typed_call!(
                FAMILY,
                0x009f_b170,
                crate::dispatch::object_callbacks::virtual_free_update_virtual_free(e, this); inline);
        }
        let mut size = e
            .mem
            .u32(base.wrapping_add(0x40))
            .wrapping_add(e.mem.u32(base.wrapping_add(0x48)));
        let alignment = e.mem.u32(base.wrapping_add(0x44));
        if alignment as i32 > 1 {
            let remainder = (size as i32).wrapping_rem(alignment as i32) as u32;
            if remainder != 0 {
                size = size.wrapping_add(alignment.wrapping_sub(remainder));
            }
        }
        let total = e.mem.u32(base.wrapping_add(0x38)).wrapping_mul(size);
        let block = e
            .call(VIRTUAL_ALLOC, &args![0u32, total, 0x1000u32, 0x4u32])
            .u32();
        e.mem.set_u32(base.wrapping_add(0x60), block);
        if block == 0 {
            component_leave(e, lock);
            return E_OUTOFMEMORY;
        }
        let mut cursor = block;
        while (e.mem.u32(base.wrapping_add(0x3c)) as i32)
            < e.mem.u32(base.wrapping_add(0x38)) as i32
        {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x48u32)
            )
            .addr();
            if memory == 0 {
                component_leave(e, lock);
                return E_OUTOFMEMORY;
            }
            let length = e.mem.u32(base.wrapping_add(0x40));
            let data = e.mem.u32(base.wrapping_add(0x48)).wrapping_add(cursor);
            let sample = typed_call!(
                FAMILY,
                0x009f_cb50,
                crate::dispatch::operations::c_media_sample_construct(
                    e,
                    Ptr::new(memory),
                    0u32,
                    this,
                    lock_slot.addr(),
                    data,
                    length
                )
            )
            .addr();
            if sample == 0 {
                component_leave(e, lock);
                return E_OUTOFMEMORY;
            }
            let first = e.mem.u32(base.wrapping_add(0x28));
            e.mem.set_u32(sample.wrapping_add(0x1c), first);
            e.mem.set_u32(base.wrapping_add(0x28), sample);
            let count = e.mem.u32(base.wrapping_add(0x2c)).wrapping_add(1);
            e.mem.set_u32(base.wrapping_add(0x2c), count);
            let made = e.mem.u32(base.wrapping_add(0x3c)).wrapping_add(1);
            e.mem.set_u32(base.wrapping_add(0x3c), made);
            cursor = cursor.wrapping_add(size);
        }
        e.mem.set_u32(base.wrapping_add(0x4c), 0);
        component_leave(e, lock);
        0
    })
}

// Typed from 009fcff0
/// Copies up to `count - 1` UTF-16 code units from `source` to `target` with NUL termination (`lstrcpynW`).
pub fn wide_string_copy_n(e: &mut Engine, target: Ptr, source: Ptr, count: u32) -> Ptr {
    if count == 0 {
        return target;
    }
    let mut to = target.addr();
    let mut from = source.addr();
    let mut left = count;
    loop {
        left -= 1;
        if left == 0 {
            e.mem.set_u16(to, 0);
            return target;
        }
        let ch = e.mem.u16(from);
        e.mem.set_u16(to, ch);
        to = to.wrapping_add(2);
        from = from.wrapping_add(2);
        if ch == 0 {
            return target;
        }
    }
}

// Typed from 009fd030
/// Compares two NUL-terminated UTF-16 strings (`lstrcmpW`-style unsigned 16-bit code-unit difference).
pub fn wide_string_cmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let mut a = first.addr();
    let mut b = second.addr();
    loop {
        let x = e.mem.u16(a);
        let y = e.mem.u16(b);
        if x != y {
            return i32::from(x) - i32::from(y);
        }
        a = a.wrapping_add(2);
        if x == 0 {
            return 0;
        }
        b = b.wrapping_add(2);
        if y == 0 {
            return 0;
        }
    }
}

// Typed from 009fd080
/// Returns the length in UTF-16 code units of NUL-terminated wide string `text`.
pub fn wide_string_len(e: &mut Engine, text: Ptr) -> u32 {
    let mut length: u32 = 0;
    while e.mem.u16(text.addr().wrapping_add(length.wrapping_mul(2))) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

// Typed from 009fd1c0
/// `CBaseList::FindI`: walks a DirectShow generic list from head and returns the node matching `object`, or null.
pub fn base_list_find(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    let mut position = typed_call!(
        crate::crt::FAMILY,
        0x009f_d0f0,
        crate::crt::ni_alloc::held_allocator(e, this)
    )
    .addr();
    while position != 0 {
        let held = typed_call!(
            FAMILY,
            0x009f_d1a0,
            crate::dispatch::operations::get_u32_2(e, Ptr::new(position))
        );
        if held == object.addr() {
            return Ptr::new(position);
        }
        position = e.mem.u32(position.wrapping_add(0x4));
    }
    Ptr::NULL
}

// Typed from 009fd2d0
/// `CBaseList::AddTail`: iterates `other` and appends each element to `this`, returning 1 on success or 0 on failure.
pub fn base_list_add_tail_list(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let head = typed_call!(
        crate::crt::FAMILY,
        0x009f_d0f0,
        crate::crt::ni_alloc::held_allocator(e, other)
    )
    .addr();
    if head == 0 {
        return 1;
    }
    e.with_stack(4, |e, position| {
        e.mem.set_u32(position.addr(), head);
        loop {
            let object = typed_call!(
                FAMILY,
                0x009f_d180,
                crate::dispatch::methods::get_step(e, position)
            );
            if typed_call!(
                FAMILY,
                0x009f_d270,
                crate::dispatch::object_callbacks::initialize_2(e, this, Ptr::new(object)); inline)
            .is_null()
            {
                return 0;
            }
            if e.mem.u32(position.addr()) == 0 {
                return 1;
            }
        }
    })
}

// Typed from 009fd5a0
/// `CreateMemoryAllocator`: allocates a `CMemAllocator` and queries `IMemAllocator` (`01093bbc`) into `out`.
pub fn create_memory_allocator(e: &mut Engine, out: Ptr) -> u32 {
    if out.is_null() {
        return E_POINTER;
    }
    e.with_stack(4, |e, status| {
        e.mem.set_u32(status.addr(), 0);
        e.mem.set_u32(out.addr(), 0);
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x64u32)
        )
        .addr();
        let allocator = if memory != 0 {
            typed_call!(
                FAMILY,
                0x009f_cc20,
                crate::dispatch::operations::c_mem_allocator_construct(
                    e,
                    Ptr::new(memory),
                    Ptr::NULL,
                    Ptr::NULL,
                    status
                )
            )
            .addr()
        } else {
            0
        };
        if allocator == 0 {
            return E_OUTOFMEMORY;
        }
        if hr_failed(e.mem.u32(status.addr())) {
            e.vcall(allocator, 0xc, &args![1u32]);
            return e.mem.u32(status.addr());
        }
        let interface = allocator.wrapping_add(0xc);
        let hr = e
            .vcall(interface, 0x0, &args![IID_MEM_ALLOCATOR, out])
            .u32();
        e.mem.set_u32(status.addr(), hr);
        if hr_failed(hr) {
            e.vcall(allocator, 0xc, &args![1u32]);
            return E_NOINTERFACE;
        }
        0
    })
}

// Typed from 009fd7f0
/// `CAsyncOutputPin::Request`: converts sample times to byte offsets, clamps to aligned length, and queues an async read.
pub fn async_output_pin_request(e: &mut Engine, this: Ptr, sample: Ptr, user: u32) -> u32 {
    if sample.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let alignment = f;
        let buffer = f + 0x4;
        let total = f + 0x8;
        let end = f + 0x18;
        let start = f + 0x20;
        let other = f + 0x28;
        let s = sample.addr();
        let hr = e.vcall(s, 0x14, &args![start, end]).u32();
        if hr_failed(hr) {
            return hr;
        }
        let start_time = e.mem.u64(start);
        let first = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c250,
            crate::crt::math::alldiv(e, start_time, TIME_UNITS)
        );
        let span_time = e.mem.u64(end).wrapping_sub(start_time);
        let span = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c250,
            crate::crt::math::alldiv(e, span_time, TIME_UNITS)
        );
        let (mut span_low, _) = split_u64(span);
        e.mem.set_u64(total, 0);
        e.mem.set_u64(other, 0);
        let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
        typed_call!(
            FAMILY,
            0x009f_e090,
            async_io_length(e, reader, Ptr::new(total), Ptr::new(other))
        );
        let finish = i64::from(span_low as i32).wrapping_add(first as i64);
        if finish > e.mem.u64(total) as i64 {
            let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
            typed_call!(
                FAMILY,
                0x009f_e1a0,
                crate::dispatch::components::e_pointer_get_e_pointer(
                    e,
                    reader,
                    Ptr::new(alignment)
                )
            );
            let unit = e.mem.u32(alignment);
            let rounded = (e.mem.u64(total) as i64)
                .wrapping_add(i64::from(unit as i32))
                .wrapping_sub(1)
                & i64::from(!unit.wrapping_sub(1) as i32);
            e.mem.set_u64(total, rounded as u64);
            if finish > rounded {
                let (rlo, _) = split_u64(rounded as u64);
                let (flo, _) = split_u64(first);
                span_low = rlo.wrapping_sub(flo);
                let end_time = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_c300,
                    crate::crt::math::allmul(e, rounded as u64, TIME_UNITS)
                );
                e.mem.set_u64(end, end_time);
                e.vcall(s, 0x18, &args![start, end]);
            }
        }
        let hr = e.vcall(s, 0xc, &args![buffer]).u32();
        if hr_failed(hr) {
            return hr;
        }
        let data = e.mem.u32(buffer);
        let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
        let (flo, fhi) = split_u64(first);
        typed_call!(
            FAMILY,
            0x009f_e960,
            async_io_request(e, reader, flo, fhi, span_low, 1u32, data, s, user)
        )
    })
}

// Typed from 009fd970
/// `CAsyncOutputPin::SyncReadAligned`: performs a synchronous aligned read for `sample` and sets its actual data length.
pub fn async_output_pin_sync_read_aligned(e: &mut Engine, this: Ptr, sample: Ptr) -> u32 {
    if sample.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    e.with_stack(0x48, |e, frame| {
        let f = frame.addr();
        let buffer = f + 0x4;
        let length = f + 0x8;
        let total = f + 0xc;
        let end = f + 0x14;
        let start = f + 0x24;
        let other = f + 0x34;
        let sample_slot = f + 0x44;
        e.mem.set_u32(sample_slot, sample.addr());
        let s = sample.addr();
        let hr = e.vcall(s, 0x14, &args![start, end]).u32();
        if hr_failed(hr) {
            return hr;
        }
        let start_time = e.mem.u64(start);
        let first = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c250,
            crate::crt::math::alldiv(e, start_time, TIME_UNITS)
        );
        let span_time = e.mem.u64(end).wrapping_sub(start_time);
        let span = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c250,
            crate::crt::math::alldiv(e, span_time, TIME_UNITS)
        );
        let (mut span_low, _) = split_u64(span);
        let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
        typed_call!(
            FAMILY,
            0x009f_e090,
            async_io_length(e, reader, Ptr::new(total), Ptr::new(other))
        );
        let finish = i64::from(span_low as i32).wrapping_add(first as i64);
        if finish > e.mem.u64(total) as i64 {
            let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
            typed_call!(
                FAMILY,
                0x009f_e1a0,
                crate::dispatch::components::e_pointer_get_e_pointer(
                    e,
                    reader,
                    Ptr::new(sample_slot)
                )
            );
            let alignment = e.mem.u32(sample_slot);
            let rounded = (e.mem.u64(total) as i64)
                .wrapping_add(i64::from(alignment as i32))
                .wrapping_sub(1)
                & i64::from(!alignment.wrapping_sub(1) as i32);
            e.mem.set_u64(total, rounded as u64);
            if finish > rounded {
                let end_time = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_c300,
                    crate::crt::math::allmul(e, rounded as u64, TIME_UNITS)
                );
                let (rlo, _) = split_u64(rounded as u64);
                let (flo, _) = split_u64(first);
                span_low = rlo.wrapping_sub(flo);
                e.mem.set_u64(end, end_time);
                e.vcall(s, 0x18, &args![start, end]);
            }
        }
        let hr = e.vcall(s, 0xc, &args![buffer]).u32();
        if hr_failed(hr) {
            return hr;
        }
        let data = e.mem.u32(buffer);
        let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
        let (flo, fhi) = split_u64(first);
        let result = typed_call!(
            FAMILY,
            0x009f_dfe0,
            crate::dispatch::runtime_objects::e_pointer_update_e_pointer_2(
                e,
                reader,
                flo,
                fhi,
                span_low,
                data,
                Ptr::new(length),
                s
            ); inline);
        let actual = e.mem.u32(length);
        e.vcall(s, 0x30, &args![actual]);
        result
    })
}

// Typed from 009fdaf0
/// `CAsyncOutputPin::WaitForNext`: waits for a completed async sample, updates its data length on success, and outputs it.
pub fn async_output_pin_wait_for_next(
    e: &mut Engine,
    this: Ptr,
    timeout: u32,
    out: Ptr,
    user: Ptr,
) -> u32 {
    if out.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    e.with_stack(8, |e, locals| {
        let sample_slot = locals;
        let length_slot = Ptr::new(locals.addr().wrapping_add(0x4));
        e.mem.set_u32(length_slot.addr(), user.addr());
        e.mem.set_u32(sample_slot.addr(), 0);
        let reader = Ptr::new(e.mem.u32(base.wrapping_add(0xa4)));
        let hr = typed_call!(
            FAMILY,
            0x009f_e570,
            async_io_wait_for_next(e, reader, timeout, sample_slot, user, length_slot)
        );
        if !hr_failed(hr) {
            let sample = e.mem.u32(sample_slot.addr());
            let length = e.mem.u32(length_slot.addr());
            e.vcall(sample, 0x30, &args![length]);
        }
        let sample = e.mem.u32(sample_slot.addr());
        e.mem.set_u32(out.addr(), sample);
        hr
    })
}

// Typed from 009fe090
/// `CAsyncIo::Length`: queries total/available 64-bit stream length from the stream object at +0x18 into `out`.
pub fn async_io_length(e: &mut Engine, this: Ptr, out: Ptr, word: Ptr) -> u32 {
    if out.is_null() {
        return E_POINTER;
    }
    let held = e.mem.u32(this.addr().wrapping_add(0x18));
    let value = e.vcall(held, 0xc, &args![word]);
    e.mem.set_u32(out.addr(), value.eax);
    e.mem.set_u32(out.addr().wrapping_add(4), value.edx);
    0
}

// Typed from 009fe570
/// `CAsyncIo::WaitForNext`: waits on the done event (+0x6C), pops a completed request, checks EOF status, and frees it.
pub fn async_io_wait_for_next(
    e: &mut Engine,
    this: Ptr,
    timeout: u32,
    out_sample: Ptr,
    out_user: Ptr,
    out_length: Ptr,
) -> u32 {
    if out_sample.is_null() || out_user.is_null() || out_length.is_null() {
        return E_POINTER;
    }
    let base = this.addr();
    e.mem.set_u32(out_sample.addr(), 0);
    let event = e.mem.u32(base.wrapping_add(0x6c));
    if e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, timeout]).u32() != 0 {
        return VFW_E_TIMEOUT;
    }
    let request = loop {
        let request = typed_call!(
            FAMILY,
            0x009f_e370,
            crate::dispatch::components::query_reset_event_2(e, this)
        );
        if request != 0 {
            break request;
        }
        let section = base.wrapping_add(0x1c);
        component_enter(e, section);
        if e.mem.u32(base.wrapping_add(0x34)) != 0 && e.mem.u32(base.wrapping_add(0x74)) == 0 {
            component_leave(e, section);
            return VFW_E_WRONG_STATE;
        }
        component_leave(e, section);
        let event = e.mem.u32(base.wrapping_add(0x6c));
        if e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, timeout]).u32() != 0 {
            return VFW_E_TIMEOUT;
        }
    };
    let mut result = e.mem.u32(request.wrapping_add(0x24));
    if result == 1 {
        let position_high = e.mem.u32(request.wrapping_add(0xc));
        let held = e.mem.u32(base.wrapping_add(0x18));
        let length = e.mem.u32(request.wrapping_add(0x14));
        let position_low = e.mem.u32(request.wrapping_add(0x8));
        let actual = e.vcall(held, 0xc, &args![0u32]).u64();
        let position = u64::from(position_low) | (u64::from(position_high) << 32);
        let expected = position.wrapping_add(i64::from(length as i32) as u64);
        result = if expected == actual { 0 } else { E_FAIL };
    }
    let length = e.mem.u32(request.wrapping_add(0x14));
    e.mem.set_u32(out_length.addr(), length);
    let sample = e.mem.u32(request.wrapping_add(0x1c));
    e.mem.set_u32(out_sample.addr(), sample);
    let user = e.mem.u32(request.wrapping_add(0x20));
    e.mem.set_u32(out_user.addr(), user);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(request))
    );
    result
}

// Typed from 009fe690
/// `CAsyncIo::BeginFlush`: drains queued requests into the done list, waits for active I/O (+0x70), and signals +0x6C.
pub fn async_io_begin_flush(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let section = base.wrapping_add(0x1c);
    component_enter(e, section);
    e.mem.set_u32(base.wrapping_add(0x34), 1);
    let mut request = typed_call!(
        FAMILY,
        0x009f_e2f0,
        crate::dispatch::components::query_reset_event(e, this)
    );
    while request != 0 {
        typed_call!(
            FAMILY,
            0x009f_e3f0,
            crate::dispatch::operations::set_event_query_set_event(e, this, Ptr::new(request))
        );
        request = typed_call!(
            FAMILY,
            0x009f_e2f0,
            crate::dispatch::components::query_reset_event(e, this)
        );
    }
    if (e.mem.u32(base.wrapping_add(0x70)) as i32) > 0 {
        e.mem.set_u32(base.wrapping_add(0x74), 1);
        component_leave(e, section);
        let event = e.mem.u32(base.wrapping_add(0x78));
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, 0xffff_ffffu32]);
        component_enter(e, section);
        while e.mem.u32(base.wrapping_add(0x70)) != 0 {
            component_leave(e, section);
            let event = e.mem.u32(base.wrapping_add(0x78));
            e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, 0xffff_ffffu32]);
            component_enter(e, section);
        }
        let event = e.mem.u32(base.wrapping_add(0x6c));
        e.mem.set_u32(base.wrapping_add(0x74), 0);
        e.call(SET_EVENT, &args![event]);
        component_leave(e, section);
    } else {
        let event = e.mem.u32(base.wrapping_add(0x6c));
        e.call(SET_EVENT, &args![event]);
        component_leave(e, section);
    }
    0
}

// Typed from 009fe780
/// `CAsyncIo::StartThread`: resets the stop event (+0x7C) and spawns the reader worker thread (`009fe560`) if absent.
pub fn async_io_start_thread(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x80)) != 0 {
        return 0;
    }
    let event = e.mem.u32(base.wrapping_add(0x7c));
    e.call(RESET_EVENT, &args![event]);
    e.with_stack(4, |e, thread_id| {
        e.mem.set_u32(thread_id.addr(), base);
        let thread = e
            .call(
                CREATE_THREAD,
                &args![0u32, 0u32, THREAD_ROUTINE, this, 0u32, thread_id],
            )
            .u32();
        e.mem.set_u32(base.wrapping_add(0x80), thread);
        if thread != 0 {
            return 0;
        }
        let error = e.call(GET_LAST_ERROR, &args![]).u32();
        if error as i32 > 0 {
            (error & 0xffff) | 0x8007_0000
        } else {
            error
        }
    })
}

// Typed from 009fe870
/// `CAsyncIo::~CAsyncIo`: flushes, stops the worker thread, deletes remaining done requests, and tears down handles/locks.
pub fn async_io_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x009f_e690, async_io_begin_flush(e, this));
    typed_call!(
        FAMILY,
        0x009f_e0c0,
        crate::dispatch::operations::update_set_event(e, this)
    );
    let list = Ptr::new(base.wrapping_add(0x50));
    let head = e.mem.u32(base.wrapping_add(0x50));
    if head != 0 {
        e.with_stack(4, |e, position| {
            e.mem.set_u32(position.addr(), head);
            loop {
                let object = typed_call!(
                    FAMILY,
                    0x009f_d180,
                    crate::dispatch::methods::get_step(e, position)
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, Ptr::new(object))
                );
                if e.mem.u32(position.addr()) == 0 {
                    break;
                }
            }
        });
    }
    typed_call!(
        FAMILY,
        0x009f_d140,
        crate::dispatch::object_callbacks::clear(e, list); inline);
    for offset in [0x7cu32, 0x78, 0x6c, 0x68] {
        typed_call!(
            FAMILY,
            0x009f_cfe0,
            crate::dispatch::methods::close_handle_destruct(e, Ptr::new(base.wrapping_add(offset)))
        );
    }
    typed_call!(
        FAMILY,
        0x009f_d320,
        crate::dispatch::object_callbacks::destruct(e, list); inline);
    typed_call!(
        FAMILY,
        0x009f_d320,
        crate::dispatch::object_callbacks::destruct(e, Ptr::new(base.wrapping_add(0x38))); inline);
    e.call(DELETE_CRITICAL_SECTION, &args![base.wrapping_add(0x1c)]);
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 009fe960
/// `CAsyncIo::Request`: checks alignment when requested, allocates and initializes a `CAsyncRequest`, and queues it.
#[allow(clippy::too_many_arguments)]
pub fn async_io_request(
    e: &mut Engine,
    this: Ptr,
    position_low: u32,
    position_high: u32,
    length: u32,
    aligned: u32,
    buffer: u32,
    sample: u32,
    user: u32,
) -> u32 {
    let base = this.addr();
    if aligned != 0 {
        for value in [position_low, length, buffer] {
            let file = e.mem.u32(base.wrapping_add(0x18));
            let unit = e.vcall(file, 0x10, &args![]).u32();
            if value & unit.wrapping_sub(1) != 0 {
                return VFW_E_BADALIGN;
            }
        }
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x28u32)
    )
    .addr();
    if block == 0 {
        return E_OUTOFMEMORY;
    }
    let file = e.mem.u32(base.wrapping_add(0x18));
    let mut hr = typed_call!(
        FAMILY,
        0x009f_ded0,
        crate::dispatch::components::vfw_e_timeout_get_u32(
            e,
            Ptr::new(block),
            base,
            file,
            position_low,
            position_high,
            length,
            aligned,
            buffer,
            sample,
            user
        )
    );
    if !hr_failed(hr) {
        hr = typed_call!(
            FAMILY,
            0x009f_e7e0,
            crate::dispatch::object_callbacks::vfw_e_wrong_state_query_set_event(
                e,
                this,
                Ptr::new(block)
            ); inline);
        if !hr_failed(hr) {
            return hr;
        }
    }
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(block))
    );
    hr
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009f_9980, guid_equal(Ptr, Ptr) -> u32),
        entry!(0x009f_9a80, media_type_matches_partial(Ptr, Ptr) -> u32),
        entry!(0x009f_9e50, base_filter_join_graph(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a350, base_pin_check_connect(Ptr, Ptr) -> u32),
        entry!(0x009f_a520, base_pin_new_segment(Ptr, u32, u32, u32, u32, f64) -> u32),
        entry!(0x009f_a5f0, media_sample_release(Ptr) -> u32),
        entry!(0x009f_a680, media_sample_get_time(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_aa20, media_sample_set_properties(Ptr, u32, Ptr) -> u32),
        entry!(0x009f_aca0, base_allocator_get_properties(Ptr, Ptr) -> u32),
        entry!(0x009f_ad00, base_allocator_get_buffer(Ptr, Ptr, u32, u32, u32) -> u32),
        entry!(0x009f_ada0, base_allocator_set_notify(Ptr, Ptr) -> u32),
        entry!(0x009f_ae30, base_allocator_get_free_count(Ptr, Ptr) -> u32),
        entry!(0x009f_ae90, base_allocator_commit(Ptr) -> u32),
        entry!(0x009f_af50, base_allocator_decommit(Ptr) -> u32),
        entry!(0x009f_b050, base_allocator_set_properties(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_b290, filter_mapper_apply(Ptr, Ptr, u32) -> u32),
        entry!(0x009f_b860, base_filter_run(Ptr, u64) -> u32),
        entry!(0x009f_ba40, base_filter_register(Ptr) -> u32),
        entry!(0x009f_bab0, base_filter_unregister(Ptr) -> u32),
        entry!(0x009f_bcc0, enum_media_types_next(Ptr, u32, Ptr, Ptr) -> u32),
        entry!(0x009f_bfc0, base_pin_try_media_types(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_c0b0, base_pin_agree_media_type(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_c480, base_allocator_release_buffer(Ptr, Ptr) -> u32),
        entry!(0x009f_c890, base_pin_construct(Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32) -> Ptr),
        entry!(0x009f_cc60, mem_allocator_alloc(Ptr) -> u32),
        entry!(0x009f_cff0, wide_string_copy_n(Ptr, Ptr, u32) -> Ptr),
        entry!(0x009f_d030, wide_string_cmp(Ptr, Ptr) -> i32),
        entry!(0x009f_d080, wide_string_len(Ptr) -> u32),
        entry!(0x009f_d1c0, base_list_find(Ptr, Ptr) -> Ptr),
        entry!(0x009f_d2d0, base_list_add_tail_list(Ptr, Ptr) -> u32),
        entry!(0x009f_d5a0, create_memory_allocator(Ptr) -> u32),
        entry!(0x009f_d7f0, async_output_pin_request(Ptr, Ptr, u32) -> u32),
        entry!(0x009f_d970, async_output_pin_sync_read_aligned(Ptr, Ptr) -> u32),
        entry!(0x009f_daf0, async_output_pin_wait_for_next(Ptr, u32, Ptr, Ptr) -> u32),
        entry!(0x009f_e090, async_io_length(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_e570, async_io_wait_for_next(Ptr, u32, Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_e690, async_io_begin_flush(Ptr) -> u32),
        entry!(0x009f_e780, async_io_start_thread(Ptr) -> u32),
        entry!(0x009f_e870, async_io_destruct(Ptr)),
        entry!(0x009f_e960, async_io_request(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
