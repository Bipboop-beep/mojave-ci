//! Native rewrites for the form-related functions of batch `unplaced-a-004`:
//! `TESRegion` construction, teardown, saving, copying, validation and save-size
//! counting (`004f0770`..`004f12b0`), `TESRegionPointList` polygon bounds,
//! insertion, intersection and edge-scale queries (`004f7ca0`..`004f87e0`),
//! `BGSAddonNode` lifecycle and map/buffer helpers (`004f8a30`..`004f8c50`),
//! `TESAmmo` record loading and byte-swapping (`00502cd0`..`00503240`), and
//! form flag, destructor, debris-init and float-setter helpers
//! (`00502180`, `005021a0`, `00505cf0`..`00507700`).

use super::tesform::{list_item as node_item, list_next as node_next};
use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const TES_REGION_VTABLE: u32 = 0x0102_397c;
const REGION_DEFAULT_F28: u32 = 0x0101_2054;
const CHUNK_WNAM: u32 = 0x4d41_4e57;
const TES_DATA_HANDLER: u32 = 0x011c_3f2c;

const FLOAT_MAX_ADDR: u32 = 0x0101_6970;
const FLOAT_MIN_ADDR: u32 = 0x0101_5f5c;
const DOUBLE_FLOAT_MAX_ADDR: u32 = 0x0102_31b0;
const DOUBLE_FLOAT_MIN_ADDR: u32 = 0x0102_41b0;
const DOUBLE_ONE_ADDR: u32 = 0x0101_2070;
const DOUBLE_TWO_ADDR: u32 = 0x0101_1590;
const DOUBLE_ZERO_ADDR: u32 = 0x0101_2060;

const ADDON_NODE_VTABLE_MAIN: u32 = 0x0102_4214;
const ADDON_NODE_VTABLE_MODEL: u32 = 0x0102_41f0;

const FORM_DESTRUCT_VTABLE: u32 = 0x0102_685c;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_BGS_DEBRIS: u32 = 0x0118_61f4;

// Non-native or overridable callees called by address.
const SET_FORM_TYPE: u32 = 0x004f_15a0; // overridable
const LIST_COUNT_5AE380: u32 = 0x005a_e380;
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;

const AMMO_FORM_TYPE: u8 = 0x29;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_DAT2: u32 = 0x3254_4144;
const CHUNK_DSTD: u32 = 0x4454_5344;
const CHUNK_DEST: u32 = 0x5453_4544;
const CHUNK_SCRI: u32 = 0x4952_4353;
const CHUNK_RCIL: u32 = 0x4c49_4352;
const CHUNK_ICON: u32 = 0x4e4f_4349;
const CHUNK_MICO: u32 = 0x4f43_494d;
const CHUNK_ONAM: u32 = 0x4d41_4e4f;
const CHUNK_QNAM: u32 = 0x4d41_4e51;
const CHUNK_YNAM: u32 = 0x4d41_4e59;
const CHUNK_ZNAM: u32 = 0x4d41_4e5a;

#[inline]
fn point_x(e: &mut Engine, point: u32) -> f64 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, Ptr::new(point))
    )
}

#[inline]
fn point_y(e: &mut Engine, point: u32) -> f64 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, Ptr::new(point))
    )
}

#[inline]
fn point_x_stored(e: &mut Engine, point: u32) -> f64 {
    let raw = point_x(e, point);
    x87_load32(x87_store32(raw))
}

#[inline]
fn point_y_stored(e: &mut Engine, point: u32) -> f64 {
    let raw = point_y(e, point);
    x87_load32(x87_store32(raw))
}

#[inline]
fn component_ptr(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object.wrapping_add(offset)
    }
}

#[inline]
fn aligned_stack_bytes(size: u32) -> u32 {
    size.wrapping_add(15) & !15
}

// Typed from 004f0770
/// Constructs a `TESRegion` form: initializes `TESForm`, sets vtable `0102397c`,
/// zeros the vector at `+0x2c`, allocates the data list (`+0x18`) and point list
/// (`+0x1c`), tags form type `0x37`, clears `+0x20`/`+0x24`, and copies `-1.0f`
/// from `01012054` into `+0x28`.
pub fn region_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, super::tesform::construct(e, base));
    e.mem.set_u32(base, TES_REGION_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, base.wrapping_add(0x2c), 0.0f32, 0.0f32, 0.0f32)
    );
    let data_mem = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xc)
    )
    .addr();
    let data_list = if data_mem != 0 {
        typed_call!(
            FAMILY,
            0x004f_3330,
            super::region::construct_data_list(e, Ptr::new(data_mem), 1)
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base.wrapping_add(0x18), data_list);
    let points_mem = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8)
    )
    .addr();
    let points_list = if points_mem != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(points_mem))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base.wrapping_add(0x1c), points_list);
    e.call(SET_FORM_TYPE, &args![this, 0x37u32]);
    e.mem.set_u32(base.wrapping_add(0x20), 0);
    e.mem.set_u32(base.wrapping_add(0x24), 0);
    let init_float = x87_quiet_bits(e.global::<u32>(REGION_DEFAULT_F28));
    e.mem.set_u32(base.wrapping_add(0x28), init_float);
    this
}

