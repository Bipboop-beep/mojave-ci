//! FaceGen animation, model-map, head-build, matrix, and vector helpers converted from batch
//! `unplaced-a-009`.

use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::FAMILY;
use crate::{
    ai, animation, archives, cell_refs, crt, dispatch, env, extra_data, forms, game_update, magic,
    nimain, pathing, scene, setup, shader, sky,
};

/// Default `NiPoint3` global (`011f426c`).
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `BSFaceGenAnimationData` vtable (`01064e1c`) and class name global (`011d5744`).
const ANIM_DATA_VTABLE: u32 = 0x0106_4e1c;
const ANIM_DATA_CLASS_GLOBAL: u32 = 0x011d_5744;
/// `.egm` suffix string (`010656a4`).
const EGM_SUFFIX: u32 = 0x0106_56a4;
/// `"FaceGenFace"` string (`0104b3b4`).
const FACE_GEN_FACE: u32 = 0x0104_b3b4;
/// `1.0` (`f64`, `01012070`) and alpha clamp target (`4.0`, `f32`, `0101e570`).
const DOUBLE_ONE: u32 = 0x0101_2070;
const ALPHA_LIMIT: u32 = 0x0101_e570;
/// Global `BSFaceGenManager` singleton pointer (`011d59e8`) and default material offset (`+0x1198`).
const FACE_GEN_GLOBAL: u32 = 0x011d_59e8;
const GLOBAL_MATERIAL_OFFSET: u32 = 0x1198;
/// Source file paths for memory context scopes.
const FACE_GEN_MANAGER_SOURCE: u32 = 0x0106_5720;
const FACE_GEN_MODEL_SOURCE: u32 = 0x0106_5b00;
/// Format strings and part names used during head construction and update.
const MESHES_FORMAT: u32 = 0x0101_9710;
const TEXTURES_FORMAT: u32 = 0x0106_57f8;
const HEAD_ROTATION_ANGLE: u32 = 0x0101_6b78;
const TEXTURE_LOADER: u32 = 0x011d_ea10;
const EYE_LEFT_NAME: u32 = 0x0104_aac0;
const EYE_RIGHT_NAME: u32 = 0x0104_aab0;
const DEFAULT_EYE_TEXTURE: u32 = 0x0106_5804;
const HEAD_SETTING: u32 = 0x011d_5adc;
const SHADER_KIND_RTTI: u32 = 0x0120_0464;
const EYE_LINK_VALUE: u32 = 0x0101_e2bc;
const ACCESSORY_NAME: u32 = 0x0106_57e4;
const HAIR_NAME: u32 = 0x0104_aad0;
const EMPTY_TEXT: u32 = 0x0101_1584;
const TEXTURES_FOLDER: u32 = 0x0101_d7fc;
const TINT_FORMAT: u32 = 0x0101_9f08;
const TINT_SUFFIX: u32 = 0x0106_582c;
const COLOR_DIVISOR: u32 = 0x0101_e568;
const DEFAULT_TEXTURE_GLOBAL: u32 = 0x011f_9510;
const CENTER_FACTOR: u32 = 0x0101_6248;
/// Matrix assertion source string (`01065830`), line `0x24F`, and string-map vtable (`01065870`).
const MATRIX_ASSERT_FILE: u32 = 0x0106_5830;
const MATRIX_ASSERT_LINE: u32 = 0x24f;
const STRING_MAP_VTABLE: u32 = 0x0106_5870;
/// `BSFaceGenModelExtraData` tag global (`011d5b50`) and `"FMD"` literal (`01065c8c`).
const MODEL_TAG_GLOBAL: u32 = 0x011d_5b50;
const MODEL_TAG_TEXT: u32 = 0x0106_5c8c;

/// Overridable or non-native callees kept as `e.call`.
const FACE_GEN_MODEL: u32 = 0x0065_1b50; // overridable
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const COORD_ELEMENT_CONSTRUCT: u32 = 0x0044_9610;
const COORD_ELEMENT_DESTRUCT: u32 = 0x0044_9680;
const STRING_FORMAT: u32 = 0x0040_6f60;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const SWAP_TEXTURES: u32 = 0x0048_afe0;

/// Virtual table slots used in head LOD swap and head build/update.
const SLOT_MODEL_DATA: u32 = 0x1c;
const SLOT_SET_CHILD: u32 = 0xf8;
const SLOT_NODE_0128: u32 = 0x128;
const SLOT_SET_TEXTURE: u32 = 0xf0;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_GET_OBJECT_BY_NAME: u32 = 0x9c;
const SLOT_SHADER_SET_TEXTURE: u32 = 0x100;
const SLOT_SHADER_SET_TINT: u32 = 0xfc;
const SLOT_SHADER_UPDATE: u32 = 0xc0;

/// Stack-frame helper addressed as `EBP - offset`.
struct Frame {
    top: u32,
}

impl Frame {
    fn at(&self, offset: u32) -> u32 {
        self.top - offset
    }
}

/// Reads the word held at offset 0 of a smart pointer or `BSStringT` (`00559450`).
fn held(e: &mut Engine, holder: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
}

/// Constructs an `NiPointer` at `slot` with `object` (`00633c90`).
fn ptr_construct(e: &mut Engine, slot: u32, object: u32) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(slot), Ptr::new(object))
    )
    .addr()
}

/// Destroys an `NiPointer` at `slot` (`0045cec0`).
fn ptr_destruct(e: &mut Engine, slot: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(slot))
    );
}

/// Assigns a raw object pointer into an `NiPointer` at `slot` (`0066b0d0`).
fn ptr_assign(e: &mut Engine, slot: u32, object: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(object))
    )
    .addr()
}

/// Assigns an `NiPointer` from another `NiPointer` (`006e5cc0`).
fn ptr_assign_from(e: &mut Engine, dest: u32, src: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(dest), Ptr::new(src))
    )
}

/// Constructs an empty `BSStringT` at `slot` (`004037b0`).
fn str_construct(e: &mut Engine, slot: u32) {
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, Ptr::new(slot))
    );
}

/// Destroys a `BSStringT` at `slot` (`004037d0`).
fn str_destruct(e: &mut Engine, slot: u32) {
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, Ptr::new(slot))
    );
}

/// Constructs a `NiFixedString` at `slot` from `text` (`00438170`).
fn fixed_str_construct(e: &mut Engine, slot: u32, text: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, Ptr::new(slot), text)
    )
    .addr()
}

/// Destroys a `NiFixedString` at `slot` (`004381b0`).
fn fixed_str_destruct(e: &mut Engine, slot: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, Ptr::new(slot))
    );
}

/// Acquires the FaceGen manager lock (`00652140`).
fn fg_lock(e: &mut Engine) {
    typed_call!(FAMILY, 0x0065_2140, super::manager::lock(e));
}

/// Releases the FaceGen manager lock (`00652190`).
fn fg_unlock(e: &mut Engine) {
    typed_call!(FAMILY, 0x0065_2190, super::manager::unlock(e));
}

/// Enters a memory-context scope guard (`00404eb0`).
fn scope_enter(e: &mut Engine, guard: u32, id: u32, mode: u8, source: u32, line: u32) {
    typed_call!(
        scene::FAMILY,
        0x0040_4eb0,
        scene::helpers::scope_enter(e, Ptr::new(guard), id, mode, source, line)
    );
}

/// Leaves a memory-context scope guard (`00404ee0`).
fn scope_leave(e: &mut Engine, guard: u32) {
    typed_call!(
        scene::FAMILY,
        0x0040_4ee0,
        scene::helpers::scope_leave(e, Ptr::new(guard))
    );
}

/// Copies the three words of `DEFAULT_POINT` (`011f426c`) into `target`.
fn copy_default_point(e: &mut Engine, target: u32) {
    for index in 0..3 {
        let word = e.global::<u32>(DEFAULT_POINT + 4 * index);
        e.mem.set_u32(target + 4 * index, word);
    }
}

/// Stores `value` (quieting signaling NaNs) into array at `this + offset` when `index < limit`.
fn store_array_below(e: &mut Engine, this: Ptr, index: i32, value: u32, limit: i32, offset: u32) {
    if index < limit {
        typed_call!(
            FAMILY,
            0x0064_9a50,
            set_array_float_element(
                e,
                Ptr::new(this.addr() + offset),
                index as u32,
                x87_quiet_bits(value),
            )
        );
    }
}

/// Reads the model pointer held at `+8` of the entry inside `value`.
fn entry_model(e: &mut Engine, value: u32) -> u32 {
    let entry = held(e, value);
    held(e, entry.wrapping_add(8))
}

/// Truncates `value` via `_ftol2_sse` (`00ec62c0`) and keeps the low byte.
fn ftol_u8(e: &mut Engine, value: f64) -> u8 {
    typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value); registers value).u8()
}

/// Reads shader type (`00441110`) as signed `i32`.
fn shader_type(e: &mut Engine, property: u32) -> i32 {
    typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, crate::word_as(property))
    ) as i32
}

/// Fetches property slot `kind` on `object` (`00a59d30`).
fn get_property(e: &mut Engine, object: u32, kind: i32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, object, kind)
    )
}

/// Reads element address `(row, column)` in a FaceGen float matrix.
fn matrix_element(e: &mut Engine, matrix: u32, row: u32, column: u32) -> u32 {
    e.with_stack(8, |e, result| {
        let at = typed_call!(
            forms::FAMILY,
            0x0060_b370,
            forms::methods::tesnpc_construct(e, Ptr::new(matrix), result, row)
        );
        typed_call!(
            env::FAMILY,
            0x0062_9ab0,
            env::loadedareabound::fn_00629ab0(e, at, column as i32)
        )
        .addr()
    })
}

/// Shared body for empty `std::vector` constructors (`0065c630`, `0065c750`, `0065cca0`, `0065cdd0`).
fn construct_std_vector(
    e: &mut Engine,
    this: Ptr,
    initialize_storage: fn(&mut Engine, Ptr) -> bool,
) -> Ptr {
    let allocator = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), this.addr());
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, slot));
        e.mem.u32(slot.addr())
    });
    typed_call!(
        super::FAMILY,
        0x0065_d3a0,
        super::unplaced_a_007::construct_vector_base(e, this, allocator)
    );
    initialize_storage(e, this);
    this
}

/// Reads the two-word iterator written by `getter` into a stack temporary.
fn vector_begin_pair(e: &mut Engine, this: Ptr) -> (u32, u32) {
    e.with_stack(8, |e, slot| {
        let at = typed_call!(
            FAMILY,
            0x0065_f550,
            super::vectors::end_iterator(e, this, slot)
        )
        .addr();
        (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)))
    })
}

fn vector_end_pair(e: &mut Engine, this: Ptr) -> (u32, u32) {
    e.with_stack(8, |e, slot| {
        let at = typed_call!(
            forms::FAMILY,
            0x0044_a170,
            forms::word_vector::word_vector_begin(e, this.addr(), slot.addr())
        );
        (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)))
    })
}

// ---------------------------------------------------------------------------
// BSFaceGenAnimationData constructor & array setters (run_00649530)
// ---------------------------------------------------------------------------

// Typed from 00649680
/// Constructs a `BSFaceGenAnimationData` instance, initializing its base `NiExtraData`,
/// vtable, twelve keyframe arrays, three lists, point/bitset members, and default fields.
pub fn anim_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    let base_value = typed_call!(FAMILY, 0x0064_99d0, anim_data_class_name(e));
    typed_call!(
        nimain::FAMILY,
        0x00a7_b440,
        nimain::extra_data::construct_with_name(e, this, Ptr::new(base_value))
    );
    e.mem.set_u32(object, ANIM_DATA_VTABLE);
    let arrays: [(u32, Option<(u32, u32)>); 15] = [
        (0x10, Some((1, 0xf))),
        (0x24, Some((1, 0xf))),
        (0x38, Some((2, 0x11))),
        (0x4c, Some((0, 0x10))),
        (0x60, Some((3, 1))),
        (0x74, Some((1, 0xf))),
        (0x88, None),
        (0x94, Some((2, 0x11))),
        (0xa8, Some((2, 0x11))),
        (0xbc, None),
        (0xc8, Some((0, 0x10))),
        (0xdc, Some((0, 0x10))),
        (0xf0, None),
        (0xfc, Some((3, 1))),
        (0x110, Some((3, 1))),
    ];
    for (offset, words) in arrays {
        match words {
            Some((first, second)) => {
                typed_call!(
                    FAMILY,
                    0x0064_eb60,
                    super::keyframe::construct(e, Ptr::new(object + offset), first, second)
                );
            }
            None => {
                typed_call!(
                    animation::FAMILY,
                    0x0048_f200,
                    animation::anim_object::list_construct(e, Ptr::new(object + offset))
                );
            }
        }
    }
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, object + 0x124)
    );
    typed_call!(
        ai::FAMILY,
        0x0096_a2d0,
        ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(object + 0x1a0))
    );
    e.mem.set_u32(object + 0xc, 0);
    copy_default_point(e, object + 0x124);
    for offset in [0x18b, 0x188, 0x18c, 0x18e, 0x191] {
        e.mem.set_u8(object + offset, 0);
    }
    e.mem.set_u32(object + 0x194, x87_store32(0.0));
    e.mem.set_u32(object + 0x174, 0);
    for offset in [0x178, 0x17c, 0x140, 0x144] {
        e.mem.set_u32(object + offset, x87_store32(0.0));
    }
    e.mem.set_u32(object + 0x148, 0);
    e.mem.set_u8(object + 0x14c, 1);
    for offset in [0x138, 0x13c, 0x130, 0x134] {
        e.mem.set_u32(object + offset, x87_store32(0.0));
    }
    for offset in (0x150..=0x170).step_by(4) {
        e.mem.set_u32(object + offset, x87_store32(0.0));
    }
    e.mem.set_u8(object + 0x189, 1);
    e.mem.set_u8(object + 0x18d, 0);
    copy_default_point(e, object + 0x124);
    e.mem.set_u8(object + 0x18f, 0);
    e.mem.set_u8(object + 0x190, 0);
    this
}

// Typed from 006499c0
/// Returns the static RTTI address `011d57a4` for `BSFaceGenAnimationData`.
pub fn anim_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011d_57a4
}

