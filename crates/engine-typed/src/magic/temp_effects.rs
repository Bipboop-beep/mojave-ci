//! The temp effects (`fallout shared/tempeffects` in the Xbox PDB's units):
//! `BSTempEffect`, `BSTempEffectDebris` and `BSTempEffectParticle`, their save
//! and load, the particle system's creation and playback, and the impact
//! sound restart, each as its translation in `engine-fallout-magic` does it.

use engine_core::prelude::*;

// ---------------------------------------------------------------------------
// Shared constants (from the original units).
// ---------------------------------------------------------------------------

/// The `TESSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// The report flag's owner (`00408d60` answers the value byte's address).
const REPORT_FLAG_OWNER: u32 = 0x011d_e4e8;
/// The save block's tag (`KOLB` as the stream holds it).
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// The source file's name in the save reports.
const PARTICLE_SOURCE_FILE: u32 = 0x0106_9d20;
const SIZE_REPORT_FORM: u32 = 0x0101_2cb0;
const SIZE_REPORT: u32 = 0x0101_2c78;
const SAVE_REPORT_FORM: u32 = 0x0101_53a0;
const SAVE_REPORT: u32 = 0x0101_536c;
const BLOCK_TOO_LARGE: u32 = 0x0101_5318;
const BAD_HEADER_FORM: u32 = 0x0101_5718;
const BAD_HEADER: u32 = 0x0101_56a8;
const OVERRUN_FORM: u32 = 0x0101_5588;
const UNDERRUN_FORM: u32 = 0x0101_5500;
const OVERRUN: u32 = 0x0101_54a0;
const UNDERRUN: u32 = 0x0101_5440;
/// The form's text vtable slot, asked by the save/load reports.
const SLOT_FORM_TEXT: u32 = 0x130;
/// The debug print the block warnings go through (varargs; kept by address,
/// as the rest of engine-typed does for `005b5e40`).
const PRINT_WARNING: u32 = 0x005b_5e40;
/// The controller manager's RTTI (`00653270` is asked for it).
const CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
/// The -1.0f32 global the manager save/load calls pass.
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// The timer `00825c00` is asked on for its milliseconds.
const TIMER: u32 = 0x011f_6394;
/// The 1000.0f64 global the milliseconds are divided by.
const THOUSAND: u32 = 0x0101_7b70;
/// The model loader singleton pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The process lists `00689210` adds the effect to.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The RTTI records `0068a8f0` casts each node and entry to.
const NODE_TABLE: u32 = 0x0120_24e0;
const ENTRY_TABLE: u32 = 0x0120_2548;
/// The vtable slot +0xc the walk asks each node (not null for a node with
/// children to visit).
const AS_NODE_SLOT: u32 = 0xc;
/// The cell node slot `00689f80` attaches the particle object to.
const SLOT_ATTACH_CHILD: u32 = 0xdc;
/// `0047a520` (the controller manager's sequence of a name): not converted.
const MANAGER_SEQUENCE: u32 = 0x0047_a520;
/// `0055ffa0` (the controller manager's state load): not converted.
const MANAGER_LOAD: u32 = 0x0055_ffa0;

// ---------------------------------------------------------------------------
// Shared helpers, typed from the `pub(crate)` helpers of
// bstempeffectgeometrydecal.rs that the particle save/load code shares.
// ---------------------------------------------------------------------------

/// `TESSaveLoadGame::UseSaveGameBlocks` on the singleton (`00862110`).
fn uses_blocks(e: &mut Engine) -> bool {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(game)
        )
    )
}

/// The report flag (`00408d60` on `011de4e8`, a byte at the address it returns).
fn report_flag(e: &mut Engine) -> bool {
    let at = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(REPORT_FLAG_OWNER))
    );
    e.mem.u8(at) != 0
}

/// The save buffer's position (`00825c00` on the singleton).
fn buffer_position(e: &mut Engine) -> u32 {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(game))
    )
}

