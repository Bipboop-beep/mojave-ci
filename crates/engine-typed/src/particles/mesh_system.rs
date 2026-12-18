//! `NiMeshParticleSystem` passes, renderer purge, cloning, streaming and viewer strings.

use super::particle_system;
use super::shared::{copy_words, push_viewer_class_name, rtti_inherits};
use super::FAMILY;
use crate::nimain::helpers::{ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiMeshParticleSystem` vtable, size and RTTI record.
const VTABLE: u32 = 0x010b_dd84;
const OBJECT_SIZE: u32 = 0x118;
const RTTI: u32 = 0x0120_2538;

/// Field offsets on `NiMeshParticleSystem`, `NiAVObject`, `NiGeometry` and `NiMeshPSysData`.
const CONTROLLERS_HEAD: u32 = 0x0c;
const WORLD_BOUND: u32 = 0x20;
const PROPERTY_LIST: u32 = 0x24;
const OBJECT_FLAGS: u32 = 0x30;
const CONTROLLER_NEXT: u32 = 0x30;
const LOCAL_ROTATE: u32 = 0x34;
const LOCAL_TRANSLATE: u32 = 0x58;
const LOCAL_SCALE: u32 = 0x64;
const WORLD_ROTATE: u32 = 0x68;
const WORLD_TRANSLATE: u32 = 0x8c;
const WORLD_SCALE: u32 = 0x98;
const PROPERTY_STATE: u32 = 0x9c;
const MODEL_DATA: u32 = 0xb8;
const MODIFIER_HEAD: u32 = 0xc8;
const MESH_TIME: u32 = 0x110;
const UPDATE_CONTROLLERS: u32 = 0x114;
const DATA_MESHES: u32 = 0x7c;
const DATA_POOLS_BASE: u32 = 0x8c;
const DATA_POOLS_SIZE: u32 = 0x92;

/// RTTI records and default bound global.
const LAST_CONTROLLER_RTTI: u32 = 0x0120_2690;
const PURGE_MODIFIER_RTTI_EMITTER: u32 = 0x0120_2500;
const PURGE_MODIFIER_RTTI_UPDATE: u32 = 0x0120_2530;
const DEFAULT_BOUND: u32 = 0x011f_4288;

/// Warning formatting strings, `sprintf` and callback global (`LoadBinary`).
const RAIN_HEAVY_MODEL: u32 = 0x010b_dd60;
const RAIN_LIGHT_MODEL: u32 = 0x010b_dd44;
const NO_NAME_TEXT: u32 = 0x010b_dd3c;
const MESH_PARTICLE_WARNING_FORMAT: u32 = 0x010b_dd04;
const SPRINTF: u32 = 0x00ec_623a;
const WARNING_CALLBACK: u32 = 0x011a_c2ac;
const UNSUPPORTED_OBJECT_TEXT: u32 = 0x010b_dcf0;

/// Vtable slots.
const UPDATE_PROPERTY_SLOT: u32 = 0x90;
const UPDATE_CONTROLLER_SLOT: u32 = 0x94;
const SET_SELECTIVE_FLAGS_SLOT: u32 = 0xa0;
const UPDATE_PROPERTIES_DOWNWARD_SLOT: u32 = 0xb0;
const UPDATE_WORLD_DATA_SLOT: u32 = 0xb8;
const UPDATE_WORLD_BOUND_SLOT: u32 = 0xbc;
const ON_VISIBLE_SLOT: u32 = 0xd4;
const PURGE_RENDERER_DATA_SLOT: u32 = 0xd8;

fn data_meshes(e: &Engine, this: u32) -> u32 {
    let data = e.mem.u32(this.wrapping_add(MODEL_DATA));
    e.mem.u32(data.wrapping_add(DATA_MESHES))
}

fn purge_entries(e: &mut Engine, array: u32, count: u32, renderer: u32) {
    let size = u32::from(e.mem.u16(count));
    let mut index = 0u32;
    while index < size {
        if index < u32::from(e.mem.u16(count)) {
            let entries = e.mem.u32(array);
            let object = e.mem.u32(entries.wrapping_add(index.wrapping_mul(4)));
            if object != 0 {
                e.vcall(object, PURGE_RENDERER_DATA_SLOT, &args![renderer]);
            }
        }
        index += 1;
    }
}

fn new_mesh_particle_system(e: &mut Engine) -> u32 {
    let object = ni_new(e, OBJECT_SIZE);
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c1_b5c0,
        particle_system::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object.wrapping_add(MESH_TIME), 0);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u8(object.wrapping_add(UPDATE_CONTROLLERS), 1);
    object
}

// Typed from 00c21e10
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c21900
pub fn set_model_data(e: &mut Engine, this: Ptr, data: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_ad80,
        particle_system::set_model_data(e, this, data)
    );
}

// Typed from 00c21960
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let path = stream.addr().wrapping_add(0xe0);
    let mut warn = true;
    if path != 0 {
        let heavy = typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, path, RAIN_HEAVY_MODEL)
        );
        warn = heavy != 0
            && typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, path, RAIN_LIGHT_MODEL)
            ) != 0;
    }
    if warn {
        e.with_stack(0x108, |e, buffer| {
            let name_at = stream.addr().wrapping_add(8);
            let name = if e.mem.u8(name_at) != 0 {
                name_at
            } else {
                NO_NAME_TEXT
            };
            e.call(
                SPRINTF,
                &args![buffer, MESH_PARTICLE_WARNING_FORMAT, path, name],
            );
            let callback = e.global::<u32>(WARNING_CALLBACK);
            if callback != 0 {
                e.call(callback, &args![buffer, UNSUPPORTED_OBJECT_TEXT, 0u32]);
            }
        });
    }
    typed_call!(
        FAMILY,
        0x00c1_b3a0,
        particle_system::load_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c21a10
pub fn purge_renderer_data_for_pools(e: &mut Engine, this: Ptr, renderer: u32) {
    let base = this.addr();
    let pools = u32::from(e.mem.u16(base.wrapping_add(DATA_POOLS_SIZE)));
    let mut pool_index = 0u32;
    while pool_index < pools {
        let table = e.mem.u32(base.wrapping_add(DATA_POOLS_BASE));
        let pool = e.mem.u32(table.wrapping_add(pool_index.wrapping_mul(4)));
        if pool != 0 {
            let count = u32::from(e.mem.u16(pool.wrapping_add(0x0a)));
            let mut index = 0u32;
            while index < count {
                let objects = e.mem.u32(pool.wrapping_add(4));
                let object = e.mem.u32(objects.wrapping_add(index.wrapping_mul(4)));
                if object != 0 {
                    e.vcall(object, PURGE_RENDERER_DATA_SLOT, &args![renderer]);
                }
                index += 1;
            }
        }
        pool_index += 1;
    }
}

// Typed from 00c21a80
pub fn update_downward_pass(e: &mut Engine, this: Ptr, data: Ptr, _unused: u32) {
    let (base, data) = (this.addr(), data.addr());
    if e.mem.u8(data.wrapping_add(5)) != 0 {
        e.mem.set_u8(data.wrapping_add(6), 1);
        return;
    }
    let mut last = 0u32;
    if e.mem.u8(data.wrapping_add(4)) != 0 {
        let mut item = e.mem.u32(base.wrapping_add(PROPERTY_LIST));
        while item != 0 {
            let property = e.mem.u32(item.wrapping_add(8));
            item = e.mem.u32(item);
            if property != 0 && e.mem.u32(property.wrapping_add(0x0c)) != 0 {
                e.vcall(property, UPDATE_PROPERTY_SLOT, &args![data]);
            }
        }
        let mut controller = e.mem.u32(base.wrapping_add(CONTROLLERS_HEAD));
        while controller != 0 {
            if rtti_inherits(e, controller, LAST_CONTROLLER_RTTI) {
                last = controller;
            } else {
                e.vcall(controller, UPDATE_CONTROLLER_SLOT, &args![data]);
            }
            controller = e.mem.u32(controller.wrapping_add(CONTROLLER_NEXT));
        }
        e.vcall(base, UPDATE_WORLD_DATA_SLOT, &args![data]);
        if last != 0 {
            e.vcall(last, UPDATE_CONTROLLER_SLOT, &args![data]);
        }
    } else {
        e.vcall(base, UPDATE_WORLD_DATA_SLOT, &args![data]);
    }
    e.vcall(base, UPDATE_WORLD_BOUND_SLOT, &args![]);
    let time = x87_quiet_bits(e.mem.u32(data));
    e.mem.set_u32(base.wrapping_add(MESH_TIME), time);
    let update = e.mem.u8(data.wrapping_add(4));
    e.mem.set_u8(base.wrapping_add(UPDATE_CONTROLLERS), update);
}

// Typed from 00c21b60
pub fn update_properties_downward(e: &mut Engine, this: Ptr, state: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0820,
        crate::nimain::geometry::update_properties_downward(e, this, Ptr::new(state))
    );
    let meshes = data_meshes(e, this.addr());
    e.vcall(
        meshes,
        UPDATE_PROPERTIES_DOWNWARD_SLOT,
        &args![this.addr().wrapping_add(PROPERTY_STATE)],
    );
}

// Typed from 00c21b90
pub fn on_visible(e: &mut Engine, this: Ptr, culler: u32) {
    let meshes = data_meshes(e, this.addr());
    e.vcall(meshes, ON_VISIBLE_SLOT, &args![culler]);
}

// Typed from 00c21bb0
pub fn set_selective_update_flags(
    e: &mut Engine,
    this: Ptr,
    selective: u32,
    _unused: u32,
    rigid: u32,
) {
    typed_call!(
        crate::scene::FAMILY,
        0x00c1_b020,
        crate::scene::classes::particles_selective_flags(
            e,
            Ptr::new(this.addr()),
            Ptr::new(selective),
            Ptr::new(1),
            Ptr::new(rigid)
        )
    );
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
    e.vcall(
        meshes,
        SET_SELECTIVE_FLAGS_SLOT,
        &args![selective, 1u32, rigid],
    );
    e.mem.set_u8(rigid, 0);
    let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
    let flags = e.mem.u32(meshes.wrapping_add(OBJECT_FLAGS)) & 0xffff_ffef;
    e.mem.set_u32(meshes.wrapping_add(OBJECT_FLAGS), flags);
}

// Typed from 00c21bf0
pub fn update_world_data(e: &mut Engine, this: Ptr, update: u32) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00c1_add0,
        crate::scene::classes::particles_world_data(e, Ptr::new(base), update)
    );
    let data = e.mem.u32(base.wrapping_add(MODEL_DATA));
    let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
    copy_words(
        e,
        meshes.wrapping_add(LOCAL_ROTATE),
        base.wrapping_add(WORLD_ROTATE),
        9,
    );
    let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
    copy_words(
        e,
        meshes.wrapping_add(LOCAL_TRANSLATE),
        base.wrapping_add(WORLD_TRANSLATE),
        3,
    );
    let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
    let scale = x87_store32(x87_load32(e.mem.u32(base.wrapping_add(WORLD_SCALE))).abs());
    e.mem
        .set_u32(meshes.wrapping_add(LOCAL_SCALE), x87_quiet_bits(scale));
    e.vcall(meshes, UPDATE_WORLD_DATA_SLOT, &args![update]);
}

// Typed from 00c21c60
pub fn update_world_bound(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00c1_af60,
        crate::scene::classes::particles_world_bound(e, Ptr::new(this.addr()))
    );
    let meshes = data_meshes(e, this.addr());
    let mut source = e.mem.u32(meshes.wrapping_add(WORLD_BOUND));
    if source == 0 {
        source = DEFAULT_BOUND;
    }
    let first = e.mem.u32(source);
    let radius = x87_quiet_bits(e.mem.u32(source.wrapping_add(0x0c)));
    let bound = e.mem.u32(this.addr().wrapping_add(WORLD_BOUND));
    e.mem.set_u32(bound, first);
    let second = e.mem.u32(source.wrapping_add(4));
    e.mem.set_u32(bound.wrapping_add(4), second);
    let third = e.mem.u32(source.wrapping_add(8));
    e.mem.set_u32(bound.wrapping_add(0x0c), radius);
    e.mem.set_u32(bound.wrapping_add(8), third);
}

// Typed from 00c21cb0
pub fn purge_renderer_data(e: &mut Engine, this: Ptr, renderer: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_09b0,
        crate::nimain::geometry::purge_renderer_data(e, this, Ptr::new(renderer))
    );
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    if data != 0 {
        let meshes = e.mem.u32(data.wrapping_add(DATA_MESHES));
        if meshes != 0 {
            e.vcall(meshes, PURGE_RENDERER_DATA_SLOT, &args![renderer]);
        }
        typed_call!(
            FAMILY,
            0x00c2_1a10,
            purge_renderer_data_for_pools(e, Ptr::new(data), renderer)
        );
    }
    let mut item = e.mem.u32(this.addr().wrapping_add(MODIFIER_HEAD));
    while item != 0 {
        let modifier = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        if modifier == 0 {
            continue;
        }
        if rtti_inherits(e, modifier, PURGE_MODIFIER_RTTI_EMITTER) {
            purge_entries(
                e,
                modifier.wrapping_add(0x58),
                modifier.wrapping_add(0x60),
                renderer,
            );
        } else if rtti_inherits(e, modifier, PURGE_MODIFIER_RTTI_UPDATE) {
            purge_entries(
                e,
                modifier.wrapping_add(0x1c),
                modifier.wrapping_add(0x22),
                renderer,
            );
        }
    }
}

// Typed from 00c21dc0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_b850,
        particle_system::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}

// Typed from 00c21e20
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let clone = new_mesh_particle_system(e);
    typed_call!(
        FAMILY,
        0x00c1_b6f0,
        particle_system::copy_members(e, Ptr::new(this.addr()), Ptr::new(clone), Ptr::new(cloning))
    );
    let time = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(MESH_TIME)));
    e.mem.set_u32(clone.wrapping_add(MESH_TIME), time);
    let update = e.mem.u8(this.addr().wrapping_add(UPDATE_CONTROLLERS));
    e.mem.set_u8(clone.wrapping_add(UPDATE_CONTROLLERS), update);
    clone
}

// Typed from 00c21e90
pub fn factory(e: &mut Engine) -> u32 {
    new_mesh_particle_system(e)
}

// Typed from 00c21ed0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, Ptr::new(this.addr().wrapping_add(MODIFIER_HEAD)))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0580,
        crate::nimain::geometry::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}
