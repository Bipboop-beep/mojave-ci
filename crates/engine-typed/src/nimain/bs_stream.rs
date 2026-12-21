//! Scene file load, link and save passes, object references and texture paths.
use super::FAMILY;
use super::{
    bs_stream,
    helpers::{add_ref, assign_ref_counted, release_ref as release},
};
use crate::havok::blend_controller::NiTLargeArray;
use crate::{animation, crt, dispatch};
use engine_core::prelude::*;
use engine_core::types::NiTArray;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const FILE_NAME_OFFSET: u32 = 0xe0;
const VERSION_OFFSET: u32 = 0xd8;
const OBJECTS_OFFSET: u32 = 0x1f0;
const OBJECT_COUNT_OFFSET: u32 = 0x1f4;
const LOAD_STATE_OFFSET: u32 = 0x28c;
const LOAD_INDEX_OFFSET: u32 = 0x294;
const LINK_INDEX_OFFSET: u32 = 0x298;
const POST_LINK_INDEX_OFFSET: u32 = 0x29c;
const REFERENCE_MAP_OFFSET: u32 = 0x5c4;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;
const VERSION_5_0_0_1: u32 = 0x010c_1358;
const VERSION_5_0_0_6: u32 = 0x010c_1350;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const NI_TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const SAVE_OBJECT_MAP_OFFSET: u32 = 0x274;
const OBJECT_ARRAY_OFFSET: u32 = 0x1ec;
const NODE_REFERENCES_OFFSET: u32 = 0x5c8;
const BS_REFERENCE_VTABLE: u32 = 0x010c_1364;
const BS_REFERENCE_SIZE: u32 = 0xc;
const BS_NODE_REFERENCES_VTABLE: u32 = 0x010c_13f4;
const BS_NODE_REFERENCES_SIZE: u32 = 0x18;
const NODE_REFERENCES_ARRAY_VTABLE: u32 = 0x0106_9d84;
const NODE_REFERENCES_ARRAY_BASE_VTABLE: u32 = 0x0106_9d7c;
const LOADER_MAP: u32 = 0x011f_4784;
const GET_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f164;
const BACKSLASH_STRING: u32 = 0x0101_3444;
const LOADERS_INI: u32 = 0x010c_1488;
const LOADERS_SECTION: u32 = 0x010c_1480;
const KEYS_DEFAULT: u32 = 0x0102_0770;
const VALUE_DEFAULT: u32 = 0x0101_1584;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const TEXTURE_SUFFIXES: u32 = 0x011a_f484;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_NULL: u32 = 0x0109_b220;
const SOURCE_TEXTURE_PREFERENCES: u32 = 0x011a_9598;
const RELATIVE_PREFIX: u32 = 0x0107_24e8;
const PREFIX_TEST: u32 = 0x010a_9470;

const LOADERS: [(u32, u32); 25] = [
    (0x010c_1344, 0x00c6_4810),
    (0x010c_1330, 0x00c6_49f0),
    (0x010c_1318, 0x00c5_37f0),
    (0x010c_1310, 0x00c5_5010),
    (0x010c_1304, 0x00c4_3190),
    (0x010c_12e4, 0x00c6_4530),
    (0x010c_12d4, 0x00c4_6740),
    (0x010c_12b8, 0x00c6_3880),
    (0x010c_12a4, 0x00c5_4210),
    (0x010c_1290, 0x00c6_1e70),
    (0x010c_1284, 0x00c6_1510),
    (0x010c_1274, 0x00c4_b0c0),
    (0x010c_1268, 0x00c4_ac00),
    (0x010c_125c, 0x00c4_3a30),
    (0x010c_123c, 0x00c5_cbb0),
    (0x010c_1224, 0x00c5_e5a0),
    (0x010c_1010, 0x00c3_61a0),
    (0x010c_1210, 0x00c4_6df0),
    (0x010c_1048, 0x00c3_81a0),
    (0x010c_1020, 0x00c3_6500),
    (0x010c_11fc, 0x00c6_10a0),
    (0x010c_11e8, 0x00c4_fdb0),
    (0x010c_11cc, 0x00c6_07d0),
    (0x010c_11bc, 0x00c4_ae60),
    (0x010c_11a0, 0x00c5_fee0),
];

