//! `fallout/ai/run_008cfbc0` (the Xbox PDB's source unit): a base constructor, the object byte reader and its flag filler, the float speed getter, the arrow's ray against a node tree (recursive, with the transform it casts), the arrow's push with its scaled speed, the post-force byte's getter and setter, the collidee clear and the zero vector copy. Runs on main and on the AI threads like the rest of the family; the floats follow the x87 helpers the translation uses.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `bPostForce` of `ArrowProjectile` (Xbox PDB +0xD3, PC +0xC3).
const POST_FORCE: u32 = 0xc3;
/// `psCollisionData` (PC +0x88) and its record's `pCollidee` (+0x28).
const COLLISION: u32 = 0x88;
const COLLISION_COLLIDEE: u32 = 0x28;
/// The three-float vector at `011f426c` (zero in the file's data).
const ZERO_POINT: u32 = 0x011f_426c;

// Typed from 008d0270
/// Base constructor of the object `00906dc0` builds: stores the vtable `01085e2c`, runs
/// `008c5e20` on the member at +4, clears the word at +0x2c and returns `this`.
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0108_5e2c);
    typed_call!(
        super::FAMILY,
        0x008c_5e20,
        super::run_008c51f0::start_values(e, crate::word_as(base + 4))
    );
    e.mem.set_u32(base + 0x2c, 0);
    this
}

// Typed from 008cfff0
pub fn fill_flag(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let set = u32::from(e.mem.u32(this.addr() + 8) != 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(e, crate::word_as(result), crate::word_as(set))
    );
    result
}

// Typed from 008cffa0
/// False when `00620b80` answers no object; otherwise, between two calls of `00a29680` on
/// `this`, the byte `005609f0` answers for the local [`fill_flag`] fills from the object.
pub fn object_byte(e: &mut Engine, this: Ptr) -> u8 {
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(this))
    );
    if object == 0 {
        return 0;
    }
    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    let answer = e.with_stack(4, |e, local| {
        let filled = typed_call!(FAMILY, 0x008c_fff0, fill_flag(e, Ptr::new(object), local));
        u8::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(filled))
        ))
    });
    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    answer
}

// Typed from 008d01e0
/// A float getter: the float at `this + 0x98`, in ST0.
pub fn speed(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x98))))
}

