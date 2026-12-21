use super::components::{component_enter, component_leave};
use crate::native::Real as _;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_sound_data_flags(e: &mut Engine, sound: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x24;
    const STEP: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, data| {
        let copy = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_75d0,
            crate::cell_refs::reference_updates::copy_water_matrix(
                e,
                crate::word_as(sound),
                crate::word_as(data)
            )
        );
        e.mem.u32(copy.wrapping_add(STEP))
    })
}

fn component_enumerator_lookup(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr, own: u32) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const INTERFACE_ID: u32 = 0x0109_3f14;
    const E_NOINTERFACE: u32 = 0x8000_4002;
    if out.is_null() {
        return E_POINTER;
    }
    if (e
        .inline_helper()
        .call(0x009f_9980, &args![id, Ptr::<()>::new(own)])
        .u32()
        == 0)
        && (e
            .inline_helper()
            .call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID)])
            .u32()
            == 0)
    {
        e.mem.set_u32(out.addr(), 0);
        return E_NOINTERFACE;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ceb0,
        crate::dispatch::methods::e_pointer_get_e_pointer(
            e,
            crate::word_as(this),
            crate::word_as(out)
        )
    )
}

fn component_write_value(e: &mut Engine, cursor: u32, count: u32, value: u32, size: u32) {
    const FRAME_BYTES: u32 = 4;
    let destination = e.mem.u32(cursor);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(destination),
                slot.addr(),
                crate::word_as(size)
            )
        );
    });
    let advanced = e.mem.u32(count).wrapping_add(size);
    e.mem.set_u32(count, advanced);
    let advanced = e.mem.u32(cursor).wrapping_add(size);
    e.mem.set_u32(cursor, advanced);
}

fn component_allocator(e: &mut Engine) -> u32 {
    const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
    let reference = e.mem.u32(ALLOCATOR_REFERENCE);
    e.mem.u32(reference)
}

fn component_allocate_by_address(
    e: &mut Engine,
    _slot: u32,
    size: u32,
    second: u32,
    code: u32,
) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    let size = if size == 0 { 1u32 } else { size };
    let object = component_allocator(e);
    e.with_stack(FRAME_BYTES, |e, locals| {
        e.mem.set_u32(locals.addr(), size);
        e.mem.set_u32(locals.addr() + FIELD_4, second);
        e.vcall(
            object,
            SLOT,
            &args![
                locals.addr(),
                locals.addr() + FIELD_4,
                code,
                0u32,
                0u32,
                u32::MAX,
                0u32
            ],
        )
        .ptr::<()>()
    })
}

fn release_allocator_block(e: &mut Engine, _slot: u32, block: Ptr, code: u32) {
    const SLOT: u32 = 8;
    if block.is_null() {
        return;
    }
    let object = component_allocator(e);
    e.vcall(object, SLOT, &args![block, code, u32::MAX]);
}

fn component_allocate_by_address_2(
    e: &mut Engine,
    _slot: u32,
    size: u32,
    second: u32,
    code: u32,
) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    let size = if size == 0 { 1u32 } else { size };
    let object = component_allocator(e);
    e.with_stack(FRAME_BYTES, |e, locals| {
        e.mem.set_u32(locals.addr(), size);
        e.mem.set_u32(locals.addr() + FIELD_4, second);
        e.vcall(
            object,
            SLOT,
            &args![
                locals.addr(),
                locals.addr() + FIELD_4,
                code,
                0u32,
                0u32,
                u32::MAX,
                0u32
            ],
        )
        .ptr::<()>()
    })
}

fn component_release_2(e: &mut Engine, _slot: u32, block: Ptr, code: u32) {
    const SLOT: u32 = 0x14;
    if block.is_null() {
        return;
    }
    let object = component_allocator(e);
    e.vcall(object, SLOT, &args![block, code, u32::MAX]);
}

fn component_rebase(pointer: u32, base: u32, new_base: u32) -> u32 {
    const SHIFT: i32 = 2;
    const STRIDE: u32 = 4;
    let words = (i32::from_ne_bytes(pointer.wrapping_sub(base).to_ne_bytes())) >> SHIFT;
    new_base.wrapping_add((u32::from_ne_bytes(words.to_ne_bytes())).wrapping_mul(STRIDE))
}

fn component_allocate(destination: u32, e: &mut Engine, count: u32, item: u32) -> u32 {
    const STREAM_ALLOCATE: u32 = 0x20;
    const STREAM_OPAQUE: u32 = 0x28;
    let function = e.mem.u32(destination + STREAM_ALLOCATE);
    let opaque = e.mem.u32(destination + STREAM_OPAQUE);
    e.call(function, &args![opaque, count, item]).u32()
}

fn component_create_with(e: &mut Engine, vtable: u32) -> u32 {
    const CONTROLLER_SIZE: u32 = 0x38;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(CONTROLLER_SIZE))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_7640,
        crate::dispatch::lifecycle::ni_float_interp_controller_construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, vtable);
    block
}

fn component_append_viewer_string(e: &mut Engine, strings: u32, text: u32) -> u32 {
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let size = u32::from(e.mem.u16(strings + FIELD_A));
    let max = u32::from(e.mem.u16(strings + FIELD_8));
    if size >= max {
        let grow = u32::from(e.mem.u16(strings + FIELD_E));
        e.call(0x0096_ad30, &args![strings, grow + size]);
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
e.mem.set_u32(slot.addr(), text);
engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(strings), crate::word_as(size), crate::word_as(slot)); registers strings, size, slot).u32()
})
}

fn component_controller_viewer_strings(e: &mut Engine, this: u32, strings: u32, rtti: u32) -> u32 {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a5_76c0,
        crate::animation::float_interp_controller::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(rtti);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    component_append_viewer_string(e, strings, text)
}

fn component_memory_allocate(e: &mut Engine, size: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.call(0x00aa_3e40, &args![MEMORY_MANAGER, size]).u32()
}

fn component_new_shader_param(e: &mut Engine, registers: u32) -> u32 {
    const ARGUMENT: u32 = 0x88;
    let block = component_memory_allocate(e, ARGUMENT);
    let param = if block != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(
            e,
            crate::word_as(param),
            0,
            crate::word_as(registers)
        )
    );
    param
}

fn component_set_effect_param(e: &mut Engine, effect: u32, index: u32, value: u32) {
    const FRAME_BYTES: u32 = 4;
    const EFFECT_PARAMS: u32 = 0x18;
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), value);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(effect + EFFECT_PARAMS),
                crate::word_as(index),
                crate::word_as(local.addr())
            )
        );
    });
}

fn component_manager_texture(e: &mut Engine, manager: u32, offset: u32) -> u32 {
    const STEP: u32 = 8;
    let holder = e.mem.u32(manager.wrapping_add(STEP));
    e.mem.u32(holder.wrapping_add(offset))
}

fn component_assign_counted_at(e: &mut Engine, slot: u32, new: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if (old != 0) && (e.call(0x00fd_f1c4, &args![old + FIELD_4]).u32() == 0) {
        e.vcall(old, SLOT, &args![]);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        e.call(0x00fd_f1c0, &args![new + FIELD_4]);
    }
}

fn component_pass_steps(e: &mut Engine, first: u32, count: u32) {
    const VALUE: u32 = 4;
    for index in 0..count {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, crate::word_as(first + VALUE * index))
        );
    }
}

fn component_assign_fixed_string(e: &mut Engine, this: Ptr, offset: u32, source: Ptr) {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    let field = this.addr().wrapping_add(offset);
    let new = e.mem.u32(source.addr());
    if e.mem.u32(field) == new {
        return;
    }
    if new != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(0x00fd_f1c0, &args![new.wrapping_sub(STEP)]);
    }
    let old = e.mem.u32(field);
    if old != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(0x00fd_f1c4, &args![old.wrapping_sub(STEP)]);
    }
    e.mem.set_u32(field, new);
}

fn component_copy16(e: &mut Engine, from: u32, to: u32) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for k in 0..COUNT {
        let w = e.mem.u32(from + VALUE * k);
        e.mem.set_u32(to + VALUE * k, w);
    }
}

// Typed from 00800740
pub fn initialize_offset(e: &mut Engine, this: Ptr, now: u32) {
    const FIELD_29C: u32 = 0x29c;
    const FIELD_2A0: u32 = 0x2a0;
    const FIELD_298: u32 = 0x298;
    const FIELD_2A4: u32 = 0x2a4;
    const FIELD_2A8: u32 = 0x2a8;
    let at = this.addr();
    let elapsed = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(now),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(at + FIELD_29C))))
        .wide(),
    )
    .to_bits();
    let duration = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(at + FIELD_2A0),
    )));
    if duration < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(elapsed))) {
        e.mem.set_u8(at + FIELD_298, 0);
        return;
    }
    let part =
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(elapsed),
        ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(at + FIELD_2A0))))
        .wide();
    let left = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64) - crate::native::Main24::narrow(part)).wide(),
    )
    .to_bits();
    let strength = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(at + FIELD_2A4)),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(left)))
    .wide();
    e.mem
        .set_u32(at + FIELD_2A8, crate::native::to_float(strength).to_bits());
}

// Typed from 00800900
pub fn update_offset(e: &mut Engine, this: Ptr, now: u32) {
    const FIELD_2B8: u32 = 0x2b8;
    const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
    const SETTING: u32 = 0x011d_b730;
    const FIELD_2BC: u32 = 0x2bc;
    const FIELD_2B5: u32 = 0x2b5;
    const SETTING_2: u32 = 0x011d_b7b4;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const FIELD_2B4: u32 = 0x2b4;
    const SETTING_3: u32 = 0x011d_b750;
    const SETTING_4: u32 = 0x011d_b6d8;
    let at = this.addr();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(at + FIELD_2B8),
    ))) == e.mem.f64(MINUS_ONE_DOUBLE)
    {
        e.mem
            .set_u32(at + FIELD_2B8, engine_core::x87::x87_quiet_bits(now));
    }
    let elapsed = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(now),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(at + FIELD_2B8))))
        .wide(),
    )
    .to_bits();
    let scale = super::runtime_objects::component_float_setting(e, SETTING);
    let progress =
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(elapsed),
        ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(scale))))
        .wide();
    e.mem
        .set_u32(at + FIELD_2BC, crate::native::to_float(progress).to_bits());
    if e.mem.u8(at + FIELD_2B5) == 0 {
        return;
    }
    let limit = super::runtime_objects::component_float_setting(e, SETTING_2);
    let limit = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(limit)),
    ))) + crate::native::Main24::narrow(e.mem.f64(ONE_DOUBLE)))
    .wide();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(at + FIELD_2BC),
    ))) > limit
    {
        e.mem.set_u8(at + FIELD_2B4, 0);
        e.mem.set_u8(at + FIELD_2B5, 0);
        let strength = super::runtime_objects::component_float_setting(e, SETTING_3);
        let strength = engine_core::x87::x87_quiet_bits(e.mem.u32(strength));
        let duration = super::runtime_objects::component_float_setting(e, SETTING_4);
        let duration = engine_core::x87::x87_quiet_bits(e.mem.u32(duration));
        e.inline_helper()
            .call(0x0080_0650, &args![this, duration, strength, 1u32]);
    }
}

// Typed from 00800ed0
pub fn update_set_pointer(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1: i32 = 1;
    const FIELD_10: u32 = 0x10;
    let at = this.addr();
    let mut i = 0i32;
    while i < i32::from_ne_bytes(e.mem.u32(at + FIELD_C).to_ne_bytes()) {
        let slot = at.wrapping_add((u32::from_ne_bytes(i.to_ne_bytes())).wrapping_mul(STRIDE));
        e.mem.set_u32(slot + FIELD_14, 0);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot + FIELD_18),
                engine_core::Ptr::new(0)
            )
        );
        i += FIELD_1;
    }
    e.mem.set_u32(at + FIELD_C, 0);
    e.mem.set_u32(at + FIELD_10, u32::MAX);
}

// Typed from 0082d150
pub fn tes_data_handler_test_get_sound(
    e: &mut Engine,
    sound_id: u32,
    file_name: Ptr,
    flags: Ptr,
    sound_out: Ptr,
) -> bool {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const ARGUMENT: u32 = 0x104;
    const MASK: u32 = 0x40;
    const MASK_2: u32 = 0xffff_fffd;
    const MASK_3: u32 = 2;
    const MASK_4: u32 = 0xffff_fffe;
    const MASK_5: u32 = 0x800;
    const MASK_6: u32 = 0x0800_0000;
    let handler = e.mem.u32(DATA_HANDLER);
    let sound = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_15d0,
        crate::forms::components::tes_data_handler_get_sound(
            e,
            crate::word_as(handler),
            crate::word_as(sound_id)
        )
    )
    .addr();
    if ((sound == 0)
        || (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
        ) == 0))
        || (file_name.addr() == 0)
    {
        return false;
    }
    let name = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(file_name),
            crate::word_as(ARGUMENT),
            crate::word_as(name)
        )
    );
    let flags = flags.addr();
    if (component_sound_data_flags(e, sound) & MASK) != 0 {
        let value = e.mem.u32(flags) | 1;
        e.mem.set_u32(flags, value);
        let value = e.mem.u32(flags) & MASK_2;
        e.mem.set_u32(flags, value);
    } else {
        if ((e.mem.u32(flags) & 1) == 0) && ((e.mem.u32(flags) & MASK_3) == 0) {
            let value = e.mem.u32(flags) | MASK_3;
            e.mem.set_u32(flags, value);
            let value = e.mem.u32(flags) & MASK_4;
            e.mem.set_u32(flags, value);
        }
    }
    if (component_sound_data_flags(e, sound) & 1) != 0 {
        let value = e.mem.u32(flags) | MASK;
        e.mem.set_u32(flags, value);
    }
    if (component_sound_data_flags(e, sound) & MASK_5) != 0 {
        let value = e.mem.u32(flags) | MASK_6;
        e.mem.set_u32(flags, value);
    }
    let data_flags = component_sound_data_flags(e, sound);
    let bits = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_39b0,
        crate::forms::run_005e::map_sound_flags(e, crate::word_as(data_flags))
    );
    let value = bits | e.mem.u32(flags);
    e.mem.set_u32(flags, value);
    e.mem.set_u32(sound_out.addr(), sound);
    true
}

// Typed from 0083d8b0
pub fn initialize(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const LIMIT: u8 = 0x7b;
    const LIMIT_2: u8 = 0x7d;
    let this = this.addr();
    e.with_stack(FRAME_BYTES, |e, temp| {
        let temp = temp.addr();
        let mut count = 0u32;
        let mut depth = 0u32;
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(temp))
        );
        let text = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(temp),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
        let mut index = 0u32;
        while index
            < engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_48e0,
                crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
            )
        {
            let text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this)
            );
            if e.mem.u8(text.wrapping_add(index)) == LIMIT {
                depth = depth.wrapping_add(1);
            } else {
                let text = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, this)
                );
                if e.mem.u8(text.wrapping_add(index)) == LIMIT_2 {
                    depth = if depth == 0 { 0 } else { depth - 1 };
                }
            }
            if depth == 0 {
                let text = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, this)
                );
                if e.mem.u8(text.wrapping_add(index)) != LIMIT_2 {
                    let source = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, this)
                    );
                    let target = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0083_da30,
                        crate::dispatch::methods::object_get(
                            e,
                            crate::word_as(Ptr::<()>::new(temp)),
                            crate::word_as(count)
                        )
                    );
                    let byte = e.mem.u8(source.wrapping_add(index));
                    e.mem.set_u8(target, byte);
                    count = count.wrapping_add(1);
                }
            }
            index = index.wrapping_add(1);
        }
        if count
            < engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_48e0,
                crate::magic::methods::effectitem_query_offset(e, crate::word_as(temp))
            )
        {
            let target = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0083_da30,
                crate::dispatch::methods::object_get(
                    e,
                    crate::word_as(Ptr::<()>::new(temp)),
                    crate::word_as(count)
                )
            );
            e.mem.set_u8(target, 0);
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_39c0,
            crate::magic::records::set_string_length(
                e,
                crate::word_as(temp),
                crate::word_as(count)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_47f0,
            crate::magic::methods::effectitem_query_in_order(
                e,
                crate::word_as(result),
                crate::word_as(temp)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(temp))
        );
    });
    result
}

// Typed from 009f9fe0
pub fn c_enum_pins_update_interface_id(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3c2c;
    component_enumerator_lookup(e, this, id, out, INTERFACE_ID)
}

// Typed from 009fa120
pub fn c_enum_media_types_update_interface_id(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3c1c;
    component_enumerator_lookup(e, this, id, out, INTERFACE_ID)
}

