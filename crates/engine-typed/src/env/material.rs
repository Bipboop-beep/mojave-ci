//! Collision material selection and shape material weights.
use crate::{cell_refs, dispatch, forms, game_update, havok, scene};
use engine_core::prelude::*;
use engine_core::typed::leaf;

// Typed from 0062b150
pub fn contact_material(e: &mut Engine, object: Ptr, other: Ptr) -> u32 {
    let inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
    let reference = typed_call!(
        cell_refs::FAMILY,
        0x004a_3a40,
        cell_refs::methods::bgsdecalmanager_get(e, inner)
    );
    if reference != 0 {
        let index = typed_call!(
            havok::FAMILY,
            0x0062_05a0,
            havok::zone_target::material_index(e, Ptr::new(reference))
        );
        return typed_call!(
            forms::FAMILY,
            0x004a_8f20,
            forms::methods::object_get_2(e, index as i32, 0x23)
        ) as u32;
    }
    let root = typed_call!(
        havok::FAMILY,
        0x0062_4020,
        havok::collision_listener::collidable_root(e, object.addr())
    );
    let word = typed_call!(
        dispatch::FAMILY,
        0x0043_b540,
        dispatch::scene::handle_3d(e, Ptr::new(root))
    );
    e.with_stack(4, |e, record| {
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, record, word)
        );
        if typed_call!(
            havok::FAMILY,
            0x0043_b4d0,
            havok::filter::layer_of(e, record)
        ) == 0x11
        {
            let owner = e.mem.u32(0x011d_ea10);
            typed_call!(
                cell_refs::FAMILY,
                0x0045_7880,
                cell_refs::tes::fn_00457880(e, Ptr::new(owner), other)
            )
        } else {
            typed_call!(
                havok::FAMILY,
                0x00c8_0020,
                havok::operations::bhkutilfunctions_query(e, object)
            )
        }
    })
}

fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let ptr = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(ptr)
}

// Typed from 0062b1e0
pub fn material_weight(e: &mut Engine, index: u32) -> f64 {
    const SETTINGS: [u32; 10] = [
        0x011d_06d0,
        0x011d_0e40,
        0x011d_0c54,
        0x011d_0bf4,
        0x011d_0910,
        0x011d_0670,
        0x011d_10e0,
        0x011d_0298,
        0x011d_141c,
        0x011d_1224,
    ];
    let setting = match index {
        0..=9 => SETTINGS[index as usize],
        0x18 => 0x011c_ffac,
        0x19 => 0x011d_088c,
        _ => return 0.0,
    };
    x87_load32(setting_bits(e, setting))
}

fn mean_weight(e: &mut Engine, shape: Ptr) -> u32 {
    let mut sum = 0u32;
    let mut count = 0i32;
    let mut key = typed_call!(super::FAMILY,0x0062_b480,super::shape::first_key(e,shape);inline);
    while key != u32::MAX {
        let material = e.vcall(shape.addr(), 0xe0, &args![key]).u32();
        let weight = typed_call!(super::FAMILY,0x0062_b1e0,material_weight(e,material);inline);
        sum = x87_store32(x87_add(weight, x87_m32(sum)));
        count = count.wrapping_add(1);
        key = typed_call!(super::FAMILY,0x0062_b4b0,super::shape::next_key(e,shape,key);inline);
    }
    // Empty containers retain the original zero-divided-by-zero result.
    x87_store32(x87_div(x87_m32(sum), f64::from(count)))
}

// Typed from 0062b310
pub fn scaled_weight(e: &mut Engine, object: Ptr) -> f64 {
    let body = typed_call!(
        scene::FAMILY,
        0x004a_e6a0,
        scene::containers::proxy_list_count(e, object)
    );
    let shape = e.vcall(body, 0xcc, &[]).u32();
    let mean = if shape == 0 {
        let index = typed_call!(
            havok::FAMILY,
            0x0062_05a0,
            havok::zone_target::material_index(e, Ptr::new(body))
        );
        x87_store32(typed_call!(super::FAMILY,0x0062_b1e0,material_weight(e,index);inline))
    } else {
        mean_weight(e, Ptr::new(shape))
    };
    let factor = e.with_stack(4, |e, record| {
        typed_call!(
            dispatch::FAMILY,
            0x0043_b4f0,
            dispatch::scene::loaded_3d(e, object, record)
        );
        if !typed_call!(
            havok::FAMILY,
            0x0062_4070,
            havok::filter::biped_layer(e, record)
        ) {
            return 1f32.to_bits();
        }
        let setting = if x87_load32(mean) > e.global::<f64>(0x0101_2060) {
            let kind = typed_call!(
                havok::FAMILY,
                0x0062_40b0,
                havok::collision_listener::filter_kind(e, record)
            );
            match kind {
                1..=5 | 8 | 11 | 14 => 0x011d_0e64,
                6 | 7 | 9 | 10 | 12 | 13 | 15 | 16 | 22 => 0x011d_00cc,
                17..=21 => return 0,
                _ => return 1f32.to_bits(),
            }
        } else {
            0x011d_0e64
        };
        x87_quiet_bits(setting_bits(e, setting))
    });
    x87_load32(x87_store32(x87_mul(x87_load32(mean), x87_m32(factor))))
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_b150,contact_material(Ptr,Ptr)->u32),
        entry!(0x0062_b1e0,material_weight(u32)->f64),
        entry!(0x0062_b310,scaled_weight(Ptr)->f64),
    ]
}
