use engine_core::prelude::*;

const ENTRY_POINT_TABLE: u32 = 0x0119_6ee0;
pub(super) const FUNCTION_ARGUMENT_COUNTS: u32 = 0x0119_7400;
pub(super) const FUNCTION_TABLE: u32 = 0x0119_7390;

pub(super) fn actor(
    e: &mut Engine,
    number: u32,
    filter: impl Into<Option<u32>>,
    conditions: bool,
    handler: fn(&mut Engine, &[u32]) -> Ret,
) -> u32 {
    let filter = filter.into();
    const ENTRY_SIZE: u32 = 0x10;
    let entry = ENTRY_POINT_TABLE + number * ENTRY_SIZE;
    e.map(entry, ENTRY_SIZE);
    e.mem.set_u32(entry, 0x0105_0000);
    let filters = if filter.is_some() { 2u8 } else { 1 };
    e.mem.set_u8(entry + 4, filters);
    e.mem.set_u8(entry + 0xc, 1);
    e.map(FUNCTION_ARGUMENT_COUNTS, 0x10);
    e.mem.set_u8(FUNCTION_ARGUMENT_COUNTS + 4, 1);
    e.map(FUNCTION_TABLE, 0x30);
    e.mem.set_u32(FUNCTION_TABLE + 0x18, 0x0650_0000);
    e.register(0x0650_0000, handler);
    e.register(0x005b_5e40, |_, _| Ret::default());
    let perk_vtable = e.mem.alloc(12);
    for (slot, target) in [(0u32, 0x0650_0100u32), (4, 0x0650_0104), (8, 0x0650_0108)] {
        e.mem.set_u32(perk_vtable + slot, target);
    }
    e.register_double(0x0650_0100, move |e, a| {
        assert_eq!(a[1], u32::from(filters));
        if let Some(filter) = filter {
            assert_eq!(e.mem.u32(a[2] + 4), filter);
        }
        conditions.into_ret()
    });
    e.register(0x0650_0104, |_, _| 2u32.into_ret());
    e.register(0x0650_0108, |_, _| 0x99u32.into_ret());
    let perk = e.mem.alloc(4);
    e.mem.set_u32(perk, perk_vtable);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, perk);
    let actor_vtable = e.mem.alloc(0x4b0);
    e.mem.set_u32(actor_vtable + 0x4ac, 0x0650_0200);
    e.register_double(0x0650_0200, move |_, _| list.into_ret());
    let actor = e.mem.alloc(4);
    e.mem.set_u32(actor, actor_vtable);
    actor
}
