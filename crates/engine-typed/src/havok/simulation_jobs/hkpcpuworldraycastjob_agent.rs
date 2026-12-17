use engine_core::prelude::*;
const ONE: u32 = 0x3f80_0000;

fn into_transform_frame(e: &Engine, matrix: u32, point: Vec4) -> Vec4 {
    let rows = [
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
    ];
    let translation = load_vec(e, matrix + 0x30);
    let v: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let by_y = [rows[0][1], rows[1][1], rows[2][1], rows[2][3]];
    let by_x = [rows[0][0], rows[1][0], rows[2][0], rows[2][1]];
    let by_z = [rows[0][2], rows[1][2], rows[2][2], rows[2][3]];
    std::array::from_fn(|lane| (by_y[lane] * v[1] + by_x[lane] * v[0]) + by_z[lane] * v[2])
}

fn store_words(e: &mut Engine, addr: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}

type Vec4 = [f32; 4];

// Typed from 00df8aa0
pub fn a_null_object_only_clears_the_output_byte(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    hit: Ptr,
) -> Ptr {
    let (this, hit) = (this.addr(), hit.addr());
    e.mem.set_u8(out.addr(), 0);
    let object = e.mem.u32(hit);
    if object == 0 {
        return out;
    }
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        let cell = f + 0x13;
        let filter = e.mem.u32(this + 0x10) + 0x14;
        let ray = e.mem.u32(this + 0x20);
        let verdict = e.vcall(filter, 4, &args![cell, ray, hit]).u32();
        if e.mem.u8(verdict) == 0 {
            return;
        }
        let matrix = e.mem.u32(hit + 8);
        let current = x87_quiet_bits(e.mem.u32(this + 0x14));
        let start = into_transform_frame(e, matrix, load_vec(e, ray));
        store_vec(e, this + 0x30, start);
        e.mem.set_u32(f + 0x30, current);
        let end = into_transform_frame(e, matrix, load_vec(e, ray + 0x10));
        e.mem.set_u32(f + 0x34, 0xffff_ffff);
        e.mem.set_u32(f + 0x40, 0xffff_ffff);
        store_vec(e, this + 0x40, end);
        e.mem.set_u32(f + 0x60, 0);
        let collector = e.mem.u32(this + 0x60);
        if collector != 0 {
            e.vcall(object, 0x24, &args![this + 0x30, hit, collector]);
            let owner = e.mem.u32(this + 0x1c);
            let count = e.mem.u32(collector + 0x14);
            e.mem.set_u32(owner + 0x38, count);
            let fraction = e.mem.u32(collector + 4);
            store_words(e, this + 0x70, [fraction; 4]);
            return;
        }
        e.vcall(object, 0x20, &args![cell, this + 0x30, f + 0x20]);
        let found = e.mem.u8(cell);
        e.mem.set_u8(out.addr(), found);
        if found == 0 {
            return;
        }
        let owner = e.mem.u32(this + 0x1c);
        let count = e.mem.i32(owner + 0x38);
        let capacity = e.mem.i32(owner + 0x34);
        let base = e.mem.u32(this + 0x24);
        let (slot, limit) = if count < capacity {
            let slot = e.mem.u32(this + 0x28);
            e.mem.set_i32(owner + 0x38, count.wrapping_add(1));
            e.mem
                .set_u32(this + 0x28, e.mem.u32(this + 0x28).wrapping_add(0x60));
            (slot, ONE)
        } else {
            let mut greatest = base;
            let mut next = base.wrapping_add(0x60);
            for _ in 1..count {
                if e.mem.f32(greatest + 0x10) < e.mem.f32(next + 0x10) {
                    greatest = next;
                }
                next = next.wrapping_add(0x60);
            }
            if e.mem.f32(greatest + 0x10) > e.mem.f32(f + 0x30) {
                (greatest, x87_quiet_bits(e.mem.u32(greatest + 0x10)))
            } else {
                return;
            }
        };
        e.mem.set_u32(f + 0x18, limit);
        e.mem.set_u32(f + 0x14, slot);
        if slot == 0 {
            return;
        }
        let normal = load_vec(e, f + 0x20);
        let rows = [
            load_vec(e, matrix),
            load_vec(e, matrix + 0x10),
            load_vec(e, matrix + 0x20),
        ];
        let rotated: Vec4 = std::array::from_fn(|lane| {
            (normal[1] * rows[1][lane] + normal[0] * rows[0][lane]) + normal[2] * rows[2][lane]
        });
        store_vec(e, f + 0x20, rotated);
        for offset in 0..0x18 {
            let word = e.mem.u32(f + 0x20 + 4 * offset);
            e.mem.set_u32(slot + 4 * offset, word);
        }
        e.mem.set_u32(slot + 0x50, hit);
        let owner = e.mem.u32(this + 0x1c);
        if e.mem.u8(owner + 0x3d) != 0 {
            e.mem.set_u32(f + 0x30, 0);
        }
        let chosen = if e.mem.i32(owner + 0x34) == 1 {
            e.mem.u32(f + 0x30)
        } else {
            e.mem.u32(f + 0x18)
        };
        let limit = x87_quiet_bits(x87_quiet_bits(chosen));
        e.mem.set_u32(f + 0x18, limit);
        e.mem.set_u32(this + 0x14, limit);
        e.mem.set_u8(this + 0x18, 1);
        store_words(e, this + 0x70, [limit; 4]);
    });
    out
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
