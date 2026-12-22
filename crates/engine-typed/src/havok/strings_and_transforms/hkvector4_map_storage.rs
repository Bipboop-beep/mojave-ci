use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes as load;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
fn close_to_one(e: &Engine, sum: f32, epsilon: f32) -> bool {
    let one: f64 = e.global(ONE);
    let difference = rounded((x87_step(x87_load32(sum.to_bits())) - one).value());
    let magnitude = x87_load32(store_float(difference)).abs();
    let kept = x87_load32(store_float(magnitude));
    x87_load32(epsilon.to_bits()) > kept
}

fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}

type Lanes = [f32; 4];

const ONE: u32 = 0x0101_2070;

// Typed from 00c7f520
pub fn hk_vector4_is_normalized3(e: &mut Engine, this: Ptr, out: Ptr, epsilon: f32) -> Ptr {
    let finite = e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x00c7_f4e0,
            crate::havok::operations::hk_vector4_is_ok3(e, this, flag)
        )
        .cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    let normalized = if finite {
        let squares = mul(load(e, this.addr()), load(e, this.addr()));
        close_to_one(e, squares[2] + (squares[1] + squares[0]), epsilon)
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(normalized));
    out
}

// Typed from 00c7f5b0
pub fn check_unit_vector(e: &mut Engine, this: Ptr, out: Ptr, epsilon: f32) -> Ptr {
    let finite = e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x00c7_f500,
            crate::havok::operations::hkvector4_query_argument_2(e, this, flag)
        )
        .cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    let normalized = if finite {
        let squares = mul(load(e, this.addr()), load(e, this.addr()));
        let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        close_to_one(e, sum, epsilon)
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(normalized));
    out
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
