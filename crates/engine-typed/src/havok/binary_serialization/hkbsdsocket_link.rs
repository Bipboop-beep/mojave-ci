use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const HANDLE: u32 = 0x20;

const NO_SOCKET: u32 = 0xffff_ffff;

const WOULD_BLOCK: u32 = 0x2733;

const FORMAT_CONNECTION: u32 = 0x010d_5078;

const REPORT_SINK: u32 = 0x0126_8360;

const SOURCE_FILE: u32 = 0x010d_4fdc;

// Typed from 00da2ec0
pub fn hk_bsd_socket_connect(e: &mut Engine, this: Ptr, host: u32, port: u32) -> u32 {
    e.with_stack(0x10, |e, address| {
        let address = address.addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e,crate::word_as(address),crate::word_as(0u32),crate::word_as(0x10u32)));
        e.mem.set_u16(address, 2);
        let network_port = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d74, crate::dispatch::forward::forward_53(e,crate::word_as(port)); words port);
        e.mem.set_u16(address + 2, network_port);
        let first = e.mem.u8(host) as i8 as i32 as u32;
        let numeric = e.with_stack(4, |e, flag| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00da_2eb0, crate::havok::methods::socket_is_digit(e,crate::word_as(first),crate::word_as(flag.addr())); registers first, flag.addr()).u32();
            e.mem.u8(flag.addr()) != 0
        });
        if numeric {
            let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d6e, crate::dispatch::forward::forward_52(e,crate::word_as(host)); registers host).u32();
            e.mem.set_u32(address + 4, value);
        } else {
            let entry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d68, crate::dispatch::forward::forward_51(e,crate::word_as(host)); registers host).u32();
            if entry == 0 {
                return 1;
            }
            let length = e.mem.u16(entry + 0xa) as i16 as i32 as u32;
            let list = e.mem.u32(entry + 0xc);
            let first_address = e.mem.u32(list);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(address + 4),crate::word_as(first_address),crate::word_as(length)));
        }
        if e.mem.u32(this.addr() + HANDLE) == NO_SOCKET
            && typed_call!(
                FAMILY,
                0x00da_2de0,
                crate::havok::methods::open_bsd_socket(e, this)
            )
        {
            return 1;
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d62, crate::dispatch::forward::forward_50(e,crate::word_as(handle),crate::word_as(address),crate::word_as(0x10u32)); registers handle, address, 0x10u32).i32();
        if result != -1 {
            return 0;
        }
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d50, crate::dispatch::forward::forward_47(e); registers ).u32() == WOULD_BLOCK {
            return 0;
        }
        e.vcall(this.addr(), 0x10, &args![]);
        1
    })
}

// Typed from 00da3230
pub fn hk_bsd_socket_poll_for_new_client(e: &mut Engine, this: Ptr) -> Ptr {
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == NO_SOCKET {
        return Ptr::new(0);
    }
    // The exe's frame (offsets from its stack pointer after the save): the option value at
    // +4, the address length at +8, the timeout at +0xc, the text builder at +0x14, the
    // client address at +0x20, the `hkStringBuf` at +0x30, the read set at +0xbc, the
    // exception set at +0x1c0 and the 512-byte message buffer at +0x2c4.
    e.with_stack(0x4c0, |e, frame| {
        let frame = frame.addr();
        let option = frame + 4;
        let address_length = frame + 8;
        let timeout = frame + 0xc;
        let builder = frame + 0x14;
        let client = frame + 0x20;
        let string_buf = frame + 0x30;
        let read_set = frame + 0xbc;
        let except_set = frame + 0x1c0;
        let message = frame + 0x2c4;
        e.mem.set_u32(read_set + 4, handle);
        e.mem.set_u32(except_set + 4, handle);
        e.mem.set_u32(read_set, 1);
        e.mem.set_u32(except_set, 1);
        e.mem.set_u32(timeout, 0);
        e.mem.set_u32(timeout + 4, 0);
        let ready = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6dbc, crate::dispatch::forward::forward_64(e,crate::word_as(handle.wrapping_add(1)),crate::word_as(read_set),crate::word_as(0u32),crate::word_as(except_set),crate::word_as(timeout)); registers handle.wrapping_add(1), read_set, 0u32, except_set, timeout)
            .i32();
        if ready <= 0 {
            return Ptr::new(0);
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6db6, crate::dispatch::forward::forward_63(e,crate::word_as(handle),crate::word_as(read_set)); registers handle, read_set).u32() == 0 {
            return Ptr::new(0);
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        e.mem.set_u32(address_length, 0x10);
        let accepted = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6db0, crate::dispatch::forward::forward_62(e,crate::word_as(handle),crate::word_as(client),crate::word_as(address_length)); registers handle, client, address_length).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd80, crate::havok::binary_serialization::hkbasesystem_group::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e,crate::word_as(string_buf)));
        let port_word = e.mem.u32(client + 2);
        let port = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6daa, crate::dispatch::forward::forward_61(e,crate::word_as(port_word)); words port_word);
        let internet_address = e.mem.u32(client + 4);
        let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6da4, crate::dispatch::forward::forward_60(e,crate::word_as(internet_address)); registers internet_address).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1d00, crate::havok::streams_and_strings::formatting_text_replace::format_string_buffer(e,&args![string_buf, FORMAT_CONNECTION, text, u32::from(port)]); words string_buf, FORMAT_CONNECTION, text, u32::from(port));
        typed_call!(FAMILY,0x00cb_1600, crate::havok::methods::hk_err_stream_construct(e, Ptr::new(builder), message, 0x200u32));
        typed_call!(FAMILY,0x00cc_05f0, crate::havok::methods::hkostream_get_offset_2(e, Ptr::new(builder), Ptr::new(string_buf)));
        let sink = e.mem.u32(REPORT_SINK);
        e.vcall(
            sink,
            0xc,
            &args![0u32, 0xffff_ffffu32, message, SOURCE_FILE, 0x193u32],
        );
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, Ptr::new(builder)));
        if accepted == NO_SOCKET {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd40, crate::havok::inertia_vectors::hkbasesystem_clear(e,crate::word_as(string_buf)));
            return Ptr::new(0);
        }
        e.mem.set_u32(option, 1);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d9e, crate::dispatch::forward::forward_59(e,crate::word_as(accepted),crate::word_as(6u32),crate::word_as(1u32),crate::word_as(option),crate::word_as(4u32)));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let object = e.vcall(allocator, 4, &args![0x24u32]).u32();
        e.mem.set_u16(object + 4, 0x24);
        let client_socket = typed_call!(FAMILY,0x00da_30a0, crate::havok::operations::construct_bsd_socket(e, Ptr::new(object), accepted)).cast::<()>();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd40, crate::havok::inertia_vectors::hkbasesystem_clear(e,crate::word_as(string_buf)));
        client_socket
    })
}
