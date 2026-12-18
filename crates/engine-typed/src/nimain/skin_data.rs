//! `NiSkinData` (`gamebryo-033`, 9 functions):
//! creation, linking, equality, binary streaming, point-set reallocation, bone-bound
//! computation, and teardown.

use super::helpers::{copy_words, ni_new, ni_sized_delete, release_ref, stream_io_one};
use super::{object, transform};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SKIN_DATA_RTTI: u32 = 0x011f_5b24;
const NI_SKIN_DATA_VTABLE: u32 = 0x0109_e574;
const NI_SKIN_DATA_SIZE: u32 = 0x48;

const FIELD_PARTITION: u32 = 0x08;
const FIELD_ROOT_TO_SKIN: u32 = 0x0c;
const FIELD_BONE_DATA: u32 = 0x40;
const FIELD_BONES: u32 = 0x44;

const BONE_DATA_SIZE: u32 = 0x4c;
const BONE_BOUND: u32 = 0x34;
const BONE_VERTEX_DATA: u32 = 0x44;
const BONE_VERTICES: u32 = 0x48;
const BONE_DATA_CONSTRUCT: u32 = 0x00a8_4c90;

const POINT3_SIZE: u32 = 12;
const POINT3_WORDS: u32 = 3;

/// Overridable `MemoryManager` singleton and allocator/deallocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

const STREAM_FILE_NAME: u32 = 0x08;
const STREAM_VERSION: u32 = 0xd8;
const STREAM_USER_VERSION: u32 = 0xdc;
const STREAM_CREATOR: u32 = 0xe0;
const STREAM_FLAG_3B8: u32 = 0x3b8;
const VERSION_4_0_0_1: u32 = 0x0400_0001;
const VERSION_4_1_0_9: u32 = 0x0401_0009;
const VERSION_4_1_0_13: u32 = 0x0401_000d;
const VERSION_10_1_0_101: u32 = 0x0a01_0065;

const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_SET_LAST_ERROR: u32 = 0x00a6_32e0;
const SPHERE_LOAD_BINARY: u32 = 0x00a6_9ac0;
const SPHERE_SAVE_BINARY: u32 = 0x00eb_5410;
const SPRINTF: u32 = 0x00ec_623a;

const EXPECTED_CREATOR: u32 = 0x0109_e680;
const WARNING_WITH_FILE: u32 = 0x0109_e644;
const WARNING: u32 = 0x0109_e60c;
const WARNING_TITLE: u32 = 0x0109_e600;
const MESSAGE_CALLBACK: u32 = 0x011a_c2ac;

fn stream_read(e: &mut Engine, stream: Ptr, buffer: u32, bytes: u32, element_size: u32) {
    e.with_stack(4, |e, sizes| {
        stream_io_one(e, stream, false, buffer, bytes, sizes.addr(), element_size);
    });
}

fn stream_write(e: &mut Engine, stream: Ptr, buffer: u32, bytes: u32, element_size: u32) {
    e.with_stack(4, |e, sizes| {
        stream_io_one(e, stream, true, buffer, bytes, sizes.addr(), element_size);
    });
}

fn allocate_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.checked_mul(size).unwrap_or(u32::MAX);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32()
}

// Typed from 00a84ce0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let version = e.mem.u32(stream.addr() + STREAM_VERSION);
    if (VERSION_4_0_0_1..VERSION_10_1_0_101).contains(&version) {
        let partition = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(this.addr() + FIELD_PARTITION),
                Ptr::new(partition)
            )
        );
    }
}

// Typed from 00a84d20
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SKIN_DATA_RTTI)
}

// Typed from 00a84d30
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, NI_SKIN_DATA_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_SKIN_DATA_VTABLE);
    e.mem.set_u32(object + FIELD_PARTITION, 0);
    e.mem.set_u32(object + FIELD_BONE_DATA, 0);
    Ptr::new(object)
}

