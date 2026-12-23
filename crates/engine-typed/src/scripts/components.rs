//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_delete_if_flagged(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 005bd5c0
pub fn tesscriptfunctions_get_stride(e: &mut Engine, this: u32, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    e.mem.u32(this.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 005e01b0
pub fn tesscriptfunctions_test_setting_step(e: &mut Engine, this: Ptr, arg: u32) -> bool {
    const SLOT: u32 = 0x20;
    const SLOT_2: u32 = 0x1c;
    let mut result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005e_0830, crate::forms::run_005e::set_name_then_slot(e, crate::word_as(this), crate::word_as(arg), 1u8); words this, arg, 1u32)).bool();
    if result {
        result = e.vcall(this.addr(), SLOT, &args![]).bool();
        e.vcall(this.addr(), SLOT_2, &args![]);
    }
    result
}

// Typed from 005e0620
pub fn tesscriptfunctions_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_02e0,
        crate::scripts::lifecycle::tesscriptfunctions_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0650
pub fn tesscriptfunctions_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d810,
        crate::dispatch::forward::tesscriptfunctions_forward_array_c4_destruct(
            e,
            crate::word_as(this)
        )
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0680
pub fn tesscriptfunctions_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0340,
        crate::scripts::operations::ni_t_array_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e06b0
pub fn tesscriptfunctions_destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7b0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_94_destruct(
            e,
            crate::word_as(this)
        )
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e06e0
pub fn tesscriptfunctions_destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03a0,
        crate::scripts::operations::ni_t_array_destruct_2(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0710
pub fn tesscriptfunctions_destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7d0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_a4_destruct(
            e,
            crate::word_as(this)
        )
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0740
pub fn tesscriptfunctions_destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0460,
        crate::scripts::operations::ni_t_array_destruct_3(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0770
pub fn tesscriptfunctions_destruct_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_d7f0,
        crate::dispatch::forward::tesscriptfunctions_forward_array_b4_destruct(
            e,
            crate::word_as(this)
        )
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e07a0
pub fn bs_simple_array_tes_object_refr_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04f0,
        crate::scripts::operations::bs_simple_array_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e07d0
pub fn bs_simple_array_nav_mesh_info_const_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0540,
        crate::scripts::operations::bs_simple_array_destruct_2(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e0800
pub fn bs_simple_array_tesnpc_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0590,
        crate::scripts::operations::bs_simple_array_destruct_3(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags)
}

// Typed from 005e08e0
pub fn tesscriptfunctions_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const VTABLE: u32 = 0x0103_d3e8;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    {
        e.mem.set_u32(this.addr(), VTABLE);
        e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
        e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
        e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
        e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
        if e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()) > 0 {
            let max = u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()));
            let block = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x005e_0ba0,
                crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(max))
            )
            .addr();
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), block);
        } else {
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
        }
    };
    this
}

// Typed from 005e0950
pub fn tesscriptfunctions_construct_2(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d3f8;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    {
        e.mem.set_u32(this.addr(), VTABLE);
        e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
        e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
        e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
        e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
        if e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()) > 0 {
            let max = u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()));
            let block = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0096_afc0,
                crate::forms::methods::allocate_words(e, crate::word_as(max))
            )
            .addr();
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), block);
        } else {
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
        }
    };
    this
}

// Typed from 005e09c0
pub fn tesscriptfunctions_construct_3(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const VTABLE: u32 = 0x0103_d408;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    {
        e.mem.set_u32(this.addr(), VTABLE);
        e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
        e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
        e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
        e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
        if e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()) > 0 {
            let max = u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()));
            let block = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0096_afc0,
                crate::forms::methods::allocate_words(e, crate::word_as(max))
            )
            .addr();
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), block);
        } else {
            e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
        }
    };
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_d5c0, tesscriptfunctions_get_stride(u32, u32) -> u32),
        entry!(0x005e_01b0, tesscriptfunctions_test_setting_step(Ptr, u32) -> bool),
        entry!(0x005e_0620, tesscriptfunctions_destruct(Ptr, u32) -> Ptr),
        entry!(0x005e_0650, tesscriptfunctions_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x005e_0680, tesscriptfunctions_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x005e_06b0, tesscriptfunctions_destruct_4(Ptr, u32) -> Ptr),
        entry!(0x005e_06e0, tesscriptfunctions_destruct_5(Ptr, u32) -> Ptr),
        entry!(0x005e_0710, tesscriptfunctions_destruct_6(Ptr, u32) -> Ptr),
        entry!(0x005e_0740, tesscriptfunctions_destruct_7(Ptr, u32) -> Ptr),
        entry!(0x005e_0770, tesscriptfunctions_destruct_8(Ptr, u32) -> Ptr),
        entry!(0x005e_07a0, bs_simple_array_tes_object_refr_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_07d0, bs_simple_array_nav_mesh_info_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_0800, bs_simple_array_tesnpc_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_08e0, tesscriptfunctions_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_0950, tesscriptfunctions_construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_09c0, tesscriptfunctions_construct_3(Ptr, u16, u16) -> Ptr),
    ]
}
