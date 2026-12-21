//! `fallout/ai/run_009c6490`: the projectile's contact listener and the object it reports to:
//! the contact listener (`009c6490`), the reference of a collidable (`009c69e0`), a thunk to a
//! deleting destructor (`009c6a20`), a VATS object's constructor (`009c6a30`) and destructor
//! (`009c6b30`).
//!
//! **Native.** The thunk moves `this` and forwards; the constructor and destructor run the
//! game's other constructors and destructors by address; the contact listener calls the ray
//! and collision helpers by address and the leaf getters as the leaf family's typed calls.
//! Virtual slots are called through the slot, as the exe calls them.
//!
//! **Threads and floats.** The contact's point and normal are copied; the ray's direction is
//! built from two x87 angle steps (a rotation matrix and its product), each stored as a float
//! at the running thread's precision. Main and the AI threads run it alike.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `009c6ba0` (`thiscall`, no stack word; engine map `VATS::ClearData`).
const CLEAR_DATA: u32 = 0x009c_6ba0;
/// A global word the constructor clears (`.data`).
const VATS_GLOBAL: u32 = 0x011f_21b8;

/// `Script::SetActionFlag` (`005ac750`, Xbox PDB): `cdecl`, three words.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `0043b300` (unnamed): `cdecl` (an `NiRTTI`, an object); whether the object is of that
/// class. The `NiRTTI` at `0x01268444` (`bhkCollisionBox` by its static initializer's name).
const IS_KIND_OF: u32 = 0x0043_b300;
const RTTI_BHK_COLLISION_BOX: u32 = 0x0126_8444;
/// The ray helpers (see `run_009b36f0`).
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
const MATRIX_ROTATION: u32 = 0x004a_0c90;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const RAY_SET_START: u32 = 0x004a_3da0;
/// `1000.0` (`float`, `0x01013974`): the ray's length.
const RAY_LENGTH: u32 = 0x0101_3974;

// Typed from 009c6a20
/// Thunk: moves `this` back by 0x3e0 (`SUB ECX,0x3e0`) and jumps to `008d1130`. `008d1130`
/// (`RET 4`) has the shape of a deleting destructor: it tests bit 0 of the flags word and
/// returns the object pointer in `EAX`. The stack word is passed on unchanged.
pub fn forward_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x008d_1130,
        super::run_008d10e0::delete_listener(
            e,
            crate::word_as(this.addr().wrapping_sub(0x3e0)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 009c6a30
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(0x34)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base.wrapping_add(0x8), 0);
    e.set_global(VATS_GLOBAL, 0u32);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    e.mem.set_f32(base.wrapping_add(0x14), 0.0);
    e.mem.set_f32(base.wrapping_add(0x18), 0.0);
    for offset in [0x1c, 0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0x34)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(base.wrapping_add(0x38), 1);
    e.mem.set_u32(base.wrapping_add(0x3c), 0);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
    e.mem.set_u32(base.wrapping_add(0x44), 0);
    this
}

// Typed from 009c6b30
/// Unnamed in the engine map (`thiscall`, no stack word): the destructor of the object
/// [`construct`] builds. Runs `009c6ba0` (engine map `VATS::ClearData`) on `this`, the
/// member destructor `0045cec0` on +0x34 and the base destructor `0046ffb0` on `this`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_6ba0,
        crate::ai::vats::vats_clear_data(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr().wrapping_add(0x34)))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 009c69e0
pub fn reference_of_collidable(e: &mut Engine, collidable: u32) -> u32 {
    let object = typed_call!(
        crate::havok::FAMILY,
        0x00c7_fa90,
        crate::havok::world::scene_object_of(e, crate::word_as(collidable))
    );
    if object != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
        )
    } else {
        0
    }
}

