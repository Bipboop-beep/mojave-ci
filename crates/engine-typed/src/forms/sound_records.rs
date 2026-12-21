//! Records with ten virtual entries followed by eleven sound-file components.
use super::{fields, lifecycle, methods, tesform, FAMILY};
use engine_core::{args, typed::leaf, typed_call, Engine, Ptr};

fn cast_record(e: &mut Engine, other: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, other, 0u32, 0x0118_3028u32, 0x0118_645cu32, 0u32)
    )
}

fn entry_value(e: &mut Engine, source: Ptr, index: u32) -> u32 {
    let entry = typed_call!(FAMILY, 0x0050_4e00, methods::get_shift(e, source, index));
    e.vcall(entry, 0x14, &args![]).u32()
}

fn sound_text(e: &mut Engine, component: Ptr) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, component)
    )
}

fn source_sound(e: &mut Engine, source: Ptr, index: u32) -> u32 {
    let component = typed_call!(FAMILY, 0x0050_4e20, methods::get_stride_2(e, source, index));
    sound_text(e, Ptr::new(component))
}

fn linked_form(e: &mut Engine, source: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0050_4e40, lifecycle::query_lookup_form(e, source))
}

fn tail(e: &mut Engine, source: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0050_4e60,
        fields::member_address_at_1e8(e, source)
    )
}

// Typed from 00504cc0
/// Copy the components and their strings before the fourteen-word transfer.
/// Its thirteenth word overwrites the ID just read from the resolved form.
pub fn copy_sound_record(e: &mut Engine, this: Ptr, other: u32) {
    let cast = cast_record(e, other);
    if cast == 0 {
        return;
    }
    let source = Ptr::new(cast);
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, cast)
    );
    for index in 0..10 {
        let value = entry_value(e, source, index);
        e.vcall(base + 0x24 + index * 0x20, 0x18, &args![value]);
    }
    for index in 0..11 {
        let text = Ptr::new(source_sound(e, source, index));
        let destination = Ptr::new(base + 0x164 + index * 12);
        typed_call!(
            FAMILY,
            0x0048_9100,
            lifecycle::tessoundfile_set_sound_file(e, destination, text)
        );
    }
    let id = if linked_form(e, source) == 0 {
        0
    } else {
        let form = linked_form(e, source);
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    };
    e.mem.set_u32(base + 0x218, id);
    let from = tail(e, source);
    for offset in (0..0x38).step_by(4) {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(base + 0x1e8 + offset, word);
    }
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, source)
    );
    e.call(0x004f_15a0, &args![this, kind]);
}

fn different(e: &mut Engine, a: u32, b: u32) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(e, a, b)
    ) != 0
}

// Typed from 00504e80
/// Compare sound names before virtual entry strings, then check both the
/// resolved form and the bytes that contain its original identifier.
pub fn sound_record_differs(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let cast = cast_record(e, other);
    let base = this.addr();
    if cast == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, base, cast)
        ) != 0
    {
        return true;
    }
    let source = Ptr::new(cast);
    for index in 0..11 {
        let theirs = source_sound(e, source, index);
        let ours = sound_text(e, Ptr::new(base + 0x164 + index * 12));
        if different(e, ours, theirs) {
            return true;
        }
    }
    for index in 0..10 {
        let theirs = entry_value(e, source, index);
        let ours = e.vcall(base + 0x24 + index * 0x20, 0x14, &args![]).u32();
        if different(e, ours, theirs) {
            return true;
        }
    }
    let id = e.mem.u32(base + 0x218);
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    if form != linked_form(e, source) {
        return true;
    }
    let theirs = tail(e, source);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(e, base + 0x1e8, theirs, 0x38u32)
    ) != 0
}
