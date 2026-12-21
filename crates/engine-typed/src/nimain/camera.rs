//! `NiCamera` and `NiRect<float>` (`gamebryo-024`, 18 functions):
//! pixel/ray projection, screen-space bounding, look-at orientation, frustum near/far fit,
//! streaming, cloning, equality, and viewer strings.
//! The eight hot per-frame/lifecycle `NiCamera` functions live in `crate::culling::camera`.

use super::helpers::{
    add_ref, append_viewer_text, copy_words, format_float_viewer_string, ni_new, release_ref,
    stream_io_stack, viewer_class_name, viewer_f32,
};
use super::{av_object, frustum, geometry, matrix3, point3};
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_CAMERA_RTTI: u32 = 0x011f_4a18;
const NI_CAMERA_SIZE: u32 = 0x114;

const FIELD_PARENT: u32 = 0x18;
const FIELD_LOCAL_ROTATE: u32 = 0x34;
const FIELD_WORLD_ROTATE: u32 = 0x68;
const FIELD_WORLD_TRANSLATE: u32 = 0x8c;
const FIELD_WORLD_TO_CAM: u32 = 0x9c;
const FIELD_FRUSTUM: u32 = 0xdc;
const FIELD_FRUSTUM_LEFT: u32 = 0xdc;
const FIELD_FRUSTUM_RIGHT: u32 = 0xe0;
const FIELD_FRUSTUM_TOP: u32 = 0xe4;
const FIELD_FRUSTUM_BOTTOM: u32 = 0xe8;
const FIELD_FRUSTUM_NEAR: u32 = 0xec;
const FIELD_FRUSTUM_FAR: u32 = 0xf0;
pub(super) const FIELD_FRUSTUM_ORTHO: u32 = 0xf4;
const FIELD_MIN_NEAR: u32 = 0xf8;
const FIELD_MAX_FAR_NEAR_RATIO: u32 = 0xfc;
const FIELD_PORT: u32 = 0x100;
const FIELD_PORT_LEFT: u32 = 0x100;
const FIELD_PORT_RIGHT: u32 = 0x104;
const FIELD_PORT_TOP: u32 = 0x108;
const FIELD_PORT_BOTTOM: u32 = 0x10c;
pub(super) const FIELD_LOD_ADJUST: u32 = 0x110;

const RENDERER_OBJECT: u32 = 0x011f_4748;
const UNSIGNED_BIAS: u32 = 0x0109_9378;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MIN_AXIS_LENGTH_SQUARED: u32 = 0x0101_6248;
const MIN_DISTANCE_SQUARED: u32 = 0x0109_cc78;

const RECT_FORMAT: u32 = 0x0109_cc80;
const RECT_EXTRA_BYTES: u32 = 0x40;
const LABEL_VIEW_FRUSTUM: u32 = 0x0109_ccf4;
const LABEL_PORT: u32 = 0x0109_ccec;
const LABEL_WORLD_DIR: u32 = 0x0109_cce0;
const LABEL_WORLD_UP: u32 = 0x0109_ccd4;
const LABEL_WORLD_RIGHT: u32 = 0x0109_ccc4;
const LABEL_MIN_NEAR: u32 = 0x0109_ccb0;
const LABEL_MAX_FAR_NEAR: u32 = 0x0109_cc9c;

const SLOT_UPDATE_WORLD_DATA: u32 = 0xb8;
const SLOT_UPDATE_WORLD_BOUND: u32 = 0xbc;
const RENDERER_SLOT_DEFAULT_GROUP: u32 = 0xc8;
const GROUP_SLOT_WIDTH: u32 = 0x8c;
const GROUP_SLOT_HEIGHT: u32 = 0x90;
const STREAM_SLOT_SAVE_LINK_ID: u32 = 0x30;

const STREAM_VERSION: u32 = 0xd8;
const STREAM_UNUSED_USHORT: u32 = 0x284;
const VERSION_4010004: u32 = 0x0401_0004;
const VERSION_A000102: u32 = 0x0a00_0102;
const VERSION_A000105: u32 = 0x0a00_0105;
const VERSION_A000107: u32 = 0x0a00_0107;
const VERSION_A00010F: u32 = 0x0a00_010f;

#[inline]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

#[inline]
fn world_rot<R: Real>(e: &Engine, base: u32, row: u32, col: u32) -> R {
    ld::<R>(e, base + FIELD_WORLD_ROTATE + 4 * (3 * row + col))
}

#[inline]
fn world_trans<R: Real>(e: &Engine, base: u32, axis: u32) -> R {
    ld::<R>(e, base + FIELD_WORLD_TRANSLATE + 4 * axis)
}

#[inline]
fn transform_row_in<R: Real>(e: &Engine, base: u32, row: u32, x: R, y: R, z: R) -> R {
    let at = |col: u32| base + FIELD_WORLD_TO_CAM + 4 * (4 * row + col);
    let sum = (ld::<R>(e, at(0)) * x + ld::<R>(e, at(1)) * y) + ld::<R>(e, at(2)) * z;
    sum + ld::<R>(e, at(3))
}

