use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{decal_passes, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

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

const PASS_POOL_0126F72C: u32 = 0x0126_f72c;

const POOL_GROW_00E80420: u32 = 0x00e8_0420;

const RELEASE_RENDER_STATES_00E7F6B0: u32 = 0x00e7_f6b0;

pub(super) fn pool(e: &mut Engine, passes: &[u32]) -> u32 {
    if !e.mem.is_mapped(0x0126_f000) {
        e.map(0x0126_f000, 0x1000);
    }
    let pool = e.mem.alloc(0x14);
    let elements = e.mem.alloc(0x20);
    for (index, pass) in passes.iter().enumerate() {
        e.mem.set_u32(elements + 4 * index as u32, *pass);
    }
    e.mem.set_u32(pool, elements);
    e.mem.set_u32(pool + 4, 8);
    e.mem.set_u32(pool + 8, passes.len() as u32);
    e.mem.set_u32(pool + 0x10, 4);
    e.set_global::<u32>(PASS_POOL_0126F72C, pool);
    pool
}

fn engine(e: &mut Engine) {
    rig(e);
    e.register(NEW_RENDER_STATES_00E7F5D0, |_, _| 0x0e90_0000u32.into_ret());
    e.register(RELEASE_RENDER_STATES_00E7F6B0, |_, _| Ret::default());
}

const NEW_PASSES_00E80390: u32 = 0x00e8_0390;

const SET_REALLOC_00A311E0: u32 = 0x00a3_11e0;

fn pool_grow_pool(e: &mut Engine, capacity: u32) -> u32 {
    let pool_grow_pool = e.mem.alloc(0x10);
    let elements = e.mem.alloc(4 * capacity.max(1));
    for index in 0..capacity {
        e.mem.set_u32(elements + 4 * index, 0x0e00_0000 + index);
    }
    e.mem.set_u32(pool_grow_pool, elements);
    e.mem.set_u32(pool_grow_pool + 4, capacity);
    e.mem.set_u32(pool_grow_pool + 8, capacity);
    e.mem.set_u32(pool_grow_pool + 0xc, 0x0e10_0000);
    e.register(SET_REALLOC_00A311E0, |e, a| {
        let used = e.mem.u32(a[0] + 8);
        let old = e.mem.u32(a[0]);
        let new = e.mem.alloc(4 * a[1]);
        for index in 0..used {
            let element = e.mem.u32(old + 4 * index);
            e.mem.set_u32(new + 4 * index, element);
        }
        e.mem.set_u32(a[0], new);
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(NEW_PASSES_00E80390, |e, a| {
        e.mem.alloc(0x68 * a[0]).into_ret()
    });
    pool_grow_pool
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::misc_arrays::MISC_ARRAYS)
        .goes_by_address(&[NEW_PASSES_00E80390])
}
#[test]
fn new_pass() {
    Diff::new(entry!(0x00e8_04d0, decal_passes::new_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let passes = [e.mem.alloc(0x70), e.mem.alloc(0x70), e.mem.alloc(0x70)];
            e.mem.set_u32(passes[0] + 0x30, 0x0e80_0000);
            pool(e, &passes);
            let old = e.mem.alloc(0x70);
            e.mem.set_u32(old + 0x64, 1);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, old);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_04d0, decal_passes::new_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x30, 0x0e90_0000);
            e.mem.set_u8(pass + 0x61, 7);
            pool(e, &[]);
            e.register_double(POOL_GROW_00E80420, move |e, a| {
                let elements = e.mem.u32(a[0]);
                e.mem.set_u32(elements, pass);
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, pass);
            e.mem.set_u32(pass + 0x64, 1);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00e8_0420, decal_passes::setup(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let pool_grow_pool = pool_grow_pool(e, 2);
            args![pool_grow_pool, 3u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_0420, decal_passes::setup(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let pool_grow_pool = pool_grow_pool(e, 0);
            args![pool_grow_pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
