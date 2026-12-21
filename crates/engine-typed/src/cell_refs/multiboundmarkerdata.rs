use engine_core::prelude::*;
use engine_core::types::{NiPoint3, NiTPointerList};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiAlphaProperty` (Xbox PDB), 0x1C bytes; PC offsets match the code.
    pub struct NiAlphaProperty: 0x1C {
        0x18 m_uFlags: u16,
        0x1A m_ucAlphaTestRef: u8,
    }
}

layout! {
    /// `MultiBoundMarkerData` (Xbox PDB), 0x0C bytes on PC: three half extents.
    pub struct MultiBoundMarkerData: 0x0C {
        /// `HalfExtents` (Xbox PDB): `NiPoint3`.
        0x00 HalfExtents: Inline<NiPoint3>,
    }
}

const ALLOCATE: u32 = 0x00aa_13e0;
const VECTOR_MULTIBOUND_INTERSECT: u32 = 0x004b_1e80;

fn read_vector(e: &Engine, p: Ptr<()>) -> [f32; 3] {
    [
        e.mem.f32(p.addr()),
        e.mem.f32(p.addr() + 4),
        e.mem.f32(p.addr() + 8),
    ]
}

fn write_vector(e: &mut Engine, p: Ptr<()>, v: [f32; 3]) {
    e.mem.set_f32(p.addr(), v[0]);
    e.mem.set_f32(p.addr() + 4, v[1]);
    e.mem.set_f32(p.addr() + 8, v[2]);
}

// Typed from 004390c0
/// Compares all three half-extent floats using the game's x87 equality checks.
pub fn multi_bound_marker_data_extents_equal(
    e: &mut Engine,
    this: Ptr<MultiBoundMarkerData>,
    other: Ptr<MultiBoundMarkerData>,
) -> bool {
    (0..3).all(|i| {
        let offset = i * 4;
        e.mem.f32(this.addr() + offset) == e.mem.f32(other.addr() + offset)
    })
}

// Typed from 00439360
/// Replaces the selected shifted bits in `NiAlphaProperty::m_uFlags`.
pub fn ni_alpha_property_update_flags(
    e: &mut Engine,
    this: Ptr<NiAlphaProperty>,
    value: u16,
    mask: u16,
    shift: u32,
) {
    let flags = e.mem.u16(this.addr() + 0x18);
    // The executable promotes the u16 argument to a 32-bit register, shifts
    // with x86's five-bit count mask, then truncates when storing the flags.
    let value = (u32::from(value) << (shift & 0x1f)) as u16;
    e.mem.set_u16(this.addr() + 0x18, (flags & !mask) | value);
}

// Typed from 00439490
// open: C++ exception unwinding and allocation cleanup are omitted.
/// Builds a multibound from a reference: rotation components at or above the
/// game's 0.01 threshold use an oriented box; otherwise it uses an axis-aligned box.
/// PC helper `00430830` returns the reference's angle vector at `+0x24`; actual
/// half-extents are fetched separately by `00569880`. The result owns the
/// selected shape through `BSMultiBound`.
pub fn multi_bound_marker_data_create_for_ref(e: &mut Engine, reference: Ptr<()>) -> Ptr<()> {
    if reference.is_null() {
        return Ptr::NULL;
    }

    let mut oriented = false;
    for offset in [0, 4, 8] {
        let rotation_angles: Ptr<()> = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        )
        .into_ret()
        .ptr();
        let extent_value =
            f32::from_bits(x87_quiet_bits(e.mem.u32(rotation_angles.addr() + offset)));
        let extent = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(extent_value))
        )
        .into_ret()
        .f64();
        let threshold = e.global::<f64>(0x0101_6408);
        if extent.partial_cmp(&threshold) != Some(core::cmp::Ordering::Less) {
            oriented = true;
            break;
        }
    }

    let (shape_allocation, shape_ctor) = if oriented {
        (
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x48u32))
            )
            .into_ret()
            .ptr::<()>(),
            0x00c3_6310,
        )
    } else {
        (
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x24u32))
            )
            .into_ret()
            .ptr::<()>(),
            0x00c3_7ec0,
        )
    };
    let shape = if shape_allocation.is_null() {
        shape_allocation
    } else {
        e.call(shape_ctor, &args![shape_allocation]).ptr::<()>()
    };

    if oriented {
        e.with_stack(0x24, |e, orientation| {
            let returned = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(reference),
                    crate::word_as(orientation)
                )
            )
            .into_ret()
            .ptr::<()>();
            typed_call!(
                crate::multibound::FAMILY,
                0x0043_96b0,
                crate::multibound::getters::set_axes(
                    e,
                    crate::word_as(shape),
                    crate::word_as(returned)
                )
            );
        });
    }
    let shape_half_extents: Ptr<()> = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9880,
        crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_half_extent(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .ptr();
    typed_call!(
        crate::multibound::FAMILY,
        0x0043_9680,
        crate::multibound::getters::set_center(
            e,
            crate::word_as(shape),
            crate::word_as(shape_half_extents)
        )
    );

    let center = e.vcall(reference.addr(), 0x1f4, &[]).ptr::<()>();
    e.vcall(shape.addr(), 0xb8, &args![center]);

    let bound_allocation = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .ptr::<()>();
    let bound = if bound_allocation.is_null() {
        bound_allocation
    } else {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c3_5e00,
            crate::multibound::bsmultibound::bs_multi_bound_bs_multi_bound(
                e,
                crate::word_as(bound_allocation)
            )
        )
        .into_ret()
        .ptr::<()>()
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_ddc0,
        crate::cell_refs::components::ni_pointer_call_member_offset(
            e,
            crate::word_as(bound),
            crate::word_as(shape)
        )
    );
    bound
}

// Typed from 00439940
/// Checks the twelve selected edges of a reference's oriented eight-corner
/// box against the cell rectangle. The executable returns the intersection
/// result in `AL` despite Ghidra's `void` declaration.
pub fn multi_bound_marker_data_intersects_cell(
    e: &mut Engine,
    reference: Ptr<()>,
    cell_x: i32,
    cell_y: i32,
) -> bool {
    if reference.is_null()
        || !typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f90,
            crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .bool()
    {
        return false;
    }

    let min_x = cell_x.wrapping_shl(12);
    let max_x = min_x.wrapping_add(0x1000);
    let min_y = cell_y.wrapping_shl(12);
    let max_y = min_y.wrapping_add(0x1000);
    e.with_stack(0x10, |e, bounds| {
        // Native locals are [min_x, max_y, max_x, min_y] at EBP-40.
        e.mem.set_u32(bounds.addr(), min_x as u32);
        e.mem.set_u32(bounds.addr() + 4, max_y as u32);
        e.mem.set_u32(bounds.addr() + 8, max_x as u32);
        e.mem.set_u32(bounds.addr() + 12, min_y as u32);

        e.with_stack(0x60, |e, corner_vectors| {
            // The executable calls this non-no-op iterator and its
            // `006815c0` element constructor for all eight corner vectors.
            typed_call!(crate::dispatch::FAMILY, 0x0040_1050, crate::dispatch::math::construct_array(e, crate::word_as(corner_vectors), crate::word_as(0x0cu32), crate::word_as(8u32), crate::word_as(0x0068_15c0u32)));
            e.with_stack(0x24, |e, point_temporaries| {
                // These constructors return their input in EAX (`mov eax,ecx`);
                // retain the three native calls because they are not bare RETs.
                for offset in [0, 0x0c, 0x18] {
                    typed_call!(
                        leaf::FAMILY,
                        0x0068_15c0,
                        leaf::same_word(e, point_temporaries.addr() + offset)
                    );
                }
                let half_extents: Ptr<()> = typed_call!(crate::cell_refs::FAMILY, 0x0056_9880, crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_half_extent(e, crate::word_as(reference))).into_ret().ptr();
                let scales = read_vector(e, half_extents);
                let center_ptr: Ptr<()> = e.vcall(reference.addr(), 0x1f4, &[]).ptr();
                let center = read_vector(e, center_ptr);
                let signs: [[f32; 3]; 8] = [
                    [1.0, 1.0, 1.0],
                    [1.0, 1.0, -1.0],
                    [1.0, -1.0, 1.0],
                    [1.0, -1.0, -1.0],
                    [-1.0, 1.0, 1.0],
                    [-1.0, 1.0, -1.0],
                    [-1.0, -1.0, 1.0],
                    [-1.0, -1.0, -1.0],
                ];
                e.with_stack(0x0c, |e, center_buffer| {
                    write_vector(e, center_buffer, center);
                    e.with_stack(0x24, |e, orientation| {
                        typed_call!(crate::refr_3d::FAMILY, 0x0056_fa00, crate::refr_3d::collision::tes_object_refr_get_orientation(e, crate::word_as(reference), crate::word_as(orientation)));
                        e.with_stack(0x18, |e, scratch| {
                            let axes = [
                                point_temporaries,
                                Ptr::new(point_temporaries.addr() + 0x0c),
                                Ptr::new(point_temporaries.addr() + 0x18),
                            ];
                            for i in 0..3 {
                                e.inline_helper().call(
                                    0x0043_9f50,
                                    &engine_core::args![orientation, i as u32, axes[i]],
                                );
                                typed_call!(crate::pathing::FAMILY, 0x0043_9180, crate::pathing::point::scale_by(e, crate::word_as(axes[i].cast()), crate::word_as(scales[i]))).into_ret().ptr();
                            }
                            let buffers = [scratch, Ptr::new(scratch.addr() + 0x0c)];
                            for (index, sign) in signs.iter().enumerate() {
                                let mut current = center_buffer;
                                for axis in 0..3 {
                                    let output = buffers[axis & 1];
                                    current = if sign[axis] > 0.0 {
                                        typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(current), crate::word_as(output), crate::word_as(axes[axis]))).into_ret().ptr()
                                    } else {
                                        typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(current), crate::word_as(output), crate::word_as(axes[axis]))).into_ret().ptr()
                                    };
                                }
                                write_vector(
                                    e,
                                    Ptr::new(corner_vectors.addr() + index as u32 * 0x0c),
                                    read_vector(e, current),
                                );
                            }
                        });
                        const FACE_VERTICES: [[usize; 4]; 4] =
                            [[0, 1, 2, 4], [3, 1, 2, 7], [5, 1, 4, 7], [6, 2, 4, 7]];
                        e.with_stack(0x0c, |e, output| {
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, output));
                            for face in FACE_VERTICES {
                                let start = read_vector(
                                    e,
                                    Ptr::new(corner_vectors.addr() + face[0] as u32 * 0x0c),
                                );
                                let intersects = e.with_stack(0x18, |e, points| {
                                    let first = points;
                                    let second = Ptr::new(points.addr() + 0x0c);
                                    write_vector(e, first, start);
                                    for &vertex in face.iter().skip(1) {
                                        let end = read_vector(
                                            e,
                                            Ptr::new(corner_vectors.addr() + vertex as u32 * 0x0c),
                                        );
                                        write_vector(e, second, end);
                                        if e.call(
                                            VECTOR_MULTIBOUND_INTERSECT,
                                            &args![bounds, first, second, output],
                                        )
                                        .bool()
                                        {
                                            return true;
                                        }
                                    }
                                    false
                                });
                                if intersects {
                                    return true;
                                }
                            }
                            false
                        })
                    })
                })
            })
        })
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0043_90c0,
            multi_bound_marker_data_extents_equal(
                Ptr<MultiBoundMarkerData>,
                Ptr<MultiBoundMarkerData>,
            ) -> bool
        ),
        entry!(
            0x0043_9360,
            ni_alpha_property_update_flags(Ptr<NiAlphaProperty>, u16, u16, u32)
        ),
        entry!(
            0x0043_9490,
            multi_bound_marker_data_create_for_ref(Ptr<()>) -> Ptr<()>
        ),
        entry!(
            0x0043_9940,
            multi_bound_marker_data_intersects_cell(Ptr<()>, i32, i32) -> bool
        ),
    ]
}
