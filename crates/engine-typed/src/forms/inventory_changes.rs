use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The item of a list node.
pub(super) fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(slot)
}

/// The node after `node`.
pub(super) fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, node)
    )
}

layout! {
    /// `InventoryChanges` (Xbox PDB), 0x14 bytes: the changes of one
    /// container's inventory.
    pub struct InventoryChanges: 0x14 {
        /// `pListofChanges` (Xbox PDB): `BSSimpleList<ItemChange *>*`.
        0x00 pListofChanges: Ptr,
        /// `pRef` (Xbox PDB): the owning `TESObjectREFR*`.
        0x04 pRef: Ptr,
        /// `fcontainerweight` (Xbox PDB).
        0x08 fcontainerweight: f32,
        /// `fpreviousContainerWeight` (Xbox PDB).
        0x0C fpreviousContainerWeight: f32,
        /// `bcountdirty` (Xbox PDB).
        0x10 bcountdirty: bool,
    }
}

/// The source path string the game's logging passes
/// (`D:\_Fallout3\Platforms\Common\Code\Fallout Shared\InventoryChanges.cpp`).
pub(crate) const SOURCE_FILE_NAME: u32 = 0x0102_0778;
/// `InventoryChanges::StartOEIFastInventoryIteration()` and
/// `GetNextOEIFastInventoryItem(iterator)` (Xbox PDB), and the iterator's
/// destructor body (`004ca1a0`).
pub(crate) const START_FAST_ITERATION: u32 = 0x004c_a200;

/// Runs `body` between the scope guard `00404eb0(guard, 0x36, 1, file,
/// line)` and `00404ee0(guard)` (the guard is a 4-byte local of the game).
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x36u32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

/// `delete item` of an `ItemChange` through `004459e0(item, 1)`, nothing for
/// null.
fn delete_item_change(e: &mut Engine, item: u32) {
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 004bf4b0
/// The `ItemChange` (a new copy made by the fast inventory iteration) that
/// has an extra list with the hot key `hot_key`, 0 when there is none. The
/// iteration (`StartOEIFastInventoryIteration`/`GetNextOEIFastInventoryItem`)
/// hands out new items: the ones without a match are deleted, the iterator
/// too. The C++ exception frame is not translated.
pub fn fn_004bf4b0(e: &mut Engine, this: Ptr<InventoryChanges>, hot_key: i32) -> u32 {
    with_scope_guard(e, 0x76a, |e| {
        let iterator = e.call(START_FAST_ITERATION, &args![this]).u32();
        loop {
            let item = typed_call!(
                crate::forms::FAMILY,
                0x004c_a330,
                crate::forms::actor_inventory::inventory_changes_get_next_oei_fast_inventory_item(
                    e,
                    crate::word_as(this),
                    crate::word_as(iterator)
                )
            )
            .into_ret()
            .u32();
            if item != 0 {
                let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                while cursor != 0 {
                    let extra = list_item(e, cursor);
                    if extra == 0 {
                        break;
                    }
                    let key = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_de90,
                        crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u8() as i8;
                    if key as i32 == hot_key {
                        if iterator != 0 {
                            e.call(0x004b_f630, &args![iterator, 1]).u32();
                        }
                        return item;
                    }
                    cursor = list_next(e, cursor);
                }
                delete_item_change(e, item);
            }
            if item == 0 {
                break;
            }
        }
        if iterator != 0 {
            e.call(0x004b_f630, &args![iterator, 1]).u32();
        }
        0
    })
}

// Typed from 004bf660
/// A new array of `high - low + 1` `ItemChange` pointers (zeroed) indexed by
/// hot key minus `low`: for every item of the fast inventory iteration the
/// extra lists with a hot key in `low..=high` put the item in their slot
/// (deleting an item already there). Items that were not used are deleted,
/// the iterator too. 0 when `low > high`.
pub fn fn_004bf660(e: &mut Engine, this: Ptr<InventoryChanges>, low: i32, high: i32) -> u32 {
    if low > high {
        return 0;
    }
    let count = (high.wrapping_sub(low).wrapping_add(1)) as u32;
    // `count * 4`, the allocation size saturating on overflow.
    let size = count.saturating_mul(4);
    let array = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(array),
            crate::word_as(0u32),
            crate::word_as(count << 2)
        )
    );
    let iterator = e.call(START_FAST_ITERATION, &args![this]).u32();
    loop {
        let item = typed_call!(
            crate::forms::FAMILY,
            0x004c_a330,
            crate::forms::actor_inventory::inventory_changes_get_next_oei_fast_inventory_item(
                e,
                crate::word_as(this),
                crate::word_as(iterator)
            )
        )
        .into_ret()
        .u32();
        if item != 0 {
            let mut used = false;
            let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            while cursor != 0 {
                let extra = list_item(e, cursor);
                if extra == 0 {
                    break;
                }
                let key = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_de90,
                    crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
                )
                .into_ret()
                .u8() as i8 as i32;
                if key >= low && key <= high {
                    let slot = array.wrapping_add(((key - low) as u32).wrapping_mul(4));
                    let previous = e.mem.u32(slot);
                    delete_item_change(e, previous);
                    e.mem.set_u32(slot, item);
                    used = true;
                }
                cursor = list_next(e, cursor);
            }
            if !used {
                delete_item_change(e, item);
            }
        }
        if item == 0 {
            break;
        }
    }
    if iterator != 0 {
        e.call(0x004b_f630, &args![iterator, 1]).u32();
    }
    array
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_f4b0, fn_004bf4b0(Ptr<InventoryChanges>, i32) -> u32),
        entry!(
            0x004b_f660,
            fn_004bf660(Ptr<InventoryChanges>, i32, i32) -> u32
        ),
    ]
}
