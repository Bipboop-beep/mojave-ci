use engine_core::prelude::*;

pub fn mobile_base_destruction(e: &mut Engine) {
    const OBJECTS: u32 = 0x0071_7e50;
    const TEMPORARY: u32 = 0x0040_77c0;
    let empty = e.mem.alloc(0x30);
    e.register_double(OBJECTS, move |_, _| empty.into_ret());
    e.register(TEMPORARY, |_, _| 1u32.into_ret());
    for address in [0x0040_fbf0, 0x0040_fba0, 0x0055_a430] {
        e.register(address, |_, _| Ret::default());
    }
}
