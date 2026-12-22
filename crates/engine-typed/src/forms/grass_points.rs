use crate::crt::low_word;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `TES` pointer.
const TES_POINTER: u32 = 0x011d_ea10;
/// The path of the game's `TESTerrainLODManager` source file.
const SOURCE_FILE: u32 = 0x0103_10d8;
/// The settings `0057d0a0` reads (static objects; their names are set by
/// the static initializers).
const SETTING_ENABLED: u32 = 0x011c_a4f0;
const SETTING_FLAG_COPY: u32 = 0x011c_a480;
const SETTING_NEAR: u32 = 0x011c_a450;
const SETTING_EXTRA_RANGE: u32 = 0x011c_a498;
const SETTING_THRESHOLD: u32 = 0x011c_a4ac;
/// Byte flags `0057d0a0` tests (`0x0118_c000` must be set; `0x011c_a430`
/// clear runs `TESTerrainLODManager::InitGrass`, `0057cf00`).
const ENABLED_FLAG: u32 = 0x0118_c000;
const INITIALIZED_FLAG: u32 = 0x011c_a430;
/// Where `0057d0a0` copies the byte of [`SETTING_FLAG_COPY`].
const FLAG_COPY: u32 = 0x011f_9ef0;
/// The scene node `0057d0a0` finds or makes and `0057d4f0` passes on.
const ROOT_NODE: u32 = 0x011c_a438;

/// `double` constants.
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;

/// A float copied through the x87 stack (`FLD`/`FSTP`): a signalling NaN
/// comes out quiet.
fn quiet(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

/// `_ftol2` on a value in ST0.
fn float_to_int(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

/// `EBP + offset` of a frame.
fn at(ebp: u32, offset: i32) -> u32 {
    ebp.wrapping_add(offset as u32)
}

// Translated from 0057d0a0 (decompiled, FalloutNV.exe 1.4.0.525)
/// The edge-cell tests at `0x57D3B9` in [`fn_0057d0a0`] (a cell in the first or last row or
/// column of the 5x5 grid never gets grass). JIP LN NVSE's G07 (a fix, the row
/// `NV_JIP_GAME_PATCHES`) writes `jmp 0x57D3D5` over them, so the outer cells get grass too when
/// closer than the range: the seam at `0x57D3B9` answers whether to jump (any answer). With the
/// word's `FIXES` bit clear: one load, then no.
#[inline]
fn grass_edge_tests_skipped(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0057_d3b9, &[]).is_some()
}

// Typed from 0057d0a0
/// Updates the points around the position (`x`, `y`, `z`) (the guard names
/// `TESTerrainLODManager`). Without an interior cell (`005f36f0` on
/// `TES`), with the setting `0x011c_a4f0` and the byte `0x0118_c000` set:
/// runs `0057cf00` once, copies a setting byte to `0x011f_9ef0`, reads the
/// range (sum of two float settings) and the near value, and stops unless
/// the near value is at least the third setting plus 0.5. It finds the
/// root node (slot `0x9c` of `00450b80(0)` with `0057d090`) or makes one
/// (`00aa13e0(0xac)`, `00a5ecb0`, `00a5b950`, slot `0xdc`), calls
/// `00b60120(0, 0, near, range)`, takes the cell of the position (`/4096`
/// toward zero, one less for a negative coordinate) and, for the 5x5 cells
/// around it (`00451900` on `TES`), hands the inner 3x3 ones closer than
/// the range (`0054fb70`) to `0057d4f0` and the others to `00b61570` with
/// their grid coordinates. Then it updates the lighting
/// (`00b5d9f0`) when `00454af0` answers true and the root's properties
/// (`0043d410`, `00a59c60`, `00a5a040`). Otherwise it calls `00b62970`.
#[allow(clippy::too_many_arguments)]
pub fn fn_0057d0a0(
    e: &mut Engine,
    x: f32,
    y: f32,
    z: f32,
    dir_x: u32,
    dir_y: u32,
    dir_z: u32,
    angle_bias: f32,
) {
    // The argument words (EBP + 8 ..) and the guard (EBP - 0x10), the
    // offset vector (EBP - 0x28) and the update data (EBP - 0x4c).
    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x58;
        let words = [
            x.to_bits(),
            y.to_bits(),
            z.to_bits(),
            dir_x,
            dir_y,
            dir_z,
            angle_bias.to_bits(),
        ];
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(ebp + 8 + 4 * low_word(i as u64), *w);
        }
        let guard = at(ebp, -0x10);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x1cu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0xb1u32)
            )
        );
        terrain_update(e, ebp);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// The body of `0057d0a0` between the guard's construction and destruction.
