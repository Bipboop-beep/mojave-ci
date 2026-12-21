use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `SettingCollectionMap<Setting>` (Xbox PDB), PC offsets checked at
    /// 00404d13, 00404d3c and 00404e47.
    pub struct SettingCollectionMap: 0x120 {
        0x108 pHandle: Ptr,
        0x10c settings: Inline<SettingStringMap>,
    }
}

layout! {
    /// `BSTCaseInsensitiveStringMap<Setting *>` (Xbox PDB), PC offsets
    /// checked at 0040528b-004052d9.
    pub struct SettingStringMap: 0x14 {
        0x04 m_uiHashSize: u32,
        0x08 m_ppkHashTable: Ptr,
        0x10 m_bCopy: bool,
    }
}

// Typed from 00404fd0
/// `SettingCollectionMap<Setting>::GetViewerStrings` (Xbox PDB): visit each
/// non-null setting and count the ones sent to its viewer-string method.
pub fn setting_collection_map_get_viewer_strings(e: &mut Engine, this: Ptr, output: Ptr) -> u32 {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(9u32),
                crate::word_as(1u8),
                crate::word_as(0x0101_2220u32),
                crate::word_as(0x239u32)
            )
        );
        let count = e.with_stack(12, |e, work| {
            let map = this.byte_add(0x10c);
            let first = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(map))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(work.addr(), first);
            let mut count = 0u32;
            while e.mem.u32(work.addr()) != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(map),
                        crate::word_as(work),
                        crate::word_as(work.byte_add(4)),
                        crate::word_as(work.byte_add(8))
                    )
                );
                let setting = e.mem.u32(work.addr() + 8);
                if setting != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00c3_3280,
                        crate::dispatch::settings::setting_strings(
                            e,
                            crate::word_as(setting),
                            crate::word_as(output)
                        )
                    );
                    count = count.wrapping_add(1);
                }
            }
            count
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        count
    })
}

// Typed from 004050a0
/// `SettingCollectionMap<Setting>::WriteSettings` (Xbox PDB): write every
/// non-null setting while preserving the accumulated success byte.
pub fn setting_collection_map_write_settings(
    e: &mut Engine,
    this: Ptr<SettingCollectionMap>,
) -> bool {
    let mut success = typed_call!(
        crate::magic::FAMILY,
        0x0040_4d30,
        crate::magic::records::get_setting_collection_map_p_handle(e, crate::word_as(this))
    )
    .into_ret()
    .bool() as u8;
    if success != 0 {
        e.with_stack(12, |e, work| {
            let map = this.byte_add(0x10c);
            let first = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(map))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(work.addr(), first);
            while e.mem.u32(work.addr()) != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(map),
                        crate::word_as(work),
                        crate::word_as(work.byte_add(4)),
                        crate::word_as(work.byte_add(8))
                    )
                );
                let setting = e.mem.u32(work.addr() + 8);
                if setting != 0 {
                    let result = e.vcall(this.addr(), 0x10, &args![setting]).u8();
                    success &= result;
                }
            }
        });
    }
    success != 0
}

// Typed from 00405120
/// `SettingCollectionMap<Setting>::ReadSettings` (Xbox PDB): read every
/// non-null setting while preserving the accumulated success byte.
pub fn setting_collection_map_read_settings(
    e: &mut Engine,
    this: Ptr<SettingCollectionMap>,
) -> bool {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(9u32),
                crate::word_as(1u8),
                crate::word_as(0x0101_2220u32),
                crate::word_as(0x278u32)
            )
        );
        let mut success = typed_call!(
            crate::magic::FAMILY,
            0x0040_4d30,
            crate::magic::records::get_setting_collection_map_p_handle(e, crate::word_as(this))
        )
        .into_ret()
        .bool() as u8;
        if success != 0 {
            e.with_stack(12, |e, work| {
                let map = this.byte_add(0x10c);
                let first = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, crate::word_as(map))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(work.addr(), first);
                while e.mem.u32(work.addr()) != 0 {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_7f20,
                        crate::pathing::navmesh_info_map::map_step(
                            e,
                            crate::word_as(map),
                            crate::word_as(work),
                            crate::word_as(work.byte_add(4)),
                            crate::word_as(work.byte_add(8))
                        )
                    );
                    let setting = e.mem.u32(work.addr() + 8);
                    if setting != 0 {
                        let result = e.vcall(this.addr(), 0x14, &args![setting]).u8();
                        success &= result;
                    }
                }
            });
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        success != 0
    })
}

// Typed from 00405250
/// Free map entry values from each bucket when the map owns copied entries.
pub fn fn_00405250(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0101_2238);
    if e.mem.u8(this.addr() + 0x10) != 0 {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(this.addr() + 4) {
            let table = e.mem.u32(this.addr() + 8);
            let mut entry = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
            while entry != 0 {
                let next = e.mem.u32(entry);
                let value = e.mem.u32(entry + 4);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_10f0,
                    crate::dispatch::object_callbacks::release(e, crate::word_as(value))
                );
                entry = next;
            }
            bucket = bucket.wrapping_add(1);
        }
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_5310,
        crate::magic::operations::effectitem_destruct_4(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_4fd0, setting_collection_map_get_viewer_strings(Ptr, Ptr) -> u32),
        entry!(
            0x0040_50a0,
            setting_collection_map_write_settings(Ptr<SettingCollectionMap>) -> bool
        ),
        entry!(
            0x0040_5120,
            setting_collection_map_read_settings(Ptr<SettingCollectionMap>) -> bool
        ),
        entry!(0x0040_5250, fn_00405250(Ptr)),
    ]
}
