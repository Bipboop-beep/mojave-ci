//! Image-space modifier tracks. Each track keeps its count, key pointer and interpolator in separate arrays.
use super::{fields, file_records, lifecycle, methods, region, tesform, FAMILY};
use crate::{animation, crt, dispatch, draw_f, extra_data};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;

#[derive(Clone, Copy)]
struct Track {
    count: u32,
    keys: u32,
    interpolator: u32,
    tag: u32,
    color: bool,
}
impl Track {
    const fn named(count: u32, keys: u32, interpolator: u32, tag: &[u8; 4], color: bool) -> Self {
        Self {
            count,
            keys,
            interpolator,
            tag: u32::from_le_bytes(*tag),
            color,
        }
    }
    fn pair(index: u32) -> Self {
        Self {
            count: 0x28 + index * 4,
            keys: 0x654 + index * 4,
            interpolator: 0x114 + index * 0x18,
            tag: 0x4441_4900 | (index / 2) | ((index % 2) << 6),
            color: false,
        }
    }
    fn stride(self) -> u32 {
        if self.color {
            20
        } else {
            8
        }
    }
    fn pairs() -> impl DoubleEndedIterator<Item = Self> {
        (0..42).map(Self::pair)
    }
}
const NAMED: [Track; 13] = [
    Track::named(0xd4, 0x6fc, 0x504, b"BNAM", false),
    Track::named(0xd8, 0x700, 0x51c, b"VNAM", false),
    Track::named(0xd0, 0x704, 0x534, b"TNAM", true),
    Track::named(0x10c, 0x708, 0x558, b"NAM3", true),
    Track::named(0xdc, 0x70c, 0x57c, b"RNAM", false),
    Track::named(0xe0, 0x710, 0x594, b"SNAM", false),
    Track::named(0xe4, 0x714, 0x5ac, b"UNAM", false),
    Track::named(0x104, 0x718, 0x5c4, b"NAM1", false),
    Track::named(0x108, 0x71c, 0x5dc, b"NAM2", false),
    Track::named(0xf4, 0x720, 0x5f4, b"WNAM", false),
    Track::named(0xf8, 0x724, 0x60c, b"XNAM", false),
    Track::named(0xfc, 0x728, 0x624, b"YNAM", false),
    Track::named(0x110, 0x72c, 0x63c, b"NAM4", false),
];

fn swap(e: &mut Engine, word: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x0040_1080,
        crt::game_wrappers::swap_word_in_place(e, word, 0u32)
    );
}
// Typed from 00531490
pub fn endian(e: &mut Engine, data: Ptr) {
    for offset in (4..=0xac).step_by(4).chain([
        0xb4, 0xb8, 0xb0, 0xec, 0xbc, 0xc0, 0xc4, 0xe4, 0xe8, 0xcc, 0xd0, 0xd4, 0xd8, 0xdc, 0xf0,
    ]) {
        swap(e, data.byte_add(offset));
    }
}

// Typed from 0052ed90
pub fn flush(e: &mut Engine, form: Ptr) {
    let base = form.addr();
    for track in Track::pairs().chain(NAMED) {
        let interpolator = base + track.interpolator;
        let count = e.vcall(interpolator, 0xe0, &args![0u32]).u32();
        e.mem.set_u32(base + track.count, count);
        let keys = e.vcall(interpolator, 0xec, &args![0u32]).u32();
        e.mem.set_u32(base + track.keys, keys);
    }
}

