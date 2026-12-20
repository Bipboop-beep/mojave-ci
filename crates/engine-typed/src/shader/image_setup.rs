//! BSShader: image setup.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B9D24: u32 = 0x010b_9d24;

const VTABLE_010B8004: u32 = 0x010b_8004;

const ZERO_FLOATS_00B97A80: [u32; 24] = [
    0x214, 0x218, 0x21c, 0x220, 0x224, 0x228, 0x22c, 0x230, 0x238, 0x23c, 0x240, 0x244, 0x248,
    0x24c, 0x250, 0x254, 0x2f8, 0x2fc, 0x300, 0x304, 0x308, 0x30c, 0x310, 0x314,
];

const BLOCK_011FFA30: u32 = 0x011f_fa30;

const BLOCK_011FF9D8: u32 = 0x011f_f9d8;

const STORES_00B97C10: [(u32, u32); 27] = [
    (0x011f_fa94, 5),
    (0x011f_fa90, 5),
    (0x011f_fa7c, 7),
    (0x011f_fa80, 7),
    (0x011f_fb04, 10),
    (0x011f_fb08, 10),
    (0x011f_fb0c, 10),
    (0x011f_fb10, 0xb),
    (0x011f_fb14, 0xb),
    (0x011f_fb18, 0xb),
    (0x011f_fa4c, 0),
    (0x011f_fa68, 1),
    (0x011f_fa8c, 2),
    (0x011f_fd3c, 3),
    (0x011f_fa6c, 4),
    (0x011f_fa9c, 6),
    (0x011f_fcdc, 8),
    (0x011f_fb00, 9),
    (0x011f_fb1c, 0xc),
    (0x011f_fce8, 0xd),
    (0x011f_fc90, 0xf),
    (0x011f_fcd0, 0x10),
    (0x011f_fd28, 0x11),
    (0x011f_fd2c, 0x11),
    (0x011f_fd30, 0x11),
    (0x011f_fa50, 0x12),
    (0x011f_fa88, 0x13),
];

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const TLS_WORD_2B4: u32 = 0x2b4;

const SCISSOR_LOCK_011FFA10: u32 = 0x011f_fa10;

const DEVICE_HOLDER_011F4748: u32 = 0x011f_4748;

const DEVICE_SET_SCISSOR_RECT: u32 = 0x12c;

// Typed from 00b97900
pub fn render_chain(e: &mut Engine, this: Ptr, word: u32, source: Ptr, destination: Ptr) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_WORD_2B4);
    e.mem.set_u32(tls + TLS_WORD_2B4, 0x27);
    typed_call!(
        FAMILY,
        0x00b8_b3f0,
        crate::shader::image_space::count_active(e, crate::word_as(base))
    );
    let last = e.mem.u32(base + 0x1ec);
    let first_word = e.mem.u32(destination.addr());
    e.mem.set_u32(base, first_word);
    if last == 0xffff_ffff {
        let target = e.mem.u32(destination.addr());
        let from = e.mem.u32(source.addr());
        typed_call!(
            FAMILY,
            0x00b9_7550,
            crate::shader::image_manager::render_indexed(
                e,
                crate::word_as(base),
                0x22,
                crate::word_as(word),
                crate::word_as(from),
                crate::word_as(target),
                0,
                1
            )
        );
        e.mem.set_u32(tls + TLS_WORD_2B4, saved);
        return;
    }
    let mut from = e.mem.u32(source.addr());
    let mode = e.mem.i32(base + 0x1e8);
    let mut borrowed = 0u32;
    let mut target;
    if mode == 1 {
        target = e.mem.u32(destination.addr());
    } else {
        target = e.mem.u32(base + 0x318);
        if mode > 2 {
            let manager = e.mem.u32(TEXTURE_MANAGER_011F91A8);
            borrowed = typed_call!(
                FAMILY,
                0x00b6_e110,
                crate::shader::texture_lists::by_kind(
                    e,
                    crate::word_as(manager),
                    crate::word_as(word),
                    3,
                    0,
                    0,
                    0
                )
            );
        }
    }
    let mut rendered = 0u32;
    let mut index = 0i32;
    if e.mem.i32(base + 0x1ec) >= index {
        loop {
            if rendered == 1 && borrowed != 0 {
                target = borrowed;
            }
            if index == e.mem.i32(base + 0x1ec) {
                target = e.mem.u32(destination.addr());
            }
            let effects = e.mem.u32(base + 8);
            let effect = e
                .mem
                .u32(effects.wrapping_add((index.cast_unsigned()).wrapping_mul(4)));
            if effect != 0 && e.vcall(effect, 0x18, &[]).u8() != 0 {
                typed_call!(
                    FAMILY,
                    0x00b9_7550,
                    crate::shader::image_manager::render_indexed(
                        e,
                        crate::word_as(base),
                        crate::word_as(index.cast_unsigned()),
                        crate::word_as(word),
                        crate::word_as(from),
                        crate::word_as(target),
                        0,
                        1
                    )
                );
                rendered = rendered.wrapping_add(1);
                std::mem::swap(&mut from, &mut target);
            }
            index += 1;
            if index > e.mem.i32(base + 0x1ec) {
                break;
            }
        }
    }
    if borrowed != 0 {
        let manager = e.mem.u32(TEXTURE_MANAGER_011F91A8);
        typed_call!(
            FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(borrowed)
            )
        );
    }
    e.mem.set_u32(tls + TLS_WORD_2B4, saved);
}

