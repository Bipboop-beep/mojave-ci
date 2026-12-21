use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const PLAYER: u32 = 0x011d_ea3c;
/// The face-generation switch string (`00408d60` gives its text).
const FACEGEN_SWITCH: u32 = 0x011c_b99c;
/// The error printer (`005b5e40`, cdecl, format and arguments).
const PRINT_ERROR: u32 = 0x005b_5e40;
const MESHES_PREFIX: u32 = 0x0101_6fac;

/// Appends the race's head part model path to `path`: `Meshes\` and the
/// model's own path (virtual slot 0x14).
fn meshes_path(e: &mut Engine, path: Ptr, model: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            crate::word_as(0x104u32),
            crate::word_as(MESHES_PREFIX)
        )
    );
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            crate::word_as(0x104u32),
            crate::word_as(model_path)
        )
    );
}

/// The cleanup every exit of `TESRace::GetBodyTexture` runs, in the exe's
/// order: the string, the coordinate array (`eh vector destructor
/// iterator` with `00449680`), then the four holders last first.
fn body_texture_cleanup(e: &mut Engine, string: Ptr, coords: Ptr, holders: [Ptr; 4]) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(coords),
            crate::word_as(0x20u32),
            crate::word_as(4u32),
            crate::word_as(0x0044_9680u32)
        )
    );
    for holder in holders.into_iter().rev() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    }
}

