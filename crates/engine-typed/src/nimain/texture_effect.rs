//! `NiTextureEffect`: SDM init/shutdown, lifecycle, projection/plane update, cloning,
//! streaming and viewer strings (`00a92710`..`00a93400`).

use super::helpers::{
    add_ref, append_slot_viewer_text, assign_ref_counted, copy_words, format_viewer_string,
    name_release, ni_new, ni_sized_delete, release_ref, stream_io_one, viewer_bool,
    viewer_class_name,
};
use super::quaternion::{dbl, fst, ld, spill};
use super::{camera, color, dynamic_effect, matrix3, plane, point3, texturing_property};
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTextureEffect` vtable, RTTI, object size and globals.
const TEXTURE_EFFECT_VTABLE: u32 = 0x0109_fd0c;
const TEXTURE_EFFECT_RTTI: u32 = 0x011f_5e94;
const TEXTURE_EFFECT_SIZE: u32 = 0x15c;
const CONSTRUCT_MATRIX: u32 = 0x011a_9448;
const CONSTRUCT_PLANE_NORMAL: u32 = 0x011a_946c;
const HALF_FLOAT: u32 = 0x0101_6248;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const EFFECT_LISTENER_GLOBAL: u32 = 0x011f_4748;
const SLOT_LISTENER_NOTIFY: u32 = 0xf8;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// Static fixed strings initialized by `_SDMInit` and cleared on shutdown.
const STATIC_STRINGS: [(u32, u32); 4] = [
    (0x011f_5e9c, 0x0109_fe10),
    (0x011f_5ea0, 0x0109_fe00),
    (0x011f_5ea4, 0x0109_fdf0),
    (0x011f_5ea8, 0x0109_fde8),
];

/// `NiAVObject`, `NiDynamicEffect` and `NiTextureEffect` PC field offsets.
const FIELD_WORLD_ROTATE: u32 = 0x68;
const FIELD_WORLD_TRANSLATE: u32 = 0x8c;
const FIELD_WORLD_SCALE: u32 = 0x98;
const FIELD_EFFECT_TYPE: u32 = 0x9d;
const FIELD_REVISION: u32 = 0xa8;
const FIELD_MODEL_PROJ_MAT: u32 = 0xc4;
const FIELD_MODEL_PROJ_TRANS: u32 = 0xe8;
const FIELD_WORLD_PROJ_MAT: u32 = 0xf4;
const FIELD_WORLD_PROJ_TRANS: u32 = 0x118;
const FIELD_TEXTURE: u32 = 0x124;
const FIELD_FILTER: u32 = 0x128;
const FIELD_CLAMP: u32 = 0x12c;
const FIELD_TEXTURE_MODE: u32 = 0x130;
const FIELD_COORD_MODE: u32 = 0x134;
const FIELD_PLANE_ENABLE: u32 = 0x138;
const FIELD_MODEL_PLANE: u32 = 0x13c;
const FIELD_WORLD_PLANE: u32 = 0x14c;

/// Default property values and coordinate modes.
const DEFAULT_CLAMP: u32 = 3;
const DEFAULT_EFFECT_TYPE: u8 = 5;
const COORD_SPHERE_MAP: u32 = 2;
const COORD_SPECULAR_CUBE_MAP: u32 = 3;
const COORD_DIFFUSE_CUBE_MAP: u32 = 4;
const PROJECTION_FRAME_BYTES: u32 = 0x88;

/// `NiStream` version thresholds and offset.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_TWO_OLD_WORDS: u32 = 0x0a03_0004;
const VERSION_ONE_OLD_WORD: u32 = 0x0401_0010;

/// The pooled string's maker, the wrapped family's: called by address.
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;

/// Viewer-string format strings, extra buffer room and field labels.
const MODE_STRING_EXTRA: u32 = 0x19;
const FORMAT_PROJECTED_LIGHT: u32 = 0x0109_fe60;
const FORMAT_PROJECTED_SHADOW: u32 = 0x0109_fe48;
const FORMAT_ENVIRONMENT_MAP: u32 = 0x0109_fe30;
const FORMAT_FOG_MAP: u32 = 0x0109_fe20;
const FORMAT_WORLD_PARALLEL: u32 = 0x0109_fed0;
const FORMAT_WORLD_PERSPECTIVE: u32 = 0x0109_feb8;
const FORMAT_SPHERE_MAP: u32 = 0x0109_fea8;
const FORMAT_SPECULAR_CUBE_MAP: u32 = 0x0109_fe90;
const FORMAT_DIFFUSE_CUBE_MAP: u32 = 0x0109_fe78;
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const TEXT_MODEL_PROJ_MAT: u32 = 0x0109_ff50;
const TEXT_MODEL_PROJ_TRANS: u32 = 0x0109_ff3c;
const TEXT_TEXTURE_MODE: u32 = 0x0109_ff2c;
const TEXT_FILTER: u32 = 0x0109_ff20;
const TEXT_CLAMP: u32 = 0x0109_ff14;
const TEXT_COORD_MODE: u32 = 0x0109_ff04;
const TEXT_PLANE_ENABLE: u32 = 0x0109_fef4;
const TEXT_MODEL_PLANE: u32 = 0x0109_fee4;

/// Precision-parameterized `NiTextureEffect::UpdateProjection` (`00a92c40`).
fn update_projection_in<R: Real>(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let coord_mode = e.mem.u32(base.wrapping_add(FIELD_COORD_MODE));
    if coord_mode == COORD_SPHERE_MAP {
        let half = ld::<R>(e, HALF_FLOAT);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_TRANS + 4), half);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_TRANS), half);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_TRANS + 8), R::ZERO);
        let plus = dbl::<R>(e, HALF_DOUBLE);
        let minus = dbl::<R>(e, MINUS_HALF_DOUBLE);
        let r = |e: &Engine, i: u32| ld::<R>(e, base.wrapping_add(FIELD_WORLD_ROTATE + i * 4));
        let a = spill(r(e, 1));
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT), r(e, 2) * plus);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x0c), a * minus);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x18), R::ZERO);
        let c = spill(r(e, 4));
        fst(
            e,
            base.wrapping_add(FIELD_WORLD_PROJ_MAT + 4),
            r(e, 5) * plus,
        );
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x10), c * minus);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x1c), R::ZERO);
        let f = spill(r(e, 7));
        fst(
            e,
            base.wrapping_add(FIELD_WORLD_PROJ_MAT + 8),
            plus * r(e, 8),
        );
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x14), minus * f);
        fst(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT + 0x20), R::ZERO);
    } else {
        e.with_stack(PROJECTION_FRAME_BYTES, |e, frame| {
            let local = |offset: u32| frame.addr().wrapping_add(offset).wrapping_sub(4);
            if coord_mode == COORD_SPECULAR_CUBE_MAP || coord_mode == COORD_DIFFUSE_CUBE_MAP {
                let zero = R::ZERO.store();
                for i in [2u32, 1, 0] {
                    e.mem
                        .set_u32(base.wrapping_add(FIELD_WORLD_PROJ_TRANS + i * 4), zero);
                }
                let transposed = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_68c0,
                    crate::dispatch::math::transpose(
                        e,
                        Ptr::new(base.wrapping_add(FIELD_WORLD_ROTATE)),
                        Ptr::new(local(0x44)),
                    )
                )
                .addr();
                let product = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_MAT)),
                        Ptr::new(local(0x20)),
                        Ptr::new(transposed),
                    )
                )
                .addr();
                copy_words(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT), product, 9);
            } else {
                let scale = ld::<R>(e, base.wrapping_add(FIELD_WORLD_SCALE));
                let inverse = (R::ONE / scale).store();
                let pushed = R::load(inverse).store();
                let transposed = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_68c0,
                    crate::dispatch::math::transpose(
                        e,
                        Ptr::new(base.wrapping_add(FIELD_WORLD_ROTATE)),
                        Ptr::new(local(0x20)),
                    )
                )
                .addr();
                let product = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_MAT)),
                        Ptr::new(local(0x44)),
                        Ptr::new(transposed),
                    )
                )
                .addr();
                let scaled = typed_call!(
                    super::FAMILY,
                    0x00a8_5520,
                    super::matrix3::scale(
                        e,
                        Ptr::new(product),
                        Ptr::new(local(0x68)),
                        f32::from_bits(pushed),
                    )
                )
                .addr();
                copy_words(e, base.wrapping_add(FIELD_WORLD_PROJ_MAT), scaled, 9);
                let moved = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        Ptr::new(base.wrapping_add(FIELD_WORLD_PROJ_MAT)),
                        Ptr::new(local(0x14)),
                        Ptr::new(base.wrapping_add(FIELD_WORLD_TRANSLATE)),
                    )
                )
                .addr();
                for i in 0..3u32 {
                    let difference = ld::<R>(e, base.wrapping_add(FIELD_MODEL_PROJ_TRANS + i * 4))
                        - ld::<R>(e, moved.wrapping_add(i * 4));
                    fst(
                        e,
                        base.wrapping_add(FIELD_WORLD_PROJ_TRANS + i * 4),
                        difference,
                    );
                }
            }
        });
    }
    let r = |e: &Engine, i: u32| ld::<R>(e, base.wrapping_add(FIELD_WORLD_ROTATE + i * 4));
    let p = |e: &Engine, i: u32| ld::<R>(e, base.wrapping_add(FIELD_MODEL_PLANE + i * 4));
    let nx = ((r(e, 1) * p(e, 1) + r(e, 0) * p(e, 0)) + r(e, 2) * p(e, 2)).store();
    let ny = ((r(e, 3) * p(e, 0) + r(e, 4) * p(e, 1)) + r(e, 5) * p(e, 2)).store();
    let nz = ((r(e, 6) * p(e, 0) + r(e, 7) * p(e, 1)) + r(e, 8) * p(e, 2)).store();
    let t = |e: &Engine, i: u32| ld::<R>(e, base.wrapping_add(FIELD_WORLD_TRANSLATE + i * 4));
    let sum = t(e, 1) * R::load(ny) + t(e, 0) * R::load(nx);
    let revision = e.mem.u32(base.wrapping_add(FIELD_REVISION)).wrapping_add(1);
    e.mem.set_u32(base.wrapping_add(FIELD_REVISION), revision);
    let last = t(e, 2) * R::load(nz);
    e.mem.set_u32(base.wrapping_add(FIELD_WORLD_PLANE), nx);
    e.mem.set_u32(base.wrapping_add(FIELD_WORLD_PLANE + 4), ny);
    e.mem.set_u32(base.wrapping_add(FIELD_WORLD_PLANE + 8), nz);
    let dot = spill(sum + last);
    let offset = ld::<R>(e, base.wrapping_add(FIELD_MODEL_PLANE + 0xc))
        * ld::<R>(e, base.wrapping_add(FIELD_WORLD_SCALE));
    let constant = spill(dot + offset);
    fst(e, base.wrapping_add(FIELD_WORLD_PLANE + 0xc), constant);
}

// Typed from 00a92710
/// `NiTextureEffect::NiTextureEffect`: initializes `NiDynamicEffect`, projection transforms, planes and default modes.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_9320,
        dynamic_effect::construct(e, this)
    );
    e.mem.set_u32(base, TEXTURE_EFFECT_VTABLE);
    copy_words(
        e,
        base.wrapping_add(FIELD_MODEL_PROJ_MAT),
        CONSTRUCT_MATRIX,
        9,
    );
    for i in 0..3u32 {
        e.mem
            .set_u32(base.wrapping_add(FIELD_MODEL_PROJ_TRANS + i * 4), 0);
    }
    copy_words(
        e,
        base.wrapping_add(FIELD_WORLD_PROJ_MAT),
        CONSTRUCT_MATRIX,
        9,
    );
    for i in 0..3u32 {
        e.mem
            .set_u32(base.wrapping_add(FIELD_WORLD_PROJ_TRANS + i * 4), 0);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_TEXTURE), 0);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9970,
        crate::culling::camera::plane_from_normal(
            e,
            Ptr::new(base.wrapping_add(FIELD_MODEL_PLANE)),
            Ptr::new(CONSTRUCT_PLANE_NORMAL),
            0.0,
        )
    );
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9970,
        crate::culling::camera::plane_from_normal(
            e,
            Ptr::new(base.wrapping_add(FIELD_WORLD_PLANE)),
            Ptr::new(CONSTRUCT_PLANE_NORMAL),
            0.0,
        )
    );
    e.mem.set_u32(base.wrapping_add(FIELD_FILTER), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_TEXTURE_MODE), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_COORD_MODE), 0);
    e.mem.set_u8(base.wrapping_add(FIELD_PLANE_ENABLE), 0);
    e.mem
        .set_u8(base.wrapping_add(FIELD_EFFECT_TYPE), DEFAULT_EFFECT_TYPE);
    e.mem.set_u32(base.wrapping_add(FIELD_CLAMP), DEFAULT_CLAMP);
    this
}

// Typed from 00a927d0
/// `NiTextureEffect::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TEXTURE_EFFECT_RTTI)
}

