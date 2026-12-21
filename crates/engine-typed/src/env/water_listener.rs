//! Native TESWaterListener contact, splash, update and buoyancy functions.
//! The shared water-level and vector helpers remain in [`super::water`].

use super::water::{
    apply_force, apply_force_at_point, cell_level, decay_factor, remove_water_target,
    rotate_buoyancy, scale_buoyancy, squared_length, vector_length, water_sign,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::x87::x87_step;

// ---------------------------------------------------------------------------
// Constants (from the original translation's layout! block and const list)
// ---------------------------------------------------------------------------

const ZERO: u32 = 0x0101_2060;
const SPLASH_SPEED_FLOOR: u32 = 0x0101_e788;
const RIPPLE_SIZE: u32 = 0x0101_3ea4;
const QUARTER: u32 = 0x0102_90b0;
const EIGHTY_FIVE_HUNDREDTHS: u32 = 0x0101_9de8;
const ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const ONE_TENTH: u32 = 0x0101_ffa0;
const MINUS_ONE: u32 = 0x0101_a6b0;
const DEPTH_LIMIT: u32 = 0x0119_af38;
const BUOYANCY_3C: u32 = 0x0119_af3c;
const RATIO_40: u32 = 0x0119_af40;
const BUOYANCY_44: u32 = 0x0119_af44;
const RATIO_48: u32 = 0x0119_af48;
const RATIO_4C: u32 = 0x0119_af4c;
const RATIO_E0: u32 = 0x011c_c5e0;
const BUOYANCY_E4: u32 = 0x011c_c5e4;

const TES_POINTER: u32 = 0x011d_ea10;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const BODY_MAP_GLOBAL: u32 = 0x011c_c584;
const FLAG_HOLDER: u32 = 0x011c_c5a8;

const CAST_SOURCE_TYPE: u32 = 0x0118_3108;
const CAST_TARGET_TYPE: u32 = 0x0118_9d70;

const ZONE_LISTENER: u32 = 0x14;
const QUEUED_REMOVALS: u32 = 0x34;
const COLLIDABLES: u32 = 0x50;
const TARGET_NODE: u32 = 0x10;

// Listener field offsets.
const L_FSPLASHTIMER: u32 = 0x1c;
const L_PZONES: u32 = 0x18;
const L_UICELLARRAYWIDTH: u32 = 0x28;
const L_IBASECELLNUMBERX: u32 = 0x2c;
const L_IBASECELLNUMBERY: u32 = 0x30;

// WaterZone field offsets.
const WZ_FWATERHEIGHT: u32 = 0x18;

// QueuedRemoval field offsets.
const QR_PTARGET: u32 = 0x00;
const QR_PRB: u32 = 0x04;
const QR_PWATERREF: u32 = 0x08;
const QR_PWZONE: u32 = 0x0c;
const QR_PCOLLIDABLE: u32 = 0x10;

// ---------------------------------------------------------------------------
// Shared helpers (typed versions of the original file's private helpers)
// ---------------------------------------------------------------------------

/// Reads a float as `FLD dword` does (a signalling NaN comes out quiet).
fn fld(e: &Engine, addr: u32) -> f32 {
    x87_quiet(e.mem.f32(addr))
}

/// The float of a setting, through `00403e20` (typed: `game_update::readers::setting_float`
/// returns the value's address; the `FLD` read quiets it).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, setting)
    );
    fld(e, value)
}

/// One component of a vector, through `00560d30` (typed: `dispatch::math::lane` returns the
/// component's address), as `FLD` reads it.
fn component(e: &mut Engine, vector: u32, index: u32) -> f32 {
    let at = typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, Ptr::new(vector), index)
    )
    .addr();
    fld(e, at)
}

/// `TESHavokUtilities::FindCollidableRef` of a word (typed: `env::shape::collidable_reference`).
fn find_ref(e: &mut Engine, collidable: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0062_b4e0,
        crate::env::shape::collidable_reference(e, Ptr::new(collidable))
    )
    .addr()
}

/// `FindCollidableRef` of the word at `address` (an event field).
fn find_ref_at(e: &mut Engine, address: u32) -> u32 {
    let collidable = e.mem.u32(address);
    find_ref(e, collidable)
}

/// The cast the contact callbacks make of the water reference, and whether
/// they stop because of it (flag byte clear and `00452440` true).
fn cast_water(e: &mut Engine, water: u32) -> (u32, bool) {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, water));
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, form, 0, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0)
    );
    let flag = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, FLAG_HOLDER)
    );
    let stop = e.mem.u8(flag) == 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0045_2440,
            crate::game_update::tes_cells::is_cell_water(e, cast)
        );
    (cast, stop)
}

/// The ripple both splash paths add: `AddRipple` on the water system, or
/// `QueueAddRipple` with the position's address.
fn add_ripple(e: &mut Engine, position: u32) {
    let size = x87_quiet(e.global::<f32>(RIPPLE_SIZE));
    if !typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        let tes = e.global::<u32>(TES_POINTER);
        let water_system = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, Ptr::new(tes))
        );
        // ADD_RIPPLE (0x004e8510) is not yet converted.
        e.call(0x004e_8510, &args![water_system, x, y, z, size.to_bits()]);
    } else {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b760,
            crate::task_queue::interface::task_queue_interface_queue_add_ripple(
                e,
                Ptr::new(queue),
                size,
                Ptr::new(position)
            )
        );
    }
}

/// The water-group change both contact paths make: through the task queue
/// when it is in use and present, else on the water system.
fn water_group_call(e: &mut Engine, queued: u32, direct: u32, water: u32, target: u32, value: u32) {
    if typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) && typed_call!(
        crate::ai::FAMILY,
        0x0045_37b0,
        crate::ai::actor_update::current_object(e)
    ) != 0
    {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        match queued {
            0x0087_b4a0 => typed_call!(
                crate::task_queue::FAMILY,
                0x0087_b4a0,
                crate::task_queue::interface::fn_0087b4a0(
                    e,
                    Ptr::new(queue),
                    water,
                    target,
                    f32::from_bits(value)
                )
            ),
            _ => typed_call!(
                crate::task_queue::FAMILY,
                0x0087_b4f0,
                crate::task_queue::interface::fn_0087b4f0(
                    e,
                    Ptr::new(queue),
                    water,
                    target,
                    f32::from_bits(value)
                )
            ),
        }
        return;
    }
    let tes = e.global::<u32>(TES_POINTER);
    let water_system = typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, Ptr::new(tes))
    );
    match direct {
        0x004e_5c80 => typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_5c80,
            crate::cell_refs::reference_queries::tes_water_system_add_tes_object_to_water_group(
                e,
                Ptr::new(water_system),
                water,
                target,
                f32::from_bits(value)
            )
        ),
        // REMOVE_FROM_WATER_GROUP (0x004e5df0) is not yet converted.
        _ => {
            e.call(direct, &args![water_system, water, target, value]);
        }
    }
}

