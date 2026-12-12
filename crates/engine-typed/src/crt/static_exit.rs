//! Global destructors in the CRT exit table. The exception unwind paths are outside the model.

use super::{runtime, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const DECREMENT: u32 = 0x00fd_f1c4;
const SENTINEL: u32 = 0x0109_b220;
const REF_COUNT: u32 = 4;
const RELEASE_SLOT: u32 = 4;
const STRING_HEADER: u32 = 8;
const VECTOR_DEALLOCATE: u32 = 0x00aa_4060;
const FREE_ARRAY: u32 = 0x00aa_10f0;
const FIRST: u32 = 4;
const LAST: u32 = 8;
const LIMIT: u32 = 12;

fn release_object(e: &mut Engine, slot: u32, adjust: u32) {
    let owner = e.mem.u32(slot);
    if owner == 0 {
        return;
    }
    let object = owner.wrapping_add(adjust);
    let count = object.wrapping_add(REF_COUNT);
    if e.call(DECREMENT, &args![count]).u32() == 0 {
        e.vcall(object, RELEASE_SLOT, &[]);
    }
}

fn release_string(e: &mut Engine, slot: u32) {
    let chars = e.mem.u32(slot);
    if chars != e.mem.u32(SENTINEL) {
        e.call(DECREMENT, &args![chars.wrapping_sub(STRING_HEADER)]);
    }
}

fn release_array(e: &mut Engine, end: u32, count: u32, release: fn(&mut Engine, u32)) {
    const POINTER_BYTES: u32 = 4;
    for index in 1..=count {
        release(e, end.wrapping_sub(index * POINTER_BYTES));
    }
}

fn destroy_array(e: &mut Engine, base: u32, stride: u32, count: i32, destructor: u32) {
    typed_call!(
        FAMILY,
        0x00ec_5fce,
        runtime::eh_vector_destructor_iterator(e, Ptr::new(base), stride, count, destructor)
    );
}

fn delete_lock(e: &mut Engine, section: u32) {
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    e.call(DELETE_CRITICAL_SECTION, &args![section]);
}

fn release_handle(e: &mut Engine, import: u32, slot: u32) {
    let handle = e.mem.u32(slot);
    e.call(import, &args![handle]);
}

fn remove_setting(e: &mut Engine, setting: u32, vtable: u32, get_collection: u32, singleton: u32) {
    const REMOVE_SLOT: u32 = 8;
    const BASE_DESTRUCTOR: u32 = 0x0040_4950;
    e.mem.set_u32(setting, vtable);
    e.call(get_collection, &[]);
    let collection = e.mem.u32(singleton);
    e.vcall(collection, REMOVE_SLOT, &args![setting]);
    e.call(BASE_DESTRUCTOR, &args![setting]);
}

fn drop_ini_setting(e: &mut Engine, setting: u32) {
    const VTABLE: u32 = 0x0101_7720;
    const GET_COLLECTION: u32 = 0x0044_f570;
    const COLLECTION: u32 = 0x011f_96a0;
    remove_setting(e, setting, VTABLE, GET_COLLECTION, COLLECTION);
}

fn drop_pref_setting(e: &mut Engine, setting: u32) {
    const VTABLE: u32 = 0x0102_2738;
    const GET_COLLECTION: u32 = 0x004d_e4a0;
    const COLLECTION: u32 = 0x011f_35a0;
    remove_setting(e, setting, VTABLE, GET_COLLECTION, COLLECTION);
}

fn drop_map(e: &mut Engine, map: u32, derived: u32, base: u32) {
    const DESTROY: u32 = 0x00ae_91f0;
    const BUCKETS: u32 = 8;
    for vtable in [derived, base] {
        e.mem.set_u32(map, vtable);
        e.call(DESTROY, &args![map]);
    }
    let buckets = e.mem.u32(map + BUCKETS);
    e.call(FREE_ARRAY, &args![buckets]);
}

fn drop_buffer(e: &mut Engine, owner: u32) {
    const VTABLE: u32 = 0x010b_7f00;
    const RELEASE: u32 = 8;
    let block = e.mem.u32(owner + FIRST);
    e.mem.set_u32(owner, VTABLE);
    if block != 0 {
        let target = e.mem.u32(VTABLE + RELEASE);
        e.call(target, &args![owner, block]);
        e.mem.set_u32(owner + FIRST, 0);
        e.mem.set_u32(owner + LIMIT, 0);
        e.mem.set_u32(owner + LAST, 0);
    }
}

fn delete_words(e: &mut Engine, owner: u32) {
    typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_7f50,
        crate::speedtree::branch_sort::tidy_words(e, Ptr::new(owner))
    );
    delete(e, e.mem.u32(owner));
}
fn delete(e: &mut Engine, block: u32) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(block))
    );
}
fn tidy_string(e: &mut Engine, global: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a730,
        crate::forms::debug_string::tidy(e, global, true, 0)
    );
}

// Typed from 00fc9090
pub fn destroy_array_00fc9090(e: &mut Engine) {
    destroy_array(e, 0x011c_5d10, 0x18, 0x14, 0x0048_9070);
}

// Typed from 00fc9a10
pub fn destroy_array_00fc9a10(e: &mut Engine) {
    destroy_array(e, 0x011c_7804, 0x4, 0x3, 0x0045_cec0);
}

// Typed from 00fc9a60
pub fn destroy_array_00fc9a60(e: &mut Engine) {
    destroy_array(e, 0x011c_7860, 0x4, 0x3, 0x0045_cec0);
}

// Typed from 00fcb260
pub fn destroy_array_00fcb260(e: &mut Engine) {
    destroy_array(e, 0x011c_b3e0, 0x8, 0xe, 0x0046_ffb0);
}

// Typed from 00fcb280
pub fn destroy_array_00fcb280(e: &mut Engine) {
    destroy_array(e, 0x011c_b450, 0x8, 0xe, 0x0046_ffb0);
}

// Typed from 00fcb8c0
pub fn destroy_array_00fcb8c0(e: &mut Engine) {
    destroy_array(e, 0x011c_bf60, 0x54, 0x2, 0x005a_a1a0);
}

// Typed from 00fd7ad0
pub fn destroy_array_00fd7ad0(e: &mut Engine) {
    destroy_array(e, 0x011d_8828, 0x1c, 0x3, 0x0070_1500);
}

// Typed from 00fd7f30
pub fn destroy_array_00fd7f30(e: &mut Engine) {
    destroy_array(e, 0x011d_a1b0, 0xc, 0x5, 0x0044_f4f0);
}

// Typed from 00fd8c20
pub fn destroy_array_00fd8c20(e: &mut Engine) {
    destroy_array(e, 0x011d_d9e8, 0x24, 0x14, 0x0083_b7d0);
}

// Typed from 00fda000
pub fn destroy_base_00fda000(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_32f4;
    const VTABLE: u32 = 0x0109_4d9c;
    const DESTROY: u32 = 0x00a0_d2a0;
    e.mem.set_u32(GLOBAL, VTABLE);
    e.call(DESTROY, &args![GLOBAL]);
}

// Typed from 00fda020
pub fn drop_map_00fda020(e: &mut Engine) {
    drop_map(e, 0x011f_3308, 0x0109_4e3c, 0x0109_4e5c);
}

// Typed from 00fda0a0
pub fn destroy_global_00fda0a0(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x004e_d900;
    const GLOBAL: u32 = 0x011f_3318;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda0f0
pub fn destroy_global_00fda0f0(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x004e_d900;
    const GLOBAL: u32 = 0x011f_3324;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda140
pub fn delete_lock_00fda140(e: &mut Engine) {
    delete_lock(e, 0x011f_3330);
}

// Typed from 00fda150
pub fn destroy_global_00fda150(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00ae_83e0;
    const GLOBAL: u32 = 0x011f_3348;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda170
pub fn destroy_global_00fda170(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00ae_83e0;
    const GLOBAL: u32 = 0x011f_3350;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda190
pub fn drop_map_00fda190(e: &mut Engine) {
    drop_map(e, 0x011f_3358, 0x0109_4e7c, 0x0109_4e9c);
}

// Typed from 00fda210
pub fn drop_ini_setting_00fda210(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3368);
}

// Typed from 00fda2b0
pub fn drop_ini_setting_00fda2b0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_33bc);
}

// Typed from 00fda330
pub fn drop_ini_setting_00fda330(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_33c8);
}

