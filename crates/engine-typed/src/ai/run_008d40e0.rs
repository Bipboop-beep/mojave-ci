//! `fallout/ai/run_008d40e0` (the Xbox PDB's source unit): the child test of an actor (its base
//! form's flag, the names of its first three parts, or its height against its scale), the flag it
//! reads, the fill of a process's missing 3D nodes, and two constructors/forwarders of objects
//! whose bodies live elsewhere. Runs on main and on the AI threads; the one float step is the
//! height/scale quotient, kept as the translation keeps it (an x87 divide stored as a float, then
//! read back as a double).

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_m32, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `"child"`.
const CHILD_TEXT: u32 = 0x0108_6f50;
/// `110.0` (`double`).
const CHILD_HEIGHT_LIMIT: u32 = 0x0106_ebc8;

// Typed from 008d41f0
/// Whether flag 4 of the word at +0x70 is set.
pub fn flag_4_at_70(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x70)) & 4 != 0
}

// Typed from 008d40e0
/// Whether the actor counts as a child. With a base form (vtable +0x37C): its flag 4 at +0x70
/// ([`flag_4_at_70`]), or else whether any of its first three parts (`00613a20`) has a name (part
/// vtable +0x14) containing "child" (`BSstristr`). When that is false and `skip_height` is 0, an
/// actor for which vtable +0x1D0 answers non-zero is a child when its height divided by its
/// scale, stored as a float, is below 110.0.
pub fn is_child(e: &mut Engine, this: Ptr, skip_height: u8) -> bool {
    let t = this.addr();
    let mut child = false;
    let base = e.vcall(t, 0x37c, &[]).u32();
    if base != 0 {
        child = typed_call!(FAMILY, 0x008d_41f0, flag_4_at_70(e, Ptr::new(base)));
        if !child {
            let mut found = false;
            let mut index = 0i32;
            while !found && index < 3 {
                let word = engine_core::abi::RetVal::into_ret(typed_call!(
                    super::FAMILY,
                    0x0087_f4c0,
                    super::actor_core_values::base_sex(e, crate::word_as(this))
                ))
                .u32();
                let part = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0061_3a20,
                    crate::forms::component_queries::tesrace_get_ptr_2(
                        e,
                        crate::word_as(base),
                        crate::word_as(word),
                        crate::word_as(index)
                    )
                )
                .addr();
                if part != 0 {
                    let name = e.vcall(part, 0x14, &[]).u32();
                    found = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_75a0,
                        crate::forms::component_queries::bs_stristr(
                            e,
                            crate::word_as(name),
                            crate::word_as(CHILD_TEXT)
                        )
                    ) != 0;
                }
                index += 1;
            }
            child = found;
        }
    }
    if skip_height == 0 && !child && e.vcall(t, 0x1d0, &[]).u32() != 0 {
        let height = engine_core::abi::RetVal::into_ret(typed_call!(
            super::FAMILY,
            0x0088_53a0,
            super::actor_update::height(e, crate::word_as(this))
        ))
        .st0;
        // FSTP double: the height is kept as a double (ST0 already is one here).
        let scale = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
        ))
        .st0;
        let ratio = x87_m32(x87_store32(x87_div(height, scale)));
        let limit: f64 = e.global(CHILD_HEIGHT_LIMIT);
        if ratio < limit {
            child = true;
        }
    }
    child
}

// Typed from 008d4210
pub fn fill_missing_nodes(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    typed_call!(
        super::FAMILY,
        0x008c_1270,
        super::actor_p7::refresh_process_values(e, crate::word_as(this))
    );
    e.vcall(at, 0x440, &[]);
    e.vcall(at, 0x43c, &[]);
    let node = e.vcall(at, 0x1d0, &[]).u32();
    if node == 0 || e.mem.u32(at + 0x68) == 0 {
        return;
    }
    for (test, set, name, look_up) in [
        (0x790, 0x794, 0x008d_3f70, true),
        (0x798, 0x79c, 0x008d_3f80, true),
        (0x7a0, 0x7a4, 0x008d_3f90, false),
    ] {
        let process = e.mem.u32(at + 0x68);
        if e.vcall(process, test, &[]).u32() != 0 {
            continue;
        }
        let text = match name {
            0x008d_3f70 => typed_call!(
                super::FAMILY,
                0x008d_3f70,
                super::character::animation_word_a(e)
            ),
            0x008d_3f80 => typed_call!(
                super::FAMILY,
                0x008d_3f80,
                super::character::animation_word_b(e)
            ),
            _ => typed_call!(
                super::FAMILY,
                0x008d_3f90,
                super::character::animation_word_c(e)
            ),
        };
        let mut found = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_de00,
            crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                e,
                crate::word_as(node),
                crate::word_as(text)
            )
        )
        .addr();
        if look_up {
            found = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(e, 0x011d_5bf8u32, crate::word_as(found))
            );
        }
        let process = e.mem.u32(at + 0x68);
        e.vcall(process, set, &args![found]);
    }
}

// Typed from 008d4360
/// Constructor that runs `008d5020` on the object and answers it.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x008d_5020,
        super::methods::construct(e, crate::word_as(this))
    );
    this
}

// Typed from 008d4380
/// A forwarder: it hands `this` to `008d50a0`, which frees the block held at +0 when it is non-null
/// and zeroes +0.
pub fn forward(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x008d_50a0,
        super::methods::update_free(e, crate::word_as(this))
    );
}
