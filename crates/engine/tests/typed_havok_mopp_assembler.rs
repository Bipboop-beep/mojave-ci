//! Differential fixtures for Havok MOPP split commands.
use engine as _;

mod hkpmoppdefaultassembler_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_assembler::hkpmoppdefaultassembler_callback;
    const GENERATOR_RESIZE: u32 = 0x00e0_6490;

    const VALIDATE_JUMP_COMMANDS: u32 = 0x00e0_6480;

    fn make_assembler(e: &mut Engine, capacity: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x80);
        let generator = make_generator(e, capacity);
        e.mem.set_u32(this + 0x10, generator);
        (this, generator)
    }

    fn make_generator(e: &mut Engine, capacity: u32) -> u32 {
        let generator = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(capacity);
        e.mem.set_u32(generator + 8, capacity);
        e.mem.set_u32(generator + 0x10, buffer);
        generator
    }

    const FACTOR_HALF: u32 = 0x0101_1588;

    const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;

    const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;

    const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;

    const SCALE_FACTOR: u32 = 0x0106_b9e8;

    const SCALE_INFO_FACTOR: u32 = 0x0108_e058;

    const SCALE_INFO_FLOOR: u32 = 0x0101_2060;

    const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;

    const SPLIT_LANE_FILL: u32 = 0x0101_1d78;

    const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;

    const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;

    fn map_split_constants(e: &mut Engine) {
        map_f64(e, SPLIT_THRESHOLD, f64::from(0.1f32));
        map_f64(e, SPLIT_THRESHOLD_NEGATIVE, f64::from(-0.1f32));
        map_f32(e, SPLIT_LANE_FILL, 0.0);
        map_f64(e, FACTOR_HALF, 0.5);
        map_f64(e, FACTOR_PAIR_TWO, f64::from_bits(0x3ff6_a09e_6000_0000));
        map_f64(e, FACTOR_THREE_OUTER, f64::from_bits(0x3fd5_5555_6000_0000));
        map_f64(e, FACTOR_THREE_INNER, f64::from_bits(0x3ffb_b67a_e000_0000));
        map_f64(e, SCALE_FACTOR, f64::from(0.9f32));
        map_f64(e, SCALE_INFO_FLOOR, 0.0);
        map_f64(e, SCALE_INFO_NUMERATOR, 255.0);
        map_f64(e, SCALE_INFO_FACTOR, 65536.0);
    }

    fn map_f32(e: &mut Engine, addr: u32, value: f32) {
        e.map(addr, 4);
        e.mem.set_f32(addr, value);
    }

    fn map_f64(e: &mut Engine, addr: u32, value: f64) {
        e.map(addr, 8);
        e.mem.set_f64(addr, value);
    }

    #[test]
    fn hkp_mopp_default_assembler_get_split_code() {
        Diff::new(entry!(0x00e0_6f20, hkpmoppdefaultassembler_callback::hkp_mopp_default_assembler_get_split_code(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e,case|{
let x=case.word(0) as f32;
let y: f32 = 1.0;
let z: f32 = 1.0;


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        map_split_constants(e);
        let vector = e.mem.alloc(0x10);
        e.mem.set_f32(vector, x);
        e.mem.set_f32(vector + 4, y);
        e.mem.set_f32(vector + 8, z);
        let this = e.mem.alloc(0x10);
args![this, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn split_command() {
        Diff::new(entry!(
            0x00e0_7680,
            hkpmoppdefaultassembler_callback::split_command(Ptr, i32, i32, i32, i32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let used = 0x20 + case.word(0);
            let values: [i32; 5] = [4, 7, 2, 0x08, 0x10];
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let (this, generator) = make_assembler(e, 0x100);
            e.mem.set_u32(generator + 0xc, used);
            let [first, second, third, fourth, fifth] = values;
            args![this, first, second, third, fourth, fifth].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppdefaultassembler_monitoring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_assembler::hkpmoppdefaultassembler_monitoring;
    const FACTOR_HALF: u32 = 0x0101_1588;

    const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;

    const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;

    const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;

    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    const FLOOR_TO_INT: u32 = 0x00cb_fe20;

    const HK_FLOOR: u32 = 0x00cb_fd80;

    const SCALE_FACTOR: u32 = 0x0106_b9e8;

    const SCALE_INFO_FACTOR: u32 = 0x0108_e058;

    const SCALE_INFO_FLOOR: u32 = 0x0101_2060;

    const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;

    const SPLIT_LANE_FILL: u32 = 0x0101_1d78;

    const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;

    const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;

    fn install_float_doubles(e: &mut Engine) {
        e.register_double(
            FLOAT_TO_INT,
            |_, a| word(f32::from_bits(a[0]) as i32 as u32),
        );
        e.register_double(FLOOR_TO_INT, |_, a| {
            word(f32::from_bits(a[0]).floor() as i32 as u32)
        });
        e.register_double(HK_FLOOR, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0]).floor()),
            ..Ret::default()
        });
    }

    fn map_split_constants(e: &mut Engine) {
        map_f64(e, SPLIT_THRESHOLD, f64::from(0.1f32));
        map_f64(e, SPLIT_THRESHOLD_NEGATIVE, f64::from(-0.1f32));
        map_f32(e, SPLIT_LANE_FILL, 0.0);
        map_f64(e, FACTOR_HALF, 0.5);
        map_f64(e, FACTOR_PAIR_TWO, f64::from_bits(0x3ff6_a09e_6000_0000));
        map_f64(e, FACTOR_THREE_OUTER, f64::from_bits(0x3fd5_5555_6000_0000));
        map_f64(e, FACTOR_THREE_INNER, f64::from_bits(0x3ffb_b67a_e000_0000));
        map_f64(e, SCALE_FACTOR, f64::from(0.9f32));
        map_f64(e, SCALE_INFO_FLOOR, 0.0);
        map_f64(e, SCALE_INFO_NUMERATOR, 255.0);
        map_f64(e, SCALE_INFO_FACTOR, 65536.0);
    }

    fn map_f32(e: &mut Engine, addr: u32, value: f32) {
        e.map(addr, 4);
        e.mem.set_f32(addr, value);
    }

    fn map_f64(e: &mut Engine, addr: u32, value: f64) {
        e.map(addr, 8);
        e.mem.set_f64(addr, value);
    }

    fn word(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    #[test]
    fn hkp_mopp_default_assembler_find_planes() {
        Diff::new(entry!(
            0x00e0_7880,
            hkpmoppdefaultassembler_monitoring::hkp_mopp_default_assembler_find_planes(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let extents = match case.word(0) {
                0 => [0.0f32, 0.0, 1.75],
                1 => [1.3, 0.0, -2.7],
                2 => [2.1, -1.6, 0.85],
                _ => [0.0, -0.37, 0.0],
            };
            install_float_doubles(e);
            map_split_constants(e);
            let this = e.mem.alloc(0x80);
            let node = e.mem.alloc(0x80);
            let info = e.mem.alloc(0x60);
            let vector = e.mem.alloc(0x10);
            for (lane, value) in extents.into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * lane as u32, value);
            }
            e.mem.set_u32(node + 0x60, vector);
            e.mem.set_f32(this + 0x30, 1.125);
            e.mem.set_f32(this + 0x34, -0.625);
            e.mem.set_f32(this + 0x38, 0.375);
            e.mem.set_f32(this + 0x3c, 2.3);
            let outputs = e.mem.alloc(8);
            e.mem.write(outputs, &[0x6b; 8]);
            e.mem.set_f32(node + 0x64, 5.17);
            e.mem.set_f32(node + 0x68, 9.83);
            e.mem.set_u32(info + 0x24, 2);
            e.mem.set_i32(info + 0x28, 3);
            e.mem.set_i32(info + 0x2c, -2);
            e.mem.set_i32(info + 0x30, 5);
            args![this, node, info, outputs, outputs + 4].to_vec()
        })
        .goes_by_address(&[0x00cb_fd80, 0x00cb_fef0])
        .goes_by_address(&[0x00cb_fe20])
        .run()
        .assert_same();
    }
}
