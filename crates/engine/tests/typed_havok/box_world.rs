use engine_core::{Engine, Ret};

const PHYSICS: u32 = 8;
const BYTES: u32 = 0x80;
const PROPERTIES: u32 = 0x78;
const COUNT: u32 = 0x7c;
const DEFAULT_KEY: u32 = 0x011f_4280;
const ADD_PROPERTY: u32 = 0x00cd_2be0;
const APPLIED_POSITION: u32 = 0x0062_19f0;

fn write_property(e: &mut Engine, object: u32, key: u32, value: u32) {
    let property = e.mem.alloc(0x10);
    e.mem.set_u32(object + PROPERTIES, property);
    e.mem.set_u32(object + COUNT, 1);
    e.mem.set_u32(property, key);
    e.mem.set_u32(property + 8, value);
}

pub fn body(e: &mut Engine, wrapper: u32, scene: u32) {
    let object = e.mem.alloc(BYTES);
    e.mem.set_u32(wrapper + PHYSICS, object);
    if scene != 0 {
        write_property(e, object, DEFAULT_KEY, scene);
    }
    e.register(ADD_PROPERTY, |e, a| {
        write_property(e, a[0], a[1], a[2]);
        Ret::default()
    });
}

pub fn position(e: &mut Engine, controller: u32, vector: u32) {
    const HAVOK_SCALE: u32 = 0x011c_582c;
    e.map(HAVOK_SCALE, 4);
    e.mem.set_f32(HAVOK_SCALE, 0.125);
    const UNMARK: u32 = 0x94;
    let mut table = e.mem.u32(controller);
    if table == 0 {
        table = e.mem.alloc(0x100);
        e.mem.set_u32(controller, table);
    }
    e.mem.set_u32(table + UNMARK, table + UNMARK);
    e.register(table + UNMARK, |_, _| Ret::default());
    let proxy = e.mem.alloc(BYTES);
    e.mem.set_u32(controller + PHYSICS, proxy);
    const SHAPE_PHANTOM: u32 = 0x30;
    const MOTION_STATE: u32 = 0x18;
    const TRANSLATION: u32 = 0x30;
    let phantom = e.mem.alloc(MOTION_STATE + 4);
    e.mem.set_u32(proxy + SHAPE_PHANTOM, phantom);
    e.mem
        .set_u32(phantom + MOTION_STATE, vector.wrapping_sub(TRANSLATION));
    e.register(APPLIED_POSITION, |_, _| Ret::default());
}
