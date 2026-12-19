use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::store_bits;
use crate::havok::contact_storage::hkpshapedisplaybuilder_display_shapes::push_back;
use crate::havok::contact_storage::hkpshapedisplayviewer_geometry::find_property;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const KEY_DISPLAY_ID: u32 = 0x1134;

const PROCESS_ID: u32 = 0x0126_8fe0;


const OPTIONS_NAME: u32 = 0x010d_1a88;

const BUILD_FAILED_TEXT: u32 = 0x010d_196c;

const DIAGNOSTIC_SINK: u32 = 0x0126_8360;


const KEY_1135: u32 = 0x1135;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const SOURCE_FILE_TEXT: u32 = 0x010d_1b18;

// Typed from 00d653f0
pub fn hkp_shape_display_viewer_synchronize_transforms(
    e: &mut Engine,
    this: Ptr,
    handler: Ptr,
    world: Ptr,
) {
    let this = this.addr();
    let handler = handler.addr();
    let world = world.addr();
    let stored = f32::from_bits(e.mem.u32(this + 0x68));
    let time_bits = if 0.0 < stored {
        x87_quiet_bits(stored.to_bits())
    } else {
        let now = f64::from(typed_call!(
            FAMILY,
            0x00c9_1020,
            crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
        ));
        crate::native::to_float(now).to_bits()
    };
    e.vcall(handler, 0x48, &args![]);
    e.with_stack(0x50, |e, transform| {
        let transform = transform.addr();
        let mut island_index = 0;
        while island_index < e.mem.i32(world + 0x2c) {
            let islands = e.mem.u32(world + 0x28);
            let island = e.mem.u32(islands + 4 * island_index as u32);
            let entities = island + 0x48;
            let mut entity_index = 0;
            while entity_index < e.mem.i32(entities + 4) {
                let data = e.mem.u32(entities);
                let entity = e.mem.u32(data + 4 * entity_index as u32);
                let record = match find_property(e, entity, KEY_DISPLAY_ID) {
                    Some(_) => match find_property(e, entity, KEY_DISPLAY_ID) {
                        Some(found) => {
                            let records = e.mem.u32(entity + 0x78);
                            e.mem.u32(records + 16 * found + 8)
                        }
                        None => 0,
                    },
                    None => entity + 0x10,
                };
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_6490,
                    crate::havok::methods::hkp_motion_approx_transform_at(
                        e,
                        crate::word_as(entity + 0xe0),
                        crate::word_as(time_bits),
                        crate::word_as(transform)
                    )
                );
                let process_id: u32 = e.global(PROCESS_ID);
                e.vcall(handler, 0x10, &args![transform, record, process_id]);
                entity_index += 1;
            }
            island_index += 1;
        }
    });
    e.vcall(handler, 0x4c, &args![]);
}

// Typed from 00d657d0
pub fn hkp_shape_display_viewer_constructor(e: &mut Engine, this: Ptr, processes: Ptr) -> Ptr {
    let at = this.addr();
    let processes = processes.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_ccb0, crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(e,crate::word_as(Ptr::<()>::new(at)),crate::word_as(Ptr::<()>::new(processes))); registers Ptr::<()>::new(at), Ptr::<()>::new(processes))
    .ptr::<()>();
    e.mem.set_u32(at + 0x28, 0x0102_f13c);
    e.mem.set_u32(at + 0x2c, 0x010c_cf7c);
    e.mem.set_u32(at, 0x010d_1b04);
    e.mem.set_u32(at + 8, 0x010d_1ae4);
    e.mem.set_u32(at + 0x20, 0x010d_1ad4);
    e.mem.set_u32(at + 0x28, 0x010d_1ab8);
    e.mem.set_u32(at + 0x2c, 0x010d_1aa8);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0);
    e.mem.set_u32(at + 0x38, 0x8000_0000);
    for map in [at + 0x3c, at + 0x48, at + 0x54] {
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = router_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1fe0,
            crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
                e,
                crate::word_as(map),
                crate::word_as(allocator),
                crate::word_as(0u32)
            )
        );
    }
    let start = x87_quiet_bits(e.global::<u32>(0x0101_2054));
    let hold_a: u32 = e.global(0x0126_8fe8);
    let hold_b: u32 = e.global(0x0126_8fe4);
    for (offset, value) in [
        (0x60, 1),
        (0x61, 0),
        (0x62, 0),
        (0x63, 1),
        (0x64, 1),
        (0x65, 1),
        (0x66, 0),
    ] {
        e.mem.set_u8(at + offset, value);
    }
    e.mem.set_u32(at + 0x68, start);
    e.mem.set_u32(at + 0x6c, hold_a);
    e.mem.set_u32(at + 0x70, hold_b);
    let count = e.mem.i32(processes + 4);
    let mut index = 0;
    if count > 0 {
        loop {
            let data = e.mem.u32(processes);
            let process = e.mem.u32(data + 4 * index as u32);
            let name = e.vcall(process, 4, &args![]).u32();
            let different = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(Ptr::<()>::new(OPTIONS_NAME)),crate::word_as(Ptr::<()>::new(name))); registers Ptr::<()>::new(OPTIONS_NAME), Ptr::<()>::new(name))
                .i32();
            if different == 0 {
                let data = e.mem.u32(processes);
                let process = e.mem.u32(data + 4 * index as u32);
                let start = if process != 0 {
                    process.wrapping_sub(8)
                } else {
                    0
                };
                let option = e.mem.u8(start.wrapping_add(0x58));
                e.mem.set_u8(at + 0x60, option);
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    this
}