// Typed from 009fd270
pub fn initialize_2(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 0xc;
    const STEP_2: u32 = 8;
    const ARGUMENT_4: u32 = 4;
    const ARGUMENT_5: u32 = 8;
    let mut node = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if node != 0 {
        let next = e.mem.u32(node.wrapping_add(STEP));
        let spares = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_2))
            .wrapping_sub(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), spares);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), next);
    } else {
        node = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
        )
        .addr();
        if node == 0 {
            return Ptr::<()>::NULL;
        }
    }
    e.mem.set_u32(node.wrapping_add(STEP_2), object.addr());
    e.mem.set_u32(node.wrapping_add(STEP), 0);
    let tail = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
    e.mem.set_u32(node, tail);
    let tail = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
    if tail == 0 {
        let count = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_5))
            .wrapping_add(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), count);
        e.mem.set_u32(this.addr().wrapping_add(0), node);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), node);
        return Ptr::<()>::new(node);
    }
    e.mem.set_u32(tail.wrapping_add(STEP), node);
    let count = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT_5))
        .wrapping_add(1);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), count);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), node);
    Ptr::<()>::new(node)
}

// Typed from 009fea2a
pub fn initialize_globals(e: &mut Engine) -> u32 {
    const LIBRARY_READY: u32 = 0x011a_621c;
    const LIBRARY_NAME: u32 = 0x0127_3000;
    const LIBRARY_STATUS: u32 = 0x011a_6220;
    const RECORD: u32 = 0xffff_fffe;
    const LIBRARY_PROC_NAME: u32 = 0x0127_300a;
    const LIBRARY_FIRST_ID: u32 = 0x0150_e828;
    const LIBRARY_FIRST_CELL: u32 = 0x011a_6224;
    const RECORD_2: u32 = 0xffff_fffd;
    const LIBRARY_TABLE: u32 = 0x011a_6228;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    if e.mem.u32(LIBRARY_READY) != 0 {
        return 0;
    }
    let module = e.call(0x00fd_f0b0, &args![LIBRARY_NAME]).u32();
    e.mem.set_u32(LIBRARY_STATUS, RECORD);
    if module != 0 {
        let query = e.call(0x00fd_f0ac, &args![module, LIBRARY_PROC_NAME]).u32();
        let mut ok = false;
        if query != 0 {
            let first = e.call(query, &args![LIBRARY_FIRST_ID]).u32();
            if (first != 0)
                && (!({
                    let hr = e.call(first, &args![]).u32();
                    (i32::from_ne_bytes(hr.to_ne_bytes())) < 0
                }))
            {
                ok = true;
            }
        }
        if ok {
            e.mem.set_u32(LIBRARY_STATUS, 0u32);
            e.mem.set_u32(LIBRARY_FIRST_CELL, RECORD_2);
            let mut entry = LIBRARY_TABLE;
            loop {
                let id = e.mem.u32(entry.wrapping_add(STEP));
                if id == 0 {
                    break;
                }
                let function = e.call(query, &args![id]).u32();
                if function != 0 {
                    e.mem.set_u32(entry, function);
                }
                entry = entry.wrapping_add(STEP_2);
            }
        } else {
            e.mem.set_u32(LIBRARY_STATUS, u32::MAX);
        }
    }
    let status = e.mem.u32(LIBRARY_STATUS);
    if status == 0 {
        e.mem.set_u32(LIBRARY_READY, 1u32);
    }
    status
}

// Typed from 009fead0
pub fn query_pointer_cell(e: &mut Engine, word_0: u32, word_1: Ptr) -> u32 {
    const POINTER_CELL: u32 = 0x011a_6238;
    let target = e.mem.u32(POINTER_CELL);
    e.call(target, &args![word_0, word_1]).u32()
}

// Typed from 009fead6
pub fn query_pointer_cell_2(e: &mut Engine, word_0: u32, word_1: Ptr) -> u32 {
    const POINTER_CELL: u32 = 0x011a_6240;
    let target = e.mem.u32(POINTER_CELL);
    e.call(target, &args![word_0, word_1]).u32()
}

// Typed from 009feae2
pub fn query_pointer_cell_3(e: &mut Engine, word_0: Ptr, word_1: Ptr) -> u32 {
    const POINTER_CELL: u32 = 0x011a_6250;
    let target = e.mem.u32(POINTER_CELL);
    e.call(target, &args![word_0, word_1]).u32()
}

// Typed from 009feae8
pub fn query_pointer_cell_4(e: &mut Engine, word_0: Ptr, word_1: Ptr) -> u32 {
    const POINTER_CELL: u32 = 0x011a_6258;
    let target = e.mem.u32(POINTER_CELL);
    e.call(target, &args![word_0, word_1]).u32()
}

// Typed from 009febd8
pub fn query_library_cell(e: &mut Engine, word_0: u32, word_1: Ptr) -> u32 {
    const LIBRARY_CELL: u32 = 0x011a_6398;
    let target = e.mem.u32(LIBRARY_CELL);
    e.call(target, &args![word_0, word_1]).u32()
}

// Typed from 00a25e20
pub fn update_argument(e: &mut Engine, _this: u32, cursor: u32, count: u32, value: u32) {
    const ARGUMENT: u32 = 4;
    component_write_value(e, cursor, count, value, ARGUMENT);
}

// Typed from 00a25e70
pub fn update(e: &mut Engine, _this: u32, cursor: u32, count: u32, value: u32) {
    component_write_value(e, cursor, count, value, 1);
}

// Typed from 00a25ec0
pub fn update_argument_2(e: &mut Engine, _this: u32, cursor: u32, count: u32, value: u32) {
    const ARGUMENT: u32 = 4;
    component_write_value(e, cursor, count, value, ARGUMENT);
}

// Typed from 00a25f10
pub fn update_argument_3(e: &mut Engine, _this: u32, cursor: u32, count: u32, value: u32) {
    const ARGUMENT: u32 = 2;
    component_write_value(e, cursor, count, value, ARGUMENT);
}

// Typed from 00a30370
pub fn ni_stream_update(e: &mut Engine, stream: Ptr, destination: Ptr) {
    const M_PK_ISTR: u32 = 0x24c;
    const M_PFN_READ: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const VALUE: u32 = 2;
    const ARGUMENT: u32 = 2;
    const M_UI_ABSOLUTE_CURRENT_POS: u32 = 4;
    let input = Ptr::<()>::new(e.mem.u32(stream.byte_add(M_PK_ISTR).addr()));
    let function = e.mem.u32(input.byte_add(M_PFN_READ).addr());
    let done = e.with_stack(FRAME_BYTES, |e, count| {
        e.mem.set_u32(count.addr(), VALUE);
        e.call(function, &args![input, destination, ARGUMENT, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(input.byte_add(M_UI_ABSOLUTE_CURRENT_POS).addr());
    e.mem.set_u32(
        input.byte_add(M_UI_ABSOLUTE_CURRENT_POS).addr(),
        position.wrapping_add(done),
    );
}

// Typed from 00a3da20
pub fn ni_stream_update_2(e: &mut Engine, this: Ptr, stream: Ptr) {
    const M_PK_ISTR: u32 = 0x24c;
    const M_PFN_READ: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const VALUE: u32 = 4;
    const ARGUMENT: u32 = 4;
    const M_UI_ABSOLUTE_CURRENT_POS: u32 = 4;
    let input = Ptr::<()>::new(e.mem.u32(stream.byte_add(M_PK_ISTR).addr()));
    let function = e.mem.u32(input.byte_add(M_PFN_READ).addr());
    let done = e.with_stack(FRAME_BYTES, |e, count| {
        e.mem.set_u32(count.addr(), VALUE);
        e.call(function, &args![input, this, ARGUMENT, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(input.byte_add(M_UI_ABSOLUTE_CURRENT_POS).addr());
    e.mem.set_u32(
        input.byte_add(M_UI_ABSOLUTE_CURRENT_POS).addr(),
        position.wrapping_add(done),
    );
}

// Typed from 00a471d0
pub fn ni_stream_load_binary_u8(e: &mut Engine, file: Ptr, buffer: u32, count: u32) {
    const STREAM_OFFSET: u32 = 0x24c;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    let stream = e.mem.u32(file.addr() + STREAM_OFFSET);
    let read = e.mem.u32(stream + FIELD_8);
    let done = e.with_stack(FRAME_BYTES, |e, one| {
        e.mem.set_u32(one.addr(), 1);
        e.call(read, &args![stream, buffer, count, one, 1u32]).u32()
    });
    let position = e.mem.u32(stream + FIELD_4);
    e.mem.set_u32(stream + FIELD_4, position.wrapping_add(done));
}

// Typed from 00a84ca0
pub fn memory_manager_deallocate(e: &mut Engine, this: Ptr) {
    const BONE_DATA: u32 = 0x40;
    const BONES: u32 = 0x44;
    const BONE_DATA_SIZE: u32 = 0x4c;
    const BONE_VERT_DATA: u32 = 0x44;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const FIELD_1: u32 = 1;
    let base = this.addr();
    if e.mem.u32(base + BONE_DATA) == 0 {
        return;
    }
    let mut index = 0u32;
    while index < e.mem.u32(base + BONES) {
        let bone = e
            .mem
            .u32(base + BONE_DATA)
            .wrapping_add(index.wrapping_mul(BONE_DATA_SIZE));
        let block = e.mem.u32(bone + BONE_VERT_DATA);
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
        let bone = e
            .mem
            .u32(base + BONE_DATA)
            .wrapping_add(index.wrapping_mul(BONE_DATA_SIZE));
        e.mem.set_u32(bone + BONE_VERT_DATA, 0);
        index += FIELD_1;
    }
}

// Typed from 00aa10b0
pub fn initialize_allocate_slot(e: &mut Engine, size: u32, second: u32) -> Ptr {
    const ALLOCATE_SLOT: u32 = 4;
    const ARGUMENT: u32 = 7;
    component_allocate_by_address(e, ALLOCATE_SLOT, size, second, ARGUMENT)
}

// Typed from 00aa10f0
pub fn release(e: &mut Engine, block: Ptr) {
    const RELEASE_SLOT: u32 = 8;
    const ARGUMENT: u32 = 9;
    release_allocator_block(e, RELEASE_SLOT, block, ARGUMENT);
}

// Typed from 00aa1110
pub fn release_2(e: &mut Engine, block: Ptr) {
    const RELEASE_SLOT: u32 = 8;
    const ARGUMENT: u32 = 0xa;
    release_allocator_block(e, RELEASE_SLOT, block, ARGUMENT);
}

// Typed from 00aa1130
pub fn initialize_allocate_second_slot(e: &mut Engine, size: u32, second: u32) -> Ptr {
    const ALLOCATE_SECOND_SLOT: u32 = 0x10;
    const ARGUMENT: u32 = 0xd;
    component_allocate_by_address_2(e, ALLOCATE_SECOND_SLOT, size, second, ARGUMENT)
}

// Typed from 00aa1170
pub fn release_3(e: &mut Engine, block: Ptr) {
    const RELEASE_SECOND_SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 0xf;
    component_release_2(e, RELEASE_SECOND_SLOT, block, ARGUMENT);
}

// Typed from 00aa1190
pub fn release_4(e: &mut Engine, block: Ptr) {
    const RELEASE_SECOND_SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 0x10;
    component_release_2(e, RELEASE_SECOND_SLOT, block, ARGUMENT);
}

// Typed from 00aa9a70
pub fn abstract_heap_update_free_list_remove(e: &mut Engine, this: Ptr) {
    const HEAP_BLOCK_TAIL: u32 = 0x3c;
    const BLOCK_SIZE_FLAGS: u32 = 4;
    const BLOCK_FREE: u32 = 0x4000_0000;
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const HEAP_MEM: u32 = 0x30;
    const HEAP_MEM_ALLOCATED: u32 = 0x24;
    const STEP: u32 = 8;
    const HEAP_NUM_BLOCKS: u32 = 0x34;
    const HEAP_BLOCK_HEAD: u32 = 0x38;
    const HEAP_PAGE_SIZE: u32 = 0x10;
    const HEAP_CURRENT_SIZE: u32 = 0x1c;
    const HEAP_INITIAL_SIZE: u32 = 0x18;
    const SLOT: u32 = 0x3c;
    let heap = this.addr();
    let mut block = e.mem.u32(heap + HEAP_BLOCK_TAIL);
    while (block != 0) && ((e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_FREE) != 0) {
        let size = e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK;
        let end = e
            .mem
            .u32(heap + HEAP_MEM)
            .wrapping_add(e.mem.u32(heap + HEAP_MEM_ALLOCATED));
        if block.wrapping_add(size).wrapping_add(STEP) != end {
            break;
        }
        e.call(0x00aa_a660, &args![this, block]);
        let size = e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK;
        let allocated = e
            .mem
            .u32(heap + HEAP_MEM_ALLOCATED)
            .wrapping_sub(size.wrapping_add(STEP));
        e.mem.set_u32(heap + HEAP_MEM_ALLOCATED, allocated);
        let blocks = e.mem.u32(heap + HEAP_NUM_BLOCKS).wrapping_sub(1);
        e.mem.set_u32(heap + HEAP_NUM_BLOCKS, blocks);
        if e.mem.u32(heap + HEAP_BLOCK_HEAD) == e.mem.u32(heap + HEAP_BLOCK_TAIL) {
            e.mem.set_u32(heap + HEAP_BLOCK_TAIL, 0);
            e.mem.set_u32(heap + HEAP_BLOCK_HEAD, 0);
            break;
        }
        let previous = e.mem.u32(block);
        e.mem.set_u32(heap + HEAP_BLOCK_TAIL, previous);
        block = e.mem.u32(heap + HEAP_BLOCK_TAIL);
    }
    if e.mem.u32(heap + HEAP_PAGE_SIZE) == 0 {
        return;
    }
    let current = e.mem.u32(heap + HEAP_CURRENT_SIZE);
    let mut unused = current.wrapping_sub(e.mem.u32(heap + HEAP_MEM_ALLOCATED));
    if current.wrapping_sub(unused) < e.mem.u32(heap + HEAP_INITIAL_SIZE) {
        unused = current.wrapping_sub(e.mem.u32(heap + HEAP_INITIAL_SIZE));
    }
    if unused < e.mem.u32(heap + HEAP_PAGE_SIZE) {
        return;
    }
    let memory = e.mem.u32(heap + HEAP_MEM);
    let given_back = e.vcall(heap, SLOT, &args![memory, current, unused]).u32();
    let current = e.mem.u32(heap + HEAP_CURRENT_SIZE).wrapping_sub(given_back);
    e.mem.set_u32(heap + HEAP_CURRENT_SIZE, current);
}

// Typed from 00b43e70
pub fn update_in_order(
    e: &mut Engine,
    stream: u32,
    window_bits: i32,
    version: u32,
    size: u32,
) -> i32 {
    const VERSION_TEXT: u32 = 0x011a_d4ac;
    const LIMIT: u32 = 0x38;
    const VALUE: i32 = -6;
    const VALUE_2: i32 = -2;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const DEFAULT_ALLOCATE: u32 = 0x00b4_9020;
    const FIELD_28: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const DEFAULT_FREE: u32 = 0x00b4_9050;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x1ba8;
    const VALUE_3: i32 = -4;
    const FIELD_34: u32 = 0x34;
    const FIELD_8: u32 = 8;
    const SHIFT: i32 = 4;
    const FIELD_1: i32 = 1;
    const LIMIT_2: i32 = 0x30;
    const MASK: i32 = 0xf;
    const FIRST: i32 = 8;
    const LIMIT_3: i32 = 0xf;
    const FIELD_2C: u32 = 0x2c;
    if ((version == 0) || e.mem.u8(version) != e.mem.u8(VERSION_TEXT)) || (size != LIMIT) {
        return VALUE;
    }
    if stream == 0 {
        return VALUE_2;
    }
    e.mem.set_u32(stream + FIELD_18, 0);
    if e.mem.u32(stream + FIELD_20) == 0 {
        e.mem.set_u32(stream + FIELD_20, DEFAULT_ALLOCATE);
        e.mem.set_u32(stream + FIELD_28, 0);
    }
    if e.mem.u32(stream + FIELD_24) == 0 {
        e.mem.set_u32(stream + FIELD_24, DEFAULT_FREE);
    }
    let state = if e.mem.u32(stream + FIELD_1C) == 0 {
        let allocate = e.mem.u32(stream + FIELD_20);
        let opaque = e.mem.u32(stream + FIELD_28);
        let made = e.call(allocate, &args![opaque, 1u32, ARGUMENT]).u32();
        if made == 0 {
            return VALUE_3;
        }
        e.mem.set_u32(stream + FIELD_1C, made);
        e.mem.set_u32(stream + FIELD_34, 1);
        made
    } else {
        e.mem.set_u32(stream + FIELD_34, 0);
        e.mem.u32(stream + FIELD_1C)
    };
    let mut bits = window_bits;
    if bits < 0 {
        e.mem.set_u32(state + FIELD_8, 0);
        bits = bits.wrapping_neg();
    } else {
        e.mem.set_u32(
            state + FIELD_8,
            u32::from_ne_bytes(((bits >> SHIFT) + FIELD_1).to_ne_bytes()),
        );
        if bits < LIMIT_2 {
            bits &= MASK;
        }
    }
    if !((FIRST..=LIMIT_3).contains(&bits)) {
        if e.mem.u32(stream + FIELD_34) != 0 {
            let free = e.mem.u32(stream + FIELD_24);
            let opaque = e.mem.u32(stream + FIELD_28);
            e.call(free, &args![opaque, state]);
        }
        e.mem.set_u32(stream + FIELD_1C, 0);
        return VALUE_2;
    }
    e.mem
        .set_u32(state + FIELD_1C, u32::from_ne_bytes(bits.to_ne_bytes()));
    e.mem.set_u32(state + FIELD_2C, 0);
    e.inline_helper().call(0x00b4_3db0, &args![stream]).i32()
}

// Typed from 00b45c00
pub fn update_memcpy(e: &mut Engine, stream: u32, position: u32) -> i32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let state = e.mem.u32(stream + FIELD_1C);
    if e.mem.u32(state + FIELD_2C) == 0 {
        let allocate = e.mem.u32(stream + FIELD_20);
        let opaque = e.mem.u32(stream + FIELD_28);
        let size = 1u32.wrapping_shl(e.mem.u32(state + FIELD_1C));
        let window = e.call(allocate, &args![opaque, size, 1u32]).u32();
        e.mem.set_u32(state + FIELD_2C, window);
        if e.mem.u32(state + FIELD_2C) == 0 {
            return 1;
        }
    }
    if e.mem.u32(state + FIELD_20) == 0 {
        let size = 1u32.wrapping_shl(e.mem.u32(state + FIELD_1C));
        e.mem.set_u32(state + FIELD_20, size);
        e.mem.set_u32(state + FIELD_28, 0);
        e.mem.set_u32(state + FIELD_24, 0);
    }
    let copy = position.wrapping_sub(e.mem.u32(stream + FIELD_10));
    let size = e.mem.u32(state + FIELD_20);
    let window = e.mem.u32(state + FIELD_2C);
    let end = e.mem.u32(stream + FIELD_C);
    if copy >= size {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(window),
                crate::word_as(end.wrapping_sub(size)),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(state + FIELD_28, 0);
        let size = e.mem.u32(state + FIELD_20);
        e.mem.set_u32(state + FIELD_24, size);
        return 0;
    }
    let write = e.mem.u32(state + FIELD_28);
    let mut part = size.wrapping_sub(write);
    if part > copy {
        part = copy;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(window.wrapping_add(write)),
            crate::word_as(end.wrapping_sub(copy)),
            crate::word_as(part)
        )
    );
    let rest = copy.wrapping_sub(part);
    if rest != 0 {
        let window = e.mem.u32(state + FIELD_2C);
        let end = e.mem.u32(stream + FIELD_C);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(window),
                crate::word_as(end.wrapping_sub(rest)),
                crate::word_as(rest)
            )
        );
        e.mem.set_u32(state + FIELD_28, rest);
        let size = e.mem.u32(state + FIELD_20);
        e.mem.set_u32(state + FIELD_24, size);
    } else {
        let write = e.mem.u32(state + FIELD_28).wrapping_add(part);
        e.mem.set_u32(state + FIELD_28, write);
        if e.mem.u32(state + FIELD_28) == e.mem.u32(state + FIELD_20) {
            e.mem.set_u32(state + FIELD_28, 0);
        }
        if e.mem.u32(state + FIELD_24) < e.mem.u32(state + FIELD_20) {
            let fill = e.mem.u32(state + FIELD_24).wrapping_add(part);
            e.mem.set_u32(state + FIELD_24, fill);
        }
    }
    0
}

// Typed from 00b45db0
pub fn update_in_order_2(e: &mut Engine, stream: u32) -> i32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const VALUE: i32 = -2;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    if ((stream == 0) || (e.mem.u32(stream + FIELD_1C) == 0)) || (e.mem.u32(stream + FIELD_24) == 0)
    {
        return VALUE;
    }
    let state = e.mem.u32(stream + FIELD_1C);
    let window = e.mem.u32(state + FIELD_2C);
    if window != 0 {
        let free = e.mem.u32(stream + FIELD_24);
        let opaque = e.mem.u32(stream + FIELD_28);
        e.call(free, &args![opaque, window]);
    }
    if e.mem.u32(stream + FIELD_34) != 0 {
        let free = e.mem.u32(stream + FIELD_24);
        let opaque = e.mem.u32(stream + FIELD_28);
        let state = e.mem.u32(stream + FIELD_1C);
        e.call(free, &args![opaque, state]);
    }
    e.mem.set_u32(stream + FIELD_1C, 0);
    0
}

// Typed from 00b460e0
pub fn get_limit(e: &mut Engine, found: u32, buffer: u32, length: u32) -> u32 {
    const LIMIT: u32 = 4;
    const LIMIT_2: u32 = 2;
    const VALUE: u32 = 0xff;
    const VALUE_2: u32 = 4;
    let mut count = e.mem.u32(found);
    let mut index = 0u32;
    while (index < length) && (count < LIMIT) {
        let byte = u32::from(e.mem.u8(buffer.wrapping_add(index)));
        let wanted = if count < LIMIT_2 { 0u32 } else { VALUE };
        if byte == wanted {
            count = count.wrapping_add(1);
        } else {
            if byte != 0 {
                count = 0;
            } else {
                count = VALUE_2.wrapping_sub(count);
            }
        }
        index = index.wrapping_add(1);
    }
    e.mem.set_u32(found, count);
    index
}

// Typed from 00b461c0
pub fn update_memcpy_2(e: &mut Engine, destination: u32, source: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const STREAM_ALLOCATE: u32 = 0x20;
    const STREAM_FREE: u32 = 0x24;
    const VALUE: i32 = -2;
    const STREAM_OPAQUE: u32 = 0x28;
    const INFLATE_STATE_SIZE: u32 = 0x1ba8;
    const VALUE_2: i32 = -4;
    const STATE_WINDOW: u32 = 0x2c;
    const STATE_WINDOW_BITS: u32 = 0x1c;
    const COUNT: u32 = 0xe;
    const VALUE_3: u32 = 4;
    const STATE_LENGTH_CODES: u32 = 0x44;
    const STATE_DISTANCE_CODES: u32 = 0x48;
    const STATE_NEXT_CODE: u32 = 0x64;
    const STATE_CODES: u32 = 0x528;
    if ((((destination == 0) || (source == 0)) || (e.mem.u32(source + STREAM_STATE) == 0))
        || (e.mem.u32(source + STREAM_ALLOCATE) == 0))
        || (e.mem.u32(source + STREAM_FREE) == 0)
    {
        return VALUE;
    }
    let state = e.mem.u32(source + STREAM_STATE);
    let allocate = e.mem.u32(source + STREAM_ALLOCATE);
    let opaque = e.mem.u32(source + STREAM_OPAQUE);
    let copy = e
        .call(allocate, &args![opaque, 1u32, INFLATE_STATE_SIZE])
        .u32();
    if copy == 0 {
        return VALUE_2;
    }
    let mut window = 0u32;
    if e.mem.u32(state + STATE_WINDOW) != 0 {
        let size = 1u32.wrapping_shl(e.mem.u32(state + STATE_WINDOW_BITS));
        let allocate = e.mem.u32(source + STREAM_ALLOCATE);
        let opaque = e.mem.u32(source + STREAM_OPAQUE);
        window = e.call(allocate, &args![opaque, size, 1u32]).u32();
        if window == 0 {
            let free = e.mem.u32(source + STREAM_FREE);
            let opaque = e.mem.u32(source + STREAM_OPAQUE);
            e.call(free, &args![opaque, copy]);
            return VALUE_2;
        }
    }
    for word in 0..COUNT {
        let value = e.mem.u32(source + VALUE_3 * word);
        e.mem.set_u32(destination + VALUE_3 * word, value);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(copy),
            crate::word_as(state),
            crate::word_as(INFLATE_STATE_SIZE)
        )
    );
    for offset in [STATE_LENGTH_CODES, STATE_DISTANCE_CODES, STATE_NEXT_CODE] {
        let pointer = e.mem.u32(state + offset);
        let rebased = component_rebase(pointer, state + STATE_CODES, copy + STATE_CODES);
        e.mem.set_u32(copy + offset, rebased);
    }
    if window != 0 {
        let size = 1u32.wrapping_shl(e.mem.u32(state + STATE_WINDOW_BITS));
        let from = e.mem.u32(state + STATE_WINDOW);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(window),
                crate::word_as(from),
                crate::word_as(size)
            )
        );
    }
    e.mem.set_u32(copy + STATE_WINDOW, window);
    e.mem.set_u32(destination + STREAM_STATE, copy);
    0
}