/// `008579b0` on the singleton: `size` bytes at `data` written to the stream.
fn save_bytes(e: &mut Engine, data: u32, size: u32) {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

/// `008579e0` on the singleton: `size` bytes of the stream read to `data`.
fn load_bytes(e: &mut Engine, data: u32, size: u32) {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

/// The start of a saved block: the `'KOLB'` header (from `tag_local`) and
/// the 2-byte size placeholder (`size_local`); returns the placeholder's
/// buffer position.
fn save_block_begin(e: &mut Engine, tag_local: u32, size_local: u32) -> u32 {
    e.mem.set_u32(tag_local, BLOCK_TAG);
    save_bytes(e, tag_local, 4);
    let placeholder = buffer_position(e);
    save_bytes(e, size_local, 2);
    placeholder
}

/// The end of a saved block: a warning (`line`, `file`) when more than
/// 0xFFFF bytes follow the placeholder, then the placeholder becomes the
/// difference (as a `u16`).
fn save_block_end(e: &mut Engine, placeholder: u32, line: u32, file: u32) {
    let now = buffer_position(e);
    if now > placeholder.wrapping_add(0xffff) {
        e.call(PRINT_WARNING, &args![BLOCK_TOO_LARGE, file, line]);
    }
    e.mem.set_u16(
        placeholder,
        crate::crt::low_half(now.wrapping_sub(placeholder)),
    );
}

/// The save reports' tail: with a record of the form being saved
/// (`004fd3e0`), its id, text, flags, the line and the file; without, only
/// the line and the file.
fn save_report(e: &mut Engine, with_form: u32, plain: u32, size: u32, line: u32, file: u32) {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    let record = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(game))
    );
    if record != 0 {
        let id = e.mem.u32(record);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let flags = e.mem.u32(record + 5);
        let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words with_form, size, id, text, flags, line, file);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words plain, size, line, file);
    }
}

/// The wrong-header warning of a loaded block: with a record of the form
/// being loaded (`004fd3c0`), its id, text, version byte and flags;
/// without, the current version byte.
fn load_bad_header(e: &mut Engine, line: u32, file: u32) {
    let game = e.mem.u32(SAVE_LOAD_GAME);
    let record = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(game))
    );
    if record != 0 {
        let id = e.mem.u32(record);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let flags = e.mem.u32(record + 5);
        let version = u32::from(e.mem.u8(record + 9));
        let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
        let id = e.mem.u32(record);
        e.call(
            PRINT_WARNING,
            &args![BAD_HEADER_FORM, file, line, id, text, version, flags],
        );
    } else {
        let game = e.mem.u32(SAVE_LOAD_GAME);
        let version = u32::from(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
        ));
        e.call(PRINT_WARNING, &args![BAD_HEADER, file, line, version]);
    }
}

/// The end of a loaded block: the position now against the kept `start`
/// plus the block's `size`; an overrun (now past the end) or underrun (now
/// short of it) warns with that many bytes.
fn load_block_end(e: &mut Engine, start: u32, size: u16, line: u32, file: u32) {
    let now = buffer_position(e);
    let game = e.mem.u32(SAVE_LOAD_GAME);
    let record = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(game))
    );
    let end = u32::from(size).wrapping_add(start);
    let (format, difference) = if now > end {
        (
            if record != 0 { OVERRUN_FORM } else { OVERRUN },
            now.wrapping_sub(end),
        )
    } else {
        (
            if record != 0 { UNDERRUN_FORM } else { UNDERRUN },
            end.wrapping_sub(now),
        )
    };
    if record != 0 {
        let id = e.mem.u32(record);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        if now != end {
            let flags = e.mem.u32(record + 5);
            let version = u32::from(e.mem.u8(record + 9));
            let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
            let id = e.mem.u32(record);
            e.call(
                PRINT_WARNING,
                &args![format, difference, file, line, id, text, version, flags],
            );
        }
    } else if now != end {
        let game = e.mem.u32(SAVE_LOAD_GAME);
        let version = u32::from(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
        ));
        e.call(
            PRINT_WARNING,
            &args![format, difference, file, line, version],
        );
    }
}

/// The controller manager of the particle object (`00653270` on its first
/// controller), or 0.
fn controller_manager(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_18: u32 = 0x18;
    let object = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + FIELD_18)
    );
    let controller = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(object))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CONTROLLER_MANAGER_RTTI),
            crate::word_as(controller)
        )
    )
}

