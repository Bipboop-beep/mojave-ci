use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];

fn build_hinge(
    e: &mut Engine,
    filter: u32,
    node_a: u32,
    mode: u32,
    objects: (u32, u32),
    bodies: (u32, u32),
    kept: bool,
) {
    let (object_a, object_b) = objects;
    let (body_a, body_b) = bodies;
    e.with_stack(0x150, |e, scratch| {
        let frame = scratch.addr();
        let info = frame + 0x40;
        let cell_a = frame + 0x2c;
        let cell_b = frame + 0x60;
        let transform_a = frame + 0x74;
        let transform_b = frame + 0xb4;
        let pivot = frame + 0xa4;
        let axis = frame + 0x64;
        let ni_out = frame + 0xf4;
        e.mem.set_u32(info + 4, 0);
        e.mem.set_u32(info + 8, 1);
        e.mem.set_u32(info + 0xc, 0);
        e.mem.set_u32(info + 0x10, 0);
        e.mem.set_u32(info, CINFO_VTABLE);
        typed_call!(FAMILY,0x00ca_a3f0, crate::havok::world_shapes::bhklimitedhingeconstraint_create_data(e, Ptr::new(info)));
        if mode.to_le_bytes()[0] != 0 {
            e.vcall(body_a, 0xe4, &args![4u32]);
        } else {
            let value_a = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_7630, crate::forms::operations::query_object_proxy(e,crate::word_as(body_a)); registers body_a).u32();
            e.mem.set_u32(cell_a, value_a);
            let value_b = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_7630, crate::forms::operations::query_object_proxy(e,crate::word_as(body_b)); registers body_b).u32();
            e.mem.set_u32(cell_b, value_b);
            let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e,crate::word_as(cell_b)));
            let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e,crate::word_as(cell_a)));
            if first != second {
                let node = e.mem.u32(object_b + 8);
                let controller = engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_c570, crate::scene::passes::get_controller(e,crate::word_as(node),crate::word_as(RTTI_CONTROLLER)); registers node, RTTI_CONTROLLER).u32();
                let entries = if controller != 0 {
                    e.mem.u32(controller + 0x48)
                } else {
                    0
                };
                let new_mode = if entries != 0 {
                    let array = e.mem.u32(controller + 0x3c);
                    let last = e
                        .mem
                        .f32(array.wrapping_add(entries.wrapping_mul(12)).wrapping_sub(8));
                    if 1.0f64 > f64::from(last) {
                        1u32
                    } else {
                        4
                    }
                } else {
                    let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_7630, crate::forms::operations::query_object_proxy(e,crate::word_as(body_b)); registers body_b).u32();
                    e.mem.set_u32(cell_a, value);
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e,crate::word_as(cell_a))) {
                        1
                    } else {
                        4
                    }
                };
                e.vcall(body_a, 0xe4, &args![new_mode]);
            }
        }
        engine_core::typed_call!(crate::ai::FAMILY, 0x009b_a320, crate::ai::run_009b88e0::set_two_pointers(e,crate::word_as(info),crate::word_as(body_a),crate::word_as(body_b)));
        let rigid_a = if body_a != 0 {
            e.mem.u32(body_a + 8)
        } else {
            0
        };
        copy_words(e, rigid_a + 0xf0, transform_a, 16);
        let rigid_b = if body_b != 0 {
            e.mem.u32(body_b + 8)
        } else {
            0
        };
        copy_words(e, rigid_b + 0xf0, transform_b, 16);
        e.call(NI_TO_HAVOK_TRANSFORM, &args![ni_out, node_a + 0x68]);
        typed_call!(FAMILY,0x00cb_2fc0, crate::havok::entity_simulation::hk_rotation_renormalize(e, Ptr::new(transform_a)));
        typed_call!(FAMILY,0x00cb_2fc0, crate::havok::entity_simulation::hk_rotation_renormalize(e, Ptr::new(transform_b)));
        let data = e.mem.u32(info + 4);
        let minimum = x87_quiet_bits(e.mem.u32(LIMIT_MINIMUM));
        e.mem.set_u32(data + 0xc4, minimum);
        let maximum = x87_quiet_bits(e.mem.u32(LIMIT_MAXIMUM));
        e.mem.set_u32(data + 0xc8, maximum);
        e.mem.set_f32(data + 0xbc, 1.0);
        let axis_node = e.mem.u32(object_a + 8);
        let components: Vec<f32> = [0x68, 0x74, 0x80]
            .into_iter()
            .map(|offset| x87_quiet(e.mem.f32(axis_node + offset)))
            .collect();
        let unit = normalized_axis(e, components[0], components[1], components[2]);
        store_vec(e, axis, unit);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_8b60, crate::havok::linear_casting::hkplimitedhingeconstraintdata_scene::hkp_limited_hinge_constraint_data_set_in_world_space(e,crate::word_as(data),crate::word_as(transform_a),crate::word_as(transform_b),crate::word_as(pivot),crate::word_as(axis)));
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x10u32)); registers 0x10u32).u32();
        let constraint = if block != 0 {
            typed_call!(FAMILY,0x00c8_8380, crate::havok::methods::weaponobject_construct(e, block, info))
        } else {
            0
        };
        typed_call!(FAMILY,0x00c8_ef80, crate::havok::ragdoll_motion::add_act_con(e, Ptr::new(body_a), constraint));
        let filter_a = frame + 0x28;
        let filter_b = frame + 0x34;
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4f0, crate::dispatch::scene::loaded_3d(e,crate::word_as(body_a),crate::word_as(filter_a)));
        let second_filter = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4f0, crate::dispatch::scene::loaded_3d(e,crate::word_as(body_b),crate::word_as(filter_b)); registers body_b, filter_b).u32();
        let combined = (e.mem.u32(filter_a) & 0xe080)
            | (filter & 0xffff_1400)
            | (e.mem.u32(second_filter) & 0x7f)
            | 0x1400;
        e.call(SET_COLLISION_FILTER, &args![body_a, combined]);
        let body_b_world = e.vcall(body_b, 0x94, &args![]).u32();
        let mut target = e.call(WORLD_OF, &args![body_b_world]).u32();
        if target == 0 {
            let cast = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e,crate::word_as(RTTI_BLEND_COLLISION),crate::word_as(object_b)); registers RTTI_BLEND_COLLISION, object_b)
                .u32();
            if cast != 0 {
                target = e.mem.u32(cast + 0x24);
            }
        }
        if target != 0 && engine_core::typed_call!(crate::ai::FAMILY, 0x008c_ffa0, crate::ai::run_008cfbc0::object_byte(e,crate::word_as(body_b))) != 0 {
            if e.vcall(body_a, 0x94, &args![]).u32() == 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_d2c0, crate::cell_refs::havok_members::world_add(e,crate::word_as(target),crate::word_as(body_a)));
            } else {
                typed_call!(FAMILY,0x00c8_dac0, crate::havok::ragdoll_motion::add_act_con_to_world(e, Ptr::new(body_a), target));
            }
        }
        if kept {
            typed_call!(FAMILY,0x00c8_8810, crate::havok::triangle_and_weapon_shapes::weaponobject_dispatch::weapon_object_update_chain(e, node_a));
        }
        e.mem.set_u32(info, CINFO_ENDED_VTABLE);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9ac0, crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(e,crate::word_as(info),crate::word_as(0u32)));
    });
}

