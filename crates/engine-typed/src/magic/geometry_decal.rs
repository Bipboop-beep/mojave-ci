use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BSTempEffectGeometryDecal` (Xbox PDB), 0x64 bytes on both builds (the
    /// scalar deleting destructor frees 0x64); the fields after the
    /// `BSTempEffect` base (+0x00..+0x18) the unit's code uses.
    pub struct BSTempEffectGeometryDecal: 0x64 {
        /// `spDecalGeometry` (Xbox PDB): `NiPointer<NiTriBasedGeom>`.
        0x1C spDecalGeometry: u32,
        /// `pOldIndex` (Xbox PDB): `u16*`.
        0x24 pOldIndex: u32,
        /// `bFinished` (Xbox PDB).
        0x28 bFinished: u8,
        /// `spTargetGeom` (Xbox PDB): `NiPointer<NiTriBasedGeom>`.
        0x2C spTargetGeom: u32,
        /// `spParent` (Xbox PDB): `NiPointer<NiNode>`.
        0x30 spParent: u32,
        /// `spDecalParent` (Xbox PDB): `NiPointer<NiNode>`.
        0x34 spDecalParent: u32,
        /// `fScale` (Xbox PDB).
        0x50 fScale: u32,
        /// `fRotation` (Xbox PDB).
        0x54 fRotation: u32,
        /// `pTextureSet` (Xbox PDB): `BGSTextureSet*`.
        0x58 pTextureSet: u32,
        /// `iNumVerts` (Xbox PDB).
        0x5C iNumVerts: u32,
        /// `iBodyParts` (Xbox PDB).
        0x60 iBodyParts: u32,
    }
}

/// `BSTempEffectGeometryDecal`'s vtable (RTTI `.?AVBSTempEffectGeometryDecal@@`).
const GEOMETRY_DECAL_VTABLE: u32 = 0x0106_99bc;
/// `006815c0` (no stack word): run on the point members before they are set.
const LOCAL_INIT_006815C0: u32 = 0x0068_15c0;
/// The `TESSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const REPORT_FLAG_OWNER: u32 = 0x011d_e4e8;
/// The form's text slot (+0x130) the reports print.
const SLOT_FORM_TEXT: u32 = 0x130;
/// `005b5e40` (cdecl, a format and its words): prints a warning.
const PRINT_WARNING_005B5E40: u32 = 0x005b_5e40;
/// The source file name the reports give.
const SOURCE_FILE_NAME: u32 = 0x0106_9ba0;
/// `"GetSaveSize(): %-5i for form %08X %s with flags %08X ending at line %i in file %s"`.
pub(crate) const SIZE_REPORT_FORM: u32 = 0x0101_2cb0;
/// `"GetSaveSize(): %-5i ending at line %i in file %s"`.
pub(crate) const SIZE_REPORT: u32 = 0x0101_2c78;
/// `"SaveGame(): %-5i for form %08X %s with flags %08X ending at line %i in file %s"`.
pub(crate) const SAVE_REPORT_FORM: u32 = 0x0101_53a0;
/// `"SaveGame(): %-5i ending at line %i in file %s"`.
pub(crate) const SAVE_REPORT: u32 = 0x0101_536c;
/// `"SAVELOAD: Save Game Block in file %s on line %i is greater than maximum short size"`.
const BLOCK_TOO_LARGE: u32 = 0x0101_5318;
/// The load warnings: a wrong block header, an overrun and an underrun,
/// each with the loading form (`_FORM`) or with the current version.
const BAD_HEADER_FORM: u32 = 0x0101_5718;
const BAD_HEADER: u32 = 0x0101_56a8;
const OVERRUN_FORM: u32 = 0x0101_5588;
const UNDERRUN_FORM: u32 = 0x0101_5500;
const OVERRUN: u32 = 0x0101_54a0;
const UNDERRUN: u32 = 0x0101_5440;
/// `'KOLB'` as a word: the block header the save writes.
pub(crate) const BLOCK_TAG: u32 = 0x424c_4f4b;
/// The comparison constants of [`fn_00683a70`]: 0.0 and 1.0 (`double`) for
/// the first two coordinates, about 0.1 (`double`) for the third.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const DEPTH_LIMIT: u32 = 0x0101_ffa0;

// Typed from 00683900
/// The `BSTempEffectGeometryDecal` constructor (unnamed in the engine map;
/// `thiscall`, 13 words, `RET 0x34`): the `BSTempEffect` constructor with
/// the cell and lifetime, the class's vtable, the four smart pointers
/// (+0x1C, +0x2C, +0x30, +0x34) constructed with 0, `006815c0` on the two
/// points (+0x38, +0x44), `bFinished` 0, `spDecalGeometry` set to 0,
/// `pOldIndex` 0, `spTargetGeom` set to `target`, `spParent` to its parent
/// (`009611e0`), the origin and vector words copied, `fScale` and
/// `fRotation` (`FLD`/`FSTP`), `iBodyParts`, `iNumVerts` 0 and
/// `pTextureSet` from the creation data's +0x30. `pDecalData` is not
/// written. Returns `this`.
pub fn fn_00683900(
    e: &mut Engine,
    this: Ptr<BSTempEffectGeometryDecal>,
    cell: u32,
    lifetime: f32,
    creation_data: u32,
    target: u32,
    origin_x: u32,
    origin_y: u32,
    origin_z: u32,
    vector_x: u32,
    vector_y: u32,
    vector_z: u32,
    scale: f32,
    rotation: f32,
    body_parts: u32,
) -> Ptr<BSTempEffectGeometryDecal> {
    let origin = [origin_x, origin_y, origin_z];
    let vector = [vector_x, vector_y, vector_z];
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(
            e,
            crate::word_as(base),
            crate::word_as(cell),
            crate::word_as(x87_quiet_bits(lifetime.to_bits()))
        )
    );
    e.mem.set_u32(base, GEOMETRY_DECAL_VTABLE);
    for offset in [0x1cu32, 0x2c, 0x30, 0x34] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x38));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x44));
    e.set(this, BSTempEffectGeometryDecal::bFinished, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x1c), crate::word_as(0u32))
    );
    e.set(this, BSTempEffectGeometryDecal::pOldIndex, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x2c),
            crate::word_as(target)
        )
    );
    let parent = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x30),
            crate::word_as(parent)
        )
    );
    for (i, word) in (0u32..).zip(origin) {
        e.mem.set_u32(base + 0x38 + 4 * i, word);
    }
    for (i, word) in (0u32..).zip(vector) {
        e.mem.set_u32(base + 0x44 + 4 * i, word);
    }
    e.set(
        this,
        BSTempEffectGeometryDecal::fScale,
        x87_quiet_bits(scale.to_bits()),
    );
    e.set(
        this,
        BSTempEffectGeometryDecal::fRotation,
        x87_quiet_bits(rotation.to_bits()),
    );
    e.set(this, BSTempEffectGeometryDecal::iBodyParts, body_parts);
    e.set(this, BSTempEffectGeometryDecal::iNumVerts, 0);
    let texture_set = e.mem.u32(creation_data.wrapping_add(0x30));
    e.set(this, BSTempEffectGeometryDecal::pTextureSet, texture_set);
    this
}

// Typed from 00683a70
/// Unnamed (`thiscall`, `RET 0x18`; `this` is not read): whether triangle
/// `triangle` reaches the decal's unit square. Each of its three corners
/// is an index (`indices[triangle + i]` for strips, else
/// `indices[3*triangle + i]`, plus `base`, as a `u16`, then through `remap`
/// when it is given) into the 12-byte `points`. A corner's `x` below 0.0
/// sets bit 1, above 1.0 bit 2, else counts as inside; `y` likewise bits 4
/// and 8; `z` above about 0.1 sets bit 0x10 and also counts. Three counts
/// on one corner answer true at once; after the corners, true when (bits
/// 1 and 2, or 4 and 8) and 0x10 are set. Comparisons are ordered (NaN
/// sets nothing).
pub fn fn_00683a70(
    e: &mut Engine,
    _unused_this: Ptr,
    triangle: u32,
    base: u32,
    strips: u32,
    indices: u32,
    points: u32,
    remap: u32,
) -> bool {
    let zero: f64 = e.global(ZERO_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    let depth: f64 = e.global(DEPTH_LIMIT);
    let mut flags: u32 = 0;
    for corner in 0..3u32 {
        let mut count: u32 = 0;
        let slot = if strips as u8 != 0 {
            triangle.wrapping_add(corner)
        } else {
            triangle.wrapping_mul(3).wrapping_add(corner)
        };
        let mut index = e
            .mem
            .u16(indices.wrapping_add(slot.wrapping_mul(2)))
            .wrapping_add(base as u16);
        if remap != 0 {
            index = e.mem.u16(remap.wrapping_add(u32::from(index) * 2));
        }
        let point = points.wrapping_add(u32::from(index) * 0xc);
        let x = x87_load32(e.mem.u32(point));
        if x < zero {
            flags |= 1;
        } else if x > one {
            flags |= 2;
        } else {
            count += 1;
        }
        let y = x87_load32(e.mem.u32(point + 4));
        if y < zero {
            flags |= 4;
        } else if y > one {
            flags |= 8;
        } else {
            count += 1;
        }
        let z = x87_load32(e.mem.u32(point + 8));
        if z > depth {
            flags |= 0x10;
            count += 1;
        }
        if count == 3 {
            return true;
        }
    }
    (flags & 3 == 3 || flags & 0xc == 0xc) && flags & 0x10 != 0
}

/// The report flag (`00408d60` on `011de4e8`, a byte at the address it
/// returns); shared with the other temp effects' save code.
pub(crate) fn report_flag(e: &mut Engine) -> bool {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(REPORT_FLAG_OWNER))
    )
    .into_ret()
    .u32();
    e.mem.u8(at) != 0
}