/// The impact data's first (`0068a810`) or second (`0068a830`) sound.
fn impact_sound(e: &mut Engine, data: u32, second: bool) -> u32 {
    if second {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a830,
            crate::magic::fields::bstempeffectparticle_read_u32_at_50(e, crate::word_as(data))
        )
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(data))
        )
    }
}

// ---------------------------------------------------------------------------
// 006828e0 — BSTempEffect save size.
// ---------------------------------------------------------------------------

// Typed from 006828e0
/// Returns the fixed save size of the base effect: 12 bytes.
pub fn bs_temp_effect_save_size(_e: &mut Engine, _this: Ptr) -> u16 {
    let mut size: u16 = 0;
    size += 4;
    size += 4;
    size += 4;
    size
}

// ---------------------------------------------------------------------------
// 00682b00 — BSTempEffectDebris constructor from a direction.
// ---------------------------------------------------------------------------

// Typed from 00682b00
/// Unnamed: a `BSTempEffectDebris` constructor from a direction (by its
/// vtable `0106986c`; thiscall, eleven words, `RET 0x2c`). As
/// `fn_00682c40` up to the stored fields (the base constructor with the
/// cell and lifetime, the vtable, `sp3D` at `+0x18` constructed and set to
/// 0, `pFilename` at `+0x1c`, `bUseDebrisCounter` from the last byte,
/// `bForceDelete` 0). The three floats at `direction` are copied into a
/// local vector; with `z` the old third component and the third set to
/// 0.0, a local matrix (`006815c0` run on it) is built by
/// `NiMatrix3::FromEulerAnglesZYX(atan2(x, y), 0.0, -atan2(z, 00457990(vector)))`.
/// Then `00682d10` with the words before and after the direction, the
/// matrix's address in the direction's place, the second float and the
/// byte before the last (zero-extended). Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn bstempeffectdebris_construct_from_direction(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    lifetime: f32,
    filename: u32,
    attached_object: u32,
    translation: u32,
    direction: Ptr,
    velocity: u32,
    secondary_velocity: u32,
    scale_factor: f32,
    from_cache: u32,
    use_debris_counter: u32,
) -> Ptr {
    const VTABLE_DEBRIS: u32 = 0x0106_986c;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_21: u32 = 0x21;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(cell),
            crate::word_as(x87_quiet_bits(lifetime.to_bits()))
        )
    );
    e.mem.set_u32(base, VTABLE_DEBRIS);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_18),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_18),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(base + FIELD_1C, filename);
    e.mem
        .set_u8(base + FIELD_20, crate::crt::low_byte(use_debris_counter));
    e.mem.set_u8(base + FIELD_21, 0);
    // The frame from EBP-0x44: the vector (-0x44), the matrix (-0x34).
    e.with_stack(0x34, |e, frame| {
        let vector = frame.addr();
        let matrix = frame.addr() + 0x10;
        for i in 0..3 {
            let word = e.mem.u32(direction.addr() + 4 * i);
            e.mem.set_u32(vector + 4 * i, word);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let z = f32::from_bits(x87_quiet_bits(e.mem.u32(vector + 8)));
        e.mem.set_u32(vector + 8, x87_store32(0.0));
        let length = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(vector))
        );
        let pitch = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x004b_5550,
            crate::crt::misc4::atan2_float(e, z, f32::from_bits(x87_quiet_bits(length.to_bits())))
        );
        let negated_pitch = -pitch;
        let x = f32::from_bits(x87_quiet_bits(e.mem.u32(vector)));
        let y = f32::from_bits(x87_quiet_bits(e.mem.u32(vector + 4)));
        let yaw = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x004b_5550,
            crate::crt::misc4::atan2_float(e, x, y)
        );
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9780,
            crate::nimain::matrix3::from_euler_angles_zyx(
                e,
                crate::word_as(matrix),
                yaw,
                0.0f32,
                negated_pitch
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_2d10,
            crate::magic::effect_updates::place_debris_node(
                e,
                crate::word_as(this),
                crate::word_as(attached_object),
                crate::word_as(translation),
                crate::word_as(matrix),
                crate::word_as(velocity),
                crate::word_as(secondary_velocity),
                crate::word_as(x87_quiet_bits(scale_factor.to_bits())),
                crate::word_as(from_cache & 0xff)
            )
        );
    });
    this
}