// Typed from 00a927e0
/// `NiTextureEffect::_SDMInit`: interns the four static texture-type fixed strings.
pub fn sdm_init(e: &mut Engine) {
    for (slot, literal) in STATIC_STRINGS {
        let old = e.mem.u32(slot);
        if old != literal {
            let handle = e.call(FIXED_STRING_FROM_TEXT, &args![literal]).u32();
            e.mem.set_u32(slot, handle);
            name_release(e, old);
        }
    }
}

// Typed from 00a928b0
/// `NiTextureEffect::_SDMShutdown`: replaces each non-null static fixed string with `00a5b690(0)` and releases the old handle.
pub fn sdm_shutdown(e: &mut Engine) {
    for (slot, _) in STATIC_STRINGS {
        let old = e.mem.u32(slot);
        if old != 0 {
            let handle = e.call(FIXED_STRING_FROM_TEXT, &args![0u32]).u32();
            e.mem.set_u32(slot, handle);
            name_release(e, old);
        }
    }
}

// Typed from 00a92960
/// Matches `*text` against the four SDM static texture-effect strings (pointer equality or `NiStricmp`), writing the index.
pub fn find_texture_type(e: &mut Engine, text: u32, index: u32) -> bool {
    for (i, (slot, _)) in STATIC_STRINGS.iter().enumerate() {
        let wanted = e.mem.u32(text);
        let known = e.mem.u32(*slot);
        let found = known == wanted
            || (wanted != 0
                && known != 0
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, known, wanted)
                ) == 0);
        if found {
            e.mem.set_u32(index, u32::try_from(i).unwrap_or(0));
            return true;
        }
    }
    false
}

