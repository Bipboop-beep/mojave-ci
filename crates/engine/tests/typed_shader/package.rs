use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{package, SHADER};

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const ALLOCATE_00AA1070: u32 = 0x00aa_1070;

const STRCPY_S: u32 = 0x00ec_65a6;

const FILE_FINDER_GET_FILE: u32 = 0x00af_df00;

const FILE_READ_00462D80: u32 = 0x0046_2d80;

const SHADER_MAP_SET_AT: u32 = 0x00a6_42a0;

const MAP_CLEAN_UP_00B7FC50: u32 = 0x00b7_fc50;

const FREE_00AA10F0: u32 = 0x00aa_10f0;

const MAP_BASE_CLEAN_UP_00B7FBE0: u32 = 0x00b7_fbe0;

fn package_rig(e: &mut Engine) {
    e.register(ALLOCATE_00AA1070, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        a[0].into_ret()
    });

    e.register(FORMAT_00406D00, |e, a| {
        let text = format!("pkg{:03}", a[3]);
        e.mem.set_cstr(a[0], text.as_bytes());
        (text.len() as u32).into_ret()
    });
    e.register(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
}

fn file_rig(e: &mut Engine, version: u32, count: u32, header_got: u32, block_got: u32) {
    package_rig(e);
    let file = e.mem.alloc(0x10);
    let mut slots = vec![0u32; 9];
    slots[0] = 0x0f00_3000;
    slots[8] = 0x0f00_3020;
    e.put_vtable(0x0f00_1000, &slots);
    e.mem.set_u32(file, 0x0f00_1000);
    e.mem.set_u32(file + 4, 0x40);
    e.mem.set_u32(file + 8, 0x0f00_4000);
    e.register(0x0f00_3000, |_, _| Ret::default());
    e.register(0x0f00_3020, |_, _| Ret::default());
    e.register_double(FILE_FINDER_GET_FILE, move |_, _| file.into_ret());
    e.register_double(0x0f00_4000, move |e, a| {
        assert_eq!(a[2], 0xc);
        assert_eq!(e.mem.u32(a[3]), 1);
        assert_eq!(a[4], 1);
        assert_eq!(e.mem.bytes(a[1], 12), vec![0; 12]);
        e.mem.set_u32(a[1], version);
        e.mem.set_u32(a[1] + 4, count);
        if header_got == 12 {
            e.mem.set_u32(a[1] + 8, 0x20c);
        }
        header_got.into_ret()
    });

    e.register_double(FILE_READ_00462D80, move |e, a| {
        e.mem.set_u32(a[1] + 0x100, 4);
        block_got.into_ret()
    });
    e.register(SHADER_MAP_SET_AT, |_, _| Ret::default());
}

fn map_rig(e: &mut Engine, owns: u8) -> (u32,) {
    e.register(FREE_00AA10F0, |_, _| Ret::default());
    e.register(MAP_BASE_CLEAN_UP_00B7FBE0, |_, _| 0x77u32.into_ret());
    let map = e.mem.alloc(0x14);
    let buckets = e.mem.alloc(0xc);
    let first = e.mem.alloc(0xc);
    let second = e.mem.alloc(0xc);
    let third = e.mem.alloc(0xc);
    e.mem.set_u32(first, second);
    e.mem.set_u32(first + 4, 0x10);
    e.mem.set_u32(second + 4, 0x11);
    e.mem.set_u32(third + 4, 0x20);
    e.mem.set_u32(buckets, first);
    e.mem.set_u32(buckets + 8, third);
    e.mem.set_u32(map, 0x1234);
    e.mem.set_u32(map + 4, 3);
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u8(map + 0x10, owns);
    (map,)
}

const MAP_REMOVE_ALL_00B601A0: u32 = 0x00b6_01a0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

fn pass_rig(e: &mut Engine) {
    e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
        e.mem.alloc(0x10).into_ret()
    });
    e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
}

const SHADER_MAP_GET_AT_00A53C30: u32 = 0x00a5_3c30;

const NI_STRICMP: u32 = 0x00aa_1360;

const MEMCPY: u32 = 0x00ec_44d0;