// ---------------------------------------------------------------------------
// 0062e970 — splash of an object entering water
// ---------------------------------------------------------------------------

// Typed from 0062e970
/// Handles an object entering water, applying the timer, model and speed
/// gates before emitting the splash and ripple and restarting the timer.
pub fn splash_enter_water(e: &mut Engine, this: Ptr, object: u32, water_height: f32) {
    if object == 0 {
        return;
    }
    let timer = fld(e, this.addr() + L_FSPLASHTIMER);
    if f64::from(timer) > e.global::<f64>(ZERO) {
        return;
    }
    e.with_stack(0x30, |e, frame| {
        let base = frame.addr() + 0x30;
        let at = move |offset: u32| base - offset;
        let model = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, Ptr::new(object), Ptr::new(at(0x2c)))
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, Ptr::new(model))
        ) == 8
        {
            return;
        }
        let mass = typed_call!(
            crate::forms::FAMILY,
            0x004b_5400,
            crate::forms::methods::globalfunc_query_body_of_object(e, Ptr::new(object))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x28)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0d50,
            crate::cell_refs::reference_streams::tesobjectrefr_invoke_vector_to_ni(
                e,
                Ptr::new(object),
                Ptr::new(at(0x28))
            )
        );
        let velocity_z = fld(e, at(0x20));
        let speed = typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, velocity_z)
        );
        if f64::from(speed) < e.global::<f64>(SPLASH_SPEED_FLOOR) {
            return;
        }
        let factor = setting_float(e, 0x011d_00a8);
        let mut strength =
            (x87_step(f64::from(factor)) * f64::from(speed) + f64::from(mass)).single();
        if f64::from(fld(e, at(0x20))) > e.global::<f64>(ZERO) {
            let scale = setting_float(e, 0x011d_0ab4);
            strength = crate::native::to_float(f64::from(strength) * f64::from(scale));
        }
        let position = at(0x14);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        // 0x0056_0bc0 (position getter) is not yet converted.
        e.call(0x0056_0bc0, &args![object, position]);
        e.mem.set_f32(at(4), x87_quiet(water_height));
        let tes = e.global::<u32>(TES_POINTER);
        let mut splash = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, Ptr::new(tes))
        ) != 0;
        if !splash {
            let tes = e.global::<u32>(TES_POINTER);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_72e0,
                crate::cell_refs::tes::fn_004572e0(
                    e,
                    Ptr::new(tes),
                    Ptr::new(position),
                    Ptr::new(at(4))
                )
            ) {
                splash = true;
            } else {
                let surface = fld(e, at(4));
                splash = !(f64::from(x87_quiet(water_height)) < f64::from(surface));
            }
        }
        if !splash {
            return;
        }
        e.mem.set_f32(position + 8, x87_quiet(water_height));
        if !typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        ) {
            let x = e.mem.f32(position);
            let y = e.mem.f32(position + 4);
            let z = e.mem.f32(position + 8);
            typed_call!(
                super::FAMILY,
                0x0062_eb50,
                play_splash_effects(e, strength, x, y, z)
            );
        } else {
            let queue = typed_call!(
                crate::ai::FAMILY,
                0x0045_37b0,
                crate::ai::actor_update::current_object(e)
            );
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_b700,
                crate::task_queue::interface::fn_0087b700(
                    e,
                    Ptr::new(queue),
                    strength,
                    Ptr::new(position)
                )
            );
        }
        add_ripple(e, position);
        let timer = setting_float(e, 0x011d_135c);
        e.mem.set_f32(this.addr() + L_FSPLASHTIMER, timer);
    });
}

// ---------------------------------------------------------------------------
// 0062eb50 — TESWaterListener::PlaySplashEffects (cdecl)
// ---------------------------------------------------------------------------

/// The three splash sounds: speed threshold setting, sound name
/// (`CWaterLarge`, `CWaterMedium`, `CWaterSmall`), the temporary handle's
/// frame offset and the volume setting.
const SPLASH_SOUNDS: [(u32, u32, u32, u32); 3] = [
    (0x011d_0c78, 0x0104_e4a0, 0x4c, 0x011d_1458),
    (0x011d_07f0, 0x0104_e490, 0x58, 0x011d_012c),
    (0x011d_0310, 0x0104_e484, 0x64, 0x011d_091c),
];

// Typed from 0062eb50
/// `TESWaterListener::PlaySplashEffects` (Xbox PDB), cdecl `(strength,
/// position)`: takes the first of the large, medium and small splash sounds
/// whose threshold setting is below `strength` (`BSAudio::GetSoundHandleByName`
/// with flags 0x102) and its volume setting; plays it at the position; with a
/// positive volume and a player cell whose water type is not dangerous,
/// starts the splash effect (`00689210`, a rotation from `004a4240`); then
/// adds a ripple.
pub fn play_splash_effects(e: &mut Engine, strength: f32, x: f32, y: f32, z: f32) {
    e.with_stack(0x70, |e, frame| {
        let base = frame.addr() + 0x70;
        let at = move |offset: u32| base - offset;
        let handle = at(0x18);
        let mut volume = 1.0f32;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, handle)
        );
        for (index, &(threshold, name, temporary, volume_setting)) in
            SPLASH_SOUNDS.iter().enumerate()
        {
            if index > 0
                && typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8ce0,
                    crate::bs_audio::handle::is_valid(e, Ptr::new(handle))
                )
            {
                continue;
            }
            let limit = setting_float(e, threshold);
            if !(f64::from(limit) < f64::from(x87_quiet(strength))) {
                continue;
            }
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let sound = typed_call!(
                crate::audio::FAMILY,
                0x00ad_7550,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                    e,
                    Ptr::new(audio),
                    Ptr::new(at(temporary)),
                    Ptr::new(name),
                    0x102
                )
            )
            .addr();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(e, handle, sound)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, at(temporary))
            );
            volume = setting_float(e, volume_setting);
        }
        if typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, Ptr::new(handle))
        ) {
            e.call(
                0x00ad_8b60,
                &args![
                    handle,
                    x87_quiet_bits(x.to_bits()),
                    x87_quiet_bits(y.to_bits()),
                    x87_quiet_bits(z.to_bits())
                ],
            );
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, Ptr::new(handle), 0)
            );
            if f64::from(x87_quiet(volume)) > e.global::<f64>(ZERO) {
                splash_effect(e, at(0x40), volume, x, y, z);
            }
        }
        e.with_stack(12, |e, position| {
            e.mem.set_f32(position.addr(), x);
            e.mem.set_f32(position.addr() + 4, y);
            e.mem.set_f32(position.addr() + 8, z);
            add_ripple(e, position.addr());
        });
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, handle)
        );
    });
}