// Typed from 00a929b0
/// `NiTextureEffect` stream creator (`CreateObject`): allocates 0x15c bytes and constructs in place.
pub fn create_object(e: &mut Engine) -> Ptr {
    let memory = ni_new(e, TEXTURE_EFFECT_SIZE);
    if memory == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a9_2710, construct(e, Ptr::new(memory)))
}

// Typed from 00a929d0
/// `NiTextureEffect::LinkObject`: links base `NiDynamicEffect` and assigns the linked texture smart pointer.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_9070,
        dynamic_effect::link_object(e, this, stream)
    );
    let texture = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, this.addr().wrapping_add(FIELD_TEXTURE), texture);
}

// Typed from 00a92a30
/// `NiTextureEffect::RegisterStreamables`: registers base, then the texture via slot `+0x54` when present.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a6_ff10,
        camera::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let texture = e.mem.u32(this.addr().wrapping_add(FIELD_TEXTURE));
    if texture != 0 {
        e.vcall(texture, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a92a60
/// `NiTextureEffect::GetViewerString(name, TextureType)`.
pub fn get_texture_type_viewer_string(e: &mut Engine, name: u32, mode: u32) -> u32 {
    let format = match mode {
        0 => Some(FORMAT_PROJECTED_LIGHT),
        1 => Some(FORMAT_PROJECTED_SHADOW),
        2 => Some(FORMAT_ENVIRONMENT_MAP),
        3 => Some(FORMAT_FOG_MAP),
        _ => None,
    };
    format_viewer_string(e, Ptr::new(name), MODE_STRING_EXTRA, format).addr()
}

// Typed from 00a92b00
/// `NiTextureEffect::GetViewerString(name, CoordGenType)`.
pub fn get_coord_gen_viewer_string(e: &mut Engine, name: u32, mode: u32) -> u32 {
    let format = match mode {
        0 => FORMAT_WORLD_PARALLEL,
        1 => FORMAT_WORLD_PERSPECTIVE,
        2 => FORMAT_SPHERE_MAP,
        3 => FORMAT_SPECULAR_CUBE_MAP,
        4 => FORMAT_DIFFUSE_CUBE_MAP,
        _ => FORMAT_UNKNOWN,
    };
    format_viewer_string(e, Ptr::new(name), MODE_STRING_EXTRA, Some(format)).addr()
}

// Typed from 00a92bd0
/// `NiTextureEffect` scalar deleting destructor: notifies global listener, releases texture, destroys base, frees 0x15c bytes if bit 0 is set.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), TEXTURE_EFFECT_VTABLE);
    let global = e.global::<u32>(EFFECT_LISTENER_GLOBAL);
    if global != 0 {
        e.vcall(global, SLOT_LISTENER_NOTIFY, &args![this]);
    }
    let texture = e.mem.u32(this.addr().wrapping_add(FIELD_TEXTURE));
    if texture != 0 {
        release_ref(e, texture);
    }
    typed_call!(
        super::FAMILY,
        0x00a6_9030,
        dynamic_effect::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TEXTURE_EFFECT_SIZE);
    }
    this
}

