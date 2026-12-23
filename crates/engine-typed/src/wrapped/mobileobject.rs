use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MobileObject` (Xbox PDB), 0x88 bytes on PC after the TESForm size
    /// difference. Constructor stores and process accesses confirm offsets.
    pub struct MobileObject: 0x88 {
        0x68 pCurrentProcess: Ptr,
        0x6c pTalkingActivator: Ptr,
        0x70 pDialogueItemTarget: Ptr,
        0x78 fSayToFailVoiceTimer: f32,
        0x7c bSpeakingDone: bool,
        0x7d bTalkingToPlayer: bool,
        0x7e bIgnoreChangeAnimationCall: bool,
        0x7f bSoundFileDone: bool,
        0x80 bVoiceFileDone: bool,
        0x81 bTalkingActivator: bool,
        0x82 bInTempChangeList: bool,
        0x83 bDoNotRunSayToCallBack: bool,
        0x84 cSoundCallBackSet: u8,
        0x85 bSoundCallBackSuccess: bool,
        0x86 bUseEmotion: bool,
        0x87 bRunsInLow: bool,
    }
}

// Typed from 00932a00
/// `MobileObject::LoadGame`: restores the process and the fields saved with it, then reads the form IDs
/// [`fn_00932b70`] looks up.
pub fn mobile_object_load_game_ov2(e: &mut Engine, this: Ptr<MobileObject>, buffer: Ptr) {
    let saved_type = e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), 0xff);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(byte),
                crate::word_as(1u32)
            )
        );
        e.mem.u8(byte.addr()) as i8
    });
    typed_call!(
        crate::ai::FAMILY,
        0x0093_19c0,
        crate::ai::mobile_object::set_process_level(
            e,
            crate::word_as(this),
            crate::word_as(saved_type as i32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_23d0,
        crate::cell_refs::object_refr::fn_005623d0(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, count) in [
        (0x84, 1u32),
        (0x85, 1),
        (0x7c, 1),
        (0x7f, 1),
        (0x80, 1),
        (0x7d, 1),
        (0x7e, 1),
        (0x86, 1),
        (0x74, 4),
        (0x78, 4),
        (0x81, 1),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(count)
            )
        );
    }
    if crate::crt::low_byte(e.vcall(buffer.addr(), 0, &args![]).u32()) >= 8 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + 0x83),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + 0x6c)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + 0x70)
        )
    );
    let process = e.get(this, MobileObject::pCurrentProcess);
    if !process.is_null() {
        e.vcall(process.addr(), 0x554, &args![buffer]);
    }
}

// Typed from 00932b70
/// Turns the saved dialogue references into forms, then restores the process and its 3D.
pub fn fn_00932b70(e: &mut Engine, this: Ptr<MobileObject>, buffer: Ptr) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_2660,
        crate::cell_refs::object_refr::fn_00562660(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, target) in [(0x6c, 0x0118_41ccu32), (0x70, 0x0118_4920)] {
        let saved = e.mem.u32(this.addr() + offset);
        let resolved = if saved == 0 {
            0
        } else {
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(saved))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(0x0118_3028u32),
                    crate::word_as(target),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
        };
        e.mem.set_u32(this.addr() + offset, resolved);
    }
    let process = e.get(this, MobileObject::pCurrentProcess);
    if !process.is_null() {
        e.vcall(process.addr(), 0x55c, &args![buffer]);
    }
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0
        && !e.vcall(this.addr(), 0x224, &args![]).bool()
        && typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        )
        .into_ret()
        .ptr::<()>()
        .is_null()
    {
        e.vcall(this.addr(), 0x1c4, &args![]);
    }
    if e.get(this, MobileObject::pCurrentProcess).is_null()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xb4u32))
        )
        .into_ret()
        .ptr::<u8>();
        let process = if allocation.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_6dc0,
                crate::ai::process_tasks::construct(e, crate::word_as(allocation))
            )
            .into_ret()
            .ptr()
        };
        e.set(this, MobileObject::pCurrentProcess, process);
        let desired = e.call(0x0093_34b0, &args![this]).i32();
        typed_call!(
            crate::ai::FAMILY,
            0x0093_19c0,
            crate::ai::mobile_object::set_process_level(
                e,
                crate::word_as(this),
                crate::word_as(desired)
            )
        );
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        let process = e.get(this, MobileObject::pCurrentProcess);
        let eligible = if process.is_null() {
            true
        } else {
            let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
            if level == 3 {
                true
            } else {
                let process = e.get(this, MobileObject::pCurrentProcess);
                typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 2
            }
        };
        if eligible {
            e.vcall(this.addr(), 0x1cc, &args![0u32, 1u32]);
        }
    }
}

// Typed from 009334b0
/// `MobileObject::GetDesiredProcessLevel`: the process level for where the object is.
pub fn mobile_object_get_desired_process_level(e: &mut Engine, this: Ptr<MobileObject>) -> i32 {
    let manager = e.global::<u32>(0x011d_e45c);
    if !typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(manager))
    )
    .into_ret()
    .bool()
    {
        let player = e.global::<u32>(0x011d_ea3c);
        if typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            return typed_call!(
                crate::ai::FAMILY,
                0x0093_1850,
                crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
            )
            .into_ret()
            .i32();
        }
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let manager = e.global::<u32>(0x011d_df38);
    let active = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(manager))
    )
    .into_ret()
    .bool()
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr()
            != 0
        || {
            let list = e.global::<u32>(0x011c_3b3c);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_5750,
                crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                    e,
                    crate::word_as(list),
                    crate::word_as(this)
                )
            )
            .into_ret()
            .bool()
        };
    if active {
        let world = e.global::<u32>(0x011d_ea10);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(world),
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            return 0;
        }
        let world = e.global::<u32>(0x011d_ea10);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(world),
                crate::word_as(cell),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            return 1;
        }
    }
    let low = cell != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_1620,
            crate::cell_refs::cell_members::lowest_process_middle_low(e, crate::word_as(cell))
        )
        .into_ret()
        .bool();
    if !low {
        let world = e.global::<u32>(0x011d_ea10);
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(world),
                crate::word_as(cell),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            return 3;
        }
    }
    2
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0093_2a00,
            mobile_object_load_game_ov2(Ptr<MobileObject>, Ptr)
        ),
        entry!(0x0093_2b70, fn_00932b70(Ptr<MobileObject>, Ptr)),
        entry!(
            0x0093_34b0,
            mobile_object_get_desired_process_level(Ptr<MobileObject>) -> i32
        ),
    ]
}
