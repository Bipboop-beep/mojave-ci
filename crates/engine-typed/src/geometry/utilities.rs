//! Scene-tree lookup, texture visitors and camera transforms.
use super::FAMILY;
use crate::culling::layout::NiAVObject;
use engine_core::prelude::*;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_NODE_RTTI: u32 = 0x011f_4428;
const AV_OBJECT_FLAGS: u32 = 0x30;
const SET_FLAG: u32 = 0x2000;
const CHILDREN_SIZE: u32 = 0xa6;
const STRSTR: u32 = 0x00ec_7750;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_NONE: u32 = 0x0109_b220;
const NAME_SEPARATOR: u32 = 0x010c_21e0;
const NI_CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
const NI_FLIP_CONTROLLER_RTTI: u32 = 0x011f_3fd4;
const NI_SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;
const NI_TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const TWO: u32 = 0x0101_1590;
const CHILDREN_BASE: u32 = 0xa0;
const REFLECT_FRAME: u32 = 0x1b0;

fn release_name(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(FIXED_STRING_NONE) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

// Typed from 00c4b310
pub fn lookup_text(e: &mut Engine, object: Ptr, name: Ptr, also_object: bool) -> u32 {
    if object.is_null() || name.is_null() {
        return 0;
    }
    let controller = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(object),
            crate::word_as(NI_CONTROLLER_MANAGER_RTTI)
        )
    )
    .addr();
    e.with_stack(4, |e, handle_slot| {
        let handle = if name.is_null() {
            e.global::<u32>(FIXED_STRING_NONE)
        } else {
            e.call(FIXED_STRING_CREATE, &args![name]).u32()
        };
        e.mem.set_u32(handle_slot.addr(), handle);
        if controller != 0 {
            let owner = e.mem.u32(controller.wrapping_add(0x78));
            let found = e.vcall(owner, 0x8c, &args![handle_slot]).u32();
            if found != 0 {
                let handle = e.mem.u32(handle_slot.addr());
                release_name(e, handle);
                return found;
            }
        }
        let found = if also_object {
            e.vcall(object.addr(), 0x9c, &args![handle_slot]).u32()
        } else {
            0
        };
        let handle = e.mem.u32(handle_slot.addr());
        release_name(e, handle);
        found
    })
}

// Typed from 00c4b220
pub fn mark_tree(e: &mut Engine, object: Ptr) {
    let object = object.addr();
    if object != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0054_6780, crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(e, crate::word_as(object), crate::word_as(1u32)); words object, 1u32);
        let flags = e.mem.u32(object.wrapping_add(AV_OBJECT_FLAGS)) | SET_FLAG;
        e.mem.set_u32(object.wrapping_add(AV_OBJECT_FLAGS), flags);
    }
    let node = if object == 0 {
        0
    } else {
        let mut rtti = e.vcall(object, 0x8, &args![]).u32();
        let mut is_node = false;
        while rtti != 0 {
            if rtti == NI_NODE_RTTI {
                is_node = true;
                break;
            }
            rtti = e.mem.u32(rtti.wrapping_add(4));
        }
        if is_node {
            object
        } else {
            0
        }
    };
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE))) {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00c4_b220, mark_tree(e, Ptr::new(child)));
        index = index.wrapping_add(1);
    }
}

#[cfg(test)]

fn quiet(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

fn negated(value: f32) -> f32 {
    -quiet(value)
}

fn absolute(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(typed_call!(
        crate::crt::FAMILY,
        0x00ec_6cde,
        crate::crt::math::fabs(e, f64::from(quiet(value)))
    ))
}

fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut current = e.vcall(object, 0x08, &[]).u32();
    while current != 0 {
        if current == rtti {
            return true;
        }
        current = e.mem.u32(current.wrapping_add(4));
    }
    false
}

fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(destination.wrapping_add(4 * i), word);
    }
}

// Typed from 00c4b470
pub fn lookup_handle(e: &mut Engine, root: Ptr, name: Ptr, search_root: bool) -> Ptr {
    if root.is_null() || e.mem.u32(name.addr()) == 0 {
        return Ptr::NULL;
    }
    let manager = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(root),
            crate::word_as(NI_CONTROLLER_MANAGER_RTTI)
        )
    )
    .addr();
    if manager != 0 {
        let palette = e.mem.u32(manager.wrapping_add(0x78));
        let found = e.vcall(palette, 0x8c, &args![name]).u32();
        if found != 0 {
            return Ptr::new(found);
        }
    }
    if search_root {
        e.vcall(root.addr(), 0x9c, &args![name]).ptr()
    } else {
        Ptr::NULL
    }
}

