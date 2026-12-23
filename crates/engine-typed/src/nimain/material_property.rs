//! `NiMaterialProperty`: constructor, factory, default singleton startup/shutdown,
//! deleting destructor, cloning, binary load/save, equality and viewer strings.

use super::color;
use super::helpers::{
    ni_new, ni_sized_delete, read_u32_stream, release_ref, viewer_class_name, viewer_f32_bits,
    write_u32_stream, INTERLOCKED_INCREMENT,
};
use super::object;
use super::object_net;
use super::particle_meshes_data::assign;
use super::particles_data::append_viewer_string;
use super::property;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiMaterialProperty` RTTI, vtable, size and global default slot.
const NI_MATERIAL_PROPERTY_RTTI: u32 = 0x011f_4a5c;
const NI_MATERIAL_PROPERTY_VTABLE: u32 = 0x0109_d6c4;
const NI_MATERIAL_PROPERTY_SIZE: u32 = 0x4c;
const MATERIAL_PROPERTY_SLOT: u32 = 0x011f_4a64;
const MATERIAL_COUNTER: u32 = 0x011a_a070;
const MATERIAL_FLOAT: u32 = 0x0101_e570;
const MATERIAL_LISTENER: u32 = 0x011f_4748;
const MATERIAL_LISTENER_SLOT: u32 = 0xf4;

/// `NiStream` Bethesda version offset and legacy color threshold.
const STREAM_BETHESDA_VERSION: u32 = 0x4;
const LEGACY_MATERIAL_VERSION: u32 = 0x1a;

/// Viewer-string labels.
const TEXT_SPECULAR: u32 = 0x0109_d794;
const TEXT_EXTERNAL_EMIT: u32 = 0x0109_d784;
const TEXT_EMIT: u32 = 0x0109_d77c;
const TEXT_SHINE: u32 = 0x0109_d770;
const TEXT_ALPHA: u32 = 0x0109_d764;
const TEXT_EMIT_MULTIPLIER: u32 = 0x0109_d758;

// Typed from 00a756c0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_MATERIAL_PROPERTY_RTTI)
}

// Typed from 00a759e0
pub fn create_default(e: &mut Engine) {
    let block = ni_new(e, NI_MATERIAL_PROPERTY_SIZE);
    let object = if block == 0 {
        0
    } else {
        typed_call!(super::FAMILY, 0x00a7_5650, construct(e, Ptr::new(block))).addr()
    };
    assign(e, MATERIAL_PROPERTY_SLOT, object);
}

// Typed from 00a75650
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem.set_u32(base, NI_MATERIAL_PROPERTY_VTABLE);
    for offset in [0x1cu32, 0x20, 0x24, 0x28, 0x2c, 0x30] {
        e.mem.set_u32(base + offset, 0.0f32.to_bits());
    }
    e.mem.set_u32(base + 0x34, 0);
    let value = e.mem.u32(MATERIAL_FLOAT);
    e.mem.set_u32(base + 0x38, x87_quiet_bits(value));
    e.mem.set_u32(base + 0x3c, 1.0f32.to_bits());
    e.mem.set_u32(base + 0x40, 1.0f32.to_bits());
    let count = e
        .call(INTERLOCKED_INCREMENT, &args![MATERIAL_COUNTER])
        .u32();
    e.mem.set_u32(base + 0x18, count);
    e.mem.set_u32(base + 0x44, 1);
    e.mem.set_u32(base + 0x48, 0);
    this
}

// Typed from 00a755f0
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, clone, cloning_process)
    );
    for offset in (0x1cu32..=0x34).step_by(4) {
        let value = e.mem.u32(this.addr() + offset);
        e.mem.set_u32(clone.addr() + offset, value);
    }
    for offset in [0x38u32, 0x3c, 0x40] {
        let value = x87_quiet_bits(e.mem.u32(this.addr() + offset));
        e.mem.set_u32(clone.addr() + offset, value);
    }
}

// Typed from 00a756d0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_MATERIAL_PROPERTY_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a7_5650, construct(e, Ptr::new(block)))
}

// Typed from 00a756f0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_MATERIAL_PROPERTY_VTABLE);
    let listener = e.mem.u32(MATERIAL_LISTENER);
    if listener != 0 {
        e.vcall(listener, MATERIAL_LISTENER_SLOT, &args![this]);
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c240,
        object_net::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_MATERIAL_PROPERTY_SIZE);
    }
    this
}

// Typed from 00a75730
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    if e.mem.u32(this.addr() + 0xc) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, cloning_process)
        );
        return this;
    }
    let block = ni_new(e, NI_MATERIAL_PROPERTY_SIZE);
    let clone = if block != 0 {
        typed_call!(super::FAMILY, 0x00a7_5650, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    typed_call!(
        super::FAMILY,
        0x00a7_55f0,
        copy_members(e, this, clone, cloning_process)
    );
    clone
}

// Typed from 00a75790
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    let old = e.mem.u32(stream.addr() + STREAM_BETHESDA_VERSION) < LEGACY_MATERIAL_VERSION;
    e.with_stack(0x10, |e, slots| {
        let count = slots.addr();
        let dropped = slots.addr() + 4;
        if old {
            for word in 0..3 {
                e.mem.set_u32(dropped + 4 * word, 0.0f32.to_bits());
            }
            typed_call!(
                super::FAMILY,
                0x00a5_9be0,
                color::color_load_binary(e, Ptr::new(dropped), stream)
            );
            typed_call!(
                super::FAMILY,
                0x00a5_9be0,
                color::color_load_binary(e, Ptr::new(dropped), stream)
            );
        }
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, Ptr::new(this.addr() + 0x1c), stream)
        );
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, Ptr::new(this.addr() + 0x28), stream)
        );
        read_u32_stream(e, stream, this.addr() + 0x38, count);
        read_u32_stream(e, stream, this.addr() + 0x3c, count);
        if !old {
            read_u32_stream(e, stream, this.addr() + 0x40, count);
        }
    });
}

// Typed from 00a75a40
pub fn release_default(e: &mut Engine) {
    let held = e.mem.u32(MATERIAL_PROPERTY_SLOT);
    if held == 0 {
        return;
    }
    release_ref(e, held);
    e.mem.set_u32(MATERIAL_PROPERTY_SLOT, 0);
}

// Typed from 00a758c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_9780,
        color::color_save_binary(e, Ptr::new(this.addr() + 0x1c), stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_9780,
        color::color_save_binary(e, Ptr::new(this.addr() + 0x28), stream)
    );
    e.with_stack(4, |e, count| {
        for offset in [0x38u32, 0x3c, 0x40] {
            write_u32_stream(e, stream, this.addr() + offset, count.addr());
        }
    });
}

// Typed from 00a75960
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    for offset in [0x1cu32, 0x28] {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                Ptr::new(a + offset),
                Ptr::new(b + offset)
            )
        ) {
            return false;
        }
    }
    if e.mem.u32(a + 0x34) != e.mem.u32(b + 0x34) {
        return false;
    }
    [0x38u32, 0x3c, 0x40].iter().all(|offset| {
        f32::from_bits(e.mem.u32(b + offset)) == f32::from_bits(e.mem.u32(a + offset))
    })
}

// Typed from 00a75a70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let add = |e: &mut Engine, text: u32| {
            e.mem.set_u32(slot.addr(), text);
            append_viewer_string(e, strings, slot.addr());
        };
        let name = e.mem.u32(NI_MATERIAL_PROPERTY_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        add(e, text);
        let text = typed_call!(
            super::FAMILY,
            0x00a6_96c0,
            color::color_get_viewer_string(e, Ptr::new(base + 0x1c), Ptr::new(TEXT_SPECULAR))
        )
        .addr();
        add(e, text);
        let external = e.mem.u32(base + 0x34);
        let (slot_color, label) = if external != 0 {
            (external, TEXT_EXTERNAL_EMIT)
        } else {
            (base + 0x28, TEXT_EMIT)
        };
        let text = typed_call!(
            super::FAMILY,
            0x00a6_96c0,
            color::color_get_viewer_string(e, Ptr::new(slot_color), Ptr::new(label))
        )
        .addr();
        add(e, text);
        for (offset, label) in [
            (0x38u32, TEXT_SHINE),
            (0x3c, TEXT_ALPHA),
            (0x40, TEXT_EMIT_MULTIPLIER),
        ] {
            let value = x87_quiet_bits(e.mem.u32(base + offset));
            let text = viewer_f32_bits(e, label, value);
            add(e, text);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_55f0, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a7_5650, construct(Ptr) -> Ptr),
        entry!(0x00a7_56c0, get_rtti() -> Ptr),
        entry!(0x00a7_56d0, create_object() -> Ptr),
        entry!(0x00a7_56f0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_5730, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_5790, load_binary(Ptr, Ptr)),
        entry!(0x00a7_58c0, save_binary(Ptr, Ptr)),
        entry!(0x00a7_5960, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_59e0, create_default()),
        entry!(0x00a7_5a40, release_default()),
        entry!(0x00a7_5a70, get_viewer_strings(Ptr, Ptr)),
    ]
}
