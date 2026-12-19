//! BSShaderProperty render pass arrays. The array tracks both the live element count
//! and the number of passes consumed by the current draw.
use super::{layout::NiTArray, FAMILY};
use crate::varargs::{ArgumentWords, Arguments, Call};
use engine_core::{pass_check, prelude::*};

const ARRAY_VTABLE: u32 = 0x010b_8480;
const MANAGER: u32 = 0x011f_6238;

fn allocate(e: &mut Engine, bytes: u32) -> u32 {
    e.call(0x00aa_3e40, &args![MANAGER, bytes]).u32()
}
fn free(e: &mut Engine, block: u32) {
    e.call(0x00aa_4060, &args![MANAGER, block]);
}
fn clear_lights(e: &mut Engine, pass: u32, lights: u32) {
    if lights != 0 {
        free(e, lights);
        e.mem.set_u32(pass + 0xc, 0);
    }
}

// Typed from 00ba8b80
pub fn init_storage(e: &mut Engine, this: Ptr, capacity: u16, grow: u16) -> Ptr {
    let array = this.cast::<NiTArray>();
    e.set(array, NiTArray::m_usGrowBy, grow);
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.set(array, NiTArray::m_usMaxSize, capacity);
    e.set(array, NiTArray::m_usSize, 0);
    e.set(array, NiTArray::m_usESize, 0);
    let items = if capacity == 0 {
        0
    } else {
        allocate(e, 4 * u32::from(capacity))
    };
    e.set(array, NiTArray::m_pBase, items);
    this
}

// Typed from 00ba8c00
pub fn allocate_lights(e: &mut Engine, pass: Ptr, count: u32) {
    let items = allocate(e, 4 * u32::from(super::low8(count)));
    e.mem.set_u32(pass.addr() + 0xc, items);
}

// Typed from 00ba8c30
pub fn free_lights(e: &mut Engine, pass: Ptr) {
    let lights = e.mem.u32(pass.addr() + 0xc);
    clear_lights(e, pass.addr(), lights);
}

// Typed from 00ba8cd0
pub fn destroy_pass(e: &mut Engine, pass: Ptr) {
    let base = pass.addr();
    e.mem.set_u16(base + 4, 0);
    let lights = e.mem.u32(base + 0xc);
    clear_lights(e, base, lights);
    e.mem.set_u8(base + 0xb, 0);
}

// Typed from 00ba8d30
pub fn resize_pass_list(e: &mut Engine, this: Ptr, size: u32) {
    let array = this.cast::<NiTArray>();
    if size == u32::from(e.get(array, NiTArray::m_usMaxSize)) {
        return;
    }
    let capacity = crate::word_as::<u16>(size);
    if size < u32::from(e.get(array, NiTArray::m_usSize)) {
        let mut index = capacity;
        loop {
            let slot = e
                .get(array, NiTArray::m_pBase)
                .wrapping_add(u32::from(index) * 4);
            if e.mem.u32(slot) != 0 {
                e.mem.set_u32(slot, 0);
                let count = e.get(array, NiTArray::m_usESize);
                e.set(array, NiTArray::m_usESize, count.wrapping_sub(1));
            }
            index += 1;
            if index >= e.get(array, NiTArray::m_usSize) {
                break;
            }
        }
        e.set(array, NiTArray::m_usSize, capacity);
    }
    let old = e.get(array, NiTArray::m_pBase);
    e.set(array, NiTArray::m_usMaxSize, capacity);
    if size == 0 {
        e.set(array, NiTArray::m_pBase, 0);
    } else {
        let items = allocate(e, 4 * u32::from(capacity));
        e.set(array, NiTArray::m_pBase, items);
        let mut i = 0;
        while i < e.get(array, NiTArray::m_usSize) {
            let base = e.get(array, NiTArray::m_pBase);
            let offset = u32::from(i) * 4;
            let pass = e.mem.u32(old.wrapping_add(offset));
            e.mem.set_u32(base.wrapping_add(offset), pass);
            i += 1;
        }
        let mut i = e.get(array, NiTArray::m_usSize);
        while i < e.get(array, NiTArray::m_usMaxSize) {
            let base = e.get(array, NiTArray::m_pBase);
            e.mem.set_u32(base.wrapping_add(4 * u32::from(i)), 0);
            i += 1;
        }
    }
    free(e, old);
}

