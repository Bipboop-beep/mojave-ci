use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_arrays;

fn id_table(e: &mut Engine, ids: &[u32]) -> u32 {
    let table = e.mem.alloc(16);
    let data = e.mem.alloc(32);
    e.mem.set_u32(table + 4, data);
    e.mem.set_u32(table + 12, ids.len() as u32);
    for (i, &id) in ids.iter().enumerate() {
        e.mem.set_u32(data + i as u32 * 4, id);
    }
    table
}
#[test]
fn world_space_index_keeps_first_hit_and_truncates_appended_index() {
    Diff::new(entry!(0x0086_1c60,save_arrays::world_index(Ptr,u32)->u16))
        .family(&LEAVES)
        .goes_by_address(&[0x0086_3d90])
        .inputs(&[Input::Of(&[0, 3, 7, u32::MAX]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let game = e.mem.alloc(128);
            let table = id_table(e, if c.word(1) == 0 { &[] } else { &[3, 7, 7] });
            e.mem.set_u32(game + 124, table);
            e.register_double(0x0086_3d90, |e, a| {
                let count = e.mem.u32(a[0] + 12);
                let data = e.mem.u32(a[0] + 4);
                let id = e.mem.u32(a[1]);
                e.mem.set_u32(data + 4 * count, id);
                e.mem.set_u32(a[0] + 12, count + 1);
                (0x10000 + count).into_ret()
            });
            vec![game, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn save_id_streams_keep_counts_order_and_statistics() {
    Diff::new(entry!(0x0086_1d10, save_arrays::write_ids(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0085_7b50, 0x0040_6d00, 0x0085_58a0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let game = e.mem.alloc(128);
            let file = e.mem.alloc(64);
            let numeric = id_table(
                e,
                if c.word(0) & 1 == 0 {
                    &[]
                } else {
                    &[42, 0, u32::MAX]
                },
            );
            let worlds = id_table(e, if c.word(0) & 2 == 0 { &[] } else { &[99, 77] });
            e.mem.set_u32(game + 120, numeric);
            e.mem.set_u32(game + 124, worlds);
            e.mem.set_u32(game + 68, c.word(1));
            e.register_double(0x0085_7b50, |e, a| {
                let cursor = e.mem.u32(a[1]);
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(a[1] + 4 + cursor, word);
                e.mem.set_u32(a[1], cursor + a[3]);
                a[3].into_ret()
            });
            e.register_double(0x0040_6d00, |e, a| {
                e.mem.set_u32(a[0], a[3]);
                Ret::default()
            });
            e.register_double(0x0085_58a0, |e, a| {
                assert_eq!(a[1], 4 * (e.mem.u32(a[2]) + 1));
                Ret::default()
            });
            vec![game, file]
        })
        .run()
        .assert_same();
}
#[test]
fn header_bucket_uses_unsigned_byte_key_and_full_divisor() {
    Diff::new(entry!(0x0086_3c70,save_arrays::header_bucket(Ptr,u8)->u32))
        .inputs(&[
            Input::Of(&[1, 3, 37, 256, u32::MAX]),
            Input::Of(&[0, 37, 127, 128, 255]),
        ])
        .setup(|e, c| {
            let map = e.mem.alloc(16);
            e.mem.set_u32(map + 4, c.word(0));
            vec![map, c.word(1)]
        })
        .run()
        .assert_same();
}