// Typed from 006149b0
/// `TESRace::GetBodyTexture` (engine map): loads the body texture of body
/// part `part` for `npc` into the holder at `texture_out` and its body-mod
/// texture into `mod_out`. `__thiscall`, `RET 0x14`; `from_scratch` is the
/// last word (a byte).
///
/// It clears `texture_out`, sets `mod_out` to the default modulation
/// texture (`006045f0`) unless `from_scratch` is set or `npc` is the
/// player's base form, and answers false when there is no texture path
/// (`fn_00614640`) or the texture does not load (`TES::CreateTextureImage`
/// on `[011dea10]`). With the face-generation switch string empty it
/// answers true. Otherwise it loads the body-mod texture file
/// (`TESRace::GetBodyModTextureName`, `...FileName`) unless `from_scratch`;
/// when that failed (`00822510`) or `from_scratch` is set, it builds the
/// texture: prints the "Failed to find body mod texture" message (not for
/// the player or `from_scratch`), takes the body model (`fn_006131a0`; none:
/// false), answers true when the texture palette already has the texture
/// (`BSTexturePalette::GetTexture_ov2`), loads the model's FaceGen mesh
/// (`006537d0`, `00651b50`; none: false), gets the face coordinates (the
/// NPC's `00601800` blended by `00652af0`, or the race's copied), removes a
/// stale palette entry when `from_scratch`, applies the coordinates
/// (`BSFaceGenModel::ApplyCoordinateTexturingToMesh` with `006151d0`;
/// nothing made: false), names the texture after the file
/// (`NiSourceTexture::SetFilename`) and puts it in the palette
/// (`BSTexturePalette::SetTexture`). The exception frame and the stack
/// cookie check are not translated.
pub fn tes_race_get_body_texture(
    e: &mut Engine,
    this: Ptr,
    texture_out: u32,
    mod_out: u32,
    npc: u32,
    part: u32,
    from_scratch: u8,
) -> bool {
    let race = this.addr();
    // Locals, as the exe lays them out: four holders, the four face
    // coordinate sets (0x20 bytes each), a string, three paths and a name.
    let frame = e.mem.alloc(0x4f0);
    let holder_a = Ptr::new(frame + 0x130);
    let holder_b = Ptr::new(frame + 0x128);
    let holder_c = Ptr::new(frame + 0x12c);
    let holder_d = Ptr::new(frame + 0x348);
    let coords = Ptr::new(frame + 0x358);
    let string = Ptr::new(frame + 0x350);
    let texture_path: Ptr = Ptr::new(frame + 0x138);
    let mod_path: Ptr = Ptr::new(frame + 0x240);
    let mod_name: Ptr = Ptr::new(frame + 0x3d8);
    let mesh_path: Ptr = Ptr::new(frame + 0x20);
    let fixed: Ptr = Ptr::new(frame + 0x10);
    let holders = [holder_a, holder_b, holder_c, holder_d];
    for holder in holders {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(0u32))
        );
    }
    e.call(
        0x00ec_782f,
        &args![coords, 0x20u32, 4u32, 0x0044_9610u32, 0x0044_9680u32],
    );
    let sex = if npc != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(texture_out), crate::word_as(0u32))
    );
    if from_scratch == 0 {
        let player = e.global::<u32>(PLAYER);
        if npc != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
            let default = typed_call!(
                crate::forms::FAMILY,
                0x0060_45f0,
                crate::forms::actor_forms::bs_face_gen_manager_get_default_base_modulation_texture(
                    e
                )
            )
            .addr();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(mod_out),
                    crate::word_as(default)
                )
            );
        }
    }
    let result = 'body: {
        if !e
            .inline_helper()
            .call(0x0061_4640, &args![this, npc, part, texture_path])
            .bool()
        {
            break 'body false;
        }
        let tes = e.global::<u32>(0x011d_ea10);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_68c0,
            crate::cell_refs::tes::tes_create_texture_image(
                e,
                crate::word_as(tes),
                crate::word_as(texture_path),
                crate::word_as(texture_out),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture_out)) == 0 {
            break 'body false;
        }
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(FACEGEN_SWITCH))
        )
        .into_ret()
        .u32();
        if e.mem.u8(text) == 0 {
            break 'body true;
        }
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0061_47e0,
                crate::forms::impact_records::tes_race_get_body_mod_texture_name(
                    e,
                    crate::word_as(this),
                    crate::word_as(npc),
                    crate::word_as(mod_name)
                )
            );
        };
        if e.inline_helper()
            .call(0x0061_48f0, &args![this, npc, mod_name, mod_path])
            .bool()
            && from_scratch == 0
        {
            let tes = e.global::<u32>(0x011d_ea10);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_68c0,
                crate::cell_refs::tes::tes_create_texture_image(
                    e,
                    crate::word_as(tes),
                    crate::word_as(mod_path),
                    crate::word_as(mod_out),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        if !typed_call!(
            crate::scene::FAMILY,
            0x0082_2510,
            crate::scene::frame::word_equals(e, crate::word_as(mod_out), crate::word_as(0u32))
        )
        .into_ret()
        .bool()
            && from_scratch == 0
        {
            break 'body true;
        }
        if from_scratch == 0 {
            let player = e.global::<u32>(PLAYER);
            if npc != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let race_name = e.vcall(race, 0x130, &args![]).u32();
                e.call(
                    PRINT_ERROR,
                    &args![0x0104_b918u32, mod_name, race_name, form_id],
                );
            }
        }
        let npc_sex = typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        )
        .into_ret()
        .i32();
        let model = typed_call!(
            crate::forms::FAMILY,
            0x0061_31a0,
            crate::forms::methods::tesrace_get_stride_2(
                e,
                crate::word_as(this),
                crate::word_as(npc_sex)
            )
        )
        .addr();
        if model == 0 {
            break 'body false;
        }
        if from_scratch == 0 {
            let player = e.global::<u32>(PLAYER);
            if npc != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
                typed_call!(
                    crate::render::FAMILY,
                    0x00a6_1b90,
                    crate::render::texture_palette::get_texture_by_path(
                        e,
                        crate::word_as(mod_name),
                        crate::word_as(mod_out)
                    )
                );
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mod_out)) != 0 {
                    break 'body true;
                }
            }
        }
        meshes_path(e, mesh_path, model);
        let egt = typed_call!(
            crate::facegen::FAMILY,
            0x0065_37d0,
            crate::facegen::model_files::egt_file(
                e,
                crate::word_as(string),
                crate::word_as(mesh_path)
            )
        )
        .into_ret()
        .u32();
        let mesh = e
            .call(
                0x0065_1b50,
                &args![0u32, 0u32, 0u32, egt, 1u32, 0xffff_ffffu32, 0u32],
            )
            .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(holder_a),
                crate::word_as(mesh)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder_a)) == 0 {
            break 'body false;
        }
        if npc != 0 {
            let blended = typed_call!(
                crate::forms::FAMILY,
                0x0060_1800,
                crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
                    e,
                    crate::word_as(npc)
                )
            )
            .addr();
            let npc_sex = typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(npc))
            )
            .into_ret()
            .u32();
            let coord = typed_call!(
                crate::scripts::FAMILY,
                0x005d_9fb0,
                crate::scripts::methods::tesscriptfunctions_get_offset_4(
                    e,
                    crate::word_as(this),
                    crate::word_as(npc_sex)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_2af0,
                crate::facegen::coords::sum_coordinates(
                    e,
                    crate::word_as(coord),
                    crate::word_as(blended),
                    crate::word_as(coords),
                    crate::word_as(0u32),
                    crate::word_as(0.0f32.to_bits())
                )
            );
        } else {
            let mut coord = typed_call!(
                crate::scripts::FAMILY,
                0x005d_9fb0,
                crate::scripts::methods::tesscriptfunctions_get_offset_4(
                    e,
                    crate::word_as(this),
                    crate::word_as(sex)
                )
            )
            .into_ret()
            .u32();
            if coord == 0 {
                coord = typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_21e0,
                    crate::facegen::coords::face_coordinates(e)
                )
                .into_ret()
                .u32();
            }
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_29a0,
                crate::facegen::coords::copy_coordinates(
                    e,
                    crate::word_as(coord),
                    crate::word_as(coords),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        if from_scratch != 0 {
            typed_call!(
                crate::render::FAMILY,
                0x00a6_1fb0,
                crate::render::texture_palette::remove_texture_by_path(e, crate::word_as(mod_path))
            );
        }
        let palette_flag = typed_call!(
            crate::forms::FAMILY,
            0x0061_51d0,
            crate::forms::methods::query_record(e)
        )
        .into_ret()
        .u32();
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder_a));
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_b410,
            crate::facegen::head::apply_coordinate_texturing(
                e,
                crate::word_as(mesh),
                crate::word_as(coords),
                crate::word_as(mod_out),
                crate::word_as(palette_flag)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mod_out)) == 0 {
            break 'body false;
        }
        let file_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(mod_path)
            )
        )
        .addr();
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mod_out));
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_fba0,
            crate::nimain::source_texture::set_filename(
                e,
                crate::word_as(texture),
                crate::word_as(file_name)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mod_out));
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1c50,
            crate::render::texture_palette::set_texture(
                e,
                crate::word_as(texture),
                crate::word_as(0u32)
            )
        );
        true
    };
    body_texture_cleanup(e, string, coords, holders);
    e.mem.free(frame);
    result
}
const TES_FORM_TYPE: u32 = 0x0118_3028;
const IS_MODEL_CHUNK: u32 = 0x0048_9280;
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// Default model paths (pointer tables in `.data`): head parts by sex
/// (8 each), head part textures (8 each), body parts by sex (3 each) and
/// the body models by sex.
const HEAD_MODEL_PATHS: u32 = 0x0119_9fe8;
const HEAD_TEXTURE_PATHS: u32 = 0x0119_a028;
const BODY_PART_PATHS: u32 = 0x0119_a080;
const BODY_MODEL_PATHS: u32 = 0x0119_9fbc;
/// The form type of a race record.
const FORM_TYPE_RACE: u32 = 0xc;