// Typed from 00fda3b0
pub fn delete_lock_00fda3b0(e: &mut Engine) {
    delete_lock(e, 0x011f_33dc);
}

// Typed from 00fda3c0
pub fn drop_ini_setting_00fda3c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3414);
}

// Typed from 00fda440
pub fn drop_ini_setting_00fda440(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3420);
}

// Typed from 00fda4c0
pub fn drop_ini_setting_00fda4c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_342c);
}

// Typed from 00fda540
pub fn drop_ini_setting_00fda540(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3438);
}

// Typed from 00fda5c0
pub fn drop_ini_setting_00fda5c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3444);
}

// Typed from 00fda640
pub fn drop_ini_setting_00fda640(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3450);
}

// Typed from 00fda6c0
pub fn drop_ini_setting_00fda6c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_345c);
}

// Typed from 00fda740
pub fn drop_ini_setting_00fda740(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3468);
}

// Typed from 00fda7c0
pub fn destroy_global_00fda7c0(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00a1_e900;
    const GLOBAL: u32 = 0x011f_34e0;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda7e0
pub fn destroy_global_00fda7e0(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00a1_ec70;
    const GLOBAL: u32 = 0x011f_34f4;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fda800
pub fn reset_array_00fda800(e: &mut Engine) {
    const ARRAY: u32 = 0x011f_3508;
    const VTABLE: u32 = 0x0109_568c;
    e.mem.set_u32(ARRAY, VTABLE);
    let data = e.mem.u32(ARRAY + FIRST);
    e.call(FREE_ARRAY, &args![data]);
}

// Typed from 00fda830
pub fn drop_ini_setting_00fda830(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_35d0);
}

// Typed from 00fda8b0
pub fn drop_ini_setting_00fda8b0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_35dc);
}

// Typed from 00fda930
pub fn drop_ini_setting_00fda930(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_35e8);
}

// Typed from 00fda9b0
pub fn drop_ini_setting_00fda9b0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_35f4);
}

// Typed from 00fdaa30
pub fn drop_ini_setting_00fdaa30(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3600);
}

// Typed from 00fdaab0
pub fn drop_ini_setting_00fdaab0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_360c);
}

// Typed from 00fdab30
pub fn drop_ini_setting_00fdab30(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3618);
}

// Typed from 00fdabb0
pub fn drop_ini_setting_00fdabb0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3624);
}

// Typed from 00fdac30
pub fn drop_ini_setting_00fdac30(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3638);
}

// Typed from 00fdacb0
pub fn drop_ini_setting_00fdacb0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_3644);
}

// Typed from 00fdad30
pub fn release_reference_00fdad30(e: &mut Engine) {
    release_object(e, 0x011f_36a4, 0);
}

// Typed from 00fdad60
pub fn drop_string_00fdad60(e: &mut Engine) {
    release_string(e, 0x011f_36c4);
}

// Typed from 00fdad80
pub fn drop_string_00fdad80(e: &mut Engine) {
    release_string(e, 0x011f_36cc);
}

// Typed from 00fdada0
pub fn release_reference_00fdada0(e: &mut Engine) {
    release_object(e, 0x011f_36d4, 0);
}

// Typed from 00fdadd0
pub fn drop_string_00fdadd0(e: &mut Engine) {
    release_string(e, 0x011f_3ec0);
}

// Typed from 00fdadf0
pub fn drop_string_00fdadf0(e: &mut Engine) {
    release_string(e, 0x011f_3ec4);
}

// Typed from 00fdae10
pub fn release_reference_00fdae10(e: &mut Engine) {
    release_object(e, 0x011f_3f40, 0);
}

// Typed from 00fdae40
pub fn delete_lock_00fdae40(e: &mut Engine) {
    delete_lock(e, 0x011f_4180);
}

// Typed from 00fdae60
pub fn delete_lock_00fdae60(e: &mut Engine) {
    delete_lock(e, 0x011f_4380);
}

// Typed from 00fdae70
pub fn release_reference_00fdae70(e: &mut Engine) {
    release_object(e, 0x011f_4410, 0);
}

// Typed from 00fdaea0
pub fn release_reference_00fdaea0(e: &mut Engine) {
    release_object(e, 0x011f_4438, 0);
}

// Typed from 00fdaed0
pub fn release_reference_00fdaed0(e: &mut Engine) {
    release_object(e, 0x011f_4444, 0);
}

// Typed from 00fdaf00
pub fn delete_lock_00fdaf00(e: &mut Engine) {
    delete_lock(e, 0x011f_4580);
}

// Typed from 00fdaf10
pub fn release_objects_00fdaf10(e: &mut Engine) {
    release_array(e, 0x011f_453c, 10, |e, slot| release_object(e, slot, 0));
}

// Typed from 00fdaf50
pub fn delete_lock_00fdaf50(e: &mut Engine) {
    delete_lock(e, 0x011f_4800);
}

// Typed from 00fdaf60
pub fn release_handle_00fdaf60(e: &mut Engine) {
    release_handle(e, 0x00fd_f07c, 0x011f_4798);
}

// Typed from 00fdaf70
pub fn delete_lock_00fdaf70(e: &mut Engine) {
    delete_lock(e, 0x011f_4900);
}

// Typed from 00fdaf80
pub fn release_strings_00fdaf80(e: &mut Engine) {
    release_array(e, 0x011f_49d8, 10, release_string);
}

// Typed from 00fdafb0
pub fn release_reference_00fdafb0(e: &mut Engine) {
    release_object(e, 0x011f_49ac, 0);
}

// Typed from 00fdafe0
pub fn drop_string_00fdafe0(e: &mut Engine) {
    release_string(e, 0x011f_49e0);
}

// Typed from 00fdb000
pub fn release_reference_00fdb000(e: &mut Engine) {
    release_object(e, 0x011f_4a14, 0);
}

// Typed from 00fdb030
pub fn release_reference_00fdb030(e: &mut Engine) {
    release_object(e, 0x011f_4a64, 0);
}

// Typed from 00fdb060
pub fn release_reference_00fdb060(e: &mut Engine) {
    release_object(e, 0x011f_4a7c, 0);
}

// Typed from 00fdb090
pub fn release_reference_00fdb090(e: &mut Engine) {
    release_object(e, 0x011f_5ae8, 0);
}

// Typed from 00fdb0c0
pub fn delete_lock_00fdb0c0(e: &mut Engine) {
    delete_lock(e, 0x011f_5c80);
}

// Typed from 00fdb0d0
pub fn release_reference_00fdb0d0(e: &mut Engine) {
    release_object(e, 0x011f_5d28, 0);
}

// Typed from 00fdb100
pub fn free_array_00fdb100(e: &mut Engine) {
    const SLOT: u32 = 0x011f_5e44;
    let data = e.mem.u32(SLOT);
    e.call(FREE_ARRAY, &args![data]);
}

// Typed from 00fdb110
pub fn release_reference_00fdb110(e: &mut Engine) {
    release_object(e, 0x011f_5e7c, 0);
}

// Typed from 00fdb140
pub fn release_reference_00fdb140(e: &mut Engine) {
    release_object(e, 0x011f_5e74, 0);
}

// Typed from 00fdb170
pub fn release_strings_00fdb170(e: &mut Engine) {
    release_array(e, 0x011f_5eac, 4, release_string);
}

// Typed from 00fdb1a0
pub fn release_reference_00fdb1a0(e: &mut Engine) {
    release_object(e, 0x011f_5ed4, 0);
}