fn object_net(e: &mut Engine, this: Ptr, index: u32) -> (u32, u32) {
    let objects = e.mem.u32(this.addr().wrapping_add(OBJECTS_OFFSET));
    let object = e.mem.u32(objects.wrapping_add(index.wrapping_mul(4)));
    if object == 0 {
        return (object, 0);
    }
    let mut rtti = e.vcall(object, 8, &[]).u32();
    let is_net = loop {
        if rtti == 0 {
            break false;
        }
        if rtti == NI_OBJECT_NET_RTTI {
            break true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    };
    (object, if is_net { object } else { 0 })
}

fn resolved_by_map(e: &mut Engine, this: Ptr, net: u32) -> bool {
    if net == 0 {
        return false;
    }
    let name = e.mem.u32(net.wrapping_add(8));
    e.with_stack(4, |e, found| {
        let map = e.mem.u32(this.addr().wrapping_add(REFERENCE_MAP_OFFSET));
        if map != 0 && name != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0085_3130,
                dispatch::refs::map_lookup(e, Ptr::new(map), name, found.cast())
            );
        }
        e.mem.u32(found.addr()) != 0
    })
}

fn stream_field(e: &Engine, this: Ptr, offset: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(offset))
}

fn set_stream_field(e: &mut Engine, this: Ptr, offset: u32, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(offset), value);
}

fn release_if_held(e: &mut Engine, object: u32) {
    if object != 0 {
        release(e, object);
    }
}

// Typed from 00a64fe0
pub fn resize(e: &mut Engine, this: Ptr<NiTLargeArray>, new_max: u32) {
    if new_max == e.get(this, NiTLargeArray::m_uiMaxSize) {
        return;
    }
    if new_max < e.get(this, NiTLargeArray::m_uiSize) {
        let mut index = new_max;
        while index < e.get(this, NiTLargeArray::m_uiSize) {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let entry = e.mem.u32(slot);
            if entry != 0 {
                release(e, entry);
                e.mem.set_u32(slot, 0);
                let present = e.get(this, NiTLargeArray::m_uiESize);
                e.set(this, NiTLargeArray::m_uiESize, present.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTLargeArray::m_uiSize, new_max);
    }
    let old = e.get(this, NiTLargeArray::m_pBase);
    e.set(this, NiTLargeArray::m_uiMaxSize, new_max);
    if new_max == 0 {
        e.set(this, NiTLargeArray::m_pBase, 0);
    } else {
        let storage = typed_call!(
            crate::particles::FAMILY,
            0x00c1_d790,
            crate::particles::mesh_emitter_ops::alloc_ref_array_elements(e, new_max)
        )
        .addr();
        e.set(this, NiTLargeArray::m_pBase, storage);
        let mut index = 0u32;
        while index < e.get(this, NiTLargeArray::m_uiSize) {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let carried = e.mem.u32(old.wrapping_add(index.wrapping_mul(4)));
            assign_ref_counted(e, slot, carried);
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTLargeArray::m_uiSize);
        while index < e.get(this, NiTLargeArray::m_uiMaxSize) {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let entry = e.mem.u32(slot);
            if entry != 0 {
                release(e, entry);
                e.mem.set_u32(slot, 0);
            }
            index = index.wrapping_add(1);
        }
    }
    typed_call!(
        animation::FAMILY,
        0x00a4_7600,
        animation::sequence_native::controllers_delete_storage(e, Ptr::new(old))
    );
}

// Typed from 00c3a6d0
pub fn init_loaders(e: &mut Engine) {
    for (name, loader) in LOADERS {
        typed_call!(
            super::FAMILY,
            0x00a6_4900,
            super::stream::register_loader(e, name, loader)
        );
    }
}

// Typed from 00c3a8a0
pub fn load(e: &mut Engine, this: Ptr, path: u32, file: u32) -> u8 {
    let mut file = file;
    if file == 0 {
        file = typed_call!(
            crt::FAMILY,
            0x00aa_1a20,
            crt::ni_file::get_file(e, path, 0, 0x2800)
        );
    }
    let mut loaded = 0u8;
    if file != 0 {
        let name = this.addr().wrapping_add(FILE_NAME_OFFSET);
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(name), 0x104, Ptr::new(path))
        );
        typed_call!(
            crt::FAMILY,
            0x00aa_1380,
            crt::ni_file::normalize_path(e, name)
        );
        loaded = typed_call!(
            super::FAMILY,
            0x00a6_3330,
            super::stream::load_from_stream(e, this.cast(), Ptr::new(file))
        );
        e.vcall(file, 0, &args![1u32]);
    }
    loaded
}