// Typed from 00a92c40
/// `NiTextureEffect::UpdateProjection`: recomputes world projection matrix/translation, world clip plane and bumps `m_uiRevID`.
pub fn update_projection(e: &mut Engine, this: Ptr) {
    if float_precision() || directed_rounding() {
        update_projection_in::<Main24>(e, this);
    } else {
        update_projection_in::<f64>(e, this);
    }
}

// Typed from 00a92ef0
/// `NiTextureEffect::UpdateWorldData`: runs `NiAVObject::UpdateWorldData` then `UpdateProjection`.
pub fn update_world_data(e: &mut Engine, this: Ptr, data: u32) {
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_8c60,
        crate::culling::update::update_world_data(e, this.cast(), data)
    );
    typed_call!(super::FAMILY, 0x00a9_2c40, update_projection(e, this));
}

// Typed from 00a92f10
/// `NiTextureEffect` member copy: copies `NiDynamicEffect`, ref-counted texture, model projection, modes and planes.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    typed_call!(
        super::FAMILY,
        0x00a6_8d40,
        dynamic_effect::copy_members(e, this, dest.addr(), cloning)
    );
    let (source, target) = (this.addr(), dest.addr());
    let old = e.mem.u32(target.wrapping_add(FIELD_TEXTURE));
    if old != e.mem.u32(source.wrapping_add(FIELD_TEXTURE)) {
        if old != 0 {
            release_ref(e, old);
        }
        let texture = e.mem.u32(source.wrapping_add(FIELD_TEXTURE));
        e.mem.set_u32(target.wrapping_add(FIELD_TEXTURE), texture);
        if texture != 0 {
            add_ref(e, texture);
        }
    }
    copy_words(
        e,
        target.wrapping_add(FIELD_MODEL_PROJ_MAT),
        source.wrapping_add(FIELD_MODEL_PROJ_MAT),
        9,
    );
    copy_words(
        e,
        target.wrapping_add(FIELD_MODEL_PROJ_TRANS),
        source.wrapping_add(FIELD_MODEL_PROJ_TRANS),
        3,
    );
    copy_words(
        e,
        target.wrapping_add(FIELD_FILTER),
        source.wrapping_add(FIELD_FILTER),
        4,
    );
    let enable = e.mem.u8(source.wrapping_add(FIELD_PLANE_ENABLE));
    e.mem
        .set_u8(target.wrapping_add(FIELD_PLANE_ENABLE), enable);
    copy_words(
        e,
        target.wrapping_add(FIELD_MODEL_PLANE),
        source.wrapping_add(FIELD_MODEL_PLANE),
        4,
    );
    copy_words(
        e,
        target.wrapping_add(FIELD_WORLD_PLANE),
        source.wrapping_add(FIELD_WORLD_PLANE),
        4,
    );
}