/// The particle part of `PlaySplashEffects`: the player's cell must have a
/// water type that is not dangerous.
fn splash_effect(e: &mut Engine, rotation: u32, volume: f32, x: f32, y: f32, z: f32) {
    let player = e.global::<u32>(PLAYER_POINTER);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    ) == 0
    {
        return;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_7770,
        crate::cell_refs::components::tes_object_cell_get_water_type(e, Ptr::new(cell))
    )
    .addr()
        == 0
    {
        return;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    );
    let water = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_7770,
        crate::cell_refs::components::tes_object_cell_get_water_type(e, Ptr::new(cell))
    )
    .addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0058_0060,
        crate::forms::records::teswaterform_get_dangerous(e, Ptr::new(water))
    ) {
        return;
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    let angle = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4240,
        crate::cell_refs::operations::query_elapsed_time_owner(e)
    );
    // 0x004a_0c90 (rotation setter) is not yet converted.
    e.call(0x004a_0c90, &args![rotation, angle.to_bits()]);
    let matrix: Vec<u32> = (0..9).map(|i| e.mem.u32(rotation + 4 * i)).collect();
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_12c0)
    );
    let player = e.global::<u32>(PLAYER_POINTER);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    );
    let mut words = vec![cell, 1.0f32.to_bits(), setting];
    words.extend_from_slice(&matrix);
    words.extend_from_slice(&[
        x.to_bits(),
        y.to_bits(),
        z.to_bits(),
        x87_quiet(volume).to_bits(),
        1,
        0,
    ]);
    typed_call!(
        crate::magic::FAMILY,
        0x0068_9210,
        crate::magic::temp_effects::bs_temp_effect_particle_create(
            e,
            words[0],
            f32::from_bits(words[1]),
            words[2],
            words[3],
            words[4],
            words[5],
            words[6],
            words[7],
            words[8],
            words[9],
            words[10],
            words[11],
            words[12],
            words[13],
            words[14],
            f32::from_bits(words[15]),
            words[16],
            words[17]
        )
    );
}

// ---------------------------------------------------------------------------
// 0062ee60 — TESWaterListener::Update (vtable slot 0x18)
// ---------------------------------------------------------------------------

// Typed from 0062ee60
/// `TESWaterListener::Update` (Xbox PDB, vtable slot 0x18): when enabled,
/// counts the splash timer down by `delta`, empties the body map at
/// `011cc584`, runs every listed entity's rigid body through the water test
/// (`0062ff10`) and buoyancy (`00630170`) with the cell water levels, then
/// every zone target's collidables with the zone's height, updating the
/// references' water state and water groups; finally `00631370`. In every
/// case, sets the water global when the player's head is below its cell's
/// water.
pub fn update_listener(e: &mut Engine, this: Ptr, delta: f32) {
    if typed_call!(super::FAMILY, 0x0062_f2f0, super::water::listener_enabled(e, this); inline) != 0
    {
        e.with_stack(0x80, |e, frame| {
            let base = frame.addr() + 0x80;
            let at = move |offset: u32| base - offset;
            update_bodies(e, this, delta, at(0x20), at(0x38), at(0x55));
        });
    }
    let actor = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    if actor == 0 {
        return;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    ) == 0
    {
        return;
    }
    let actor = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let point = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, actor)
    );
    let player = e.global::<u32>(PLAYER_POINTER);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, player)
    );
    let height = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_71e0,
        crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, Ptr::new(cell))
    );
    if f64::from(fld(e, point + 8)) < f64::from(height) {
        let player = e.global::<u32>(PLAYER_POINTER);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, player)
        );
        let water = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_7770,
            crate::cell_refs::components::tes_object_cell_get_water_type(e, Ptr::new(cell))
        )
        .addr();
        typed_call!(super::FAMILY, 0x0062_f310, super::water::set_water_form(e, water); inline);
    }
}

/// The enabled part of `Update`; `point` is its vector at [EBP-0x20],
/// `level` its float at [EBP-0x38], `found` its byte at [EBP-0x55].
fn update_bodies(e: &mut Engine, this: Ptr, delta: f32, point: u32, level: u32, found: u32) {
    let timer = f64::from(fld(e, this.addr() + L_FSPLASHTIMER)) - f64::from(x87_quiet(delta));
    e.mem
        .set_f32(this.addr() + L_FSPLASHTIMER, crate::native::to_float(timer));
    let range = setting_float(e, 0x011d_05d4);
    let range = crate::native::to_float(f64::from(range) * f64::from(range));
    let range = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e90,
        crate::dispatch::math::havok_scale(e, range)
    );
    let margin = setting_float(e, 0x011d_1248);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e90,
        crate::dispatch::math::havok_scale(e, margin)
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
    let player = e.global::<u32>(PLAYER_POINTER);
    let head = e.vcall(player, 0x1f4, &args![]).u32();
    // 0x004a_3e00 (vector copy from pointer) is not yet converted.
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(e, Ptr::new(point), Ptr::new(head))
    );
    let scratch = point - 0x10;
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, scratch));
    let mut node = this.addr() + 0xc;
    e.mem.set_f32(level, 0.0);
    typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, Ptr::new(BODY_MAP_GLOBAL))
    );
    loop {
        let flag = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, FLAG_HOLDER)
        );
        if e.mem.u8(flag) != 0 || node == 0 {
            break;
        }
        // 0x004a_4460 (list end test) is not yet converted.
        if typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, Ptr::new(node))
        ) {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entity = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        // 0x0062_0b80 (entity body getter) is not yet converted.
        let body = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, entity)
        );
        let mut status = 0;
        if typed_call!(
            super::FAMILY,
            0x0062_ff10,
            water_test(e, this, body, point, range, 0, level)
        ) {
            let height = fld(e, level);
            status = typed_call!(
                super::FAMILY,
                0x0063_0170,
                buoyancy_of(e, this, body, height, delta, false)
            );
        }
        if status != 0 {
            let collidable = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b560,
                crate::dispatch::scene::loaded_handle(e, Ptr::new(entity))
            );
            let reference = find_ref(e, collidable);
            if reference != 0 {
                let height = fld(e, level);
                let height = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_87d0,
                    crate::cell_refs::tes_p2::fn_004587d0(e, height)
                );
                e.mem.set_f32(level, height);
                if status == 1 {
                    // 0x0057_b200 (REFERENCE_IN_WATER) is not yet converted.
                    if !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b200,
                        crate::cell_refs::scene::loaded_reference_underwater(
                            e,
                            Ptr::new(reference)
                        )
                    ) {
                        water_group_call(
                            e,
                            0x0087_b4a0,
                            0x004e_5c80,
                            0,
                            reference,
                            fld(e, level).to_bits(),
                        );
                    }
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b240,
                        crate::cell_refs::scene_effects::clamped_reference_count(
                            e,
                            Ptr::new(reference),
                            1
                        )
                    );
                } else if status == 2 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b240,
                        crate::cell_refs::scene_effects::clamped_reference_count(
                            e,
                            Ptr::new(reference),
                            0
                        )
                    );
                    if !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b200,
                        crate::cell_refs::scene::loaded_reference_underwater(
                            e,
                            Ptr::new(reference)
                        )
                    ) {
                        water_group_call(
                            e,
                            0x0087_b4f0,
                            0x004e_5df0,
                            0,
                            reference,
                            fld(e, level).to_bits(),
                        );
                    }
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let mut zone = e.mem.u32(this.addr() + L_PZONES);
    while zone != 0 {
        let mut target = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, Ptr::new(zone))
        );
        while target != 0 {
            e.mem.set_u8(found, 0);
            let list = target + COLLIDABLES;
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) {
                // 0x006a_7ad0 (array element address) is not yet converted.
                let slot = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7ad0,
                    crate::pathing::search::element(e, Ptr::new(list), index)
                );
                let collidable = e.mem.u32(slot);
                let body = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_59f0,
                    crate::forms::operations::globalfunc_query_in_order(e, Ptr::new(collidable))
                );
                let mut status = 0;
                if !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_c850,
                    crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
                        e,
                        Ptr::new(BODY_MAP_GLOBAL),
                        body,
                        found
                    )
                ) && typed_call!(
                    super::FAMILY,
                    0x0062_ff10,
                    water_test(e, this, body, point, range, zone, level)
                ) {
                    let height = fld(e, level);
                    status = typed_call!(
                        super::FAMILY,
                        0x0063_0170,
                        buoyancy_of(e, this, body, height, delta, true)
                    );
                }
                if status == 1 {
                    let reference = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, target + TARGET_NODE)
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b240,
                        crate::cell_refs::scene_effects::clamped_reference_count(
                            e,
                            Ptr::new(reference),
                            1
                        )
                    );
                    let reference = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, target + TARGET_NODE)
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_b0d0,
                        crate::cell_refs::reference_streams::tesobjectrefr_update_p_loaded_data(
                            e,
                            Ptr::new(reference),
                            zone,
                            1
                        )
                    );
                }
                index += 1;
            }
            let next = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, target + TARGET_NODE)
            );
            target = if next == 0 { 0 } else { next - TARGET_NODE };
        }
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, zone + 4));
        zone = if next == 0 { 0 } else { next - 4 };
    }
    // 0x0063_1370 is not yet converted.
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0063_1370,
        crate::havok::unplaced_a_006::water_listener_prune_contacts(
            e,
            crate::word_as(this.addr()),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
}

