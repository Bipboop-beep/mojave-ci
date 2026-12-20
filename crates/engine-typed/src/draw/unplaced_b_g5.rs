//! Native implementations of 6 Bink movie texture-tiling, quad-drawing, and movie-opening
//! functions from `unplaced-b` Group B5.

use engine_core::native_draw;
use engine_core::prelude::*;

// Overridable allocators / logger (must stay `e.call`, never `typed_call!`).
const DEBUG_PRINT: u32 = 0x005b_5e40;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

// Win32 and Bink import slots.
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const BINK_OPEN: u32 = 0x00fd_f3b8;

// Globals and constants.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const RENDERER_HOLDER: u32 = 0x011f_4748;
const RETRY_DYNAMIC: u32 = 0x0126_f0d0;
const MOVIE_MANAGER: u32 = 0x0126_fac4;
const SIZE_LIMIT_PRESENT: u32 = 0x0126_fad4;
const SIZE_LIMIT: u32 = 0x0126_fad8;
const SIZE_LIMIT_FALLBACK: u32 = 0x0120_2800;
const VIDEO_FOLDER: u32 = 0x010f_1ba8;
const OPEN_FAILED_FMT: u32 = 0x010f_1b88;

#[inline]
fn low_u8(v: u32) -> u8 {
    v.to_le_bytes()[0]
}

fn renderer_state(e: &Engine) -> u32 {
    let holder = e.mem.u32(RENDERER_HOLDER);
    e.mem.u32(holder.wrapping_add(0x8b8))
}

// Typed from 00ebf7d0
/// Creates and zero-clears a single `width` x `height` Direct3D texture tile for Bink movie playback.
pub fn create_bink_tile_texture(
    e: &mut Engine,
    device: u32,
    format: u32,
    _unused_3: u32,
    bytes_per_pixel: u32,
    width: u32,
    height: u32,
) -> u32 {
    e.with_stack(0xc, |e, locals| {
        let texture_slot = locals.addr();
        let rect = texture_slot.wrapping_add(4);
        e.mem.set_u32(texture_slot, 0);
        let tile = |usage: u32, pool: u32| native_draw::NewTexture {
            cube: false,
            width,
            height,
            levels: 1,
            usage,
            format,
            pool,
            shared: 0,
        };
        let created = native_draw::make_texture(e, device, tile(0x200, 0), texture_slot).i32();
        if created < 0 {
            let dynamic = e.mem.u8(RETRY_DYNAMIC) != 0;
            let usage = if dynamic { 0x200u32 } else { 0 };
            let pool = if dynamic { 0u32 } else { 1 };
            let retried =
                native_draw::make_texture(e, device, tile(usage, pool), texture_slot).i32();
            if retried < 0 {
                return e.mem.u32(texture_slot);
            }
        }
        let texture = e.mem.u32(texture_slot);
        if native_draw::lock_rect(e, texture, 0, rect, 0, 0).i32() < 0 {
            return e.mem.u32(texture_slot);
        }
        let pitch = e.mem.u32(rect);
        let mut row = e.mem.u32(rect.wrapping_add(4));
        let row_bytes = width.wrapping_mul(bytes_per_pixel);
        for _ in 0..height {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, row, 0, row_bytes)
            );
            row = row.wrapping_add(pitch);
        }
        let texture = e.mem.u32(texture_slot);
        native_draw::unlock_rect(e, texture, 0);
        e.mem.u32(texture_slot)
    })
}

