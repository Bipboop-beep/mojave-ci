//! Package location reference resolution and copying.
use super::{entry_conditions, lifecycle, methods, records, FAMILY};
use crate::{ai_queries, cell_refs};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0067_f2a0, resolve_reference(Ptr, Ptr) -> Ptr),
        entry!(0x0067_f4d0, copy_location(Ptr, Ptr, bool)),
    ]
}

fn kind(e: &mut Engine, location: Ptr) -> i32 {
    typed_call!(
        FAMILY,
        0x0067_8ca0,
        records::package_location_get_loc_type(e, location)
    )
}
fn reference(e: &mut Engine, location: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        ai_queries::FAMILY,
        0x0067_f390,
        ai_queries::queries::location_reference(e, location.addr())
    ))
}
fn linked(e: &mut Engine, actor: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_9b80,
        cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(e, actor)
    )
}

// Typed from 0067f2a0
pub fn resolve_reference(e: &mut Engine, location: Ptr, actor: Ptr) -> Ptr {
    match kind(e, location) {
        0 if !reference(e, location).is_null() => reference(e, location),
        2 | 3 => actor,
        4 | 5 => {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let acquired = e.vcall(process, 0x514, &args![]).ptr::<()>();
            if acquired.is_null() {
                actor
            } else {
                acquired
            }
        }
        6 if !actor.is_null() && linked(e, actor) != 0 => Ptr::new(linked(e, actor)),
        _ => Ptr::NULL,
    }
}

// Typed from 0067f4d0
pub fn copy_location(e: &mut Engine, location: Ptr, source: Ptr, copy_cleared: bool) {
    if source.is_null() || (!copy_cleared && kind(e, source) == -1) {
        return;
    }
    let source_type = kind(e, source);
    typed_call!(FAMILY,0x0067_f140,entry_conditions::package_location_set_loc_type(e,location,source_type); inline);
    let ty = i32::from(e.mem.i8(location.addr()));
    if matches!(ty, 0 | 2..=7) {
        let radius = typed_call!(
            FAMILY,
            0x0067_f1c0,
            methods::packagelocation_get_i_rad(e, source)
        );
        typed_call!(
            FAMILY,
            0x0067_f1f0,
            methods::packagelocation_clear_i_rad_2(e, location, radius)
        );
    }
    match ty {
        0 => {
            let value = reference(e, source);
            typed_call!(
                FAMILY,
                0x0067_f3c0,
                lifecycle::package_location_set_loc_reference(e, location, value)
            );
        }
        1 => {
            let cell = typed_call!(
                FAMILY,
                0x0067_f3e0,
                methods::package_location_get_loc_cell(e, source)
            );
            typed_call!(
                FAMILY,
                0x0067_f410,
                lifecycle::package_location_set_loc_cell(e, location, cell)
            );
        }
        4 => {
            let object = typed_call!(
                FAMILY,
                0x0067_f430,
                methods::package_location_get_loc_object(e, source)
            );
            typed_call!(
                FAMILY,
                0x0067_f460,
                lifecycle::packagelocation_initialize_loc_type_object(e, location, object)
            );
        }
        5 => {
            let object_type = typed_call!(
                FAMILY,
                0x0067_f480,
                methods::package_location_get_loc_object_type(e, source)
            );
            typed_call!(
                FAMILY,
                0x0067_f4b0,
                lifecycle::packagelocation_initialize_loc_type_object_type(
                    e,
                    location,
                    object_type
                )
            );
        }
        _ => {}
    }
}
