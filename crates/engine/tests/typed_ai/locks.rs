use engine_core::prelude::*;

pub fn install(e: &mut Engine) {
    // The imports the locks ask: `GetCurrentThreadId`, `InterlockedCompareExchange`,
    // `InterlockedIncrement` and `InterlockedDecrement`.
    e.register(0x00fd_f1d0, |_, _| 0x1234u32.into_ret());
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        old.into_ret()
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
}