// Typed from 00b47370
pub fn update_in_order_3(e: &mut Engine, stream: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const VALUE: i32 = -2;
    const DS_STATUS: u32 = 4;
    const STATUS_INIT: u32 = 0x2a;
    const STATUS_BUSY: u32 = 0x71;
    const STATUS_FINISH: u32 = 0x29a;
    const DS_PENDING_BUFFER: u32 = 8;
    const DS_HEAD: u32 = 0x3c;
    const DS_PREVIOUS: u32 = 0x38;
    const DS_WINDOW: u32 = 0x30;
    const STREAM_FREE: u32 = 0x24;
    const STREAM_OPAQUE: u32 = 0x28;
    const VALUE_2: i32 = -3;
    if (stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0) {
        return VALUE;
    }
    let status = e.mem.u32(e.mem.u32(stream + STREAM_STATE) + DS_STATUS);
    if ((status != STATUS_INIT) && (status != STATUS_BUSY)) && (status != STATUS_FINISH) {
        return VALUE;
    }
    for offset in [DS_PENDING_BUFFER, DS_HEAD, DS_PREVIOUS, DS_WINDOW] {
        let state = e.mem.u32(stream + STREAM_STATE);
        let block = e.mem.u32(state + offset);
        if block != 0 {
            let free = e.mem.u32(stream + STREAM_FREE);
            let opaque = e.mem.u32(stream + STREAM_OPAQUE);
            e.call(free, &args![opaque, block]);
        }
    }
    let state = e.mem.u32(stream + STREAM_STATE);
    let free = e.mem.u32(stream + STREAM_FREE);
    let opaque = e.mem.u32(stream + STREAM_OPAQUE);
    e.call(free, &args![opaque, state]);
    e.mem.set_u32(stream + STREAM_STATE, 0);
    if status == STATUS_BUSY {
        VALUE_2
    } else {
        0
    }
}

// Typed from 00b47490
pub fn update_memcpy_3(e: &mut Engine, destination: u32, source: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const VALUE: i32 = -2;
    const COUNT: u32 = 0xe;
    const VALUE_2: u32 = 4;
    const DEFLATE_STATE_SIZE: u32 = 0x16b8;
    const VALUE_3: i32 = -4;
    const DS_STREAM: u32 = 0;
    const DS_WINDOW_SIZE: u32 = 0x24;
    const ARGUMENT: u32 = 2;
    const DS_WINDOW: u32 = 0x30;
    const DS_PREVIOUS: u32 = 0x38;
    const DS_HASH_SIZE: u32 = 0x44;
    const DS_HEAD: u32 = 0x3c;
    const DS_LITERAL_BUFFER_SIZE: u32 = 0x1694;
    const ARGUMENT_2: u32 = 4;
    const DS_PENDING_BUFFER: u32 = 8;
    const DS_PENDING_BUFFER_SIZE: u32 = 0xc;
    const DS_PENDING_OUT: u32 = 0x10;
    const DS_DISTANCE_BUFFER: u32 = 0x169c;
    const STRIDE: u32 = 2;
    const DS_LITERAL_BUFFER: u32 = 0x1690;
    const STRIDE_2: u32 = 3;
    const DS_LITERAL_DESCRIPTOR: u32 = 0xb10;
    const DS_LITERAL_FREQUENCIES: u32 = 0x8c;
    const DS_DISTANCE_DESCRIPTOR: u32 = 0xb1c;
    const DS_DISTANCE_FREQUENCIES: u32 = 0x980;
    const DS_BIT_LENGTH_DESCRIPTOR: u32 = 0xb28;
    const DS_BIT_LENGTH_FREQUENCIES: u32 = 0xa74;
    if ((source == 0) || (destination == 0)) || (e.mem.u32(source + STREAM_STATE) == 0) {
        return VALUE;
    }
    let old = e.mem.u32(source + STREAM_STATE);
    for word in 0..COUNT {
        let value = e.mem.u32(source + VALUE_2 * word);
        e.mem.set_u32(destination + VALUE_2 * word, value);
    }
    let state = component_allocate(destination, e, 1, DEFLATE_STATE_SIZE);
    if state == 0 {
        return VALUE_3;
    }
    e.mem.set_u32(destination + STREAM_STATE, state);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(state),
            crate::word_as(old),
            crate::word_as(DEFLATE_STATE_SIZE)
        )
    );
    e.mem.set_u32(state + DS_STREAM, destination);
    let count = e.mem.u32(state + DS_WINDOW_SIZE);
    let window = component_allocate(destination, e, count, ARGUMENT);
    e.mem.set_u32(state + DS_WINDOW, window);
    let count = e.mem.u32(state + DS_WINDOW_SIZE);
    let previous = component_allocate(destination, e, count, ARGUMENT);
    e.mem.set_u32(state + DS_PREVIOUS, previous);
    let count = e.mem.u32(state + DS_HASH_SIZE);
    let head = component_allocate(destination, e, count, ARGUMENT);
    e.mem.set_u32(state + DS_HEAD, head);
    let count = e.mem.u32(state + DS_LITERAL_BUFFER_SIZE);
    let overlay = component_allocate(destination, e, count, ARGUMENT_2);
    e.mem.set_u32(state + DS_PENDING_BUFFER, overlay);
    if (((e.mem.u32(state + DS_WINDOW) == 0) || (e.mem.u32(state + DS_PREVIOUS) == 0))
        || (e.mem.u32(state + DS_HEAD) == 0))
        || (e.mem.u32(state + DS_PENDING_BUFFER) == 0)
    {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00b4_7370, crate::dispatch::object_callbacks::update_in_order_3(e, crate::word_as(destination)); inline);
        return VALUE_3;
    }
    for (offset, size) in [
        (DS_WINDOW, DS_WINDOW_SIZE),
        (DS_PREVIOUS, DS_WINDOW_SIZE),
        (DS_HEAD, DS_HASH_SIZE),
    ] {
        let length = e.mem.u32(state + size).wrapping_shl(1);
        let from = e.mem.u32(old + offset);
        let to = e.mem.u32(state + offset);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(length)
            )
        );
    }
    let length = e.mem.u32(state + DS_PENDING_BUFFER_SIZE);
    let from = e.mem.u32(old + DS_PENDING_BUFFER);
    let to = e.mem.u32(state + DS_PENDING_BUFFER);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(to),
            crate::word_as(from),
            crate::word_as(length)
        )
    );
    let out = e
        .mem
        .u32(old + DS_PENDING_OUT)
        .wrapping_sub(e.mem.u32(old + DS_PENDING_BUFFER))
        .wrapping_add(e.mem.u32(state + DS_PENDING_BUFFER));
    e.mem.set_u32(state + DS_PENDING_OUT, out);
    let literals = e.mem.u32(state + DS_LITERAL_BUFFER_SIZE);
    e.mem.set_u32(
        state + DS_DISTANCE_BUFFER,
        overlay.wrapping_add((literals >> 1).wrapping_mul(STRIDE)),
    );
    let literals = e.mem.u32(state + DS_LITERAL_BUFFER_SIZE);
    let pending = e.mem.u32(state + DS_PENDING_BUFFER);
    e.mem.set_u32(
        state + DS_LITERAL_BUFFER,
        literals.wrapping_mul(STRIDE_2).wrapping_add(pending),
    );
    e.mem.set_u32(
        state + DS_LITERAL_DESCRIPTOR,
        state + DS_LITERAL_FREQUENCIES,
    );
    e.mem.set_u32(
        state + DS_DISTANCE_DESCRIPTOR,
        state + DS_DISTANCE_FREQUENCIES,
    );
    e.mem.set_u32(
        state + DS_BIT_LENGTH_DESCRIPTOR,
        state + DS_BIT_LENGTH_FREQUENCIES,
    );
    0
}

// Typed from 00b4dca0
pub fn update_2(e: &mut Engine, state: u32, buffer: u32, length: u32, header: u32) {
    const TS_LAST_END_LENGTH: u32 = 0x16ac;
    const VALUE: u32 = 8;
    const MASK: u32 = 0xff;
    const SHIFT: u32 = 8;
    e.inline_helper().call(0x00b4_dbe0, &args![state]);
    e.mem.set_u32(state + TS_LAST_END_LENGTH, VALUE);
    if header != 0 {
        super::runtime_objects::component_tree_put_byte(e, state, length & MASK);
        super::runtime_objects::component_tree_put_byte(e, state, (length >> SHIFT) & MASK);
        super::runtime_objects::component_tree_put_byte(e, state, (!length) & MASK);
        super::runtime_objects::component_tree_put_byte(e, state, (!(length >> SHIFT)) & MASK);
    }
    let mut at = buffer;
    let mut left = length;
    while left != 0 {
        let byte = u32::from(e.mem.u8(at));
        super::runtime_objects::component_tree_put_byte(e, state, byte);
        at = at.wrapping_add(1);
        left -= 1;
    }
}