const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_NAM2: u32 = 0x324d_414e;
const CHUNK_NAM0: u32 = 0x304d_414e;
const CHUNK_NAM1: u32 = 0x314d_414e;
const CHUNK_FGGA: u32 = 0x4147_4746;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_VTCK: u32 = 0x4b43_5456;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_SPLO: u32 = 0x4f4c_5053;
const CHUNK_DNAM: u32 = 0x4d41_4e44;
const CHUNK_ENAM: u32 = 0x4d41_4e45;
const CHUNK_FNAM: u32 = 0x4d41_4e46;
const CHUNK_HNAM: u32 = 0x4d41_4e48;
const CHUNK_MNAM: u32 = 0x4d41_4e4d;
const CHUNK_ONAM: u32 = 0x4d41_4e4f;
const CHUNK_PNAM: u32 = 0x4d41_4e50;
const CHUNK_SNAM: u32 = 0x4d41_4e53;
const CHUNK_UNAM: u32 = 0x4d41_4e55;
const CHUNK_XNAM: u32 = 0x4d41_4e58;
const CHUNK_YNAM: u32 = 0x4d41_4e59;
const CHUNK_FGTS: u32 = 0x5354_4746;
const CHUNK_ATTR: u32 = 0x5254_5441;
const CHUNK_FGGS: u32 = 0x5347_4746;
const CHUNK_INDX: u32 = 0x5844_4e49;

/// `base + stride * a + size * b`, as the exe's `IMUL`/`LEA` arithmetic.
fn element(base: u32, stride: u32, a: u32, size: u32, b: i32) -> u32 {
    base.wrapping_add(stride.wrapping_mul(a))
        .wrapping_add(size.wrapping_mul(b as u32))
}

/// Reads two words (8 bytes) of the current chunk, byte-swapping them when
/// the file asks for it.
fn read_two_words(e: &mut Engine, file: Ptr, pair: Ptr) -> (u32, u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2890,
        crate::forms::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            crate::word_as(pair),
            crate::word_as(8u32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        for i in 0..2 {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(
                    e,
                    crate::word_as(pair.addr() + 4 * i),
                    crate::word_as(0u32)
                )
            );
        }
    }
    (e.mem.u32(pair.addr()), e.mem.u32(pair.addr() + 4))
}

/// The `HNAM` and `ENAM` lists: an array of form ids (the chunk size must
/// be a non-zero multiple of 4), each given the file's compile index,
/// looked up and cast to `target`; found forms are added (`add`), missing
/// ones print `message`.
fn load_form_list(e: &mut Engine, this: Ptr, file: Ptr, target: u32, message: u32, add: u32) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if size % 4 != 0 {
        return;
    }
    let count = size >> 2;
    if count == 0 {
        return;
    }
    // `MUL`/`SETO`/`NEG`/`OR`: all ones when the byte count overflows.
    let bytes = count.checked_mul(4).unwrap_or(u32::MAX);
    let array = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2890,
        crate::forms::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            crate::word_as(array),
            crate::word_as(size)
        )
    );
    for i in 0..count {
        let slot = array + 4 * i;
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(
                    e,
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let id = e.mem.u32(slot);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(TES_FORM_TYPE),
                crate::word_as(target),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if cast != 0 {
            e.inline_helper().call(add, &args![this, cast]);
        } else {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(this.addr(), 0x130, &args![]).u32();
            let id = e.mem.u32(slot);
            e.call(PRINT_ERROR, &args![message, id, name, form_id]);
        }
    }
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(array))
    );
}

