//! Melee casts use two cached objects with separate radius settings.
use super::FAMILY;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine, Ptr};

const FIRST: u32 = 0x011c_c2f8;
const SECOND: u32 = 0x011c_c2fc;

// Typed from 00626da0
pub fn reset_layer(e: &mut Engine, _this: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_2870,
        super::collision_filter::bhk_collision_filter_set_multi_layer_collision(
            e,
            0x27,
            0x6016_777e,
            0
        )
    );
}

// Typed from 00626dd0
pub fn lookup(e: &mut Engine, kind: u32, create: u8) -> u32 {
    let (slot, setting) = match kind {
        0 => (FIRST, 0x011c_c30cu32),
        1 => (SECOND, 0x011c_c320u32),
        _ => return 0,
    };
    if e.mem.u32(slot) == 0 && create != 0 {
        let block = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3300,
            crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x3b0)
        );
        let caster = if block == 0 {
            0
        } else {
            let filter = typed_call!(
                crate::scripts::FAMILY,
                0x005d_be10,
                crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
            );
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, setting)
            );
            let radius = x87_quiet_bits(e.mem.u32(value));
            typed_call!(
                FAMILY,
                0x0062_68b0,
                construct(e, Ptr::new(block), f32::from_bits(radius), filter)
            )
            .addr()
        };
        e.mem.set_u32(slot, caster);
    }
    e.mem.u32(slot)
}

// Typed from 00626f10
pub fn clear(e: &mut Engine) {
    for slot in [SECOND, FIRST] {
        let caster = e.mem.u32(slot);
        if caster != 0 {
            typed_call!(FAMILY, 0x0062_6fa0, delete(e, Ptr::new(caster), 1));
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00626fa0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_6930, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0087_e9b0,
            crate::ai::actor_core::free_block(e, this)
        );
    }
    this
}

const PHANTOM: u32 = 0x3a0;

// Typed from 006268b0
pub fn construct(e: &mut Engine, this: Ptr, radius: f32, filter: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0062_0ff0,
        super::camera_caster::all_cd_point_collector_construct(e, this.addr())
    );
    let pointer = Ptr::new(this.addr().wrapping_add(PHANTOM));
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, pointer, Ptr::NULL)
    );
    typed_call!(
        FAMILY,
        0x0062_69a0,
        create_phantom(e, this, engine_core::x87::x87_quiet(radius), filter)
    );
    this
}

// Typed from 00626930
pub fn destroy(e: &mut Engine, this: Ptr) {
    let pointer = Ptr::new(this.addr().wrapping_add(PHANTOM));
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, pointer, Ptr::NULL)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, pointer)
    );
    typed_call!(
        FAMILY,
        0x0062_11b0,
        super::camera_caster::all_cd_point_collector_destructor(e, this.addr())
    );
}

// Typed from 006269a0
/// The translated path omits the original exception unwinding frame.
pub fn create_phantom(e: &mut Engine, this: Ptr, radius: f32, filter: u32) {
    let sphere = super::camera_caster::allocate_sphere(e, radius);
    e.with_stack(0xa0, |e, frame| {
        let info = Ptr::new(frame.addr().wrapping_add(0x10));
        let record = Ptr::new(frame.addr().wrapping_add(0xc));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e090,
            crate::cell_refs::lifecycle::tesobjectrefr_query_2(e, info)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, record, 0)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(e, record, 0x27)
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(e, record, filter)
        );
        e.mem.set_u32(this.addr().wrapping_add(0x3a8), filter);
        super::camera_caster::make_phantom(
            e,
            record.addr(),
            sphere,
            info.addr(),
            this.addr().wrapping_add(PHANTOM),
        );
        e.mem.set_u8(this.addr().wrapping_add(0x3a4), 1);
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_ea90,
            crate::refr_3d::collision::fn_0056ea90(e, info)
        );
    });
}