// Typed from 00b601a0
pub fn remove_all_initialize_bucket_count(e: &mut Engine, this: Ptr) {
    const BUCKET_COUNT: u32 = 4;
    const BUCKETS: u32 = 8;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const SLOT_2: u32 = 0x18;
    const COUNT: u32 = 0xc;
    let map = this.addr();
    let mut bucket = 0u32;
    if e.mem.u32(map + BUCKET_COUNT) != 0 {
        loop {
            let table = e.mem.u32(map + BUCKETS);
            if e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE))) != 0 {
                loop {
                    let table = e.mem.u32(map + BUCKETS);
                    let slot = table.wrapping_add(bucket.wrapping_mul(STRIDE));
                    let node = e.mem.u32(slot);
                    let next = e.mem.u32(node);
                    e.mem.set_u32(slot, next);
                    e.vcall(map, SLOT, &args![node]);
                    e.vcall(map, SLOT_2, &args![node]);
                    let table = e.mem.u32(map + BUCKETS);
                    if e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE))) == 0 {
                        break;
                    }
                }
            }
            bucket = bucket.wrapping_add(1);
            if bucket >= e.mem.u32(map + BUCKET_COUNT) {
                break;
            }
        }
    }
    e.mem.set_u32(map + COUNT, 0);
}

// Typed from 00bc3190
pub fn bs_material_emittance_mult_controller_create_object(e: &mut Engine) -> u32 {
    const EMITTANCE_MULT_VTABLE: u32 = 0x010b_a858;
    component_create_with(e, EMITTANCE_MULT_VTABLE)
}

// Typed from 00bc31f0
pub fn bs_material_emittance_mult_controller_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const EMITTANCE_MULT_RTTI: u32 = 0x0120_1f90;
    component_controller_viewer_strings(e, this.addr(), strings, EMITTANCE_MULT_RTTI)
}

// Typed from 00bc33f0
pub fn bs_refraction_fire_period_controller_create_object(e: &mut Engine) -> u32 {
    const FIRE_PERIOD_VTABLE: u32 = 0x010b_a948;
    component_create_with(e, FIRE_PERIOD_VTABLE)
}

// Typed from 00bc3450
pub fn bs_refraction_fire_period_controller_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const FIRE_PERIOD_RTTI: u32 = 0x0120_1f9c;
    component_controller_viewer_strings(e, this.addr(), strings, FIRE_PERIOD_RTTI)
}

// Typed from 00bc36a0
pub fn bs_refraction_strength_controller_create_object(e: &mut Engine) -> u32 {
    const REFRACTION_STRENGTH_VTABLE: u32 = 0x010b_aa38;
    component_create_with(e, REFRACTION_STRENGTH_VTABLE)
}

// Typed from 00bc3700
pub fn bs_refraction_strength_controller_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const REFRACTION_STRENGTH_RTTI: u32 = 0x0120_1fa8;
    component_controller_viewer_strings(e, this.addr(), strings, REFRACTION_STRENGTH_RTTI)
}

// Typed from 00bc3960
pub fn volumetric_fog_shader_property_update_shader_property_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const FOG_RTTI: u32 = 0x0120_1fb0;
    const FIELD_60: u32 = 0x60;
    const FOG_COLOR_LABEL: u32 = 0x010b_abec;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(e, crate::word_as(this), strings)
    );
    let name = e.mem.u32(FOG_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    component_append_viewer_string(e, strings, text);
    let text = e
        .call(0x00a6_9720, &args![this.addr() + FIELD_60, FOG_COLOR_LABEL])
        .u32();
    component_append_viewer_string(e, strings, text)
}

// Typed from 00c05180
pub fn update_effect_step(e: &mut Engine, this: Ptr, manager: Ptr, _unused_2: u32) {
    const EFFECT_TEXTURES: u32 = 0x28;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0xc8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(this), 1)
    );
    {
        let arg0 = base + EFFECT_TEXTURES;
        let arg1 = ARGUMENT;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_0180, crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let param = component_new_shader_param(e, ARGUMENT_2);
    component_set_effect_param(e, base, 0, param);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(this), 0u32, 1u32, 0u32)
    );
    let texture = component_manager_texture(e, manager.addr(), ARGUMENT_3);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(this),
            0u32,
            crate::word_as(texture),
            crate::word_as(param),
            0u32
        )
    );
}

// Typed from 00c06ee0
pub fn update_offset_2(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_34: u32 = 0x34;
    component_assign_counted_at(e, this.addr() + FIELD_34, object);
}

// Typed from 00c06f30
pub fn update_offset_3(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_48: u32 = 0x48;
    component_assign_counted_at(e, this.addr() + FIELD_48, object);
}

// Typed from 00c12480
pub fn test_record(e: &mut Engine, this: Ptr) -> bool {
    const RECORD: u32 = 0x0120_22c0;
    const ARGUMENT: u32 = 0x1a;
    const SLOT: u32 = 0x158;
    component_pass_steps(e, RECORD, ARGUMENT);
    e.vcall(this.addr(), SLOT, &args![]);
    true
}

// Typed from 00c16350
pub fn test_record_2(e: &mut Engine, this: Ptr) -> bool {
    const RECORD: u32 = 0x0120_2350;
    const ARGUMENT: u32 = 0x1e;
    const SLOT: u32 = 0x15c;
    const GLOBAL: u32 = 0x011f_91c0;
    const LIMIT: i32 = 2;
    const SLOT_2: u32 = 0x160;
    component_pass_steps(e, RECORD, ARGUMENT);
    e.vcall(this.addr(), SLOT, &args![]);
    if e.mem.i32(GLOBAL) >= LIMIT {
        e.vcall(this.addr(), SLOT_2, &args![]);
    }
    true
}

// Typed from 00c1a5a0
pub fn tall_grass_tri_strips_update_strips_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const LOCAL_BOUND: u32 = 0xc8;
    const LOCAL_BOUND_LABEL: u32 = 0x010b_cda8;
    const INSTANCE_COUNT: u32 = 0xc4;
    const INSTANCE_COUNT_LABEL: u32 = 0x010b_cd98;
    {
        let grass_viewer_strings_this = this.addr();
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1e70, crate::nimain::tri_strips::get_viewer_strings(e, crate::word_as(grass_viewer_strings_this), crate::word_as(strings)); registers grass_viewer_strings_this, strings);
        let text = e
            .call(
                0x00a7_fb20,
                &args![grass_viewer_strings_this + LOCAL_BOUND, LOCAL_BOUND_LABEL],
            )
            .u32();
        component_append_viewer_string(e, strings, text);
        let count = u32::from(e.mem.u16(grass_viewer_strings_this + INSTANCE_COUNT));
        let text = e
            .call(0x00a7_d490, &args![INSTANCE_COUNT_LABEL, count])
            .u32();
        component_append_viewer_string(e, strings, text)
    }
}

// Typed from 00c1a740
pub fn tall_grass_tri_shape_update_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) -> u32 {
    const LOCAL_BOUND: u32 = 0xc8;
    const LOCAL_BOUND_LABEL: u32 = 0x010b_cda8;
    const INSTANCE_COUNT: u32 = 0xc4;
    const INSTANCE_COUNT_LABEL: u32 = 0x010b_cd98;
    {
        let grass_viewer_strings_this = this.addr();
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4690, crate::nimain::tri_shape::get_viewer_strings(e, crate::word_as(grass_viewer_strings_this), crate::word_as(strings)); registers grass_viewer_strings_this, strings);
        let text = e
            .call(
                0x00a7_fb20,
                &args![grass_viewer_strings_this + LOCAL_BOUND, LOCAL_BOUND_LABEL],
            )
            .u32();
        component_append_viewer_string(e, strings, text);
        let count = u32::from(e.mem.u16(grass_viewer_strings_this + INSTANCE_COUNT));
        let text = e
            .call(0x00a7_d490, &args![INSTANCE_COUNT_LABEL, count])
            .u32();
        component_append_viewer_string(e, strings, text)
    }
}

// Typed from 00c65210
pub fn bs_attach_points_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    const STEP: u32 = 4;
    const FIELD_1: u32 = 1;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2c0,
        crate::nimain::extra_data::save_binary(e, this, stream)
    );
    e.with_stack(FRAME_BYTES, |e, count| {
        let count = count.addr();
        let total = u32::from(e.mem.u16(this.addr() + FIELD_18));
        e.mem.set_u32(count, total);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_adf0,
            crate::cell_refs::lifecycle::ni_stream_save_binary_u32(
                e,
                crate::word_as(stream),
                crate::word_as(count)
            )
        );
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            let pair = super::runtime_objects::component_array_element(
                e,
                this.addr() + ATTACH_POINTS_ARRAY,
                index,
            );
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a6_41f0,
                crate::nimain::stream::save_fixed_string(e, stream.cast(), Ptr::new(pair))
            );
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a6_41f0,
                crate::nimain::stream::save_fixed_string(
                    e,
                    stream.cast(),
                    Ptr::new(pair.wrapping_add(STEP))
                )
            );
            index += FIELD_1;
        }
    });
}

// Typed from 00cabf50
pub fn bhk_character_proxy_destroy(e: &mut Engine, this: Ptr) {
    const VTABLE_BHK_CHARACTER_PROXY: u32 = 0x010c_45cc;
    const CALL_SLOT: u32 = 0x010c_4660;
    const INSTANCE_COUNT: u32 = 0x0126_8340;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_BHK_CHARACTER_PROXY);
    let target = e.mem.u32(CALL_SLOT);
    e.call(target, &args![base]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(base))
    );
    let count = e.mem.u32(INSTANCE_COUNT);
    e.mem.set_u32(INSTANCE_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_3490,
        crate::havok::character_point_collector::bhk_character_point_collector_dtor(
            e,
            crate::word_as(base + FIELD_10)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_77b0,
        crate::havok::world_shapes::bhk_serializable_destructor(e, crate::word_as(base))
    );
}

// Typed from 00cc1520
pub fn bhk_pose_array_dtor(e: &mut Engine, this: Ptr) {
    const POSE_ARRAY_VTABLE: u32 = 0x010c_93fc;
    const TLS_CONTEXT: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const POSE_ARRAY_BONE_NAMES: u32 = 0xc;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIXED_STRING_DTOR: u32 = 0x0043_81b0;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const POSE_ARRAY_POSES: u32 = 0x14;
    const POSE_ARRAY_NUM_POSES: u32 = 0x10;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let this = this.addr();
    e.mem.set_u32(this, POSE_ARRAY_VTABLE);
    let context = e.tls() + TLS_CONTEXT;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, VALUE);
    let names = e.mem.u32(this + POSE_ARRAY_BONE_NAMES);
    if names != 0 {
        let count = e.mem.u32(names.wrapping_sub(STEP));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(names),
                crate::word_as(ARGUMENT),
                crate::word_as(count),
                crate::word_as(FIXED_STRING_DTOR)
            )
        );
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, names.wrapping_sub(STEP)],
        );
    }
    if e.mem.u32(this + POSE_ARRAY_POSES) != 0 {
        let mut index = 0u32;
        while index < e.mem.u32(this + POSE_ARRAY_NUM_POSES) {
            let poses = e.mem.u32(this + POSE_ARRAY_POSES);
            let pose = e.mem.u32(poses.wrapping_add(index.wrapping_mul(STRIDE)));
            if pose != 0 {
                e.call(0x00aa_4060, &args![MEMORY_MANAGER, pose]);
            }
            index += FIELD_1;
        }
        let poses = e.mem.u32(this + POSE_ARRAY_POSES);
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, poses]);
    }
    e.mem.set_u32(context, saved);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00cf4bc0
pub fn save_binary_update_constraint_manager_get_info(e: &mut Engine, stream: Ptr, data: Ptr) {
    const TLS_CONTEXT: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x20;
    const FIELD_250: u32 = 0x250;
    const FIELD_C: u32 = 0xc;
    const VALUE_2: u32 = 4;
    const ARGUMENT: u32 = 4;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 0;
    let context = e.tls() + TLS_CONTEXT;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, VALUE);
    e.with_stack(FRAME_BYTES, |e, locals| {
        let kind_slot = locals.addr();
        let sizes = kind_slot + FIELD_4;
        let kind = e.vcall(data.addr(), SLOT, &args![]).u32();
        e.mem.set_u32(kind_slot, kind);
        let info = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_4840,
            crate::havok::constraint_manager::bhk_constraint_manager_get_info(
                e,
                crate::word_as(kind)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_9ac0,
            crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(
                e,
                crate::word_as(info),
                crate::word_as(data)
            )
        );
        let binary = e.mem.u32(stream.addr() + FIELD_250);
        let write = e.mem.u32(binary + FIELD_C);
        e.mem.set_u32(sizes, VALUE_2);
        let written = e
            .call(write, &args![binary, kind_slot, ARGUMENT, sizes, 1u32])
            .u32();
        let total = e.mem.u32(binary + FIELD_4);
        e.mem.set_u32(binary + FIELD_4, total.wrapping_add(written));
        e.vcall(info, SLOT_2, &args![stream]);
        e.vcall(info, SLOT_3, &args![1u32]);
    });
    e.mem.set_u32(context, saved);
}

// Typed from 00ec3120
pub fn ios_base_callfns(e: &mut Engine, this: Ptr, event: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let mut node = e.mem.u32(this.addr() + FIELD_20);
    while node != 0 {
        let index = e.mem.u32(node + FIELD_4);
        let function = e.mem.u32(node + FIELD_8);
        e.call(function, &args![event, this, index]);
        node = e.mem.u32(node);
    }
}