/// Stores one float of a face-geometry chunk into element `index` of
/// `vector` (FLD/FSTP: a signalling NaN is quieted).
fn store_face_float(e: &mut Engine, vector: u32, index: u32, value: u32) {
    e.with_stack(8, |e, iterator| {
        let at = typed_call!(
            crate::forms::FAMILY,
            0x0060_b370,
            crate::forms::methods::tesnpc_construct(
                e,
                crate::word_as(vector),
                crate::word_as(iterator),
                crate::word_as(index)
            )
        )
        .addr();
        let element = typed_call!(
            crate::env::FAMILY,
            0x0062_9ab0,
            crate::env::loadedareabound::fn_00629ab0(e, crate::word_as(at), crate::word_as(0u32))
        )
        .addr();
        e.mem.set_u32(element, x87_quiet_bits(value));
    });
}

/// The `FGGS`, `FGGA` and `FGTS` chunks: the floats go into the vector of
/// the chunk at `+0x3f8`, and also into the one at `+0x478` while the sex
/// is male or no `NAM2` has been read.
fn load_face_geometry(e: &mut Engine, race: u32, file: Ptr, chunk: u32, sex: u32, separate: bool) {
    let (group, kind): (u32, u32) = match chunk {
        CHUNK_FGGS => (0, 0),
        CHUNK_FGGA => (0, 1),
        _ => (1, 0),
    };
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    let count = size >> 2;
    let offset = (group << 6).wrapping_add(kind << 5);
    let first = race.wrapping_add(0x478).wrapping_add(offset);
    let second = race.wrapping_add(0x3f8).wrapping_add(offset);
    let both = sex == 0 || separate;
    if both {
        typed_call!(
            crate::forms::FAMILY,
            0x0060_b340,
            crate::forms::operations::tesnpc_update_nrows(
                e,
                crate::word_as(first),
                crate::word_as(count),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0060_b340,
        crate::forms::operations::tesnpc_update_nrows(
            e,
            crate::word_as(second),
            crate::word_as(count),
            crate::word_as(1u32)
        )
    );
    // `_alloca_probe_16`: the buffer is the size rounded up to 16 bytes.
    let reserved = size.wrapping_add(15) & !15;
    e.with_stack(reserved, |e, buffer| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        for i in 0..count {
            let slot = buffer.addr() + 4 * i;
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1080,
                    crate::crt::game_wrappers::swap_word_in_place(
                        e,
                        crate::word_as(slot),
                        crate::word_as(0u32)
                    )
                );
            }
            if both {
                let value = e.mem.u32(slot);
                store_face_float(e, first, i, value);
            }
            let value = e.mem.u32(slot);
            store_face_float(e, second, i, value);
        }
    });
}

/// The `INDX` chunk's index shift for head parts: 1 for indices above 1
/// once the parts are numbered without the second slot (no `NAM2` read).
fn head_part_shift(separate: bool, index: i32) -> i32 {
    if separate && index > 1 {
        1
    } else {
        0
    }
}

/// `INDX`: resets the model and texture of the part the index names to
/// their defaults (the path tables).
fn reset_indexed_part(
    e: &mut Engine,
    race: u32,
    sex: u32,
    index: i32,
    head_parts: bool,
    separate: bool,
) {
    if head_parts {
        let shift = head_part_shift(separate, index);
        if index < 8 && index - shift != 1 {
            let part = index - shift;
            let model = element(race + 0xb0, 0xc0, sex, 0x18, part);
            e.vcall(model, 0, &args![]);
            let path = e.mem.u32(element(HEAD_MODEL_PATHS, 0x20, sex, 4, part));
            e.vcall(model, 0x18, &args![path]);
            let texture = element(race + 0x230, 0x60, sex, 0xc, part);
            e.vcall(texture, 0, &args![]);
            let path = e.mem.u32(element(HEAD_TEXTURE_PATHS, 0x20, sex, 4, part));
            typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(texture),
                    crate::word_as(path)
                )
            );
        }
        return;
    }
    if index < 3 {
        let model = element(race + 0x338, 0x48, sex, 0x18, index);
        e.vcall(model, 0, &args![]);
        let path = e.mem.u32(element(BODY_PART_PATHS, 0xc, sex, 4, index));
        e.vcall(model, 0x18, &args![path]);
        let texture = element(race + 0x2f0, 0x24, sex, 0xc, index);
        e.vcall(texture, 0, &args![]);
    }
    if index == 3 {
        let model = element(race + 0x3c8, 0x18, sex, 0, 0);
        e.vcall(model, 0, &args![]);
        let path = e.mem.u32(element(BODY_MODEL_PATHS, 4, sex, 0, 0));
        e.vcall(model, 0x18, &args![path]);
    }
}