/// The save reports' tail (`Error`): with a record of the form being saved
/// (`004fd3e0`), its id, text, flags, the line and the file; without, only
/// the line and the file.
pub(crate) fn save_report(
    e: &mut Engine,
    with_form: u32,
    plain: u32,
    size: u32,
    line: u32,
    file: u32,
) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    let record = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(game))
    )
    .into_ret()
    .u32();
    if record != 0 {
        let id = e.mem.u32(record);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let flags = e.mem.u32(record + 5);
        let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words with_form, size, id, text, flags, line, file);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words plain, size, line, file);
    }
}

/// `TESSaveLoadGame::UseSaveGameBlocks` on the singleton.
pub(crate) fn uses_blocks(e: &mut Engine) -> bool {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(game)
        )
    )
    .into_ret()
    .bool()
}

/// The save buffer's position (`00825c00` on the singleton).
pub(crate) fn buffer_position(e: &mut Engine) -> u32 {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(game))
    )
    .into_ret()
    .u32()
}

/// `008579b0` / `008579e0` on the singleton.
pub(crate) fn save_bytes(e: &mut Engine, data: u32, size: u32) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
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
pub(crate) fn load_bytes(e: &mut Engine, data: u32, size: u32) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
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
pub(crate) fn save_block_begin(e: &mut Engine, tag_local: u32, size_local: u32) -> u32 {
    e.mem.set_u32(tag_local, BLOCK_TAG);
    save_bytes(e, tag_local, 4);
    let placeholder = buffer_position(e);
    save_bytes(e, size_local, 2);
    placeholder
}

/// The end of a saved block: a warning (`line`, `file`) when more than
/// 0xFFFF bytes follow the placeholder, then the placeholder becomes the
/// difference (as a `u16`).
pub(crate) fn save_block_end(e: &mut Engine, placeholder: u32, line: u32, file: u32) {
    let now = buffer_position(e);
    if now > placeholder.wrapping_add(0xffff) {
        e.call(PRINT_WARNING_005B5E40, &args![BLOCK_TOO_LARGE, file, line]);
    }
    e.mem
        .set_u16(placeholder, now.wrapping_sub(placeholder) as u16);
}

/// The wrong-header warning of a loaded block: with a record of the form
/// being loaded (`004fd3c0`), its id, text, version byte and flags;
/// without, the current version byte.
pub(crate) fn load_bad_header(e: &mut Engine, line: u32, file: u32) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    let record = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(game))
    )
    .into_ret()
    .u32();
    if record != 0 {
        let id = e.mem.u32(record);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let flags = e.mem.u32(record + 5);
        let version = u32::from(e.mem.u8(record + 9));
        let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
        let id = e.mem.u32(record);
        e.call(
            PRINT_WARNING_005B5E40,
            &args![BAD_HEADER_FORM, file, line, id, text, version, flags],
        );
    } else {
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        let version = u32::from(
            typed_call!(
                crate::ai::FAMILY,
                0x008d_f040,
                crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
            )
            .into_ret()
            .u8(),
        );
        e.call(
            PRINT_WARNING_005B5E40,
            &args![BAD_HEADER, file, line, version],
        );
    }
}

/// The end of a loaded block: the position now against the kept `start`
/// plus the block's `size`; an overrun (now past the end) or underrun (now
/// short of it) warns with that many bytes. The record of the form being
/// loaded and its form are fetched before the comparison.
pub(crate) fn load_block_end(e: &mut Engine, start: u32, size: u16, line: u32, file: u32) {
    let now = buffer_position(e);
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    let record = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(game))
    )
    .into_ret()
    .u32();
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
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        if now != end {
            let flags = e.mem.u32(record + 5);
            let version = u32::from(e.mem.u8(record + 9));
            let text = e.vcall(form, SLOT_FORM_TEXT, &args![]).u32();
            let id = e.mem.u32(record);
            e.call(
                PRINT_WARNING_005B5E40,
                &args![format, difference, file, line, id, text, version, flags],
            );
        }
    } else if now != end {
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        let version = u32::from(
            typed_call!(
                crate::ai::FAMILY,
                0x008d_f040,
                crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
            )
            .into_ret()
            .u8(),
        );
        e.call(
            PRINT_WARNING_005B5E40,
            &args![format, difference, file, line, version],
        );
    }
}

// Typed from 00688a10
/// `BSTempEffectGeometryDecal::GetSaveSize` (engine map): 6 (a 4-byte
/// block header and a 2-byte block size) when the save uses blocks, else
/// 0, as a `u16`. With the report flag set it reports the size (`Error`,
/// line 0x72F) with the record of the form being saved when there is one.
pub fn bs_temp_effect_geometry_decal_get_save_size(e: &mut Engine, _this: Ptr) -> u16 {
    let mut size: u16 = 0;
    let start = size;
    if uses_blocks(e) {
        size += 4;
        size += 2;
    }
    if report_flag(e) {
        let difference = (i32::from(size) - i32::from(start)) as u32;
        save_report(
            e,
            SIZE_REPORT_FORM,
            SIZE_REPORT,
            difference,
            0x72f,
            SOURCE_FILE_NAME,
        );
    }
    size
}

// Typed from 00688b00
/// `BSTempEffectGeometryDecal::SaveGame` (engine map): with the save using
/// blocks, writes the block header `'KOLB'` and a 2-byte size placeholder
/// (its buffer position kept); with the report flag set, reports the bytes
/// written since the start (line 0x783); with blocks, when more than
/// 0xFFFF bytes follow the placeholder it warns, and the placeholder
/// becomes the difference (as a `u16`). The decal writes nothing else.
pub fn bs_temp_effect_geometry_decal_save_game(e: &mut Engine, _this: Ptr) {
    e.with_stack(8, |e, locals| {
        // The 2-byte size (EBP-8) and the header word (EBP-0x10).
        let size_local = locals.addr();
        let tag_local = locals.addr() + 4;
        let mut placeholder: u32 = 0;
        let mut start = buffer_position(e);
        if report_flag(e) {
            start = buffer_position(e);
        }
        if uses_blocks(e) {
            placeholder = save_block_begin(e, tag_local, size_local);
        }
        if report_flag(e) {
            let end = buffer_position(e);
            save_report(
                e,
                SAVE_REPORT_FORM,
                SAVE_REPORT,
                end.wrapping_sub(start),
                0x783,
                SOURCE_FILE_NAME,
            );
        }
        if uses_blocks(e) {
            save_block_end(e, placeholder, 0x783, SOURCE_FILE_NAME);
        }
    });
}

// Typed from 00688c90
/// `BSTempEffectGeometryDecal::LoadGame` (engine map): with the save using
/// blocks, reads the 4-byte block header (warning, line 0x78C, when it is
/// not `'KOLB'`), keeps the buffer position and reads the 2-byte block
/// size; with blocks, compares the position now with the kept position
/// plus the size and warns of an overrun (now past the end) or an underrun
/// (now short of it) by that many bytes (line 0x838). The record of the
/// form being loaded (`004fd3c0`) is looked up anew for each part, as the
/// exe does. Always true.
pub fn bs_temp_effect_geometry_decal_load_game(e: &mut Engine, _this: Ptr) -> bool {
    e.with_stack(8, |e, locals| {
        let size_local = locals.addr();
        let tag_local = locals.addr() + 4;
        let mut start: u32 = 0;
        if uses_blocks(e) {
            load_bytes(e, tag_local, 4);
            if e.mem.u32(tag_local) != BLOCK_TAG {
                load_bad_header(e, 0x78c, SOURCE_FILE_NAME);
            }
            start = buffer_position(e);
            load_bytes(e, size_local, 2);
        }
        if uses_blocks(e) {
            let size = e.mem.u16(size_local);
            load_block_end(e, start, size, 0x838, SOURCE_FILE_NAME);
        }
    });
    true
}
const TEXTURE_SET_SLOT_90: u32 = 0x90;
const KIND_011F444C: u32 = 0x011f_444c;
const SHAPE_SLOT_BC: u32 = 0xbc;

