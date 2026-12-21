use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSPickupPutdownSounds` (Xbox PDB), 0xc bytes: a `BaseFormComponent`
    /// and the two sounds.
    pub struct BGSPickupPutdownSounds: 0xc {
        /// `pPickupSound` (Xbox PDB): the sound; before `InitItem` it holds
        /// the form id read from the file.
        0x04 pPickupSound: u32,
        /// `pPutdownSound` (Xbox PDB): likewise.
        0x08 pPutdownSound: u32,
    }
}

/// `TESForm::GetFile` (Xbox PDB name of `00484e60`; `ECX` = form, the index).
const TES_FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB name of `00485d50`; `cdecl`: address
/// of a form id, file).
const TES_FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// `004839c0` (`cdecl`, a form id): the loaded form with that id, or 0.
const FORM_BY_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`: object, vfptr offset, source type,
/// target type, is-reference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `00474cb0` (`ECX` = form): the length of the name from the form's
/// virtual slot `0x130`, or 0.
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
/// `005b5e40` (`cdecl` format, ...): the log print.
const PRINT: u32 = 0x005b_5e40;
/// The form's name virtual slot, as `00474cb0` reads it.
const NAME_SLOT: u32 = 0x130;

/// The `TESForm` type descriptor (`.?AVTESForm@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The `TESSound` type descriptor (`.?AVTESSound@@`).
const TYPE_TES_SOUND: u32 = 0x0118_32fc;

/// The three messages of one sound: no owner, owner by form id, owner by name.
struct Messages {
    unknown_owner: u32,
    owner_id: u32,
    owner_name: u32,
}

/// `"MASTERFILE: Unable to find pickup sound  (%08X) for unknown owner."`,
/// `"... for owner object (%08X)."` and `"... for owner object \"%s\"."`
/// (the first two have two spaces after "sound").
const PICKUP_MESSAGES: Messages = Messages {
    unknown_owner: 0x0101_acc8,
    owner_id: 0x0101_ad10,
    owner_name: 0x0101_ad60,
};
/// The same three messages for the putdown sound.
const PUTDOWN_MESSAGES: Messages = Messages {
    unknown_owner: 0x0101_abe8,
    owner_id: 0x0101_ac30,
    owner_name: 0x0101_ac80,
};

/// One sound of `InitItem`: when the field holds a form id, turns it into the
/// `TESSound` (adjusted by `file`, looked up, cast) and, when there is none,
/// prints the message that names the owner.
fn init_sound(
    e: &mut Engine,
    this: Ptr<BGSPickupPutdownSounds>,
    field: Field<BGSPickupPutdownSounds, u32>,
    owner: Ptr,
    file: u32,
    messages: &Messages,
) {
    let loaded = e.get(this, field);
    if loaded == 0 {
        return;
    }
    let adjusted = e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        e.mem.u32(id.addr())
    });
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(adjusted))
    )
    .into_ret()
    .u32();
    let sound = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_SOUND),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.set(this, field, sound);
    if e.get(this, field) == 0 {
        if owner.is_null() {
            e.call(PRINT, &args![messages.unknown_owner, adjusted]);
        } else if e.call(FORM_NAME_LENGTH, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            e.call(PRINT, &args![messages.owner_name, adjusted, name]);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(PRINT, &args![messages.owner_id, adjusted, owner_id]);
        }
    }
}

// Typed from 0047b6a0
/// `BGSPickupPutdownSounds::InitItem` (Xbox PDB; `RET 4`, `owner` the form
/// being loaded, possibly null): the file for the id adjustment is the
/// owner's (`TESForm::GetFile(-1)`, 0 without an owner), taken once. The
/// pickup sound, then the putdown sound, are each turned from a form id into
/// a `TESSound` (adjusted, looked up with `004839c0`, cast), and a sound that
/// could not be found prints a `MASTERFILE` message naming the owner:
/// unknown (null owner), by name (when `00474cb0` finds one) or by form id.
pub fn bgs_pickup_putdown_sounds_init_item(
    e: &mut Engine,
    this: Ptr<BGSPickupPutdownSounds>,
    owner: Ptr,
) {
    let file = if owner.is_null() {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(owner),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32()
    };
    init_sound(
        e,
        this,
        BGSPickupPutdownSounds::pPickupSound,
        owner,
        file,
        &PICKUP_MESSAGES,
    );
    init_sound(
        e,
        this,
        BGSPickupPutdownSounds::pPutdownSound,
        owner,
        file,
        &PUTDOWN_MESSAGES,
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0047_b6a0,
        bgs_pickup_putdown_sounds_init_item(Ptr<BGSPickupPutdownSounds>, Ptr)
    )]
}
