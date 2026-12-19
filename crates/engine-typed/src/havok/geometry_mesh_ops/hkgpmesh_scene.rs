use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}

fn assertion_report(e: &mut Engine, text: u32, hash: u32, file: u32, line: u32, int3_address: u32) {
    e.with_stack(0x20c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(e, frame, buffer, 0x200u32)
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(e, frame, Ptr::new(text))
        );
        let reporter = e.mem.u32(ERROR_REPORTER);
        let handled = e
            .vcall(reporter, 0x0c, &args![3u32, hash, buffer, file, line])
            .u32();
        if handled != 0 {
            panic!("INT3 at {int3_address:08x}");
        }
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, frame.cast())
        );
    });
}

const ERROR_REPORTER: u32 = 0x0126_8360;

// Typed from 00e21ce0
pub fn hkgp_mesh_iconvex_shape_get_max_index(e: &mut Engine, _unused_this: Ptr) -> u32 {
    assertion_report(e, 0x010e_ad80, 0xcfa7_dfcc, 0x010e_ad20, 0x118, 0x00e2_1d2e);
    0
}

// Typed from 00e224d0
pub fn convex_overlap_impl_check_overlap(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    limit: f32,
) -> bool {
    let distance = e.vcall(this.addr(), 4, &args![first, second, 1u32]).st0;
    let condition = fcom_ah(f64::from(x87_quiet(limit)), distance);
    condition & 0x01 == 0
}

// Typed from 00e22520
pub fn hk_gsk_shape_convert_vertex_ids_to_vertices(
    e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    assertion_report(e, 0x010e_ae6c, 0x50cc_4da8, 0x010e_ae18, 0x2c, 0x00e2_256b);
}
