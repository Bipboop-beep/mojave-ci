//! The ground under a path's line (`006e6f90`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// The point `006e6f90` scales (`011a9484`, a `float` triple in `.data`).
const SCALED_POINT: u32 = 0x011a_9484;
/// The virtual slot (`+0xc8`) of the object at `+0x7c` that runs a test
/// with the object at `+0x80`.
const SLOT_TEST: u32 = 0xc8;

// Typed from 006e6f90
/// The ground below `to`: false when the ray from `from` is blocked or the ray down meets nothing.
pub fn fn_006e6f90(e: &mut Engine, this: Ptr, from: Ptr, to: Ptr, out: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(0x78, |e, frame| {
        let l = |x: u32| frame.addr() + 0x78 - x;
        let pushed = |e: &Engine, address: u32| x87_quiet_bits(e.mem.u32(address));
        let value = pushed(e, base + 0x90);
        e.mem.set_u32(l(0x10), value);
        let radius = pushed(e, l(0x10));
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(SCALED_POINT),
                crate::word_as(l(0x40)),
                crate::word_as(radius)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(from),
                crate::word_as(l(0xc)),
                crate::word_as(offset)
            )
        );
        let radius = pushed(e, l(0x10));
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(SCALED_POINT),
                crate::word_as(l(0x4c)),
                crate::word_as(radius)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(to),
                crate::word_as(l(0x1c)),
                crate::word_as(offset)
            )
        );
        let (start, end) = (l(0xc), l(0x1c));

        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a2b0,
            crate::havok::ray_collector::reset_pick(e, crate::word_as(caster.wrapping_add(0x30)))
        );
        let result = e.mem.u32(base + 0x84);
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a290,
            crate::havok::ray_collector::reset_collector(e, crate::word_as(result))
        );
        let counter = e.mem.u32(base + 0x88).wrapping_add(1);
        e.mem.set_u32(base + 0x88, counter);
        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(caster),
                crate::word_as(start)
            )
        );
        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(caster),
                crate::word_as(end)
            )
        );
        let caster = e.mem.u32(base + 0x80);
        let world = e.mem.u32(base + 0x7c);
        if e.vcall(world, SLOT_TEST, &args![caster]).bool() {
            return false;
        }
        let counter = e.mem.u32(base + 0x88).wrapping_add(1);
        e.mem.set_u32(base + 0x88, counter);
        let reach = x87_store32(x87_add(
            x87_load32(e.mem.u32(base + 0x8c)),
            x87_m32(e.mem.u32(base + 0x90)),
        ));
        e.mem.set_u32(l(0x78), reach);
        let reach = pushed(e, l(0x78));
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(SCALED_POINT),
                crate::word_as(l(0x58)),
                crate::word_as(reach)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(l(0x28)),
                crate::word_as(offset)
            )
        );
        let below = l(0x28);
        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a2b0,
            crate::havok::ray_collector::reset_pick(e, crate::word_as(caster.wrapping_add(0x30)))
        );
        let result = e.mem.u32(base + 0x84);
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a290,
            crate::havok::ray_collector::reset_collector(e, crate::word_as(result))
        );
        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(caster),
                crate::word_as(end)
            )
        );
        let caster = e.mem.u32(base + 0x80);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(caster),
                crate::word_as(below)
            )
        );
        let caster = e.mem.u32(base + 0x80);
        let world = e.mem.u32(base + 0x7c);
        if !e.vcall(world, SLOT_TEST, &args![caster]).bool() {
            return false;
        }
        let result = e.mem.u32(base + 0x84);
        let hit = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(result))
        )
        .addr();
        let fraction = pushed(e, hit + 0x10);
        let span = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(below),
                crate::word_as(l(0x64)),
                crate::word_as(end)
            )
        )
        .addr();
        let step = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(span),
                crate::word_as(l(0x70)),
                crate::word_as(fraction)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(end),
                crate::word_as(l(0x34)),
                crate::word_as(step)
            )
        );
        for offset in [0, 4, 8] {
            let word = e.mem.u32(l(0x34) + offset);
            e.mem.set_u32(out.addr() + offset, word);
        }
        true
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006e_6f90, fn_006e6f90(Ptr, Ptr, Ptr, Ptr) -> bool)]
}
