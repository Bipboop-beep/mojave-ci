//! `MagicFogProjectile` (the Xbox PDB unit `fallout/magic`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_0081a920.rs`), native: whether it can
//! update, the target-list insert, the node store, the debug area sphere and the save size.
//!
//! PC offsets, each the Xbox PDB's minus 0x10: `eState` +0xB4, `pTargetList` +0xC8 (a list of
//! 0xC-byte nodes: two words and the next node).
//!
//! **Threads.** Projectiles run on the main thread: [`super::MAGIC`] is `Threads::Both`.
//! **Floats.** The debug sphere's radius comes from an x87 product and quotient, each kept at
//! the running thread's precision and stored as a float where the exe stores one.

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// `eState` (Xbox PDB `MagicFogProjectile` +0xC4, PC +0xB4) and `pTargetList` (Xbox PDB +0xD8,
/// PC +0xC8).
const STATE: u32 = 0xb4;
const TARGET_LIST: u32 = 0xc8;

/// `00438170` (`thiscall`, one word: a C string): constructs a string at `this` from it, and
/// `004381b0` (`thiscall`) destroys it.
const STRING_CONSTRUCT: u32 = 0x0043_8170;
/// `"MagicAreaDisplay"` (`0107a898`).
const MAGIC_AREA_DISPLAY: u32 = 0x0107_a898;
/// The setting at `011d15e0` whose float value scales the area.
const AREA_SETTING: u32 = 0x011d_15e0;
/// `00a5b950` (`thiscall`, one word: a string): names the object.
/// Three words at `011f426c` (a point).
const GLOBAL_POINT: u32 = 0x011f_426c;
/// `NiMaterialProperty::NiMaterialProperty` (`00a75650`; `thiscall`).
const PROPERTY_ARGUMENT: u32 = 0x011a_9b7c;
/// `004bc450` (`thiscall`, one word: a point's address).
const PROPERTY_POINT: u32 = 0x004b_c450;
/// The save game object at `011de45c` and `008df040` (`thiscall`): its version byte (+0x80).
const SAVE_GAME: u32 = 0x011d_e45c;

/// The projectile's vtable slot +0x1D0 (no stack words): its scene object.
const SLOT_1D0: u32 = 0x1d0;
/// The scene object's slots: +0x9C (one word: a name; finds a child object), +0xC (no stack
/// words; a node or null), +0xDC (two words: child, 1; attaches the child).
const SLOT_9C: u32 = 0x9c;
const SLOT_0C: u32 = 0xc;
const SLOT_DC: u32 = 0xdc;
/// The target's vtable slot +4 (no stack words).
const SLOT_04: u32 = 0x4;

// Typed from 0081a920
/// Unnamed (`thiscall`): true when `eState` (+0xB4) is not 1 and bit 0x20 of the form flags
/// (`00440d80`) is clear.
pub fn can_update(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + STATE) != 1
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
}

/// A target-list node: the three words at +0, +4 and +8.
fn store_node(e: &mut Engine, this: Ptr, key: u32, value: u32, next: u32) -> Ptr {
    e.mem.set_u32(this.addr(), key);
    e.mem.set_u32(this.addr() + 4, value);
    e.mem.set_u32(this.addr() + 8, next);
    this
}

// Typed from 0081aa80
/// Unnamed (`thiscall`, `RET 0xc`): a target list node: the three words at +0, +4 and +8.
/// Returns `this`.
pub fn target_list_node_construct(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    value: u32,
    next: u32,
) -> Ptr {
    store_node(e, this, key, value, next)
}

// Typed from 0081a960
/// Unnamed (`thiscall`, `RET 8`): false when `first` or `second` is null; true when the word at
/// +8 of `second` (`0044ddc0`) differs from the projectile's word at +0x98 (`00810fd0`).
/// Otherwise it takes `first`'s slot +4 and `second`'s word at +0xC (`0084e3a0`) as a pair:
/// false when a node of the target list (+0xC8) already holds that pair; else a new 0xC-byte
/// node (`00401000`, [`store_node`]) with the pair and the old list head becomes the head (0
/// when the allocation fails), and true.
pub fn add_target_pair(e: &mut Engine, this: Ptr, first: u32, second: u32) -> bool {
    let base = this.addr();
    if first == 0 || second == 0 {
        return false;
    }
    let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, second));
    if owner
        != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_0fd0,
            crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
        )
    {
        return true;
    }
    let key = e.vcall(first, SLOT_04, &args![]).u32();
    let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, second));
    let mut node = e.mem.u32(base + TARGET_LIST);
    while node != 0 {
        if e.mem.u32(node) == key && e.mem.u32(node + 4) == value {
            return false;
        }
        node = e.mem.u32(node + 8);
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let head = if block == 0 {
        0
    } else {
        let next = e.mem.u32(base + TARGET_LIST);
        typed_call!(
            super::FAMILY,
            0x0081_aa80,
            target_list_node_construct(e, Ptr::new(block), key, value, next)
        )
        .addr()
    };
    e.mem.set_u32(base + TARGET_LIST, head);
    true
}

