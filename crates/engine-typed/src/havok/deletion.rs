//! Havok deleting destructors and the jumps from secondary base classes.

use super::{
    agents, contacts, hkdataobjectdict_e, hkdataobjectdict_j, hkdataobjectdict_k, viewers, FAMILY,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const DELETE_STORAGE: u8 = 1;
const ALLOCATION_SIZE: u32 = 4;
const ROUTER_HEAP: u32 = 0x10;
const BLOCK_FREE: u32 = 8;

pub(super) fn release_storage(e: &mut Engine, object: Ptr, flags: u8) -> Ptr {
    if flags & DELETE_STORAGE != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let size = u32::from(e.mem.u16(object.addr() + ALLOCATION_SIZE));
        let heap = e.mem.u32(router + ROUTER_HEAP);
        e.vcall(heap, BLOCK_FREE, &args![object, size]);
    }
    object
}

fn destroy(e: &mut Engine, object: Ptr, flags: u8, destructor: u32) -> Ptr {
    e.call(destructor, &args![object]);
    release_storage(e, object, flags)
}

fn from_secondary_base(e: &mut Engine, base: Ptr, flags: u32, offset: u32, target: u32) -> u32 {
    let object = base.addr().wrapping_sub(offset);
    e.call(target, &args![object, flags]).u32()
}

// Typed from 00c68bc0
pub fn bhk_world_cinfo_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x0055_3540)
}

// Typed from 00c7e970
pub fn deleting_destructor_00c7e970(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c7_dc40)
}

// Typed from 00c99fb0
pub fn deleting_destructor_00c99fb0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c9_9f10)
}

// Typed from 00c9d160
pub fn deleting_destructor_00c9d160(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d1_dff0)
}

// Typed from 00c9d460
pub fn deleting_destructor_00c9d460(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c9_d3b0)
}

// Typed from 00c9d490
pub fn deleting_destructor_00c9d490(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c9_cf60)
}

// Typed from 00c9e1b0
pub fn deleting_destructor_00c9e1b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c9_db80)
}

// Typed from 00c9eb00
pub fn deleting_destructor_00c9eb00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_8130)
}

// Typed from 00ca40f0
pub fn deleting_destructor_00ca40f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00ca_3b90)
}

// Typed from 00ca9b10
pub fn deleting_destructor_00ca9b10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cd_f7a0)
}

// Typed from 00cb17b0
pub fn deleting_destructor_00cb17b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cc_00e0)
}

// Typed from 00cb9220
pub fn deleting_destructor_00cb9220(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cb_8b40)
}

// Typed from 00cbc520
pub fn deleting_destructor_00cbc520(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cb_c4a0)
}

// Typed from 00cc07f0
pub fn deleting_destructor_00cc07f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cc_0780)
}

// Typed from 00cc0dd0
pub fn deleting_destructor_00cc0dd0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cc_0ae0)
}

// Typed from 00cc9d80
pub fn deleting_destructor_00cc9d80(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_4960)
}

// Typed from 00cd1e40
pub fn deleting_destructor_00cd1e40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cd_1970)
}

// Typed from 00cd2900
pub fn deleting_destructor_00cd2900(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cd_2690)
}

// Typed from 00ce29b0
pub fn deleting_destructor_00ce29b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00ce_2600)
}

// Typed from 00ce4ab0
pub fn deleting_destructor_00ce4ab0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00ce_29e0)
}

// Typed from 00cf2f60
pub fn deleting_destructor_00cf2f60(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_2bf0)
}

// Typed from 00cf4160
pub fn deleting_destructor_00cf4160(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_40b0)
}

// Typed from 00cf5890
pub fn deleting_destructor_00cf5890(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_5750)
}

// Typed from 00cfa7a0
pub fn deleting_destructor_00cfa7a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_86d0)
}

// Typed from 00cfcc30
pub fn deleting_destructor_00cfcc30(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_c590)
}

// Typed from 00cfdae0
pub fn deleting_destructor_00cfdae0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_da50)
}

// Typed from 00cfdb10
pub fn deleting_destructor_00cfdb10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_d720)
}

// Typed from 00d04320
pub fn deleting_destructor_00d04320(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_2da0)
}

// Typed from 00d06c00
pub fn deleting_destructor_00d06c00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_6640)
}

// Typed from 00d07070
pub fn deleting_destructor_00d07070(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_6f70)
}

// Typed from 00d078e0
pub fn deleting_destructor_00d078e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_7720)
}

// Typed from 00d0a240
pub fn deleting_destructor_00d0a240(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_8e80)
}

// Typed from 00d0adc0
pub fn deleting_destructor_00d0adc0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_a4f0)
}

// Typed from 00d0bbf0
pub fn deleting_destructor_00d0bbf0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_bb20)
}

// Typed from 00d1f9c0
pub fn deleting_destructor_00d1f9c0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d1_f780)
}

// Typed from 00d262e0
pub fn deleting_destructor_00d262e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_4660)
}

// Typed from 00d26880
pub fn deleting_destructor_00d26880(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_6760)
}

// Typed from 00d27570
pub fn deleting_destructor_00d27570(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_7520)
}

// Typed from 00d2b710
pub fn deleting_destructor_00d2b710(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_b6b0)
}

// Typed from 00d2bca0
pub fn deleting_destructor_00d2bca0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_bc70)
}

// Typed from 00d2be00
pub fn deleting_destructor_00d2be00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_bda0)
}

// Typed from 00d2bfd0
pub fn deleting_destructor_00d2bfd0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_bfb0)
}

// Typed from 00d2d3b0
pub fn deleting_destructor_00d2d3b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_cf00)
}

// Typed from 00d2f430
pub fn deleting_destructor_00d2f430(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_f380)
}

// Typed from 00d46cc0
pub fn deleting_destructor_00d46cc0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_6c30)
}

// Typed from 00d48370
pub fn deleting_destructor_00d48370(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_c250)
}

// Typed from 00d49630
pub fn deleting_destructor_00d49630(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_96d0)
}

// Typed from 00d4ad20
pub fn deleting_destructor_00d4ad20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_ac70)
}

// Typed from 00d4aec0
pub fn deleting_destructor_00d4aec0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_9cb0)
}

// Typed from 00d4b120
pub fn deleting_destructor_00d4b120(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_af60)
}

// Typed from 00d4bd30
pub fn deleting_destructor_00d4bd30(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_bc00)
}

// Typed from 00d4be00
pub fn deleting_destructor_00d4be00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_b400)
}

// Typed from 00d4c8e0
pub fn deleting_destructor_00d4c8e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_ecc0)
}

// Typed from 00d4d950
pub fn deleting_destructor_00d4d950(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_b2b0)
}

// Typed from 00d4de00
pub fn deleting_destructor_00d4de00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_4de0)
}

// Typed from 00d4ffd0
pub fn deleting_destructor_00d4ffd0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_f8d0)
}

// Typed from 00d516f0
pub fn deleting_destructor_00d516f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_0c50)
}

// Typed from 00d54150
pub fn deleting_destructor_00d54150(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_3e30)
}

// Typed from 00d54930
pub fn deleting_destructor_00d54930(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_43e0)
}

// Typed from 00d57120
pub fn deleting_destructor_00d57120(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_6e00)
}

// Typed from 00d58ce0
pub fn deleting_destructor_00d58ce0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00da_2560)
}

// Typed from 00d5e850
pub fn deleting_destructor_00d5e850(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_e7c0)
}

// Typed from 00d61260
pub fn deleting_destructor_00d61260(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_10e0)
}

// Typed from 00d62ec0
pub fn deleting_destructor_00d62ec0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_2720)
}

// Typed from 00d63250
pub fn deleting_destructor_00d63250(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_2fe0)
}

// Typed from 00d63450
pub fn deleting_destructor_00d63450(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_3340)
}

// Typed from 00d63e10
pub fn deleting_destructor_00d63e10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_3cb0)
}

// Typed from 00d649c0
pub fn deleting_destructor_00d649c0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_48c0)
}

// Typed from 00d65220
pub fn deleting_destructor_00d65220(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_4ae0)
}

// Typed from 00d66220
pub fn deleting_destructor_00d66220(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_6080)
}

// Typed from 00d66b60
pub fn deleting_destructor_00d66b60(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_6490)
}

// Typed from 00d66f00
pub fn deleting_destructor_00d66f00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_6cd0)
}

// Typed from 00d67930
pub fn deleting_destructor_00d67930(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_7250)
}

// Typed from 00d68230
pub fn deleting_destructor_00d68230(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_7fa0)
}

// Typed from 00d68740
pub fn deleting_destructor_00d68740(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_8350)
}