// ---------------------------------------------------------------------------
// 0062f6b0 — contactPointAddedCallback (vtable slot 0x1c)
// ---------------------------------------------------------------------------

// Typed from 0062f6b0
/// Handles a new water contact, recording the player's water state or
/// adding the contacted reference to its water group.
pub fn contact_point_added(e: &mut Engine, this: Ptr, event: u32) -> bool {
    let target = find_ref_at(e, event + 0x48);
    if target == 0 {
        let player = e.global::<u32>(PLAYER_POINTER);
        let holder = typed_call!(
            crate::havok::FAMILY,
            0x0061_f6c0,
            crate::havok::acoustic_space::holder_getter(e, Ptr::new(player))
        );
        let own = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b560,
            crate::dispatch::scene::loaded_handle(e, Ptr::new(holder))
        );
        if e.mem.u32(event + 0x48) != own {
            return false;
        }
        let water = find_ref_at(e, event + 0x20);
        if water == 0 {
            return false;
        }
        let (cast, stop) = cast_water(e, water);
        if stop {
            return false;
        }
        let bound = e.vcall(water, 0x1f4, &args![]).u32();
        let height = fld(e, bound + 8);
        typed_call!(super::FAMILY, 0x0062_f8f0, super::water::set_contact_height(e, height); inline);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5c90,
            crate::cell_refs::fields::tesobjectrefr_write_global_u8_2(e, 1)
        );
        typed_call!(super::FAMILY, 0x0062_f8e0, super::water::set_contact_flag(e, true); inline);
        let form = e.vcall(cast, 0x140, &args![]).u32();
        typed_call!(super::FAMILY, 0x0062_f310, super::water::set_water_form(e, form); inline);
        return true;
    }
    let water = find_ref_at(e, event + 0x20);
    if water == 0 {
        return false;
    }
    let (cast, stop) = cast_water(e, water);
    if stop {
        return false;
    }
    if target == e.global::<u32>(PLAYER_POINTER) {
        let form = e.vcall(cast, 0x140, &args![]).u32();
        typed_call!(super::FAMILY, 0x0062_f310, super::water::set_water_form(e, form); inline);
    }
    let zone = typed_call!(
        crate::havok::FAMILY,
        0x0062_0340,
        crate::havok::zone_target::register_contact(
            e,
            Ptr::new(this.addr() + ZONE_LISTENER),
            Ptr::new(event),
            water,
            target,
            0,
            false
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b0d0,
        crate::cell_refs::reference_streams::tesobjectrefr_update_p_loaded_data(
            e,
            Ptr::new(target),
            zone,
            1
        )
    );
    water_group_call(e, 0x0087_b4a0, 0x004e_5c80, water, target, 0);
    // 0x0063_1370 is not yet converted.
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0063_1370,
        crate::havok::unplaced_a_006::water_listener_prune_contacts(
            e,
            crate::word_as(this.addr()),
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    true
}

// ---------------------------------------------------------------------------
// 0062f900 — contactPointRemovedCallback (vtable slot 0x20)
// ---------------------------------------------------------------------------

// Typed from 0062f900
/// Handles an ended water contact, clearing the player's water state or
/// queueing and removing the contacted reference from its water group.
pub fn contact_point_removed(e: &mut Engine, this: Ptr, event: u32) -> bool {
    let target = find_ref_at(e, event + 0x48);
    let water = find_ref_at(e, event + 0x20);
    if water == 0 {
        return false;
    }
    let (_, stop) = cast_water(e, water);
    if stop {
        return false;
    }
    let zones = e.mem.u32(this.addr() + L_PZONES);
    let zone = if zones == 0 {
        0
    } else {
        typed_call!(
            crate::havok::FAMILY,
            0x0062_0300,
            crate::havok::zone_target::find_target_entry(
                e,
                Ptr::new(zones),
                e.mem.u32(event + 0x20)
            )
        )
    };
    if zone != 0 {
        // Read into a local the function never uses again.
        e.mem.u32(zone + 0x1c);
    }
    if target == 0 {
        let player = e.global::<u32>(PLAYER_POINTER);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, player)
        ) != 0
        {
            let player = e.global::<u32>(PLAYER_POINTER);
            let holder = typed_call!(
                crate::havok::FAMILY,
                0x0061_f6c0,
                crate::havok::acoustic_space::holder_getter(e, Ptr::new(player))
            );
            let own = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b560,
                crate::dispatch::scene::loaded_handle(e, Ptr::new(holder))
            );
            if e.mem.u32(event + 0x48) != own {
                return false;
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5c90,
                crate::cell_refs::fields::tesobjectrefr_write_global_u8_2(e, 0)
            );
            let player = e.global::<u32>(PLAYER_POINTER);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, player)
            );
            let height = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_71e0,
                crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                    e,
                    Ptr::new(cell)
                )
            );
            typed_call!(super::FAMILY, 0x0062_f8f0, super::water::set_contact_height(e, height); inline);
            typed_call!(super::FAMILY, 0x0062_f8e0, super::water::set_contact_flag(e, false); inline);
            let player = e.global::<u32>(PLAYER_POINTER);
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, player)
            );
            let zone_data = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f180,
                crate::extra_data::more_setters::water_zone_lookup(e, extra)
            );
            if zone_data != 0 {
                let item =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, zone_data + 4));
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
                let water_form = e.vcall(form, 0x140, &args![]).u32();
                typed_call!(super::FAMILY, 0x0062_f310, super::water::set_water_form(e, water_form); inline);
            } else {
                let player = e.global::<u32>(PLAYER_POINTER);
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, player)
                );
                let water_form = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_7770,
                    crate::cell_refs::components::tes_object_cell_get_water_type(e, Ptr::new(cell))
                )
                .addr();
                typed_call!(super::FAMILY, 0x0062_f310, super::water::set_water_form(e, water_form); inline);
            }
            return true;
        }
        return false;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target)) {
        return false;
    }
    let mut key = 0;
    let model = e.vcall(target, 0x1d0, &args![]).u32();
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0068_38b0,
        crate::dispatch::scene::collision_word(e, Ptr::new(model))
    );
    if node != 0 {
        let entity = e.vcall(node, 0x38, &args![]).u32();
        if entity != 0 {
            let body = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, Ptr::new(entity))
            );
            if body != 0 {
                key = e.vcall(body, 0x40, &args![]).u32();
            }
        }
    }
    let collidable = e.mem.u32(event + 0x48);
    if key == 0 {
        e.with_stack(0x14, |e, record| {
            e.mem.set_u32(record.addr() + QR_PTARGET, target);
            e.mem.set_u32(record.addr() + QR_PRB, key);
            e.mem.set_u32(record.addr() + QR_PWATERREF, water);
            e.mem.set_u32(record.addr() + QR_PWZONE, zone);
            e.mem.set_u32(record.addr() + QR_PCOLLIDABLE, collidable);
            typed_call!(
                super::FAMILY,
                0x0062_fc70,
                carry_out_removal(e, this, record.addr())
            );
        });
        return true;
    }
    let list = this.addr() + QUEUED_REMOVALS;
    let mut position = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    let mut queued = false;
    while position != 0 {
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(e, Ptr::new(list), Ptr::new(position))
        );
        let item = e.mem.u32(slot);
        position = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(e, Ptr::new(list), Ptr::new(position))
        );
        if e.mem.u32(item + 4) == key {
            queued = true;
            break;
        }
    }
    if !queued {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x14)
        )
        .addr();
        let record = if memory == 0 {
            0
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, memory, 0, 0x14)
            );
            memory
        };
        e.mem.set_u32(record + QR_PTARGET, target);
        e.mem.set_u32(record + QR_PRB, key);
        e.mem.set_u32(record + QR_PWATERREF, water);
        e.mem.set_u32(record + QR_PWZONE, zone);
        let collidable = e.mem.u32(event + 0x48);
        e.mem.set_u32(record + QR_PCOLLIDABLE, collidable);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), record);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_00d0,
                crate::scene::containers::list_add_head(e, Ptr::new(list), local)
            );
        });
    }
    true
}

