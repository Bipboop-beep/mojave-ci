//! `fallout/ai/run_009ab9c0`: a beam projectile's impact and the geometry scaling and fitting of
//! a node tree: the impact (`009ab9c0`), the two forwarders (`009abef0`, `009abf10`), the
//! geometry scale (`009aba90`), the fit over a length (`009abd00`) and the changed mark
//! (`009abe40`).
//!
//! **Native.** The recursive calls and the scale the fit asks are this family's typed calls;
//! the engine's node, geometry, particle and matrix helpers are other addresses' calls, and the
//! nodes' slots are called through the slot, as the exe calls them. The leaf getters are the
//! leaf family's typed calls.
//!
//! **Threads and floats.** The scales and ratios are the exe's x87 steps at the running
//! thread's precision (a product, a quotient and a compare), done with `engine_core::x87`.
//! Main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The `NiRTTI` objects of `NiPSysData` (`0x01202558`), `NiParticleSystem`
/// (`0x012024e0`), `NiPSysCylinderEmitter` (`0x01202508`) and `NiGeometry` (`0x011f4acc`),
/// by the names their static initializers give them.
const RTTI_NI_PSYS_DATA: u32 = 0x0120_2558;
const RTTI_NI_PARTICLE_SYSTEM: u32 = 0x0120_24e0;
const RTTI_NI_PSYS_CYLINDER_EMITTER: u32 = 0x0120_2508;
const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
/// `00a67360` / `00a67410` / `00a673d0` (unnamed, `nigeometrydata`): `thiscall`; a
/// lock test (one word, `RET 4`), fills the local (one word, `RET 4`), and unlocks.
/// The three words copied into the point before each vertex is read (`0x011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;

/// `0.0` (`double`, `0x01012060`).
const ZERO: u32 = 0x0101_2060;
/// `00979840` (unnamed): `thiscall`, one word (`RET 4`); a float in `ST0`.
const GEOMETRY_SIZE: u32 = 0x0097_9840;

/// `*address *= factor` as `FLD dword; FMUL dword; FSTP dword`.
fn scale_float(e: &mut Engine, address: u32, factor: f32) {
    let value = x87_load32(e.mem.u32(address));
    let scaled = x87_mul(value, x87_m32(factor.to_bits()));
    e.mem.set_u32(address, x87_store32(scaled));
}

// Typed from 009ab9c0
#[allow(clippy::too_many_arguments)]
pub fn beam_impact(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    let word = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if u8::from(typed_call!(
        super::FAMILY,
        0x009c_2c80,
        super::projectile::fn_009c2c80(
            e,
            crate::word_as(first),
            crate::word_as(fourth),
            crate::word_as(this),
            crate::word_as(word)
        )
    )) == 0
    {
        return false;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x20u32); registers this, 0x20u32).u8() != 0 {
        return false;
    }
    if u8::from(typed_call!(
        super::FAMILY,
        0x009b_f5a0,
        super::projectile::projectile_add_impact(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(fourth),
            crate::word_as(fifth),
            crate::word_as(sixth)
        )
    )) == 0
    {
        return false;
    }
    if e.mem.u8(p.wrapping_add(0x90)) != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p.wrapping_add(0x88)))
        );
    }
    e.mem.set_u8(p.wrapping_add(0x90), 0);
    let target = e.vcall(p, 0x1f4, &[]).u32();
    e.with_stack(0xc, |e, point| {
        let made = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(second),
                crate::word_as(point),
                crate::word_as(target)
            )
        )
        .addr();
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(made))
        ));
        typed_call!(
            super::FAMILY,
            0x0097_95c0,
            super::methods::set_offset(
                e,
                crate::word_as(this),
                crate::word_as(x87_store32(length))
            )
        );
    });
    true
}

// Typed from 009abef0
/// Unnamed in the engine map (vtable words 0108c448, 0108eae8, 0108f378 and 0108f6f8):
/// forwards `this` and one pointer to `009c5870` (`projectile` per the engine map), which
/// calls `00932d60` and a virtual call on the word, then walks the list at `this+0x88`.
pub fn forward_projectile_first(e: &mut Engine, this: Ptr, argument: Ptr) {
    typed_call!(
        super::FAMILY,
        0x009c_5870,
        super::projectile::fn_009c5870(e, crate::word_as(this), crate::word_as(argument))
    );
}