// Typed from 00fdb1d0
pub fn release_reference_00fdb1d0(e: &mut Engine) {
    release_object(e, 0x011f_5f3c, 0);
}

// Typed from 00fdb200
pub fn release_reference_00fdb200(e: &mut Engine) {
    release_object(e, 0x011f_5f50, 0);
}

// Typed from 00fdb230
pub fn release_reference_00fdb230(e: &mut Engine) {
    release_object(e, 0x011f_6004, 0);
}

// Typed from 00fdb260
pub fn delete_lock_00fdb260(e: &mut Engine) {
    delete_lock(e, 0x011f_600c);
}

// Typed from 00fdb270
pub fn destroy_block_00fdb270(e: &mut Engine) {
    const OBJECT: u32 = 0x011a_c040;
    const VTABLE: u32 = 0x010a_1458;
    const RELEASE: u32 = 0x00a4_7600;
    let held = e.mem.u32(OBJECT + FIRST);
    e.mem.set_u32(OBJECT, VTABLE);
    e.call(RELEASE, &args![held]);
}

// Typed from 00fdb2a0
pub fn delete_lock_00fdb2a0(e: &mut Engine) {
    delete_lock(e, 0x011f_6bb8);
}

// Typed from 00fdb2b0
pub fn delete_lock_00fdb2b0(e: &mut Engine) {
    delete_lock(e, 0x011f_6bd4);
}

// Typed from 00fdb2c0
pub fn drop_ini_setting_00fdb2c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6d9c);
}

// Typed from 00fdb340
pub fn drop_ini_setting_00fdb340(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6da8);
}

// Typed from 00fdb3c0
pub fn drop_ini_setting_00fdb3c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6db4);
}

// Typed from 00fdb440
pub fn drop_ini_setting_00fdb440(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6dc0);
}

// Typed from 00fdb4c0
pub fn drop_ini_setting_00fdb4c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6dcc);
}

// Typed from 00fdb540
pub fn drop_ini_setting_00fdb540(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6dd8);
}

// Typed from 00fdb5c0
pub fn drop_ini_setting_00fdb5c0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6de4);
}

// Typed from 00fdb640
pub fn empty_00fdb640(_e: &mut Engine) {}

// Typed from 00fdb650
pub fn drop_ini_setting_00fdb650(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6dfc);
}

// Typed from 00fdb6d0
pub fn drop_pref_setting_00fdb6d0(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e14);
}

// Typed from 00fdb750
pub fn drop_pref_setting_00fdb750(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e20);
}

// Typed from 00fdb7d0
pub fn drop_pref_setting_00fdb7d0(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e2c);
}

// Typed from 00fdb850
pub fn drop_pref_setting_00fdb850(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e38);
}

// Typed from 00fdb8d0
pub fn drop_pref_setting_00fdb8d0(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e44);
}

// Typed from 00fdb950
pub fn drop_pref_setting_00fdb950(e: &mut Engine) {
    drop_pref_setting(e, 0x011f_6e50);
}

// Typed from 00fdb9d0
pub fn drop_ini_setting_00fdb9d0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e5c);
}

// Typed from 00fdba50
pub fn drop_ini_setting_00fdba50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e68);
}

// Typed from 00fdbad0
pub fn drop_ini_setting_00fdbad0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e74);
}

// Typed from 00fdbb50
pub fn drop_ini_setting_00fdbb50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e80);
}

// Typed from 00fdbbd0
pub fn drop_ini_setting_00fdbbd0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e8c);
}

// Typed from 00fdbc50
pub fn drop_ini_setting_00fdbc50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6e98);
}

// Typed from 00fdbcd0
pub fn drop_ini_setting_00fdbcd0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6ea4);
}

// Typed from 00fdbd50
pub fn drop_ini_setting_00fdbd50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6eb0);
}

// Typed from 00fdbdd0
pub fn drop_ini_setting_00fdbdd0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6ebc);
}

// Typed from 00fdbe50
pub fn drop_ini_setting_00fdbe50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6ec8);
}

// Typed from 00fdbed0
pub fn drop_ini_setting_00fdbed0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6ed4);
}

// Typed from 00fdbf50
pub fn drop_ini_setting_00fdbf50(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_6ee0);
}

// Typed from 00fdbff0
pub fn drop_ini_setting_00fdbff0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_7130);
}

// Typed from 00fdc070
pub fn drop_ini_setting_00fdc070(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_713c);
}

// Typed from 00fdc0f0
pub fn drop_ini_setting_00fdc0f0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_7148);
}

// Typed from 00fdc170
pub fn drop_ini_setting_00fdc170(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_7154);
}

// Typed from 00fdc1f0
pub fn drop_ini_setting_00fdc1f0(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_7160);
}

// Typed from 00fdc270
pub fn drop_ini_setting_00fdc270(e: &mut Engine) {
    drop_ini_setting(e, 0x011f_716c);
}

// Typed from 00fdc370
pub fn delete_lock_00fdc370(e: &mut Engine) {
    delete_lock(e, 0x011f_8170);
}

// Typed from 00fdc380
pub fn release_reference_00fdc380(e: &mut Engine) {
    release_object(e, 0x011f_8188, 0x158);
}

// Typed from 00fdc3c0
pub fn destroy_array_00fdc3c0(e: &mut Engine) {
    destroy_array(e, 0x011f_8190, 0x4, 0x12, 0x00af_c720);
}

// Typed from 00fdc3f0
pub fn delete_lock_00fdc3f0(e: &mut Engine) {
    delete_lock(e, 0x011f_8254);
}

// Typed from 00fdc410
pub fn delete_ints_00fdc410(e: &mut Engine) {
    const VECTOR: u32 = 0x011f_8bdc;
    const MANAGER: u32 = 0x011f_6238;
    typed_call!(
        crate::speedtree::FAMILY,
        0x00b0_e7f0,
        crate::speedtree::basic_vectors::tidy_ints(e, Ptr::new(VECTOR))
    );
    let data = e.mem.u32(VECTOR);
    e.call(VECTOR_DEALLOCATE, &args![MANAGER, data]);
}

// Typed from 00fdc480
pub fn delete_lock_00fdc480(e: &mut Engine) {
    delete_lock(e, 0x011f_8bc4);
}

// Typed from 00fdc490
pub fn tidy_string_00fdc490(e: &mut Engine) {
    tidy_string(e, 0x011f_8ba4);
}

// Typed from 00fdc4b0
pub fn tidy_string_00fdc4b0(e: &mut Engine) {
    tidy_string(e, 0x011f_8b84);
}

// Typed from 00fdc4d0
pub fn delete_words_00fdc4d0(e: &mut Engine) {
    delete_words(e, 0x011f_8c68);
}

// Typed from 00fdc530
pub fn delete_words_00fdc530(e: &mut Engine) {
    delete_words(e, 0x011f_8c18);
}

// Typed from 00fdc590
pub fn delete_words_00fdc590(e: &mut Engine) {
    delete_words(e, 0x011f_8c50);
}

// Typed from 00fdc5f0
pub fn delete_words_00fdc5f0(e: &mut Engine) {
    delete_words(e, 0x011f_8c80);
}

// Typed from 00fdc660
pub fn delete_block_00fdc660(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_8d84;
    const BLOCK: u32 = GLOBAL + FIRST;
    e.mem.set_u16(GLOBAL, 0);
    delete(e, e.mem.u32(BLOCK));
    e.mem.set_u32(BLOCK, 0);
}

// Typed from 00fdc690
pub fn destroy_spline_map_00fdc690(e: &mut Engine) {
    const MAP: u32 = 0x011f_8e2c;
    typed_call!(
        crate::speedtree::FAMILY,
        0x00b3_ba90,
        crate::speedtree::spline::fn_00b3ba90(e, Ptr::new(MAP))
    );
    delete(e, e.mem.u32(MAP));
}