// Typed from 00c3a950
pub fn save(e: &mut Engine, this: Ptr, path: u32) -> u8 {
    let file = typed_call!(
        crt::FAMILY,
        0x00aa_1a20,
        crt::ni_file::get_file(e, path, 1, 0x2800)
    );
    let mut saved = 0u8;
    if file != 0 {
        saved = typed_call!(
            super::FAMILY,
            0x00a6_3380,
            super::stream::save_to_stream(e, this.cast(), Ptr::new(file))
        );
        e.vcall(file, 0, &args![1u32]);
    }
    saved
}

// Typed from 00c3a9c0
pub fn visit_reference(e: &mut Engine, this: Ptr, object: u32, flags: u32) {
    if stream_field(e, this, REFERENCE_MAP_OFFSET) == 0 {
        return;
    }
    let name = e.mem.u32(object.wrapping_add(8));
    if name != 0 {
        let map = stream_field(e, this, REFERENCE_MAP_OFFSET);
        if flags & 0x80 != 0 {
            let known = e.with_stack(4, |e, found| {
                typed_call!(
                    dispatch::FAMILY,
                    0x0085_3130,
                    dispatch::refs::map_lookup(e, Ptr::new(map), name, found.cast())
                )
            });
            if known == 0 {
                let map = stream_field(e, this, REFERENCE_MAP_OFFSET);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ec_2f00,
                    crate::draw::movie::set_path(e, Ptr::new(map), name, object)
                );
            }
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(e, Ptr::new(map), name)
            );
        }
    }
    if flags & 0x1f == 0 {
        return;
    }
    let av_object = if object == 0 {
        0
    } else if typed_call!(
        dispatch::FAMILY,
        0x0065_32c0,
        dispatch::scene::is_kind_of(e, Ptr::new(object), NI_AV_OBJECT_RTTI)
    ) {
        object
    } else {
        0
    };
    if av_object != 0 {
        if flags & 4 != 0 {
            let mut link = e.mem.u32(av_object.wrapping_add(0x24));
            while link != 0 {
                let item = e.mem.u32(link.wrapping_add(8));
                link = e.mem.u32(link);
                if item != 0 {
                    typed_call!(FAMILY, 0x00c3_a9c0, visit_reference(e, this, item, flags));
                }
            }
        }
        let node = e.vcall(object, 0xc, &[]).u32();
        if node != 0 && flags & 1 != 0 {
            let mut count = u32::from(e.mem.u16(node.wrapping_add(0xa6)));
            loop {
                let current = count;
                count = count.wrapping_sub(1);
                if current == 0 {
                    break;
                }
                let children = e.mem.u32(node.wrapping_add(0xa0));
                let child = e.mem.u32(children.wrapping_add(count.wrapping_mul(4)));
                if child != 0 && (flags & 3 == 0 || e.vcall(child, 0xc, &[]).u32() != 0) {
                    typed_call!(FAMILY, 0x00c3_a9c0, visit_reference(e, this, child, flags));
                }
            }
        }
        return;
    }
    if flags & 0x10 == 0 {
        return;
    }
    let property = if object == 0 {
        0
    } else {
        let mut rtti = e.vcall(object, 8, &[]).u32();
        let is_texturing = loop {
            if rtti == 0 {
                break false;
            }
            if rtti == NI_TEXTURING_PROPERTY_RTTI {
                break true;
            }
            rtti = e.mem.u32(rtti.wrapping_add(4));
        };
        if is_texturing {
            object
        } else {
            0
        }
    };
    if property == 0 {
        return;
    }
    let maps = e.mem.u32(property.wrapping_add(0x20));
    let map = e.mem.u32(maps);
    let texture = if map != 0 {
        e.mem.u32(map.wrapping_add(8))
    } else {
        0
    };
    if texture != 0 {
        typed_call!(
            FAMILY,
            0x00c3_a9c0,
            visit_reference(e, this, texture, flags)
        );
    }
}

