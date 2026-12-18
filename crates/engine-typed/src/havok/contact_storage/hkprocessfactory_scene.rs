use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const ENTRY_SIZE: u32 = 0xc;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00dd9380
pub fn hk_process_factory_register_process(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    creator: u32,
) -> u32 {
    let me = this.addr();
    let section = e.mem.u32(me + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut entry = 0;
    let mut index: i32 = 0;
    if e.mem.i32(me + 0x10) > 0 {
        let mut offset: u32 = 0;
        loop {
            let data = e.mem.u32(me + 0xc);
            let entry_name = e.mem.u32(offset.wrapping_add(data)) & 0xffff_fffe;
            let difference = if entry_name == 0 {
                // A null name differs only from a non-null one.
                if name != 0 {
                    u32::MAX
                } else {
                    0
                }
            } else if name == 0 {
                u32::MAX
            } else {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(Ptr::<()>::new(entry_name)),crate::word_as(Ptr::<()>::new(name))); registers Ptr::<()>::new(entry_name), Ptr::<()>::new(name))
                .i32() as u32
            };
            if difference == 0 {
                let data = e.mem.u32(me + 0xc);
                entry = data.wrapping_add((index as u32).wrapping_mul(ENTRY_SIZE));
                break;
            }
            index += 1;
            offset = offset.wrapping_add(ENTRY_SIZE);
            if index >= e.mem.i32(me + 0x10) {
                break;
            }
        }
    }
    if entry == 0 {
        let array = me + 0xc;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = e.mem.i32(array + 4);
        let wanted = size.wrapping_add(1);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if wanted >= doubled { wanted } else { doubled };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    ENTRY_SIZE as i32
                )
            );
        }
        let data = e.mem.u32(array);
        let slot = data.wrapping_add((e.mem.u32(array + 4)).wrapping_mul(ENTRY_SIZE));
        if slot != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0a60,
                crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(slot))
            );
        }
        let data = e.mem.u32(array);
        e.mem
            .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
        entry = data.wrapping_add((size as u32).wrapping_mul(ENTRY_SIZE));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(entry),
                crate::word_as(name)
            )
        );
        e.mem.set_u32(entry + 4, creator);
        let next = e.mem.u32(me + 8);
        e.mem.set_u32(entry + 8, next);
        e.mem.set_u32(me + 8, next.wrapping_add(1));
    }
    let section = e.mem.u32(me + 0x18);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    e.mem.u32(entry + 8)
}
