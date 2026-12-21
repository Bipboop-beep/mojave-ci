//! `TESObjectREFR::Load3D` (Xbox PDB, `0056b2d0`): a reference's 3D loaded, or taken from its
//! primitive, and set up for the scene. The game runs it on main and on the AI threads (the cell
//! loads and the model loader's tasks).
//!
//! **Floats.** The function stores one float it computes: the random value's last three digits over
//! the double at `01017a40` (100.0), `FILD`, `FDIV qword`, `FSTP dword`. It keeps the x87's exact
//! division at the thread's precision (`x87_div`), then the store. The other floats it hands on are
//! loaded and stored unchanged (the callees' `ST0` stored to a float, the heading angle's `FLD dword`
//! quieting a signalling NaN), and the object health is compared with the double at `01012060` as
//! the float it is.
//!
//! **Calls.** Every call the exe makes stays, in its order. The reference unit's functions it
//! calls (`0056c760` to `0056c880`) are [`super::refr_members`]'s typed calls. The 3D root lives in
//! a `NiPointer` in the exe's frame, and every local the exe hands a callee is at its frame offset,
//! so the callees see the same stack slots as in the exe.

use super::{
    base_form, is_actor, refr_members, slot_3d, FAMILY, FORM_TYPE_23, GAME_LOADER_POINTER,
    RT_DYNAMIC_CAST, TES_POINTER,
};
use crate::forms;
use crate::{
    ai_queries, animation, dispatch, extra_data, game_update, magic, multibound, pathing, scene,
    scene_node,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_b2d0, load_3d(u32, u8) -> u32),
    ]
}

/// The exe's frame below `ebp` (`sub esp, 0x280` after three words pushed: its lowest local is
/// `ebp-0x28c`), and the locals it hands callees, as their `ebp` offsets.
const FRAME: u32 = 0x28c;
/// The `NiPointer` that holds the 3D root.
const ROOT: u32 = 0x14;
/// The primitive's colour (16 bytes, its alpha at +12).
const PRIMITIVE_COLOR: u32 = 0x38;
const PRIMITIVE_ALPHA: u32 = 12;
/// The two `NiUpdateData`s of the bound's update.
const UPDATE_DATA: [u32; 2] = [0x6c, 0x60];
/// The offset of the 3D's bound from the reference's position.
const BOUND_OFFSET: u32 = 0x78;
/// The rotation `0056fa00` builds.
const ORIENTATION: u32 = 0x240;
/// The knock-down's rotation about the heading, its direction and the rotated direction.
const KNOCK_ROTATION: u32 = 0xb0;
const KNOCK_DIRECTION: u32 = 0xbc;
const KNOCK_ROTATED: u32 = 0x24c;
/// The light's sound handle.
const SOUND: u32 = 0xd0;
/// The two keys each light loop hands the light set.
const LIT_KEYS: [u32; 2] = [0x250, 0x254];
const WATER_KEYS: [u32; 2] = [0x258, 0x25c];
/// The `NiPointer` that holds the multibound for the room's join.
const MULTIBOUND: u32 = 0x264;
/// The log line's buffer.
const TEXT: u32 = 0x21c;
const TEXT_SIZE: u32 = 0x100;

/// The reference's fields: its base form, its position and its ragdoll controller.
const BASE_FORM: u32 = 0x20;
const POSITION: u32 = 0x30;
const RAGDOLL: u32 = 0xac;

/// The base form types the function asks about.
const FORM_TYPE_LIGHT: u32 = 0x1e;
const FORM_TYPE_NPC: u32 = 0x2a;
const FORM_TYPE_CREATURE: u32 = 0x2b;
const FORM_TYPE_28: u32 = 0x28;

/// The globals: the base forms compared with the reference's, the primitive colour's setting, the
/// object health the destruction step leaves alone, the divisor of the random value.
const BASE_FORM_NOT_CULLED: u32 = 0x011c_a240;
const BASE_FORM_CULLED: [u32; 2] = [0x011c_a220, 0x011c_a250];
const PRIMITIVE_COLOR_SETTING: u32 = 0x011c_a2dc;
const HEALTH_LEFT_ALONE: u32 = 0x0101_2060;
const RANDOM_DIVISOR: u32 = 0x0101_7a40;
/// The random value's digits kept: `% 1000`.
const RANDOM_MODULUS: u32 = 1000;
/// The texture swap's cast, `TESModel` to `TESModelTextureSwap`.
const TYPE_TES_MODEL: u32 = 0x0118_31e8;
const TYPE_TES_MODEL_TEXTURE_SWAP: u32 = 0x0118_31c4;
/// "WATER: Trying to load water object '%s' (%08X) without multibound data..." and its log.
const WATER_WITHOUT_MULTIBOUND_FORMAT: u32 = 0x0103_00b0;
const WATER_LOG: u32 = 0x0101_9f08;

