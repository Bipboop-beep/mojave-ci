//! Native implementations of 25 dynamic static initializers from `unplaced-b` Group B5.

use engine_core::prelude::*;

const EH_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const USER_TRAIT_MAP_GAME_BUCKETS: u32 = 0x25;
const USER_TRAIT_MAP_BUCKETS: u32 = 1021;
const REACTION_MAP_GAME_BUCKETS: u32 = 0x25;
const REACTION_MAP_BUCKETS: u32 = 8191;

/// One operation in a table-driven static object initializer.
#[derive(Clone, Copy)]
enum InitStep {
    /// Allocates a 12-byte object (`00401000`), runs `0040c150(block, first, second)`, and stores the pointer in `global`.
    Object(u32, u32, u32),
    /// Writes `value` directly into `global`.
    Store(u32, u32),
}

fn run_steps(e: &mut Engine, steps: &[InitStep]) {
    for &step in steps {
        match step {
            InitStep::Object(global, first, second) => {
                let block = typed_call!(
                    super::FAMILY,
                    0x0040_1000,
                    super::crt_a::operator_new(e, 0xc)
                )
                .addr();
                let object = if block != 0 {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_c150,
                        crate::magic::methods::construct(e, Ptr::new(block), first, second)
                    )
                    .addr()
                } else {
                    0
                };
                e.set_global::<u32>(global, object);
            }
            InitStep::Store(global, value) => e.set_global::<u32>(global, value),
        }
    }
}

fn atexit(e: &mut Engine, func: u32) {
    typed_call!(
        super::FAMILY,
        0x00ec_658f,
        super::runtime::atexit(e, Ptr::new(func))
    );
}

fn user_trait_map_buckets() -> u32 {
    match std::env::var("NV_MENU_REACTION_BUCKETS").as_deref() {
        Ok("0") => USER_TRAIT_MAP_GAME_BUCKETS,
        _ => USER_TRAIT_MAP_BUCKETS,
    }
}

fn reaction_map_buckets() -> u32 {
    match std::env::var("NV_MENU_REACTION_BUCKETS").as_deref() {
        Ok("0") => REACTION_MAP_GAME_BUCKETS,
        _ => REACTION_MAP_BUCKETS,
    }
}

fn increment_if_present(e: &mut Engine, global: u32) {
    if e.global::<u32>(global) != 0 {
        let field = e.global::<u32>(global).wrapping_add(0x158);
        e.call(INTERLOCKED_INCREMENT, &args![field.wrapping_add(4)]);
    }
}

fn store_vec16(e: &mut Engine, global: u32, words: [u32; 4]) {
    for (i, word) in words.into_iter().enumerate() {
        e.set_global::<u32>(global.wrapping_add(4 * u32::try_from(i).unwrap()), word);
    }
}

const CONSTRUCTED_OBJECT_BLOCKS: [(u32, u32, u32); 28] = [
    (0x011d_51d0, 0x0106_367c, 0x0104_8458),
    (0x011d_51d4, 0x0106_3670, 0x0105_9d60),
    (0x011d_51d8, 0x0106_3654, 0x0106_3664),
    (0x011d_51dc, 0x0106_3634, 0x0106_3644),
    (0x011d_51e0, 0x0106_3628, 0x0104_7514),
    (0x011d_51e4, 0x0106_3618, 0x0104_1730),
    (0x011d_51e8, 0x0106_3604, 0x0106_3610),
    (0x011d_51ec, 0x0106_35e4, 0x0106_35f4),
    (0x011d_51f0, 0x0106_35d4, 0x0104_4fd8),
    (0x011d_51f4, 0x0106_35c8, 0x0104_4fd4),
    (0x011d_51f8, 0x0106_35ac, 0x0106_35bc),
    (0x011d_51fc, 0x0106_3590, 0x0106_35a0),
    (0x011d_5200, 0x0106_3584, 0x0104_7484),
    (0x011d_5204, 0x0106_3568, 0x0106_3578),
    (0x011d_5208, 0x0106_3550, 0x0106_3560),
    (0x011d_520c, 0x0106_3540, 0x0104_0ad0),
    (0x011d_5210, 0x0106_352c, 0x0106_3538),
    (0x011d_5214, 0x0106_3510, 0x0106_3520),
    (0x011d_5218, 0x0106_34f4, 0x0106_3504),
    (0x011d_521c, 0x0106_34d8, 0x0106_34e8),
    (0x011d_5220, 0x0106_34bc, 0x0106_34cc),
    (0x011d_5224, 0x0106_34a0, 0x0106_34b0),
    (0x011d_5228, 0x0106_3484, 0x0106_3494),
    (0x011d_522c, 0x0106_3468, 0x0106_3478),
    (0x011d_5230, 0x0106_344c, 0x0106_345c),
    (0x011d_5234, 0x0106_343c, 0x0106_1670),
    (0x011d_5238, 0x0106_3420, 0x0106_3430),
    (0x011d_523c, 0x0106_340c, 0x0106_3418),
];

const STATIC_STEPS_GROUP_A: [InitStep; 4] = [
    InitStep::Object(0x011d_5730, 0x0106_36e4, 0x0106_36f4),
    InitStep::Object(0x011d_5734, 0x0106_36cc, 0x0106_36dc),
    InitStep::Object(0x011d_5738, 0x0106_36b0, 0x0106_36c0),
    InitStep::Object(0x011d_573c, 0x0106_368c, 0x0106_369c),
];