/// Any other chunk: a model or texture chunk of the part the last `INDX`
/// named.
fn load_indexed_part(
    e: &mut Engine,
    race: u32,
    file: Ptr,
    chunk: u32,
    sex: u32,
    index: i32,
    head_parts: bool,
    separate: bool,
) {
    if head_parts {
        let shift = head_part_shift(separate, index);
        let part = index - shift;
        if part < 8 && part != 1 {
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_e3b0,
                crate::forms::methods::tes_texture_is_texture_chunk(e, crate::word_as(chunk))
            )
            .into_ret()
            .bool()
            {
                let texture = element(race + 0x230, 0x60, sex, 0xc, part);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(texture),
                        crate::word_as(file)
                    )
                );
            } else if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9280,
                crate::forms::models::is_model_chunk(e, crate::word_as(chunk))
            ) {
                let model = element(race + 0xb0, 0xc0, sex, 0x18, part);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
        }
        return;
    }
    if index < 3 {
        if typed_call!(
            crate::forms::FAMILY,
            0x0048_e3b0,
            crate::forms::methods::tes_texture_is_texture_chunk(e, crate::word_as(chunk))
        )
        .into_ret()
        .bool()
        {
            let texture = element(race + 0x2f0, 0x24, sex, 0xc, index);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(texture),
                    crate::word_as(file)
                )
            );
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_9280,
            crate::forms::models::is_model_chunk(e, crate::word_as(chunk))
        ) {
            let model = element(race + 0x338, 0x48, sex, 0x18, index);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(e, crate::word_as(model), crate::word_as(file))
            );
        }
    }
    if index == 3 {
        let model = element(race + 0x3c8, 0x18, sex, 0, 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_92d0,
            crate::forms::models::load_model(e, crate::word_as(model), crate::word_as(file))
        );
    }
}

