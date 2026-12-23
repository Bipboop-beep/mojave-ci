//! BGSRagdoll inverse-kinematics records. Each group owns a name array
//! followed by a parallel array of fixed-size records.
use crate::crt::low_word;
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits};

fn same_float(e: &Engine, left: u32, right: u32, at: u32) -> bool {
    x87_load32(e.mem.u32(left + at)) == x87_load32(e.mem.u32(right + at))
}

// Typed from 005ed160
/// Grab entries contain three packed joint indices.
pub fn same_grab(e: &mut Engine, left: u32, right: u32) -> bool {
    (0..3).all(|i| e.mem.u16(left + 2 * i) == e.mem.u16(right + 2 * i))
}

// Typed from 005ec760
/// Ignore the padding byte between the flag and the transform.
pub fn same_foot(e: &mut Engine, left: u32, right: u32) -> bool {
    (0..3).all(|i| e.mem.u16(left + 2 * i) == e.mem.u16(right + 2 * i))
        && e.mem.u8(left + 6) == e.mem.u8(right + 6)
        && (0..12).all(|i| same_float(e, left, right, 8 + 4 * i))
}

// Typed from 005ecd10
/// Check the three look vectors from the end of the record towards its head.
pub fn same_look(e: &mut Engine, left: u32, right: u32) -> bool {
    e.mem.u16(left) == e.mem.u16(right)
        && e.mem.u16(left + 2) == e.mem.u16(right + 2)
        && [28, 16, 4]
            .into_iter()
            .all(|start| (0..3).all(|i| same_float(e, left, right, start + i * 4)))
}

#[derive(Clone, Copy)]
enum Group {
    Foot,
    Look,
    Grab,
}

impl Group {
    fn names(self) -> u32 {
        match self {
            Self::Foot => 0x20,
            _ => 4,
        }
    }
    fn element(self, e: &mut Engine, array: u32, index: u32) -> u32 {
        match self {
            Self::Foot => engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_edc0,
                crate::forms::unplaced_a_005::recipes_ragdoll::simple_array_elem_38(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            ),
            Self::Look => typed_call!(
                crate::pathing::FAMILY,
                0x0069_1750,
                crate::pathing::navmesh::element_28(e, Ptr::new(array), index)
            )
            .addr(),
            Self::Grab => typed_call!(
                crate::pathing::FAMILY,
                0x0069_ccf0,
                crate::pathing::navmesh_bounds::triangle_at(e, Ptr::new(array), index)
            ),
        }
    }
    fn differs(self, e: &mut Engine, left: u32, right: u32) -> bool {
        match self {
            Self::Foot => typed_call!(
                super::FAMILY,
                0x005e_c8f0,
                super::operations::test_4(e, Ptr::new(left), right)
            ),
            Self::Look => typed_call!(
                super::FAMILY,
                0x005e_ce20,
                super::operations::test_5(e, Ptr::new(left), right)
            ),
            Self::Grab => typed_call!(
                super::FAMILY,
                0x005e_d1b0,
                super::operations::test_6(e, Ptr::new(left), right)
            ),
        }
    }
}

fn count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}
pub(crate) fn name_slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}
fn name_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = name_slot(e, array, index);
    e.mem.u32(slot)
}

fn different_group(e: &mut Engine, group: Group, left: u32, right: u32) -> bool {
    let names = group.names();
    let elements = names + 16;
    let mut changed = count(e, left + elements) != count(e, right + elements);
    if !changed {
        let mut i = 0;
        while i < count(e, left + elements) && !changed {
            let from = group.element(e, right + elements, i);
            let to = group.element(e, left + elements, i);
            changed = group.differs(e, to, from);
            i += 1;
        }
    }
    let unequal_lengths = count(e, left + names) != count(e, right + names);
    if changed || unequal_lengths {
        return true;
    }
    let mut i = 0;
    while i < count(e, left + names) && !changed {
        let from = name_at(e, right + names, i);
        let to = name_at(e, left + names, i);
        changed = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(e, to, from)
        ) != 0;
        i += 1;
    }
    changed || e.mem.u8(left) != e.mem.u8(right)
}

fn empty(e: &mut Engine, array: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, Ptr::new(array), 1u8)
    );
}
fn release_names(e: &mut Engine, names: u32) {
    let mut index = 0;
    while index < count(e, names) {
        let text = name_at(e, names, index);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(text))
        );
        index += 1;
    }
}
fn duplicate_name(e: &mut Engine, source: u32, destination: u32, index: u32) {
    let text = name_at(e, source, index);
    let len = typed_call!(
        super::FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, text)
    );
    let bytes = len.wrapping_add(1);
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, bytes)
    );
    let text = name_at(e, source, index);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(e, buffer, bytes, Ptr::new(text))
    );
    let out = name_slot(e, destination, index);
    e.mem.set_u32(out, buffer.addr());
}