// ---------------------------------------------------------------------------
// 0062fc70 — carry out a QueuedRemoval
// ---------------------------------------------------------------------------

// Typed from 0062fc70
/// Carries out a `QueuedRemoval`: takes the collidable off its zone's target
/// (`0062e500`), splashes the body out of the water (`0062e970`, then
/// `00628f30(body, 0x80, 0)`), clears the reference's zone and water state,
/// and removes it from its water group unless another water zone of the
/// reference (`ExtraDataList::QWaterZoneMap`) has the same group.
pub fn carry_out_removal(e: &mut Engine, this: Ptr, removal: u32) {
    let zone = e.mem.u32(removal + QR_PWZONE);
    let group = if zone == 0 { 0 } else { e.mem.u32(zone + 0x1c) };
    if zone != 0 {
        let target = e.mem.u32(removal + QR_PTARGET);
        let collidable = e.mem.u32(removal + QR_PCOLLIDABLE);
        typed_call!(super::FAMILY, 0x0062_e500, remove_water_target(e, Ptr::new(zone), target, collidable); inline);
        typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, Ptr::new(zone))
        );
    }
    let body = e.mem.u32(removal + QR_PRB);
    if body != 0 {
        let water = e.mem.u32(removal + QR_PWATERREF);
        let bound = e.vcall(water, 0x1f4, &args![]).u32();
        let height = fld(e, bound + 8);
        typed_call!(
            super::FAMILY,
            0x0062_e970,
            splash_enter_water(e, this, body, height)
        );
        // 0x0062_8f30 (OBJECT_SET_LAYER) is not yet converted.
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_8f30,
            crate::havok::unplaced_a_006::set_or_clear_flags_10(
                e,
                crate::word_as(body),
                crate::word_as(0x80u32),
                crate::word_as(0u32)
            )
        );
    }
    let target = e.mem.u32(removal + QR_PTARGET);
    if zone != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b0d0,
            crate::cell_refs::reference_streams::tesobjectrefr_update_p_loaded_data(
                e,
                Ptr::new(target),
                zone,
                0
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b240,
        crate::cell_refs::scene_effects::clamped_reference_count(e, Ptr::new(target), 0)
    );
    let mut remove = true;
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, target)
    );
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f180,
        crate::extra_data::more_setters::water_zone_lookup(e, extra)
    ) == 0
    {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, target)
        );
        let map = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f1d0,
            crate::extra_data::more_setters::water_zone_map(e, extra)
        );
        if map != 0 {
            e.with_stack(12, |e, locals| {
                let position = locals.addr();
                let key = position + 4;
                let value = position + 8;
                let first = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, Ptr::new(map))
                );
                e.mem.set_u32(position, first);
                while e.mem.u32(position) != 0 {
                    e.mem.set_u32(value, 0);
                    e.mem.set_u32(key, 0);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_7f20,
                        crate::pathing::navmesh_info_map::map_step(
                            e,
                            Ptr::new(map),
                            Ptr::new(position),
                            Ptr::new(key),
                            Ptr::new(value)
                        )
                    );
                    if group != 0 && e.mem.u32(e.mem.u32(key) + 0x1c) == group {
                        remove = false;
                        break;
                    }
                }
            });
        }
    }
    if remove {
        let water = e.mem.u32(removal + QR_PWATERREF);
        water_group_call(e, 0x0087_b4f0, 0x004e_5df0, water, target, 0);
    }
}