// Typed from 009c6490
/// Unnamed in the engine map (`thiscall`, `RET 8`; the first word is not read; a contact
/// listener of the projectile at `+0x240`): with a projectile, reports the contact `hit`
/// (its point `006815c0`, normal `00460140`, collidables `+0x48` and `+0x4c`) to the
/// projectile's slot `+0x32c` with the target reference ([`reference_of_collidable`]) and
/// 0x24. A target whose body has layer 0x17 or 0x18 only gets the script action flags 0x80
/// (and 0x100 for `00476c90`'s script). A `bhkCollisionBox` body or layer 0x1e reports
/// nothing unless the target's rigid body passes `009c19e0` or has no slot `+0x94` object
/// and a 1000-long ray along the projectile (`009c5ba0`) hits: then the hit's point (the
/// fraction at `+0x10` along the ray), normal and collidable (`+0x50`) are reported (the
/// last valid shape key of the hit's eight at `+0x20` is found and not used).
pub fn contact_listener(e: &mut Engine, this: Ptr, _unused_1: u32, hit: u32) {
    let projectile = e.mem.u32(this.addr().wrapping_add(0x240));
    if projectile == 0 {
        return;
    }
    let collidable_word = e.mem.u32(hit.wrapping_add(0x48));
    let target = typed_call!(
        FAMILY,
        0x009c_69e0,
        reference_of_collidable(e, collidable_word)
    );
    e.with_stack(0x580, |e, frame| {
        let base = frame.addr().wrapping_add(0x580);
        let at = |offset: u32| base.wrapping_sub(offset);
        let point = at(0x2c);
        let normal = at(0x38);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(source))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(hit))
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3970,
            crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
                e,
                crate::word_as(normal),
                crate::word_as(source)
            )
        );
        let mut first = e.mem.u32(hit.wrapping_add(0x48));
        let second = e.mem.u32(hit.wrapping_add(0x4c));
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004b_5950,
            crate::forms::operations::globalfunc_query_limit(e, crate::word_as(first))
        );
        let body = if object != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004b_5a80,
                crate::forms::operations::globalfunc_query_3(e, crate::word_as(object))
            )
        } else {
            0
        };
        if target != 0 && body != 0 {
            let source = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(
                    e,
                    crate::word_as(body),
                    crate::word_as(at(0x50))
                )
            )
            .addr();
            let mut flagged = typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(source))
            ) == 0x17;
            if !flagged {
                let source = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(body),
                        crate::word_as(at(0x54))
                    )
                )
                .addr();
                flagged = typed_call!(
                    crate::havok::FAMILY,
                    0x0043_b4d0,
                    crate::havok::filter::layer_of(e, crate::word_as(source))
                ) == 0x18;
            }
            if flagged {
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(target)
                    )
                );
                e.call(SET_ACTION_FLAG, &args![projectile, list, 0x80u32]);
                if typed_call!(
                    crate::scene::FAMILY,
                    0x0047_6c90,
                    crate::scene::frame::word_at_f8(e, crate::word_as(projectile))
                ) != 0
                {
                    let list = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(target)
                        )
                    );
                    let script = typed_call!(
                        crate::scene::FAMILY,
                        0x0047_6c90,
                        crate::scene::frame::word_at_f8(e, crate::word_as(projectile))
                    );
                    e.call(SET_ACTION_FLAG, &args![script, list, 0x100u32]);
                }
                return;
            }
        }
        let mut skip = false;
        if body != 0 {
            let mut special = e
                .call(IS_KIND_OF, &args![RTTI_BHK_COLLISION_BOX, body])
                .u8()
                != 0;
            if !special {
                let source = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(body),
                        crate::word_as(at(0x5c))
                    )
                )
                .addr();
                special = typed_call!(
                    crate::havok::FAMILY,
                    0x0043_b4d0,
                    crate::havok::filter::layer_of(e, crate::word_as(source))
                ) == 0x1e;
            }
            if special {
                skip = true;
                let target_node = if target != 0 {
                    e.vcall(target, 0x1d0, &[]).u32()
                } else {
                    0
                };
                let collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(target_node)))).u32();
                let rigid = if collision != 0 {
                    typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_a820,
                        crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
                    )
                } else {
                    0
                };
                let mut cast = false;
                if rigid != 0 {
                    let source = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4f0,
                        crate::dispatch::scene::loaded_3d(
                            e,
                            crate::word_as(rigid),
                            crate::word_as(at(0x74))
                        )
                    )
                    .addr();
                    cast = u8::from(typed_call!(
                        super::FAMILY,
                        0x009c_19e0,
                        super::projectile::fn_009c19e0(e, crate::word_as(source))
                    )) != 0
                        || e.vcall(rigid, 0x94, &[]).u32() == 0;
                }
                if cast {
                    let ray = at(0x130);
                    let start = at(0x13c);
                    let end = at(0x148);
                    let direction = at(0x154);
                    let matrix = at(0x178);
                    let looking = at(0x19c);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray)));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
                    let position = e.vcall(projectile, 0x1f4, &[]).u32();
                    let words = e.mem.bytes(position, 0xc);
                    e.mem.write(start, &words);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
                    let facing = e.vcall(projectile, 0x2bc, &args![0u32]).f64();
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(matrix), crate::word_as(x87_store32(facing))));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, looking));
                    let look = typed_call!(
                        super::FAMILY,
                        0x0093_1d70,
                        super::movement::looking(e, crate::word_as(projectile))
                    );
                    { let arg0 = looking; let arg1 = x87_store32(look); engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
                    let product = e
                        .call(MATRIX_MULTIPLY, &args![matrix, at(0x1c0), looking])
                        .u32();
                    let words = e.mem.bytes(product, 0x24);
                    e.mem.write(matrix, &words);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_9f50,
                        crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                            e,
                            crate::word_as(matrix),
                            1u32,
                            crate::word_as(direction)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_0c10,
                        crate::dispatch::math::normalize(e, crate::word_as(direction))
                    );
                    let length = x87_quiet_bits(e.mem.u32(RAY_LENGTH));
                    let scaled = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_bb20,
                        crate::dispatch::math::times(
                            e,
                            crate::word_as(direction),
                            crate::word_as(at(0x1cc)),
                            crate::word_as(length)
                        )
                    )
                    .addr();
                    let words = e.mem.bytes(scaled, 0xc);
                    e.mem.write(end, &words);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(ray), crate::word_as(start)));
                    typed_call!(
                        crate::interface::FAMILY,
                        0x007f_68a0,
                        crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
                            e,
                            crate::word_as(ray),
                            crate::word_as(end)
                        )
                    );
                    let collector = at(0x4f0);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a70,
                        crate::cell_refs::operations::bgsdecalmanager_construct(
                            e,
                            crate::word_as(collector)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3fb0,
                        crate::cell_refs::lifecycle::clear_p_all_collector(
                            e,
                            crate::word_as(ray),
                            crate::word_as(collector)
                        )
                    );
                    let hit_something = u8::from(typed_call!(
                        super::FAMILY,
                        0x009c_5ba0,
                        super::projectile::fn_009c5ba0(
                            e,
                            crate::word_as(ray),
                            crate::word_as(target_node),
                            0u32,
                            1u32
                        )
                    )) != 0;
                    if hit_something {
                        let holder = typed_call!(
                            super::FAMILY,
                            0x008c_dd90,
                            super::run_008caa70::word_at_a8(e, crate::word_as(ray))
                        );
                        let hits = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0046_0140,
                            crate::dispatch::refs::at_10(e, crate::word_as(holder))
                        )
                        .addr();
                        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32
                            > 0
                        {
                            skip = false;
                            let holder = typed_call!(
                                super::FAMILY,
                                0x008c_dd90,
                                super::run_008caa70::word_at_a8(e, crate::word_as(ray))
                            );
                            let hits = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0046_0140,
                                crate::dispatch::refs::at_10(e, crate::word_as(holder))
                            )
                            .addr();
                            let first_hit = typed_call!(
                                crate::forms::FAMILY,
                                0x004a_46b0,
                                crate::forms::methods::get_stride(
                                    e,
                                    crate::word_as(hits),
                                    crate::word_as(0u32)
                                )
                            );
                            let copy = at(0x560);
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x0069_6c30,
                                crate::pathing::navmesh_misc::copy_assign_54(
                                    e,
                                    crate::word_as(copy),
                                    crate::word_as(first_hit)
                                )
                            );
                            let fraction = x87_quiet_bits(e.mem.u32(copy + 0x10));
                            let along = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0045_bb20,
                                crate::dispatch::math::times(
                                    e,
                                    crate::word_as(end),
                                    crate::word_as(at(0x56c)),
                                    crate::word_as(fraction)
                                )
                            )
                            .addr();
                            let sum = typed_call!(
                                crate::pathing::FAMILY,
                                0x0043_9e90,
                                crate::pathing::point::add(
                                    e,
                                    crate::word_as(start),
                                    crate::word_as(at(0x578)),
                                    crate::word_as(along)
                                )
                            )
                            .addr();
                            let words = e.mem.bytes(sum, 0xc);
                            e.mem.write(point, &words);
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004a_3970,
                                crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
                                    e,
                                    crate::word_as(normal),
                                    crate::word_as(copy)
                                )
                            );
                            first = e.mem.u32(copy.wrapping_add(0x50));
                            let mut _shape_key = 0xffff_ffffu32;
                            let mut index = 0i32;
                            while index < 8 {
                                let key = e.mem.u32(copy.wrapping_add(0x20 + 4 * index as u32));
                                if key == 0xffff_ffff {
                                    break;
                                }
                                _shape_key = key;
                                index += 1;
                            }
                        }
                    }
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3bc0,
                        crate::cell_refs::operations::bgsdecalmanager_destruct_2(
                            e,
                            crate::word_as(collector)
                        )
                    );
                }
            }
        }
        if !skip {
            e.vcall(
                projectile,
                0x32c,
                &args![target, point, normal, first, second, 0x24u32],
            );
        }
    });
}