// Typed from 00a84d70
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    if typed_call!(
        super::FAMILY,
        0x00a8_6c30,
        transform::not_equal(
            e,
            Ptr::new(a + FIELD_ROOT_TO_SKIN),
            Ptr::new(b + FIELD_ROOT_TO_SKIN)
        )
    ) {
        return false;
    }
    let bones = e.mem.u32(a + FIELD_BONES);
    if bones != e.mem.u32(b + FIELD_BONES) {
        return false;
    }
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < bones {
        let mine = e.mem.u32(a + FIELD_BONE_DATA).wrapping_add(offset);
        let theirs = e.mem.u32(b + FIELD_BONE_DATA).wrapping_add(offset);
        if typed_call!(
            super::FAMILY,
            0x00a8_6c30,
            transform::not_equal(e, Ptr::new(mine), Ptr::new(theirs))
        ) {
            return false;
        }
        let bound_differs = typed_call!(
            crate::geometry::FAMILY,
            0x00a9_26b0,
            crate::geometry::vectors::unequal(
                e,
                Ptr::new(mine + BONE_BOUND),
                Ptr::new(theirs + BONE_BOUND)
            )
        );
        if bound_differs.to_le_bytes()[0] != 0 {
            return false;
        }
        let vertices = e.mem.u16(mine + BONE_VERTICES);
        if vertices != e.mem.u16(theirs + BONE_VERTICES) {
            return false;
        }
        let my_data = e.mem.u32(mine + BONE_VERTEX_DATA);
        let their_data = e.mem.u32(theirs + BONE_VERTEX_DATA);
        for vertex in 0..u32::from(vertices) {
            let at = vertex * 8;
            if e.mem.u16(my_data.wrapping_add(at)) != e.mem.u16(their_data.wrapping_add(at)) {
                return false;
            }
            let my_weight = x87_load32(e.mem.u32(my_data.wrapping_add(at + 4)));
            let their_weight = x87_load32(e.mem.u32(their_data.wrapping_add(at + 4)));
            if their_weight != my_weight {
                return false;
            }
        }
        index += 1;
        offset = offset.wrapping_add(BONE_DATA_SIZE);
    }
    true
}

// Typed from 00a84e70
pub fn point3_set_realloc(e: &mut Engine, this: Ptr, size: u32) {
    let set = this.addr();
    if size == e.mem.u32(set + 4) {
        return;
    }
    let array = if size != 0 {
        let array = allocate_array(e, size, POINT3_SIZE);
        let mut index = 0u32;
        while index < e.mem.u32(set + 8) {
            let from = e.mem.u32(set).wrapping_add(index.wrapping_mul(POINT3_SIZE));
            copy_words(
                e,
                array.wrapping_add(index.wrapping_mul(POINT3_SIZE)),
                from,
                POINT3_WORDS,
            );
            index += 1;
        }
        array
    } else {
        0
    };
    let old = e.mem.u32(set);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(set, array);
    e.mem.set_u32(set + 4, size);
}

// Typed from 00a84ef0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_SKIN_DATA_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_4ca0,
        crate::dispatch::object_callbacks::memory_manager_deallocate(e, this)
    );
    let bones = e.mem.u32(base + FIELD_BONE_DATA);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, bones]);
    let partition = e.mem.u32(base + FIELD_PARTITION);
    if partition != 0 {
        release_ref(e, partition);
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, base, NI_SKIN_DATA_SIZE);
    }
    this
}

