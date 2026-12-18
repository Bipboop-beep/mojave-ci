use super::BhkRigidBody;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

const SCOPE_WORD: u32 = 0x2b4;

const FIX_LAYER: u32 = 0x0062_6cb0;

const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;

const VSLOT_SET_HAVOK_ASSERT_STATE: u32 = 0xfc;

fn construct_rigid_body(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x1cu32)); registers 0x1cu32).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, BHK_SERIALIZABLE_VTABLE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    count_object(e, SERIALIZABLE_COUNT);
    e.mem.set_u32(object, BHK_ENTITY_VTABLE);
    count_object(e, ENTITY_COUNT);
    e.mem.set_u32(object, BHK_RIGID_BODY_VTABLE);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0);
    count_object(e, RIGID_BODY_COUNT);
    object
}

const BHK_ENTITY_VTABLE: u32 = 0x0103_02bc;

const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;

const BHK_SERIALIZABLE_VTABLE: u32 = 0x0103_0394;

const ENTITY_COUNT: u32 = 0x0126_81fc;

const RIGID_BODY_COUNT: u32 = 0x0126_81bc;

const SERIALIZABLE_COUNT: u32 = 0x0126_810c;

fn count_object(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}

// Typed from 00c8dd10
pub fn bhk_rigid_body_set_motion_type(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    motion: i32,
) -> bool {
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return false;
    }
    let word = body.addr() + 0x2c;
    let flags = e.mem.u32(word);
    let current = e.mem.u8(body.addr() + 0xe8) as i32;
    let layer = flags & 0x7f;
    if layer == 8 || layer == 0x1d {
        let dynamic = motion > 0 && (motion < 4 || motion == 6);
        let new_layer = if dynamic { 0x1d } else { 8 };
        let new_flags = (flags & !0x7f) | new_layer;
        if motion == current {
            e.call(FIX_LAYER, &args![this, new_flags]);
        } else {
            lock(e, this);
            e.mem.set_u32(word, new_flags);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_8420,
                crate::havok::rigid_body::rigid_body_set_motion_type(
                    e,
                    crate::word_as(body),
                    crate::word_as(motion as u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            lock(e, this);
        }
        return true;
    }
    if current == motion {
        return false;
    }
    if (4..=5).contains(&current) {
        let dynamic = e.with_stack(4, |e, slot| {
            e.mem.set_i32(slot.addr(), motion);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_cce0,
                crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(slot))
            )
        });
        if dynamic {
            let mass = e.call(GET_DYNAMIC_MASS, &args![this]).f32();
            if mass == 0.0 {
                return false;
            }
        }
    }
    lock(e, this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_8420,
        crate::havok::rigid_body::rigid_body_set_motion_type(
            e,
            crate::word_as(body),
            crate::word_as(motion as u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    lock(e, this);
    true
}

// Typed from 00c8f400
pub fn bhk_rigid_body_create_clone(e: &mut Engine, this: Ptr<BhkRigidBody>, arg: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![0u32]);
    let clone = construct_rigid_body(e);
    typed_call!(
        FAMILY,
        0x00c8_f2a0,
        crate::havok::ragdoll_motion::copy_members(e, this.cast(), Ptr::new(clone), arg)
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![1u32]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}