// Typed from 00610cd0
/// `TESRace::Load` (engine map): `__thiscall`, `RET 4`, `file`. Answers
/// false when the record's form type is not 0xc; otherwise reads the form
/// header and every chunk and answers true. The chunks:
/// - `EDID` (virtual slot 0x134 with a stack copy), `OBND` (slot 0xe0),
///   `FULL` (`00487050` on +0x18), `DESC` (`LoadDescriptionData` on +0x24),
///   `SPLO` (a spell id for `TESSpellList::AddSpell_ov3` on +0x2c);
/// - `DATA`: 0x24 bytes into +0x50 (`TESForm::LoadData`), byte-swapped by
///   `00611db0` after the chunk when the file asks for it;
/// - `XNAM`: a 0xc-byte allocation read (and swapped by `005a6b10`), added
///   to the list `00717e50` gives for +0x40;
/// - `VTCK` (voices, `fn_00610c70`; 4 bytes: the defaults), `DNAM`
///   (default hair, `fn_00613890`), `CNAM` (one or two bytes at +0x9c),
///   `ONAM`/`YNAM` (older and younger race ids at +0x504/+0x508), `PNAM`,
///   `UNAM` (words at +0xa0, +0xa4), `SNAM` (`GetChunkData_ov2` on +0x4f8
///   when at least 2 bytes), `ATTR` (`00480130` on +0x74 and +0x80);
/// - `HNAM`/`ENAM`: hair and eye lists (`fn_00613810`, `fn_00613910`);
/// - `MNAM`/`FNAM` select the sex, `NAM0`/`NAM1` head or body parts,
///   `NAM2` the head part numbering, `INDX` a part (resetting its model and
///   texture), and other chunks are that part's model or texture chunks;
/// - `FGGS`, `FGGA`, `FGTS`: the face geometry floats.
///
/// The stack cookie check is not translated.
pub fn tes_race_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let race = this.addr();
    let mut sex = 0u32;
    let mut index = 0i32;
    let mut head_parts = false;
    let mut separate = true;
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u32()
        != FORM_TYPE_RACE
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32();
                // `_alloca_probe_16`: the buffer is the size rounded up to 16 bytes.
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(0x200u32)
                        )
                    );
                    e.vcall(race, 0x134, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(race, 0xe0, &args![file]);
            }
            CHUNK_FULL => {
                let name = if race == 0 { 0 } else { race + 0x18 };
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(name),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DESC => {
                let description = if race == 0 { 0 } else { race + 0x24 };
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2d50,
                    crate::forms::methods::tes_description_load_description_data(
                        e,
                        crate::word_as(description),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_SPLO => {
                e.with_stack(4, |e, spell| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(spell)
                        )
                    );
                    let spell = e.mem.u32(spell.addr());
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_d290,
                        crate::forms::file_records::tes_spell_list_add_spell_ov3(
                            e,
                            crate::word_as(race + 0x2c),
                            crate::word_as(spell)
                        )
                    );
                });
            }
            CHUNK_XNAM => {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(block),
                        crate::word_as(0xcu32)
                    )
                );
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_6b10,
                        crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                            e,
                            crate::word_as(block)
                        )
                    );
                }
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), block);
                    let list = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0071_7e50,
                        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(race + 0x40))
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(list),
                            crate::word_as(slot)
                        )
                    );
                });
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(race + 0x50),
                        crate::word_as(0x24u32)
                    )
                );
            }
            CHUNK_ONAM | CHUNK_YNAM => {
                e.with_stack(4, |e, id| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(id)
                        )
                    );
                    let offset = if chunk == CHUNK_ONAM { 0x504 } else { 0x508 };
                    let id = e.mem.u32(id.addr());
                    e.mem.set_u32(race + offset, id);
                });
            }
            CHUNK_VTCK => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    == 4
                {
                    let male = e.global::<u32>(0x011c_b298);
                    e.inline_helper()
                        .call(0x0061_0c70, &args![this, 0u32, male]);
                    let female = e.global::<u32>(0x011c_b29c);
                    e.inline_helper()
                        .call(0x0061_0c70, &args![this, 1u32, female]);
                } else if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    == 8
                {
                    let (male, female) = e.with_stack(8, |e, pair| read_two_words(e, file, pair));
                    e.inline_helper()
                        .call(0x0061_0c70, &args![this, 0u32, male]);
                    e.inline_helper()
                        .call(0x0061_0c70, &args![this, 1u32, female]);
                }
            }
            CHUNK_CNAM => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    == 1
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(race + 0x9c),
                            crate::word_as(2u32)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(race + 0x9d),
                            crate::word_as(2u32)
                        )
                    );
                } else if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    == 2
                {
                    e.with_stack(4, |e, bytes| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                crate::word_as(bytes),
                                crate::word_as(2u32)
                            )
                        );
                        for i in 0..2 {
                            let value = e.mem.u8(bytes.addr() + i as u32);
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0061_1e30,
                                crate::forms::components::tesrace_set_step(
                                    e,
                                    crate::word_as(this),
                                    crate::word_as(i),
                                    crate::word_as(value)
                                )
                            );
                        }
                    });
                }
            }
            CHUNK_PNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(race + 0xa0)
                    )
                );
            }
            CHUNK_UNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(race + 0xa4)
                    )
                );
            }
            CHUNK_DNAM => {
                let (male, female) = e.with_stack(8, |e, pair| read_two_words(e, file, pair));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_3890,
                    crate::forms::components::tesrace_set_stride(
                        e,
                        crate::word_as(this),
                        crate::word_as(0i32),
                        crate::word_as(male)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_3890,
                    crate::forms::components::tesrace_set_stride(
                        e,
                        crate::word_as(this),
                        crate::word_as(1i32),
                        crate::word_as(female)
                    )
                );
            }
            CHUNK_ATTR => {
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x009d_2510,
                    crate::ai::fields::combatprocedurebeincover_return_constant(
                        e,
                        crate::word_as(race + 0x74)
                    )
                )
                .into_ret()
                .u32();
                let size = count << 1;
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(size)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0130,
                        crate::forms::attributes::load_data(
                            e,
                            crate::word_as(race + 0x74),
                            crate::word_as(buffer)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0130,
                        crate::forms::attributes::load_data(
                            e,
                            crate::word_as(race + 0x80),
                            crate::word_as(buffer.addr().wrapping_add(count))
                        )
                    );
                });
            }
            CHUNK_FGGS | CHUNK_FGGA | CHUNK_FGTS => {
                load_face_geometry(e, race, file, chunk, sex, separate);
            }
            CHUNK_FNAM => sex = 1,
            CHUNK_MNAM => sex = 0,
            CHUNK_INDX => {
                e.with_stack(4, |e, slot| {
                    e.mem.set_i32(slot.addr(), index);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                    index = e.mem.i32(slot.addr());
                });
                reset_indexed_part(e, race, sex, index, head_parts, separate);
            }
            CHUNK_NAM0 => head_parts = true,
            CHUNK_NAM1 => head_parts = false,
            CHUNK_NAM2 => separate = false,
            CHUNK_SNAM => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    >= 2
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2840,
                        crate::forms::operations::tes_file_get_chunk_data_ov2(
                            e,
                            crate::word_as(file),
                            crate::word_as(race + 0x4f8)
                        )
                    );
                }
            }
            CHUNK_HNAM => {
                load_form_list(e, this, file, 0x0118_63a0, 0x0104_b658, 0x0061_3810);
            }
            CHUNK_ENAM => {
                load_form_list(e, this, file, 0x0118_6388, 0x0104_b618, 0x0061_3910);
            }
            _ => load_indexed_part(e, race, file, chunk, sex, index, head_parts, separate),
        }
        if chunk == CHUNK_DATA
            && typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0061_1db0,
                crate::forms::actor_forms::tesrace_invoke_swap_word(e, crate::word_as(race + 0x50))
            );
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    true
}
const REACTION_SAVE: u32 = 0x0048_bb70;
/// `00401500`: the byte at `011c54ba` (whether saved words are byte-swapped).
const SAVE_SWAPS_BYTES: u32 = 0x0040_1500;
/// `005ae380` (`thiscall` on a list): the number of nodes with an item;
/// `009611e0` (`thiscall` on a face-geometry vector): its size (+0x18).
const LIST_COUNT: u32 = 0x005a_e380;
/// The model and texture chunk tags.
const CHUNK_MODL: u32 = u32::from_le_bytes(*b"MODL");
const CHUNK_MODT: u32 = u32::from_le_bytes(*b"MODT");
const CHUNK_MODD: u32 = u32::from_le_bytes(*b"MODD");
const CHUNK_ICON: u32 = u32::from_le_bytes(*b"ICON");

/// Each sex's chunk marker: `MNAM` for 0, `FNAM` for 1, nothing else.
fn add_sex_marker(e: &mut Engine, sex: u32) {
    if sex == 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56d0,
            crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_MNAM))
        );
    } else if sex == 1 {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56d0,
            crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_FNAM))
        );
    }
}