const LOADED_FLAG_PRIMITIVE: u32 = 4;
const LOADED_FLAG_ADDON: u32 = 2;
const CREATURE_NODE_FLAG: u32 = 0x008d_4ab0;
const ADDON_STEP_FALSE: u32 = 0x0057_7e20;
const ADDON_STEP_TRUE: u32 = 0x0057_8300;
const ORIENTATION_OF: u32 = 0x0056_fa00;
const CREATURE_STEP: u32 = 0x008d_4b60;
const ANIMATION_GROUP_TEST: u32 = 0x0049_4710;
const ROTATION_ABOUT_Z: u32 = 0x004a_0c90;
const AFTER_ANIMATION: u32 = 0x0056_a4a0;
const FORMAT: u32 = 0x0040_6d00;
/// Overridable: called by address.
const LOG: u32 = 0x005b_5e40;
const FACE_ID: u32 = 0x8f;

/// The virtual slots: the reference's, its base form's, the primitive's, a node's and the rest, named
/// for their place in the load.
const SLOT_BYTE_FOR_NODE: u32 = 0x150;
const SLOT_OBSTACLE: u32 = 0x15c;
const SLOT_SHADER_FLAG_32: u32 = 0xb8;
const SLOT_ADDON_VALUE_TEST: u32 = 0x1d4;
const SLOT_PACKAGE: u32 = 0x1b8;
const SLOT_TEST_22C: u32 = 0x22c;
const SLOT_ANIMATION: u32 = 0x1e4;
const SLOT_KNOCK_DOWN_TEST: u32 = 0x38c;
const SLOT_SET_CHANGED: u32 = 0x48;
const SLOT_NAME: u32 = 0x130;
const SLOT_CREATURE_FLAG: u32 = 0x388;
const SLOT_BASE_LOAD_3D: u32 = 0x178;
const SLOT_BASE_NODE_TEST: u32 = 0xac;
const SLOT_PRIMITIVE_PREPARE: u32 = 4;
const SLOT_PRIMITIVE_SET_COLOR: u32 = 8;
const SLOT_IS_NODE: u32 = 0xc;
const SLOT_IS_FADE_NODE: u32 = 0x10;
const SLOT_NODE_AFTER_TEST: u32 = 0xbc;
const SLOT_PACKAGE_STEP: u32 = 0xd8;
const SLOT_ACQUIRED_STEP: u32 = 0x58;

/// The animation group the load asks about and plays, and its play's words.
const ANIMATION_GROUP: u32 = 0xe0;
const ANIMATION_PLAY_KIND: u32 = 0x14;
/// The light record's owner kind whose lights leave the scene, its property kind, the set in the
/// property and the byte the add sets.
const LIGHT_OWNER_KIND: u32 = 0xd;
const LIGHT_PROPERTY_KIND: i32 = 3;
const PROPERTY_LIGHT_SET: u32 = 0x128;
const PROPERTY_LIGHT_ADDED: u32 = 0x83;
/// The heading among the reference's angles (`00430830`): z.
const ANGLE_Z: u32 = 8;
/// The shader flags set through the 3D.
const SHADER_FLAG_32: u32 = 0x32;
const SHADER_FLAG_37: u32 = 0x37;
const SHADER_FLAG_22: u32 = 0x22;

/// A local of the exe's frame by its `ebp` offset.
fn local(frame: Ptr, ebp_offset: u32) -> u32 {
    frame.addr() + FRAME - ebp_offset
}

/// What the `NiPointer` at `slot` holds (`00559450`).
pub(super) fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn form_type(e: &mut Engine, form: u32) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, Ptr::new(form))
    ))
}

/// Whether the reference has a base form of `kind` (the exe asks `007af430` twice).
fn base_form_is(e: &mut Engine, reference: u32, kind: u32) -> bool {
    if base_form(e, reference) == 0 {
        return false;
    }
    let base = base_form(e, reference);
    form_type(e, base) == kind
}

pub(super) fn extra_list(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
}

/// A node's `IsNode` (its slot 0xc).
fn as_node(e: &mut Engine, node: u32) -> u32 {
    e.vcall(node, SLOT_IS_NODE, &args![]).u32()
}