const STATIC_STEPS_GROUP_B: [InitStep; 237] = [
    InitStep::Object(0x011d_52f4, 0x0106_3f4c, 0x0106_3f54),
    InitStep::Object(0x011d_52f8, 0x0106_3f40, 0x0106_3f48),
    InitStep::Object(0x011d_52fc, 0x0106_3f34, 0x0106_3f3c),
    InitStep::Object(0x011d_5300, 0x0106_3f28, 0x0106_3f30),
    InitStep::Object(0x011d_5304, 0x0106_3f1c, 0x0106_3f24),
    InitStep::Object(0x011d_5308, 0x0106_3f10, 0x0106_3f18),
    InitStep::Object(0x011d_530c, 0x0106_3f04, 0x0106_3f0c),
    InitStep::Object(0x011d_5310, 0x0106_3ef8, 0x0106_3f00),
    InitStep::Object(0x011d_5314, 0x0106_3eec, 0x0106_3ef4),
    InitStep::Object(0x011d_5318, 0x0106_3ee0, 0x0106_3ee8),
    InitStep::Object(0x011d_531c, 0x0106_3ed8, 0x0102_0760),
    InitStep::Object(0x011d_5320, 0x0106_3ecc, 0x0103_45e0),
    InitStep::Object(0x011d_5324, 0x0106_3ebc, 0x0106_3ec8),
    InitStep::Object(0x011d_5328, 0x0106_3ea8, 0x0106_3eb0),
    InitStep::Object(0x011d_532c, 0x0106_3e9c, 0x0106_3ea4),
    InitStep::Object(0x011d_5330, 0x0106_3e90, 0x0106_3e98),
    InitStep::Object(0x011d_5334, 0x0106_3e88, 0x0102_d288),
    InitStep::Object(0x011d_5338, 0x0106_3e7c, 0x0106_3e84),
    InitStep::Object(0x011d_533c, 0x0106_3e70, 0x0106_3e78),
    InitStep::Object(0x011d_5340, 0x0106_3e64, 0x0106_3e6c),
    InitStep::Object(0x011d_5344, 0x0106_3e5c, 0x0101_7b68),
    InitStep::Object(0x011d_5348, 0x0106_3e50, 0x0106_3e58),
    InitStep::Object(0x011d_534c, 0x0106_3e44, 0x0106_3e4c),
    InitStep::Object(0x011d_5350, 0x0106_3e38, 0x0106_3e40),
    InitStep::Object(0x011d_5354, 0x0106_3e2c, 0x0106_3e34),
    InitStep::Object(0x011d_5358, 0x0106_3e1c, 0x0106_3e28),
    InitStep::Object(0x011d_535c, 0x0106_3e0c, 0x0106_3e18),
    InitStep::Object(0x011d_5360, 0x0106_3df8, 0x0106_3e04),
    InitStep::Object(0x011d_5364, 0x0106_3de4, 0x0106_3df0),
    InitStep::Object(0x011d_5368, 0x0106_3dd8, 0x0106_3de0),
    InitStep::Object(0x011d_536c, 0x0106_3dcc, 0x0106_3dd4),
    InitStep::Object(0x011d_5370, 0x0106_3dc0, 0x0106_3dc8),
    InitStep::Object(0x011d_5374, 0x0106_3db4, 0x0106_3dbc),
    InitStep::Object(0x011d_5378, 0x0106_3da8, 0x0106_3db0),
    InitStep::Object(0x011d_537c, 0x0106_3da0, 0x0103_9560),
    InitStep::Object(0x011d_5380, 0x0106_3d94, 0x0106_3d9c),
    InitStep::Object(0x011d_5384, 0x0106_3d88, 0x0106_3d90),
    InitStep::Object(0x011d_5388, 0x0106_3d80, 0x0103_9564),
    InitStep::Object(0x011d_538c, 0x0106_3d6c, 0x0106_3d7c),
    InitStep::Object(0x011d_5390, 0x0106_3d58, 0x0106_3d68),
    InitStep::Object(0x011d_5394, 0x0106_3d48, 0x0106_3d54),
    InitStep::Object(0x011d_5398, 0x0106_3d34, 0x0106_3d40),
    InitStep::Object(0x011d_539c, 0x0106_3d24, 0x0101_3444),
    InitStep::Object(0x011d_53a0, 0x0106_3d1c, 0x0104_49d8),
    InitStep::Object(0x011d_53a4, 0x0106_3d14, 0x0104_49dc),
    InitStep::Object(0x011d_53a8, 0x0106_3d08, 0x0106_3d10),
    InitStep::Object(0x011d_53ac, 0x0106_3cfc, 0x0106_3d04),
    InitStep::Object(0x011d_53b0, 0x0106_3cf0, 0x0106_3cf8),
    InitStep::Object(0x011d_53b4, 0x0106_3ce8, 0x0101_7b64),
    InitStep::Object(0x011d_53b8, 0x0106_3cdc, 0x0106_3ce4),
    InitStep::Object(0x011d_53bc, 0x0106_3ccc, 0x0106_3cd8),
    InitStep::Object(0x011d_53c0, 0x0106_3cc0, 0x0104_4c28),
    InitStep::Object(0x011d_53c4, 0x0106_3cb0, 0x0106_3cbc),
    InitStep::Object(0x011d_53c8, 0x0106_3c9c, 0x0106_3ca8),
    InitStep::Object(0x011d_53cc, 0x0106_3c88, 0x0106_3c94),
    InitStep::Object(0x011d_53d0, 0x0106_3c74, 0x0106_3c80),
    InitStep::Object(0x011d_53d4, 0x0106_3c60, 0x0106_3c6c),
    InitStep::Object(0x011d_53d8, 0x0106_3c54, 0x0105_b634),
    InitStep::Object(0x011d_53dc, 0x0106_3c48, 0x0106_3c50),
    InitStep::Object(0x011d_53e0, 0x0106_3c3c, 0x0106_3c44),
    InitStep::Object(0x011d_53e4, 0x0106_3c30, 0x0106_3c38),
    InitStep::Object(0x011d_53e8, 0x0106_3c24, 0x0106_3c2c),
    InitStep::Object(0x011d_53ec, 0x0106_3c18, 0x0106_3c20),
    InitStep::Object(0x011d_53f0, 0x0106_3c0c, 0x0106_3c14),
    InitStep::Object(0x011d_53f4, 0x0106_3c00, 0x0106_3c08),
    InitStep::Object(0x011d_53f8, 0x0106_3bf4, 0x0106_3bfc),
    InitStep::Object(0x011d_53fc, 0x0106_3be8, 0x0106_3bf0),
    InitStep::Object(0x011d_5400, 0x0106_3bdc, 0x0106_3be4),
    InitStep::Object(0x011d_5404, 0x0106_3bcc, 0x0106_3bd8),
    InitStep::Object(0x011d_5408, 0x0106_3bb8, 0x0106_3bc4),
    InitStep::Object(0x011d_540c, 0x0106_3ba4, 0x0106_3bb0),
    InitStep::Object(0x011d_5410, 0x0106_3b90, 0x0106_3b9c),
    InitStep::Object(0x011d_5414, 0x0106_3b7c, 0x0106_3b88),
    InitStep::Object(0x011d_5418, 0x0106_3b68, 0x0106_3b74),
    InitStep::Object(0x011d_541c, 0x0106_3b54, 0x0106_3b60),
    InitStep::Object(0x011d_5420, 0x0106_3b40, 0x0106_3b4c),
    InitStep::Object(0x011d_5424, 0x0106_3b2c, 0x0106_3b38),
    InitStep::Object(0x011d_5428, 0x0106_3b1c, 0x0106_3b24),
    InitStep::Object(0x011d_542c, 0x0106_3b08, 0x0106_3b14),
    InitStep::Object(0x011d_5430, 0x0106_3af4, 0x0106_3b00),
    InitStep::Object(0x011d_5434, 0x0106_3ae0, 0x0106_3aec),
    InitStep::Object(0x011d_5438, 0x0106_3acc, 0x0106_3ad8),
    InitStep::Object(0x011d_543c, 0x0106_3ab8, 0x0106_3ac4),
    InitStep::Store(0x011d_5440, 0x0000_0000),
    InitStep::Store(0x011d_5444, 0x0000_0000),
    InitStep::Object(0x011d_5448, 0x0106_3aa8, 0x0106_3ab4),
    InitStep::Object(0x011d_544c, 0x0106_3a9c, 0x0106_3aa4),
    InitStep::Object(0x011d_5450, 0x0106_3a90, 0x0106_3a98),
    InitStep::Store(0x011d_5454, 0x0000_0000),
    InitStep::Store(0x011d_5458, 0x0000_0000),
    InitStep::Store(0x011d_545c, 0x0000_0000),
    InitStep::Store(0x011d_5460, 0x0000_0000),
    InitStep::Store(0x011d_5464, 0x0000_0000),
    InitStep::Store(0x011d_5468, 0x0000_0000),
    InitStep::Store(0x011d_546c, 0x0000_0000),
    InitStep::Store(0x011d_5470, 0x0000_0000),
    InitStep::Store(0x011d_5474, 0x0000_0000),
    InitStep::Store(0x011d_5478, 0x0000_0000),
    InitStep::Store(0x011d_547c, 0x0000_0000),
    InitStep::Object(0x011d_5480, 0x0106_3a84, 0x0106_3a8c),
    InitStep::Object(0x011d_5484, 0x0106_3a78, 0x0106_3a80),
    InitStep::Object(0x011d_5488, 0x0106_3a6c, 0x0106_3a74),
    InitStep::Store(0x011d_548c, 0x0000_0000),
    InitStep::Store(0x011d_5490, 0x0000_0000),
    InitStep::Store(0x011d_5494, 0x0000_0000),
    InitStep::Store(0x011d_5498, 0x0000_0000),
    InitStep::Store(0x011d_549c, 0x0000_0000),
    InitStep::Store(0x011d_54a0, 0x0000_0000),
    InitStep::Store(0x011d_54a4, 0x0000_0000),
    InitStep::Store(0x011d_54a8, 0x0000_0000),
    InitStep::Store(0x011d_54ac, 0x0000_0000),
    InitStep::Store(0x011d_54b0, 0x0000_0000),
    InitStep::Store(0x011d_54b4, 0x0000_0000),
    InitStep::Store(0x011d_54b8, 0x0000_0000),
    InitStep::Object(0x011d_54bc, 0x0106_3a60, 0x0106_3cbc),
    InitStep::Store(0x011d_54c0, 0x0000_0000),
    InitStep::Store(0x011d_54c4, 0x0000_0000),
    InitStep::Store(0x011d_54c8, 0x0000_0000),
    InitStep::Store(0x011d_54cc, 0x0000_0000),
    InitStep::Store(0x011d_54d0, 0x0000_0000),
    InitStep::Store(0x011d_54d4, 0x0000_0000),
    InitStep::Store(0x011d_54d8, 0x0000_0000),
    InitStep::Store(0x011d_54dc, 0x0000_0000),
    InitStep::Store(0x011d_54e0, 0x0000_0000),
    InitStep::Store(0x011d_54e4, 0x0000_0000),
    InitStep::Object(0x011d_54e8, 0x0106_3a54, 0x0106_3ac4),
    InitStep::Store(0x011d_54ec, 0x0000_0000),
    InitStep::Store(0x011d_54f0, 0x0000_0000),
    InitStep::Store(0x011d_54f4, 0x0000_0000),
    InitStep::Store(0x011d_54f8, 0x0000_0000),
    InitStep::Store(0x011d_54fc, 0x0000_0000),
    InitStep::Store(0x011d_5500, 0x0000_0000),
    InitStep::Store(0x011d_5504, 0x0000_0000),
    InitStep::Store(0x011d_5508, 0x0000_0000),
    InitStep::Store(0x011d_550c, 0x0000_0000),
    InitStep::Store(0x011d_5510, 0x0000_0000),
    InitStep::Store(0x011d_5514, 0x0000_0000),
    InitStep::Store(0x011d_5518, 0x0000_0000),
    InitStep::Store(0x011d_551c, 0x0000_0000),
    InitStep::Store(0x011d_5520, 0x0000_0000),
    InitStep::Object(0x011d_5524, 0x0106_3a3c, 0x0106_3a4c),
    InitStep::Store(0x011d_5528, 0x0000_0000),
    InitStep::Store(0x011d_552c, 0x0000_0000),
    InitStep::Object(0x011d_5530, 0x0106_3a24, 0x0106_3a34),
    InitStep::Object(0x011d_5534, 0x0106_3a18, 0x0106_3a20),
    InitStep::Object(0x011d_5538, 0x0106_3a08, 0x0106_3a14),
    InitStep::Object(0x011d_553c, 0x0106_39f4, 0x0106_3a04),
    InitStep::Store(0x011d_5540, 0x0000_0000),
    InitStep::Object(0x011d_5544, 0x0106_39e4, 0x0106_39ec),
    InitStep::Store(0x011d_5548, 0x0000_0000),
    InitStep::Object(0x011d_554c, 0x0106_39c8, 0x0106_39d8),
    InitStep::Store(0x011d_5550, 0x0000_0000),
    InitStep::Object(0x011d_5554, 0x0106_39b8, 0x0105_9d50),
    InitStep::Store(0x011d_5558, 0x0000_0000),
    InitStep::Store(0x011d_555c, 0x0000_0000),
    InitStep::Object(0x011d_5560, 0x0106_399c, 0x0106_39ac),
    InitStep::Object(0x011d_5564, 0x0106_3988, 0x0106_3994),
    InitStep::Store(0x011d_5568, 0x0000_0000),
    InitStep::Store(0x011d_556c, 0x0000_0000),
    InitStep::Object(0x011d_5570, 0x0106_3978, 0x0106_3980),
    InitStep::Object(0x011d_5574, 0x0106_3960, 0x0106_3970),
    InitStep::Object(0x011d_5578, 0x0106_3948, 0x0106_3958),
    InitStep::Store(0x011d_557c, 0x0000_0000),
    InitStep::Object(0x011d_5580, 0x0106_3938, 0x0106_39ec),
    InitStep::Store(0x011d_5584, 0x0000_0000),
    InitStep::Store(0x011d_5588, 0x0000_0000),
    InitStep::Store(0x011d_558c, 0x0000_0000),
    InitStep::Store(0x011d_5590, 0x0000_0000),
    InitStep::Store(0x011d_5594, 0x0000_0000),
    InitStep::Store(0x011d_5598, 0x0000_0000),
    InitStep::Store(0x011d_559c, 0x0000_0000),
    InitStep::Store(0x011d_55a0, 0x0000_0000),
    InitStep::Store(0x011d_55a4, 0x0000_0000),
    InitStep::Object(0x011d_55a8, 0x0106_3920, 0x0106_3930),
    InitStep::Store(0x011d_55ac, 0x0000_0000),
    InitStep::Object(0x011d_55b0, 0x0106_390c, 0x0106_3918),
    InitStep::Store(0x011d_55b4, 0x0000_0000),
    InitStep::Object(0x011d_55b8, 0x0106_38fc, 0x0106_3908),
    InitStep::Object(0x011d_55bc, 0x0106_38e4, 0x0106_38f4),
    InitStep::Store(0x011d_55c0, 0x0000_0000),
    InitStep::Object(0x011d_55c4, 0x0106_38d0, 0x0106_38dc),
    InitStep::Store(0x011d_55c8, 0x0000_0000),
    InitStep::Object(0x011d_55cc, 0x0106_38b8, 0x0106_38c4),
    InitStep::Object(0x011d_55d0, 0x0106_38a4, 0x0106_38b0),
    InitStep::Store(0x011d_55d4, 0x0000_0000),
    InitStep::Store(0x011d_55d8, 0x0000_0000),
    InitStep::Store(0x011d_55dc, 0x0000_0000),
    InitStep::Store(0x011d_55e0, 0x0000_0000),
    InitStep::Store(0x011d_55e4, 0x0000_0000),
    InitStep::Store(0x011d_55e8, 0x0000_0000),
    InitStep::Store(0x011d_55ec, 0x0000_0000),
    InitStep::Store(0x011d_55f0, 0x0000_0000),
    InitStep::Store(0x011d_55f4, 0x0000_0000),
    InitStep::Store(0x011d_55f8, 0x0000_0000),
    InitStep::Store(0x011d_55fc, 0x0000_0000),
    InitStep::Store(0x011d_5600, 0x0000_0000),
    InitStep::Object(0x011d_5604, 0x0106_3898, 0x0105_e954),
    InitStep::Store(0x011d_5608, 0x0000_0000),
    InitStep::Object(0x011d_560c, 0x0106_3888, 0x0106_3890),
    InitStep::Object(0x011d_5610, 0x0106_3880, 0x0101_d92c),
    InitStep::Object(0x011d_5614, 0x0106_386c, 0x0106_3878),
    InitStep::Store(0x011d_5618, 0x0000_0000),
    InitStep::Object(0x011d_561c, 0x0106_3864, 0x0104_8444),
    InitStep::Store(0x011d_5620, 0x0000_0000),
    InitStep::Object(0x011d_5624, 0x0106_3858, 0x0104_843c),
    InitStep::Store(0x011d_5628, 0x0000_0000),
    InitStep::Object(0x011d_562c, 0x0106_3850, 0x0104_4c90),
    InitStep::Object(0x011d_5630, 0x0106_3848, 0x0101_d924),
    InitStep::Object(0x011d_5634, 0x0106_3838, 0x0106_3840),
    InitStep::Object(0x011d_5638, 0x0106_3824, 0x0106_3830),
    InitStep::Object(0x011d_563c, 0x0106_3818, 0x0106_2100),
    InitStep::Store(0x011d_5640, 0x0000_0000),
    InitStep::Store(0x011d_5644, 0x0000_0000),
    InitStep::Store(0x011d_5648, 0x0000_0000),
    InitStep::Store(0x011d_564c, 0x0000_0000),
    InitStep::Store(0x011d_5650, 0x0000_0000),
    InitStep::Store(0x011d_5654, 0x0000_0000),
    InitStep::Store(0x011d_5658, 0x0000_0000),
    InitStep::Object(0x011d_565c, 0x0106_3808, 0x0106_3810),
    InitStep::Object(0x011d_5660, 0x0106_37f8, 0x0106_3800),
    InitStep::Object(0x011d_5664, 0x0106_37e8, 0x0106_37f0),
    InitStep::Object(0x011d_5668, 0x0106_37dc, 0x0101_3ae0),
    InitStep::Object(0x011d_566c, 0x0106_37c8, 0x0106_37d4),
    InitStep::Store(0x011d_5670, 0x0000_0000),
    InitStep::Store(0x011d_5674, 0x0000_0000),
    InitStep::Store(0x011d_5678, 0x0000_0000),
    InitStep::Object(0x011d_567c, 0x0106_37b8, 0x0106_37c0),
    InitStep::Store(0x011d_5680, 0x0000_0000),
    InitStep::Object(0x011d_5684, 0x0106_37a8, 0x0106_2acc),
    InitStep::Object(0x011d_5688, 0x0106_3794, 0x0106_37a4),
    InitStep::Object(0x011d_568c, 0x0106_377c, 0x0106_378c),
    InitStep::Object(0x011d_5690, 0x0106_3764, 0x0106_3770),
    InitStep::Object(0x011d_5694, 0x0106_374c, 0x0106_375c),
    InitStep::Object(0x011d_5698, 0x0106_3738, 0x0106_3744),
    InitStep::Object(0x011d_569c, 0x0106_3720, 0x0106_3730),
    InitStep::Object(0x011d_56a0, 0x0106_3710, 0x0106_3718),
    InitStep::Object(0x011d_56a4, 0x0106_3700, 0x0105_acb4),
];