#[inline]
fn clear_update_data(e: &mut Engine, update_data: u32) {
    e.mem.set_u32(update_data, 0);
    for flag in 4..9u32 {
        e.mem.set_u8(update_data + flag, 0);
    }
}

fn squared_length_in<R: Real>(e: &Engine, vector: u32) -> u32 {
    let x = ld::<R>(e, vector);
    let y = ld::<R>(e, vector + 4);
    let z = ld::<R>(e, vector + 8);
    ((y * y + x * x) + z * z).store()
}

fn clamp_unit_range(low: &mut f32, high: &mut f32, bound_low: f32) {
    if *low < bound_low {
        *low = bound_low;
        if *high < bound_low {
            *high = bound_low;
        } else if 1.0 < *high {
            *high = 1.0;
        }
    } else if 1.0 < *high {
        *high = 1.0;
        if 1.0 < *low {
            *low = 1.0;
        }
    }
}

fn pixel_to_unit_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    pixel_x: u32,
    pixel_y: u32,
    out_x: Ptr,
    out_y: Ptr,
    target_group: Ptr,
) -> bool {
    let group = if target_group.is_null() {
        e.vcall(this.addr(), RENDERER_SLOT_DEFAULT_GROUP, &args![])
            .u32()
    } else {
        target_group.addr()
    };
    let width = e.vcall(group, GROUP_SLOT_WIDTH, &args![0u32]).u32();
    let height = e.vcall(group, GROUP_SLOT_HEIGHT, &args![0u32]).u32();
    if width == 0 || height == 0 {
        return false;
    }
    let bias = R::load(e.global::<u32>(UNSIGNED_BIAS));
    let unsigned = |value: u32| -> R {
        let signed_i32 = i32::from_ne_bytes(value.to_ne_bytes());
        let signed = R::narrow(f64::from(signed_i32));
        if signed_i32 < 0 {
            signed + bias
        } else {
            signed
        }
    };
    let x = unsigned(pixel_x) / unsigned(width);
    e.mem.set_u32(out_x.addr(), x.store());
    let y = R::ONE - unsigned(pixel_y) / unsigned(height);
    e.mem.set_u32(out_y.addr(), y.store());
    true
}

fn world_pt_to_screen_pt_in<R: Real>(
    e: &mut Engine,
    base: u32,
    point: u32,
    out_x: u32,
    out_y: u32,
    min_w: f32,
) -> bool {
    let px = ld::<R>(e, point);
    let py = ld::<R>(e, point + 4);
    let pz = ld::<R>(e, point + 8);
    let w_bits = transform_row_in::<R>(e, base, 3, px, py, pz).store();
    if !PartialOrd::lt(&min_w, &f32::from_bits(w_bits)) {
        return false;
    }
    let inv_bits = (R::ONE / R::load(w_bits)).store();
    let sx = transform_row_in::<R>(e, base, 0, px, py, pz).store();
    e.mem.set_u32(out_x, sx);
    let sy = transform_row_in::<R>(e, base, 1, px, py, pz).store();
    e.mem.set_u32(out_y, sy);
    let nx = (ld::<R>(e, out_x) * R::load(inv_bits)).store();
    e.mem.set_u32(out_x, nx);
    let ny = (R::load(inv_bits) * ld::<R>(e, out_y)).store();
    e.mem.set_u32(out_y, ny);
    let nx_f = e.mem.f32(out_x);
    let ny_f = e.mem.f32(out_y);
    let minus_one = e.global::<f32>(MINUS_ONE_FLOAT);
    if !PartialOrd::le(&minus_one, &nx_f) || !PartialOrd::le(&nx_f, &1.0) {
        return false;
    }
    if !PartialOrd::le(&minus_one, &ny_f) || !PartialOrd::le(&ny_f, &1.0) {
        return false;
    }
    let half = R::narrow(e.global::<f64>(HALF_DOUBLE));
    let left = ld::<R>(e, base + FIELD_PORT_LEFT);
    let right = ld::<R>(e, base + FIELD_PORT_RIGHT);
    let top = ld::<R>(e, base + FIELD_PORT_TOP);
    let bottom = ld::<R>(e, base + FIELD_PORT_BOTTOM);
    let width = (right - left) * half;
    let scaled_x = (width * ld::<R>(e, out_x)).store();
    e.mem.set_u32(out_x, scaled_x);
    let height = (top - bottom) * half;
    let scaled_y = (height * ld::<R>(e, out_y)).store();
    e.mem.set_u32(out_y, scaled_y);
    let centre_x = (right + left) * half;
    let shifted_x = (centre_x + ld::<R>(e, out_x)).store();
    e.mem.set_u32(out_x, shifted_x);
    let centre_y = half * (bottom + top);
    let shifted_y = (centre_y + ld::<R>(e, out_y)).store();
    e.mem.set_u32(out_y, shifted_y);
    true
}

