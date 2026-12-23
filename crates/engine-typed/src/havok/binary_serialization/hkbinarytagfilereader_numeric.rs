use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PARSE_ERROR_ID: u32 = 0x2ab6_036f;

use crate::havok::binary_serialization::hkbinarytagfilereader_link::report_error;

// Typed from 00dc6e50
pub fn read_object_tree(e: &mut Engine, this: u32, out: u32) -> u32 {
    e.with_stack(0x214, |e, frame| {
        let f = frame.addr();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(f + 0x10),crate::word_as(4u32),crate::word_as(1u32 as i32)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(f),crate::word_as(4u32),crate::word_as(1u32 as i32)));
        if e.mem.u32(f + 0x10) == 0xcab0_0d1e && e.mem.u32(f) == 0xd011_face {
            let mut tag = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::binary_serialization::hkbinarytagfilereader_query::read_int_32(e, this)) as i32;
            loop {
                if tag == -1 {
                    break;
                }
                let case = (tag as u32).wrapping_sub(1);
                if case > 5 {
                    break;
                }
                match case {
                    0 => {
                        let version = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::binary_serialization::hkbinarytagfilereader_query::read_int_32(e, this));
                        if version != 0 {
                            report_error(e, f + 4, f + 0x14, 0x010d_6d7c, 1, PARSE_ERROR_ID, 0x1d9);
                            typed_call!(FAMILY,0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, Ptr::new(f + 4)));
                            break;
                        }
                    }
                    1 => {
                        if typed_call!(FAMILY,0x00dc_6c90, crate::havok::binary_serialization::hkbinarytagfilereader_link::read_class(e, this)) == 1 {
                            break;
                        }
                    }
                    2 | 3 | 5 => {
                        typed_call!(FAMILY,0x00dc_6970, crate::havok::binary_serialization::hkbinarytagfilereader_link::read_object(e, this, out, tag));
                        return out;
                    }
                    _ => break,
                }
                tag = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::binary_serialization::hkbinarytagfilereader_query::read_int_32(e, this)) as i32;
            }
        } else {
            report_error(e, f + 4, f + 0x14, 0x010d_6d38, 1, PARSE_ERROR_ID, 0x1c5);
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, Ptr::new(f + 4)));
        }
        typed_call!(FAMILY,0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(out), 0u32));
        out
    })
}