// ---------------------------------------------------------------------------
// 00689210 — create a particle effect.
// ---------------------------------------------------------------------------

// Typed from 00689210
/// Unnamed (cdecl, eighteen words): makes a particle effect in `cell`
/// (nothing, null, without a cell) with a given rotation: a new 0x74-byte
/// `BSTempEffectParticle` (`00688fc0` with `lifetime`, `filename`,
/// `follow`; null when the allocation fails), initialized (`Init`) under
/// the cell's node 4 (`00456fc0`) with the nine rotation words, the
/// position, `scale` and `flags`, then added to the process lists. Returns
/// the effect.
///
/// The original translation registers this through a custom entry that
/// gathers the rotation and position arrays; the typed form takes the
/// eighteen words as scalar parameters so `entry!` reads them directly.
#[allow(clippy::too_many_arguments)]
pub fn bs_temp_effect_particle_create(
    e: &mut Engine,
    cell: u32,
    lifetime: f32,
    filename: u32,
    rotation_0: u32,
    rotation_1: u32,
    rotation_2: u32,
    rotation_3: u32,
    rotation_4: u32,
    rotation_5: u32,
    rotation_6: u32,
    rotation_7: u32,
    rotation_8: u32,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    scale: f32,
    flags: u32,
    follow: u32,
) -> u32 {
    const PARTICLE_SIZE: u32 = 0x74;
    if cell == 0 {
        return 0;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, PARTICLE_SIZE)
    );
    let effect = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_8fc0,
            crate::magic::methods::bstempeffectparticle_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(cell),
                crate::word_as(lifetime),
                crate::word_as(filename),
                crate::word_as(follow)
            )
        )
        .addr()
    };
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(cell), 4u32)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_9310,
        crate::magic::effect_updates::bs_temp_effect_particle_init(
            e,
            Ptr::new(effect),
            node,
            rotation_0,
            rotation_1,
            rotation_2,
            rotation_3,
            rotation_4,
            rotation_5,
            rotation_6,
            rotation_7,
            rotation_8,
            position_x,
            position_y,
            position_z,
            f32::from_bits(x87_quiet_bits(scale.to_bits())),
            flags
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_3fd0,
        crate::ai::process_lists::add_temp_effect(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(effect)
        )
    );
    effect
}

// ---------------------------------------------------------------------------
// 00689920 — play the particle object's sequence.
// ---------------------------------------------------------------------------

// Typed from 00689920
/// Plays a named sequence on the particle controller, clamping lifetime.
pub fn bs_temp_effect_particle_play_sequence(e: &mut Engine, this: Ptr, name: u32) {
    const FIELD_8: u32 = 8;
    let manager = controller_manager(e, this);
    if manager == 0 {
        return;
    }
    let sequence = e.with_stack(4, |e, local| {
        let text = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(local),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(text)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
        );
        sequence
    });
    if sequence == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_aab0,
        crate::forms::components::bgsopencloseform_invoke_sequence_activate(
            e,
            crate::word_as(manager),
            crate::word_as(sequence),
            crate::word_as(0u32),
            crate::word_as(0u32),
            1.0f32,
            0.0f32,
            crate::word_as(0u32)
        )
    );
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
    );
    let lifetime = x87_load32(e.mem.u32(this.addr() + FIELD_8));
    if lifetime < x87_m32(length.to_bits()) {
        e.mem
            .set_u32(this.addr() + FIELD_8, x87_quiet_bits(length.to_bits()));
    }
}

// ---------------------------------------------------------------------------
// 00689b20 — BSTempEffectParticle::GetSaveSize.
// ---------------------------------------------------------------------------

