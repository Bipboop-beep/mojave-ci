//! `NiUVController`: UV animation controller driving a target geometry's texture coordinates
//! from an `NiUVData` object.
//!
//! [`on_pre_display`] computes UV transforms over [`Real`] (`Main24` under directed rounding,
//! `f32` on main, `f64` on AI threads) with exact f32 intermediate spills matching the executable.

use super::old_animation_converter::release;
use super::path_controller::assign_counted;
use super::uv_data::{append_viewer_string_slot, channel_fields, NI_GET_VIEWER_STRING};
use super::FAMILY;
use crate::anim_keys::key_ops::{stream_read, stream_write};
use crate::image;
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_load64, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiUVController` vtable, `NiRTTI` record, and object size.
const NI_UV_CONTROLLER_VTABLE: u32 = 0x0109_8064;
const NI_UV_CONTROLLER_RTTI: u32 = 0x011f_3f18;
const NI_UV_CONTROLLER_SIZE: u32 = 0x50;
/// `NiTimeController` base methods not yet native.
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
/// `NiTimeController` offsets: `m_fLoKeyTime` (+0x14), `m_fHiKeyTime` (+0x18),
/// `m_fScaledTime` (+0x28), `m_pkTarget` (+0x2c).
const TIME_LO_KEY: u32 = 0x14;
const TIME_HI_KEY: u32 = 0x18;
const TIME_SCALED: u32 = 0x28;
const TIME_TARGET: u32 = 0x2c;
/// `NiUVData` last evaluated value offsets (`m_fLastUOffset`..`m_fLastVTiling`).
const DATA_LAST_U_OFFSET: u32 = 0x38;
const DATA_LAST_V_OFFSET: u32 = 0x3c;
const DATA_LAST_U_TILING: u32 = 0x40;
const DATA_LAST_V_TILING: u32 = 0x44;
/// Target `NiGeometry::m_spModelData`, `NiGeometryData::m_usVertices`, `m_usDataFlags`.
const TARGET_MODEL_DATA: u32 = 0xb8;
const DATA_VERTICES: u32 = 0x8;
const DATA_FLAGS: u32 = 0xc;
/// `0.5` (`double`), and `FLT_MAX`/`-FLT_MAX` float/double constants in `.rdata`.
const HALF_DOUBLE: u32 = 0x0101_1588;
const LO_START: u32 = 0x0101_6970;
const HI_START: u32 = 0x0101_5f5c;
const LO_LIMIT: u32 = 0x0102_31b0;
const HI_LIMIT: u32 = 0x0102_41b0;
/// Virtual slots on `NiUVData` and `NiStream`.
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
/// `NiGeometryData::MarkAsChanged` mask for UV coordinates.
const MARK_UV_CHANGED: u32 = 8;

image! {
    /// `NiUVController` (Xbox PDB), 0x50 bytes: `NiTimeController` base followed by last key
    /// indices, texture set index, `NiUVData` smart pointer, and pre-display flag.
    pub struct NiUVController / NiUVControllerImage: 0x50 {
        0x00 _base: [u8; 0x34],
        0x34 m_uiLastUOffsetIdx: u32,
        0x38 m_uiLastUTilingIdx: u32,
        0x3C m_uiLastVOffsetIdx: u32,
        0x40 m_uiLastVTilingIdx: u32,
        0x44 m_usTextureSet: u16,
        0x46 _pad46: u16,
        0x48 m_spUVData: u32,
        0x4C m_bNeedPreDisplay: u8,
        0x4D _pad4d: [u8; 3],
    }
}

fn channel_keys(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    channel: u32,
    count: Ptr,
    kind: Ptr,
    size: Ptr,
) -> u32 {
    let data = e.get(this, NiUVController::m_spUVData);
    if data == 0 {
        e.mem.set_u32(count.addr(), 0);
        e.mem.set_u32(kind.addr(), 0);
        e.mem.set_u8(size.addr(), 0);
        return 0;
    }
    let (count_at, keys_at, type_at, size_at) = channel_fields(channel);
    let word = e.mem.u32(data + count_at);
    e.mem.set_u32(count.addr(), word);
    let word = e.mem.u32(data + type_at);
    e.mem.set_u32(kind.addr(), word);
    let byte = e.mem.u8(data + size_at);
    e.mem.set_u8(size.addr(), byte);
    e.mem.u32(data + keys_at)
}

fn construct_in_place(e: &mut Engine, block: u32) {
    let this = Ptr::<NiUVController>::new(block);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d220,
        crate::nimain::time_controller::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, NI_UV_CONTROLLER_VTABLE);
    e.set(this, NiUVController::m_spUVData, 0);
    e.set(this, NiUVController::m_usTextureSet, 0);
    e.set(this, NiUVController::m_uiLastUOffsetIdx, 0);
    e.set(this, NiUVController::m_uiLastVOffsetIdx, 0);
    e.set(this, NiUVController::m_uiLastUTilingIdx, 0);
    e.set(this, NiUVController::m_uiLastVTilingIdx, 0);
    e.set(this, NiUVController::m_bNeedPreDisplay, 0);
}

// Typed from 00a45910
/// `NiUVController::LinkObject`: links base controller and assigns `m_spUVData` from the stream.
pub fn link_object(e: &mut Engine, this: Ptr<NiUVController>, stream: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d500,
        crate::nimain::time_controller::link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
    );
    assign_counted(e, this.addr() + 0x48, object);
}

// Typed from 00a45970
/// `NiUVController::RegisterStreamables`: registers base controller and `m_spUVData` when present.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiUVController>, stream: u32) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.get(this, NiUVController::m_spUVData);
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a459a0
/// `NiUVController::IsEqual`: compares base controller, texture set, and UV data.
pub fn is_equal(e: &mut Engine, this: Ptr<NiUVController>, other: Ptr<NiUVController>) -> bool {
    if !engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_cc80, crate::nimain::time_controller::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other).bool() {
        return false;
    }
    if e.get(this, NiUVController::m_usTextureSet) != e.get(other, NiUVController::m_usTextureSet) {
        return false;
    }
    let theirs = e.get(other, NiUVController::m_spUVData);
    let mine = e.get(this, NiUVController::m_spUVData);
    if (mine == 0) != (theirs == 0) {
        return false;
    }
    mine == 0 || e.vcall(mine, SLOT_IS_EQUAL, &args![theirs]).bool()
}

// Typed from 00a459f0
/// `NiUVController::GetUOffsetData`: returns the U offset key array and writes count/type/size.
pub fn u_offset_keys(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    count: Ptr,
    kind: Ptr,
    size: Ptr,
) -> u32 {
    channel_keys(e, this, 0, count, kind, size)
}

// Typed from 00a45a40
/// `NiUVController::GetVOffsetData`: returns the V offset key array and writes count/type/size.
pub fn v_offset_keys(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    count: Ptr,
    kind: Ptr,
    size: Ptr,
) -> u32 {
    channel_keys(e, this, 1, count, kind, size)
}

// Typed from 00a45a90
/// `NiUVController::GetUTilingData`: returns the U tiling key array and writes count/type/size.
pub fn u_tiling_keys(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    count: Ptr,
    kind: Ptr,
    size: Ptr,
) -> u32 {
    channel_keys(e, this, 2, count, kind, size)
}

// Typed from 00a45ae0
/// `NiUVController::GetVTilingData`: returns the V tiling key array and writes count/type/size.
pub fn v_tiling_keys(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    count: Ptr,
    kind: Ptr,
    size: Ptr,
) -> u32 {
    channel_keys(e, this, 3, count, kind, size)
}

// Typed from 00a45b30
/// `NiUVController::GetRTTI`: returns `NiUVController::ms_RTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_UV_CONTROLLER_RTTI)
}

