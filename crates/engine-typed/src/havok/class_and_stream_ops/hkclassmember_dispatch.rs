use engine_core::prelude::*;
const TYPE_PROPERTIES: u32 = 0x011b_6ab0;

pub(in crate::havok) fn type_property(e: &Engine, kind: u32, offset: u32) -> i32 {
    i32::from(e.mem.i16(TYPE_PROPERTIES + kind.wrapping_mul(12) + offset))
}

// Typed from 00d86a90
pub fn hk_class_member_get_alignment(e: &mut Engine, this: Ptr) -> i32 {
    visit_hk_class_member_get_alignment(e, this)
}

fn visit_hk_class_member_get_alignment(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut kind = u32::from(e.mem.u8(t + 0xc));
    if kind == 0x18 || kind == 0x1f {
        kind = u32::from(e.mem.u8(t + 0xd));
    }
    let mut alignment = if kind == 0x19 {
        let mut largest = (kind - 0x18) as i32;
        let mut index = 0i32;
        let class = e.mem.u32(t + 4);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(class))); registers Ptr::<()>::new(class)).i32() > 0
        {
            loop {
                let class = e.mem.u32(t + 4);
                let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(Ptr::<()>::new(class)),crate::word_as(index)); registers Ptr::<()>::new(class), index).u32();
                if visit_hk_class_member_get_alignment(e, Ptr::new(member)) > largest {
                    largest = visit_hk_class_member_get_alignment(e, Ptr::new(member));
                }
                let class = e.mem.u32(t + 4);
                index = index.wrapping_add(1);
                if index
                    >= engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(class))); registers Ptr::<()>::new(class)).i32()
                {
                    break;
                }
            }
        }
        largest
    } else {
        type_property(e, kind, 0xa)
    };
    let flags = u32::from(e.mem.u16(t + 0x10));
    if flags & 0x180 != 0 {
        let raised = i32::from((flags >> 8) & 1 != 0) * 8 + 8;
        if raised > alignment {
            alignment = raised;
        }
    }
    alignment
}