// Typed from 009abf10
/// Unnamed in the engine map (vtable words 0108c434 and 0108ead4): forwards `this` and one
/// pointer to `009c58e0` (`projectile` per the engine map), which calls `00932f60` and
/// fills fields from the list at `this+0x88`.
pub fn forward_projectile_second(e: &mut Engine, this: Ptr, argument: Ptr) {
    typed_call!(
        super::FAMILY,
        0x009c_58e0,
        super::projectile::fn_009c58e0(e, crate::word_as(this), crate::word_as(argument))
    );
}

// Typed from 009aba90
pub fn scale_geometry(e: &mut Engine, _this: Ptr, node: u32, factor: f32) {
    if node == 0 {
        return;
    }
    let transform = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b10,
        crate::cell_refs::tesland::fn_00537b10(e, crate::word_as(node))
    );
    scale_float(e, transform.wrapping_add(0xc), factor);
    let transform = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b10,
        crate::cell_refs::tesland::fn_00537b10(e, crate::word_as(node))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(
            e,
            crate::word_as(transform),
            crate::word_as(x87_quiet_bits(factor.to_bits()))
        )
    );
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(node))
    )
    .addr();
    if data == 0 {
        return;
    }
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(RTTI_NI_PSYS_DATA),
            crate::word_as(data)
        )
    )) != 0
    {
        if u8::from(typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(RTTI_NI_PARTICLE_SYSTEM),
                crate::word_as(node)
            )
        )) != 0
        {
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d50,
                    crate::forms::methods::get_offset_3(e, crate::word_as(node))
                )
            {
                let modifier = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d70,
                    crate::forms::inventory_updates::update_list_next(
                        e,
                        crate::word_as(node),
                        crate::word_as(index)
                    )
                );
                if u8::from(typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(
                        e,
                        crate::word_as(RTTI_NI_PSYS_CYLINDER_EMITTER),
                        crate::word_as(modifier)
                    )
                )) != 0
                {
                    let radius = f64::from(typed_call!(
                        crate::sky::FAMILY,
                        0x0063_9b20,
                        crate::sky::precipitation::float_at_5c(e, crate::word_as(modifier))
                    ));
                    let scaled = x87_store32(x87_mul(radius, x87_m32(factor.to_bits())));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004e_e4b0,
                        crate::dispatch::decal_node::set_property_float(
                            e,
                            crate::word_as(modifier),
                            crate::word_as(x87_quiet_bits(scaled))
                        )
                    );
                }
                index = index.wrapping_add(1);
            }
        }
        return;
    }
    let owner_passes = if typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, crate::word_as(data))
    ) != 0
    {
        let owner = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(data))
        );
        e.vcall(owner, 0x8c, &[]).u8() != 0
    } else {
        false
    };
    if owner_passes {
        e.with_stack(0x20, |e, frame| {
            let lock = frame.addr();
            let point = frame.addr().wrapping_add(0x14);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4550,
                crate::cell_refs::tesland::fn_00534550(e, crate::word_as(lock))
            );
            let owner = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_8a90,
                crate::dispatch::scene::next_controller(e, crate::word_as(data))
            );
            if typed_call!(
                crate::nimain::FAMILY,
                0x00a6_7360,
                crate::nimain::geometry_data::lock_vertex_buffers(e, crate::word_as(data), 1)
            ) {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_7410,
                    crate::nimain::geometry_data::get_locked_vertices(
                        e,
                        crate::word_as(data),
                        crate::word_as(lock)
                    )
                );
                let mut index = 0i32;
                while index
                    < i32::from(typed_call!(
                        crate::forms::FAMILY,
                        0x0047_d370,
                        crate::forms::actor_base_data::level(e, crate::word_as(owner))
                    ))
                {
                    for word in 0..3 {
                        let value = e.mem.u32(ZERO_POINT.wrapping_add(4 * word));
                        e.mem.set_u32(point.wrapping_add(4 * word), value);
                    }
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_4570,
                        crate::cell_refs::tesland::fn_00534570(
                            e,
                            crate::word_as(lock),
                            crate::word_as(index as u32),
                            crate::word_as(point)
                        )
                    );
                    scale_float(e, point.wrapping_add(4), factor);
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0065_b390,
                        crate::facegen::model::strided_set(
                            e,
                            crate::word_as(lock),
                            index as u32,
                            crate::word_as(point)
                        )
                    );
                    index = index.wrapping_add(1);
                }
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_73d0,
                    crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(data))
                );
            }
        });
        return;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data)) == 0 {
        return;
    }
    let mut index = 0i32;
    while index
        < i32::from(typed_call!(
            crate::forms::FAMILY,
            0x004a_8ae0,
            crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
        ))
    {
        let first = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        let element = first
            .wrapping_add((index as u32).wrapping_mul(0xc))
            .wrapping_add(0x4);
        scale_float(e, element, factor);
        let second = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(data))
        );
        let element = second
            .wrapping_add((index as u32).wrapping_mul(8))
            .wrapping_add(0x4);
        scale_float(e, element, factor);
        index = index.wrapping_add(1);
    }
    let argument = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.vcall(node, 0xd8, &args![argument]);
}

