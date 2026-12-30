use crate::crt::low_half;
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
/// The `TESSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const REPORT_FLAG_OWNER: u32 = 0x011d_e4e8;
/// The form's text slot (+0x130) the reports print.
const SLOT_FORM_TEXT: u32 = 0x130;
/// `005b5e40` (cdecl, a format and its words): prints a warning.
const PRINT_WARNING: u32 = 0x005b_5e40;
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
// Typed from 00683900
/// The `BSTempEffectGeometryDecal` constructor.
#[allow(clippy::too_many_arguments)]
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
        e.call(PRINT_WARNING, &args![BLOCK_TOO_LARGE, file, line]);
    }
    e.mem
        .set_u16(placeholder, low_half(now.wrapping_sub(placeholder)));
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
            PRINT_WARNING,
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
        e.call(PRINT_WARNING, &args![BAD_HEADER, file, line, version]);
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
                PRINT_WARNING,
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
            PRINT_WARNING,
            &args![format, difference, file, line, version],
        );
    }
}

// Typed from 00688a10
/// `BSTempEffectGeometryDecal::GetSaveSize`: 6 when the save uses blocks, else 0, as a `u16`.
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
const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;
const SHAPE_SLOT_BC: u32 = 0xbc;

// Typed from 00687d90
/// Unnamed: builds the skinned decal geometry.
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
                    crate::word_as(SOURCE_TEXTURE_RTTI),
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
                crate::crt::crt_a::operator_new(e, crate::word_as(bone_count.saturating_mul(4)))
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
                crate::crt::crt_a::operator_new(e, crate::word_as(count.saturating_mul(4)))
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
/// The three words of a 12-byte point.
pub(crate) fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![entry!(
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
    )];
    all.extend(super::geometry_decal_projection::funcs());
    all.extend(vec![
        entry!(
            0x0068_7d90,
            fn_00687d90(Ptr, u32, u16, u16, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0068_8a10, bs_temp_effect_geometry_decal_get_save_size(Ptr) -> u16),
        entry!(0x0068_8b00, bs_temp_effect_geometry_decal_save_game(Ptr)),
        entry!(0x0068_8c90, bs_temp_effect_geometry_decal_load_game(Ptr) -> bool),
    ]);
    all
}