/// The form ids of a list's items until the first null item, into a block
/// of `4 * count` bytes (all ones on overflow) added as `tag`
/// (`AddChunkArray_ov2` with the count) and freed.
fn save_form_list(e: &mut Engine, list: u32, tag: u32) {
    let mut node = list;
    let mut index = 0u32;
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(node))
    ))
    .u32();
    let (size, overflow) = count.overflowing_mul(4);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(
            e,
            crate::word_as(if overflow { 0xffff_ffff } else { size })
        )
    )
    .into_ret()
    .u32();
    while node != 0 {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(at) == 0 {
            break;
        }
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let form = e.mem.u32(at);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.mem.set_u32(block.wrapping_add(index.wrapping_mul(4)), id);
        index = index.wrapping_add(1);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(tag),
            crate::word_as(block),
            crate::word_as(count)
        )
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

/// One face-geometry vector of a sex (`male` for sex 0, `female` for sex 1,
/// none for others): when it holds values, they are copied (`FLD`/`FSTP`,
/// element by element through `0060b370` and `00629ab0` on an iterator the
/// game keeps on its stack) into a zeroed block of `4 * count` bytes added
/// as `tag` (`AddChunkArray_ov2` with the count) and freed.
fn save_face_vector(e: &mut Engine, this: u32, sex: u32, (male, female): (u32, u32), tag: u32) {
    let vector = match sex {
        0 => this + male,
        1 => this + female,
        _ => 0,
    };
    let count = if vector != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(vector))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if count == 0 {
        return;
    }
    let bytes = count << 2;
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    e.with_stack(8, |e, iterator| {
        let mut index = 0u32;
        while index < count {
            if sex == 0 || sex == 1 {
                let at = typed_call!(
                    crate::forms::FAMILY,
                    0x0060_b370,
                    crate::forms::methods::tesnpc_construct(
                        e,
                        crate::word_as(vector),
                        crate::word_as(iterator),
                        crate::word_as(index)
                    )
                )
                .addr();
                let element = typed_call!(
                    crate::env::FAMILY,
                    0x0062_9ab0,
                    crate::env::loadedareabound::fn_00629ab0(
                        e,
                        crate::word_as(at),
                        crate::word_as(0u32)
                    )
                )
                .addr();
                let value = x87_quiet_bits(e.mem.u32(element));
                e.mem
                    .set_u32(block.wrapping_add(index.wrapping_mul(4)), value);
            }
            index += 1;
        }
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(tag),
            crate::word_as(block),
            crate::word_as(count)
        )
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

/// The form ids of the two words at `this + offset` (0 for a null word)
/// into a stack pair added as `tag` (`AddChunkArray_ov2` with 2), when
/// either word is set.
fn save_form_pair(e: &mut Engine, this: u32, offset: u32, tag: u32) {
    if e.mem.u32(this + offset) == 0 && e.mem.u32(this + offset + 4) == 0 {
        return;
    }
    e.with_stack(8, |e, pair| {
        for i in 0..2u32 {
            let form = e.mem.u32(this + offset + 4 * i);
            let id = if form != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
            } else {
                0
            };
            e.mem.set_u32(pair.addr() + 4 * i, id);
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5710,
            crate::forms::tesform::add_chunk_array_words(
                e,
                crate::word_as(tag),
                crate::word_as(pair),
                crate::word_as(2u32)
            )
        );
    });
}