// Typed from 0056b2d0
/// `TESObjectREFR::Load3D` (Xbox PDB), `thiscall(this, flag)`, `ret 4`: the reference's 3D root, or
/// 0 for a reference with form flag `0x20` or `0x800`. `flag` chooses the queued load's set of the
/// 3D (`00441780` and `004417c0`) over `00570f70`. Reads the reference's base form (+0x20), its
/// position (+0x30), its ragdoll controller (+0xac) and the actor's word at +0x68.
pub fn load_3d(e: &mut Engine, this: u32, flag: u8) -> u32 {
    let disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this));
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    let loading = typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, loader)
    );
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) || disabled {
        return 0;
    }
    if base_form_is(e, this, u32::from(FORM_TYPE_23)) {
        touch_water(e, this);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c180,
        crate::cell_refs::scene_effects::tes_object_refr_create_loaded_data(
            e,
            crate::word_as(this)
        )
    );
    let model = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(this))
    );
    e.with_stack(FRAME, |e, frame| {
        let slot = local(frame, ROOT);
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(slot), model)
        );
        let multibound = typed_call!(
            scene::FAMILY,
            0x0082_2510,
            scene::frame::word_equals(e, Ptr::new(slot), 0)
        ) & 0xff
            != 0;
        let load = held(e, slot) == 0 || {
            let list = extra_list(e, this);
            typed_call!(
                extra_data::FAMILY,
                0x0041_fbe0,
                extra_data::rooms::primitive(e, list)
            ) != 0
        };
        // The base form as the load starts, which the exe keeps for the type 0x28 test.
        let entry_base = e.mem.u32(this + BASE_FORM);
        if load && entry_base != 0 {
            load_body(e, this, flag, loading, frame, entry_base);
        }
        set_shader_flags(e, this, slot);
        if base_form_is(e, this, FORM_TYPE_LIGHT) {
            light_off_lit_water(e, this, frame);
        }
        if base_form_is(e, this, u32::from(FORM_TYPE_23)) {
            water_lights_off(e, this, frame);
        }
        if multibound {
            join_room(e, this, frame);
        }
        if flag != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_17c0,
                crate::cell_refs::reference_updates::modelloader_clear_tls_clone_reference(e)
            );
        }
        if multibound
            && base_form_is(e, this, u32::from(FORM_TYPE_23))
            && !{
                let base = base_form(e, this);
                super::base_is_cell_water(e, base)
            }
        {
            check_water_multibound(e, this, frame);
        }
        let face = typed_call!(
            crate::dispatch::FAMILY,
            0x0052_7080,
            crate::dispatch::loaded_refs::extra_data_lookup(
                e,
                crate::word_as(this),
                crate::word_as(FACE_ID)
            )
        );
        if face != 0 {
            let node = held(e, slot);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7f90,
                crate::cell_refs::reference_updates::extra_securitron_face_apply_face(
                    e,
                    crate::word_as(face),
                    crate::word_as(node)
                )
            );
        }
        let node = held(e, slot);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d6d0,
            crate::cell_refs::methods::tesobjectrefr_invoke_slot(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        let root = held(e, slot);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(slot))
        );
        root
    })
}

/// A water reference's touch of `TES` (`0045ce40`) and, when its cell's Havok world has water,
/// that water's flag.
fn touch_water(e: &mut Engine, this: u32) {
    let tes = e.global::<u32>(TES_POINTER);
    typed_call!(
        game_update::FAMILY,
        0x0045_ce40,
        game_update::tes_settings::counter_up(e, Ptr::new(tes))
    );
    if parent_cell(e, this) == 0 {
        return;
    }
    let world = cell_havok_world(e, this);
    if crate::forms::unplaced_a_005::read_word_24(e, world) == 0 {
        return;
    }
    let world = cell_havok_world(e, this);
    let water = crate::forms::unplaced_a_005::read_word_24(e, world);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_7090,
        crate::ai::records::set_modifier_list_b_zero_values_allowed(e, crate::word_as(water), 1u8)
    );
}

fn parent_cell(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, this)
    )
}