fn saving_swaps(e: &mut Engine) -> bool {
    typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0
}
fn add_data(e: &mut Engine, tag: u32, data: Ptr, size: u32) {
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, tag, data.addr(), size)
    );
}
fn save_track(e: &mut Engine, base: u32, track: Track) {
    let bytes = track.stride().wrapping_mul(e.mem.u32(base + track.count)) & !3;
    let copy = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes));
    let keys = Ptr::new(e.mem.u32(base + track.keys));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, copy, keys, bytes)
    );
    if saving_swaps(e) {
        for offset in (0..bytes).step_by(4) {
            swap(e, copy.byte_add(offset));
        }
    }
    add_data(e, track.tag, copy, bytes);
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, copy)
    );
}
// Typed from 0052f250
pub fn save_modifier(e: &mut Engine, form: Ptr) {
    let base = form.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(FAMILY, 0x0052_ed90, flush(e, form));
    let data = form.byte_add(0x20);
    if saving_swaps(e) {
        typed_call!(FAMILY, 0x0053_1490, endian(e, data));
    }
    add_data(e, u32::from_le_bytes(*b"DNAM"), data, 0xf4);
    if saving_swaps(e) {
        typed_call!(FAMILY, 0x0053_1490, endian(e, data));
    }
    for track in NAMED.into_iter().chain(Track::pairs()) {
        save_track(e, base, track);
    }
    for (offset, tag) in [(0x1c, b"RDSD"), (0x18, b"RDSI")] {
        let sound = e.mem.u32(base + offset);
        if sound != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            typed_call!(
                FAMILY,
                0x0048_5910,
                tesform::add_chunk_word(e, u32::from_le_bytes(*tag), id)
            );
        }
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 0052d260
pub fn clear_keys(e: &mut Engine, form: Ptr) {
    for track in Track::pairs()
        .chain(NAMED.into_iter().filter(|t| t.color))
        .chain(NAMED.into_iter().filter(|t| !t.color))
    {
        let part = form.byte_add(track.interpolator);
        if track.color {
            typed_call!(
                dispatch::FAMILY,
                0x0052_d3b0,
                dispatch::forward::tesimagespacemodifier_forward_to_member_pointer_assign(
                    e, part, 0u32
                )
            );
        } else {
            typed_call!(
                dispatch::FAMILY,
                0x007f_c2b0,
                dispatch::forward::forenderedmenu_forward_to_member_pointer_set(e, part, 0u32)
            );
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, form.addr())
    );
    e.mem.set_u32(form.addr() + 0x1c, 0);
    e.mem.set_u32(form.addr() + 0x18, 0);
}

// Typed from 0052bbd0
pub fn destroy_modifier(e: &mut Engine, form: Ptr) {
    e.mem.set_u32(form.addr(), 0x0102_d97c);
    typed_call!(FAMILY, 0x0052_d260, clear_keys(e, form));
    for track in NAMED.into_iter().rev() {
        let part = form.byte_add(track.interpolator);
        if track.color {
            typed_call!(
                FAMILY,
                0x0052_bb70,
                lifecycle::tesimagespacemodifier_destruct_2(e, part)
            );
        } else {
            typed_call!(
                FAMILY,
                0x0052_bb10,
                lifecycle::tesimagespacemodifier_destruct(e, part)
            );
        }
    }
    typed_call!(
        crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            form.byte_add(0x114),
            0x18u32,
            42i32,
            0x0052_bb10u32
        )
    );
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, form.addr()));
}