// Typed from 004f0890
/// Scalar deleting destructor for `TESRegion`: runs `004f08c0` and frees `this`
/// when bit 0 of `flags` is set.
pub fn region_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_08c0, region_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 004f08c0
/// Destroys a `TESRegion`: restores vtable `0102397c`, deletes the data list at
/// `+0x18`, drains and deletes each point list from `+0x1c`, deletes that list,
/// and invokes `TESForm::~TESForm`.
pub fn region_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, TES_REGION_VTABLE);
    let data_list = e.mem.u32(base.wrapping_add(0x18));
    if data_list != 0 {
        typed_call!(
            FAMILY,
            0x004f_09e0,
            region_data_list_deleting_destructor(e, Ptr::new(data_list), 1)
        );
    }
    if e.mem.u32(base.wrapping_add(0x1c)) != 0 {
        loop {
            let list = e.mem.u32(base.wrapping_add(0x1c));
            let elem = node_item(e, list);
            if elem == 0 {
                break;
            }
            let list = e.mem.u32(base.wrapping_add(0x1c));
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, Ptr::new(list))
            );
            typed_call!(
                FAMILY,
                0x004f_0a10,
                region_point_list_deleting_destructor(e, Ptr::new(elem), 1)
            );
        }
        let list = e.mem.u32(base.wrapping_add(0x1c));
        if list != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, Ptr::new(list), 1)
            );
        }
    }
    typed_call!(FAMILY, 0x0048_3630, super::tesform::destructor(e, base));
}

// Typed from 004f09e0
/// Scalar deleting destructor for `TESRegionDataList`: invokes `004f3360` and
/// releases `this` if bit 0 of `flags` is set.
pub fn region_data_list_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x004f_3360,
        super::region::destruct_data_list(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 004f0a10
/// Scalar deleting destructor for `TESRegionPointList`: invokes `004f7740` and
/// releases `this` if bit 0 of `flags` is set.
pub fn region_point_list_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x004f_7740,
        super::region::destruct_point_list(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 004f0a40
/// Saves a `TESRegion` form record: starts the form, writes `WNAM` when a
/// worldspace is attached at `+0x20`, saves every point list in `+0x1c` via
/// `004f77c0`, saves every data entry in `+0x18` through vtable slot `+4`, and
/// closes the form.
pub fn region_save_form(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, super::tesform::start_form(e, base));
    let world = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if world != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
        typed_call!(
            FAMILY,
            0x0048_5910,
            super::tesform::add_chunk_word(e, CHUNK_WNAM, form_id)
        );
    }
    let mut node = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, Ptr::new(base))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = node_item(e, node);
        typed_call!(
            FAMILY,
            0x004f_77c0,
            super::region::save_points(e, Ptr::new(item))
        );
        node = node_next(e, node);
    }
    let mut node = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, this)
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = node_item(e, node);
        e.vcall(item, 4, &args![]);
        node = node_next(e, node);
    }
    typed_call!(FAMILY, 0x0048_5680, super::tesform::close_form(e, base));
}

// Typed from 004f10d0
/// Copies a `TESRegion` into `target` (allocating and constructing a new
/// `TESRegion` when `target` is null), copying form fields, data entries, and
/// each non-null point list into the destination.
pub fn region_copy(e: &mut Engine, this: Ptr, target: u32) -> u32 {
    let dest = if target != 0 {
        target
    } else {
        let mem = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x38)
        )
        .addr();
        if mem != 0 {
            typed_call!(FAMILY, 0x004f_0770, region_construct(e, Ptr::new(mem))).addr()
        } else {
            0
        }
    };
    let mut node = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, Ptr::new(this.addr()))
    );
    typed_call!(
        FAMILY,
        0x0048_5130,
        super::tesform::copy(e, this.addr(), dest)
    );
    let dest_data = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, Ptr::new(dest))
    );
    let src_data = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, this)
    );
    typed_call!(
        FAMILY,
        0x004f_3470,
        super::region::copy_data_list(e, Ptr::new(src_data), dest_data)
    );
    e.with_stack(4, |e, slot| {
        while node != 0 {
            if node_item(e, node) == 0 {
                break;
            }
            let item = node_item(e, node);
            let copied = typed_call!(FAMILY, 0x004f_80c0, polygon_copy(e, Ptr::new(item), 0));
            e.mem.set_u32(slot.addr(), copied);
            let dest_list = typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, Ptr::new(dest))
            );
            typed_call!(
                FAMILY,
                0x005a_e3d0,
                super::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    Ptr::new(dest_list),
                    slot
                )
            );
            node = node_next(e, node);
        }
    });
    dest
}

// Typed from 004f11e0
/// Validates a `TESRegion`: checks that both `+0x1c` and `+0x18` are non-null,
/// validates the data list with `004f3610`, and verifies every non-null polygon
/// in `+0x1c` with `004f81e0(1)`.
pub fn region_validate(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mut node = e.mem.u32(base.wrapping_add(0x1c));
    if e.mem.u32(base.wrapping_add(0x1c)) == 0 || e.mem.u32(base.wrapping_add(0x18)) == 0 {
        return false;
    }
    let data = e.mem.u32(base.wrapping_add(0x18));
    if !typed_call!(FAMILY, 0x004f_3610, super::region::test_node(e, data)) {
        return false;
    }
    while node != 0 {
        if node_item(e, node) == 0 {
            break;
        }
        let item = node_item(e, node);
        if !typed_call!(FAMILY, 0x004f_81e0, polygon_is_valid(e, Ptr::new(item), 1)) {
            return false;
        }
        node = node_next(e, node);
    }
    true
}

// Typed from 004f12b0
/// Computes the 16-bit save payload size for region global data: `2 + 8 * count`
/// over the list at `+4` of the region manager retrieved from `TESDataHandler`.
pub fn region_save_size(e: &mut Engine) -> u16 {
    let handler: u32 = e.global(TES_DATA_HANDLER);
    let manager = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69d0,
        crate::extra_data::records::word_1d8(e, handler)
    );
    let count = e
        .call(LIST_COUNT_5AE380, &args![manager.wrapping_add(4)])
        .u32();
    crate::word_as::<u16>(2u32.wrapping_add(count.wrapping_mul(8)))
}

