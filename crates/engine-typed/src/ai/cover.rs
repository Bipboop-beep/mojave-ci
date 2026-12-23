use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::typed_call;

fn add_reservation(
    e: &mut Engine,
    location: Ptr,
    owner: u32,
    request: u32,
    exclusive: bool,
) -> bool {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, location)) {
        let pair = typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e, location, index
            )
        );
        if e.mem.u32(pair) == owner {
            return false;
        }
        index += 1;
    }
    let slots = Ptr::new(request + 0x70);
    if e.mem.u8(location.addr() + 0x15) == 0 {
        typed_call!(
            FAMILY,
            0x0098_2f10,
            super::lifecycle::initialize_field_14(e, location, slots)
        );
    }
    let mask = typed_call!(FAMILY, 0x0098_2b90, super::methods::get_offset_4(e, slots));
    let occupied = e.mem.u32(location.addr() + 0x10);
    if exclusive && occupied & mask != 0 {
        return false;
    }
    e.mem.set_u32(location.addr() + 0x10, occupied | mask);
    e.with_stack(8, |e, temp| {
        let pair = typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(e, temp, owner, request)
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b840,
            crate::pathing::path_arrays::append_8(e, location.cast(), pair)
        );
    });
    true
}

// Typed from 00982e70
pub fn reserve_slots(e: &mut Engine, location: Ptr, owner: u32, request: u32) {
    add_reservation(e, location, owner, request, false);
}

// Typed from 00982f40
pub fn try_reserve_slots(e: &mut Engine, location: Ptr, owner: u32, request: u32) -> bool {
    add_reservation(e, location, owner, request, true)
}

// Typed from 009827c0
#[allow(clippy::too_many_arguments)]
pub fn find_slots(
    e: &mut Engine,
    search: Ptr,
    node: u32,
    _owner: u32,
    width: f32,
    location: u32,
    a: u8,
    b: u8,
) -> bool {
    let base = search.addr();
    let occupied = if location == 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_2630,
            crate::ai::run_00982610::fn_00982630(e, crate::word_as(search), crate::word_as(node))
        );
        0
    } else {
        let target = Ptr::new(location);
        let count = typed_call!(FAMILY, 0x0098_2bc0, super::fields::read_u8_at_15(e, target));
        e.mem.set_u8(base + 1, count);
        let ready = typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3150,
            crate::main_unit::fields::bgsreconstructformsinallfilesmap_read_u8_at_14(e, target)
        );
        e.mem.set_u8(base, ready);
        typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, target)
        )
    };
    if e.mem.u8(base) == 0 || e.mem.u8(base + 1) == 0 {
        return false;
    }
    if e.mem.u8(base + 2) == 0 {
        let size = typed_call!(
            FAMILY,
            0x0098_2750,
            super::combat_behavior::query_double_1_5(e, search, engine_core::x87::x87_quiet(width))
        );
        e.mem.set_u8(base + 2, size);
    }
    let size = u32::from(e.mem.u8(base + 2));
    let count = u32::from(e.mem.u8(base + 1));
    let ratio = engine_core::x87::x87_div(f64::from(size), e.mem.f64(0x0101_6ff0));
    if u32::from(engine_core::x87::fistp_chop(ratio).to_le_bytes()[0]) > count {
        return false;
    }
    let fitted = typed_call!(
        FAMILY,
        0x0098_2b20,
        super::methods::object_get_2(e, size, count)
    );
    e.mem.set_u8(base + 2, fitted);
    if e.mem.u8(base + 3) != 0 {
        e.mem.set_u8(base + 4, a);
        if typed_call!(FAMILY, 0x0098_2b90, super::methods::get_offset_4(e, search)) & occupied == 0
            && e.mem.u8(base + 5) == b
        {
            return true;
        }
    }
    e.mem.set_u8(base + 4, a);
    e.mem.set_u8(base + 5, b);
    e.mem.set_u8(base + 3, 0);
    let mask = typed_call!(FAMILY, 0x0098_2b90, super::methods::get_offset_4(e, search));
    let available = |slot: &i32| mask.wrapping_shl(*slot as u32) & occupied == 0;
    let edge = typed_call!(
        FAMILY,
        0x0098_2be0,
        super::methods::test_offset(e, Ptr::new(node))
    );
    let count = i32::from(e.mem.u8(base + 1));
    let width = i32::from(e.mem.u8(base + 2));
    let last = count - width;
    let chosen = if edge && e.mem.u8(base + 4) == 0 {
        Some(if e.mem.u8(base + 5) != 0 {
            0
        } else {
            last & 255
        })
        .filter(available)
    } else if count / width == 2 {
        if e.mem.u8(node + 0x4f) != 0 {
            (0..=last).rev().find(available)
        } else {
            (0..=last).find(available)
        }
    } else {
        // Complete the current pair even when one side has crossed the edge.
        let center = count / 2 - width / 2;
        let radius = center.min(last - center) + 1;
        (0..=radius)
            .flat_map(|d| [center - d, center + d])
            .filter(|s| (0..=last).contains(s))
            .find(available)
    };
    if let Some(slot) = chosen {
        e.mem.set_u8(base + 3, slot.to_le_bytes()[0]);
        true
    } else {
        typed_call!(
            FAMILY,
            0x0098_2b50,
            super::process_tasks::clear_offset(e, search)
        );
        false
    }
}