// Typed from 006499d0
/// Returns the static class-name global at `011d5744`.
pub fn anim_data_class_name(e: &mut Engine) -> u32 {
    e.global::<u32>(ANIM_DATA_CLASS_GLOBAL)
}

// Typed from 00649a20
/// Sets expression weight `index` (when `< 15`) in the keyframe array at `+0x10`.
pub fn anim_data_set_expression(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    store_array_below(e, this, index, value, 0xf, 0x10);
}

// Typed from 00649a50
/// Stores `value` (quieting signaling NaNs) at element `index` of the float array pointed to by
/// `this + 0xC`.
pub fn set_array_float_element(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let array = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(
        array.wrapping_add(index.wrapping_mul(4)),
        x87_quiet_bits(value),
    );
}

// Typed from 00649a70
/// Sets modifier weight `index` (when `< 17`) in the keyframe array at `+0x94`.
pub fn anim_data_set_modifier(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    store_array_below(e, this, index, value, 0x11, 0x94);
}

// Typed from 00649ae0
/// Sets phoneme weight `index` (when `< 16`) in the keyframe array at `+0xC8`.
pub fn anim_data_set_phoneme(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    store_array_below(e, this, index, value, 0x10, 0xc8);
}

// Typed from 00649b50
/// Sets custom weight `index` (when `< 1`) in the keyframe array at `+0xFC`.
pub fn anim_data_set_custom(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    store_array_below(e, this, index, value, 1, 0xfc);
}

// ---------------------------------------------------------------------------
// BSFaceGenModelMap lookup & maintenance (run_006502f0..run_00650910)
// ---------------------------------------------------------------------------

// Typed from 006502f0
/// Looks up `key` in the FaceGen model map at `this + 4` under the FaceGen lock, copying the
/// entry's model pointer to `pointer` and its `+8` member to `target`.
pub fn model_map_lookup(e: &mut Engine, this: Ptr, key: u32, pointer: Ptr, target: Ptr) -> bool {
    fg_lock(e);
    e.with_stack(4, |e, local| {
        ptr_construct(e, local.addr(), 0);
        let mut found = false;
        if typed_call!(
            pathing::FAMILY,
            0x006c_62d0,
            pathing::ni_pointer_map::map_get(e, Ptr::new(this.addr() + 4), key, local)
        ) {
            let entry = held(e, local.addr());
            ptr_assign_from(e, pointer.addr(), entry.wrapping_add(8));
            let object = held(e, pointer.addr());
            let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
            typed_call!(
                cell_refs::FAMILY,
                0x0044_b300,
                cell_refs::operations::modelloader_initialize_3(e, target, Ptr::new(value))
            );
            found = true;
        }
        fg_unlock(e);
        ptr_destruct(e, local.addr());
        found
    })
}

// Typed from 006505d0
/// Returns the word held by the holder at `this + 8`, or `0` if that holder pointer is null.
pub fn holder_at_8_get(e: &mut Engine, this: Ptr) -> u32 {
    let holder = e.mem.u32(this.addr() + 8);
    if holder == 0 {
        return 0;
    }
    held(e, holder)
}

// Typed from 00650600
/// Returns the word held by the holder at `this + 0xC`, or `0` if that holder pointer is null.
pub fn holder_at_c_get(e: &mut Engine, this: Ptr) -> u32 {
    let holder = e.mem.u32(this.addr() + 0xc);
    if holder == 0 {
        return 0;
    }
    held(e, holder)
}

// Typed from 00650780
/// Looks up `name` (falling back to replacing its last extension with `.egm`) in the model map
/// at `this + 4` and kills the found entry's texture data via `kill_texture_data`.
pub fn model_map_kill_texture_by_name(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
    if name.is_null() || e.mem.i8(name.addr()) == 0 {
        return false;
    }
    e.with_stack(0x108, |e, frame| {
        let local = frame.addr();
        let buffer = local + 4;
        ptr_construct(e, local, 0);
        fg_lock(e);
        let map = this.addr() + 4;
        if !typed_call!(
            pathing::FAMILY,
            0x006c_62d0,
            pathing::ni_pointer_map::map_get(e, Ptr::new(map), name.addr(), Ptr::new(local))
        ) {
            typed_call!(
                crt::FAMILY,
                0x0040_6d30,
                crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), 0x104, name)
            );
            let dot = typed_call!(
                dispatch::FAMILY,
                0x0040_ab30,
                dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    Ptr::new(buffer),
                    u32::from(b'.')
                )
            )
            .addr();
            if dot != 0 {
                e.mem.set_u8(dot, 0);
                typed_call!(
                    crt::FAMILY,
                    0x0040_6d50,
                    crt::game_wrappers::strcat_s(e, Ptr::new(buffer), 0x104, Ptr::new(EGM_SUFFIX))
                );
                typed_call!(
                    pathing::FAMILY,
                    0x006c_62d0,
                    pathing::ni_pointer_map::map_get(e, Ptr::new(map), buffer, Ptr::new(local))
                );
            }
        }
        let mut found = false;
        if held(e, local) != 0 {
            let entry = held(e, local);
            let object = held(e, entry.wrapping_add(8));
            typed_call!(FAMILY, 0x0065_c400, kill_texture_data(e, Ptr::new(object)));
            found = true;
        }
        fg_unlock(e);
        ptr_destruct(e, local);
        found
    })
}

// Typed from 00650910
/// Returns the budget limit word at `this + 0x18 + 4 * kind`.
pub fn model_map_budget_limit(e: &mut Engine, this: Ptr, kind: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x18)
            .wrapping_add(kind.wrapping_mul(4)),
    )
}

// Typed from 00650930
/// Sums the EGM (`kind == 0`) or EGT (`kind == 1`) byte size across all entries in the model
/// map at `this + 4` under the FaceGen lock.
pub fn model_map_total_size(e: &mut Engine, this: Ptr, kind: u32) -> u32 {
    e.with_stack(12, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let value = frame.addr() + 8;
        e.mem.set_u32(key, 0);
        ptr_construct(e, value, 0);
        let mut total = 0u32;
        fg_lock(e);
        let map = this.addr() + 4;
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            typed_call!(
                pathing::FAMILY,
                0x0055_9120,
                pathing::obstacle_containers::reference_map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            let size = match kind {
                0 => {
                    let model = entry_model(e, value);
                    typed_call!(
                        FAMILY,
                        0x0065_c110,
                        super::sizes::egm_size(e, Ptr::new(model))
                    )
                }
                1 => {
                    let model = entry_model(e, value);
                    typed_call!(
                        FAMILY,
                        0x0065_c490,
                        super::sizes::egt_size(e, Ptr::new(model))
                    )
                }
                _ => continue,
            };
            total = size.wrapping_add(total);
        }
        fg_unlock(e);
        ptr_destruct(e, value);
        total
    })
}

// Typed from 00650a30
/// Cleans up the FaceGen model map: removes single-reference entries and attempts to unload
/// EGM/EGT data on remaining entries, clearing `this + 0x20` when none refused.
pub fn model_map_cleanup(e: &mut Engine, this: Ptr, wait: u8) {
    e.with_stack(12, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let value = frame.addr() + 8;
        e.mem.set_u32(key, 0);
        ptr_construct(e, value, 0);
        let locked = if wait == 0 {
            typed_call!(FAMILY, 0x0065_2160, super::manager::try_lock(e))
        } else {
            fg_lock(e);
            wait
        };
        if locked != 0 {
            let mut refused = false;
            let map = this.addr() + 4;
            let first = typed_call!(
                scene::FAMILY,
                0x004b_9ba0,
                scene::maths::map_first(e, Ptr::new(map))
            );
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                typed_call!(
                    pathing::FAMILY,
                    0x0055_9120,
                    pathing::obstacle_containers::reference_map_get_next(
                        e,
                        Ptr::new(map),
                        Ptr::new(position),
                        Ptr::new(key),
                        Ptr::new(value),
                    )
                );
                let model = entry_model(e, value);
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, model)) == 1 {
                    let removed = e.mem.u32(key);
                    typed_call!(
                        ai::FAMILY,
                        0x0040_5430,
                        ai::combat_threat_map::remove_at(e, Ptr::new(map), removed)
                    );
                    continue;
                }
                if held(e, value) == 0 {
                    continue;
                }
                if entry_model(e, value) == 0 {
                    continue;
                }
                let model = entry_model(e, value);
                if !typed_call!(FAMILY, 0x0065_c090, unload_egm_data(e, Ptr::new(model))) {
                    refused = true;
                }
                let model = entry_model(e, value);
                typed_call!(FAMILY, 0x0065_c3a0, unload_egt_data(e, Ptr::new(model)));
            }
            if !refused {
                e.mem.set_u8(this.addr() + 0x20, 0);
            }
            fg_unlock(e);
        }
        ptr_destruct(e, value);
    });
}

// Typed from 00650ba0
/// Trims EGM and EGT memory usage in the model map until each kind fits within its budget or
/// eviction stops reducing the total.
pub fn model_map_trim(e: &mut Engine, this: Ptr, model: u32) {
    let mut margin = 0u32;
    fg_lock(e);
    for kind in 0..2u32 {
        if model != 0 {
            let holder = held(e, model.wrapping_add(8));
            let size = if kind == 0 {
                typed_call!(
                    FAMILY,
                    0x0065_c110,
                    super::sizes::egm_size(e, Ptr::new(holder))
                )
            } else {
                typed_call!(
                    FAMILY,
                    0x0065_c490,
                    super::sizes::egt_size(e, Ptr::new(holder))
                )
            };
            if size != 0 {
                continue;
            }
            margin = 10;
        }
        let mut current = typed_call!(FAMILY, 0x0065_0930, model_map_total_size(e, this, kind));
        loop {
            let wanted = current.wrapping_add(margin);
            let limit = typed_call!(FAMILY, 0x0065_0910, model_map_budget_limit(e, this, kind));
            if wanted <= limit {
                break;
            }
            let before = current;
            typed_call!(
                FAMILY,
                0x0065_0cb0,
                model_map_evict_oldest(e, this, kind, model)
            );
            current = typed_call!(FAMILY, 0x0065_0930, model_map_total_size(e, this, kind));
            if current == before {
                break;
            }
        }
    }
    fg_unlock(e);
}

// Typed from 00650cb0
/// Evicts the oldest non-matching map entry with non-zero size for `kind` (0 = EGM, 1 = EGT).
pub fn model_map_evict_oldest(e: &mut Engine, this: Ptr, kind: u32, model: u32) {
    e.with_stack(16, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let value = frame.addr() + 8;
        let best = frame.addr() + 12;
        e.mem.set_u32(key, 0);
        ptr_construct(e, value, 0);
        ptr_construct(e, best, 0);
        let now = typed_call!(
            game_update::FAMILY,
            0x0045_7fe0,
            game_update::readers::ticks(e)
        );
        fg_lock(e);
        let map = this.addr() + 4;
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            typed_call!(
                pathing::FAMILY,
                0x0055_9120,
                pathing::obstacle_containers::reference_map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            if (typed_call!(
                scene::FAMILY,
                0x0082_2510,
                scene::frame::word_equals(e, Ptr::new(value), model)
            ) & 0xff)
                != 0
            {
                continue;
            }
            let size = match kind {
                0 => {
                    let entry = entry_model(e, value);
                    typed_call!(
                        FAMILY,
                        0x0065_c110,
                        super::sizes::egm_size(e, Ptr::new(entry))
                    )
                }
                1 => {
                    let entry = entry_model(e, value);
                    typed_call!(
                        FAMILY,
                        0x0065_c490,
                        super::sizes::egt_size(e, Ptr::new(entry))
                    )
                }
                _ => 0,
            };
            if size == 0 {
                continue;
            }
            if held(e, best) == 0 {
                ptr_assign_from(e, best, value);
            } else {
                let entry = held(e, value);
                let age = now.wrapping_sub(e.mem.u32(entry.wrapping_add(0xc)));
                let kept = held(e, best);
                let kept_age = now.wrapping_sub(e.mem.u32(kept.wrapping_add(0xc)));
                if age > kept_age {
                    ptr_assign_from(e, best, value);
                }
            }
        }
        if held(e, best) != 0 {
            match kind {
                0 => {
                    let entry = entry_model(e, best);
                    typed_call!(FAMILY, 0x0065_c090, unload_egm_data(e, Ptr::new(entry)));
                }
                1 => {
                    let entry = entry_model(e, best);
                    typed_call!(FAMILY, 0x0065_c3a0, unload_egt_data(e, Ptr::new(entry)));
                }
                _ => {}
            }
        }
        fg_unlock(e);
        ptr_destruct(e, best);
        ptr_destruct(e, value);
    });
}

// ---------------------------------------------------------------------------
// FaceGen LOD swap & shader-property helper (run_00653e50)
// ---------------------------------------------------------------------------

struct FaceLodLocals {
    geometry_pointer: u32,
    strings: [u32; 6],
    coordinates: u32,
}

fn destroy_face_lod_locals(e: &mut Engine, locals: &FaceLodLocals) {
    typed_call!(
        crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(locals.coordinates),
            0x20,
            4,
            COORD_ELEMENT_DESTRUCT,
        )
    );
    for string in locals.strings.iter().rev() {
        str_destruct(e, *string);
    }
    ptr_destruct(e, locals.geometry_pointer);
}

// Typed from 00654640
/// Wraps `object` in a stack `NiPointer`, forwards it with an output pointer to `0057c5d0` on
/// `this + 0x24`, and destroys both temporary pointers.
pub fn replace_property_holder(e: &mut Engine, this: Ptr, object: u32) {
    e.with_stack(8, |e, locals| {
        let wrapper = locals.addr();
        let out = wrapper + 4;
        ptr_construct(e, wrapper, object);
        typed_call!(
            cell_refs::FAMILY,
            0x0057_c5d0,
            cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_2(
                e,
                this.byte_add(0x24),
                out,
                wrapper,
            )
        );
        ptr_destruct(e, out);
        ptr_destruct(e, wrapper);
    });
}