// Typed from 00fdc720
pub fn reset_vtable_00fdc720(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_8ebc;
    const VTABLE: u32 = 0x010a_58c8;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fdc750
pub fn release_reference_00fdc750(e: &mut Engine) {
    release_object(e, 0x011f_9154, 0);
}

// Typed from 00fdc7a0
pub fn empty_00fdc7a0(_e: &mut Engine) {}

// Typed from 00fdc7b0
pub fn release_reference_00fdc7b0(e: &mut Engine) {
    release_object(e, 0x011f_950c, 0);
}

// Typed from 00fdc7e0
pub fn release_reference_00fdc7e0(e: &mut Engine) {
    release_object(e, 0x011f_9510, 0);
}

// Typed from 00fdc810
pub fn release_reference_00fdc810(e: &mut Engine) {
    release_object(e, 0x011f_9514, 0);
}

// Typed from 00fdc840
pub fn release_reference_00fdc840(e: &mut Engine) {
    release_object(e, 0x011f_9518, 0);
}

// Typed from 00fdc870
pub fn release_reference_00fdc870(e: &mut Engine) {
    release_object(e, 0x011f_951c, 0);
}

// Typed from 00fdc8a0
pub fn release_reference_00fdc8a0(e: &mut Engine) {
    release_object(e, 0x011f_9520, 0);
}

// Typed from 00fdc8d0
pub fn release_reference_00fdc8d0(e: &mut Engine) {
    release_object(e, 0x011f_9524, 0);
}

// Typed from 00fdc900
pub fn release_reference_00fdc900(e: &mut Engine) {
    release_object(e, 0x011f_9528, 0);
}

// Typed from 00fdc930
pub fn release_reference_00fdc930(e: &mut Engine) {
    release_object(e, 0x011f_952c, 0);
}

// Typed from 00fdc960
pub fn release_reference_00fdc960(e: &mut Engine) {
    release_object(e, 0x011f_9530, 0);
}

// Typed from 00fdc990
pub fn release_reference_00fdc990(e: &mut Engine) {
    release_object(e, 0x011f_9534, 0);
}

// Typed from 00fdc9c0
pub fn release_reference_00fdc9c0(e: &mut Engine) {
    release_object(e, 0x011f_9538, 0);
}

// Typed from 00fdc9f0
pub fn release_reference_00fdc9f0(e: &mut Engine) {
    release_object(e, 0x011f_953c, 0);
}

// Typed from 00fdca20
pub fn release_reference_00fdca20(e: &mut Engine) {
    release_object(e, 0x011f_9540, 0);
}

// Typed from 00fdca50
pub fn release_reference_00fdca50(e: &mut Engine) {
    release_object(e, 0x011f_9544, 0);
}

// Typed from 00fdca80
pub fn release_reference_00fdca80(e: &mut Engine) {
    release_object(e, 0x011f_95d4, 0);
}

// Typed from 00fdcab0
pub fn release_reference_00fdcab0(e: &mut Engine) {
    release_object(e, 0x011f_95e4, 0);
}

// Typed from 00fdcae0
pub fn release_reference_00fdcae0(e: &mut Engine) {
    release_object(e, 0x011f_95e8, 0);
}

// Typed from 00fdcb10
pub fn release_reference_00fdcb10(e: &mut Engine) {
    release_object(e, 0x011f_9508, 0);
}

// Typed from 00fdcb40
pub fn destroy_array_00fdcb40(e: &mut Engine) {
    destroy_array(e, 0x011f_9548, 0x4, 0x23, 0x00b6_6f20);
}

// Typed from 00fdcb60
pub fn release_reference_00fdcb60(e: &mut Engine) {
    release_object(e, 0x011f_95d8, 0);
}

// Typed from 00fdcb90
pub fn release_reference_00fdcb90(e: &mut Engine) {
    release_object(e, 0x011f_95ec, 0);
}

// Typed from 00fdcbc0
pub fn release_reference_00fdcbc0(e: &mut Engine) {
    release_object(e, 0x011f_95f0, 0);
}

// Typed from 00fdcc30
pub fn destroy_global_00fdcc30(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00b5_80a0;
    const GLOBAL: u32 = 0x011f_9670_u32;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fdcc40
pub fn destroy_global_00fdcc40(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00b7_fbe0;
    const GLOBAL: u32 = 0x011f_965c_u32;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fdcc80
pub fn destroy_global_00fdcc80(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00b7_fbe0;
    const GLOBAL: u32 = 0x011f_9f08_u32;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fdcc90
pub fn destroy_global_00fdcc90(e: &mut Engine) {
    const DESTRUCTOR: u32 = 0x00b6_0420;
    const GLOBAL: u32 = 0x011f_9f1c_u32;
    e.call(DESTRUCTOR, &args![GLOBAL]);
}

// Typed from 00fdcca0
pub fn release_reference_00fdcca0(e: &mut Engine) {
    release_object(e, 0x011f_a008, 0);
}

// Typed from 00fdccd0
pub fn destroy_array_00fdccd0(e: &mut Engine) {
    destroy_array(e, 0x011f_a024, 0x4, 0xa, 0x00b6_6f20);
}

// Typed from 00fdcd00
pub fn destroy_array_00fdcd00(e: &mut Engine) {
    destroy_array(e, 0x011f_da48, 0x4, 0xd0, 0x00b6_6f20);
}

// Typed from 00fdcd20
pub fn destroy_array_00fdcd20(e: &mut Engine) {
    destroy_array(e, 0x011f_dd88, 0x4, 0x9c, 0x00b6_6f20);
}

// Typed from 00fdcd40
pub fn destroy_array_00fdcd40(e: &mut Engine) {
    destroy_array(e, 0x011f_ebd8, 0x4, 0x16, 0x0045_cec0);
}

// Typed from 00fdcd60
pub fn destroy_array_00fdcd60(e: &mut Engine) {
    destroy_array(e, 0x011f_ec30, 0x4, 0x16, 0x0045_cec0);
}

// Typed from 00fdcd80
pub fn destroy_array_00fdcd80(e: &mut Engine) {
    destroy_array(e, 0x011f_dff8, 0x4, 0x2f7, 0x00b7_9930);
}

// Typed from 00fdcda0
pub fn release_reference_00fdcda0(e: &mut Engine) {
    release_object(e, 0x011f_edc4, 0);
}

// Typed from 00fdcdd0
pub fn destroy_array_00fdcdd0(e: &mut Engine) {
    destroy_array(e, 0x011f_f4a0, 0x4, 0x3, 0x0045_cec0);
}

// Typed from 00fdcdf0
pub fn destroy_array_00fdcdf0(e: &mut Engine) {
    destroy_array(e, 0x011f_f4ac, 0x4, 0x6, 0x0045_cec0);
}

// Typed from 00fdce10
pub fn release_reference_00fdce10(e: &mut Engine) {
    release_object(e, 0x011f_ffe0, 0);
}

// Typed from 00fdce40
pub fn drop_buffer_00fdce40(e: &mut Engine) {
    drop_buffer(e, 0x011a_da00);
}

// Typed from 00fdce80
pub fn drop_buffer_00fdce80(e: &mut Engine) {
    drop_buffer(e, 0x011a_da10);
}

// Typed from 00fdcef0
pub fn release_reference_00fdcef0(e: &mut Engine) {
    release_object(e, 0x0120_03f4, 0);
}

// Typed from 00fdcf30
pub fn destroy_array_00fdcf30(e: &mut Engine) {
    destroy_array(e, 0x0120_05c8, 0x4, 0x2, 0x00b6_6f20);
}

// Typed from 00fdcf50
pub fn destroy_array_00fdcf50(e: &mut Engine) {
    destroy_array(e, 0x0120_05d0, 0x4, 0x4, 0x00b6_6f20);
}

// Typed from 00fdcf70
pub fn destroy_array_00fdcf70(e: &mut Engine) {
    destroy_array(e, 0x0120_05e0, 0x4, 0x1, 0x00b7_9930);
}

// Typed from 00fdcf90
pub fn release_reference_00fdcf90(e: &mut Engine) {
    release_object(e, 0x0120_07c4, 0);
}

// Typed from 00fdcfc0
pub fn destroy_block_00fdcfc0(e: &mut Engine) {
    const OBJECT: u32 = 0x011a_e5d8;
    const VTABLE: u32 = 0x010b_9d24;
    const RELEASE: u32 = FREE_ARRAY;
    let held = e.mem.u32(OBJECT + FIRST);
    e.mem.set_u32(OBJECT, VTABLE);
    e.call(RELEASE, &args![held]);
}

// Typed from 00fdcfe0
pub fn release_reference_00fdcfe0(e: &mut Engine) {
    release_object(e, 0x0120_0810, 0);
}

// Typed from 00fdd010
pub fn release_reference_00fdd010(e: &mut Engine) {
    release_object(e, 0x0120_0814, 0);
}

// Typed from 00fdd040
pub fn release_reference_00fdd040(e: &mut Engine) {
    release_object(e, 0x0120_0818, 0);
}

// Typed from 00fdd070
pub fn release_reference_00fdd070(e: &mut Engine) {
    release_object(e, 0x0120_083c, 0);
}

// Typed from 00fdd0a0
pub fn release_reference_00fdd0a0(e: &mut Engine) {
    release_object(e, 0x0120_0840, 0);
}

// Typed from 00fdd0d0
pub fn destroy_array_00fdd0d0(e: &mut Engine) {
    destroy_array(e, 0x0120_0c48, 0x4, 0x32, 0x00b6_6f20);
}

// Typed from 00fdd0f0
pub fn destroy_array_00fdd0f0(e: &mut Engine) {
    destroy_array(e, 0x0120_0d10, 0x4, 0x32, 0x00b6_6f20);
}

// Typed from 00fdd110
pub fn destroy_array_00fdd110(e: &mut Engine) {
    destroy_array(e, 0x0120_0dd8, 0x4, 0x39, 0x00b6_6f20);
}

// Typed from 00fdd130
pub fn destroy_array_00fdd130(e: &mut Engine) {
    destroy_array(e, 0x0120_1080, 0x4, 0x11, 0x0045_cec0);
}

// Typed from 00fdd150
pub fn destroy_array_00fdd150(e: &mut Engine) {
    destroy_array(e, 0x0120_10c4, 0x4, 0xa, 0x0045_cec0);
}

// Typed from 00fdd170
pub fn destroy_array_00fdd170(e: &mut Engine) {
    destroy_array(e, 0x0120_0ec0, 0x4, 0x70, 0x00b7_9930);
}

// Typed from 00fdd190
pub fn release_reference_00fdd190(e: &mut Engine) {
    release_object(e, 0x0120_1f40, 0);
}

// Typed from 00fdd1c0
pub fn release_reference_00fdd1c0(e: &mut Engine) {
    release_object(e, 0x0120_1f44, 0);
}

// Typed from 00fdd1f0
pub fn release_reference_00fdd1f0(e: &mut Engine) {
    release_object(e, 0x0120_1f48, 0);
}

// Typed from 00fdd220
pub fn release_reference_00fdd220(e: &mut Engine) {
    release_object(e, 0x0120_1f58, 0);
}

// Typed from 00fdd250
pub fn release_reference_00fdd250(e: &mut Engine) {
    release_object(e, 0x0120_1fc4, 0);
}

// Typed from 00fdd280
pub fn release_reference_00fdd280(e: &mut Engine) {
    release_object(e, 0x0120_1fd0, 0);
}

// Typed from 00fdd2b0
pub fn release_reference_00fdd2b0(e: &mut Engine) {
    release_object(e, 0x0120_21e0, 0);
}

// Typed from 00fdd2e0
pub fn release_reference_00fdd2e0(e: &mut Engine) {
    release_object(e, 0x0120_21e4, 0);
}

// Typed from 00fdd310
pub fn destroy_array_00fdd310(e: &mut Engine) {
    destroy_array(e, 0x0120_2230, 0x4, 0x21, 0x00b7_9930);
}

// Typed from 00fdd330
pub fn destroy_array_00fdd330(e: &mut Engine) {
    destroy_array(e, 0x0120_22c0, 0x4, 0x1a, 0x00b7_9930);
}

// Typed from 00fdd350
pub fn destroy_array_00fdd350(e: &mut Engine) {
    destroy_array(e, 0x0120_2350, 0x4, 0x1e, 0x00b7_9930);
}

// Typed from 00fdd3b0
pub fn release_reference_00fdd3b0(e: &mut Engine) {
    release_object(e, 0x0120_24f8, 0);
}

// Typed from 00fdd3e0
pub fn release_reference_00fdd3e0(e: &mut Engine) {
    release_object(e, 0x0120_24f0, 0);
}

// Typed from 00fdd410
pub fn delete_lock_00fdd410(e: &mut Engine) {
    delete_lock(e, 0x0120_2600);
}

// Typed from 00fdd430
pub fn delete_lock_00fdd430(e: &mut Engine) {
    delete_lock(e, 0x0120_2d78);
}

// Typed from 00fdd440
pub fn drop_ini_setting_00fdd440(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_2da8);
}

// Typed from 00fdd4c0
pub fn drop_ini_setting_00fdd4c0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_2db4);
}

// Typed from 00fdd540
pub fn drop_ini_setting_00fdd540(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_2dc0);
}

