//! Contact damage settings and the mass of a scene subtree.
use crate::native::to_float;
use crate::{dispatch, game_update};
use engine_core::prelude::*;
use engine_core::x87::x87_step;

fn setting(e: &mut Engine, address: u32) -> f32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, address)
    );
    e.mem.f32(value)
}

fn band(e: &mut Engine, scale: u32, threshold: u32) -> (f32, f32) {
    let scale = x87_quiet(setting(e, scale));
    let threshold = x87_quiet(setting(e, threshold));
    (scale, threshold)
}

// Typed from 0062be90
pub fn contact_damage(e: &mut Engine, mass: f32, speed: f32) -> f32 {
    let default_limit = x87_quiet(e.global::<f32>(0x0101_3974));
    // An unordered mass takes the last band. An unordered speed never exceeds its limit.
    let (scale, limit) = if setting(e, 0x011c_fb38) > mass {
        (0.0, default_limit)
    } else if setting(e, 0x011c_e714) > mass {
        band(e, 0x011c_f600, 0x011c_fd64)
    } else if setting(e, 0x011c_fa88) > mass {
        band(e, 0x011c_f92c, 0x011c_e154)
    } else {
        band(e, 0x011c_e978, 0x011c_e7a4)
    };
    let level = if speed > limit {
        let offset = setting(e, 0x011c_f2fc);
        let slope = setting(e, 0x011c_e984);
        (x87_step(f64::from(speed)) * f64::from(slope) + f64::from(offset)).single()
    } else {
        0.0
    };
    to_float(f64::from(scale) * f64::from(level))
}

// Typed from 0062c300
pub fn tree_mass(e: &mut Engine, node: Ptr) -> f32 {
    if node.is_null() {
        return 0.0;
    }
    let mut total = 0.0f32;
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0043_b610,
        dispatch::scene::collision_object(e, node.cast())
    );
    if !collision.is_null() {
        let body = typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, collision)
        );
        if body != 0 {
            let mass = typed_call!(
                crate::forms::FAMILY,
                0x004b_5400,
                crate::forms::methods::globalfunc_query_body_of_object(e, Ptr::new(body))
            );
            total = to_float(f64::from(mass) + f64::from(total));
        }
    }
    let children = e.vcall(node.addr(), 12, &[]).u32();
    if children != 0 {
        let count = |e: &mut Engine| {
            u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, Ptr::new(children))
            ))
        };
        if count(e) != 0 {
            let mut index = 0;
            while index < count(e) {
                let child = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b4a0,
                    dispatch::scene::child(e, Ptr::new(children), index)
                );
                total = to_float(
                    f64::from(typed_call!(super::FAMILY,0x0062_c300,tree_mass(e,child);inline))
                        + f64::from(total),
                );
                index += 1;
            }
        }
    }
    total
}

// Typed from 0062b520
pub fn scale_impulse(e: &mut Engine, value: f32, body: Ptr, limited: bool) -> f32 {
    if body.is_null() {
        return x87_quiet(value);
    }
    let layer = e.with_stack(4, |e, record| {
        typed_call!(
            dispatch::FAMILY,
            0x0043_b4f0,
            dispatch::scene::loaded_3d(e, body, record)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, record)
        )
    });
    let address = match layer {
        8 | 0x1d => 0x011d_0574,
        10 => 0x011d_0d50,
        14 => 0x011d_1068,
        20 => 0x011d_0f30,
        _ => 0x011d_0d2c,
    };
    let mut factor = x87_quiet(setting(e, address));
    if limited {
        let amount = typed_call!(
            crate::forms::FAMILY,
            0x004b_5400,
            crate::forms::methods::globalfunc_query_body_of_object(e, body)
        );
        const LIMIT: u32 = 0x011d_1284;
        if amount < setting(e, LIMIT) {
            let fraction = (x87_step(f64::from(amount)) / f64::from(setting(e, LIMIT))).value();
            factor = (x87_step(fraction) * f64::from(factor)).single();
        }
    }
    factor = to_float(f64::from(factor) * f64::from(setting(e, 0x011d_070c)));
    to_float(f64::from(factor) * f64::from(value))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_b520,scale_impulse(f32,Ptr,bool)->f32),
        entry!(0x0062_be90, contact_damage(f32, f32) -> f32),
        entry!(0x0062_c300, tree_mass(Ptr) -> f32),
    ]
}
