//! `NiSkinInstance` (`gamebryo-033`, 11 functions; `00a86530` is already native in `scene::skin`):
//! creation, cloning, linking, post-linking, equality, streaming, and viewer strings.

use super::helpers::{
    add_ref, append_slot_viewer_text, assign_ref_counted, ni_alloc, ni_free, ni_new, release_ref,
    store_viewer_string_inline, stream_io_one, viewer_class_name, viewer_str, viewer_u32,
    NI_SPRINTF,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SKIN_INSTANCE_RTTI: u32 = 0x011f_5b2c;
const NI_SKIN_INSTANCE_VTABLE: u32 = 0x0106_9b14;
const NI_SKIN_INSTANCE_SIZE: u32 = 0x34;

const FIELD_SKIN_DATA: u32 = 0x08;
const FIELD_SKIN_PARTITION: u32 = 0x0c;
const FIELD_ROOT_PARENT: u32 = 0x10;
const FIELD_BONES: u32 = 0x14;
const FIELD_FRAME_ID: u32 = 0x18;

const DATA_PARTITION: u32 = 0x08;
const DATA_BONES: u32 = 0x44;
const OBJECT_NAME: u32 = 0x08;
const PARTITION_COUNT: u32 = 0x08;

const STREAM_VERSION: u32 = 0xd8;
const VERSION_10_1_0_101: u32 = 0x0a01_0065;

const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const GET_VIEWER_STRINGS_SLOT: u32 = 0x60;
const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;

const SPRINTF: u32 = 0x00ec_623a;
const COMPARE_NAMES: u32 = 0x00a8_6280;
const LABEL_ROOT_PARENT: u32 = 0x0109_e6e0;
const LABEL_HARDWARE_PARTITIONS: u32 = 0x0109_e6cc;
const LABEL_BONE_COUNT: u32 = 0x0109_e6c0;
const FORMAT_BONE: u32 = 0x0103_b570;
const FORMAT_INDEX: u32 = 0x0109_e6b8;
const NO_NAME: u32 = 0x0109_e6ac;

fn construct_skin_instance(e: &mut Engine, object: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_SKIN_INSTANCE_VTABLE);
    for offset in [8u32, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x30] {
        e.mem.set_u32(object + offset, 0);
    }
    e.mem.set_u32(object + FIELD_FRAME_ID, u32::MAX);
}

fn linked(e: &mut Engine, stream: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    )
}

fn cloned(e: &mut Engine, cloning: Ptr, key: u32, out: u32) -> bool {
    let map = e.mem.u32(cloning.addr());
    engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(key), crate::word_as(out)); registers map, key, out).bool()
}

// Typed from 00a862d0
pub fn any_bone_cloned(e: &mut Engine, this: Ptr, cloning: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, out| {
        let root = e.mem.u32(base + FIELD_ROOT_PARENT);
        if cloned(e, cloning, root, out.addr()) {
            return true;
        }
        let count = e.mem.u32(e.mem.u32(base + FIELD_SKIN_DATA) + DATA_BONES);
        for index in 0..count {
            let bone = e
                .mem
                .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4));
            if cloned(e, cloning, bone, out.addr()) {
                return true;
            }
        }
        false
    })
}

// Typed from 00a86340
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_10_1_0_101 {
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
    }
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_4670,
        super::stream::read_multiple_link_ids(e, stream.cast())
    );
}

// Typed from 00a86380
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let data = linked(e, stream);
    assign_ref_counted(e, base + FIELD_SKIN_DATA, data);
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_10_1_0_101 {
        let partition = linked(e, stream);
        assign_ref_counted(e, base + FIELD_SKIN_PARTITION, partition);
    }
    let root = linked(e, stream);
    e.mem.set_u32(base + FIELD_ROOT_PARENT, root);
    let count = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    let bones = ni_alloc(e, count.wrapping_mul(4));
    e.mem.set_u32(base + FIELD_BONES, bones);
    for index in 0..count {
        let bone = linked(e, stream);
        let bones = e.mem.u32(base + FIELD_BONES);
        e.mem.set_u32(bones.wrapping_add(index * 4), bone);
    }
}

