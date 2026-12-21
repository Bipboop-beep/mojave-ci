use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `SlotMachineMenu` (Xbox PDB); the offsets below are the PC code's (`pTiles` at +0xa0,
    /// ten of them; three reels from +0xdc, +0xe8, +0x108 and +0x148).
    pub struct SlotMachineMenu: 0x158 {
        /// `eSlotState` (Xbox PDB).
        0x28 eSlotState: i32,
        /// `eSpinResult` (Xbox PDB).
        0x9c eSpinResult: i32,
        /// `iLuckSkill` (Xbox PDB).
        0xc8 iLuckSkill: i32,
        /// `iCurrentBet` (Xbox PDB).
        0xcc iCurrentBet: i32,
        /// `iNumActiveSymbols` (Xbox PDB).
        0xd0 iNumActiveSymbols: i32,
        /// `iChipCount` (Xbox PDB).
        0xd4 iChipCount: i32,
        /// `bLucky` (Xbox PDB).
        0xd8 bLucky: bool,
        /// `uiPrevIdleTick` (Xbox PDB).
        0xf4 uiPrevIdleTick: u32,
        /// `bSwapTextures` (Xbox PDB).
        0xf8 bSwapTextures: bool,
        /// `iNextSoundIndex` (Xbox PDB).
        0xfc iNextSoundIndex: i32,
        /// `bRunScriptOnExit` (Xbox PDB).
        0x100 bRunScriptOnExit: bool,
        /// `pSlotMachineGeometry` (Xbox PDB).
        0x104 pSlotMachineGeometry: u32,
        /// `pSlotAnimManager` (Xbox PDB).
        0x134 pSlotAnimManager: u32,
        /// `pSlotLeverAnim` (Xbox PDB).
        0x138 pSlotLeverAnim: u32,
        /// `pSlotCoinAnim` (Xbox PDB).
        0x13c pSlotCoinAnim: u32,
    }
}

const REEL_GEOMETRY: u32 = 0x108;
const REEL_TEXTURES: u32 = 0x114;
const REEL_ANIMATIONS: u32 = 0x148;

/// `SlotMachineMenu::pMe`, `casinoData`, `pCasino`, `iMaxBet` and `iMinBet` (Xbox PDB
/// statics; `011da9a4`, `011da9a8`, `011da9ac`, `011a0828`, `011a082c`), the model node and
/// camera (`NiPointer`s at `011da9fc` and `011da9d0`), the two trait ids (`011da998`,
/// `011da99c`), the idle's elapsed time and last state (`011daa30`, a `float`, and
/// `011daa2c`) and the object the reel textures are made through (`011dea10`).
const SLOT_MENU_011DA9A4: u32 = 0x011d_a9a4;
const CASINO_011DA9AC: u32 = 0x011d_a9ac;
const MODEL_011DA9FC: u32 = 0x011d_a9fc;
const CAMERA_011DA9D0: u32 = 0x011d_a9d0;
const PLAYER_011DEA3C: u32 = 0x011d_ea3c;
const MODEL_LOADER_011C3B3C: u32 = 0x011c_3b3c;
/// The menu's vtable (`010764dc`).
const SLOT_MENU_VTABLE: u32 = 0x0107_64dc;
/// The helpers the roulette menu uses too (see `roulettemenu.rs`): the player's
/// `00969b20`, the casino's models (`00504e00`, `RET 4`) and textures (`00504e20`, `RET 4`),
/// `ModelLoader::LoadFile` (`00447080`), the loader's `0045a5e0`, the scene node
/// (`00450b80`), `00b5d180`, `00572160`, `NiPointer` assignment (`0066b0d0`), `00559450`
/// (the word at +0), the `NiPointer` destructor (`0045cec0`), the vector destructor
/// (`00ec5fce`), the menu base destructor (`00a1c520`).
const PLAYER_00969B20: u32 = 0x0096_9b20;
const CASINO_MODEL_00504E00: u32 = 0x0050_4e00;
const MODEL_LOADER_0045A5E0: u32 = 0x0045_a5e0;
const SCENE_00450B80: u32 = 0x0045_0b80;
const SCENE_00B5D180: u32 = 0x00b5_d180;
const NODE_00572160: u32 = 0x0057_2160;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTROY: u32 = 0x0045_cec0;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const MENU_DESTRUCT: u32 = 0x00a1_c520;

