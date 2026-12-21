use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const FORMAT_LOCATED: u32 = 0x010c_e5b0;

const FORMAT_TEXT: u32 = 0x010c_e5cc;

const REMOVE_REFERENCE: u32 = 0x00c9_03b0;

const STACK_TRACER: u32 = 0x0126_9a84;

const TRACE_HEADER: u32 = 0x010c_e59c;

// Typed from 00d2b3e0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn hk_default_error_show_message(
    e: &mut Engine,
    this: Ptr,
    label: u32,
    id: u32,
    text: u32,
    file: u32,
    line: u32,
    trace: u8,
) {
    let handler = this.addr();
    e.with_stack(0x800, |e, buffer| {
        let buffer = buffer.addr();
        if id == 0 && file == 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0f60, crate::havok::streams_and_strings::formatting_text_replace::format_into_array(e, &args![buffer, 0x800u32, FORMAT_TEXT, text]); words buffer, 0x800u32, FORMAT_TEXT, text);
        } else {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0f60, crate::havok::streams_and_strings::formatting_text_replace::format_into_array(e, &args![buffer,
                    0x800u32,
                    FORMAT_LOCATED,
                    file,
                    line,
                    id,
                    label,
                    text]); words buffer,
                    0x800u32,
                    FORMAT_LOCATED,
                    file,
                    line,
                    id,
                    label,
                    text);
        }
        let callback = e.mem.u32(handler + 0x20);
        let user = e.mem.u32(handler + 0x24);
        e.mem.set_u8(buffer + 0x7ff, 0);
        e.call(callback, &args![buffer, user]);
    });
    if trace == 0 {
        return;
    }
    if e.global::<u32>(STACK_TRACER) == 0 {
        let created = engine_core::typed_call!(crate::havok::FAMILY, 0x00da_2bc0, crate::havok::operations::hk_stack_tracer_create(e); registers ).u32();
        let current = e.global::<u32>(STACK_TRACER);
        if current != 0 {
            e.call(REMOVE_REFERENCE, &args![current]);
        }
        e.set_global(STACK_TRACER, created);
    }
    e.with_stack(0x50, |e, frames| {
        // 00d2b4a1: `00da2b20` (RET 8) is called with ECX = the tracer (01269a84, loaded at
        // 00d2b471 or set at 00d2b492).
        let tracer = e.global::<u32>(STACK_TRACER);
        let count = typed_call!(
            FAMILY,
            0x00da_2b20,
            crate::havok::callbacks::hk_stack_tracer_get_stack_trace(
                e,
                Ptr::new(tracer),
                frames.addr(),
                0x14u32
            )
        ) as i32;
        if count > 2 {
            let callback = e.mem.u32(handler + 0x20);
            let user = e.mem.u32(handler + 0x24);
            e.call(callback, &args![TRACE_HEADER, user]);
            let callback = e.mem.u32(handler + 0x20);
            let user = e.mem.u32(handler + 0x24);
            let tracer = e.global::<u32>(STACK_TRACER);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00da_2990, crate::havok::kdtree_and_streams::hkleakdetectallocator_dispatch::prints_a_line_per_address_until_win_main(e,crate::word_as(Ptr::<()>::new(tracer)),crate::word_as(Ptr::<()>::new(frames.addr() + 8)),crate::word_as(count - 2),crate::word_as(callback),crate::word_as(user)));
        }
    });
}
