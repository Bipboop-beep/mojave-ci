use engine_core::prelude::*;

pub fn install(e: &mut Engine) {
    const WRITER: u32 = 0x010c_e448;
    const DELETE: u32 = 0x00ff_ab80;
    const WRITE: u32 = 0x00ff_ab84;
    e.put_vtable(WRITER, &[DELETE, 0, 0, 0, WRITE]);
    e.register(DELETE, |_, _| Ret::default());
    e.register(WRITE, |_, a| a[2].into_ret());
}