// Typed from 00c3ac10
pub fn load_stream(e: &mut Engine, this: Ptr) -> u8 {
    if stream_field(e, this, REFERENCE_MAP_OFFSET) == 0 {
        return typed_call!(
            super::FAMILY,
            0x00a6_5c60,
            super::stream::load_stream(e, this.cast()); registers this)
        .u8();
    }
    if e.vcall(this.addr(), 0x34, &[]).u8() == 0 {
        return 0;
    }
    set_stream_field(e, this, POST_LINK_INDEX_OFFSET, 0);
    set_stream_field(e, this, LINK_INDEX_OFFSET, 0);
    set_stream_field(e, this, LOAD_INDEX_OFFSET, 0);
    typed_call!(
        super::FAMILY,
        0x00a6_44f0,
        super::stream::remove_all_objects(e, this.cast())
    );
    let version = stream_field(e, this, VERSION_OFFSET);
    let rtti_version = typed_call!(
        super::FAMILY,
        0x00a6_3630,
        super::stream::get_version_from_string(e, Ptr::new(VERSION_5_0_0_1))
    );
    let newer = version >= rtti_version;
    if newer
        && typed_call!(
            super::FAMILY,
            0x00a6_5800,
            super::stream::load_rtti(e, this.cast()); registers this)
        .u8()
            == 0
    {
        return 0;
    }
    let version = stream_field(e, this, VERSION_OFFSET);
    if version
        >= typed_call!(
            super::FAMILY,
            0x00a6_3630,
            super::stream::get_version_from_string(e, Ptr::new(VERSION_5_0_0_6))
        )
    {
        typed_call!(
            super::FAMILY,
            0x00a6_47f0,
            super::stream::load_groups(e, this.cast())
        );
    }
    let count = stream_field(e, this, OBJECT_COUNT_OFFSET);
    while stream_field(e, this, LOAD_INDEX_OFFSET) < count {
        if stream_field(e, this, LOAD_STATE_OFFSET) == 2 {
            return 0;
        }
        if newer {
            let index = stream_field(e, this, LOAD_INDEX_OFFSET);
            let objects = stream_field(e, this, OBJECTS_OFFSET);
            let object = e.mem.u32(objects.wrapping_add(index.wrapping_mul(4)));
            e.vcall(object, 0x4c, &args![this]);
        } else if e.vcall(this.addr(), 0x50, &[]).u8() == 0 {
            return 0;
        }
        let index = stream_field(e, this, LOAD_INDEX_OFFSET);
        set_stream_field(e, this, LOAD_INDEX_OFFSET, index.wrapping_add(1));
    }
    e.vcall(this.addr(), 0x48, &[]);
    for (index_offset, slot) in [(LINK_INDEX_OFFSET, 0x50), (POST_LINK_INDEX_OFFSET, 0x6c)] {
        while stream_field(e, this, index_offset) < count {
            if stream_field(e, this, LOAD_STATE_OFFSET) == 2 {
                return 0;
            }
            let index = stream_field(e, this, index_offset);
            let (object, net) = object_net(e, this, index);
            if !resolved_by_map(e, this, net) {
                e.vcall(object, slot, &args![this]);
            }
            let index = stream_field(e, this, index_offset);
            set_stream_field(e, this, index_offset, index.wrapping_add(1));
        }
    }
    typed_call!(
        super::FAMILY,
        0x00a6_3d10,
        super::stream::fix_old_node_flags(e, this.cast())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_4ca0,
        super::stream::free_load_data(e, this.cast())
    );
    1
}

