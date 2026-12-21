//! Wind and inherited parent velocity for Bethesda particle systems.
use super::{
    data::quiet,
    modifier_base,
    modifiers::{INFO_LAST_UPDATE, INFO_SIZE, POINT_ZERO},
    shared::{copy_words, modifier_scalar_deleting_destructor},
    NiPSysData, FAMILY,
};
use crate::{
    anim_keys, cell_refs, dispatch,
    native::{float_precision, Main24, Real},
    nimain::helpers::{ni_new, viewer_class_name, viewer_f32_bits},
    pathing, scene,
};
use engine_core::x87::{x87_load32, x87_m32, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine, Ptr};

const WIND: u32 = 0x0120_2e68;
const STRENGTH: u32 = 0x18;
const DELTA: u32 = 0x18;
const TIME: u32 = 0x1c;
const DAMPING: u32 = 0x20;
const POINT: u32 = 0x24;
const VELOCITY: u32 = 0x30;

fn copy_setting(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr, field: u32) {
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), dest.cast(), process)
    );
    let value = quiet(e.mem.u32(this.addr() + field));
    e.mem.set_u32(dest.addr() + field, value);
}
fn equal_setting(e: &mut Engine, this: Ptr, other: Ptr, field: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) && e.mem.f32(this.addr() + field) == e.mem.f32(other.addr() + field)
}
fn load_setting(e: &mut Engine, this: Ptr, stream: Ptr, field: u32) {
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        anim_keys::FAMILY,
        0x00a2_6df0,
        anim_keys::key_ops::stream_read_u32(e, stream, Ptr::new(this.addr() + field))
    );
}
fn save_setting(e: &mut Engine, this: Ptr, stream: Ptr, field: u32) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    typed_call!(
        anim_keys::FAMILY,
        0x00a3_da50,
        anim_keys::key_ops::stream_write_u32(e, stream, Ptr::new(this.addr() + field))
    );
}

// Typed from 00c465a0
pub fn wind_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_1c6c);
    e.mem.set_f32(base + STRENGTH, 1.0);
    e.mem.set_u32(base + 0xc, 4000);
    this
}
fn allocate_wind(e: &mut Engine) -> Ptr {
    let block = ni_new(e, 0x1c);
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c4_65a0, wind_construct(e, Ptr::new(block)))
    }
}

// Typed from 00c46740
pub fn wind_create(e: &mut Engine) -> Ptr {
    allocate_wind(e)
}

// Typed from 00c46670
pub fn wind_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let dest = allocate_wind(e);
    typed_call!(FAMILY, 0x00c4_6700, wind_copy(e, this, dest, process));
    dest
}

// Typed from 00c46700
pub fn wind_copy(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    copy_setting(e, this, dest, process, STRENGTH);
}

// Typed from 00c46860
pub fn wind_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    equal_setting(e, this, other, STRENGTH)
}

// Typed from 00c46930
pub fn wind_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, 0x1c)
}

// Typed from 00c467c0
pub fn wind_load(e: &mut Engine, this: Ptr, stream: Ptr) {
    load_setting(e, this, stream, STRENGTH);
}

// Typed from 00c46830
pub fn wind_save(e: &mut Engine, this: Ptr, stream: Ptr) {
    save_setting(e, this, stream, STRENGTH);
}

// Typed from 00c467f0
pub fn wind_link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
}

// Typed from 00c46810
pub fn wind_register(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    u8::from(typed_call!(
        FAMILY,
        0x00c3_1670,
        modifier_base::register_streamables(e, this.cast(), stream)
    ))
}

// Typed from 00c63330
pub fn parent_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_37fc);
    e.mem.set_u32(base + 0xc, 3000);
    copy_words(e, base + POINT, POINT_ZERO, 3);
    copy_words(e, base + VELOCITY, POINT_ZERO, 3);
    e.mem.set_f32(base + DAMPING, 0.0);
    e.mem.set_f32(base + DELTA, 0.0);
    this
}
fn allocate_parent(e: &mut Engine) -> Ptr {
    let block = ni_new(e, 0x3c);
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c6_3330, parent_construct(e, Ptr::new(block)))
    }
}

