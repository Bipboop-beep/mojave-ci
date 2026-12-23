//! The camera path manager unit of `fallout shared` (batch forms-002): the default path's
//! creation, its getter, the paths' initialisation and their destruction, each as the exe does
//! it.
//!
//! The manager (`this`) is a form array of root camera paths (`NiFormArray` at +0) with a second
//! array of every path at +0x18.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the form lookup and cast, the allocator, the path's constructor and `InitParents`
//! (`0058aef0`, reached by address), the array operations and the form array's teardown.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The default camera path (`BGSCameraPath*`, `011ca704`).
const DEFAULT_PATH: u32 = 0x011c_a704;
/// The RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The RTTI type descriptor of `BGSCameraPath` (`.?AVBGSCameraPath@@`).
const TYPE_CAMERA_PATH: u32 = 0x0118_c268;
/// `"DefaultCameraPath"`.
const DEFAULT_PATH_NAME: u32 = 0x0103_2730;
/// `__RTDynamicCast(form, 0, TESForm, BGSCameraPath, 0)`.
fn as_camera_path(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_CAMERA_PATH),
            0u32
        )
    )
}

// Typed from 0058b850
/// `BGSCameraPathManager::CreateDefaultPath` (Xbox PDB, matched by the engine map): without a
/// default path, the form 0x16 cast to a camera path becomes it; when there is none, a new
/// 0x38-byte path (`BGSCameraPath::BGSCameraPath`; null when the allocation fails) gets the form
/// ID 0x16 (virtual slot 0x128 with 1), the editor ID `"DefaultCameraPath"` (slot 0x134) and is
/// appended to the root array.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00eed64b`) are not translated.
pub fn bgs_camera_path_manager_create_default_path(e: &mut Engine, this: Ptr) {
    if e.mem.u32(DEFAULT_PATH) != 0 {
        return;
    }
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, 0x16u32)
    );
    let path = as_camera_path(e, form);
    e.mem.set_u32(DEFAULT_PATH, path);
    if e.mem.u32(DEFAULT_PATH) != 0 {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x38u32)
    )
    .addr();
    let path = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_a380,
            crate::forms::bgscamerapath::fn_0058a380(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(DEFAULT_PATH, path);
    let path = e.mem.u32(DEFAULT_PATH);
    e.vcall(path, 0x128, &args![0x16u32, 1u32]);
    let path = e.mem.u32(DEFAULT_PATH);
    e.vcall(path, 0x134, &args![DEFAULT_PATH_NAME]);
    let path = e.mem.u32(DEFAULT_PATH);
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bc10, crate::forms::unplaced_a_006::large_array_insert(e, crate::word_as(this), crate::word_as(count), crate::word_as(path)); registers this, count, path);
}

// Typed from 0058b960
/// The default camera path (`011ca704`; no Xbox PDB name, no arguments).
pub fn fn_0058b960(e: &mut Engine) -> u32 {
    e.mem.u32(DEFAULT_PATH)
}

// Typed from 0058b970
pub fn fn_0058b970(e: &mut Engine, this: Ptr) {
    let paths = this.addr() + 0x18;
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(paths))
    ));
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, paths, i));
        let path = e.mem.u32(entry);
        let clear = if path == 0
            || typed_call!(
                crate::dispatch::FAMILY,
                0x0040_13e0,
                crate::dispatch::form_words::flag_8(e, crate::word_as(path))
            ) {
            true
        } else {
            e.vcall(path, 0x88, &args![]);
            typed_call!(
                crate::forms::FAMILY,
                0x0058_aef0,
                crate::forms::bgscamerapath::bgs_camera_path_init_parents(e, crate::word_as(path))
            )
        };
        if clear {
            e.with_stack(4, |e, zero| {
                e.mem.set_u32(zero.addr(), 0);
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_ae90,
                    crate::process::array::set_element(
                        e,
                        crate::word_as(paths),
                        crate::word_as(i),
                        crate::word_as(zero)
                    )
                );
            });
        }
        i += 1;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0bc0, crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(paths)); registers paths);
}

// Typed from 0058ba40
pub fn bgs_camera_path_manager_destroy_root_path_array_forms(e: &mut Engine, this: Ptr) {
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let mut i = 0u32;
    while i < count {
        let form = typed_call!(
            crate::ai::FAMILY,
            0x004d_6170,
            crate::ai::actor_update::form_array_at(e, crate::word_as(this), crate::word_as(i))
        );
        let path = as_camera_path(e, form);
        if path != 0 {
            e.vcall(path, 0x10, &args![1u32]);
        }
        i += 1;
    }
    let paths = this.addr() + 0x18;
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(paths))
    ));
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, paths, i));
        let path = e.mem.u32(entry);
        if path != 0 {
            e.vcall(path, 0x10, &args![1u32]);
        }
        i += 1;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(e, crate::word_as(paths))
    );
    e.mem.set_u32(DEFAULT_PATH, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3db0,
        crate::forms::component_queries::tessaveloadgame_release(e, crate::word_as(this))
    );
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0058_b850,
            bgs_camera_path_manager_create_default_path(Ptr)
        ),
        entry!(0x0058_b960, fn_0058b960() -> u32),
        entry!(0x0058_b970, fn_0058b970(Ptr)),
        entry!(
            0x0058_ba40,
            bgs_camera_path_manager_destroy_root_path_array_forms(Ptr)
        ),
    ]
}