// Typed from 00a45b40
/// `NiUVController::SetTarget`: resets UV data last offsets to `0.0` and tilings to `1.0`, then
/// tail-calls `NiTimeController::SetTarget`.
pub fn set_target(e: &mut Engine, this: Ptr<NiUVController>, target: u32) {
    let data = e.get(this, NiUVController::m_spUVData);
    let one = x87_store32(1.0);
    e.mem.set_u32(data + DATA_LAST_U_OFFSET, 0);
    e.mem.set_u32(data + DATA_LAST_V_OFFSET, 0);
    e.mem.set_u32(data + DATA_LAST_U_TILING, one);
    e.mem.set_u32(data + DATA_LAST_V_TILING, one);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d450,
        crate::nimain::time_controller::set_target(e, crate::word_as(this), crate::word_as(target))
    );
}

// Typed from 00a45b60
/// `NiUVController::~NiUVController`: restores vtable, releases `m_spUVData`, and tail-calls
/// `NiTimeController::~NiTimeController`.
pub fn destruct(e: &mut Engine, this: Ptr<NiUVController>) {
    e.mem.set_u32(this.addr(), NI_UV_CONTROLLER_VTABLE);
    let data = e.get(this, NiUVController::m_spUVData);
    if data != 0 {
        release(e, data);
        e.set(this, NiUVController::m_spUVData, 0);
    }
    let data = e.get(this, NiUVController::m_spUVData);
    if data != 0 {
        release(e, data);
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d290,
        crate::nimain::time_controller::destruct(e, crate::word_as(this))
    );
}