// Typed from 00fdd5c0
pub fn drop_ini_setting_00fdd5c0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_2dcc);
}

// Typed from 00fdd640
pub fn destroy_three_00fdd640(e: &mut Engine) {
    const GLOBAL: u32 = 0x0120_2e20;
    const VTABLE: u32 = 0x010c_1c5c;
    const DESTROY: u32 = 0x00c4_6420;
    const COUNT: u32 = 3;
    e.mem.set_u32(GLOBAL, VTABLE);
    let block = e.mem.u32(GLOBAL + FIRST);
    if block != 0 {
        e.call(DESTROY, &args![block, COUNT]);
    }
}

// Typed from 00fdd690
pub fn release_reference_00fdd690(e: &mut Engine) {
    release_object(e, 0x0120_2e14, 0);
}

// Typed from 00fdd6d0
pub fn drop_ini_setting_00fdd6d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3120);
}

// Typed from 00fdd750
pub fn drop_ini_setting_00fdd750(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_312c);
}

// Typed from 00fdd7d0
pub fn drop_ini_setting_00fdd7d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3138);
}

// Typed from 00fdd850
pub fn drop_ini_setting_00fdd850(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3144);
}

// Typed from 00fdd8d0
pub fn drop_ini_setting_00fdd8d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3150);
}

// Typed from 00fdd950
pub fn drop_ini_setting_00fdd950(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_315c);
}

// Typed from 00fdd9d0
pub fn drop_ini_setting_00fdd9d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3168);
}

// Typed from 00fdda50
pub fn drop_ini_setting_00fdda50(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3174);
}

// Typed from 00fddad0
pub fn drop_ini_setting_00fddad0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3188);
}

// Typed from 00fddb50
pub fn drop_ini_setting_00fddb50(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_3194);
}

// Typed from 00fddbd0
pub fn drop_ini_setting_00fddbd0(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_31a0);
}

// Typed from 00fddc50
pub fn drop_ini_setting_00fddc50(e: &mut Engine) {
    drop_ini_setting(e, 0x0120_31ac);
}

// Typed from 00fddcd0
pub fn delete_lock_00fddcd0(e: &mut Engine) {
    delete_lock(e, 0x0120_3328);
}

// Typed from 00fddce0
pub fn release_reference_00fddce0(e: &mut Engine) {
    release_object(e, 0x0120_43c0, 0);
}

