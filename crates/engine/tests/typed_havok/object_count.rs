use engine_core::prelude::*;

#[path = "../typed_ai/locks.rs"]
mod locks;

pub fn install(e: &mut Engine) {
    const REF_OBJECT_COUNT: u32 = 0x011f_4400;
    locks::install(e);
    e.map(REF_OBJECT_COUNT, 4);
    e.set_global(REF_OBJECT_COUNT, 7u32);
}
