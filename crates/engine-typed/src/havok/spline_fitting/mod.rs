//! Spline fitting, knot operations and dense matrices.
use engine_core::prelude::*;
pub mod binomial;
pub mod dense_matrix;
pub mod factorial;
pub mod knot_search;
pub mod span;
pub mod spline_arrays;
pub mod spline_basis;
pub mod spline_distance;
pub mod spline_fit;
pub mod spline_input;
pub mod spline_removal;
pub mod vector;
pub mod vector_set;
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e5_3090, factorial::factorial_table_and_product(i32) -> i32),
        entry!(0x00e5_3130, binomial::binomial_coefficient(i32, i32) -> i32),
        entry!(0x00e5_3830, span::knot_span_search(i32, i32, f32, Ptr) -> i32),
        entry!(0x00e5_3160, vector_set::vector_set_stores_the_four_components_and_quiets_nans(Ptr, f32, f32, f32, f32) -> Ptr),
        entry!(0x00e5_31a0, vector::add_components(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_31d0, vector::subtract_components(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_3200, vector::scale_components(Ptr, f32) -> Ptr),
        entry!(0x00e5_3230, vector::divide_components(Ptr, f32) -> Ptr),
        entry!(0x00e5_35a0, vector::dot_product(Ptr, Ptr) -> f32),
        entry!(0x00e5_8780, dense_matrix::element_address(Ptr, i32, i32) -> Ptr),
        entry!(0x00e5_87a0, dense_matrix::columns(Ptr) -> u32),
        entry!(0x00e5_87b0, dense_matrix::flat_address(Ptr, i32) -> Ptr),
        entry!(0x00e5_87c0, dense_matrix::element(Ptr, i32, i32) -> f32),
        entry!(0x00e5_87e0, dense_matrix::subtract(Ptr, Ptr)),
        entry!(0x00e5_8820, dense_matrix::fill_matrix(Ptr, Ptr)),
        entry!(0x00e5_8880, dense_matrix::flat_value(Ptr, i32) -> f32),
        entry!(0x00e5_8890, dense_matrix::element_count(Ptr) -> i32),
        entry!(0x00e5_88a0, dense_matrix::dot(Ptr, Ptr) -> f32),
        entry!(0x00e5_8900, dense_matrix::multiply_add(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00e5_8960, dense_matrix::scaled_add(Ptr, Ptr, Ptr)),
        entry!(0x00e5_89a0, dense_matrix::negate_into(Ptr, Ptr)),
        entry!(0x00e5_89e0, dense_matrix::negate(Ptr)),
        entry!(0x00e5_8b50, dense_matrix::new_sparse(Ptr, u32, u32) -> Ptr),
        entry!(0x00e5_8b90, dense_matrix::clear_sparse(Ptr)),
        entry!(0x00e5_8cf0, dense_matrix::filled(Ptr, i32, i32, u32) -> Ptr),
        entry!(0x00e5_8d90, dense_matrix::unfilled(Ptr, i32, i32) -> Ptr),
        entry!(0x00e5_8df0, dense_matrix::copy_matrix(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_8e80, dense_matrix::difference(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e5_8c30, dense_matrix::append_sparse(Ptr, u32, u32, f32) -> u32),
        entry!(
            0x00e5_8a20,
            dense_matrix::normal_product(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e5_8b10,
            dense_matrix::cleared_product(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e5_8ea0, dense_matrix::new_product(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e5_8f10, dense_matrix::solve(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr),
        entry!(0x00e5_90f0, dense_matrix::solve_columns(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr),
        entry!(0x00e5_4750, knot_search::lower_bound(f32, Ptr, i32) -> i32),
        entry!(0x00e5_47d0, knot_search::multiplicity(i32, i32, Ptr) -> i32),
        entry!(0x00e5_4840, knot_search::distinct_count(Ptr, i32) -> i32),
        entry!(0x00e5_48f0, knot_search::mark_change(Ptr, i32, Ptr, i32) -> Ptr),
        entry!(0x00e5_4930, knot_search::minimum_index(Ptr, i32) -> i32),
        entry!(0x00e5_4b50, vector::angle_cosine(Ptr, Ptr) -> f32),
        entry!(0x00e5_3260, vector::vector_sum_into_a_result(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e5_32b0, vector::vector_difference_into_a_result(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e5_3300, vector::vector_times_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00e5_3350, vector::vector_over_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00e5_34c0, vector::vector_ceiling_calls_the_crt_from_the_last_component(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_4bd0, vector::next_changed_knot(i32, Ptr, i32) -> i32),
        entry!(0x00e5_4c10, vector::remove_a_word_from_an_array(i32, Ptr)),
        entry!(0x00e5_38a0, spline_basis::basis(i32, f32, i32, Ptr, Ptr)),
        entry!(
            0x00e5_3a80,
            spline_basis::basis_derivatives(i32, f32, i32, i32, Ptr, Ptr)
        ),
        entry!(0x00e5_4110, spline_basis::single_basis(i32, i32, Ptr, i32, f32) ->f32),
        entry!(
            0x00e5_44c0,
            spline_basis::curve_derivatives(i32, i32, Ptr, Ptr, f32, i32, Ptr)
        ),
        entry!(0x00e5_4630, spline_basis::curve_point(Ptr, i32, i32, Ptr, Ptr, f32) ->Ptr),
        entry!(
            0x00e5_46e0,
            spline_basis::sample_curve(i32, i32, Ptr, Ptr, i32, Ptr, Ptr)
        ),
        entry!(0x00e5_4cb0, spline_distance::closest(i32, i32, Ptr, Ptr, Ptr, i32, i32, f32, f32) ->f32),
        entry!(
            0x00e5_4fa0,
            spline_distance::distances(
                i32, Ptr, i32, i32, Ptr, Ptr, Ptr, Ptr, i32, i32, f32, f32, u8
            )
        ),
        entry!(0x00e5_5080, spline_distance::uniform(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32) ->Ptr),
        entry!(0x00e5_5140, spline_distance::individual(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, Ptr) ->Ptr),
        entry!(0x00e5_5200, spline_distance::search(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, f32) ->Ptr),
        entry!(0x00e5_68f0, spline_arrays::chord_parameters(i32, Ptr, Ptr)),
        entry!(0x00e5_7210, spline_arrays::repeat_knots(Ptr, i32) ->i32),
        entry!(0x00e5_7370, spline_arrays::compact_knots(Ptr, i32) ->i32),
        entry!(0x00e5_7490, spline_arrays::spans_covered(Ptr, i32, i32, Ptr, i32, Ptr, f32) ->Ptr),
        entry!(
            0x00e5_8210,
            spline_input::by_chords(i32, Ptr, i32, f32, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e5_8310,
            spline_input::by_parameters(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e5_8440,
            spline_input::fit_arrays(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e5_8740,
            spline_input::fit_points(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e5_52f0, spline_removal::trial(i32, i32, Ptr, Ptr, f32, i32, i32) ->f32),
        entry!(
            0x00e5_55f0,
            spline_removal::errors(i32, i32, Ptr, Ptr, Ptr, i32, i32)
        ),
        entry!(0x00e5_56f0, spline_removal::remove(i32, i32, Ptr, Ptr, f32, i32, i32, i32, f32) ->i32),
        entry!(0x00e5_7620, spline_fit::least_squares(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, f32) ->Ptr),
        entry!(0x00e5_6a00, spline_fit::reduce(Ptr, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, u32) ->i32),
        entry!(
            0x00e5_7d60,
            spline_fit::fit(i32, Ptr, Ptr, u8, i32, f32, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e5_5cf0, spline_fit::elevate(Ptr, i32, Ptr, Ptr, i32)),
    ]
}
