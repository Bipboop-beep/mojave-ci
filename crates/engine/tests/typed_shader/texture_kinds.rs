const MAKING_FLAG_011F4AC0: u32 = 0x011f_4ac0;

const MAKING_FORMAT_011AB3C8: u32 = 0x011a_b3c8;

const FLAG_011AB3C4: u32 = 0x011a_b3c4;

const SETTING_011BF400: u32 = 0x011b_f400;

const KEEP_SIZE_011F9183: u32 = 0x011f_9183;

const RENDERER_011F9508: u32 = 0x011f_9508;

const MAKE_SURFACE_00EE8330: u32 = 0x00ee_8330;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const TEXTURE_CONSTRUCT_00B6B380: u32 = 0x00b6_b380;

const MANAGER_WORD: u32 = 0x0abc_0000;

const SURFACE: u32 = 0x0d00_0000;

const OBJECT: u32 = 0x0d10_0000;

const NAME: u32 = 0x0d20_0008;

const RENDERER: u32 = 0x0d30_0000;

const SEEN: u32 = 0x0d40_0000;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{texture_kinds, SHADER};

const QUERY_00B6C200: u32 = 0x00b6_c200;

const RENDERER_WIDTH_00B6C1A0: u32 = 0x00b6_c1a0;

const RENDERER_HEIGHT_00B6C1D0: u32 = 0x00b6_c1d0;

const WIDTH_011F9430: u32 = 0x011f_9430;

const HEIGHT_011F9434: u32 = 0x011f_9434;

const SIZE_01200054: u32 = 0x0120_0054;

const WIDTH_011AD814: u32 = 0x011a_d814;

const HEIGHT_011AD818: u32 = 0x011a_d818;

const EXTRA_011AD810: u32 = 0x011a_d810;

const WIDTH_011AD81C: u32 = 0x011a_d81c;

const HEIGHT_011AD820: u32 = 0x011a_d820;

const SIZE_011ADBC8: u32 = 0x011a_dbc8;

const SIZE_011AD830: u32 = 0x011a_d830;

const FORMAT_011AD870: u32 = 0x011a_d870;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const HALF_01011588: u32 = 0x0101_1588;

const TARGET: u32 = 0x0f00_1000;

const TARGET_WIDTH: u32 = 0x0f00_208c;

const TARGET_HEIGHT: u32 = 0x0f00_2090;

fn rig(e: &mut Engine, target: (u32, u32), helpers: (u32, u32), query: i32) -> (u32, u32) {
    e.map(0x0109_9000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x011a_d000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.map(0x0120_0000, 0x1000);
    e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32.to_bits());
    e.set_global(HALF_01011588, 0.5f64.to_bits());
    e.set_global(WIDTH_011F9430, 0xffff_fffdu32);
    e.set_global(HEIGHT_011F9434, 0x0000_0402u32);
    e.set_global(SIZE_01200054, 0x54u32);
    e.set_global(WIDTH_011AD814, 0x814u32);
    e.set_global(HEIGHT_011AD818, 0x818u32);
    e.set_global(EXTRA_011AD810, 0x810u32);
    e.set_global(WIDTH_011AD81C, 0x81cu32);
    e.set_global(HEIGHT_011AD820, 0x820u32);
    e.set_global(SIZE_011ADBC8, 0xbc8u32);
    e.set_global(SIZE_011AD830, 0x1234_0830u32);
    e.set_global(FORMAT_011AD870, 0x870u32);
    let mut renderer_slots = vec![0u32; 0x33];
    renderer_slots[0x32] = 0x0f00_00c8;
    e.put_vtable(0x0f00_0000, &renderer_slots);
    let renderer = e.mem.alloc(4);
    e.mem.set_u32(renderer, 0x0f00_0000);
    e.register(0x0f00_00c8, |_, _| TARGET.into_ret());
    let mut target_slots = vec![0u32; 0x25];
    target_slots[0x23] = TARGET_WIDTH;
    target_slots[0x24] = TARGET_HEIGHT;
    e.put_vtable(0x0f00_2000, &target_slots);
    e.map(TARGET, 0x10);
    e.mem.set_u32(TARGET, 0x0f00_2000);
    e.mem.set_u32(TARGET + 4, target.0);
    e.mem.set_u32(TARGET + 8, target.1);
    e.register(TARGET_WIDTH, |e, a| {
        assert_eq!(a[1], 0);
        e.mem.u32(a[0] + 4).into_ret()
    });
    e.register(TARGET_HEIGHT, |e, a| {
        assert_eq!(a[1], 0);
        e.mem.u32(a[0] + 8).into_ret()
    });
    e.register_double(RENDERER_WIDTH_00B6C1A0, move |_, _| helpers.0.into_ret());
    e.register_double(RENDERER_HEIGHT_00B6C1D0, move |_, _| helpers.1.into_ret());
    e.register_double(QUERY_00B6C200, move |_, _| (query as u32).into_ret());
    let out = e.mem.alloc(0x20);
    (renderer, out)
}

