use engine_core::prelude::*;
#[path = "../typed_ai/locks.rs"]
mod locks;
mod mobile;
use engine_core::typed::diff::Diff;
use engine_core::typed::leaf;
use engine_typed::ai::{projectile::Projectile, AI};

/// Fake addresses every vtable slot of a test object points at (`SLOT_BASE + slot`), each a
/// double returning 0.
pub const SLOT_BASE: u32 = 0x7F00_0000;
/// A double returning 1 (`IsActor` and other `bool` slots).
pub const RETURNS_TRUE: u32 = 0x7E00_0000;
/// The player singleton and the address of its `Projectile`-reachable field.
pub const PLAYER: u32 = 0x011d_ea3c;
pub const ALLOCATE: u32 = 0x0040_1000;
pub const TEST_FLAGS: u32 = 0x0044_4d00;
pub const SETTING_VALUE: u32 = 0x0040_3e20;
pub const BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
pub const GET_WEAPON: u32 = 0x0047_6c90;
pub const GET_BASE_OBJECT: u32 = 0x0041_81e0;
pub const GET_SHOOTER: u32 = 0x0087_4480;
pub const GET_DESIRED_TARGET: u32 = 0x009b_4440;

pub fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The leaf family is always active in this world.
pub fn native(address: u32) -> bool {
    static LEAVES: std::sync::OnceLock<std::collections::BTreeSet<u32>> =
        std::sync::OnceLock::new();
    LEAVES
        .get_or_init(|| {
            (leaf::LEAVES.funcs)()
                .into_iter()
                .map(|(at, _)| at)
                .collect()
        })
        .contains(&address)
}

/// The exe's data the functions read: the whole data range is mapped.
pub fn map_data(e: &mut Engine) {
    for page in (0x0100_0000..0x0120_0000).step_by(0x1000) {
        e.map(page, 0x1000);
    }
}

/// The stand-ins and the objects of every test's engine.
pub fn world(e: &mut Engine) {
    install(e, false);
}

fn install(e: &mut Engine, subclasses: bool) {
    static MEMBERS: std::sync::OnceLock<std::collections::BTreeSet<u32>> =
        std::sync::OnceLock::new();
    let members = MEMBERS.get_or_init(|| (AI.funcs)().into_iter().map(|(at, _)| at).collect());
    map_data(e);
    for &address in CALLEES {
        // Not the batch's own functions: in its test each is the function under test, which the
        // harness puts in place itself.
        if !native(address)
            && !BATCH.contains(&address)
            && !(subclasses && members.contains(&address))
        {
            e.register(address, |_, _| Ret::default());
        }
    }
    for slot in (0..0x800).step_by(4) {
        e.register(SLOT_BASE + slot, |_, _| Ret::default());
    }
    e.register(RETURNS_TRUE, |_, _| 1u32.into_ret());
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(SETTING_VALUE, |e, a| {
        // The setting's value, at +4 of the setting object.
        let _ = e;
        (a[0] + 4).into_ret()
    });
    e.register(BOOL_SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.register(0x0043_d4d0, |_, a| (a[0] + 4).into_ret());
    e.register(TEST_FLAGS, |e, a| {
        (e.mem.u32(a[0] + 0xC8) & a[1] != 0).into_ret()
    });
    e.register(GET_WEAPON, |e, a| e.mem.u32(a[0] + 0xF8).into_ret());
    e.register(GET_SHOOTER, |e, a| e.mem.u32(a[0] + 0xFC).into_ret());
    if !subclasses {
        e.register(GET_DESIRED_TARGET, |e, a| {
            e.mem.u32(a[0] + 0x100).into_ret()
        });
    }
    // A player object at the singleton, so a virtual call on it lands in a vtable.
    let player = object(e, 0x100);
    let position = point_object(e, [4.0, 5.0, 6.0]);
    answer(e, player, 0x1f4, position);
    let root = object(e, 0x40);
    answer(e, player, 0x1d0, root);
    e.mem.set_u32(PLAYER, player);
}

pub fn vtable(e: &mut Engine) -> u32 {
    let table = e.mem.alloc(0x800);
    for slot in (0..0x800).step_by(4) {
        e.mem.set_u32(table + slot, SLOT_BASE + slot);
    }
    table
}

pub fn object(e: &mut Engine, size: u32) -> u32 {
    let table = vtable(e);
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, table);
    object
}