// Typed from 00c3afc0
pub fn register_object(e: &mut Engine, this: Ptr, object: u32) -> u8 {
    if stream_field(e, this, REFERENCE_MAP_OFFSET) == 0 {
        return typed_call!(
            super::FAMILY,
            0x00a6_63e0,
            super::stream::register_save_object(e, this.cast(), object); registers this, object)
        .u8();
    }
    let saved_map = this.addr().wrapping_add(SAVE_OBJECT_MAP_OFFSET);
    let known = e.with_stack(4, |e, value| {
        u8::from(typed_call!(
            animation::FAMILY,
            0x00a5_3c30,
            animation::sequence_map::pointer_map_get_at(e, Ptr::new(saved_map), object, value)
        ))
    });
    if known != 0 {
        return 0;
    }
    e.with_stack(8, |e, locals| {
        // The `BSReference` pointer (first word) and the array's temporary (second word).
        let reference = locals.addr();
        let temporary = reference.wrapping_add(4);
        let held = e.mem.u32(reference);
        if held != 0 {
            add_ref(e, held);
        }
        let mut saved = object;
        let net = if object == 0 {
            0
        } else if typed_call!(
            dispatch::FAMILY,
            0x0065_32c0,
            dispatch::scene::is_kind_of(e, Ptr::new(object), NI_OBJECT_NET_RTTI)
        ) {
            object
        } else {
            0
        };
        let mut found = 0;
        if net != 0 {
            let name = e.mem.u32(net.wrapping_add(8));
            found = e.with_stack(4, |e, out| {
                let map = stream_field(e, this, REFERENCE_MAP_OFFSET);
                if map != 0 && name != 0 {
                    typed_call!(
                        dispatch::FAMILY,
                        0x0085_3130,
                        dispatch::refs::map_lookup(e, Ptr::new(map), name, out.cast())
                    );
                }
                e.mem.u32(out.addr())
            });
        }
        if found != 0 {
            let block = typed_call!(
                crt::FAMILY,
                0x00aa_13e0,
                crt::ni_file::allocate(e, BS_REFERENCE_SIZE)
            );
            let created = if block == 0 {
                0
            } else {
                let name = e.mem.u32(net.wrapping_add(8));
                typed_call!(
                    super::FAMILY,
                    0x00a5_d3a0,
                    super::object::construct(e, Ptr::new(block))
                );
                e.mem.set_u32(block, BS_REFERENCE_VTABLE);
                e.mem.set_u32(block.wrapping_add(8), 0);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x00c6_4780,
                    crate::scene::bsreference::bs_reference_set_name(
                        e,
                        crate::word_as(block),
                        crate::word_as(name)
                    )
                );
                block
            };
            typed_call!(FAMILY, 0x00c3_b970, assign(e, Ptr::new(reference), created));
            saved = e.mem.u32(reference);
        } else {
            let references = stream_field(e, this, NODE_REFERENCES_OFFSET);
            typed_call!(
                dispatch::FAMILY,
                0x00c6_4c40,
                dispatch::unplaced_b_g4_b::fn_00c64c40(
                    e,
                    Ptr::new(references),
                    this,
                    Ptr::new(object),
                )
            );
        }
        let array = Ptr::<NiTLargeArray>::new(this.addr().wrapping_add(OBJECT_ARRAY_OFFSET));
        let index = e.get(array, NiTLargeArray::m_uiSize);
        typed_call!(
            dispatch::FAMILY,
            0x00b5_7ea0,
            dispatch::object_callbacks::set_at_initialize_slot(
                e,
                Ptr::new(saved_map),
                object,
                index
            )
        );
        e.mem.set_u32(temporary, saved);
        if saved != 0 {
            add_ref(e, saved);
        }
        let size = e.get(array, NiTLargeArray::m_uiSize);
        if size >= e.get(array, NiTLargeArray::m_uiMaxSize) {
            let grow_by = e.get(array, NiTLargeArray::m_uiGrowBy);
            typed_call!(
                FAMILY,
                0x00a6_4fe0,
                resize(e, array, size.wrapping_add(grow_by))
            );
        }
        typed_call!(
            FAMILY,
            0x00cc_1a10,
            set_at(e, array, size, Ptr::new(temporary))
        );
        let temporary_object = e.mem.u32(temporary);
        release_if_held(e, temporary_object);
        let held = e.mem.u32(reference);
        release_if_held(e, held);
    });
    1
}

// Typed from 00c3b270
pub fn save_stream(e: &mut Engine, this: Ptr) -> u8 {
    let references = Ptr::new(this.addr().wrapping_add(NODE_REFERENCES_OFFSET));
    if stream_field(e, this, REFERENCE_MAP_OFFSET) != 0 {
        let block = typed_call!(
            crt::FAMILY,
            0x00aa_13e0,
            crt::ni_file::allocate(e, BS_NODE_REFERENCES_SIZE)
        );
        let created = if block == 0 {
            0
        } else {
            typed_call!(
                super::FAMILY,
                0x00a5_d3a0,
                super::object::construct(e, Ptr::new(block))
            );
            e.mem.set_u32(block, BS_NODE_REFERENCES_VTABLE);
            let array = block.wrapping_add(8);
            typed_call!(
                crate::magic::FAMILY,
                0x0068_ac40,
                crate::magic::methods::construct_3(e, Ptr::new(array), 0, 1)
            );
            e.mem.set_u32(array, NODE_REFERENCES_ARRAY_VTABLE);
            block
        };
        typed_call!(FAMILY, 0x00c3_b970, assign(e, references, created));
        let current = stream_field(e, this, NODE_REFERENCES_OFFSET);
        typed_call!(
            super::FAMILY,
            0x00a6_6370,
            super::stream::insert_object(e, this.cast(), current)
        );
    }
    let saved = typed_call!(
        super::FAMILY,
        0x00a6_6850,
        super::stream::save_stream(e, this.cast()); registers this)
    .u8();
    typed_call!(FAMILY, 0x00c3_b970, assign(e, references, 0));
    saved
}