// Typed from 0081aab0
/// Unnamed (`thiscall`, plain `RET`): adds a debug sphere for the area. Nothing happens when
/// the projectile's scene object (slot +0x1D0) is null, already has a child named
/// `"MagicAreaDisplay"` (its slot +0x9C with a string made by `00438170` and destroyed by
/// `004381b0`) or is no node (slot +0xC). Otherwise the radius is `value of the setting at
/// 011d15e0 * area of the dominant effect` (`00586150`, `00404420`; x87, the product kept at
/// the running precision) divided by the object's float at +0x64 (`009cdae0`), rounded to
/// `float`; a sphere (`00c56680` with the radius, 10, 10, 0) is named `"MagicAreaDisplay"`,
/// placed at the point at `011f426c` (`00440460`), passed with a zero point to `00c84470`
/// together with the word `00931ed0` writes, given a new material property (0x4C bytes,
/// `00aa13e0`, `00a75650`; `004534f0` twice with `011a9b7c`, `004bc450` with the zero point) and
/// attached to the node (slot +0xDC with 1), whose properties are then updated (`00a5a040`).
pub fn add_debug_sphere(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x20, |e, frame| {
        let first_name = frame.addr();
        let second_name = frame.addr() + 4;
        let out_word = frame.addr() + 8;
        let zero_point = frame.addr() + 0xc;
        let object = e.vcall(base, SLOT_1D0, &args![]).u32();
        let has_display = if object == 0 {
            true
        } else {
            let name = e
                .call(STRING_CONSTRUCT, &args![first_name, MAGIC_AREA_DISPLAY])
                .u32();
            let found = e.vcall(object, SLOT_9C, &args![name]).u32() != 0;
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(first_name))
            );
            found
        };
        if has_display {
            return;
        }
        let node = e.vcall(object, SLOT_0C, &args![]).u32();
        if node == 0 {
            return;
        }
        let dominant = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
        )
        .addr();
        let area = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4420,
            crate::magic::operations::effect_item_get_area(e, crate::word_as(dominant))
        );
        let area = f64::from(area);
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(AREA_SETTING))
        );
        let product = x87_mul(x87_load32(e.mem.u32(value)), area);
        let divisor = f64::from(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_dae0,
            crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(object))
        ));
        let radius = x87_store32(x87_div(product, divisor));
        let sphere = engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c5_6680,
            crate::geometry::test_objects::sphere(
                e,
                crate::word_as(radius),
                crate::word_as(0xau32),
                crate::word_as(0xau32),
                0
            );
            words radius, 0xau32, 0xau32, 0u32
        );
        let name = e
            .call(STRING_CONSTRUCT, &args![second_name, MAGIC_AREA_DISPLAY])
            .u32();
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(sphere), crate::word_as(name)); registers sphere, name);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(second_name))
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(sphere),
                crate::word_as(GLOBAL_POINT)
            )
        );
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, zero_point, 0.0f32, 0.0f32, 0.0f32)
        );
        let written = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_1ed0,
            crate::ai::movement::controller_word(e, crate::word_as(this), crate::word_as(out_word))
        );
        let word = e.mem.u32(written);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4470,
            crate::havok::collision_filter::bhk_collision_filter_get_debug_color(
                e,
                crate::word_as(word),
                crate::word_as(zero_point)
            )
        );
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x4cu32)
        );
        let property = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_5650, crate::nimain::material_property::construct(e, crate::word_as(block)); registers block).u32()
        };
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(
                e,
                crate::word_as(property),
                crate::word_as(PROPERTY_ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(
                e,
                crate::word_as(property),
                crate::word_as(PROPERTY_ARGUMENT)
            )
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_c450, crate::forms::run_004bc3d0::fn_004bc450(e, crate::word_as(property), crate::word_as(zero_point)));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(sphere),
                crate::word_as(property)
            )
        );
        e.vcall(node, SLOT_DC, &args![sphere, 1u32]);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
    });
}

// Typed from 0081ad00
pub fn save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let base = this.addr();
    let mut size = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_e830,
        crate::magic::components::magicprojectile_query_mobile_object_save_size(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    for _ in 0..5 {
        size = size.wrapping_add(4);
    }
    if e.mem.u32(base + STATE) == 1 {
        size = size.wrapping_add(4);
    }
    let save_game: u32 = e.global(SAVE_GAME);
    if i32::from(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_game))
    )) >= 0x71
    {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
        let mut node = e.mem.u32(base + TARGET_LIST);
        while node != 0 {
            size = size.wrapping_add(4);
            size = size.wrapping_add(1);
            node = e.mem.u32(node + 8);
        }
    }
    size
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_a920, can_update(Ptr) -> bool),
        entry!(0x0081_a960, add_target_pair(Ptr, u32, u32) -> bool),
        entry!(0x0081_aa80, target_list_node_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0081_aab0, add_debug_sphere(Ptr)),
        entry!(0x0081_ad00, save_size(Ptr, u32) -> u16),
    ]
}