fn polygon_bound(e: &mut Engine, this: Ptr, offset: u32, use_x: bool, smallest: bool) -> f64 {
    let (init_addr, limit_addr) = if smallest {
        (FLOAT_MAX_ADDR, DOUBLE_FLOAT_MAX_ADDR)
    } else {
        (FLOAT_MIN_ADDR, DOUBLE_FLOAT_MIN_ADDR)
    };
    let mut best = x87_store32(x87_load32(e.global::<u32>(init_addr)));
    let cached = x87_load32(e.mem.u32(this.addr().wrapping_add(offset)));
    let limit: f64 = e.global(limit_addr);
    let is_cached = if smallest {
        cached < limit
    } else {
        cached > limit
    };
    if is_cached {
        return x87_load32(e.mem.u32(this.addr().wrapping_add(offset)));
    }
    let mut node = this.addr();
    while node != 0 && node_item(e, node) != 0 {
        let pt = node_item(e, node);
        let value = if use_x {
            point_x(e, pt)
        } else {
            point_y(e, pt)
        };
        let current = x87_load32(best);
        let better = if smallest {
            current > value
        } else {
            current < value
        };
        if better {
            let pt = node_item(e, node);
            let value = if use_x {
                point_x(e, pt)
            } else {
                point_y(e, pt)
            };
            best = x87_store32(value);
        }
        node = node_next(e, node);
    }
    x87_load32(best)
}

// Typed from 004f7ca0
/// Inserts `point` at the head of a `TESRegionPointList` if non-null, separated
/// from the existing head by at least `distance`, and free of self-intersections;
/// increments the count at `+0x24` and updates the cached bounding box.
pub fn polygon_add_point(e: &mut Engine, this: Ptr, point: u32, distance: u32) -> bool {
    if point == 0 {
        return false;
    }
    if node_item(e, this.addr()) != 0 {
        let first = node_item(e, this.addr());
        let dist_sq = x87_load32(
            typed_call!(
                FAMILY,
                0x004f_7230,
                super::region::point_distance_squared(e, Ptr::new(first), Ptr::new(point))
            )
            .to_bits(),
        );
        let limit_sq = x87_mul(x87_load32(distance), x87_m32(distance));
        if limit_sq > dist_sq {
            return false;
        }
    }
    let stored = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), point);
        typed_call!(
            FAMILY,
            0x005a_e3d0,
            super::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, this, slot)
        );
        e.mem.u32(slot.addr())
    });
    if typed_call!(FAMILY, 0x004f_8220, polygon_has_crossing(e, this, 0)) {
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, this)
        );
        return false;
    }
    let base = this.addr();
    let count = e.mem.u32(base.wrapping_add(0x24)).wrapping_add(1);
    e.mem.set_u32(base.wrapping_add(0x24), count);
    for (offset, use_x, smallest) in [
        (0x10u32, true, true),
        (0x14, false, true),
        (0x18, true, false),
        (0x1c, false, false),
    ] {
        let value = if use_x {
            point_x(e, stored)
        } else {
            point_y(e, stored)
        };
        let cached = x87_load32(e.mem.u32(base.wrapping_add(offset)));
        let update = if smallest {
            cached > value
        } else {
            cached < value
        };
        if update {
            let value = if use_x {
                point_x(e, stored)
            } else {
                point_y(e, stored)
            };
            e.mem.set_u32(base.wrapping_add(offset), x87_store32(value));
        }
    }
    true
}

// Typed from 004f7dd0
/// Clears every point from a `TESRegionPointList`, freeing owned points when
/// `+0xc` is set, resetting count `+0x24` to zero, and restoring sentinel bounds.
pub fn polygon_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    while typed_call!(
        FAMILY,
        0x0059_bb30,
        super::unplaced_a_005::creature_notes_misc::word_at_24(e, this)
    ) != 0
    {
        let item = node_item(e, base);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, this)
        );
        let remaining = e.mem.u32(base.wrapping_add(0x24)).wrapping_sub(1);
        e.mem.set_u32(base.wrapping_add(0x24), remaining);
        if item != 0 && e.mem.u8(base.wrapping_add(0xc)) != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, Ptr::new(item))
            );
        }
    }
    e.mem.set_u32(base.wrapping_add(0x24), 0);
    let max_y = x87_quiet_bits(e.global::<u32>(FLOAT_MAX_ADDR));
    e.mem.set_u32(base.wrapping_add(0x14), max_y);
    let max_x = x87_quiet_bits(e.global::<u32>(FLOAT_MAX_ADDR));
    e.mem.set_u32(base.wrapping_add(0x10), max_x);
    let min_y = x87_quiet_bits(e.global::<u32>(FLOAT_MIN_ADDR));
    e.mem.set_u32(base.wrapping_add(0x1c), min_y);
    let min_x = x87_quiet_bits(e.global::<u32>(FLOAT_MIN_ADDR));
    e.mem.set_u32(base.wrapping_add(0x18), min_x);
}

// Typed from 004f7e80
/// Returns the minimum X bound of a `TESRegionPointList`, using cached `+0x10`
/// when valid or scanning all points.
pub fn polygon_min_x(e: &mut Engine, this: Ptr) -> f64 {
    polygon_bound(e, this, 0x10, true, true)
}

// Typed from 004f7f10
/// Returns the maximum X bound of a `TESRegionPointList`, using cached `+0x18`
/// when valid or scanning all points.
pub fn polygon_max_x(e: &mut Engine, this: Ptr) -> f64 {
    polygon_bound(e, this, 0x18, true, false)
}