// Typed from 00689b20
/// Sums the save size: block header, base size, name, transform, sequences.
pub fn bs_temp_effect_particle_get_save_size(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD_1C: u32 = 0x1c;
    let mut size: u16 = 0;
    let start = size;
    if uses_blocks(e) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    let base = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_28e0,
        bs_temp_effect_save_size(e, crate::word_as(this))
    );
    size = size.wrapping_add(base);
    size = size.wrapping_add(1);
    let filename = e.mem.u32(this.addr() + FIELD_1C);
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(filename))
    );
    size = crate::crt::low_half(u32::from(size).wrapping_add(length));
    size = size.wrapping_add(0x10);
    size = size.wrapping_add(0xc);
    size = size.wrapping_add(4);
    size = size.wrapping_add(2);
    let manager = controller_manager(e, this);
    if manager != 0 {
        let extra = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_fdb0,
            crate::cell_refs::reference_updates::tesobjectrefr_query_manager_has_sequences(
                e,
                crate::word_as(manager)
            )
        );
        size = size.wrapping_add(extra);
    }
    if report_flag(e) {
        let difference = (i32::from(size) - i32::from(start)) as u32;
        save_report(
            e,
            SIZE_REPORT_FORM,
            SIZE_REPORT,
            difference,
            0x174,
            PARTICLE_SOURCE_FILE,
        );
    }
    size
}

// ---------------------------------------------------------------------------
// 00689cb0 — BSTempEffectParticle::SaveGame.
// ---------------------------------------------------------------------------

// Typed from 00689cb0
/// Writes the particle save block: base data, name, transform, manager state.
/// report flag the bytes written are reported.
pub fn bs_temp_effect_particle_save_game(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    // EBP-0x3C .. EBP-4: the header word, the size, the translation, the
    // length byte, the quaternion, the count and the scale.
    e.with_stack(0x40, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x40 - offset;
        let mut placeholder = 0;
        let mut start = buffer_position(e);
        if report_flag(e) {
            start = buffer_position(e);
        }
        if uses_blocks(e) {
            placeholder = save_block_begin(e, local(0x3c), local(0x30));
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_2920,
            crate::magic::effect_processing::bs_temp_effect_save_game(e, crate::word_as(this))
        );
        let filename = e.mem.u32(base + FIELD_1C);
        let length = crate::crt::low_byte(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(filename))
        ));
        e.mem.set_u8(local(0x1d), length);
        save_bytes(e, local(0x1d), 1);
        let filename = e.mem.u32(base + FIELD_1C);
        save_bytes(e, filename, u32::from(length));
        let quaternion = local(0x1c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + FIELD_18)
        );
        let rotation = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(object))
        );
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00a6_df40,
            crate::collision::body::quaternion_from_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(rotation)
            )
        );
        save_bytes(e, quaternion, 0x10);
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + FIELD_18)
        );
        let translation = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(object))
        )
        .addr();
        for i in 0..3 {
            let word = e.mem.u32(translation + 4 * i);
            e.mem.set_u32(local(0x2c) + 4 * i, word);
        }
        save_bytes(e, local(0x2c), 0xc);
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + FIELD_18)
        );
        let scale = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_dae0,
            crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(object))
        );
        e.mem.set_u32(local(8), scale.to_bits());
        save_bytes(e, local(8), 4);
        e.mem.set_u16(local(0xc), 0);
        let manager = controller_manager(e, this);
        if manager != 0 {
            let count = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_fdb0,
                crate::cell_refs::reference_updates::tesobjectrefr_query_manager_has_sequences(
                    e,
                    crate::word_as(manager)
                )
            );
            e.mem.set_u16(local(0xc), count);
        }
        save_bytes(e, local(0xc), 2);
        if e.mem.u16(local(0xc)) != 0 {
            let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_fe70,
                crate::cell_refs::reference_queries::tesobjectrefr_update_save_position(
                    e,
                    crate::word_as(manager),
                    crate::word_as(minus_one)
                )
            );
        }
        if report_flag(e) {
            let end = buffer_position(e);
            save_report(
                e,
                SAVE_REPORT_FORM,
                SAVE_REPORT,
                end.wrapping_sub(start),
                0x19b,
                PARTICLE_SOURCE_FILE,
            );
        }
        if uses_blocks(e) {
            save_block_end(e, placeholder, 0x19b, PARTICLE_SOURCE_FILE);
        }
    });
}