// Typed from 00a45bc0
/// `NiUVController::ResetTimeExtrema`: recomputes `m_fLoKeyTime` and `m_fHiKeyTime` across all
/// populated UV key channels.
pub fn reset_time_extrema(e: &mut Engine, this: Ptr<NiUVController>) {
    let base = this.addr();
    let data = e.get(this, NiUVController::m_spUVData);
    let lo = x87_quiet_bits(e.mem.u32(LO_START));
    e.mem.set_u32(base + TIME_LO_KEY, lo);
    let hi = x87_quiet_bits(e.mem.u32(HI_START));
    e.mem.set_u32(base + TIME_HI_KEY, hi);
    for channel in 0..4 {
        if data == 0 {
            return;
        }
        let (count_at, keys_at, _, size_at) = channel_fields(channel);
        let keys = e.mem.u32(data + keys_at);
        let count = e.mem.u32(data + count_at);
        let size = u32::from(e.mem.u8(data + size_at));
        if keys == 0 {
            continue;
        }
        let first = x87_load32(e.mem.u32(keys));
        let take_first = if channel == 0 {
            first < x87_load64(e.mem.u64(LO_LIMIT))
        } else {
            x87_load32(e.mem.u32(base + TIME_LO_KEY)) > first
        };
        if take_first {
            let word = x87_quiet_bits(e.mem.u32(keys));
            e.mem.set_u32(base + TIME_LO_KEY, word);
        }
        let last = keys.wrapping_add(size.wrapping_mul(count.wrapping_sub(1)));
        let last_time = x87_load32(e.mem.u32(last));
        let take_last = if channel == 0 {
            last_time > x87_load64(e.mem.u64(HI_LIMIT))
        } else {
            x87_load32(e.mem.u32(base + TIME_HI_KEY)) < last_time
        };
        if take_last {
            let word = x87_quiet_bits(e.mem.u32(last));
            e.mem.set_u32(base + TIME_HI_KEY, word);
        }
    }
}

// Typed from 00a45cf0
/// `NiUVController::Update`: sets `m_bNeedPreDisplay` unless `DontDoUpdate` says to skip.
pub fn update(e: &mut Engine, this: Ptr<NiUVController>, time: Ptr) {
    let t = x87_quiet_bits(e.mem.u32(time.addr()));
    let skip = typed_call!(
        FAMILY,
        0x00a3_6250,
        super::controllers::dont_do_update(e, Ptr::new(this.addr()), f32::from_bits(t))
    );
    if !skip {
        e.set(this, NiUVController::m_bNeedPreDisplay, 1);
    }
}

#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