/// The Havok world of the reference's cell (`004543c0`).
fn cell_havok_world(e: &mut Engine, this: u32) -> u32 {
    let cell = parent_cell(e, this);
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// The load proper: the 3D from the primitive or the base form, its set, and with a 3D its setup.
fn load_body(e: &mut Engine, this: u32, flag: u8, loading: bool, frame: Ptr, entry_base: u32) {
    let slot = local(frame, ROOT);
    let list = extra_list(e, this);
    let primitive = typed_call!(
        extra_data::FAMILY,
        0x0041_fbe0,
        extra_data::rooms::primitive(e, list)
    );
    if primitive != 0 {
        e.vcall(primitive, SLOT_PRIMITIVE_PREPARE, &args![]);
        let node = typed_call!(
            scene::FAMILY,
            0x0056_c7f0,
            scene::helpers::held_at_2c(e, Ptr::new(primitive))
        );
        assign(e, slot, node);
        if typed_call!(
            game_update::FAMILY,
            0x004b_9930,
            game_update::readers::setting_off(e, PRIMITIVE_COLOR_SETTING)
        ) {
            let color = local(frame, PRIMITIVE_COLOR);
            typed_call!(
                extra_data::FAMILY,
                0x0041_3f90,
                extra_data::records::primitive_color(e, primitive, color)
            );
            e.mem.set_u32(color + PRIMITIVE_ALPHA, 0.0f32.to_bits());
            e.vcall(primitive, SLOT_PRIMITIVE_SET_COLOR, &args![color]);
        }
        if base_form(e, this) != e.global::<u32>(BASE_FORM_NOT_CULLED) && held(e, slot) != 0 {
            let node = held(e, slot);
            set_app_culled(e, node);
        }
        typed_call!(
            FAMILY,
            0x0056_c880,
            refr_members::set_loaded_flags(e, this, LOADED_FLAG_PRIMITIVE, 1)
        );
    } else {
        let base = e.mem.u32(this + BASE_FORM);
        let node = e.vcall(base, SLOT_BASE_LOAD_3D, &args![this]).u32();
        assign(e, slot, node);
    }

    let node = held(e, slot);
    if flag == 0 {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_0f70,
            crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(this), crate::word_as(node))
        );
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1780,
            crate::cell_refs::reference_updates::modelloader_initialize_tls_clone_reference(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        if held(e, slot) != 0 {
            let node = held(e, slot);
            typed_call!(
                dispatch::FAMILY,
                0x0040_f6e0,
                dispatch::refs::add_reference(e, Ptr::new(node))
            );
        }
    }

    let mut addon = 0u8;
    if held(e, slot) != 0 {
        let node = held(e, slot);
        let node = as_node(e, node);
        addon = typed_call!(crate::cell_refs::FAMILY, 0x0057_84b0, crate::cell_refs::methods::tes_object_refr_has_addon_flags(e, crate::word_as(node)); registers node).u8();
        typed_call!(
            FAMILY,
            0x0056_c880,
            refr_members::set_loaded_flags(e, this, LOADED_FLAG_ADDON, addon)
        );
    }
    if typed_call!(
        FAMILY,
        0x0056_c760,
        refr_members::form_flag_8000000(e, this)
    ) {
        let node = held(e, slot);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_6ab0,
            crate::forms::operations::bgsdestructibleobjectform_update_offset(
                e,
                crate::word_as(node)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_c780,
            refr_members::set_form_flag_8000000(e, this, 0)
        );
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(this))
    ) && held(e, slot) != 0
    {
        set_up_destruction(e, this, slot);
    }

    let model = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_1630,
        crate::refr_3d::set_3d::tes_object_refr_get_tes_model(e, crate::word_as(this))
    );
    let swap = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                model,
                0u32,
                TYPE_TES_MODEL,
                TYPE_TES_MODEL_TEXTURE_SWAP,
                0u32
            ],
        )
        .u32();
    if swap != 0 && held(e, slot) != 0 {
        let node = held(e, slot);
        let node = as_node(e, node);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_afe0,
            crate::forms::texture_swaps::apply(e, crate::word_as(swap), crate::word_as(node))
        );
    }
    if base_form(e, this) != 0 {
        let base = base_form(e, this);
        if e.vcall(base, SLOT_BASE_NODE_TEST, &args![]).bool() {
            let node = held(e, slot);
            {
                let arg0 = node;
                engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7660, crate::forms::impact_records::swap_platform_language_textures(e, crate::word_as(arg0)); registers arg0)
            };
        }
    }
    if held(e, slot) != 0 {
        set_up_3d(e, this, addon, loading, frame, entry_base);
    }
}

/// `NiPointer::operator=` (`0066b0d0`) on the root's slot.
fn assign(e: &mut Engine, slot: u32, node: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(node))
    );
}

/// `NiAVObject::SetAppCulled(true)` (`00450f90`).
fn set_app_culled(e: &mut Engine, node: u32) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), 1)
    );
}

/// A destructible reference's model for its object health (unless it is the double at `01012060`),
/// its saved Havok data dropped when the 3D has Havok, and the stage's step.
fn set_up_destruction(e: &mut Engine, this: u32, slot: u32) {
    let list = extra_list(e, this);
    let health = typed_call!(
        extra_data::FAMILY,
        0x0041_b6b0,
        extra_data::setters::object_health(e, list)
    );
    if f64::from(health) != e.global::<f64>(HEALTH_LEFT_ALONE) {
        let form = base_form(e, this);
        let base = base_form(e, this);
        let destruction = { let arg0 = base; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_7780,
            crate::forms::record_streams::bgs_destructible_object_form_preload_replacement_models(
                e,
                crate::word_as(destruction),
                crate::word_as(form)
            )
        );
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0050_8d70,
        crate::forms::fields::test_bit_13_at_8(e, crate::word_as(this))
    ) {
        let node = held(e, slot);
        if { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7560, crate::forms::impact_records::bgs_destructible_object_form_hide_small_debris(e, crate::word_as(arg0)); registers arg0) }.bool() {
            let list = extra_list(e, this);
            typed_call!(
                extra_data::FAMILY,
                0x0042_2c20,
                extra_data::followers::remove_saved_havok_data(e, list)
            );
        }
    }
    let base = base_form(e, this);
    let destruction = { let arg0 = base; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6f50,
        crate::forms::inventory_updates::bgs_destructible_object_form_update_current_damage_stage(
            e,
            crate::word_as(destruction),
            crate::word_as(this),
            crate::word_as(0u32)
        )
    ) {
        typed_call!(crate::cell_refs::FAMILY, 0x0057_a3c0, crate::cell_refs::operations::tes_object_refr_update_addon_node_sounds(e, crate::word_as(this), 0u8); words this, 0u32);
    }
}

