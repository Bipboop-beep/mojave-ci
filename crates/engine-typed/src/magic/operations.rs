//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00403790
pub fn alchemy_item_data_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xb8;
    e.call(
        0x0040_3720,
        &args![Ptr::<()>::new(this.addr().wrapping_add(STEP))],
    );
}

// Typed from 00403970
pub fn update_in_order(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    e.call(0x0040_39c0, &args![this, 0u32]);
    e.call(0x0040_3a00, &args![this, 0u32]);
}

// Typed from 00403b30
pub fn effect_item_construct(e: &mut Engine, this: Ptr, setting: u32) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    e.call(0x0040_3ba0, &args![Ptr::<()>::new(this.addr())]);
    e.call(0x0068_0890, &args![this.addr() + FIELD_1C]);
    e.call(0x0040_3be0, &args![this, setting]);
    this
}

// Typed from 00403c60
pub fn test_word_at_98(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 2;
    let index = e.call(0x0081_0fd0, &args![this]).u32();
    e.call(0x0040_3c80, &args![index, ARGUMENT_2]).bool()
}

// Typed from 00403ca0
pub fn effect_item_copy_construct(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    const P_EFFECT_SETTING: u32 = 0x14;
    e.call(0x0040_3ba0, &args![Ptr::<()>::new(this.addr())]);
    e.call(0x0068_0890, &args![this.addr() + FIELD_1C]);
    let setting = e.call(0x0082_5c00, &args![source]).u32();
    e.call(0x0040_3be0, &args![this, setting]);
    e.mem.set_u32(
        this.byte_add(P_EFFECT_SETTING).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    e.call(0x0040_4210, &args![this, source]);
    this
}

// Typed from 00403ea0
pub fn effectitem_query_i_actor_value(e: &mut Engine, this: Ptr) -> i32 {
    const I_ACTOR_VALUE: u32 = 0x10;
    if e.call(0x0040_3ee0, &args![this]).bool() {
        i32::from_ne_bytes(e.mem.u32(this.byte_add(I_ACTOR_VALUE).addr()).to_ne_bytes())
    } else {
        -1
    }
}

// Typed from 00404390
pub fn effect_item_get_magnitude(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x100;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if e.call(0x0040_3e60, &args![setting, ARGUMENT]).bool() {
        0
    } else {
        e.mem.i32(this.addr())
    }
}

// Typed from 00404420
pub fn effect_item_get_area(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x200;
    const I_AREA: u32 = 4;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if e.call(0x0040_3e60, &args![setting, ARGUMENT]).bool()
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        )) == 0)
    {
        0
    } else {
        e.mem.i32(this.byte_add(I_AREA).addr())
    }
}

// Typed from 004044d0
pub fn effect_item_get_duration(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x80;
    const I_DURATION: u32 = 8;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if e.call(0x0040_3e60, &args![setting, ARGUMENT]).bool() {
        0
    } else {
        e.mem.i32(this.byte_add(I_DURATION).addr())
    }
}

// Typed from 00404670
pub fn effect_item_get_effect_name(e: &mut Engine, this: Ptr, output: Ptr) -> Ptr {
    const P_EFFECT_SETTING: u32 = 0x14;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    e.call(0x0040_46b0, &args![setting, output]).ptr::<()>()
}

// Typed from 004046b0
pub fn effectitem_query_offset(e: &mut Engine, setting: Ptr, output: Ptr) -> Ptr {
    const FIELD_38: u32 = 0x38;
    let name = e
        .call(0x0071_7e50, &args![setting.byte_add(FIELD_38)])
        .ptr::<()>();
    e.call(0x0040_47f0, &args![output, name]).ptr::<()>()
}

// Typed from 00404710
pub fn effect_item_is_hostile(e: &mut Engine, this: Ptr) -> bool {
    let setting = e.call(0x0082_5c00, &args![this]).ptr::<()>();
    e.call(0x0040_3e60, &args![setting, 1u32]).bool()
}

