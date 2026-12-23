//! `BSStripParticleSystem` methods: RTTI, deleting destructor, stream thunks, rendering,
//! cloning and viewer strings.

use super::particle_system;
use super::shared::push_viewer_class_name;
use super::FAMILY;
use crate::nimain::helpers::{ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BSStripParticleSystem` vtable, size, RTTI record and modifier list offset.
const VTABLE: u32 = 0x010b_e35c;
const OBJECT_SIZE: u32 = 0x110;
const RTTI: u32 = 0x0120_2560;
const MODIFIER_LIST: u32 = 0xc8;

/// Renderer mode (+0x200), strip pass flag (+0x208) and strip render slot (+0x1c0).
const RENDERER_MODE: u32 = 0x200;
const RENDERER_STRIP_FLAG: u32 = 0x208;
const RENDERER_STRIP_SLOT: u32 = 0x1c0;

// Typed from 00c257c0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c1b9b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, Ptr::new(this.addr().wrapping_add(MODIFIER_LIST)))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0580,
        crate::nimain::geometry::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c21940
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c1_b0b0,
        particle_system::register_streamables(e, Ptr::new(this.addr()), stream)
    )
}

// Typed from 00c21950
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c1_b1d0,
        particle_system::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    )
}

// Typed from 00c256f0
pub fn on_visible(e: &mut Engine, this: Ptr, culler: Ptr) {
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_fd90,
        crate::culling::visible::geometry_on_visible(
            e,
            Ptr::new(this.addr()),
            Ptr::new(culler.addr())
        )
    );
}

// Typed from 00c25700
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_b3a0,
        particle_system::load_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c25710
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_b810,
        particle_system::link_object(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c25720
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_b400,
        particle_system::save_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c25730
pub fn render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_0610,
        crate::dispatch::scene::geometry_render_immediate(e, this, renderer)
    );
    let mode = e.mem.u32(renderer.addr().wrapping_add(RENDERER_MODE));
    if (mode == 1 || mode == 2) && e.mem.u8(renderer.addr().wrapping_add(RENDERER_STRIP_FLAG)) == 1
    {
        e.vcall(renderer.addr(), RENDERER_STRIP_SLOT, &args![this]);
    }
}

// Typed from 00c25770
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_b850,
        particle_system::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}

// Typed from 00c257d0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let clone = ni_new(e, OBJECT_SIZE);
    if clone != 0 {
        typed_call!(
            FAMILY,
            0x00c1_b5c0,
            particle_system::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, VTABLE);
    }
    typed_call!(
        FAMILY,
        0x00c1_b6f0,
        particle_system::copy_members(e, Ptr::new(this.addr()), Ptr::new(clone), Ptr::new(cloning))
    );
    clone
}