/// The loaded 3D's setup: creature and addon nodes, motion, position, rotation and bound, scale,
/// the actor's packages and animation, and the steps after.
fn set_up_3d(e: &mut Engine, this: u32, addon: u8, loading: bool, frame: Ptr, entry_base: u32) {
    let slot = local(frame, ROOT);
    let mut creature = 0u32;
    if is_actor(e, this) && {
        let base = e.mem.u32(this + BASE_FORM);
        form_type(e, base) == FORM_TYPE_CREATURE
    } {
        creature = this;
        let node = held(e, slot);
        let flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_4ab0,
            crate::ai::creature::fn_008d4ab0(e, crate::word_as(creature), crate::word_as(node))
        ))
        .u8();
        e.vcall(creature, SLOT_CREATURE_FLAG, &args![u32::from(flag)]);
    }
    if addon != 0 {
        let step = if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a20,
            crate::cell_refs::fields::modelloader_test_bit_7_at_8(e, crate::word_as(this))
        ) {
            ADDON_STEP_TRUE
        } else {
            ADDON_STEP_FALSE
        };
        let node = held(e, slot);
        e.call(step, &args![node]);
    }
    if e.vcall(this, SLOT_ADDON_VALUE_TEST, &args![]).bool() {
        let value = typed_call!(
            forms::FAMILY,
            0x0048_7f50,
            forms::leveled_list::random_number(e)
        );
        let time = x87_store32(x87_div(
            f64::from(value % RANDOM_MODULUS),
            e.global::<f64>(RANDOM_DIVISOR),
        ));
        let node = held(e, slot);
        let node = as_node(e, node);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_84f0,
            crate::cell_refs::scene_effects::randomize_addons(
                e,
                crate::word_as(node),
                crate::word_as(time)
            )
        );
    }
    if form_type(e, entry_base) == FORM_TYPE_28 {
        let node = held(e, slot);
        {
            let arg0 = node;
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5b20, crate::forms::impact_records::remove_scabard(e, crate::word_as(arg0)); registers arg0)
        };
    }
    let motion = e.vcall(this, SLOT_BYTE_FOR_NODE, &args![]).u8();
    let node = held(e, slot);
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_9120,
        crate::shader::base_property::set_motion(e, node, u32::from(motion))
    );
    let node = held(e, slot);
    set_translate(e, node, this + POSITION);
    let orientation = e
        .call(ORIENTATION_OF, &args![this, local(frame, ORIENTATION)])
        .u32();
    let node = held(e, slot);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(orientation)
        )
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4cd0,
        crate::cell_refs::refr_lifecycle::form_flag_100000(e, this)
    ) {
        move_to_bound(e, this, frame);
    }
    let node = held(e, slot);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_bd00,
        crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, Ptr::new(node), 1)
    );
    let node = held(e, slot);
    let fade = as_node(e, node);
    if fade != 0 && e.vcall(fade, SLOT_IS_FADE_NODE, &args![]).u32() != 0 {
        let node = held(e, slot);
        typed_call!(
            FAMILY,
            0x0056_c7d0,
            refr_members::set_fade_node_reference(e, node, this)
        );
    }
    let node = held(e, slot);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5b80,
        crate::shader::manager::set_object_type(e, crate::word_as(node))
    );
    if e.mem.u32(this + BASE_FORM) == e.global::<u32>(BASE_FORM_CULLED[0])
        || e.mem.u32(this + BASE_FORM) == e.global::<u32>(BASE_FORM_CULLED[1])
    {
        let node = held(e, slot);
        set_app_culled(e, node);
    }
    // The exe keeps an NPC's base form in a local it never reads.
    if base_form_is(e, this, FORM_TYPE_NPC) {
        base_form(e, this);
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    ) != 0
    {
        let door = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(this)
            )
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a2b0,
            crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                e,
                crate::word_as(door)
            )
        ) != 0
        {
            let door = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(this)
                )
            );
            let cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a2b0,
                crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                    e,
                    crate::word_as(door)
                )
            );
            typed_call!(
                FAMILY,
                0x0055_1480,
                super::cell_members::set_lowest_process_to_middle_low(e, cell, 1)
            );
        }
    }
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, this)
    );
    let node = held(e, slot);
    typed_call!(
        animation::FAMILY,
        0x0044_0490,
        animation::bone::set_scale(e, Ptr::new(node), scale)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_59f0,
        crate::cell_refs::refr_animation::init_animation(e, this)
    );
    if is_actor(e, this) && {
        let base = e.mem.u32(this + BASE_FORM);
        form_type(e, base) == FORM_TYPE_NPC
    } {
        let package = e.vcall(this, SLOT_PACKAGE, &args![0u32]).u32();
        if package != 0 {
            let test = e.vcall(this, SLOT_TEST_22C, &args![0u32]).u8();
            e.vcall(package, SLOT_PACKAGE_STEP, &args![u32::from(test), 1u32]);
        }
        let base = e.mem.u32(this + BASE_FORM);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_56f0, crate::forms::actor_inventory::rebuild_head(e, crate::word_as(base), crate::word_as(this)); registers base, this);
    }
    let node = held(e, slot);
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(node))
    );
    if is_actor(e, this) {
        set_up_actor(e, this, creature, loading, frame);
    }
    let node = held(e, slot);
    if engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_c3c0,
        crate::env::cast::should_ragdoll(e, crate::word_as(this), crate::word_as(node))
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7330,
            crate::cell_refs::reference_lifecycle::tes_object_refr_restore_rag_doll_data(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0042_2a40,
        extra_data::followers::restore_saved_animation(e, list, this)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a4a0,
        crate::cell_refs::object_refr_p2::fn_0056a4a0(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let node = held(e, slot);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6d50,
        crate::cell_refs::scene_effects::set_node_direction(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
}

/// `NiAVObject::SetLocalTranslate` (`00440460`).
fn set_translate(e: &mut Engine, node: u32, point: u32) {
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, Ptr::new(node), Ptr::new(point))
    );
}

