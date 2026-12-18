use engine_core::prelude::*;

pub(super) fn install(e: &mut Engine) {
    const GET_LAST_ERROR: u32 = 0x00fd_f094;
    const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FLS_GET_VALUE: u32 = 0x00ff_a118;
    let thread = e.mem.alloc(0x214);
    e.map(0x011c_1000, 0x1000);
    super::printf_fixture::install_printf(e, thread);
    let mbc = e.mem.alloc(0x220);
    e.mem.set_u32(thread + 0x68, mbc);
    e.mem.set_u32(0x011c_2218, mbc);
    e.register(GET_LAST_ERROR, |_, _| Ret::default());
    e.register(SET_LAST_ERROR, |_, _| Ret::default());
    e.register(TLS_GET_VALUE, |_, _| FLS_GET_VALUE.into_ret());
    e.register_double(FLS_GET_VALUE, move |_, _| thread.into_ret());
}
