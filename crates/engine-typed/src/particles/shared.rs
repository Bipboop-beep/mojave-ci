//! Steps several class functions of this family share: appending to a viewer-string array, one read
//! or write through an `NiStream`'s binary stream, a word copy, and the field-to-system transform
//! the field modifiers build.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiStream`'s input stream (+0x24c) and output stream (+0x250), a binary stream's position (+4),
/// its read function (+8) and its write function (+0xc).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x04;
const BINARY_STREAM_READ: u32 = 0x08;
const BINARY_STREAM_WRITE: u32 = 0x0c;
/// The viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const STRINGS_GROW: u32 = 0x0096_ad30;

/// Appends `text` to the viewer-string array (the inlined `Add`): grown to size plus step when the
/// 16-bit size (+0xa) has reached the capacity (+8), then stored at the old size through a stack
/// word.
pub(super) fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

/// One read through the stream's read function into `buffer`: the word at `slot` set to
/// `component` and passed as the component size; the position advances by the bytes read.
pub(super) fn stream_read(
    e: &mut Engine,
    stream: u32,
    buffer: u32,
    size: u32,
    component: u32,
    slot: u32,
) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// One write through the stream's output: `size` bytes from `source`, the count word at `count`
/// set to `size` first; the result is added to the output's position.
pub(super) fn stream_write(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(count, size);
    let put = e
        .call(write, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(put),
    );
}

/// The field modifier's target system (+0x10) and field object (+0x18), an `NiAVObject`'s world
/// transform (+0x68), `NiTransform::Invert` (`004b4880`) and the transform product (`0062c250`).
const FIELD_TARGET: u32 = 0x10;
const FIELD_OBJECT: u32 = 0x18;
const WORLD: u32 = 0x68;

/// The field object's transform in the particle system's space, as the field modifiers build it:
/// the field object's world copied to `field`, the system's to `system`, the system's inverted into
/// `inverse` and the product `inverse * field` written over `system`.
pub(super) fn field_in_system_space(
    e: &mut Engine,
    this: u32,
    field: u32,
    system: u32,
    inverse: u32,
) {
    let field_object = e.mem.u32(this.wrapping_add(FIELD_OBJECT));
    copy_words(e, field, field_object.wrapping_add(WORLD), 13);
    let target = e.mem.u32(this.wrapping_add(FIELD_TARGET));
    copy_words(e, system, target.wrapping_add(WORLD), 13);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4880,
        crate::dispatch::math::invert_non_uniform(
            e,
            crate::word_as(system),
            crate::word_as(inverse)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0062_c250,
        crate::dispatch::math::compose(
            e,
            crate::word_as(inverse),
            crate::word_as(system),
            crate::word_as(field)
        )
    );
}

/// `words` words from `from` to `to`.
pub(super) fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), value);
    }
}

/// Three 32-bit words copied from global `source` to `to`.
pub(super) fn copy_global_point3(e: &mut Engine, to: u32, source: u32) {
    for i in 0..3 {
        let value = e.global::<u32>(source.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), value);
    }
}

/// Reads three 32-bit words (`NiPoint3`) from `addr`.
pub(super) fn read_point(e: &Engine, addr: u32) -> [u32; 3] {
    [
        e.mem.u32(addr),
        e.mem.u32(addr.wrapping_add(4)),
        e.mem.u32(addr.wrapping_add(8)),
    ]
}

/// Writes three 32-bit words (`NiPoint3`) to `addr`.
pub(super) fn write_point(e: &mut Engine, addr: u32, words: [u32; 3]) {
    e.mem.set_u32(addr, words[0]);
    e.mem.set_u32(addr.wrapping_add(4), words[1]);
    e.mem.set_u32(addr.wrapping_add(8), words[2]);
}

/// Compares two optional `NiObject` pointers: equal when both are null, or both are non-null and
/// `ours`'s `IsEqual` (vtable `+0x5c`) returns true for `theirs`.
pub(super) fn same_optional_object(e: &mut Engine, ours: u32, theirs: u32) -> bool {
    if ours != 0 {
        if theirs == 0 {
            return false;
        }
        return e.vcall(ours, 0x5c, &args![theirs]).bool();
    }
    theirs == 0
}

/// Appends the class heading from the `NiRTTI` record at `rtti` to `strings`.
pub(super) fn push_viewer_class_name(e: &mut Engine, strings: Ptr, rtti: u32) {
    let name = e.global::<u32>(rtti);
    let text = crate::nimain::helpers::viewer_class_name(e, Ptr::new(name));
    push_viewer_string(e, strings, text);
}

/// Walks `object`'s inlined `NiRTTI` chain (vtable +8, base at +4) to test whether it inherits
/// from `target_rtti`.
pub(super) fn rtti_inherits(e: &mut Engine, object: u32, target_rtti: u32) -> bool {
    let mut record = e.vcall(object, 8, &args![]).u32();
    while record != 0 {
        if record == target_rtti {
            return true;
        }
        record = e.mem.u32(record.wrapping_add(4));
    }
    false
}

/// `NiStream` file version (+0xd8), fixed-string threshold (`20.1.0.1`), and fixed-string loaders.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_FIXED_STRINGS: u32 = 0x1401_0001;
const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const LOAD_CSTRING_AS_FIXED_STRING: u32 = 0x00a6_4ea0;

/// Loads an `NiFixedString` at `field` from `stream` (C string before version 20.1.0.1, fixed
/// string from it onward).
pub(super) fn load_fixed_string(e: &mut Engine, stream: u32, field: u32) {
    let version = e.mem.u32(stream.wrapping_add(STREAM_VERSION));
    let loader = if version < VERSION_FIXED_STRINGS {
        LOAD_CSTRING_AS_FIXED_STRING
    } else {
        LOAD_FIXED_STRING
    };
    e.call(loader, &args![stream, field]);
}

/// Verifies `target` is an `NiParticleSystem` (`modifier_ctlr::interp_target_is_correct_type`)
/// whose modifier matching `this + 0x38` inherits from `modifier_rtti`.
pub(super) fn interp_target_modifier_is(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    modifier_rtti: u32,
) -> bool {
    const MODIFIER_NAME_OFFSET: u32 = 0x38;
    if !engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1530,
        super::modifier_ctlr::interp_target_is_correct_type(e, this, target)
    ) {
        return false;
    }
    let name = this.addr().wrapping_add(MODIFIER_NAME_OFFSET);
    let modifier = engine_core::typed_call!(
        super::FAMILY,
        0x00c1_b0f0,
        super::particle_system::find_modifier_by_name(e, target.cast(), Ptr::new(name))
    );
    if modifier == 0 {
        return false;
    }
    rtti_inherits(e, modifier, modifier_rtti)
}

/// Shared scalar deleting destructor body for `NiPSysModifier` subclasses that have no extra
/// owned resources: runs `NiPSysModifier`'s destructor body (`00c31750`) and sized-deletes `size`
/// bytes when bit 0 of `flags` is set.
pub(super) fn modifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    size: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1750,
        super::modifier_base::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        crate::nimain::helpers::ni_sized_delete(e, this.addr(), size);
    }
    this
}