pub fn projectile(e: &mut Engine) -> Ptr<Projectile> {
    let this = object(e, 0x160);
    // The 3D and the position many functions read through the vtable.
    let position = point_object(e, [1.0, 2.0, 3.0]);
    answer(e, this, 0x1f4, position);
    let root = object(e, 0x40);
    answer(e, this, 0x1d0, root);
    let child = object(e, 0x10);
    answer(e, root, 0xC, child);
    Ptr::new(this)
}

pub fn actor(e: &mut Engine) -> u32 {
    let actor = object(e, 0x200);
    set_slot(e, actor, 0x100, RETURNS_TRUE);
    // The embedded `Actor`/`MobileObject` vtables the actor value code calls through.
    let table = e.mem.u32(actor);
    for at in [0x88, 0x94, 0xA4] {
        e.mem.set_u32(actor + at, table);
    }
    actor
}

pub fn set_slot(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let table = e.mem.u32(object);
    e.mem.set_u32(table + slot, target);
}

/// The stub address of a slot answer: from the object and the slot, so both engines of a case
/// register the same one (a collision only means the later answer wins, the same on both).
pub fn answer_address(base: u32, object: u32, slot: u32) -> u32 {
    let mixed = object.wrapping_mul(0x9E37_79B9) ^ slot;
    base | ((mixed & 0x0003_FFFF) << 2)
}

/// Makes the virtual slot `slot` of `object` answer `value`.
pub fn answer(e: &mut Engine, object: u32, slot: u32, value: u32) {
    let address = answer_address(0x7A00_0000, object, slot);
    e.register_double(address, move |_, _| value.into_ret());
    set_slot(e, object, slot, address);
}

/// A 0xC-byte point holding `point`, for a slot that answers a position.
pub fn point_object(e: &mut Engine, point: [f32; 3]) -> u32 {
    let address = e.mem.alloc(0xC);
    for (i, value) in point.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *value);
    }
    address
}

pub fn stub(e: &mut Engine, address: u32, value: u32) {
    if native(address) {
        return;
    }
    e.register_double(address, move |_, _| value.into_ret());
}

pub fn stub_float(e: &mut Engine, address: u32, value: f64) {
    if native(address) {
        return;
    }
    e.register_double(address, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
}

pub fn sequence(e: &mut Engine, address: u32, values: Vec<u32>) {
    if native(address) {
        return;
    }
    let mut index = 0;
    e.register_double(address, move |_, _| {
        let value = values[index.min(values.len() - 1)];
        index += 1;
        value.into_ret()
    });
}

pub fn set_point(e: &mut Engine, address: u32, point: [f32; 3]) {
    for (i, value) in point.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *value);
    }
}

/// The common part of every test here: the AI family (this unit) and the leaf family (the helpers
/// it calls through `typed_call!`).
pub trait Common {
    fn common(self) -> Diff;
    fn with_projectile(self) -> Diff;
}

/// The batch's own addresses: their `typed_call!`s go by address here, each run direct by its
/// own test (the AI family is not named, so another family's native body in this test's call tree
/// can't drag in a family this file doesn't name).
pub const BATCH: &[u32] = &[
    0x009b_b970,
    0x009b_ba90,
    0x009b_bb40,
    0x009b_bc40,
    0x009b_bc70,
    0x009b_bef0,
    0x009b_c470,
    0x009b_c870,
    0x009b_c890,
    0x009b_c8c0,
    0x009b_c8f0,
    0x009b_ca60,
    0x009b_d540,
    0x009b_d560,
    0x009b_d580,
    0x009b_d5a0,
    0x009b_d5c0,
    0x009b_d760,
    0x009b_d780,
    0x009b_d830,
    0x009b_d860,
    0x009b_da10,
    0x009b_df60,
    0x009b_df80,
    0x009b_dff0,
    0x009b_e0a0,
    0x009b_eae0,
    0x009b_eb00,
    0x009b_ec10,
    0x009b_ec50,
    0x009b_ec90,
    0x009b_ecc0,
    0x009b_f190,
    0x009b_f300,
    0x009b_f370,
    0x009b_f470,
    0x009b_f5a0,
    0x009b_ffb0,
    0x009c_0050,
    0x009c_0070,
    0x009c_0090,
    0x009c_03f0,
    0x009c_0d80,
    0x009c_19e0,
    0x009c_1a00,
    0x009c_1a20,
    0x009c_1a50,
    0x009c_1a70,
    0x009c_1aa0,
    0x009c_1b00,
    0x009c_1b70,
    0x009c_20e0,
    0x009c_2c80,
    0x009c_2e60,
    0x009c_2e80,
    0x009c_2ff0,
    0x009c_30d0,
    0x009c_3190,
    0x009c_3930,
    0x009c_39e0,
    0x009c_3d90,
    0x009c_3e10,
    0x009c_3e60,
    0x009c_3ee0,
    0x009c_3f50,
    0x009c_3f90,
    0x009c_40c0,
    0x009c_43e0,
    0x009c_45d0,
    0x009c_47d0,
    0x009c_4920,
    0x009c_4a40,
    0x009c_4b60,
    0x009c_4c80,
    0x009c_4da0,
    0x009c_4e60,
    0x009c_4ec0,
    0x009c_4f90,
    0x009c_4ff0,
    0x009c_52f0,
    0x009c_5740,
    0x009c_5870,
    0x009c_58e0,
    0x009c_5af0,
    0x009c_5ba0,
    0x009c_5ee0,
    0x009c_5f30,
    0x009c_6030,
    0x009c_6160,
    0x009c_6330,
    0x009c_6440,
];