/// Paths, names, formats and texts (`.rdata`).
const REEL_MODEL_PATH_0107659C: u32 = 0x0107_659c;
const REEL_MODEL_PATH_01076560: u32 = 0x0107_6560;
const REEL_MODEL_PATH_01076524: u32 = 0x0107_6524;

/// The model node (`spSlotModel`).
fn model(e: &mut Engine) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, MODEL_011DA9FC)
    )
}

/// A path from one of the casino's models (`00504e00(index)`, its vtable +0x14).
fn casino_model_path(e: &mut Engine, index: u32) -> u32 {
    let casino = e.global::<u32>(CASINO_011DA9AC);
    let model = typed_call!(
        crate::forms::FAMILY,
        0x0050_4e00,
        crate::forms::methods::get_shift(e, crate::word_as(casino), crate::word_as(index))
    )
    .into_ret()
    .u32();
    e.vcall(model, 0x14, &args![]).u32()
}

/// `0045a5e0(path)` on the loader at `011c3b3c`.
fn release_model(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER_011C3B3C);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(path))
    );
}

// Typed from 007c0870
/// The `SlotMachineMenu` destructor (`thiscall`): the vtable `010764dc`; `00969b20` on the
/// player; the casino's machine model (7) and the three reel models released; the model
/// node detached from the scene (vtable +0xe8 of `00450b80(1)`), `00b5d180`, `00572160`; the
/// geometry, camera, model and animation manager cleared, the reels and reel animations
/// cleared, the eight reel textures dropped; `pCasino` and `pMe` cleared; the reel textures
/// destroyed (`00ec5fce` with `0045cec0`) and the menu base destroyed.
pub fn fn_007c0870(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    e.mem.set_u32(base, SLOT_MENU_VTABLE);
    let player = e.global::<u32>(PLAYER_011DEA3C);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_9b20,
        crate::ai::playercharacter_p4::fn_00969b20(e, crate::word_as(player))
    );
    let path = casino_model_path(e, 7);
    release_model(e, path);
    for path in [
        REEL_MODEL_PATH_0107659C,
        REEL_MODEL_PATH_01076560,
        REEL_MODEL_PATH_01076524,
    ] {
        release_model(e, path);
    }
    let scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let node = model(e);
    e.vcall(scene, 0xe8, &args![node]);
    let scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_d180,
        crate::scene_node::lists::queue_all_removals(e, crate::word_as(scene))
    );
    let node = model(e);
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2160,
        crate::refr_3d::queries::fn_00572160(e, crate::word_as(node))
    );
    e.set(this, SlotMachineMenu::pSlotMachineGeometry, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(CAMERA_011DA9D0),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(MODEL_011DA9FC),
            crate::word_as(0u32)
        )
    );
    e.set(this, SlotMachineMenu::pSlotAnimManager, 0);
    for reel in 0..3u32 {
        e.mem.set_u32(base + REEL_GEOMETRY + 4 * reel, 0);
        e.mem.set_u32(base + REEL_ANIMATIONS + 4 * reel, 0);
    }
    for index in 0..8u32 {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + REEL_TEXTURES + 4 * index),
                crate::word_as(0u32)
            )
        );
    }
    e.set_global(CASINO_011DA9AC, 0u32);
    e.set_global(SLOT_MENU_011DA9A4, 0u32);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + REEL_TEXTURES),
            crate::word_as(4u32),
            crate::word_as(8u32),
            crate::word_as(NI_POINTER_DESTROY)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007c_0870, fn_007c0870(Ptr<SlotMachineMenu>))]
}