// Typed from 00c3b370
pub fn free_objects(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_44f0,
        super::stream::remove_all_objects(e, this.cast())
    );
    for offset in [0x25c, 0x26c, 0x260, 0x270] {
        set_stream_field(e, this, offset, 0);
    }
    typed_call!(
        super::FAMILY,
        0x00a6_4ca0,
        super::stream::free_load_data(e, this.cast())
    );
}

// Typed from 00c3b3c0
pub fn find_loader(e: &mut Engine, name: u32) -> u32 {
    e.with_stack(4, |e, value| {
        let map = e.global::<u32>(LOADER_MAP);
        typed_call!(
            animation::FAMILY,
            0x00a5_3c30,
            animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), name, value)
        );
        e.mem.u32(value.addr())
    })
}

// Typed from 00c3b3f0
pub fn read_loaders(e: &mut Engine, path: u32) {
    // The frame from EBP-0x11A0: the value (0x80 bytes), the key list (0x1004 bytes from
    // -0x111C), the copied key's pointer (-0x114) and the path (0x104 bytes from -0x110).
    e.with_stack(0x11a0, |e, frame| {
        let value = frame.addr();
        let keys = value.wrapping_add(0x88);
        let copy = value.wrapping_add(0x108c);
        let file = value.wrapping_add(0x1090);
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(file), 0x104, Ptr::new(path))
        );
        let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, file));
        let has_extension =
            length >= 4 && e.mem.u8(file.wrapping_add(length).wrapping_sub(4)) == b'.';
        if !has_extension {
            if e.mem.u8(file.wrapping_add(length).wrapping_sub(1)) != b'\\' {
                typed_call!(
                    crt::FAMILY,
                    0x00ec_6bd2,
                    crt::string::strcat_s(e, file, 0x104, BACKSLASH_STRING)
                );
            }
            typed_call!(
                crt::FAMILY,
                0x00ec_6bd2,
                crt::string::strcat_s(e, file, 0x104, LOADERS_INI)
            );
        }
        let read = e
            .call(
                GET_PRIVATE_PROFILE_STRING,
                &args![LOADERS_SECTION, 0u32, KEYS_DEFAULT, keys, 0x400u32, file],
            )
            .u32();
        e.mem.set_u32(copy, 0);
        if read == 0 {
            return;
        }
        let mut key = keys;
        while e.mem.u8(key) != 0 {
            let found = e
                .call(
                    GET_PRIVATE_PROFILE_STRING,
                    &args![LOADERS_SECTION, key, VALUE_DEFAULT, value, 0x80u32, file],
                )
                .u32();
            if found != 0 {
                let loader = typed_call!(FAMILY, 0x00c3_b3c0, find_loader(e, value));
                if loader != 0 {
                    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, key));
                    let block = e
                        .call(
                            MEMORY_MANAGER_ALLOCATE,
                            &args![MEMORY_MANAGER, length.wrapping_add(1)],
                        )
                        .u32();
                    e.mem.set_u32(copy, block);
                    typed_call!(
                        crt::FAMILY,
                        0x00ec_65a6,
                        crt::string_b::strcpy_s(
                            e,
                            Ptr::new(block),
                            length.wrapping_add(1),
                            Ptr::new(key)
                        )
                    );
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4900,
                        super::stream::register_loader(e, block, loader)
                    );
                }
            }
            let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, key));
            key = key.wrapping_add(length).wrapping_add(1);
        }
    });
}

