//! Back-up package destinations and the two variants of the move-away query.
use engine_core::extend::jip_patches;
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;

const ORIGIN: u32 = 0x011f_426c;

fn copy_xyz(e: &mut Engine, src: u32, dst: u32) {
    for off in [0, 4, 8] {
        e.mem.set_u32(dst + off, e.mem.u32(src + off));
    }
}

// JIP patches the distance at separate call sites in the two searches.
// Typed from 009ed380
/// Keep the position returned by the navmesh search.
pub fn interior_point(e: &mut Engine, out: u32, actor: u32, reference: u32) -> u32 {
    destination(e, out, actor, reference, false, |e| {
        e.site(0x009e_d3f8, &[])
    })
}

// Typed from 009ed4b0
/// Copy the moved point over the search result after querying the navmesh.
pub fn exterior_point(e: &mut Engine, out: u32, actor: u32, reference: u32) -> u32 {
    destination(e, out, actor, reference, true, |e| e.site(0x009e_d528, &[]))
}

fn destination(
    e: &mut Engine,
    out: u32,
    actor: u32,
    reference: u32,
    assign: bool,
    distance_hook: impl FnOnce(&mut Engine) -> Option<u32>,
) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let sum = frame.addr();
        let scaled = sum + 12;
        let other = sum + 24;
        let origin = sum + 36;
        let distance = sum + 48;
        let moved = sum + 52;
        let result = sum + 68;
        copy_xyz(e, ORIGIN, result);
        if actor != 0 && reference != 0 {
            let p = e.vcall(reference, 0x1f4, &[]).u32();
            copy_xyz(e, p, other);
            let p = e.vcall(actor, 0x1f4, &[]).u32();
            copy_xyz(e, p, origin);
            let change = if e.jip_patches() & jip_patches::INSTALLED != 0 {
                distance_hook(e)
            } else {
                None
            };
            let bits = change.unwrap_or_else(|| e.global::<u32>(0x0101_3dc0));
            e.mem.set_u32(distance, x87_quiet_bits(bits));
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(origin),
                    crate::word_as(moved),
                    crate::word_as(other)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(moved))
            );
            let bits = x87_quiet_bits(e.mem.u32(distance));
            let offset = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(moved),
                    crate::word_as(scaled),
                    crate::word_as(bits)
                )
            )
            .addr();
            let point = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(origin),
                    crate::word_as(sum),
                    crate::word_as(offset)
                )
            )
            .addr();
            copy_xyz(e, point, moved);
            copy_xyz(e, moved, result);
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            );
            e.mem.set_u32(sum + 64, cell);
            let radius = x87_quiet_bits(e.global::<u32>(0x0102_226c));
            let world = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(actor)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_7110,
                crate::pathing::pathfind_query::pathing_find_point_on_nav_mesh(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell),
                    crate::word_as(moved),
                    crate::word_as(radius),
                    crate::word_as(result)
                )
            );
            if assign {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_90c0,
                    crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                        e,
                        crate::word_as(result),
                        crate::word_as(moved)
                    )
                );
            }
        }
        copy_xyz(e, result, out);
        out
    })
}

// Typed from 009ed0d0
/// Location and target setters take copies. Release the two temporary objects after each setter.
pub fn initialize(e: &mut Engine, package: Ptr, actor: u32, cell: u32, reference: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(package), crate::word_as(0x27u32))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_6b40,
        crate::magic::components::reanimateeffect_set(
            e,
            crate::word_as(package),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_6b90,
        crate::magic::components::reanimateeffect_set_2(
            e,
            crate::word_as(package),
            crate::word_as(1u32)
        )
    );
    if actor != 0 {
        let storage = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(12u32))
        );
        let location = if storage.is_null() {
            Ptr::NULL
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f030,
                crate::forms::lifecycle::package_location_package_location(
                    e,
                    crate::word_as(storage)
                )
            )
        };
        if reference != 0 || cell == 0 {
            let who = if reference == 0 { actor } else { reference };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f3c0,
                crate::forms::lifecycle::package_location_set_loc_reference(
                    e,
                    crate::word_as(location),
                    crate::word_as(who)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f410,
                crate::forms::lifecycle::package_location_set_loc_cell(
                    e,
                    crate::word_as(location),
                    crate::word_as(cell)
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f1f0,
            crate::forms::methods::packagelocation_clear_i_rad_2(
                e,
                crate::word_as(location),
                crate::word_as(50u32)
            )
        );
        let point = package.addr() + 0x80;
        copy_xyz(e, ORIGIN, point);
        if cell != 0 {
            let xyz = e.with_stack(12, |e, tmp| {
                let interior = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                );
                let p = if interior {
                    engine_core::typed_call!(
                        super::FAMILY, 0x009e_d380,
                        interior_point(e, tmp.addr(), actor, reference); inline
                    )
                } else {
                    engine_core::typed_call!(
                        super::FAMILY, 0x009e_d4b0,
                        exterior_point(e, tmp.addr(), actor, reference); inline
                    )
                };
                [e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8)]
            });
            for (offset, word) in [0, 4, 8].into_iter().zip(xyz) {
                e.mem.set_u32(point + offset, word);
            }
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_1d30,
            crate::forms::package::set_location(
                e,
                crate::word_as(package),
                crate::word_as(location)
            )
        );
        if !location.is_null() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_0b30,
                crate::forms::destroy::package_location_destructor(
                    e,
                    crate::word_as(location),
                    crate::word_as(1u32)
                )
            );
        }
        let storage = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(16u32))
        );
        let target = if storage.is_null() {
            0
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_ff70,
                crate::forms::package_target::construct(e, crate::word_as(storage))
            )
        };
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_2fc0,
            crate::forms::package::set_target(e, crate::word_as(package), crate::word_as(target))
        );
        if target != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::trivial_deleting_destructor(
                    e,
                    crate::word_as(target),
                    crate::word_as(1u32)
                )
            );
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_4f60,
            crate::ai::fields::write_u32_at_18(e, crate::word_as(package), crate::word_as(0x30u32))
        );
        let dest =
            engine_core::typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_00b0,
            crate::forms::package_target::set_targ_type(
                e,
                crate::word_as(dest),
                crate::word_as(0u32)
            )
        );
        let dest =
            engine_core::typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_0110,
            crate::forms::package_target::set_targ_reference(
                e,
                crate::word_as(dest),
                crate::word_as(actor)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_4d70,
        crate::forms::package::set_is_created(e, crate::word_as(package), crate::word_as(1u32))
    );
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009e_d0d0, initialize(Ptr, u32, u32, u32)),
        entry!(0x009e_d380, interior_point(u32, u32, u32) -> u32),
        entry!(0x009e_d4b0, exterior_point(u32, u32, u32) -> u32),
    ]
}