const STATIC_STEPS_GROUP_C: [InitStep; 9] = [
    InitStep::Object(0x011d_5240, 0x0106_4038, 0x0106_404c),
    InitStep::Object(0x011d_5244, 0x0106_401c, 0x0106_4030),
    InitStep::Object(0x011d_5248, 0x0106_4000, 0x0106_4014),
    InitStep::Object(0x011d_524c, 0x0106_3fe4, 0x0106_3ff4),
    InitStep::Object(0x011d_5250, 0x0106_3fc8, 0x0106_3fd8),
    InitStep::Object(0x011d_5254, 0x0106_3fac, 0x0106_3fbc),
    InitStep::Object(0x011d_5258, 0x0106_3f90, 0x0106_3fa0),
    InitStep::Object(0x011d_525c, 0x0106_3f74, 0x0106_3f84),
    InitStep::Object(0x011d_5260, 0x0106_3f58, 0x0106_3f68),
];

const STATIC_STEPS_GROUP_D: [InitStep; 8] = [
    InitStep::Object(0x011d_51b0, 0x0106_40d0, 0x0101_d92c),
    InitStep::Object(0x011d_51b4, 0x0106_40bc, 0x0106_40c8),
    InitStep::Object(0x011d_51b8, 0x0106_40b0, 0x0104_843c),
    InitStep::Object(0x011d_51bc, 0x0106_4098, 0x0106_40a8),
    InitStep::Object(0x011d_51c0, 0x0106_408c, 0x0101_d924),
    InitStep::Object(0x011d_51c4, 0x0106_4074, 0x0106_4084),
    InitStep::Object(0x011d_51c8, 0x0106_4068, 0x0104_8444),
    InitStep::Object(0x011d_51cc, 0x0106_4054, 0x0106_4060),
];