// ---------------------------------------------------------------------------
// 0062ff10 — water test of a rigid body
// ---------------------------------------------------------------------------

// Typed from 0062ff10
/// Water test of a rigid body: out of range (the distance from `point`,
/// `004586d0`, above `range`) it deactivates the object when it has layer
/// 0x88 and is active (`00c9d600`) and returns false. In range, writes the
/// water level to `level` (the zone's height through `004a3e90`, or the cell
/// table at the body's cell, `00630120`) and returns whether the body's top
/// (`00458700` term 2) is not above level plus setting `011d1248`, else the
/// object's layer 0x88 test. False without a body or object.
pub fn water_test(
    e: &mut Engine,
    this: Ptr,
    body: u32,
    point: u32,
    range: f32,
    zone: u32,
    level: u32,
) -> bool {
    if body == 0 {
        return false;
    }
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, Ptr::new(body))
    );
    if object == 0 {
        return false;
    }
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr() + 0x80;
        let at = move |offset: u32| base - offset;
        // 0x004b_4ec0 (body position getter) is not yet converted.
        let source = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4ec0,
            crate::scene::unplaced_a_004::motion_position_from_part(e, crate::word_as(body))
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, Ptr::new(at(0x20)), Ptr::new(source))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x30)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                Ptr::new(at(0x30)),
                Ptr::new(at(0x20)),
                Ptr::new(point)
            )
        );
        let difference =
            typed_call!(super::FAMILY, 0x0063_0100, squared_length(e, at(0x30), at(0x40)); inline);
        let distance = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(difference))
        );
        if f64::from(x87_quiet(range)) < f64::from(distance) {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_31e0,
                crate::cell_refs::operations::tesobjectrefr_test(e, Ptr::new(object), 0x88)
            ) {
                let active = typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_bff0,
                    crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(
                        e,
                        Ptr::new(body),
                        Ptr::new(at(0x41))
                    )
                )
                .addr();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_09f0,
                    crate::cell_refs::fields::tesobjectrefr_read_i8(e, Ptr::new(active))
                ) {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_d600,
                        crate::havok::methods::bhkentity_invoke_entity_deactivate(
                            e,
                            Ptr::new(object)
                        )
                    );
                }
            }
            return false;
        }
        let height = if zone != 0 {
            let height = fld(e, zone + WZ_FWATERHEIGHT);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e90,
                crate::dispatch::math::havok_scale(e, height)
            )
        } else if e.mem.u32(this.addr() + L_UICELLARRAYWIDTH) > 1 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x50)));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(e, Ptr::new(at(0x50)), Ptr::new(at(0x20)))
            );
            let x = fld(e, at(0x50));
            let cell_x = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, x)
            ) >> 12;
            let y = fld(e, at(0x4c));
            let cell_y = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, y)
            ) >> 12;
            let cell_x = cell_x.wrapping_sub(e.mem.i32(this.addr() + L_IBASECELLNUMBERX));
            let cell_y = cell_y.wrapping_sub(e.mem.i32(this.addr() + L_IBASECELLNUMBERY));
            typed_call!(super::FAMILY, 0x0063_0120, cell_level(e, this, cell_x, cell_y); inline)
        } else {
            typed_call!(super::FAMILY, 0x0063_0120, cell_level(e, this, 0, 0); inline)
        };
        e.mem.set_f32(level, height);
        let margin = setting_float(e, 0x011d_1248);
        let margin = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e90,
            crate::dispatch::math::havok_scale(e, margin)
        );
        let limit = (x87_step(f64::from(fld(e, level))) + f64::from(margin)).value();
        let top = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8700,
            crate::cell_refs::tes_p2::fn_00458700(e, Ptr::new(at(0x20)), Ptr::new(at(0x70)), 2)
        )
        .addr();
        let top = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(top))
        );
        if !(f64::from(top) > limit) {
            true
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_31e0,
                crate::cell_refs::operations::tesobjectrefr_test(e, Ptr::new(object), 0x88)
            )
        }
    })
}

// ---------------------------------------------------------------------------
// 00630170 — buoyancy of a rigid body
// ---------------------------------------------------------------------------

// Typed from 00630170
/// Buoyancy of a rigid body at water `level` over `delta` seconds; `in_zone`
/// picks the layer (0x80 in a zone, else 8). When the level is below the
/// bottom of the object's bounds: if the object has the layer, splashes it
/// (`0062e970`) and returns 2; clears the layer. Else, for an active body
/// (`00c8cce0`) with a shape: the submerged ratio between a quarter and
/// 0.85 of the height (not positive: returns 0 at once), a buoyancy factor
/// (`0062b310`, replaced by the constants of the ratio bands), the upward
/// force (`00631140`, with a torque for long thin shapes, `00630bb0`), the
/// counter force on mass (`00631100`), damped linear velocity (settings
/// `011d0478`, `011d0cf0`, `011d0ee8`) and angular velocity (`011d0580`);
/// then, without the layer, sets it, splashes and returns 1; finally
/// `0084d310(body map, body, 1)`. Returns 0 otherwise.
pub fn buoyancy_of(
    e: &mut Engine,
    this: Ptr,
    body: u32,
    level: f32,
    delta: f32,
    in_zone: bool,
) -> u32 {
    e.with_stack(0x240, |e, frame| {
        let base = frame.addr() + 0x240;
        let at = move |offset: u32| base - offset;
        let mut result = 0;
        // 0x004b_4ec0 (body position getter) is not yet converted.
        let source = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4ec0,
            crate::scene::unplaced_a_004::motion_position_from_part(e, crate::word_as(body))
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, Ptr::new(at(0x20)), Ptr::new(source))
        );
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, Ptr::new(body))
        );
        let bounds = at(0x50);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7c10,
            crate::cell_refs::methods::extradataobjects_construct_2(e, Ptr::new(bounds))
        );
        e.vcall(object, 0xf8, &args![bounds]);
        let bottom = component(e, bounds, 2);
        let layer = if in_zone { 0x80u32 } else { 8 };
        if !(f64::from(x87_quiet(level)) >= f64::from(bottom)) {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_31e0,
                crate::cell_refs::operations::tesobjectrefr_test(e, Ptr::new(object), layer)
            ) {
                let height = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_87d0,
                    crate::cell_refs::tes_p2::fn_004587d0(e, x87_quiet(level))
                );
                typed_call!(
                    super::FAMILY,
                    0x0062_e970,
                    splash_enter_water(e, this, object, height)
                );
                result = 2;
            }
            // 0x0062_8f30 (OBJECT_SET_LAYER) is not yet converted.
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_8f30,
                crate::havok::unplaced_a_006::set_or_clear_flags_10(
                    e,
                    crate::word_as(object),
                    crate::word_as(layer),
                    crate::word_as(0u32)
                )
            );
            return result;
        }
        let state = typed_call!(
            crate::forms::FAMILY,
            0x0051_7670,
            crate::forms::operations::query_plus_e0(e, Ptr::new(body))
        );
        e.mem.set_u32(at(0x54), state);
        let shape = if typed_call!(
            crate::havok::FAMILY,
            0x00c8_cce0,
            crate::havok::methods::bhkrigidbody_get_limit(e, Ptr::new(at(0x54)))
        ) {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, body))
        } else {
            0
        };
        if shape != 0 && !buoyancy_apply(e, body, object, shape, level, delta, base) {
            return result;
        }
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_31e0,
            crate::cell_refs::operations::tesobjectrefr_test(e, Ptr::new(object), layer)
        ) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_8f30,
                crate::havok::unplaced_a_006::set_or_clear_flags_10(
                    e,
                    crate::word_as(object),
                    crate::word_as(layer),
                    crate::word_as(1u32)
                )
            );
            let height = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_87d0,
                crate::cell_refs::tes_p2::fn_004587d0(e, x87_quiet(level))
            );
            typed_call!(
                super::FAMILY,
                0x0062_e970,
                splash_enter_water(e, this, object, height)
            );
            result = 1;
        }
        typed_call!(
            crate::save::FAMILY,
            0x0084_d310,
            crate::save::global_data::fn_0084d310(e, Ptr::new(BODY_MAP_GLOBAL), body, 1)
        );
        result
    })
}