// Typed from 004f7fa0
/// Returns the minimum Y bound of a `TESRegionPointList`, using cached `+0x14`
/// when valid or scanning all points.
pub fn polygon_min_y(e: &mut Engine, this: Ptr) -> f64 {
    polygon_bound(e, this, 0x14, false, true)
}

// Typed from 004f8030
/// Returns the maximum Y bound of a `TESRegionPointList`, using cached `+0x1c`
/// when valid or scanning all points.
pub fn polygon_max_y(e: &mut Engine, this: Ptr) -> f64 {
    polygon_bound(e, this, 0x1c, false, false)
}

// Typed from 004f80c0
/// Clones a `TESRegionPointList` into `target` (or a freshly allocated list
/// matching `+0xc` ownership when `target` is null), duplicating points when
/// the destination owns them.
pub fn polygon_copy(e: &mut Engine, this: Ptr, target: u32) -> u32 {
    let dest = if target != 0 {
        target
    } else {
        let mem = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x28)
        )
        .addr();
        if mem != 0 {
            let owns = e.mem.u8(this.addr().wrapping_add(0xc));
            typed_call!(
                FAMILY,
                0x004f_7680,
                super::region::construct_point_list(e, Ptr::new(mem), owns)
            )
            .addr()
        } else {
            0
        }
    };
    let mut node = this.addr();
    while node != 0 {
        if e.mem.u8(dest.wrapping_add(0xc)) != 0 {
            let item = node_item(e, node);
            let copy = typed_call!(
                FAMILY,
                0x004f_7130,
                super::region::copy_region_point(e, Ptr::new(item), Ptr::new(0))
            )
            .addr();
            if !typed_call!(
                FAMILY,
                0x004f_7ca0,
                polygon_add_point(e, Ptr::new(dest), copy, 0)
            ) {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, Ptr::new(copy))
                );
            }
        } else {
            let item = node_item(e, node);
            typed_call!(
                FAMILY,
                0x004f_7ca0,
                polygon_add_point(e, Ptr::new(dest), item, 0)
            );
        }
        node = node_next(e, node);
    }
    dest
}

// Typed from 004f81e0
/// Checks whether a `TESRegionPointList` forms a valid simple polygon: optionally
/// requires at least three points and verifies no edges cross (`004f8220(1)`).
pub fn polygon_is_valid(e: &mut Engine, this: Ptr, check_count: u8) -> bool {
    if check_count != 0
        && typed_call!(
            FAMILY,
            0x0059_bb30,
            super::unplaced_a_005::creature_notes_misc::word_at_24(e, this)
        ) < 3
    {
        return false;
    }
    !typed_call!(FAMILY, 0x004f_8220, polygon_has_crossing(e, this, 1))
}

// Typed from 004f8220
/// Tests non-adjacent edge pairs of a `TESRegionPointList` for intersection via
/// `004f7310`, optionally closing the last edge back to the head when `wrap != 0`.
pub fn polygon_has_crossing(e: &mut Engine, this: Ptr, wrap: u8) -> bool {
    if typed_call!(
        FAMILY,
        0x0059_bb30,
        super::unplaced_a_005::creature_notes_misc::word_at_24(e, this)
    ) < 4
    {
        return false;
    }
    let head = this.addr();
    let mut first = head;
    let mut second = node_next(e, first);
    let init_third = node_next(e, second);
    let _ = node_next(e, init_third);
    while node_next(e, second) != 0 {
        let mut third = node_next(e, second);
        let mut fourth = if third != 0 { node_next(e, third) } else { 0 };
        loop {
            let mut at_end = false;
            if fourth == 0 {
                if wrap != 0 && first != head {
                    fourth = head;
                }
                at_end = true;
            }
            if first != 0 && second != 0 && third != 0 && fourth != 0 {
                let d = node_item(e, fourth);
                let c = node_item(e, third);
                let b = node_item(e, second);
                let a = node_item(e, first);
                if typed_call!(
                    FAMILY,
                    0x004f_7310,
                    super::region::segments_intersect(
                        e,
                        Ptr::new(a),
                        Ptr::new(b),
                        Ptr::new(c),
                        Ptr::new(d)
                    )
                ) {
                    return true;
                }
            }
            third = fourth;
            if fourth != 0 {
                fourth = node_next(e, fourth);
            }
            if at_end {
                break;
            }
        }
        first = second;
        second = node_next(e, second);
    }
    false
}

// Typed from 004f8360
/// Determines whether `point` lies inside the polygon using bounding-box rejection
/// followed by horizontal ray-crossing parity over all closed edges.
pub fn polygon_contains_point(e: &mut Engine, this: Ptr, point: u32) -> bool {
    if point == 0
        || typed_call!(
            FAMILY,
            0x0059_bb30,
            super::unplaced_a_005::creature_notes_misc::word_at_24(e, this)
        ) < 3
    {
        return false;
    }
    let px = point_x_stored(e, point);
    let py_bits = x87_store32(point_y(e, point));
    let py = x87_load32(py_bits);
    if px < typed_call!(FAMILY, 0x004f_7e80, polygon_min_x(e, this)) {
        return false;
    }
    if px > typed_call!(FAMILY, 0x004f_7f10, polygon_max_x(e, this)) {
        return false;
    }
    if py < typed_call!(FAMILY, 0x004f_7fa0, polygon_min_y(e, this)) {
        return false;
    }
    if py > typed_call!(FAMILY, 0x004f_8030, polygon_max_y(e, this)) {
        return false;
    }
    let head = this.addr();
    let mut crossings: i32 = 0;
    let mut node = head;
    loop {
        let mut next = node_next(e, node);
        if next == 0 {
            next = head;
        }
        let a = node_item(e, node);
        let b = node_item(e, next);
        let ax = point_x_stored(e, a);
        let bx = point_x_stored(e, b);
        let hit = if px < ax && px < bx {
            true
        } else if px < ax || px < bx {
            let y_arg = f32::from_bits(x87_store32(x87_load32(py_bits)));
            let crossing = x87_load32(
                typed_call!(
                    FAMILY,
                    0x004f_72a0,
                    super::region::line_x_at_y(e, Ptr::new(a), Ptr::new(b), y_arg)
                )
                .to_bits(),
            );
            px < crossing
        } else {
            false
        };
        if hit {
            let ay = point_y_stored(e, a);
            let by = point_y_stored(e, b);
            if (py < ay && by <= py) || (py >= ay && by > py) {
                crossings = crossings.wrapping_add(1);
            }
        }
        node = next;
        if node == head {
            break;
        }
    }
    crossings % 2 != 0
}

