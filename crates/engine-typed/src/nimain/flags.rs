//! BSXFlags stores the scene object's collision and animation flags as named integer data.
use super::{
    extra_data, float_extra_data,
    helpers::{
        create_tag, destroy_tag, ni_new, ni_sized_delete, set_tag_name, viewer_bool,
        viewer_class_name, CREATED_NAME,
    },
    integer_extra_data, string_extra_data, FAMILY,
};
use crate::{ai, animation, cell_refs, dispatch, scene};
use engine_core::prelude::*;

const NAME: u32 = 0x0120_2ddc;
const RTTI: u32 = 0x0120_2de0;
const TABLE: u32 = 0x010c_1854;
const INTEGER_TABLE: u32 = 0x010a_0d24;
const LABELS: [u32; 9] = [
    0x010c_1948,
    0x010c_1940,
    0x010c_1934,
    0x010c_1928,
    0x010c_1920,
    0x010c_1910,
    0x010c_1904,
    0x010c_18f4,
    0x010c_18e8,
];

// Typed from 00624b70
pub fn find(e: &mut Engine, object: Ptr, mask: u32) -> u32 {
    let flags = typed_call!(FAMILY, 0x00c4_3490, lookup(e, object));
    if flags.is_null() {
        return 0;
    }
    typed_call!(
        cell_refs::FAMILY,
        0x0044_8a60,
        cell_refs::methods::modelloader_get_offset_6(e, flags, mask)
    )
}

fn destroy_integer(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), INTEGER_TABLE);
    typed_call!(FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
}

// Typed from 00a99d00
pub fn delete_integer(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_integer(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x10);
    }
    this
}

fn init(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a7_b2e0, extra_data::construct(e, this));
    e.mem.set_u32(this.addr(), INTEGER_TABLE);
    e.mem.set_u32(this.addr() + 0xc, value);
    e.mem.set_u32(this.addr(), TABLE);
    typed_call!(FAMILY, 0x00c4_3470, name(e, this));
    this
}

// Typed from 00c42f70
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init(e, this, 0)
}

// Typed from 00c42ff0
pub fn construct_with_value(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    init(e, this, value)
}

// Typed from 00c43070
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TABLE);
    destroy_integer(e, this);
}

// Typed from 00c430b0
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, cloning: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x00a9_9c40,
        dispatch::lifecycle::ni_extra_data_update_extra_data_copy_members(e, this, target, cloning)
    );
}

// Typed from 00c430d0
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a9_9d30,
        float_extra_data::load_binary(e, this, stream)
    );
}

// Typed from 00c430f0
pub fn link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        animation::FAMILY,
        0x00a9_af00,
        animation::forwarding::ni_text_key_extra_data_link_object(e, this, stream)
    );
}

// Typed from 00c43110
pub fn register(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    !typed_call!(
        FAMILY,
        0x00a8_9ae0,
        super::binary_extra_data::register_streamables(e, this, stream)
    )
}

// Typed from 00c43140
pub fn save(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a9_a4e0,
        float_extra_data::save_binary(e, this, stream)
    );
}

// Typed from 00c43160
pub fn equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    u8::from(typed_call!(
        FAMILY,
        0x00a7_42a0,
        string_extra_data::is_equal(e, this, other)
    ))
}

// Typed from 00c43190
pub fn create(e: &mut Engine) -> u32 {
    let block = ni_new(e, 0x10);
    let flags = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c4_2f70, construct(e, Ptr::new(block)))
    };
    set_tag_name(e, flags, CREATED_NAME);
    flags.addr()
}

fn grow(e: &mut Engine, strings: Ptr, text: u32) {
    let index = u32::from(e.mem.u16(strings.addr() + 0xa));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        typed_call!(
            dispatch::FAMILY,
            0x0047_0000,
            dispatch::misc_018::ni_t_array_set_at_grow(e, strings, index, slot.addr())
        );
    });
}

// Typed from 00c43220
pub fn viewer(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a9_9d70,
        integer_extra_data::get_viewer_strings(e, this, strings)
    );
    let name = e.mem.u32(RTTI);
    let heading = viewer_class_name(e, Ptr::new(name));
    grow(e, strings, heading);
    for (bit, label) in LABELS.into_iter().enumerate() {
        let set = e.mem.u32(this.addr() + 0xc) & (1 << bit) != 0;
        let text = viewer_bool(e, label, set);
        if bit == 0 {
            grow(e, strings, text);
        } else {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), text);
                typed_call!(
                    ai::FAMILY,
                    0x0096_a610,
                    ai::playercharacter_p4::fn_0096a610(e, strings, slot.addr())
                );
            });
        }
    }
}

// Typed from 00c43470
pub fn name(e: &mut Engine, this: Ptr) {
    let cell = e.global::<u32>(NAME);
    set_tag_name(e, this, cell);
}

// Typed from 00c43490
pub fn lookup(e: &mut Engine, object: Ptr) -> Ptr {
    if object.is_null() {
        return Ptr::NULL;
    }
    let cell = e.global::<u32>(NAME);
    let data = typed_call!(
        scene::FAMILY,
        0x00a5_bdd0,
        scene::extra::get_extra_data(e, object, Ptr::new(cell))
    );
    if !data.is_null() && e.vcall(data.addr(), 8, &args![]).u32() == RTTI {
        data
    } else {
        Ptr::NULL
    }
}

// Typed from 00c43500
pub fn init_name(e: &mut Engine) {
    create_tag(e, NAME, 0x010c_1954);
}

// Typed from 00c435a0
pub fn release_name(e: &mut Engine) {
    destroy_tag(e, NAME);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_4b70, find(Ptr, u32) -> u32),
        entry!(0x00a9_9d00, delete_integer(Ptr, u32) -> Ptr),
        entry!(0x00c4_2f70, construct(Ptr) -> Ptr),
        entry!(0x00c4_2ff0, construct_with_value(Ptr, u32) -> Ptr),
        entry!(0x00c4_3070, destruct(Ptr)),
        entry!(0x00c4_30b0, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c4_30d0, load(Ptr, Ptr)),
        entry!(0x00c4_30f0, link(Ptr, Ptr)),
        entry!(0x00c4_3110, register(Ptr, Ptr) -> bool),
        entry!(0x00c4_3140, save(Ptr, Ptr)),
        entry!(0x00c4_3160, equal(Ptr, Ptr) -> u8),
        entry!(0x00c4_3190, create() -> u32),
        entry!(0x00c4_3220, viewer(Ptr, Ptr)),
        entry!(0x00c4_3470, name(Ptr)),
        entry!(0x00c4_3490, lookup(Ptr) -> Ptr),
        entry!(0x00c4_3500, init_name()),
        entry!(0x00c4_35a0, release_name()),
    ]
}