fn drop_attachments(e: &mut Engine, body: u32) -> bool {
    let mut kept = false;
    let mut node = body + 0x14;
    while node != 0 {
        let item = e.mem.u32(node);
        if item == 0 {
            break;
        }
        if is_kind_of(e, item, RTTI_CONSTRAINT) {
            let owner = e.mem.u32(item + 8);
            let holder = if owner != 0 {
                e.mem.u32(owner + 0xc)
            } else {
                let list = e.mem.u32(item + 0xc);
                if list != 0 {
                    e.mem.u32(list)
                } else {
                    0
                }
            };
            let first = e.vcall(holder, 0x20, &args![]).i32();
            let keep = first > 0x64
                || e.vcall(holder, 0x20, &args![]).i32() == 0x12
                || e.vcall(holder, 0x20, &args![]).i32() == 0x13;
            if keep {
                node = e.mem.u32(node + 4);
                kept = true;
                continue;
            }
            if engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9a00, crate::havok::bhk_constraint::bhk_constraint_gethk_world(e,crate::word_as(item)); registers item).u32() != 0 {
                e.vcall(item, 0xa0, &args![]);
            }
        } else if is_kind_of(e, item, RTTI_WORLD_OBJECT)
            && typed_call!(
                FAMILY,
                0x00c8_7a40,
                crate::havok::bodies::world_of(e, Ptr::new(item))
            ) != 0
        {
            e.vcall(item, 0xa0, &args![]);
        }
        typed_call!(
            FAMILY,
            0x00c8_8990,
            crate::havok::inertia_vectors::weaponobject_update_interlocked_increment(e, node)
        );
    }
    kept
}

const CINFO_ENDED_VTABLE: u32 = 0x0108_ffb4;

const CINFO_VTABLE: u32 = 0x010c_5dc0;

const LIMIT_MAXIMUM: u32 = 0x0101_e2bc;

const LIMIT_MINIMUM: u32 = 0x0105_0de4;