// Typed from 00ec3a75
pub fn construct(e: &mut Engine, this: Ptr, first: u32, second: u32, most_derived: u32) -> Ptr {
    const VBTABLE: u32 = 0x010a_3190;
    const FIELD_4: u32 = 4;
    const VBTABLE_2: u32 = 0x010a_2fa4;
    const VFTABLE: u32 = 0x010a_318c;
    let base = this.addr();
    if most_derived != 0 {
        e.mem.set_u32(base, VBTABLE);
        e.mem.set_u32(base + FIELD_4, VBTABLE_2);
    }
    let offset = e.mem.u32(e.mem.u32(base) + FIELD_4);
    e.mem.set_u32(base.wrapping_add(offset), VFTABLE);
    let offset = e.mem.u32(e.mem.u32(base) + FIELD_4);
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x00ad_0470,
        crate::facegen::iostream::basic_ios_init(
            e,
            crate::word_as(base.wrapping_add(offset)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 00ec3ca6
pub fn jump_to_continuation(e: &mut Engine, continuation: u32, node: u32) {
    const STEP: u32 = 0xc;
    let frame = node.wrapping_add(STEP);
    e.call(continuation, &args![frame]);
}

// Typed from 00ec3d9c
#[allow(clippy::too_many_arguments)]
pub fn call_se_translator(
    e: &mut Engine,
    record: Ptr,
    frame: Ptr,
    context: Ptr,
    _unused_3: u32,
    function_info: u32,
    nesting: u32,
    catch_frame: u32,
) -> u32 {
    const GET_CONTINUATION_CODE: u32 = 0x123;
    const TRANSLATOR_CONTINUATION: u32 = 0x00ec_3e47;
    const FRAME_BYTES: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    const FIELD_38: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const TRANSLATOR_GUARD_HANDLER: u32 = 0x00ec_3e73;
    const SECURITY_COOKIE: u32 = 0x011c_16bc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const STEP: u32 = 0x3c;
    const PTD_TRANSLATOR: u32 = 0x80;
    if record.addr() == GET_CONTINUATION_CODE {
        e.mem.set_u32(frame.addr(), TRANSLATOR_CONTINUATION);
        return 1;
    }
    e.with_stack(FRAME_BYTES, |e, base| {
        let base = base.addr();
        let node = base + FIELD_10;
        let frame_pointer = base + FIELD_38;
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + FIELD_4, TRANSLATOR_GUARD_HANDLER);
        let cookie = e.mem.u32(SECURITY_COOKIE) ^ node;
        e.mem.set_u32(node + FIELD_8, cookie);
        e.mem.set_u32(node + FIELD_C, function_info);
        e.mem.set_u32(node + FIELD_10, frame.addr());
        e.mem.set_u32(node + FIELD_14, nesting);
        e.mem.set_u32(node + FIELD_18, catch_frame);
        e.mem.set_u32(node + FIELD_1C, 0);
        e.mem.set_u32(node + FIELD_20, 0);
        e.mem.set_u32(node + FIELD_24, 0);
        e.mem
            .set_u32(node + FIELD_1C, frame_pointer.wrapping_sub(STEP));
        e.mem.set_u32(node + FIELD_20, frame_pointer);
        e.mem.set_u32(base, 1);
        e.mem.set_u32(base + FIELD_4, record.addr());
        e.mem.set_u32(base + FIELD_8, context.addr());
        let ptd = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_11de,
            crate::crt::threads::getptd(e)
        );
        let translator = e.mem.u32(ptd + PTD_TRANSLATOR);
        e.mem.set_u32(base + FIELD_C, translator);
        let code = e.mem.u32(record.addr());
        e.call(translator, &args![code, base + FIELD_4]);
        e.mem.set_u32(base, 0);
        e.mem.u32(base)
    })
}

// Typed from 00eea650
pub fn ni_fixed_string_update_argument(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT: u32 = 0xc;
    component_assign_fixed_string(e, this, ARGUMENT, source);
}

// Typed from 00eea690
pub fn ni_fixed_string_update_argument_2(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT: u32 = 0x10;
    component_assign_fixed_string(e, this, ARGUMENT, source);
}

// Typed from 00eea6d0
pub fn ni_fixed_string_update_argument_3(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT: u32 = 0x14;
    component_assign_fixed_string(e, this, ARGUMENT, source);
}

// Typed from 00eea710
pub fn ni_fixed_string_update_argument_4(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT: u32 = 0x18;
    component_assign_fixed_string(e, this, ARGUMENT, source);
}

// Typed from 00fbd560
pub fn initialize_globals_record(e: &mut Engine) {
    const RECORD: u32 = 0x010c_7160;
    const RECORD_2: u32 = 0x0126_7e30;
    component_copy16(e, RECORD, RECORD_2);
}

// Typed from 00fbe6e0
pub fn initialize_globals_record_2(e: &mut Engine) {
    const RECORD: u32 = 0x011b_2e60;
    const RECORD_2: u32 = 0x0126_8700;
    const RECORD_3: u32 = 0x011b_2e70;
    const RECORD_4: u32 = 0x0126_8710;
    const RECORD_5: u32 = 0x011b_2e80;
    const RECORD_6: u32 = 0x0126_8720;
    component_copy16(e, RECORD, RECORD_2);
    component_copy16(e, RECORD_3, RECORD_4);
    component_copy16(e, RECORD_5, RECORD_6);
}

// Typed from 00fc09a0
pub fn initialize_globals_record_3(e: &mut Engine) {
    const RECORD: u32 = 0x011b_9240;
    const RECORD_2: u32 = 0x0126_a3e0;
    const RECORD_3: u32 = 0x011b_9250;
    const RECORD_4: u32 = 0x0126_a3f0;
    const RECORD_5: u32 = 0x011b_9260;
    const RECORD_6: u32 = 0x0126_a400;
    const RECORD_7: u32 = 0x011b_9270;
    const RECORD_8: u32 = 0x0126_a410;
    component_copy16(e, RECORD, RECORD_2);
    component_copy16(e, RECORD_3, RECORD_4);
    component_copy16(e, RECORD_5, RECORD_6);
    component_copy16(e, RECORD_7, RECORD_8);
}

fn component_enter_2(e: &mut Engine, heap: u32) {
    const HEAP_CRITICAL_SECTION: u32 = 0x20d8;
    e.call(0x00fd_f05c, &args![heap + HEAP_CRITICAL_SECTION]);
}

fn component_leave_2(e: &mut Engine, heap: u32) {
    const HEAP_CRITICAL_SECTION: u32 = 0x20d8;
    e.call(0x00fd_f100, &args![heap + HEAP_CRITICAL_SECTION]);
}

fn component_pop_head(e: &mut Engine, this: Ptr) -> u32 {
    const RECREATE_LIST: u32 = 0x900;
    const FIELD_4: u32 = 4;
    const RECREATE_TAIL: u32 = 0x904;
    let node = e.mem.u32(this.addr().wrapping_add(RECREATE_LIST));
    let next = e.mem.u32(node);
    e.mem.set_u32(this.addr().wrapping_add(RECREATE_LIST), next);
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, 0);
    } else {
        e.mem.set_u32(this.addr().wrapping_add(RECREATE_TAIL), 0);
    }
    node
}

fn component_increment(e: &mut Engine, object: u32) {
    const STEP: u32 = 4;
    e.call(0x00fd_f1c0, &args![object.wrapping_add(STEP)]);
}

fn component_release(e: &mut Engine, object: u32) {
    const STEP: u32 = 4;
    const SLOT: u32 = 4;
    if e.call(0x00fd_f1c4, &args![object.wrapping_add(STEP)]).u32() == 0 {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_retire(e: &mut Engine, map: u32, node: u32) {
    const SLOT: u32 = 0x10;
    const SLOT_2: u32 = 0x18;
    const COUNT: u32 = 0xc;
    e.vcall(map, SLOT, &args![node]);
    e.vcall(map, SLOT_2, &args![node]);
    let count = e.mem.u32(map + COUNT);
    e.mem.set_u32(map + COUNT, count.wrapping_sub(1));
}

// Typed from 009fb170
pub fn virtual_free_update_virtual_free(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x28;
    const STEP: u32 = 0x1c;
    const ARGUMENT_2: u32 = 0x2c;
    const SLOT: u32 = 0x54;
    const ARGUMENT_3: u32 = 0x60;
    const ARGUMENT_4: u32 = 0x3c;
    const ARGUMENT_5: u32 = 0x8000;
    loop {
        let sample = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        if sample == 0 {
            break;
        }
        let next = e.mem.u32(sample.wrapping_add(STEP));
        let count = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_2))
            .wrapping_sub(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), count);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), next);
        e.vcall(sample, SLOT, &args![1u32]);
    }
    let block = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
    if block != 0 {
        e.call(0x00fd_f10c, &args![block, 0u32, ARGUMENT_5]);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), 0);
    }
}

// Typed from 009fbb50
pub fn e_pointer_update_enum_pins_refresh(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    pins: Ptr,
    fetched: Ptr,
) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const E_INVALIDARG: u32 = 0x8007_0057;
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 8;
    const ARGUMENT_4: u32 = 4;
    const SLOT_2: u32 = 0x1c;
    const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
    const ARGUMENT_5: u32 = 0x18;
    const STEP: u32 = 0xc;
    const SLOT_3: u32 = 4;
    const STEP_2: u32 = 4;
    if pins.is_null() {
        return E_POINTER;
    }
    if !fetched.is_null() {
        e.mem.set_u32(fetched.addr(), 0);
    } else {
        if count > 1 {
            return E_INVALIDARG;
        }
    }
    let mut handed: u32 = 0;
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let version = e.vcall(filter, SLOT, &args![]).u32();
    if version != e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_a0d0,
            crate::dispatch::operations::c_enum_pins_get_u32(e, crate::word_as(this))
        );
    }
    let mut left = i32::from_ne_bytes(
        e.mem
            .u32(this.addr().wrapping_add(ARGUMENT_3))
            .wrapping_sub(e.mem.u32(this.addr().wrapping_add(ARGUMENT_4)))
            .to_ne_bytes(),
    );
    if left >= i32::from_ne_bytes(count.to_ne_bytes()) {
        left = i32::from_ne_bytes(count.to_ne_bytes());
    }
    if left == 0 {
        return 1;
    }
    let mut cursor = pins.addr();
    loop {
        let position = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
        if e.mem
            .u32(this.addr().wrapping_add(ARGUMENT_3))
            .wrapping_sub(position)
            == 0
        {
            break;
        }
        let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        {
            let value = position.wrapping_add(1);
            e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), value)
        };
        let pin = e.vcall(filter, SLOT_2, &args![position]).u32();
        if pin == 0 {
            return VFW_E_ENUM_OUT_OF_SYNC;
        }
        let list = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5));
        if e.inline_helper()
            .call(0x009f_d1c0, &args![list, Ptr::<()>::new(pin)])
            .ptr::<()>()
            .is_null()
        {
            let interface = pin.wrapping_add(STEP);
            e.mem.set_u32(cursor, interface);
            e.vcall(interface, SLOT_3, &args![]);
            handed = handed.wrapping_add(1);
            cursor = cursor.wrapping_add(STEP_2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_d270, crate::dispatch::object_callbacks::initialize_2(e, crate::word_as(list), crate::word_as(Ptr::<()>::new(pin))); inline);
            left = left.wrapping_sub(1);
        }
        if left == 0 {
            break;
        }
    }
    if !fetched.is_null() {
        e.mem.set_u32(fetched.addr(), handed);
    }
    u32::from(count != handed)
}

// Typed from 009fbf00
pub fn e_fail_get_slot(e: &mut Engine, this: Ptr, receiver: Ptr, media_type: Ptr) -> u32 {
    const SLOT: u32 = 0x28;
    const SLOT_2: u32 = 0x2c;
    const SLOT_3: u32 = 0x20;
    const ARGUMENT: u32 = 0x18;
    const SLOT_4: u32 = 4;
    const SLOT_5: u32 = 0x24;
    const ARGUMENT_2: u32 = 0xc;
    const SLOT_6: u32 = 0x10;
    const SLOT_7: u32 = 0x30;
    const SLOT_8: u32 = 0x14;
    const E_FAIL: u32 = 0x8000_4005;
    const E_INVALIDARG: u32 = 0x8007_0057;
    const VFW_E_TYPE_NOT_ACCEPTED: u32 = 0x8004_022a;
    const SLOT_9: u32 = 8;
    let hr = e.vcall(this.addr(), SLOT, &args![receiver]).u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        e.vcall(this.addr(), SLOT_2, &args![]);
        return hr;
    }
    let mut hr = e.vcall(this.addr(), SLOT_3, &args![media_type]).u32();
    if hr == 0 {
        {
            let value = receiver.addr();
            e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), value)
        };
        e.vcall(receiver.addr(), SLOT_4, &args![]);
        hr = e.vcall(this.addr(), SLOT_5, &args![media_type]).u32();
        if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
            let interface = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_2));
            hr = e
                .vcall(receiver.addr(), SLOT_6, &args![interface, media_type])
                .u32();
            if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
                hr = e.vcall(this.addr(), SLOT_7, &args![receiver]).u32();
                if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
                    return hr;
                }
                e.vcall(receiver.addr(), SLOT_8, &args![]);
            }
        }
    } else {
        if ((!((i32::from_ne_bytes(hr.to_ne_bytes())) < 0)) || (hr == E_FAIL))
            || (hr == E_INVALIDARG)
        {
            hr = VFW_E_TYPE_NOT_ACCEPTED;
        }
    }
    e.vcall(this.addr(), SLOT_2, &args![]);
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if held != 0 {
        e.vcall(held, SLOT_9, &args![]);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    }
    hr
}

// Typed from 009fc190
pub fn c_async_output_pin_update_e_pointer(
    e: &mut Engine,
    this: Ptr,
    connector: Ptr,
    media_type: Ptr,
) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    const VFW_E_ALREADY_CONNECTED: u32 = 0x8004_0204;
    const ARGUMENT_3: u32 = 0x1c;
    const STEP: u32 = 0x14;
    const ARGUMENT_4: u32 = 0x19;
    const VFW_E_NOT_STOPPED: u32 = 0x8004_0224;
    const SLOT: u32 = 0x28;
    const SLOT_2: u32 = 0x2c;
    const SLOT_3: u32 = 0x20;
    const E_FAIL: u32 = 0x8000_4005;
    const E_INVALIDARG: u32 = 0x8007_0057;
    const VFW_E_TYPE_NOT_ACCEPTED: u32 = 0x8004_022a;
    const SLOT_4: u32 = 4;
    const SLOT_5: u32 = 0x24;
    const SLOT_6: u32 = 0x30;
    const SLOT_7: u32 = 8;
    if connector.is_null() || media_type.is_null() {
        return E_POINTER;
    }
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        component_leave(e, section);
        return VFW_E_ALREADY_CONNECTED;
    }
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    if (e.mem.u32(filter.wrapping_add(STEP)) != 0)
        && (e.mem.u8(this.addr().wrapping_add(ARGUMENT_4)) == 0)
    {
        component_leave(e, section);
        return VFW_E_NOT_STOPPED;
    }
    let pin = (Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2))).addr();
    let hr = e.vcall(pin, SLOT, &args![connector]).u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        e.vcall(pin, SLOT_2, &args![]);
        component_leave(e, section);
        return hr;
    }
    let mut hr = e.vcall(pin, SLOT_3, &args![media_type]).u32();
    if hr != 0 {
        e.vcall(pin, SLOT_2, &args![]);
        if ((!((i32::from_ne_bytes(hr.to_ne_bytes())) < 0)) || (hr == E_FAIL))
            || (hr == E_INVALIDARG)
        {
            hr = VFW_E_TYPE_NOT_ACCEPTED;
        }
        component_leave(e, section);
        return hr;
    }
    {
        let value = connector.addr();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), value)
    };
    e.vcall(connector.addr(), SLOT_4, &args![]);
    let mut hr = e.vcall(pin, SLOT_5, &args![media_type]).u32();
    if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
        hr = e.vcall(pin, SLOT_6, &args![connector]).u32();
        if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
            component_leave(e, section);
            return 0;
        }
    }
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.vcall(held, SLOT_7, &args![]);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    e.vcall(pin, SLOT_2, &args![]);
    component_leave(e, section);
    hr
}

// Typed from 009fd140
pub fn clear(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 4;
    let mut node = e.mem.u32(this.addr().wrapping_add(0));
    while node != 0 {
        let current = node;
        node = e.mem.u32(node.wrapping_add(STEP));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(current))
        );
    }
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    e.mem.set_u32(this.addr().wrapping_add(0), 0);
}

// Typed from 009fd320
pub fn destruct(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x14;
    const STEP: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d140,
        crate::dispatch::object_callbacks::clear(e, crate::word_as(this)); inline);
    let mut node = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    while node != 0 {
        let current = node;
        node = e.mem.u32(node.wrapping_add(STEP));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(current))
        );
    }
}

// Typed from 009fd6d0
pub fn e_pointer_update_allocator_make(
    e: &mut Engine,
    this: Ptr,
    allocator: Ptr,
    request: Ptr,
    out: Ptr,
) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 0xa4;
    const ARGUMENT_3: u32 = 0x18;
    const SLOT: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x14;
    const ARGUMENT_4: u32 = 0x10;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 4;
    const SLOT_4: u32 = 8;
    const VFW_E_BADALIGN: u32 = 0x8004_020e;
    if allocator.is_null() {
        return E_POINTER;
    }
    if request.is_null() || out.is_null() {
        return E_POINTER;
    }
    let alignment = e.mem.u32(request.addr().wrapping_add(ARGUMENT));
    let fix = if alignment != 0 {
        let reader = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        let held = {
            let base = Ptr::<()>::new(reader);
            e.mem.u32(base.addr().wrapping_add(ARGUMENT_3))
        };
        let required = e.vcall(held, SLOT, &args![]).u32();
        (alignment & required.wrapping_sub(1)) != 0
    } else {
        true
    };
    if fix {
        let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_e1a0,
            crate::dispatch::components::e_pointer_get_e_pointer(
                e,
                crate::word_as(reader),
                crate::word_as(Ptr::<()>::new(request.addr().wrapping_add(ARGUMENT)))
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, locals| {
        let actual = locals;
        let new_slot = Ptr::<()>::new(locals.addr().wrapping_add(ARGUMENT_4));
        e.mem.set_u32(new_slot.addr(), request.addr());
        let hr = e
            .vcall(allocator.addr(), SLOT_2, &args![request, actual])
            .u32();
        if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
            let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)));
            let actual_alignment = e.mem.u32(actual.addr().wrapping_add(ARGUMENT));
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009f_d3a0,
                crate::dispatch::operations::get_u32_3(
                    e,
                    crate::word_as(reader),
                    crate::word_as(actual_alignment)
                )
            ) != 0
            {
                e.vcall(allocator.addr(), SLOT_3, &args![]);
                e.mem.set_u32(out.addr(), allocator.addr());
                return 0;
            }
        }
        let hr = e.call(0x009f_d5a0, &args![new_slot]).u32();
        if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
            return hr;
        }
        let created = e.mem.u32(new_slot.addr());
        let mut hr = e.vcall(created, SLOT_2, &args![request, actual]).u32();
        if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
            let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)));
            let actual_alignment = e.mem.u32(actual.addr().wrapping_add(ARGUMENT));
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009f_d3a0,
                crate::dispatch::operations::get_u32_3(
                    e,
                    crate::word_as(reader),
                    crate::word_as(actual_alignment)
                )
            ) != 0
            {
                let created = e.mem.u32(new_slot.addr());
                e.mem.set_u32(out.addr(), created);
                return 0;
            }
        }
        let created = e.mem.u32(new_slot.addr());
        e.vcall(created, SLOT_4, &args![]);
        if !((i32::from_ne_bytes(hr.to_ne_bytes())) < 0) {
            hr = VFW_E_BADALIGN;
        }
        hr
    })
}

