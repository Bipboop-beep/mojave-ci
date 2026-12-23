use engine_core::prelude::*;
const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;

// Typed from 00dbda50
pub fn hkp_packfile_writer_set_contents(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    last: u32,
) {
    let vtable = e.mem.u32(this.addr());
    let source = e.mem.u32(SOURCE_OBJECT_GLOBAL);
    let registry = e.vcall(source, 0x14, &args![]).u32();
    let target = e.mem.u32(vtable + 0xc);
    e.call(target, &args![this, object, class, registry, last]);
}