// Typed from 00d68910
pub fn deleting_destructor_00d68910(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00de_2a40)
}

// Typed from 00d691d0
pub fn deleting_destructor_00d691d0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_90d0)
}

// Typed from 00d69af0
pub fn deleting_destructor_00d69af0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_9920)
}

// Typed from 00d6a1f0
pub fn deleting_destructor_00d6a1f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00d6_a0a0, viewers::viewer_destruct(e, this));
    release_storage(e, this, flags)
}

// Typed from 00d6a8b0
pub fn deleting_destructor_00d6a8b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_a750)
}

// Typed from 00d6ada0
pub fn deleting_destructor_00d6ada0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_ac40)
}

// Typed from 00d7f060
pub fn deleting_destructor_00d7f060(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d7_6940)
}

// Typed from 00d88000
pub fn deleting_destructor_00d88000(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d8_7bf0)
}

// Typed from 00d97100
pub fn deleting_destructor_00d97100(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d9_70c0)
}

// Typed from 00d9ee20
pub fn deleting_destructor_00d9ee20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_b0d0)
}

// Typed from 00d9fc70
pub fn deleting_destructor_00d9fc70(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d9_fb30)
}

// Typed from 00da0860
pub fn deleting_destructor_00da0860(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_67d0)
}

// Typed from 00da2d70
pub fn deleting_destructor_00da2d70(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00da_2930)
}

// Typed from 00da33d0
pub fn deleting_destructor_00da33d0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00da_3080)
}

// Typed from 00dba580
pub fn deleting_destructor_00dba580(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_85e0)
}

// Typed from 00dbc640
pub fn deleting_destructor_00dbc640(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_b3f0)
}

// Typed from 00dbd7f0
pub fn deleting_destructor_00dbd7f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_c6e0)
}

// Typed from 00dbe760
pub fn deleting_destructor_00dbe760(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_df60)
}

// Typed from 00dc0f80
pub fn deleting_destructor_00dc0f80(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_0f20)
}

// Typed from 00dc9a20
pub fn deleting_destructor_00dc9a20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_96a0,
        hkdataobjectdict_e::hk_data_object_dict_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dca190
pub fn deleting_destructor_00dca190(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_a0f0,
        hkdataobjectdict_j::pointer_array_destruct(e, this.addr())
    );
    release_storage(e, this, flags)
}

// Typed from 00dca720
pub fn deleting_destructor_00dca720(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_a6b0)
}

// Typed from 00dcb960
pub fn deleting_destructor_00dcb960(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_b890)
}

// Typed from 00dcbf90
pub fn deleting_destructor_00dcbf90(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_8080,
        hkdataobjectdict_k::hk_data_world_dict_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dcc100
pub fn deleting_destructor_00dcc100(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_bfc0)
}

// Typed from 00dcca30
pub fn deleting_destructor_00dcca30(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_c160)
}

// Typed from 00dcd480
pub fn deleting_destructor_00dcd480(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_bd60)
}

// Typed from 00dce9e0
pub fn deleting_destructor_00dce9e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_5d10)
}

// Typed from 00dd0630
pub fn deleting_destructor_00dd0630(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_05c0)
}

// Typed from 00dd55a0
pub fn deleting_destructor_00dd55a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_51d0)
}

// Typed from 00dd5de0
pub fn deleting_destructor_00dd5de0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_5d90)
}

// Typed from 00dd9210
pub fn deleting_destructor_00dd9210(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_91f0)
}

// Typed from 00dd9580
pub fn deleting_destructor_00dd9580(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_94c0)
}

// Typed from 00dda660
pub fn deleting_destructor_00dda660(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_9d20)
}

// Typed from 00ddabb0
pub fn deleting_destructor_00ddabb0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_0590)
}

// Typed from 00ddbed0
pub fn deleting_destructor_00ddbed0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_b670)
}

// Typed from 00ddc840
pub fn deleting_destructor_00ddc840(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_c0b0)
}

// Typed from 00ddcc10
pub fn deleting_destructor_00ddcc10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_cb50)
}

// Typed from 00ddcd70
pub fn deleting_destructor_00ddcd70(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_cc60)
}

// Typed from 00ddfb40
pub fn deleting_destructor_00ddfb40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_f240)
}

// Typed from 00deef10
pub fn deleting_destructor_00deef10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00de_e7d0)
}

// Typed from 00def500
pub fn deleting_destructor_00def500(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00de_f160)
}

// Typed from 00dfb7b0
pub fn deleting_destructor_00dfb7b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_b720)
}

// Typed from 00dfb8e0
pub fn deleting_destructor_00dfb8e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_45a0)
}

// Typed from 00dfbd40
pub fn deleting_destructor_00dfbd40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_60f0,
        contacts::reject_chassis_listener_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dfbd80
pub fn deleting_destructor_00dfbd80(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_6b80)
}

// Typed from 00dfbe50
pub fn deleting_destructor_00dfbe50(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_8bf0)
}

// Typed from 00dfbff0
pub fn deleting_destructor_00dfbff0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_bf70)
}

// Typed from 00dfc1e0
pub fn deleting_destructor_00dfc1e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_c150)
}

// Typed from 00dfc330
pub fn deleting_destructor_00dfc330(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_a360)
}

// Typed from 00dfc490
pub fn deleting_destructor_00dfc490(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_a3d0)
}

// Typed from 00dfc540
pub fn deleting_destructor_00dfc540(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_ad80)
}

// Typed from 00dfd080
pub fn deleting_destructor_00dfd080(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_cfd0)
}

// Typed from 00dfd8d0
pub fn deleting_destructor_00dfd8d0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_eaa0)
}

// Typed from 00dfd900
pub fn deleting_destructor_00dfd900(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_ed80)
}

// Typed from 00dfd9e0
pub fn deleting_destructor_00dfd9e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_f110)
}

// Typed from 00dfdc10
pub fn deleting_destructor_00dfdc10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_db90)
}

// Typed from 00dfdcf0
pub fn deleting_destructor_00dfdcf0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_dc40)
}

// Typed from 00dfe050
pub fn deleting_destructor_00dfe050(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_dfe0)
}

// Typed from 00dfe3e0
pub fn deleting_destructor_00dfe3e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_e360)
}

// Typed from 00dfe4b0
pub fn deleting_destructor_00dfe4b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_0fd0)
}

// Typed from 00dfe6b0
pub fn deleting_destructor_00dfe6b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_1e20)
}

// Typed from 00dfe940
pub fn deleting_destructor_00dfe940(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_e720)
}

// Typed from 00dfea70
pub fn deleting_destructor_00dfea70(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_e9e0)
}

// Typed from 00dfeb10
pub fn deleting_destructor_00dfeb10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_1fc0)
}

// Typed from 00dfeb80
pub fn deleting_destructor_00dfeb80(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_2740)
}

// Typed from 00dfedb0
pub fn deleting_destructor_00dfedb0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_ed30)
}

// Typed from 00dff080
pub fn deleting_destructor_00dff080(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_f010)
}

// Typed from 00dff810
pub fn deleting_destructor_00dff810(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_f6a0)
}

// Typed from 00dff840
pub fn deleting_destructor_00dff840(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_f730)
}

// Typed from 00dff930
pub fn deleting_destructor_00dff930(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_6900)
}

// Typed from 00dffb00
pub fn deleting_destructor_00dffb00(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_6b80)
}

// Typed from 00dffd50
pub fn deleting_destructor_00dffd50(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_fca0)
}

// Typed from 00e00070
pub fn deleting_destructor_00e00070(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_0000)
}

// Typed from 00e008e0
pub fn deleting_destructor_00e008e0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_0830)
}

// Typed from 00e00990
pub fn deleting_destructor_00e00990(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_8740)
}

// Typed from 00e00c40
pub fn deleting_destructor_00e00c40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_8a80)
}

// Typed from 00e00e40
pub fn deleting_destructor_00e00e40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_0dd0)
}

// Typed from 00e01010
pub fn deleting_destructor_00e01010(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_90d0)
}

// Typed from 00e012f0
pub fn deleting_destructor_00e012f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_9f40)
}

// Typed from 00e014d0
pub fn deleting_destructor_00e014d0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_a460)
}

// Typed from 00e017a0
pub fn deleting_destructor_00e017a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1750)
}

// Typed from 00e019a0
pub fn deleting_destructor_00e019a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1900)
}

// Typed from 00e01ac0
pub fn deleting_destructor_00e01ac0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1a50)
}

// Typed from 00e01be0
pub fn deleting_destructor_00e01be0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1b30)
}

// Typed from 00e01ca0
pub fn deleting_destructor_00e01ca0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_a750)
}