// Typed from 00653e50
/// Swaps every `"FaceGenFace"` child of `node` between low-LOD (`kind == 0`) and high-LOD
/// (`kind == 1`) meshes, transferring transform, shader property, vertex bounds, and alpha.
pub fn swap_face_lod(e: &mut Engine, node: u32, kind: u32) {
    e.with_stack(0x140, |e, frame| {
        let at = |k: u32| frame.addr() + 0x140 - k;
        let mut index = 0u32;
        while index
            < u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, crate::word_as(node))
            ))
        {
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, crate::word_as(node), index)
            )
            .addr();
            index += 1;
            if child == 0 {
                continue;
            }
            let owner = typed_call!(
                extra_data::FAMILY,
                0x0041_3f40,
                extra_data::records::plane_center(e, child)
            );
            let name = typed_call!(
                dispatch::FAMILY,
                0x0043_b1b0,
                dispatch::forward::modelloader_forward(e, Ptr::new(owner))
            );
            if typed_call!(
                dispatch::FAMILY,
                0x0040_8b20,
                dispatch::forward::forward_strcmp(e, name, FACE_GEN_FACE)
            ) != 0
            {
                continue;
            }
            let child_index = index - 1;
            let model = e.vcall(child, SLOT_MODEL_DATA, &[]).u32();
            let looked_up = typed_call!(
                FAMILY,
                0x0065_30e0,
                super::model_files::slot_answer(e, model)
            );
            let locals = FaceLodLocals {
                geometry_pointer: at(0x11c),
                strings: [at(0x118), at(0x110), at(0x24), at(0xbc), at(0xd8), at(0xec)],
                coordinates: at(0xb4),
            };
            ptr_construct(e, locals.geometry_pointer, 0);
            e.mem.set_u32(at(0xdc), 0);
            for string in locals.strings {
                str_construct(e, string);
            }
            e.call(
                VECTOR_CONSTRUCTOR_ITERATOR,
                &args![
                    locals.coordinates,
                    0x20u32,
                    4u32,
                    COORD_ELEMENT_CONSTRUCT,
                    COORD_ELEMENT_DESTRUCT
                ],
            );
            let coordinates = typed_call!(FAMILY, 0x0065_21e0, super::coords::face_coordinates(e));
            typed_call!(
                FAMILY,
                0x0065_29a0,
                super::coords::copy_coordinates(e, coordinates, locals.coordinates, 0, 0)
            );
            let source = typed_call!(FAMILY, 0x0065_05d0, holder_at_8_get(e, Ptr::new(looked_up)));
            let base_name = at(0x118);
            typed_call!(
                FAMILY,
                0x0065_3620,
                super::model_files::nif_file(e, base_name, source)
            );
            let nif = at(0x110);
            match kind {
                0 => {
                    let text = held(e, base_name);
                    typed_call!(
                        FAMILY,
                        0x0065_3a10,
                        super::model_files::low_lod_file(e, nif, text)
                    );
                }
                1 => {
                    let text = held(e, base_name);
                    typed_call!(
                        FAMILY,
                        0x0065_3c40,
                        super::model_files::nif_before_underscore(e, nif, text)
                    );
                }
                _ => {}
            }
            if held(e, nif) == 0 {
                destroy_face_lod_locals(e, &locals);
                return;
            }
            let (folder, file) = (at(0xd0), at(0x30));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, folder));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
            let path = held(e, nif);
            typed_call!(
                archives::FAMILY,
                0x00af_d270,
                archives::finder::hash_path(e, Ptr::new(path), Ptr::new(folder), Ptr::new(file))
            );
            let path = held(e, nif);
            let found = typed_call!(
                archives::FAMILY,
                0x00af_6540,
                archives::find_file::entry_of_type(e, 0, folder, file, path)
            );
            if found == 0 {
                destroy_face_lod_locals(e, &locals);
                return;
            }
            let path = held(e, nif);
            let alternate = typed_call!(
                FAMILY,
                0x0065_37d0,
                super::model_files::egt_file(e, at(0xd8), path)
            );
            let path = held(e, nif);
            let tri = typed_call!(
                FAMILY,
                0x0065_36d0,
                super::model_files::tri_file(e, at(0xbc), path, -1)
            );
            let path_again = held(e, nif);
            let path = held(e, nif);
            let egm = typed_call!(
                FAMILY,
                0x0065_3520,
                super::model_files::egm_file(e, at(0x24), path, -1)
            );
            let model = e
                .call(
                    FACE_GEN_MODEL,
                    &args![egm, path_again, tri, alternate, 1u32, u32::MAX, 0u32],
                )
                .u32();
            let model_pointer = at(0x108);
            ptr_construct(e, model_pointer, model);
            let held_model = held(e, model_pointer);
            let cloned = typed_call!(
                FAMILY,
                0x0065_a910,
                super::model::make_mesh(
                    e,
                    Ptr::new(held_model),
                    locals.coordinates,
                    locals.geometry_pointer,
                )
            );
            if !cloned || held(e, locals.geometry_pointer) == 0 {
                ptr_destruct(e, model_pointer);
                destroy_face_lod_locals(e, &locals);
                return;
            }
            let fixed = at(0x12c);
            let label = fixed_str_construct(e, fixed, FACE_GEN_FACE);
            let geometry = held(e, locals.geometry_pointer);
            typed_call!(
                nimain::FAMILY,
                0x00a5_b950,
                nimain::object_net::set_name(e, crate::word_as(geometry), Ptr::new(label))
            );
            fixed_str_destruct(e, fixed);
            let geometry = held(e, locals.geometry_pointer);
            e.mem.set_u32(at(0xdc), geometry);
            let translate = typed_call!(
                cell_refs::FAMILY,
                0x0043_c490,
                cell_refs::fields::modelloader_member_address_at_58(e, Ptr::new(child))
            );
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, Ptr::new(geometry), translate)
            );
            let rotate = typed_call!(
                pathing::FAMILY,
                0x006a_9540,
                pathing::search::at_34(e, Ptr::new(child))
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_fa80,
                cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    Ptr::new(geometry),
                    Ptr::new(rotate),
                )
            );
            let scale_f32 = typed_call!(
                ai::FAMILY,
                0x009c_dae0,
                ai::fields::combatprocedureattackmelee_read_f32_at_64(e, Ptr::new(child))
            );
            let scale = f32::from_bits(x87_store32(x87_load32(scale_f32.to_bits())));
            typed_call!(
                animation::FAMILY,
                0x0044_0490,
                animation::bone::set_scale(e, Ptr::new(geometry), scale)
            );
            typed_call!(
                shader::FAMILY,
                0x00b5_7e30,
                shader::manager::prepare_object(e, geometry, 0, 0)
            );
            let own = get_property(e, geometry, 3);
            let theirs = get_property(e, child, 3);
            let process = at(0x104);
            typed_call!(
                cell_refs::FAMILY,
                0x004a_d0c0,
                cell_refs::methods::bipedanim_initialize(e, Ptr::new(process), 0x101)
            );
            let clone = typed_call!(
                nimain::FAMILY,
                0x00a5_d2c0,
                nimain::object::clone_with_process(e, Ptr::new(theirs), Ptr::new(process))
            )
            .addr();
            let word = typed_call!(FAMILY, 0x0065_46e0, shader_held_d0(e, Ptr::new(own)));
            typed_call!(
                dispatch::FAMILY,
                0x0053_9f20,
                dispatch::forward::tesland_forward_to_member_texturing_property_set(
                    e,
                    Ptr::new(clone),
                    word,
                )
            );
            typed_call!(
                FAMILY,
                0x0065_4640,
                replace_property_holder(e, Ptr::new(geometry), own)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_9410,
                cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    Ptr::new(geometry),
                    Ptr::new(clone),
                )
            );
            let word = typed_call!(
                magic::FAMILY,
                0x0040_30b0,
                magic::alchemy_item::addiction_item(e, crate::word_as(child))
            );
            typed_call!(
                setup::FAMILY,
                0x0087_4460,
                setup::pass::set_operations(e, Ptr::new(geometry), word)
            );
            let vertices = typed_call!(
                forms::FAMILY,
                0x004a_8090,
                forms::operations::bgssceneinfo_get_offset_2(e, Ptr::new(geometry))
            ) & 0xffff;
            let data = typed_call!(
                cell_refs::FAMILY,
                0x0054_95f0,
                cell_refs::methods::tesobjectcell_address_of_offset_2(e, Ptr::new(geometry))
            );
            if typed_call!(
                nimain::FAMILY,
                0x00a6_7360,
                nimain::geometry_data::lock_vertex_buffers(e, data, 1)
            ) {
                let iterator = at(0x128);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0053_4550,
                    cell_refs::tesland::fn_00534550(e, iterator)
                );
                let data = typed_call!(
                    cell_refs::FAMILY,
                    0x0054_95f0,
                    cell_refs::methods::tesobjectcell_address_of_offset_2(e, Ptr::new(geometry))
                );
                typed_call!(
                    nimain::FAMILY,
                    0x00a6_7410,
                    nimain::geometry_data::get_locked_vertices(e, data, Ptr::new(iterator))
                );
                if held(e, iterator) != 0 {
                    let data = typed_call!(
                        cell_refs::FAMILY,
                        0x0054_95f0,
                        cell_refs::methods::tesobjectcell_address_of_offset_2(
                            e,
                            Ptr::new(geometry)
                        )
                    );
                    let bound = typed_call!(
                        dispatch::FAMILY,
                        0x0046_0140,
                        dispatch::refs::at_10(e, data)
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x0065_6dc0,
                        compute_bound_from_vertices(e, bound, Ptr::new(iterator), vertices as i32,)
                    );
                }
            }
            let alpha = get_property(e, geometry, 2);
            if alpha != 0 {
                let val_f32 = typed_call!(
                    ai::FAMILY,
                    0x009a_9350,
                    ai::combat_utilities::sectors::float_at_38(e, Ptr::new(alpha))
                );
                if x87_load32(val_f32.to_bits()) < e.global::<f64>(DOUBLE_ONE) {
                    let limit = f32::from_bits(x87_quiet_bits(e.mem.u32(ALPHA_LIMIT)));
                    typed_call!(
                        FAMILY,
                        0x0065_4700,
                        set_alpha_property_value(e, Ptr::new(alpha), limit)
                    );
                }
            }
            e.vcall(node, SLOT_SET_CHILD, &args![child_index, geometry]);
            typed_call!(
                scene::FAMILY,
                0x00a5_a040,
                scene::properties::update_properties(e, Ptr::new(geometry))
            );
            let word = typed_call!(
                ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, Ptr::new(node))
            );
            e.vcall(node, SLOT_NODE_0128, &args![word, 0u32]);
            match kind {
                0 => {
                    typed_call!(
                        ai::FAMILY,
                        0x0065_46c0,
                        ai::fields::middle_high_process_set_idle_done_once(e, Ptr::new(node), 1)
                    );
                }
                1 => {
                    typed_call!(
                        ai::FAMILY,
                        0x0065_46c0,
                        ai::fields::middle_high_process_set_idle_done_once(e, Ptr::new(node), 0)
                    );
                }
                _ => {}
            }
            typed_call!(
                cell_refs::FAMILY,
                0x004a_d1d0,
                cell_refs::methods::bipedanim_set_slot(e, Ptr::new(process))
            );
            ptr_destruct(e, model_pointer);
            destroy_face_lod_locals(e, &locals);
        }
    });
}

// ---------------------------------------------------------------------------
// FaceGen head build, update & bound helpers (run_006546e0)
// ---------------------------------------------------------------------------

// Typed from 006546e0
/// Returns the word held in the member at `this + 0xD0`.
pub fn shader_held_d0(e: &mut Engine, this: Ptr) -> u32 {
    held(e, this.byte_add(0xd0).addr())
}

// Typed from 00654700
/// Stores `value` (quieting signaling NaNs) at `this + 0x38` and marks the object dirty via
/// `004bc480(this, 1)`.
pub fn set_alpha_property_value(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x38, x87_quiet_bits(value.to_bits()));
    typed_call!(
        forms::FAMILY,
        0x004b_c480,
        forms::lifecycle::set_counter(e, this, 1)
    );
}

// Typed from 00655270
/// Returns the FaceGen manager's default material property at `+0x1198`, or a null pointer from
/// a temporary `NiPointer` when the singleton is absent.
pub fn default_face_material(e: &mut Engine) -> u32 {
    let global = e.global::<u32>(FACE_GEN_GLOBAL);
    if global != 0 {
        return held(e, global.wrapping_add(GLOBAL_MATERIAL_OFFSET));
    }
    e.with_stack(4, |e, temporary| {
        let holder = ptr_construct(e, temporary.addr(), 0);
        let answer = held(e, holder);
        ptr_destruct(e, temporary.addr());
        answer
    })
}

// Typed from 00656d80
/// Returns `member_at_14` of the sub-object at `this + 0x24`, or `0` if null.
pub fn texture_format_holder(e: &mut Engine, this: Ptr) -> u32 {
    let member = e.mem.u32(this.addr() + 0x24);
    if member == 0 {
        return 0;
    }
    typed_call!(
        scene::FAMILY,
        0x007d_6bb0,
        scene::frame::member_at_14(e, Ptr::new(member))
    )
    .addr()
}

// Typed from 00656db0
/// Returns the default texture pointer held in the global at `011f9510`.
pub fn default_face_texture(e: &mut Engine) -> u32 {
    held(e, DEFAULT_TEXTURE_GLOBAL)
}

// Typed from 00656fd0
/// Copies the 3-word point dereferenced from `*(u32*)this` into `output`.
pub fn vertex_cursor_read(e: &mut Engine, this: Ptr, output: Ptr) {
    let source = e.mem.u32(this.addr());
    for index in 0..3 {
        let word = e.mem.u32(source.wrapping_add(4 * index));
        e.mem.set_u32(output.addr() + 4 * index, word);
    }
}

fn apply_shader_texture(e: &mut Engine, geometry: u32, texture: u32) {
    if held(e, texture) == 0 {
        return;
    }
    let object = held(e, geometry);
    let property = get_property(e, object, 3);
    let qualifies =
        property != 0 && shader_type(e, property) >= 8 && shader_type(e, property) <= 0xc;
    let shader = if qualifies { property } else { 0 };
    if shader != 0 {
        let image = held(e, texture);
        e.vcall(shader, SLOT_SET_TEXTURE, &args![0u32, 0u32, image]);
    }
}