fn replace_group(e: &mut Engine, group: Group, to: u32, from: u32) {
    let names = group.names();
    let elements = names + 16;
    empty(e, to + elements);
    release_names(e, to + names);
    empty(e, to + names);
    let (resize, words) = match group {
        Group::Foot => (0x005e_f010, 14),
        Group::Look => (0x005e_f1f0, 10),
        Group::Grab => (0x005e_f3d0, 1),
    };
    let n = count(e, from + elements);
    e.call(resize, &args![to + elements, n, 1u32]);
    let n = count(e, from + names);
    typed_call!(
        crate::ai::FAMILY,
        0x006f_2290,
        crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(
            e,
            Ptr::new(to + names),
            n,
            1u8
        )
    );
    let mut i = 0;
    while i < count(e, from + elements) {
        let src = group.element(e, from + elements, i);
        let dst = group.element(e, to + elements, i);
        for word in 0..words {
            let bits = e.mem.u32(src + 4 * word);
            e.mem.set_u32(dst + 4 * word, bits);
        }
        if matches!(group, Group::Grab) {
            let last = e.mem.u16(src + 4);
            e.mem.set_u16(dst + 4, last);
        }
        i += 1;
    }
    let mut i = 0;
    while i < count(e, from + names) {
        duplicate_name(e, from + names, to + names, i);
        i += 1;
    }
    if matches!(group, Group::Foot) {
        for i in 1..=7 {
            let bits = x87_quiet_bits(e.mem.u32(from + i * 4));
            e.mem.set_u32(to + i * 4, bits);
        }
    }
    let enabled = e.mem.u8(from);
    e.mem.set_u8(to, enabled);
}

fn release_group(e: &mut Engine, names: u32) {
    release_names(e, names);
    empty(e, names + 16);
    empty(e, names);
}

// Typed from 005edfb0
/// Release each name before discarding its two array headers.
pub fn clear_groups(e: &mut Engine, base: u32) {
    empty(e, base + 0x80);
    for offset in [0xb0, 0xd4, 0xf8] {
        release_group(e, base + offset);
    }
}

// Typed from 005edd00
/// Restore tuning values, clear owned buffers and mark joint indices as unset.
pub fn reset(e: &mut Engine, base: u32) {
    for (index, addr) in [
        0x0103_0ff0,
        0x0104_722c,
        0x0101_81bc,
        0x0101_8180,
        0,
        0x0101_e2bc,
        0,
        0x0101_7718,
        0x0101_7870,
        0x0101_7870,
        0x0101_7718,
        0x0104_7228,
        0x0104_7224,
    ]
    .into_iter()
    .enumerate()
    {
        let bits = match index {
            4 => 1f32.to_bits(),
            6 => 0,
            _ => x87_quiet_bits(e.global::<u32>(addr)),
        };
        e.mem
            .set_u32(base + 0x44 + low_word(index as u64) * 4, bits);
    }
    empty(e, base + 0x80);
    release_group(e, base + 0xb0);
    for field in [0x94, 0x98, 0x9c, 0xa0, 0xa8, 0xac] {
        e.mem.set_u32(base + field, 0);
    }
    release_group(e, base + 0xd4);
    release_group(e, base + 0xf8);
    for offset in [0x124, 0x126, 0x128] {
        e.mem.set_u16(base + offset, u16::MAX);
    }
    for offset in [0x40, 0x90, 0xd0, 0xf4, 0x118] {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u32(base + 0x144, 0);
    e.mem.set_u32(base + 0x140, 0);
}

// Typed from 005ec920
pub fn foot_differs(e: &mut Engine, left: u32, right: u32) -> bool {
    different_group(e, Group::Foot, left, right)
        || (1..=7).any(|i| !same_float(e, left, right, i * 4))
}

// Typed from 005ecb30
pub fn copy_foot(e: &mut Engine, to: u32, from: u32) {
    replace_group(e, Group::Foot, to, from);
}

// Typed from 005ece50
pub fn look_differs(e: &mut Engine, left: u32, right: u32) -> bool {
    different_group(e, Group::Look, left, right)
}

// Typed from 005ecfd0
pub fn copy_look(e: &mut Engine, to: u32, from: u32) {
    replace_group(e, Group::Look, to, from);
}

// Typed from 005ed1e0
pub fn grab_differs(e: &mut Engine, left: u32, right: u32) -> bool {
    different_group(e, Group::Grab, left, right)
}

// Typed from 005ed360
pub fn copy_grab(e: &mut Engine, to: u32, from: u32) {
    replace_group(e, Group::Grab, to, from);
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005e_c760,same_foot(u32,u32)->bool),
        entry!(0x005e_c920,foot_differs(u32,u32)->bool),
        entry!(0x005e_cb30, copy_foot(u32, u32)),
        entry!(0x005e_cd10,same_look(u32,u32)->bool),
        entry!(0x005e_ce50,look_differs(u32,u32)->bool),
        entry!(0x005e_cfd0, copy_look(u32, u32)),
        entry!(0x005e_d160,same_grab(u32,u32)->bool),
        entry!(0x005e_d1e0,grab_differs(u32,u32)->bool),
        entry!(0x005e_d360, copy_grab(u32, u32)),
        entry!(0x005e_dd00, reset(u32)),
        entry!(0x005e_dfb0, clear_groups(u32)),
    ]
}