fn terrain_update(e: &mut Engine, ebp: u32) {
    let tes = e.global::<u32>(TES_POINTER);
    let interior = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    let enabled = interior == 0
        && {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_ENABLED))
            )
            .into_ret()
            .u32();
            e.mem.u8(value) != 0
        }
        && e.global::<u8>(ENABLED_FLAG) != 0;
    if !enabled {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_2970,
            crate::shader::grass::clear_records(e)
        );
        return;
    }
    if e.global::<u8>(INITIALIZED_FLAG) == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_cf00,
            crate::cell_refs::reference_queries::tes_terrain_lod_manager_init_grass(e)
        );
    }
    let flag = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_FLAG_COPY))
    )
    .into_ret()
    .u32();
    let flag = e.mem.u8(flag);
    e.set_global(FLAG_COPY, flag);

    let near_value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_NEAR))
    )
    .into_ret()
    .u32();
    let extra = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_EXTRA_RANGE))
    )
    .into_ret()
    .u32();
    let range = to_float(e.mem.f32(near_value) as f64 + e.mem.f32(extra) as f64);
    let near_value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_NEAR))
    )
    .into_ret()
    .u32();
    let near = quiet(e.mem.f32(near_value));
    let near_value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_NEAR))
    )
    .into_ret()
    .u32();
    let threshold = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_THRESHOLD))
    )
    .into_ret()
    .u32();
    let limit = (x87_step(e.mem.f32(threshold) as f64) + e.global::<f64>(HALF)).value();
    if (e.mem.f32(near_value) as f64) < limit {
        return;
    }

    if e.global::<u32>(ROOT_NODE) == 0 {
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        let key = typed_call!(
            crate::forms::FAMILY,
            0x0057_d090,
            crate::forms::fallout_shared::word_source(e)
        )
        .into_ret()
        .u32();
        let found = e.vcall(scene, 0x9c, &args![key]).u32();
        e.set_global(ROOT_NODE, found);
        if e.global::<u32>(ROOT_NODE) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
            )
            .into_ret()
            .u32();
            let node = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
                )
                .addr()
            };
            e.set_global(ROOT_NODE, node);
            let key = typed_call!(
                crate::forms::FAMILY,
                0x0057_d090,
                crate::forms::fallout_shared::word_source(e)
            )
            .into_ret()
            .u32();
            let root = e.global::<u32>(ROOT_NODE);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b950,
                crate::nimain::object_net::set_name(e, crate::word_as(root), crate::word_as(key))
            );
            let root = e.global::<u32>(ROOT_NODE);
            e.vcall(scene, 0xdc, &args![root, 1u32]);
        }
    }
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_0120,
        crate::shader::grass::set_ranges(
            e,
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(near),
            crate::word_as(quiet(range))
        )
    );

    let x = e.mem.f32(ebp + 8);
    let y = e.mem.f32(ebp + 0xc);
    let raw = float_to_int(e, quiet(x) as f64);
    let mut cell_x = raw.wrapping_add((raw >> 31) & 0xfff) >> 12;
    let raw = float_to_int(e, quiet(y) as f64);
    let mut cell_y = raw.wrapping_add((raw >> 31) & 0xfff) >> 12;
    let zero = e.global::<f64>(ZERO);
    if (x as f64) < zero {
        cell_x = cell_x.wrapping_sub(1);
    }
    if (y as f64) < zero {
        cell_y = cell_y.wrapping_sub(1);
    }
    let tes = e.global::<u32>(TES_POINTER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(tes),
            crate::word_as(cell_x),
            crate::word_as(cell_y)
        )
    );
    let offset = at(ebp, -0x28);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_2dc0,
        crate::dispatch::math::point2_new(
            e,
            crate::word_as(offset),
            crate::word_as(quiet(x)),
            crate::word_as(quiet(y))
        )
    );
    let value = to_float(e.mem.f32(offset) as f64 - (cell_x << 12) as f64);
    e.mem.set_f32(offset, value);
    let value = to_float(e.mem.f32(offset + 4) as f64 - (cell_y << 12) as f64);
    e.mem.set_f32(offset + 4, value);

    for i in 0..5i32 {
        for j in 0..5i32 {
            let tes = e.global::<u32>(TES_POINTER);
            let cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1900,
                crate::cell_refs::components::tes_query_grid_cell_array_get(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell_x.wrapping_add(i).wrapping_sub(2)),
                    crate::word_as(cell_y.wrapping_add(j).wrapping_sub(2))
                )
            )
            .into_ret()
            .u32();
            if cell == 0 {
                continue;
            }
            let mut far = true;
            if grass_edge_tests_skipped(e) || (i != 0 && i != 4 && j != 0 && j != 4) {
                let distance = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_fb70,
                    crate::cell_refs::cell_members::distance_to_square(
                        e,
                        crate::word_as(cell),
                        crate::word_as(ebp + 8)
                    )
                )
                .into_ret()
                .f64();
                if range as f64 > distance {
                    let root = e.global::<u32>(ROOT_NODE);
                    let [px, py, pz, dx, dy, dz] =
                        [0x8, 0xc, 0x10, 0x14, 0x18, 0x1c].map(|off| e.mem.u32(ebp + off));
                    let bias = quiet(e.mem.f32(ebp + 0x20));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0057_d4f0,
                        crate::forms::fallout_shared::place_cell(
                            e,
                            crate::word_as(cell),
                            crate::word_as(root),
                            crate::word_as(px),
                            crate::word_as(py),
                            crate::word_as(pz),
                            crate::word_as(dx),
                            crate::word_as(dy),
                            crate::word_as(dz),
                            crate::word_as(near),
                            crate::word_as(quiet(range)),
                            crate::word_as(bias)
                        )
                    );
                    far = false;
                }
            }
            if far {
                let grid_y = typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_4c60,
                    crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                )
                .into_ret()
                .u32();
                let grid_x = typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_4c30,
                    crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_1570,
                    crate::shader::grass::remove_cell(
                        e,
                        crate::word_as(grid_x),
                        crate::word_as(grid_y)
                    )
                );
            }
        }
    }

    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(SETTING_FLAG_COPY))
    )
    .into_ret()
    .bool()
    {
        let root = e.global::<u32>(ROOT_NODE);
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00b5_d9f0,
            crate::cell_refs::lighting::update_object_lighting(
                e,
                crate::word_as(scene),
                crate::word_as(root),
                crate::word_as(0u32)
            )
        );
    }
    if e.global::<u32>(ROOT_NODE) != 0 {
        let update = at(ebp, -0x4c);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let root = e.global::<u32>(ROOT_NODE);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(root), crate::word_as(update))
        );
        let root = e.global::<u32>(ROOT_NODE);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(root))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0057_d0a0,
        fn_0057d0a0(f32, f32, f32, u32, u32, u32, f32)
    )]
}