// Typed from 00404820
pub fn bs_string_append(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    if source.is_null() {
        return this;
    }
    let chars = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    ));
    if chars.is_null() {
        e.call(0x0040_37f0, &args![this, source, 0u32]);
    } else {
        let length = e.call(0x0044_a670, &args![source]).u32();
        let new_length = e.call(0x0040_48e0, &args![this]).u32().wrapping_add(length);
        let capacity = e.call(0x0040_39a0, &args![this]).u32();
        if new_length > capacity {
            let old_chars = Ptr::<()>::new(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this)
            ));
            e.call(0x0040_37f0, &args![this, old_chars, new_length]);
        }
        let old_length = e.call(0x0040_48e0, &args![this]).u32();
        let destination = e.mem.u32(this.addr()).wrapping_add(old_length);
        e.call(
            0x0040_1460,
            &args![destination, source, length.wrapping_add(1)],
        );
        e.call(0x0040_39c0, &args![this, new_length]);
    }
    this
}

// Typed from 00404a00
pub fn effectitem_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_2114;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), RECORD);
    let collection = e.call(0x0040_4a70, &args![]).ptr::<()>();
    e.vcall(collection.addr(), SLOT, &args![this]);
    e.call(0x0040_4950, &args![this]);
}

// Typed from 00404a80
pub fn effectitem_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011c_8048;
    const ARGUMENT: u32 = 0x120;
    if e.mem.u32(GLOBAL) == 0 {
        let storage = e.call(0x0040_1000, &args![ARGUMENT]).ptr::<()>();
        let collection = if storage.is_null() {
            Ptr::<()>::NULL
        } else {
            e.call(0x0040_4b10, &args![storage]).ptr::<()>()
        };
        e.mem.set_u32(GLOBAL, collection.addr());
    }
}

// Typed from 00404b10
pub fn effectitem_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const GLOBAL: u32 = 0x0118_9c40;
    const RECORD: u32 = 0x0101_212c;
    let map_size = e.mem.u32(GLOBAL);
    e.call(0x0040_4b90, &args![this, map_size]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00404b70
pub fn game_setting_collection_invoke(e: &mut Engine, this: Ptr) {
    e.call(0x0040_4c00, &args![this]);
}

// Typed from 00404b90
pub fn effectitem_construct_2(e: &mut Engine, this: Ptr, map_size: u32) -> Ptr {
    const RECORD: u32 = 0x0101_215c;
    const FIELD_10C: u32 = 0x10c;
    e.call(0x0040_4d00, &args![this]);
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0040_4d50, &args![this.byte_add(FIELD_10C), map_size, 0u8]);
    this
}

// Typed from 00404c00
pub fn effectitem_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_215c;
    const FIELD_10C: u32 = 0x10c;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0043_8af0, &args![this.byte_add(FIELD_10C)]);
    e.call(0x0040_4da0, &args![this.byte_add(FIELD_10C)]);
    e.call(0x0040_4c80, &args![this]);
}

// Typed from 00404da0
pub fn effectitem_destruct_3(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_21b4;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0040_5230, &args![this]);
}

// Typed from 00405230
pub fn effectitem_invoke(e: &mut Engine, this: Ptr) {
    e.call(0x0040_5250, &args![this]);
}

// Typed from 00405310
pub fn effectitem_destruct_4(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_2258;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0040_5370, &args![this]);
}

// Typed from 00409a10
pub fn test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x3c;
    const ARGUMENT: u32 = 2;
    e.call(
        0x0040_9a30,
        &args![Ptr::<()>::new(this.addr().wrapping_sub(STEP)), ARGUMENT],
    )
    .bool()
}

// Typed from 00409a50
pub fn test(e: &mut Engine, this: Ptr) -> bool {
    !e.call(0x0040_9a30, &args![this, 1u32]).bool()
}

