use super::BhkSphereShape;
use crate::havok::blend_controller::enter_scope;
use crate::havok::blend_controller::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const CINFO_RADIUS: u32 = 4;

fn load_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

const VSLOT_COPY_MEMBERS: u32 = 0xc4;

const DEFAULT_RADIUS: u32 = 0x010c_72bc;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const HAVOK_SPHERE_SIZE: u32 = 0x20;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const VSLOT_POST_INIT: u32 = 0xbc;

const VSLOT_SET_HK_OBJECT: u32 = 0x8c;

const CLASS_RTTI: u32 = 0x0126_8288;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

// Typed from 00ca0780
pub fn bhk_sphere_shape_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x14u32)); registers 0x14u32).u32();
    let mut clone = 0;
    if block != 0 {
        clone = engine_core::typed_call!(crate::ai::FAMILY, 0x0094_dbb0, crate::ai::methods::playercharacter_construct_2(e,crate::word_as(block)); registers block).u32();
    }
    e.vcall(this.addr(), VSLOT_COPY_MEMBERS, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00ca0840
pub fn bhk_sphere_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkSphereShape>,
    created: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let is_new = e.get(this, BhkSphereShape::pInfo).addr() == 0;
    e.mem.set_u8(created.addr(), u8::from(is_new));
    if is_new {
        let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 8u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            let radius = load_quiet(e, DEFAULT_RADIUS);
            e.mem.set_f32(block + CINFO_RADIUS, radius);
        }
        e.set(this, BhkSphereShape::pInfo, Ptr::new(block));
        if e.get(this, BhkSphereShape::phkObject).addr() != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_fb70,
                crate::havok::convex_shape::bhk_convex_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(block)
                )
            );
        }
    }
    let cinfo = e.get(this, BhkSphereShape::pInfo);
    leave_scope(e, scope);
    cinfo
}

// Typed from 00ca0900
pub fn bhk_sphere_shape_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let scope = enter_scope(e);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![HAVOK_SPHERE_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([
            HAVOK_SPHERE_SIZE.to_le_bytes()[0],
            HAVOK_SPHERE_SIZE.to_le_bytes()[1],
        ]),
    );
    let radius = x87_quiet_bits(e.mem.u32(cinfo.addr() + CINFO_RADIUS));
    let sphere = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_8160, crate::havok::methods::hkp_sphere_shape_construct(e,crate::word_as(block),crate::word_as(radius)); registers block, radius).u32();
    e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![sphere]);
    e.call(REMOVE_REFERENCE, &args![sphere]);
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    leave_scope(e, scope);
}

// Typed from 00ca0ac0
pub fn bhk_sphere_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_fc50,
        crate::havok::convex_shape::bhk_convex_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    leave_scope(e, scope);
}