// Typed from 00c63880
pub fn parent_create(e: &mut Engine) -> Ptr {
    allocate_parent(e)
}

// Typed from 00c637b0
pub fn parent_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let dest = allocate_parent(e);
    typed_call!(FAMILY, 0x00c6_3840, parent_copy(e, this, dest, process));
    dest
}

// Typed from 00c63840
pub fn parent_copy(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    copy_setting(e, this, dest, process, DAMPING);
}

// Typed from 00c639a0
pub fn parent_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    equal_setting(e, this, other, DAMPING)
}

// Typed from 00c63a70
pub fn parent_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, 0x3c)
}

// Typed from 00c63900
pub fn parent_load(e: &mut Engine, this: Ptr, stream: Ptr) {
    load_setting(e, this, stream, DAMPING);
}

// Typed from 00c63970
pub fn parent_save(e: &mut Engine, this: Ptr, stream: Ptr) {
    save_setting(e, this, stream, DAMPING);
}

// Typed from 00c63930
pub fn parent_link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
}

// Typed from 00c63950
pub fn parent_register(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    u8::from(typed_call!(
        FAMILY,
        0x00c3_1670,
        modifier_base::register_streamables(e, this.cast(), stream)
    ))
}

// Typed from 00c63a00
pub fn parent_viewer(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    let name = e.mem.u32(0x0120_43c8);
    let text = viewer_class_name(e, Ptr::new(name));
    add_viewer_text(e, strings, text);
    let damping = quiet(e.mem.u32(this.addr() + DAMPING));
    let text = viewer_f32_bits(e, 0x010c_38a0, damping);
    add_viewer_text(e, strings, text);
}

/// `NiTPrimitiveArray<char *>::Add` (`0096a610`), as the executable calls it.
fn add_viewer_text(e: &mut Engine, strings: Ptr, text: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(e, strings, slot.addr())
        );
    });
}

// Typed from 00c63780
pub fn parent_reset(e: &mut Engine, this: Ptr) {
    copy_words(e, this.addr() + POINT, POINT_ZERO, 3);
}

// Typed from 00c468c0
pub fn set_wind(e: &mut Engine, strength: f32, angle: f32) {
    let scale = e.global::<f64>(0x0101_7a40);
    let speed =
        engine_core::x87::x87_store32(engine_core::x87::x87_mul(f64::from(strength), scale));
    e.with_stack(0x3c, |e, frame| {
        let matrix = Ptr::new(frame.addr() + 12);
        super::shared::write_point(e, frame.addr(), [0, quiet(speed), 0]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(quiet(angle.to_bits()))
            )
        );
        let result = typed_call!(
            scene::FAMILY,
            0x004b_3ae0,
            scene::maths::row_times(e, Ptr::new(frame.addr() + 0x30), frame, matrix)
        );
        for i in 0..3 {
            let word = e.mem.u32(result.addr() + 4 * i);
            e.set_global(WIND + 4 * i, word);
        }
    });
}

// Typed from 00c465e0
pub fn wind_update(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    if float_precision() {
        wind_in::<Main24>(e, this, time, data);
    } else {
        wind_in::<f64>(e, this, time, data);
    }
}
fn wind_in<R: Real>(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    if e.get(data, NiPSysData::m_usActive) == 0 {
        return;
    }
    let mut info = e.get(data, NiPSysData::m_pkParticleInfo);
    for _ in 0..e.get(data, NiPSysData::m_usActive) {
        let last = R::load(e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE)));
        let strength = R::load(e.mem.u32(this.addr() + STRENGTH));
        let scale = ((R::load(time.to_bits()) - last) * strength).store();
        e.with_stack(12, |e, scaled| {
            typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(
                    e,
                    Ptr::new(WIND),
                    scaled.cast(),
                    f32::from_bits(quiet(scale))
                )
            );
            typed_call!(
                pathing::FAMILY,
                0x0063_c8a0,
                pathing::point::add_to(e, Ptr::new(info), scaled.cast())
            );
        });
        info = info.wrapping_add(INFO_SIZE);
    }
}