fn fit_near_far_in<R: Real>(e: &mut Engine, base: u32, sphere: u32) -> bool {
    let cx = ld::<R>(e, sphere);
    let cy = ld::<R>(e, sphere + 4);
    let cz = ld::<R>(e, sphere + 8);
    let radius = ld::<R>(e, sphere + 0x0c);
    let ax0 = world_rot::<R>(e, base, 0, 0);
    let ax1 = world_rot::<R>(e, base, 1, 0);
    let ax2 = world_rot::<R>(e, base, 2, 0);
    let dx = R::load((cx - world_trans::<R>(e, base, 0)).store());
    let dy = R::load((cy - world_trans::<R>(e, base, 1)).store());
    let dz = R::load((cz - world_trans::<R>(e, base, 2)).store());
    let distance = R::load(((dy * ax1 + dx * ax0) + ax2 * dz).store());
    let mut near = f32::from_bits((distance - radius).store());
    let far_bits = (distance + radius).store();
    let far = f32::from_bits(far_bits);
    if far <= 0.0 {
        return false;
    }
    let ratio = ld::<R>(e, base + FIELD_MAX_FAR_NEAR_RATIO);
    let limit = f32::from_bits((R::load(far_bits) / ratio).store());
    if limit > near {
        near = limit;
    }
    let minimum = e.mem.f32(base + FIELD_MIN_NEAR);
    if minimum > near {
        near = minimum;
    }
    e.mem.set_f32(base + FIELD_FRUSTUM_NEAR, near);
    e.mem.set_u32(base + FIELD_FRUSTUM_FAR, far_bits);
    e.with_stack(0x0c, |e, update_data| {
        clear_update_data(e, update_data.addr());
        e.vcall(base, SLOT_UPDATE_WORLD_DATA, &args![update_data]);
    });
    e.vcall(base, SLOT_UPDATE_WORLD_BOUND, &args![]);
    true
}

fn look_at_world_point_in<R: Real>(e: &mut Engine, base: u32, target: u32, up: u32) -> bool {
    let min_dist = e.global::<f64>(MIN_DISTANCE_SQUARED);
    let min_axis = e.global::<f32>(MIN_AXIS_LENGTH_SQUARED);
    e.with_stack(0x78, |e, frame| {
        let direction = frame.addr();
        let first = direction + 0x0c;
        let second = direction + 0x18;
        let matrix = direction + 0x24;
        let transposed = direction + 0x48;
        let update_data = direction + 0x6c;
        for axis in 0..3u32 {
            let value = world_trans::<R>(e, base, axis) - ld::<R>(e, target + 4 * axis);
            e.mem.set_u32(direction + 4 * axis, value.store());
        }
        if f64::from(f32::from_bits(squared_length_in::<R>(e, direction))) < min_dist {
            return false;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(direction))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_d1a0,
            crate::cell_refs::world_terrain::ni_point3_unit_cross(
                e,
                Ptr::new(up),
                Ptr::new(first),
                Ptr::new(direction)
            )
        );
        if f32::from_bits(squared_length_in::<R>(e, first)) < min_axis {
            return false;
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_d1a0,
            crate::cell_refs::world_terrain::ni_point3_unit_cross(
                e,
                Ptr::new(direction),
                Ptr::new(second),
                Ptr::new(first)
            )
        );
        if f32::from_bits(squared_length_in::<R>(e, second)) < min_axis {
            return false;
        }
        for row in 0..3u32 {
            let toward = -e.mem.f32(direction + 4 * row);
            e.mem.set_f32(matrix + 12 * row, toward);
            let side = e.mem.u32(second + 4 * row);
            e.mem.set_u32(matrix + 12 * row + 4, side);
            let ahead = e.mem.u32(first + 4 * row);
            e.mem.set_u32(matrix + 12 * row + 8, ahead);
        }
        let parent = e.mem.u32(base + FIELD_PARENT);
        if parent != 0 {
            let product = typed_call!(
                super::FAMILY,
                0x00a5_88a0,
                matrix3::transpose_times(
                    e,
                    Ptr::new(parent + FIELD_WORLD_ROTATE),
                    Ptr::new(transposed),
                    Ptr::new(matrix)
                )
            )
            .addr();
            copy_words(e, matrix, product, 9);
        }
        copy_words(e, base + FIELD_LOCAL_ROTATE, matrix, 9);
        clear_update_data(e, update_data);
        e.vcall(base, SLOT_UPDATE_WORLD_DATA, &args![update_data]);
        e.vcall(base, SLOT_UPDATE_WORLD_BOUND, &args![]);
        true
    })
}