// Typed from 00409a70
pub fn invoke(e: &mut Engine, this: Ptr, clear: u8) {
    e.call(0x0040_9aa0, &args![this, 1u32, u8::from(clear == 0)]);
}

// Typed from 0040a140
pub fn destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_1d0c;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x0101_1cf4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_C, RECORD_2);
    e.call(0x0040_6340, &args![base + FIELD_C]);
    e.call(0x0040_a1c0, &args![Ptr::<()>::new(base + FIELD_C)]);
    e.call(0x0059_1300, &args![this]);
}

// Typed from 0040c110
pub fn invoke_2(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.call(0x0040_c130, &args![Ptr::<()>::new(object)]);
    }
}

// Typed from 0040e0b0
pub fn construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const GAME_SETTING_VTABLE: u32 = 0x0101_2114;
    const SLOT: u32 = 4;
    e.call(
        0x0040_e130,
        &args![this, name, engine_core::x87::x87_quiet_bits(value)],
    );
    e.mem.set_u32(this.addr(), GAME_SETTING_VTABLE);
    let collection = e.call(0x0040_4a70, &args![]).u32();
    e.vcall(collection, SLOT, &args![this]);
    this
}

// Typed from 0040e1e0
pub fn magic_item_test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x18;
    !e.call(
        0x0040_e210,
        &args![Ptr::<()>::new(this.addr().wrapping_sub(STEP)), 1u32],
    )
    .bool()
}

// Typed from 00682530
pub fn construct_2(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    e.call(0x0068_2570, &args![this, 0u32]);
    let base = this.addr();
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, value);
    e.mem.set_u32(base + FIELD_14, value);
    this
}

// Typed from 00682570
pub fn query(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.call(0x0068_2590, &args![this, count]);
    this
}

// Typed from 00682600
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.call(0x0052_8820, &args![base]);
    let owned = e.mem.u32(base + FIELD_C);
    if owned != 0 {
        e.call(0x0068_26a0, &args![owned, 1u32]);
    }
    e.call(0x0068_2680, &args![this]);
}

// Typed from 006826f0
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    let array = e.mem.u32(this.addr());
    e.call(0x0068_2740, &args![array]);
    let next = e.mem.u32(this.addr() + FIELD_8);
    if next != 0 {
        e.call(0x0068_26a0, &args![Ptr::<()>::new(next), 1u32]);
    }
}

// Typed from 00682f40
pub fn bs_temp_effect_debris_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_DEBRIS: u32 = 0x0106_986c;
    const FIELD_1C: u32 = 0x1c;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xe8;
    const RECORD: u32 = 0x011c_3ea4;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_DEBRIS);
    let model = e.mem.u32(base + FIELD_1C);
    if model != 0 {
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(0x0044_5300, &args![loader, model, 0u32, 1u32]);
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        if e.call(0x0096_11e0, &args![node]).u32() != 0 {
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
            );
            let owner = e.call(0x0096_11e0, &args![node]).u32();
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
            );
            e.vcall(owner, SLOT, &args![node]);
        }
    }
    if e.call(0x0068_3480, &args![Ptr::<()>::new(RECORD), 1u32])
        .bool()
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        e.call(0x00c6_a270, &args![node, 1u32, 1u32, 0u32]);
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        e.call(0x00c6_9ee0, &args![node, 1u32, 0u32]);
    } else {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        let queue = e.call(0x0045_37b0, &args![]).u32();
        e.call(0x0087_b140, &args![queue, node]);
    }
    if e.mem.u8(base + FIELD_20) != 0 {
        e.call(0x0068_3330, &args![base]);
    }
    e.call(0x0066_b0d0, &args![base + FIELD_18, 0u32]);
    e.call(0x0045_cec0, &args![base + FIELD_18]);
    e.call(0x0068_2860, &args![base]);
}

