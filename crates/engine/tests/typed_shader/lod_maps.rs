use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{lod_maps, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

const MAP_SLOTS: u32 = 0x0e30_0000;

const MAP_VTABLE: u32 = 0x0e31_0000;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bd_5a60, lod_maps::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            e.register(MAP_SLOTS + 8, |_, _| Ret::default());
            e.register(MAP_SLOTS + 0x70, |_, _| 0x7171u32.into_ret());
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x18, 0x5151);
            e.mem.set_u16(this + 0x9c, 0xe4);
            e.mem.set_u32(this + 0x94, 0x9000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5a60, lod_maps::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            e.register(MAP_SLOTS + 8, |_, _| Ret::default());
            e.register(MAP_SLOTS + 0x70, |_, _| 0x7171u32.into_ret());
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x18, 0x5151);
            e.mem.set_u16(this + 0x9c, 0xe4);
            e.mem.set_u32(this + 0x94, 0x9000);
            for offset in [0x30, 0x34] {
                let map = e.mem.alloc(0x20);
                e.mem.set_u32(map, MAP_VTABLE);
                e.mem.set_u32(map + 4, 1);
                e.mem.set_u32(this + offset, map);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