// Typed from 004f8560
/// Computes the normalized distance-to-border scale in `[0, 1]` for `point` and
/// `radius` inside a `TESRegionPointList`, consulting and updating the cached
/// query record at `+8`.
pub fn polygon_edge_scale(e: &mut Engine, this: Ptr, point: u32, radius: u32) -> f64 {
    let base = this.addr();
    let cache = e.mem.u32(base.wrapping_add(8));
    if cache != 0 {
        let matched = typed_call!(
            FAMILY,
            0x004f_7620,
            super::region::point_and_value_match(
                e,
                Ptr::new(cache),
                Ptr::new(point),
                f32::from_bits(x87_quiet_bits(radius))
            )
        );
        if matched {
            let cache = e.mem.u32(base.wrapping_add(8));
            return x87_load32(e.mem.u32(cache.wrapping_add(0xc)));
        }
    }
    let inside = typed_call!(FAMILY, 0x004f_8360, polygon_contains_point(e, this, point));
    if point == 0 || !inside {
        return 0.0;
    }
    let one: f64 = e.global(DOUBLE_ONE_ADDR);
    if x87_load32(radius) < one {
        return 1.0;
    }
    let mut best = x87_store32(x87_load32(e.global::<u32>(FLOAT_MAX_ADDR)));
    let mut node = base;
    let mut done = false;
    loop {
        let mut next = node_next(e, node);
        if next == 0 {
            next = base;
            done = true;
        }
        let start = node_item(e, node);
        let a = x87_store32(x87_load32(
            typed_call!(
                FAMILY,
                0x004f_7230,
                super::region::point_distance_squared(e, Ptr::new(point), Ptr::new(start))
            )
            .to_bits(),
        ));
        let end = node_item(e, next);
        let b = x87_store32(x87_load32(
            typed_call!(
                FAMILY,
                0x004f_7230,
                super::region::point_distance_squared(e, Ptr::new(point), Ptr::new(end))
            )
            .to_bits(),
        ));
        let end = node_item(e, next);
        let start = node_item(e, node);
        let c = x87_store32(typed_call!(
            FAMILY,
            0x004f_71f0,
            super::region::point_distance(e, Ptr::new(start), Ptr::new(end))
        ));
        let end = node_item(e, next);
        let start = node_item(e, node);
        let d = x87_store32(x87_load32(
            typed_call!(
                FAMILY,
                0x004f_7230,
                super::region::point_distance_squared(e, Ptr::new(start), Ptr::new(end))
            )
            .to_bits(),
        ));
        let numer = x87_store32(x87_add(x87_sub(x87_load32(d), x87_m32(b)), x87_m32(a)));
        let denom = x87_mul(x87_load32(c), e.global::<f64>(DOUBLE_TWO_ADDR));
        let t = x87_store32(x87_div(x87_m32(numer), denom));
        let dist_sq = if x87_load32(c) <= x87_load32(t) {
            x87_quiet_bits(b)
        } else if x87_load32(t) <= e.global::<f64>(DOUBLE_ZERO_ADDR) {
            x87_quiet_bits(a)
        } else {
            x87_store32(x87_sub(x87_m32(a), x87_mul(x87_load32(t), x87_m32(t))))
        };
        if x87_load32(best) > x87_load32(dist_sq) {
            best = x87_quiet_bits(dist_sq);
        }
        node = next;
        if done {
            break;
        }
    }
    let root = typed_call!(
        crate::pathing::FAMILY,
        0x0040_19d0,
        crate::pathing::point::root_rounded(e, f32::from_bits(x87_quiet_bits(best)))
    );
    let min_dist = x87_store32(x87_load32(root.to_bits()));
    let scale = if x87_load32(radius) <= x87_load32(min_dist) {
        1.0f32.to_bits()
    } else {
        x87_store32(x87_div(x87_load32(min_dist), x87_m32(radius)))
    };
    let old_cache = e.mem.u32(base.wrapping_add(8));
    if old_cache != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(old_cache))
        );
    }
    let mem = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10)
    )
    .addr();
    let new_cache = if mem != 0 {
        typed_call!(
            FAMILY,
            0x004f_87e0,
            polygon_cache_point_construct(e, Ptr::new(mem))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base.wrapping_add(8), new_cache);
    let cache = e.mem.u32(base.wrapping_add(8));
    typed_call!(
        FAMILY,
        0x004f_7130,
        super::region::copy_region_point(e, Ptr::new(point), Ptr::new(cache))
    );
    let cache = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(cache.wrapping_add(8), x87_quiet_bits(radius));
    let cache = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(cache.wrapping_add(0xc), x87_quiet_bits(scale));
    x87_load32(scale)
}