// Typed from 006834e0
pub fn bstempeffectdebris_update_slot(e: &mut Engine, this: Ptr, item: Ptr) {
    const SLOT: u32 = 4;
    const FIELD_8: u32 = 8;
    let node = e.vcall(this.addr(), SLOT, &args![]).u32();
    let value = e.mem.u32(item.addr());
    e.mem.set_u32(node + FIELD_8, value);
    e.call(0x0068_3610, &args![this, node]);
}

// Typed from 00683550
pub fn bstempeffectdebris_update_offset(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let node = e.mem.u32(position.addr());
    if node == e.mem.u32(base + FIELD_4) {
        let next = e.mem.u32(node);
        e.mem.set_u32(position.addr(), next);
        return e.call(0x0062_e0a0, &args![base]).u32();
    }
    if node == e.mem.u32(base + FIELD_8) {
        e.mem.set_u32(position.addr(), 0);
        return e.call(0x0068_3670, &args![this]).u32();
    }
    let previous = e.mem.u32(node + FIELD_4);
    let next = e.mem.u32(node);
    e.mem.set_u32(position.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, previous);
    }
    let item = e.mem.u32(node + FIELD_8);
    e.vcall(base, SLOT, &args![node]);
    let count = e.mem.u32(base + FIELD_C).wrapping_sub(1);
    e.mem.set_u32(base + FIELD_C, count);
    item
}

// Typed from 00683740
pub fn bstempeffectdebris_destruct(e: &mut Engine, this: Ptr) {
    e.call(0x0068_37f0, &args![this]);
}

// Typed from 00683760
pub fn bstempeffectdebris_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_POINTER_LIST: u32 = 0x0106_9958;
    e.call(0x0068_37b0, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_POINTER_LIST);
    this
}

// Typed from 00685d20
pub fn bstempeffectgeometrydecal_query(e: &mut Engine, base: f32, exponent: i32) -> f32 {
    e.call(
        0x0068_8f10,
        &args![engine_core::x87::x87_quiet(base), exponent],
    )
    .f32()
}

// Typed from 00688470
pub fn bs_dismember_skin_instance_construct(
    e: &mut Engine,
    this: Ptr,
    skin_data: u32,
    root: u32,
    bones: u32,
    partitions: u32,
    count: u32,
) -> Ptr {
    const BS_DISMEMBER_SKIN_INSTANCE_VTABLE: u32 = 0x0106_9a84;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    e.call(0x0068_84c0, &args![this, skin_data, root, bones]);
    e.mem
        .set_u32(this.addr(), BS_DISMEMBER_SKIN_INSTANCE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_34, count);
    e.mem.set_u32(this.addr() + FIELD_38, partitions);
    e.mem.set_u8(this.addr() + FIELD_3C, 1);
    this
}

// Typed from 00688660
pub fn bs_temp_effect_geometry_decal_initialize(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_14: u32 = 0x14;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x8c;
    let base = this.addr();
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
    );
    if e.call(0x0043_fad0, &args![target]).u32() == 0 {
        return;
    }
    if e.mem.u8(base + FIELD_14) == 0 {
        let parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_30)
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, parent)
        )) > 1
        {
            let target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
            );
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, target)
            )) > 1
            {
                let target = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
                );
                let skin = e.call(0x0068_8730, &args![Ptr::<()>::new(target)]).u32();
                if (skin != 0) && (e.vcall(skin, SLOT, &args![]).u8() != 0) {
                    e.call(0x0068_3c10, &args![this]);
                } else {
                    e.call(0x0068_5ef0, &args![this]);
                }
            }
        }
    }
    e.call(0x0068_2810, &args![this]);
    e.call(0x0066_b0d0, &args![base + FIELD_2C, 0u32]);
    e.call(0x0066_b0d0, &args![base + FIELD_30, 0u32]);
}