const STATIC_STEPS_GROUP_E: [InitStep; 34] = [
    InitStep::Object(0x011d_5268, 0x0106_44d8, 0x0106_44e4),
    InitStep::Object(0x011d_526c, 0x0106_44c0, 0x0106_44cc),
    InitStep::Object(0x011d_5270, 0x0106_44a8, 0x0106_44b4),
    InitStep::Object(0x011d_5274, 0x0106_4488, 0x0106_4494),
    InitStep::Object(0x011d_5278, 0x0106_446c, 0x0106_447c),
    InitStep::Object(0x011d_527c, 0x0106_4454, 0x0106_4460),
    InitStep::Object(0x011d_5280, 0x0106_4440, 0x0106_444c),
    InitStep::Object(0x011d_5284, 0x0106_4434, 0x0105_9d60),
    InitStep::Object(0x011d_5288, 0x0106_4410, 0x0106_441c),
    InitStep::Object(0x011d_528c, 0x0106_43ec, 0x0106_43f8),
    InitStep::Object(0x011d_5290, 0x0106_43cc, 0x0106_43d4),
    InitStep::Object(0x011d_5294, 0x0106_43ac, 0x0106_43b4),
    InitStep::Object(0x011d_5298, 0x0106_438c, 0x0106_4394),
    InitStep::Object(0x011d_529c, 0x0106_436c, 0x0106_4374),
    InitStep::Object(0x011d_52a0, 0x0106_4348, 0x0106_4354),
    InitStep::Object(0x011d_52a4, 0x0106_4324, 0x0106_4330),
    InitStep::Object(0x011d_52a8, 0x0106_4300, 0x0106_430c),
    InitStep::Object(0x011d_52ac, 0x0106_42dc, 0x0106_42e8),
    InitStep::Object(0x011d_52b0, 0x0106_42d0, 0x0106_441c),
    InitStep::Object(0x011d_52b4, 0x0106_42c4, 0x0106_43f8),
    InitStep::Object(0x011d_52b8, 0x0106_429c, 0x0106_42a8),
    InitStep::Object(0x011d_52bc, 0x0106_427c, 0x0106_4288),
    InitStep::Object(0x011d_52c0, 0x0106_4258, 0x0106_4268),
    InitStep::Object(0x011d_52c4, 0x0106_4230, 0x0106_423c),
    InitStep::Object(0x011d_52c8, 0x0106_4208, 0x0106_4218),
    InitStep::Object(0x011d_52cc, 0x0106_41e4, 0x0106_41f4),
    InitStep::Object(0x011d_52d0, 0x0106_41bc, 0x0106_41c8),
    InitStep::Object(0x011d_52d4, 0x0106_419c, 0x0106_41a8),
    InitStep::Object(0x011d_52d8, 0x0106_4174, 0x0106_4184),
    InitStep::Object(0x011d_52dc, 0x0106_4148, 0x0106_4154),
    InitStep::Object(0x011d_52e0, 0x0106_4120, 0x0106_4130),
    InitStep::Object(0x011d_52e4, 0x0106_40f8, 0x0106_4108),
    InitStep::Object(0x011d_52e8, 0x0106_40e8, 0x0106_3348),
    InitStep::Object(0x011d_52ec, 0x0106_40d8, 0x0106_40e0),
];