// Typed from 00687d90
/// Unnamed (`thiscall`, nine words, `RET 0x24`): builds the skinned decal
/// geometry. A new `NiTriShape` (0xC4 bytes; `vertex_count`, `vertices`,
/// `normals`, four zeros, `index_count / 3` triangles, `triangles`) named
/// with the word `00688460` answers, gets a new shader property (0xD4
/// bytes, `00bb4080`; `004ee4b0(1.0)`) whose +0x7C pointer takes the
/// texture set's (+0x58) texture (slot +0x90 of its +0x30 object with 0)
/// when `0043b300` accepts it. The source's skin (`0043fad0`) gives the
/// bone count (`008041a0` of its `005585e0` object); new skin data (0x48
/// bytes, `00a854c0` with the count, `bone_data`, `0048d150` of that
/// object and the vertices) and a copy of the bone array (`00825c00`). The
/// partitions are the `list`'s count, or one per set bit 1..14 of
/// `iBodyParts` (+0x60), each `{1, 1, part}` with the part from `parts`
/// when given, else the bit number. A `BSDismemberSkinInstance` (0x40
/// bytes) is made of them; with `list` it takes the list as its partition,
/// otherwise a new skin partition (0x10 bytes) made from the shape's data
/// (`00a84980`, 0x12, 4, 1); when that fails both are deleted (slot 0 with
/// 1) and the shape keeps no skin. The shape copies the target's
/// translation, rotation, scale, world position, world transform and the
/// `008d01e0` value, runs slot +0xBC, updates its properties and is
/// prepared (`BSShaderManager::PrepareObject` with 0, 0); it becomes
/// `spDecalGeometry` and `pGeometry` the target.
#[allow(clippy::too_many_arguments)]
pub fn fn_00687d90(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    vertex_count: u16,
    index_count: u16,
    vertices: u32,
    normals: u32,
    triangles: u32,
    bone_data: u32,
    list: u32,
    parts: u32,
) {
    let base = this.addr();
    // The frame: the texture pointer (EBP-0x6C) and the bit list (EBP-0x50, 15 words).
    e.with_stack(0x40, |e, bits| {
        e.with_stack(4, |e, texture_pointer| {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0xc4u32))
            )
            .into_ret()
            .u32();
            let shape = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a7_4410,
                    crate::nimain::tri_shape::construct_from_arrays(
                        e,
                        crate::word_as(block),
                        crate::word_as(u32::from(vertex_count)),
                        crate::word_as(vertices),
                        crate::word_as(normals),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(u32::from(index_count) / 3),
                        crate::word_as(triangles)
                    )
                )
                .addr()
            } else {
                0
            };
            let name = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0068_8460,
                crate::magic::fields::bstempeffectgeometrydecal_read_transient_name_word(e)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b950,
                crate::nimain::object_net::set_name(e, crate::word_as(shape), crate::word_as(name))
            );
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0xd4u32))
            )
            .into_ret()
            .u32();
            let property = if block != 0 {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00bb_4080,
                    crate::shader::tree_property::construct_billboard(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9410,
                crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    crate::word_as(shape),
                    crate::word_as(property)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004e_e4b0,
                crate::dispatch::decal_node::set_property_float(
                    e,
                    crate::word_as(property),
                    crate::word_as(x87_store32(1.0))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(texture_pointer),
                    crate::word_as(0u32)
                )
            );
            let texture_set = e.mem.u32(base + 0x58);
            e.vcall(
                texture_set.wrapping_add(0x30),
                TEXTURE_SET_SLOT_90,
                &args![0u32, texture_pointer],
            );
            let texture = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, texture_pointer)
            );
            if typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(
                    e,
                    crate::word_as(KIND_011F444C),
                    crate::word_as(texture)
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(property + 0x7c),
                        crate::word_as(texture)
                    )
                );
            }
            let skin = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fad0,
                crate::cell_refs::operations::ni_pointer_address_of_offset(
                    e,
                    crate::word_as(source)
                )
            )
            .addr();
            let skin_object = typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(skin))
            )
            .into_ret()
            .u32();
            let bone_count = typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(skin_object))
            )
            .into_ret()
            .u32();
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x48u32))
            )
            .into_ret()
            .u32();
            let skin_data = if block != 0 {
                let skin_object = typed_call!(
                    crate::scene::FAMILY,
                    0x0055_85e0,
                    crate::scene::frame::held_at_8(e, crate::word_as(skin))
                )
                .into_ret()
                .u32();
                let root = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_d150,
                    crate::animation::transform::rotate_of(e, crate::word_as(skin_object))
                )
                .addr();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a8_54c0,
                    crate::dispatch::runtime_objects::ni_skin_data_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(bone_count),
                        crate::word_as(bone_data),
                        crate::word_as(root),
                        crate::word_as(vertices)
                    )
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            let bones_source = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(skin))
            )
            .into_ret()
            .u32();
            let bones = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(
                    e,
                    crate::word_as(bone_count.checked_mul(4).unwrap_or(u32::MAX))
                )
            )
            .into_ret()
            .u32();
            let mut i: i32 = 0;
            while i < bone_count as i32 {
                let word = e.mem.u32(bones_source.wrapping_add((i as u32) * 4));
                e.mem.set_u32(bones.wrapping_add((i as u32) * 4), word);
                i += 1;
            }
            let mut count: u32 = 0;
            if list != 0 {
                count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            } else {
                let mut bit: u32 = 2;
                for number in 0..0xfu32 {
                    if e.mem.u32(base + 0x60) & bit != 0 {
                        e.mem
                            .set_u32(bits.addr().wrapping_add(count.wrapping_mul(4)), number);
                        count = count.wrapping_add(1);
                    }
                    bit <<= 1;
                }
            }
            let partitions = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(
                    e,
                    crate::word_as(count.checked_mul(4).unwrap_or(u32::MAX))
                )
            )
            .into_ret()
            .u32();
            let mut i: i32 = 0;
            while i < count as i32 {
                let entry = partitions.wrapping_add((i as u32) * 4);
                e.mem.set_u8(entry, 1);
                e.mem.set_u8(entry + 1, 1);
                let part = if parts != 0 {
                    e.mem.u16(parts.wrapping_add((i as u32) * 2))
                } else {
                    e.mem.u16(bits.addr().wrapping_add((i as u32) * 4))
                };
                e.mem.set_u16(entry + 2, part);
                i += 1;
            }
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x40u32))
            )
            .into_ret()
            .u32();
            let instance = if block != 0 {
                let root = typed_call!(
                    crate::facegen::FAMILY,
                    0x0044_edb0,
                    crate::facegen::keyframe::word_at_10(e, crate::word_as(skin))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_8470,
                    crate::magic::operations::bs_dismember_skin_instance_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(block)),
                        crate::word_as(skin_data),
                        crate::word_as(root),
                        crate::word_as(bones),
                        crate::word_as(partitions),
                        crate::word_as(count)
                    )
                )
                .into_ret()
                .ptr::<()>()
                .addr()
            } else {
                0
            };
            if list != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_ddc0,
                    crate::cell_refs::components::ni_pointer_call_member_offset(
                        e,
                        crate::word_as(instance),
                        crate::word_as(list)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_dde0,
                    crate::cell_refs::components::ni_pointer_call_member_offset_2(
                        e,
                        crate::word_as(shape),
                        crate::word_as(instance)
                    )
                );
            } else {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
                )
                .into_ret()
                .u32();
                let partition = if block != 0 {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a8_1f90,
                        crate::nimain::skin_partition::construct(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                let data = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_95f0,
                    crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                        e,
                        crate::word_as(shape)
                    )
                )
                .addr();
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a8_4980,
                    crate::dispatch::unplaced_b_g2::skin_partition_make_partitions(
                        e,
                        crate::word_as(partition),
                        crate::word_as(data),
                        crate::word_as(skin_data),
                        crate::word_as(0x12u32),
                        crate::word_as(4u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_ddc0,
                        crate::cell_refs::components::ni_pointer_call_member_offset(
                            e,
                            crate::word_as(instance),
                            crate::word_as(partition)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_dde0,
                        crate::cell_refs::components::ni_pointer_call_member_offset_2(
                            e,
                            crate::word_as(shape),
                            crate::word_as(instance)
                        )
                    );
                } else {
                    if partition != 0 {
                        e.vcall(partition, 0, &args![1u32]);
                    }
                    if instance != 0 {
                        e.vcall(instance, 0, &args![1u32]);
                    }
                }
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let translation = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(
                    e,
                    crate::word_as(target)
                )
            )
            .addr();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(shape),
                    crate::word_as(translation)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let rotation = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(shape),
                    crate::word_as(rotation)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let scale = typed_call!(
                crate::ai::FAMILY,
                0x009c_dae0,
                crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .f64();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(
                    e,
                    crate::word_as(shape),
                    crate::word_as(x87_store32(scale))
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x004f_00e0,
                crate::animation::bip::copy_bip_point(
                    e,
                    crate::word_as(shape),
                    crate::word_as(position)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            e.inline_helper()
                .call(0x0068_8430, &args![shape, transform]);
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let value = typed_call!(
                crate::ai::FAMILY,
                0x008d_01e0,
                crate::ai::run_008cfbc0::speed(e, crate::word_as(target))
            )
            .into_ret()
            .f64();
            typed_call!(
                crate::sky::FAMILY,
                0x0064_27a0,
                crate::sky::unplaced_a_009::set_billboard_radius(
                    e,
                    crate::word_as(shape),
                    crate::word_as(x87_store32(value))
                )
            );
            e.vcall(shape, SHAPE_SLOT_BC, &args![]);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(shape))
            );
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_7e30,
                crate::shader::manager::prepare_object(
                    e,
                    crate::word_as(shape),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0x1c),
                    crate::word_as(shape)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            e.mem.set_u32(base + 0x20, target);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(texture_pointer))
            );
        });
    });
}
const DISMEMBER_SKIN_INSTANCE_RTTI: u32 = 0x011f_49d8;
const MATRIX_ANGLE_004A0C90: u32 = 0x004a_0c90;
const EH_VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;
const PARTITION_CONSTRUCT_00A81BA0: u32 = 0x00a8_1ba0;
const PARTITION_DESTRUCT_00A81BD0: u32 = 0x00a8_1bd0;
const BONE_CONSTRUCT_00A84C90: u32 = 0x00a8_4c90;
const WEIGHT_CONSTRUCT_00A84C60: u32 = 0x00a8_4c60;
const POINT_ZERO: u32 = 0x011f_426c;
const HALF_DOUBLE: u32 = 0x0101_1588;
const TWO_FIFTY_SIX: u32 = 0x0102_31d8;
const DEBUG_BREAK: u32 = 0x00fd_f0c8;