// Typed from 00a93040
/// `NiTextureEffect::IsEqual`: checks base, model projection matrix/translation, modes, plane enable and model plane.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (mine, theirs) = (this.addr(), other.addr());
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a6_8d80,
        dynamic_effect::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let mat_equal = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9ae0,
        crate::cell_refs::reference_updates::ni_matrix3_operator_eq(
            e,
            Ptr::new(theirs.wrapping_add(FIELD_MODEL_PROJ_MAT)),
            Ptr::new(mine.wrapping_add(FIELD_MODEL_PROJ_MAT)),
        )
    );
    if !mat_equal {
        return false;
    }
    let trans_differs = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(theirs.wrapping_add(FIELD_MODEL_PROJ_TRANS)),
            Ptr::new(mine.wrapping_add(FIELD_MODEL_PROJ_TRANS)),
        )
    );
    if trans_differs {
        return false;
    }
    for offset in [
        FIELD_FILTER,
        FIELD_CLAMP,
        FIELD_TEXTURE_MODE,
        FIELD_COORD_MODE,
    ] {
        if e.mem.u32(theirs.wrapping_add(offset)) != e.mem.u32(mine.wrapping_add(offset)) {
            return false;
        }
    }
    if e.mem.u8(theirs.wrapping_add(FIELD_PLANE_ENABLE))
        != e.mem.u8(mine.wrapping_add(FIELD_PLANE_ENABLE))
    {
        return false;
    }
    let plane_differs = typed_call!(
        crate::geometry::FAMILY,
        0x00a9_26b0,
        crate::geometry::vectors::unequal(
            e,
            Ptr::new(theirs.wrapping_add(FIELD_MODEL_PLANE)),
            Ptr::new(mine.wrapping_add(FIELD_MODEL_PLANE)),
        )
    );
    plane_differs.to_le_bytes()[0] == 0
}