// Typed from 00689720
pub fn bs_temp_effect_particle_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0106_9c5c;
    const FIELD_1C: u32 = 0x1c;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xe8;
    const FIELD_68: u32 = 0x68;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.call(0x0068_a850, &args![this]);
    let filename = e.mem.u32(base + FIELD_1C);
    if filename != 0 {
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(0x0044_5300, &args![loader, filename, 0u32, 1u32]);
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
    )) != 0
    {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
        );
        if e.call(0x0096_11e0, &args![object]).u32() != 0 {
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            let parent = e.call(0x0096_11e0, &args![object]).u32();
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            e.vcall(parent, SLOT, &args![object]);
        }
    }
    e.call(0x0066_b0d0, &args![base + FIELD_18, 0u32]);
    e.call(0x0048_3710, &args![base + FIELD_68]);
    e.call(0x0048_3710, &args![base + FIELD_5C]);
    e.call(0x0045_cec0, &args![base + FIELD_20]);
    e.call(0x0045_cec0, &args![base + FIELD_18]);
    e.call(0x0068_2860, &args![this]);
}

// Typed from 0068abb0
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const NI_T_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0106_9d84;
    e.call(0x0068_ac40, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), NI_T_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 0068c870
pub fn bstempeffectsimpledecal_test(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0068_c890, &args![this, 1u16]).bool()
}

// Typed from 0081b7b0
pub fn magic_hit_effect_destructor(e: &mut Engine, this: Ptr) {
    const MAGIC_HIT_EFFECT_VTABLE: u32 = 0x0107_b0ec;
    const P_TARGET: u32 = 0x1c;
    const P_EFFECT: u32 = 0x18;
    e.mem.set_u32(this.addr(), MAGIC_HIT_EFFECT_VTABLE);
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), 0);
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    if effect != 0 {
        e.call(0x0081_b830, &args![Ptr::<()>::new(effect), this.addr()]);
    }
    e.mem.set_u32(this.byte_add(P_EFFECT).addr(), 0);
    e.call(0x0068_2860, &args![this]);
}

// Typed from 0081bf80
pub fn magic_light_magic_light(e: &mut Engine, this: Ptr, form: u32, parent: u32) -> Ptr {
    const LIGHT_DATA: u32 = 8;
    const P_LIGHT_OBJECT: u32 = 4;
    const F_LIGHT_DATA_FADE: u32 = 0xc;
    const B_FADE_IN: u32 = 0x18;
    const F_FADE_TIMER: u32 = 0x10;
    const F_FADE_TARGET_TIME: u32 = 0x14;
    let base = this.addr();
    e.call(0x0063_3c90, &args![base, 0u32]);
    e.call(0x0057_26c0, &args![base.wrapping_add(LIGHT_DATA)]);
    e.mem.set_u32(this.byte_add(P_LIGHT_OBJECT).addr(), 0);
    e.call(0x0066_b0d0, &args![base.wrapping_add(LIGHT_DATA), 0u32]);
    e.mem
        .set_u32(this.byte_add(F_LIGHT_DATA_FADE).addr(), 1.0f32.to_bits());
    e.mem.set_u8(this.byte_add(B_FADE_IN).addr(), 0);
    e.mem.set_u32(this.byte_add(F_FADE_TIMER).addr(), 0);
    e.mem.set_u32(this.byte_add(F_FADE_TARGET_TIME).addr(), 0);
    e.call(0x0081_c030, &args![this, form, parent]);
    this
}

// Typed from 0081c240
pub fn magiclight_destruct(e: &mut Engine, this: Ptr) {
    const LIGHT_DATA: u32 = 8;
    const SLOT: u32 = 0xe8;
    const P_LIGHT_OBJECT: u32 = 4;
    let base = this.addr();
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base)
        );
        let light_object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
        );
        e.vcall(node, SLOT, &args![light_object]);
    }
    e.call(0x0066_b0d0, &args![base, 0u32]);
    let shadow = e.call(0x0045_0b80, &args![0u32]).u32();
    if shadow != 0 {
        let light_object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
        );
        e.call(0x00b5_eed0, &args![shadow, light_object]);
    }
    e.call(0x0066_b0d0, &args![base.wrapping_add(LIGHT_DATA), 0u32]);
    e.mem.set_u32(this.byte_add(P_LIGHT_OBJECT).addr(), 0);
    e.call(0x0041_8f40, &args![base.wrapping_add(LIGHT_DATA)]);
    e.call(0x0045_cec0, &args![base]);
}

