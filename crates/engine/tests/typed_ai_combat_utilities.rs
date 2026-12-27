//! Differential tests for `engine_typed::ai::combat_utilities` (55 functions, `009a64d0`..`009a9f20`)
//! against `engine_fallout_ai::units::fallout_ai::combatutilities`.

use engine as _;
use engine_core::prelude::*;
use engine_core::x87::{
    x87_fadd, x87_fcom, x87_fdiv, x87_quiet_bits, X87Ext, X87_STATUS_C0, X87_STATUS_C3,
};

#[path = "typed_ai_combat_utilities/facing.rs"]
mod facing;
#[path = "typed_ai_combat_utilities/los.rs"]
mod los;
#[path = "typed_ai_combat_utilities/projection.rs"]
mod projection;
#[path = "typed_ai_combat_utilities/sectors.rs"]
mod sectors;

const GRAVITY: u32 = 0x64;
const DIMENSIONS: u32 = 0xa8;
const SNEAK_FACTOR: u32 = 0x0108_4830;

fn set_sneak_factor(e: &mut Engine) {
    e.map(SNEAK_FACTOR, 8);
    e.mem.set_u64(SNEAK_FACTOR, 0x3fe2_3d70_a000_0000);
}

fn actor_dimension(e: &mut Engine, actor: u32, slot: u32, value: f32) {
    let vtable = e.mem.alloc(0x30);
    let target = e.mem.alloc(4);
    e.mem.set_u32(actor + DIMENSIONS, vtable);
    e.mem.set_u32(vtable + slot, target);
    e.register_double(target, move |_, _| Ret {
        st0: f64::from(value),
        ..Ret::default()
    });
}

/// Faithful `GetUnclampedZAngleFromVector` (`004b1550`) stand-in shared by `facing`, `los`, and
/// `projection`: follows `004b1550..004b15db` and `004b1460..004b147e` (`x / y`, `atan`, `+ pi`
/// when `y < 0`, `pi/2` / `3*pi/2` when `y == 0`), rounding each dword store under the guest x87
/// control word via `X87Ext::store32`.
pub(crate) fn unclamped_z_angle_from_vector_stand_in(e: &mut Engine, a: &[u32]) -> Ret {
    const DOUBLE_PI_BITS: u64 = 0x4009_21fb_6000_0000;
    const HALF_PI_BITS: u32 = 0x3fc9_0fdb;
    const THREE_HALVES_PI_BITS: u32 = 0x4096_cbe4;

    let x_bits = e.mem.u32(a[0]);
    let y_bits = e.mem.u32(a[0].wrapping_add(4));
    let x_ext = X87Ext::load32(x_bits);
    let y_ext = X87Ext::load32(y_bits);
    let zero = X87Ext::load64(0.0);

    let angle_bits = if x87_fcom(y_ext, zero) == X87_STATUS_C3 {
        if x87_fcom(x_ext, zero) == 0 {
            HALF_PI_BITS
        } else {
            THREE_HALVES_PI_BITS
        }
    } else {
        let ratio_bits = x87_fdiv(x_ext, y_ext).store32();
        let ratio = f64::from(f32::from_bits(x87_quiet_bits(ratio_bits)));
        let mut bits = X87Ext::load64(ratio.atan()).store32();
        if x87_fcom(y_ext, zero) == X87_STATUS_C0 {
            bits = x87_fadd(
                X87Ext::load32(bits),
                X87Ext::load64(f64::from_bits(DOUBLE_PI_BITS)),
            )
            .store32();
        }
        bits
    };
    Ret {
        st0: f64::from(f32::from_bits(x87_quiet_bits(angle_bits))),
        ..Ret::default()
    }
}

// The ordinary differential comparison excludes retired frames. Probe the same frame size
// before each call so the test follows the guest stack's alignment and gap.
fn compare_scratch(
    (address, typed): (u32, engine_core::abi::AbiFn),
    size: u32,
    offsets: &[u32],
    setup: impl Fn(&mut Engine) -> Vec<u32>,
) {
    let run = |rewrite: bool| {
        let mut e = Engine::new_untyped_for_test();
        let words = setup(&mut e);
        let frame = e.with_stack(size, |_, frame| frame.addr());
        if rewrite {
            typed(&mut e, &words);
        } else {
            e.call(address, &words);
        }
        offsets
            .iter()
            .map(|offset| e.mem.u32(frame + offset))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(false), run(true));
}