// Typed from 00c3b5e0
pub fn load_textures(e: &mut Engine, _this: Ptr, path: u32) {
    // The frame: the texture pointer (+0), the fixed string (+4), the path (+8, 0x104
    // bytes).
    e.with_stack(0x10c, |e, frame| {
        let texture = frame.addr();
        let name = texture.wrapping_add(4);
        let buffer = texture.wrapping_add(8);
        let mut entry = TEXTURE_SUFFIXES;
        while e.mem.u32(entry) != 0 {
            let suffix = e.mem.u32(entry);
            typed_call!(FAMILY, 0x00c3_b7e0, texture_path(e, buffer, path, suffix));
            e.mem.set_u32(texture, 0);
            let held = e.mem.u32(texture);
            if held != 0 {
                add_ref(e, held);
            }
            typed_call!(
                crate::render::FAMILY,
                0x00a6_1b90,
                crate::render::texture_palette::get_texture_by_path(e, buffer, texture)
            );
            if e.mem.u32(texture) == 0
                && typed_call!(crt::FAMILY, 0x00aa_1a30, crt::ni_file::access(e, buffer, 0))
            {
                let fixed = if buffer == 0 {
                    e.global::<u32>(FIXED_STRING_NULL)
                } else {
                    e.call(FIXED_STRING_CREATE, &args![buffer]).u32()
                };
                e.mem.set_u32(name, fixed);
                let created = typed_call!(
                    super::FAMILY,
                    0x00a5_fd70,
                    super::source_texture::create(
                        e,
                        Ptr::new(name),
                        Ptr::new(SOURCE_TEXTURE_PREFERENCES),
                        1,
                        0
                    )
                )
                .addr();
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(e, Ptr::new(texture), Ptr::new(created))
                );
                let fixed = e.mem.u32(name);
                if fixed != e.global::<u32>(FIXED_STRING_NULL) {
                    e.call(INTERLOCKED_DECREMENT, &args![fixed.wrapping_sub(8)]);
                }
                let made = e.mem.u32(texture);
                if made != 0 {
                    typed_call!(
                        crate::render::FAMILY,
                        0x00a6_1c50,
                        crate::render::texture_palette::set_texture(e, made, 0)
                    );
                }
            }
            let held = e.mem.u32(texture);
            release_if_held(e, held);
            entry = entry.wrapping_add(4);
        }
    });
}

// Typed from 00c3b7e0
pub fn texture_path(e: &mut Engine, out: u32, path: u32, suffix: u32) {
    // The frame: the copy (0x104 bytes) and the extension (10 bytes, at +0x118).
    e.with_stack(0x124, |e, frame| {
        let copy = frame.addr();
        let extension = copy.wrapping_add(0x118);
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(copy), 0x104, Ptr::new(path))
        );
        e.mem.set_u8(out, 0);
        let dot = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(copy),
                crate::word_as(u32::from(b'.'))
            )
        ))
        .addr();
        let slash = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(copy),
                crate::word_as(u32::from(b'\\'))
            )
        ))
        .addr();
        let mut underscore = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(copy),
                crate::word_as(u32::from(b'_'))
            )
        ))
        .addr();
        if slash != 0 && underscore != 0 && underscore < slash {
            underscore = 0;
        }
        if dot == 0 {
            return;
        }
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(extension), 0xa, Ptr::new(dot))
        );
        if underscore != 0 {
            e.mem.set_u8(underscore, 0);
        }
        e.mem.set_u8(dot, 0);
        let relative = e.mem.u8(copy) != b'\\'
            && e.mem.u8(copy.wrapping_add(1)) != b':'
            && typed_call!(
                crt::FAMILY,
                0x00ec_7ec0,
                crt::string::strnicmp(e, copy, PREFIX_TEST, 4u32)
            ) != 0;
        if relative {
            typed_call!(
                crt::FAMILY,
                0x00ec_65a6,
                crt::string_b::strcpy_s(e, Ptr::new(out), 0x104, Ptr::new(RELATIVE_PREFIX))
            );
            typed_call!(
                crt::FAMILY,
                0x00ec_6bd2,
                crt::string::strcat_s(e, out, 0x104, copy)
            );
        } else {
            typed_call!(
                crt::FAMILY,
                0x00ec_65a6,
                crt::string_b::strcpy_s(e, Ptr::new(out), 0x104, Ptr::new(copy))
            );
        }
        typed_call!(
            crt::FAMILY,
            0x00ec_6bd2,
            crt::string::strcat_s(e, out, 0x104, suffix)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_6bd2,
            crt::string::strcat_s(e, out, 0x104, extension)
        );
    });
}