// Typed from 00c634b0
pub fn parent_initialize(e: &mut Engine, this: Ptr, data: Ptr<NiPSysData>, index: u16) {
    let index = u32::from(index);
    let entry = e
        .get(data, NiPSysData::m_pkParticleInfo)
        .wrapping_add(index * INFO_SIZE);
    let velocity = this.addr() + VELOCITY;
    typed_call!(
        pathing::FAMILY,
        0x0063_c8a0,
        pathing::point::add_to(e, Ptr::new(entry), Ptr::new(velocity))
    );
    let positions = e.get(data, NiPSysData::m_pkVertex);
    let delta = f32::from_bits(quiet(e.mem.u32(this.addr() + DELTA)));
    e.with_stack(12, |e, tmp| {
        let offset = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, Ptr::new(velocity), tmp.cast(), delta)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0045_78c0,
            cell_refs::tes::fn_004578c0(
                e,
                Ptr::new(positions.wrapping_add(index * 12)),
                offset.cast()
            )
        );
    });
}

// Typed from 00c63520
pub fn parent_update(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    if e.get(data, NiPSysData::m_usActive) == 0 {
        return;
    }
    let base = this.addr();
    let target = e.mem.u32(base + 0x10);
    let parent = e.mem.u32(target + 0x18);
    if parent == 0 {
        e.vcall(base, 0x94, &[]);
        return;
    }
    if (0..3).all(|i| e.mem.f32(POINT_ZERO + 4 * i) == e.mem.f32(base + POINT + 4 * i)) {
        copy_words(e, base + VELOCITY, POINT_ZERO, 3);
        e.mem.set_u32(base + TIME, quiet(time.to_bits()));
        copy_words(e, base + POINT, parent + 0x8c, 3);
    }
    let count = e.get(data, NiPSysData::m_usActive);
    e.with_stack(60, |e, point| {
        let velocity = point.addr() + 12;
        let step = point.addr() + 24;
        copy_words(e, point.addr(), parent + 0x8c, 3);
        let delta = f32::from_bits(x87_store32(x87_sub(
            x87_load32(time.to_bits()),
            x87_m32(e.mem.u32(base + TIME)),
        )));
        if f64::from(delta) != e.global::<f64>(0x0101_2060) {
            let diff = typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    point.cast(),
                    Ptr::new(point.addr() + 36),
                    Ptr::new(base + POINT)
                )
            );
            let damping = f32::from_bits(quiet(e.mem.u32(base + DAMPING)));
            let scaled = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(e, Ptr::new(point.addr() + 48), damping, diff)
            );
            typed_call!(
                dispatch::FAMILY,
                0x0053_d280,
                dispatch::math::divided(e, scaled.cast(), Ptr::new(velocity), delta)
            );
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(velocity),
                    Ptr::new(step),
                    Ptr::new(base + VELOCITY)
                )
            );
            if typed_call!(
                cell_refs::FAMILY,
                0x0043_9090,
                cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    Ptr::new(step),
                    Ptr::new(POINT_ZERO)
                )
            ) {
                let mut entry = e.get(data, NiPSysData::m_pkParticleInfo);
                for _ in 0..count {
                    typed_call!(
                        pathing::FAMILY,
                        0x0063_c8a0,
                        pathing::point::add_to(e, Ptr::new(entry), Ptr::new(step))
                    );
                    entry = entry.wrapping_add(INFO_SIZE);
                }
            }
            copy_words(e, base + VELOCITY, velocity, 3);
        }
        e.mem.set_u32(base + DELTA, quiet(delta.to_bits()));
        e.mem.set_u32(base + TIME, quiet(time.to_bits()));
        copy_words(e, base + POINT, point.addr(), 3);
    });
}