// Typed from 00c4b500
pub fn selective_update(e: &mut Engine, object: Ptr<NiAVObject>) {
    if object.is_null() {
        return;
    }
    let flags = e.get(object, NiAVObject::m_uFlags);
    e.set(object, NiAVObject::m_uFlags, flags | 2);
    let flags = e.get(object, NiAVObject::m_uFlags);
    e.set(object, NiAVObject::m_uFlags, flags | 4);
    let flags = e.get(object, NiAVObject::m_uFlags);
    e.set(object, NiAVObject::m_uFlags, flags & !0x10);
    let node = e.vcall(object.addr(), 0x0c, &[]).u32();
    if node == 0 {
        return;
    }
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE))) {
        let base = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(base.wrapping_add(4 * i));
        typed_call!(FAMILY, 0x00c4_b500, selective_update(e, Ptr::new(child)));
        i = i.wrapping_add(1);
    }
}

fn rotation_z_to_vector(
    e: &mut Engine,
    result: Ptr,
    x: f32,
    y: f32,
    z: f32,
    transpose: bool,
) -> Ptr {
    e.with_stack(0x3c, |e, frame| {
        let vector = frame.addr();
        let first = vector + 0x0c;
        let second = vector + 0x18;
        let product_a = vector + 0x24;
        let product_b = vector + 0x30;
        e.mem.set_f32(vector, x);
        e.mem.set_f32(vector + 4, y);
        e.mem.set_f32(vector + 8, z);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(vector))
        );
        let vx = e.mem.f32(vector);
        let vy = e.mem.f32(vector + 4);
        let vz = e.mem.f32(vector + 8);
        let ax = absolute(e, vx);
        let ay = absolute(e, vy);
        let az = absolute(e, vz);

        let axis = if ay >= ax && az >= ax {
            [0.0, negated(vz), quiet(vy)]
        } else if ax >= ay && az >= ay {
            [negated(vz), 0.0, quiet(vx)]
        } else {
            [negated(vy), quiet(vx), 0.0]
        };
        for (i, value) in (0u32..).zip(axis.iter()) {
            e.mem.set_f32(first + 4 * i, *value);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(first))
        );
        let product = typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                crate::word_as(first),
                crate::word_as(product_a),
                crate::word_as(vector)
            )
        )
        .addr();
        copy_words(e, second, product, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(second))
        );
        let product = typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                crate::word_as(second),
                crate::word_as(product_b),
                crate::word_as(vector)
            )
        )
        .addr();
        copy_words(e, first, product, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(first))
        );
        for (row, axis) in (0u32..).zip([first, second, vector]) {
            for column in 0..3u32 {
                let value = quiet(e.mem.f32(axis + 4 * column));
                let (r, c) = if transpose {
                    (column, row)
                } else {
                    (row, column)
                };
                e.mem.set_f32(result.addr() + 12 * r + 4 * c, value);
            }
        }
    });
    result
}

// Typed from 00c4b600
pub fn rotation(e: &mut Engine, result: Ptr, x: f32, y: f32, z: f32) -> Ptr {
    rotation_z_to_vector(e, result, x, y, z, false)
}

// Typed from 00c4b8a0
pub fn rotation_transposed(e: &mut Engine, result: Ptr, x: f32, y: f32, z: f32) -> Ptr {
    rotation_z_to_vector(e, result, x, y, z, true)
}

// Typed from 00c4bb40
pub fn texture_name(e: &mut Engine, texture: Ptr) -> u32 {
    let source = if texture.is_null() {
        0
    } else if is_kind_of(e, texture.addr(), NI_SOURCE_TEXTURE_RTTI) {
        texture.addr()
    } else {
        0
    };
    if source != 0 {
        e.mem.u32(source + 0x34)
    } else {
        0
    }
}