fn on_pre_display_at<R: Real>(e: &mut Engine, this: Ptr<NiUVController>) {
    if e.get(this, NiUVController::m_bNeedPreDisplay) == 0 {
        return;
    }
    let target = e.mem.u32(this.addr() + TIME_TARGET);
    let geometry = e.mem.u32(target + TARGET_MODEL_DATA);
    let sets = e.mem.u16(geometry + DATA_FLAGS) & 1;
    if e.get(this, NiUVController::m_usTextureSet) >= sets {
        return;
    }
    let one = x87_store32(1.0);
    e.with_stack(0x24, |e, locals| {
        let l = locals.addr();
        let (size_word, count_word, type_word) = (l, l + 4, l + 8);
        let (v_offset, u_tiling, v_tiling, u_offset) = (l + 0xc, l + 0x10, l + 0x14, l + 0x18);
        let (v_translate, v_scale) = (l + 0x1c, l + 0x20);
        let channels = [
            (0u32, u_offset, 0x34u32, 0u32),
            (1, v_offset, 0x3c, 0),
            (2, u_tiling, 0x38, one),
            (3, v_tiling, 0x40, one),
        ];
        for (channel, value, last_index, default) in channels {
            e.mem.set_u32(value, default);
            let (c_ptr, t_ptr, s_ptr) = (
                Ptr::new(count_word),
                Ptr::new(type_word),
                Ptr::new(size_word),
            );
            let keys = match channel {
                0 => typed_call!(
                    FAMILY,
                    0x00a4_59f0,
                    u_offset_keys(e, this, c_ptr, t_ptr, s_ptr)
                ),
                1 => typed_call!(
                    FAMILY,
                    0x00a4_5a40,
                    v_offset_keys(e, this, c_ptr, t_ptr, s_ptr)
                ),
                2 => typed_call!(
                    FAMILY,
                    0x00a4_5a90,
                    u_tiling_keys(e, this, c_ptr, t_ptr, s_ptr)
                ),
                _ => typed_call!(
                    FAMILY,
                    0x00a4_5ae0,
                    v_tiling_keys(e, this, c_ptr, t_ptr, s_ptr)
                ),
            };
            if keys != 0 {
                let time = x87_quiet_bits(e.mem.u32(this.addr() + TIME_SCALED));
                let key_type = e.mem.u32(type_word);
                let key_count = e.mem.u32(count_word);
                let key_size = e.mem.u32(size_word);
                let last_idx = this.addr() + last_index;
                let result = typed_call!(
                    crate::anim_keys::FAMILY,
                    0x00a2_6b40,
                    crate::anim_keys::float_keys::gen_interp(
                        e,
                        crate::word_as(time),
                        Ptr::new(keys),
                        key_type,
                        key_count,
                        Ptr::new(last_idx),
                        crate::word_as(key_size)
                    );
                    words time, keys, key_type, key_count, last_idx, key_size
                );
                e.mem.set_u32(value, x87_store32(result));
            }
        }
        let data = e.get(this, NiUVController::m_spUVData);
        let a_bits = (ld::<R>(e, u_tiling) / ld::<R>(e, data + DATA_LAST_U_TILING)).store();
        e.mem.set_u32(type_word, a_bits);
        let word = x87_quiet_bits(e.mem.u32(data + DATA_LAST_U_OFFSET));
        e.mem.set_u32(count_word, word);
        let b_bits = (ld::<R>(e, v_tiling) / ld::<R>(e, data + DATA_LAST_V_TILING)).store();
        e.mem.set_u32(v_scale, b_bits);
        let word = x87_quiet_bits(e.mem.u32(data + DATA_LAST_V_OFFSET));
        e.mem.set_u32(size_word, word);
        let set = u32::from(e.get(this, NiUVController::m_usTextureSet));
        let mut pair = typed_call!(
            crate::geometry::FAMILY,
            0x00a6_6960,
            crate::geometry::pack::texture_set(e, Ptr::new(geometry), set)
        );
        let a = ld::<R>(e, type_word);
        let vertices = e.mem.u16(geometry + DATA_VERTICES);
        let half = R::narrow(f64::from_bits(e.mem.u64(HALF_DOUBLE)));
        let scaled_half_a = (R::ONE - a) * half;
        let u = ld::<R>(e, u_offset);
        let shifted = (u - ld::<R>(e, count_word) * a).store();
        e.mem.set_u32(u_offset, shifted);
        let u_translate = (scaled_half_a - ld::<R>(e, u_offset)).store();
        e.mem.set_u32(u_offset, u_translate);
        let b = ld::<R>(e, v_scale);
        let shifted = (ld::<R>(e, v_offset) - ld::<R>(e, size_word) * b).store();
        e.mem.set_u32(v_scale, shifted);
        let translate = (half * (R::ONE - b) + ld::<R>(e, v_scale)).store();
        e.mem.set_u32(v_translate, translate);
        if vertices != 0 {
            let u_add = ld::<R>(e, u_offset);
            let v_add = ld::<R>(e, v_translate);
            for _ in 0..vertices {
                let s = ld::<R>(e, pair) * a + u_add;
                e.mem.set_u32(pair, s.store());
                let t = ld::<R>(e, pair + 4) * b + v_add;
                e.mem.set_u32(pair + 4, t.store());
                pair = pair.wrapping_add(8);
            }
        }
        let data = e.get(this, NiUVController::m_spUVData);
        e.mem
            .set_u32(data + DATA_LAST_U_OFFSET, x87_quiet_bits(u.store()));
        let word = x87_quiet_bits(e.mem.u32(v_offset));
        e.mem.set_u32(data + DATA_LAST_V_OFFSET, word);
        let word = x87_quiet_bits(e.mem.u32(u_tiling));
        e.mem.set_u32(data + DATA_LAST_U_TILING, word);
        let word = x87_quiet_bits(e.mem.u32(v_tiling));
        e.mem.set_u32(data + DATA_LAST_V_TILING, word);
        typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, Ptr::new(geometry), MARK_UV_CHANGED)
        );
        e.set(this, NiUVController::m_bNeedPreDisplay, 0);
    });
}

