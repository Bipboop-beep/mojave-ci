//! The four log paths and the confirmation dialog's temporary button hook.
use super::FAMILY;
use crate::{archives, crt, dispatch};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr, Ret};

const HANDLER: u32 = 0x0120_2d74;
const HANDLER_TABLE: u32 = 0x010c_14a8;
const OPTIONS: u32 = 0x011a_f49c;
const FLAGS: u32 = 0x011f_6370;
const CALLBACK: u32 = 0x0120_2d5c;
const ACTIVE: u32 = 0x0120_2d55;
const HOOK: u32 = 0x0120_2d70;
const PATH_SIZE: u32 = 0x104;

fn log_path(e: &mut Engine, out: u32, name: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(out), PATH_SIZE, Ptr::new(0x0120_2fa0))
    );
    typed_call!(
        crt::FAMILY,
        0x00ec_6bd2,
        crt::string::strcat_s(e, out, PATH_SIZE, name.addr())
    );
}

// Typed from 00c3bb90
pub fn set_log_2c50(e: &mut Engine, name: Ptr) {
    log_path(e, 0x0120_2c50, name);
}

// Typed from 00c3bbe0
pub fn set_log_2b48(e: &mut Engine, name: Ptr) {
    log_path(e, 0x0120_2b48, name);
}

// Typed from 00c3bc30
pub fn set_log_2a40(e: &mut Engine, name: Ptr) {
    log_path(e, 0x0120_2a40, name);
}

// Typed from 00c3bc80
pub fn set_log_2938(e: &mut Engine, name: Ptr) {
    log_path(e, 0x0120_2938, name);
}

// Typed from 00c3bcf0
pub fn new_handler(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4c60,
        crate::bs_core::pool_map::bs_core_message_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), HANDLER_TABLE);
    e.mem.set_u8(this.addr() + 4, flag);
    e.set_global(HANDLER, this.addr());
    this
}

// Typed from 00c3c460
pub fn create_handler(e: &mut Engine) {
    let block = e.call(0x00aa_3e40, &args![0x011f_6238u32, 8u32]).u32();
    let handler = if block != 0 {
        typed_call!(FAMILY, 0x00c3_bcf0, new_handler(e, Ptr::new(block), 0)).addr()
    } else {
        0
    };
    e.set_global(HANDLER, handler);
}

// Typed from 00c3bd30
pub fn start_logging(e: &mut Engine, first: u8, second: u8, third: u8, fourth: u8, word: u32) {
    typed_call!(FAMILY, 0x00c3_c460, create_handler(e));
    for (offset, value) in (0..).zip([first, second, third, fourth]) {
        e.set_global(OPTIONS + offset, value);
    }
    e.set_global(CALLBACK, word);
    for i in 0..24 {
        e.set_global(FLAGS + i, 0u8);
    }
    let handler = e.global::<u32>(HANDLER);
    e.set_global(0x011f_6388, handler);
}