// ---------------------------------------------------------------------------
// 00689f80 — BSTempEffectParticle::LoadGame.
// ---------------------------------------------------------------------------

// Typed from 00689f80
/// Reads back the particle save block written by SaveGame.
/// cloned into the particle object (+0x18); the file name (+0x1C) becomes
/// the found model's name; the object gets the translation, rotation and
/// scale, is attached to the cell's node (slot +0xDC with 1), updates its
/// properties and is updated at the timer's milliseconds / 1000; its
/// animations start; with a count, the controller manager's state is
/// loaded (`0055ffa0` with -1.0), and a missing manager fails the load. A
/// missing model or object fails it too. A failed load with a count skips
/// the manager's bytes (`00857bd0`).
pub fn bs_temp_effect_particle_load_game(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const P_CELL: u32 = 0xc;
    let base = this.addr();
    // The frame from EBP-0x1B8.
    e.with_stack(0x1c0, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x1c0 - offset;
        let tag = local(0x178);
        let size = local(0x170);
        let name = local(0x16c);
        let length = local(0x4d);
        let quaternion = local(0x4c);
        let rotation = local(0x34);
        let translation = local(0x5c);
        let scale = local(0x38);
        let count = local(0x3c);
        let model_pointer = local(0x188);
        let update_data = local(0x198);
        let mut start = 0;
        if uses_blocks(e) {
            load_bytes(e, tag, 4);
            if e.mem.u32(tag) != BLOCK_TAG {
                load_bad_header(e, 0x1a4, PARTICLE_SOURCE_FILE);
            }
            start = buffer_position(e);
            load_bytes(e, size, 2);
        }
        let mut loaded = u8::from(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_2990,
            crate::magic::effect_processing::bs_temp_effect_load_game(e, crate::word_as(this))
        ));
        load_bytes(e, length, 1);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(name),
                crate::word_as(0u32),
                crate::word_as(0x104u32)
            )
        );
        let name_length = u32::from(e.mem.u8(length));
        load_bytes(e, name, name_length);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
        load_bytes(e, quaternion, 0x10);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_0180,
            crate::animation::bip::to_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(rotation)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, translation));
        load_bytes(e, translation, 0xc);
        load_bytes(e, scale, 4);
        load_bytes(e, count, 2);
        if loaded != 0 {
            let loader = e.mem.u32(MODEL_LOADER);
            let model = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7080,
                crate::cell_refs::model_requests::model_loader_load_file(
                    e,
                    crate::word_as(loader),
                    crate::word_as(name),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .addr();
            if model == 0 {
                loaded = 0;
            } else {
                let clone = engine_core::typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_d680,
                    crate::nimain::object::clone_default(e, crate::word_as(model))
                )
                .addr();
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(base + FIELD_18),
                        crate::word_as(clone)
                    )
                );
                if typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, base + FIELD_18)
                ) == 0
                {
                    loaded = 0;
                } else {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(model_pointer),
                            crate::word_as(0u32)
                        )
                    );
                    let loader = e.mem.u32(MODEL_LOADER);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_72a0,
                        crate::cell_refs::model_requests::model_loader_find_model(
                            e,
                            crate::word_as(loader),
                            crate::word_as(name),
                            crate::word_as(model_pointer)
                        )
                    );
                    let found =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model_pointer));
                    let found_name =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
                    e.mem.set_u32(base + FIELD_1C, found_name);
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(object),
                            crate::word_as(translation)
                        )
                    );
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(object),
                            crate::word_as(rotation)
                        )
                    );
                    let scale_bits = x87_quiet_bits(e.mem.u32(scale));
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0490,
                        crate::animation::bone::set_scale(
                            e,
                            crate::word_as(object),
                            crate::word_as(scale_bits)
                        )
                    );
                    let cell = e.mem.u32(base + P_CELL);
                    let node = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_97a0,
                        crate::cell_refs::components::tesobjectcell_query_argument(
                            e,
                            crate::word_as(cell)
                        )
                    )
                    .addr();
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    e.vcall(node, SLOT_ATTACH_CHILD, &args![object, 1u32]);
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_a040,
                        crate::scene::properties::update_properties(e, crate::word_as(object))
                    );
                    let milliseconds = engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
                    );
                    let thousand: f64 = e.global(THOUSAND);
                    let time = x87_store32(x87_div(f64::from(milliseconds), thousand));
                    engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(update_data),
                            crate::word_as(x87_quiet_bits(time)),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9c60,
                        crate::scene::walk::update(
                            e,
                            crate::word_as(object),
                            crate::word_as(update_data)
                        )
                    );
                    let object = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, base + FIELD_18)
                    );
                    engine_core::typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_d2d0,
                        crate::nimain::time_controller::start_animations(e, crate::word_as(object))
                    );
                    if e.mem.u16(count) != 0 {
                        let manager = controller_manager(e, this);
                        if manager != 0 {
                            let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
                            let object = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, base + FIELD_18)
                            );
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0055_ffa0,
                                crate::cell_refs::object_refr::fn_0055ffa0(
                                    e,
                                    crate::word_as(manager),
                                    crate::word_as(object),
                                    crate::word_as(minus_one)
                                )
                            );
                        } else {
                            loaded = 0;
                        }
                    }
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_c110,
                        crate::magic::operations::invoke_2(e, crate::word_as(model_pointer))
                    );
                }
            }
        }
        if loaded == 0 && e.mem.u16(count) != 0 {
            let skip = u32::from(e.mem.u16(count));
            let game = e.mem.u32(SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_7bd0,
                crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                    e,
                    crate::word_as(game),
                    crate::word_as(skip)
                )
            );
        }
        if uses_blocks(e) {
            let block_size = e.mem.u16(size);
            load_block_end(e, start, block_size, 0x1ec, PARTICLE_SOURCE_FILE);
        }
        loaded
    })
}