// Typed from 00ba8e20
pub fn delete_storage(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let items = e.get(this.cast::<NiTArray>(), NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    free(e, items);
    if flags & 1 != 0 {
        free(e, this.addr());
    }
    this
}

// Typed from 00ba94b0
pub fn construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ba_8b80,
        init_storage(e, this, crate::word_as::<u16>(size), 3u16)
    );
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, 0);
    typed_call!(FAMILY, 0x00ba_8d30, resize_pass_list(e, this, size));
    this
}

// Typed from 00ba9520
pub fn destroy(e: &mut Engine, this: Ptr) {
    let array = this.cast::<NiTArray>();
    let mut index = 0;
    while index < u32::from(e.get(array, NiTArray::m_usESize)) {
        let base = e.get(array, NiTArray::m_pBase);
        let pass = e.mem.u32(base.wrapping_add(index * 4));
        if pass != 0 {
            let lights = e.mem.u32(pass + 0xc);
            e.mem.set_u16(pass + 4, 0);
            clear_lights(e, pass, lights);
            e.mem.set_u8(pass + 0xb, 0);
            free(e, pass);
        }
        index += 1;
    }
    let base = e.get(array, NiTArray::m_pBase);
    e.mem.set_u32(this.addr() + 0x10, 0x00ff_dead);
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    free(e, base);
}

pub(super) fn new_list(e: &mut Engine, size: u32) -> u32 {
    let block = allocate(e, 0x14);
    if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00ba_94b0, construct(e, Ptr::new(block), size)).addr()
    }
}
fn ensure_list(e: &mut Engine, slot: u32, size: u32) {
    if e.mem.u32(slot) == 0 {
        let list = new_list(e, size);
        e.mem.set_u32(slot, list);
    }
}

// Typed from 00ba9660
pub fn ensure_depth_map(e: &mut Engine, this: Ptr, size: u32) {
    ensure_list(e, this.addr().wrapping_add(0x40), size);
}

// Typed from 00ba96d0
pub fn ensure_local_map(e: &mut Engine, this: Ptr, size: u32) {
    ensure_list(e, this.addr().wrapping_add(0x48), size);
}

// Typed from 00ba9740
pub fn ensure_const_alpha(e: &mut Engine, this: Ptr, size: u32) {
    ensure_list(e, this.addr().wrapping_add(0x44), size);
}

// Typed from 00ba97b0
pub fn ensure_water_fog(e: &mut Engine, this: Ptr, size: u32) {
    ensure_list(e, this.addr().wrapping_add(0x50), size);
}

// Typed from 00ba9820
pub fn ensure_silhouette(e: &mut Engine, this: Ptr, size: u32) {
    ensure_list(e, this.addr().wrapping_add(0x54), size);
}

// Typed from 00baa000
pub fn free_lists(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0x38, 0);
    for offset in [0x3c, 0x40, 0x48, 0x4c, 0x44, 0x50, 0x54] {
        let slot = this.addr().wrapping_add(offset);
        let list = e.mem.u32(slot);
        if list != 0 {
            typed_call!(FAMILY, 0x00ba_9520, destroy(e, Ptr::new(list)));
            free(e, list);
            e.mem.set_u32(slot, 0);
        }
    }
}

fn write_lights(e: &mut Engine, pass: u32, count: u8, lights: &[u32]) {
    for i in 0..u32::from(count) {
        let light = lights[i as usize];
        let items = e.mem.u32(pass + 12);
        e.mem.set_u32(items.wrapping_add(4 * i), light);
    }
}

// Typed from 00ba8c50
pub fn set_lights(e: &mut Engine, this: Ptr, count: u8, lights: impl ArgumentWords) {
    let pass = this.addr();
    if count > e.mem.u8(pass + 10) {
        let old = e.mem.u32(pass + 12);
        clear_lights(e, pass, old);
        let items = allocate(e, 4 * u32::from(count));
        e.mem.set_u32(pass + 12, items);
        e.mem.set_u8(pass + 10, count);
    }
    e.mem.set_u8(pass + 9, count);
    write_lights(e, pass, count, lights.words());
}