// Typed from 00a25fd0
pub fn get_step(e: &mut Engine, this: u32) -> bool {
    const STEP: u32 = 0x3ac;
    const FIELD_4: u32 = 4;
    let mut node = this.wrapping_add(STEP);
    while (node != 0) && (e.mem.u32(node) != 0) {
        let _item = e.mem.u32(node);
        node = e.mem.u32(node + FIELD_4);
    }
    true
}

// Typed from 00a30580
pub fn get_step_2(e: &mut Engine, this: Ptr, object: Ptr) -> bool {
    const STEP: u32 = 0x58;
    let mut link = e.mem.u32(object.addr().wrapping_add(STEP));
    while link != 0 {
        if link == this.addr() {
            return false;
        }
        link = e.mem.u32(link.wrapping_add(STEP));
    }
    true
}

// Typed from 00a642a0
pub fn set_at_update_allocate_node(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    store_map_value(e, this, key, value, |e, map| {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_a010,
            crate::draw_f::helpers::allocate_node(e, Ptr::new(map + 0xc))
        )
        .addr()
    })
}

pub(crate) fn store_map_value(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    value: u32,
    allocate: fn(&mut Engine, u32) -> u32,
) {
    const SLOT: u32 = 4;
    const BUCKETS: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    const KEEP_KEYS: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const ALLOCATOR: u32 = 0xc;
    const SLOT_3: u32 = 0xc;
    let map = this.addr();
    let bucket = e.vcall(map, SLOT, &args![key]).u32();
    let table = e.mem.u32(map + BUCKETS);
    let mut node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while node != 0 {
        let node_key = e.mem.u32(node + FIELD_4);
        if e.vcall(map, SLOT_2, &args![key, node_key]).bool() {
            if e.mem.u8(map + KEEP_KEYS) == 0 {
                e.mem.set_u32(node + FIELD_4, key);
            }
            e.mem.set_u32(node + FIELD_8, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = allocate(e, map);
    e.vcall(map, SLOT_3, &args![node, key, value]);
    let table = e.mem.u32(map + BUCKETS);
    let slot = table.wrapping_add(bucket.wrapping_mul(STRIDE));
    let head = e.mem.u32(slot);
    e.mem.set_u32(node, head);
    let table = e.mem.u32(map + BUCKETS);
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)), node);
    let count = e.mem.u32(map + ALLOCATOR);
    e.mem.set_u32(map + ALLOCATOR, count.wrapping_add(1));
}

// Typed from 00aaa0e0
pub fn abstract_heap_update_in_order(e: &mut Engine, this: u32, out: u32, full: u32) {
    const FROM: u32 = 4;
    const TO: u32 = 4;
    const FROM_2: u32 = 0x14;
    const TO_2: u32 = 8;
    const FROM_3: u32 = 0x1c;
    const TO_3: u32 = 0xc;
    const FROM_4: u32 = 0x24;
    const TO_4: u32 = 0x10;
    const FROM_5: u32 = 0x34;
    const TO_5: u32 = 0x14;
    const FROM_6: u32 = 0x40;
    const VALUE: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_28: u32 = 0x28;
    const VALUE_2: u32 = 0x20f0;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_3: u32 = 0x2000;
    const STEP: u32 = 0x80;
    const HEAP_NUM_BLOCKS: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const HEAP_BLOCK_HEAD: u32 = 0x38;
    const HEAP_MEM_ALLOCATED: u32 = 0x24;
    const HEAP_BLOCK_MEM_ALLOCATED: u32 = 0x2c;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const FIELD_24: u32 = 0x24;
    const BLOCK_SIZE_FLAGS: u32 = 4;
    const BLOCK_FREE: u32 = 0x4000_0000;
    const HEAP_BLOCK_TAIL: u32 = 0x3c;
    const STEP_2: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_38: u32 = 0x38;
    component_enter_2(e, this);
    for (to, from) in [
        (0, FROM),
        (TO, FROM_2),
        (TO_2, FROM_3),
        (TO_3, FROM_4),
        (TO_4, FROM_5),
        (TO_5, FROM_6),
    ] {
        let word = e.mem.u32(this + from);
        e.mem.set_u32(out + to, word);
    }
    let zero = 0u32;
    let header = VALUE.wrapping_sub(zero);
    let unused_size = e.mem.u32(out + FIELD_10).wrapping_mul(zero);
    e.mem.set_u32(out + FIELD_28, VALUE_2);
    e.mem.set_u32(out + FIELD_2C, VALUE_3);
    let reserved = e.mem.u32(out + FIELD_2C).wrapping_add(STEP);
    e.mem.set_u32(out + FIELD_2C, reserved);
    let headers = e.mem.u32(this + HEAP_NUM_BLOCKS).wrapping_mul(header);
    e.mem.set_u32(out + FIELD_30, headers);
    e.mem.set_u32(out + FIELD_34, unused_size);
    let mut block = e.mem.u32(this + HEAP_BLOCK_HEAD);
    let free = e
        .mem
        .u32(this + HEAP_MEM_ALLOCATED)
        .wrapping_sub(e.mem.u32(this + HEAP_BLOCK_MEM_ALLOCATED));
    e.mem.set_u32(out + FIELD_18, free);
    let used = e.mem.u32(this + HEAP_BLOCK_MEM_ALLOCATED);
    e.mem.set_u32(out + FIELD_1C, used);
    e.mem.set_u32(out + FIELD_20, BLOCK_SIZE_MASK);
    e.mem.set_u32(out + FIELD_24, 0);
    if (full.to_le_bytes()[0]) != 0 {
        e.mem.set_u32(out + FIELD_18, 0);
        e.mem.set_u32(out + FIELD_1C, 0);
        while block != 0 {
            let size = e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK;
            if (e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_FREE) != 0 {
                let sum = size
                    .wrapping_add(header)
                    .wrapping_add(e.mem.u32(out + FIELD_18));
                e.mem.set_u32(out + FIELD_18, sum);
                if (i32::from_ne_bytes(size.to_ne_bytes()))
                    < (i32::from_ne_bytes(e.mem.u32(out + FIELD_20).to_ne_bytes()))
                {
                    e.mem.set_u32(out + FIELD_20, size);
                }
                if (i32::from_ne_bytes(size.to_ne_bytes()))
                    > (i32::from_ne_bytes(e.mem.u32(out + FIELD_24).to_ne_bytes()))
                {
                    e.mem.set_u32(out + FIELD_24, size);
                }
            } else {
                let sum = size
                    .wrapping_add(header)
                    .wrapping_add(e.mem.u32(out + FIELD_1C));
                e.mem.set_u32(out + FIELD_1C, sum);
            }
            block = if block == e.mem.u32(this + HEAP_BLOCK_TAIL) {
                0
            } else {
                (block.wrapping_add(e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK))
                    .wrapping_add(STEP_2)
            };
        }
        if e.mem.u32(out + FIELD_14) == 0 {
            e.mem.set_u32(out + FIELD_20, 0);
        }
    }
    let spare = e
        .mem
        .u32(out + FIELD_4)
        .wrapping_sub(e.mem.u32(out + FIELD_C))
        .wrapping_add(e.mem.u32(out + FIELD_18));
    e.mem.set_u32(out + FIELD_38, spare);
    component_leave_2(e, this);
}

// Typed from 00aaa430
pub fn abstract_heap_update_in_order_2(e: &mut Engine, this: u32, stream: u32, full: u32) -> u32 {
    const SLOT: u32 = 8;
    const HEAP_NUM_BLOCKS: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const FRAME_BYTES: u32 = 0x18;
    const VALUE: u32 = 8;
    const HEAP_BLOCK_HEAD: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const BLOCK_SIZE_FLAGS: u32 = 4;
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const BLOCK_FREE: u32 = 0x4000_0000;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x18;
    const STEP: u32 = 8;
    const FIELD_1: i32 = 1;
    const FRAME_BYTES_2: u32 = 4;
    if stream == 0 {
        return 0;
    }
    component_enter_2(e, this);
    let mut written = 0u32;
    if (full.to_le_bytes()[0]) != 0 {
        let n = e
            .vcall(stream, SLOT, &args![this + HEAP_NUM_BLOCKS, ARGUMENT])
            .u32();
        written = n.wrapping_add(written);
        written = e.with_stack(FRAME_BYTES, |e, record| {
            let record = record.addr();
            e.mem.set_u32(record, VALUE);
            let mut block = e.mem.u32(this + HEAP_BLOCK_HEAD);
            let mut index = 0i32;
            while index < i32::from_ne_bytes(e.mem.u32(this + HEAP_NUM_BLOCKS).to_ne_bytes()) {
                e.mem.set_u32(
                    record + FIELD_4,
                    e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK,
                );
                let free = (e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_FREE) != 0;
                e.mem.set_u32(record + FIELD_8, u32::from(free));
                e.mem.set_u32(record + FIELD_14, u32::MAX);
                let n = e.vcall(stream, SLOT, &args![record, ARGUMENT_2]).u32();
                written = n.wrapping_add(written);
                block = (block.wrapping_add(e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK))
                    .wrapping_add(STEP);
                index += FIELD_1;
            }
            written
        });
    } else {
        let n = e.with_stack(FRAME_BYTES_2, |e, zero| {
            e.mem.set_u32(zero.addr(), 0);
            e.vcall(stream, SLOT, &args![zero.addr(), ARGUMENT]).u32()
        });
        written = n.wrapping_add(written);
    }
    component_leave_2(e, this);
    written
}

// Typed from 00aaa560
pub fn get_offset(e: &mut Engine, _this: u32, node: u32) -> i32 {
    const FIELD_4C: u32 = 0x4c;
    if node == 0 {
        return -1;
    }
    let mut count = 0i32;
    let mut at = node;
    while e.mem.u32(at + FIELD_4C) != 0 {
        count = count.wrapping_add(1);
        at = e.mem.u32(at + FIELD_4C);
    }
    count
}

// Typed from 00b4c170
pub fn update_step(
    e: &mut Engine,
    state: u32,
    literal_codes: i32,
    distance_codes: i32,
    bl_codes: i32,
) {
    const STEP: i32 = 0x101;
    const ARGUMENT: i32 = 5;
    const STEP_2: i32 = 4;
    const ARGUMENT_2: i32 = 4;
    const BIT_LENGTH_ORDER: u32 = 0x010a_85c4;
    const TS_BIT_LENGTH_TREE: u32 = 0xa74;
    const FIELD_2: u32 = 2;
    const STEP_3: u32 = 4;
    const ARGUMENT_3: i32 = 3;
    const FIELD_1: i32 = 1;
    const TS_LITERAL_TREE: u32 = 0x8c;
    const TS_DISTANCE_TREE: u32 = 0x980;
    super::runtime_objects::component_send_bits(
        e,
        state,
        u32::from_ne_bytes(literal_codes.wrapping_sub(STEP).to_ne_bytes()),
        ARGUMENT,
    );
    super::runtime_objects::component_send_bits(
        e,
        state,
        u32::from_ne_bytes(distance_codes.wrapping_sub(1).to_ne_bytes()),
        ARGUMENT,
    );
    super::runtime_objects::component_send_bits(
        e,
        state,
        u32::from_ne_bytes(bl_codes.wrapping_sub(STEP_2).to_ne_bytes()),
        ARGUMENT_2,
    );
    let mut rank = 0i32;
    while rank < bl_codes {
        let code = u32::from(
            e.mem
                .u8(BIT_LENGTH_ORDER + u32::from_ne_bytes(rank.to_ne_bytes())),
        );
        let length = u32::from(
            e.mem
                .u16(((state + TS_BIT_LENGTH_TREE) + FIELD_2) + (code * STEP_3)),
        );
        super::runtime_objects::component_send_bits(e, state, length, ARGUMENT_3);
        rank += FIELD_1;
    }
    e.inline_helper().call(
        0x00b4_c670,
        &args![
            state,
            state + TS_LITERAL_TREE,
            literal_codes.wrapping_sub(1)
        ],
    );
    e.inline_helper().call(
        0x00b4_c670,
        &args![
            state,
            state + TS_DISTANCE_TREE,
            distance_codes.wrapping_sub(1)
        ],
    );
}

// Typed from 00b57ea0
pub fn set_at_initialize_slot(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    const SLOT: u32 = 4;
    const BUCKETS: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    const FIELD_8: u32 = 8;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    const COUNT: u32 = 0xc;
    let map = this.addr();
    let bucket = e.vcall(map, SLOT, &args![key]).u32();
    let table = e.mem.u32(map + BUCKETS);
    let mut node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while node != 0 {
        let node_key = e.mem.u32(node + FIELD_4);
        if e.vcall(map, SLOT_2, &args![key, node_key]).bool() {
            e.mem.set_u32(node + FIELD_8, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(map, SLOT_3, &args![]).u32();
    e.vcall(map, SLOT_4, &args![node, key, value]);
    let table = e.mem.u32(map + BUCKETS);
    let slot = table.wrapping_add(bucket.wrapping_mul(STRIDE));
    let head = e.mem.u32(slot);
    e.mem.set_u32(node, head);
    let table = e.mem.u32(map + BUCKETS);
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)), node);
    let count = e.mem.u32(map + COUNT);
    e.mem.set_u32(map + COUNT, count.wrapping_add(1));
}

// Typed from 00bc3260
pub fn interp_target_is_correct_type_get_slot(e: &mut Engine, _this: Ptr, target: u32) -> bool {
    const SLOT: u32 = 8;
    const PP_LIGHTING_PROPERTY_RTTI: u32 = 0x011f_a010;
    const FIELD_4: u32 = 4;
    if target == 0 {
        return false;
    }
    let mut rtti = e.vcall(target, SLOT, &args![]).u32();
    while rtti != 0 {
        if rtti == PP_LIGHTING_PROPERTY_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti + FIELD_4);
    }
    false
}

// Typed from 00e67fd0
pub fn clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_FB4: u32 = 0xfb4;
    const FIELD_1: i32 = 1;
    const FIELD_50: u32 = 0x50;
    const FIELD_8: u32 = 8;
    const FIELD_40: u32 = 0x40;
    let mut index = 0i32;
    if (e.mem.i32(this.addr() + FIELD_10)) > 0 {
        let mut record = this.addr() + FIELD_FB4;
        loop {
            e.mem.set_u32(record, 0);
            index += FIELD_1;
            record += FIELD_50;
            if index >= (e.mem.i32(this.addr() + FIELD_10)) {
                break;
            }
        }
    }
    index = 0;
    if (e.mem.i32(this.addr() + FIELD_8)) > 0 {
        let mut record = this.addr() + FIELD_50;
        loop {
            e.mem.set_u32(record, 0);
            index += FIELD_1;
            record += FIELD_40;
            if index >= (e.mem.i32(this.addr() + FIELD_8)) {
                break;
            }
        }
    }
}

// Typed from 00e74f40
pub fn test_device_check(e: &mut Engine, this: Ptr) -> bool {
    const OBJECT_8C8: u32 = 0x8c8;
    const DEVICE: u32 = 0x288;
    const SLOT: u32 = 0xa4;
    const RECREATE_COUNT: u32 = 0x908;
    const FIELD_8: u32 = 8;
    const RECREATE_LIST: u32 = 0x900;
    if !e.call(0x00e7_4c00, &args![this]).bool() {
        return true;
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_4120,
        crate::shader::dx9_renderer_ops::perform_precache(e, crate::word_as(this))
    );
    let object = e.mem.u32(this.addr().wrapping_add(OBJECT_8C8));
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_b560,
        crate::shader::d3d_light_manager::light_manager_disable_all(e, Ptr::new(object))
    );
    let device = e.mem.u32(this.addr().wrapping_add(DEVICE));
    if (i32::from_ne_bytes(e.vcall(device, SLOT, &args![]).u32().to_ne_bytes())) < 0 {
        return false;
    }
    while e.mem.u32(this.addr().wrapping_add(RECREATE_COUNT)) != 0 {
        let node = component_pop_head(e, this);
        let element = e.mem.u32(node + FIELD_8);
        if element != 0 {
            component_increment(e, element);
        }
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00e6_e830,
            crate::scene_node::pointer_list::delete_item(
                e,
                crate::word_as(this.addr().wrapping_add(RECREATE_LIST)),
                crate::word_as(node)
            )
        );
        let count = e
            .mem
            .u32(this.addr().wrapping_add(RECREATE_COUNT))
            .wrapping_sub(1);
        e.mem
            .set_u32(this.addr().wrapping_add(RECREATE_COUNT), count);
        if element != 0 {
            component_release(e, element);
        }
    }
    true
}