// Typed from 0081c4a0
pub fn magic_light_transfer(e: &mut Engine, this: Ptr, reference: u32) {
    const SLOT: u32 = 0x1d0;
    if e.vcall(reference, SLOT, &args![]).u32() != 0 {
        let node = e.vcall(reference, SLOT, &args![]).u32();
        e.call(0x0081_c4e0, &args![this, node]);
    }
}

// Typed from 0081c4e0
pub fn magiclight_invoke_pointer_assign(e: &mut Engine, this: Ptr, node: u32) {
    const P_LIGHT_OBJECT: u32 = 4;
    const LIGHT_DATA: u32 = 8;
    const SLOT: u32 = 0xdc;
    if e.mem.u32(this.byte_add(P_LIGHT_OBJECT).addr()) == 0 {
        return;
    }
    let base = this.addr();
    e.call(0x0066_b0d0, &args![base, node]);
    let parent = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base)
    );
    let light_object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
    );
    e.vcall(parent, SLOT, &args![light_object, 1u32]);
}

// Typed from 0081e6c0
pub fn magicprojectile_invoke_get_char_controller(e: &mut Engine, this: Ptr, show: u8) {
    const SLOT: u32 = 0xd0;
    const SLOT_2: u32 = 0x310;
    let base = this.addr();
    let controller = e.call(0x0093_06d0, &args![base]).u32();
    if controller == 0 {
        return;
    }
    if show != 0 {
        e.vcall(controller, SLOT, &args![0u32]);
        let geometry = e.call(0x0081_0660, &args![controller]).u32();
        e.call(0x00b6_b910, &args![geometry, 1u32]);
        e.vcall(base, SLOT_2, &args![]);
    } else {
        e.call(0x00c6_ffc0, &args![controller]);
        e.call(0x0081_e730, &args![this]);
    }
}

// Typed from 00822440
pub fn magicshaderhiteffect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x20;
    e.call(0x0082_2600, &args![this]);
    e.call(0x0043_8660, &args![this.addr().wrapping_add(STEP)]);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    this
}

// Typed from 008224b0
pub fn magicshaderhiteffect_destruct(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x10;
    e.call(0x0043_8690, &args![this.addr().wrapping_add(STEP)]);
    e.call(0x0082_2630, &args![this]);
}

// Typed from 00822560
pub fn bs_simple_array_particle_shader_property_destructor(e: &mut Engine, this: Ptr) {
    const PARTICLE_ARRAY_VTABLE: u32 = 0x0107_b824;
    e.mem.set_u32(this.addr(), PARTICLE_ARRAY_VTABLE);
    e.call(0x006c_6200, &args![this, 1u8]);
}

// Typed from 008225b0
pub fn bs_simple_array_ni_av_object_destructor(e: &mut Engine, this: Ptr) {
    const OBJECT_ARRAY_VTABLE: u32 = 0x0107_b838;
    e.mem.set_u32(this.addr(), OBJECT_ARRAY_VTABLE);
    e.call(0x006c_6200, &args![this, 1u8]);
}

// Typed from 008258a0
pub fn nighteyeeffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    if block != 0 {
        return e
            .call(
                0x0082_5710,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .u32();
    }
    0
}

// Typed from 00825920
pub fn night_eye_effect_init_load_game(e: &mut Engine, this: Ptr, reference: u32) {
    const PLAYER: u32 = 0x011d_ea3c;
    e.call(0x0080_5670, &args![this, reference]);
    if reference == e.mem.u32(PLAYER) {
        e.call(0x0082_5990, &[]);
    }
}