const TARGET_SLOT_C8: u32 = 0x0e10_0000;

const SURFACE_SLOT_B0: u32 = 0x0e10_0010;

fn surfaces(e: &mut Engine, target: bool, surface: bool) -> (u32,) {
    let renderer = e.mem.alloc(4);
    let target_object = e.mem.alloc(4);
    let surface_object = e.mem.alloc(0x10);
    e.mem.set_u32(surface_object + 8, 7);
    e.mem.set_u32(surface_object + 0xc, 9);
    e.put_vtable(0x0e00_0000, &vec![TARGET_SLOT_C8; 0x33]);
    e.put_vtable(0x0e00_1000, &vec![SURFACE_SLOT_B0; 0x2d]);
    e.mem.set_u32(renderer, 0x0e00_0000);
    e.mem.set_u32(target_object, 0x0e00_1000);
    let t = if target { target_object } else { 0 };
    let s = if surface { surface_object } else { 0 };
    e.register_double(TARGET_SLOT_C8, move |_, _| t.into_ret());
    e.register_double(SURFACE_SLOT_B0, move |_, a| {
        assert_eq!(a[1], 0);
        s.into_ret()
    });
    (renderer,)
}

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const NAMED_BLOCK_011FA050: u32 = 0x011f_a050;

const NAMED_BLOCK_011FA054: u32 = 0x011f_a054;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const MAKE_TEXTURE_00B6B610: u32 = 0x00b6_b610;