// Typed from 00c4bbc0
pub fn rename(e: &mut Engine, object: Ptr, path: u32) {
    let name = e.mem.u32(object.addr() + 8);
    e.with_stack(0x404, |e, filename| {
        e.with_stack(0x100, |e, text| {
            e.with_stack(4, |e, handle_slot| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_27d0,
                    crate::crt::ni_path::filename_construct(
                        e,
                        crate::word_as(filename),
                        crate::word_as(path)
                    )
                );
                if name != 0 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_65a6,
                        crate::crt::string_b::strcpy_s(
                            e,
                            crate::word_as(text),
                            0x100,
                            crate::word_as(name)
                        )
                    );
                } else {
                    e.mem.set_u8(text.addr(), 0);
                }
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(
                        e,
                        crate::word_as(text),
                        0x100,
                        crate::word_as(NAME_SEPARATOR)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(
                        e,
                        crate::word_as(text),
                        0x100,
                        crate::word_as(filename.addr() + 0x203)
                    )
                );

                let handle = if text.is_null() {
                    e.global::<u32>(FIXED_STRING_NONE)
                } else {
                    e.call(FIXED_STRING_CREATE, &args![text]).u32()
                };
                e.mem.set_u32(handle_slot.addr(), handle);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_ba10,
                    crate::cell_refs::reference_lifecycle::modelloader_initialize(
                        e,
                        crate::word_as(object.addr() + 8),
                        crate::word_as(handle_slot)
                    )
                );
                let handle = e.mem.u32(handle_slot.addr());
                if handle != e.global::<u32>(FIXED_STRING_NONE) {
                    e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
                }
            })
        })
    });
}

// Typed from 00c4bd20
pub fn find_separator(e: &mut Engine, object: Ptr) -> u32 {
    let name = e.mem.u32(object.addr() + 8);
    if name != 0 {
        let found = e.call(STRSTR, &args![name, NAME_SEPARATOR]).u32();
        if found != 0 {
            let _after_separator = found.wrapping_add(2);
        }
    }
    0
}

// Typed from 00c4bd80
pub fn visit_textures(e: &mut Engine, object: Ptr, visitor: u32) {
    if object.is_null() {
        return;
    }
    let object = object.addr();
    let mut controller = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(object),
            crate::word_as(NI_FLIP_CONTROLLER_RTTI)
        )
    )
    .addr();
    if controller == 0
        && (e.vcall(object, 0x1c, &[]).u32() != 0 || e.vcall(object, 0x30, &[]).u32() != 0)
    {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(5u32)
            )
        );
        let texturing = if property == 0 {
            0
        } else if is_kind_of(e, property, NI_TEXTURING_PROPERTY_RTTI) {
            property
        } else {
            0
        };
        if texturing != 0 {
            controller = typed_call!(
                crate::scene::FAMILY,
                0x00a5_c570,
                crate::scene::passes::get_controller(
                    e,
                    crate::word_as(texturing),
                    crate::word_as(NI_FLIP_CONTROLLER_RTTI)
                )
            )
            .addr();
        }
    }
    if controller != 0 {
        let count = u32::from(e.mem.u16(controller.wrapping_add(0x42)));
        let mut i = 0u32;
        while i < count {
            let texture = typed_call!(
                crate::animation::FAMILY,
                0x00a4_f300,
                crate::animation::flip_controller::texture_at_index(
                    e,
                    crate::word_as(controller),
                    crate::word_as(i)
                )
            );
            if texture != 0 {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), texture);
                    typed_call!(
                        crate::geometry::FAMILY,
                        0x00c4_c8d0,
                        crate::geometry::polygon::append(
                            e,
                            crate::word_as(visitor),
                            crate::word_as(slot)
                        )
                    );
                });
            }
            i = i.wrapping_add(1);
        }
    }
    let node = if is_kind_of(e, object, NI_NODE_RTTI) {
        object
    } else {
        0
    };
    if node != 0 {
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(node + CHILDREN_SIZE)) {
            let base = e.mem.u32(node + CHILDREN_BASE);
            let child = e.mem.u32(base.wrapping_add(4 * i));
            typed_call!(
                FAMILY,
                0x00c4_bd80,
                visit_textures(e, Ptr::new(child), visitor)
            );
            i = i.wrapping_add(1);
        }
    }
}

fn reflect_axis(e: &mut Engine, plane: Ptr, work: u32, out: u32, temporary: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(work))
    );
    let dot = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, plane, work))
        .into_ret()
        .f64();
    let two: f64 = e.global(TWO);
    let scale = quiet(crate::native::to_float(x87_mul(dot, two)));
    let scaled = typed_call!(
        crate::pathing::FAMILY,
        0x004a_3760,
        crate::pathing::point::scaled(
            e,
            crate::word_as(temporary),
            crate::word_as(scale),
            crate::word_as(plane)
        )
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(scaled),
            crate::word_as(out),
            crate::word_as(work)
        )
    );
}