// Typed from 00e7e8d0
pub fn release_initialize_renderer(e: &mut Engine, renderer: Ptr) {
    const RENDERER: u32 = 0x0126_f6c4;
    const FIELD_288: u32 = 0x288;
    const DEVICE: u32 = 0x0126_f6c0;
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 4;
    const FIELD_8B8: u32 = 0x8b8;
    const RENDER_STATE: u32 = 0x0126_f6c8;
    e.mem.set_u32(RENDERER, renderer.addr());
    if !renderer.is_null() {
        let device = e.mem.u32(renderer.addr() + FIELD_288);
        let old = e.mem.u32(DEVICE);
        if old != 0 {
            e.vcall(old, SLOT, &args![]);
        }
        e.mem.set_u32(DEVICE, device);
        if device != 0 {
            e.vcall(device, SLOT_2, &args![]);
        }
        let renderer = e.mem.u32(RENDERER);
        let render_state = e.mem.u32(renderer + FIELD_8B8);
        e.mem.set_u32(RENDER_STATE, render_state);
        return;
    }
    let old = e.mem.u32(DEVICE);
    if old != 0 {
        e.vcall(old, SLOT, &args![]);
    }
    e.mem.set_u32(DEVICE, 0u32);
    e.mem.set_u32(RENDER_STATE, 0u32);
}

// Typed from 00e91790
pub fn is_equal_test_base_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const SLOT: u32 = 8;
    const OWN_RTTI: u32 = 0x0126_f9f8;
    const FIELD_4: u32 = 4;
    let other = other.addr();
    if other == 0 {
        return false;
    }
    let mut rtti = e.vcall(other, SLOT, &args![]).u32();
    loop {
        if rtti == 0 {
            return false;
        }
        if rtti == OWN_RTTI {
            break;
        }
        rtti = e.mem.u32(rtti + FIELD_4);
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_82f0, crate::nimain::persistent_src_texture_renderer_data::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other).u8() != 0
}

// Typed from 00a1e240
pub fn remove_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    unlink_key(e, this, key)
}

// Typed from 00e91fd0
pub fn remove_at_get_slot(e: &mut Engine, this: Ptr, key: u32) -> bool {
    unlink_key(e, this, key)
}

fn unlink_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const SLOT: u32 = 4;
    const BUCKETS: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let map = this.addr();
    let bucket = e.vcall(map, SLOT, &args![key]).u32();
    let table = e.mem.u32(map + BUCKETS);
    let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    if head == 0 {
        return false;
    }
    let head_key = e.mem.u32(head + FIELD_4);
    if e.vcall(map, SLOT_2, &args![key, head_key]).bool() {
        let table = e.mem.u32(map + BUCKETS);
        let next = e.mem.u32(head);
        e.mem
            .set_u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)), next);
        component_retire(e, map, head);
        return true;
    }
    let mut previous = head;
    let mut node = e.mem.u32(head);
    while node != 0 {
        let node_key = e.mem.u32(node + FIELD_4);
        if e.vcall(map, SLOT_2, &args![key, node_key]).bool() {
            let next = e.mem.u32(node);
            e.mem.set_u32(previous, next);
            component_retire(e, map, node);
            return true;
        }
        previous = node;
        node = e.mem.u32(node);
    }
    false
}

// Typed from 00ec3147
pub fn ios_base_tidy(e: &mut Engine, ios: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ec_3120, crate::dispatch::object_callbacks::ios_base_callfns(e, crate::word_as(ios), 0u32); inline);
    let base = ios.addr();
    let mut node = e.mem.u32(base + FIELD_1C);
    while node != 0 {
        let next = e.mem.u32(node);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(node))
        );
        node = next;
    }
    e.mem.set_u32(base + FIELD_1C, 0);
    let mut node = e.mem.u32(base + FIELD_20);
    while node != 0 {
        let next = e.mem.u32(node);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(node))
        );
        node = next;
    }
    e.mem.set_u32(base + FIELD_20, 0);
}

// Typed from 00ec3564
pub fn fac_tidy(e: &mut Engine) {
    const FRAME_BYTES: u32 = 4;
    const FACET_LIST: u32 = 0x0126_fb94;
    e.with_stack(FRAME_BYTES, |e, lock| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_32e3,
            crate::dispatch::methods::lockit_ctor(e, crate::word_as(lock), crate::word_as(0i32))
        );
        loop {
            let node = e.mem.u32(FACET_LIST);
            if node == 0 {
                break;
            }
            let next = e.mem.u32(node);
            e.mem.set_u32(FACET_LIST, next);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_3466,
                crate::dispatch::operations::fac_node_scalar_deleting_dtor(
                    e,
                    crate::word_as(Ptr::<()>::new(node)),
                    1u32
                )
            );
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_330b,
            crate::dispatch::methods::destruct_12(e, crate::word_as(lock))
        );
    });
}

// Typed from 00ec3b0f
pub fn std_atexit(e: &mut Engine, function: u32) {
    const ATEXIT_FREE: u32 = 0x011c_165c;
    const ATEXIT_TABLE: u32 = 0x0126_fc6c;
    const STEP: u32 = 4;
    let free = e.mem.u32(ATEXIT_FREE);
    if free == 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_f335, crate::crt::misc3::abort(e));
        return;
    }
    let free = free - 1;
    e.mem.set_u32(ATEXIT_FREE, free);
    e.mem.set_u32(ATEXIT_TABLE + (free * STEP), function);
}

// Typed from 00ec3fb3
pub fn is_exception_object_to_be_destroyed(e: &mut Engine, object: u32) -> u32 {
    const PTD_FRAME_INFOS: u32 = 0x98;
    const FIELD_4: u32 = 4;
    let ptd = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_11de,
        crate::crt::threads::getptd(e)
    );
    let mut info = e.mem.u32(ptd + PTD_FRAME_INFOS);
    while info != 0 {
        if e.mem.u32(info) == object {
            return 0;
        }
        info = e.mem.u32(info + FIELD_4);
    }
    1
}

// Typed from 00ec3fda
pub fn find_and_unlink_frame(e: &mut Engine, frame: Ptr) {
    const PTD_FRAME_INFOS: u32 = 0x98;
    const FIELD_4: u32 = 4;
    let frame = frame.addr();
    let ptd = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_11de,
        crate::crt::threads::getptd(e)
    );
    if frame == e.mem.u32(ptd + PTD_FRAME_INFOS) {
        let ptd = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_11de,
            crate::crt::threads::getptd(e)
        );
        let next = e.mem.u32(frame + FIELD_4);
        e.mem.set_u32(ptd + PTD_FRAME_INFOS, next);
        return;
    }
    let ptd = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_11de,
        crate::crt::threads::getptd(e)
    );
    let mut info = e.mem.u32(ptd + PTD_FRAME_INFOS);
    while e.mem.u32(info + FIELD_4) != 0 {
        let next = e.mem.u32(info + FIELD_4);
        if frame == next {
            let after = e.mem.u32(frame + FIELD_4);
            e.mem.set_u32(info + FIELD_4, after);
            return;
        }
        info = next;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_1500,
        crate::crt::misc4::inconsistency(e)
    );
}

// Typed from 00ee645a
pub fn strncnt(e: &mut Engine, string: Ptr, count: i32) -> i32 {
    let mut left = count;
    let mut at = string.addr();
    loop {
        if left == 0 {
            left = left.wrapping_sub(1);
            break;
        }
        left = left.wrapping_sub(1);
        if e.mem.u8(at) == 0 {
            break;
        }
        at = at.wrapping_add(1);
    }
    count.wrapping_sub(left).wrapping_sub(1)
}

fn component_joystick_entry(this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 0xa0;
    const STEP: u32 = 0x34;
    this.addr()
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

fn component_down(e: &mut Engine, at: u32) -> bool {
    const MASK: u8 = 0x80;
    (e.mem.u8(at) & MASK) != 0
}

fn component_first_param(e: &mut Engine, effect: u32) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    let data = e.mem.u32(effect + FIELD_1C);
    e.mem.u32(data)
}

fn component_quiet(e: &mut Engine, address: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(e.mem.u32(address))
}

fn component_word(words: u32, e: &mut Engine, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    e.mem
        .u32(words.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)))
}

fn component_bit_count(word: u32) -> u32 {
    const MASK: u32 = 0x5555_5555;
    const SHIFT: u32 = 2;
    const MASK_2: u32 = 0x3333_3333;
    const SHIFT_2: u32 = 4;
    const MASK_3: u32 = 0x0f0f_0f0f;
    const SHIFT_3: u32 = 8;
    const MASK_4: u32 = 0x000f_000f;
    const MASK_5: u32 = 0xff;
    const SHIFT_4: u32 = 0x10;
    let pairs = ((word >> 1) & MASK).wrapping_add(word & MASK);
    let nibbles = ((pairs >> SHIFT) & MASK_2).wrapping_add(pairs & MASK_2);
    let bytes = ((nibbles >> SHIFT_2) & MASK_3).wrapping_add(nibbles & MASK_3);
    let halves = ((bytes >> SHIFT_3) & MASK_4).wrapping_add(bytes & MASK_4);
    (halves & MASK_5).wrapping_add(halves >> SHIFT_4)
}

// Typed from 00850030
pub fn query_make_path(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    write: u8,
    kind: u32,
    _unused_4: u32,
) -> u32 {
    const PATH_BUFFER_SIZE: u32 = 0x10c;
    const VALUE: u32 = 0x0001_0000;
    const VALUE_2: u32 = 0x0020_0000;
    e.with_stack(PATH_BUFFER_SIZE, |e, path| {
        let flag = u32::from(write);
        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_ff90, crate::main_unit::misc_018::fn_0084ff90(e, crate::word_as(this), crate::word_as(name), crate::word_as(path), crate::word_as(flag)));
        let size = if kind == 0 {
            VALUE
        } else if kind == 1 {
            VALUE_2
        } else {
            VALUE
        };
        if (write != 0) && engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_bf05, crate::crt::stdio::access(e, crate::word_as(path), 0u32)) != (-1) {
            e.call(0x00fd_f0d4, &args![path]);
        }
        let file = engine_core::typed_call!(crate::save::FAMILY, 0x0084_6520, crate::save::save_file::fn_00846520(e, crate::word_as(path), crate::word_as(flag), crate::word_as(size)); words path, flag, size).addr();
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_64f0, crate::save::save_file::fn_008464f0(e, crate::word_as(file), crate::word_as(name)));
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_63c0, crate::save::save_file::fn_008463c0(e, crate::word_as(file)));
        file
    })
}

// Typed from 009fe7e0
pub fn vfw_e_wrong_state_query_set_event(e: &mut Engine, this: Ptr, request: Ptr) -> u32 {
    const STEP: u32 = 0x1c;
    const ARGUMENT: u32 = 0x34;
    const VFW_E_WRONG_STATE: u32 = 0x8004_0227;
    const ARGUMENT_2: u32 = 0x38;
    const ARGUMENT_3: u32 = 0x68;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    let section = this.addr().wrapping_add(STEP);
    component_enter(e, section);
    let hr = if e.mem.u32(this.addr().wrapping_add(ARGUMENT)) != 0 {
        VFW_E_WRONG_STATE
    } else if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_d270, crate::dispatch::object_callbacks::initialize_2(e, crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_2))), crate::word_as(request)); inline))
        .ptr::<()>()
        .is_null()
    {
        let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
        e.call(0x00fd_f0d0, &args![event]);
        e.inline_helper().call(0x009f_e780, &args![this]).u32()
    } else {
        E_OUTOFMEMORY
    };
    component_leave(e, section);
    hr
}

// Typed from 00a234c0
pub fn joystick_state_transition(
    e: &mut Engine,
    this: Ptr,
    joystick: i32,
    key: i32,
    mode: u32,
) -> u32 {
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x50;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    let entry = component_joystick_entry(this, joystick);
    let current_at = entry
        .wrapping_add(u32::from_ne_bytes(key.to_ne_bytes()))
        .wrapping_add(STEP);
    let previous_at = entry
        .wrapping_add(STEP_2)
        .wrapping_add(u32::from_ne_bytes(key.to_ne_bytes()))
        .wrapping_add(STEP);
    let hit = match mode {
        0 => component_down(e, current_at),
        1 => (!component_down(e, previous_at)) && component_down(e, current_at),
        CASE => (!component_down(e, current_at)) && component_down(e, previous_at),
        CASE_2 => component_down(e, current_at) != component_down(e, previous_at),
        _ => false,
    };
    u32::from(hit)
}

// Typed from 00a29470
pub fn update_default_bool(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    key_size: u32,
) -> u8 {
    const DEFAULT_BOOL: u32 = 0x011f_367d;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0xff;
    const FRAME_BYTES: u32 = 4;
    if count == 0 {
        return e.mem.u8(DEFAULT_BOOL);
    }
    let at = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        time.to_bits(),
    )));
    if at
        < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(keys),
        )))
    {
        return e.mem.u8(keys + FIELD_4);
    }
    let last = keys.wrapping_add(count.wrapping_sub(1).wrapping_mul(key_size & MASK));
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(last),
    ))) < at
    {
        return e.mem.u8(last + FIELD_4);
    }
    e.with_stack(FRAME_BYTES, |e, last_index| {
        e.mem.set_u32(last_index.addr(), 0);
        let time_bits = engine_core::x87::x87_quiet_bits(time.to_bits());
        engine_core::typed_call!(crate::anim_keys::FAMILY, 0x00a2_9250, crate::anim_keys::bool_keys::gen_interp(e, crate::word_as(time_bits), crate::word_as(keys), crate::word_as(key_type), crate::word_as(count), crate::word_as(last_index.addr()), crate::word_as(key_size)); words time_bits, keys, key_type, count, last_index.addr(), key_size)
    })
}

// Typed from 00af4070
pub fn update_strcpy_s(e: &mut Engine, destination: Ptr, source: Ptr) {
    const OPTIONS: u32 = 0x011f_804c;
    const MASK: u32 = 8;
    const LIMIT: u8 = 0x20;
    const MASK_2: u32 = 6;
    const NAME_SIZE: u32 = 0x104;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 3;
    const PART_SIZE: u32 = 0x100;
    const FIELD_4: u32 = 4;
    const DRIVE_SIZE: u32 = 3;
    const MASK_3: u32 = 2;
    const MASK_4: u32 = 4;
    let mut src = source.addr();
    if (e.mem.u32(OPTIONS) & MASK) != 0 {
        while (e.mem.u8(src) != 0) && (e.mem.u8(src) == LIMIT) {
            src = src.wrapping_add(1);
        }
    }
    if (e.mem.u32(OPTIONS) & MASK_2) == 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                crate::word_as(destination),
                crate::word_as(NAME_SIZE),
                crate::word_as(src)
            )
        );
        return;
    }
    e.with_stack(VALUE + VALUE_2 * PART_SIZE, |e, parts| {
        let drive = parts.addr();
        let directory = drive + FIELD_4;
        let name = directory + PART_SIZE;
        let extension = name + PART_SIZE;
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7f1e,
            crate::crt::ni_path::splitpath_s(
                e,
                crate::word_as(src),
                crate::word_as(drive),
                crate::word_as(DRIVE_SIZE),
                crate::word_as(directory),
                crate::word_as(PART_SIZE),
                crate::word_as(name),
                crate::word_as(PART_SIZE),
                crate::word_as(extension),
                crate::word_as(PART_SIZE)
            )
        );
        if (e.mem.u32(OPTIONS) & MASK_3) == 0 {
            e.mem.set_u8(drive, 0);
            e.mem.set_u8(directory, 0);
        }
        if (e.mem.u32(OPTIONS) & MASK_4) == 0 {
            e.mem.set_u8(extension, 0);
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_825b,
            crate::crt::misc6::makepath_s(
                e,
                crate::word_as(destination),
                NAME_SIZE,
                crate::word_as(drive),
                crate::word_as(directory),
                crate::word_as(name),
                crate::word_as(extension)
            )
        );
    });
}