// Typed from 009abd00
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): fits `node` and its children to
/// `length` over `size`. With a `size` above 0.0 the node's local translation
/// (`0043c490`) is scaled (`00439180`) by `length / size` and stored back (`00440460`).
/// An `NiGeometry` (`0043b300`) is then scaled ([`scale_geometry`]) by `length` over `size`
/// (or, when `size` is not above 0.0, over `00979840`'s size of it) unless that is 0.0;
/// any other node passes `length` and `size` on to each child of its slot `+0xc` node
/// (`0043b480`, `0043b4a0`).
pub fn fit_tree(e: &mut Engine, this: Ptr, node: u32, length: f32, size: f32) {
    if node == 0 {
        return;
    }
    let zero = f64::from_bits(e.mem.u64(ZERO));
    let size_value = x87_load32(size.to_bits());
    if size_value > zero {
        let ratio = x87_store32(x87_div(
            x87_load32(length.to_bits()),
            x87_m32(size.to_bits()),
        ));
        let translate = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        let words = e.mem.bytes(translate, 0xc);
        e.with_stack(0xc, |e, point| {
            e.mem.write(point.addr(), &words);
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(point),
                    crate::word_as(x87_quiet_bits(ratio))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(point)
                )
            );
        });
    }
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(RTTI_NI_GEOMETRY),
            crate::word_as(node)
        )
    )) != 0
    {
        let divisor = if x87_load32(size.to_bits()) > zero {
            x87_quiet_bits(size.to_bits())
        } else {
            let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_9840,
                crate::ai::run_00979510::fn_00979840(e, crate::word_as(this), crate::word_as(node))
            ))
            .f64();
            x87_store32(value)
        };
        let divisor = x87_quiet_bits(divisor);
        // `TEST AH,0x44; JNP`: skipped only when C3 alone is set (equal to 0.0); an
        // unordered compare sets C2 and C3 and goes on.
        if x87_load32(divisor) != zero {
            let factor = x87_store32(x87_div(x87_load32(length.to_bits()), x87_m32(divisor)));
            typed_call!(
                FAMILY,
                0x009a_ba90,
                scale_geometry(e, this, node, f32::from_bits(x87_quiet_bits(factor)))
            );
        }
        return;
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(children))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
        )
        .addr();
        typed_call!(
            FAMILY,
            0x009a_bd00,
            fit_tree(
                e,
                this,
                child,
                f32::from_bits(x87_quiet_bits(length.to_bits())),
                f32::from_bits(x87_quiet_bits(size.to_bits())),
            )
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 009abe40
pub fn mark_changed(e: &mut Engine, this: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(RTTI_NI_GEOMETRY),
            crate::word_as(node)
        )
    )) != 0
    {
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(node))
        )
        .addr();
        if data != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_7050,
                crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0)
            );
        }
        return;
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(children))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
        )
        .addr();
        typed_call!(FAMILY, 0x009a_be40, mark_changed(e, this, child));
        index = index.wrapping_add(1);
    }
}