// Typed from 004f87e0
/// Initializes a cached region point block by invoking `TESRegionPoint::TESRegionPoint`
/// (`004f6fc0`) and returning `this`.
pub fn polygon_cache_point_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_6fc0, super::region::construct_point(e, this));
    this
}

// Typed from 004f8a30
/// Looks up `key` via `004f8a90` into a zero-initialized stack slot and returns
/// the retrieved word (or 0 if absent).
pub fn addon_map_lookup_value(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        typed_call!(
            FAMILY,
            0x004f_8a90,
            addon_map_get_at(e, this, key, out.addr())
        );
        e.mem.u32(out.addr())
    })
}

// Typed from 004f8a90
/// Forwards a map lookup on the `NiTMapBase` member at `this + 0x10c` to
/// `00853130` and returns its status byte.
pub fn addon_map_get_at(e: &mut Engine, this: Ptr, key: u32, out: u32) -> u8 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0085_3130,
        crate::dispatch::refs::map_lookup(e, this.byte_add(0x10c), key, Ptr::new(out))
    )
}

// Typed from 004f8ac0
/// Copies `text` into the `0x104`-byte inline buffer at `this + 4` with `strcpy_s`
/// (`00406d30`), or writes a leading NUL byte when `text` is null.
pub fn addon_set_name_buffer(e: &mut Engine, this: Ptr, text: u32) {
    let buffer = this.addr().wrapping_add(4);
    if text != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), 0x104, Ptr::new(text))
        );
    } else {
        e.mem.set_u8(buffer, 0);
    }
}

// Typed from 004f8b00
/// Constructs a `BGSAddonNode` form: initializes `TESBoundObject` (`0050e820`)
/// and `TESModelTextureSwap` (`+0x30`, `0048a3d0`), writes both vtables, sets
/// `+0x50` to `-1`, tags form type `0x58`, and clears remaining fields (`004f8c50`).
pub fn addon_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0050_e820,
        super::object::bound_object_construct(e, base)
    );
    typed_call!(
        FAMILY,
        0x0048_a3d0,
        super::component_parts::texture_swap_construct(e, base.wrapping_add(0x30))
    );
    e.mem.set_u32(base, ADDON_NODE_VTABLE_MAIN);
    e.mem
        .set_u32(base.wrapping_add(0x30), ADDON_NODE_VTABLE_MODEL);
    e.mem.set_u32(base.wrapping_add(0x50), u32::MAX);
    e.call(SET_FORM_TYPE, &args![this, 0x58u32]);
    typed_call!(FAMILY, 0x004f_8c50, addon_node_clear_fields(e, this));
    this
}

// Typed from 004f8b90
/// Scalar deleting destructor for `BGSAddonNode`: runs `004f8bc0` and frees
/// `this` when bit 0 of `flags` is set.
pub fn addon_node_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_8bc0, addon_node_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 004f8bc0
/// Destroys a `BGSAddonNode`: restores vtables `01024214`/`010241f0`, unregisters
/// from `TESDataHandler` (`011c3f2c`) if non-null via `00461930`, and destroys
/// its model component (`+0x30`) and `TESBoundObject` base.
pub fn addon_node_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ADDON_NODE_VTABLE_MAIN);
    e.mem
        .set_u32(base.wrapping_add(0x30), ADDON_NODE_VTABLE_MODEL);
    let handler: u32 = e.global(TES_DATA_HANDLER);
    if handler != 0 {
        typed_call!(
            FAMILY,
            0x0046_1930,
            super::methods::tesdatahandler_call_member_addon_node_get_index(
                e,
                Ptr::new(handler),
                this
            )
        );
    }
    typed_call!(
        FAMILY,
        0x0048_a490,
        super::operations::tes_model_texture_swap_destruct(e, Ptr::new(base.wrapping_add(0x30)))
    );
    typed_call!(
        FAMILY,
        0x0050_e9f0,
        super::object::bound_object_destruct(e, base)
    );
}

// Typed from 004f8c50
/// Zeroes `BGSAddonNode` fields at `+0x54`, `+0x58` (4 bytes via `memset`), and
/// `+0x5c`.
pub fn addon_node_clear_fields(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(0x54), 0);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, Ptr::new(base.wrapping_add(0x58)), 0, 4)
    );
    e.mem.set_u32(base.wrapping_add(0x5c), 0);
}

// Typed from 00502180
/// Returns whether bit `0x20` is set in the byte at `this + 0x24`.
pub fn flag_bit_20_at_24(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x24)) & 0x20 != 0
}

// Typed from 005021a0
/// Returns whether bit `0` is set in the byte at `this + 8`.
pub fn flag_bit_0_at_8(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(8)) & 1 != 0
}

fn read_chunk_u32(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        typed_call!(
            FAMILY,
            0x0047_27f0,
            super::operations::tes_file_get_chunk_data(e, file, slot)
        );
        e.mem.u32(slot.addr())
    })
}

fn load_string_chunk(e: &mut Engine, file: Ptr, dst: u32) {
    let size = typed_call!(
        FAMILY,
        0x0040_1660,
        super::records::get_tes_file_m_actual_chunk_size(e, file)
    );
    e.with_stack(aligned_stack_bytes(size), |e, buffer| {
        typed_call!(
            FAMILY,
            0x0047_2890,
            super::plugin_loading::read_sized_chunk(e, Ptr::new(file.addr()), buffer, 0)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, Ptr::new(dst), buffer, 0)
        );
    });
}