// ---------------------------------------------------------------------------
// 0068a600 — restart the impact sounds.
// ---------------------------------------------------------------------------

// Typed from 0068a600
/// Unnamed: restarts the impact sounds. The sounds are stopped
/// (`0068a850`, reached through the inline helper as the original does);
/// with a particle object and impact data (+0x58), each of the data's two
/// sounds (`0068a810`, `0068a830`) that is set gets a handle by its form id
/// (flags 0x102, through a temporary handle), placed at the object's world
/// position, made to follow the object and played (`Sound1` +0x5C,
/// `Sound2` +0x68).
pub fn bs_temp_effect_particle_restart_impact_sounds(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_58: u32 = 0x58;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_a850,
        crate::magic::effect_processing::bs_temp_effect_particle_stop_sounds(
            e,
            crate::word_as(this)
        );
        inline
    );
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + FIELD_18)
    ) == 0
    {
        return;
    }
    let data = e.mem.u32(base + FIELD_58);
    if data == 0 {
        return;
    }
    for (second, handle_offset) in [(false, 0x5cu32), (true, 0x68)] {
        let data = e.mem.u32(base + FIELD_58);
        if impact_sound(e, data, second) == 0 {
            continue;
        }
        let data = e.mem.u32(base + FIELD_58);
        let sound = impact_sound(e, data, second);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        e.with_stack(0xc, |e, temporary| {
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let handle = engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_73b0,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                    e,
                    crate::word_as(audio),
                    crate::word_as(temporary),
                    crate::word_as(id),
                    crate::word_as(0x102u32)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(base + handle_offset),
                    crate::word_as(handle)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        });
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + FIELD_18)
        );
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(object))
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a7d0,
            crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(
                e,
                crate::word_as(base + handle_offset),
                crate::word_as(position)
            )
        );
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + FIELD_18)
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(base + handle_offset),
                crate::word_as(object)
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(base + handle_offset),
                crate::word_as(0u32)
            )
        );
    }
}

// ---------------------------------------------------------------------------
// 0068a8f0 — the recursive node walk that collects values.
// ---------------------------------------------------------------------------