const STATIC_STEPS_GROUP_F: [InitStep; 34] = [
    InitStep::Object(0x011d_56a8, 0x0106_4718, 0x0106_4724),
    InitStep::Object(0x011d_56ac, 0x0106_46f8, 0x0106_4704),
    InitStep::Object(0x011d_56b0, 0x0106_46d0, 0x0106_46e0),
    InitStep::Object(0x011d_56b4, 0x0106_46a8, 0x0106_46b4),
    InitStep::Object(0x011d_56b8, 0x0106_4680, 0x0106_4690),
    InitStep::Object(0x011d_56bc, 0x0106_4658, 0x0106_4668),
    InitStep::Object(0x011d_56c0, 0x0106_4648, 0x0104_77f4),
    InitStep::Object(0x011d_56c4, 0x0106_4638, 0x0105_acb4),
    InitStep::Object(0x011d_56c8, 0x0106_4630, 0x0106_441c),
    InitStep::Object(0x011d_56cc, 0x0106_4628, 0x0106_43f8),
    InitStep::Object(0x011d_56d0, 0x0106_461c, 0x0106_43d4),
    InitStep::Object(0x011d_56d4, 0x0106_4610, 0x0106_43b4),
    InitStep::Object(0x011d_56d8, 0x0106_4604, 0x0106_4394),
    InitStep::Object(0x011d_56dc, 0x0106_45f4, 0x0106_4374),
    InitStep::Object(0x011d_56e0, 0x0106_45ec, 0x0106_4354),
    InitStep::Object(0x011d_56e4, 0x0106_45e4, 0x0106_4330),
    InitStep::Object(0x011d_56e8, 0x0106_45dc, 0x0106_42e8),
    InitStep::Object(0x011d_56ec, 0x0106_45d4, 0x0106_430c),
    InitStep::Object(0x011d_56f0, 0x0106_45c8, 0x0106_42a8),
    InitStep::Object(0x011d_56f4, 0x0106_45b8, 0x0106_4288),
    InitStep::Object(0x011d_56f8, 0x0106_45a8, 0x0106_4268),
    InitStep::Object(0x011d_56fc, 0x0106_459c, 0x0106_423c),
    InitStep::Object(0x011d_5700, 0x0106_458c, 0x0106_4218),
    InitStep::Object(0x011d_5704, 0x0106_457c, 0x0106_41f4),
    InitStep::Object(0x011d_5708, 0x0106_4570, 0x0106_41c8),
    InitStep::Object(0x011d_570c, 0x0106_4560, 0x0106_41a8),
    InitStep::Object(0x011d_5710, 0x0106_4550, 0x0106_4184),
    InitStep::Object(0x011d_5714, 0x0106_4544, 0x0106_4154),
    InitStep::Object(0x011d_5718, 0x0106_4534, 0x0106_4130),
    InitStep::Object(0x011d_571c, 0x0106_4524, 0x0106_4108),
    InitStep::Object(0x011d_5720, 0x0106_4514, 0x0106_3348),
    InitStep::Object(0x011d_5724, 0x0106_44f4, 0x0106_4500),
    InitStep::Store(0x011d_5728, 0),
    InitStep::Store(0x011d_572c, 0),
];

