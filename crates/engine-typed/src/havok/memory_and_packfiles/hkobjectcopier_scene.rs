use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_COPIER_VTABLE: u32 = 0x010e_a3b0;

fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}

fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00e03120
pub fn constructor_and_destructor(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OBJECT_COPIER_VTABLE);
    let layout_in = e.mem.u32(first.addr());
    e.mem.set_u32(this.addr() + 8, layout_in);
    let layout_out = e.mem.u32(second.addr());
    e.mem.set_u32(this.addr() + 0xc, layout_out);
    let differ = e.mem.u8(this.addr() + 9) != e.mem.u8(this.addr() + 0xd);
    e.mem.set_u32(this.addr() + 0x10, flags);
    e.mem.set_u8(this.addr() + 0x14, u8::from(differ));
    this
}

// Typed from 00e03240
pub fn apply_defaults_for(e: &mut Engine, class: Ptr, member: Ptr, index: u32, stream: u32) -> u32 {
    visit_apply_defaults_for(e, class, member, index, stream)
}

fn visit_apply_defaults_for(
    e: &mut Engine,
    class: Ptr,
    member: Ptr,
    index: u32,
    stream: u32,
) -> u32 {
    let mut result = typed_call!(
        FAMILY,
        0x00d4_71c0,
        crate::havok::constraint_context::hk_class_get_default(
            e,
            class,
            index as i32,
            Ptr::new(stream)
        )
    );
    if e.mem.u8(member.addr() + 0xc) == 0x19 {
        let member_class = typed_call!(
            FAMILY,
            0x00d8_6920,
            crate::havok::fields::hk_class_member_get_class(e, member)
        );
        if member_class != 0 {
            let mut repeat = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, member)
            );
            if repeat > 0 {
                loop {
                    let mut i: i32 = 0;
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(member_class))); registers Ptr::<()>::new(member_class)).i32() > 0
                    {
                        loop {
                            let inner = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(Ptr::<()>::new(member_class)),crate::word_as(i)); registers Ptr::<()>::new(member_class),
                                    i).u32();
                            if engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_3240, apply_defaults_for(
                                e,
                                Ptr::new(member_class),
                                Ptr::new(inner),
                                i as u32,
                                stream,
                            )) == 0
                            {
                                result = 0;
                            }
                            i += 1;
                            if i >= engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(member_class))); registers Ptr::<()>::new(member_class)).i32() {
                                break;
                            }
                        }
                    }
                    repeat -= 1;
                    if repeat == 0 {
                        break;
                    }
                }
            }
        }
    }
    result
}

// Typed from 00e04a00
pub fn hk_relocation_info_add_global(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let array = this.addr() + 0xc;
    grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size << 4);
    e.mem.set_u32(slot, a);
    e.mem.set_u32(slot + 4, b);
    e.mem.set_u32(slot + 8, c);
    e.mem.set_u32(slot + 0xc, d);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
