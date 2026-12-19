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

// Typed from 00626b30
pub fn cast(e: &mut Engine, this: Ptr, from: u32, direction: u32, length: f32) -> bool {
    use engine_core::args;
    use engine_core::typed::leaf;
    e.with_stack(0x60, |e, frame| {
        let base = frame.addr();
        let scaled = base.wrapping_add(0x4c);
        let end = base.wrapping_add(0x40);
        let start_record = base.wrapping_add(0x30);
        let end_record = base.wrapping_add(0x10);
        let distance = engine_core::x87::x87_quiet(length);
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, Ptr::new(direction), Ptr::new(scaled), distance)
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(e, Ptr::new(from), Ptr::new(end), offset)
        );
        typed_call!(FAMILY, 0x0062_6da0, reset_layer(e, this));
        let pointer = this.addr().wrapping_add(PHANTOM);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) == 0 {
            e.vcall(this.addr(), 8, &args![]);
            return false;
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start_record));
        typed_call!(
            FAMILY,
            0x0062_1290,
            super::camera_caster::linear_cast_input_init(e, end_record)
        );
        let tolerance = x87_quiet_bits(e.mem.u32(0x0101_3ea4));
        e.mem.set_u32(end_record.wrapping_add(0x14), tolerance);
        e.mem.set_u32(end_record.wrapping_add(0x10), tolerance);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, Ptr::new(start_record), Ptr::new(from))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, Ptr::new(end_record), Ptr::new(end))
        );
        e.vcall(this.addr(), 8, &args![]);
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        typed_call!(
            FAMILY,
            0x00c9_eba0,
            super::camera_caster::world_linear_cast(
                e,
                phantom,
                start_record,
                end_record,
                this.addr(),
                0
            )
        );
        let result = typed_call!(
            FAMILY,
            0x0062_1210,
            super::camera_caster::has_hits(e, this.addr(), base.wrapping_add(0xf))
        );
        let hit = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, Ptr::new(result))
        );
        if hit {
            typed_call!(
                FAMILY,
                0x00ca_bad0,
                super::entity_simulation::hkp_all_cd_point_collector_sort_hits(e, this)
            );
        }
        hit
    })
}

// Typed from 00626c50
pub fn update_filter(e: &mut Engine, this: Ptr, filter: u32) {
    use engine_core::typed::leaf;
    let pointer = this.addr().wrapping_add(PHANTOM);
    e.with_stack(4, |e, record| {
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, Ptr::new(phantom), record)
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(e, record, filter)
        );
        e.mem.set_u32(this.addr().wrapping_add(0x3a8), filter);
        let word = e.mem.u32(record.addr());
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        typed_call!(FAMILY, 0x0062_6cb0, apply_filter(e, Ptr::new(target), word));
    });
}

// Typed from 00626cb0
pub fn apply_filter(e: &mut Engine, this: Ptr, held: u32) {
    use engine_core::{args, typed::leaf};
    let proxy = typed_call!(
        crate::scene::FAMILY,
        0x004a_e700,
        crate::scene::containers::proxy_field(e, this)
    );
    if proxy != 0 {
        let value = e.with_stack(4, |e, word| {
            e.mem.set_u32(word.addr(), held);
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, word))
        });
        typed_call!(
            FAMILY,
            0x0062_6d00,
            write_proxy_filter(e, Ptr::new(proxy), value)
        );
    }
    e.vcall(this.addr(), 0xc4, &args![]);
}

// Typed from 00626d00
pub fn write_proxy_filter(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, this.addr().wrapping_add(0x14), value)
    );
}
