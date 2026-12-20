//! BSShader: culling node.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010BA608: u32 = 0x010b_a608;

const VALUE_FOR_B4_01016410: u32 = 0x0101_6410;

const VALUE_FOR_B0_010BA600: u32 = 0x010b_a600;

const PENDING_FLAG_01201F70: u32 = 0x0120_1f70;

// Typed from 00bc2960
pub fn flush(e: &mut Engine) {
    if e.global::<u8>(PENDING_FLAG_01201F70) != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00b4_e380,
            crate::culling::fade::shutdown_sdm(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_c130,
            crate::shader::texture_kinds::free_blocks(e)
        );
        e.set_global(PENDING_FLAG_01201F70, 0u8);
    }
}

// Typed from 00bc2980
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(base), 0)
    );
    let first = x87_quiet_bits(e.global::<u32>(VALUE_FOR_B4_01016410));
    e.mem.set_u32(base.wrapping_add(0xb4), first);
    e.mem.set_u32(base, VTABLE_010BA608);
    let second = x87_quiet_bits(e.global::<u32>(VALUE_FOR_B0_010BA600));
    e.mem.set_u8(base.wrapping_add(0xad), 0);
    e.mem.set_u32(base.wrapping_add(0xb0), second);
    e.mem.set_u8(base.wrapping_add(0xac), 0);
    this
}

// Typed from 00bc29c0
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_ea70,
        crate::nimain::node::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings))
    );
}

// Typed from 00bc29e0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let first = x87_quiet_bits(e.global::<u32>(VALUE_FOR_B4_01016410));
    e.mem.set_u32(base.wrapping_add(0xb4), first);
    let second = x87_quiet_bits(e.global::<u32>(VALUE_FOR_B0_010BA600));
    e.mem.set_u32(base, VTABLE_010BA608);
    e.mem.set_u32(base.wrapping_add(0xb0), second);
    e.mem.set_u8(base.wrapping_add(0xad), 0);
    e.mem.set_u8(base.wrapping_add(0xac), 0);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, crate::word_as(base))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(base), 0xb8)
        );
    }
    this
}

// Typed from 00bc2a30
pub fn clone_node(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb8)
    );
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00bc_2980, construct(e, Ptr::new(block)))
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_dc80,
        crate::nimain::node::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    clone
}

// Typed from 00bc2ae0
pub fn cull(e: &mut Engine, this: Ptr, culler: u32) {
    let state = e.mem.u32(culler.wrapping_add(0xc4));
    if state != 0 {
        e.mem.set_u8(state + 0x84, 0);
        e.mem.set_u32(state + 0x34, 2);
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a5_dbe0,
        crate::culling::visible::node_on_visible(e, crate::word_as(this), crate::word_as(culler))
    );
    if state != 0 {
        e.mem.set_u8(state + 0x84, 1);
        e.mem.set_u32(state + 0x34, 0);
    }
}