// Typed from 00a86460
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let base = this.addr();
    let data = e.mem.u32(base + FIELD_SKIN_DATA);
    e.vcall(data, REGISTER_STREAMABLES_SLOT, &args![stream]);
    let partition = e.mem.u32(base + FIELD_SKIN_PARTITION);
    if partition != 0 {
        e.vcall(partition, REGISTER_STREAMABLES_SLOT, &args![stream]);
    }
    let root = e.mem.u32(base + FIELD_ROOT_PARENT);
    e.vcall(root, REGISTER_STREAMABLES_SLOT, &args![stream]);
    let bones = e.mem.u32(e.mem.u32(base + FIELD_SKIN_DATA) + DATA_BONES);
    for index in 0..bones {
        let bone = e
            .mem
            .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4));
        e.vcall(bone, REGISTER_STREAMABLES_SLOT, &args![stream]);
    }
    true
}

// Typed from 00a864d0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    let data = e.mem.u32(a + FIELD_SKIN_DATA);
    let their_data = e.mem.u32(b + FIELD_SKIN_DATA);
    if !e.vcall(data, IS_EQUAL_SLOT, &args![their_data]).bool() {
        return false;
    }
    let partition = e.mem.u32(a + FIELD_SKIN_PARTITION);
    if partition != 0 {
        let theirs = e.mem.u32(b + FIELD_SKIN_PARTITION);
        if !e.vcall(partition, IS_EQUAL_SLOT, &args![theirs]).bool() {
            return false;
        }
    }
    e.mem.u32(a + FIELD_SKIN_PARTITION) != 0 || e.mem.u32(b + FIELD_SKIN_PARTITION) == 0
}

// Typed from 00a86660
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    let base = this.addr();
    let target = clone.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this, clone, cloning)
    );
    for offset in [FIELD_SKIN_DATA, FIELD_SKIN_PARTITION] {
        let old = e.mem.u32(target + offset);
        if old == e.mem.u32(base + offset) {
            continue;
        }
        if old != 0 {
            release_ref(e, old);
        }
        let value = e.mem.u32(base + offset);
        e.mem.set_u32(target + offset, value);
        if value != 0 {
            add_ref(e, value);
        }
    }
}

// Typed from 00a866f0
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, NI_SKIN_INSTANCE_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    construct_skin_instance(e, object);
    Ptr::new(object)
}

// Typed from 00a86740
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_10_1_0_101 {
        return;
    }
    let data = e.mem.u32(base + FIELD_SKIN_DATA);
    if data == 0 {
        return;
    }
    let partition = e.mem.u32(data + DATA_PARTITION);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            Ptr::new(base + FIELD_SKIN_PARTITION),
            Ptr::new(partition)
        )
    );
    let data = e.mem.u32(base + FIELD_SKIN_DATA);
    let partition = e.mem.u32(data + DATA_PARTITION);
    if partition != 0 {
        release_ref(e, partition);
        e.mem.set_u32(data + DATA_PARTITION, 0);
    }
}

// Typed from 00a867a0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    for field in [FIELD_SKIN_DATA, FIELD_SKIN_PARTITION, FIELD_ROOT_PARENT] {
        let object = e.mem.u32(base + field);
        e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![object]);
    }
    let bones = e.mem.u32(e.mem.u32(base + FIELD_SKIN_DATA) + DATA_BONES);
    e.with_stack(8, |e, frame| {
        let (count, sizes) = (frame.addr(), frame.addr() + 4);
        e.mem.set_u32(count, bones);
        stream_io_one(e, stream, true, count, 4, sizes, 4);
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            let bone = e
                .mem
                .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4));
            e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![bone]);
            index += 1;
        }
    });
}