// Typed from 00b97a80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let at = |offset: u32| base.wrapping_add(offset);
    e.mem.set_u16(at(0xc), 0x74);
    e.mem.set_u32(at(4), VTABLE_010B9D24);
    e.mem.set_u16(at(0x12), 1);
    e.mem.set_u16(at(0xe), 0);
    e.mem.set_u16(at(0x10), 0);
    let block = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, 0x1d0)
    )
    .addr();
    e.mem.set_u32(at(8), block);
    e.mem.set_u32(at(4), VTABLE_010B8004);
    e.mem.set_u32(at(0xac), 0);
    e.mem.set_u32(at(0xb0), 0);
    e.mem.set_u8(at(0x1e4), 0);
    e.mem.set_u32(at(0x1ec), 0xffff_ffff);
    e.mem.set_u32(at(0x1f0), 0);
    e.mem.set_u32(at(0x1f4), 0);
    e.mem.set_u32(at(0x1f8), 0);
    e.mem.set_u8(at(0x1fc), 0);
    e.mem.set_u32(at(0x200), 0);
    e.mem.set_u8(at(0x204), 0);
    e.mem.set_u8(at(0x205), 0);
    e.mem.set_u8(at(0x206), 0);
    e.mem.set_u32(at(0x208), 0);
    e.mem.set_u32(at(0x20c), 0);
    e.mem.set_u32(at(0x210), 0);
    let zero = x87_store32(0.0);
    for offset in ZERO_FLOATS_00B97A80 {
        e.mem.set_u32(at(offset), zero);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(at(0x14)), 0, 0x98)
    );
    typed_call!(
        FAMILY,
        0x00b9_77d0,
        crate::shader::image_manager::initialize(e, crate::word_as(this))
    );
    this
}

// Typed from 00b97c10
pub fn initialize(e: &mut Engine) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(BLOCK_011FFA30), 0xffff_ffff, 0x3fc)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(BLOCK_011FF9D8), 0, 0x54)
    );
    for (word, value) in STORES_00B97C10 {
        e.set_global(word, value);
    }
}

// Typed from 00b97d20
pub fn scissor(e: &mut Engine, left: u32, top: u32, right: u32, bottom: u32, lock: i32) {
    if e.mem.u32(SCISSOR_LOCK_011FFA10) == 0 {
        e.with_stack(0x10, |e, rect| {
            let rect = rect.addr();
            e.mem.set_u32(rect, left);
            e.mem.set_u32(rect + 4, top);
            e.mem.set_u32(rect + 8, right);
            e.mem.set_u32(rect + 0xc, bottom);
            let holder = e.mem.u32(DEVICE_HOLDER_011F4748);
            let device = e.mem.u32(holder.wrapping_add(0x288));
            e.vcall(device, DEVICE_SET_SCISSOR_RECT, &[rect]);
        });
    }
    let count = e
        .mem
        .u32(SCISSOR_LOCK_011FFA10)
        .wrapping_add(lock.cast_unsigned());
    e.mem.set_u32(SCISSOR_LOCK_011FFA10, count);
}