const STATIC_STEPS_GROUP_G: [InitStep; 14] = [
    InitStep::Object(0x011d_5128, 0x0106_4920, 0x0106_493c),
    InitStep::Object(0x011d_512c, 0x0106_48f4, 0x0106_490c),
    InitStep::Object(0x011d_5130, 0x0106_48c8, 0x0106_48e0),
    InitStep::Object(0x011d_5134, 0x0106_48a4, 0x0106_48c0),
    InitStep::Object(0x011d_5138, 0x0106_4874, 0x0106_4894),
    InitStep::Object(0x011d_513c, 0x0106_4854, 0x0106_486c),
    InitStep::Object(0x011d_5140, 0x0106_482c, 0x0106_4848),
    InitStep::Object(0x011d_5144, 0x0106_47fc, 0x0106_481c),
    InitStep::Object(0x011d_5148, 0x0106_47d0, 0x0106_47ec),
    InitStep::Object(0x011d_514c, 0x0106_47a8, 0x0106_47c4),
    InitStep::Object(0x011d_5150, 0x0106_4784, 0x0106_47a0),
    InitStep::Object(0x011d_5154, 0x0106_476c, 0x0101_a980),
    InitStep::Object(0x011d_5158, 0x0106_4740, 0x0106_475c),
    InitStep::Store(0x011d_515c, 0),
];

const STATIC_STEPS_GROUP_H: [InitStep; 19] = [
    InitStep::Object(0x011d_5164, 0x0106_4ae0, 0x0106_4af0),
    InitStep::Object(0x011d_5168, 0x0106_4ad0, 0x0101_1f30),
    InitStep::Object(0x011d_516c, 0x0106_4abc, 0x0106_4acc),
    InitStep::Object(0x011d_5170, 0x0106_4aa8, 0x0104_1730),
    InitStep::Object(0x011d_5174, 0x0106_4a94, 0x0106_37d4),
    InitStep::Object(0x011d_5178, 0x0106_4a7c, 0x0106_4a8c),
    InitStep::Object(0x011d_517c, 0x0106_4a6c, 0x0106_2aa8),
    InitStep::Object(0x011d_5180, 0x0106_4a58, 0x0101_1f30),
    InitStep::Object(0x011d_5184, 0x0106_4a3c, 0x0106_4a50),
    InitStep::Object(0x011d_5188, 0x0106_4a28, 0x0106_2aa8),
    InitStep::Object(0x011d_518c, 0x0106_4a08, 0x0106_4a1c),
    InitStep::Object(0x011d_5190, 0x0106_49f4, 0x0104_837c),
    InitStep::Object(0x011d_5194, 0x0106_49e0, 0x0102_047c),
    InitStep::Object(0x011d_5198, 0x0106_49c4, 0x0106_49d8),
    InitStep::Object(0x011d_519c, 0x0106_49b0, 0x0106_49c0),
    InitStep::Object(0x011d_51a0, 0x0106_499c, 0x0104_ce20),
    InitStep::Object(0x011d_51a4, 0x0106_4984, 0x0106_4994),
    InitStep::Object(0x011d_51a8, 0x0106_4968, 0x0106_497c),
    InitStep::Object(0x011d_51ac, 0x0106_4954, 0x0104_ce58),
];

const INI_WORD_SETTING_PAIRS: [(u32, u32, u32); 5] = [
    (0x011d_a1b0, 0x0107_41d4, 0x0107_41ec),
    (0x011d_a1bc, 0x0107_41a4, 0x0107_41bc),
    (0x011d_a1c8, 0x0107_4178, 0x0107_4190),
    (0x011d_a1d4, 0x0107_4148, 0x0107_4160),
    (0x011d_a1e0, 0x0107_411c, 0x0107_4138),
];

const ZERO_QUOTIENTS: [(u32, &[u32]); 6] = [
    (
        0x010b_8cd8,
        &[
            0x011a_df20,
            0x011a_df30,
            0x011a_df40,
            0x011a_df50,
            0x011a_df60,
            0x011a_df70,
            0x011a_dfb0,
            0x011a_dfc0,
            0x011a_dfd0,
            0x011a_dfe0,
            0x011a_dff0,
            0x011a_e000,
        ],
    ),
    (
        0x010b_8cd0,
        &[
            0x011a_e010,
            0x011a_e020,
            0x011a_e030,
            0x011a_e040,
            0x011a_e050,
            0x011a_e0b0,
            0x011a_e0c0,
            0x011a_e0d0,
            0x011a_e0e0,
            0x011a_e0f0,
        ],
    ),
    (
        0x010b_8cc8,
        &[
            0x011a_e100,
            0x011a_e110,
            0x011a_e120,
            0x011a_e130,
            0x011a_e1b0,
            0x011a_e1c0,
            0x011a_e1d0,
            0x011a_e1e0,
        ],
    ),
    (
        0x010b_8cc0,
        &[
            0x011a_e1f0,
            0x011a_e200,
            0x011a_e210,
            0x011a_e2b0,
            0x011a_e2c0,
            0x011a_e2d0,
        ],
    ),
    (
        0x010b_8cb8,
        &[0x011a_e2e0, 0x011a_e2f0, 0x011a_e3b0, 0x011a_e3c0],
    ),
    (0x010b_8cb0, &[0x011a_e3d0, 0x011a_e4b0]),
];

