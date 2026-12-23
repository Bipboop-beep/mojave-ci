use crate::havok::hinge_constraints::bhklimitedhingeconstraint_object::stream_transfer;
use engine_core::prelude::*;
const MESSAGE_SINK: u32 = 0x0126_8360;

const TEXT_FILE: u32 = 0x010c_784c;

const TEXT_OLD_SHAPE: u32 = 0x010c_a3ac;

const TEXT_RE_EXPORT: u32 = 0x010c_7878;

const TEXT_SOURCE: u32 = 0x010c_a368;

const TEXT_UNNAMED: u32 = 0x010b_dd3c;

// Typed from 00cc9f60
pub fn load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) -> u32 {
    let me = this.addr();
    let size = e.vcall(me, 0xa8, &args![]).u32();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    if e.mem.u32(stream + 4) < 6 {
        let remaining = size.wrapping_sub(4);
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, info, remaining, false);
        let name = stream + 0xe0;
        let file = if e.mem.u8(stream + 8) == 0 {
            TEXT_UNNAMED
        } else {
            stream + 8
        };
        e.with_stack(0x20c, |e, block| {
            let object = block.addr();
            let text = object + 0xc;
            // The flag word: the exe pushes ECX (00cc9ffb, what the reader's slot 8 left there)
            // and writes only its low byte (`MOV byte ptr [EAX],0x1`, 00cca010). `00cc0500`
            // passes the word on unread to `00d274c0`, which reads only that byte (`MOV DL,byte
            // ptr [ESP + 0xc]`); the upper bytes are never read, so only the low byte (1) counts.
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0500, crate::havok::components::hk_ostream_constructor(e, crate::word_as(object), crate::word_as(text), crate::word_as(0x200u32), crate::word_as(1u32)); words object, text, 0x200u32, 1u32);
            let mut chain = object;
            for part in [TEXT_FILE, name, TEXT_OLD_SHAPE, file, TEXT_RE_EXPORT] {
                chain = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(chain), crate::word_as(part)); registers chain, part).u32();
            }
            let sink = e.mem.u32(MESSAGE_SINK);
            e.vcall(
                sink,
                0xc,
                &args![1u32, 0x234f_2250u32, text, TEXT_SOURCE, 0xbbu32],
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, crate::word_as(object)); words object);
        });
        remaining
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7710, crate::havok::rigid_body_serialization::bhkserializable_dispatch::bhk_serializable_load_c_info(e,crate::word_as(this),crate::word_as(stream)));
        if e.mem.u8(stream + 0x1e5) != 1 {
            let word = e.mem.u32(info + 0xc);
            e.mem.set_u32(info + 0xc, word.swap_bytes());
        }
        size
    }
}

// Typed from 00cca130
pub fn bhk_mopp_bv_tree_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let (info, created) = e.with_stack(4, |e, slot| {
        let info = e.vcall(me, 0xb4, &args![slot]).u32();
        (info, u32::from(e.mem.u8(slot.addr())))
    });
    let foreign = e.mem.u8(stream + 0x1e4) != 1;
    if foreign {
        let word = e.mem.u32(info + 0xc);
        e.mem.set_u32(info + 0xc, word.swap_bytes());
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_4f80, crate::havok::bv_tree_shape::bhk_bv_tree_shape_save_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    let code = e.mem.u32(info + 8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_0dc0, crate::havok::shape_queries_and_streams::bhkstream_shape_actions::bhk_stream_save_binary_ov2(e,crate::word_as(stream),crate::word_as(code)); registers stream, code).u32();
    e.vcall(me, 0xa4, &args![created]);
    if created == 0 && e.mem.u8(stream + 0x1e4) != 1 {
        let word = e.mem.u32(info + 0xc);
        e.mem.set_u32(info + 0xc, word.swap_bytes());
    }
}