/// The 3D updated in place, then the reference's position moved by its bound's centre and given to
/// the 3D again.
fn move_to_bound(e: &mut Engine, this: u32, frame: Ptr) {
    let slot = local(frame, ROOT);
    let node = held(e, slot);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a040,
        crate::havok::display_streams::set_request_byte(
            e,
            crate::word_as(node),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    for at in UPDATE_DATA {
        let data = local(frame, at);
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data, 0.0, 0, 0)
        );
        let node = held(e, slot);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(node), data)
        );
    }
    let node = held(e, slot);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a040,
        crate::havok::display_streams::set_request_byte(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    let node = held(e, slot);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let offset = local(frame, BOUND_OFFSET);
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(
            e,
            Ptr::new(this + POSITION),
            Ptr::new(offset),
            Ptr::new(center)
        )
    );
    typed_call!(
        pathing::FAMILY,
        0x0063_c8a0,
        pathing::point::add_to(e, Ptr::new(this + POSITION), Ptr::new(offset))
    );
    let node = held(e, slot);
    set_translate(e, node, this + POSITION);
}

/// An actor's 3D handed to it, its acquired object's step, a creature's step, and, outside the cell
/// tests and a game load, the animation group `0xe0` played and set to its section's time (or, for
/// an actor with a ragdoll that is not dead, knocked down).
fn set_up_actor(e: &mut Engine, actor: u32, creature: u32, loading: bool, frame: Ptr) {
    let slot = local(frame, ROOT);
    let node = held(e, slot);
    typed_call!(
        crate::ai::FAMILY,
        0x008b_0bd0,
        crate::ai::actor_reactions::init_lighting_property(
            e,
            crate::word_as(actor),
            crate::word_as(node)
        )
    );
    let mut acquired = 0u32;
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, object)) == 0 {
            acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        }
    }
    if acquired != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_a1a0,
            crate::ai::process_tasks::highprocess_clear(
                e,
                crate::word_as(acquired),
                crate::word_as(actor)
            )
        );
        e.vcall(acquired, SLOT_ACQUIRED_STEP, &args![]);
    }
    if creature != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_4b60,
            crate::ai::creature::creature_check_missing_limbs(e, crate::word_as(creature))
        );
    }
    let tes = e.global::<u32>(TES_POINTER);
    if typed_call!(
        game_update::FAMILY,
        0x0045_1530,
        game_update::frame::tes_running_cell_tests(e, tes)
    ) || !e.vcall(actor, SLOT_TEST_22C, &args![1u32]).bool()
        || e.vcall(actor, SLOT_ANIMATION, &args![]).u32() == 0
    {
        return;
    }
    let animation = e.vcall(actor, SLOT_ANIMATION, &args![]).u32();
    if !e
        .call(ANIMATION_GROUP_TEST, &args![animation, ANIMATION_GROUP])
        .bool()
        || loading
    {
        return;
    }
    let animation = e.vcall(actor, SLOT_ANIMATION, &args![]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0049_55c0,
        crate::animation::anim_object::force_section(
            e,
            crate::word_as(animation),
            crate::word_as(ANIMATION_PLAY_KIND),
            crate::word_as(ANIMATION_GROUP),
            crate::word_as(u32::MAX),
            0.0f32,
            crate::word_as(u32::MAX)
        ); words animation, ANIMATION_PLAY_KIND, ANIMATION_GROUP, u32::MAX, 0.0f32, u32::MAX
    );
    let section = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            1u32
        )
    )
    .addr();
    if section == 0 {
        return;
    }
    if !e.vcall(actor, SLOT_KNOCK_DOWN_TEST, &args![]).bool() {
        let time = typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(section))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_adb0,
            crate::ai::fields::combatgroup_write_f32_at_48(
                e,
                crate::word_as(section),
                crate::word_as(time)
            )
        );
        let time = typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(section))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_1180,
            crate::animation::anim_object::update(
                e,
                crate::word_as(animation),
                crate::word_as(actor),
                0.0f32,
                crate::word_as(time)
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_3900,
            crate::animation::anim_object::update_movement(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        );
    } else if !typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_22c0,
        crate::refr_3d::queries::tes_object_refr_is_dead(e, crate::word_as(actor), 0u32)
    ) {
        let group = typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(section))
        )
        .addr();
        let time = typed_call!(
            animation::FAMILY,
            0x005f_3780,
            animation::anim_group::time_at(e, Ptr::new(group), 1)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_1180,
            crate::animation::anim_object::update(
                e,
                crate::word_as(animation),
                crate::word_as(actor),
                0.0f32,
                crate::word_as(time)
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_3900,
            crate::animation::anim_object::update_movement(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        );
        knock_down(e, actor, frame);
    }
}

