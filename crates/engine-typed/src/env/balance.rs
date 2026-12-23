//! Adjust a rigid body's center of mass as arrows lodge and are removed.
use crate::{
    ai, cell_refs, collision, crt, dispatch, distant_terrain, draw_f, game_update, havok, scripts,
};
use engine_core::{prelude::*, typed::leaf};

const RECORDS: u32 = 0x011c_c408;

#[derive(Clone, Copy)]
enum Change {
    Lodge,
    Remove,
}

fn body_for(e: &mut Engine, object: Ptr) -> Ptr {
    if object.is_null() {
        return Ptr::NULL;
    }
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0043_b610,
        dispatch::scene::collision_object(e, object.cast())
    );
    if collision.is_null() {
        return Ptr::NULL;
    }
    Ptr::new(typed_call!(
        distant_terrain::FAMILY,
        0x006f_a820,
        distant_terrain::runs::held_at_10(e, collision)
    ))
}

fn find_record(e: &mut Engine, slot: u32, field: u32, key: Ptr) {
    e.mem.set_u32(slot, 0);
    let empty = |e: &mut Engine, node: u32| {
        typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    };
    if empty(e, RECORDS) {
        return;
    }
    let mut node = RECORDS;
    while node != 0 && !empty(e, node) && e.mem.u32(slot) == 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(item);
        if record != 0 && e.mem.u32(record.wrapping_add(field)) == key.addr() {
            e.mem.set_u32(slot, record);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn local_offset(e: &mut Engine, top: u32, source: Ptr, body: Ptr, change: Change) -> Ptr {
    let world = Ptr::new(top - 0x70);
    let inverse = Ptr::new(top - 0xb0);
    let arrow = Ptr::new(top - 0xf0);
    let relative = Ptr::new(top - 0x130);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(world))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(inverse))
    );
    // The two translations use different call boundaries for construction.
    match change {
        Change::Lodge => {
            let rotation =
                typed_call!(super::FAMILY,0x0062_aad0,super::shape::default_rotation(e);inline);
            typed_call!(super::FAMILY,0x0062_aae0,super::shape::build_transform(e,arrow,Ptr::new(rotation),source);inline);
        }
        Change::Remove => {
            let rotation = typed_call!(
                super::FAMILY,
                0x0062_aad0,
                super::shape::default_rotation(e)
            );
            typed_call!(
                super::FAMILY,
                0x0062_aae0,
                super::shape::build_transform(e, arrow, Ptr::new(rotation), source)
            );
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(relative))
    );
    e.vcall(body.addr(), 0xf4, &args![world]);
    typed_call!(
        havok::FAMILY,
        0x00cb_21e0,
        havok::maths::set_inverse(e, inverse, world)
    );
    typed_call!(
        havok::FAMILY,
        0x00cb_2240,
        havok::maths::set_mul(e, relative, inverse, arrow)
    );
    let translation = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, relative)
    );
    let offset = Ptr::new(top - 0x140);
    typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, offset, translation)
    );
    offset
}

fn scale(e: &mut Engine, vector: Ptr, temp: Ptr, bits: u32) {
    typed_call!(
        scripts::FAMILY,
        0x005d_bf20,
        scripts::command_queries::axis_vector(e, temp, f32::from_bits(x87_quiet_bits(bits)))
    );
    typed_call!(
        havok::FAMILY,
        0x0062_7920,
        havok::area_bound::scale_by(e, vector, temp)
    );
}

fn weight(e: &mut Engine) -> u32 {
    let address = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011c_f8b0)
    );
    e.mem.u32(address)
}
fn updated_mass(e: &mut Engine, mass: u32, change: Change) -> f64 {
    let arrow = x87_m32(weight(e));
    match change {
        Change::Lodge => x87_add(x87_load32(mass), arrow),
        Change::Remove => x87_sub(x87_load32(mass), arrow),
    }
}
fn move_body(e: &mut Engine, top: u32, body: Ptr, center: Ptr, translation: Ptr) {
    let offset = Ptr::new(top - 0x1b0);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
    typed_call!(
        cell_refs::FAMILY,
        0x0045_8a10,
        cell_refs::tes_p2::fn_00458a10(e, offset, center, translation)
    );
    typed_call!(super::FAMILY,0x0062_aea0,super::vector::normalize(e,offset);inline);
    let factor = e.mem.u32(0x0101_6088);
    scale(e, offset, Ptr::new(top - 0x1c0), factor);
    let velocity = typed_call!(
        collision::FAMILY,
        0x0056_0d80,
        collision::body::linear_velocity(e, body)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0055_3f70,
        cell_refs::cell_state::add_vectors(e, offset, velocity)
    );
    typed_call!(
        havok::FAMILY,
        0x0056_1690,
        havok::keyframe::object_set_linear_velocity(e, body, offset)
    );
}