// Typed from 00f79710
/// Constructs 28 global 12-byte objects via `operator new` and `0040c150`.
pub fn init_global_object_blocks(e: &mut Engine) {
    for &(global, first, second) in &CONSTRUCTED_OBJECT_BLOCKS {
        let block = typed_call!(
            super::FAMILY,
            0x0040_1000,
            super::crt_a::operator_new(e, 0xc)
        )
        .addr();
        let object = if block != 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_c150,
                crate::magic::methods::construct(e, Ptr::new(block), first, second)
            )
            .addr()
        } else {
            0
        };
        e.set_global::<u32>(global, object);
    }
}

// Typed from 00f7a190
/// Runs the 4-entry static object initializer table at `00f7a190`.
pub fn init_static_group_a(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_A);
}

// Typed from 00f7a300
/// Runs the 237-entry static object initializer table at `00f7a300`.
pub fn init_static_group_b(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_B);
}

// Typed from 00f7dd10
/// Runs the 9-entry static object initializer table at `00f7dd10`.
pub fn init_static_group_c(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_C);
}

// Typed from 00f7e000
/// Runs the 8-entry static object initializer table at `00f7e000`.
pub fn init_static_group_d(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_D);
}

// Typed from 00f7e2b0
/// Runs the 34-entry static object initializer table at `00f7e2b0`.
pub fn init_static_group_e(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_E);
}

// Typed from 00f7ef90
/// Runs the 34-step static object and zero-store initializer table at `00f7ef90`.
pub fn init_static_group_f(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_F);
}

// Typed from 00f7fbc0
/// Runs the 14-step static object and zero-store initializer table at `00f7fbc0`.
pub fn init_static_group_g(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_G);
}

// Typed from 00f80050
/// Runs the 19-entry static object initializer table at `00f80050`.
pub fn init_static_group_h(e: &mut Engine) {
    run_steps(e, &STATIC_STEPS_GROUP_H);
}

// Typed from 00f8fa80
/// Scales the float setting referenced through `00403e20(011d9774)` by `255.0` (`0101e568`) and stores it at `011d979c`.
pub fn init_scaled_float_setting(e: &mut Engine) {
    let pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011d_9774)
    );
    let value = x87_load32(e.global::<u32>(pointer));
    let factor = f64::from_bits(e.global::<u64>(0x0101_e568));
    let mut product = x87_mul(value, factor);
    if product.is_nan() && !value.is_nan() && !factor.is_nan() {
        product = f64::from_bits(engine_core::x87::X87_INDEFINITE64);
    }
    e.set_global::<u32>(0x011d_979c, x87_store32(product));
}

// Typed from 00f90480
/// Initializes the INI word settings table (`INI_WORD_SETTING_PAIRS`) via `0045cfe0` and registers exit handler `00fd7f30`.
pub fn init_ini_word_settings(e: &mut Engine) {
    for &(global, first, second) in &INI_WORD_SETTING_PAIRS {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_cfe0,
            crate::game_update::tes_settings::ini_setting_word(
                e,
                Ptr::new(global),
                Ptr::new(first),
                second
            )
        );
    }
    atexit(e, 0x00fd_7f30);
}

// Typed from 00f90990
/// Populates the five lock-bracket threshold globals at `011da28c..011da29c` via `00430bc0` and stores `0x65` at `011da2a0`.
pub fn init_lock_bracket_thresholds(e: &mut Engine) {
    for (i, global) in [
        0x011d_a28cu32,
        0x011d_a290,
        0x011d_a294,
        0x011d_a298,
        0x011d_a29c,
    ]
    .into_iter()
    .enumerate()
    {
        let value = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0bc0,
            crate::extra_data::objects::lock_bracket_value(e, u32::try_from(i).unwrap())
        );
        e.set_global::<u32>(global, value as u32);
    }
    e.set_global::<u32>(0x011d_a2a0, 0x65);
}

// Typed from 00f92d50
/// Packs four UI RGBA color constants into `011dac50..011dac5c` via `00718e90`.
pub fn init_ui_rgba_constants(e: &mut Engine) {
    for (global, r, g, b, a) in [
        (0x011d_ac50u32, 0x1au32, 0xffu32, 0x80u32, 0xffu32),
        (0x011d_ac54, 0x2e, 0xcf, 0xff, 0xff),
        (0x011d_ac58, 0xff, 0xb6, 0x42, 0xff),
        (0x011d_ac5c, 0xc5, 0xff, 0xff, 0xff),
    ] {
        let packed = typed_call!(
            crate::interface::FAMILY,
            0x0071_8e90,
            crate::interface::methods::interfacemanager_get_shift(e, r, g, b, a)
        );
        e.set_global::<u32>(global, packed);
    }
}

// Typed from 00fb3240
/// No-op static initializer.
pub fn init_noop_static(_e: &mut Engine) {}

// Typed from 00fb32b0
/// Initializes the menu user-trait hash map at `011f3308`, sets its vtable `01094e3c`, and registers `00fda020` with `atexit`.
pub fn init_menu_user_trait_map(e: &mut Engine) {
    let buckets = user_trait_map_buckets();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d710,
        crate::dispatch::menu_maps::init_integer_map(e, Ptr::new(0x011f_3308), buckets)
    );
    e.set_global::<u32>(0x011f_3308, 0x0109_4e3c);
    atexit(e, 0x00fd_a020);
}

// Typed from 00fb33c0
/// Initializes the menu reaction hash map at `011f3358`, sets its vtable `01094e7c`, and registers `00fda190` with `atexit`.
pub fn init_menu_reaction_map(e: &mut Engine) {
    let buckets = reaction_map_buckets();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d8e0,
        crate::dispatch::menu_maps::init_reaction_map(e, Ptr::new(0x011f_3358), buckets)
    );
    e.set_global::<u32>(0x011f_3358, 0x0109_4e7c);
    atexit(e, 0x00fd_a190);
}