// Typed from 00e01dd0
pub fn deleting_destructor_00e01dd0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1d40)
}

// Typed from 00e02090
pub fn deleting_destructor_00e02090(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1f70)
}

// Typed from 00e02230
pub fn deleting_destructor_00e02230(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_21d0)
}

// Typed from 00e02430
pub fn deleting_destructor_00e02430(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_23c0)
}

// Typed from 00e02e40
pub fn deleting_destructor_00e02e40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_2c70)
}

// Typed from 00e049d0
pub fn deleting_destructor_00e049d0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_3160)
}

// Typed from 00e05090
pub fn deleting_destructor_00e05090(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_4f80)
}

// Typed from 00e05970
pub fn deleting_destructor_00e05970(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_57c0)
}

// Typed from 00e05bf0
pub fn deleting_destructor_00e05bf0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_5bb0)
}

// Typed from 00e066c0
pub fn deleting_destructor_00e066c0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_6650)
}

// Typed from 00e09640
pub fn deleting_destructor_00e09640(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_9450)
}

// Typed from 00e0ac80
pub fn deleting_destructor_00e0ac80(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_9bd0)
}

// Typed from 00e24f70
pub fn deleting_destructor_00e24f70(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e1_8a50)
}

// Typed from 00e2f210
pub fn deleting_destructor_00e2f210(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e2_ea40)
}

// Typed from 00e2f240
pub fn deleting_destructor_00e2f240(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e2_ec00)
}

// Typed from 00e34920
pub fn deleting_destructor_00e34920(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_4820)
}

// Typed from 00e3b4a0
pub fn deleting_destructor_00e3b4a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_b0a0)
}

// Typed from 00e3c210
pub fn deleting_destructor_00e3c210(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_b9a0)
}

// Typed from 00e3deb0
pub fn deleting_destructor_00e3deb0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_dc50)
}

// Typed from 00e3e7b0
pub fn deleting_destructor_00e3e7b0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_e760)
}

// Typed from 00e3f8a0
pub fn deleting_destructor_00e3f8a0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_f820)
}

// Typed from 00e41050
pub fn deleting_destructor_00e41050(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_0cb0)
}

// Typed from 00e450c0
pub fn deleting_destructor_00e450c0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_4e70)
}

// Typed from 00e450f0
pub fn deleting_destructor_00e450f0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_5040)
}

// Typed from 00e46750
pub fn deleting_destructor_00e46750(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_66e0)
}

// Typed from 00e473c0
pub fn deleting_destructor_00e473c0(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_7020)
}

// Typed from 00e4ae20
pub fn deleting_destructor_00e4ae20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_ad10)
}

// Typed from 00e4af10
pub fn deleting_destructor_00e4af10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_ae90)
}

// Typed from 00ca4510
pub fn adjust_and_delete_00ca4510(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x10, 0x00ca_4a90)
}

// Typed from 00cbfc00
pub fn adjust_and_delete_00cbfc00(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x10, 0x00df_f470)
}

