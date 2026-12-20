use engine_core::prelude::*;
#[path = "../typed_ai/locks.rs"]
pub(crate) mod locks;
const NO_LOD_FAR_DISTANCE_MIN: u32 = 0x0120_3124;
const NO_LOD_FAR_DISTANCE_MAX: u32 = 0x0120_3130;
const NO_LOD_FAR_DISTANCE_PCT: u32 = 0x0120_313c;
const NEAR_DISTANCE: u32 = 0x0120_3148;
const DEFAULT_FOV: u32 = 0x0120_3154;
const AUTO_VIEW_LOW_FRAME_RATE: u32 = 0x0120_3198;
const AUTO_VIEW_HI_FRAME_RATE: u32 = 0x0120_31a4;
const AUTO_VIEW_MIN_DISTANCE: u32 = 0x0120_31b0;
const MENU_FAR_DISTANCE: u32 = 0x0108_3c64;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const HALF: u32 = 0x0101_1588;
const ASPECT_0_75: u32 = 0x0101_de30;
const AUTO_VIEW_STEP: u32 = 0x0102_0758;
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const ALLOCATE: u32 = 0x00aa_13e0;
const FREE_SIZED: u32 = 0x00aa_1460;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
#[path = "../typed_dispatch/ni_allocator.rs"]
pub(crate) mod ni_allocator;
const NI_CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;
const NI_CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
const NI_FRUSTUM_CONSTRUCT: u32 = 0x00a7_1b70;
const SET_NAME: u32 = 0x00a5_b950;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_RELEASE: u32 = 0x0043_81d0;
const FORMAT: u32 = 0x0040_6d00;
const CULLER_CONSTRUCT: u32 = 0x004a_0eb0;
const SCENE_GRAPH_FINISH: u32 = 0x0054_6780;
const TANGENT: u32 = 0x00ec_a590;
const FABS: u32 = 0x00ec_6cde;
const SLOT_GET_FAR_DISTANCE: u32 = 0x100;
const SLOT_RENDERER_TARGET: u32 = 0xcc;
const SLOT_RENDERER_DEFAULT_TARGET: u32 = 0xc8;
const SLOT_TARGET_BUFFER: u32 = 0xb0;
pub fn setup_engine(e: &mut Engine) {
    for address in [
        NO_LOD_FAR_DISTANCE_MIN,
        MENU_FAR_DISTANCE,
        DEGREES_TO_RADIANS,
        HALF,
        ASPECT_0_75,
        AUTO_VIEW_STEP,
        ONE,
        RENDERER_GLOBAL,
        EMPTY_FIXED_STRING,
        FRUSTUM_RECORD,
        BUFFER,
        TARGET_HOLDER,
    ] {
        map_page(e, address);
    }
    e.set_global(NO_LOD_FAR_DISTANCE_MIN, 100.0f32);
    e.set_global(NO_LOD_FAR_DISTANCE_MAX, 1100.0f32);
    e.set_global(NO_LOD_FAR_DISTANCE_PCT, 0.5f32);
    e.set_global(NEAR_DISTANCE, 10.0f32);
    e.set_global(DEFAULT_FOV, 75.0f32);
    e.set_global(AUTO_VIEW_LOW_FRAME_RATE, 20i32);
    e.set_global(AUTO_VIEW_HI_FRAME_RATE, 40i32);
    e.set_global(AUTO_VIEW_MIN_DISTANCE, 2000i32);
    e.set_global(MENU_FAR_DISTANCE, 20480.0f32);
    e.set_global(DEGREES_TO_RADIANS, f64::from_bits(0x3f91_df46_a000_0000));
    e.set_global(HALF, 0.5f64);
    e.set_global(ASPECT_0_75, 0.75f64);
    e.set_global(AUTO_VIEW_STEP, 10.0f64);
    e.set_global(ONE, 1.0f64);
    e.set_global(ZERO, 0.0f64);
    for address in [
        NI_FRUSTUM_CONSTRUCT,
        SET_NAME,
        FIXED_STRING_RELEASE,
        FORMAT,
        SCENE_GRAPH_FINISH,
        ni_allocator::FREE,
        MEMORY_DEALLOCATE,
        FREE_SIZED,
        NOTHING,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x004b_0310, |e, a| {
        let child = e.mem.u32(a[2]);
        let count = e.mem.u32(child + 4);
        e.mem.set_u32(child + 4, count + 1);
        Ret::default()
    });
    for address in [NI_CAMERA_CONSTRUCT, CULLER_CONSTRUCT] {
        e.register(address, |e, a| {
            e.mem.set_u32(a[0], OBJECT_VTABLE);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    e.register(ALLOCATE, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(MEMORY_ALLOCATE, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    // A handle with a reference count 8 bytes before it.
    e.register(FIXED_STRING_CREATE, |e, _| {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, 1);
        Ret {
            eax: block + 8,
            ..Ret::default()
        }
    });
    locks::install(e);
    ni_allocator::install(e);
    e.map(0x011c_1000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    for address in [0x00fd_f05c, 0x00fd_f100] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(NI_CAMERA_SET_VIEW_FRUSTUM, |e, a| {
        for word in 0..7 {
            let value = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(FRUSTUM_RECORD + 4 * word, value);
        }
        Ret::default()
    });
    e.register(TANGENT, |_, a| Ret {
        st0: f64::take(a, &mut 0).tan(),
        ..Ret::default()
    });
    e.register(FABS, |_, a| Ret {
        st0: f64::take(a, &mut 0).abs(),
        ..Ret::default()
    });
    e.register(FAR_DISTANCE, |_, _| Ret {
        st0: SLOT_FAR,
        ..Ret::default()
    });
    e.register(TARGET_BUFFER, |_, _| Ret {
        eax: BUFFER,
        ..Ret::default()
    });
    e.register(RENDERER_DEFAULT_TARGET, |_, _| Ret {
        eax: 0x1234,
        ..Ret::default()
    });
    e.register(RENDERER_TARGET, |e, _| Ret {
        eax: e.mem.u32(TARGET_HOLDER),
        ..Ret::default()
    });
    let mut table = vec![NOTHING; 0x48];
    table[(SLOT_GET_FAR_DISTANCE / 4) as usize] = FAR_DISTANCE;
    e.put_vtable(GRAPH_VTABLE, &table);
    e.put_vtable(0x010c_2714, &table);
    let mut table = vec![NOTHING; 0x48];
    table[(SLOT_RENDERER_TARGET / 4) as usize] = RENDERER_TARGET;
    table[(SLOT_RENDERER_DEFAULT_TARGET / 4) as usize] = RENDERER_DEFAULT_TARGET;
    e.put_vtable(RENDERER_VTABLE, &table);
    let mut table = vec![NOTHING; 0x48];
    table[(SLOT_TARGET_BUFFER / 4) as usize] = TARGET_BUFFER;
    e.put_vtable(TARGET_VTABLE, &table);
    e.put_vtable(OBJECT_VTABLE, &[NOTHING; 0x48]);
}
const GRAPH_VTABLE: u32 = 0x7500_0000;
const RENDERER_VTABLE: u32 = 0x7500_1000;
const TARGET_VTABLE: u32 = 0x7500_2000;
pub const OBJECT_VTABLE: u32 = 0x7500_3000;
const FAR_DISTANCE: u32 = 0x7501_0000;
const NOTHING: u32 = 0x7501_1000;
const RENDERER_TARGET: u32 = 0x7501_2000;
const RENDERER_DEFAULT_TARGET: u32 = 0x7501_3000;
const TARGET_BUFFER: u32 = 0x7501_4000;
const FRUSTUM_RECORD: u32 = 0x7600_0000;
const BUFFER: u32 = 0x7600_1000;
const TARGET_HOLDER: u32 = 0x7600_2000;
const SLOT_FAR: f64 = 1000.0;

fn map_page(e: &mut Engine, address: u32) {
    e.map(address & !0xfff, 0x1000);
}