fn view_point_to_ray_in<R: Real>(
    e: &mut Engine,
    base: u32,
    a: f32,
    b: f32,
    out_origin: u32,
    out_direction: u32,
) {
    let a = R::load(a.to_bits());
    let b = R::load(b.to_bits());
    let along_col2 = |e: &Engine, row: u32| R::load((a * world_rot::<R>(e, base, row, 2)).store());
    let along_col1 = |e: &Engine, row: u32| R::load((b * world_rot::<R>(e, base, row, 1)).store());
    if e.mem.u8(base + FIELD_FRUSTUM_ORTHO) != 0 {
        for row in 0..3u32 {
            let value = e.mem.u32(base + FIELD_WORLD_ROTATE + 4 * (3 * row));
            e.mem.set_u32(out_direction + 4 * row, value);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(out_direction))
        );
        for axis in 0..3u32 {
            let moved = R::load((world_trans::<R>(e, base, axis) + along_col2(e, axis)).store());
            let moved = (moved + along_col1(e, axis)).store();
            e.mem.set_u32(out_origin + 4 * axis, moved);
        }
    } else {
        for row in 0..3u32 {
            let moved = R::load((world_rot::<R>(e, base, row, 0) + along_col2(e, row)).store());
            let moved = (moved + along_col1(e, row)).store();
            e.mem.set_u32(out_direction + 4 * row, moved);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(out_direction))
        );
        copy_words(e, out_origin, base + FIELD_WORLD_TRANSLATE, 3);
    }
}

#[allow(clippy::too_many_arguments)]
fn projected_ranges_in<R: Real>(
    e: &mut Engine,
    base: u32,
    delta: u32,
    result: u32,
    column: u32,
    centre: (R, R, R),
    radius: R,
    min_w: f32,
) -> Option<(u32, u32, u32, u32)> {
    let (cx, cy, cz) = centre;
    let offsets = |e: &Engine, unit: u32| {
        [
            R::load((ld::<R>(e, unit) * radius).store()),
            R::load((ld::<R>(e, unit + 4) * radius).store()),
            R::load((radius * ld::<R>(e, unit + 8)).store()),
        ]
    };
    let project = |e: &Engine, p: [R; 3], row: u32| -> Option<u32> {
        let w_bits = transform_row_in::<R>(e, base, 3, p[0], p[1], p[2]).store();
        if !PartialOrd::lt(&min_w, &f32::from_bits(w_bits)) {
            return None;
        }
        let numerator = transform_row_in::<R>(e, base, row, p[0], p[1], p[2]);
        Some((numerator / R::load(w_bits)).store())
    };
    for row in 0..3u32 {
        let v = e.mem.u32(base + FIELD_WORLD_ROTATE + 4 * (3 * row + 1));
        e.mem.set_u32(column + 4 * row, v);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_d1a0,
        crate::cell_refs::world_terrain::ni_point3_unit_cross(
            e,
            Ptr::new(delta),
            Ptr::new(result),
            Ptr::new(column)
        )
    );
    let offset = offsets(e, result);
    let low = [
        R::load((cx - offset[0]).store()),
        R::load((cy - offset[1]).store()),
        R::load((cz - offset[2]).store()),
    ];
    let min_x = project(e, low, 0)?;
    let high = [
        R::load((cx + offset[0]).store()),
        R::load((offset[1] + cy).store()),
        R::load((offset[2] + cz).store()),
    ];
    let max_x = project(e, high, 0)?;
    for row in 0..3u32 {
        let v = e.mem.u32(base + FIELD_WORLD_ROTATE + 4 * (3 * row + 2));
        e.mem.set_u32(column + 4 * row, v);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_d1a0,
        crate::cell_refs::world_terrain::ni_point3_unit_cross(
            e,
            Ptr::new(column),
            Ptr::new(result),
            Ptr::new(delta)
        )
    );
    let offset = offsets(e, result);
    let low = [
        R::load((cx - offset[0]).store()),
        R::load((cy - offset[1]).store()),
        R::load((cz - offset[2]).store()),
    ];
    let min_y = project(e, low, 1)?;
    let high = [
        R::load((cx + offset[0]).store()),
        R::load((offset[1] + cy).store()),
        R::load((offset[2] + cz).store()),
    ];
    let max_y = project(e, high, 1)?;
    Some((min_x, max_x, min_y, max_y))
}