/// `MemoryManager` allocation of `count * size` bytes with the compiler's
/// overflow check (0xFFFFFFFF on overflow).
fn allocate_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.checked_mul(size).unwrap_or(u32::MAX);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32()
}

/// An array of `count` 12-byte points, each run through `006815c0`
/// (`00401050`), or null when the allocation fails.
fn allocate_points(e: &mut Engine, count: u32) -> u32 {
    let block = allocate_array(e, count, 0xc);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(block),
            crate::word_as(0xcu32),
            crate::word_as(count),
            crate::word_as(LOCAL_INIT_006815C0)
        )
    );
    block
}

/// An array of `count` 8-byte bone weights (`00a84c60` on each through
/// `00401050`), or null when the allocation fails.
fn allocate_weights(e: &mut Engine, count: u32) -> u32 {
    let block = allocate_array(e, count, 8);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(block),
            crate::word_as(8u32),
            crate::word_as(count),
            crate::word_as(WEIGHT_CONSTRUCT_00A84C60)
        )
    );
    block
}

/// A partition's body part number as the builds reduce it: above 1000 the
/// thousands, above 100 the part minus hundreds until at most 100.
fn reduce_body_part(mut part: u16) -> u16 {
    if part > 1000 {
        part /= 1000;
    } else if part > 100 {
        while part > 100 {
            part -= 100;
        }
    }
    part
}