// Typed from 00a84f50
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let file = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a8_6c80,
        transform::load_binary(e, Ptr::new(base + FIELD_ROOT_TO_SKIN), stream)
    );
    stream_read(e, stream, base + FIELD_BONES, 4, 4);
    let count = e.mem.u32(base + FIELD_BONES);
    let block = allocate_array(e, count, BONE_DATA_SIZE);
    let bones = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                block,
                BONE_DATA_SIZE,
                i32::from_ne_bytes(count.to_ne_bytes()),
                BONE_DATA_CONSTRUCT
            )
        );
        block
    } else {
        0
    };
    e.mem.set_u32(base + FIELD_BONE_DATA, bones);
    let version = e.mem.u32(file + STREAM_VERSION);
    if (VERSION_4_0_0_1..VERSION_10_1_0_101).contains(&version) {
        e.call(STREAM_READ_LINK_ID, &args![stream]);
    }
    e.with_stack(0x208, |e, locals| {
        let weights = locals.addr();
        let dropped = locals.addr() + 1;
        let message = locals.addr() + 8;
        if e.mem.u32(file + STREAM_VERSION) >= VERSION_4_1_0_13 {
            stream_read(e, stream, weights, 1, 1);
        } else {
            e.mem.set_u8(weights, 1);
        }
        if e.mem.u32(file + STREAM_USER_VERSION) < 0x0b
            && e.mem.u32(file + STREAM_FLAG_3B8) == 0
            && e.mem.u32(base + FIELD_BONES) != 0
            && typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, file + STREAM_CREATOR, EXPECTED_CREATOR)
            ) != 0
        {
            e.call(STREAM_SET_LAST_ERROR, &args![stream, 3u32]);
            if e.mem.u8(file + STREAM_FILE_NAME) != 0 {
                e.call(
                    SPRINTF,
                    &args![
                        message,
                        WARNING_WITH_FILE,
                        file + STREAM_FILE_NAME,
                        file + STREAM_CREATOR
                    ],
                );
            } else {
                e.call(SPRINTF, &args![message, WARNING, file + STREAM_CREATOR]);
            }
            let callback = e.global::<u32>(MESSAGE_CALLBACK);
            if callback != 0 {
                e.call(callback, &args![message, WARNING_TITLE, 0u32]);
            }
        }
        let mut index = 0u32;
        while index < e.mem.u32(base + FIELD_BONES) {
            let bone = e
                .mem
                .u32(base + FIELD_BONE_DATA)
                .wrapping_add(index.wrapping_mul(BONE_DATA_SIZE));
            typed_call!(
                super::FAMILY,
                0x00a8_6c80,
                transform::load_binary(e, Ptr::new(bone), stream)
            );
            e.call(SPHERE_LOAD_BINARY, &args![bone + BONE_BOUND, stream]);
            stream_read(e, stream, bone + BONE_VERTICES, 2, 2);
            if e.mem.u8(weights) != 0 {
                let verts = u32::from(e.mem.u16(bone + BONE_VERTICES));
                let data = allocate_array(e, verts, 8);
                if data != 0 {
                    for vert in 0..verts {
                        e.mem.set_u16(data.wrapping_add(vert * 8), 0);
                    }
                }
                e.mem.set_u32(bone + BONE_VERTEX_DATA, data);
                let mut vert = 0u32;
                while vert < u32::from(e.mem.u16(bone + BONE_VERTICES)) {
                    let entry = e.mem.u32(bone + BONE_VERTEX_DATA).wrapping_add(vert * 8);
                    stream_read(e, stream, entry, 2, 2);
                    stream_read(e, stream, entry + 4, 4, 4);
                    vert += 1;
                }
            } else {
                e.mem.set_u32(bone + BONE_VERTEX_DATA, 0);
            }
            index += 1;
        }
        if e.mem.u32(file + STREAM_VERSION) == VERSION_4_1_0_9 {
            stream_read(e, stream, dropped, 1, 1);
        }
    });
}