// Typed from 00825950
pub fn night_eye_effect_revert(e: &mut Engine, this: Ptr, reference: u32) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const PLAYER: u32 = 0x011d_ea3c;
    e.call(0x0045_34f0, &args![this, reference]);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(0x0055_f5b0, &args![save_load]).bool() && (reference == e.mem.u32(PLAYER)) {
        e.call(0x0082_5990, &[]);
    }
}

// Typed from 008264d0
pub fn paralysiseffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    if block != 0 {
        return e
            .call(
                0x0082_62e0,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .u32();
    }
    0
}

// Typed from 008273c0
pub fn reanimateeffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x70;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    if block != 0 {
        return e
            .call(
                0x0082_65b0,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .ptr::<()>()
            .addr();
    }
    0
}

// Typed from 0082b8f0
pub fn valueandconditionseffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x50;
    let memory = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(
        0x0082_b7b0,
        &args![Ptr::<()>::new(memory), caster, spell, effect],
    )
    .u32()
}

// Typed from 0082bbe0
pub fn value_modifier_effect_copy_data(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
    const TYPE_VALUE_MODIFIER_EFFECT: u32 = 0x011a_0cf8;
    const E_WHICH_ACTOR_VALUE: u32 = 0x48;
    const STEP: u32 = 0x48;
    e.call(0x0080_4090, &args![this, other]);
    let target = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_ACTIVE_EFFECT,
                TYPE_VALUE_MODIFIER_EFFECT,
                0u32
            ],
        )
        .u32();
    if target != 0 {
        let value = e.mem.u32(this.byte_add(E_WHICH_ACTOR_VALUE).addr());
        e.mem.set_u32(target.wrapping_add(STEP), value);
    }
}

// Typed from 0082ccb0
pub fn value_modifier_effect_is_causing_damage(e: &mut Engine, this: Ptr) -> bool {
    const E_WHICH_ACTOR_VALUE: u32 = 0x48;
    const HEALTH: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 2;
    if e.mem.u32(this.byte_add(E_WHICH_ACTOR_VALUE).addr()) != HEALTH {
        return false;
    }
    let setting = e.call(0x007d_f1d0, &args![this]).u32();
    if !e.call(0x0040_3e60, &args![setting, ARGUMENT]).bool() {
        return false;
    }
    let setting = e.call(0x007d_f1d0, &args![this]).u32();
    !e.call(0x0040_3e60, &args![setting, ARGUMENT_2]).bool()
}

