use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FILE_HEADER_CLASS: u32 = 0x0126_c6c8;

pub(in crate::havok) fn store_empty_relocation_info(e: &mut Engine, at: u32) {
    for array in [0u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, NOT_OWNED);
    }
    e.mem.set_u32(at + 0x30, 0);
}

const NOT_OWNED: u32 = 0x8000_0000;

// Typed from 00dbc860
pub fn save_file_header(
    e: &mut Engine,
    options: u32,
    writer: u32,
    stream: u32,
    section_count: u32,
) {
    e.with_stack(0x74, |e, frame| {
        let info = frame.addr();
        let header = info + 0x34;
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e,crate::word_as(Ptr::<()>::new(header)),crate::word_as(0xffff_ffffu32 as i32),crate::word_as(0x40u32)); registers Ptr::<()>::new(header),
                0xffff_ffffu32 as i32,
                0x40u32).ptr::<()>();
        e.mem.set_u32(header, 0x57e0_e057);
        e.mem.set_u32(header + 4, 0x10c0_c010);
        e.mem.set_u8(header + 0x28, 0);
        let first = e.mem.u32(options);
        e.mem.set_u32(header + 8, first);
        e.mem.set_u32(header + 0xc, 7);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(Ptr::<()>::new(header + 0x10)),crate::word_as(Ptr::<()>::new(options + 4)),crate::word_as(4u32)); registers Ptr::<()>::new(header + 0x10),
                Ptr::<()>::new(options + 4),
                4u32).ptr::<()>();
        e.mem.set_u32(header + 0x14, section_count);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e,crate::word_as(Ptr::<()>::new(header + 0x38)),crate::word_as(0xffff_ffffu32 as i32),crate::word_as(8u32)); registers Ptr::<()>::new(header + 0x38),
                0xffff_ffffu32 as i32,
                8u32).ptr::<()>();
        let version = e.mem.u32(options + 0xc);
        if version == 0 {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00db_da20, crate::dispatch::forward::hkp_packfile_writer_get_current_version(e,crate::word_as(header + 0x28),crate::word_as(0x10u32)); registers header + 0x28,
                    0x10u32).u32();
        } else {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10b0, crate::havok::methods::hk_string_str_ncpy(e,crate::word_as(header + 0x28),crate::word_as(version),crate::word_as(0x10u32)));
        }
        store_empty_relocation_info(e, info);
        e.vcall(writer, 0xc, &args![stream, header, FILE_HEADER_CLASS, info]);
        typed_call!(
            FAMILY,
            0x00e0_28e0,
            crate::havok::components::hk_relocation_info_destructor(
                e,
                Ptr::new(info)
            )
        );
    });
}