fn screen_space_bound_bound_in<R: Real>(
    e: &mut Engine,
    base: u32,
    sphere: u32,
    out_min: u32,
    out_max: u32,
    min_w: f32,
) {
    let minus_one = e.global::<f32>(MINUS_ONE_FLOAT);
    let cx = ld::<R>(e, sphere);
    let cy = ld::<R>(e, sphere + 4);
    let cz = ld::<R>(e, sphere + 8);
    let radius = ld::<R>(e, sphere + 0x0c);
    let near = ld::<R>(e, base + FIELD_FRUSTUM_NEAR);
    let far = ld::<R>(e, base + FIELD_FRUSTUM_FAR);
    let ortho = e.mem.u8(base + FIELD_FRUSTUM_ORTHO) != 0;
    e.with_stack(0x30, |e, frame| {
        let delta = frame.addr();
        let result = delta + 0x0c;
        let column = delta + 0x18;
        let dx_bits = (cx - world_trans::<R>(e, base, 0)).store();
        let dy_bits = (cy - world_trans::<R>(e, base, 1)).store();
        let dz_bits = (cz - world_trans::<R>(e, base, 2)).store();
        e.mem.set_u32(delta, dx_bits);
        e.mem.set_u32(delta + 4, dy_bits);
        e.mem.set_u32(delta + 8, dz_bits);
        let inverse_depth = R::load((R::ONE / (far - near)).store());
        let ax0 = world_rot::<R>(e, base, 0, 0);
        let ax1 = world_rot::<R>(e, base, 1, 0);
        let ax2 = world_rot::<R>(e, base, 2, 0);
        let along = R::load(
            ((ax1 * R::load(dy_bits) + ax0 * R::load(dx_bits)) + ax2 * R::load(dz_bits)).store(),
        );
        let depth = R::load((along - near).store());
        if ortho {
            e.mem.set_u32(out_min + 8, 0);
            e.mem.set_u32(out_max + 8, 0);
        } else {
            let low = R::load((depth - radius).store());
            e.mem.set_u32(out_min + 8, (inverse_depth * low).store());
            let high = R::load((depth + radius).store());
            e.mem.set_u32(out_max + 8, (inverse_depth * high).store());
        }
        let ranges =
            projected_ranges_in::<R>(e, base, delta, result, column, (cx, cy, cz), radius, min_w);
        match ranges {
            Some((min_x, max_x, min_y, max_y)) => {
                e.mem.set_u32(out_min, min_x);
                e.mem.set_u32(out_max, max_x);
                e.mem.set_u32(out_min + 4, min_y);
                e.mem.set_u32(out_max + 4, max_y);
            }
            None => {
                e.mem.set_f32(out_min + 4, minus_one);
                e.mem.set_f32(out_min, minus_one);
                e.mem.set_f32(out_max + 4, 1.0);
                e.mem.set_f32(out_max, 1.0);
            }
        }
        let mut min_x = e.mem.f32(out_min);
        let mut max_x = e.mem.f32(out_max);
        clamp_unit_range(&mut min_x, &mut max_x, minus_one);
        e.mem.set_f32(out_min, min_x);
        e.mem.set_f32(out_max, max_x);
        let mut min_y = e.mem.f32(out_min + 4);
        let mut max_y = e.mem.f32(out_max + 4);
        clamp_unit_range(&mut min_y, &mut max_y, minus_one);
        e.mem.set_f32(out_min + 4, min_y);
        e.mem.set_f32(out_max + 4, max_y);
        let mut min_z = e.mem.f32(out_min + 8);
        let mut max_z = e.mem.f32(out_max + 8);
        clamp_unit_range(&mut min_z, &mut max_z, 0.0);
        e.mem.set_f32(out_min + 8, min_z);
        e.mem.set_f32(out_max + 8, max_z);
    });
}

fn window_point_to_ray_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    pixel_x: u32,
    pixel_y: u32,
    out_origin: Ptr,
    out_direction: Ptr,
    target_group: Ptr,
) -> bool {
    let renderer = e.global::<u32>(RENDERER_OBJECT);
    if renderer == 0 {
        return false;
    }
    let base = this.addr();
    e.with_stack(8, |e, normalised| {
        let out_x = normalised;
        let out_y = normalised.byte_add(4);
        if !typed_call!(
            super::FAMILY,
            0x00a6_fa30,
            pixel_to_unit(
                e,
                Ptr::new(renderer),
                pixel_x,
                pixel_y,
                out_x,
                out_y,
                target_group
            )
        ) {
            return false;
        }
        let x = e.mem.f32(out_x.addr());
        let y = e.mem.f32(out_y.addr());
        let left = e.mem.f32(base + FIELD_PORT_LEFT);
        let right = e.mem.f32(base + FIELD_PORT_RIGHT);
        let top = e.mem.f32(base + FIELD_PORT_TOP);
        let bottom = e.mem.f32(base + FIELD_PORT_BOTTOM);
        if right < x || left > x || top < y || bottom > y {
            return false;
        }
        let frustum_top = ld::<R>(e, base + FIELD_FRUSTUM_TOP);
        let frustum_bottom = ld::<R>(e, base + FIELD_FRUSTUM_BOTTOM);
        let fraction_y = R::load(
            ((ld::<R>(e, out_y.addr()) - ld::<R>(e, base + FIELD_PORT_BOTTOM))
                / (ld::<R>(e, base + FIELD_PORT_TOP) - ld::<R>(e, base + FIELD_PORT_BOTTOM)))
            .store(),
        );
        let view_y =
            f32::from_bits((fraction_y * (frustum_top - frustum_bottom) + frustum_bottom).store());
        let frustum_right = ld::<R>(e, base + FIELD_FRUSTUM_RIGHT);
        let frustum_left = ld::<R>(e, base + FIELD_FRUSTUM_LEFT);
        let fraction_x = R::load(
            ((ld::<R>(e, out_x.addr()) - ld::<R>(e, base + FIELD_PORT_LEFT))
                / (ld::<R>(e, base + FIELD_PORT_RIGHT) - ld::<R>(e, base + FIELD_PORT_LEFT)))
            .store(),
        );
        let view_x =
            f32::from_bits((fraction_x * (frustum_right - frustum_left) + frustum_left).store());
        typed_call!(
            super::FAMILY,
            0x00a7_03a0,
            view_point_to_ray(e, this, view_x, view_y, out_origin, out_direction)
        );
        true
    })
}