fn attach_to(e: &mut Engine, holder: u32, geometry: u32) {
    let object = held(e, geometry);
    let node = e.mem.u32(holder);
    e.vcall(node, SLOT_ATTACH_CHILD, &args![object, 1u32]);
}

fn attach_geometry(e: &mut Engine, geometry: u32, matrix: u32, head: u32, skinned: u32, reset: u8) {
    let object = held(e, geometry);
    if !typed_call!(
        cell_refs::FAMILY,
        0x0043_fad0,
        cell_refs::operations::ni_pointer_address_of_offset(e, Ptr::new(object))
    )
    .is_null()
    {
        if reset != 0 {
            let object = held(e, geometry);
            typed_call!(
                cell_refs::FAMILY,
                0x004a_dde0,
                cell_refs::components::ni_pointer_call_member_offset_2(
                    e,
                    Ptr::new(object),
                    Ptr::new(0),
                )
            );
            let object = held(e, geometry);
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, Ptr::new(object), Ptr::new(DEFAULT_POINT))
            );
            let object = held(e, geometry);
            typed_call!(
                cell_refs::FAMILY,
                0x0043_fa80,
                cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    Ptr::new(object),
                    Ptr::new(matrix),
                )
            );
            attach_to(e, head, geometry);
        } else {
            attach_to(e, skinned, geometry);
        }
    } else {
        let object = held(e, geometry);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_fa80,
            cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                Ptr::new(object),
                Ptr::new(matrix),
            )
        );
        attach_to(e, head, geometry);
    }
}

fn name_geometry(e: &mut Engine, slot: u32, text: u32, geometry: u32) {
    let name = fixed_str_construct(e, slot, text);
    let object = held(e, geometry);
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, crate::word_as(object), Ptr::new(name))
    );
    fixed_str_destruct(e, slot);
}

fn load_texture(e: &mut Engine, path: u32, texture: u32) {
    let loader = e.global::<u32>(TEXTURE_LOADER);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_68c0,
        cell_refs::tes::tes_create_texture_image(
            e,
            crate::word_as(loader),
            Ptr::new(path),
            Ptr::new(texture),
            0,
            0,
        )
    );
}

fn head_model(
    e: &mut Engine,
    path: u32,
    egm_name: u32,
    tri_name: u32,
    alternate: u32,
    flag: u32,
) -> u32 {
    let text = held(e, path);
    let tri = typed_call!(
        FAMILY,
        0x0065_36d0,
        super::model_files::tri_file(e, tri_name, text, -1)
    );
    let mesh = held(e, path);
    let text = held(e, path);
    let egm = typed_call!(
        FAMILY,
        0x0065_3520,
        super::model_files::egm_file(e, egm_name, text, -1)
    );
    e.call(
        FACE_GEN_MODEL,
        &args![egm, mesh, tri, alternate, 1u32, 0xffff_ffffu32, flag],
    )
    .u32()
}

// Typed from 00655320
/// Builds and attaches the hair halves (or unsplit hair mesh) referenced at `data + 0x80`.
pub fn attach_hair_parts(e: &mut Engine, head: u32, skinned: u32, data: u32, reset: u8) {
    e.with_stack(0xc8, |e, base| {
        let frame = Frame {
            top: base.addr() + 0xc8,
        };
        let scope = frame.at(0x4c);
        let path = frame.at(0x64);
        let egm_name = frame.at(0x14);
        let tri_name = frame.at(0x1c);
        let unused_d = frame.at(0x24);
        let unused_e = frame.at(0x54);
        let texture = frame.at(0x5c);
        let geometry = frame.at(0x58);
        let matrix = frame.at(0x48);
        scope_enter(e, scope, 0x37, 1, FACE_GEN_MANAGER_SOURCE, 0xb3b);
        for string in [path, egm_name, tri_name, unused_d, unused_e] {
            str_construct(e, string);
        }
        ptr_construct(e, texture, 0);
        ptr_construct(e, geometry, 0);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = f32::from_bits(x87_quiet_bits(e.global::<u32>(HEAD_ROTATION_ANGLE)));
        typed_call!(
            cell_refs::FAMILY,
            0x0043_f850,
            cell_refs::model_requests::ni_matrix3_make_y_rotation(e, Ptr::new(matrix), angle)
        );
        if e.mem.u32(data + 0x80) != 0 {
            let mut half: i32 = 0;
            while half < 2 {
                let part = e.mem.u32(data + 0x80);
                let model_name = e.vcall(part + 0x24, 0x14, &args![]).u32();
                e.call(STRING_FORMAT, &args![path, MESHES_FORMAT, model_name]);
                let text = held(e, path);
                let mut egm = typed_call!(
                    FAMILY,
                    0x0065_3520,
                    super::model_files::egm_file(e, egm_name, text, half)
                );
                let text = held(e, path);
                let mut tri = typed_call!(
                    FAMILY,
                    0x0065_36d0,
                    super::model_files::tri_file(e, tri_name, text, half)
                );
                let mut model = 0u32;
                let first = frame.at(0x7c);
                let second = frame.at(0x70);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                typed_call!(
                    archives::FAMILY,
                    0x00af_d270,
                    archives::finder::hash_path(
                        e,
                        Ptr::new(egm),
                        Ptr::new(first),
                        Ptr::new(second)
                    )
                );
                let found = typed_call!(
                    archives::FAMILY,
                    0x00af_6540,
                    archives::find_file::entry_of_type(e, 0, first, second, egm)
                );
                if found == 0 {
                    if half == 0 {
                        let text = held(e, path);
                        egm = typed_call!(
                            FAMILY,
                            0x0065_3520,
                            super::model_files::egm_file(e, egm_name, text, -1)
                        );
                        let text = held(e, path);
                        tri = typed_call!(
                            FAMILY,
                            0x0065_36d0,
                            super::model_files::tri_file(e, tri_name, text, -1)
                        );
                        let text = held(e, path);
                        model = e
                            .call(
                                FACE_GEN_MODEL,
                                &args![egm, text, tri, 0u32, 1u32, half as u32, 0u32],
                            )
                            .u32();
                        half = 2;
                    }
                } else {
                    let text = held(e, path);
                    model = e
                        .call(
                            FACE_GEN_MODEL,
                            &args![egm, text, tri, 0u32, 1u32, half as u32, 0u32],
                        )
                        .u32();
                }
                if model != 0 {
                    typed_call!(
                        FAMILY,
                        0x0065_a910,
                        super::model::make_mesh(e, Ptr::new(model), data, geometry)
                    );
                }
                if held(e, geometry) != 0 {
                    if half == 1 {
                        let object = held(e, geometry);
                        typed_call!(
                            scene::FAMILY,
                            0x0045_0f90,
                            scene::trees::set_app_culled(e, Ptr::new(object), 1)
                        );
                    }
                    let name = typed_call!(
                        FAMILY,
                        0x0065_7820,
                        super::model_files::hair_name(e, frame.at(0xac), half)
                    );
                    name_geometry(e, frame.at(0xb8), name, geometry);
                    let value = f32::from_bits(x87_quiet_bits(e.mem.u32(data + 0x88)));
                    let object = held(e, geometry);
                    typed_call!(
                        FAMILY,
                        0x0065_3470,
                        super::model_files::apply_weighted(e, object, value)
                    );
                    let part = e.mem.u32(data + 0x80);
                    let texture_name = typed_call!(
                        cell_refs::FAMILY,
                        0x0040_8da0,
                        cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(part + 0x3c))
                    );
                    e.call(STRING_FORMAT, &args![path, TEXTURES_FORMAT, texture_name]);
                    let text = held(e, path);
                    load_texture(e, text, texture);
                    apply_shader_texture(e, geometry, texture);
                    let object = held(e, geometry);
                    if get_property(e, object, 0) == 0 {
                        let material = typed_call!(FAMILY, 0x0065_5270, default_face_material(e));
                        let object = held(e, geometry);
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0043_9410,
                            cell_refs::reference_lifecycle::ni_av_object_attach_property(
                                e,
                                Ptr::new(object),
                                Ptr::new(material),
                            )
                        );
                    }
                    attach_geometry(e, geometry, matrix, head, skinned, reset);
                }
                ptr_assign(e, geometry, 0);
                ptr_assign(e, texture, 0);
                half += 1;
            }
        }
        ptr_destruct(e, geometry);
        ptr_destruct(e, texture);
        for string in [unused_e, unused_d, tri_name, egm_name, path] {
            str_destruct(e, string);
        }
        scope_leave(e, scope);
    });
}

fn attach_eye(
    e: &mut Engine,
    frame: &Frame,
    data: u32,
    part_offset: u32,
    name: u32,
    name_slot: u32,
    reset: (u32, u32, u8),
) {
    let (head, skinned, flag) = reset;
    let path = frame.at(0x68);
    let egm_name = frame.at(0x14);
    let tri_name = frame.at(0x1c);
    let texture = frame.at(0x60);
    let geometry = frame.at(0x5c);
    let matrix = frame.at(0x48);
    let part = e.mem.u32(data + part_offset);
    if part == 0 {
        return;
    }
    let model_name = e.vcall(part, 0x14, &args![]).u32();
    e.call(STRING_FORMAT, &args![path, MESHES_FORMAT, model_name]);
    let text = held(e, path);
    let tri = typed_call!(
        FAMILY,
        0x0065_36d0,
        super::model_files::tri_file(e, tri_name, text, -1)
    );
    let mesh = held(e, path);
    let text = held(e, path);
    let egm = typed_call!(
        FAMILY,
        0x0065_3520,
        super::model_files::egm_file(e, egm_name, text, -1)
    );
    let model = e
        .call(
            FACE_GEN_MODEL,
            &args![egm, mesh, tri, 0u32, 1u32, 0xffff_ffffu32, 0u32],
        )
        .u32();
    if model != 0 {
        typed_call!(
            FAMILY,
            0x0065_a910,
            super::model::make_mesh(e, Ptr::new(model), data, geometry)
        );
    }
    if held(e, geometry) != 0 {
        name_geometry(e, name_slot, name, geometry);
        let eye_texture = e.mem.u32(data + 0x8c);
        if eye_texture != 0 {
            let texture_name = typed_call!(
                cell_refs::FAMILY,
                0x0040_8da0,
                cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(eye_texture + 0x24))
            );
            e.call(STRING_FORMAT, &args![path, TEXTURES_FORMAT, texture_name]);
            let text = held(e, path);
            load_texture(e, text, texture);
        } else {
            load_texture(e, DEFAULT_EYE_TEXTURE, texture);
        }
        apply_shader_texture(e, geometry, texture);
        attach_geometry(e, geometry, matrix, head, skinned, flag);
    }
    ptr_assign(e, geometry, 0);
    ptr_assign(e, texture, 0);
}

// Typed from 006558b0
/// Builds and attaches the left and right eye meshes referenced at `data + 0xD8` and `+0xDC`.
pub fn attach_eye_parts(e: &mut Engine, head: u32, skinned: u32, data: u32, reset: u8) {
    e.with_stack(0xa0, |e, base| {
        let frame = Frame {
            top: base.addr() + 0xa0,
        };
        let scope = frame.at(0x4c);
        let path = frame.at(0x68);
        let strings = [
            path,
            frame.at(0x14),
            frame.at(0x1c),
            frame.at(0x24),
            frame.at(0x54),
        ];
        let texture = frame.at(0x60);
        let geometry = frame.at(0x5c);
        let matrix = frame.at(0x48);
        scope_enter(e, scope, 0x37, 1, FACE_GEN_MANAGER_SOURCE, 0xba7);
        for string in strings {
            str_construct(e, string);
        }
        ptr_construct(e, texture, 0);
        ptr_construct(e, geometry, 0);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = f32::from_bits(x87_quiet_bits(e.global::<u32>(HEAD_ROTATION_ANGLE)));
        typed_call!(
            cell_refs::FAMILY,
            0x0043_f850,
            cell_refs::model_requests::ni_matrix3_make_y_rotation(e, Ptr::new(matrix), angle)
        );
        let targets = (head, skinned, reset);
        attach_eye(
            e,
            &frame,
            data,
            0xd8,
            EYE_LEFT_NAME,
            frame.at(0x7c),
            targets,
        );
        attach_eye(
            e,
            &frame,
            data,
            0xdc,
            EYE_RIGHT_NAME,
            frame.at(0x80),
            targets,
        );
        ptr_destruct(e, geometry);
        ptr_destruct(e, texture);
        for string in strings.iter().rev() {
            str_destruct(e, *string);
        }
        scope_leave(e, scope);
    });
}