impl Common for Diff {
    fn with_projectile(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(CALLEES)
            .goes_by_address(&[ALLOCATE, 0x0042_ede0, 0x005d_e0f0, 0x0085_3130, 0x0040_77c0])
    }

    fn common(self) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(BATCH)
            .goes_by_address(CALLEES)
            .goes_by_address(&[
                0x0040_1000,
                0x0043_b610,
                0x0045_11e0,
                0x004a_e6a0,
                0x0081_0fd0,
                0x00ec_43fb,
            ])
    }
}

pub const CALLEES: &[u32] = &[
    0x0040_1030,
    0x0040_1170,
    0x0040_3e20,
    0x0040_4010,
    0x0040_6cc0,
    0x0040_7860,
    0x0040_8840,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_ebd0,
    0x0040_fba0,
    0x0040_fbf0,
    0x0041_3f40,
    0x0041_4430,
    0x0041_81e0,
    0x0041_8900,
    0x0041_a250,
    0x0042_0ba0,
    0x0042_26e0,
    0x0042_5fd0,
    0x0042_ce10,
    0x0042_f730,
    0x0042_f760,
    0x0042_f780,
    0x0043_0830,
    0x0043_6aa0,
    0x0043_7b90,
    0x0043_7c10,
    0x0043_90c0,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_9f50,
    0x0043_b1b0,
    0x0043_b300,
    0x0043_b4a0,
    0x0043_b4d0,
    0x0043_b4f0,
    0x0043_b540,
    0x0043_d410,
    0x0043_d4d0,
    0x0043_f8d0,
    0x0043_fa80,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0490,
    0x0044_1110,
    0x0044_4d00,
    0x0044_5750,
    0x0044_59e0,
    0x0044_6390,
    0x0044_edb0,
    0x0045_0b80,
    0x0045_18e0,
    0x0045_19d0,
    0x0045_3470,
    0x0045_3700,
    0x0045_37b0,
    0x0045_3a70,
    0x0045_43c0,
    0x0045_6610,
    0x0045_7880,
    0x0045_7910,
    0x0045_7990,
    0x0045_85f0,
    0x0045_8620,
    0x0045_86d0,
    0x0045_87f0,
    0x0045_8820,
    0x0045_8e20,
    0x0045_bb20,
    0x0045_bb80,
    0x0045_cd80,
    0x0045_cec0,
    0x0046_0140,
    0x0046_10f0,
    0x0046_1130,
    0x0046_9860,
    0x0046_ffb0,
    0x0047_4a80,
    0x0047_4cb0,
    0x0047_53d0,
    0x0047_6a80,
    0x0047_6ab0,
    0x0047_6b70,
    0x0047_6c70,
    0x0047_6c90,
    0x0047_7ba0,
    0x0048_3710,
    0x0048_39c0,
    0x0048_46a0,
    0x0048_4ab0,
    0x0048_73d0,
    0x0048_7f50,
    0x0048_cee0,
    0x0048_ebc0,
    0x0049_3bb0,
    0x0049_41c0,
    0x004a_0bd0,
    0x004a_0c10,
    0x004a_0c90,
    0x004a_1060,
    0x004a_1a10,
    0x004a_3760,
    0x004a_37b0,
    0x004a_3970,
    0x004a_39f0,
    0x004a_3a20,
    0x004a_3a40,
    0x004a_3a70,
    0x004a_3bc0,
    0x004a_3c20,
    0x004a_3d20,
    0x004a_3da0,
    0x004a_3e00,
    0x004a_3f10,
    0x004a_3f70,
    0x004a_3fb0,
    0x004a_3fe0,
    0x004a_40a0,
    0x004a_40c0,
    0x004a_40e0,
    0x004a_4100,
    0x004a_4140,
    0x004a_4180,
    0x004a_41c0,
    0x004a_41e0,
    0x004a_4220,
    0x004a_4240,
    0x004a_46b0,
    0x004a_7290,
    0x004a_8b00,
    0x004a_ae30,
    0x004a_d010,
    0x004a_e750,
    0x004b_29b0,
    0x004b_3890,
    0x004b_4500,
    0x004b_4d50,
    0x004b_5260,
    0x004b_54c0,
    0x004b_5820,
    0x004b_5950,
    0x004b_5980,
    0x004b_59d0,
    0x004b_59f0,
    0x004b_5a80,
    0x004b_61d0,
    0x004b_6ae0,
    0x004b_6b60,
    0x004b_6c20,
    0x004b_ae00,
    0x004b_cdb0,
    0x004b_cf60,
    0x004b_da70,
    0x004b_df00,
    0x004b_ed60,
    0x004b_ef60,
    0x004c_0bf0,
    0x004d_1360,
    0x004d_5c60,
    0x004e_8510,
    0x004f_b810,
    0x004f_d360,
    0x004f_d380,
    0x004f_d3c0,
    0x004f_d3e0,
    0x004f_d400,
    0x004f_d420,
    0x004f_d4f0,
    0x0050_0a20,
    0x0050_8070,
    0x0050_8100,
    0x0050_dd20,
    0x0051_1840,
    0x0051_7630,
    0x0052_2ba0,
    0x0052_4ac0,
    0x0052_4c90,
    0x0052_5420,
    0x0052_5430,
    0x0052_5b20,
    0x0054_1c80,
    0x0054_1cb0,
    0x0054_71e0,
    0x0054_8230,
    0x0055_32a0,
    0x0055_3300,
    0x0055_3b90,
    0x0055_af90,
    0x0055_d520,
    0x0056_09f0,
    0x0056_1800,
    0x0056_20e0,
    0x0056_4db0,
    0x0056_7400,
    0x0056_7790,
    0x0056_7ad0,
    0x0056_ded0,
    0x0056_e950,
    0x0056_f930,
    0x0057_02e0,
    0x0057_26e0,
    0x0057_4400,
    0x0057_5690,
    0x0057_5770,
    0x0057_57a0,
    0x0057_57d0,
    0x0057_5830,
    0x0057_8060,
    0x0057_8170,
    0x0057_84b0,
    0x0057_b1d0,
    0x0058_6130,
    0x0058_db10,
    0x0058_e790,
    0x0059_ce80,
    0x005a_c750,
    0x005a_e3d0,
    0x005b_5e40,
    0x005b_e5c0,
    0x005d_43c0,
    0x005d_be10,
    0x005d_be60,
    0x005d_bf20,
    0x005d_e080,
    0x005d_e0a0,
    0x005e_58f0,
    0x005f_36f0,
    0x005f_a310,
    0x0061_a2d0,
    0x0062_05a0,
    0x0062_0b80,
    0x0062_1ad0,
    0x0062_2a70,
    0x0062_3090,
    0x0062_31a0,
    0x0062_33c0,
    0x0062_4070,
    0x0062_40b0,
    0x0062_6660,
    0x0062_7920,
    0x0062_86d0,
    0x0062_aea0,
    0x0062_b520,
    0x0062_b8d0,
    0x0062_d350,
    0x0062_d4b0,
    0x0062_e150,
    0x0063_0b40,
    0x0063_1100,
    0x0063_2b40,
    0x0063_2c30,
    0x0063_2c60,
    0x0063_2ca0,
    0x0063_2ce0,
    0x0063_3c90,
    0x0063_f7b0,
    0x0064_4790,
    0x0064_4930,
    0x0064_5c20,
    0x0066_3b60,
    0x0066_b0d0,
    0x0066_e010,
    0x0066_e330,
    0x0066_ef20,
    0x0067_33e0,
    0x0068_38b0,
    0x0068_90b0,
    0x0068_a7d0,
    0x0068_a810,
    0x0068_a830,
    0x0069_6c30,
    0x006a_78f0,
    0x006a_9540,
    0x006a_b360,
    0x006c_a4e0,
    0x006d_2c20,
    0x006f_a820,
    0x0070_c3b0,
    0x0070_c440,
    0x0070_ec90,
    0x0071_6440,
    0x0071_7e50,
    0x007f_68a0,
    0x007f_6a20,
    0x0080_0190,
    0x0080_fb00,
    0x0081_0510,
    0x0081_0530,
    0x0081_0550,
    0x0081_0570,
    0x0081_0590,
    0x0081_05c0,
    0x0081_05e0,
    0x0081_0610,
    0x0081_0640,
    0x0081_0660,
    0x0081_26e0,
    0x0081_2870,
    0x0081_f1e0,
    0x0082_1640,
    0x0082_5c00,
    0x0082_ee10,
    0x0084_5cc0,
    0x0084_d030,
    0x0085_7230,
    0x0086_48a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a20,
    0x0086_4a60,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5ee0,
    0x0086_5f20,
    0x0086_5ff0,
    0x0087_4480,
    0x0087_b760,
    0x0087_f390,
    0x0088_5bd0,
    0x0088_5d70,
    0x0088_8960,
    0x0088_b0a0,
    0x0089_9cb0,
    0x0089_a760,
    0x0089_d640,
    0x0089_d900,
    0x008a_8870,
    0x008a_88b0,
    0x008a_c890,
    0x008a_ce90,
    0x008a_ff10,
    0x008b_3d70,
    0x008b_3ef0,
    0x008b_8290,
    0x008b_87a0,
    0x008b_bc10,
    0x008b_c700,
    0x008c_1c30,
    0x008c_1c60,
    0x008c_71b0,
    0x008c_7aa0,
    0x008c_dd90,
    0x008d_6f30,
    0x008d_7510,
    0x008d_8b80,
    0x0090_5330,
    0x0092_eb50,
    0x0092_ec40,
    0x0092_ed60,
    0x0092_f260,
    0x0093_06d0,
    0x0093_1d70,
    0x0093_1d90,
    0x0093_1ed0,
    0x0093_2880,
    0x0093_2a00,
    0x0093_2b70,
    0x0093_2d60,
    0x0093_2f60,
    0x0095_0bb0,
    0x0096_11e0,
    0x0096_3eb0,
    0x0096_5620,
    0x0096_6980,
    0x0096_69c0,
    0x0096_6a00,
    0x0096_8670,
    0x0096_8f90,
    0x0096_a2d0,
    0x0096_d450,
    0x0096_d470,
    0x0097_5300,
    0x0097_7770,
    0x0097_9070,
    0x0097_9260,
    0x0097_95c0,
    0x0097_f720,
    0x009a_51e0,
    0x009a_52f0,
    0x009a_6080,
    0x009a_7c40,
    0x009a_7f80,
    0x009a_9350,
    0x009a_b090,
    0x009a_b9a0,
    0x009a_be40,
    0x009a_c9c0,
    0x009b_2c90,
    0x009b_2db0,
    0x009b_2e30,
    0x009b_31f0,
    0x009b_3400,
    0x009b_3490,
    0x009b_4020,
    0x009b_4440,
    0x009b_4d90,
    0x009b_5650,
    0x009b_7010,
    0x009b_7af0,
    0x009b_88a0,
    0x009b_88c0,
    0x009b_88e0,
    0x009b_af30,
    0x009b_b6d0,
    0x009c_3d90,
    0x009c_3e10,
    0x009c_3e60,
    0x009c_40c0,
    0x009c_4e60,
    0x009c_4ec0,
    0x009c_4f90,
    0x009c_5af0,
    0x009c_5ba0,
    0x009c_5ee0,
    0x009c_6380,
    0x009c_6440,
    0x009c_71c0,
    0x009c_8b90,
    0x009c_8c40,
    0x009c_8cc0,
    0x009c_8d60,
    0x00a5_82f0,
    0x00a5_9400,
    0x00a5_9660,
    0x00a5_a040,
    0x00a6_d2d0,
    0x00a8_6bf0,
    0x00aa_13e0,
    0x00ad_7480,
    0x00ad_8830,
    0x00ad_88f0,
    0x00ad_8b60,
    0x00ad_8ce0,
    0x00ad_8d10,
    0x00ad_8da0,
    0x00ad_8f20,
    0x00b5_eed0,
    0x00b6_b910,
    0x00b6_bb30,
    0x00c4_b8a0,
    0x00c6_6230,
    0x00c6_6be0,
    0x00c6_9ee0,
    0x00c6_9f50,
    0x00c6_a040,
    0x00c6_a0b0,
    0x00c6_a120,
    0x00c6_a190,
    0x00c6_a350,
    0x00c6_a3d0,
    0x00c6_a4c0,
    0x00c6_d7a0,
    0x00c6_da50,
    0x00c6_de10,
    0x00c7_0c90,
    0x00c7_41e0,
    0x00c7_f690,
    0x00c7_fa90,
    0x00c8_4f10,
    0x00c8_55f0,
    0x00c8_5ef0,
    0x00c9_0510,
    0x00ec_62c0,
];