// Typed from 0082d090
pub fn vampirismeffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x48;
    let memory = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(
        0x0082_cf80,
        &args![Ptr::<()>::new(memory), caster, spell, effect],
    )
    .u32()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_3790, alchemy_item_data_invoke_step(Ptr)),
        entry!(0x0040_3970, update_in_order(Ptr)),
        entry!(0x0040_3b30, effect_item_construct(Ptr, u32) -> Ptr),
        entry!(0x0040_3c60, test_word_at_98(Ptr) -> bool),
        entry!(0x0040_3ca0, effect_item_copy_construct(Ptr, u32) -> Ptr),
        entry!(0x0040_3ea0, effectitem_query_i_actor_value(Ptr) -> i32),
        entry!(0x0040_4390, effect_item_get_magnitude(Ptr) -> i32),
        entry!(0x0040_4420, effect_item_get_area(Ptr) -> i32),
        entry!(0x0040_44d0, effect_item_get_duration(Ptr) -> i32),
        entry!(0x0040_4670, effect_item_get_effect_name(Ptr, Ptr) -> Ptr),
        entry!(0x0040_46b0, effectitem_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x0040_4710, effect_item_is_hostile(Ptr) -> bool),
        entry!(0x0040_4820, bs_string_append(Ptr, Ptr) -> Ptr),
        entry!(0x0040_4a00, effectitem_destruct(Ptr)),
        entry!(0x0040_4a80, effectitem_initialize_globals()),
        entry!(0x0040_4b10, effectitem_construct(Ptr) -> Ptr),
        entry!(0x0040_4b70, game_setting_collection_invoke(Ptr)),
        entry!(0x0040_4b90, effectitem_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0040_4c00, effectitem_destruct_2(Ptr)),
        entry!(0x0040_4da0, effectitem_destruct_3(Ptr)),
        entry!(0x0040_5230, effectitem_invoke(Ptr)),
        entry!(0x0040_5310, effectitem_destruct_4(Ptr)),
        entry!(0x0040_9a10, test_step(Ptr) -> bool),
        entry!(0x0040_9a50, test(Ptr) -> bool),
        entry!(0x0040_9a70, invoke(Ptr, u8)),
        entry!(0x0040_a140, destruct(Ptr)),
        entry!(0x0040_c110, invoke_2(Ptr)),
        entry!(0x0040_e0b0, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0040_e1e0, magic_item_test_step(Ptr) -> bool),
        entry!(0x0068_2530, construct_2(Ptr, u32) -> Ptr),
        entry!(0x0068_2570, query(Ptr, u32) -> Ptr),
        entry!(0x0068_2600, destruct_2(Ptr)),
        entry!(0x0068_26f0, destruct_3(Ptr)),
        entry!(0x0068_2f40, bs_temp_effect_debris_destructor(Ptr)),
        entry!(0x0068_34e0, bstempeffectdebris_update_slot(Ptr, Ptr)),
        entry!(0x0068_3550, bstempeffectdebris_update_offset(Ptr, Ptr) -> u32),
        entry!(0x0068_3740, bstempeffectdebris_destruct(Ptr)),
        entry!(0x0068_3760, bstempeffectdebris_construct(Ptr) -> Ptr),
        entry!(0x0068_5d20, bstempeffectgeometrydecal_query(f32, i32) -> f32),
        entry!(0x0068_8470, bs_dismember_skin_instance_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x0068_8660, bs_temp_effect_geometry_decal_initialize(Ptr)),
        entry!(0x0068_9720, bs_temp_effect_particle_destructor(Ptr)),
        entry!(0x0068_abb0, ni_t_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0068_c870, bstempeffectsimpledecal_test(Ptr) -> bool),
        entry!(0x0081_b7b0, magic_hit_effect_destructor(Ptr)),
        entry!(0x0081_bf80, magic_light_magic_light(Ptr, u32, u32) -> Ptr),
        entry!(0x0081_c240, magiclight_destruct(Ptr)),
        entry!(0x0081_c4a0, magic_light_transfer(Ptr, u32)),
        entry!(0x0081_c4e0, magiclight_invoke_pointer_assign(Ptr, u32)),
        entry!(
            0x0081_e6c0,
            magicprojectile_invoke_get_char_controller(Ptr, u8)
        ),
        entry!(0x0082_2440, magicshaderhiteffect_construct(Ptr) -> Ptr),
        entry!(0x0082_24b0, magicshaderhiteffect_destruct(Ptr)),
        entry!(
            0x0082_2560,
            bs_simple_array_particle_shader_property_destructor(Ptr)
        ),
        entry!(0x0082_25b0, bs_simple_array_ni_av_object_destructor(Ptr)),
        entry!(0x0082_58a0, nighteyeeffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_5920, night_eye_effect_init_load_game(Ptr, u32)),
        entry!(0x0082_5950, night_eye_effect_revert(Ptr, u32)),
        entry!(0x0082_64d0, paralysiseffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_73c0, reanimateeffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_b8f0, valueandconditionseffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_bbe0, value_modifier_effect_copy_data(Ptr, u32)),
        entry!(0x0082_ccb0, value_modifier_effect_is_causing_damage(Ptr) -> bool),
        entry!(0x0082_d090, vampirismeffect_query_operator_new(u32, u32, u32) -> u32),
    ]
}
