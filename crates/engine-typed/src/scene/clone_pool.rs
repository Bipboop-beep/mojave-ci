//! `BSClonePool` (Xbox PDB): the pool of clones a cloning pass keeps per source object, and the
//! 0xc-byte pool itself. `MakeClones` finds or makes the pool of an object and clones it `count`
//! times into it, each clone in a smart pointer added to the pool's list under a scope timer.

use super::FAMILY;
use crate::{animation, dispatch};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The source file name the scope timer is given.
const CLONE_POOL_SOURCE_FILE_NAME: u32 = 0x0101_fca0;
/// The pool list's add (`005ae3d0`), the cloning process's constructor (`004ad050`) and
/// destructor (`004ad270`), `NiObject::Clone` (`00a5d2c0`) and the pool's add of a clone
/// (`00631540`).
const POOLS_ADD: u32 = 0x005a_e3d0;
/// The pool member's clear (`004ee920`).
const POOL_MEMBER_CLEAR: u32 = 0x004e_e920;
/// The pool's size and the frame's offsets (below EBP): the smart pointer, the cloning process,
/// the found pool and the timer.
const POOL_SIZE: u32 = 0xc;
const FRAME_SIZE: u32 = 0x50;
const POINTER_LOCAL: u32 = 4;
const PROCESS_LOCAL: u32 = 0x14;
const FOUND_LOCAL: u32 = 0x3c;
const TIMER_LOCAL: u32 = 0x40;

// Typed from 004b0c80
/// The 0xc-byte clone pool constructor (`thiscall(this)`): `004ee810` on `this + 4`, the object
/// word cleared, then `004ee920` on `this + 4`. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x004e_e810,
        dispatch::decal_node::list_node_construct(e, Ptr::new(this.addr().wrapping_add(4)))
    );
    e.mem.set_u32(this.addr(), 0);
    e.call(POOL_MEMBER_CLEAR, &args![this.addr().wrapping_add(4)]);
    this
}

// Typed from 004b0910
/// `BSClonePools::MakeClones` (`thiscall(this, object, count)`): nothing for a null object.
/// Within a scope timer: the pool for `object` is looked up in the list (`this`, an item whose
/// first word is the object); without one a 0xc-byte pool is allocated, constructed (null when
/// the allocation fails), given the object (written through the pointer even when null) and
/// added. Then `count` times: a cloning process, the object's clone held in a smart pointer and
/// added to the pool, the pointer and the process destroyed.
pub fn make_clones(e: &mut Engine, this: Ptr, object: Ptr, count: u32) {
    if object.is_null() {
        return;
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let pointer = frame.wrapping_add(POINTER_LOCAL);
        let process = frame.wrapping_add(PROCESS_LOCAL);
        let found = frame.wrapping_add(FOUND_LOCAL);
        let timer = frame.wrapping_add(TIMER_LOCAL);
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            super::helpers::scope_enter(
                e,
                Ptr::new(timer),
                0x31,
                1,
                CLONE_POOL_SOURCE_FILE_NAME,
                0x38
            )
        );
        e.mem.set_u32(found, 0);
        let mut node = this.addr();
        while node != 0
            && e.mem.u32(found) == 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            if item != 0 && e.mem.u32(item) == object.addr() {
                e.mem.set_u32(found, item);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        if e.mem.u32(found) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(POOL_SIZE))
            )
            .addr();
            let pool = if block != 0 {
                typed_call!(FAMILY, 0x004b_0c80, construct(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(found, pool);
            e.mem.set_u32(pool, object.addr());
            e.call(POOLS_ADD, &args![this, found]);
        }
        let mut index = 0u32;
        while index < count {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d050,
                crate::cell_refs::operations::bipedanim_query_argument(
                    e,
                    crate::word_as(process),
                    crate::word_as(1.0f32.to_bits())
                )
            );
            let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(object), crate::word_as(process)); registers object, process).u32();
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, Ptr::new(pointer), Ptr::new(clone))
            );
            let pool = e.mem.u32(found);
            engine_core::typed_call!(crate::havok::FAMILY, 0x0063_1540, crate::havok::unplaced_a_006::ni_pointer_list_push_front(e, crate::word_as(pool.wrapping_add(4)), crate::word_as(pointer)); registers pool.wrapping_add(4), pointer);
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, Ptr::new(pointer))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d270,
                crate::cell_refs::operations::ni_cloning_process_destructor(
                    e,
                    crate::word_as(process)
                )
            );
            index = index.wrapping_add(1);
        }
        typed_call!(
            FAMILY,
            0x0040_4ee0,
            super::helpers::scope_leave(e, Ptr::new(timer))
        );
    });
}