pub fn subclass(e: &mut Engine) -> u32 {
    install(e, true);
    defaults(e);
    mobile::mobile_base_destruction(e);
    locks::install(e);
    const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    const MANAGER: u32 = 0x011f_1958;
    const THREAT_MAP: u32 = 0x14;
    const BUCKETS: u32 = 4;
    const TABLE: u32 = 8;
    const WORD_SIZE: u32 = 4;
    const GET_THREAT_MAP: u32 = 0x0082_5c00;
    let manager = object(e, THREAT_MAP + WORD_SIZE);
    let threats = object(e, 0x20);
    let table = e.mem.alloc(WORD_SIZE);
    e.mem.set_u32(MANAGER, manager);
    e.mem.set_u32(manager + THREAT_MAP, threats);
    e.mem.set_u32(threats + BUCKETS, 1);
    e.mem.set_u32(threats + TABLE, table);
    e.register(GET_THREAT_MAP, |e, a| {
        e.mem.u32(a[0] + THREAT_MAP).into_ret()
    });
    let base = object(e, 0x100);
    e.register_double(GET_BASE_OBJECT, move |_, _| base.into_ret());
    const NODE_FLAGS: u32 = 0x0062_4b70;
    e.register(NODE_FLAGS, |_, _| Ret::default());
    const EXTRA_LIST: u32 = 0x005d_43c0;
    const EXTRA_LIST_OFFSET: u32 = 0x44;
    e.register(EXTRA_LIST, |_, a| (a[0] + EXTRA_LIST_OFFSET).into_ret());
    const ALLOCATE_BYTES: u32 = 0x00aa_1070;
    e.register(ALLOCATE_BYTES, |e, a| e.mem.alloc(a[0]).into_ret());
    const PROCESS_ARRAY: u32 = 0x011e_0e80 + 4;
    const DATA: u32 = 4;
    const CAPACITY: u32 = 8;
    const LENGTH: u32 = 0xa;
    const HEADS: u32 = 0x10;
    const TAILS: u32 = 0x20;
    const LEVELS: u32 = 4;
    const WORD: u32 = 4;
    let elements = e.mem.alloc(WORD * LEVELS);
    e.mem.set_u32(PROCESS_ARRAY + DATA, elements);
    e.mem.set_u16(PROCESS_ARRAY + CAPACITY, 4);
    e.mem.set_u16(PROCESS_ARRAY + LENGTH, 4);
    for level in 0..LEVELS {
        e.mem.set_u32(PROCESS_ARRAY + HEADS + WORD * level, level);
        e.mem.set_u32(PROCESS_ARRAY + TAILS + WORD * level, level);
    }
    projectile(e).addr()
}

pub fn defaults(e: &mut Engine) {
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f32(0x0102_2958, 10000.0);
    e.mem.set_u32(0x011f_426c, 1.0f32.to_bits());
    e.mem.set_f64(0x0105_1678, 1.5);
}

pub fn launch(e: &mut Engine, this: u32, heading: f32, elevation: f32) -> Vec<u32> {
    const DAMAGE: u32 = 0x9c;
    const DAMAGE_SLOT: u32 = 0x10;
    const COUNT: u32 = 0x0052_5b20;
    let weapon = e.mem.alloc(0x200);
    let component = object(e, 0x10);
    e.mem.set_u32(weapon + DAMAGE, e.mem.u32(component));
    answer(e, component, DAMAGE_SLOT, 30);
    stub(e, COUNT, 3);
    let base = object(e, 0x100);
    vec![
        this,
        base,
        0,
        weapon,
        1.0f32.to_bits(),
        2.0f32.to_bits(),
        3.0f32.to_bits(),
        heading.to_bits(),
        elevation.to_bits(),
    ]
}

pub fn buffer(e: &mut Engine) -> u32 {
    let buffer = object(e, 0x100);
    answer(e, buffer, 0, 0x11);
    buffer
}
