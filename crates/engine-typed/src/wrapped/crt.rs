//! `fclose` and the body of `malloc` (LIBCMT of MSVC 2008).
//!
//! The structured exception frame of `fclose` is not modelled: its `__finally` block (`00ec997b`) runs inline on the way
//! out, as in the other stream functions of [`crate::crt`].

use crate::crt::{self, exit_heap, runtime, stdio, threads};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The stream's flags (`_flag`), and the one of a stream over a string (`_IOSTRG`).
const FLAGS: u32 = 0xc;
const STRING_STREAM: u8 = 0x40;

/// The process heap the C runtime allocates from (`_crtheap`) and `HeapAlloc` (KERNEL32 import slot).
const HEAP: u32 = 0x0127_05bc;
const HEAP_ALLOC: u32 = 0x00fd_f1a0;
/// Which heap serves a request (`__active_heap`): the system's, or the small blocks' first.
const ACTIVE_HEAP: u32 = 0x0127_0948;
const SYSTEM_HEAP: u32 = 1;
const SMALL_BLOCKS: u32 = 3;
/// Whether a failed `malloc` calls the new handler (`_newmode`).
const NEW_MODE: u32 = 0x0127_0730;
/// The largest size `malloc` tries (`_HEAP_MAXREQ`).
const MAX_REQUEST: u32 = 0xffff_ffe0;
const ENOMEM: u32 = 0xc;
/// The runtime message that the heap isn't set up yet (`_RT_CRT_NOTINIT`) and the exit code that follows it.
const HEAP_NOT_READY: u32 = 0x1e;
const EXIT_CODE: i32 = 0xff;

// Typed from 00ec9907
/// `fclose`, cdecl: the stream. A null one is refused (`EINVAL`, the invalid-parameter report, -1). A stream over a
/// string only loses its flags and answers -1. Any other is closed by `_fclose_nolock`, whose answer it is, with the
/// stream locked.
pub fn fclose(e: &mut Engine, stream: Ptr) -> i32 {
    if stream.addr() == 0 {
        stdio::refuse(e);
        return -1;
    }
    let flags = stream.addr().wrapping_add(FLAGS);
    if e.mem.u8(flags) & STRING_STREAM != 0 {
        e.mem.set_u32(flags, 0);
        return -1;
    }
    typed_call!(crt::FAMILY, 0x00ec_e01b, stdio::lock_file(e, stream));
    let closed = typed_call!(crt::FAMILY, 0x00ec_9890, stdio::fclose_nolock(e, stream));
    typed_call!(crt::FAMILY, 0x00ec_e08e, stdio::unlock_file(e, stream));
    closed
}

/// `HeapAlloc` of the C runtime's heap, with no flags.
fn heap_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let heap = e.mem.u32(HEAP);
    e.call(HEAP_ALLOC, &args![heap, 0u32, bytes]).u32()
}

/// One try at `size` bytes: from the system's heap as they are (at least one), or, when the small blocks don't serve
/// them, rounded up to 16.
fn allocate(e: &mut Engine, size: u32) -> u32 {
    if e.mem.u32(HEAP) == 0 {
        typed_call!(crt::FAMILY, 0x00ed_2ab7, threads::ff_msgbanner(e));
        typed_call!(
            crt::FAMILY,
            0x00ed_290c,
            threads::nmsg_write(e, HEAP_NOT_READY)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_cca9,
            runtime::crt_exit_process(e, EXIT_CODE)
        );
    }
    match e.mem.u32(ACTIVE_HEAP) {
        SYSTEM_HEAP => return heap_alloc(e, size.max(1)),
        SMALL_BLOCKS => {
            let block = typed_call!(crt::FAMILY, 0x00ec_d178, exit_heap::v6_heap_alloc(e, size));
            if block != 0 {
                return block;
            }
        }
        _ => {}
    }
    heap_alloc(e, size.max(1).wrapping_add(0xf) & !0xf)
}

// Typed from 00ecd1c7
/// The body of `malloc`, cdecl: the size. A size above [`MAX_REQUEST`] goes to the new handler and is refused
/// (`ENOMEM`, null). A failed try is repeated for as long as `_newmode` is set and the new handler answers; otherwise
/// `ENOMEM` and null. Without `_newmode` the executable sets `errno` twice.
pub fn malloc_body(e: &mut Engine, size: u32) -> u32 {
    if size > MAX_REQUEST {
        typed_call!(crt::FAMILY, 0x00ed_e20b, exit_heap::callnewh(e, size));
        stdio::set_errno(e, ENOMEM);
        return 0;
    }
    loop {
        let block = allocate(e, size);
        if block != 0 {
            return block;
        }
        if e.mem.u32(NEW_MODE) == 0 {
            stdio::set_errno(e, ENOMEM);
            break;
        }
        if typed_call!(crt::FAMILY, 0x00ed_e20b, exit_heap::callnewh(e, size)) == 0 {
            break;
        }
    }
    stdio::set_errno(e, ENOMEM);
    0
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_9907, fclose(Ptr) -> i32),
        entry!(0x00ec_d1c7, malloc_body(u32) -> u32),
    ]
}
