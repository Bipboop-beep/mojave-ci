use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const MEMORY_MANAGER: u32 = 0x011f_6238;

fn destruct_template_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, VTABLE_TEMPLATE_ARRAY);
    let buffer = e.mem.u32(array + ARRAY_BUFFER);
    if buffer != 0 {
        let size = e.mem.u32(array + ARRAY_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_a0d0,
            crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::releases_the_non_null_pointers(
                e,
                Ptr::new(array),
                buffer,
                size
            )
        );
        let buffer = e.mem.u32(array + ARRAY_BUFFER);
        free_array_buffer(e, array, buffer);
    }
}

const ARRAY_BUFFER: u32 = 4;

const ARRAY_SIZE: u32 = 8;

const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;

fn free_array_buffer(e: &mut Engine, array: u32, buffer: u32) {
    e.vcall(array, 8, &args![buffer]);
    e.mem.set_u32(array + ARRAY_BUFFER, 0);
    e.mem.set_u32(array + 0xc, 0);
    e.mem.set_u32(array + ARRAY_SIZE, 0);
}

const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;

const VTABLE_TEMPLATE: u32 = 0x010c_8dcc;

// Typed from 00cbadb0
pub fn releases_the_items_and_frees_the_buffer(e: &mut Engine, this: Ptr) {
    destruct_template_array(e, this.addr());
}

// Typed from 00cbaec0
pub fn bhk_template_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_template_array(e, this.addr());
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cbaf90
pub fn destroys_a_template(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_TEMPLATE);
    let array = me + 0xc;
    let buffer = e.mem.u32(me + 0x10);
    if buffer != 0 {
        let size = e.mem.u32(array + ARRAY_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_a0d0,
            crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::releases_the_non_null_pointers(
                e,
                Ptr::new(array),
                buffer,
                size
            )
        );
        let buffer = e.mem.u32(array + ARRAY_BUFFER);
        free_array_buffer(e, array, buffer);
    }
    destruct_template_array(e, array);
    e.call(EXTRA_DATA_DESTRUCT, &args![this]);
}
