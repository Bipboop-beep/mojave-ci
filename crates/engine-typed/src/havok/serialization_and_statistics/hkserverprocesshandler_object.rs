use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const COMMAND_ROUTER_VTABLE: u32 = 0x010d_1548;

const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;

const PROCESS_VTABLE: u32 = 0x010d_1508;

const SERVER_HANDLER_PROCESS_HANDLER_VTABLE: u32 = 0x010d_1578;

const SERVER_HANDLER_PROCESS_VTABLE: u32 = 0x010d_1558;

const SERVER_HANDLER_VTABLE: u32 = 0x010d_1598;

fn allocate_object(e: &mut Engine, allocator: u32, size: u32) -> u32 {
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

// Typed from 00d60ca0
pub fn hk_server_process_handler_register_process(
    e: &mut Engine,
    this: u32,
    name: u32,
    id: u32,
) -> u32 {
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e, crate::word_as(name)); registers name).i32();
    let length = if length > 0xffff { 0xffff } else { length };
    let archive = e.mem.u32(this + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e, crate::word_as(archive), crate::word_as(length.wrapping_add(7))); words archive, length.wrapping_add(7));
    let archive = e.mem.u32(this + 0x10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_05d0,
        crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(
            e,
            crate::word_as(archive),
            crate::word_as(0xc0u32)
        )
    );
    let archive = e.mem.u32(this + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e, crate::word_as(archive), crate::word_as(id)); words archive, id);
    let archive = e.mem.u32(this + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0920, crate::havok::display_streams::hk_oarchive_write16u(e, crate::word_as(archive), crate::word_as(length)); words archive, length);
    let archive = e.mem.u32(this + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_07b0, crate::havok::methods::hk_oarchive_write_raw(e, crate::word_as(archive), crate::word_as(name), crate::word_as(length)); words archive, name, length);
    0
}

// Typed from 00d60dd0
pub fn steps_the_processes_last_first_then_consumes_commands(e: &mut Engine, this: u32, step: f32) {
    let mut index = e.mem.i32(this + 0x30).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(this + 0x2c);
        let process = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(process, 0x18, &args![x87_quiet(step)]);
        index = index.wrapping_sub(1);
    }
    let archive = e.mem.u32(this + 8);
    if archive != 0 {
        // The exe's frame (two pushes) taken with the argument: the router gets `step`'s own
        // argument slot, +0xc past the return address at +0x8 (00d60e02).
        e.with_stack(0x10, |e, frame| {
            let slot = frame.addr() + 0xc;
            e.mem.set_u32(slot, step.to_bits());
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9660, crate::havok::command_and_memory_ops::hkcommandrouter_packfile_records::hk_command_router_consume_commands(e,crate::word_as(this + 0x18),crate::word_as(slot),crate::word_as(archive)));
        });
    }
}

// Typed from 00d60f30
pub fn hk_server_process_handler_constructor(
    e: &mut Engine,
    this: u32,
    commands: u32,
    input: u32,
    output: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this + 8, PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this + 0xc, PROCESS_VTABLE);
    e.mem.set_u8(this + 0x10, 0);
    e.mem.set_u32(this, SERVER_HANDLER_VTABLE);
    e.mem
        .set_u32(this + 8, SERVER_HANDLER_PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this + 0xc, SERVER_HANDLER_PROCESS_VTABLE);
    let router = this + 0x24;
    e.mem.set_u16(router + 6, 1);
    e.mem.set_u32(router, COMMAND_ROUTER_VTABLE);
    let map = router + 8;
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
    e.mem.set_u32(this + 0x38, 0);
    e.mem.set_u32(this + 0x3c, 0);
    e.mem.set_u32(this + 0x40, 0x8000_0000);
    e.mem.set_u32(this + 0x44, 0);
    e.mem.set_u32(this + 0x48, 0);
    e.mem.set_u32(this + 0x4c, 0x8000_0000);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9600, crate::havok::debug_display_helpers::support_99_every_byte_is_added_in_order_sdk::the_allocator_form_passes_the_allocator_and_the_source(e,crate::word_as(router),crate::word_as(this + 0xc)));
    // The second array takes a copy of `commands` (words).
    let allocator = router_allocator(e);
    let flags = e.mem.u32(this + 0x4c);
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < e.mem.i32(commands + 4) {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(this + 0x44);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let bytes = e.mem.u32(commands + 4).wrapping_mul(4);
        // The exe's frame (four pushes) taken with the arguments: the byte count goes to the
        // allocator through the `commands` argument's own slot, +0x14 past the return address
        // at +0x10 (00d61000).
        let size = e.with_stack(0x20, |e, frame| {
            let frame = frame.addr();
            let granted = frame + 0x14;
            e.mem.set_u32(frame + 0x18, input);
            e.mem.set_u32(frame + 0x1c, output);
            e.mem.set_u32(granted, bytes);
            let block = e.vcall(allocator, 0xc, &args![granted]).u32();
            e.mem.set_u32(this + 0x44, block);
            e.mem.i32(granted)
        });
        // `CDQ; AND EDX,3; ADD; SAR 2`: division by 4 rounding toward zero.
        e.mem
            .set_i32(this + 0x4c, size.wrapping_add((size >> 31) & 3) >> 2);
    }
    let count = e.mem.i32(commands + 4);
    let destination = e.mem.u32(this + 0x44);
    e.mem.set_i32(this + 0x48, count);
    let source = e.mem.u32(commands);
    if count > 0 {
        for word in 0..count as u32 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(destination.wrapping_add(4 * word), value);
        }
    }
    let input_object = if input == 0 {
        0
    } else {
        let allocator = router_allocator(e);
        let block = allocate_object(e, allocator, 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_abe0, crate::havok::methods::hk_i_archive_construct_3(e, crate::word_as(block), crate::word_as(input)); registers block, input).u32()
    };
    e.mem.set_u32(this + 0x14, input_object);
    let output_object = if output == 0 {
        0
    } else {
        let allocator = router_allocator(e);
        let block = allocate_object(e, allocator, 0x10);
        typed_call!(
            FAMILY,
            0x00dd_a6e0,
            crate::havok::methods::hk_display_serialize_o_stream_constructor(
                e,
                Ptr::new(block),
                output
            )
        )
        .addr()
    };
    e.mem.set_u32(this + 0x18, output_object);
    let allocator = router_allocator(e);
    let block = allocate_object(e, allocator, 0x14);
    let made = e.mem.u32(this + 0x18);
    let made = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9cc0, crate::havok::methods::hk_server_debug_display_handler_construct(e, crate::word_as(block), crate::word_as(made)); registers block, made).u32();
    let mut adjusted = 0;
    if made != 0 {
        adjusted = made.wrapping_add(8);
    }
    e.mem.set_u32(this + 0x20, this + 8);
    e.mem.set_u32(this + 0x1c, adjusted);
    this
}