const NI_TO_HAVOK_TRANSFORM: u32 = 0x0056_df80;

const RTTI_BLEND_COLLISION: u32 = 0x0126_7e64;

const RTTI_CONSTRAINT: u32 = 0x0126_818c;

const RTTI_CONTROLLER: u32 = 0x0126_81f0;

const RTTI_WORLD_OBJECT: u32 = 0x0126_8158;

const SET_COLLISION_FILTER: u32 = 0x0062_6cb0;

const WORLD_OF: u32 = 0x0062_1480;

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, 8, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}

fn normalized_axis(e: &Engine, x: f32, y: f32, z: f32) -> Vec4 {
    let vector: Vec4 = [x, y, z, 0.0];
    let squares = vector.map(|lane| lane * lane);
    let sum = sum3(squares);
    let inverse = inverse_length(e, sum);
    vector.map(|lane| lane * inverse)
}

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

const SCOPE_WORD: u32 = 0x2b4;

fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

const BACKPACK_DESTRUCTOR: u32 = 0x00fd_e170;

const BACKPACK_GUARD: u32 = 0x0126_8178;

const BACKPACK_HANDLE: u32 = 0x0126_8174;

const BACKPACK_TEXT: u32 = 0x0101_f5cc;

const FIND_BY_TEXT: u32 = 0x00c4_b310;

const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;

const INTERN_STRING: u32 = 0x00a5_b690;

const WEAPON_TEXT: u32 = 0x0101_3be8;

fn constrain_found(e: &mut Engine, words: (u32, u32, u32, u32), found: u32) {
    let (create, filter, root, mode) = words;
    let mut ancestor = if found != 0 {
        e.mem.u32(found + 0x18)
    } else {
        0
    };
    while ancestor != 0 {
        let field = e.mem.u32(ancestor + 0x1c);
        if field != 0 {
            if e.vcall(field, 0x3c, &args![]).u32() == 0 {
                break;
            }
            let inner = e.vcall(field, 0x3c, &args![]).u32();
            if e.mem.u32(inner + 0x10) != 0 {
                break;
            }
        }
        if ancestor == root {
            ancestor = 0;
            break;
        }
        ancestor = e.mem.u32(ancestor + 0x18);
    }
    if ancestor == root {
        ancestor = 0;
    }
    if found != 0 && ancestor != 0 {
        typed_call!(
            FAMILY,
            0x00c8_8a40,
            crate::havok::triangle_and_weapon_shapes::weaponobject_link::weapon_object_constrain(
                e, create, filter, found, ancestor, mode
            )
        );
    }
}

// Typed from 00c88a40
pub fn weapon_object_constrain(
    e: &mut Engine,
    create: u32,
    filter: u32,
    node_a: u32,
    node_b: u32,
    mode: u32,
) {
    let (word, saved) = enter_scope(e);
    if node_a != 0 && node_b != 0 {
        typed_call!(
            FAMILY,
            0x00c8_8520,
            crate::havok::inertia_vectors::weapon_object_update_rigid_body_transforms(
                e, node_a, node_b
            )
        );
        let object_a = typed_call!(
            FAMILY,
            0x00c8_02d0,
            crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                e,
                Ptr::new(node_a)
            )
        );
        let object_b = typed_call!(
            FAMILY,
            0x00c8_02d0,
            crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                e,
                Ptr::new(node_b)
            )
        );
        if object_a != 0 && object_b != 0 {
            let body_a = e.mem.u32(object_a + 0x10);
            let body_b = e.mem.u32(object_b + 0x10);
            let kept = drop_attachments(e, body_a);
            if create.to_le_bytes()[0] != 0 {
                build_hinge(
                    e,
                    filter,
                    node_a,
                    mode,
                    (object_a, object_b),
                    (body_a, body_b),
                    kept,
                );
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c89050
pub fn weapon_object_update_constraints(
    e: &mut Engine,
    create: u32,
    filter: u32,
    root: u32,
    mode: u32,
) {
    let weapon = e.call(FIND_BY_TEXT, &args![root, WEAPON_TEXT, 0u32]).u32();
    constrain_found(e, (create, filter, root, mode), weapon);
    let guard = e.mem.u32(BACKPACK_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(BACKPACK_GUARD, guard | 1);
        let handle = e.call(INTERN_STRING, &args![BACKPACK_TEXT]).u32();
        e.mem.set_u32(BACKPACK_HANDLE, handle);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(BACKPACK_DESTRUCTOR))
        );
    }
    let backpack = e
        .call(GET_OBJECT_BY_NAME, &args![root, BACKPACK_HANDLE, 0u32])
        .u32();
    constrain_found(e, (create, filter, root, mode), backpack);
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