// Typed from 00ebf8e0
/// Allocates and populates a tiled texture set covering `width` x `height` with `tile`-sized Direct3D textures.
pub fn create_bink_texture_set(
    e: &mut Engine,
    device: u32,
    width: u32,
    height: u32,
    bytes_per_pixel: u32,
    tile: u32,
    format: u32,
) -> u32 {
    let pitch = width.wrapping_mul(bytes_per_pixel).wrapping_add(0xf) & 0xffff_fff0;
    let extra_width = typed_call!(
        crate::dispatch::FAMILY,
        0x00eb_fc80,
        crate::dispatch::runtime_objects::get_limit(e, width % tile);
        inline
    );
    let extra_height = typed_call!(
        crate::dispatch::FAMILY,
        0x00eb_fc80,
        crate::dispatch::runtime_objects::get_limit(e, height % tile);
        inline
    );
    let across = width.wrapping_add(tile).wrapping_sub(1) / tile;
    let down = height.wrapping_add(tile).wrapping_sub(1) / tile;
    let count = across.wrapping_mul(down);
    let set = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, count.wrapping_mul(4).wrapping_add(0x48)],
        )
        .u32();
    if set == 0 {
        return 0;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, set, 0, 0x48)
    );
    e.mem
        .set_u32(set.wrapping_add(0x40), set.wrapping_add(0x48));
    e.mem.set_u32(set, device);
    e.mem.set_u32(set.wrapping_add(0x20), count);
    e.mem.set_u32(set.wrapping_add(0x1c), pitch);
    e.mem.set_u32(set.wrapping_add(0xc), width);
    e.mem.set_u32(set.wrapping_add(0x10), height);
    e.mem.set_u32(set.wrapping_add(8), bytes_per_pixel);
    e.mem.set_u32(set.wrapping_add(0x24), width / tile);
    e.mem.set_u32(set.wrapping_add(0x28), height / tile);
    e.mem.set_u32(set.wrapping_add(0x2c), extra_width);
    e.mem.set_u32(set.wrapping_add(0x30), extra_height);
    e.mem.set_u32(set.wrapping_add(0x34), width % tile);
    e.mem.set_u32(set.wrapping_add(0x38), height % tile);
    e.mem.set_u32(set.wrapping_add(0x3c), tile);
    e.mem.set_u32(set.wrapping_add(4), format);
    let mut slot = e.mem.u32(set.wrapping_add(0x40));
    let mut make = |e: &mut Engine, tile_width: u32, tile_height: u32| {
        let format = e.mem.u32(set.wrapping_add(4));
        let pitch = e.mem.u32(set.wrapping_add(0x1c));
        let bytes = e.mem.u32(set.wrapping_add(8));
        let texture = typed_call!(
            super::FAMILY,
            0x00eb_f7d0,
            create_bink_tile_texture(e, device, format, pitch, bytes, tile_width, tile_height)
        );
        e.mem.set_u32(slot, texture);
        slot = slot.wrapping_add(4);
    };
    let mut row = 0u32;
    while row < e.mem.u32(set.wrapping_add(0x28)) {
        let mut column = 0u32;
        while column < e.mem.u32(set.wrapping_add(0x24)) {
            let size = e.mem.u32(set.wrapping_add(0x3c));
            make(e, size, size);
            column += 1;
        }
        if e.mem.u32(set.wrapping_add(0x2c)) != 0 {
            let tile_width = e.mem.u32(set.wrapping_add(0x2c));
            let size = e.mem.u32(set.wrapping_add(0x3c));
            make(e, tile_width, size);
        }
        row += 1;
    }
    if e.mem.u32(set.wrapping_add(0x30)) != 0 {
        let mut column = 0u32;
        while column < e.mem.u32(set.wrapping_add(0x24)) {
            let size = e.mem.u32(set.wrapping_add(0x3c));
            let tile_height = e.mem.u32(set.wrapping_add(0x30));
            make(e, size, tile_height);
            column += 1;
        }
        if e.mem.u32(set.wrapping_add(0x2c)) != 0 {
            let tile_width = e.mem.u32(set.wrapping_add(0x2c));
            let tile_height = e.mem.u32(set.wrapping_add(0x30));
            make(e, tile_width, tile_height);
        }
    }
    let mut index = 0u32;
    while index < e.mem.u32(set.wrapping_add(0x20)) {
        let table = e.mem.u32(set.wrapping_add(0x40));
        if e.mem.u32(table.wrapping_add(4 * index)) == 0 {
            let mut release = 0u32;
            while release < e.mem.u32(set.wrapping_add(0x20)) {
                let table = e.mem.u32(set.wrapping_add(0x40));
                let texture = e.mem.u32(table.wrapping_add(4 * release));
                if texture != 0 {
                    native_draw::release(e, texture);
                    let table = e.mem.u32(set.wrapping_add(0x40));
                    e.mem.set_u32(table.wrapping_add(4 * release), 0);
                }
                release += 1;
            }
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, set]);
            return 0;
        }
        index += 1;
    }
    e.mem.set_u32(set.wrapping_add(0x18), 0);
    set
}