// Typed from 00c3bda0
pub fn destroy_handler(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), HANDLER_TABLE);
    e.with_stack(8, |e, info| {
        let path = typed_call!(
            dispatch::FAMILY,
            0x00c3_bb80,
            dispatch::answers::handler_path(e)
        );
        if typed_call!(
            crate::facegen::FAMILY,
            0x0065_c1f0,
            crate::facegen::unplaced_a_009::query_system_file_size(
                e,
                crate::word_as(path),
                crate::word_as(info)
            )
        ) == 0
            && e.mem.u32(info.addr()) == 0x46
            && e.mem.u32(info.addr() + 4) == 0
        {
            let path = typed_call!(
                dispatch::FAMILY,
                0x00c3_bb80,
                dispatch::answers::handler_path(e)
            );
            typed_call!(
                archives::FAMILY,
                0x00af_f0b0,
                archives::search_paths::system_file_delete(e, Ptr::new(path))
            );
        }
    });
    if e.global::<u32>(HANDLER) == this.addr() {
        e.set_global(HANDLER, 0u32);
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4c80,
        crate::bs_core::pool_map::bs_core_message_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c3c0c0
pub fn reset_logging(e: &mut Engine) {
    for i in 0..24 {
        e.mem.set_u8(FLAGS + i, 0);
    }
    e.mem.set_u8(OPTIONS, 0);
}

// Typed from 00c3c250
pub fn install_hook(e: &mut Engine) {
    if e.global::<u32>(HOOK) != 0 {
        return;
    }
    let thread = e.call(0x00fd_f1d0, &[]).u32();
    let hook = e
        .call(0x00fd_f2d8, &args![5u32, 0x00c3_c3a0u32, 0u32, thread])
        .u32();
    e.set_global(HOOK, hook);
}

// Typed from 00c3c280
pub fn remove_hook(e: &mut Engine) {
    if e.mem.u32(HOOK) != 0 {
        let handle = e.mem.u32(HOOK);
        e.call(0x00fd_f2c8, &args![handle]);
        e.mem.set_u32(HOOK, 0);
    }
}

// Typed from 00c3c100
pub fn show_dialog(e: &mut Engine, text: u32, caption: u32, flags: u32) -> u32 {
    let callback = e.global::<u32>(CALLBACK);
    if callback == 0 {
        return 0;
    }
    let hooked = if flags & 3 != 0 {
        typed_call!(FAMILY, 0x00c3_c250, install_hook(e));
        e.global::<u32>(HOOK) != 0
    } else {
        false
    };
    let flags = if hooked {
        (flags & !0x1000) | 0x2000
    } else {
        flags
    };
    let result = e.call(callback, &args![text, caption, flags]).u32();
    if hooked {
        typed_call!(FAMILY, 0x00c3_c280, remove_hook(e));
    }
    result
}

fn confirm(e: &mut Engine, text: u32, flags: u32) -> u32 {
    e.set_global(ACTIVE, 1u8);
    let result = typed_call!(
        FAMILY,
        0x00c3_c100,
        show_dialog(e, text, 0x010c_14d0, flags)
    );
    e.set_global(ACTIVE, 0u8);
    result
}

// Typed from 00c3c180
pub fn confirm_yes_no(e: &mut Engine, text: u32) -> u32 {
    confirm(e, text, 0x2034)
}

// Typed from 00c3c1c0
pub fn confirm_yes_no_all(e: &mut Engine, text: u32) -> u32 {
    confirm(e, text, 0x2033)
}

// Typed from 00c3c2b0
pub fn find_cancel_button(e: &mut Engine, window: u32, found: Ptr) -> u32 {
    if window == 0 {
        return 1;
    }
    e.with_stack(PATH_SIZE, |e, text| {
        for (query, expected) in [(0x00fd_f2d0, 0x0105_f010), (0x00fd_f2cc, 0x0105_9d30)] {
            typed_call!(
                crt::FAMILY,
                0x00ec_61c0,
                crt::mem::memset(e, text.addr(), 0, PATH_SIZE)
            );
            if e.call(query, &args![window, text, PATH_SIZE]).u32() == 0 {
                return 1;
            }
            if query == 0x00fd_f2cc && e.mem.u8(text.addr()) == 0 {
                return 1;
            }
            if typed_call!(
                dispatch::FAMILY,
                0x00ec_858a,
                dispatch::operations::mbsicmp(e, text, Ptr::new(expected))
            ) != 0
            {
                return 1;
            }
        }
        e.mem.set_u32(found.addr(), window);
        0
    })
}

// Typed from 00c3c3a0
pub fn activate_dialog(e: &mut Engine, code: i32, wparam: u32, lparam: u32) -> u32 {
    if code == 5 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), 0);
            e.call(0x00fd_f2e4, &args![wparam, 0x00c3_c2b0u32, slot]);
            let button = e.mem.u32(slot.addr());
            if button != 0 {
                e.call(0x00fd_f2dc, &args![button, 0x010c_14d8u32]);
                typed_call!(FAMILY, 0x00c3_c280, remove_hook(e));
            }
        });
    }
    let hook = e.mem.u32(HOOK);
    e.call(0x00fd_f30c, &args![hook, code, wparam, lparam])
        .u32()
}

// Typed from 00c3c220
pub fn output(_e: &mut Engine, _words: &[u32]) -> Ret {
    Ret::default()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c3_bb90, set_log_2c50(Ptr)),
        entry!(0x00c3_bbe0, set_log_2b48(Ptr)),
        entry!(0x00c3_bc30, set_log_2a40(Ptr)),
        entry!(0x00c3_bc80, set_log_2938(Ptr)),
        entry!(0x00c3_bcf0, new_handler(Ptr, u8) -> Ptr),
        entry!(0x00c3_bd30, start_logging(u8, u8, u8, u8, u32)),
        entry!(0x00c3_bda0, destroy_handler(Ptr)),
        entry!(0x00c3_c0c0, reset_logging()),
        entry!(0x00c3_c100, show_dialog(u32, u32, u32) -> u32),
        entry!(0x00c3_c180, confirm_yes_no(u32) -> u32),
        entry!(0x00c3_c1c0, confirm_yes_no_all(u32) -> u32),
        (0x00c3_c220, output as AbiFn),
        entry!(0x00c3_c250, install_hook()),
        entry!(0x00c3_c280, remove_hook()),
        entry!(0x00c3_c2b0, find_cancel_button(u32, Ptr) -> u32),
        entry!(0x00c3_c3a0, activate_dialog(i32, u32, u32) -> u32),
        entry!(0x00c3_c460, create_handler()),
    ]
}