// Typed from 00654720
/// Builds a full FaceGen head from `data`: creates and attaches its head parts, links parts 0
/// and 1 when enabled, attaches hair, eyes, and accessories, and returns `true`.
pub fn build_head_geometry(e: &mut Engine, head: u32, skinned: u32, data: u32, reset: u8) -> bool {
    e.with_stack(0x100, |e, base| {
        let frame = Frame {
            top: base.addr() + 0x100,
        };
        let scope = frame.at(0x5c);
        let texture = frame.at(0x78);
        let geometry = frame.at(0x74);
        let matrix = frame.at(0x54);
        let path = frame.at(0x70);
        let egm_name = frame.at(0x14);
        let tri_name = frame.at(0x24);
        let alternate_name = frame.at(0x2c);
        let unused = frame.at(0x64);
        let low_lod_name = frame.at(0x1c);
        let strings = [
            path,
            egm_name,
            tri_name,
            alternate_name,
            unused,
            low_lod_name,
        ];
        scope_enter(e, scope, 0x37, 1, FACE_GEN_MANAGER_SOURCE, 0xa48);
        let mut model = 0u32;
        ptr_construct(e, texture, 0);
        ptr_construct(e, geometry, 0);
        let mut first_eye = 0u32;
        let mut second_eye = 0u32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        for string in strings {
            str_construct(e, string);
        }
        let angle = f32::from_bits(x87_quiet_bits(e.global::<u32>(HEAD_ROTATION_ANGLE)));
        typed_call!(
            cell_refs::FAMILY,
            0x0043_f850,
            cell_refs::model_requests::ni_matrix3_make_y_rotation(e, Ptr::new(matrix), angle)
        );
        let models = data + 0x94;
        let textures = data + 0xa4;
        for part in 0..8u32 {
            let valid = |e: &mut Engine, list: u32| {
                if typed_call!(
                    dispatch::FAMILY,
                    0x0065_8930,
                    dispatch::scene::array_size(e, Ptr::new(list))
                ) == 0
                {
                    return false;
                }
                let at = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, list, part)
                );
                if e.mem.u32(at) == 0 {
                    return false;
                }
                let at = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, list, part)
                );
                let form = e.mem.u32(at);
                typed_call!(
                    forms::FAMILY,
                    0x0048_cee0,
                    forms::component_parts::string_part_length(e, form)
                ) != 0
            };
            if !valid(e, models) || !valid(e, textures) {
                continue;
            }
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, models, part)
            );
            let form = e.mem.u32(at);
            let model_name = e.vcall(form, 0x14, &args![]).u32();
            e.call(STRING_FORMAT, &args![path, MESHES_FORMAT, model_name]);
            if e.mem.u32(data + 0xe0) == 0 && part == 0 {
                let text = held(e, path);
                typed_call!(
                    FAMILY,
                    0x0065_3a10,
                    super::model_files::low_lod_file(e, low_lod_name, text)
                );
                let mut found = 0u32;
                if held(e, low_lod_name) != 0 {
                    let first = frame.at(0xa4);
                    let second = frame.at(0x9c);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                    let text = held(e, low_lod_name);
                    typed_call!(
                        archives::FAMILY,
                        0x00af_d270,
                        archives::finder::hash_path(
                            e,
                            Ptr::new(text),
                            Ptr::new(first),
                            Ptr::new(second),
                        )
                    );
                    let text = held(e, low_lod_name);
                    found = typed_call!(
                        archives::FAMILY,
                        0x00af_6540,
                        archives::find_file::entry_of_type(e, 0, first, second, text)
                    );
                }
                if found != 0 {
                    let text = held(e, path);
                    typed_call!(
                        FAMILY,
                        0x0065_3a10,
                        super::model_files::low_lod_file(e, path, text)
                    );
                }
            }
            let mut alternate = 0u32;
            match part {
                0 => {
                    let asked = e.mem.u8(data + 0xd5) != 0 || {
                        let text = typed_call!(
                            game_update::FAMILY,
                            0x0040_8d60,
                            game_update::readers::setting_byte(e, HEAD_SETTING)
                        );
                        e.mem.u8(text) != 0
                    };
                    if asked {
                        let text = held(e, path);
                        alternate = typed_call!(
                            FAMILY,
                            0x0065_37d0,
                            super::model_files::egt_file(e, alternate_name, text)
                        );
                    }
                    model = head_model(e, path, egm_name, tri_name, alternate, 0);
                }
                1 => {
                    let text = held(e, path);
                    let alternate = typed_call!(
                        FAMILY,
                        0x0065_37d0,
                        super::model_files::egt_file(e, alternate_name, text)
                    );
                    model = head_model(e, path, egm_name, tri_name, alternate, 0);
                }
                2..=5 => {
                    model = head_model(e, path, egm_name, tri_name, 0, 0);
                }
                _ => {}
            }
            if model == 0 {
                continue;
            }
            if !typed_call!(
                FAMILY,
                0x0065_a910,
                super::model::make_mesh(e, Ptr::new(model), data, geometry)
            ) {
                continue;
            }
            if held(e, geometry) == 0 {
                continue;
            }
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, data + 0xb4, part)
            );
            let name = e.mem.u32(at);
            name_geometry(e, frame.at(0xc0), name, geometry);
            if part == 0 {
                first_eye = held(e, geometry);
            }
            if part == 1 {
                second_eye = held(e, geometry);
            }
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, textures, part)
            );
            let form = e.mem.u32(at);
            let texture_name = typed_call!(
                cell_refs::FAMILY,
                0x0040_8da0,
                cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(form))
            );
            e.call(STRING_FORMAT, &args![path, TEXTURES_FORMAT, texture_name]);
            let text = held(e, path);
            load_texture(e, text, texture);
            apply_shader_texture(e, geometry, texture);
            if part == 4 || part == 3 {
                let object = held(e, geometry);
                if get_property(e, object, 0) != 0 {
                    let object = held(e, geometry);
                    typed_call!(
                        nimain::FAMILY,
                        0x00a5_b230,
                        nimain::av_object::remove_property_discard(e, crate::word_as(object), 0)
                    );
                }
                let material = typed_call!(FAMILY, 0x0065_5270, default_face_material(e));
                let object = held(e, geometry);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0043_9410,
                    cell_refs::reference_lifecycle::ni_av_object_attach_property(
                        e,
                        Ptr::new(object),
                        Ptr::new(material),
                    )
                );
            }
            if part == 0 || part == 1 {
                let kind = typed_call!(
                    cell_refs::FAMILY,
                    0x004a_f350,
                    cell_refs::fields::bipedanim_return_constant_2(e)
                );
                let object = held(e, geometry);
                let existing = get_property(e, object, kind as i32);
                if existing != 0 {
                    let name = typed_call!(
                        forms::FAMILY,
                        0x0060_41c0,
                        forms::fields::tesnpc_read_global_u32_1(e)
                    );
                    typed_call!(
                        nimain::FAMILY,
                        0x00a5_b950,
                        nimain::object_net::set_name(e, crate::word_as(existing), Ptr::new(name))
                    );
                } else {
                    let block =
                        typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x4c));
                    let material = if block == 0 {
                        0
                    } else {
                        typed_call!(
                            nimain::FAMILY,
                            0x00a7_5650,
                            nimain::material_property::construct(e, Ptr::new(block))
                        )
                        .addr()
                    };
                    let name = typed_call!(
                        forms::FAMILY,
                        0x0060_41c0,
                        forms::fields::tesnpc_read_global_u32_1(e)
                    );
                    typed_call!(
                        nimain::FAMILY,
                        0x00a5_b950,
                        nimain::object_net::set_name(e, crate::word_as(material), Ptr::new(name))
                    );
                    let object = held(e, geometry);
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0043_9410,
                        cell_refs::reference_lifecycle::ni_av_object_attach_property(
                            e,
                            Ptr::new(object),
                            Ptr::new(material),
                        )
                    );
                }
            }
            let object = held(e, geometry);
            if !typed_call!(
                cell_refs::FAMILY,
                0x0043_fad0,
                cell_refs::operations::ni_pointer_address_of_offset(e, Ptr::new(object))
            )
            .is_null()
            {
                if reset != 0 {
                    let object = held(e, geometry);
                    typed_call!(
                        cell_refs::FAMILY,
                        0x004a_dde0,
                        cell_refs::components::ni_pointer_call_member_offset_2(
                            e,
                            Ptr::new(object),
                            Ptr::new(0),
                        )
                    );
                    let object = held(e, geometry);
                    typed_call!(
                        animation::FAMILY,
                        0x0044_0460,
                        animation::bone::set_translate(
                            e,
                            Ptr::new(object),
                            Ptr::new(DEFAULT_POINT),
                        )
                    );
                    let object = held(e, geometry);
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0043_fa80,
                        cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            Ptr::new(object),
                            Ptr::new(matrix),
                        )
                    );
                    attach_to(e, head, geometry);
                    let object = held(e, geometry);
                    let shader = get_property(e, object, 3);
                    let found = typed_call!(
                        dispatch::FAMILY,
                        0x0065_3270,
                        dispatch::scene::cast_if(e, SHADER_KIND_RTTI, shader)
                    );
                    if found != 0 {
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0044_1130,
                            cell_refs::model_requests::bs_shader_property_set_flag(
                                e,
                                Ptr::new(found),
                                1,
                                0,
                            )
                        );
                    }
                } else {
                    attach_to(e, skinned, geometry);
                }
            } else {
                let object = held(e, geometry);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0043_fa80,
                    cell_refs::reference_lifecycle::modelloader_initialize_count(
                        e,
                        Ptr::new(object),
                        Ptr::new(matrix),
                    )
                );
                attach_to(e, head, geometry);
            }
            let object = held(e, geometry);
            let property = get_property(e, object, 3);
            let qualifies =
                property != 0 && shader_type(e, property) >= 8 && shader_type(e, property) <= 0xc;
            if qualifies {
                typed_call!(
                    shader::FAMILY,
                    0x00b6_8d30,
                    shader::lighting_textures::load_normal(e, Ptr::new(property))
                );
            }
            model = 0;
            ptr_assign(e, texture, 0);
            ptr_assign(e, geometry, 0);
        }
        if typed_call!(
            forms::FAMILY,
            0x0060_5d20,
            forms::methods::tesnpc_query_get_bool_setting_value(e)
        ) != 0
            && first_eye != 0
            && second_eye != 0
        {
            let value = f32::from_bits(x87_quiet_bits(e.global::<u32>(EYE_LINK_VALUE)));
            typed_call!(
                forms::FAMILY,
                0x004b_3e60,
                forms::impact_records::snap_nodes(
                    e,
                    Ptr::new(first_eye),
                    Ptr::new(second_eye),
                    value,
                    0,
                    false,
                )
            );
        }
        if e.mem.u32(data + 0x80) != 0 {
            typed_call!(
                FAMILY,
                0x0065_5320,
                attach_hair_parts(e, head, skinned, data, reset)
            );
        }
        if e.mem.u32(data + 0xd8) != 0 && e.mem.u32(data + 0xdc) != 0 {
            typed_call!(
                FAMILY,
                0x0065_58b0,
                attach_eye_parts(e, head, skinned, data, reset)
            );
        }
        let mut iterator = data + 0xe4;
        while iterator != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, iterator));
            if e.mem.u32(node) == 0 {
                break;
            }
            let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, iterator));
            let accessory = e.mem.u32(node).wrapping_add(0x24);
            let model_name = e.vcall(accessory, 0x14, &args![]).u32();
            e.call(STRING_FORMAT, &args![path, MESHES_FORMAT, model_name]);
            let text = held(e, path);
            let tri = typed_call!(
                FAMILY,
                0x0065_36d0,
                super::model_files::tri_file(e, tri_name, text, -1)
            );
            let mesh = held(e, path);
            let text = held(e, path);
            let egm = typed_call!(
                FAMILY,
                0x0065_3520,
                super::model_files::egm_file(e, egm_name, text, -1)
            );
            model = e
                .call(
                    FACE_GEN_MODEL,
                    &args![egm, mesh, tri, 0u32, 1u32, 0xffff_ffffu32, 1u32],
                )
                .u32();
            if model != 0
                && typed_call!(
                    FAMILY,
                    0x0065_a910,
                    super::model::make_mesh(e, Ptr::new(model), data, geometry)
                )
                && held(e, geometry) != 0
            {
                let object = held(e, geometry);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0043_fa80,
                    cell_refs::reference_lifecycle::modelloader_initialize_count(
                        e,
                        Ptr::new(object),
                        Ptr::new(matrix),
                    )
                );
                attach_to(e, head, geometry);
                let object = held(e, geometry);
                let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, iterator));
                let part = e.mem.u32(node).wrapping_add(0x24);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_afe0,
                    crate::forms::texture_swaps::apply(
                        e,
                        crate::word_as(part),
                        crate::word_as(object)
                    )
                );
                name_geometry(e, frame.at(0xcc), ACCESSORY_NAME, geometry);
            }
            iterator = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, iterator));
        }
        for string in [
            low_lod_name,
            unused,
            alternate_name,
            tri_name,
            egm_name,
            path,
        ] {
            str_destruct(e, string);
        }
        ptr_destruct(e, geometry);
        ptr_destruct(e, texture);
        scope_leave(e, scope);
        true
    })
}

fn set_shader_color(e: &mut Engine, data: u32, shader: u32, temporary: u32) {
    let color = e.mem.u32(data + 0x84);
    let divisor = f64::from_bits(e.mem.u64(COLOR_DIVISOR));
    let channel =
        |value: u32| f32::from_bits(x87_store32(x87_div(f64::from(value & 0xff), divisor)));
    let third = channel(color >> 16);
    let second = channel(color >> 8);
    let first = channel(color);
    let built = typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, temporary, first, second, third, 1.0)
    );
    for index in 0..4 {
        let word = e.mem.u32(built.wrapping_add(4 * index));
        e.mem.set_u32(shader + 0x84 + 4 * index, word);
    }
    e.vcall(shader, SLOT_SHADER_UPDATE, &args![]);
}

fn shader_of_type(e: &mut Engine, property: u32, kind: i32) -> u32 {
    let matches = property != 0 && shader_type(e, property) == kind;
    if matches {
        property
    } else {
        0
    }
}

fn coordinate_texturing(e: &mut Engine, data: u32, part: u32, model: u32, target: u32) {
    let list = data + 0xc4;
    if typed_call!(
        dispatch::FAMILY,
        0x0065_8930,
        dispatch::scene::array_size(e, Ptr::new(list))
    ) != 0
    {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, part)
        );
        if held(e, at) != 0 {
            return;
        }
    }
    let source = typed_call!(forms::FAMILY, 0x0061_51d0, forms::methods::query_record(e));
    typed_call!(
        FAMILY,
        0x0065_b410,
        super::head::apply_coordinate_texturing(e, Ptr::new(model), data, target, source)
    );
}