fn adjust(e: &mut Engine, top: u32, slot: u32, body: Ptr, source: Ptr, change: Change) {
    let record = e.mem.u32(slot);
    let mass = x87_quiet_bits(e.mem.u32(record.wrapping_add(8)));
    let translation = local_offset(e, top, source, body, change);
    let arrow_weight = weight(e);
    scale(e, translation, Ptr::new(top - 0x150), arrow_weight);
    let center = Ptr::new(top - 0x160);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center));
    e.vcall(body.addr(), 0xec, &args![center]);
    scale(e, center, Ptr::new(top - 0x170), mass);
    let combined = Ptr::new(top - 0x180);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, combined));
    match change {
        Change::Lodge => typed_call!(
            cell_refs::FAMILY,
            0x0045_8880,
            cell_refs::tes_p2::fn_00458880(e, combined, center, translation)
        ),
        Change::Remove => typed_call!(
            cell_refs::FAMILY,
            0x0045_8a10,
            cell_refs::tes_p2::fn_00458a10(e, combined, center, translation)
        ),
    }
    let inverse = x87_store32(x87_div(1.0, updated_mass(e, mass, change)));
    scale(e, combined, Ptr::new(top - 0x1a0), inverse);
    let held = |e: &mut Engine| {
        Ptr::new(typed_call!(
            dispatch::FAMILY,
            0x004a_e750,
            dispatch::scene::character_proxy(e, body)
        ))
    };
    let rigid = held(e);
    typed_call!(
        havok::FAMILY,
        0x00ca_85f0,
        havok::rigid_body::rigid_body_set_center_of_mass_local(e, rigid, combined)
    );
    match change {
        Change::Lodge => {
            let rigid = held(e);
            typed_call!(
                havok::FAMILY,
                0x00c9_c1d0,
                havok::bodies::activate(e, rigid)
            );
        }
        Change::Remove => move_body(e, top, body, center, translation),
    }
    // Callbacks can update the setting or replace the record.
    let total = updated_mass(e, mass, change);
    let record = e.mem.u32(slot);
    e.mem.set_u32(record.wrapping_add(8), x87_store32(total));
    let count = e.mem.u32(record.wrapping_add(12));
    let next = match change {
        Change::Lodge => count.wrapping_add(1),
        Change::Remove => count.wrapping_sub(1),
    };
    e.mem.set_u32(record.wrapping_add(12), next);
    if matches!(change, Change::Remove) && (next as i32) <= 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(record))
        );
        typed_call!(
            ai::FAMILY,
            0x0090_5330,
            ai::combat_behavior::remove_list_item_by_pointer(e, Ptr::new(RECORDS), Ptr::new(slot))
        );
    }
}

// Typed from 0062a7e0
pub fn lodge(e: &mut Engine, source: Ptr, object: Ptr) {
    let body = body_for(e, object);
    if body.is_null() {
        return;
    }
    e.with_stack(0x1a0, |e, frame| {
        let top = frame.addr() + 0x1a0;
        let slot = top - 0x18;
        find_record(e, slot, 0, body);
        if e.mem.u32(slot) == 0 {
            let record =
                typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 16)).addr();
            e.mem.set_u32(slot, record);
            e.mem.set_u32(record, body.addr());
            e.mem.set_u32(record.wrapping_add(4), object.addr());
            let mass =
                typed_call!(super::FAMILY,0x0062_ab20,super::shape::dynamic_mass(e,body);inline);
            e.mem.set_u32(record.wrapping_add(8), x87_store32(mass));
            e.mem.set_u32(record.wrapping_add(12), 0);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(RECORDS),
                    crate::word_as(slot)
                )
            );
        }
        adjust(e, top, slot, body, source, Change::Lodge);
    });
}

// Typed from 0062ab60
pub fn dislodge(e: &mut Engine, source: Ptr, object: Ptr) {
    e.with_stack(0x1d0, |e, frame| {
        let top = frame.addr() + 0x1d0;
        let slot = top - 8;
        find_record(e, slot, 4, object);
        if e.mem.u32(slot) == 0 {
            return;
        }
        let body = body_for(e, object);
        if !body.is_null() {
            adjust(e, top, slot, body, source, Change::Remove);
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_a7e0, lodge(Ptr, Ptr)),
        entry!(0x0062_ab60, dislodge(Ptr, Ptr)),
    ]
}