impl Track {
    fn allocate(self, e: &mut Engine, base: u32, count: u32) {
        let size = self.stride();
        let bytes = count.saturating_mul(size).saturating_add(4);
        let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes));
        let keys = if block.is_null() {
            0
        } else {
            e.mem.set_u32(block.addr(), count);
            let ctor = if self.color {
                0x0052_d160u32
            } else {
                0x0052_d200u32
            };
            let data = block.addr() + 4;
            e.call(0x00ec_782f, &args![data, size, count, ctor, 0x0052_d220u32]);
            data
        };
        e.mem.set_u32(base + self.keys, keys);
    }
    fn install(self, e: &mut Engine, base: u32, count: u32) {
        let keys = e.mem.u32(base + self.keys);
        let part = Ptr::new(base + self.interpolator);
        if self.color {
            typed_call!(FAMILY,0x0052_cff0,file_records::ni_color_interpolator_replace_keys(e,part,keys,count,1u32); inline);
        } else {
            typed_call!(FAMILY,0x0052_ce40,file_records::ni_float_interpolator_replace_keys(e,part,keys,count,1u32); inline);
        }
    }
    fn seed(self, e: &mut Engine, base: u32) {
        e.mem.set_u32(base + self.count, 2);
        self.allocate(e, base, 2);
        for index in 0..2 {
            let time = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0118_aba0 + index * 4)));
            let key = |e: &Engine| Ptr::new(e.mem.u32(base + self.keys) + index * self.stride());
            let at = key(e);
            typed_call!(
                FAMILY,
                0x0052_ce20,
                methods::tesimagespacemodifier_set(e, at, time)
            );
            if self.color {
                e.with_stack(16,|e,temp|{
             let color=typed_call!(extra_data::FAMILY,0x0041_4430,extra_data::records::color_new(e,temp.addr(),1.0f32,1.0f32,1.0f32,0.0f32));
             let at=key(e);
             typed_call!(FAMILY,0x0052_cfc0,file_records::tesimagespacemodifier_initialize_count(e,at,Ptr::new(color)); inline);
          });
            } else {
                let value = if self.interpolator < 0x504 {
                    let side = (self.tag >> 6) & 1;
                    f32::from_bits(x87_quiet_bits(e.mem.u32(0x0118_aba8 + side * 4)))
                } else {
                    0.0
                };
                let at = key(e);
                typed_call!(FAMILY, 0x004f_5d90, region::set_second_float(e, at, value));
            }
        }
        let count = e.mem.u32(base + self.count);
        self.install(e, base, count);
    }
}
// Typed from 0052bd40
pub fn initialize(e: &mut Engine, form: Ptr) {
    let base = form.addr();
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, form.byte_add(0x20), 0i32, 0xf4u32)
    );
    e.mem.set_u8(base + 0x20, 0);
    e.mem.set_f32(base + 0x24, 1.0);
    e.mem.set_u8(base + 0xe8, 0);
    let half = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_6248)));
    let (x, y) = e.with_stack(8, |e, point| {
        let pair = typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(e, point, half, half)
        );
        (e.mem.u32(pair.addr()), e.mem.u32(pair.addr() + 4))
    });
    e.mem.set_u32(base + 0xec, x);
    e.mem.set_u32(base + 0xf0, y);
    e.mem.set_u8(base + 0x100, 0);
    e.mem.set_u8(base + 0x101, 0);
    for track in Track::pairs()
        .chain(NAMED.into_iter().filter(|t| t.color))
        .chain(NAMED.into_iter().filter(|t| !t.color))
    {
        track.seed(e, base);
    }
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x18, 0);
}
// Typed from 0052b8f0
pub fn construct(e: &mut Engine, form: Ptr) -> Ptr {
    let base = form.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, 0x0102_d97c);
    typed_call!(
        FAMILY,
        0x0052_bad0,
        methods::tesimagespacemodifier_get_offset(e, form.byte_add(0x20))
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x114, 0x18u32, 42u32, 0x0052_baf0u32, 0x0052_bb10u32],
    );
    for track in NAMED {
        let part = form.byte_add(track.interpolator);
        if track.color {
            typed_call!(
                animation::FAMILY,
                0x00a3_bd10,
                animation::color_interp::construct(e, part, Ptr::NULL)
            );
        } else {
            typed_call!(
                animation::FAMILY,
                0x00a3_c340,
                animation::float_interpolator::construct_with_data(e, part, Ptr::NULL)
            );
        }
    }
    e.call(0x004f_15a0, &args![form, 0x54u32]);
    typed_call!(FAMILY, 0x0052_bd40, initialize(e, form));
    if base == 0x011c_9750 {
        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, base));
    }
    form
}

fn cast_modifier(e: &mut Engine, other: Ptr) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0u32, 0x0118_3028u32, 0x0118_62b8u32, 0u32)
    )
}
pub(super) fn copy_bytes(e: &mut Engine, to: u32, from: u32, size: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), size)
    );
}
// Typed from 00530160
pub fn copy_modifier(e: &mut Engine, form: Ptr, other: Ptr) {
    let source = cast_modifier(e, other);
    if source == 0 {
        return;
    }
    let base = form.addr();
    typed_call!(FAMILY, 0x0052_ed90, flush(e, Ptr::new(source)));
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source)
    );
    e.vcall(base, 0x18, &[]);
    for offset in [0x1c, 0x18] {
        let sound = e.mem.u32(source + offset);
        e.mem.set_u32(base + offset, sound);
    }
    copy_bytes(e, base + 0x20, source + 0x20, 0xf4);
    for track in NAMED.into_iter().chain(Track::pairs()) {
        let count = e.mem.u32(base + track.count);
        track.allocate(e, base, count);
        let dst = e.mem.u32(base + track.keys);
        let src = e.mem.u32(source + track.keys);
        copy_bytes(e, dst, src, count.wrapping_mul(track.stride()));
        track.install(e, base, count);
    }
}
fn unequal(e: &mut Engine, a: u32, b: u32, bytes: u32) -> bool {
    typed_call!(crt::FAMILY, 0x00ec_4835, crt::mem::memcmp(e, a, b, bytes)) != 0
}
// Typed from 005310b0
pub fn differs(e: &mut Engine, form: Ptr, other: Ptr) -> bool {
    let source = cast_modifier(e, other);
    if source == 0 {
        return true;
    }
    let base = form.addr();
    typed_call!(FAMILY, 0x0052_ed90, flush(e, form));
    typed_call!(FAMILY, 0x0052_ed90, flush(e, Ptr::new(source)));
    for offset in [0x1c, 0x18] {
        if e.mem.u32(base + offset) != e.mem.u32(source + offset) {
            return true;
        }
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, source)
    ) != 0
        || unequal(e, base + 0x20, source + 0x20, 0xf4)
    {
        return true;
    }
    NAMED.into_iter().chain(Track::pairs()).any(|track| {
        let bytes = e.mem.u32(base + track.count).wrapping_mul(track.stride());
        let mine = e.mem.u32(base + track.keys);
        let theirs = e.mem.u32(source + track.keys);
        unequal(e, mine, theirs, bytes)
    })
}

