//! Camera thresholds, menu suppression and duration rounding for both thread precisions.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::ai::camera_shake;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
#[test]
fn shake() {
    Diff::new(entry!(0x008d_1960, camera_shake::shake(f32, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0045_c670, 0x0055_8310, 0x0040_3e20, 0x0087_7720])
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0043_9ef0, 0x0045_7990])
        .goes_by_address(&[0x00ec_62c0])
        .goes_by_address(&[0x0070_2360])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[
                0,
                0x3f00_0000,
                0x3f80_0000,
                0x4000_0000,
                0x7f80_0001,
                0xbf80_0000,
            ]),
            Input::Of(&[0, 50, 73, 125, 149, 150, 300]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_7000,
                0x011d_0000,
                0x011d_1000,
                0x011d_e000,
                0x011d_f000,
                0x011f_3000,
                0x0127_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_7b70, 1000.0);
            e.mem.set_u32(0x011d_fecc, c.word(2));
            for (id, value) in [
                (0x011d_0a48, 100.0),
                (0x011d_1434, 200.0),
                (0x011d_0d80, 50.0),
                (0x011d_09dc, 0.1),
                (0x011d_0df8, 4.2),
                (0x011d_064c, 1.0),
                (0x011d_0b3c, 0.25),
            ] {
                e.mem.set_f32(id + 4, value);
            }
            let root = e.mem.alloc(0xb0);
            let data = e.mem.alloc(4);
            let camera = e.mem.alloc(0x68);
            e.mem.set_u32(0x011d_eb7c, root);
            e.mem.set_u32(root + 0xa0, data);
            e.mem.set_u16(root + 0xa6, 1);
            e.mem.set_u32(data, camera);
            let source = e.mem.alloc(12);
            e.mem.set_f32(source, c.word(1) as f32);
            let menu = c.word(2) == 2;
            e.register_double(0x0070_2360, move |_, _| menu.into_ret());
            e.register(0x00a2_55b0, |_, _| Ret::default());
            vec![c.word(0), source]
        })
        .goes_by_address(&[0x00a2_55b0])
        .run()
        .assert_same();
}