// Typed from 00a930f0
/// `NiTextureEffect::CreateClone`: allocates 0x15c bytes, constructs when non-null, and runs `copy_members`.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let memory = ni_new(e, TEXTURE_EFFECT_SIZE);
    let clone = if memory == 0 {
        Ptr::NULL
    } else {
        typed_call!(super::FAMILY, 0x00a9_2710, construct(e, Ptr::new(memory)))
    };
    typed_call!(
        super::FAMILY,
        0x00a9_2f10,
        copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00a93140
/// `NiTextureEffect::LoadBinary`: loads base, model projection, modes, link ID, plane enable/plane and legacy version words.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_8ea0,
        dynamic_effect::load_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a5_9a30,
        matrix3::load_binary(e, Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_MAT)), stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a5_9be0,
        color::color_load_binary(
            e,
            Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_TRANS)),
            stream
        )
    );
    e.with_stack(12, |e, frame| {
        let a = frame.addr();
        let b = frame.addr().wrapping_add(4);
        let argument = frame.addr().wrapping_add(8);
        e.mem.set_u32(argument, stream.addr());
        stream_io_one(e, stream, false, b, 4, a, 4);
        let filter = e.mem.u32(b);
        e.mem.set_u32(base.wrapping_add(FIELD_FILTER), filter);
        for offset in [FIELD_CLAMP, FIELD_TEXTURE_MODE, FIELD_COORD_MODE] {
            stream_io_one(e, stream, false, a, 4, b, 4);
            let value = e.mem.u32(a);
            e.mem.set_u32(base.wrapping_add(offset), value);
        }
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
        stream_io_one(e, stream, false, argument, 1, b, 1);
        let enable = u8::from(e.mem.u8(argument) != 0);
        e.mem.set_u8(base.wrapping_add(FIELD_PLANE_ENABLE), enable);
        typed_call!(
            crate::collision::FAMILY,
            0x00a6_9ac0,
            crate::collision::primitives::sphere_load_binary(
                e,
                Ptr::new(base.wrapping_add(FIELD_MODEL_PLANE)),
                stream,
            )
        );
        let version = e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
        if version < VERSION_TWO_OLD_WORDS {
            stream_io_one(e, stream, false, a, 2, b, 2);
            stream_io_one(e, stream, false, a, 2, b, 2);
        }
        let version = e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
        if version < VERSION_ONE_OLD_WORD {
            stream_io_one(e, stream, false, a, 2, b, 2);
        }
    });
}

// Typed from 00a932f0
/// `NiTextureEffect::SaveBinary`: saves base, model projection, modes, texture link ID, plane enable and model plane.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_8f80,
        dynamic_effect::save_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a5_9a90,
        matrix3::save_binary(e, Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_MAT)), stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_9780,
        color::color_save_binary(
            e,
            Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_TRANS)),
            stream
        )
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr().wrapping_add(4);
        e.mem.set_u32(argument, stream.addr());
        for offset in [
            FIELD_FILTER,
            FIELD_CLAMP,
            FIELD_TEXTURE_MODE,
            FIELD_COORD_MODE,
        ] {
            stream_io_one(e, stream, true, base.wrapping_add(offset), 4, local, 4);
        }
        let texture = e.mem.u32(base.wrapping_add(FIELD_TEXTURE));
        e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![texture]);
        let enable = e.mem.u8(base.wrapping_add(FIELD_PLANE_ENABLE));
        e.mem.set_u8(argument, enable);
        stream_io_one(e, stream, true, argument, 1, local, 1);
    });
    typed_call!(
        crate::collision::FAMILY,
        0x00eb_5410,
        crate::collision::primitives::sphere_save_binary(
            e,
            Ptr::new(base.wrapping_add(FIELD_MODEL_PLANE)),
            stream,
        )
    );
}