// Typed from 00ec0280
/// Draws a screen-space textured quad strip (`D3DPT_TRIANGLESTRIP`, 2 primitives) using fixed-function FVF `0x104`.
#[allow(clippy::too_many_arguments)]
pub fn draw_bink_quad(
    e: &mut Engine,
    device: u32,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    columns: i32,
    rows: i32,
) {
    let x_bits = x.to_bits();
    let y_bits = y.to_bits();
    let x = x87_quiet_bits(x_bits);
    let y = x87_quiet_bits(y_bits);
    let one = 1.0f32.to_bits();
    let far_y = x87_store32(x87_add(
        x87_mul(f64::from(rows), x87_m32(height.to_bits())),
        x87_m32(y_bits),
    ));
    let far_x = x87_store32(x87_add(
        x87_mul(f64::from(columns), x87_m32(width.to_bits())),
        x87_m32(x_bits),
    ));
    let vertices = [
        [x, y, 0, one, 0, 0],
        [x, far_y, 0, one, 0, one],
        [far_x, y, 0, one, one, 0],
        [far_x, far_y, 0, one, one, one],
    ];
    e.with_stack(0x64, |e, frame| {
        let saved = frame.addr();
        let block = saved.wrapping_add(4);
        for (index, vertex) in vertices.iter().enumerate() {
            for (word, &value) in vertex.iter().enumerate() {
                e.mem.set_u32(
                    block
                        .wrapping_add(0x18 * u32::try_from(index).unwrap())
                        .wrapping_add(4 * u32::try_from(word).unwrap()),
                    value,
                );
            }
        }
        let target = renderer_state(e);
        e.vcall(target, 0x8c, &args![0u32, 1u32]);
        let target = renderer_state(e);
        e.vcall(target, 0x7c, &args![0u32, 0u32]);
        e.mem.set_u32(saved, 0);
        e.vcall(device, 0x160, &args![saved]);
        e.vcall(device, 0x164, &args![0x104u32]);
        e.vcall(device, 0x14c, &args![5u32, 2u32, block, 0x18u32]);
        e.vcall(device, 0x164, &args![0u32]);
        let word = e.mem.u32(saved);
        e.vcall(device, 0x15c, &args![word]);
        let target = renderer_state(e);
        e.vcall(target, 0x94, &args![]);
    });
}