// Typed from 00fddd20
pub fn reset_vtable_00fddd20(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_782c;
    const VTABLE: u32 = 0x010a_47b8;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fddd30
pub fn reset_vtable_00fddd30(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_7b0c;
    const VTABLE: u32 = 0x010a_47b8;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fddd40
pub fn destroy_base_00fddd40(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_7b54;
    const VTABLE: u32 = 0x010c_3af8;
    const DESTROY: u32 = 0x00cb_f1a0;
    e.mem.set_u32(GLOBAL, VTABLE);
    e.call(DESTROY, &args![GLOBAL]);
}

// Typed from 00fdde30
pub fn release_reference_00fdde30(e: &mut Engine) {
    release_object(e, 0x0126_7be0, 0);
}

// Typed from 00fde140
pub fn delete_lock_00fde140(e: &mut Engine) {
    delete_lock(e, 0x0126_7e48);
}

// Typed from 00fde150
pub fn release_handle_00fde150(e: &mut Engine) {
    release_handle(e, 0x00fd_f050, 0x0126_8108);
}

// Typed from 00fde160
pub fn delete_lock_00fde160(e: &mut Engine) {
    delete_lock(e, 0x0126_813c);
}

// Typed from 00fde170
pub fn drop_string_00fde170(e: &mut Engine) {
    release_string(e, 0x0126_8174);
}

// Typed from 00fde190
pub fn release_handle_00fde190(e: &mut Engine) {
    release_handle(e, 0x00fd_f050, 0x0126_81d8);
}

// Typed from 00fde1a0
pub fn delete_lock_00fde1a0(e: &mut Engine) {
    delete_lock(e, 0x0126_820c);
}

// Typed from 00fde1b0
pub fn drop_string_00fde1b0(e: &mut Engine) {
    release_string(e, 0x0126_826c);
}

// Typed from 00fde1d0
pub fn drop_string_00fde1d0(e: &mut Engine) {
    release_string(e, 0x0126_8290);
}

// Typed from 00fde220
pub fn release_reference_00fde220(e: &mut Engine) {
    release_object(e, 0x0126_82f0, 0);
}

// Typed from 00fde250
pub fn release_handle_00fde250(e: &mut Engine) {
    release_handle(e, 0x00fd_f050, 0x0126_835c);
}

// Typed from 00fde270
pub fn release_handle_00fde270(e: &mut Engine) {
    release_handle(e, 0x00fd_f050, 0x0126_87c8);
}

// Typed from 00fde280
pub fn reset_vtable_00fde280(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_87fc;
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde290
pub fn reset_vtable_00fde290(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_8b0c;
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde2a0
pub fn reset_vtable_00fde2a0(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_9b78;
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde2b0
pub fn reset_vtable_00fde2b0(e: &mut Engine) {
    const GLOBAL: u32 = 0x011b_7c00;
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde2c0
pub fn reset_vtable_00fde2c0(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_a420;
    const VTABLE: u32 = 0x010d_9fc4;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde2d0
pub fn reset_vtable_00fde2d0(e: &mut Engine) {
    const GLOBAL: u32 = 0x011b_dee0;
    const VTABLE: u32 = 0x010e_ad08;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde2e0
pub fn release_objects_00fde2e0(e: &mut Engine) {
    release_array(e, 0x0126_f508, 256, |e, slot| release_object(e, slot, 0));
}

// Typed from 00fde330
pub fn delete_lock_00fde330(e: &mut Engine) {
    delete_lock(e, 0x0126_f600);
}

// Typed from 00fde350
pub fn release_stage_00fde350(e: &mut Engine) {
    const CURRENT_STAGE: u32 = 0x0126_f730;
    const REF_COUNT: u32 = 0x60;
    const DELETE_STAGE: u32 = 0x00e7_ecd0;
    let stage = e.mem.u32(CURRENT_STAGE);
    if stage != 0 {
        let count = stage.wrapping_add(REF_COUNT);
        e.mem.set_u32(count, e.mem.u32(count).wrapping_sub(1));
        if e.mem.u32(count) == 0 {
            e.call(DELETE_STAGE, &args![stage]);
        }
    }
}

// Typed from 00fde370
pub fn drop_string_00fde370(e: &mut Engine) {
    release_string(e, 0x0126_f750);
}

// Typed from 00fde390
pub fn release_reference_00fde390(e: &mut Engine) {
    release_object(e, 0x0126_f910, 0);
}

// Typed from 00fde3c0
pub fn reset_vtable_00fde3c0(e: &mut Engine) {
    const GLOBAL: u32 = 0x0126_fa68;
    const VTABLE: u32 = 0x010f_16f4;
    e.mem.set_u32(GLOBAL, VTABLE);
}

// Typed from 00fde3d0
pub fn drop_ini_setting_00fde3d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0126_fac8);
}

// Typed from 00fde450
pub fn drop_ini_setting_00fde450(e: &mut Engine) {
    drop_ini_setting(e, 0x0126_fad4);
}

// Typed from 00fde4d0
pub fn drop_ini_setting_00fde4d0(e: &mut Engine) {
    drop_ini_setting(e, 0x0126_fae0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00fc_9090, destroy_array_00fc9090()),
        entry!(0x00fc_9a10, destroy_array_00fc9a10()),
        entry!(0x00fc_9a60, destroy_array_00fc9a60()),
        entry!(0x00fc_b260, destroy_array_00fcb260()),
        entry!(0x00fc_b280, destroy_array_00fcb280()),
        entry!(0x00fc_b8c0, destroy_array_00fcb8c0()),
        entry!(0x00fd_7ad0, destroy_array_00fd7ad0()),
        entry!(0x00fd_7f30, destroy_array_00fd7f30()),
        entry!(0x00fd_8c20, destroy_array_00fd8c20()),
        entry!(0x00fd_a000, destroy_base_00fda000()),
        entry!(0x00fd_a020, drop_map_00fda020()),
        entry!(0x00fd_a0a0, destroy_global_00fda0a0()),
        entry!(0x00fd_a0f0, destroy_global_00fda0f0()),
        entry!(0x00fd_a140, delete_lock_00fda140()),
        entry!(0x00fd_a150, destroy_global_00fda150()),
        entry!(0x00fd_a170, destroy_global_00fda170()),
        entry!(0x00fd_a190, drop_map_00fda190()),
        entry!(0x00fd_a210, drop_ini_setting_00fda210()),
        entry!(0x00fd_a2b0, drop_ini_setting_00fda2b0()),
        entry!(0x00fd_a330, drop_ini_setting_00fda330()),
        entry!(0x00fd_a3b0, delete_lock_00fda3b0()),
        entry!(0x00fd_a3c0, drop_ini_setting_00fda3c0()),
        entry!(0x00fd_a440, drop_ini_setting_00fda440()),
        entry!(0x00fd_a4c0, drop_ini_setting_00fda4c0()),
        entry!(0x00fd_a540, drop_ini_setting_00fda540()),
        entry!(0x00fd_a5c0, drop_ini_setting_00fda5c0()),
        entry!(0x00fd_a640, drop_ini_setting_00fda640()),
        entry!(0x00fd_a6c0, drop_ini_setting_00fda6c0()),
        entry!(0x00fd_a740, drop_ini_setting_00fda740()),
        entry!(0x00fd_a7c0, destroy_global_00fda7c0()),
        entry!(0x00fd_a7e0, destroy_global_00fda7e0()),
        entry!(0x00fd_a800, reset_array_00fda800()),
        entry!(0x00fd_a830, drop_ini_setting_00fda830()),
        entry!(0x00fd_a8b0, drop_ini_setting_00fda8b0()),
        entry!(0x00fd_a930, drop_ini_setting_00fda930()),
        entry!(0x00fd_a9b0, drop_ini_setting_00fda9b0()),
        entry!(0x00fd_aa30, drop_ini_setting_00fdaa30()),
        entry!(0x00fd_aab0, drop_ini_setting_00fdaab0()),
        entry!(0x00fd_ab30, drop_ini_setting_00fdab30()),
        entry!(0x00fd_abb0, drop_ini_setting_00fdabb0()),
        entry!(0x00fd_ac30, drop_ini_setting_00fdac30()),
        entry!(0x00fd_acb0, drop_ini_setting_00fdacb0()),
        entry!(0x00fd_ad30, release_reference_00fdad30()),
        entry!(0x00fd_ad60, drop_string_00fdad60()),
        entry!(0x00fd_ad80, drop_string_00fdad80()),
        entry!(0x00fd_ada0, release_reference_00fdada0()),
        entry!(0x00fd_add0, drop_string_00fdadd0()),
        entry!(0x00fd_adf0, drop_string_00fdadf0()),
        entry!(0x00fd_ae10, release_reference_00fdae10()),
        entry!(0x00fd_ae40, delete_lock_00fdae40()),
        entry!(0x00fd_ae60, delete_lock_00fdae60()),
        entry!(0x00fd_ae70, release_reference_00fdae70()),
        entry!(0x00fd_aea0, release_reference_00fdaea0()),
        entry!(0x00fd_aed0, release_reference_00fdaed0()),
        entry!(0x00fd_af00, delete_lock_00fdaf00()),
        entry!(0x00fd_af10, release_objects_00fdaf10()),
        entry!(0x00fd_af50, delete_lock_00fdaf50()),
        entry!(0x00fd_af60, release_handle_00fdaf60()),
        entry!(0x00fd_af70, delete_lock_00fdaf70()),
        entry!(0x00fd_af80, release_strings_00fdaf80()),
        entry!(0x00fd_afb0, release_reference_00fdafb0()),
        entry!(0x00fd_afe0, drop_string_00fdafe0()),
        entry!(0x00fd_b000, release_reference_00fdb000()),
        entry!(0x00fd_b030, release_reference_00fdb030()),
        entry!(0x00fd_b060, release_reference_00fdb060()),
        entry!(0x00fd_b090, release_reference_00fdb090()),
        entry!(0x00fd_b0c0, delete_lock_00fdb0c0()),
        entry!(0x00fd_b0d0, release_reference_00fdb0d0()),
        entry!(0x00fd_b100, free_array_00fdb100()),
        entry!(0x00fd_b110, release_reference_00fdb110()),
        entry!(0x00fd_b140, release_reference_00fdb140()),
        entry!(0x00fd_b170, release_strings_00fdb170()),
        entry!(0x00fd_b1a0, release_reference_00fdb1a0()),
        entry!(0x00fd_b1d0, release_reference_00fdb1d0()),
        entry!(0x00fd_b200, release_reference_00fdb200()),
        entry!(0x00fd_b230, release_reference_00fdb230()),
        entry!(0x00fd_b260, delete_lock_00fdb260()),
        entry!(0x00fd_b270, destroy_block_00fdb270()),
        entry!(0x00fd_b2a0, delete_lock_00fdb2a0()),
        entry!(0x00fd_b2b0, delete_lock_00fdb2b0()),
        entry!(0x00fd_b2c0, drop_ini_setting_00fdb2c0()),
        entry!(0x00fd_b340, drop_ini_setting_00fdb340()),
        entry!(0x00fd_b3c0, drop_ini_setting_00fdb3c0()),
        entry!(0x00fd_b440, drop_ini_setting_00fdb440()),
        entry!(0x00fd_b4c0, drop_ini_setting_00fdb4c0()),
        entry!(0x00fd_b540, drop_ini_setting_00fdb540()),
        entry!(0x00fd_b5c0, drop_ini_setting_00fdb5c0()),
        entry!(0x00fd_b640, empty_00fdb640()),
        entry!(0x00fd_b650, drop_ini_setting_00fdb650()),
        entry!(0x00fd_b6d0, drop_pref_setting_00fdb6d0()),
        entry!(0x00fd_b750, drop_pref_setting_00fdb750()),
        entry!(0x00fd_b7d0, drop_pref_setting_00fdb7d0()),
        entry!(0x00fd_b850, drop_pref_setting_00fdb850()),
        entry!(0x00fd_b8d0, drop_pref_setting_00fdb8d0()),
        entry!(0x00fd_b950, drop_pref_setting_00fdb950()),
        entry!(0x00fd_b9d0, drop_ini_setting_00fdb9d0()),
        entry!(0x00fd_ba50, drop_ini_setting_00fdba50()),
        entry!(0x00fd_bad0, drop_ini_setting_00fdbad0()),
        entry!(0x00fd_bb50, drop_ini_setting_00fdbb50()),
        entry!(0x00fd_bbd0, drop_ini_setting_00fdbbd0()),
        entry!(0x00fd_bc50, drop_ini_setting_00fdbc50()),
        entry!(0x00fd_bcd0, drop_ini_setting_00fdbcd0()),
        entry!(0x00fd_bd50, drop_ini_setting_00fdbd50()),
        entry!(0x00fd_bdd0, drop_ini_setting_00fdbdd0()),
        entry!(0x00fd_be50, drop_ini_setting_00fdbe50()),
        entry!(0x00fd_bed0, drop_ini_setting_00fdbed0()),
        entry!(0x00fd_bf50, drop_ini_setting_00fdbf50()),
        entry!(0x00fd_bff0, drop_ini_setting_00fdbff0()),
        entry!(0x00fd_c070, drop_ini_setting_00fdc070()),
        entry!(0x00fd_c0f0, drop_ini_setting_00fdc0f0()),
        entry!(0x00fd_c170, drop_ini_setting_00fdc170()),
        entry!(0x00fd_c1f0, drop_ini_setting_00fdc1f0()),
        entry!(0x00fd_c270, drop_ini_setting_00fdc270()),
        entry!(0x00fd_c370, delete_lock_00fdc370()),
        entry!(0x00fd_c380, release_reference_00fdc380()),
        entry!(0x00fd_c3c0, destroy_array_00fdc3c0()),
        entry!(0x00fd_c3f0, delete_lock_00fdc3f0()),
        entry!(0x00fd_c410, delete_ints_00fdc410()),
        entry!(0x00fd_c480, delete_lock_00fdc480()),
        entry!(0x00fd_c490, tidy_string_00fdc490()),
        entry!(0x00fd_c4b0, tidy_string_00fdc4b0()),
        entry!(0x00fd_c4d0, delete_words_00fdc4d0()),
        entry!(0x00fd_c530, delete_words_00fdc530()),
        entry!(0x00fd_c590, delete_words_00fdc590()),
        entry!(0x00fd_c5f0, delete_words_00fdc5f0()),
        entry!(0x00fd_c660, delete_block_00fdc660()),
        entry!(0x00fd_c690, destroy_spline_map_00fdc690()),
        entry!(0x00fd_c720, reset_vtable_00fdc720()),
        entry!(0x00fd_c750, release_reference_00fdc750()),
        entry!(0x00fd_c7a0, empty_00fdc7a0()),
        entry!(0x00fd_c7b0, release_reference_00fdc7b0()),
        entry!(0x00fd_c7e0, release_reference_00fdc7e0()),
        entry!(0x00fd_c810, release_reference_00fdc810()),
        entry!(0x00fd_c840, release_reference_00fdc840()),
        entry!(0x00fd_c870, release_reference_00fdc870()),
        entry!(0x00fd_c8a0, release_reference_00fdc8a0()),
        entry!(0x00fd_c8d0, release_reference_00fdc8d0()),
        entry!(0x00fd_c900, release_reference_00fdc900()),
        entry!(0x00fd_c930, release_reference_00fdc930()),
        entry!(0x00fd_c960, release_reference_00fdc960()),
        entry!(0x00fd_c990, release_reference_00fdc990()),
        entry!(0x00fd_c9c0, release_reference_00fdc9c0()),
        entry!(0x00fd_c9f0, release_reference_00fdc9f0()),
        entry!(0x00fd_ca20, release_reference_00fdca20()),
        entry!(0x00fd_ca50, release_reference_00fdca50()),
        entry!(0x00fd_ca80, release_reference_00fdca80()),
        entry!(0x00fd_cab0, release_reference_00fdcab0()),
        entry!(0x00fd_cae0, release_reference_00fdcae0()),
        entry!(0x00fd_cb10, release_reference_00fdcb10()),
        entry!(0x00fd_cb40, destroy_array_00fdcb40()),
        entry!(0x00fd_cb60, release_reference_00fdcb60()),
        entry!(0x00fd_cb90, release_reference_00fdcb90()),
        entry!(0x00fd_cbc0, release_reference_00fdcbc0()),
        entry!(0x00fd_cc30, destroy_global_00fdcc30()),
        entry!(0x00fd_cc40, destroy_global_00fdcc40()),
        entry!(0x00fd_cc80, destroy_global_00fdcc80()),
        entry!(0x00fd_cc90, destroy_global_00fdcc90()),
        entry!(0x00fd_cca0, release_reference_00fdcca0()),
        entry!(0x00fd_ccd0, destroy_array_00fdccd0()),
        entry!(0x00fd_cd00, destroy_array_00fdcd00()),
        entry!(0x00fd_cd20, destroy_array_00fdcd20()),
        entry!(0x00fd_cd40, destroy_array_00fdcd40()),
        entry!(0x00fd_cd60, destroy_array_00fdcd60()),
        entry!(0x00fd_cd80, destroy_array_00fdcd80()),
        entry!(0x00fd_cda0, release_reference_00fdcda0()),
        entry!(0x00fd_cdd0, destroy_array_00fdcdd0()),
        entry!(0x00fd_cdf0, destroy_array_00fdcdf0()),
        entry!(0x00fd_ce10, release_reference_00fdce10()),
        entry!(0x00fd_ce40, drop_buffer_00fdce40()),
        entry!(0x00fd_ce80, drop_buffer_00fdce80()),
        entry!(0x00fd_cef0, release_reference_00fdcef0()),
        entry!(0x00fd_cf30, destroy_array_00fdcf30()),
        entry!(0x00fd_cf50, destroy_array_00fdcf50()),
        entry!(0x00fd_cf70, destroy_array_00fdcf70()),
        entry!(0x00fd_cf90, release_reference_00fdcf90()),
        entry!(0x00fd_cfc0, destroy_block_00fdcfc0()),
        entry!(0x00fd_cfe0, release_reference_00fdcfe0()),
        entry!(0x00fd_d010, release_reference_00fdd010()),
        entry!(0x00fd_d040, release_reference_00fdd040()),
        entry!(0x00fd_d070, release_reference_00fdd070()),
        entry!(0x00fd_d0a0, release_reference_00fdd0a0()),
        entry!(0x00fd_d0d0, destroy_array_00fdd0d0()),
        entry!(0x00fd_d0f0, destroy_array_00fdd0f0()),
        entry!(0x00fd_d110, destroy_array_00fdd110()),
        entry!(0x00fd_d130, destroy_array_00fdd130()),
        entry!(0x00fd_d150, destroy_array_00fdd150()),
        entry!(0x00fd_d170, destroy_array_00fdd170()),
        entry!(0x00fd_d190, release_reference_00fdd190()),
        entry!(0x00fd_d1c0, release_reference_00fdd1c0()),
        entry!(0x00fd_d1f0, release_reference_00fdd1f0()),
        entry!(0x00fd_d220, release_reference_00fdd220()),
        entry!(0x00fd_d250, release_reference_00fdd250()),
        entry!(0x00fd_d280, release_reference_00fdd280()),
        entry!(0x00fd_d2b0, release_reference_00fdd2b0()),
        entry!(0x00fd_d2e0, release_reference_00fdd2e0()),
        entry!(0x00fd_d310, destroy_array_00fdd310()),
        entry!(0x00fd_d330, destroy_array_00fdd330()),
        entry!(0x00fd_d350, destroy_array_00fdd350()),
        entry!(0x00fd_d3b0, release_reference_00fdd3b0()),
        entry!(0x00fd_d3e0, release_reference_00fdd3e0()),
        entry!(0x00fd_d410, delete_lock_00fdd410()),
        entry!(0x00fd_d430, delete_lock_00fdd430()),
        entry!(0x00fd_d440, drop_ini_setting_00fdd440()),
        entry!(0x00fd_d4c0, drop_ini_setting_00fdd4c0()),
        entry!(0x00fd_d540, drop_ini_setting_00fdd540()),
        entry!(0x00fd_d5c0, drop_ini_setting_00fdd5c0()),
        entry!(0x00fd_d640, destroy_three_00fdd640()),
        entry!(0x00fd_d690, release_reference_00fdd690()),
        entry!(0x00fd_d6d0, drop_ini_setting_00fdd6d0()),
        entry!(0x00fd_d750, drop_ini_setting_00fdd750()),
        entry!(0x00fd_d7d0, drop_ini_setting_00fdd7d0()),
        entry!(0x00fd_d850, drop_ini_setting_00fdd850()),
        entry!(0x00fd_d8d0, drop_ini_setting_00fdd8d0()),
        entry!(0x00fd_d950, drop_ini_setting_00fdd950()),
        entry!(0x00fd_d9d0, drop_ini_setting_00fdd9d0()),
        entry!(0x00fd_da50, drop_ini_setting_00fdda50()),
        entry!(0x00fd_dad0, drop_ini_setting_00fddad0()),
        entry!(0x00fd_db50, drop_ini_setting_00fddb50()),
        entry!(0x00fd_dbd0, drop_ini_setting_00fddbd0()),
        entry!(0x00fd_dc50, drop_ini_setting_00fddc50()),
        entry!(0x00fd_dcd0, delete_lock_00fddcd0()),
        entry!(0x00fd_dce0, release_reference_00fddce0()),
        entry!(0x00fd_dd20, reset_vtable_00fddd20()),
        entry!(0x00fd_dd30, reset_vtable_00fddd30()),
        entry!(0x00fd_dd40, destroy_base_00fddd40()),
        entry!(0x00fd_de30, release_reference_00fdde30()),
        entry!(0x00fd_e140, delete_lock_00fde140()),
        entry!(0x00fd_e150, release_handle_00fde150()),
        entry!(0x00fd_e160, delete_lock_00fde160()),
        entry!(0x00fd_e170, drop_string_00fde170()),
        entry!(0x00fd_e190, release_handle_00fde190()),
        entry!(0x00fd_e1a0, delete_lock_00fde1a0()),
        entry!(0x00fd_e1b0, drop_string_00fde1b0()),
        entry!(0x00fd_e1d0, drop_string_00fde1d0()),
        entry!(0x00fd_e220, release_reference_00fde220()),
        entry!(0x00fd_e250, release_handle_00fde250()),
        entry!(0x00fd_e270, release_handle_00fde270()),
        entry!(0x00fd_e280, reset_vtable_00fde280()),
        entry!(0x00fd_e290, reset_vtable_00fde290()),
        entry!(0x00fd_e2a0, reset_vtable_00fde2a0()),
        entry!(0x00fd_e2b0, reset_vtable_00fde2b0()),
        entry!(0x00fd_e2c0, reset_vtable_00fde2c0()),
        entry!(0x00fd_e2d0, reset_vtable_00fde2d0()),
        entry!(0x00fd_e2e0, release_objects_00fde2e0()),
        entry!(0x00fd_e330, delete_lock_00fde330()),
        entry!(0x00fd_e350, release_stage_00fde350()),
        entry!(0x00fd_e370, drop_string_00fde370()),
        entry!(0x00fd_e390, release_reference_00fde390()),
        entry!(0x00fd_e3c0, reset_vtable_00fde3c0()),
        entry!(0x00fd_e3d0, drop_ini_setting_00fde3d0()),
        entry!(0x00fd_e450, drop_ini_setting_00fde450()),
        entry!(0x00fd_e4d0, drop_ini_setting_00fde4d0()),
    ]
}
