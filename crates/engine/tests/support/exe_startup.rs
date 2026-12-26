use engine::Engine;

/// Run the C runtime and static initializers before a probe enters game code.
/// Each probe supplies its own allocator initializer at 00fb66a0.
pub fn start(e: &mut Engine, start_allocator: fn(&mut Engine)) {
    // The C runtime's start as the host runs it (`mainCRTStartup`): `_heap_init(1)`, `__mtinit` (the
    // locks `atexit` takes), `_RTC_Initialize`, `_ioinit`, `_FPinit` and `_initp_misc_cfltcvt_tab`.
    e.call(0x00ed_db6a, &[1]);
    e.call(0x00ed_1327, &[]);
    e.call(0x00ed_db1e, &[]);
    e.call(0x00ed_7e18, &[]);
    let fp_init = e.mem.u32(0x010f_1f1c);
    if fp_init != 0 {
        e.call(fp_init, &[1]);
    }
    e.call(0x00ed_248e, &[]);
    engine::static_init::run(e, &[(0x00fb_66a0, start_allocator)]);
}