// Typed from 00ba8ec0
pub fn construct_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    kind: u16,
    first: u8,
    count: u8,
    lights: impl ArgumentWords,
) -> Ptr {
    let pass = this.addr();
    e.mem.set_u32(pass, geometry);
    e.mem.set_u16(pass + 4, kind);
    e.mem.set_u8(pass + 9, count);
    e.mem.set_u8(pass + 10, 0);
    e.mem.set_u8(pass + 7, first);
    e.mem.set_u8(pass + 8, 0);
    e.mem.set_u32(pass + 12, 0);
    e.mem.set_u8(pass + 6, 0);
    if count != 0 {
        let items = allocate(e, 4 * u32::from(count));
        e.mem.set_u32(pass + 12, items);
        e.mem.set_u8(pass + 10, count);
        write_lights(e, pass, count, lights.words());
    }
    e.mem.set_u8(pass + 11, 0);
    this
}

// Typed from 00ba9ee0
#[allow(clippy::too_many_arguments)]
pub fn add(
    e: &mut Engine,
    list: u32,
    geometry: u32,
    kind: u32,
    first: u32,
    count: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    pass_check::check(e, list, "at RenderPassArray::Add", 0);
    let in_use = e.mem.u32(list + 16);
    let kind = crate::word_as::<u16>(kind);
    let first = super::low8(first);
    let count = super::low8(count);
    let lights = Call([a, b, c, d]);
    if in_use < u32::from(e.mem.u16(list + 12)) {
        let base = e.mem.u32(list + 4);
        let pass = e.mem.u32(base.wrapping_add(4 * in_use));
        assert_ne!(pass,0,"pass check: RenderPassArray::Add reuses slot {in_use} (below m_usESize) of {list:08x} but the slot is null; {}",pass_check::describe(e,list));
        typed_call!(
            FAMILY,
            0x00ba_8c50,
            set_lights(e, Ptr::new(pass), count, lights)
        );
        e.mem.set_u16(pass + 4, kind);
        e.mem.set_u8(pass + 7, first);
        e.mem.set_u32(pass, geometry);
        e.mem.set_u8(pass + 8, 0);
        e.mem.set_u8(pass + 6, 0);
        e.mem.set_u8(pass + 11, 0);
    } else {
        let block = allocate(e, 16);
        let pass = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00ba_8ec0,
                construct_pass(e, Ptr::new(block), geometry, kind, first, count, lights)
            )
            .addr()
        };
        let used = u32::from(e.mem.u16(list + 10));
        if used >= u32::from(e.mem.u16(list + 8)) {
            let grow = u32::from(e.mem.u16(list + 14));
            typed_call!(
                FAMILY,
                0x00ba_8d30,
                resize_pass_list(e, Ptr::new(list), grow + used)
            );
        }
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), pass);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(e, Ptr::new(list), used, item)
            );
        });
    }
    let next = e.mem.u32(list + 16).wrapping_add(1);
    e.mem.set_u32(list + 16, next);
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ba_8c50, set_lights(Ptr, u8, Arguments)),
        entry!(0x00ba_8ec0, construct_pass(Ptr, u32, u16, u8, u8, Arguments) -> Ptr),
        entry!(
            0x00ba_9ee0,
            add(u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00ba_8b80,init_storage(Ptr,u16,u16)->Ptr),
        entry!(0x00ba_8c00, allocate_lights(Ptr, u32)),
        entry!(0x00ba_8c30, free_lights(Ptr)),
        entry!(0x00ba_8cd0, destroy_pass(Ptr)),
        entry!(0x00ba_8d30, resize_pass_list(Ptr, u32)),
        entry!(0x00ba_8e20, delete_storage(Ptr, u32) -> Ptr),
        entry!(0x00ba_94b0, construct(Ptr, u32) -> Ptr),
        entry!(0x00ba_9520, destroy(Ptr)),
        entry!(0x00ba_9660, ensure_depth_map(Ptr, u32)),
        entry!(0x00ba_96d0, ensure_local_map(Ptr, u32)),
        entry!(0x00ba_9740, ensure_const_alpha(Ptr, u32)),
        entry!(0x00ba_97b0, ensure_water_fog(Ptr, u32)),
        entry!(0x00ba_9820, ensure_silhouette(Ptr, u32)),
        entry!(0x00ba_a000, free_lists(Ptr)),
    ]
}