// Typed from 00655fa0
/// Updates textures, detail/normal/tint maps, hair/accessory shader colors, and precaching on
/// a built FaceGen head node under the FaceGen lock.
pub fn update_head_geometry(e: &mut Engine, node: u32, data: u32) {
    e.with_stack(0x458, |e, base| {
        let frame = Frame {
            top: base.addr() + 0x458,
        };
        let scope = frame.at(0x158);
        let eye_left = frame.at(0x188);
        let eye_right = frame.at(0x20);
        let accessory = frame.at(0x170);
        let hair = frame.at(0x154);
        let unused_first = frame.at(0x190);
        let unused_second = frame.at(0x1c);
        let unused_third = frame.at(0x168);
        let detail_path = frame.at(0x14);
        let texture_path = frame.at(0x30);
        let strings = [
            unused_first,
            unused_second,
            unused_third,
            detail_path,
            texture_path,
        ];
        let image = frame.at(0x160);
        let tint = frame.at(0x16c);
        let normal = frame.at(0x150);
        let mut kind = 0u32;
        scope_enter(e, scope, 0x37, 1, FACE_GEN_MANAGER_SOURCE, 0xc2a);
        for (slot, text) in [
            (eye_left, EYE_LEFT_NAME),
            (eye_right, EYE_RIGHT_NAME),
            (accessory, ACCESSORY_NAME),
            (hair, HAIR_NAME),
        ] {
            fixed_str_construct(e, slot, text);
        }
        for string in strings {
            str_construct(e, string);
        }
        for pointer in [image, tint, normal] {
            ptr_construct(e, pointer, 0);
        }
        fg_lock(e);
        if node != 0 && data != 0 {
            update_head_body(e, &frame, node, data, &mut kind);
        }
        if node == 0 || data == 0 {
            fg_unlock(e);
        }
        for pointer in [normal, tint, image] {
            ptr_destruct(e, pointer);
        }
        for string in strings.iter().rev() {
            str_destruct(e, *string);
        }
        for slot in [hair, accessory, eye_right, eye_left] {
            fixed_str_destruct(e, slot);
        }
        scope_leave(e, scope);
    });
}

fn update_head_body(e: &mut Engine, frame: &Frame, node: u32, data: u32, kind: &mut u32) {
    let detail_path = frame.at(0x14);
    let texture_path = frame.at(0x30);
    let image = frame.at(0x160);
    let tint = frame.at(0x16c);
    let normal = frame.at(0x150);
    let value = typed_call!(
        FAMILY,
        0x0065_2440,
        super::coords::control_value(e, data, 0, 0)
    );
    let rounded = typed_call!(
        crt::FAMILY,
        0x0040_6ce0,
        crt::game_wrappers::floor_float(e, f32::from_bits(x87_store32(value)))
    );
    let level = ftol_u8(e, x87_load32(rounded.to_bits()));
    typed_call!(
        crt::FAMILY,
        0x0040_6d30,
        crt::game_wrappers::strcpy_s(
            e,
            Ptr::new(frame.at(0x144)),
            0x104,
            Ptr::new(TEXTURES_FOLDER)
        )
    );
    for part in 0..8u32 {
        typed_call!(
            magic::FAMILY,
            0x0040_37f0,
            magic::effect_processing::bs_string_set(
                e,
                Ptr::new(detail_path),
                Ptr::new(EMPTY_TEXT),
                0,
            )
        );
        if part == 6 || part == 7 {
            continue;
        }
        *kind = if part == 0 || part == 1 { 0xe } else { 1 };
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, data + 0x94, part)
        );
        if e.mem.u32(at) == 0 {
            continue;
        }
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, data + 0xa4, part)
        );
        if e.mem.u32(at) == 0 {
            continue;
        }
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, data + 0xb4, part)
        );
        let name_text = e.mem.u32(at);
        let name_slot = frame.at(0x3e4);
        let name = fixed_str_construct(e, name_slot, name_text);
        let geometry = e.vcall(node, SLOT_GET_OBJECT_BY_NAME, &args![name]).u32();
        fixed_str_destruct(e, name_slot);
        if geometry == 0 {
            continue;
        }
        let model_data = e.vcall(geometry, SLOT_MODEL_DATA, &args![]).u32();
        if model_data == 0 {
            continue;
        }
        let model = typed_call!(
            FAMILY,
            0x0065_30e0,
            super::model_files::slot_answer(e, model_data)
        );
        if model == 0 {
            continue;
        }
        typed_call!(
            shader::FAMILY,
            0x00b5_7e30,
            shader::manager::prepare_object(e, geometry, 0, 0)
        );
        let property = get_property(e, geometry, 3);
        let qualifies =
            property != 0 && shader_type(e, property) >= 8 && shader_type(e, property) <= 0xc;
        let shader = if qualifies { property } else { 0 };
        if shader == 0 {
            continue;
        }
        if typed_call!(
            dispatch::FAMILY,
            0x0065_8930,
            dispatch::scene::array_size(e, Ptr::new(data + 0xc4))
        ) != 0
            && e.mem.u8(data + 0xd4) != 0
        {
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, data + 0xc4, part)
            );
            ptr_assign_from(e, tint, at);
        }
        let mut detailed = false;
        if part == 0 && level < 0x80 {
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, data + 0xa4, part)
            );
            let form = e.mem.u32(at);
            let path = typed_call!(
                cell_refs::FAMILY,
                0x0040_8da0,
                cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(form))
            );
            let race = e.mem.u32(data + 0x90);
            let found = typed_call!(
                FAMILY,
                0x0065_3880,
                super::model_files::nearest_detail_file(e, detail_path, race as i32, level, path)
            );
            if found != 0 {
                coordinate_texturing(e, data, part, model, tint);
                let text = held(e, detail_path);
                let loader = e.global::<u32>(TEXTURE_LOADER);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0045_68c0,
                    cell_refs::tes::tes_create_texture_image(
                        e,
                        crate::word_as(loader),
                        Ptr::new(text),
                        Ptr::new(normal),
                        1,
                        1,
                    )
                );
                let text = held(e, detail_path);
                typed_call!(
                    forms::FAMILY,
                    0x0048_e5b0,
                    forms::inventory_updates::tes_texture_get_as_normal_file(
                        e,
                        Ptr::new(texture_path),
                        text,
                    )
                );
                detailed = true;
            }
        }
        if !detailed {
            coordinate_texturing(e, data, part, model, tint);
            let own = frame.at(0x1a0);
            str_construct(e, own);
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, data + 0xa4, part)
            );
            let form = e.mem.u32(at);
            e.vcall(form, 0x14, &args![own]);
            if held(e, own) != 0 {
                typed_call!(
                    extra_data::FAMILY,
                    0x0043_8390,
                    extra_data::object_templates::fn_00438390(e, texture_path, TEXTURES_FOLDER)
                );
                let text = held(e, own);
                typed_call!(
                    magic::FAMILY,
                    0x0040_4820,
                    magic::operations::bs_string_append(e, Ptr::new(texture_path), Ptr::new(text))
                );
            }
            str_destruct(e, own);
        }
        if held(e, texture_path) != 0 {
            let text = held(e, texture_path);
            let loader = e.global::<u32>(TEXTURE_LOADER);
            typed_call!(
                cell_refs::FAMILY,
                0x0045_68c0,
                cell_refs::tes::tes_create_texture_image(
                    e,
                    crate::word_as(loader),
                    Ptr::new(text),
                    Ptr::new(image),
                    1,
                    1,
                )
            );
        }
        if held(e, image) != 0 {
            let texture = held(e, image);
            e.vcall(shader, SLOT_SHADER_SET_TEXTURE, &args![0u32, texture]);
            let texture = held(e, image);
            let holder = typed_call!(
                FAMILY,
                0x0065_6d80,
                texture_format_holder(e, Ptr::new(texture))
            );
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, holder));
            let flag = u8::from(count == 5 || count == 6 || count == 1);
            e.mem.set_u8(frame.at(0x145), flag);
            typed_call!(
                cell_refs::FAMILY,
                0x0044_1130,
                cell_refs::model_requests::bs_shader_property_set_flag(
                    e,
                    Ptr::new(shader),
                    0,
                    flag
                )
            );
        } else if typed_call!(
            cell_refs::FAMILY,
            0x0054_0570,
            cell_refs::components::tesland_get_offset_2(e, Ptr::new(shader), 0)
        ) == 0
        {
            let texture = typed_call!(FAMILY, 0x0065_6db0, default_face_texture(e));
            e.vcall(shader, SLOT_SHADER_SET_TEXTURE, &args![0u32, texture]);
        }
        if e.mem.u8(data + 0xd4) != 0 && *kind == 0xe {
            let texture = held(e, tint);
            e.vcall(shader, SLOT_SHADER_SET_TINT, &args![1u32, texture]);
            let texture = if held(e, normal) != 0 {
                held(e, normal)
            } else {
                typed_call!(
                    cell_refs::FAMILY,
                    0x004a_f8a0,
                    cell_refs::reference_streams::ni_pointer_read_global(e)
                )
            };
            e.vcall(shader, SLOT_SHADER_SET_TEXTURE, &args![1u32, texture]);
            typed_call!(
                cell_refs::FAMILY,
                0x0044_1130,
                cell_refs::model_requests::bs_shader_property_set_flag(e, Ptr::new(shader), 0xa, 1)
            );
            let second = get_property(e, geometry, 2);
            if second != 0 {
                let current = typed_call!(
                    ai::FAMILY,
                    0x009a_9350,
                    ai::combat_utilities::sectors::float_at_38(e, Ptr::new(second))
                );
                if x87_load32(current.to_bits()) < f64::from_bits(e.mem.u64(DOUBLE_ONE)) {
                    let value = f32::from_bits(x87_quiet_bits(e.global::<u32>(ALPHA_LIMIT)));
                    typed_call!(
                        FAMILY,
                        0x0065_4700,
                        set_alpha_property_value(e, Ptr::new(second), value)
                    );
                }
            }
            if held(e, texture_path) != 0 {
                let text = held(e, texture_path);
                let formatted = frame.at(0x3bc);
                let found = frame.at(0x2b4);
                e.call(FORMAT_TEXT, &args![formatted, 0x104u32, TINT_FORMAT, text]);
                typed_call!(
                    shader::FAMILY,
                    0x00b4_f5e0,
                    shader::manager::modified_texture_filename(e, found, formatted, TINT_SUFFIX, 1)
                );
                if e.mem.u8(found) as i8 != 0 {
                    let temporary = frame.at(0x3c0);
                    ptr_construct(e, temporary, 0);
                    let loader = e.global::<u32>(TEXTURE_LOADER);
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0045_68c0,
                        cell_refs::tes::tes_create_texture_image(
                            e,
                            crate::word_as(loader),
                            Ptr::new(found),
                            Ptr::new(temporary),
                            1,
                            1,
                        )
                    );
                    let texture = held(e, temporary);
                    e.vcall(shader, SLOT_SET_TEXTURE, &args![2u32, 0u32, texture]);
                    ptr_destruct(e, temporary);
                }
            }
        }
        let cleared = ptr_assign(e, normal, 0);
        ptr_assign_from(e, tint, cleared);
        ptr_assign(e, image, 0);
        typed_call!(
            FAMILY,
            0x0065_7010,
            super::model_files::precache_geometry(e, geometry, *kind, 1)
        );
        e.vcall(shader, SLOT_SHADER_UPDATE, &args![]);
    }
    let eye_left = frame.at(0x188);
    let eye_right = frame.at(0x20);
    let accessory = frame.at(0x170);
    let hair = frame.at(0x154);
    let mut index = 0u32;
    while index
        < typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(node))
        )
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, crate::word_as(node), index)
        )
        .addr();
        if child != 0 {
            let mut keep = 1u32;
            let is_named = |e: &mut Engine, name: u32| {
                let holder = typed_call!(
                    extra_data::FAMILY,
                    0x0041_3f40,
                    extra_data::records::plane_center(e, child)
                );
                typed_call!(
                    ai::FAMILY,
                    0x009a_3830,
                    ai::methods::combatstate_get_2(e, Ptr::new(holder), Ptr::new(name))
                )
            };
            if is_named(e, eye_left) || is_named(e, eye_right) {
                keep = 0;
                typed_call!(
                    shader::FAMILY,
                    0x00b5_7e30,
                    shader::manager::prepare_object(e, child, 0, 0)
                );
            } else {
                let text = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b1b0,
                    dispatch::forward::modelloader_forward(e, Ptr::new(hair))
                );
                let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text));
                let hair_text = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b1b0,
                    dispatch::forward::modelloader_forward(e, Ptr::new(hair))
                );
                let holder = typed_call!(
                    extra_data::FAMILY,
                    0x0041_3f40,
                    extra_data::records::plane_center(e, child)
                );
                let child_text = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b1b0,
                    dispatch::forward::modelloader_forward(e, Ptr::new(holder))
                );
                let differs = typed_call!(
                    crt::FAMILY,
                    0x00ec_7ec0,
                    crt::string::strnicmp(e, child_text, hair_text, length)
                ) != 0;
                if !differs || is_named(e, accessory) {
                    typed_call!(
                        shader::FAMILY,
                        0x00b5_7e30,
                        shader::manager::prepare_object(e, child, 0, 0)
                    );
                    let property = get_property(e, child, 3);
                    let shader = shader_of_type(e, property, 8);
                    if shader != 0 {
                        set_shader_color(e, data, shader, frame.at(0x3f4));
                    } else {
                        let shader = shader_of_type(e, property, 0xc);
                        if shader != 0 {
                            set_shader_color(e, data, shader, frame.at(0x404));
                        }
                    }
                }
            }
            typed_call!(
                FAMILY,
                0x0065_7010,
                super::model_files::precache_geometry(e, child, *kind, keep)
            );
        }
        index = index.wrapping_add(1);
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(node))
    );
    let update = frame.at(0x180);
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, update, 0.0, 0, 0)
    );
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, Ptr::new(node), update)
    );
    fg_unlock(e);
}