/// The three words of a 12-byte point.
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 00685ef0
/// Unnamed (the dismembered decal's build, `thiscall`): nothing without
/// `iBodyParts` (+0x60), without a `BSDismemberSkinInstance` skin on the
/// target (`0045bad0` with its RTTI `011f49d8`), without bone data
/// (`008d6f30`, its +0x44) or when no partition is both enabled and of a
/// body part in `iBodyParts` (bit `part + 1`, the part reduced below 100).
/// Otherwise the target's vertices are deformed by the skin
/// ([`fn_00687d40`]) and projected into the decal's space (through the
/// target's inverse world rotation, the decal's rotation and its vector's
/// rotation): each vertex gets `(x / fScale + 0.5, y / fScale + 0.5,
/// (1 - max(0, normal . vector))^10 * (1 - |z| / 256))`. Every triangle
/// of each enabled partition that [`fn_00683a70`] keeps is copied, with
/// new vertex numbers (the global remap and each partition's own), its
/// bone weights and indices; strips alternate their winding. The kept
/// partitions become a new skin partition (`00a81f90`, [`fn_00685e60`]),
/// and, with kept vertices, the decal geometry is built
/// ([`fn_00687d90`]) from the kept positions, the projected values, the
/// triangles and the bones' weights of the kept vertices, and
/// `iNumVerts` (+0x5C) is their count; without kept vertices the bones'
/// weight arrays are freed. The work arrays are freed.
pub fn fn_00685ef0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x60) == 0 {
        return;
    }
    // The frame below EBP: `local(n)` is EBP - n.
    e.with_stack(0x3c0, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x3c0 - offset;
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let skin = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
        )
        .addr();
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(
                e,
                crate::word_as(DISMEMBER_SKIN_INSTANCE_RTTI),
                crate::word_as(skin)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            return;
        }
        let dismember = skin;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let part_count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, controller));
        // The decal's projection: m1 (EBP-0x54) from the vector's rotation
        // and the decal's rotation, the target's inverse rotation
        // (EBP-0x17C), the vector in the target's space (EBP-0xC4), the
        // target's transform with the origin as translation (EBP-0x144).
        let projection = local(0x54);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, projection));
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        for i in 0..9 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(local(0xfc) + 4 * i, word);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(local(0xfc)),
                crate::word_as(local(0x17c))
            )
        );
        let vector = local(0xc4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        let moved = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(local(0x17c)),
                crate::word_as(local(0x264)),
                crate::word_as(base + 0x44)
            )
        )
        .addr();
        copy_point(e, moved, vector);
        let spin = local(0x80);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        let rotation = x87_quiet_bits(e.mem.u32(base + 0x54));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(spin),
                crate::word_as(rotation)
            )
        );
        let facing = typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b600,
            crate::geometry::utilities::rotation(
                e,
                crate::word_as(local(0x288)),
                crate::word_as(e.mem.u32(base + 0x44)),
                crate::word_as(e.mem.u32(base + 0x48)),
                crate::word_as(e.mem.u32(base + 0x4c))
            )
        )
        .addr();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(spin),
                crate::word_as(local(0x2ac)),
                crate::word_as(facing)
            )
        )
        .addr();
        for i in 0..9 {
            let word = e.mem.u32(product + 4 * i);
            e.mem.set_u32(projection + 4 * i, word);
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let transform = local(0x144);
        for i in 0..13 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(transform + 4 * i, word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_78c0,
            crate::cell_refs::tes::fn_004578c0(
                e,
                crate::word_as(transform + 0x24),
                crate::word_as(base + 0x38)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let source_bones = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        if source_bones == 0 || e.mem.u32(source_bones + 0x44) == 0 {
            return;
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        let vertex_count = u32::from(
            typed_call!(
                crate::forms::FAMILY,
                0x004a_8ae0,
                crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
            )
            .into_ret()
            .u16(),
        );
        let mut kept_triangles: u16 = 0;
        let mut any = false;
        let mut used: u32 = 0;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let parts = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, controller));
        // The exe computes the first partition's strip flag here; it is
        // set again for each partition before it is read.
        let _ = e.mem.u16(parts + 0x22);
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                any = true;
                kept_triangles = kept_triangles.wrapping_add(e.mem.u16(parts + i * 0x2c + 0x1e));
                used += 1;
            }
            index += 1;
        }
        if !any {
            return;
        }
        let index_total = u32::from(kept_triangles) * 3;
        let out_triangles = allocate_array(e, index_total, 2);
        let remap = allocate_array(e, vertex_count, 4);
        let part_triangles = allocate_array(e, index_total, 2);
        let part_vertex_map = allocate_array(e, vertex_count, 2);
        let part_remap = allocate_array(e, vertex_count, 4);
        let part_limit = part_count;
        let part_list = allocate_array(e, part_count, 2);
        let weights = allocate_array(e, vertex_count << 2, 4);
        let bone_indices = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(vertex_count << 2))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(remap),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(vertex_count << 2)
            )
        );
        // The new partitions: a count word, then `used` 0x2C-byte partitions.
        let bytes = used
            .checked_mul(0x2c)
            .unwrap_or(u32::MAX)
            .checked_add(4)
            .unwrap_or(u32::MAX);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .into_ret()
        .u32();
        let partitions = if block != 0 {
            e.mem.set_u32(block, used);
            e.call(
                EH_VECTOR_CONSTRUCT_00EC782F,
                &args![
                    block + 4,
                    0x2cu32,
                    used,
                    PARTITION_CONSTRUCT_00A81BA0,
                    PARTITION_DESTRUCT_00A81BD0
                ],
            );
            block + 4
        } else {
            0
        };
        let projected = allocate_points(e, vertex_count);
        let positions = allocate_points(e, vertex_count);
        let normals = allocate_points(e, vertex_count);
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        typed_call!(
            crate::magic::FAMILY,
            0x0068_7d40,
            crate::magic::components::pack_skinned_positions(
                e,
                crate::word_as(Ptr::<()>::new(skin)),
                crate::word_as(data),
                crate::word_as(positions),
                crate::word_as(normals),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0xcu32)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let bone_data = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let bone_count = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let block = allocate_array(e, bone_count, 0x4c);
        let new_bones = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x4cu32),
                    crate::word_as(bone_count),
                    crate::word_as(BONE_CONSTRUCT_00A84C90)
                )
            );
            block
        } else {
            0
        };
        let mut bone: i32 = 0;
        while bone < bone_count as i32 {
            let b = bone as u32;
            let to = new_bones.wrapping_add(b * 0x4c);
            for i in 0..13 {
                let word = e.mem.u32(bone_data.wrapping_add(b * 0x4c) + 4 * i);
                e.mem.set_u32(to + 4 * i, word);
            }
            let array = if b == 0 {
                allocate_weights(e, vertex_count << 2)
            } else {
                allocate_weights(e, vertex_count)
            };
            e.mem.set_u32(to + 0x44, array);
            bone += 1;
        }
        let local_vector = local(0xa4);
        copy_point(e, vector, local_vector);
        let point = local(0x28);
        let normal = local(0x8c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let outer = local(0x1bc);
        let inner = local(0x1b0);
        let half: f64 = e.global(HALF_DOUBLE);
        let two_fifty_six: f64 = e.global(TWO_FIFTY_SIX);
        let mut vertex: i32 = 0;
        while vertex < vertex_count as i32 {
            let v = vertex as u32;
            copy_point(e, POINT_ZERO, outer);
            copy_point(e, positions.wrapping_add(v * 0xc), point);
            copy_point(e, normals.wrapping_add(v * 0xc), normal);
            copy_point(e, POINT_ZERO, inner);
            let scale = x87_quiet_bits(e.mem.u32(transform + 0x30));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(point), crate::word_as(scale))
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(transform),
                    crate::word_as(transform + 0x24),
                    crate::word_as(1u32),
                    crate::word_as(point),
                    crate::word_as(inner)
                )
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(projection),
                    crate::word_as(POINT_ZERO),
                    crate::word_as(1u32),
                    crate::word_as(inner),
                    crate::word_as(outer)
                )
            );
            let to = projected.wrapping_add(v * 0xc);
            for k in 0..2 {
                let value = x87_add(
                    x87_div(
                        x87_load32(e.mem.u32(outer + 4 * k)),
                        x87_m32(e.mem.u32(base + 0x50)),
                    ),
                    half,
                );
                e.mem.set_u32(to + 4 * k, x87_store32(value));
            }
            let dot = e
                .call(0x004b_6190, &args![Ptr::<()>::new(local_vector), normal])
                .f32();
            let larger = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(dot.to_bits())
                )
            )
            .into_ret()
            .f64();
            let facing = x87_store32(x87_sub(1.0, larger));
            let power = f64::from(
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_5d20,
                    crate::magic::operations::bstempeffectgeometrydecal_query(
                        e,
                        crate::word_as(f32::from_bits(facing)),
                        crate::word_as(10i32)
                    )
                )
                .into_ret()
                .f32(),
            );
            let depth = x87_quiet_bits(e.mem.u32(outer + 8));
            let magnitude = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(depth))
            )
            .into_ret()
            .f64();
            let fade = x87_sub(1.0, x87_div(magnitude, two_fifty_six));
            e.mem.set_u32(to + 8, x87_store32(x87_mul(fade, power)));
            vertex += 1;
        }
        let mut out_count: u16 = 0;
        let mut new_count: u16 = 0;
        used = 0;
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled == 0
                || (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) == 0
            {
                index += 1;
                continue;
            }
            let source = parts + i * 0x2c;
            let triangle_count = e.mem.u16(source + 0x1e);
            let triangles = e.mem.u32(source + 0x14);
            let vertex_map = e.mem.u32(source + 0xc);
            let strips = e.mem.u16(source + 0x22) != 0;
            let mut part_index_count: u16 = 0;
            let mut part_vertex_count: u16 = 0;
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(part_remap),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(vertex_count << 2)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(weights),
                    crate::word_as(0u32),
                    crate::word_as((vertex_count << 2) << 2)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(bone_indices),
                    crate::word_as(0u32),
                    crate::word_as(vertex_count << 2)
                )
            );
            let mut flip = false;
            let mut position: u32 = 0;
            let mut triangle: i32 = 0;
            while triangle < i32::from(triangle_count) {
                let ok = true;
                let corner = |e: &mut Engine, k: u32| {
                    let slot = e.mem.u16(triangles.wrapping_add((position + k) * 2));
                    e.mem.u16(vertex_map.wrapping_add(u32::from(slot) * 2))
                };
                let a = corner(e, 0);
                let b = corner(e, 1);
                let c = corner(e, 2);
                if a != b && a != c && b != c {
                    let hit = typed_call!(
                        crate::magic::FAMILY,
                        0x0068_3a70,
                        crate::magic::geometry_decal::fn_00683a70(
                            e,
                            crate::word_as(this),
                            crate::word_as(triangle as u32),
                            crate::word_as(0),
                            crate::word_as(u32::from(strips)),
                            crate::word_as(triangles),
                            crate::word_as(projected),
                            crate::word_as(vertex_map)
                        )
                    )
                    .into_ret()
                    .bool();
                    if hit && ok {
                        let mut k: i32 = 0;
                        while k < 3 {
                            let slot = e.mem.u16(triangles.wrapping_add((position + k as u32) * 2));
                            let global =
                                u32::from(e.mem.u16(vertex_map.wrapping_add(u32::from(slot) * 2)));
                            let remapped = e.mem.u32(remap + global * 4);
                            if remapped == 0xffff_ffff {
                                e.mem.set_u32(remap + global * 4, u32::from(new_count));
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, new_count);
                                out_count = out_count.wrapping_add(1);
                                new_count = new_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(remap + global * 4);
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, word);
                                out_count = out_count.wrapping_add(1);
                            }
                            if e.mem.u32(part_remap + global * 4) == 0xffff_ffff {
                                let per_vertex = u32::from(e.mem.u16(source + 0x24));
                                let mut w: i32 = 0;
                                while w < per_vertex as i32 {
                                    let per_vertex = u32::from(e.mem.u16(source + 0x24));
                                    let from = u32::from(slot)
                                        .wrapping_mul(per_vertex)
                                        .wrapping_add(w as u32);
                                    let to = u32::from(part_vertex_count)
                                        .wrapping_mul(per_vertex)
                                        .wrapping_add(w as u32);
                                    let weight = x87_quiet_bits(
                                        e.mem.u32(e.mem.u32(source + 8).wrapping_add(from * 4)),
                                    );
                                    e.mem.set_u32(weights.wrapping_add(to * 4), weight);
                                    let bone_index =
                                        e.mem.u8(e.mem.u32(source + 0x10).wrapping_add(from));
                                    e.mem.set_u8(bone_indices.wrapping_add(to), bone_index);
                                    w += 1;
                                }
                                e.mem
                                    .set_u32(part_remap + global * 4, u32::from(part_vertex_count));
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    part_vertex_count,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                                let word = e.mem.u16(remap + global * 4);
                                e.mem.set_u16(
                                    part_vertex_map + u32::from(part_vertex_count) * 2,
                                    word,
                                );
                                part_vertex_count = part_vertex_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(part_remap + global * 4);
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    word,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                            }
                            k += 1;
                        }
                        if strips && flip {
                            for (array, count) in [
                                (out_triangles, out_count),
                                (part_triangles, part_index_count),
                            ] {
                                let last = array + u32::from(count) * 2;
                                let first = e.mem.u16(last - 6);
                                let third = e.mem.u16(last - 2);
                                e.mem.set_u16(last - 6, third);
                                e.mem.set_u16(last - 2, first);
                            }
                        }
                    }
                }
                if strips {
                    flip = !flip;
                    position += 1;
                } else {
                    position += 3;
                }
                triangle += 1;
            }
            if part_vertex_count > 0 {
                let to = partitions.wrapping_add(used * 0x2c);
                e.mem.set_u16(to + 0x1e, part_index_count / 3);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(part_index_count) << 1)
                    )
                )
                .addr();
                e.mem.set_u32(to + 0x14, block);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(part_triangles),
                        crate::word_as(u32::from(part_index_count) << 1)
                    )
                );
                e.mem.set_u16(to + 0x1c, part_vertex_count);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(part_vertex_count) << 1)
                    )
                )
                .addr();
                e.mem.set_u32(to + 0xc, block);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(part_vertex_map),
                        crate::word_as(u32::from(part_vertex_count) << 1)
                    )
                );
                let bones_used = e.mem.u16(source + 0x20);
                e.mem.set_u16(to + 0x20, bones_used);
                let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bones_used))
                )
                .addr();
                e.mem.set_u32(to + 4, block);
                let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                let bone_list = e.mem.u32(source + 4);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(block),
                        crate::word_as(bone_list),
                        crate::word_as(bones_used)
                    )
                );
                let per_vertex = e.mem.u16(source + 0x24);
                e.mem.set_u16(to + 0x24, per_vertex);
                let total =
                    u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(part_vertex_count));
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total << 2))
                )
                .addr();
                e.mem.set_u32(to + 8, block);
                let block = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total))
                )
                .addr();
                e.mem.set_u32(to + 0x10, block);
                let size = (u32::from(e.mem.u16(to + 0x24)) << 2)
                    .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                let weights_to = e.mem.u32(to + 8);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(weights_to),
                        crate::word_as(weights),
                        crate::word_as(size)
                    )
                );
                let size =
                    u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                let indices_to = e.mem.u32(to + 0x10);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(indices_to),
                        crate::word_as(bone_indices),
                        crate::word_as(size)
                    )
                );
                if used >= part_limit {
                    e.call(DEBUG_BREAK, &args![]);
                }
                e.mem.set_u16(part_list + used * 2, part);
                used += 1;
            }
            index += 1;
        }
        let mut partition = 0;
        if used as i32 > 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
            )
            .into_ret()
            .u32();
            partition = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_1f90,
                    crate::nimain::skin_partition::construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_5e60,
                crate::magic::lifecycle::bstempeffectgeometrydecal_initialize_field_c(
                    e,
                    crate::word_as(Ptr::<()>::new(partition)),
                    crate::word_as(partitions),
                    crate::word_as(used)
                )
            );
        }
        if new_count > 0 {
            let triangles_copy = allocate_array(e, u32::from(out_count), 2);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(triangles_copy),
                    crate::word_as(out_triangles),
                    crate::word_as(u32::from(out_count) << 1)
                )
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr();
            let source_positions =
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr();
            // The exe also takes the source's +0x24 array and never reads it.
            typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(data)
                )
            );
            let new_positions = allocate_points(e, u32::from(new_count));
            let new_projected = allocate_points(e, u32::from(new_count));
            let mut v: i32 = 0;
            while v < vertex_count as i32 {
                let remapped = e.mem.u32(remap + (v as u32) * 4);
                if remapped != 0xffff_ffff {
                    copy_point(
                        e,
                        source_positions.wrapping_add((v as u32) * 0xc),
                        new_positions.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                    copy_point(
                        e,
                        projected.wrapping_add((v as u32) * 0xc),
                        new_projected.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                }
                v += 1;
            }
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let b = bone as u32;
                let from = bone_data.wrapping_add(b * 0x4c);
                let to = new_bones.wrapping_add(b * 0x4c);
                let mut w: i32 = 0;
                while w < i32::from(e.mem.u16(from + 0x48)) {
                    let entry = e.mem.u32(from + 0x44).wrapping_add((w as u32) * 8);
                    let vertex = u32::from(e.mem.u16(entry));
                    if e.mem.u32(remap + vertex * 4) != 0xffff_ffff {
                        let slot = e
                            .mem
                            .u32(to + 0x44)
                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                        let word = e.mem.u16(remap + vertex * 4);
                        e.mem.set_u16(slot, word);
                        let entry = e.mem.u32(from + 0x44).wrapping_add((w as u32) * 8);
                        let slot = e
                            .mem
                            .u32(to + 0x44)
                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                        let weight = x87_quiet_bits(e.mem.u32(entry + 4));
                        e.mem.set_u32(slot + 4, weight);
                        let count = e.mem.u16(to + 0x48).wrapping_add(1);
                        e.mem.set_u16(to + 0x48, count);
                    }
                    w += 1;
                }
                let old = e.mem.u32(to + 0x44);
                let count = u32::from(e.mem.u16(to + 0x48));
                let array = allocate_weights(e, count);
                e.mem
                    .set_u32(new_bones.wrapping_add(b * 0x4c) + 0x44, array);
                let size = u32::from(e.mem.u16(to + 0x48)) << 3;
                let array = e.mem.u32(new_bones.wrapping_add(b * 0x4c) + 0x44);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(array),
                        crate::word_as(old),
                        crate::word_as(size)
                    )
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(old))
                );
                bone += 1;
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let (list, list_parts) = if partition != 0 {
                (partition, part_list)
            } else {
                (0, 0)
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_7d90,
                crate::magic::geometry_decal::fn_00687d90(
                    e,
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(new_count),
                    crate::word_as(out_count),
                    crate::word_as(new_positions),
                    crate::word_as(new_projected),
                    crate::word_as(triangles_copy),
                    crate::word_as(new_bones),
                    crate::word_as(list),
                    crate::word_as(list_parts)
                )
            );
            e.mem.set_u32(base + 0x5c, u32::from(new_count));
        } else {
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let slot = new_bones.wrapping_add((bone as u32) * 0x4c) + 0x44;
                let array = e.mem.u32(slot);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(array))
                );
                e.mem.set_u32(slot, 0);
                bone += 1;
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(new_bones))
            );
        }
        for block in [
            positions,
            normals,
            out_triangles,
            part_triangles,
            part_vertex_map,
            remap,
            part_remap,
            weights,
            bone_indices,
            projected,
            part_list,
        ] {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
        }
    });
}
const WEIGHT_CONSTRUCT_00685D40: u32 = 0x0068_5d40;
const SMALL_WEIGHT: u32 = 0x0103_0f28;