/// `00630aa0` of `setting * -1 * delta`.
fn damping(e: &mut Engine, setting: u32, delta: f32) -> f32 {
    let value = setting_float(e, setting);
    let rate = crate::native::to_float(
        f64::from(value) * e.global::<f64>(MINUS_ONE) * f64::from(x87_quiet(delta)),
    );
    typed_call!(super::FAMILY, 0x0063_0aa0, decay_factor(e, rate); inline)
}

/// The index of the largest (`largest`) or smallest component of the
/// vector at `extent`, with the exe's comparison order and NaN handling.
fn extreme_axis(e: &mut Engine, extent: u32, largest: bool) -> u32 {
    let x = f64::from(component(e, extent, 0));
    let y = f64::from(component(e, extent, 1));
    let first = if largest {
        u32::from(y > x)
    } else {
        u32::from(y < x)
    };
    let kept = f64::from(component(e, extent, first));
    let z = f64::from(component(e, extent, 2));
    let take_z = if largest { z > kept } else { z < kept };
    if take_z {
        2
    } else {
        first
    }
}

/// The active-body part of `00630170` (frame top `base`, offsets as the
/// exe's [EBP-n]); false when the submerged ratio is not positive (the exe
/// then returns 0 at once).
fn buoyancy_apply(
    e: &mut Engine,
    body: u32,
    object: u32,
    shape: u32,
    level: f32,
    delta: f32,
    base: u32,
) -> bool {
    let at = move |offset: u32| base - offset;
    // RELEASE (0x00483710) is typed as `dispatch::refs::nothing_1`.
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, shape)
    );
    // 0x0046_0140 (shape centre getter) is not yet converted.
    let centre = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, Ptr::new(shape))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, Ptr::new(at(0x70)), Ptr::new(centre))
    );
    // 0x0056_0dc0 (body velocity getter) is not yet converted.
    let velocity = typed_call!(
        crate::collision::FAMILY,
        0x0056_0dc0,
        crate::collision::body::linear_velocity_of(e, Ptr::new(body))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, Ptr::new(at(0x80)), Ptr::new(velocity))
    );
    // 0x004b_4ea0 (body mass getter) is not yet converted.
    let mass = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4ea0,
        crate::scene::unplaced_a_004::motion_get_mass(e, crate::word_as(body))
    ))
    .f32();
    let bounds = at(0x50);
    let top = component(e, at(0x40), 2);
    let bottom = component(e, bounds, 2);
    let height = crate::native::to_float(f64::from(top) - f64::from(bottom));
    let quarter = (x87_step(f64::from(height)) * e.global::<f64>(QUARTER)).value();
    let low = (x87_step(f64::from(component(e, bounds, 2))) + quarter).single();
    let most = (x87_step(f64::from(height)) * e.global::<f64>(EIGHTY_FIVE_HUNDREDTHS)).value();
    let high = (x87_step(f64::from(component(e, bounds, 2))) + most).single();
    let level = f64::from(x87_quiet(level));
    let ratio = ((x87_step(level) - f64::from(low)) / (x87_step(f64::from(high)) - f64::from(low)))
        .single();
    let zero = e.global::<f64>(ZERO);
    let ratio = f64::from(ratio);
    if ratio <= zero {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, shape)
        );
        return false;
    }
    // 0x0062_b310 (buoyancy factor getter) is not yet converted.
    let mut factor = crate::native::to_float(typed_call!(
        super::FAMILY,
        0x0062_b310,
        crate::env::material::scaled_weight(e, Ptr::new(object))
    ));
    let mut damp_velocity = true;
    if f64::from(fld(e, RATIO_4C)) > ratio && f64::from(factor) > zero {
        if f64::from(fld(e, RATIO_48)) < ratio {
            factor = fld(e, BUOYANCY_44);
        } else if f64::from(fld(e, RATIO_40)) < ratio {
            factor = fld(e, BUOYANCY_E4);
        } else if f64::from(fld(e, RATIO_E0)) < ratio {
            factor = fld(e, BUOYANCY_3C);
        }
        let term = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8700,
            crate::cell_refs::tes_p2::fn_00458700(e, Ptr::new(at(0x80)), Ptr::new(at(0xc0)), 2)
        )
        .addr();
        let speed = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(term))
        );
        // 0x0040_8840 (pathing abs, f64 result) is not yet converted.
        let speed = typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, speed); registers speed).f64();
        if f64::from(fld(e, DEPTH_LIMIT)) > speed {
            damp_velocity = false;
        }
    }
    let factor = -x87_quiet(factor);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0xd0)));
    let lift = crate::native::to_float(f64::from(factor) * f64::from(mass));
    // 0x005d_bf20 (VECTOR_FROM_FLOAT) is not yet converted.
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf20,
        crate::scripts::command_queries::axis_vector(e, Ptr::new(at(0xf0)), lift)
    );
    typed_call!(super::FAMILY, 0x0063_0ae0, scale_buoyancy(e, at(0xd0), at(0xf0), at(0x70)); inline);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x100)));
    // 0x00c9_c380 (body shape query) is not yet converted.
    if typed_call!(
        crate::havok::FAMILY,
        0x00c9_c380,
        crate::havok::methods::hkpentity_get_offset(e, Ptr::new(body))
    ) == 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7c10,
            crate::cell_refs::methods::extradataobjects_construct_2(e, Ptr::new(at(0x120)))
        );
        // 0x00c8_d390 is not yet converted.
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_d390,
            crate::havok::ragdoll_motion::get_aabb_local(e, Ptr::new(object), Ptr::new(at(0x120)))
        );
        // 0x0055_32a0 is not yet converted.
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_32a0,
            crate::cell_refs::cell_state::create_vector(e, Ptr::new(at(0x130)), 0.0, 0.0, 0.0, 0.0)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x140)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                Ptr::new(at(0x140)),
                Ptr::new(at(0x110)),
                Ptr::new(at(0x120))
            )
        );
        let longest = extreme_axis(e, at(0x140), true);
        let shortest = extreme_axis(e, at(0x140), false);
        let long = component(e, at(0x140), longest);
        let short = component(e, at(0x140), shortest);
        let short = (x87_step(f64::from(short)) * e.global::<f64>(ONE_AND_A_HALF)).value();
        if f64::from(long) > short {
            let long = component(e, at(0x140), longest);
            let short = component(e, at(0x140), shortest);
            let tilt = ((x87_step(f64::from(long)) / f64::from(short))
                * e.global::<f64>(ONE_TENTH))
            .value();
            let sign =
                f64::from(typed_call!(super::FAMILY, 0x0063_1070, water_sign(e, factor); inline));
            let arm = (x87_step(sign) * tilt).value();
            let slot = typed_call!(
                crate::dispatch::FAMILY,
                0x0056_0d30,
                crate::dispatch::math::lane(e, Ptr::new(at(0x130)), shortest)
            )
            .addr();
            e.mem.set_f32(slot, crate::native::to_float(arm));
            // 0x0062_40d0 is not yet converted.
            typed_call!(
                crate::havok::FAMILY,
                0x0062_40d0,
                crate::havok::collision_listener::construct_record(e, Ptr::new(at(0x180)))
            );
            e.vcall(object, 0xd8, &args![at(0x180)]);
            typed_call!(super::FAMILY, 0x0063_0bb0, rotate_buoyancy(e, at(0x100), at(0x180), at(0x130)); inline);
            let point = typed_call!(super::FAMILY, 0x0063_10c0, super::water::body_position(e, body); inline);
            // 0x0055_3f70 is not yet converted.
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_3f70,
                crate::cell_refs::cell_state::add_vectors(e, Ptr::new(at(0x100)), Ptr::new(point))
            );
        } else {
            let point = typed_call!(super::FAMILY, 0x0063_10c0, super::water::body_position(e, body); inline);
            // 0x004a_3f10 is not yet converted.
            e.call(0x004a_3f10, &args![at(0x100), point]);
        }
    } else {
        let point =
            typed_call!(super::FAMILY, 0x0063_10c0, super::water::body_position(e, body); inline);
        e.call(0x004a_3f10, &args![at(0x100), point]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, shape)
    );
    typed_call!(super::FAMILY, 0x0063_1140, apply_force_at_point(e, body, delta, at(0xd0), at(0x100)); inline);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x190)));
    let weight = (x87_step(f64::from(mass)) * e.global::<f64>(MINUS_ONE)).single();
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf20,
        crate::scripts::command_queries::axis_vector(e, Ptr::new(at(0x1b0)), weight)
    );
    typed_call!(super::FAMILY, 0x0063_0ae0, scale_buoyancy(e, at(0x190), at(0x1b0), at(0x70)); inline);
    typed_call!(super::FAMILY, 0x0063_1100, apply_force(e, body, delta, at(0x190)); inline);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, shape)
    );
    let linear = at(0x1c0);
    let velocity = typed_call!(
        crate::collision::FAMILY,
        0x0056_0dc0,
        crate::collision::body::linear_velocity_of(e, Ptr::new(body))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, Ptr::new(linear), Ptr::new(velocity))
    );
    let mut vertical = component(e, linear, 2);
    let slot = typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, Ptr::new(linear), 2)
    )
    .addr();
    e.mem.set_f32(slot, 0.0);
    if damp_velocity {
        let scale = damping(e, 0x011d_0478, delta);
        vertical = crate::native::to_float(f64::from(scale) * f64::from(vertical));
    }
    let length =
        typed_call!(super::FAMILY, 0x0063_0b40, vector_length(e, linear, at(0x1e0)); inline);
    let length = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_86d0,
        crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(length))
    );
    let threshold = setting_float(e, 0x011d_0cf0);
    if f64::from(threshold) < f64::from(length) {
        let scale = damping(e, 0x011d_0ee8, delta);
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(e, Ptr::new(at(0x200)), scale)
        );
        // 0x0062_7920 (VECTOR_MULTIPLY) is not yet converted.
        typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, Ptr::new(linear), Ptr::new(at(0x200)))
        );
    }
    let slot = typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, Ptr::new(linear), 2)
    )
    .addr();
    e.mem.set_f32(slot, x87_quiet(vertical));
    // 0x0056_16d0 (body velocity setter) is not yet converted.
    typed_call!(
        crate::havok::FAMILY,
        0x0056_16d0,
        crate::havok::keyframe::rigid_set_linear_velocity(e, Ptr::new(body), Ptr::new(linear))
    );
    let angular = at(0x210);
    // 0x0056_0e50 (body angular velocity getter) is not yet converted.
    let spin = typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0e50,
        crate::dispatch::scene::body_vector_of(e, Ptr::new(body))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, Ptr::new(angular), Ptr::new(spin))
    );
    let scale = damping(e, 0x011d_0580, delta);
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf20,
        crate::scripts::command_queries::axis_vector(e, Ptr::new(at(0x230)), scale)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_7920,
        crate::havok::area_bound::scale_by(e, Ptr::new(angular), Ptr::new(at(0x230)))
    );
    // 0x0056_1800 (body angular velocity setter) is not yet converted.
    typed_call!(
        crate::havok::FAMILY,
        0x0056_1800,
        crate::havok::keyframe::rigid_set_angular_velocity(e, Ptr::new(body), Ptr::new(angular))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, shape)
    );
    true
}

// ---------------------------------------------------------------------------
// 00631820 — compare first words of two pointers
// ---------------------------------------------------------------------------

// Typed from 00631820
/// Whether the first words of `this` and `other` differ (0 or 1 in `EAX`).
pub fn first_words_differ(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    u32::from(e.mem.u32(this.addr()) != e.mem.u32(other.addr()))
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// This batch's functions, by exe address. Merge into `water::funcs()`.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_e970, splash_enter_water(Ptr, u32, f32)),
        entry!(0x0062_eb50, play_splash_effects(f32, f32, f32, f32)),
        entry!(0x0062_ee60, update_listener(Ptr, f32)),
        entry!(0x0062_f6b0, contact_point_added(Ptr, u32) -> bool),
        entry!(0x0062_f900, contact_point_removed(Ptr, u32) -> bool),
        entry!(0x0062_fc70, carry_out_removal(Ptr, u32)),
        entry!(0x0062_ff10, water_test(Ptr, u32, u32, f32, u32, u32) -> bool),
        entry!(0x0063_0170, buoyancy_of(Ptr, u32, f32, f32, bool) -> u32),
        entry!(0x0063_1820, first_words_differ(Ptr, Ptr) -> u32),
    ]
}