use super::record_loaders::{convert_endian, read_sized, size_of_chunk};
fn load_track(e: &mut Engine, base: u32, file: Ptr, track: Track) {
    let count = e.mem.u32(base + track.count);
    track.allocate(e, base, count);
    let bytes = count.wrapping_mul(track.stride());
    let keys = Ptr::new(e.mem.u32(base + track.keys));
    read_sized(e, file, keys, bytes);
    if convert_endian(e, file) {
        let keys: Ptr = Ptr::new(e.mem.u32(base + track.keys));
        for offset in (0..bytes).step_by(4) {
            swap(e, keys.byte_add(offset));
        }
    }
    track.install(e, base, count);
}
// Typed from 0052d510
pub fn load_modifier(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    let kind = typed_call!(
        FAMILY,
        0x0047_2660,
        super::operations::tes_file_get_tes_form(e, file)
    );
    if kind.to_le_bytes()[0] != 0x54 {
        return false;
    }
    let base = form.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"EDID" => {
                let size = size_of_chunk(e, file);
                let name = e.mem.alloc(size.wrapping_add(15) & !15);
                read_sized(e, file, Ptr::new(name), 0x200);
                e.vcall(base, 0x134, &args![name]);
                e.mem.free(name);
            }
            b"OBND" => {
                e.vcall(base, 0xe0, &args![file]);
            }
            b"DNAM" => {
                let data = form.byte_add(0x20);
                read_sized(e, file, data, 0xf4);
                if convert_endian(e, file) {
                    typed_call!(FAMILY, 0x0053_1490, endian(e, data));
                }
            }
            b"RDSD" | b"RDSI" => {
                let offset = if tag == u32::from_le_bytes(*b"RDSD") {
                    0x1c
                } else {
                    0x18
                };
                let sound = e.with_stack(4, |e, word| {
                    typed_call!(
                        FAMILY,
                        0x0047_27f0,
                        super::operations::tes_file_get_chunk_data(e, file, word)
                    );
                    e.mem.u32(word.addr())
                });
                e.mem.set_u32(base + offset, sound);
            }
            _ if tag & 0xffff_ff00 == 0x4441_4900 => {
                let index = (tag & 63) * 2 + ((tag >> 6) & 3);
                load_track(e, base, file, Track::pair(index));
            }
            _ => {
                if let Some(track) = NAMED.into_iter().find(|t| t.tag == tag) {
                    load_track(e, base, file, track);
                }
            }
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_2040, save_weather_modifiers(Ptr)),
        entry!(0x0052_b8f0,construct(Ptr)->Ptr),
        entry!(0x0052_bbd0, destroy_modifier(Ptr)),
        entry!(0x0052_bd40, initialize(Ptr)),
        entry!(0x0052_d260, clear_keys(Ptr)),
        entry!(0x0052_d510,load_modifier(Ptr,Ptr)->bool),
        entry!(0x0052_ed90, flush(Ptr)),
        entry!(0x0052_f250, save_modifier(Ptr)),
        entry!(0x0053_0160, copy_modifier(Ptr, Ptr)),
        entry!(0x0053_10b0,differs(Ptr,Ptr)->bool),
        entry!(0x0053_1490, endian(Ptr)),
    ]
}

// Typed from 00582040
/// Preserve the slot index in each weather modifier's IAD tag, including gaps.
pub fn save_weather_modifiers(e: &mut Engine, owner: Ptr) {
    for slot in 0..6 {
        let modifier = e.mem.u32(owner.byte_add(4 + 4 * slot).addr());
        if modifier != 0 {
            let id = super::record_loaders::location_id(e, modifier);
            typed_call!(
                FAMILY,
                0x0048_5910,
                tesform::add_chunk_word(e, 0x4441_4900u32 + slot, id)
            );
        }
    }
}