// Typed from 00cd28a0
pub fn adjust_and_delete_00cd28a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x58;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28b0
pub fn adjust_and_delete_00cd28b0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x5c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28c0
pub fn adjust_and_delete_00cd28c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x60;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28d0
pub fn adjust_and_delete_00cd28d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x64;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28e0
pub fn adjust_and_delete_00cd28e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28f0
pub fn adjust_and_delete_00cd28f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x68;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_00cd2900(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cf5820
pub fn adjust_and_delete_00cf5820(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cf_5890,
        deleting_destructor_00cf5890(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a1d0
pub fn adjust_and_delete_00d0a1d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x4, 0x00d0_a1a0)
}

// Typed from 00d0a200
pub fn adjust_and_delete_00d0a200(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_00d0a240(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a210
pub fn adjust_and_delete_00d0a210(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x18;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_00d0a240(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a220
pub fn adjust_and_delete_00d0a220(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x1c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_00d0a240(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a230
pub fn adjust_and_delete_00d0a230(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_00d0a240(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0ada0
pub fn adjust_and_delete_00d0ada0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_adc0,
        deleting_destructor_00d0adc0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0adb0
pub fn adjust_and_delete_00d0adb0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x18;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_adc0,
        deleting_destructor_00d0adc0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0b1c0
pub fn adjust_and_delete_00d0b1c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00d0_b1e0)
}

// Typed from 00d0b1d0
pub fn adjust_and_delete_00d0b1d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0xc, 0x00d0_b1e0)
}

// Typed from 00d0bbc0
pub fn adjust_and_delete_00d0bbc0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_00d0bbf0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0bbd0
pub fn adjust_and_delete_00d0bbd0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_00d0bbf0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0bbe0
pub fn adjust_and_delete_00d0bbe0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_00d0bbf0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d26870
pub fn adjust_and_delete_00d26870(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d2_6880,
        deleting_destructor_00d26880(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d4ad50
pub fn adjust_and_delete_00d4ad50(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d4_aec0,
        deleting_destructor_00d4aec0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d4bdf0
pub fn adjust_and_delete_00d4bdf0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d4_be00,
        deleting_destructor_00d4be00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d57110
pub fn adjust_and_delete_00d57110(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d5_7120,
        deleting_destructor_00d57120(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d5e840
pub fn adjust_and_delete_00d5e840(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d5_e850,
        deleting_destructor_00d5e850(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d61220
pub fn adjust_and_delete_00d61220(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_1260,
        deleting_destructor_00d61260(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d61230
pub fn adjust_and_delete_00d61230(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_1260,
        deleting_destructor_00d61260(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62e90
pub fn adjust_and_delete_00d62e90(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        deleting_destructor_00d62ec0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62ea0
pub fn adjust_and_delete_00d62ea0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        deleting_destructor_00d62ec0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62eb0
pub fn adjust_and_delete_00d62eb0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        deleting_destructor_00d62ec0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63230
pub fn adjust_and_delete_00d63230(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3250,
        deleting_destructor_00d63250(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63240
pub fn adjust_and_delete_00d63240(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3250,
        deleting_destructor_00d63250(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63430
pub fn adjust_and_delete_00d63430(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3450,
        deleting_destructor_00d63450(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63440
pub fn adjust_and_delete_00d63440(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3450,
        deleting_destructor_00d63450(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63dd0
pub fn adjust_and_delete_00d63dd0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_00d63e10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63de0
pub fn adjust_and_delete_00d63de0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_00d63e10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63df0
pub fn adjust_and_delete_00d63df0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_00d63e10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63e00
pub fn adjust_and_delete_00d63e00(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_00d63e10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d64980
pub fn adjust_and_delete_00d64980(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_00d649c0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d64990
pub fn adjust_and_delete_00d64990(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_00d649c0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d649a0
pub fn adjust_and_delete_00d649a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_00d649c0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d649b0
pub fn adjust_and_delete_00d649b0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_00d649c0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d651f0
pub fn adjust_and_delete_00d651f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        deleting_destructor_00d65220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d65200
pub fn adjust_and_delete_00d65200(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        deleting_destructor_00d65220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d65210
pub fn adjust_and_delete_00d65210(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        deleting_destructor_00d65220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d661e0
pub fn adjust_and_delete_00d661e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_00d66220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d661f0
pub fn adjust_and_delete_00d661f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_00d66220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66200
pub fn adjust_and_delete_00d66200(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_00d66220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66210
pub fn adjust_and_delete_00d66210(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_00d66220(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b20
pub fn adjust_and_delete_00d66b20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_00d66b60(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b30
pub fn adjust_and_delete_00d66b30(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_00d66b60(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b40
pub fn adjust_and_delete_00d66b40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_00d66b60(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b50
pub fn adjust_and_delete_00d66b50(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_00d66b60(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66ee0
pub fn adjust_and_delete_00d66ee0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6f00,
        deleting_destructor_00d66f00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66ef0
pub fn adjust_and_delete_00d66ef0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6f00,
        deleting_destructor_00d66f00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d678f0
pub fn adjust_and_delete_00d678f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_00d67930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67900
pub fn adjust_and_delete_00d67900(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_00d67930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67910
pub fn adjust_and_delete_00d67910(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_00d67930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67920
pub fn adjust_and_delete_00d67920(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_00d67930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d681e0
pub fn adjust_and_delete_00d681e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_00d68230(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d681f0
pub fn adjust_and_delete_00d681f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_00d68230(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68200
pub fn adjust_and_delete_00d68200(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_00d68230(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68210
pub fn adjust_and_delete_00d68210(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_00d68230(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68220
pub fn adjust_and_delete_00d68220(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_00d68230(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68710
pub fn adjust_and_delete_00d68710(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_00d68740(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68720
pub fn adjust_and_delete_00d68720(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_00d68740(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68730
pub fn adjust_and_delete_00d68730(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_00d68740(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68830
pub fn adjust_and_delete_00d68830(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_00d68910(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68900
pub fn adjust_and_delete_00d68900(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_00d68910(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69190
pub fn adjust_and_delete_00d69190(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_00d691d0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691a0
pub fn adjust_and_delete_00d691a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_00d691d0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691b0
pub fn adjust_and_delete_00d691b0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_00d691d0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691c0
pub fn adjust_and_delete_00d691c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_00d691d0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ac0
pub fn adjust_and_delete_00d69ac0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        deleting_destructor_00d69af0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ad0
pub fn adjust_and_delete_00d69ad0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        deleting_destructor_00d69af0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ae0
pub fn adjust_and_delete_00d69ae0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        deleting_destructor_00d69af0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1b0
pub fn adjust_and_delete_00d6a1b0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_00d6a1f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1c0
pub fn adjust_and_delete_00d6a1c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_00d6a1f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1d0
pub fn adjust_and_delete_00d6a1d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_00d6a1f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1e0
pub fn adjust_and_delete_00d6a1e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_00d6a1f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a880
pub fn adjust_and_delete_00d6a880(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        deleting_destructor_00d6a8b0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a890
pub fn adjust_and_delete_00d6a890(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        deleting_destructor_00d6a8b0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a8a0
pub fn adjust_and_delete_00d6a8a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        deleting_destructor_00d6a8b0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad70
pub fn adjust_and_delete_00d6ad70(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        deleting_destructor_00d6ada0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad80
pub fn adjust_and_delete_00d6ad80(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        deleting_destructor_00d6ada0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad90
pub fn adjust_and_delete_00d6ad90(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        deleting_destructor_00d6ada0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fc0
pub fn adjust_and_delete_00d87fc0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        deleting_destructor_00d88000(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fd0
pub fn adjust_and_delete_00d87fd0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        deleting_destructor_00d88000(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fe0
pub fn adjust_and_delete_00d87fe0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        deleting_destructor_00d88000(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87ff0
pub fn adjust_and_delete_00d87ff0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        deleting_destructor_00d88000(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d88030
pub fn adjust_and_delete_00d88030(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x40;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        deleting_destructor_00d88000(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d9ee10
pub fn adjust_and_delete_00d9ee10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d9_ee20,
        deleting_destructor_00d9ee20(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dcd470
pub fn adjust_and_delete_00dcd470(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dc_d480,
        deleting_destructor_00dcd480(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dda650
pub fn adjust_and_delete_00dda650(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_a660,
        deleting_destructor_00dda660(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddbec0
pub fn adjust_and_delete_00ddbec0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_bed0,
        deleting_destructor_00ddbed0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddc830
pub fn adjust_and_delete_00ddc830(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_c840,
        deleting_destructor_00ddc840(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcbf0
pub fn adjust_and_delete_00ddcbf0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cc10,
        deleting_destructor_00ddcc10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcc00
pub fn adjust_and_delete_00ddcc00(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cc10,
        deleting_destructor_00ddcc10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcd50
pub fn adjust_and_delete_00ddcd50(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cd70,
        deleting_destructor_00ddcd70(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcd60
pub fn adjust_and_delete_00ddcd60(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cd70,
        deleting_destructor_00ddcd70(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00de3040
pub fn adjust_and_delete_00de3040(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_00d68910(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4c0
pub fn adjust_and_delete_00def4c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_00def500(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4d0
pub fn adjust_and_delete_00def4d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_00def500(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4e0
pub fn adjust_and_delete_00def4e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_00def500(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4f0
pub fn adjust_and_delete_00def4f0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_00def500(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00df6db0
pub fn adjust_and_delete_00df6db0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x4, 0x00df_6dd0)
}

// Typed from 00df6dc0
pub fn adjust_and_delete_00df6dc0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00df_6dd0)
}

// Typed from 00df7190
pub fn adjust_and_delete_00df7190(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x4, 0x00df_71d0)
}

// Typed from 00df71a0
pub fn adjust_and_delete_00df71a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00df_71d0)
}

// Typed from 00df8930
pub fn adjust_and_delete_00df8930(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0xc, 0x00df_9470)
}

// Typed from 00df8940
pub fn adjust_and_delete_00df8940(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x4, 0x00df_9470)
}

// Typed from 00df8950
pub fn adjust_and_delete_00df8950(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00df_9470)
}

// Typed from 00dff440
pub fn adjust_and_delete_00dff440(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00df_f470)
}

// Typed from 00dff450
pub fn adjust_and_delete_00dff450(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0xc, 0x00df_f470)
}

// Typed from 00dff960
pub fn adjust_and_delete_00dff960(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        deleting_destructor_00dff930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff970
pub fn adjust_and_delete_00dff970(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        deleting_destructor_00dff930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff980
pub fn adjust_and_delete_00dff980(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        deleting_destructor_00dff930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff990
pub fn adjust_and_delete_00dff990(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        deleting_destructor_00dff930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff9a0
pub fn adjust_and_delete_00dff9a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        deleting_destructor_00dff930(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dfbd70
pub fn adjust_and_delete_00dfbd70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_bd40,
        deleting_destructor_00dfbd40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
}

// Typed from 00dfcfc0
pub fn adjust_and_delete_00dfcfc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_d080,
        deleting_destructor_00dfd080(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
}

// Typed from 00dffb30
pub fn adjust_and_delete_00dffb30(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        deleting_destructor_00dffb00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb40
pub fn adjust_and_delete_00dffb40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        deleting_destructor_00dffb00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb50
pub fn adjust_and_delete_00dffb50(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        deleting_destructor_00dffb00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb60
pub fn adjust_and_delete_00dffb60(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        deleting_destructor_00dffb00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb70
pub fn adjust_and_delete_00dffb70(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        deleting_destructor_00dffb00(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00980
pub fn adjust_and_delete_00e00980(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0990,
        deleting_destructor_00e00990(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c00
pub fn adjust_and_delete_00e00c00(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_00e00c40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c10
pub fn adjust_and_delete_00e00c10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_00e00c40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c20
pub fn adjust_and_delete_00e00c20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_00e00c40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c30
pub fn adjust_and_delete_00e00c30(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_00e00c40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e01040
pub fn adjust_and_delete_00e01040(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_1010,
        deleting_destructor_00e01010(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012b0
pub fn adjust_and_delete_00e012b0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_00e012f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012c0
pub fn adjust_and_delete_00e012c0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_00e012f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012d0
pub fn adjust_and_delete_00e012d0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_00e012f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012e0
pub fn adjust_and_delete_00e012e0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_00e012f0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e3dc40
pub fn adjust_and_delete_00e3dc40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e3_deb0,
        deleting_destructor_00e3deb0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e450a0
pub fn adjust_and_delete_00e450a0(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e4_50c0,
        deleting_destructor_00e450c0(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_8bc0, bhk_world_cinfo_delete(Ptr,u8) -> Ptr),
        entry!(0x00c7_e970, deleting_destructor_00c7e970(Ptr,u8) -> Ptr),
        entry!(0x00c9_9fb0, deleting_destructor_00c99fb0(Ptr,u8) -> Ptr),
        entry!(0x00c9_d160, deleting_destructor_00c9d160(Ptr,u8) -> Ptr),
        entry!(0x00c9_d460, deleting_destructor_00c9d460(Ptr,u8) -> Ptr),
        entry!(0x00c9_d490, deleting_destructor_00c9d490(Ptr,u8) -> Ptr),
        entry!(0x00c9_e1b0, deleting_destructor_00c9e1b0(Ptr,u8) -> Ptr),
        entry!(0x00c9_eb00, deleting_destructor_00c9eb00(Ptr,u8) -> Ptr),
        entry!(0x00ca_40f0, deleting_destructor_00ca40f0(Ptr,u8) -> Ptr),
        entry!(0x00ca_4510, adjust_and_delete_00ca4510(Ptr,u32) -> u32),
        entry!(0x00ca_9b10, deleting_destructor_00ca9b10(Ptr,u8) -> Ptr),
        entry!(0x00cb_17b0, deleting_destructor_00cb17b0(Ptr,u8) -> Ptr),
        entry!(0x00cb_9220, deleting_destructor_00cb9220(Ptr,u8) -> Ptr),
        entry!(0x00cb_c520, deleting_destructor_00cbc520(Ptr,u8) -> Ptr),
        entry!(0x00cb_fc00, adjust_and_delete_00cbfc00(Ptr,u32) -> u32),
        entry!(0x00cc_07f0, deleting_destructor_00cc07f0(Ptr,u8) -> Ptr),
        entry!(0x00cc_0dd0, deleting_destructor_00cc0dd0(Ptr,u8) -> Ptr),
        entry!(0x00cc_9d80, deleting_destructor_00cc9d80(Ptr,u8) -> Ptr),
        entry!(0x00cd_1e40, deleting_destructor_00cd1e40(Ptr,u8) -> Ptr),
        entry!(0x00cd_28a0, adjust_and_delete_00cd28a0(Ptr,u32) -> u32),
        entry!(0x00cd_28b0, adjust_and_delete_00cd28b0(Ptr,u32) -> u32),
        entry!(0x00cd_28c0, adjust_and_delete_00cd28c0(Ptr,u32) -> u32),
        entry!(0x00cd_28d0, adjust_and_delete_00cd28d0(Ptr,u32) -> u32),
        entry!(0x00cd_28e0, adjust_and_delete_00cd28e0(Ptr,u32) -> u32),
        entry!(0x00cd_28f0, adjust_and_delete_00cd28f0(Ptr,u32) -> u32),
        entry!(0x00cd_2900, deleting_destructor_00cd2900(Ptr,u8) -> Ptr),
        entry!(0x00ce_29b0, deleting_destructor_00ce29b0(Ptr,u8) -> Ptr),
        entry!(0x00ce_4ab0, deleting_destructor_00ce4ab0(Ptr,u8) -> Ptr),
        entry!(0x00cf_2f60, deleting_destructor_00cf2f60(Ptr,u8) -> Ptr),
        entry!(0x00cf_4160, deleting_destructor_00cf4160(Ptr,u8) -> Ptr),
        entry!(0x00cf_5820, adjust_and_delete_00cf5820(Ptr,u32) -> u32),
        entry!(0x00cf_5890, deleting_destructor_00cf5890(Ptr,u8) -> Ptr),
        entry!(0x00cf_a7a0, deleting_destructor_00cfa7a0(Ptr,u8) -> Ptr),
        entry!(0x00cf_cc30, deleting_destructor_00cfcc30(Ptr,u8) -> Ptr),
        entry!(0x00cf_dae0, deleting_destructor_00cfdae0(Ptr,u8) -> Ptr),
        entry!(0x00cf_db10, deleting_destructor_00cfdb10(Ptr,u8) -> Ptr),
        entry!(0x00d0_4320, deleting_destructor_00d04320(Ptr,u8) -> Ptr),
        entry!(0x00d0_6c00, deleting_destructor_00d06c00(Ptr,u8) -> Ptr),
        entry!(0x00d0_7070, deleting_destructor_00d07070(Ptr,u8) -> Ptr),
        entry!(0x00d0_78e0, deleting_destructor_00d078e0(Ptr,u8) -> Ptr),
        entry!(0x00d0_a1d0, adjust_and_delete_00d0a1d0(Ptr,u32) -> u32),
        entry!(0x00d0_a200, adjust_and_delete_00d0a200(Ptr,u32) -> u32),
        entry!(0x00d0_a210, adjust_and_delete_00d0a210(Ptr,u32) -> u32),
        entry!(0x00d0_a220, adjust_and_delete_00d0a220(Ptr,u32) -> u32),
        entry!(0x00d0_a230, adjust_and_delete_00d0a230(Ptr,u32) -> u32),
        entry!(0x00d0_a240, deleting_destructor_00d0a240(Ptr,u8) -> Ptr),
        entry!(0x00d0_ada0, adjust_and_delete_00d0ada0(Ptr,u32) -> u32),
        entry!(0x00d0_adb0, adjust_and_delete_00d0adb0(Ptr,u32) -> u32),
        entry!(0x00d0_adc0, deleting_destructor_00d0adc0(Ptr,u8) -> Ptr),
        entry!(0x00d0_b1c0, adjust_and_delete_00d0b1c0(Ptr,u32) -> u32),
        entry!(0x00d0_b1d0, adjust_and_delete_00d0b1d0(Ptr,u32) -> u32),
        entry!(0x00d0_bbc0, adjust_and_delete_00d0bbc0(Ptr,u32) -> u32),
        entry!(0x00d0_bbd0, adjust_and_delete_00d0bbd0(Ptr,u32) -> u32),
        entry!(0x00d0_bbe0, adjust_and_delete_00d0bbe0(Ptr,u32) -> u32),
        entry!(0x00d0_bbf0, deleting_destructor_00d0bbf0(Ptr,u8) -> Ptr),
        entry!(0x00d1_f9c0, deleting_destructor_00d1f9c0(Ptr,u8) -> Ptr),
        entry!(0x00d2_62e0, deleting_destructor_00d262e0(Ptr,u8) -> Ptr),
        entry!(0x00d2_6870, adjust_and_delete_00d26870(Ptr,u32) -> u32),
        entry!(0x00d2_6880, deleting_destructor_00d26880(Ptr,u8) -> Ptr),
        entry!(0x00d2_7570, deleting_destructor_00d27570(Ptr,u8) -> Ptr),
        entry!(0x00d2_b710, deleting_destructor_00d2b710(Ptr,u8) -> Ptr),
        entry!(0x00d2_bca0, deleting_destructor_00d2bca0(Ptr,u8) -> Ptr),
        entry!(0x00d2_be00, deleting_destructor_00d2be00(Ptr,u8) -> Ptr),
        entry!(0x00d2_bfd0, deleting_destructor_00d2bfd0(Ptr,u8) -> Ptr),
        entry!(0x00d2_d3b0, deleting_destructor_00d2d3b0(Ptr,u8) -> Ptr),
        entry!(0x00d2_f430, deleting_destructor_00d2f430(Ptr,u8) -> Ptr),
        entry!(0x00d4_6cc0, deleting_destructor_00d46cc0(Ptr,u8) -> Ptr),
        entry!(0x00d4_8370, deleting_destructor_00d48370(Ptr,u8) -> Ptr),
        entry!(0x00d4_9630, deleting_destructor_00d49630(Ptr,u8) -> Ptr),
        entry!(0x00d4_ad20, deleting_destructor_00d4ad20(Ptr,u8) -> Ptr),
        entry!(0x00d4_ad50, adjust_and_delete_00d4ad50(Ptr,u32) -> u32),
        entry!(0x00d4_aec0, deleting_destructor_00d4aec0(Ptr,u8) -> Ptr),
        entry!(0x00d4_b120, deleting_destructor_00d4b120(Ptr,u8) -> Ptr),
        entry!(0x00d4_bd30, deleting_destructor_00d4bd30(Ptr,u8) -> Ptr),
        entry!(0x00d4_bdf0, adjust_and_delete_00d4bdf0(Ptr,u32) -> u32),
        entry!(0x00d4_be00, deleting_destructor_00d4be00(Ptr,u8) -> Ptr),
        entry!(0x00d4_c8e0, deleting_destructor_00d4c8e0(Ptr,u8) -> Ptr),
        entry!(0x00d4_d950, deleting_destructor_00d4d950(Ptr,u8) -> Ptr),
        entry!(0x00d4_de00, deleting_destructor_00d4de00(Ptr,u8) -> Ptr),
        entry!(0x00d4_ffd0, deleting_destructor_00d4ffd0(Ptr,u8) -> Ptr),
        entry!(0x00d5_16f0, deleting_destructor_00d516f0(Ptr,u8) -> Ptr),
        entry!(0x00d5_4150, deleting_destructor_00d54150(Ptr,u8) -> Ptr),
        entry!(0x00d5_4930, deleting_destructor_00d54930(Ptr,u8) -> Ptr),
        entry!(0x00d5_7110, adjust_and_delete_00d57110(Ptr,u32) -> u32),
        entry!(0x00d5_7120, deleting_destructor_00d57120(Ptr,u8) -> Ptr),
        entry!(0x00d5_8ce0, deleting_destructor_00d58ce0(Ptr,u8) -> Ptr),
        entry!(0x00d5_e840, adjust_and_delete_00d5e840(Ptr,u32) -> u32),
        entry!(0x00d5_e850, deleting_destructor_00d5e850(Ptr,u8) -> Ptr),
        entry!(0x00d6_1220, adjust_and_delete_00d61220(Ptr,u32) -> u32),
        entry!(0x00d6_1230, adjust_and_delete_00d61230(Ptr,u32) -> u32),
        entry!(0x00d6_1260, deleting_destructor_00d61260(Ptr,u8) -> Ptr),
        entry!(0x00d6_2e90, adjust_and_delete_00d62e90(Ptr,u32) -> u32),
        entry!(0x00d6_2ea0, adjust_and_delete_00d62ea0(Ptr,u32) -> u32),
        entry!(0x00d6_2eb0, adjust_and_delete_00d62eb0(Ptr,u32) -> u32),
        entry!(0x00d6_2ec0, deleting_destructor_00d62ec0(Ptr,u8) -> Ptr),
        entry!(0x00d6_3230, adjust_and_delete_00d63230(Ptr,u32) -> u32),
        entry!(0x00d6_3240, adjust_and_delete_00d63240(Ptr,u32) -> u32),
        entry!(0x00d6_3250, deleting_destructor_00d63250(Ptr,u8) -> Ptr),
        entry!(0x00d6_3430, adjust_and_delete_00d63430(Ptr,u32) -> u32),
        entry!(0x00d6_3440, adjust_and_delete_00d63440(Ptr,u32) -> u32),
        entry!(0x00d6_3450, deleting_destructor_00d63450(Ptr,u8) -> Ptr),
        entry!(0x00d6_3dd0, adjust_and_delete_00d63dd0(Ptr,u32) -> u32),
        entry!(0x00d6_3de0, adjust_and_delete_00d63de0(Ptr,u32) -> u32),
        entry!(0x00d6_3df0, adjust_and_delete_00d63df0(Ptr,u32) -> u32),
        entry!(0x00d6_3e00, adjust_and_delete_00d63e00(Ptr,u32) -> u32),
        entry!(0x00d6_3e10, deleting_destructor_00d63e10(Ptr,u8) -> Ptr),
        entry!(0x00d6_4980, adjust_and_delete_00d64980(Ptr,u32) -> u32),
        entry!(0x00d6_4990, adjust_and_delete_00d64990(Ptr,u32) -> u32),
        entry!(0x00d6_49a0, adjust_and_delete_00d649a0(Ptr,u32) -> u32),
        entry!(0x00d6_49b0, adjust_and_delete_00d649b0(Ptr,u32) -> u32),
        entry!(0x00d6_49c0, deleting_destructor_00d649c0(Ptr,u8) -> Ptr),
        entry!(0x00d6_51f0, adjust_and_delete_00d651f0(Ptr,u32) -> u32),
        entry!(0x00d6_5200, adjust_and_delete_00d65200(Ptr,u32) -> u32),
        entry!(0x00d6_5210, adjust_and_delete_00d65210(Ptr,u32) -> u32),
        entry!(0x00d6_5220, deleting_destructor_00d65220(Ptr,u8) -> Ptr),
        entry!(0x00d6_61e0, adjust_and_delete_00d661e0(Ptr,u32) -> u32),
        entry!(0x00d6_61f0, adjust_and_delete_00d661f0(Ptr,u32) -> u32),
        entry!(0x00d6_6200, adjust_and_delete_00d66200(Ptr,u32) -> u32),
        entry!(0x00d6_6210, adjust_and_delete_00d66210(Ptr,u32) -> u32),
        entry!(0x00d6_6220, deleting_destructor_00d66220(Ptr,u8) -> Ptr),
        entry!(0x00d6_6b20, adjust_and_delete_00d66b20(Ptr,u32) -> u32),
        entry!(0x00d6_6b30, adjust_and_delete_00d66b30(Ptr,u32) -> u32),
        entry!(0x00d6_6b40, adjust_and_delete_00d66b40(Ptr,u32) -> u32),
        entry!(0x00d6_6b50, adjust_and_delete_00d66b50(Ptr,u32) -> u32),
        entry!(0x00d6_6b60, deleting_destructor_00d66b60(Ptr,u8) -> Ptr),
        entry!(0x00d6_6ee0, adjust_and_delete_00d66ee0(Ptr,u32) -> u32),
        entry!(0x00d6_6ef0, adjust_and_delete_00d66ef0(Ptr,u32) -> u32),
        entry!(0x00d6_6f00, deleting_destructor_00d66f00(Ptr,u8) -> Ptr),
        entry!(0x00d6_78f0, adjust_and_delete_00d678f0(Ptr,u32) -> u32),
        entry!(0x00d6_7900, adjust_and_delete_00d67900(Ptr,u32) -> u32),
        entry!(0x00d6_7910, adjust_and_delete_00d67910(Ptr,u32) -> u32),
        entry!(0x00d6_7920, adjust_and_delete_00d67920(Ptr,u32) -> u32),
        entry!(0x00d6_7930, deleting_destructor_00d67930(Ptr,u8) -> Ptr),
        entry!(0x00d6_81e0, adjust_and_delete_00d681e0(Ptr,u32) -> u32),
        entry!(0x00d6_81f0, adjust_and_delete_00d681f0(Ptr,u32) -> u32),
        entry!(0x00d6_8200, adjust_and_delete_00d68200(Ptr,u32) -> u32),
        entry!(0x00d6_8210, adjust_and_delete_00d68210(Ptr,u32) -> u32),
        entry!(0x00d6_8220, adjust_and_delete_00d68220(Ptr,u32) -> u32),
        entry!(0x00d6_8230, deleting_destructor_00d68230(Ptr,u8) -> Ptr),
        entry!(0x00d6_8710, adjust_and_delete_00d68710(Ptr,u32) -> u32),
        entry!(0x00d6_8720, adjust_and_delete_00d68720(Ptr,u32) -> u32),
        entry!(0x00d6_8730, adjust_and_delete_00d68730(Ptr,u32) -> u32),
        entry!(0x00d6_8740, deleting_destructor_00d68740(Ptr,u8) -> Ptr),
        entry!(0x00d6_8830, adjust_and_delete_00d68830(Ptr,u32) -> u32),
        entry!(0x00d6_8900, adjust_and_delete_00d68900(Ptr,u32) -> u32),
        entry!(0x00d6_8910, deleting_destructor_00d68910(Ptr,u8) -> Ptr),
        entry!(0x00d6_9190, adjust_and_delete_00d69190(Ptr,u32) -> u32),
        entry!(0x00d6_91a0, adjust_and_delete_00d691a0(Ptr,u32) -> u32),
        entry!(0x00d6_91b0, adjust_and_delete_00d691b0(Ptr,u32) -> u32),
        entry!(0x00d6_91c0, adjust_and_delete_00d691c0(Ptr,u32) -> u32),
        entry!(0x00d6_91d0, deleting_destructor_00d691d0(Ptr,u8) -> Ptr),
        entry!(0x00d6_9ac0, adjust_and_delete_00d69ac0(Ptr,u32) -> u32),
        entry!(0x00d6_9ad0, adjust_and_delete_00d69ad0(Ptr,u32) -> u32),
        entry!(0x00d6_9ae0, adjust_and_delete_00d69ae0(Ptr,u32) -> u32),
        entry!(0x00d6_9af0, deleting_destructor_00d69af0(Ptr,u8) -> Ptr),
        entry!(0x00d6_a1b0, adjust_and_delete_00d6a1b0(Ptr,u32) -> u32),
        entry!(0x00d6_a1c0, adjust_and_delete_00d6a1c0(Ptr,u32) -> u32),
        entry!(0x00d6_a1d0, adjust_and_delete_00d6a1d0(Ptr,u32) -> u32),
        entry!(0x00d6_a1e0, adjust_and_delete_00d6a1e0(Ptr,u32) -> u32),
        entry!(0x00d6_a1f0, deleting_destructor_00d6a1f0(Ptr,u8) -> Ptr),
        entry!(0x00d6_a880, adjust_and_delete_00d6a880(Ptr,u32) -> u32),
        entry!(0x00d6_a890, adjust_and_delete_00d6a890(Ptr,u32) -> u32),
        entry!(0x00d6_a8a0, adjust_and_delete_00d6a8a0(Ptr,u32) -> u32),
        entry!(0x00d6_a8b0, deleting_destructor_00d6a8b0(Ptr,u8) -> Ptr),
        entry!(0x00d6_ad70, adjust_and_delete_00d6ad70(Ptr,u32) -> u32),
        entry!(0x00d6_ad80, adjust_and_delete_00d6ad80(Ptr,u32) -> u32),
        entry!(0x00d6_ad90, adjust_and_delete_00d6ad90(Ptr,u32) -> u32),
        entry!(0x00d6_ada0, deleting_destructor_00d6ada0(Ptr,u8) -> Ptr),
        entry!(0x00d7_f060, deleting_destructor_00d7f060(Ptr,u8) -> Ptr),
        entry!(0x00d8_7fc0, adjust_and_delete_00d87fc0(Ptr,u32) -> u32),
        entry!(0x00d8_7fd0, adjust_and_delete_00d87fd0(Ptr,u32) -> u32),
        entry!(0x00d8_7fe0, adjust_and_delete_00d87fe0(Ptr,u32) -> u32),
        entry!(0x00d8_7ff0, adjust_and_delete_00d87ff0(Ptr,u32) -> u32),
        entry!(0x00d8_8000, deleting_destructor_00d88000(Ptr,u8) -> Ptr),
        entry!(0x00d8_8030, adjust_and_delete_00d88030(Ptr,u32) -> u32),
        entry!(0x00d9_7100, deleting_destructor_00d97100(Ptr,u8) -> Ptr),
        entry!(0x00d9_ee10, adjust_and_delete_00d9ee10(Ptr,u32) -> u32),
        entry!(0x00d9_ee20, deleting_destructor_00d9ee20(Ptr,u8) -> Ptr),
        entry!(0x00d9_fc70, deleting_destructor_00d9fc70(Ptr,u8) -> Ptr),
        entry!(0x00da_0860, deleting_destructor_00da0860(Ptr,u8) -> Ptr),
        entry!(0x00da_2d70, deleting_destructor_00da2d70(Ptr,u8) -> Ptr),
        entry!(0x00da_33d0, deleting_destructor_00da33d0(Ptr,u8) -> Ptr),
        entry!(0x00db_a580, deleting_destructor_00dba580(Ptr,u8) -> Ptr),
        entry!(0x00db_c640, deleting_destructor_00dbc640(Ptr,u8) -> Ptr),
        entry!(0x00db_d7f0, deleting_destructor_00dbd7f0(Ptr,u8) -> Ptr),
        entry!(0x00db_e760, deleting_destructor_00dbe760(Ptr,u8) -> Ptr),
        entry!(0x00dc_0f80, deleting_destructor_00dc0f80(Ptr,u8) -> Ptr),
        entry!(0x00dc_9a20, deleting_destructor_00dc9a20(Ptr,u8) -> Ptr),
        entry!(0x00dc_a190, deleting_destructor_00dca190(Ptr,u8) -> Ptr),
        entry!(0x00dc_a720, deleting_destructor_00dca720(Ptr,u8) -> Ptr),
        entry!(0x00dc_b960, deleting_destructor_00dcb960(Ptr,u8) -> Ptr),
        entry!(0x00dc_bf90, deleting_destructor_00dcbf90(Ptr,u8) -> Ptr),
        entry!(0x00dc_c100, deleting_destructor_00dcc100(Ptr,u8) -> Ptr),
        entry!(0x00dc_ca30, deleting_destructor_00dcca30(Ptr,u8) -> Ptr),
        entry!(0x00dc_d470, adjust_and_delete_00dcd470(Ptr,u32) -> u32),
        entry!(0x00dc_d480, deleting_destructor_00dcd480(Ptr,u8) -> Ptr),
        entry!(0x00dc_e9e0, deleting_destructor_00dce9e0(Ptr,u8) -> Ptr),
        entry!(0x00dd_0630, deleting_destructor_00dd0630(Ptr,u8) -> Ptr),
        entry!(0x00dd_55a0, deleting_destructor_00dd55a0(Ptr,u8) -> Ptr),
        entry!(0x00dd_5de0, deleting_destructor_00dd5de0(Ptr,u8) -> Ptr),
        entry!(0x00dd_9210, deleting_destructor_00dd9210(Ptr,u8) -> Ptr),
        entry!(0x00dd_9580, deleting_destructor_00dd9580(Ptr,u8) -> Ptr),
        entry!(0x00dd_a650, adjust_and_delete_00dda650(Ptr,u32) -> u32),
        entry!(0x00dd_a660, deleting_destructor_00dda660(Ptr,u8) -> Ptr),
        entry!(0x00dd_abb0, deleting_destructor_00ddabb0(Ptr,u8) -> Ptr),
        entry!(0x00dd_bec0, adjust_and_delete_00ddbec0(Ptr,u32) -> u32),
        entry!(0x00dd_bed0, deleting_destructor_00ddbed0(Ptr,u8) -> Ptr),
        entry!(0x00dd_c830, adjust_and_delete_00ddc830(Ptr,u32) -> u32),
        entry!(0x00dd_c840, deleting_destructor_00ddc840(Ptr,u8) -> Ptr),
        entry!(0x00dd_cbf0, adjust_and_delete_00ddcbf0(Ptr,u32) -> u32),
        entry!(0x00dd_cc00, adjust_and_delete_00ddcc00(Ptr,u32) -> u32),
        entry!(0x00dd_cc10, deleting_destructor_00ddcc10(Ptr,u8) -> Ptr),
        entry!(0x00dd_cd50, adjust_and_delete_00ddcd50(Ptr,u32) -> u32),
        entry!(0x00dd_cd60, adjust_and_delete_00ddcd60(Ptr,u32) -> u32),
        entry!(0x00dd_cd70, deleting_destructor_00ddcd70(Ptr,u8) -> Ptr),
        entry!(0x00dd_fb40, deleting_destructor_00ddfb40(Ptr,u8) -> Ptr),
        entry!(0x00de_3040, adjust_and_delete_00de3040(Ptr,u32) -> u32),
        entry!(0x00de_ef10, deleting_destructor_00deef10(Ptr,u8) -> Ptr),
        entry!(0x00de_f4c0, adjust_and_delete_00def4c0(Ptr,u32) -> u32),
        entry!(0x00de_f4d0, adjust_and_delete_00def4d0(Ptr,u32) -> u32),
        entry!(0x00de_f4e0, adjust_and_delete_00def4e0(Ptr,u32) -> u32),
        entry!(0x00de_f4f0, adjust_and_delete_00def4f0(Ptr,u32) -> u32),
        entry!(0x00de_f500, deleting_destructor_00def500(Ptr,u8) -> Ptr),
        entry!(0x00df_6db0, adjust_and_delete_00df6db0(Ptr,u32) -> u32),
        entry!(0x00df_6dc0, adjust_and_delete_00df6dc0(Ptr,u32) -> u32),
        entry!(0x00df_7190, adjust_and_delete_00df7190(Ptr,u32) -> u32),
        entry!(0x00df_71a0, adjust_and_delete_00df71a0(Ptr,u32) -> u32),
        entry!(0x00df_8930, adjust_and_delete_00df8930(Ptr,u32) -> u32),
        entry!(0x00df_8940, adjust_and_delete_00df8940(Ptr,u32) -> u32),
        entry!(0x00df_8950, adjust_and_delete_00df8950(Ptr,u32) -> u32),
        entry!(0x00df_b7b0, deleting_destructor_00dfb7b0(Ptr,u8) -> Ptr),
        entry!(0x00df_b8e0, deleting_destructor_00dfb8e0(Ptr,u8) -> Ptr),
        entry!(0x00df_bd40, deleting_destructor_00dfbd40(Ptr,u8) -> Ptr),
        entry!(0x00df_bd80, deleting_destructor_00dfbd80(Ptr,u8) -> Ptr),
        entry!(0x00df_be50, deleting_destructor_00dfbe50(Ptr,u8) -> Ptr),
        entry!(0x00df_bff0, deleting_destructor_00dfbff0(Ptr,u8) -> Ptr),
        entry!(0x00df_c1e0, deleting_destructor_00dfc1e0(Ptr,u8) -> Ptr),
        entry!(0x00df_c330, deleting_destructor_00dfc330(Ptr,u8) -> Ptr),
        entry!(0x00df_c490, deleting_destructor_00dfc490(Ptr,u8) -> Ptr),
        entry!(0x00df_c540, deleting_destructor_00dfc540(Ptr,u8) -> Ptr),
        entry!(0x00df_d080, deleting_destructor_00dfd080(Ptr,u8) -> Ptr),
        entry!(0x00df_d8d0, deleting_destructor_00dfd8d0(Ptr,u8) -> Ptr),
        entry!(0x00df_d900, deleting_destructor_00dfd900(Ptr,u8) -> Ptr),
        entry!(0x00df_d9e0, deleting_destructor_00dfd9e0(Ptr,u8) -> Ptr),
        entry!(0x00df_dc10, deleting_destructor_00dfdc10(Ptr,u8) -> Ptr),
        entry!(0x00df_dcf0, deleting_destructor_00dfdcf0(Ptr,u8) -> Ptr),
        entry!(0x00df_e050, deleting_destructor_00dfe050(Ptr,u8) -> Ptr),
        entry!(0x00df_e3e0, deleting_destructor_00dfe3e0(Ptr,u8) -> Ptr),
        entry!(0x00df_e4b0, deleting_destructor_00dfe4b0(Ptr,u8) -> Ptr),
        entry!(0x00df_e6b0, deleting_destructor_00dfe6b0(Ptr,u8) -> Ptr),
        entry!(0x00df_e940, deleting_destructor_00dfe940(Ptr,u8) -> Ptr),
        entry!(0x00df_ea70, deleting_destructor_00dfea70(Ptr,u8) -> Ptr),
        entry!(0x00df_eb10, deleting_destructor_00dfeb10(Ptr,u8) -> Ptr),
        entry!(0x00df_eb80, deleting_destructor_00dfeb80(Ptr,u8) -> Ptr),
        entry!(0x00df_edb0, deleting_destructor_00dfedb0(Ptr,u8) -> Ptr),
        entry!(0x00df_f080, deleting_destructor_00dff080(Ptr,u8) -> Ptr),
        entry!(0x00df_f440, adjust_and_delete_00dff440(Ptr,u32) -> u32),
        entry!(0x00df_f450, adjust_and_delete_00dff450(Ptr,u32) -> u32),
        entry!(0x00df_f810, deleting_destructor_00dff810(Ptr,u8) -> Ptr),
        entry!(0x00df_f840, deleting_destructor_00dff840(Ptr,u8) -> Ptr),
        entry!(0x00df_f930, deleting_destructor_00dff930(Ptr,u8) -> Ptr),
        entry!(0x00df_f960, adjust_and_delete_00dff960(Ptr,u32) -> u32),
        entry!(0x00df_f970, adjust_and_delete_00dff970(Ptr,u32) -> u32),
        entry!(0x00df_f980, adjust_and_delete_00dff980(Ptr,u32) -> u32),
        entry!(0x00df_f990, adjust_and_delete_00dff990(Ptr,u32) -> u32),
        entry!(0x00df_f9a0, adjust_and_delete_00dff9a0(Ptr,u32) -> u32),
        entry!(0x00df_fb00, deleting_destructor_00dffb00(Ptr,u8) -> Ptr),
        entry!(0x00df_bd70, adjust_and_delete_00dfbd70(Ptr, u32) -> Ptr),
        entry!(0x00df_cfc0, adjust_and_delete_00dfcfc0(Ptr, u32) -> Ptr),
        entry!(0x00df_fb30, adjust_and_delete_00dffb30(Ptr,u32) -> u32),
        entry!(0x00df_fb40, adjust_and_delete_00dffb40(Ptr,u32) -> u32),
        entry!(0x00df_fb50, adjust_and_delete_00dffb50(Ptr,u32) -> u32),
        entry!(0x00df_fb60, adjust_and_delete_00dffb60(Ptr,u32) -> u32),
        entry!(0x00df_fb70, adjust_and_delete_00dffb70(Ptr,u32) -> u32),
        entry!(0x00df_fd50, deleting_destructor_00dffd50(Ptr,u8) -> Ptr),
        entry!(0x00e0_0070, deleting_destructor_00e00070(Ptr,u8) -> Ptr),
        entry!(0x00e0_08e0, deleting_destructor_00e008e0(Ptr,u8) -> Ptr),
        entry!(0x00e0_0980, adjust_and_delete_00e00980(Ptr,u32) -> u32),
        entry!(0x00e0_0990, deleting_destructor_00e00990(Ptr,u8) -> Ptr),
        entry!(0x00e0_0c00, adjust_and_delete_00e00c00(Ptr,u32) -> u32),
        entry!(0x00e0_0c10, adjust_and_delete_00e00c10(Ptr,u32) -> u32),
        entry!(0x00e0_0c20, adjust_and_delete_00e00c20(Ptr,u32) -> u32),
        entry!(0x00e0_0c30, adjust_and_delete_00e00c30(Ptr,u32) -> u32),
        entry!(0x00e0_0c40, deleting_destructor_00e00c40(Ptr,u8) -> Ptr),
        entry!(0x00e0_0e40, deleting_destructor_00e00e40(Ptr,u8) -> Ptr),
        entry!(0x00e0_1010, deleting_destructor_00e01010(Ptr,u8) -> Ptr),
        entry!(0x00e0_1040, adjust_and_delete_00e01040(Ptr,u32) -> u32),
        entry!(0x00e0_12b0, adjust_and_delete_00e012b0(Ptr,u32) -> u32),
        entry!(0x00e0_12c0, adjust_and_delete_00e012c0(Ptr,u32) -> u32),
        entry!(0x00e0_12d0, adjust_and_delete_00e012d0(Ptr,u32) -> u32),
        entry!(0x00e0_12e0, adjust_and_delete_00e012e0(Ptr,u32) -> u32),
        entry!(0x00e0_12f0, deleting_destructor_00e012f0(Ptr,u8) -> Ptr),
        entry!(0x00e0_14d0, deleting_destructor_00e014d0(Ptr,u8) -> Ptr),
        entry!(0x00e0_17a0, deleting_destructor_00e017a0(Ptr,u8) -> Ptr),
        entry!(0x00e0_19a0, deleting_destructor_00e019a0(Ptr,u8) -> Ptr),
        entry!(0x00e0_1ac0, deleting_destructor_00e01ac0(Ptr,u8) -> Ptr),
        entry!(0x00e0_1be0, deleting_destructor_00e01be0(Ptr,u8) -> Ptr),
        entry!(0x00e0_1ca0, deleting_destructor_00e01ca0(Ptr,u8) -> Ptr),
        entry!(0x00e0_1dd0, deleting_destructor_00e01dd0(Ptr,u8) -> Ptr),
        entry!(0x00e0_2090, deleting_destructor_00e02090(Ptr,u8) -> Ptr),
        entry!(0x00e0_2230, deleting_destructor_00e02230(Ptr,u8) -> Ptr),
        entry!(0x00e0_2430, deleting_destructor_00e02430(Ptr,u8) -> Ptr),
        entry!(0x00e0_2e40, deleting_destructor_00e02e40(Ptr,u8) -> Ptr),
        entry!(0x00e0_49d0, deleting_destructor_00e049d0(Ptr,u8) -> Ptr),
        entry!(0x00e0_5090, deleting_destructor_00e05090(Ptr,u8) -> Ptr),
        entry!(0x00e0_5970, deleting_destructor_00e05970(Ptr,u8) -> Ptr),
        entry!(0x00e0_5bf0, deleting_destructor_00e05bf0(Ptr,u8) -> Ptr),
        entry!(0x00e0_66c0, deleting_destructor_00e066c0(Ptr,u8) -> Ptr),
        entry!(0x00e0_9640, deleting_destructor_00e09640(Ptr,u8) -> Ptr),
        entry!(0x00e0_ac80, deleting_destructor_00e0ac80(Ptr,u8) -> Ptr),
        entry!(0x00e2_4f70, deleting_destructor_00e24f70(Ptr,u8) -> Ptr),
        entry!(0x00e2_f210, deleting_destructor_00e2f210(Ptr,u8) -> Ptr),
        entry!(0x00e2_f240, deleting_destructor_00e2f240(Ptr,u8) -> Ptr),
        entry!(0x00e3_4920, deleting_destructor_00e34920(Ptr,u8) -> Ptr),
        entry!(0x00e3_b4a0, deleting_destructor_00e3b4a0(Ptr,u8) -> Ptr),
        entry!(0x00e3_c210, deleting_destructor_00e3c210(Ptr,u8) -> Ptr),
        entry!(0x00e3_dc40, adjust_and_delete_00e3dc40(Ptr,u32) -> u32),
        entry!(0x00e3_deb0, deleting_destructor_00e3deb0(Ptr,u8) -> Ptr),
        entry!(0x00e3_e7b0, deleting_destructor_00e3e7b0(Ptr,u8) -> Ptr),
        entry!(0x00e3_f8a0, deleting_destructor_00e3f8a0(Ptr,u8) -> Ptr),
        entry!(0x00e4_1050, deleting_destructor_00e41050(Ptr,u8) -> Ptr),
        entry!(0x00e4_50a0, adjust_and_delete_00e450a0(Ptr,u32) -> u32),
        entry!(0x00e4_50c0, deleting_destructor_00e450c0(Ptr,u8) -> Ptr),
        entry!(0x00e4_50f0, deleting_destructor_00e450f0(Ptr,u8) -> Ptr),
        entry!(0x00e4_6750, deleting_destructor_00e46750(Ptr,u8) -> Ptr),
        entry!(0x00e4_73c0, deleting_destructor_00e473c0(Ptr,u8) -> Ptr),
        entry!(0x00e4_ae20, deleting_destructor_00e4ae20(Ptr,u8) -> Ptr),
        entry!(0x00e4_af10, deleting_destructor_00e4af10(Ptr,u8) -> Ptr),
    ]
}
