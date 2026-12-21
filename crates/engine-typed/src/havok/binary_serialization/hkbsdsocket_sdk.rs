use engine_core::prelude::*;
const NETWORK_STARTED: u32 = 0x0126_9acc;

const REPORT_SINK: u32 = 0x0126_8360;

const SOURCE_FILE: u32 = 0x010d_4fdc;

const TEXT_STARTUP_FAILED: u32 = 0x010d_5004;

// Typed from 00da2ff0
pub fn hk_bsd_network_init(e: &mut Engine) {
    if e.mem.u8(NETWORK_STARTED) != 0 {
        return;
    }
    // The exe's frame: the text builder at +0, the `WSADATA` (0x190 bytes) at +0xc and the
    // 512-byte message buffer at +0x19c.
    e.with_stack(0x39c, |e, frame| {
        let builder = frame.addr();
        let data = builder + 0xc;
        let message = builder + 0x19c;
        let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d86, crate::dispatch::forward::forward_55(e,crate::word_as(0x202u32),crate::word_as(data)); registers 0x202u32, data).i32();
        if result == -1 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1600, crate::havok::methods::hk_err_stream_construct(e,crate::word_as(builder),crate::word_as(message),crate::word_as(0x200u32)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e,crate::word_as(builder),crate::word_as(TEXT_STARTUP_FAILED)));
            let sink = e.mem.u32(REPORT_SINK);
            let answer = e
                .vcall(
                    sink,
                    0xc,
                    &args![3u32, 0x3218_25f8u32, message, SOURCE_FILE, 0x48u32],
                )
                .u32();
            if answer != 0 {
                panic!("INT3 at 00da305e: the report sink asked for a break");
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e,crate::word_as(builder)));
        }
    });
    e.mem.set_u8(NETWORK_STARTED, 1);
}