// Typed from 00683c10
/// Unnamed (the skinned decal's build from the geometry's data streams,
/// `thiscall`): as [`fn_00685ef0`], but the target's vertex data comes
/// from its streams: the data is locked (`00a67360(0)`, unlocked at the
/// end when that answered non-zero), five stream readers are set up
/// (`00a67410`, `00a675b0`, `00a67720(0)`, `00a674b0`, `00a67530`) and the
/// skin deforms through them (`00a85510`). Each vertex also gets its four
/// bone weights (`00685d70`; the fourth `1 - a - b - c`, 0 below about
/// 0.0001). Nothing is done without bone data. The partitions index the
/// vertices directly from a running base (each partition's vertex count,
/// +0x1C, added after it, enabled or not) and the first partition's strip
/// flag serves all of them. A kept vertex adds itself, with each non-zero
/// weight, to the new bone (the partition's bone list entry of its bone
/// index byte, read from the stream `00685e20`), and to the partition's
/// weights and bone indices. The kept positions come from the first
/// stream (`00534570`).
pub fn fn_00683c10(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x320, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x320 - offset;
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let skin = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
        )
        .addr();
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(
                e,
                crate::word_as(DISMEMBER_SKIN_INSTANCE_RTTI),
                crate::word_as(skin)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            return;
        }
        let dismember = skin;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let part_count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, controller));
        let projection = local(0x84);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, projection));
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        for i in 0..9 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(local(0x138) + 4 * i, word);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(local(0x138)),
                crate::word_as(local(0x1bc))
            )
        );
        let vector = local(0x108);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        let moved = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(local(0x1bc)),
                crate::word_as(local(0x2bc)),
                crate::word_as(base + 0x44)
            )
        )
        .addr();
        copy_point(e, moved, vector);
        let spin = local(0xbc);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        let rotation = x87_quiet_bits(e.mem.u32(base + 0x54));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(spin),
                crate::word_as(rotation)
            )
        );
        let facing = typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b600,
            crate::geometry::utilities::rotation(
                e,
                crate::word_as(local(0x2e0)),
                crate::word_as(e.mem.u32(base + 0x44)),
                crate::word_as(e.mem.u32(base + 0x48)),
                crate::word_as(e.mem.u32(base + 0x4c))
            )
        )
        .addr();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(spin),
                crate::word_as(local(0x304)),
                crate::word_as(facing)
            )
        )
        .addr();
        for i in 0..9 {
            let word = e.mem.u32(product + 4 * i);
            e.mem.set_u32(projection + 4 * i, word);
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let world = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let transform = local(0x184);
        for i in 0..13 {
            let word = e.mem.u32(world + 4 * i);
            e.mem.set_u32(transform + 4 * i, word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_78c0,
            crate::cell_refs::tes::fn_004578c0(
                e,
                crate::word_as(transform + 0x24),
                crate::word_as(base + 0x38)
            )
        );
        // The stream readers (12 bytes each).
        let positions_stream = local(0x2c);
        let normals_stream = local(0x44);
        let third_stream = local(0x98);
        let weights_stream = local(0x60);
        let bones_stream = local(0x20);
        for stream in [
            positions_stream,
            normals_stream,
            third_stream,
            weights_stream,
            bones_stream,
        ] {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4550,
                crate::cell_refs::tesland::fn_00534550(e, crate::word_as(stream))
            );
        }
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(target))
        )
        .addr();
        let partition_data = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32()
            == 0
        {
            return;
        }
        let vertex_count = u32::from(
            typed_call!(
                crate::forms::FAMILY,
                0x0047_d370,
                crate::forms::actor_base_data::level(e, crate::word_as(partition_data))
            )
            .into_ret()
            .u16(),
        );
        let geometry_data = |e: &mut Engine| {
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(target)
                )
            )
            .addr()
        };
        let data = geometry_data(e);
        let locked = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7360,
            crate::nimain::geometry_data::lock_vertex_buffers(
                e,
                crate::word_as(data),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8();
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7410,
            crate::nimain::geometry_data::get_locked_vertices(
                e,
                crate::word_as(data),
                crate::word_as(positions_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_75b0,
            crate::nimain::geometry_data::get_locked_normals(
                e,
                crate::word_as(data),
                crate::word_as(normals_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7720,
            crate::nimain::geometry_data::get_locked_textures(
                e,
                crate::word_as(data),
                crate::word_as(0u32),
                crate::word_as(third_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_74b0,
            crate::nimain::geometry_data::get_additional_stream_1(
                e,
                crate::word_as(data),
                crate::word_as(weights_stream)
            )
        );
        let data = geometry_data(e);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7530,
            crate::nimain::geometry_data::get_additional_stream_2(
                e,
                crate::word_as(data),
                crate::word_as(bones_stream)
            )
        );
        let mut kept_triangles: u16 = 0;
        let mut any = false;
        let mut used: u32 = 0;
        let controller = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
        )
        .addr();
        let parts = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, controller));
        let strips = e.mem.u16(parts + 0x22) != 0;
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                any = true;
                kept_triangles = kept_triangles.wrapping_add(e.mem.u16(parts + i * 0x2c + 0x1e));
                used += 1;
            }
            index += 1;
        }
        if !any {
            return;
        }
        let index_total = u32::from(kept_triangles) * 3;
        let out_triangles = allocate_array(e, index_total, 2);
        let remap = allocate_array(e, vertex_count, 4);
        let mut new_count: u16 = 0;
        let part_triangles = allocate_array(e, index_total, 2);
        let part_vertex_map = allocate_array(e, vertex_count, 2);
        let part_remap = allocate_array(e, vertex_count, 4);
        let part_limit = used;
        let part_list = allocate_array(e, used, 2);
        let weights = allocate_array(e, vertex_count << 2, 4);
        let bone_indices = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(vertex_count << 2))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(remap),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(vertex_count << 2)
            )
        );
        let bytes = used
            .checked_mul(0x2c)
            .unwrap_or(u32::MAX)
            .checked_add(4)
            .unwrap_or(u32::MAX);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .into_ret()
        .u32();
        let partitions = if block != 0 {
            e.mem.set_u32(block, used);
            e.call(
                EH_VECTOR_CONSTRUCT_00EC782F,
                &args![
                    block + 4,
                    0x2cu32,
                    used,
                    PARTITION_CONSTRUCT_00A81BA0,
                    PARTITION_DESTRUCT_00A81BD0
                ],
            );
            block + 4
        } else {
            0
        };
        let projected = allocate_points(e, vertex_count);
        let block = allocate_array(e, vertex_count, 0x10);
        let vertex_weights = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x10u32),
                    crate::word_as(vertex_count),
                    crate::word_as(WEIGHT_CONSTRUCT_00685D40)
                )
            );
            block
        } else {
            0
        };
        let positions = allocate_points(e, vertex_count);
        let normals = allocate_points(e, vertex_count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a8_5510,
            crate::dispatch::unplaced_b_g2::noop_8_words(
                e,
                crate::word_as(skin),
                crate::word_as(positions_stream),
                crate::word_as(weights_stream),
                crate::word_as(bones_stream),
                crate::word_as(normals_stream),
                crate::word_as(vertex_count),
                crate::word_as(positions),
                crate::word_as(normals),
                crate::word_as(0xcu32)
            )
        );
        let skin_object = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(skin))
        )
        .into_ret()
        .u32();
        let bone_data = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let bone_count = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(skin_object))
        )
        .into_ret()
        .u32();
        let block = allocate_array(e, bone_count, 0x4c);
        let new_bones = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x4cu32),
                    crate::word_as(bone_count),
                    crate::word_as(BONE_CONSTRUCT_00A84C90)
                )
            );
            block
        } else {
            0
        };
        let mut bone: i32 = 0;
        while bone < bone_count as i32 {
            let b = bone as u32;
            let to = new_bones.wrapping_add(b * 0x4c);
            for i in 0..13 {
                let word = e.mem.u32(bone_data.wrapping_add(b * 0x4c) + 4 * i);
                e.mem.set_u32(to + 4 * i, word);
            }
            let array = if b == 0 {
                allocate_weights(e, vertex_count << 2)
            } else {
                allocate_weights(e, vertex_count)
            };
            e.mem.set_u32(to + 0x44, array);
            bone += 1;
        }
        let local_vector = local(0xe4);
        copy_point(e, vector, local_vector);
        let point = local(0x50);
        let normal = local(0xcc);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let outer = local(0x1fc);
        let inner = local(0x1f0);
        let half: f64 = e.global(HALF_DOUBLE);
        let two_fifty_six: f64 = e.global(TWO_FIFTY_SIX);
        let small: f64 = e.global(SMALL_WEIGHT);
        let mut vertex: i32 = 0;
        while vertex < vertex_count as i32 {
            let v = vertex as u32;
            copy_point(e, POINT_ZERO, outer);
            copy_point(e, positions.wrapping_add(v * 0xc), point);
            copy_point(e, normals.wrapping_add(v * 0xc), normal);
            let color = vertex_weights.wrapping_add(v * 0x10);
            e.inline_helper()
                .call(0x0068_5d70, &args![weights_stream, v, color]);
            let sum = x87_add(
                x87_add(x87_load32(e.mem.u32(color)), x87_m32(e.mem.u32(color + 4))),
                x87_m32(e.mem.u32(color + 8)),
            );
            let sum = x87_store32(sum);
            e.mem
                .set_u32(color + 0xc, x87_store32(x87_sub(1.0, x87_load32(sum))));
            if x87_load32(e.mem.u32(color + 0xc)) < small {
                e.mem.set_u32(color + 0xc, x87_store32(0.0));
            }
            let scale = x87_quiet_bits(e.mem.u32(transform + 0x30));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(point), crate::word_as(scale))
            );
            copy_point(e, POINT_ZERO, inner);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(transform),
                    crate::word_as(transform + 0x24),
                    crate::word_as(1u32),
                    crate::word_as(point),
                    crate::word_as(inner)
                )
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(projection),
                    crate::word_as(POINT_ZERO),
                    crate::word_as(1u32),
                    crate::word_as(inner),
                    crate::word_as(outer)
                )
            );
            let to = projected.wrapping_add(v * 0xc);
            for k in 0..2 {
                let value = x87_add(
                    x87_div(
                        x87_load32(e.mem.u32(outer + 4 * k)),
                        x87_m32(e.mem.u32(base + 0x50)),
                    ),
                    half,
                );
                e.mem.set_u32(to + 4 * k, x87_store32(value));
            }
            let dot = e
                .call(0x004b_6190, &args![Ptr::<()>::new(local_vector), normal])
                .f32();
            let larger = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(dot.to_bits())
                )
            )
            .into_ret()
            .f64();
            let facing = x87_store32(x87_sub(1.0, larger));
            let power = f64::from(
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_5d20,
                    crate::magic::operations::bstempeffectgeometrydecal_query(
                        e,
                        crate::word_as(f32::from_bits(facing)),
                        crate::word_as(10i32)
                    )
                )
                .into_ret()
                .f32(),
            );
            let depth = x87_quiet_bits(e.mem.u32(outer + 8));
            let magnitude = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(depth))
            )
            .into_ret()
            .f64();
            let fade = x87_sub(1.0, x87_div(magnitude, two_fifty_six));
            e.mem.set_u32(to + 8, x87_store32(x87_mul(fade, power)));
            vertex += 1;
        }
        let mut out_count: u16 = 0;
        let mut vertex_base: u32 = 0;
        used = 0;
        let index_bytes = local(0x248);
        let part_bytes = local(0x258);
        let mut index: i32 = 0;
        while index < part_count as i32 {
            let i = index as u32;
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let enabled = e.mem.u8(flags + i * 4);
            let flags = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(dismember)
                )
            )
            .into_ret()
            .u32();
            let part = reduce_body_part(e.mem.u16(flags + i * 4 + 2));
            let source = parts + i * 0x2c;
            if enabled != 0
                && (1u32 << ((u32::from(part) + 1) & 0x1f)) & e.mem.u32(base + 0x60) != 0
            {
                // The exe also reads the partition's +0x28 word here and never uses it.
                let _ = e.mem.u32(source + 0x28);
                let triangle_count = e.mem.u16(source + 0x1e);
                let triangles = e.mem.u32(source + 0x14);
                let mut part_index_count: u16 = 0;
                let mut part_vertex_count: u16 = 0;
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(part_remap),
                        crate::word_as(0xffff_ffffu32),
                        crate::word_as(vertex_count << 2)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(weights),
                        crate::word_as(0u32),
                        crate::word_as((vertex_count << 2) << 2)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(bone_indices),
                        crate::word_as(0u32),
                        crate::word_as(vertex_count << 2)
                    )
                );
                let mut flip = false;
                let mut triangle: i32 = 0;
                while triangle < i32::from(triangle_count) {
                    let t = triangle as u32;
                    let ok = true;
                    let slot_of = |k: u32| {
                        if strips {
                            t.wrapping_add(k)
                        } else {
                            t.wrapping_mul(3).wrapping_add(k)
                        }
                    };
                    let corner = |e: &mut Engine, k: u32| {
                        e.mem
                            .u16(triangles.wrapping_add(slot_of(k) * 2))
                            .wrapping_add(vertex_base as u16)
                    };
                    let a = corner(e, 0);
                    let b = corner(e, 1);
                    let c = corner(e, 2);
                    if a == b || a == c || b == c {
                        if strips {
                            flip = !flip;
                        }
                        triangle += 1;
                        continue;
                    }
                    let hit = typed_call!(
                        crate::magic::FAMILY,
                        0x0068_3a70,
                        crate::magic::geometry_decal::fn_00683a70(
                            e,
                            crate::word_as(this),
                            crate::word_as(t),
                            crate::word_as(vertex_base),
                            crate::word_as(u32::from(strips)),
                            crate::word_as(triangles),
                            crate::word_as(projected),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .bool();
                    if hit && ok {
                        let mut k: i32 = 0;
                        while k < 3 {
                            let slot = e.mem.u16(triangles.wrapping_add(slot_of(k as u32) * 2));
                            let global = u32::from(slot.wrapping_add(vertex_base as u16));
                            if e.mem.u32(remap + global * 4) == 0xffff_ffff {
                                e.mem.set_u32(remap + global * 4, u32::from(new_count));
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, new_count);
                                out_count = out_count.wrapping_add(1);
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0068_5e20,
                                    crate::magic::components::bstempeffectgeometrydecal_update(
                                        e,
                                        crate::word_as(Ptr::<()>::new(bones_stream)),
                                        crate::word_as(global),
                                        crate::word_as(index_bytes)
                                    )
                                );
                                let mut w: i32 = 0;
                                while w < 4 {
                                    let weight_at = vertex_weights
                                        .wrapping_add(global * 0x10)
                                        .wrapping_add((w as u32) * 4);
                                    if x87_load32(e.mem.u32(weight_at)) != 0.0 {
                                        let byte = u32::from(e.mem.u8(index_bytes + 3 - w as u32));
                                        let bone_list = e.mem.u32(source + 4);
                                        let bone_number =
                                            e.mem.u16(bone_list.wrapping_add(byte * 2));
                                        let to =
                                            new_bones.wrapping_add(u32::from(bone_number) * 0x4c);
                                        let slot = e
                                            .mem
                                            .u32(to + 0x44)
                                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                                        e.mem.set_u16(slot, new_count);
                                        let weight = x87_quiet_bits(e.mem.u32(weight_at));
                                        let slot = e
                                            .mem
                                            .u32(to + 0x44)
                                            .wrapping_add(u32::from(e.mem.u16(to + 0x48)) * 8);
                                        e.mem.set_u32(slot + 4, weight);
                                        let count = e.mem.u16(to + 0x48).wrapping_add(1);
                                        e.mem.set_u16(to + 0x48, count);
                                    }
                                    w += 1;
                                }
                                new_count = new_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(remap + global * 4);
                                e.mem
                                    .set_u16(out_triangles + u32::from(out_count) * 2, word);
                                out_count = out_count.wrapping_add(1);
                            }
                            if e.mem.u32(part_remap + global * 4) == 0xffff_ffff {
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0068_5e20,
                                    crate::magic::components::bstempeffectgeometrydecal_update(
                                        e,
                                        crate::word_as(Ptr::<()>::new(bones_stream)),
                                        crate::word_as(global),
                                        crate::word_as(part_bytes)
                                    )
                                );
                                let mut w: i32 = 0;
                                while w < 4 {
                                    let weight_at = vertex_weights
                                        .wrapping_add(global * 0x10)
                                        .wrapping_add((w as u32) * 4);
                                    if x87_load32(e.mem.u32(weight_at)) != 0.0 {
                                        let byte = e.mem.u8(part_bytes + 3 - w as u32);
                                        let at = (w as u32)
                                            .wrapping_add(u32::from(part_vertex_count) * 4);
                                        let weight = x87_quiet_bits(e.mem.u32(weight_at));
                                        e.mem.set_u32(weights.wrapping_add(at * 4), weight);
                                        e.mem.set_u8(bone_indices.wrapping_add(at), byte);
                                    }
                                    w += 1;
                                }
                                e.mem
                                    .set_u32(part_remap + global * 4, u32::from(part_vertex_count));
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    part_vertex_count,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                                let word = e.mem.u16(remap + global * 4);
                                e.mem.set_u16(
                                    part_vertex_map + u32::from(part_vertex_count) * 2,
                                    word,
                                );
                                part_vertex_count = part_vertex_count.wrapping_add(1);
                            } else {
                                let word = e.mem.u16(part_remap + global * 4);
                                e.mem.set_u16(
                                    part_triangles + u32::from(part_index_count) * 2,
                                    word,
                                );
                                part_index_count = part_index_count.wrapping_add(1);
                            }
                            k += 1;
                        }
                        if strips && flip {
                            for (array, count) in [
                                (out_triangles, out_count),
                                (part_triangles, part_index_count),
                            ] {
                                let last = array + u32::from(count) * 2;
                                let first = e.mem.u16(last - 6);
                                let third = e.mem.u16(last - 2);
                                e.mem.set_u16(last - 6, third);
                                e.mem.set_u16(last - 2, first);
                            }
                        }
                    }
                    if strips {
                        flip = !flip;
                    }
                    triangle += 1;
                }
                if part_vertex_count > 0 {
                    let to = partitions.wrapping_add(used * 0x2c);
                    e.mem.set_u16(to + 0x1e, part_index_count / 3);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(u32::from(part_index_count) << 1)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 0x14, block);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(part_triangles),
                            crate::word_as(u32::from(part_index_count) << 1)
                        )
                    );
                    e.mem.set_u16(to + 0x1c, part_vertex_count);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(u32::from(part_vertex_count) << 1)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 0xc, block);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(part_vertex_map),
                            crate::word_as(u32::from(part_vertex_count) << 1)
                        )
                    );
                    let bones_used = e.mem.u16(source + 0x20);
                    e.mem.set_u16(to + 0x20, bones_used);
                    let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(bones_used)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 4, block);
                    let bones_used = u32::from(e.mem.u16(source + 0x20)) << 1;
                    let bone_list = e.mem.u32(source + 4);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(block),
                            crate::word_as(bone_list),
                            crate::word_as(bones_used)
                        )
                    );
                    let per_vertex = e.mem.u16(source + 0x24);
                    e.mem.set_u16(to + 0x24, per_vertex);
                    let total =
                        u32::from(e.mem.u16(to + 0x24)).wrapping_mul(u32::from(part_vertex_count));
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(
                            e,
                            crate::word_as(total << 2)
                        )
                    )
                    .addr();
                    e.mem.set_u32(to + 8, block);
                    let block = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00aa_1070,
                        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(total))
                    )
                    .addr();
                    e.mem.set_u32(to + 0x10, block);
                    let size = (u32::from(e.mem.u16(to + 0x24)) << 2)
                        .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                    let weights_to = e.mem.u32(to + 8);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(weights_to),
                            crate::word_as(weights),
                            crate::word_as(size)
                        )
                    );
                    let size = u32::from(e.mem.u16(to + 0x24))
                        .wrapping_mul(u32::from(e.mem.u16(to + 0x1c)));
                    let indices_to = e.mem.u32(to + 0x10);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1460,
                        crate::crt::mem::memcpy_wrapper(
                            e,
                            crate::word_as(indices_to),
                            crate::word_as(bone_indices),
                            crate::word_as(size)
                        )
                    );
                    if used >= part_limit {
                        e.call(DEBUG_BREAK, &args![]);
                    }
                    e.mem.set_u16(part_list + used * 2, part);
                    used += 1;
                }
            }
            vertex_base = u32::from(e.mem.u16(source + 0x1c)).wrapping_add(vertex_base);
            index += 1;
        }
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(vertex_weights))
        );
        let mut partition = 0;
        if used as i32 > 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
            )
            .into_ret()
            .u32();
            partition = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_1f90,
                    crate::nimain::skin_partition::construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_5e60,
                crate::magic::lifecycle::bstempeffectgeometrydecal_initialize_field_c(
                    e,
                    crate::word_as(Ptr::<()>::new(partition)),
                    crate::word_as(partitions),
                    crate::word_as(used)
                )
            );
        }
        if new_count > 0 {
            let triangles_copy = allocate_array(e, u32::from(out_count), 2);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(triangles_copy),
                    crate::word_as(out_triangles),
                    crate::word_as(u32::from(out_count) << 1)
                )
            );
            let new_positions = allocate_points(e, u32::from(new_count));
            let new_projected = allocate_points(e, u32::from(new_count));
            let position = local(0x294);
            let second = local(0x2a0);
            let mut v: i32 = 0;
            while v < vertex_count as i32 {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                let remapped = e.mem.u32(remap + (v as u32) * 4);
                if remapped != 0xffff_ffff {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(positions_stream),
                            crate::word_as(v as u32),
                            crate::word_as(position)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(normals_stream),
                            crate::word_as(v as u32),
                            crate::word_as(second)
                        )
                    );
                    let remapped = e.mem.u32(remap + (v as u32) * 4);
                    copy_point(
                        e,
                        position,
                        new_positions.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                    copy_point(
                        e,
                        projected.wrapping_add((v as u32) * 0xc),
                        new_projected.wrapping_add(remapped.wrapping_mul(0xc)),
                    );
                }
                v += 1;
            }
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let to = new_bones.wrapping_add((bone as u32) * 0x4c);
                let old = e.mem.u32(to + 0x44);
                let count = u32::from(e.mem.u16(to + 0x48));
                let array = allocate_weights(e, count);
                e.mem.set_u32(to + 0x44, array);
                let size = u32::from(e.mem.u16(to + 0x48)) << 3;
                let array = e.mem.u32(to + 0x44);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(array),
                        crate::word_as(old),
                        crate::word_as(size)
                    )
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(old))
                );
                bone += 1;
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2c));
            let (list, list_parts) = if partition != 0 {
                (partition, part_list)
            } else {
                (0, 0)
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0068_7d90,
                crate::magic::geometry_decal::fn_00687d90(
                    e,
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(new_count),
                    crate::word_as(out_count),
                    crate::word_as(new_positions),
                    crate::word_as(new_projected),
                    crate::word_as(triangles_copy),
                    crate::word_as(new_bones),
                    crate::word_as(list),
                    crate::word_as(list_parts)
                )
            );
            e.mem.set_u32(base + 0x5c, u32::from(new_count));
        } else {
            let mut bone: i32 = 0;
            while bone < bone_count as i32 {
                let slot = new_bones.wrapping_add((bone as u32) * 0x4c) + 0x44;
                let array = e.mem.u32(slot);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(array))
                );
                e.mem.set_u32(slot, 0);
                bone += 1;
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(new_bones))
            );
        }
        for block in [
            positions,
            normals,
            out_triangles,
            remap,
            projected,
            part_triangles,
            part_vertex_map,
            part_remap,
            weights,
            bone_indices,
            part_list,
        ] {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
        }
        if locked != 0 {
            let data = geometry_data(e);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_73d0,
                crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0068_3900,
            fn_00683900(
                Ptr<BSTempEffectGeometryDecal>,
                u32,
                f32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                f32,
                f32,
                u32,
            ) -> Ptr<BSTempEffectGeometryDecal>
        ),
        entry!(0x0068_3a70, fn_00683a70(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0068_3c10, fn_00683c10(Ptr)),
        entry!(0x0068_5ef0, fn_00685ef0(Ptr)),
        entry!(
            0x0068_7d90,
            fn_00687d90(Ptr, u32, u16, u16, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0068_8a10, bs_temp_effect_geometry_decal_get_save_size(Ptr) -> u16),
        entry!(0x0068_8b00, bs_temp_effect_geometry_decal_save_game(Ptr)),
        entry!(0x0068_8c90, bs_temp_effect_geometry_decal_load_game(Ptr) -> bool),
    ]
}