// Typed from 00c4bf40
pub fn reflect_camera(e: &mut Engine, source: Ptr, plane: Ptr, target: Ptr) {
    e.with_stack(REFLECT_FRAME, |e, frame| {
        let ebp = frame.addr() + REFLECT_FRAME;
        let local = |offset: u32| ebp - offset;
        let source = source.addr();
        let plane_at = plane.addr();
        let target = target.addr();

        copy_words(e, local(0x18), source + 0x8c, 3);
        let rotation = source + 0x68;
        typed_call!(crate::cell_refs::FAMILY, 0x0043_9f50, crate::cell_refs::reference_updates::multibound_matrix_get_axis(e, crate::word_as(rotation), 0, crate::word_as(local(0xf0))));
        copy_words(e, local(0x60), local(0xf0), 3);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_9f50, crate::cell_refs::reference_updates::multibound_matrix_get_axis(e, crate::word_as(rotation), 2, crate::word_as(local(0xfc))));
        copy_words(e, local(0x78), local(0xfc), 3);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_9f50, crate::cell_refs::reference_updates::multibound_matrix_get_axis(e, crate::word_as(rotation), 1, crate::word_as(local(0x108))));
        copy_words(e, local(0x54), local(0x108), 3);

        let dot = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, plane, local(0x18))
        )
        .into_ret()
        .f64();
        let constant = e.mem.f32(plane_at + 0x0c);
        let distance = crate::native::to_float(x87_sub(dot, f64::from(constant)));
        e.mem.set_f32(local(0x10c), distance);
        for i in 0..3 {
            let value = negated(e.mem.f32(plane_at + 4 * i));
            e.mem.set_f32(local(0x118) + 4 * i, value);
            e.mem.set_f32(local(0xa8) + 4 * i, quiet(value));
        }
        let two: f64 = e.global(TWO);
        let scale = quiet(crate::native::to_float(x87_mul(f64::from(quiet(distance)), two)));
        let moved = typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(local(0xa8)), crate::word_as(local(0xb4)), crate::word_as(scale))).addr();
        typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(local(0x18)), crate::word_as(local(0x24)), crate::word_as(moved)));

        for i in 0..3 {
            let value = negated(e.mem.f32(local(0x60) + 4 * i));
            e.mem.set_f32(local(0x13c) + 4 * i, value);
            e.mem.set_f32(local(0x30) + 4 * i, quiet(value));
        }
        reflect_axis(e, plane, local(0x30), local(0x6c), local(0xc0));

        for i in 0..3 {
            let value = negated(e.mem.f32(local(0x78) + 4 * i));
            e.mem.set_f32(local(0x168) + 4 * i, value);
            e.mem.set_f32(local(0xcc) + 4 * i, quiet(value));
        }
        copy_words(e, local(0x30), local(0xcc), 3);
        reflect_axis(e, plane, local(0x30), local(0x48), local(0xd8));

        copy_words(e, local(0x30), local(0x54), 3);
        reflect_axis(e, plane, local(0x30), local(0x3c), local(0xe4));

        typed_call!(crate::dispatch::FAMILY, 0x0047_6980, crate::dispatch::math::set_columns(e, crate::word_as(local(0x9c)), crate::word_as(local(0x6c)), crate::word_as(local(0x3c)), crate::word_as(local(0x48))));
        copy_words(e, target + 0x58, local(0x24), 3);
        copy_words(e, target + 0x34, local(0x9c), 9);
        let world_scale = e.mem.f32(source + 0x98);
        let scale = quiet(absolute(e, world_scale));
        e.mem.set_f32(target + 0x64, scale);
        typed_call!(crate::culling::FAMILY, 0x00a6_faf0, crate::culling::camera::set_view_frustum(e, crate::word_as(target), crate::word_as(source + 0xdc)));
        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(local(0x0c)), crate::word_as(0.0f32), crate::word_as(0u32), crate::word_as(0u32)); words local(0x0c), 0.0f32, 0u32, 0u32);
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(target), crate::word_as(local(0x0c))));
    });
}