// Typed from 00656dc0
/// Computes an `NiBound` (center and bounding radius) over `count` vertices from `iterator`,
/// defaulting to `DEFAULT_POINT` and radius `0.0` when `count < 1`.
pub fn compute_bound_from_vertices(e: &mut Engine, bound: u32, iterator: Ptr, count: i32) {
    if count < 1 {
        typed_call!(
            ai::FAMILY,
            0x0098_ddd0,
            ai::combat_behavior::combatgroup_initialize(
                e,
                Ptr::new(bound),
                Ptr::new(DEFAULT_POINT)
            )
        );
        typed_call!(
            sky::FAMILY,
            0x0063_f790,
            sky::runs::store_float_at_0c(e, Ptr::new(bound), 0.0)
        );
        return;
    }
    e.with_stack(0x78, |e, frame| {
        let at = |k: u32| frame.addr() + 0x78 - k;
        let (center, best) = (at(0x10), at(0x4));
        let (min, point, max) = (at(0x44), at(0x38), at(0x50));
        let (walk, walk_again) = (at(0x20), at(0x2c));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center));
        e.mem.set_u32(best, 0);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, min));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(
            cell_refs::FAMILY,
            0x0053_4570,
            cell_refs::tesland::fn_00534570(e, iterator.addr(), 0, min)
        );
        for word in [0, 4, 8] {
            let value = e.mem.u32(min + word);
            e.mem.set_u32(max + word, value);
        }
        for word in [0, 4, 8] {
            let value = e.mem.u32(iterator.addr().wrapping_add(word));
            e.mem.set_u32(walk + word, value);
        }
        let mut index = 1;
        while index < count {
            typed_call!(
                FAMILY,
                0x0065_6fd0,
                vertex_cursor_read(e, Ptr::new(walk), Ptr::new(point))
            );
            for word in [0, 4, 8] {
                let p = e.mem.u32(point + word);
                if x87_load32(p) < x87_load32(e.mem.u32(min + word)) {
                    e.mem.set_u32(min + word, x87_quiet_bits(p));
                }
            }
            for word in [0, 4, 8] {
                let p = e.mem.u32(point + word);
                if x87_load32(p) > x87_load32(e.mem.u32(max + word)) {
                    e.mem.set_u32(max + word, x87_quiet_bits(p));
                }
            }
            index += 1;
            typed_call!(
                FAMILY,
                0x0065_7be0,
                super::model_files::cursor_step(e, Ptr::new(walk))
            );
        }
        let sum = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                crate::word_as(min),
                crate::word_as(at(0x6c)),
                crate::word_as(max)
            )
        )
        .addr();
        let factor = f32::from_bits(x87_quiet_bits(e.mem.u32(CENTER_FACTOR)));
        let scaled = typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(e, crate::word_as(at(0x78)), factor, crate::word_as(sum))
        )
        .addr();
        for word in [0, 4, 8] {
            let value = e.mem.u32(scaled.wrapping_add(word));
            e.mem.set_u32(center + word, value);
        }
        for word in [0, 4, 8] {
            let value = e.mem.u32(iterator.addr().wrapping_add(word));
            e.mem.set_u32(walk_again + word, value);
        }
        let mut index = 0;
        while index < count {
            typed_call!(
                FAMILY,
                0x0065_6fd0,
                vertex_cursor_read(e, Ptr::new(walk_again), Ptr::new(point))
            );
            let difference = at(0x60);
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    crate::word_as(point),
                    crate::word_as(difference),
                    crate::word_as(center),
                )
            );
            let dot_f32 = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, difference, difference)
            );
            let dot = x87_store32(x87_load32(dot_f32.to_bits()));
            e.mem.set_u32(at(0x54), dot);
            if x87_load32(e.mem.u32(best)) < x87_load32(dot) {
                e.mem.set_u32(best, x87_quiet_bits(dot));
            }
            index += 1;
            typed_call!(
                FAMILY,
                0x0065_7be0,
                super::model_files::cursor_step(e, Ptr::new(walk_again))
            );
        }
        typed_call!(
            ai::FAMILY,
            0x0098_ddd0,
            ai::combat_behavior::combatgroup_initialize(e, Ptr::new(bound), Ptr::new(center))
        );
        let largest = f32::from_bits(x87_quiet_bits(e.mem.u32(best)));
        let root_f32 = typed_call!(
            pathing::FAMILY,
            0x0045_79e0,
            pathing::point::root_of(e, largest)
        );
        let radius = f32::from_bits(x87_store32(x87_load32(root_f32.to_bits())));
        typed_call!(
            sky::FAMILY,
            0x0063_f790,
            sky::runs::store_float_at_0c(e, Ptr::new(bound), radius)
        );
    });
}

// ---------------------------------------------------------------------------
// FaceGen matrix ops & string-map subclass ctor (run_006586c0, run_00658aa0)
// ---------------------------------------------------------------------------

// Typed from 006586c0
/// Element-wise `+=` of `other` into `this` matrix, asserting on shape mismatch and walking
/// both element iterators until either reaches its end.
pub fn matrix_add_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let mine = this.addr();
    let theirs = other.addr();
    if e.mem.u32(mine.wrapping_add(0x18)) != e.mem.u32(theirs.wrapping_add(0x18))
        || e.mem.u32(mine.wrapping_add(0x1c)) != e.mem.u32(theirs.wrapping_add(0x1c))
    {
        typed_call!(
            FAMILY,
            0x00aa_fb90,
            super::sdk_files::fr2_assert(e, MATRIX_ASSERT_FILE, MATRIX_ASSERT_LINE)
        );
    }
    e.with_stack(0x38, |e, frame| {
        let at = |k: u32| frame.addr() + 0x38 - k;
        let (walk, other_walk) = (at(0x10), at(0x8));
        typed_call!(
            forms::FAMILY,
            0x0044_a170,
            forms::word_vector::word_vector_begin(e, mine, walk)
        );
        typed_call!(
            FAMILY,
            0x0065_fd10,
            super::vectors::begin_a(e, Ptr::new(theirs), Ptr::new(other_walk))
        );
        loop {
            let end = typed_call!(
                FAMILY,
                0x0065_f550,
                super::vectors::end_iterator(e, Ptr::new(mine), Ptr::new(at(0x28)))
            )
            .addr();
            if typed_call!(
                super::FAMILY,
                0x0065_dfd0,
                super::unplaced_a_007::iterator_ne(e, Ptr::new(walk), Ptr::new(end))
            ) & 0xff
                == 0
            {
                break;
            }
            let other_end = typed_call!(
                FAMILY,
                0x0065_fd40,
                super::vectors::end_a(e, Ptr::new(theirs), Ptr::new(at(0x30)))
            )
            .addr();
            if typed_call!(
                super::FAMILY,
                0x0065_dfd0,
                super::unplaced_a_007::iterator_ne(e, Ptr::new(other_walk), Ptr::new(other_end))
            ) & 0xff
                == 0
            {
                break;
            }
            let target = typed_call!(
                FAMILY,
                0x0064_dbd0,
                super::colours::iterator_element(e, Ptr::new(walk))
            );
            let source = typed_call!(
                FAMILY,
                0x0064_dda0,
                super::colours::iterator_read(e, Ptr::new(other_walk))
            );
            let sum = x87_add(x87_load32(e.mem.u32(source)), x87_m32(e.mem.u32(target)));
            e.mem.set_u32(target, x87_store32(sum));
            typed_call!(
                FAMILY,
                0x0065_90c0,
                super::matrix::post_increment(e, Ptr::new(walk), Ptr::new(at(0x18)), 0)
            );
            typed_call!(
                FAMILY,
                0x0065_9100,
                super::matrix::post_increment_direct(
                    e,
                    Ptr::new(other_walk),
                    Ptr::new(at(0x20)),
                    0
                )
            );
        }
    });
    this
}

// Typed from 006587a0
/// Transposes `this` matrix into a temporary `columns x rows` matrix, copies it into `result`,
/// destroys the temporary, and returns `result`.
pub fn matrix_transpose(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    e.with_stack(0x20, |e, local| {
        let rows = e.mem.u32(this.addr().wrapping_add(0x18));
        let columns = e.mem.u32(this.addr().wrapping_add(0x1c));
        typed_call!(
            FAMILY,
            0x0065_9000,
            super::matrix::construct(e, local, columns, rows)
        );
        let mut row = 0u32;
        while row < e.mem.u32(this.addr().wrapping_add(0x18)) {
            let mut column = 0u32;
            while column < e.mem.u32(this.addr().wrapping_add(0x1c)) {
                let from = matrix_element(e, this.addr(), row, column);
                let to = matrix_element(e, local.addr(), column, row);
                let value = x87_quiet_bits(e.mem.u32(from));
                e.mem.set_u32(to, value);
                column += 1;
            }
            row += 1;
        }
        typed_call!(
            FAMILY,
            0x0065_8f30,
            super::matrix::copy_construct(e, result, local)
        );
        typed_call!(
            FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, local.addr())
        );
    });
    result
}

// Typed from 006588a0
/// Sums the squared values (`006591f0`) of every element in `this` matrix in row-major order.
pub fn matrix_sum_squares(e: &mut Engine, this: Ptr) -> f64 {
    let mut sum = x87_store32(0.0);
    let mut row = 0u32;
    while row < e.mem.u32(this.addr().wrapping_add(0x18)) {
        let mut column = 0u32;
        while column < e.mem.u32(this.addr().wrapping_add(0x1c)) {
            let at = matrix_element(e, this.addr(), row, column);
            let value = f32::from_bits(x87_quiet_bits(e.mem.u32(at)));
            let mapped = typed_call!(FAMILY, 0x0065_91f0, super::matrix::square(e, value));
            sum = x87_store32(x87_add(x87_load32(mapped.to_bits()), x87_m32(sum)));
            column += 1;
        }
        row += 1;
    }
    x87_load32(sum)
}

// Typed from 00658aa0
/// Constructs a string-map subclass by forwarding to `string_map_construct` and setting vtable
/// `01065870`.
pub fn string_map_subclass_construct(e: &mut Engine, this: Ptr, first: u32, flag: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x0065_9230,
        super::manager::string_map_construct(e, this, first, flag)
    );
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    this
}

// ---------------------------------------------------------------------------
// BSFaceGenModel & BSFaceGenModelExtraData (run_0065bee0, run_0065c2c0)
// ---------------------------------------------------------------------------

// Typed from 0065bee0
/// Returns the static RTTI address `011d5b58` for `BSFaceGenModelExtraData`.
pub fn model_extra_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011d_5b58
}

// Typed from 0065bef0
/// Scalar deleting destructor for `BSFaceGenModelExtraData`: runs `0065bf20` and frees `0x10`
/// bytes when `flags & 1 != 0`.
pub fn model_extra_data_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_bf20, model_extra_data_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x10)
        );
    }
    this
}

// Typed from 0065bf20
/// Destroys `BSFaceGenModelExtraData`: releases the `NiPointer` at `+0xC` and runs the base
/// `NiExtraData` destructor.
pub fn model_extra_data_destruct(e: &mut Engine, this: Ptr) {
    ptr_destruct(e, this.addr() + 0xc);
    typed_call!(
        nimain::FAMILY,
        0x00a7_b300,
        nimain::extra_data::destruct(e, this)
    );
}

// Typed from 0065bf80
/// Loads EGM morph data on demand for `this` model under a memory-context scope guard.
pub fn load_egm_data(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, scope| {
        scope_enter(e, scope.addr(), 0x38, 1, FACE_GEN_MODEL_SOURCE, 0x4f0);
        let data = e.mem.u32(this.addr() + 8);
        if data == 0 {
            scope_leave(e, scope.addr());
            return false;
        }
        if e.mem.u32(data + 8) == 0 {
            if typed_call!(
                magic::FAMILY,
                0x0040_48e0,
                magic::methods::effectitem_query_offset(e, Ptr::new(data))
            ) == 0
            {
                scope_leave(e, scope.addr());
                return false;
            }
            let block =
                typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x34)).addr();
            let morphs = if block == 0 {
                0
            } else {
                let data = e.mem.u32(this.addr() + 8);
                let object = held(e, data);
                typed_call!(
                    FAMILY,
                    0x0065_9560,
                    super::model::egm_data_new(e, Ptr::new(block), object)
                )
                .addr()
            };
            let data = e.mem.u32(this.addr() + 8);
            e.mem.set_u32(data + 8, morphs);
        }
        scope_leave(e, scope.addr());
        true
    })
}

// Typed from 0065c090
/// Unloads a model's EGM morph data when present and not in use (`+0x20 == 0`), returning
/// `false` if still in use.
pub fn unload_egm_data(e: &mut Engine, this: Ptr) -> bool {
    let data = e.mem.u32(this.addr() + 8);
    if data == 0 || e.mem.u32(data + 8) == 0 {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data)) != 0 {
        return false;
    }
    let data = e.mem.u32(this.addr() + 8);
    let morphs = e.mem.u32(data + 8);
    if morphs != 0 {
        typed_call!(
            FAMILY,
            0x0065_99d0,
            super::model::egm_data_delete(e, Ptr::new(morphs), 1)
        );
    }
    let data = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(data + 8, 0);
    true
}

// Typed from 0065c1f0
/// Opens a temporary system file for `path` and queries its 64-bit size into `*size`, or
/// zeroes `*size` when opening fails.
pub fn query_system_file_size(e: &mut Engine, path: u32, size: Ptr) -> u32 {
    e.with_stack(0x14, |e, file| {
        typed_call!(
            archives::FAMILY,
            0x00b0_0900,
            archives::file_cache::construct_system_file(e, file, path, 0, 0, 0)
        );
        let mut answer = held(e, file.addr());
        if answer == 0 {
            answer = typed_call!(
                archives::FAMILY,
                0x0065_c290,
                archives::search_paths::system_file_do_get_size(e, file.addr(), size.addr())
            );
        } else {
            e.mem.set_u32(size.addr(), 0);
            e.mem.set_u32(size.addr() + 4, 0);
        }
        typed_call!(
            archives::FAMILY,
            0x00b0_0950,
            archives::file_cache::close_system_file(e, file)
        );
        answer
    })
}

// Typed from 0065c2c0
/// Loads EGT texture data on demand for `this` model under a memory-context scope guard.
pub fn load_egt_data(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, guard| {
        scope_enter(e, guard.addr(), 0x39, 1, FACE_GEN_MODEL_SOURCE, 0x538);
        let texture = e.mem.u32(this.addr() + 0xc);
        let loaded = if texture == 0 {
            false
        } else if e.mem.u32(texture + 8) == 0 {
            if typed_call!(
                magic::FAMILY,
                0x0040_48e0,
                magic::methods::effectitem_query_offset(e, Ptr::new(texture))
            ) == 0
            {
                false
            } else {
                let texture = e.mem.u32(this.addr() + 0xc);
                let name = held(e, texture);
                let data =
                    typed_call!(FAMILY, 0x0065_9780, super::model::egt_data_load(e, name)).addr();
                let texture = e.mem.u32(this.addr() + 0xc);
                e.mem.set_u32(texture + 8, data);
                true
            }
        } else {
            true
        };
        scope_leave(e, guard.addr());
        loaded
    })
}

