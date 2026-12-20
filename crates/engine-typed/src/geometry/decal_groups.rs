//! Collect decal placement vectors from a named subtree.
use super::FAMILY;
use engine_core::prelude::*;

const NAME_HOLDER: u32 = 0x0120_43d0;
const EXTRA_DATA_NAME_TEXT: u32 = 0x0102_0504;
const GROUP_PREFIX_TEXT: u32 = 0x010c_3940;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const SLOT_IS_NODE: u32 = 0x0c;
const LOCAL_ROTATION: u32 = 0x34;
const LOCAL_TRANSLATION: u32 = 0x58;
const CHILDREN: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
const CHILDREN_SET: u32 = 0xa8;

// Typed from 00c63c10
pub fn collect(e: &mut Engine, node: Ptr) -> bool {
    typed_call!(FAMILY, 0x00c6_3c30, collect_from(e, node, node))
}

// Typed from 00c63c30
pub fn collect_from(e: &mut Engine, node: Ptr, root: Ptr) -> bool {
    let node = node.addr();
    if e.vcall(node, SLOT_IS_NODE, &args![]).u32() == 0 {
        return false;
    }
    if e.mem.u32(NAME_HOLDER) == 0 {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 4u32])
            .u32();
        let holder = if block == 0 {
            0
        } else {
            let text = std::hint::black_box(EXTRA_DATA_NAME_TEXT);
            let handle = if text == 0 {
                e.mem.u32(FIXED_STRING_EMPTY)
            } else {
                e.call(FIXED_STRING_FROM_TEXT, &args![text]).u32()
            };
            e.mem.set_u32(block, handle);
            block
        };
        e.mem.set_u32(NAME_HOLDER, holder);
    }
    let holder = e.mem.u32(NAME_HOLDER);
    let mut groups = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(root), crate::word_as(holder))
    )
    .addr();
    let name = e.mem.u32(node + 8);
    if name == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x004b_75a0,
            crate::forms::component_queries::bs_stristr(
                e,
                crate::word_as(name),
                crate::word_as(GROUP_PREFIX_TEXT)
            )
        ) == 0
    {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(node + CHILDREN_SIZE)) {
            let child = e
                .mem
                .u32(e.mem.u32(node + CHILDREN).wrapping_add(index * 4));
            if child != 0 {
                typed_call!(FAMILY, 0x00c6_3c30, collect_from(e, Ptr::new(child), root));
            }
            index = index.wrapping_add(1);
        }
        return false;
    }
    if groups == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x40)
        );
        groups = if block == 0 {
            0
        } else {
            typed_call!(
                crate::geometry::FAMILY,
                0x00c6_3ab0,
                crate::geometry::polygon::decal_data(e, crate::word_as(block), 0)
            )
            .addr()
        };
        let holder = e.mem.u32(NAME_HOLDER);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bc40,
            crate::nimain::object_net::add_extra_data(
                e,
                crate::word_as(root),
                crate::word_as(holder),
                crate::word_as(groups)
            )
        );
    }
    e.with_stack(0x18, |e, locals| {
        let text = locals.addr();
        let vector = text + 8;
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(
                e,
                crate::word_as(text),
                crate::word_as(GROUP_PREFIX_TEXT)
            )
        );
        let name = e.mem.u32(node + 8);
        let length = if e.mem.u16(text + 4) == 0xffff {
            let chars = e.mem.u32(text);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(chars))
            )
        } else {
            u32::from(e.mem.u16(text + 4))
        };
        let number = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a6d3,
            crate::crt::str2::atol(e, crate::word_as(name.wrapping_add(length)))
        );
        let slot = groups
            .wrapping_add(u32::from_ne_bytes(number.to_ne_bytes()).wrapping_mul(4))
            .wrapping_add(0x14);
        if i32::from(e.mem.u16(groups + 0x10)) < 8 && number < 8 && e.mem.u32(slot) == 0 {
            let block = e
                .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0xc4u32])
                .u32();
            let group = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::geometry::FAMILY,
                    0x00c6_4640,
                    crate::geometry::polygon::decal_group(e, crate::word_as(block))
                )
                .addr()
            };
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(node + CHILDREN_SET)) {
                if index < 8 {
                    let children = e.mem.u32(node + CHILDREN);
                    let child = e.mem.u32(children.wrapping_add(index * 4));
                    let rotation = child.wrapping_add(LOCAL_ROTATION);
                    for (k, element) in (0u32..).zip([2u32, 5, 8]) {
                        let word = x87_quiet_bits(e.mem.u32(rotation + 4 * element));
                        e.mem.set_u32(vector + 4 * k, word);
                    }
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_0c10,
                        crate::dispatch::math::normalize(e, crate::word_as(vector))
                    );
                    let count = u32::from(e.mem.u16(group));
                    for k in 0..3u32 {
                        let word = e.mem.u32(child.wrapping_add(LOCAL_TRANSLATION) + 4 * k);
                        e.mem.set_u32(group + 4 + count * 0xc + 4 * k, word);
                    }
                    let count = u32::from(e.mem.u16(group));
                    for k in 0..3u32 {
                        let word = e.mem.u32(vector + 4 * k);
                        e.mem.set_u32(group + 0x64 + count * 0xc + 4 * k, word);
                    }
                    let count = e.mem.u16(group).wrapping_add(1);
                    e.mem.set_u16(group, count);
                }
                index = index.wrapping_add(1);
            }
            let slot = groups
                .wrapping_add(u32::from_ne_bytes(number.to_ne_bytes()).wrapping_mul(4))
                .wrapping_add(0x14);
            e.mem.set_u32(slot, group);
            let count = e.mem.u16(groups + 0x10).wrapping_add(1);
            e.mem.set_u16(groups + 0x10, count);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, crate::word_as(text), Ptr::new(0), 0)
        );
    });
    true
}