// Typed from 00ec0550
/// Draws wireframe outlines for every tile (full tiles plus right/bottom remainders) in a Bink texture set.
pub fn draw_bink_tile_outlines(
    e: &mut Engine,
    frame: Ptr,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) {
    let frame = frame.addr();
    let tile = u64::from(e.mem.u32(frame.wrapping_add(0x3c)));
    let step_x = x87_store32(x87_mul(tile as f64, x87_m32(width)));
    let tile = u64::from(e.mem.u32(frame.wrapping_add(0x3c)));
    let step_y = x87_store32(x87_mul(tile as f64, x87_m32(height)));
    let advance = |value: u32, step: u32| x87_store32(x87_add(x87_load32(value), x87_m32(step)));
    let quad = |e: &mut Engine, at_x: u32, at_y: u32, columns: u32, rows: u32| {
        let device = e.mem.u32(frame);
        typed_call!(
            super::FAMILY,
            0x00ec_0720,
            draw_bink_tile_wireframe(
                e,
                device,
                x87_quiet_bits(at_x),
                x87_quiet_bits(at_y),
                x87_quiet_bits(width),
                x87_quiet_bits(height),
                columns as i32,
                rows as i32
            )
        );
    };
    let mut row_y = x87_quiet_bits(y);
    let mut row = 0u32;
    while row < e.mem.u32(frame.wrapping_add(0x28)) {
        let mut column_x = x87_quiet_bits(x);
        let mut column = 0u32;
        while column < e.mem.u32(frame.wrapping_add(0x24)) {
            let tile = e.mem.u32(frame.wrapping_add(0x3c));
            quad(e, column_x, row_y, tile, tile);
            column_x = advance(column_x, step_x);
            column += 1;
        }
        let right = e.mem.u32(frame.wrapping_add(0x2c));
        if right != 0 {
            let tile = e.mem.u32(frame.wrapping_add(0x3c));
            quad(e, column_x, row_y, right, tile);
        }
        row_y = advance(row_y, step_y);
        row += 1;
    }
    let bottom = e.mem.u32(frame.wrapping_add(0x30));
    if bottom != 0 {
        let mut column_x = x87_quiet_bits(x);
        let mut column = 0u32;
        while column < e.mem.u32(frame.wrapping_add(0x24)) {
            let bottom = e.mem.u32(frame.wrapping_add(0x30));
            let tile = e.mem.u32(frame.wrapping_add(0x3c));
            quad(e, column_x, row_y, tile, bottom);
            column_x = advance(column_x, step_x);
            column += 1;
        }
        let right = e.mem.u32(frame.wrapping_add(0x2c));
        if right != 0 {
            let bottom = e.mem.u32(frame.wrapping_add(0x30));
            quad(e, column_x, row_y, right, bottom);
        }
    }
}

// Typed from 00ec0720
/// Draws a single tile's four border edges and two diagonals as a 6-line `D3DPT_LINELIST`.
#[allow(clippy::too_many_arguments)]
pub fn draw_bink_tile_wireframe(
    e: &mut Engine,
    device: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    columns: i32,
    rows: i32,
) {
    e.with_stack(0x120, |e, base| {
        let base = base.addr();
        let vertex = |n: u32| base.wrapping_add(0x18 * n);
        let copy = |e: &mut Engine, to: u32, from: u32| {
            let bytes = e.mem.bytes(from, 0x18);
            e.mem.write(to, &bytes);
        };
        let first = vertex(0);
        e.mem.set_u32(first, x87_quiet_bits(x));
        e.mem.set_u32(first.wrapping_add(4), x87_quiet_bits(y));
        e.mem.set_f32(first.wrapping_add(8), 0.0);
        e.mem.set_f32(first.wrapping_add(0xc), 1.0);
        e.mem.set_f32(first.wrapping_add(0x10), 0.0);
        e.mem.set_f32(first.wrapping_add(0x14), 0.0);
        copy(e, vertex(1), vertex(0));
        let far_x = x87_store32(x87_add(
            x87_mul(f64::from(columns), x87_m32(width)),
            x87_m32(x),
        ));
        e.mem.set_u32(vertex(1), far_x);
        e.mem.set_u32(vertex(1).wrapping_add(4), x87_quiet_bits(y));
        copy(e, vertex(2), vertex(1));
        copy(e, vertex(3), vertex(1));
        let far_y = x87_store32(x87_add(
            x87_mul(f64::from(rows), x87_m32(height)),
            x87_m32(y),
        ));
        e.mem.set_u32(vertex(3).wrapping_add(4), far_y);
        copy(e, vertex(4), vertex(3));
        copy(e, vertex(5), vertex(3));
        e.mem.set_u32(vertex(5), x87_quiet_bits(x));
        copy(e, vertex(6), vertex(5));
        copy(e, vertex(7), vertex(0));
        copy(e, vertex(8), vertex(0));
        copy(e, vertex(9), vertex(3));
        copy(e, vertex(10), vertex(2));
        copy(e, vertex(11), vertex(6));
        e.vcall(device, 0x10c, &args![0u32, 2u32, 0u32]);
        e.vcall(device, 0x10c, &args![0u32, 5u32, 0u32]);
        e.vcall(device, 0x170, &args![0u32]);
        e.vcall(device, 0x164, &args![0x104u32]);
        e.vcall(device, 0x14c, &args![2u32, 6u32, first, 0x18u32]);
    });
}