// Typed from 00a45d10
/// `NiUVController::OnPreDisplay`: evaluates all four UV channels, transforms the target texture
/// coordinate set in place, stores the new last values, marks UVs changed, and clears the flag.
pub fn on_pre_display(e: &mut Engine, this: Ptr<NiUVController>) {
    if directed_rounding() {
        on_pre_display_at::<Main24>(e, this);
    } else if float_precision() {
        on_pre_display_at::<f32>(e, this);
    } else {
        on_pre_display_at::<f64>(e, this);
    }
}

// Typed from 00a45f50
/// `NiUVController::CreateObject`: allocates and constructs an empty `NiUVController`, or null.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_UV_CONTROLLER_SIZE)
    );
    if block == 0 {
        return 0;
    }
    construct_in_place(e, block);
    block
}

// Typed from 00a45fa0
/// `NiUVController::SetUVData`: assigns `m_spUVData`, resets the four last key indices, and
/// recomputes the key time range.
pub fn set_uv_data(e: &mut Engine, this: Ptr<NiUVController>, data: u32) {
    assign_counted(e, this.addr() + 0x48, data);
    e.set(this, NiUVController::m_uiLastUOffsetIdx, 0);
    e.set(this, NiUVController::m_uiLastVOffsetIdx, 0);
    e.set(this, NiUVController::m_uiLastUTilingIdx, 0);
    e.set(this, NiUVController::m_uiLastVTilingIdx, 0);
    typed_call!(FAMILY, 0x00a4_5bc0, reset_time_extrema(e, this));
}

// Typed from 00a46000
/// `NiUVController::_scalar_deleting_destructor_`: destroys `this` and frees `0x50` bytes when
/// bit 0 of `flags` is set.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiUVController>,
    flags: u32,
) -> Ptr<NiUVController> {
    typed_call!(FAMILY, 0x00a4_5b60, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_UV_CONTROLLER_SIZE)
        );
    }
    this
}

// Typed from 00a46020
/// `NiUVController::LoadBinary`: loads base controller, 2-byte texture set, and UV data link ID.
pub fn load_binary(e: &mut Engine, this: Ptr<NiUVController>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d5e0,
        crate::nimain::time_controller::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    e.with_stack(4, |e, word| {
        stream_read(e, stream, this.addr() + 0x44, 2, word.addr());
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00a46070
/// `NiUVController::SaveBinary`: saves base controller, 2-byte texture set, and UV data link ID.
pub fn save_binary(e: &mut Engine, this: Ptr<NiUVController>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d730,
        crate::nimain::time_controller::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    e.with_stack(4, |e, word| {
        stream_write(e, stream, this.addr() + 0x44, 2, word.addr());
    });
    let data = e.get(this, NiUVController::m_spUVData);
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a460c0
/// `NiUVController::CreateClone`: allocates and clones an `NiUVController`.
pub fn create_clone(e: &mut Engine, this: Ptr<NiUVController>, process: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_UV_CONTROLLER_SIZE)
    );
    if block != 0 {
        construct_in_place(e, block);
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_cfe0,
        crate::nimain::time_controller::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(block),
            crate::word_as(process)
        )
    );
    let clone = Ptr::<NiUVController>::new(block);
    for field in [
        NiUVController::m_uiLastUOffsetIdx,
        NiUVController::m_uiLastVOffsetIdx,
        NiUVController::m_uiLastUTilingIdx,
        NiUVController::m_uiLastVTilingIdx,
    ] {
        let word = e.get(this, field);
        e.set(clone, field, word);
    }
    let set = e.get(this, NiUVController::m_usTextureSet);
    e.set(clone, NiUVController::m_usTextureSet, set);
    let data = e.get(this, NiUVController::m_spUVData);
    if data != 0 {
        typed_call!(FAMILY, 0x00a4_5fa0, set_uv_data(e, clone, data));
    }
    block
}

// Typed from 00a46150
/// `NiUVController::GetViewerStrings`: appends base controller strings and the class name.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiUVController>, strings: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d830,
        crate::nimain::time_controller::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(NI_UV_CONTROLLER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        append_viewer_string_slot(e, strings, slot.addr(), text);
    });
}
