//! Activation animation, inventory transfer and combat debug output.
use super::{methods, operations, FAMILY};
use crate::{ai_queries, animation, cell_refs, crt};
use engine_core::x87::{x87_load32, x87_store32};
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

fn target(e: &Engine, p: Ptr) -> u32 {
    e.mem.u32(p.byte_add(0x10).addr())
}

// Typed from 009cab30
pub fn show_activation(e: &mut Engine, p: Ptr, printer: Ptr, x: u32, y: u32) {
    let label = match e.mem.u8(p.byte_add(0x18).addr()) {
        255 => Some(0x0109_0978u32),
        1 => Some(0x0109_0968),
        2 => Some(0x0109_0958),
        3 => Some(0x0109_0940),
        _ => None,
    };
    if let Some(text) = label {
        e.vcall(printer.addr(), 0x14, &args![x, y, text]);
    }
    let object = target(e, p);
    if object == 0 {
        return;
    }
    let at = e.vcall(object, 0x1f4, &[]).u32();
    let [a, b, c] = [0, 4, 8].map(|off| e.mem.u32(at.wrapping_add(off)));
    let object = target(e, p);
    let name = if e.call(0x0047_4cb0, &args![object]).u32() != 0 {
        let current = target(e, p);
        e.vcall(current, 0x130, &[]).u32()
    } else {
        let current = target(e, p);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(current))
        )
    };
    let current = target(e, p);
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
    e.vcall(
        printer.addr(),
        0x14,
        &args![
            x,
            y,
            0x0109_090cu32,
            name,
            id,
            x87_load32(a),
            x87_load32(b),
            x87_load32(c)
        ],
    );
}

fn reached_grab(e: &mut Engine, anim: Ptr) -> bool {
    let seq = typed_call!(
        FAMILY,
        0x008d_a3d0,
        methods::ni_pointer_query_offset(e, anim)
    );
    if seq == 0 {
        return false;
    }
    let name = e.vcall(seq.wrapping_add(0x18), 0x14, &[]).u32();
    if name == 0 {
        return false;
    }
    let separator = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(0x5fu32))
    )
    .addr();
    let grab = if separator == 0 {
        0
    } else {
        let suffix = Ptr::new(separator.wrapping_add(1));
        x87_store32(typed_call!(
            crt::FAMILY,
            0x00ec_a573,
            crt::str2::atof(e, suffix)
        ))
    };
    let controller = typed_call!(
        FAMILY,
        0x0092_1e30,
        methods::middlehighprocess_query_animation_call(e, anim.addr())
    );
    if controller == 0 {
        return true;
    }
    let time = typed_call!(
        cell_refs::FAMILY,
        0x0045_3700,
        cell_refs::tes::fn_00453700(e, anim)
    );
    let scaled = e
        .call(
            0x004e_ec60,
            &args![controller, x87_store32(f64::from(time))],
        )
        .f64();
    x87_load32(grab) < scaled
}

fn before_transfer(e: &mut Engine, state: Ptr, p: Ptr) {
    let object = target(e, p);
    typed_call!(
        FAMILY,
        0x0099_a780,
        operations::combat_state_pre_activate_reference(e, state, object)
    );
}

fn take_items(e: &mut Engine, p: Ptr, state: Ptr, actor: u32) {
    // The pre-activation callback can remove entries. Snapshot the five slots first.
    e.with_stack(20, |e, items| {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, items, 0i32, 20u32)
        );
        let mut count = 0;
        for i in 0..5u32 {
            let record = typed_call!(
                FAMILY,
                0x0097_cfc0,
                super::components::combatactions_get_stride_3(e, state, i)
            );
            if record != 0 && e.mem.u32(record) == target(e, p) {
                let item = e.mem.u32(record.wrapping_add(4));
                e.mem.set_u32(items.addr() + 4 * count, item);
                count += 1;
            }
        }
        before_transfer(e, state, p);
        for i in 0..count {
            let at = items.addr() + 4 * i;
            let item = e.mem.u32(at);
            let object = Ptr::new(target(e, p));
            let held = typed_call!(
                FAMILY,
                0x0057_5610,
                super::actor_core::item_count_in_container(e, object, item)
            ) as i32;
            if held != 0 {
                let item = e.mem.u32(at);
                let object = target(e, p);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3170,
                    crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                        e,
                        crate::word_as(object),
                        crate::word_as(actor),
                        crate::word_as(1u32),
                        crate::word_as(item),
                        crate::word_as(held.unsigned_abs())
                    )
                );
            }
        }
    });
}

fn idle_done(e: &mut Engine, anim: Ptr) -> bool {
    typed_call!(
        animation::FAMILY,
        0x0049_85f0,
        animation::special::special_idle_done_playing(e, anim.cast())
    )
}

// Typed from 009ca760
pub fn update_activation(e: &mut Engine, p: Ptr) {
    let state = p.byte_add(0x18).addr();
    if target(e, p) == 0 {
        typed_call!(
            FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                p,
                0x0109_08b8u32
            )
        );
        return;
    }
    let actor = typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    );
    let anim = Ptr::new(e.vcall(actor, 0x1e4, &[]).u32());
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 && !anim.is_null()
    {
        match e.mem.u8(state) {
            0 => {
                if !idle_done(e, anim)
                    || typed_call!(
                        animation::FAMILY,
                        0x0049_8d30,
                        animation::special::special_idle_working(e, anim.cast(), Ptr::NULL)
                    )
                {
                    return;
                }
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let object = target(e, p);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
                let object = target(e, p);
                if typed_call!(
                    FAMILY,
                    0x008f_f0b0,
                    super::combat_behavior::high_process_find_special_idleto_play(
                        e,
                        Ptr::new(process),
                        actor,
                        form,
                        object
                    )
                ) != 0
                {
                    e.mem.set_u8(state, 1);
                    return;
                }
                e.mem.set_u8(state, 255);
            }
            1 | 3
                if !idle_done(e, anim)
                    || typed_call!(
                        animation::FAMILY,
                        0x0049_8f80,
                        animation::special::special_idle_working_ov3(e, anim.cast())
                    ) =>
            {
                if e.mem.u8(state) == 1 && reached_grab(e, anim) {
                    e.mem.set_u8(state, 2);
                }
                if e.mem.u8(state) != 2 {
                    return;
                }
            }
            _ => {}
        }
    }
    if e.mem.u8(state) != 3 {
        let owner = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
        let combat = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, owner)
        );
        let object = target(e, p);
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
        if form == e.mem.u32(p.byte_add(0x14).addr()) {
            before_transfer(e, combat, p);
            let reference = target(e, p);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(reference),
                    crate::word_as(actor),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        } else {
            take_items(e, p, combat, actor);
        }
        if typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, actor)
        ) == 0
        {
            return;
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_93c0,
            crate::ai::combatstate::fn_009993c0(e, crate::word_as(combat))
        );
    }
    if e.mem.u8(state) == 2 {
        e.mem.set_u8(state, 3);
    } else {
        typed_call!(
            FAMILY,
            0x009c_aae0,
            super::fields::combatprocedureactivateobject_write_u32_at_8(e, p)
        );
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009c_a760, update_activation(Ptr)),
        entry!(0x009c_ab30, show_activation(Ptr, Ptr, u32, u32)),
    ]
}