fn touch_linked_objects(e: &mut Engine, stream: Ptr) {
    let count = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    for _ in 0..count {
        let obj = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        if obj != 0 {
            add_ref(e, obj);
            release_ref(e, obj);
        }
    }
}

// Typed from 00a6fa30
pub fn pixel_to_unit(
    e: &mut Engine,
    this: Ptr,
    pixel_x: u32,
    pixel_y: u32,
    out_x: Ptr,
    out_y: Ptr,
    target_group: Ptr,
) -> bool {
    if float_precision() || directed_rounding() {
        pixel_to_unit_in::<Main24>(e, this, pixel_x, pixel_y, out_x, out_y, target_group)
    } else {
        pixel_to_unit_in::<f64>(e, this, pixel_x, pixel_y, out_x, out_y, target_group)
    }
}

// Typed from 00a6fc50
pub fn world_pt_to_screen_pt(
    e: &mut Engine,
    this: Ptr,
    world_point: Ptr,
    out_x: Ptr,
    out_y: Ptr,
    min_w: f32,
) -> bool {
    if float_precision() || directed_rounding() {
        world_pt_to_screen_pt_in::<Main24>(
            e,
            this.addr(),
            world_point.addr(),
            out_x.addr(),
            out_y.addr(),
            min_w,
        )
    } else {
        world_pt_to_screen_pt_in::<f64>(
            e,
            this.addr(),
            world_point.addr(),
            out_x.addr(),
            out_y.addr(),
            min_w,
        )
    }
}

// Typed from 00a6ff10
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a5_9f00,
        av_object::register_streamables(e, this.cast(), stream)
    )
}

// Typed from 00a6ff20
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_a260,
        av_object::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    for offset in [
        FIELD_FRUSTUM_LEFT,
        FIELD_FRUSTUM_RIGHT,
        FIELD_FRUSTUM_TOP,
        FIELD_FRUSTUM_BOTTOM,
        FIELD_FRUSTUM_NEAR,
        FIELD_FRUSTUM_FAR,
        FIELD_PORT_LEFT,
        FIELD_PORT_RIGHT,
        FIELD_PORT_TOP,
        FIELD_PORT_BOTTOM,
        FIELD_LOD_ADJUST,
    ] {
        if e.mem.f32(this.addr() + offset) != e.mem.f32(other.addr() + offset) {
            return false;
        }
    }
    true
}

// Typed from 00a70040
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_CAMERA_RTTI)
}

// Typed from 00a70080
pub fn fit_near_far_to_bound(e: &mut Engine, this: Ptr, sphere: Ptr) -> bool {
    if float_precision() || directed_rounding() {
        fit_near_far_in::<Main24>(e, this.addr(), sphere.addr())
    } else {
        fit_near_far_in::<f64>(e, this.addr(), sphere.addr())
    }
}

// Typed from 00a701b0
pub fn look_at_world_point(e: &mut Engine, this: Ptr, target: Ptr, up: Ptr) -> bool {
    if float_precision() || directed_rounding() {
        look_at_world_point_in::<Main24>(e, this.addr(), target.addr(), up.addr())
    } else {
        look_at_world_point_in::<f64>(e, this.addr(), target.addr(), up.addr())
    }
}

// Typed from 00a703a0
pub fn view_point_to_ray(
    e: &mut Engine,
    this: Ptr,
    a: f32,
    b: f32,
    out_origin: Ptr,
    out_direction: Ptr,
) {
    if float_precision() || directed_rounding() {
        view_point_to_ray_in::<Main24>(
            e,
            this.addr(),
            a,
            b,
            out_origin.addr(),
            out_direction.addr(),
        );
    } else {
        view_point_to_ray_in::<f64>(
            e,
            this.addr(),
            a,
            b,
            out_origin.addr(),
            out_direction.addr(),
        );
    }
}

// Typed from 00a705f0
pub fn screen_space_bound_bound(
    e: &mut Engine,
    this: Ptr,
    sphere: Ptr,
    out_min: Ptr,
    out_max: Ptr,
    min_w: f32,
) {
    if float_precision() || directed_rounding() {
        screen_space_bound_bound_in::<Main24>(
            e,
            this.addr(),
            sphere.addr(),
            out_min.addr(),
            out_max.addr(),
            min_w,
        );
    } else {
        screen_space_bound_bound_in::<f64>(
            e,
            this.addr(),
            sphere.addr(),
            out_min.addr(),
            out_max.addr(),
            min_w,
        );
    }
}