const MAKE_FIXED_STRING_00A5B690: u32 = 0x00a5_b690;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn describe() {
    for kind in 0..=0x34u32 {
        for (width, override_size) in [(1279u32, 0u8), (1921, 0), (1921, 1)] {
            Diff::new(entry!(
                0x00b6_c2c0,
                texture_kinds::describe(Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
            ))
            .with(check)
            .setup(move |e, _| {
                let (renderer, o) = rig(e, (width, 1081), (1535, 809), 7);
                e.mem.set_u8(0x011f_9426, override_size);
                for i in 0..6 {
                    e.mem.set_u32(o + i * 4, 0xdead_0000 + i);
                }
                vec![renderer, kind, o, o + 4, o + 8, o + 12, o + 16, o + 20]
            })
            .run()
            .assert_same();
        }
    }
}
#[test]
fn width() {
    Diff::new(entry!(0x00b6_c1a0, texture_kinds::width(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, true, true);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_c1a0, texture_kinds::width(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, true, false);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_c1a0, texture_kinds::width(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, false, true);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn height() {
    Diff::new(entry!(0x00b6_c1d0, texture_kinds::height(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, true, true);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_c1d0, texture_kinds::height(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, true, false);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_c1d0, texture_kinds::height(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (renderer,) = surfaces(e, false, true);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn samples() {
    for v in [-1i32, 0, 1, 2, 16, 17] {
        Diff::new(entry!(0x00b6_c200,texture_kinds::samples(i32)->u32))
            .setup(move |_, _| args![v].to_vec())
            .with(check)
            .run()
            .assert_same();
    }
}
#[test]
fn free_blocks() {
    Diff::new(entry!(0x00b6_c130, texture_kinds::free_blocks()))
        .with(check)
        .setup(|e, _| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_a000, 0x1000);
            e.mem.set_u32(NULL_NAME_0109B220, 0x7770);
            e.register(IMPORT_INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
            let first = e.mem.alloc(4);
            e.mem.set_u32(first, 0x8008);
            let second = e.mem.alloc(4);
            e.mem.set_u32(second, 0x7770);
            e.mem.set_u32(NAMED_BLOCK_011FA050, first);
            e.mem.set_u32(NAMED_BLOCK_011FA054, second);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn release() {
    Diff::new(entry!(0x00b6_d130, texture_kinds::release(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.put_vtable(0x0f00_1000, &[0, 0x0f00_0004]);
            e.register(0x0f00_0004, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0f00_1000);
            e.mem.set_u32(object + 4, 1);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0xac, object);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn acquire() {
    Diff::new(entry!(0x00b6_d370, texture_kinds::acquire(Ptr, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            const NAME: u32 = 0x0d20_0008;
            const OBJECT: u32 = 0x0d10_0000;

            for page in [
                0x011f_4000u32,
                0x011a_b000,
                0x011b_f000,
                0x011f_9000,
                0x0109_b000,
            ] {
                e.map(page, 0x1000);
            }
            e.map(NAME - 8, 0x10);
            e.register(QUERY_00B6C200, |_, _| 0u32.into_ret());
            e.register(MAKE_FIXED_STRING_00A5B690, |_, _| NAME.into_ret());
            e.register(MAKE_TEXTURE_00B6B610, |_, _| OBJECT.into_ret());
            e.register(IMPORT_INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0xa8, 0xabc0);
            args![this, 0x5000u32, 8u32, 0x99u32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
}

fn record(e: &mut Engine, block: u32) {
    for i in 0..3 {
        let w = e.mem.u32(block + 4 * i);
        e.mem.set_u32(SEEN + 4 * i, w);
    }
    let flag = e.global::<u8>(MAKING_FLAG_011F4AC0);
    e.mem.set_u8(SEEN + 0xc, flag);
    let format = e.global::<u32>(MAKING_FORMAT_011AB3C8);
    e.mem.set_u32(SEEN + 0x10, format);
    let byte = e.global::<u8>(FLAG_011AB3C4);
    e.mem.set_u8(SEEN + 0x14, byte);
    let word = e.global::<u32>(SETTING_011BF400);
    e.mem.set_u32(SEEN + 0x18, word);
}
fn maker(e: &mut Engine, keep_size: bool, surface: u32, allocation: u32) -> (u32,) {
    for page in [
        0x011f_4000u32,
        0x011a_b000,
        0x011b_f000,
        0x011f_9000,
        0x0109_b000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(SEEN, 0x100);
    e.map(NAME - 8, 0x10);
    e.set_global::<u8>(KEEP_SIZE_011F9183, u8::from(keep_size));
    e.set_global::<u32>(RENDERER_011F9508, RENDERER);
    e.set_global::<u8>(FLAG_011AB3C4, 1);
    e.set_global::<u32>(SETTING_011BF400, 1);
    let this = e.mem.alloc(0xb0);
    e.mem.set_u32(this + 0xa8, MANAGER_WORD);
    e.register_double(MAKE_SURFACE_00EE8330, move |e, a| {
        record(e, a[2]);
        surface.into_ret()
    });
    e.register_double(NI_ALLOCATE, move |_, _| allocation.into_ret());
    e.register(TEXTURE_CONSTRUCT_00B6B380, |_, a| a[0].into_ret());
    e.register(MAKE_FIXED_STRING_00A5B690, |_, _| NAME.into_ret());
    e.register(MAKE_TEXTURE_00B6B610, |e, a| {
        record(e, a[3]);
        assert_eq!(e.mem.u32(a[0]), NAME);
        OBJECT.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |_, _| 0u32.into_ret());
    (this,)
}

#[test]
fn make() {
    for (keep, surface, allocation, w, h, format, flags, samples) in [
        (false, 0, 0, 0x300, 0x1_0120, 0, 0x40, 4),
        (true, 0, 0, 0x300, 0x200, 0x15, 0x18c, 3),
        (false, SURFACE, OBJECT, 3, 2, 0, 0x10, 2),
        (false, 0, OBJECT, 3, 2, 0, 0x10, 2),
        (false, SURFACE, 0, 3, 2, 0, 0x10, 2),
    ] {
        Diff::new(entry!(0x00b6_d170, texture_kinds::make_target(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) ->u32)).with(check).setup(move |e,_|{let (this,)=maker(e,keep,surface,allocation);vec![this,1,w,h,format,5,flags,7,samples,0x99,0x77]}).run().assert_same();
    }
}
