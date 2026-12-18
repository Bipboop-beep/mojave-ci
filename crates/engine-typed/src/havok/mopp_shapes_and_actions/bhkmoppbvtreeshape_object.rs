use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const BV_TREE_GET_VIEWER_STRINGS: u32 = 0x00ca_5190;

const FORMAT: u32 = 0x0040_6d00;

const FORMAT_CODE: u32 = 0x010c_4430;

const NAME_CODE: u32 = 0x010c_a3e4;

const NAME_CODE_OFFSET: u32 = 0x010c_a3d4;

const POINT_FROM_VECTOR: u32 = 0x0045_8620;

const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

const RTTI_MOPP: u32 = 0x0126_8658;

const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;

const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;

const VTABLE_MOPP_CODE: u32 = 0x0102_e368;

fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00cca570
pub fn bhk_mopp_bv_tree_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BV_TREE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(RTTI_MOPP);
    let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
    push_viewer_string(e, strings, text);
    let shape = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let source = if shape != 0 {
        e.mem.u32(shape + 0x14)
    } else {
        0
    };
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(FORMAT, &args![buffer, 0x20u32, FORMAT_CODE, source]);
        e.call(VIEWER_STRING_TEXT, &args![NAME_CODE, buffer]).u32()
    });
    push_viewer_string(e, strings, text);
    let text = e.with_stack(12, |e, point| {
        e.call(POINT_FROM_VECTOR, &args![point, source.wrapping_add(0x10)]);
        e.call(POINT_GET_VIEWER_STRING, &args![point, NAME_CODE_OFFSET])
            .u32()
    });
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}

// Typed from 00cca6f0
pub fn bhk_mopp_bv_tree_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    let (word, saved) = enter_scope(e);
    let mut built = 0;
    if e.mem.u32(info + 8) == 0 {
        // The exe's frame (`AND ESP,0xfffffff0`, exception record, `SUB ESP,0x68`, four
        // pushes): 0x84 bytes up to the 16-byte boundary, the build settings at +0x34
        // (00cca767).
        built = e.with_stack(0x84 + 0x10, |e, raw| {
            let frame = ((raw.addr() + 4 + 0xf) & !0xf) - 4;
            let config = frame + 0x34;
            e.call(MOPP_CONFIG_INIT, &args![config]);
            let child = e.mem.u32(info + 4);
            if e.mem.u32(child + 0xc) == 0xe {
                e.mem.set_u8(config + 0x1e, 1);
            }
            let data = if child != 0 { child + 0x10 } else { 0 };
            e.call(MOPP_BUILD_CODE, &args![data, config, 0u32]).u32()
        });
    }
    let mut code = e.mem.u32(info + 8);
    if code == 0 {
        code = built;
    }
    let scale = e.mem.u32(info + 0xc);
    let inverse =
        crate::native::to_float(1.0f64 / f64::from(f32::from_bits(x87_quiet_bits(scale))));
    let factors = [scale, scale, scale, inverse.to_bits()];
    let mut lanes = [0u32; 4];
    for (lane, factor) in factors.iter().enumerate() {
        let value = f32::from_bits(
            e.mem
                .u32(code + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
        lanes[lane] = (value * f32::from_bits(*factor)).to_bits();
    }
    let block = allocate_sized(e, 0x30);
    let copy_high = e.mem.u32(code + 0x24);
    let copy_low = e.mem.u32(code + 0x20);
    e.mem.set_u32(block, VTABLE_MOPP_CODE);
    e.mem.set_u16(block + 6, 1);
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_u32(
            block + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
    e.mem.set_u32(block + 0x24, copy_high);
    e.mem.set_u32(block + 0x20, copy_low);
    e.mem.set_u32(block + 0x28, copy_high | 0x8000_0000);
    e.mem.set_u8(block + 0x2c, 2);
    let object = allocate_sized(e, 0x50);
    let child = e.mem.u32(info + 4);
    let shape = typed_call!(FAMILY,0x00cc_9d00, crate::havok::methods::bhkmoppbvtreeshape_construct(e, Ptr::new(object), child, block, code)).addr();
    e.call(REMOVE_REFERENCE, &args![block]);
    if built != 0 {
        e.call(REMOVE_REFERENCE, &args![built]);
    }
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

const SCOPE_WORD: u32 = 0x2b4;

const STRINGS_GROW: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
