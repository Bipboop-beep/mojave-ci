//! Differential fixtures for Havok debug display ops.
use engine as _;
mod hkdebugdisplay_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_ops::hkdebugdisplay_callback;
    use engine_typed::havok::debug_display_ops::HkDebugDisplay;
    use std::cell::RefCell;
    use std::rc::Rc;
    const THREE_F32: u32 = 0x0101_7718;

    const ARROW_HEAD_START: u32 = 0x0101_9de0;

    const ARROW_HEAD_WIDTH: u32 = 0x010c_69c4;

    const ARROW_HEAD_WIDTH_NEGATED: u32 = 0x010c_69c0;

    const ARROW_MINIMUM_LENGTH_SQUARED: u32 = 0x0104_da4c;

    const DISPLAY_LINE: u32 = 0x00c9_86c0;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const ONES_VECTOR: u32 = 0x010e_c7f0;

    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }

    fn install_arrow_constants(e: &mut Engine) {
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(ARROW_MINIMUM_LENGTH_SQUARED, 0.0001f32);
        e.set_global(ARROW_HEAD_START, 0.85f32);
        e.set_global(ARROW_HEAD_WIDTH, 0.15f32);
        e.set_global(ARROW_HEAD_WIDTH_NEGATED, -0.15f32);
        for lane in 0..4 {
            e.set_global(ONES_VECTOR + 4 * lane, 1.0f32);
        }
    }

    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }

    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }

    type Line = (Vec<u32>, [f32; 4], [f32; 4]);

    type Lines = Rc<RefCell<Vec<Line>>>;

    const SLOTS: u32 = 0x4a00_0000;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    const ABS_MASK: u32 = 0x0101_7d10;

    const DISPLAY_ARROW: u32 = 0x00c9_8880;

    const AMBIENT_BLUE: u32 = 0x010c_6850;

    const AMBIENT_GREEN: u32 = 0x0101_81bc;

    const BYTE_TO_UNIT: u32 = 0x0102_31e8;

    const DEBUG_DISPLAY_SINGLETON: u32 = 0x0126_81e0;

    const DISPLAY_TRIANGLE: u32 = 0x00c9_8720;

    const KEY_SCALE: u32 = 0x0101_6264;

    const LIGHT_ONE: [u32; 3] = [0x0101_6248, 0x0101_62c0, 0x0101_2068];

    const LIGHT_STRENGTH: u32 = 0x0101_77e8;

    const LIGHT_TWO: [u32; 3] = [0x0104_fe20, 0x0104_a494, 0x0101_2054];

    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;

    fn install_lighting_constants(e: &mut Engine) {
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for (address, value) in [
            (LIGHT_ONE[1], 2.0f32),
            (LIGHT_ONE[2], 1.0),
            (LIGHT_TWO[0], -3.0),
            (LIGHT_TWO[1], -2.0),
            (LIGHT_TWO[2], -1.0),
            (LIGHT_STRENGTH, 0.9),
            (AMBIENT_GREEN, 0.05),
            (AMBIENT_BLUE, 0.08),
            (KEY_SCALE, 0.75),
        ] {
            e.set_global(address, value);
        }
        e.set_global(BYTE_TO_UNIT, 1.0f64 / 255.0);
        for lane in 0..4 {
            e.set_global(ZERO_VECTOR + 4 * lane, 0.0f32);
        }
    }

    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;

    const DISPLAY_OFFSET_LINE: u32 = 0x00c9_8820;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const TRANSFORM_POINT: u32 = 0x00c7_f7a0;

    fn install_rotation_bias(e: &mut Engine) {
        for lane in 0..4 {
            e.set_global(ROTATION_BIAS + 4 * lane, -0.5f32);
        }
    }

    fn install_transform(e: &mut Engine, address: u32) {
        e.register(address, |e, a| {
            let marker = e.mem.f32(a[1]);
            let mut v = load_vec(e, a[2]);
            v[0] += marker;
            store_vec(e, a[0], v);
            Ret::default()
        });
    }

    fn transform_with_marker(e: &mut Engine, marker: f32) -> u32 {
        let at = aligned(e, 0x40);
        e.mem.set_f32(at, marker);
        at
    }

    const BONE_LENGTH_BELOW_FLOOR: u32 = 0x0101_e2bc;

    const BONE_LENGTH_FLOOR: u32 = 0x0101_ffa0;

    const BONE_LENGTH_LIMIT: u32 = 0x0101_7b78;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const DISPLAY_BONES: u32 = 0x00c9_98b0;

    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn arrow() {
        Diff::new(entry!(
            0x00c9_8880,
            hkdebugdisplay_callback::arrow(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let start: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let direction: [f32; 4] = [3.0, 0.0, 0.0, 0.0];
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_arrow_constants(e);
            let _lines = record_lines(e, DISPLAY_LINE);
            let start_at = vector_at(e, start);
            let direction_at = vector_at(e, direction);
            args![
                this,
                start_at,
                direction_at,
                0xff12_3456u32 + case.word(0),
                8u32,
                9u32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c9_86c0])
        .run()
        .assert_same();
    }

    #[test]
    fn plane() {
        Diff::new(entry!(
            0x00c9_8e60,
            hkdebugdisplay_callback::plane(Ptr<HkDebugDisplay>, u32, u32, f32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c9_8880])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let normal: [f32; 3] = [0.0, 0.0, 1.0];
            let offset: f32 = 2.0;
            let size: f32 = 2.0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            let _lines = record_lines(e, DISPLAY_LINE);
            let _arrows = record_lines(e, DISPLAY_ARROW);
            let plane_at = vector_at(e, [normal[0], normal[1], normal[2], offset]);
            let point_at = vector_at(e, [0.0; 4]);
            args![
                this,
                plane_at,
                point_at,
                size,
                0x55u32 + case.word(0),
                3u32,
                4u32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c9_86c0])
        .run()
        .assert_same();
    }

    #[test]
    fn lit_triangle() {
        Diff::new(entry!(
            0x00c9_9210,
            hkdebugdisplay_callback::lit_triangle(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00ca_bb30])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let argb: u32 = 0xff80_4020;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_lighting_constants(e);
            let display = e.mem.alloc(0x20);
            e.set_global(DEBUG_DISPLAY_SINGLETON, display);
            e.register(RGB_FROM_FLOATS, |_, _| Ret {
                eax: 0x1234_5678,
                ..Ret::default()
            });
            e.register(DISPLAY_TRIANGLE, |_, _| Ret::default());
            let a = vector_at(e, [0.0; 4]);
            let b = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
            let c = vector_at(e, [0.0, 1.0, 0.0, 0.0]);

            args![a, b, c, argb ^ case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00c9_8720])
        .run()
        .assert_same();
    }

    #[test]
    fn rotated_line() {
        Diff::new(entry!(
            0x00c9_9610,
            hkdebugdisplay_callback::rotated_line(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_8820])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let rotation: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
            let vector: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            install_transform(e, TRANSFORM_POINT);
            let _lines = record_lines(e, DISPLAY_OFFSET_LINE);
            let transform = transform_with_marker(e, 10.0);
            store_vec(e, transform + 0x10, rotation);
            let point = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
            let vector_at_address = vector_at(e, vector);
            args![
                this,
                transform,
                point,
                vector_at_address,
                0x99u32 + case.word(0),
                5u32,
                6u32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c7_f7a0])
        .run()
        .assert_same();
    }

    #[test]
    fn axis_arrows() {
        Diff::new(entry!(
            0x00c9_9720,
            hkdebugdisplay_callback::axis_arrows(Ptr<HkDebugDisplay>, u32, f32, u32, u32)
        ))
        .goes_by_address(&[0x00c9_8880])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let size: f32 = 2.0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_transform(e, TRANSFORM_POINT);
            let _arrows = record_lines(e, DISPLAY_ARROW);
            let transform = transform_with_marker(e, 10.0);
            args![this, transform, size, 7u32 + case.word(0), 8u32].to_vec()
        })
        .goes_by_address(&[0x00c7_f7a0])
        .run()
        .assert_same();
    }

    #[test]
    fn two_bones() {
        Diff::new(entry!(
            0x00c9_98b0,
            hkdebugdisplay_callback::two_bones(
                Ptr<HkDebugDisplay>,
                u16,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                f32,
                bool,
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let child: [f32; 3] = [3.0, 4.0, 0.0];
            let scale: f32 = 2.0;
            let draw_root: bool = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            install_transform(e, TRANSFORM_POINT);
            e.register(QUATERNION_SET_MUL, |e, a| {
                store_vec(e, a[0], [0.0, 0.0, 0.0, 1.0]);
                Ret::default()
            });
            e.set_global(BONE_LENGTH_LIMIT, 10.0f32);
            e.set_global(BONE_LENGTH_FLOOR, 0.5f64);
            e.set_global(BONE_LENGTH_BELOW_FLOOR, 0.25f32);
            let lines = record_lines(e, DISPLAY_LINE);
            let (this, _lines) = (this, lines);
            let root = transform_with_marker(e, 100.0);
            let bones = aligned(e, 0x60);
            store_vec(e, bones + 0x30, [child[0], child[1], child[2], 0.0]);
            let parents = e.mem.alloc(4);
            e.mem.set_u16(parents, 0xffff);
            e.mem.set_u16(parents + 2, 0);
            args![
                this,
                2u32,
                parents,
                bones,
                root,
                4u32,
                5u32,
                0x66u32 + case.word(0),
                scale,
                draw_root
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c7_f7a0, 0x00c9_86c0])
        .run()
        .assert_same();
    }

    #[test]
    fn compose() {
        Diff::new(entry!(
            0x00c9_9d40,
            hkdebugdisplay_callback::compose(
                Ptr<HkDebugDisplay>,
                i32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                f32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c6_6320, 0x00c9_98b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count: i32 = 2;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            let stack = aligned(e, 0x400);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            e.register(QUATERNION_SET_MUL, |e, a| {
                let q = load_vec(e, a[2]);
                store_vec(e, a[0], q);
                Ret::default()
            });

            store_vec(e, IDENTITY_TRANSFORM, [0.0; 4]);
            store_vec(e, IDENTITY_TRANSFORM + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, IDENTITY_TRANSFORM + 0x20, [1.0; 4]);
            let (this, router, _stack) = (this, router, stack);
            type Calls = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
            let drawn: Calls = Rc::default();
            let kept = Rc::clone(&drawn);
            e.register_double(DISPLAY_BONES, move |e, a| {
                kept.borrow_mut().push((a.to_vec(), e.mem.u32(router)));
                Ret::default()
            });
            let parents = e.mem.alloc(4);
            e.mem.set_u16(parents, 0xffff);
            e.mem.set_u16(parents + 2, 0);
            let locals = aligned(e, 0x60);
            for (bone, (translation, scale)) in
                [([1.0, 2.0, 3.0, 0.0], 2.0f32), ([4.0, 5.0, 6.0, 0.0], 3.0)]
                    .into_iter()
                    .enumerate()
            {
                let at = locals + 0x30 * bone as u32;
                store_vec(e, at, translation);
                store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, at + 0x20, [scale, scale, scale, 0.0]);
            }
            args![
                this,
                count,
                parents,
                locals,
                0x1234u32,
                4u32,
                5u32,
                0x66u32,
                1.5f32 + case.word(0) as f32,
                1u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdebugdisplay_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_ops::hkdebugdisplay_link;
    use engine_typed::havok::debug_display_ops::HkDebugDisplay;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const DISPLAY_LINE: u32 = 0x00c9_86c0;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }

    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }

    type Line = (Vec<u32>, [f32; 4], [f32; 4]);

    type Lines = Rc<RefCell<Vec<Line>>>;

    const SLOTS: u32 = 0x4a00_0000;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn the_box_draws_its_twelve_edges() {
        Diff::new(entry!(
            0x00c9_8c80,
            hkdebugdisplay_link::the_box_draws_its_twelve_edges(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            let _lines = record_lines(e, DISPLAY_LINE);
            let bounds = aligned(e, 0x20);
            for (index, value) in [1.0f32, 2.0, 3.0, 9.0, 4.0, 5.0, 6.0, 9.0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(bounds + 4 * index as u32, value);
            }
            args![this, bounds, 0x77u32 + case.word(0), 1u32, 2u32].to_vec()
        })
        .goes_by_address(&[0x00c9_86c0])
        .run()
        .assert_same();
    }
}
mod hkdebugdisplay_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_ops::hkdebugdisplay_object;
    use engine_typed::havok::debug_display_ops::HkDebugDisplay;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }

    const SLOTS: u32 = 0x4a00_0000;

    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }

    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }

    type Line = (Vec<u32>, [f32; 4], [f32; 4]);

    type Lines = Rc<RefCell<Vec<Line>>>;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn the_offset_line_draws_from_the_start_to_the_sum_without_the_lock() {
        Diff::new(entry!(0x00c9_8820, hkdebugdisplay_object::the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _handlers) = display_with(e, 2);
                let _lines = record_lines(e, SLOTS + 0x24);
                let start = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                let offset = vector_at(e, [0.5, 0.25, -1.0, 8.0]);

                args![this, start, offset, 0xff00_ff00u32+case.word(0), 7u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkdebugdisplay_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_ops::hkdebugdisplay_record;
    use engine_typed::havok::debug_display_ops::HkDebugDisplay;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const DISPLAY_LINE: u32 = 0x00c9_86c0;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }

    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }

    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }

    type Line = (Vec<u32>, [f32; 4], [f32; 4]);

    type Lines = Rc<RefCell<Vec<Line>>>;

    const SLOTS: u32 = 0x4a00_0000;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn the_axes_cross_runs_a_line_through_the_centre_along_each_axis() {
        Diff::new(entry!(0x00c9_8b60, hkdebugdisplay_record::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(Ptr<HkDebugDisplay>, u32, f32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                let _lines = record_lines(e, DISPLAY_LINE);
                let centre = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                args![this, centre, 0.5f32+case.word(0) as f32, 0xabu32, 1u32, 2u32].to_vec()
            })
            .goes_by_address(&[0x00c9_86c0])
            .run()
            .assert_same();
    }

    #[test]
    fn removing_the_last_handler_just_lowers_the_count() {
        Diff::new(entry!(
            0x00c9_9590,
            hkdebugdisplay_record::removing_the_last_handler_just_lowers_the_count(
                Ptr<HkDebugDisplay>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, handlers) = display_with(e, 3);
            args![this, handlers[2 - case.word(0) as usize]].to_vec()
        })
        .run()
        .assert_same();
    }
}