// Typed from 00a85250
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_6cd0,
        crate::geometry::nimain_objects::transform_save(
            e,
            Ptr::new(base + FIELD_ROOT_TO_SKIN),
            stream
        )
    );
    stream_write(e, stream, base + FIELD_BONES, 4, 4);
    let weighted = e.with_stack(4, |e, flag| {
        let first = e.mem.u32(base + FIELD_BONE_DATA);
        let set = e.mem.u32(first + BONE_VERTEX_DATA) != 0;
        e.mem.set_u32(flag.addr(), stream.addr());
        e.mem.set_u8(flag.addr(), u8::from(set));
        stream_write(e, stream, flag.addr(), 1, 1);
        e.mem.u8(flag.addr()) != 0
    });
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < e.mem.u32(base + FIELD_BONES) {
        let bone = e.mem.u32(base + FIELD_BONE_DATA).wrapping_add(offset);
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_6cd0,
            crate::geometry::nimain_objects::transform_save(e, Ptr::new(bone), stream)
        );
        e.call(SPHERE_SAVE_BINARY, &args![bone + BONE_BOUND, stream]);
        stream_write(e, stream, bone + BONE_VERTICES, 2, 2);
        if weighted {
            let mut vertex = 0u32;
            while vertex < u32::from(e.mem.u16(bone + BONE_VERTICES)) {
                let at = e.mem.u32(bone + BONE_VERTEX_DATA).wrapping_add(vertex * 8);
                stream_write(e, stream, at, 2, 2);
                stream_write(e, stream, at + 4, 4, 4);
                vertex += 1;
            }
        }
        index += 1;
        offset = offset.wrapping_add(BONE_DATA_SIZE);
    }
}

// Typed from 00a853c0
pub fn compute_bone_bounds(e: &mut Engine, this: Ptr, positions: Ptr) {
    let base = this.addr();
    let array = e.with_stack(0x0c, |e, points| {
        let set = points.addr();
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < e.mem.u32(base + FIELD_BONES) {
            let mut count = 0u32;
            let mut vertex = 0u32;
            while vertex
                < u32::from(
                    e.mem
                        .u16(e.mem.u32(base + FIELD_BONE_DATA) + offset + BONE_VERTICES),
                )
            {
                let bone = e.mem.u32(base + FIELD_BONE_DATA).wrapping_add(offset);
                let data = e.mem.u32(bone + BONE_VERTEX_DATA);
                let which = u32::from(e.mem.u16(data.wrapping_add(vertex * 8)));
                let from = positions
                    .addr()
                    .wrapping_add(which.wrapping_mul(POINT3_SIZE));
                let capacity = e.mem.u32(set + 4);
                if count == capacity {
                    let size = if capacity != 0 {
                        capacity.wrapping_mul(2)
                    } else {
                        1
                    };
                    typed_call!(
                        super::FAMILY,
                        0x00a8_4e70,
                        point3_set_realloc(e, points, size)
                    );
                    count = e.mem.u32(set + 8);
                }
                let to = e.mem.u32(set).wrapping_add(count.wrapping_mul(POINT3_SIZE));
                copy_words(e, to, from, POINT3_WORDS);
                count += 1;
                vertex += 1;
                e.mem.set_u32(set + 8, count);
            }
            let array = e.mem.u32(set);
            let bone = e.mem.u32(base + FIELD_BONE_DATA).wrapping_add(offset);
            typed_call!(
                crate::geometry::FAMILY,
                0x00a7_ee30,
                crate::geometry::bound::compute_from_data(
                    e,
                    Ptr::new(bone + BONE_BOUND),
                    i32::from_ne_bytes(count.to_ne_bytes()),
                    Ptr::new(array)
                )
            );
            let bone = e.mem.u32(base + FIELD_BONE_DATA).wrapping_add(offset);
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_fdd0,
                crate::culling::update::bound_update(
                    e,
                    Ptr::new(bone + BONE_BOUND),
                    Ptr::new(bone + BONE_BOUND),
                    Ptr::new(bone)
                )
            );
            e.mem.set_u32(set + 8, 0);
            index += 1;
            offset = offset.wrapping_add(BONE_DATA_SIZE);
        }
        e.mem.u32(set)
    });
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, array]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_4ce0, link_object(Ptr, Ptr)),
        entry!(0x00a8_4d20, get_rtti() -> Ptr),
        entry!(0x00a8_4d30, create_object() -> Ptr),
        entry!(0x00a8_4d70, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_4e70, point3_set_realloc(Ptr, u32)),
        entry!(0x00a8_4ef0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_4f50, load_binary(Ptr, Ptr)),
        entry!(0x00a8_5250, save_binary(Ptr, Ptr)),
        entry!(0x00a8_53c0, compute_bone_bounds(Ptr, Ptr)),
    ]
}