/// (0, 1, 0) turned by the actor's heading, the ragdoll told, and the 3D knocked down along it.
fn knock_down(e: &mut Engine, actor: u32, frame: Ptr) {
    let rotation = local(frame, KNOCK_ROTATION);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    let angles = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, actor)
    );
    let heading = x87_quiet_bits(e.mem.u32(angles + ANGLE_Z));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(rotation),
            crate::word_as(heading)
        )
    );
    let direction = local(frame, KNOCK_DIRECTION);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, direction, 0.0f32, 1.0f32, 0.0f32)
    );
    let rotated = typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(
            e,
            Ptr::new(rotation),
            Ptr::new(local(frame, KNOCK_ROTATED)),
            Ptr::new(direction)
        )
    )
    .addr();
    for word in 0..3 {
        let value = e.mem.u32(rotated + 4 * word);
        e.mem.set_u32(direction + 4 * word, value);
    }
    if e.mem.u32(actor + RAGDOLL) != 0 {
        let ragdoll = e.mem.u32(actor + RAGDOLL);
        typed_call!(crate::havok::FAMILY, 0x00c7_c150, crate::havok::ragdoll_motion::disable_ragdoll_anim(e, Ptr::new(ragdoll), 1u8); words ragdoll, 1u32);
    }
    let node = held(e, local(frame, ROOT));
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_b670,
        crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
            e,
            crate::word_as(node),
            crate::word_as(direction),
            1u32,
            0.0f32,
            1u32
        )
    );
    e.vcall(actor, SLOT_SET_CHANGED, &args![4u32]);
}

/// The nav mesh obstacle and the shader flags the reference asks for, on every load.
fn set_shader_flags(e: &mut Engine, this: u32, slot: u32) {
    if e.vcall(this, SLOT_OBSTACLE, &args![]).bool() {
        let manager = typed_call!(
            pathing::FAMILY,
            0x006c_0720,
            pathing::obstacle_manager::instance(e)
        );
        typed_call!(
            pathing::FAMILY,
            0x006c_0c30,
            pathing::obstacle_ops::add_obstacle_for_reference(e, manager, this)
        );
    }
    if e.vcall(this, SLOT_SHADER_FLAG_32, &args![]).bool() {
        let node = held(e, slot);
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_91a0,
            crate::shader::base_property::set_tree_flag(e, node, SHADER_FLAG_32, 1u32)
        );
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_5050,
        crate::cell_refs::refr_lifecycle::extra_92_flag_4(e, this)
    ) {
        let node = held(e, slot);
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_91a0,
            crate::shader::base_property::set_tree_flag(e, node, SHADER_FLAG_37, 1u32)
        );
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0056_4f00,
        crate::forms::fallout_shared::extra_flag_2(e, crate::word_as(this))
    ) {
        let node = held(e, slot);
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_91a0,
            crate::shader::base_property::set_tree_flag(e, node, SHADER_FLAG_22, 1u32)
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x004f_2640,
            crate::forms::region::player_has_imposter(e, this)
        ) {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_24e0,
                crate::forms::region::set_imposter_visible(e, Ptr::new(this), 1, 0)
            );
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_24e0,
                crate::forms::region::set_imposter_visible(e, Ptr::new(this), 0, 1)
            );
        }
    }
}

/// The light reference's sound given the 3D, and the lights of the lit-water references with a 3D
/// taken off the shadow scene, unless the light is temporary or has no node.
fn light_off_lit_water(e: &mut Engine, this: u32, frame: Ptr) {
    let sound = local(frame, SOUND);
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, sound)
    );
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8890,
        extra_data::access::sound(e, list, sound)
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
    ))
    .bool()
    {
        let node = held(e, local(frame, ROOT));
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(sound),
                crate::word_as(node)
            )
        );
    }
    let list = extra_list(e, this);
    let mut lit = typed_call!(
        extra_data::FAMILY,
        0x0041_f810,
        extra_data::rooms::lit_water_refs(e, list)
    );
    let light = reference_light(e, this);
    if light != 0 && held(e, light) != 0 && !form_temporary(e, this) {
        while lit != 0 {
            let Some(water) = list_item(e, lit) else {
                break;
            };
            if slot_3d(e, water) != 0 {
                // A second fetch into a local the exe never reads.
                slot_3d(e, water);
                light_off(e, light, water, LIT_KEYS.map(|at| local(frame, at)));
            }
            lit = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, lit));
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, sound)
    );
}