// Typed from 00502cd0
/// Loads a `TESAmmo` record (form type `0x29`) from `file`, preparing the form
/// and sub-object, dispatching every subrecord chunk, endian-swapping `DATA` and
/// `DAT2` when required, and returning whether the form type matched.
pub fn ammo_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    let form_type = typed_call!(
        FAMILY,
        0x0047_2660,
        super::operations::tes_file_get_tes_form(e, file)
    );
    if (form_type & 0xff) != u32::from(AMMO_FORM_TYPE) {
        return false;
    }
    let sub = typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, object)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, Ptr::new(sub))
    );
    typed_call!(
        FAMILY,
        0x0048_5110,
        super::tesform::load_form(e, object, file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        super::tesform::set_flag_8(e, object, false)
    );
    loop {
        let chunk = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_FULL => {
                let comp = component_ptr(object, 0x30);
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    super::form_components::load_full_name(e, comp, file.addr())
                );
            }
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                let model = component_ptr(object, 0x3c);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DAT2 => {
                let dat2 = object.wrapping_add(0xb0);
                typed_call!(
                    FAMILY,
                    0x0047_2890,
                    super::plugin_loading::read_sized_chunk(
                        e,
                        Ptr::new(file.addr()),
                        Ptr::new(dat2),
                        0x14
                    )
                );
                if typed_call!(
                    FAMILY,
                    0x0040_1680,
                    super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
                ) != 0
                {
                    typed_call!(FAMILY, 0x0050_3240, ammo_swap_dat2(e, Ptr::new(dat2)));
                }
            }
            CHUNK_DATA => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    super::tesform::load_data(e, object, file.addr(), object.wrapping_add(0xa8), 8)
                );
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    super::records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack(aligned_stack_bytes(size), |e, buffer| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        super::plugin_loading::read_sized_chunk(
                            e,
                            Ptr::new(file.addr()),
                            buffer,
                            0x200
                        )
                    );
                    e.vcall(object, 0x134, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(object, 0xe0, &args![file]);
            }
            CHUNK_DSTD | CHUNK_DEST => {
                let dest = component_ptr(object, 0x88);
                typed_call!(
                    FAMILY,
                    0x0047_81e0,
                    super::impact_records::bgs_destructible_object_form_load_chunk(
                        e,
                        Ptr::new(dest),
                        file
                    )
                );
            }
            CHUNK_SCRI => {
                let word = read_chunk_u32(e, file);
                let script = object.wrapping_add(0x9c);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        Ptr::new(script),
                        word
                    )
                );
                typed_call!(
                    FAMILY,
                    0x0048_cd90,
                    super::inventory_updates::tes_scriptable_form_init_item(
                        e,
                        Ptr::new(script),
                        this
                    )
                );
            }
            CHUNK_RCIL => {
                let word = read_chunk_u32(e, file);
                e.with_stack(4, |e, copy| {
                    e.mem.set_u32(copy.addr(), word);
                    let sub = typed_call!(
                        crate::ai::FAMILY,
                        0x0092_3000,
                        crate::ai::actor_step::member_at_d4(e, object)
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            Ptr::new(sub),
                            copy
                        )
                    );
                });
            }
            CHUNK_ICON => {
                let icon = component_ptr(object, 0x5c);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(icon),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MICO => {
                let mico = component_ptr(object, 0x68);
                typed_call!(
                    FAMILY,
                    0x0047_a290,
                    super::lifecycle::bgsmessageicon_load_texture_chunk(e, Ptr::new(mico), file)
                );
            }
            CHUNK_MODS => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    super::records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack(aligned_stack_bytes(size), |e, buffer| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        super::plugin_loading::read_sized_chunk(
                            e,
                            Ptr::new(file.addr()),
                            buffer,
                            size
                        )
                    );
                    let version = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3570,
                        crate::magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_a7b0,
                        crate::forms::texture_swaps::unpack(
                            e,
                            crate::word_as(object.wrapping_add(0x3c)),
                            crate::word_as(buffer),
                            crate::word_as(size),
                            crate::word_as(u32::from(version))
                        )
                    );
                });
            }
            CHUNK_ONAM => load_string_chunk(e, file, object.wrapping_add(0xc4)),
            CHUNK_QNAM => load_string_chunk(e, file, object.wrapping_add(0xcc)),
            CHUNK_YNAM => {
                let word = read_chunk_u32(e, file);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        Ptr::new(object.wrapping_add(0x90)),
                        word
                    )
                );
            }
            CHUNK_ZNAM => {
                let word = read_chunk_u32(e, file);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_3550,
                    crate::cell_refs::extra_list::set_next(e, object.wrapping_add(0x90), word)
                );
            }
            _ => {}
        }
        if chunk == CHUNK_DATA
            && typed_call!(
                FAMILY,
                0x0040_1680,
                super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
            ) != 0
        {
            typed_call!(
                FAMILY,
                0x0050_3210,
                ammo_swap_data(e, Ptr::new(object.wrapping_add(0xa8)))
            );
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}

// Typed from 00503210
/// Byte-swaps the 32-bit word at `this` in place via `00401080` with flag 0.
pub fn ammo_swap_data(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, this, 0)
    );
}

// Typed from 00503240
/// Byte-swaps the two 32-bit words at `this + 8` and `this + 0x10` in place via
/// `00401080`.
pub fn ammo_swap_dat2(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, this.byte_add(8), 0)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, this.byte_add(0x10), 0)
    );
}