// Typed from 00ec0ac0
/// Resolves a movie file path, computes Bink preload/threading flags, and opens the movie via `BinkOpen`.
pub fn open_bink_movie(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    quiet: u32,
    check_size: u32,
    force_preload: u32,
) -> u8 {
    let len = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, name)
    );
    if len == 0 {
        return 0;
    }
    e.with_stack(0x150, |e, frame| {
        let path = frame.addr();
        let stat = path.wrapping_add(0x110);
        let manager = e.mem.u32(MOVIE_MANAGER);
        let found = typed_call!(
            super::FAMILY,
            0x00ec_2df0,
            super::movie::find_path(e, Ptr::new(manager), name, path)
        );
        if !found {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6370,
                crate::crt::string::strcpy(e, path, VIDEO_FOLDER)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6380,
                crate::crt::text::strcat(e, path, name)
            );
        }
        let mut flags = 0u32;
        if low_u8(check_size) != 0 || low_u8(force_preload) != 0 {
            let st = typed_call!(
                crate::crt::FAMILY,
                0x00ec_923c,
                crate::crt::stat::stat64i32(e, Ptr::new(path), Ptr::new(stat))
            );
            if st != -1 {
                let limit = if SIZE_LIMIT_PRESENT != 0 {
                    SIZE_LIMIT
                } else {
                    e.mem.set_u32(SIZE_LIMIT_FALLBACK, 0);
                    SIZE_LIMIT_FALLBACK
                };
                let size = e.mem.i32(stat.wrapping_add(0x14));
                if size <= e.mem.i32(limit) || low_u8(force_preload) != 0 {
                    flags |= 0x2000;
                }
            }
        }
        let mut other_thread = false;
        let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
        let manager = e.mem.u32(MOVIE_MANAGER);
        if thread != e.vcall(manager, 0x3c, &args![]).u32() {
            other_thread = true;
            flags |= 0x0800_0000;
        }
        let manager = e.mem.u32(MOVIE_MANAGER);
        e.vcall(manager, 0x14, &args![]);
        let movie = e.call(BINK_OPEN, &args![path, flags]).u32();
        e.mem.set_u32(this.addr(), movie);
        let mut opened = 1u8;
        if e.mem.u32(this.addr()) == 0 && e.mem.u32(this.addr()) == 0 {
            if low_u8(quiet) == 0 {
                e.call(DEBUG_PRINT, &args![OPEN_FAILED_FMT, name]);
            }
            e.mem.set_u32(this.addr().wrapping_add(0x20), 0);
            opened = 0;
        }
        if other_thread {
            let manager = e.mem.u32(MOVIE_MANAGER);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_1a00,
                crate::dispatch::lifecycle::interlocked_increment_release(e, Ptr::new(manager))
            );
        }
        let manager = e.mem.u32(MOVIE_MANAGER);
        e.vcall(manager, 0x18, &args![]);
        opened
    })
}

/// Draw/Bink functions from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00eb_f7d0,
            create_bink_tile_texture(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00eb_f8e0,
            create_bink_texture_set(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ec_0280,
            draw_bink_quad(u32, f32, f32, f32, f32, i32, i32)
        ),
        entry!(
            0x00ec_0550,
            draw_bink_tile_outlines(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00ec_0720,
            draw_bink_tile_wireframe(u32, u32, u32, u32, u32, i32, i32)
        ),
        entry!(
            0x00ec_0ac0,
            open_bink_movie(Ptr, u32, u32, u32, u32) -> u8
        ),
    ]
}
