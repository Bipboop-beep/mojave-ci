//! Movable static records are addressed through their embedded TESForm.
use super::{fields, lifecycle, methods, run_005e, tesform, FAMILY};
use engine_core::{typed_call, Engine, Ptr};

const FORM: u32 = 0x14;
const DATA: u32 = 0x70;

fn cast_static(e: &mut Engine, other: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, other.addr(), 0, 0x0118_3028, 0x0118_9d4c, 0)
    ))
}

fn sound(e: &mut Engine, object: Ptr) -> u32 {
    typed_call!(FAMILY, 0x005e_3fa0, run_005e::explosion_id(e, object))
}

// Typed from 004fbfe0
/// Copy the loop and data byte before passing both embedded forms to component copy.
pub fn copy_movable_static(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = cast_static(e, other);
    if source.is_null() {
        return;
    }
    let object = Ptr::new(this.addr().wrapping_sub(FORM));
    let loop_id = sound(e, source);
    typed_call!(
        FAMILY,
        0x004f_bf00,
        fields::bgsmovablestatic_write_u32_at_6c(e, object, loop_id)
    );
    let dst = Ptr::new(this.addr() + (DATA - FORM));
    let src = Ptr::new(source.addr() + DATA);
    typed_call!(
        FAMILY,
        0x004f_c060,
        lifecycle::movable_static_data_set(e, dst, src)
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source.addr() + FORM)
    );
}

// Typed from 004fc080
/// A failed cast counts as a difference. Only matching components and data require a loop comparison.
pub fn movable_static_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = cast_static(e, other);
    if source.is_null()
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, this.addr(), source.addr() + FORM)
        ) != 0
    {
        return true;
    }
    let dst = Ptr::new(this.addr() + (DATA - FORM));
    let src = Ptr::new(source.addr() + DATA);
    typed_call!(
        FAMILY,
        0x004f_c130,
        methods::movable_static_data_get(e, dst, src)
    ) || sound(e, Ptr::new(this.addr().wrapping_sub(FORM))) != sound(e, source)
}

fn reference_list(e: &mut Engine, reference: Ptr) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f00,
        crate::dispatch::lifecycle::get_field_144(e, reference)
    )
}

// Typed from 004fd440
/// Register a model path from the first list item when available. Two kinds
/// always use the form's own model registration, even with a populated list.
pub fn register_reference_model(e: &mut Engine, this: Ptr, reference: u32) {
    use engine_core::typed::leaf;
    if reference == 0 {
        return;
    }
    let kind = typed_call!(FAMILY, 0x004f_d4f0, fields::read_u32_at_60_1(e, this));
    let target = Ptr::new(reference);
    if !matches!(kind, 0x40000 | 0x0010_0000) && reference_list(e, target) != 0 {
        let list = reference_list(e, target);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) != 0 {
            let list = reference_list(e, target);
            let first = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            let path = typed_call!(
                FAMILY,
                0x0050_fd90,
                super::object::model_path(e, first, 0u32)
            );
            let owner = Ptr::new(e.global::<u32>(0x011c_3b3c));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_a5e0,
                crate::cell_refs::tes_p2::fn_0045a5e0(e, owner, path)
            );
            return;
        }
    }
    typed_call!(
        FAMILY,
        0x0050_fbf0,
        super::object::register_form_model(e, this.addr(), reference)
    );
}