// Typed from 00a70f60
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, copy_process: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_ac90,
        geometry::av_object_copy_members(e, this, target, Ptr::new(copy_process))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            target.addr() + FIELD_WORLD_TO_CAM,
            this.addr() + FIELD_WORLD_TO_CAM,
            0x40
        )
    );
    copy_words(
        e,
        target.addr() + FIELD_WORLD_TRANSLATE,
        this.addr() + FIELD_WORLD_TRANSLATE,
        3,
    );
    copy_words(
        e,
        target.addr() + FIELD_FRUSTUM,
        this.addr() + FIELD_FRUSTUM,
        7,
    );
    copy_words(e, target.addr() + FIELD_PORT, this.addr() + FIELD_PORT, 4);
    for offset in [FIELD_LOD_ADJUST, FIELD_MIN_NEAR, FIELD_MAX_FAR_NEAR_RATIO] {
        let word = x87_quiet_bits(e.mem.u32(this.addr() + offset));
        e.mem.set_u32(target.addr() + offset, word);
    }
}

// Typed from 00a71020
pub fn rect_get_viewer_string(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    format_float_viewer_string(e, this, name, 4, RECT_EXTRA_BYTES, RECT_FORMAT)
}

// Typed from 00a71080
pub fn window_point_to_ray(
    e: &mut Engine,
    this: Ptr,
    pixel_x: u32,
    pixel_y: u32,
    out_origin: Ptr,
    out_direction: Ptr,
    target_group: Ptr,
) -> bool {
    if float_precision() || directed_rounding() {
        window_point_to_ray_in::<Main24>(
            e,
            this,
            pixel_x,
            pixel_y,
            out_origin,
            out_direction,
            target_group,
        )
    } else {
        window_point_to_ray_in::<f64>(
            e,
            this,
            pixel_x,
            pixel_y,
            out_origin,
            out_direction,
            target_group,
        )
    }
}

// Typed from 00a711d0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_a7f0,
        av_object::link_object(e, this.cast(), stream)
    );
    let held = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    if held != 0 {
        add_ref(e, held);
    }
    touch_linked_objects(e, stream);
    let version = e.mem.u32(stream.addr() + STREAM_VERSION);
    if version >= VERSION_4010004 {
        touch_linked_objects(e, stream);
        let version = e.mem.u32(stream.addr() + STREAM_VERSION);
        if (VERSION_A000107..VERSION_A00010F).contains(&version) {
            let count = typed_call!(
                super::FAMILY,
                0x00a6_3460,
                super::stream::get_number_of_link_ids(e, stream.cast())
            );
            for _ in 0..count {
                typed_call!(
                    super::FAMILY,
                    0x00a6_3430,
                    super::stream::get_object_from_link_id(e, stream.cast())
                );
            }
        }
    }
    if held != 0 {
        release_ref(e, held);
    }
}

// Typed from 00a713e0
pub fn create_clone(e: &mut Engine, this: Ptr, copy_process: u32) -> Ptr {
    let block = ni_new(e, NI_CAMERA_SIZE);
    let clone = if block != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, Ptr::new(block))
        )
    } else {
        Ptr::NULL
    };
    typed_call!(
        super::FAMILY,
        0x00a7_0f60,
        copy_members(e, this, clone, copy_process)
    );
    clone
}

// Typed from 00a71430
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_CAMERA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_12f0,
        crate::culling::camera::camera_new(e, Ptr::new(block))
    )
}

// Typed from 00a71450
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_a510,
        av_object::load_binary(e, this.cast(), stream)
    );
    let version = e.mem.u32(stream.addr() + STREAM_VERSION);
    if version < VERSION_A000102 {
        let _ = e.mem.u16(stream.addr() + STREAM_UNUSED_USHORT);
    } else {
        e.with_stack(4, |e, unused| {
            stream_io_stack(e, stream, false, unused.addr(), 2);
        });
    }
    for offset in [
        FIELD_FRUSTUM_LEFT,
        FIELD_FRUSTUM_RIGHT,
        FIELD_FRUSTUM_TOP,
        FIELD_FRUSTUM_BOTTOM,
        FIELD_FRUSTUM_NEAR,
        FIELD_FRUSTUM_FAR,
    ] {
        stream_io_stack(e, stream, false, this.addr() + offset, 4);
    }
    if e.mem.u32(stream.addr() + STREAM_VERSION) < VERSION_A000105 {
        e.mem.set_u8(this.addr() + FIELD_FRUSTUM_ORTHO, 0);
    } else {
        let ortho = e.with_stack(4, |e, byte| {
            stream_io_stack(e, stream, false, byte.addr(), 1);
            e.mem.u8(byte.addr())
        });
        e.mem
            .set_u8(this.addr() + FIELD_FRUSTUM_ORTHO, u8::from(ortho != 0));
    }
    for offset in [
        FIELD_PORT_LEFT,
        FIELD_PORT_RIGHT,
        FIELD_PORT_TOP,
        FIELD_PORT_BOTTOM,
        FIELD_LOD_ADJUST,
    ] {
        stream_io_stack(e, stream, false, this.addr() + offset, 4);
    }
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_4670,
        super::stream::read_multiple_link_ids(e, stream.cast())
    );
    let version = e.mem.u32(stream.addr() + STREAM_VERSION);
    if version >= VERSION_4010004 {
        typed_call!(
            super::FAMILY,
            0x00a6_4670,
            super::stream::read_multiple_link_ids(e, stream.cast())
        );
        let version = e.mem.u32(stream.addr() + STREAM_VERSION);
        if (VERSION_A000107..VERSION_A00010F).contains(&version) {
            typed_call!(
                super::FAMILY,
                0x00a6_4670,
                super::stream::read_multiple_link_ids(e, stream.cast())
            );
        }
    }
}

