//! Pick result initialization and collision layer masks for ray collectors.
use super::FAMILY;
use crate::crt::low_word;
use engine_core::{typed_call, Engine, Ptr};

// Typed from 0062a290
pub fn reset_collector(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x0062_a2b0,
        reset_pick(e, Ptr::new(this.addr().wrapping_add(0x10)))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b50,
        crate::cell_refs::lifecycle::bgsdecalmanager_set_field_4(e, this)
    );
}

// Typed from 0062a2b0
pub fn reset_pick(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x50), 0);
    typed_call!(FAMILY, 0x0062_a2d0, reset_hit(e, this));
}

// Typed from 0062a2d0
pub fn reset_hit(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d60,
        crate::cell_refs::methods::initialize_m_hit_fraction(e, this)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d80,
        crate::cell_refs::methods::initialize_m_shape_key_index(e, this)
    );
}

// Typed from 0062a2f0
pub fn delete_collector(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::scripts::FAMILY,
        0x0059_cee0,
        crate::scripts::conditions::fn_0059cee0(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0062a3b0
pub fn configure_layer(e: &mut Engine, this: Ptr, layer: i32, source: Ptr) {
    let filter = this.addr().wrapping_add(0x70);
    e.mem.set_u32(this.addr().wrapping_add(0x74), 0);
    let word = e.mem.u32(source.addr());
    e.mem.set_u32(filter, word);
    let target = if layer < 0x23 { 0x27 } else { layer };
    let shift = typed_call!(
        FAMILY,
        0x0043_b4d0,
        super::filter::layer_of(e, Ptr::new(filter))
    );
    let mask = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7810,
        crate::crt::unplaced_b_g5::allshl(e, 1u64, crate::word_as(shift))
    ))
    .u64()
        | 0x0002_2757;
    typed_call!(
        FAMILY,
        0x0062_a430,
        store_layer_mask(e, target, low_word(mask), (mask >> 32) as u32)
    );
}

// Typed from 0062a430
pub fn store_layer_mask(e: &mut Engine, layer: i32, low: u32, high: u32) {
    if layer >= 0x23 {
        let slot = (layer as u32).wrapping_mul(8).wrapping_add(0x0126_7f20);
        e.mem.set_u32(slot, low);
        e.mem.set_u32(slot.wrapping_add(4), high);
    }
}

// Typed from 0062a460
pub fn construct_listener(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0062_a480, construct_base(e, this));
    e.mem.set_u32(this.addr(), 0x0104_e228);
    this
}

// Typed from 0062a480
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0061_f4d0,
        crate::havok::unplaced_a_006::bhk_entity_listener_construct(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), 0x0104_e254);
    this
}

// Typed from 0062a4b0
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_45d0,
        crate::cell_refs::operations::tesobjectcell_invoke_2(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0062a220
pub fn construct_collector(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b30,
        crate::cell_refs::operations::bgsdecalmanager_construct_2(e, this)
    );
    e.mem.set_u32(this.addr(), 0x0103_4ec4);
    let output = Ptr::new(this.addr().wrapping_add(0x10));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d00,
        crate::cell_refs::operations::hkp_world_ray_cast_output_construct(e, output)
    );
    typed_call!(FAMILY, 0x0062_a290, reset_collector(e, this));
    this
}

// Typed from 0062a190
pub fn construct_query(e: &mut Engine, this: Ptr, layer: u32, source: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_a220, construct_collector(e, this));
    e.mem.set_u32(this.addr(), 0x0104_e1dc);
    let filter = Ptr::new(this.addr().wrapping_add(0x70));
    typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, filter, 0)
    );
    if source != 0 {
        e.with_stack(4, |e, word| {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(e, Ptr::new(source), word.addr())
            );
            typed_call!(
                FAMILY,
                0x0062_a3b0,
                configure_layer(e, this, layer as i32, word)
            );
        });
    }
    this
}
