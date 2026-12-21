use crate::havok::blend_controller::enter_scope;
use crate::havok::blend_controller::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const CINFO_TRANSFORM: u32 = 0x20;

const HAVOK_PHANTOM_SIZE: u32 = 0x170;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const TRANSFORM_SIZE: u32 = 0x40;

const VSLOT_POST_INIT: u32 = 0xbc;

const VSLOT_SET_HK_OBJECT: u32 = 0x8c;

const VSLOT_GET_WORLD: u32 = 0x94;

const CLASS_RTTI: u32 = 0x0126_8230;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

// Typed from 00c9efa0
pub fn bhk_simple_shape_phantom_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x18u32)); registers 0x18u32).u32();
    let mut clone = 0;
    if block != 0 {
        clone = engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_d190, crate::havok::character_controller::fn_00c6d190(e,crate::word_as(block)); registers block).u32();
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5900,
        crate::havok::world_object::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00c9f050
pub fn bhk_simple_shape_phantom_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let scope = enter_scope(e);
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        for word in 0..TRANSFORM_SIZE / 4 {
            let value = e.mem.u32(cinfo.addr() + CINFO_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        typed_call!(
            FAMILY,
            0x00cb_2fc0,
            crate::havok::entity_simulation::hk_rotation_renormalize(e, transform)
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![HAVOK_PHANTOM_SIZE]).u32();
        e.mem.set_u16(
            block + 4,
            u16::from_le_bytes([
                HAVOK_PHANTOM_SIZE.to_le_bytes()[0],
                HAVOK_PHANTOM_SIZE.to_le_bytes()[1],
            ]),
        );
        let first = e.mem.u32(cinfo.addr() + 4);
        let second = e.mem.u32(cinfo.addr());
        let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_f730, crate::havok::lifecycle::hkp_shape_phantom_construct(e,crate::word_as(block),crate::word_as(first),crate::word_as(transform),crate::word_as(second)); registers block, first, transform, second)
            .u32();
        e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![object]);
        e.call(REMOVE_REFERENCE, &args![object]);
        e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    });
    leave_scope(e, scope);
}

// Typed from 00c9f1e0
pub fn calls_the_handler_of_each_element_from_the_last(e: &mut Engine, this: Ptr, list: Ptr) {
    let world = e.vcall(this.addr(), VSLOT_GET_WORLD, &args![]).u32();
    let dispatcher = e.mem.u32(world + 0x78);
    let table = e.mem.u32(dispatcher);
    let object = e.mem.u32(this.addr() + 8);
    let interface = if object != 0 { object + 0x10 } else { 0 };
    let mut index = e.mem.u32(object + 0x164).wrapping_sub(1);
    while (index as i32) >= 0 {
        if e.mem.u32(list.addr() + 0x14) == e.mem.u32(list.addr() + 0x10) {
            break;
        }
        let elements = e.mem.u32(object + 0x160);
        let interface_class = e.mem.u32(interface);
        let first = e.mem.u32(interface_class + 0xc);
        let element = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
        let element_class = e.mem.u32(element);
        let key = first
            .wrapping_add(0xd)
            .wrapping_shl(5)
            .wrapping_add(e.mem.u32(element_class + 0xc));
        let kind = u32::from(e.mem.u8(table.wrapping_add(key)));
        let handler = e.mem.u32(
            table
                .wrapping_add(kind.wrapping_mul(20))
                .wrapping_add(0x9a8),
        );
        e.call(handler, &args![interface, element, dispatcher, list]);
        index = index.wrapping_sub(1);
    }
}

// Typed from 00c9f270
pub fn bhk_simple_shape_phantom_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_ed30, crate::havok::shape_queries_and_streams::bhkshapephantom_service::bhk_shape_phantom_get_viewer_strings(e,crate::word_as(this),crate::word_as(strings)));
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