// Typed from 00a716c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_a900,
        av_object::save_binary(e, this.cast(), stream)
    );
    e.with_stack(4, |e, zero| {
        stream_io_stack(e, stream, true, zero.addr(), 2);
    });
    for offset in [
        FIELD_FRUSTUM_LEFT,
        FIELD_FRUSTUM_RIGHT,
        FIELD_FRUSTUM_TOP,
        FIELD_FRUSTUM_BOTTOM,
        FIELD_FRUSTUM_NEAR,
        FIELD_FRUSTUM_FAR,
    ] {
        stream_io_stack(e, stream, true, this.addr() + offset, 4);
    }
    e.with_stack(4, |e, byte| {
        let ortho = e.mem.u8(this.addr() + FIELD_FRUSTUM_ORTHO);
        e.mem.set_u8(byte.addr(), ortho);
        stream_io_stack(e, stream, true, byte.addr(), 1);
    });
    for offset in [
        FIELD_PORT_LEFT,
        FIELD_PORT_RIGHT,
        FIELD_PORT_TOP,
        FIELD_PORT_BOTTOM,
        FIELD_LOD_ADJUST,
    ] {
        stream_io_stack(e, stream, true, this.addr() + offset, 4);
    }
    e.vcall(stream.addr(), STREAM_SLOT_SAVE_LINK_ID, &args![0u32]);
    for _ in 0..2 {
        e.with_stack(4, |e, zero| {
            stream_io_stack(e, stream, true, zero.addr(), 4);
        });
    }
}

// Typed from 00a71920
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_ad00,
        av_object::get_viewer_strings(e, this.cast(), strings.cast())
    );
    let class_name = e.global::<u32>(NI_CAMERA_RTTI);
    let text = viewer_class_name(e, Ptr::new(class_name));
    append_viewer_text(e, strings, text);
    let text = typed_call!(
        super::FAMILY,
        0x00a7_1bc0,
        frustum::get_viewer_string(
            e,
            Ptr::new(this.addr() + FIELD_FRUSTUM),
            Ptr::new(LABEL_VIEW_FRUSTUM)
        )
    )
    .addr();
    append_viewer_text(e, strings, text);
    let text = typed_call!(
        super::FAMILY,
        0x00a7_1020,
        rect_get_viewer_string(e, Ptr::new(this.addr() + FIELD_PORT), Ptr::new(LABEL_PORT))
    )
    .addr();
    append_viewer_text(e, strings, text);
    for (column, label) in [
        (0u32, LABEL_WORLD_DIR),
        (1, LABEL_WORLD_UP),
        (2, LABEL_WORLD_RIGHT),
    ] {
        let text = e.with_stack(0x0c, |e, vector| {
            for row in 0..3u32 {
                let value = e
                    .mem
                    .u32(this.addr() + FIELD_WORLD_ROTATE + 4 * (3 * row + column));
                e.mem.set_u32(vector.addr() + 4 * row, value);
            }
            typed_call!(
                super::FAMILY,
                0x00a5_9af0,
                point3::get_viewer_string(e, vector.cast(), Ptr::new(label))
            )
            .addr()
        });
        append_viewer_text(e, strings, text);
    }
    let min_near = e.mem.f32(this.addr() + FIELD_MIN_NEAR);
    let text = viewer_f32(e, LABEL_MIN_NEAR, min_near);
    append_viewer_text(e, strings, text);
    let ratio = e.mem.f32(this.addr() + FIELD_MAX_FAR_NEAR_RATIO);
    let text = viewer_f32(e, LABEL_MAX_FAR_NEAR, ratio);
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_fa30, pixel_to_unit(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a6_fc50, world_pt_to_screen_pt(Ptr, Ptr, Ptr, Ptr, f32) -> bool),
        entry!(0x00a6_ff10, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_ff20, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_0040, get_rtti() -> Ptr),
        entry!(0x00a7_0080, fit_near_far_to_bound(Ptr, Ptr) -> bool),
        entry!(0x00a7_01b0, look_at_world_point(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a7_03a0, view_point_to_ray(Ptr, f32, f32, Ptr, Ptr)),
        entry!(
            0x00a7_05f0,
            screen_space_bound_bound(Ptr, Ptr, Ptr, Ptr, f32)
        ),
        entry!(0x00a7_0f60, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a7_1020, rect_get_viewer_string(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_1080, window_point_to_ray(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a7_11d0, link_object(Ptr, Ptr)),
        entry!(0x00a7_13e0, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a7_1430, create_object() -> Ptr),
        entry!(0x00a7_1450, load_binary(Ptr, Ptr)),
        entry!(0x00a7_16c0, save_binary(Ptr, Ptr)),
        entry!(0x00a7_1920, get_viewer_strings(Ptr, Ptr)),
    ]
}
