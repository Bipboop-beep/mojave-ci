use super::shared::chain_root_value;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn walk_chain(e: &mut Engine, table_owner: u32, start: u32, buffer: u32) -> ChainResult {
    let mut link = e.mem.u32(start.wrapping_add(0xc));
    if link == 0 {
        return ChainResult::Value(e.mem.u32(start.wrapping_add(0x1c)));
    }
    let table = e.mem.u32(table_owner);
    let mut previous = start;
    loop {
        let object = e.mem.u32(link);
        let kind = e.mem.u32(object.wrapping_add(0xc));
        let flags = e
            .mem
            .u32(table.wrapping_add(kind.wrapping_mul(4)).wrapping_add(0x110));
        if flags.to_le_bytes()[0] & 0x80 != 0 {
            let object = e.mem.u32(link);
            let argument = e.mem.u32(previous.wrapping_add(4));
            let value = e
                .vcall(object.wrapping_add(0x10), 0x10, &args![argument])
                .u32();
            return ChainResult::Value(value);
        }
        if flags & 0x100 != 0 {
            let resolved = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_d4b0, crate::havok::bv_tree_agent3::jump_through_first(e,crate::word_as(link),crate::word_as(buffer)); registers link, buffer).u32();
            let argument = e.mem.u32(previous.wrapping_add(4));
            let value = e.vcall(resolved, 0x10, &args![argument]).u32();
            return ChainResult::Value(value);
        }
        if flags & 0x20_0000 != 0 {
            return ChainResult::Value(chain_root_value(e, start));
        }
        if flags & 0x40_0000 != 0 {
            return ChainResult::Accept;
        }
        previous = link;
        link = e.mem.u32(link.wrapping_add(0xc));
        if link == 0 {
            return ChainResult::Value(e.mem.u32(previous.wrapping_add(0x1c)));
        }
    }
}

// Typed from 00e48b90
#[allow(clippy::too_many_arguments)]
pub fn minus_one_answer_uses_the_fallback_root(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    table_owner: u32,
    start: u32,
    fallback_node: u32,
    object: u32,
    argument: u32,
) -> u32 {
    let mut second = e.vcall(object, 0x10, &args![argument]).u32();
    if second == u32::MAX {
        second = chain_root_value(e, fallback_node);
    }
    let first = e.with_stack(0x204, |e, frame| {
        walk_chain(e, table_owner, start, frame.addr().wrapping_add(4))
    });
    match first {
        ChainResult::Accept => {
            e.mem.set_u8(out, 1);
        }
        ChainResult::Value(first) => {
            typed_call!(FAMILY,0x00e4_8830, crate::havok::geometry_support::group_filter::the_group_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0xc)), out, first, second));
        }
    }
    out
}

enum ChainResult {
    Value(u32),
    Accept,
}