// Typed from 00fb6bd0
/// Computes `-log(2.0 * pi) / 2.0` via x87 and CRT `log` (`00eca920`) and stores the double at `011f6c80`.
pub fn init_half_neg_log_two_pi(e: &mut Engine) {
    let two = x87_load64(e.global::<u64>(0x0101_1590));
    let product = x87_mul(two, e.global::<f64>(0x010a_2f48));
    let answer = typed_call!(super::FAMILY, 0x00ec_a920, super::math_a::log(e, product));
    let negated = f64::from_bits(answer.to_bits() ^ (1u64 << 63));
    let quotient = x87_div(negated, e.global::<f64>(0x0101_1590));
    e.set_global::<f64>(0x011f_6c80, quotient);
}

// Typed from 00fb85e0
/// Zeroes `011f8188`, performs its guarded refcount increment, and registers `00fdc380` with `atexit`.
pub fn init_guarded_refcount_slot(e: &mut Engine) {
    e.set_global::<u32>(0x011f_8188, 0);
    increment_if_present(e, 0x011f_8188);
    atexit(e, 0x00fd_c380);
}

// Typed from 00fb8630
/// Zeroes `011f8190`, vector-constructs the two arrays at `011f8194` (8) and `011f81b4` (9), and registers `00fdc3c0`.
pub fn init_dual_vector_arrays(e: &mut Engine) {
    e.set_global::<u32>(0x011f_8190, 0);
    increment_if_present(e, 0x011f_8190);
    e.call(
        EH_VECTOR_CONSTRUCTOR_ITERATOR,
        &args![0x011f_8194u32, 4u32, 8u32, 0x00af_d230u32, 0x00af_c720u32],
    );
    e.call(
        EH_VECTOR_CONSTRUCTOR_ITERATOR,
        &args![0x011f_81b4u32, 4u32, 9u32, 0x00af_d230u32, 0x00af_c720u32],
    );
    atexit(e, 0x00fd_c3c0);
}

// Typed from 00fb8790
/// Initializes the global string object at `011f8ba4` via `0044a730` and registers `00fdc490` with `atexit`.
pub fn init_global_string_primary(e: &mut Engine) {
    e.with_stack(0x20, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x20);
        e.mem.set_u32(ebp.wrapping_sub(8), ebp.wrapping_sub(9));
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a730,
            crate::forms::debug_string::tidy(e, 0x011f_8ba4, false, 0)
        );
        atexit(e, 0x00fd_c490);
    });
}

// Typed from 00fb87c0
/// Initializes the global string object at `011f8b84` via `0044a730` and registers `00fdc4b0` with `atexit`.
pub fn init_global_string_secondary(e: &mut Engine) {
    e.with_stack(0x20, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x20);
        e.mem.set_u32(ebp.wrapping_sub(8), ebp.wrapping_sub(9));
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a730,
            crate::forms::debug_string::tidy(e, 0x011f_8b84, false, 0)
        );
        atexit(e, 0x00fd_c4b0);
    });
}

// Typed from 00fba2e0
/// Divides `0.0` by six constant doubles via x87 and writes the resulting float32 values to `ZERO_QUOTIENTS`.
pub fn init_zero_quotients(e: &mut Engine) {
    for (k, &(divisor, floats)) in ZERO_QUOTIENTS.iter().enumerate() {
        let quotient = if k < 5 {
            x87_div(0.0, x87_load64(e.global::<u64>(divisor)))
        } else {
            x87_div(0.0, e.global::<f64>(divisor))
        };
        let bits = x87_store32(x87_load32(x87_store32(quotient)));
        for &global in floats {
            e.set_global::<u32>(global, bits);
        }
    }
}

// Typed from 00fbde20
/// Initializes the 4-float vector at `012683b0` to `[0.0, 0.0, 0.0, 1.0]` from globals `01011d78` and `01012068`.
pub fn init_unit_w_vector(e: &mut Engine) {
    let a = e.global::<u32>(0x0101_1d78);
    let b = e.global::<u32>(0x0101_2068);
    store_vec16(e, 0x0126_83b0, [a, a, a, b]);
}

// Typed from 00fbe090
/// Populates the 16-entry SIMD 4-lane mask lookup table at `01268460..01268560`.
pub fn init_simd_mask_table(e: &mut Engine) {
    for i in 0u32..16 {
        let mask = [
            if i & 1 != 0 { u32::MAX } else { 0 },
            if i & 2 != 0 { u32::MAX } else { 0 },
            if i & 4 != 0 { u32::MAX } else { 0 },
            if i & 8 != 0 { u32::MAX } else { 0 },
        ];
        store_vec16(e, 0x0126_8460u32.wrapping_add(0x10 * i), mask);
    }
}

// Typed from 00fc72e0
/// Zero-fills 256 words starting at `0126f108` and registers `00fde2e0` with `atexit`.
pub fn init_zero_table_256(e: &mut Engine) {
    for k in 0..0x100u32 {
        e.set_global::<u32>(0x0126_f108u32.wrapping_add(4 * k), 0);
    }
    atexit(e, 0x00fd_e2e0);
}

/// Static initializers from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00f7_9710, init_global_object_blocks()),
        entry!(0x00f7_a190, init_static_group_a()),
        entry!(0x00f7_a300, init_static_group_b()),
        entry!(0x00f7_dd10, init_static_group_c()),
        entry!(0x00f7_e000, init_static_group_d()),
        entry!(0x00f7_e2b0, init_static_group_e()),
        entry!(0x00f7_ef90, init_static_group_f()),
        entry!(0x00f7_fbc0, init_static_group_g()),
        entry!(0x00f8_0050, init_static_group_h()),
        entry!(0x00f8_fa80, init_scaled_float_setting()),
        entry!(0x00f9_0480, init_ini_word_settings()),
        entry!(0x00f9_0990, init_lock_bracket_thresholds()),
        entry!(0x00f9_2d50, init_ui_rgba_constants()),
        entry!(0x00fb_3240, init_noop_static()),
        entry!(0x00fb_32b0, init_menu_user_trait_map()),
        entry!(0x00fb_33c0, init_menu_reaction_map()),
        entry!(0x00fb_6bd0, init_half_neg_log_two_pi()),
        entry!(0x00fb_85e0, init_guarded_refcount_slot()),
        entry!(0x00fb_8630, init_dual_vector_arrays()),
        entry!(0x00fb_8790, init_global_string_primary()),
        entry!(0x00fb_87c0, init_global_string_secondary()),
        entry!(0x00fb_a2e0, init_zero_quotients()),
        entry!(0x00fb_de20, init_unit_w_vector()),
        entry!(0x00fb_e090, init_simd_mask_table()),
        entry!(0x00fc_72e0, init_zero_table_256()),
    ]
}