// Typed from 00d65ad0
pub fn hkp_shape_display_viewer_entity_added_callback(e: &mut Engine, this: Ptr, body: Ptr) {
    let this = this.addr();
    let body = body.addr();
    e.with_stack(0x300, |e, frame| {
        let s = frame.addr();
        let use_first = e.mem.u32(this - 0x18) == 0 && e.mem.u32(this - 0x14) == 0;
        let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_52c0, crate::havok::contact_storage::hkpshapedisplayviewer_geometry::property_choice_takes_the_first_record_that_is_present(e,crate::word_as(body),crate::word_as(u8::from(use_first)),crate::word_as(Ptr::<()>::new(s + 0x16))); registers body, u8::from(use_first), Ptr::<()>::new(s + 0x16)).u32();
        if e.mem.u8(s + 0x16) != 0 {
            return;
        }
        e.mem.set_u32(s + 0x68, value);
        let id_key = e.mem.u32(body + 8);
        let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_55e0, crate::havok::contact_storage::hkpshapedisplayviewer_utility::list_index_finds_the_entry_with_the_key(e,crate::word_as(Ptr::<()>::new(this - 0x28)),crate::word_as(id_key)); registers Ptr::<()>::new(this - 0x28), id_key).i32();
        if index < 0 {
            return;
        }
        let lists = e.mem.u32(this + 8);
        let list = e.mem.u32(lists + 4 * index as u32);
        let mut shape = value;
        if value == 0 {
            shape = e.mem.u32(body + 0x10);
            if shape == 0 {
                return;
            }
        }
        e.mem.set_u8(s + 0x17, 0);
        if e.mem.u8(this + 0x3a) != 0 {
            let seen = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this + 0x2c),crate::word_as(shape),crate::word_as(0u32)); registers this + 0x2c, shape, 0u32)
                .u32();
            e.mem.set_u8(s + 0x17, u8::from(seen != 0));
            if seen == 0 {
                let allocator = router_allocator(e);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(this + 0x2c),crate::word_as(allocator),crate::word_as(shape),crate::word_as(1u32)));
            }
        }
        let mut count = 0;
        if e.mem.u8(this + 0x39) != 0 {
            count = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this + 0x14),crate::word_as(shape),crate::word_as(0u32)); registers this + 0x14, shape, 0u32)
                .u32();
        }
        e.mem.set_u32(s + 0x38, s + 0x44);
        e.mem.set_u32(s + 0x3c, 0);
        e.mem.set_u32(s + 0x40, 0x8000_0008);
        e.mem.set_u8(s + 0x16, 1);
        if count == 0
            && e.mem.u8(s + 0x17) == 0
            && e.mem.u8(this + 0x3b) != 0
            && e.mem.u8(this + 0x3c) != 0
        {
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x70), 0x1136u32, 0u32)).addr();
            let first = e.mem.u32(found);
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), 0x1131u32, 0u32)).addr();
            let second = e.mem.u32(found);
            e.mem.set_u32(s + 0x20, second);
            if first == 0 && second == 0 {
                typed_call!(FAMILY,0x00dd_fb70, crate::havok::lifecycle::hkp_shape_display_builder_environment_constructor(e, Ptr::new(s + 0x20)));
                typed_call!(FAMILY,0x00dd_fb80, crate::havok::lifecycle::hkp_shape_display_builder_constructor(e, Ptr::new(s + 0x7c), Ptr::new(s + 0x20)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00de_0f90, crate::havok::geometry_vectors::hkp_shape_display_builder_build_display_geometries(e,crate::word_as(s + 0x7c),crate::word_as(shape),crate::word_as(s + 0x38)));
                let mut at = e.mem.i32(s + 0x3c) - 1;
                while at >= 0 {
                    let data = e.mem.u32(s + 0x38);
                    let geometry = e.mem.u32(data + 4 * at as u32);
                    if e.mem.u32(geometry + 0x50) == 6 && e.mem.u32(geometry + 8) == 0 {
                        typed_call!(FAMILY,0x00cb_1600, crate::havok::methods::hk_err_stream_construct(e, Ptr::new(s + 0x28), s + 0x90, 0x200u32));
                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, Ptr::new(s + 0x28), Ptr::new(BUILD_FAILED_TEXT)));
                        let sink: u32 = e.global(DIAGNOSTIC_SINK);
                        e.vcall(
                            sink,
                            0xc,
                            &args![0u32, 0xffff_ffffu32, s + 0x90, SOURCE_FILE_TEXT, 0x13cu32],
                        );
                        typed_call!(FAMILY,0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, Ptr::new(s + 0x28)));
                        let last = e.mem.u32(s + 0x3c) - 1;
                        e.mem.set_u32(s + 0x3c, last);
                        if last != at as u32 {
                            let data = e.mem.u32(s + 0x38);
                            let moved = e.mem.u32(data + 4 * last);
                            e.mem.set_u32(data + 4 * at as u32, moved);
                        }
                    }
                    at -= 1;
                }
                let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), KEY_1135, 0u32)).addr();
                let current = e.mem.u32(found);
                if current != 0 && current == e.mem.u32(s + 0x68) {
                    e.call(REMOVE_REFERENCE, &args![current]);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2a50, crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_remove_property(e,crate::word_as(Ptr::<()>::new(body)),crate::word_as(Ptr::<()>::new(s + 0x28)),crate::word_as(KEY_1135)));
                }
            } else {
                e.mem.set_u8(s + 0x16, u8::from(first == 0));
                if second != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2a50, crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_remove_property(e,crate::word_as(Ptr::<()>::new(body)),crate::word_as(Ptr::<()>::new(s + 0x68)),crate::word_as(0x1131u32)));
                }
                let allocator = router_allocator(e);
                let object = e.vcall(allocator, 4, &args![0x60u32]).u32();
                e.mem.set_u16(object + 4, 0x60);
                let source = if first == 0 {
                    e.mem.u32(s + 0x20)
                } else {
                    first
                };
                let convex = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_1d20, crate::havok::command_and_memory_ops::hkdisplayconvex_group::hk_display_convex_constructor(e,crate::word_as(object),crate::word_as(source)); registers object, source)
                    .u32();
                store_bits(e, convex + 0x10, [0; 4]);
                store_bits(e, convex + 0x20, [0; 4]);
                store_bits(e, convex + 0x30, [0; 4]);
                e.mem.set_u32(convex + 0x10, 1.0f32.to_bits());
                e.mem.set_u32(convex + 0x24, 1.0f32.to_bits());
                e.mem.set_u32(convex + 0x38, 1.0f32.to_bits());
                store_bits(e, convex + 0x40, [0; 4]);
                let size = e.mem.u32(s + 0x3c);
                let data = e.mem.u32(s + 0x38);
                e.mem.set_u32(data + 4 * size, convex);
                e.mem.set_u32(s + 0x3c, size + 1);
            }
        }
        let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_6180, crate::havok::contact_storage::hkpshapedisplayviewer_utility::display_id_is_the_property_value_or_an_address_in(e,crate::word_as(body)); registers body).u32();
        e.mem.set_u32(s + 0x20, id);
        push_back(e, list + 4, id);
        let process_id: u32 = e.global(PROCESS_ID);
        if count != 0 {
            let previous = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this + 0x20),crate::word_as(shape),crate::word_as(1u32)); registers this + 0x20, shape, 1u32)
                .u32();
            let allocator = router_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(this + 0x20),crate::word_as(allocator),crate::word_as(shape),crate::word_as(previous.wrapping_add(1))));
            let display = e.mem.u32(this - 0x10);
            e.vcall(
                display,
                8,
                &args![count, body + 0xf0, id, process_id, shape],
            );
        } else if e.mem.i32(s + 0x3c) > 0 || e.mem.u8(s + 0x17) != 0 || e.mem.u8(this + 0x3c) == 0 {
            let display = e.mem.u32(this - 0x10);
            e.vcall(
                display,
                4,
                &args![s + 0x38, body + 0xf0, id, process_id, shape],
            );
            if e.mem.u8(this + 0x39) != 0 {
                let allocator = router_allocator(e);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(this + 0x14),crate::word_as(allocator),crate::word_as(shape),crate::word_as(id)));
                let allocator = router_allocator(e);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(this + 0x20),crate::word_as(allocator),crate::word_as(shape),crate::word_as(1u32)));
            }
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), 0x1130u32, 0u32)).addr();
            let mut colour = e.mem.u32(found);
            if e.mem.u8(this + 0x3d) != 0 && (e.mem.u8(this + 0x3e) != 0 || colour == 0) {
                colour = if e.mem.u8(body + 0xe8) == 5 {
                    e.mem.u32(this + 0x44)
                } else {
                    e.mem.u32(this + 0x48)
                };
            }
            if colour != 0 {
                let display = e.mem.u32(this - 0x10);
                e.vcall(display, 0xc, &args![colour, id, process_id]);
            }
        }
        let mut at = 0;
        while at < e.mem.i32(s + 0x3c) {
            let data = e.mem.u32(s + 0x38);
            let geometry = e.mem.u32(data + 4 * at as u32);
            if e.mem.u8(s + 0x16) == 0 {
                e.mem.set_u32(geometry + 8, 0);
            }
            let data = e.mem.u32(s + 0x38);
            let geometry = e.mem.u32(data + 4 * at as u32);
            if geometry != 0 {
                e.vcall(geometry, 0, &args![1u32]);
            }
            at += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(s + 0x40);
        e.mem.set_u32(s + 0x3c, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(s + 0x38);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}
