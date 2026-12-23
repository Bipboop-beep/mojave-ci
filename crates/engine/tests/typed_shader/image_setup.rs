use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{image_setup, SHADER};

const IMAGE_SPACE_PREPARE_00B8B3F0: u32 = 0x00b8_b3f0;

const IMAGE_SPACE_RENDER_EFFECT_00B97550: u32 = 0x00b9_7550;

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const TEXTURE_MANAGER_BORROW_00B6E110: u32 = 0x00b6_e110;

const TEXTURE_MANAGER_RETURN_RENDERED_TEXTURE: u32 = 0x00b6_da10;

const TLS_WORD_2B4: u32 = 0x2b4;

const DEVICE_HOLDER_011F4748: u32 = 0x011f_4748;

const DEVICE_SET_SCISSOR_RECT: u32 = 0x12c;

const EFFECT_ACTIVE: u32 = 0x0066_0018;

fn engine(e: &mut Engine, count: u32, present: u32, active: u32) -> (u32, u32, u32) {
    e.map(0x011f_9000, 0x1000);
    e.mem.set_u32(TEXTURE_MANAGER_011F91A8, 0x0077_0000);
    e.register(IMAGE_SPACE_PREPARE_00B8B3F0, |_, _| Ret::default());
    e.register(IMAGE_SPACE_RENDER_EFFECT_00B97550, |_, _| Ret::default());
    e.register(TEXTURE_MANAGER_BORROW_00B6E110, |_, _| 0xb0b0u32.into_ret());
    e.register(TEXTURE_MANAGER_RETURN_RENDERED_TEXTURE, |_, _| {
        Ret::default()
    });
    e.register(EFFECT_ACTIVE, |e, a| e.mem.u8(a[0] + 4).into_ret());
    let vtable = e.mem.alloc(0x1c);
    e.mem.set_u32(vtable + 0x18, EFFECT_ACTIVE);
    let this = e.mem.alloc(0x31c);
    let slots = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        if present & (1 << i) != 0 {
            let effect = e.mem.alloc(8);
            e.mem.set_u32(effect, vtable);
            e.mem.set_u8(effect + 4, u8::from(active & (1 << i) != 0));
            e.mem.set_u32(slots + i * 4, effect);
        }
    }
    e.mem.set_u32(this + 8, slots);
    e.mem.set_u32(this + 0x1ec, count.wrapping_sub(1));
    e.mem.set_u32(this + 0x318, 0x3180);
    let source = e.mem.alloc(4);
    e.mem.set_u32(source, 0x5000);
    let destination = e.mem.alloc(4);
    e.mem.set_u32(destination, 0xd000);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_WORD_2B4, 9);
    (this, source, destination)
}

const MEMSET: u32 = 0x00ec_61c0;

const ALLOCATE_00AA1070: u32 = 0x00aa_1070;

const IMAGE_SPACE_MANAGER_INITIALIZE: u32 = 0x00b9_77d0;

fn memset(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        e.mem.set_u8(a[0] + i, a[1] as u8);
    }
    a[0].into_ret()
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn render_chain() {
    Diff::new(entry!(
        0x00b9_7900,
        image_setup::render_chain(Ptr, u32, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, source, destination) = engine(e, 0, 0, 0);
        [this, 0x42, source, destination].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_7900,
        image_setup::render_chain(Ptr, u32, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, source, destination) = engine(e, 4, 0b1111, 0b1011);
        [this, 0x42, source, destination].to_vec()
    })
    .run()
    .assert_same();
    for mode in [2, 3] {
        Diff::new(entry!(
            0x00b9_7900,
            image_setup::render_chain(Ptr, u32, Ptr, Ptr)
        ))
        .with(check)
        .setup(move |e, _| {
            let (this, source, destination) = engine(e, 3, 0b101, 0b101);
            e.mem.set_u32(this + 0x1e8, mode);
            [this, 0x42, source, destination].to_vec()
        })
        .run()
        .assert_same();
    }
    Diff::new(entry!(
        0x00b9_7900,
        image_setup::render_chain(Ptr, u32, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, source, destination) = engine(e, 2, 0b11, 0b11);
        e.mem.set_u32(this + 0x1e8, 1);
        [this, 0x42, source, destination].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn scissor() {
    Diff::new(entry!(
        0x00b9_7d20,
        image_setup::scissor(u32, u32, u32, u32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        e.map(0x011f_4000, 0x1000);
        e.map(0x011f_f000, 0x1000);
        let holder = e.mem.alloc(0x28c);
        let device = e.mem.alloc(4);
        let vtable = e.mem.alloc(0x130);
        e.mem.set_u32(vtable + DEVICE_SET_SCISSOR_RECT, 0x0066_012c);
        e.mem.set_u32(device, vtable);
        e.mem.set_u32(holder + 0x288, device);
        e.mem.set_u32(DEVICE_HOLDER_011F4748, holder);
        e.register(0x0066_012c, |e, a| {
            let rect: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + i * 4)).collect();
            assert_eq!(rect, vec![1, 2, 3, 4]);
            Ret::default()
        });
        [1, 2, 3, 4, 1].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_7d20,
        image_setup::scissor(u32, u32, u32, u32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        e.map(0x011f_4000, 0x1000);
        e.map(0x011f_f000, 0x1000);
        let holder = e.mem.alloc(0x28c);
        let device = e.mem.alloc(4);
        let vtable = e.mem.alloc(0x130);
        e.mem.set_u32(vtable + DEVICE_SET_SCISSOR_RECT, 0x0066_012c);
        e.mem.set_u32(device, vtable);
        e.mem.set_u32(holder + 0x288, device);
        e.mem.set_u32(DEVICE_HOLDER_011F4748, holder);
        e.register(0x0066_012c, |e, a| {
            let rect: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + i * 4)).collect();
            assert_eq!(rect, vec![1, 2, 3, 4]);
            Ret::default()
        });
        [1, 2, 3, 4, 0xffff_ffff].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b9_7a80, image_setup::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x31c);
            for offset in (0..0x31c).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            e.register(ALLOCATE_00AA1070, |_, _| 0x0abc_0000u32.into_ret());
            e.register(MEMSET, memset);
            e.register(IMAGE_SPACE_MANAGER_INITIALIZE, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 0x1ec), 0xffff_ffff);
                assert_eq!(e.mem.u32(a[0] + 0x14), 0);
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00b9_7c10, image_setup::initialize()))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_f000, 0x1000);
            e.register(MEMSET, memset);
            vec![]
        })
        .run()
        .assert_same();
}