const ENTRY_ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const ENTRY_ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

fn n013_rig(e: &mut Engine) {
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(MEMCPY, |_, _| Ret::default());
    e.register(MEMSET, |_, _| Ret::default());
    e.register(STRCPY_S, |_, _| Ret::default());
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b7_ff40, package::construct(Ptr, i32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            package_rig(e);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, 0x1111);
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_ff40, package::construct(Ptr, i32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            package_rig(e);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, 0x1111);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_ff40, package::construct(Ptr, i32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            package_rig(e);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, 0x1111);
            args![this, -3i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    for (version, count, header, block) in [
        (100, 2, 12, 0x20c),
        (100, 2, 12, 0x20b),
        (100, 0, 12, 0x20c),
        (100, 2, 8, 0x20c),
        (101, 2, 12, 0x20c),
    ] {
        Diff::new(entry!(0x00b7_fe40, package::load(Ptr, Ptr) -> bool))
            .with(check)
            .setup(move |e, _| {
                file_rig(e, version, count, header, block);
                let this = e.mem.alloc(0x1c);
                args![this, 0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00b7_fe40, package::load(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            package_rig(e);
            e.register(FILE_FINDER_GET_FILE, |_, _| Ret::default());
            let this = e.mem.alloc(0x1c);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fe40, package::load(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            package_rig(e);
            e.register(FILE_FINDER_GET_FILE, |_, _| Ret::default());
            let this = e.mem.alloc(0x1c);
            args![this, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b7_fd50, package::destroy(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
            e.register(MAP_CLEAN_UP_00B7FC50, |_, _| 0x99u32.into_ret());
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, 0x1000);
            e.mem.set_u32(this + 4, 0x2000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_map() {
    Diff::new(entry!(0x00b7_fc50, package::destroy_map(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (map,) = map_rig(e, 1);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fc50, package::destroy_map(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (map,) = map_rig(e, 0);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fc50, package::destroy_map(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (map,) = map_rig(e, 1);
            e.mem.set_u32(map + 4, 0);
            args![map].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_base() {
    Diff::new(entry!(0x00b7_fbe0, package::destroy_base(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            const SEEN: u32 = 0x0e50_0000;

            e.map(SEEN, 0x10);
            e.register(MAP_REMOVE_ALL_00B601A0, |e, a| {
                let count = e.mem.u32(SEEN);
                let vtable = e.mem.u32(a[0]);
                e.mem.set_u32(SEEN + 4 + 4 * count, vtable);
                e.mem.set_u32(SEEN, count + 1);
                Ret::default()
            });
            e.register(FREE_00AA10F0, |_, _| 0x5au32.into_ret());
            let map = e.mem.alloc(0x14);
            e.mem.set_u32(map + 8, 0x0e60_0000);
            args![map].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_blend() {
    Diff::new(entry!(0x00b8_0040, package::set_blend(Ptr, u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let pass = e.mem.alloc(0x68);
            args![pass, 5u32, 6u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_0040, package::set_blend(Ptr, u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let pass = e.mem.alloc(0x68);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(pass + 0x30, block);
            args![pass, 2u32, 1u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn lookup() {
    Diff::new(entry!(0x00b7_fac0, package::lookup(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(SHADER_MAP_GET_AT_00A53C30, |e, a| {
                assert_eq!(e.mem.u32(a[2]), 0);
                if a[1] == 0x0e00_0010 {
                    e.mem.set_u32(a[2], 0x0e00_0100);
                }
                u32::from(a[1] == 0x0e00_0010).into_ret()
            });
            let package = e.mem.alloc(0x1c);
            args![package, 0x0e00_0010u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fac0, package::lookup(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(SHADER_MAP_GET_AT_00A53C30, |e, a| {
                assert_eq!(e.mem.u32(a[2]), 0);
                if a[1] == 0x0e00_0010 {
                    e.mem.set_u32(a[2], 0x0e00_0100);
                }
                u32::from(a[1] == 0x0e00_0010).into_ret()
            });
            let package = e.mem.alloc(0x1c);
            args![package, 0x0e00_0020u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn keys_equal() {
    Diff::new(entry!(0x00b7_fce0, package::keys_equal(Ptr, u32, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(NI_STRICMP, |_, a| {
                u32::from(a[0] != a[1]).wrapping_neg().into_ret()
            });
            args![0x5000u32, 0x10u32, 0x10u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fce0, package::keys_equal(Ptr, u32, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(NI_STRICMP, |_, a| {
                u32::from(a[0] != a[1]).wrapping_neg().into_ret()
            });
            args![0x5000u32, 0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn init_entry() {
    Diff::new(entry!(0x00b7_fa40, package::init_entry(Ptr, u32, u32, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            let entry = e.mem.alloc(0x108);
            args![entry, 0x500u32, 0x600u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fa40, package::init_entry(Ptr, u32, u32, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            let entry = e.mem.alloc(0x108);
            let _copy = e.mem.u32(entry + 0x104);
            args![entry, 0u32, 0u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fa40, package::init_entry(Ptr, u32, u32, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            let entry = e.mem.alloc(0x108);
            let _copy = e.mem.u32(entry + 0x104);
            args![entry, 0u32, 0x600u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete_base() {
    Diff::new(entry!(0x00b7_fd00, package::delete_base(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(MAP_REMOVE_ALL_00B601A0, |_, _| Ret::default());
            e.register(FREE_00AA10F0, |_, _| Ret::default());
            let map = e.mem.alloc(0x14);
            args![map, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fd00, package::delete_base(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(MAP_REMOVE_ALL_00B601A0, |_, _| Ret::default());
            e.register(FREE_00AA10F0, |_, _| Ret::default());
            let map = e.mem.alloc(0x14);
            args![map, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete_map() {
    Diff::new(entry!(0x00b7_fd20, package::delete_map(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(MAP_REMOVE_ALL_00B601A0, |_, _| Ret::default());
            e.register(FREE_00AA10F0, |_, _| Ret::default());
            let map = e.mem.alloc(0x14);
            args![map, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fd20, package::delete_map(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(MAP_REMOVE_ALL_00B601A0, |_, _| Ret::default());
            e.register(FREE_00AA10F0, |_, _| Ret::default());
            let map = e.mem.alloc(0x14);
            args![map, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn append() {
    Diff::new(entry!(0x00b7_fd90, package::append(Ptr, u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(ENTRY_ARRAY_SET_SIZE_00A90180, |_, _| Ret::default());
            e.register(ENTRY_ARRAY_SET_AT_00BA3AA0, |e, a| {
                let entry = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 4, entry);
                Ret::default()
            });
            let array = e.mem.alloc(0x10);
            e.mem.set_u16(array + 8, 2);
            e.mem.set_u16(array + 0xa, 1);
            e.mem.set_u16(array + 0xe, 4);
            args![array, 0x500u32, 0x600u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_fd90, package::append(Ptr, u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            n013_rig(e);
            e.register(ENTRY_ARRAY_SET_SIZE_00A90180, |_, _| Ret::default());
            e.register(ENTRY_ARRAY_SET_AT_00BA3AA0, |e, a| {
                let entry = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 4, entry);
                Ret::default()
            });
            let array = e.mem.alloc(0x10);
            e.mem.set_u16(array + 8, 2);
            e.mem.set_u16(array + 0xe, 4);
            let entry = e.mem.u32(array + 4);
            e.mem.set_u16(array + 0xa, 2);
            e.register(MEMORY_ALLOCATE, |_, _| 0u32.into_ret());
            args![array, 0x500u32, 0x600u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn index() {
    Diff::new(entry!(0x00b7_faf0, package::index() -> u32))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, u32::MAX]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 7]),
        ])
        .setup(|e, c| {
            e.map(0x011f_9000, 0x1000);
            e.set_global(0x011f_91c0, c.word(0));
            for (addr, i) in [(0x011f_94a4, 1), (0x011f_941e, 2), (0x011f_941f, 3)] {
                e.mem.set_u8(addr, c.word(i) as u8);
            }
            vec![]
        })
        .run()
        .assert_same();
}