// Typed from 00a86830
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let base = this.addr();
    if !typed_call!(
        super::FAMILY,
        0x00a8_62d0,
        any_bone_cloned(e, this, cloning)
    ) {
        return this;
    }
    let clone = ni_new(e, NI_SKIN_INSTANCE_SIZE);
    if clone != 0 {
        construct_skin_instance(e, clone);
    }
    typed_call!(
        super::FAMILY,
        0x00a8_6660,
        copy_members(e, this, Ptr::new(clone), cloning)
    );
    e.with_stack(4, |e, out| {
        let out = out.addr();
        let root = e.mem.u32(base + FIELD_ROOT_PARENT);
        let root = if cloned(e, cloning, root, out) {
            e.mem.u32(out)
        } else {
            e.mem.u32(base + FIELD_ROOT_PARENT)
        };
        e.mem.set_u32(clone.wrapping_add(FIELD_ROOT_PARENT), root);
        let count = e.mem.u32(e.mem.u32(base + FIELD_SKIN_DATA) + DATA_BONES);
        let bones = ni_alloc(e, count.wrapping_mul(4));
        e.mem.set_u32(clone.wrapping_add(FIELD_BONES), bones);
        for index in 0..count {
            let bone = e
                .mem
                .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4));
            let bone = if cloned(e, cloning, bone, out) {
                e.mem.u32(out)
            } else {
                e.mem
                    .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4))
            };
            let bones = e.mem.u32(clone.wrapping_add(FIELD_BONES));
            e.mem.set_u32(bones.wrapping_add(index * 4), bone);
        }
    });
    Ptr::new(clone)
}

// Typed from 00a86920
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    let strings_addr = strings.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    e.with_stack(0x404, |e, frame| {
        let slot = frame.addr();
        let index_text = slot + 0x0c;
        let bone_text = slot + 0x18;
        let class_name = e.global::<u32>(NI_SKIN_INSTANCE_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let root = e.mem.u32(base + FIELD_ROOT_PARENT);
        if root != 0 {
            let name = e.mem.u32(root + OBJECT_NAME);
            let text = viewer_str(e, LABEL_ROOT_PARENT, Ptr::new(name));
            append_slot_viewer_text(e, strings, slot, text);
        }
        let data = e.mem.u32(base + FIELD_SKIN_DATA);
        if data == 0 {
            return;
        }
        let partition = e.mem.u32(base + FIELD_SKIN_PARTITION);
        let partitions = if partition != 0 {
            e.mem.u32(partition + PARTITION_COUNT)
        } else {
            0
        };
        let text = viewer_u32(e, LABEL_HARDWARE_PARTITIONS, partitions);
        append_slot_viewer_text(e, strings, slot, text);
        let bones = e.mem.u32(data + DATA_BONES);
        let text = viewer_u32(e, LABEL_BONE_COUNT, bones);
        append_slot_viewer_text(e, strings, slot, text);
        let names = ni_alloc(e, bones.wrapping_mul(4));
        for index in 0..bones {
            let bone = e
                .mem
                .u32(e.mem.u32(base + FIELD_BONES).wrapping_add(index * 4));
            let name = e.mem.u32(bone + OBJECT_NAME);
            e.call(SPRINTF, &args![bone_text, FORMAT_BONE, name, bone]);
            let text = e.mem.cstr(bone_text);
            let len = u32::try_from(text.len()).unwrap_or(u32::MAX - 1) + 1;
            let copy = ni_alloc(e, len);
            e.mem.set_u32(names.wrapping_add(index * 4), copy);
            e.mem.set_cstr(copy, &text);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6f20,
            crate::crt::sort::qsort(e, names, bones, 4, COMPARE_NAMES)
        );
        for index in 0..bones {
            e.call(NI_SPRINTF, &args![index_text, 10u32, FORMAT_INDEX, index]);
            let mut name = e.mem.u32(names.wrapping_add(index * 4));
            if name == 0 {
                name = NO_NAME;
            }
            let text = viewer_str(e, index_text, Ptr::new(name));
            store_viewer_string_inline(e, strings_addr, text);
        }
        for index in 0..bones {
            let copy = e.mem.u32(names.wrapping_add(index * 4));
            ni_free(e, copy);
        }
        ni_free(e, names);
        let partition = e.mem.u32(base + FIELD_SKIN_PARTITION);
        e.vcall(partition, GET_VIEWER_STRINGS_SLOT, &args![strings]);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_62d0, any_bone_cloned(Ptr, Ptr) -> bool),
        entry!(0x00a8_6340, load_binary(Ptr, Ptr)),
        entry!(0x00a8_6380, link_object(Ptr, Ptr)),
        entry!(0x00a8_6460, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a8_64d0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_6660, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a8_66f0, create_object() -> Ptr),
        entry!(0x00a8_6740, post_link_object(Ptr, Ptr)),
        entry!(0x00a8_67a0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_6830, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_6920, get_viewer_strings(Ptr, Ptr)),
    ]
}