// Typed from 008cfbc0
/// The arrow's ray (cdecl, nine words): from `origin` along `direction` for `*distance` against
/// `node` and its children (slot 0xC, `0043b480` count, `0043b4a0` child, depth first). A node
/// is tested when its collision object has a body (`006fa820`) with a shape (`004ae6a0`) whose
/// filter's low bits are 8 and whose `006240b0` part is neither 0x12 nor 0x13 (nor 1 when
/// `skip_1`): the ray's ends go into the body's space and are cast against the shape
/// (`00632c30`); a hit (`00632c60`, `005609f0`) scales `*distance` by its fraction and makes
/// this node the answer. Returns the first node that was hit (children first), or null.
#[allow(clippy::too_many_arguments)]
pub fn ray(
    e: &mut Engine,
    node: Ptr,
    origin_x: u32,
    origin_y: u32,
    origin_z: u32,
    direction_x: u32,
    direction_y: u32,
    direction_z: u32,
    distance: Ptr,
    skip_1: bool,
) -> Ptr {
    if node.is_null() {
        return Ptr::NULL;
    }
    // The frame (offsets are the exe's; the stack arguments are copied to `arguments` so their
    // addresses can be passed as the exe does).
    let hit = e.with_stack(0x1f8, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x1e0 - offset;
        let arguments = frame.addr() + 0x1e0;
        let origin = arguments;
        let direction = arguments + 0xc;
        for (word, i) in [
            origin_x,
            origin_y,
            origin_z,
            direction_x,
            direction_y,
            direction_z,
        ]
        .into_iter()
        .zip(0u32..)
        {
            e.mem.set_u32(arguments + 4 * i, word);
        }
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b610,
            crate::dispatch::scene::collision_object(e, crate::word_as(node))
        )
        .addr();
        if object == 0 {
            return false;
        }
        let body = typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
        );
        let shape = if body == 0 {
            0
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x004a_e6a0,
                crate::scene::containers::proxy_list_count(e, crate::word_as(body))
            )
        };
        if shape == 0 {
            return false;
        }
        let filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(local(0x1c)))
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, crate::word_as(filter))
        ) != 8
        {
            return false;
        }
        let filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(local(0x20)))
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_40b0,
            crate::havok::collision_listener::filter_kind(e, crate::word_as(filter))
        ) == 0x12
        {
            return false;
        }
        let filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(local(0x24)))
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_40b0,
            crate::havok::collision_listener::filter_kind(e, crate::word_as(filter))
        ) == 0x13
        {
            return false;
        }
        if skip_1 {
            let filter = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(
                    e,
                    crate::word_as(body),
                    crate::word_as(local(0x28))
                )
            )
            .addr();
            if typed_call!(
                crate::havok::FAMILY,
                0x0062_40b0,
                crate::havok::collision_listener::filter_kind(e, crate::word_as(filter))
            ) == 1
            {
                return false;
            }
        }
        let from = local(0x40);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, from));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(from), crate::word_as(origin))
        );
        let to = local(0x50);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, to));
        let reach = x87_quiet_bits(e.mem.u32(distance.addr()));
        let along = e
            .call(0x0045_bb20, &args![direction, local(0x5c), reach])
            .u32();
        let end = e
            .call(0x0043_9e90, &args![origin, local(0x68), along])
            .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(to), crate::word_as(end))
        );
        let input = local(0xa0);
        let output = local(0xf0);
        let transform = local(0x130);
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_2ca0,
            crate::env::cast::initialize_ray(e, crate::word_as(input))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3d20,
            crate::cell_refs::operations::hkp_shape_ray_cast_output_construct(
                e,
                crate::word_as(output)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_ded0,
            crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(transform))
        );
        let mut own_transform = true;
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x0126_7e64u32, crate::word_as(object))
        ) {
            own_transform = false;
            let distance_object = object;
            if typed_call!(FAMILY, 0x008c_ffa0, object_byte(e, Ptr::new(body))) != 0 {
                let traveled = f64::from(typed_call!(
                    super::FAMILY,
                    0x004a_7bd0,
                    super::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        crate::word_as(distance_object)
                    )
                ));
                // `FCOMP 1.0; TEST AH,0x44; JP`: anything but exactly 1.
                if traveled != 1.0 {
                    own_transform = true;
                }
            }
            if !own_transform {
                let rotation = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_df80,
                    crate::cell_refs::refr_updates::ni2hk(
                        e,
                        crate::word_as(transform),
                        crate::word_as(rotation)
                    )
                );
                if typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(e, 0x0126_83c8u32, crate::word_as(body))
                ) {
                    let local_transform = local(0x180);
                    let product = local(0x1c0);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_ded0,
                        crate::cell_refs::refr_updates::fn_0056ded0(
                            e,
                            crate::word_as(local_transform)
                        )
                    );
                    engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0063_2b40,
                        crate::env::view::copy_transform(
                            e,
                            crate::word_as(product),
                            crate::word_as(transform)
                        )
                    );
                    let position = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_6aa0,
                        crate::dispatch::refs::position(e, crate::word_as(body))
                    )
                    .addr();
                    let rotation = typed_call!(
                        crate::scene::FAMILY,
                        0x0089_1170,
                        crate::scene::frame::member_at_20(e, crate::word_as(body))
                    );
                    typed_call!(
                        super::FAMILY,
                        0x008c_d6a0,
                        super::run_008caa70::forward_two_words(
                            e,
                            crate::word_as(local_transform),
                            crate::word_as(rotation),
                            crate::word_as(position)
                        )
                    );
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_2240,
                        crate::havok::maths::set_mul(
                            e,
                            crate::word_as(transform),
                            crate::word_as(product),
                            crate::word_as(local_transform)
                        )
                    );
                }
            }
        }
        if own_transform {
            e.vcall(body, 0xf4, &args![transform]);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                crate::word_as(input),
                crate::word_as(transform),
                crate::word_as(from)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                crate::word_as(input + 0x10),
                crate::word_as(transform),
                crate::word_as(to)
            )
        );
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(shape))
        );
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_2c30,
            crate::env::cast::cast_ray(
                e,
                crate::word_as(cast),
                crate::word_as(local(0x1c1)),
                crate::word_as(input),
                crate::word_as(output)
            )
        );
        let result = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_2c60,
            crate::env::cast::ray_hit(e, crate::word_as(output), crate::word_as(local(0x1c2)))
        )
        .addr();
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
        ) {
            return false;
        }
        let scaled = x87_mul(
            x87_load32(e.mem.u32(distance.addr())),
            x87_m32(e.mem.u32(output + 0x10)),
        );
        e.mem.set_u32(distance.addr(), x87_store32(scaled));
        true
    });
    let children = e.vcall(node.addr(), 0xc, &[]).u32();
    if children != 0 {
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
            let found = typed_call!(
                FAMILY,
                0x008c_fbc0,
                ray(
                    e,
                    Ptr::new(child),
                    origin_x,
                    origin_y,
                    origin_z,
                    direction_x,
                    direction_y,
                    direction_z,
                    distance,
                    skip_1,
                )
            );
            if !found.is_null() {
                return found;
            }
            index += 1;
        }
    }
    if hit {
        node
    } else {
        Ptr::NULL
    }
}

// Typed from 008d0200
/// `bPostForce` (the byte at +0xC3).
pub fn post_force(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + POST_FORCE)
}

// Typed from 008d0220
/// Sets `bPostForce` (the byte at +0xC3) to the low byte of the argument.
pub fn set_post_force(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + POST_FORCE, value);
}