// Typed from 0065c3a0
/// Unloads a model's loaded EGT data (`+0xC -> +8`) when present and clears the pointer.
pub fn unload_egt_data(e: &mut Engine, this: Ptr) {
    let texture = e.mem.u32(this.addr() + 0xc);
    if texture == 0 || e.mem.u32(texture + 8) == 0 {
        return;
    }
    let data = e.mem.u32(texture + 8);
    if data != 0 {
        typed_call!(
            FAMILY,
            0x0065_9ab0,
            super::model::egt_data_delete(e, Ptr::new(data), 1)
        );
    }
    let texture = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(texture + 8, 0);
}

// Typed from 0065c400
/// Deletes a model's EGT data and texture-data record at `+0xC` and clears both pointers.
pub fn kill_texture_data(e: &mut Engine, this: Ptr) {
    let texture = e.mem.u32(this.addr() + 0xc);
    if texture == 0 {
        return;
    }
    let data = e.mem.u32(texture + 8);
    if data != 0 {
        typed_call!(
            FAMILY,
            0x0065_9ab0,
            super::model::egt_data_delete(e, Ptr::new(data), 1)
        );
    }
    let texture = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(texture + 8, 0);
    let texture = e.mem.u32(this.addr() + 0xc);
    if texture != 0 {
        typed_call!(
            FAMILY,
            0x0065_9c40,
            super::model::texture_data_delete(e, Ptr::new(texture), 1)
        );
    }
    e.mem.set_u32(this.addr() + 0xc, 0);
}

// Typed from 0065c570
/// Allocates and initializes the `"FMD"` `BSFaceGenModelExtraData` tag at `011d5b50`.
pub fn model_extra_data_init_sdm(e: &mut Engine) {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 4)).addr();
    let tag = if block == 0 {
        0
    } else {
        fixed_str_construct(e, block, MODEL_TAG_TEXT)
    };
    e.set_global(MODEL_TAG_GLOBAL, tag);
}

// Typed from 0065c5f0
/// Deletes and clears the `"FMD"` `BSFaceGenModelExtraData` tag at `011d5b50`.
pub fn model_extra_data_exit_sdm(e: &mut Engine) {
    let tag: u32 = e.global(MODEL_TAG_GLOBAL);
    if tag != 0 {
        typed_call!(
            forms::FAMILY,
            0x004b_9900,
            forms::destroy::globalfunc_scalar_deleting_destructor(e, Ptr::new(tag), 1)
        );
    }
    e.set_global(MODEL_TAG_GLOBAL, 0u32);
}

// ---------------------------------------------------------------------------
// FaceGen std::vector helpers (run_0065c2c0, run_0065cc30)
// ---------------------------------------------------------------------------

// Typed from 0065c630
/// Constructs an empty FaceGen `std::vector` (storage initializer `0065cfd0`) and returns `this`.
pub fn vector_a_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_std_vector(e, this, |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_cfd0,
            super::unplaced_a_007::buy_0c(e, v, 0)
        )
    })
}

// Typed from 0065c6a0
/// Destroys a FaceGen `std::vector` (`0065d050`, then base `0065cfb0`).
pub fn vector_a_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_d050,
        super::unplaced_a_007::tidy_0c(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0065_cfb0,
        super::unplaced_a_007::destroy_vector_base(e, this)
    );
}

// Typed from 0065c700
/// Returns the element count `(last - first) / 12` (signed division) of a 12-byte-element vector.
pub fn vector_12_size(e: &mut Engine, this: Ptr) -> i32 {
    let first = e.mem.u32(this.addr() + 0xc);
    let last = e.mem.u32(this.addr() + 0x10);
    (last.wrapping_sub(first) as i32) / 12
}

// Typed from 0065c720
/// Returns the address of element `index` (12-byte stride), calling `_invalid_parameter_noinfo`
/// when `index >= size` (unsigned compare).
pub fn vector_12_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let size = typed_call!(FAMILY, 0x0065_c700, vector_12_size(e, this)) as u32;
    if index >= size {
        typed_call!(
            crt::FAMILY,
            0x00ec_7c56,
            crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    index
        .wrapping_mul(12)
        .wrapping_add(e.mem.u32(this.addr() + 0xc))
}

// Typed from 0065c750
/// Constructs an empty FaceGen `std::vector` (storage initializer `0065d0d0`) and returns `this`.
pub fn vector_b_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_std_vector(e, this, |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_d0d0,
            super::unplaced_a_007::buy_10(e, v, 0)
        )
    })
}

// Typed from 0065c7c0
/// Destroys a FaceGen `std::vector` (`0065d150`, then base `0065cfb0`).
pub fn vector_b_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_d150,
        super::unplaced_a_007::tidy_10(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0065_cfb0,
        super::unplaced_a_007::destroy_vector_base(e, this)
    );
}

// Typed from 0065cc30
/// Returns the element count `(end - begin) / 0x38` (signed division) of a `0x38`-byte vector.
pub fn vector_38_size(e: &mut Engine, this: Ptr) -> i32 {
    let end = e.mem.u32(this.addr() + 0x10);
    (end.wrapping_sub(e.mem.u32(this.addr() + 0xc)) as i32) / 0x38
}

// Typed from 0065cc50
/// Returns the byte length `end - begin` of a FaceGen vector.
pub fn vector_byte_size(e: &mut Engine, this: Ptr) -> u32 {
    let end = e.mem.u32(this.addr() + 0x10);
    end.wrapping_sub(e.mem.u32(this.addr() + 0xc))
}

// Typed from 0065cc70
/// Returns the address of byte `index`, calling `_invalid_parameter_noinfo` when out of bounds.
pub fn vector_byte_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(FAMILY, 0x0065_cc50, vector_byte_size(e, this)) {
        typed_call!(
            crt::FAMILY,
            0x00ec_7c56,
            crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    e.mem.u32(this.addr() + 0xc).wrapping_add(index)
}

// Typed from 0065cca0
/// Constructs a small-element FaceGen `std::vector` (`0065d7e0`) and returns `this`.
pub fn vector_small_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_std_vector(e, this, |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_d7e0,
            super::unplaced_a_007::buy_1c(e, v, 0)
        )
    })
}

// Typed from 0065cd10
/// Destroys a small-element FaceGen `std::vector` (`0065d860`, then base `0065cfb0`).
pub fn vector_small_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_d860,
        super::unplaced_a_007::tidy_1c(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0065_cfb0,
        super::unplaced_a_007::destroy_vector_base(e, this)
    );
}

// Typed from 0065cd70
/// Clears a small-element FaceGen `std::vector` by erasing between its begin and end iterators.
pub fn vector_small_clear(e: &mut Engine, this: Ptr) {
    let first = vector_begin_pair(e, this);
    let second = vector_end_pair(e, this);
    e.with_stack(8, |e, result| {
        typed_call!(
            super::FAMILY,
            0x0065_d740,
            super::unplaced_a_007::erase_1c(e, this, result, second.0, second.1, first.0, first.1)
        );
    });
}

// Typed from 0065cdd0
/// Constructs a large-element FaceGen `std::vector` (`0065d980`) and returns `this`.
pub fn vector_large_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_std_vector(e, this, |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_d980,
            super::unplaced_a_007::buy_58(e, v, 0)
        )
    })
}

// Typed from 0065ce40
/// Destroys a large-element FaceGen `std::vector` (`0065da00`, then base `0065cfb0`).
pub fn vector_large_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_da00,
        super::unplaced_a_007::tidy_58(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0065_cfb0,
        super::unplaced_a_007::destroy_vector_base(e, this)
    );
}

// Typed from 0065cea0
/// Returns the element count `(end - begin) / 0x58` (signed division) of a `0x58`-byte vector.
pub fn vector_58_size(e: &mut Engine, this: Ptr) -> i32 {
    let end = e.mem.u32(this.addr() + 0x10);
    (end.wrapping_sub(e.mem.u32(this.addr() + 0xc)) as i32) / 0x58
}

// Typed from 0065cec0
/// Returns the address of element `index` (`0x58`-byte stride), calling
/// `_invalid_parameter_noinfo` when `index >= size` (unsigned compare).
pub fn vector_58_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(FAMILY, 0x0065_cea0, vector_58_size(e, this)) as u32 {
        typed_call!(
            crt::FAMILY,
            0x00ec_7c56,
            crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    index
        .wrapping_mul(0x58)
        .wrapping_add(e.mem.u32(this.addr() + 0xc))
}

// Typed from 0065cef0
/// Clears a large-element FaceGen `std::vector` by erasing between its begin and end iterators.
pub fn vector_large_clear(e: &mut Engine, this: Ptr) {
    let first = vector_begin_pair(e, this);
    let second = vector_end_pair(e, this);
    e.with_stack(8, |e, result| {
        typed_call!(
            super::FAMILY,
            0x0065_d8e0,
            super::unplaced_a_007::erase_58(e, this, result, second.0, second.1, first.0, first.1)
        );
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_9680, anim_data_construct(Ptr) -> Ptr),
        entry!(0x0064_99c0, anim_data_rtti(Ptr) -> u32),
        entry!(0x0064_99d0, anim_data_class_name() -> u32),
        entry!(0x0064_9a20, anim_data_set_expression(Ptr, i32, u32)),
        entry!(0x0064_9a50, set_array_float_element(Ptr, u32, u32)),
        entry!(0x0064_9a70, anim_data_set_modifier(Ptr, i32, u32)),
        entry!(0x0064_9ae0, anim_data_set_phoneme(Ptr, i32, u32)),
        entry!(0x0064_9b50, anim_data_set_custom(Ptr, i32, u32)),
        entry!(0x0065_02f0, model_map_lookup(Ptr, u32, Ptr, Ptr) -> bool),
        entry!(0x0065_05d0, holder_at_8_get(Ptr) -> u32),
        entry!(0x0065_0600, holder_at_c_get(Ptr) -> u32),
        entry!(0x0065_0780, model_map_kill_texture_by_name(Ptr, Ptr) -> bool),
        entry!(0x0065_0910, model_map_budget_limit(Ptr, u32) -> u32),
        entry!(0x0065_0930, model_map_total_size(Ptr, u32) -> u32),
        entry!(0x0065_0a30, model_map_cleanup(Ptr, u8)),
        entry!(0x0065_0ba0, model_map_trim(Ptr, u32)),
        entry!(0x0065_0cb0, model_map_evict_oldest(Ptr, u32, u32)),
        entry!(0x0065_3e50, swap_face_lod(u32, u32)),
        entry!(0x0065_4640, replace_property_holder(Ptr, u32)),
        entry!(0x0065_46e0, shader_held_d0(Ptr) -> u32),
        entry!(0x0065_4700, set_alpha_property_value(Ptr, f32)),
        entry!(0x0065_4720, build_head_geometry(u32, u32, u32, u8) -> bool),
        entry!(0x0065_5270, default_face_material() -> u32),
        entry!(0x0065_5320, attach_hair_parts(u32, u32, u32, u8)),
        entry!(0x0065_58b0, attach_eye_parts(u32, u32, u32, u8)),
        entry!(0x0065_5fa0, update_head_geometry(u32, u32)),
        entry!(0x0065_6d80, texture_format_holder(Ptr) -> u32),
        entry!(0x0065_6db0, default_face_texture() -> u32),
        entry!(0x0065_6dc0, compute_bound_from_vertices(u32, Ptr, i32)),
        entry!(0x0065_6fd0, vertex_cursor_read(Ptr, Ptr)),
        entry!(0x0065_86c0, matrix_add_assign(Ptr, Ptr) -> Ptr),
        entry!(0x0065_87a0, matrix_transpose(Ptr, Ptr) -> Ptr),
        entry!(0x0065_88a0, matrix_sum_squares(Ptr) -> f64),
        entry!(0x0065_8aa0, string_map_subclass_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0065_bee0, model_extra_data_rtti(Ptr) -> u32),
        entry!(0x0065_bef0, model_extra_data_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0065_bf20, model_extra_data_destruct(Ptr)),
        entry!(0x0065_bf80, load_egm_data(Ptr) -> bool),
        entry!(0x0065_c090, unload_egm_data(Ptr) -> bool),
        entry!(0x0065_c1f0, query_system_file_size(u32, Ptr) -> u32),
        entry!(0x0065_c2c0, load_egt_data(Ptr) -> bool),
        entry!(0x0065_c3a0, unload_egt_data(Ptr)),
        entry!(0x0065_c400, kill_texture_data(Ptr)),
        entry!(0x0065_c570, model_extra_data_init_sdm()),
        entry!(0x0065_c5f0, model_extra_data_exit_sdm()),
        entry!(0x0065_c630, vector_a_construct(Ptr) -> Ptr),
        entry!(0x0065_c6a0, vector_a_destruct(Ptr)),
        entry!(0x0065_c700, vector_12_size(Ptr) -> i32),
        entry!(0x0065_c720, vector_12_at(Ptr, u32) -> u32),
        entry!(0x0065_c750, vector_b_construct(Ptr) -> Ptr),
        entry!(0x0065_c7c0, vector_b_destruct(Ptr)),
        entry!(0x0065_cc30, vector_38_size(Ptr) -> i32),
        entry!(0x0065_cc50, vector_byte_size(Ptr) -> u32),
        entry!(0x0065_cc70, vector_byte_at(Ptr, u32) -> u32),
        entry!(0x0065_cca0, vector_small_construct(Ptr) -> Ptr),
        entry!(0x0065_cd10, vector_small_destruct(Ptr)),
        entry!(0x0065_cd70, vector_small_clear(Ptr)),
        entry!(0x0065_cdd0, vector_large_construct(Ptr) -> Ptr),
        entry!(0x0065_ce40, vector_large_destruct(Ptr)),
        entry!(0x0065_cea0, vector_58_size(Ptr) -> i32),
        entry!(0x0065_cec0, vector_58_at(Ptr, u32) -> u32),
        entry!(0x0065_cef0, vector_large_clear(Ptr)),
    ]
}