// Typed from 00a93400
/// `NiTextureEffect::GetViewerStrings`: appends base strings, class name, projection, modes (note texture mode twice), plane flag and plane.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_9140,
        dynamic_effect::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(TEXTURE_EFFECT_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let text = typed_call!(
            super::FAMILY,
            0x00a5_98f0,
            matrix3::get_viewer_string(
                e,
                Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_MAT)),
                Ptr::new(TEXT_MODEL_PROJ_MAT),
            )
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
        let text = typed_call!(
            super::FAMILY,
            0x00a5_9af0,
            point3::get_viewer_string(
                e,
                Ptr::new(base.wrapping_add(FIELD_MODEL_PROJ_TRANS)),
                Ptr::new(TEXT_MODEL_PROJ_TRANS),
            )
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
        let mode = e.mem.u32(base.wrapping_add(FIELD_TEXTURE_MODE));
        let text = typed_call!(
            super::FAMILY,
            0x00a9_2a60,
            get_texture_type_viewer_string(e, TEXT_TEXTURE_MODE, mode)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let filter = e.mem.u32(base.wrapping_add(FIELD_FILTER));
        let text = typed_call!(
            super::FAMILY,
            0x00a6_9c50,
            texturing_property::viewer_string_filter_mode(e, TEXT_FILTER, filter)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let clamp = e.mem.u32(base.wrapping_add(FIELD_CLAMP));
        let text = typed_call!(
            super::FAMILY,
            0x00a6_9b90,
            texturing_property::viewer_string_clamp_mode(e, TEXT_CLAMP, clamp)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let mode = e.mem.u32(base.wrapping_add(FIELD_TEXTURE_MODE));
        let text = typed_call!(
            super::FAMILY,
            0x00a9_2a60,
            get_texture_type_viewer_string(e, TEXT_TEXTURE_MODE, mode)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let coord = e.mem.u32(base.wrapping_add(FIELD_COORD_MODE));
        let text = typed_call!(
            super::FAMILY,
            0x00a9_2b00,
            get_coord_gen_viewer_string(e, TEXT_COORD_MODE, coord)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let enable = e.mem.u8(base.wrapping_add(FIELD_PLANE_ENABLE)) != 0;
        let text = viewer_bool(e, TEXT_PLANE_ENABLE, enable);
        append_slot_viewer_text(e, strings, slot, text);
        let text = typed_call!(
            super::FAMILY,
            0x00a6_9a60,
            plane::get_viewer_string(
                e,
                Ptr::new(base.wrapping_add(FIELD_MODEL_PLANE)),
                TEXT_MODEL_PLANE,
            )
        );
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_2710, construct(Ptr) -> Ptr),
        entry!(0x00a9_27d0, get_rtti() -> Ptr),
        entry!(0x00a9_27e0, sdm_init()),
        entry!(0x00a9_28b0, sdm_shutdown()),
        entry!(0x00a9_2960, find_texture_type(u32, u32) -> bool),
        entry!(0x00a9_29b0, create_object() -> Ptr),
        entry!(0x00a9_29d0, link_object(Ptr, Ptr)),
        entry!(0x00a9_2a30, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_2a60, get_texture_type_viewer_string(u32, u32) -> u32),
        entry!(0x00a9_2b00, get_coord_gen_viewer_string(u32, u32) -> u32),
        entry!(0x00a9_2bd0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_2c40, update_projection(Ptr)),
        entry!(0x00a9_2ef0, update_world_data(Ptr, u32)),
        entry!(0x00a9_2f10, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a9_3040, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_30f0, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a9_3140, load_binary(Ptr, Ptr)),
        entry!(0x00a9_32f0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_3400, get_viewer_strings(Ptr, Ptr)),
    ]
}