// Typed from 00505cf0
/// Scalar deleting destructor running `00505d20` and freeing `this` when bit 0
/// of `flags` is set.
pub fn form_deleting_destructor_5cf0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0050_5d20, form_destruct_5d20(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00505d20
/// Destroys a form with vtable `0102685c`: tears down the three `TESTexture`
/// members at `+0x164`, `+0x158`, and `+0x14c` before calling `TESForm::~TESForm`.
pub fn form_destruct_5d20(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, FORM_DESTRUCT_VTABLE);
    for offset in [0x164u32, 0x158, 0x14c] {
        typed_call!(
            FAMILY,
            0x0048_e2e0,
            super::component_parts::texture_destruct(e, base.wrapping_add(offset))
        );
    }
    typed_call!(FAMILY, 0x0048_3630, super::tesform::destructor(e, base));
}

// Typed from 00505dd0
/// Resolves a form's debris form ID during `InitItem` if not yet initialized:
/// applies the compile index, looks up the form, casts to `BGSDebris`, stores
/// it via `00505e50`, and marks flag 8 on `this`.
pub fn form_init_debris(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, this)
    ) {
        return;
    }
    let raw_id = typed_call!(
        crate::ai::FAMILY,
        0x005a_29b0,
        crate::ai::fields::middle_high_process_get_last_idle_played(e, this)
    )
    .addr();
    if raw_id != 0 {
        let resolved_id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), raw_id);
            let file = typed_call!(
                FAMILY,
                0x0048_4e60,
                super::tesform::get_file(e, this.addr(), -1)
            );
            typed_call!(
                FAMILY,
                0x0048_5d50,
                super::tesform::add_compile_index(e, slot.addr(), file)
            );
            e.mem.u32(slot.addr())
        });
        let form = typed_call!(
            FAMILY,
            0x0048_39c0,
            super::tesform::form_by_id(e, resolved_id)
        );
        let debris = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(e, form, 0, RTTI_TES_FORM, RTTI_BGS_DEBRIS, 0)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0050_5e50,
            crate::ai::fields::middle_high_process_set_last_idle_played(e, this, Ptr::new(debris))
        );
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        super::tesform::set_flag_8(e, this.addr(), true)
    );
}

// Typed from 00507610
/// Writes a single-precision float into `this + 0xb0`, quieting signaling NaNs
/// as x87 `FLD`/`FSTP` does.
pub fn set_float_b0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xb0),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 005076c0
/// Writes a single-precision float into `this + 0xc0`, quieting signaling NaNs
/// as x87 `FLD`/`FSTP` does.
pub fn set_float_c0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xc0),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00507700
/// Writes a single-precision float into `this + 0xfc`, quieting signaling NaNs
/// as x87 `FLD`/`FSTP` does.
pub fn set_float_fc(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xfc),
        x87_quiet_bits(value.to_bits()),
    );
}

/// The native functions of this module, registered by executable address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_0770, region_construct(Ptr) -> Ptr),
        entry!(0x004f_0890, region_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_08c0, region_destruct(Ptr)),
        entry!(0x004f_09e0, region_data_list_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_0a10, region_point_list_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_0a40, region_save_form(Ptr)),
        entry!(0x004f_10d0, region_copy(Ptr, u32) -> u32),
        entry!(0x004f_11e0, region_validate(Ptr) -> bool),
        entry!(0x004f_12b0, region_save_size() -> u16),
        entry!(0x004f_7ca0, polygon_add_point(Ptr, u32, u32) -> bool),
        entry!(0x004f_7dd0, polygon_clear(Ptr)),
        entry!(0x004f_7e80, polygon_min_x(Ptr) -> f64),
        entry!(0x004f_7f10, polygon_max_x(Ptr) -> f64),
        entry!(0x004f_7fa0, polygon_min_y(Ptr) -> f64),
        entry!(0x004f_8030, polygon_max_y(Ptr) -> f64),
        entry!(0x004f_80c0, polygon_copy(Ptr, u32) -> u32),
        entry!(0x004f_81e0, polygon_is_valid(Ptr, u8) -> bool),
        entry!(0x004f_8220, polygon_has_crossing(Ptr, u8) -> bool),
        entry!(0x004f_8360, polygon_contains_point(Ptr, u32) -> bool),
        entry!(0x004f_8560, polygon_edge_scale(Ptr, u32, u32) -> f64),
        entry!(0x004f_87e0, polygon_cache_point_construct(Ptr) -> Ptr),
        entry!(0x004f_8a30, addon_map_lookup_value(Ptr, u32) -> u32),
        entry!(0x004f_8a90, addon_map_get_at(Ptr, u32, u32) -> u8),
        entry!(0x004f_8ac0, addon_set_name_buffer(Ptr, u32)),
        entry!(0x004f_8b00, addon_node_construct(Ptr) -> Ptr),
        entry!(0x004f_8b90, addon_node_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_8bc0, addon_node_destruct(Ptr)),
        entry!(0x004f_8c50, addon_node_clear_fields(Ptr)),
        entry!(0x0050_2180, flag_bit_20_at_24(Ptr) -> bool),
        entry!(0x0050_21a0, flag_bit_0_at_8(Ptr) -> bool),
        entry!(0x0050_2cd0, ammo_load(Ptr, Ptr) -> bool),
        entry!(0x0050_3210, ammo_swap_data(Ptr)),
        entry!(0x0050_3240, ammo_swap_dat2(Ptr)),
        entry!(0x0050_5cf0, form_deleting_destructor_5cf0(Ptr, u32) -> Ptr),
        entry!(0x0050_5d20, form_destruct_5d20(Ptr)),
        entry!(0x0050_5dd0, form_init_debris(Ptr)),
        entry!(0x0050_7610, set_float_b0(Ptr, f32)),
        entry!(0x0050_76c0, set_float_c0(Ptr, f32)),
        entry!(0x0050_7700, set_float_fc(Ptr, f32)),
    ]
}
