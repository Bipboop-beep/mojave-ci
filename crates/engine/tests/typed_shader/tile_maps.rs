const NI_ALLOCATE: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT: u32 = 0x00b7_e330;

const MAP_ADD_ENTRY: u32 = 0x0e72_0008;

const MAP_ADD_PREDEFINED: u32 = 0x0e72_0068;

const MAP_LOOKUP: u32 = 0x0e72_0070;

const MAP_VTABLE: u32 = 0x0e73_0000;

const REFERENCE_DELETE: u32 = 0x0e70_0000;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tile_maps, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bc_aff0, tile_maps::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            map_rig(e);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_aff0, tile_maps::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            map_rig(e);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x30, 1);
            e.mem.set_u32(this + 0x34, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

pub(super) fn map_rig(e: &mut Engine) {
    super::bolt::rig(e);
    let mut slots = vec![0u32; 0x1d];
    slots[1] = REFERENCE_DELETE;
    slots[2] = MAP_ADD_ENTRY;
    slots[0x1a] = MAP_ADD_PREDEFINED;
    slots[0x1c] = MAP_LOOKUP;
    e.register(MAP_LOOKUP, |_, a| (a[1] + 1).into_ret());
    e.put_vtable(MAP_VTABLE, &slots);
    e.register(MAP_ADD_ENTRY, |_, _| Ret::default());
    e.register(MAP_ADD_PREDEFINED, |_, _| Ret::default());
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(CONSTANT_MAP_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], MAP_VTABLE);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 0x10, a[1]);
        e.mem.set_u32(a[0] + 0x14, a[2]);
        a[0].into_ret()
    });
}