// Typed from 00c3b970
pub fn assign(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    assign_ref_counted(e, this.addr(), object);
    this
}

// Typed from 00c3b9f0
pub fn delete_reference(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), BS_REFERENCE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c6_4780,
        crate::scene::bsreference::bs_reference_set_name(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        super::FAMILY,
        0x00a5_d3d0,
        super::object::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), BS_REFERENCE_SIZE)
        );
    }
    this
}

// Typed from 00c3bab0
pub fn destroy_nodes(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BS_NODE_REFERENCES_VTABLE);
    let array = Ptr::<NiTArray>::new(this.addr().wrapping_add(8));
    let mut index = 0u16;
    while index < e.get(array, NiTArray::m_usSize) {
        let base = e.get(array, NiTArray::m_pBase);
        e.mem.set_u32(base.wrapping_add(u32::from(index) * 4), 0);
        index = index.wrapping_add(1);
    }
    e.set(array, NiTArray::m_usSize, 0);
    e.set(array, NiTArray::m_usESize, 0);
    e.mem
        .set_u32(array.addr(), NODE_REFERENCES_ARRAY_BASE_VTABLE);
    let base = e.get(array, NiTArray::m_pBase);
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(base))
    );
    typed_call!(
        super::FAMILY,
        0x00a5_d3d0,
        super::object::destruct(e, this.cast())
    );
}

// Typed from 00cc1a10
pub fn set_at(e: &mut Engine, this: Ptr<NiTLargeArray>, index: u32, value: Ptr) {
    let present = e.get(this, NiTLargeArray::m_uiESize);
    let wanted = e.mem.u32(value.addr());
    let base = e.get(this, NiTLargeArray::m_pBase);
    let slot = base.wrapping_add(index.wrapping_mul(4));
    if index < e.get(this, NiTLargeArray::m_uiSize) {
        let held = e.mem.u32(slot);
        if wanted == 0 {
            if held != 0 {
                e.set(this, NiTLargeArray::m_uiESize, present.wrapping_sub(1));
            }
        } else if held == 0 {
            e.set(this, NiTLargeArray::m_uiESize, present.wrapping_add(1));
        }
    } else {
        e.set(this, NiTLargeArray::m_uiSize, index.wrapping_add(1));
        if wanted != 0 {
            e.set(this, NiTLargeArray::m_uiESize, present.wrapping_add(1));
        }
    }
    let base = e.get(this, NiTLargeArray::m_pBase);
    let slot = base.wrapping_add(index.wrapping_mul(4));
    let held = e.mem.u32(slot);
    if held != e.mem.u32(value.addr()) {
        if held != 0 {
            release(e, held);
        }
        let new = e.mem.u32(value.addr());
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_4fe0, bs_stream::resize(Ptr<NiTLargeArray>, u32)),
        entry!(0x00c3_a6d0, bs_stream::init_loaders()),
        entry!(0x00c3_a8a0, bs_stream::load(Ptr, u32, u32) -> u8),
        entry!(0x00c3_a950, bs_stream::save(Ptr, u32) -> u8),
        entry!(0x00c3_a9c0, bs_stream::visit_reference(Ptr, u32, u32)),
        entry!(0x00c3_ac10, bs_stream::load_stream(Ptr) -> u8),
        entry!(0x00c3_afc0, bs_stream::register_object(Ptr, u32) -> u8),
        entry!(0x00c3_b270, bs_stream::save_stream(Ptr) -> u8),
        entry!(0x00c3_b370, bs_stream::free_objects(Ptr)),
        entry!(0x00c3_b3c0, bs_stream::find_loader(u32) -> u32),
        entry!(0x00c3_b3f0, bs_stream::read_loaders(u32)),
        entry!(0x00c3_b5e0, bs_stream::load_textures(Ptr, u32)),
        entry!(0x00c3_b7e0, bs_stream::texture_path(u32, u32, u32)),
        entry!(0x00c3_b970, bs_stream::assign(Ptr, u32) -> Ptr),
        entry!(0x00c3_b9f0, bs_stream::delete_reference(Ptr, u32) -> Ptr),
        entry!(0x00c3_bab0, bs_stream::destroy_nodes(Ptr)),
        entry!(0x00cc_1a10, bs_stream::set_at(Ptr<NiTLargeArray>, u32, Ptr)),
    ]
}