// Typed from 00611e50
/// `TESRace`'s save (engine map: no name; no stack words): `StartForm`, the
/// full name (+0x18), description (+0x24), spells (+0x2c), reactions
/// (+0x40, `0048bb70`); the 0x24 bytes of data at +0x50 (`__SaveData`;
/// `fn_00611db0` before and after when `00401500` says so); the forms at
/// +0x504 and +0x508 by id (`ONAM`, `YNAM`); `NAM2`; the voice types
/// (+0x4fc) as `VTCK` and the default hairs (+0x94) as `DNAM` when either
/// of each pair is set; the two bytes at +0x9c (`CNAM`); the floats at
/// +0xa0 (`PNAM`) and +0xa4 (`UNAM`); the attributes of both sexes (+0x74,
/// +0x80, 7 bytes each) as `ATTR` (with size 2, as the exe passes); `NAM0`
/// and per sex (`MNAM`, `FNAM`) the eight head parts (`INDX`, the model
/// with `MODL`/`MODT`, its flags as `MODD`, the texture as `ICON`); `NAM1`
/// and per sex the three body parts (`INDX`, texture, model, flags) and
/// the body model (`INDX` 3); the hairs (`HNAM`) and eyes (`ENAM`) by id;
/// per sex the face geometry vectors (`FGGS`, `FGGA`, `FGTS`) and the
/// 16-bit word at +0x4f8 (`SNAM`); `CloseForm`.
pub fn fn_00611e50(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + 0x18))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(base + 0x24))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_d330,
        crate::forms::component_queries::tes_spell_list_save(e, crate::word_as(base + 0x2c))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bb70,
        crate::forms::reactions::save_records(e, crate::word_as(base + 0x40))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ))
    .u32() as u8
        != 0
    {
        e.inline_helper().call(0x0061_1db0, &args![base + 0x50]);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + 0x50),
            crate::word_as(0x24u32)
        )
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ))
    .u32() as u8
        != 0
    {
        e.inline_helper().call(0x0061_1db0, &args![base + 0x50]);
    }
    for (offset, tag) in [(0x504u32, CHUNK_ONAM), (0x508, CHUNK_YNAM)] {
        let form = e.mem.u32(base + offset);
        if form != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(tag), crate::word_as(id))
            );
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_56d0,
        crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_NAM2))
    );
    save_form_pair(e, base, 0x4fc, CHUNK_VTCK);
    save_form_pair(e, base, 0x94, CHUNK_DNAM);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(CHUNK_CNAM),
            crate::word_as(base + 0x9c),
            crate::word_as(2u32)
        )
    );
    for (offset, tag) in [(0xa0u32, CHUNK_PNAM), (0xa4, CHUNK_UNAM)] {
        let value = x87_quiet_bits(e.mem.u32(base + offset));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(tag), crate::word_as(value))
        );
    }
    let count = typed_call!(
        crate::ai::FAMILY,
        0x009d_2510,
        crate::ai::fields::combatprocedurebeincover_return_constant(e, crate::word_as(base + 0x74))
    )
    .into_ret()
    .u32();
    e.with_stack(count << 1, |e, buffer| {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_0100,
            crate::forms::attributes::save_data(
                e,
                crate::word_as(base + 0x74),
                crate::word_as(buffer)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_0100,
            crate::forms::attributes::save_data(
                e,
                crate::word_as(base + 0x80),
                crate::word_as(buffer.addr().wrapping_add(count))
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(CHUNK_ATTR),
                crate::word_as(buffer),
                crate::word_as(2u32)
            )
        );
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0048_56d0,
        crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_NAM0))
    );
    for sex in 0..2u32 {
        add_sex_marker(e, sex);
        for part in 0..8u32 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_INDX),
                    crate::word_as(part)
                )
            );
            let model = base + 0xb0 + sex * 0xc0 + part * 0x18;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_91d0,
                crate::forms::components::tes_model_save(
                    e,
                    crate::word_as(model),
                    crate::word_as(CHUNK_MODL),
                    crate::word_as(CHUNK_MODT)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_9240,
                crate::forms::methods::tes_model_save_flags(
                    e,
                    crate::word_as(model),
                    crate::word_as(CHUNK_MODD)
                )
            );
            let texture = base + 0x230 + sex * 0x60 + part * 0xc;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_e370,
                crate::forms::methods::tes_texture_save(
                    e,
                    crate::word_as(texture),
                    crate::word_as(CHUNK_ICON)
                )
            );
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_56d0,
        crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_NAM1))
    );
    for sex in 0..2u32 {
        add_sex_marker(e, sex);
        let mut part = 0u32;
        while part < 3 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_INDX),
                    crate::word_as(part)
                )
            );
            let texture = base + 0x2f0 + sex * 0x24 + part * 0xc;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_e370,
                crate::forms::methods::tes_texture_save(
                    e,
                    crate::word_as(texture),
                    crate::word_as(CHUNK_ICON)
                )
            );
            let model = base + 0x338 + sex * 0x48 + part * 0x18;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_91d0,
                crate::forms::components::tes_model_save(
                    e,
                    crate::word_as(model),
                    crate::word_as(CHUNK_MODL),
                    crate::word_as(CHUNK_MODT)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_9240,
                crate::forms::methods::tes_model_save_flags(
                    e,
                    crate::word_as(model),
                    crate::word_as(CHUNK_MODD)
                )
            );
            part += 1;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_INDX),
                crate::word_as(part)
            )
        );
        let body = base + 0x3c8 + sex * 0x18;
        typed_call!(
            crate::forms::FAMILY,
            0x0048_91d0,
            crate::forms::components::tes_model_save(
                e,
                crate::word_as(body),
                crate::word_as(CHUNK_MODL),
                crate::word_as(CHUNK_MODT)
            )
        );
    }
    let hairs = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    save_form_list(e, hairs, CHUNK_HNAM);
    let eyes = typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(this))
    )
    .addr();
    save_form_list(e, eyes, CHUNK_ENAM);
    for sex in 0..2u32 {
        add_sex_marker(e, sex);
        save_face_vector(e, base, sex, (0x478, 0x3f8), CHUNK_FGGS);
        save_face_vector(e, base, sex, (0x498, 0x418), CHUNK_FGGA);
        save_face_vector(e, base, sex, (0x4b8, 0x438), CHUNK_FGTS);
        let word = u32::from(e.mem.u16(base + 0x4f8));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5950,
            crate::forms::tesform::add_chunk_half(
                e,
                crate::word_as(CHUNK_SNAM),
                crate::word_as(word)
            )
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_0cd0, tes_race_load(Ptr, Ptr) -> bool),
        entry!(0x0061_1e50, fn_00611e50(Ptr)),
        entry!(0x0061_49b0, tes_race_get_body_texture(Ptr, u32, u32, u32, u32, u8) -> bool),
    ]
}