// Typed from 00983130
pub fn destroy_cover_map(e: &mut Engine, map: Ptr) {
    e.mem.set_u32(map.addr(), 0x0108_d0e4);
    e.with_stack(12, |e, key| {
        let value = key.byte_add(4);
        let cursor = key.byte_add(8);
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, map)
        );
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 {
            e.mem.set_u32(key.addr(), 0);
            e.mem.set_u32(value.addr(), 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(e, map, cursor, key, value)
            );
            let location = e.mem.u32(value.addr());
            if location != 0 {
                typed_call!(
                    FAMILY,
                    0x0098_3250,
                    super::destroy::combatcovermap_scalar_deleting_destructor(
                        e,
                        Ptr::new(location),
                        1u32
                    )
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    let pointer = map.addr() + 0x10;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        if typed_call!(
            FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, Ptr::new(held))
        ) != 0
        {
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            let owner = typed_call!(
                FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, Ptr::new(held))
            );
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            e.vcall(owner, 0xe8, &args![held]);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, Ptr::new(pointer))
    );
    typed_call!(
        FAMILY,
        0x0098_3820,
        super::operations::ni_t_map_base_destruct_3(e, map)
    );
}

// Typed from 00983520
pub fn release_slots(e: &mut Engine, map: Ptr, owner: u32, request: u32) {
    if e.mem.u32(request + 0x68) == 0 {
        return;
    }
    let lock = map.addr() + 0x14;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6060,
        crate::bs_core::bsreadwritelock::bs_read_write_lock_lock_for_write(e, crate::word_as(lock))
    );
    e.with_stack(4, |e, out| {
        let key = e.mem.u32(request + 0x68);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(e, map, key, out.cast())
        ) != 0
        {
            let location = Ptr::new(e.mem.u32(out.addr()));
            if typed_call!(
                FAMILY,
                0x0098_2ff0,
                super::process_tasks::combatcovermap_test_array_at_2(e, location, owner, request); inline
            ) {
                let location = e.mem.u32(out.addr());
                if location != 0 {
                    typed_call!(
                        FAMILY,
                        0x0098_3250,
                        super::destroy::combatcovermap_scalar_deleting_destructor(
                            e,
                            Ptr::new(location),
                            1u32
                        )
                    );
                }
                let key = e.mem.u32(request + 0x68);
                typed_call!(
                    FAMILY,
                    0x0040_5430,
                    super::combat_threat_map::remove_at(e, map, key)
                );
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0067_fdb0,
                crate::forms::schedule::set_day_of_week(e, request, 0u8); words
                request,
                0u32
            );
        }
    });
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62e0,
        crate::bs_core::lock_ops::fn_00aa62e0(e, crate::word_as(lock))
    );
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_27c0,find_slots(Ptr,u32,u32,f32,u32,u8,u8)->bool),
        entry!(0x0098_2e70, reserve_slots(Ptr, u32, u32)),
        entry!(0x0098_2f40,try_reserve_slots(Ptr,u32,u32)->bool),
        entry!(0x0098_3130, destroy_cover_map(Ptr)),
        entry!(0x0098_3520, release_slots(Ptr, u32, u32)),
    ]
}