// Typed from 0068a8f0
/// Unnamed in the engine map (`thiscall`, three stack words, `RET 0xc`;
/// `this` is only passed on): a recursive walk from `node` that collects
/// values into the array `list`, whose used length is the word at `count`.
/// For a non-null `node`: when the cast to the class at `012024e0`
/// (`00653270`) finds an object, each of its entries that the cast to the
/// class at `01202548` maps to an object adds that object's value
/// (`009611e0`, the word at +0x18) at index `*count` (`0096ae90`) and
/// counts it, unless a search from the end of the first `*count` elements
/// finds it already. Then, when the node's vtable slot +0xc answers not
/// null, the walk goes on into each of its children.
///
/// Note: the original unit's doc reads `00653270` as a table lookup; the
/// verified typed conversion of that address is `NiDynamicCast`
/// (`dispatch::scene::cast_if`), which is what this draft calls.
pub fn fn_0068a8f0(e: &mut Engine, this: Ptr, node: u32, list: u32, count: Ptr) {
    if node == 0 {
        return;
    }
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(NODE_TABLE), crate::word_as(node))
    );
    if found != 0 {
        let mut index: u32 = 0;
        while index
            < engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_7d50,
                crate::forms::methods::get_offset_3(e, crate::word_as(found))
            )
        {
            let entry = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_7d70,
                crate::forms::inventory_updates::update_list_next(
                    e,
                    crate::word_as(found),
                    crate::word_as(index)
                )
            );
            let item = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(ENTRY_TABLE),
                    crate::word_as(entry)
                )
            );
            if item != 0 {
                let mut missing = true;
                let mut slot = (e.mem.u32(count.addr()) as i32).wrapping_sub(1);
                while missing && slot >= 0 {
                    let element = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, list, slot)
                    );
                    let value = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(item))
                    );
                    if e.mem.u32(element) == value {
                        missing = false;
                    }
                    slot = slot.wrapping_sub(1);
                }
                if missing {
                    let value = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(item))
                    );
                    e.with_stack(4, |e, local| {
                        e.mem.set_u32(local.addr(), value);
                        let at = e.mem.u32(count.addr());
                        engine_core::typed_call!(
                            crate::process::FAMILY,
                            0x0096_ae90,
                            crate::process::array::set_element(
                                e,
                                crate::word_as(list),
                                crate::word_as(at),
                                crate::word_as(local)
                            )
                        );
                    });
                    let counted = e.mem.u32(count.addr()).wrapping_add(1);
                    e.mem.set_u32(count.addr(), counted);
                }
            }
            index = index.wrapping_add(1);
        }
    }
    let as_node = e.vcall(node, AS_NODE_SLOT, &args![]).u32();
    if as_node != 0 {
        let mut child: u32 = 0;
        while child
            < u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(as_node))
            ))
        {
            let next = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(as_node), crate::word_as(child))
            )
            .addr();
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0068_a8f0,
                fn_0068a8f0(
                    e,
                    crate::word_as(this),
                    crate::word_as(next),
                    crate::word_as(list),
                    crate::word_as(count)
                )
            );
            child = child.wrapping_add(1);
        }
    }
}

// ---------------------------------------------------------------------------
// Registration.
// ---------------------------------------------------------------------------

/// This batch's functions, by exe address. Merge into the family's
/// `funcs()` (magic/mod.rs) with `all.extend(temp_effects::funcs());`.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0068_28e0, bs_temp_effect_save_size(Ptr) -> u16),
        entry!(
            0x0068_2b00,
            bstempeffectdebris_construct_from_direction(
                Ptr, u32, f32, u32, u32, u32, Ptr, u32, u32, f32, u32, u32
            ) -> Ptr
        ),
        entry!(
            0x0068_9210,
            bs_temp_effect_particle_create(
                u32, f32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                f32, u32, u32
            ) -> u32
        ),
        entry!(0x0068_9920, bs_temp_effect_particle_play_sequence(Ptr, u32)),
        entry!(
            0x0068_9b20,
            bs_temp_effect_particle_get_save_size(Ptr) -> u16
        ),
        entry!(0x0068_9cb0, bs_temp_effect_particle_save_game(Ptr)),
        entry!(0x0068_9f80, bs_temp_effect_particle_load_game(Ptr) -> u8),
        entry!(
            0x0068_a600,
            bs_temp_effect_particle_restart_impact_sounds(Ptr)
        ),
        entry!(0x0068_a8f0, fn_0068a8f0(Ptr, u32, u32, Ptr)),
    ]
}