/// The water's light references' lights taken off the shadow scene, while the water has a 3D and
/// is not temporary.
fn water_lights_off(e: &mut Engine, this: u32, frame: Ptr) {
    let list = extra_list(e, this);
    let mut node = typed_call!(
        extra_data::FAMILY,
        0x0041_f7e0,
        extra_data::rooms::water_light_refs(e, list)
    );
    while node != 0 {
        let Some(light_reference) = list_item(e, node) else {
            break;
        };
        let light = reference_light(e, light_reference);
        if light != 0 && held(e, light) != 0 && !form_temporary(e, this) && slot_3d(e, this) != 0 {
            light_off(e, light, this, WATER_KEYS.map(|at| local(frame, at)));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// The item of a list node, `None` for none (the exe asks `006815c0` twice).
fn list_item(e: &mut Engine, node: u32) -> Option<u32> {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    if e.mem.u32(at) == 0 {
        return None;
    }
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    Some(e.mem.u32(at))
}

/// The `NiPointer` of the reference's light (`005725f0`).
fn reference_light(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0057_25f0,
        game_update::cell_frame::reference_light(e, reference)
    )
}

fn form_temporary(e: &mut Engine, form: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0040_77c0,
        game_update::changes::form_temporary(e, form)
    )
}

/// The light held at `light` taken off the shadow scene for `reference`: when the reference's light
/// record (`004e8030` on `TES`'s word at +0x64) has an owner of kind `0xd`, the light goes into the
/// record's light property's set (unless it is there) and the property is marked.
fn light_off(e: &mut Engine, light: u32, reference: u32, keys: [u32; 2]) {
    let tes = e.global::<u32>(TES_POINTER);
    let finder = typed_call!(
        multibound::FAMILY,
        0x0070_ec90,
        multibound::getters::word_at_64(e, Ptr::new(tes))
    );
    let record = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(finder),
            crate::word_as(reference)
        )
    );
    let owner = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, Ptr::new(record))
    );
    if owner == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) != LIGHT_OWNER_KIND
    {
        return;
    }
    let property = typed_call!(
        super::FAMILY,
        0x00a5_9d30,
        super::scenegraph::get_property(e, record, LIGHT_PROPERTY_KIND)
    );
    let set = property + PROPERTY_LIGHT_SET;
    let node = held(e, light);
    e.mem.set_u32(keys[0], node);
    if typed_call!(
        dispatch::FAMILY,
        0x0049_c680,
        dispatch::refs::list_find(e, Ptr::new(set), Ptr::new(keys[0]), 0)
    ) == 0
    {
        let node = held(e, light);
        e.mem.set_u32(keys[1], node);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(set),
                crate::word_as(keys[1])
            )
        );
        e.mem.set_u8(property + PROPERTY_LIGHT_ADDED, 1);
    }
    let node = held(e, light);
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 0)
    );
    typed_call!(
        scene_node::FAMILY,
        0x00b5_eed0,
        scene_node::lists::remove_light(e, Ptr::new(scene), node)
    );
}

/// A reference that is not its room's master joins its master's room with its multibound, unless
/// the room has it already.
fn join_room(e: &mut Engine, this: u32, frame: Ptr) {
    let list = extra_list(e, this);
    if typed_call!(
        extra_data::FAMILY,
        0x0042_0810,
        extra_data::rooms::room_is_master(e, list)
    ) {
        return;
    }
    let list = extra_list(e, this);
    let master = typed_call!(
        extra_data::FAMILY,
        0x0042_08b0,
        extra_data::rooms::master_room(e, list)
    );
    if master == 0 {
        return;
    }
    let bound = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9920,
        crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound(
            e,
            crate::word_as(this)
        )
    );
    let pointer = local(frame, MULTIBOUND);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(pointer), Ptr::new(bound))
    );
    let room = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_99b0,
        crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
            e,
            crate::word_as(master)
        )
    );
    let room = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c650,
        crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(room))
    )
    .addr();
    let missing = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c6a0,
        crate::cell_refs::scene_effects::next_matching_word(
            e,
            crate::word_as(room),
            crate::word_as(pointer),
            crate::word_as(0u32)
        )
    ))
    .u32()
        == 0;
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(pointer))
    );
    if missing {
        let bound = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9920,
            crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound(
                e,
                crate::word_as(this)
            )
        );
        let room = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_99b0,
            crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                e,
                crate::word_as(master)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_c810,
            refr_members::add_joined_multi_bound(e, room, bound)
        );
    }
}

/// A water reference's 3D asked for its multibound data (its slot 0xbc called after), and the log
/// line for water without it.
fn check_water_multibound(e: &mut Engine, this: u32, frame: Ptr) {
    let slot = local(frame, ROOT);
    let node = held(e, slot);
    let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd80,
        crate::cell_refs::scene_effects::transformed_node_position(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    ))
    .u8();
    let node = held(e, slot);
    e.vcall(node, SLOT_NODE_AFTER_TEST, &args![]);
    if found != 0 {
        return;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.vcall(this, SLOT_NAME, &args![]).u32();
    let text = local(frame, TEXT);
    e.call(
        FORMAT,
        &args![text, TEXT_SIZE, WATER_WITHOUT_MULTIBOUND_FORMAT, name, id],
    );
    e.call(LOG, &args![WATER_LOG, text]);
}