// Typed from 008d0020
/// The arrow pushes `body` at `point` along `direction`, once ([`set_post_force`] with 1): with
/// the object of slot 0x98, the speed ([`speed`]) times the setting for the body's filter bits
/// (8: `011cecac`, 10: `011cf9d4`, 14: `011ce3e4`, else `011ce798`), scaled by `mass / limit`
/// when the mass (`004b5400`) is below the `011cf114` setting, times the `011ce224` setting,
/// goes as an impulse (`0062aea0`, `005dbf20`, `00627920`) along the direction to `0081f1e0`
/// on the body's `004ae750` object at the point, between two `00483710` calls on the object.
/// Without a body, or already pushed, nothing happens; when slot 0x98 gives null only the mark is
/// set.
#[allow(clippy::too_many_arguments)]
pub fn push(
    e: &mut Engine,
    this: Ptr,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    direction_x: u32,
    direction_y: u32,
    direction_z: u32,
    body: Ptr,
) {
    if body.is_null() || typed_call!(FAMILY, 0x008d_0200, post_force(e, this)) != 0 {
        return;
    }
    let lock = e.vcall(body.addr(), 0x98, &[]).u32();
    if lock != 0 {
        e.with_stack(0x68, |e, frame| {
            // The frame (offsets are the exe's) and the stack arguments copied after it
            // (point, then direction), as the exe passes their addresses.
            let local = |offset: u32| frame.addr() + 0x50 - offset;
            let point = frame.addr() + 0x50;
            let direction = point + 0xc;
            for (word, i) in [
                point_x,
                point_y,
                point_z,
                direction_x,
                direction_y,
                direction_z,
            ]
            .into_iter()
            .zip(0u32..)
            {
                e.mem.set_u32(point + 4 * i, word);
            }
            let mut speed = typed_call!(FAMILY, 0x008d_01e0, speed(e, this)).to_bits();
            let filter = local(0x14);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(filter))
            );
            let setting = match typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(filter))
            ) {
                8 => 0x011c_ecac,
                10 => 0x011c_f9d4,
                14 => 0x011c_e3e4,
                _ => 0x011c_e798,
            };
            let factor = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(setting))
            );
            speed = x87_store32(x87_mul(x87_load32(speed), x87_m32(e.mem.u32(factor))));
            let mass = typed_call!(crate::forms::FAMILY, 0x004b_5400, crate::forms::methods::globalfunc_query_body_of_object(e, crate::word_as(body)); registers body).f64();
            let mass = x87_store32(mass);
            let limit = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_f114u32)
            );
            // `FCOMPP; TEST AH,0x41; JNZ`: only a mass below the limit.
            if x87_load32(e.mem.u32(limit)) > x87_load32(mass) {
                let limit = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_f114u32)
                );
                let ratio = engine_core::x87::x87_div(x87_load32(mass), x87_m32(e.mem.u32(limit)));
                speed = x87_store32(x87_mul(ratio, x87_m32(speed)));
            }
            let factor = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_e224u32)
            );
            speed = x87_store32(x87_mul(x87_load32(speed), x87_m32(e.mem.u32(factor))));
            let along = local(0x30);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, along));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(along),
                    crate::word_as(direction)
                )
            );
            let at = local(0x40);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(e, crate::word_as(at), crate::word_as(point))
            );
            engine_core::typed_call!(crate::env::FAMILY,0x0062_aea0,crate::env::vector::normalize(e,crate::word_as(along)));
            let impulse = local(0x50);
            typed_call!(crate::scripts::FAMILY, 0x005d_bf20, crate::scripts::command_queries::axis_vector(e, crate::word_as(impulse), crate::word_as(x87_quiet_bits(speed))));
            typed_call!(
                crate::havok::FAMILY,
                0x0062_7920,
                crate::havok::area_bound::scale_by(
                    e,
                    crate::word_as(along),
                    crate::word_as(impulse)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(lock))
            );
            let object = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_e750,
                crate::dispatch::scene::character_proxy(e, crate::word_as(body))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_f1e0,
                crate::magic::projectiles::activate_and_slot(
                    e,
                    crate::word_as(object),
                    crate::word_as(along),
                    crate::word_as(at)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(lock))
            );
        });
    }
    typed_call!(FAMILY, 0x008d_0220, set_post_force(e, this, 1));
}

// Typed from 008d0240
/// Clears the collision record's collidee (when there is a record).
pub fn clear_collidee(e: &mut Engine, this: Ptr) {
    let record = e.mem.u32(this.addr() + COLLISION);
    if record != 0 {
        e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
    }
}

// Typed from 008d02a0
pub fn zero_vector(e: &mut Engine, _this: Ptr, result: Ptr, _unused_2: u32) -> Ptr {
    for i in 0..3 {
        let word = e.mem.u32(ZERO_POINT + 4 * i);
        e.mem.set_u32(result.addr() + 4 * i, word);
    }
    result
}