// Typed from 00c04e30
pub fn update_params_test_shader_param_set_pixel_constant(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> bool {
    const FRAME_BYTES: u32 = 0x38;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_18: u32 = 0x18;
    const FIELD_68: u32 = 0x68;
    const FIELD_24: u32 = 0x24;
    const FIELD_74: u32 = 0x74;
    const FIELD_20: u32 = 0x20;
    const FIELD_70: u32 = 0x70;
    const FIELD_60: u32 = 0x60;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    const FIELD_0: u32 = 0;
    const SLOT_2: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const SLOT_3: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const SLOT_4: u32 = 0x14;
    const SLOT_5: u32 = 0x20;
    const SLOT_6: u32 = 0x24;
    const SLOT_7: u32 = 0;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const SLOT_8: u32 = 0x28;
    const SLOT_9: u32 = 0x2c;
    const SLOT_10: u32 = 0x30;
    const FIELD_28: u32 = 0x28;
    const SLOT_11: u32 = 0x34;
    const FIELD_2C: u32 = 0x2c;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 4;
    const INDEX: u32 = 2;
    const INDEX_2: u32 = 3;
    const SLOT_12: u32 = 0x18;
    let base = this.addr();
    let param = component_first_param(e, base);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + FIELD_1C, e.mem.u32(base + FIELD_6C));
        e.mem.set_u32(frame + FIELD_18, e.mem.u32(base + FIELD_68));
        e.mem.set_u32(frame + FIELD_24, e.mem.u32(base + FIELD_74));
        e.mem.set_u32(frame + FIELD_20, e.mem.u32(base + FIELD_70));
        let data = e.mem.u32(base + FIELD_60);
        if e.mem.u8(base + FIELD_58) != 0 {
            let other = e.mem.u32(base + FIELD_5C);
            let a = component_quiet(e, other + FIELD_C);
            let b = component_quiet(e, data.wrapping_add(STEP));
            let larger = if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(b)))
                < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(a)))
            {
                a
            } else {
                b
            };
            e.mem
                .set_u32(frame, engine_core::x87::x87_quiet_bits(larger));
            for (slot, offset) in [(SLOT, FIELD_0), (SLOT_2, FIELD_4), (SLOT_3, FIELD_8)] {
                let value = component_quiet(e, other + offset);
                e.mem.set_u32(frame + slot, value);
            }
            let one = 1.0f32.to_bits();
            for slot in [SLOT_4, SLOT_5, SLOT_6] {
                e.mem.set_u32(frame + slot, one);
            }
        } else {
            for (slot, offset) in [
                (SLOT_7, FIELD_C),
                (SLOT, FIELD_10),
                (SLOT_2, FIELD_14),
                (SLOT_3, FIELD_18),
                (SLOT_4, FIELD_1C),
            ] {
                let value = component_quiet(e, data.wrapping_add(offset));
                e.mem.set_u32(frame + slot, value);
            }
        }
        let data = e.mem.u32(base + FIELD_60);
        for (slot, offset) in [
            (SLOT_8, FIELD_20),
            (SLOT_9, FIELD_24),
            (SLOT_10, FIELD_28),
            (SLOT_11, FIELD_2C),
        ] {
            let value = component_quiet(e, data.wrapping_add(offset));
            e.mem.set_u32(frame + slot, value);
        }
        let fourth = component_quiet(e, frame);
        let third = component_quiet(e, data.wrapping_add(STEP_2));
        let second = component_quiet(e, data.wrapping_add(STEP_3));
        let first = component_quiet(e, data);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(param),
                0,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(fourth)
            )
        );
        for (index, slot) in [(1, SLOT), (INDEX, SLOT_8), (INDEX_2, SLOT_12)] {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_a860,
                crate::shader::effect_parameters::copy_pixel(
                    e,
                    crate::word_as(param),
                    crate::word_as(index),
                    crate::word_as(frame + slot)
                )
            );
        }
    });
    false
}

// Typed from 00c33170
pub fn initialize_setting_key(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    const P_KEY: u32 = 8;
    const U_VALUE: u32 = 4;
    const HEAP: u32 = 0x011f_6238;
    const VALUE: u8 = 0x53;
    const LIMIT: i8 = 0x53;
    if this.is_null() {
        return this;
    }
    let key = e.mem.u32(this.byte_add(P_KEY).addr());
    let key_size = if key != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(key))
        )
        .wrapping_add(1)
    } else {
        0u32
    };
    if text == 0 {
        e.mem.set_u32(this.byte_add(U_VALUE).addr(), 0);
        return this;
    }
    let text_size = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(text))
    )
    .wrapping_add(1);
    let block = e
        .call(0x00aa_3e40, &args![HEAP, text_size.wrapping_add(key_size)])
        .u32();
    if block == 0 {
        return this;
    }
    let value = block.wrapping_add(key_size);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6370,
        crate::crt::string::strcpy(e, crate::word_as(value), crate::word_as(text))
    );
    e.mem.set_u32(this.byte_add(U_VALUE).addr(), value);
    if key_size != 0 {
        let key = e.mem.u32(this.byte_add(P_KEY).addr());
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                crate::word_as(block),
                crate::word_as(key_size),
                crate::word_as(key)
            )
        );
        e.mem.set_u8(block, VALUE);
        let key = e.mem.u32(this.byte_add(P_KEY).addr());
        if i8::from_ne_bytes(e.mem.u8(key).to_ne_bytes()) == LIMIT {
            let key = e.mem.u32(this.byte_add(P_KEY).addr());
            e.call(0x00aa_4060, &args![HEAP, key]);
        }
        e.mem.set_u32(this.byte_add(P_KEY).addr(), block);
    }
    this
}

// Typed from 00d86680
pub fn read_packed_word_range(e: &mut Engine, words: Ptr, count: i32) -> u32 {
    const LIMIT: i32 = 2;
    const FIELD_1: i32 = 1;
    const FIELD_2: i32 = 2;
    let words = words.addr();
    let mut even = 0u32;
    let mut odd = 0u32;
    let mut last = 0u32;
    let mut index: i32 = 0;
    if count >= LIMIT {
        loop {
            even = component_bit_count(component_word(words, e, index)).wrapping_add(even);
            odd = component_bit_count(component_word(words, e, index + FIELD_1)).wrapping_add(odd);
            index += FIELD_2;
            if index >= count.wrapping_sub(1) {
                break;
            }
        }
    }
    if index < count {
        last = component_bit_count(component_word(words, e, index));
    }
    even.wrapping_add(odd).wrapping_add(last)
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_0740, initialize_offset(Ptr, u32)),
        entry!(0x0080_0900, update_offset(Ptr, u32)),
        entry!(0x0080_0ed0, update_set_pointer(Ptr)),
        entry!(0x0082_d150, tes_data_handler_test_get_sound(u32, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0083_d8b0, initialize(Ptr, Ptr) -> Ptr),
        entry!(0x009f_9fe0, c_enum_pins_update_interface_id(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a120, c_enum_media_types_update_interface_id(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_d270, initialize_2(Ptr, Ptr) -> Ptr),
        entry!(0x009f_ea2a, initialize_globals() -> u32),
        entry!(0x009f_ead0, query_pointer_cell(u32, Ptr) -> u32),
        entry!(0x009f_ead6, query_pointer_cell_2(u32, Ptr) -> u32),
        entry!(0x009f_eae2, query_pointer_cell_3(Ptr, Ptr) -> u32),
        entry!(0x009f_eae8, query_pointer_cell_4(Ptr, Ptr) -> u32),
        entry!(0x009f_ebd8, query_library_cell(u32, Ptr) -> u32),
        entry!(0x00a2_5e20, update_argument(u32, u32, u32, u32)),
        entry!(0x00a2_5e70, update(u32, u32, u32, u32)),
        entry!(0x00a2_5ec0, update_argument_2(u32, u32, u32, u32)),
        entry!(0x00a2_5f10, update_argument_3(u32, u32, u32, u32)),
        entry!(0x00a3_0370, ni_stream_update(Ptr, Ptr)),
        entry!(0x00a3_da20, ni_stream_update_2(Ptr, Ptr)),
        entry!(0x00a4_71d0, ni_stream_load_binary_u8(Ptr, u32, u32)),
        entry!(0x00a8_4ca0, memory_manager_deallocate(Ptr)),
        entry!(0x00aa_10b0, initialize_allocate_slot(u32, u32) -> Ptr),
        entry!(0x00aa_10f0, release(Ptr)),
        entry!(0x00aa_1110, release_2(Ptr)),
        entry!(0x00aa_1130, initialize_allocate_second_slot(u32, u32) -> Ptr),
        entry!(0x00aa_1170, release_3(Ptr)),
        entry!(0x00aa_1190, release_4(Ptr)),
        entry!(0x00aa_9a70, abstract_heap_update_free_list_remove(Ptr)),
        entry!(0x00b4_3e70, update_in_order(u32, i32, u32, u32) -> i32),
        entry!(0x00b4_5c00, update_memcpy(u32, u32) -> i32),
        entry!(0x00b4_5db0, update_in_order_2(u32) -> i32),
        entry!(0x00b4_60e0, get_limit(u32, u32, u32) -> u32),
        entry!(0x00b4_61c0, update_memcpy_2(u32, u32) -> i32),
        entry!(0x00b4_7370, update_in_order_3(u32) -> i32),
        entry!(0x00b4_7490, update_memcpy_3(u32, u32) -> i32),
        entry!(0x00b4_dca0, update_2(u32, u32, u32, u32)),
        entry!(0x00b6_01a0, remove_all_initialize_bucket_count(Ptr)),
        entry!(0x00bc_3190, bs_material_emittance_mult_controller_create_object() -> u32),
        entry!(0x00bc_31f0, bs_material_emittance_mult_controller_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00bc_33f0, bs_refraction_fire_period_controller_create_object() -> u32),
        entry!(0x00bc_3450, bs_refraction_fire_period_controller_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00bc_36a0, bs_refraction_strength_controller_create_object() -> u32),
        entry!(0x00bc_3700, bs_refraction_strength_controller_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00bc_3960, volumetric_fog_shader_property_update_shader_property_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00c0_5180, update_effect_step(Ptr, Ptr, u32)),
        entry!(0x00c0_6ee0, update_offset_2(Ptr, u32)),
        entry!(0x00c0_6f30, update_offset_3(Ptr, u32)),
        entry!(0x00c1_2480, test_record(Ptr) -> bool),
        entry!(0x00c1_6350, test_record_2(Ptr) -> bool),
        entry!(0x00c1_a5a0, tall_grass_tri_strips_update_strips_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00c1_a740, tall_grass_tri_shape_update_shape_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x00c6_5210, bs_attach_points_save_binary(Ptr, Ptr)),
        entry!(0x00ca_bf50, bhk_character_proxy_destroy(Ptr)),
        entry!(0x00cc_1520, bhk_pose_array_dtor(Ptr)),
        entry!(
            0x00cf_4bc0,
            save_binary_update_constraint_manager_get_info(Ptr, Ptr)
        ),
        entry!(0x00ec_3120, ios_base_callfns(Ptr, u32)),
        entry!(0x00ec_3a75, construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ec_3ca6, jump_to_continuation(u32, u32)),
        entry!(0x00ec_3e73,translator_guard(Ptr,Ptr,Ptr,u32)->u32),
        entry!(0x00ec_3f12,try_range(Ptr,i32,i32,Ptr,Ptr)->u32),
        entry!(0x00ec_3d9c, call_se_translator(Ptr, Ptr, Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ee_a650, ni_fixed_string_update_argument(Ptr, Ptr)),
        entry!(0x00ee_a690, ni_fixed_string_update_argument_2(Ptr, Ptr)),
        entry!(0x00ee_a6d0, ni_fixed_string_update_argument_3(Ptr, Ptr)),
        entry!(0x00ee_a710, ni_fixed_string_update_argument_4(Ptr, Ptr)),
        entry!(0x00fb_d560, initialize_globals_record()),
        entry!(0x00fb_e6e0, initialize_globals_record_2()),
        entry!(0x00fc_09a0, initialize_globals_record_3()),
        entry!(0x009f_b170, virtual_free_update_virtual_free(Ptr)),
        entry!(0x009f_bb50, e_pointer_update_enum_pins_refresh(Ptr, u32, Ptr, Ptr) -> u32),
        entry!(0x009f_bf00, e_fail_get_slot(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_c190, c_async_output_pin_update_e_pointer(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_d140, clear(Ptr)),
        entry!(0x009f_d320, destruct(Ptr)),
        entry!(0x009f_d6d0, e_pointer_update_allocator_make(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00a2_5fd0, get_step(u32) -> bool),
        entry!(0x00a3_0580, get_step_2(Ptr, Ptr) -> bool),
        entry!(0x00a6_42a0, set_at_update_allocate_node(Ptr, u32, u32)),
        entry!(0x00aa_a0e0, abstract_heap_update_in_order(u32, u32, u32)),
        entry!(0x00aa_a430, abstract_heap_update_in_order_2(u32, u32, u32) -> u32),
        entry!(0x00aa_a560, get_offset(u32, u32) -> i32),
        entry!(0x00b4_c170, update_step(u32, i32, i32, i32)),
        entry!(0x00b5_7ea0, set_at_initialize_slot(Ptr, u32, u32)),
        entry!(0x00bc_3260, interp_target_is_correct_type_get_slot(Ptr, u32) -> bool),
        entry!(0x00e6_7fd0, clear_offset(Ptr)),
        entry!(0x00e7_4f40, test_device_check(Ptr) -> bool),
        entry!(0x00e7_e8d0, release_initialize_renderer(Ptr)),
        entry!(0x00e9_1790, is_equal_test_base_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a1_e240, remove_key(Ptr, u32) -> bool),
        entry!(0x00e9_1fd0, remove_at_get_slot(Ptr, u32) -> bool),
        entry!(0x00ec_3147, ios_base_tidy(Ptr)),
        entry!(0x00ec_3564, fac_tidy()),
        entry!(0x00ec_3b0f, std_atexit(u32)),
        entry!(0x00ec_3fb3, is_exception_object_to_be_destroyed(u32) -> u32),
        entry!(0x00ec_3fda, find_and_unlink_frame(Ptr)),
        entry!(0x00ee_645a, strncnt(Ptr, i32) -> i32),
        entry!(0x0085_0030, query_make_path(Ptr, u32, u8, u32, u32) -> u32),
        entry!(0x009f_e7e0, vfw_e_wrong_state_query_set_event(Ptr, Ptr) -> u32),
        entry!(0x00a2_34c0, joystick_state_transition(Ptr, i32, i32, u32) -> u32),
        entry!(0x00a2_9470, update_default_bool(f32, u32, u32, u32, u32) -> u8),
        entry!(0x00af_4070, update_strcpy_s(Ptr, Ptr)),
        entry!(0x00c0_4e30, update_params_test_shader_param_set_pixel_constant(Ptr, u32) -> bool),
        entry!(0x00c3_3170, initialize_setting_key(Ptr, u32) -> Ptr),
        entry!(0x00d8_6680, read_packed_word_range(Ptr, i32) -> u32),
    ]
}

// Typed from 00ec3f12
/// Search backward for the requested enclosing handler. The outputs are
/// indices into the try map, and the return value points at the first entry.
pub fn try_range(
    e: &mut Engine,
    info: Ptr,
    mut depth: i32,
    state: i32,
    start: Ptr,
    end: Ptr,
) -> u32 {
    let count_at = info.addr().wrapping_add(12);
    let entries = e.mem.u32(info.addr().wrapping_add(16));
    let mut limit = e.mem.u32(count_at);
    let mut cursor = crate::word_as::<i32>(limit);
    let mut previous = limit;
    while depth >= 0 {
        if cursor == -1 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ed_1500,
                crate::crt::misc4::inconsistency(e)
            );
        }
        cursor = cursor.wrapping_sub(1);
        let offset = crate::word_as::<u32>(cursor).wrapping_mul(20);
        let item = entries.wrapping_add(offset);
        let matches =
            e.mem.i32(item.wrapping_add(4)) < state && state <= e.mem.i32(item.wrapping_add(8));
        if matches || cursor == -1 {
            limit = previous;
            previous = crate::word_as(cursor);
            depth -= 1;
        }
    }
    let first = crate::word_as::<u32>(cursor.wrapping_add(1));
    e.mem.set_u32(start.addr(), first);
    e.mem.set_u32(end.addr(), limit);
    if limit > e.mem.u32(count_at) || first > limit {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_1500,
            crate::crt::misc4::inconsistency(e)
        );
    }
    entries.wrapping_add(first.wrapping_mul(20))
}

// Typed from 00ec3e73
/// Validate the translator guard before forwarding a foreign exception.
/// The translation stops at the final transfer to a different guest stack.
pub fn translator_guard(
    e: &mut Engine,
    record: Ptr,
    guard: Ptr,
    context: Ptr,
    _unused: u32,
) -> u32 {
    let base = guard.addr();
    let cookie = e.mem.u32(base + 8) ^ base;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_408c,
        super::methods::security_check_cookie(e, cookie)
    );
    if e.mem.u32(record.addr() + 4) & 0x66 != 0 {
        e.mem.set_u32(base + 0x24, 1);
        return 1;
    }
    let frame = e.mem.u32(base + 16);
    let info = e.mem.u32(base + 12);
    let depth = e.mem.u32(base + 20);
    let marker = e.mem.u32(base + 24);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_eeb8,
        crate::crt::cxxframe::internal_cxx_frame_handler(
            e,
            record.addr(),
            frame,
            context.addr(),
            0,
            info,
            depth,
            marker,
            1
        )
    );
    if e.mem.u32(base + 0x24) == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3cdf,
            super::methods::unwind_nested_frames(e, guard, record)
        );
    }
    let continuation = e.with_stack(4, |e, local| {
        e.inline_helper().call(
            0x00ec_3d9c,
            &engine_core::args![0x123u32, local, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
        e.mem.u32(local.addr())
    });
    let sp = e.mem.u32(base + 28);
    let bp = e.mem.u32(base + 32);
    panic!("00ec3e73: resuming {continuation:08x} with ESP {sp:08x} and EBP {bp:08x} (a stack switch) is not modelled")
}
