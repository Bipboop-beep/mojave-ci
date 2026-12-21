use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00dd9d70
pub fn the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(
    e: &mut Engine,
    array: u32,
) -> i32 {
    let mut total = 4i32;
    let mut index = 0i32;
    if e.mem.i32(array + 4) > 0 {
        loop {
            let data = e.mem.u32(array);
            let element = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_a850, crate::havok::allocator_tables::query(e,crate::word_as(element)); registers element).i32();
            index += 1;
            total = total.wrapping_add(size);
            if index >= e.mem.i32(array + 4) {
                break;
            }
        }
    }
    total
}

// Typed from 00dd9da0
pub fn the_geometry_array_is_written_inside_its_own_section_visit(
    e: &mut Engine,
    this: u32,
    array: u32,
) {
    let section = e.mem.u32(this + 0x10);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let count = e.mem.u32(array + 4);
    let archive = e.mem.u32(this + 0xc);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0940,
        crate::havok::display_streams::hk_oarchive_write32(
            e,
            crate::word_as(archive),
            crate::word_as(count)
        )
    );
    let mut index = 0i32;
    if e.mem.i32(array + 4) > 0 {
        loop {
            let data = e.mem.u32(array);
            let element = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let archive = e.mem.u32(this + 0xc);
            typed_call!(FAMILY,0x00dd_a8c0, crate::havok::debug_display_helpers::support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group::the_first_types_write_their_transform_and_vectors(e, archive, element));
            index += 1;
            if index >= e.mem.i32(array + 4) {
                break;
            }
        }
    }
    let section = e.mem.u32(this + 0x10);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
