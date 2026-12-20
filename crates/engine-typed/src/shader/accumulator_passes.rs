//! BSShader: accumulator passes.
use super::FAMILY;
use engine_core::prelude::*;

use engine_core::types::{NiTListItem, NiTPointerList, NiTPointerMap};
crate::image! {
    /// `BSShaderAccumulator` (Xbox PDB), using PC field offsets.
    pub struct BSShaderAccumulator / BSShaderAccumulatorImage: 0x280 {
        0x00 bytes_00: [u8; 58],
        0x3a bDoDepthPasses: u8,
        0x3b bytes_3b: [u8; 1],
        0x3c uiSunPixelCount: u32,
        0x40 bWaitingForSunQueury: u8,
        0x41 bytes_41: [u8; 3],
        0x44 fPercentSunOccludedStored: u32,
        0x48 bytes_48: [u8; 60],
        0x84 bAccumulate: u8,
        0x85 b1stPerson: u8,
        0x86 bRenderNoShader: u8,
        0x87 bytes_87: [u8; 1],
        0x88 usQueryCount: u16,
        0x8a usQuerySize: u16,
        0x8c ppOcclusionQuery: u32,
        0x90 pVolumetricFogGeometry: Inline<NiTPointerList> = [u8; 12],
        0x9c bytes_9c: [u8; 160],
        0x13c spBoundTestGeometry: u32,
        0x140 ReferenceVolumeList: Inline<NiTPointerList> = [u8; 12],
        0x14c uiLastOcclusionRef: u32,
        0x150 bLastOcclusionResult: u8,
        0x151 bytes_151: [u8; 3],
        0x154 kSilhouetteColor_r: u32,
        0x158 kSilhouetteColor_g: u32,
        0x15c kSilhouetteColor_b: u32,
        0x160 kSilhouetteColor_a: u32,
        0x164 bytes_164: [u8; 8],
        0x16c bRenderDecals: u8,
        0x16d bytes_16d: [u8; 3],
        0x170 pInstanceRenderer: u32,
        0x174 pBatchRenderer0: u32,
        0x178 pBatchRenderer1: u32,
        0x17c puicurrentPassA: u32,
        0x180 picurrentBucketA: u32,
        0x184 pbcurrentFirstPassA: u32,
        0x188 pbcurrentActiveA: u32,
        0x18c uiBatchRendererCount: u32,
        0x190 uiBatchRendererPassCount: u32,
        0x194 bytes_194: [u8; 4],
        0x198 spWaterFogRenderTarget: u32,
        0x19c eRenderMode: u32,
        0x1a0 spShadowLight: u32,
        0x1a4 bytes_1a4: [u8; 16],
        0x1b4 kRoomSharedMap: Inline<NiTPointerMap> = [u8; 16],
        0x1c4 bytes_1c4: [u8; 60],
        0x200 BSCPSharedCrit: u32,
        0x204 bytes_204: [u8; 124],
    }
}

const ACCUMULATOR_VTABLE: u32 = 0x010a_dff8;

const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

const PERSISTENT_LIST_CONSTRUCTOR: u32 = 0x00b9_88c0;

const PERSISTENT_LIST_DESTRUCTOR: u32 = 0x00b6_56b0;

const MAP_BASE_VTABLE: u32 = 0x010a_dfbc;

const MAP_VTABLE: u32 = 0x010a_dfd8;

const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const SILHOUETTE_CHANNEL: u32 = 0x0101_7870;

const TLS_WORD_2BC: u32 = 0x2bc;

const ONE_BITS: u32 = 0x3f80_0000;

const PERSISTENT_LIST_VTABLE: u32 = 0x010b_7dc0;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const RENDER_HOLDER: u32 = 0x011f_4748;

const TEXTURE_MANAGER: u32 = 0x011f_91a8;

const IMAGE_SPACE_MANAGER: u32 = 0x011f_91ac;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const TWO_TO_32: u32 = 0x0109_9378;

const SUN_PIXELS_010737C8: u32 = 0x0107_37c8;

const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

const HALF: u32 = 0x0101_6248;

const SHOW_NORMALS: u32 = 0x011f_9fc2;

const SHADER_SETUP_00B7A870: u32 = 0x00b7_a870;

const MAKE_PASS_TREE: u32 = 0x011f_9fc1;

const PASS_TREE_OWNER: u32 = 0x011f_a008;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const PASS_TREE_NAME_010ADFAC: u32 = 0x010a_dfac;

const FIXED_STRING_EMPTY_0109B220: u32 = 0x0109_b220;

const LIMIT_0101E2C0: u32 = 0x0101_e2c0;

const COUNTER_011FF9F0: u32 = 0x011f_f9f0;

const FLAG_011AD80E: u32 = 0x011a_d80e;

const CURRENT_PASS_011F91E0: u32 = 0x011f_91e0;

const CURRENT_PASS_ENUM_011F91E4: u32 = 0x011f_91e4;

const SHADER_FLAGS_011F91D8: u32 = 0x011f_91d8;
fn release_pointer(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![object + 4])
            .u32()
            == 0
        {
            e.vcall(object, 4, &[]);
        }
        e.mem.set_u32(slot, 0);
    }
}

fn word_array_size(count: u32) -> u32 {
    count.checked_mul(4).unwrap_or(u32::MAX)
}

fn thread_batch_renderer(e: &mut Engine, this: Ptr<BSShaderAccumulator>) -> u32 {
    let tls = e.tls();
    let index = e.mem.u32(tls + TLS_WORD_2BC);
    let count = e.get(this, BSShaderAccumulator::uiBatchRendererCount);
    let slot = index % count;
    e.mem.u32(this.addr() + 0x174 + slot * 4)
}

fn batch_renderer(e: &Engine, this: u32, i: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(0x174).wrapping_add(i.wrapping_mul(4)))
}

fn batch_count(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this + 0x18c)
}

fn drop_volume_query(e: &mut Engine, volume: u32) {
    let query = e.mem.u32(volume + 0x14);
    if query != 0 {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_ed40,
            crate::multibound::portals::release_query(e, crate::word_as(query))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, query]);
    }
    e.mem.set_u32(volume + 0x14, 0);
}

fn group_count(e: &Engine, renderer: u32, offset: u32) -> u32 {
    let group = e.mem.u32(renderer + offset);
    u32::from(e.mem.u16(group + 2))
}

fn camera_columns(e: &mut Engine, camera: u32, v68: u32, v6c: u32, v70: u32) {
    for (target, start) in [(v70, 0x70), (v6c, 0x6c), (v68, 0x68)] {
        for k in 0..3 {
            let value = x87_quiet_bits(e.mem.u32(camera + start + k * 0xc));
            e.mem.set_u32(target + k * 4, value);
        }
    }
}

fn holder_camera_setup(e: &mut Engine, holder: u32, camera: u32, vectors: [u32; 3], eye: u32) {
    let mode = e.mem.u32(holder + 0x200);
    if (mode == 1 || mode == 2) && e.mem.u8(holder + 0x208) == 1 {
        e.vcall(
            holder,
            0x18c,
            &[
                camera + 0x8c,
                vectors[0],
                vectors[1],
                vectors[2],
                eye,
                camera + 0x100,
            ],
        );
    }
}

fn copy_render_target(e: &mut Engine, from: u32, to: u32) {
    let source = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(from))
    );
    let target = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(to))
    );
    let value = e.vcall(source, 0xb4, &[]).u32();
    e.vcall(target, 0xac, &[value]);
}

fn set_normals_background(e: &mut Engine, holder: u32, saved: u32, colour: u32) {
    e.vcall(holder, 0xb4, &[saved]);
    let half = x87_quiet_bits(e.mem.u32(HALF));
    e.mem.set_u32(colour, half);
    e.mem.set_u32(colour + 4, half);
    e.mem.set_u32(colour + 8, x87_store32(0.0));
    e.mem.set_u32(colour + 0xc, x87_store32(0.0));
    e.vcall(holder, 0xac, &[colour]);
}

fn pool_return(e: &mut Engine, node: u32) {
    e.mem.set_u32(node + 8, 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(NODE_POOL_LOCK), 0)
    );
    e.mem.set_u32(node + 4, 0);
    let free = e.mem.u32(NODE_POOL_FREE_LIST);
    e.mem.set_u32(node, free);
    let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
    e.mem.set_u32(NODE_POOL_FREE_LIST, node);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
}

fn drop_volume_query_kept(e: &mut Engine, volume: u32) {
    let query = e.mem.u32(volume + 0x14);
    if query != 0 {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_ed40,
            crate::multibound::portals::release_query(e, crate::word_as(query))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, query]);
        e.mem.set_u32(volume + 0x14, 0);
    }
}

fn empty_element(e: &mut Engine, element: u32) {
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, Ptr::new(element))
    );
    let head = e.mem.u32(element + 4);
    e.mem.set_u32(element + 0xc, head);
    e.mem.set_u32(element + 4, 0);
    e.mem.set_u32(element + 8, 0);
    e.mem.set_u32(element + 0x10, 0);
}

fn release_kept(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0
        && e.call(IMPORT_INTERLOCKED_DECREMENT, &args![object + 4])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

fn make_pass_tree(e: &mut Engine, accumulator: u32) {
    let tree = typed_call!(FAMILY, 0x00b6_3420, crate::shader::accumulator_passes::create_tree(e); words accumulator);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(PASS_TREE_OWNER),
            crate::word_as(tree)
        )
    );
    e.mem.set_u8(MAKE_PASS_TREE, 0);
}

fn register_passes(e: &mut Engine, accumulator: u32, list: u32, skip_zero: bool) {
    let mut index = 0u32;
    while index < e.mem.u32(list.wrapping_add(0x10)) {
        let base = e.mem.u32(list.wrapping_add(4));
        let pass = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        let pass_enum = u32::from(e.mem.u16(pass.wrapping_add(4)));
        if pass_enum != 0 || !skip_zero {
            let tls = e.tls();
            let thread = e.mem.u32(tls + TLS_WORD_2BC);
            let renderer = batch_renderer(e, accumulator, thread);
            e.vcall(renderer, 0x8c, &args![pass, pass_enum]);
        }
        index = index.wrapping_add(1);
    }
}

fn fog_owner(e: &Engine) -> u32 {
    let manager = e.mem.u32(IMAGE_SPACE_MANAGER);
    let inner = e.mem.u32(manager.wrapping_add(8));
    let field = e.mem.u32(inner.wrapping_add(0xa8));
    if field != 0 {
        field.wrapping_sub(0x6c)
    } else {
        0
    }
}
// Typed from 00b63090
pub fn stop_grouping(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let renderer = thread_batch_renderer(e, this);
    typed_call!(
        FAMILY,
        0x00b9_aec0,
        crate::shader::batch_lists::stop_grouping(e, crate::word_as(renderer))
    );
}

// Typed from 00b63420
pub fn create_tree(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0)
        )
        .addr()
    } else {
        0
    };
    e.with_stack(4, |e, handle| {
        let name = e
            .call(FIXED_STRING_MAKE, &args![PASS_TREE_NAME_010ADFAC])
            .u32();
        e.mem.set_u32(handle.addr(), name);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(handle))
        );
        let name = e.mem.u32(handle.addr());
        if name != e.mem.u32(FIXED_STRING_EMPTY_0109B220) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    });
    e.with_stack(0xc, |e, record| {
        e.mem.set_u32(record.addr(), x87_store32(0.0));
        for k in 4..9 {
            e.mem.set_u8(record.addr() + k, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
        );
    });
    node
}

// Typed from 00b63500
pub fn start_grouping(e: &mut Engine, this: Ptr<BSShaderAccumulator>, point: u32, keep: u32) {
    let base = this.addr();
    let flag = u32::from(e.mem.u8(base + 0x31));
    let camera = e.mem.u32(base + 8);
    let renderer = thread_batch_renderer(e, this);
    typed_call!(FAMILY, 0x00b9_ac80, crate::shader::batch_lists::start_grouping(e, crate::word_as(renderer), crate::word_as(point), crate::word_as(keep), crate::word_as(camera), crate::word_as(flag)); words renderer, point, keep, camera, flag);
}

// Typed from 00b63540
pub fn collect_query(e: &mut Engine, this: Ptr<BSShaderAccumulator>, index: u32) {
    if index >= 3 {
        return;
    }
    let base = this.addr();
    let test = base + index * 0x14;
    if e.mem.u8(test + 0x4c) == 0 {
        return;
    }
    let query = e.mem.u32(test + 0x48);
    if query == 0 {
        return;
    }
    let (state, count) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), index);
        let state = typed_call!(crate::multibound::FAMILY, 0x00c4_ee40, crate::multibound::portals::query_ready(e, crate::word_as(query), crate::word_as(slot.addr()), crate::word_as(1u32)); registers query, slot.addr(), 1u32).u8();
        (state, e.mem.u32(slot.addr()))
    });
    if state == 1 {
        if count == 0 {
            e.mem.set_u32(test + 0x54, 0);
            e.mem.set_u8(test + 0x4c, 0);
            e.mem.set_u32(test + 0x50, x87_store32(1.0));
            return;
        }
        let clamped = if count > 0x5dc { 0x5dc } else { count };
        let mut value = f64::from(clamped.cast_signed());
        if (clamped.cast_signed()) < 0 {
            value = x87_add(value, x87_m32(e.mem.u32(TWO_TO_32)));
        }
        let fraction = x87_div(value, e.mem.f64(SUN_PIXELS_010737C8));
        e.mem.set_u32(test + 0x54, count);
        e.mem.set_u8(test + 0x4c, 0);
        let visible = x87_store32(x87_sub(1.0, fraction));
        e.mem.set_u32(test + 0x50, visible);
        return;
    }
    if state != 0 {
        let query = e.mem.u32(test + 0x48);
        if query != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x00c4_ed40,
                crate::multibound::portals::release_query(e, crate::word_as(query))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, query]);
        }
        e.mem.set_u32(test + 0x48, 0);
        e.mem.set_u8(test + 0x4c, 0);
    }
}

// Typed from 00b63620
pub fn render_groups(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let mut record = this.addr().wrapping_add(0x48);
    for _ in 0..3 {
        let query = e.mem.u32(record);
        if query != 0 {
            e.with_stack(4, |e, result| {
                typed_call!(crate::multibound::FAMILY, 0x00c4_edf0, crate::multibound::portals::query_status(e, crate::word_as(query), crate::word_as(result), crate::word_as(1u32)); words query, result, 1u32);
            });
            let query = e.mem.u32(record);
            if query != 0 {
                typed_call!(
                    crate::multibound::FAMILY,
                    0x00c4_ed40,
                    crate::multibound::portals::release_query(e, crate::word_as(query))
                );
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, query]);
            }
            e.mem.set_u32(record, 0);
            e.mem.set_u8(record.wrapping_add(4), 0);
        }
        record = record.wrapping_add(0x14);
    }
    e.set(this, BSShaderAccumulator::bWaitingForSunQueury, 0);
}

// Typed from 00b63b10
pub fn find_group(e: &mut Engine, this: Ptr<BSShaderAccumulator>, key: u32) -> bool {
    let base = this.addr();
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![base + 0x200]);
    let map = base.wrapping_add(0x1b4);
    let found = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), key);
        typed_call!(crate::nimain::FAMILY, 0x00b6_3170, crate::nimain::av_object::pointer_map_get_at(e, crate::word_as(map), crate::word_as(key), crate::word_as(slot)); registers map, key, slot).u8()
    });
    if found == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_d320,
            crate::nimain::object::pointer_map_set_at(
                e,
                crate::word_as(map),
                crate::word_as(key),
                1
            )
        );
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![base + 0x200]);
    found == 0
}

// Typed from 00b63b90
pub fn reset_groups(e: &mut Engine, this: Ptr<BSShaderAccumulator>, group: u32) {
    let base = this.addr();
    let mut i = 0;
    while i < batch_count(e, base) {
        let renderer = batch_renderer(e, base, i);
        let own = e.mem.u32(
            renderer
                .wrapping_add(group.wrapping_mul(4))
                .wrapping_add(0x3c),
        );
        typed_call!(
            FAMILY,
            0x00b9_a490,
            crate::shader::batch::clear_holder(e, crate::word_as(own))
        );
        i += 1;
    }
}

// Typed from 00b63bf0
pub fn add_group(e: &mut Engine, this: u32, value: u32) {
    let v = e.mem.u16(value);
    if v == 0 {
        return;
    }
    let mut last = this;
    while e.mem.u32(last.wrapping_add(4)) != 0 {
        last = e.mem.u32(last.wrapping_add(4));
    }
    if e.mem.u16(last) == 0 {
        e.mem.set_u16(last, v);
        return;
    }
    let node = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 8u32]).u32();
    if node != 0 {
        let v = e.mem.u16(value);
        e.mem.set_u16(node, v);
        e.mem.set_u32(node.wrapping_add(4), 0);
    }
    e.mem.set_u32(last.wrapping_add(4), node);
}

// Typed from 00b63c60
pub fn release_groups(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let holder = e.mem.u32(base.wrapping_add(0x98));
    if e.mem.u32(holder.wrapping_add(8)) == 0 {
        let texture = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        if texture != 0 {
            e.mem.set_u8(texture, 0);
            e.mem.set_u8(texture + 1, 0);
            e.mem.set_u8(texture + 2, 0);
            e.mem.set_u32(texture + 4, 0);
            e.mem.set_u32(texture + 8, 0);
            e.mem.set_u32(texture + 0xc, 0);
        }
        e.with_stack(4, |e, element| {
            e.mem.set_u32(element.addr(), texture);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(base.wrapping_add(0x94)),
                    2,
                    crate::word_as(element)
                )
            );
        });
    }
    let holder = e.mem.u32(base.wrapping_add(0x98));
    let texture = e.mem.u32(holder.wrapping_add(8));
    if typed_call!(
        crate::scene::FAMILY,
        0x00ba_3770,
        crate::scene::frame::rendered_texture_of(e, crate::word_as(texture))
    ) == 0
    {
        let renderer = e.mem.u32(RENDER_HOLDER);
        let manager = e.mem.u32(TEXTURE_MANAGER);
        let holder = e.mem.u32(base.wrapping_add(0x98));
        let borrowed = typed_call!(
            FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(manager),
                crate::word_as(renderer),
                0x20,
                0,
                0,
                0
            )
        );
        let texture = e.mem.u32(holder.wrapping_add(8));
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_37a0,
            crate::scene::frame::set_texture(e, crate::word_as(texture), crate::word_as(borrowed))
        );
    }
    let holder = e.mem.u32(base.wrapping_add(0x98));
    let texture = e.mem.u32(holder.wrapping_add(8));
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3770,
        crate::scene::frame::rendered_texture_of(e, crate::word_as(texture))
    )
}

// Typed from 00b63d10
pub fn return_fog_texture(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let holder = e.mem.u32(base + 0x98);
    if e.mem.u32(holder + 8) == 0 {
        return;
    }
    let texture = e.mem.u32(holder + 8);
    if typed_call!(
        crate::scene::FAMILY,
        0x00ba_3770,
        crate::scene::frame::rendered_texture_of(e, crate::word_as(texture))
    ) == 0
    {
        return;
    }
    let holder = e.mem.u32(base + 0x98);
    let texture = e.mem.u32(holder + 8);
    let manager = e.mem.u32(TEXTURE_MANAGER);
    let rendered = typed_call!(
        crate::scene::FAMILY,
        0x00ba_3770,
        crate::scene::frame::rendered_texture_of(e, crate::word_as(texture))
    );
    typed_call!(
        FAMILY,
        0x00b6_da10,
        crate::shader::texture_pool::give_back(
            e,
            crate::word_as(manager),
            crate::word_as(rendered)
        )
    );
    let holder = e.mem.u32(base + 0x98);
    let texture = e.mem.u32(holder + 8);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_37a0,
        crate::scene::frame::set_texture(e, crate::word_as(texture), 0)
    );
}

// Typed from 00b63d60
pub fn init_room(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    let base = this.addr();
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(base)
        )
    );
    let buckets = e.mem.u32(base.wrapping_add(8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00b63d80
pub fn destroy_room(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    let base = this.addr();
    e.mem.set_u32(base, MAP_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(base)
        )
    );
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(base)
        )
    );
    let buckets = e.mem.u32(base.wrapping_add(8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00b63df0
pub fn release_room(e: &mut Engine, _this: u32, node: u32) {
    e.mem.set_u8(node.wrapping_add(8), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(NODE_POOL_LOCK), 0)
    );
    e.mem.set_u32(node.wrapping_add(4), 0);
    let free = e.mem.u32(NODE_POOL_FREE_LIST);
    e.mem.set_u32(node, free);
    let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
    e.mem.set_u32(NODE_POOL_FREE_LIST, node);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
}

// Typed from 00b63e30
pub fn delete_room(e: &mut Engine, this: Ptr<NiTPointerMap>, flags: u32) -> Ptr<NiTPointerMap> {
    typed_call!(FAMILY, 0x00b6_3d60, init_room(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b63f90
pub fn register_mode_13(
    e: &mut Engine,
    accumulator: Ptr<BSShaderAccumulator>,
    geometry: u32,
    _unused_3: u32,
    property: u32,
    _unused_5: u32,
) -> bool {
    let mode = e.get(accumulator, BSShaderAccumulator::eRenderMode);
    let flags = e.mem.u32(SHADER_FLAGS_011F91D8);
    let list = e.with_stack(4, |e, local| {
        e.vcall(
            property,
            0xa0,
            &args![geometry, flags, local, mode, accumulator, 1u32],
        )
        .u32()
    });
    if list != 0 && e.mem.u32(list.wrapping_add(0x10)) != 0 {
        register_passes(e, accumulator.addr(), list, true);
    }
    true
}

// Typed from 00b64440
pub fn register_depth(
    e: &mut Engine,
    accumulator: u32,
    geometry: u32,
    state: u32,
    property: u32,
    shader: u32,
) -> bool {
    let object = e.mem.u32(geometry.wrapping_add(0xb8));
    let value = x87_m32(e.mem.u32(object.wrapping_add(0x1c)));
    let limit: f64 = e.global(LIMIT_0101E2C0);
    if value < limit {
        return true;
    }
    if e.mem.u32(shader.wrapping_add(0x68)) == 0x16 {
        return true;
    }
    if e.mem.u32(property.wrapping_add(0x24)) & 0x40000 == 0 {
        return true;
    }
    typed_call!(
        FAMILY,
        0x00b6_4020,
        crate::shader::accumulator::process_commands(
            e,
            crate::word_as(accumulator),
            crate::word_as(geometry),
            crate::word_as(state),
            crate::word_as(property),
            crate::word_as(shader)
        )
    )
}

// Typed from 00b64490
pub fn register_color(
    e: &mut Engine,
    accumulator: u32,
    geometry: u32,
    state: u32,
    property: u32,
    shader: u32,
) -> bool {
    if e.mem.u32(shader.wrapping_add(0x68)) == 0x16 {
        return true;
    }
    typed_call!(
        FAMILY,
        0x00b6_4020,
        crate::shader::accumulator::process_commands(
            e,
            crate::word_as(accumulator),
            crate::word_as(geometry),
            crate::word_as(state),
            crate::word_as(property),
            crate::word_as(shader)
        )
    )
}

// Typed from 00b644b0
pub fn register_normal(
    e: &mut Engine,
    accumulator: u32,
    geometry: u32,
    _unused_3: u32,
    property: u32,
    _unused_5: u32,
) -> bool {
    if e.mem.u8(accumulator.wrapping_add(0x165)) == 0 {
        return true;
    }
    let list = e.vcall(property, 0xb8, &args![geometry]).u32();
    if list != 0 && e.mem.u32(list.wrapping_add(0x10)) != 0 {
        register_passes(e, accumulator, list, false);
    }
    true
}

// Typed from 00b64530
pub fn apply_mode(e: &mut Engine, accumulator: Ptr<BSShaderAccumulator>) {
    if e.mem.u32(accumulator.addr().wrapping_add(8)) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(0u32), 1); words 0u32, 1u32);
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_3770,
        crate::draw::drivers::draw_types(e, accumulator.cast(), 0x2d8, 0x2ef, 0, -1)
    );
    let v = e.mem.u32(COUNTER_011FF9F0).wrapping_sub(1);
    e.mem.set_u32(COUNTER_011FF9F0, v);
    typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(0u32), 0); words 0u32, 0u32);
}

// Typed from 00b64570
pub fn normals(e: &mut Engine, this: Ptr<BSShaderAccumulator>, camera: u32, target: u32) -> bool {
    let base = this.addr();
    if target == 0 {
        return false;
    }
    let old_camera = e.mem.u32(base + 8);
    e.mem.set_u32(base + 8, camera);
    let holder = e.mem.u32(RENDER_HOLDER);
    e.with_stack(0x50, |e, frame| {
        let f = frame.addr();
        let saved = f + 0x40;
        let colour = f + 0x30;
        let zero = x87_store32(0.0);
        for k in 0..4 {
            e.mem.set_u32(saved + k * 4, zero);
        }
        let mut flags_c = 0u32;
        let mut restore = false;
        let mut rendered = false;
        let normals_owner = |e: &Engine| {
            let manager = e.mem.u32(IMAGE_SPACE_MANAGER);
            e.mem.u32(e.mem.u32(manager + 8) + 8)
        };
        let owner = normals_owner(e);
        let mut texture = typed_call!(FAMILY, 0x00bd_9380, crate::shader::effects::normals_texture(e, crate::word_as(owner), crate::word_as(0u32)); words owner, 0u32);
        typed_call!(FAMILY, 0x00b9_8380, crate::shader::state::set_color_write(e, 0xf, 0));
        let mut items = 0u32;
        for i in 0..batch_count(e, base) {
            items = items.wrapping_add(group_count(e, batch_renderer(e, base, i), 0x5c));
        }
        let mut slot_54 = camera;
        if texture != 0 && items.cast_signed() > 0 {
            let source = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(target)));
            let second = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(texture)));
            slot_54 = second;
            let value = e.vcall(source, 0xb4, &[]).u32();
            e.vcall(second, 0xac, &[value]);
            set_normals_background(e, holder, saved, colour);
            let holder_now = e.mem.u32(RENDER_HOLDER);
            restore = true;
            if e.mem.u32(holder_now + 0x200) != 0 {
                typed_call!(
                    FAMILY,
                    0x00b6_b790,
                    crate::shader::render_targets::leave_mode(e)
                );
            }
            let rt = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(texture)));
            typed_call!(FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, 0, crate::word_as(rt)));
            let cam = e.mem.u32(base + 8);
            camera_columns(e, cam, f + 0x30, f + 0x24, f + 0x18);
            holder_camera_setup(e, holder, cam, [f + 0x30, f + 0x24, f + 0x18], cam + 0xdc);
            typed_call!(
                crate::draw::FAMILY,
                0x00b6_39e0,
                crate::draw::drivers::draw_group(e, this.cast(), 8, 0)
            );
            rendered = true;
        }
        for i in 0..batch_count(e, base) {
            let group = e.mem.u32(batch_renderer(e, base, i) + 0x5c);
            typed_call!(FAMILY, 0x00b9_a490, crate::shader::batch::clear_holder(e, crate::word_as(group)));
        }
        let mut sum = 0u32;
        if batch_count(e, base) != 0 {
            for i in 0..batch_count(e, base) {
                sum = sum.wrapping_add(group_count(e, batch_renderer(e, base, i), 0x54));
            }
            if sum != 0 {
                if !rendered {
                    let mut made = false;
                    if texture == 0 {
                        let owner = normals_owner(e);
                        texture = typed_call!(FAMILY, 0x00bd_9380, crate::shader::effects::normals_texture(e, crate::word_as(owner), crate::word_as(1u32)); words owner, 1u32);
                        made = true;
                    }
                    slot_54 = (slot_54 & 0xffff_ff00) | u32::from(made);
                    copy_render_target(e, target, texture);
                    set_normals_background(e, holder, saved, colour);
                    restore = true;
                    typed_call!(
                        FAMILY,
                        0x00b6_b790,
                        crate::shader::render_targets::leave_mode(e)
                    );
                    let rt = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(texture)));
                    typed_call!(FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, crate::word_as(u32::from(made)), crate::word_as(rt)));
                    let cam = e.mem.u32(base + 8);
                    camera_columns(e, cam, f + 0x18, f + 0x24, f + 0x30);
                    holder_camera_setup(e, holder, cam, [f + 0x18, f + 0x24, f + 0x30], cam + 0xdc);
                }
                typed_call!(
                    crate::draw::FAMILY,
                    0x00b6_39e0,
                    crate::draw::drivers::draw_group(e, this.cast(), 6, 0)
                );
                if e.mem.u8(SHOW_NORMALS) != 0 {
                    let (held, shown) = if texture != 0 {
                        (slot_54, e.mem.u32(texture + 0x30))
                    } else {
                        flags_c = 1;
                        (0, 0)
                    };

                    if flags_c & 1 != 0
                        && held != 0
                        && e.call(IMPORT_INTERLOCKED_DECREMENT,&args![held + 4]).u32() == 0
                    {
                        e.vcall(held, 4, &[]);
                    }
                    let shader = typed_call!(FAMILY, 0x00b5_5560, crate::shader::manager::get_shader(e, 9)).addr();
                    typed_call!(FAMILY, 0x00bd_22c0, crate::shader::debug_passes::set_texture(e, crate::word_as(shader), crate::word_as(shown)));
                }
            }
        }
        if rendered || sum != 0 {
            typed_call!(
                FAMILY,
                0x00b6_b790,
                crate::shader::render_targets::leave_mode(e)
            );
        }
        if texture != 0 {
            copy_render_target(e, target, texture);
        }
        if restore {
            e.vcall(holder, 0xac, &[saved]);
        }
    });
    e.mem.set_u32(base + 8, old_camera);
    false
}

// Typed from 00b64a00
pub fn render_group(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    camera: u32,
    second_camera: u32,
) {
    let base = this.addr();
    let holder = e.mem.u32(RENDER_HOLDER);
    e.with_stack(0x38, |e, frame| {
        let f = frame.addr();
        let saved = f + 0x28;
        let white = f + 0x18;
        let zero = x87_store32(0.0);
        for k in 0..4 {
            e.mem.set_u32(saved + k * 4, zero);
        }
        e.vcall(holder, 0xb4, &[saved]);
        let one = x87_store32(1.0);
        for k in 0..4 {
            e.mem.set_u32(white + k * 4, one);
        }
        e.vcall(holder, 0xac, &[white]);
        let texture = typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_f530,
            crate::dispatch::methods::read_global(e)
        );
        let holder_now = e.mem.u32(RENDER_HOLDER);
        if e.mem.u32(holder_now + 0x200) != 0 {
            typed_call!(
                FAMILY,
                0x00b6_b790,
                crate::shader::render_targets::leave_mode(e)
            );
        }
        let rt = typed_call!(
            crate::scene::FAMILY,
            0x00b6_b260,
            crate::scene::frame::render_target_group(e, crate::word_as(texture))
        );
        typed_call!(
            FAMILY,
            0x00b6_b8d0,
            crate::shader::render_targets::begin_default(e, 7, crate::word_as(rt))
        );
        e.mem.set_u32(base + 8, camera);
        camera_columns(e, camera, f + 0x18, f + 0xc, f);
        holder_camera_setup(e, holder, camera, [f + 0x18, f + 0xc, f], camera + 0xdc);
        typed_call!(
            crate::draw::FAMILY,
            0x00b6_39e0,
            crate::draw::drivers::draw_group(e, this.cast(), 0xb, 0)
        );
        if second_camera != 0 {
            let cam = e.mem.u32(base + 8);
            camera_columns(e, cam, f, f + 0xc, f + 0x18);
            holder_camera_setup(e, holder, cam, [f, f + 0xc, f + 0x18], second_camera + 0xdc);
            typed_call!(
                crate::draw::FAMILY,
                0x00b6_39e0,
                crate::draw::drivers::draw_group(e, this.cast(), 0xc, 0)
            );
        }
        typed_call!(
            FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
        e.vcall(holder, 0xac, &[saved]);
    });
}

// Typed from 00b64bf0
pub fn sun_occlusion(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    geometry: u32,
    index: u32,
    argument: u32,
) {
    let base = this.addr();
    if e.get(this, BSShaderAccumulator::bWaitingForSunQueury) != 0 || index >= 3 {
        return;
    }
    let test = base + index * 0x14;
    if e.mem.u8(test + 0x4c) != 0 {
        return;
    }
    if e.mem.u32(test + 0x48) == 0 {
        let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4]).u32();
        let query = if block != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x00c4_ecf0,
                crate::multibound::portals::new_query(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(test + 0x48, query);
        if query == 0 {
            e.mem.set_u32(test + 0x50, x87_store32(0.0));
            e.mem.set_u8(test + 0x4c, 0);
            e.mem.set_u32(test + 0x58, 0);
            return;
        }
    }
    let shader = typed_call!(
        FAMILY,
        0x00b5_5560,
        crate::shader::manager::get_shader(e, 1)
    )
    .addr();
    e.call(SHADER_SETUP_00B7A870, &args![9, 0]);
    let first = e.mem.u32(shader + 0x34);
    e.vcall(first, 0x24, &[]);
    let second = e.mem.u32(shader + 0x30);
    e.vcall(second, 0x24, &[]);
    let query = e.mem.u32(test + 0x48);
    typed_call!(
        crate::multibound::FAMILY,
        0x00c4_ed70,
        crate::multibound::portals::begin_query(e, crate::word_as(query))
    );
    let holder = e.mem.u32(RENDER_HOLDER);
    typed_call!(
        crate::draw::FAMILY,
        0x004e_9bb0,
        crate::draw::packet::hand_camera(e, crate::word_as(holder), crate::word_as(argument))
    );
    e.with_stack(0x10, |e, pass| {
        let pass = pass.addr();
        typed_call!(FAMILY, 0x00ba_8ec0, crate::shader::pass_list::construct_pass(e, crate::word_as(pass), crate::word_as(geometry), crate::word_as(9u32), crate::word_as(1u32), crate::word_as(0u32), 0u32); words pass, geometry, 9u32, 1u32, 0u32, 0u32);
        typed_call!(FAMILY, 0x00b9_94f0, crate::shader::batch::render_pass(e, crate::word_as(pass), 9, 0, 0, 0));
        let query = e.mem.u32(test + 0x48);
        typed_call!(crate::multibound::FAMILY, 0x00c4_edb0, crate::multibound::portals::end_query(e, crate::word_as(query)));
        e.mem.set_u8(test + 0x4c, 1);
        e.mem.set_u32(test + 0x58, 0);
        typed_call!(FAMILY, 0x00ba_8cd0, crate::shader::pass_list::destroy_pass(e, crate::word_as(pass)));
    });
}

// Typed from 00b651e0
pub fn draw_scene(e: &mut Engine, this: Ptr<BSShaderAccumulator>, camera: u32, target: u32) -> u32 {
    let base = this.addr();
    let count = e.mem.u32(base.wrapping_add(0x98));
    if count == 0 {
        return 0;
    }
    if e.mem.u32(e.mem.u32(RENDER_HOLDER).wrapping_add(0x200)) != 0 {
        typed_call!(
            FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
    }
    let renderer = e.mem.u32(RENDER_HOLDER);
    e.with_stack(0x70, |e, frame| {
        let f = frame.addr();
        let pass = f + 0x50;
        let saved = f + 0x60;
        let black = f + 0x40;
        let zero = x87_store32(0.0);
        for k in 0..4 {
            e.mem.set_u32(saved + k * 4, zero);
        }
        let owner = fog_owner(e);
        let fog = typed_call!(FAMILY,0x00b6_3c60,release_groups(e,Ptr::new(owner)));
        typed_call!(FAMILY, 0x00ba_8ec0, crate::shader::pass_list::construct_pass(e, Ptr::new(pass), 0, 0, 1, 0, 0u32); words pass, 0u32, 0u32, 1u32, 0u32, 0u32);
        let old_camera = e.mem.u32(base.wrapping_add(8));
        let skip_second = e.mem.u8(FLAG_011AD80E);
        e.mem.set_u32(base.wrapping_add(8), camera);
        e.vcall(renderer, 0xb4, &args![saved]);
        e.mem.set_u32(black, zero);
        e.mem.set_u32(black + 4, zero);
        e.mem.set_u32(black + 8, zero);
        e.mem.set_u32(black + 0xc, x87_store32(1.0));
        e.vcall(renderer, 0xac, &args![black]);
        e.mem
            .set_u32(base.wrapping_add(0x18), base.wrapping_add(0x90));
        e.vcall(base, 0xa4, &args![]);
        e.mem.set_u16(pass + 4, 0x25b);
        let mut node = e.mem.u32(base.wrapping_add(0x90));
        while node != 0 {
            let next = e.mem.u32(node);
            let geometry = e.mem.u32(node.wrapping_add(8));
            node = next;
            let property = e.mem.u32(geometry.wrapping_add(0xa8));
            if property == 0 || e.mem.u32(property.wrapping_add(0x1c)) != 0x16 {
                continue;
            }
            let fog_target = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(fog)));
            typed_call!(FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, 3, crate::word_as(fog_target)));
            let cam = e.mem.u32(base.wrapping_add(8));
            camera_columns(e, cam, f + 0x40, f + 0x34, f + 0x28);
            holder_camera_setup(e, renderer, cam, [f + 0x40, f + 0x34, f + 0x28], cam + 0xdc);
            e.mem.set_u32(CURRENT_PASS_011F91E0, pass);
            if skip_second != 0 {
                let pass_enum = u32::from(e.mem.u16(pass + 4));
                e.mem.set_u32(CURRENT_PASS_ENUM_011F91E4, pass_enum);
            } else {
                e.mem.set_u16(pass + 4, 0x25a);
                e.mem.set_u32(CURRENT_PASS_ENUM_011F91E4, 0x25a);
                let holder = e.mem.u32(RENDER_HOLDER);
                e.vcall(geometry, 0xdc, &args![holder]);
                e.mem.set_u32(CURRENT_PASS_011F91E0, pass);
                e.mem.set_u16(pass + 4, 0x259);
                e.mem.set_u32(CURRENT_PASS_ENUM_011F91E4, 0x259);
            }
            let holder = e.mem.u32(RENDER_HOLDER);
            e.vcall(geometry, 0xdc, &args![holder]);
            typed_call!(FAMILY, 0x00b6_b790, crate::shader::render_targets::leave_mode(e));
            let rendered = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(target)));
            typed_call!(FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, 0, crate::word_as(rendered)));
            let manager = e.mem.u32(IMAGE_SPACE_MANAGER);
            let effect = e
                .mem
                .u32(e.mem.u32(manager.wrapping_add(8)).wrapping_add(0x34));
            let w0 = e.mem.u32(property.wrapping_add(0x60));
            let w1 = e.mem.u32(property.wrapping_add(0x64));
            let w2 = e.mem.u32(property.wrapping_add(0x68));
            let w3 = e.mem.u32(property.wrapping_add(0x6c));
            e.mem.set_u32(effect.wrapping_add(0x58), w0);
            e.mem.set_u32(effect.wrapping_add(0x5c), w1);
            e.mem.set_u32(effect.wrapping_add(0x60), w2);
            e.mem.set_u8(effect.wrapping_add(5), 1);
            e.mem.set_u32(effect.wrapping_add(0x64), w3);
            let manager = e.mem.u32(IMAGE_SPACE_MANAGER);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_7550, crate::shader::image_manager::render_indexed(e, crate::word_as(manager), 0xd, crate::word_as(renderer), crate::word_as(target), crate::word_as(target), 0, 1));
        }
        typed_call!(crate::draw::FAMILY, 0x00b7_1300, crate::draw::own::remove_all(e, crate::word_as(base.wrapping_add(0x90))));
        e.vcall(renderer, 0xac, &args![saved]);
        e.mem.set_u32(base.wrapping_add(8), old_camera);
        let owner = fog_owner(e);
        typed_call!(FAMILY,0x00b6_3d10,return_fog_texture(e,Ptr::new(owner)));
        typed_call!(FAMILY, 0x00ba_8cd0, crate::shader::pass_list::destroy_pass(e, crate::word_as(pass)));
    });
    u32::from(count != 0)
}

// Typed from 00b65550
pub fn register_object(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    first: u32,
    second: u32,
    _unused_2: u32,
) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Water, |e| {
        typed_call!(FAMILY, 0x00b6_4a00, render_group(e, this, first, second));
    });
}

// Typed from 00b65570
pub fn remove_all(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(this.addr() + 0xc))
    );
}

// Typed from 00b655b0
pub fn clear_volumes(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let base = this.addr();
    while e.mem.u32(base + 0x148) != 0 {
        let volume = e.mem.u32(e.mem.u32(base + 0x140) + 8);
        if volume != 0 {
            drop_volume_query_kept(e, volume);
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, volume]);
        }
        let node = e.mem.u32(base + 0x140);
        let next = e.mem.u32(node);
        e.mem.set_u32(base + 0x140, next);
        if next != 0 {
            e.mem.set_u32(next + 4, 0);
        } else {
            e.mem.set_u32(base + 0x144, 0);
        }
        pool_return(e, node);
        let count = e.mem.u32(base + 0x148).wrapping_sub(1);
        e.mem.set_u32(base + 0x148, count);
    }
}

// Typed from 00b65660
pub fn clear_caches(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let base = this.addr();
    for i in 0..4 {
        empty_element(e, base + 0x9c + i * 0x14);
        empty_element(e, base + 0xec + i * 0x14);
    }
}

// Typed from 00b656b0
pub fn destroy_cache(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base, PERSISTENT_LIST_VTABLE);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(base))
    );
    let first = e.mem.u32(base + 4);
    e.mem.set_u32(base + 0xc, first);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, 0);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(base))
    )
}

// Typed from 00b656e0
pub fn destroy(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let base = this.addr();
    e.mem.set_u32(base, ACCUMULATOR_VTABLE);
    typed_call!(FAMILY, 0x00b6_5660, clear_caches(e, this));
    let queries = e.get(this, BSShaderAccumulator::ppOcclusionQuery);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, queries]);
    typed_call!(FAMILY, 0x00b6_55b0, clear_volumes(e, this));
    let bound = e.mem.u32(base + 0x13c);
    if bound != 0 {
        if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![bound + 4])
            .u32()
            == 0
        {
            e.vcall(bound, 4, &[]);
        }
        e.mem.set_u32(base + 0x13c, 0);
    }
    for i in 0..3 {
        let slot = base + 0x48 + i * 0x14;
        let query = e.mem.u32(slot);
        if query != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x00c4_ed40,
                crate::multibound::portals::release_query(e, crate::word_as(query))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, query]);
            e.mem.set_u32(slot, 0);
        }
    }
    let instance = e.get(this, BSShaderAccumulator::pInstanceRenderer);
    if instance != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00bd_9150,
            crate::dispatch::callbacks::free_shader_block(e, crate::word_as(instance))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instance]);
        e.set(this, BSShaderAccumulator::pInstanceRenderer, 0);
    }
    for slot in [0x174, 0x178] {
        let renderer = e.mem.u32(base + slot);
        if renderer != 0 {
            e.vcall(renderer, 0, &[1]);
        }
    }
    for slot in [0x17c, 0x180, 0x184, 0x188] {
        let block = e.mem.u32(base + slot);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    release_pointer(e, base + 0x1a0);
    let map = base + 0x1b4;
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(map)
        )
    );
    release_pointer(e, base + 0x198);
    e.call(IMPORT_DELETE_CRITICAL_SECTION, &args![base + 0x200]);
    e.mem.set_u32(map, MAP_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(map)
        )
    );
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(map)
        )
    );
    let buckets = e.mem.u32(map + 8);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
    typed_call!(
        FAMILY,
        0x00ba_8cd0,
        crate::shader::pass_list::destroy_pass(e, crate::word_as(base + 0x1a4))
    );
    release_kept(e, base + 0x1a0);
    release_kept(e, base + 0x198);
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0x140))
    );
    release_kept(e, base + 0x13c);
    for cache in [0xec, 0x9c] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base + cache),
                0x14,
                crate::word_as(4u32),
                crate::word_as(PERSISTENT_LIST_DESTRUCTOR)
            )
        );
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0x90))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b4a0,
        crate::nimain::alpha_accumulator::destruct(e, crate::word_as(base))
    );
}

// Typed from 00b65dc0
pub fn render_mode(e: &mut Engine, accumulator: Ptr<BSShaderAccumulator>) {
    let base = accumulator.addr();
    if e.mem.u32(base + 8) == 0 {
        return;
    }
    if e.mem.u8(MAKE_PASS_TREE) != 0 {
        make_pass_tree(e, base);
    }
    e.mem.set_u32(base + 0x18, 0);
    e.vcall(base, 0xa4, &[]);
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_3770,
        crate::draw::drivers::draw_types(e, accumulator.cast(), 1, 0x287, 0, -1)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_4e30,
        crate::draw::drivers::decal_pass(e, crate::word_as(base))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_3a50,
        crate::draw::drivers::sort_alphas(e, accumulator.cast())
    );
    let group = u32::from(e.mem.u8(base + 0x167) == 0);
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_50c0,
        crate::draw::alpha::draw_alpha_group(e, accumulator.cast(), group)
    );
    let group = u32::from(e.mem.u8(base + 0x167) != 0);
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_50c0,
        crate::draw::alpha::draw_alpha_group(e, accumulator.cast(), group)
    );
    typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(0u32), 0); words 0u32, 0u32);
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_3770,
        crate::draw::drivers::draw_types(e, accumulator.cast(), 0x2cf, 0x2d7, 0, -1)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_5580,
        crate::draw::drivers::clear_active_lists(e, accumulator.cast())
    );
}

// Typed from 00b65ec0
pub fn add_pass(e: &mut Engine, this: Ptr<BSShaderAccumulator>) {
    let base = this.addr();
    e.with_stack(8, |e, locals| {
        let first = locals.addr();
        let second = first + 4;
        let mut i = 0u32;
        if batch_count(e, base) != 0 {
            e.mem.set_u32(first, 0x2f0);
            e.mem.set_u32(second, 0x2f1);
            while i < batch_count(e, base) {
                let list = batch_renderer(e, base, i).wrapping_add(0x2c);
                typed_call!(FAMILY, 0x00b6_3bf0, add_group(e, list, first));
                let list = batch_renderer(e, base, i).wrapping_add(0x2c);
                typed_call!(FAMILY, 0x00b6_3bf0, add_group(e, list, second));
                i += 1;
            }
        }
    });
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_3770,
        crate::draw::drivers::draw_types(e, this.cast(), 0x2f0, 0x2f1, 0, -1)
    );
    let mut i = 0u32;
    while i < batch_count(e, base) {
        let list = batch_renderer(e, base, i).wrapping_add(0x2c);
        typed_call!(
            crate::draw::FAMILY,
            0x00b6_4ec0,
            crate::draw::lists::clear_simple_list(e, crate::word_as(list))
        );
        i += 1;
    }
}

// Typed from 00b65f60
pub fn add_reference(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    reference: u32,
    point: u32,
    flag: u8,
) {
    let list = Ptr::<NiTPointerList>::new(this.addr().wrapping_add(0x140));
    let mut item = e.get(list, NiTPointerList::m_pkHead);
    while item != 0 {
        let node = Ptr::<NiTListItem>::new(item);
        let entry = e.get(node, NiTListItem::m_element);
        item = e.get(node, NiTListItem::m_pkNext);
        if entry != 0 && e.mem.u32(entry.wrapping_add(0x10)) == reference {
            for k in 0..3 {
                let v = e.mem.u32(point + 4 * k);
                e.mem.set_u32(entry + 4 * k, v);
            }
            let v = x87_quiet_bits(e.mem.u32(point.wrapping_add(0xc)));
            e.mem.set_u32(entry.wrapping_add(0xc), v);
            e.mem.set_u8(entry.wrapping_add(0x1a), flag);
            return;
        }
    }
    let entry = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x20u32])
        .u32();
    if entry != 0 {
        let v = e.mem.u32(point);
        e.mem.set_u32(entry, v);
        let scale = x87_quiet_bits(x87_quiet_bits(e.mem.u32(point.wrapping_add(0xc))));
        let v = e.mem.u32(point.wrapping_add(4));
        e.mem.set_u32(entry.wrapping_add(4), v);
        let v = e.mem.u32(point.wrapping_add(8));
        e.mem.set_u32(entry.wrapping_add(0xc), scale);
        e.mem.set_u32(entry.wrapping_add(8), v);
        e.mem.set_u32(entry.wrapping_add(0x10), reference);
        e.mem.set_u32(entry.wrapping_add(0x14), 0);
        e.mem.set_u8(entry.wrapping_add(0x18), 0);
        e.mem.set_u8(entry.wrapping_add(0x19), 0);
        e.mem.set_u8(entry.wrapping_add(0x1a), 1);
        e.mem.set_u32(entry.wrapping_add(0x1c), 0);
    }
    let count = list.addr().wrapping_add(8);
    let node = Ptr::<NiTListItem>::new(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0043_a010,
            crate::draw_f::helpers::allocate_node(e, crate::word_as(count))
        )
        .addr(),
    );
    e.set(node, NiTListItem::m_element, entry);
    e.set(node, NiTListItem::m_pkPrev, 0);
    let head = e.get(list, NiTPointerList::m_pkHead);
    e.set(node, NiTListItem::m_pkNext, head);
    let head = e.get(list, NiTPointerList::m_pkHead);
    if head != 0 {
        e.set(
            Ptr::<NiTListItem>::new(head),
            NiTListItem::m_pkPrev,
            node.addr(),
        );
        let n = e.get(list, NiTPointerList::m_uiCount);
        e.set(list, NiTPointerList::m_uiCount, n.wrapping_add(1));
    } else {
        let n = e.get(list, NiTPointerList::m_uiCount);
        e.set(list, NiTPointerList::m_uiCount, n.wrapping_add(1));
        e.set(list, NiTPointerList::m_pkTail, node.addr());
    }
    e.set(list, NiTPointerList::m_pkHead, node.addr());
}

// Typed from 00b66050
pub fn remove_reference(e: &mut Engine, this: Ptr<BSShaderAccumulator>, reference: u32) {
    let base = this.addr();
    let mut node = e.mem.u32(base + 0x140);
    if node == 0 {
        return;
    }
    let volume = loop {
        let item = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if item != 0 && e.mem.u32(item + 0x10) == reference {
            break item;
        }
        if node == 0 {
            return;
        }
    };
    if e.mem.u32(volume + 0x14) != 0 {
        drop_volume_query(e, volume);
    }
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, volume]);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), volume);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_db70,
            crate::scene_node::pointer_list::remove_element(
                e,
                crate::word_as(base + 0x140),
                crate::word_as(slot.addr())
            )
        );
    });
}

// Typed from 00b660d0
pub fn construct(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    batch_argument: u32,
    batch_renderer_count: u32,
    pass_count: u32,
) -> Ptr<BSShaderAccumulator> {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b480,
        crate::nimain::alpha_accumulator::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, ACCUMULATOR_VTABLE);

    e.mem.set_f32(base + 0x50, 0.0);
    e.mem.set_f32(base + 0x64, 0.0);
    e.mem.set_f32(base + 0x78, 0.0);

    for test in [0x48, 0x5c, 0x70] {
        e.mem.set_u32(base + test, 0);
        e.mem.set_u8(base + test + 4, 0);
        e.mem.set_u32(base + test + 0xc, 0);
        e.mem.set_u32(base + test + 0x10, 0);
    }
    e.mem.set_u32(base + 0x80, 0);
    let fog = this.at(BSShaderAccumulator::pVolumetricFogGeometry);
    e.set(fog, NiTPointerList::m_uiCount, 0);
    e.set(fog, NiTPointerList::m_pkHead, 0);
    e.set(fog, NiTPointerList::m_pkTail, 0);
    for cache in [0x9c, 0xec] {
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                base + cache,
                0x14,
                4,
                PERSISTENT_LIST_CONSTRUCTOR,
                PERSISTENT_LIST_DESTRUCTOR
            ],
        );
    }
    e.set(this, BSShaderAccumulator::spBoundTestGeometry, 0);
    let volumes = this.at(BSShaderAccumulator::ReferenceVolumeList);
    e.set(volumes, NiTPointerList::m_uiCount, 0);
    e.set(volumes, NiTPointerList::m_pkHead, 0);
    e.set(volumes, NiTPointerList::m_pkTail, 0);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_r, 0);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_g, 0);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_b, 0);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_a, 0);
    e.set(this, BSShaderAccumulator::spWaterFogRenderTarget, 0);
    e.set(this, BSShaderAccumulator::spShadowLight, 0);
    typed_call!(FAMILY, 0x00ba_8ec0, crate::shader::pass_list::construct_pass(e, crate::word_as(base + 0x1a4), 0, crate::word_as(0x2f5u32), crate::word_as(1u32), crate::word_as(0u32), 0u32); words base + 0x1a4, 0u32, 0x2f5u32, 1u32, 0u32, 0u32);

    let map = this.at(BSShaderAccumulator::kRoomSharedMap);
    e.mem.set_u32(map.addr(), MAP_BASE_VTABLE);
    e.set(map, NiTPointerMap::m_uiHashSize, 0x25);
    e.set(map, NiTPointerMap::m_uiCount, 0);
    let buckets = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, 0x94)
    )
    .addr();
    let hash_size = e.get(map, NiTPointerMap::m_uiHashSize);
    e.set(map, NiTPointerMap::m_ppkHashTable, buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(buckets),
            0,
            crate::word_as(hash_size.wrapping_mul(4))
        )
    );
    e.mem.set_u32(map.addr(), MAP_VTABLE);
    e.call(IMPORT_INITIALIZE_CRITICAL_SECTION, &args![base + 0x200]);
    e.set(this, BSShaderAccumulator::bAccumulate, 1);
    e.set(this, BSShaderAccumulator::b1stPerson, 0);
    e.set(this, BSShaderAccumulator::bRenderNoShader, 1);
    let queries = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 200]).u32();
    e.set(this, BSShaderAccumulator::ppOcclusionQuery, queries);
    e.set(this, BSShaderAccumulator::usQueryCount, 0);
    e.set(this, BSShaderAccumulator::usQuerySize, 0x32);
    let mut offset = 0u32;
    while offset < 200 {
        let slots = e.get(this, BSShaderAccumulator::ppOcclusionQuery);
        e.mem.set_u32(offset.wrapping_add(slots), 0);
        offset += 4;
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, fog.addr())
    );
    e.set(
        this,
        BSShaderAccumulator::fPercentSunOccludedStored,
        ONE_BITS,
    );
    e.set(this, BSShaderAccumulator::bWaitingForSunQueury, 0);
    e.set(this, BSShaderAccumulator::uiSunPixelCount, 0);
    for test in [0x4c, 0x60, 0x74] {
        e.mem.set_f32(base + test + 4, 0.0);
        e.mem.set_u32(base + test - 4, 0);
        e.mem.set_u8(base + test, 0);
        e.mem.set_u32(base + test + 8, 0);
        e.mem.set_u32(base + test + 0xc, 0);
    }
    e.set(this, BSShaderAccumulator::uiLastOcclusionRef, 0);
    e.set(this, BSShaderAccumulator::bLastOcclusionResult, 0);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4]).u32();
    let instance = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bd_9120,
            crate::shader::cube_entries::construct_word(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, BSShaderAccumulator::pInstanceRenderer, instance);
    e.set(
        this,
        BSShaderAccumulator::uiBatchRendererCount,
        batch_renderer_count,
    );
    e.set(
        this,
        BSShaderAccumulator::uiBatchRendererPassCount,
        pass_count,
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x98)
    );
    let first = if block != 0 {
        let passes = e.get(this, BSShaderAccumulator::uiBatchRendererPassCount);
        typed_call!(
            FAMILY,
            0x00b9_a5b0,
            crate::shader::batch_lists::construct_group(
                e,
                crate::word_as(block),
                crate::word_as(passes),
                crate::word_as(batch_argument)
            )
        )
        .addr()
    } else {
        0
    };
    e.set(this, BSShaderAccumulator::pBatchRenderer0, first);
    if e.get(this, BSShaderAccumulator::uiBatchRendererCount) == 2 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x98)
        );
        let second = if block != 0 {
            let passes = e.get(this, BSShaderAccumulator::uiBatchRendererPassCount);
            typed_call!(
                FAMILY,
                0x00b9_a5b0,
                crate::shader::batch_lists::construct_group(
                    e,
                    crate::word_as(block),
                    crate::word_as(passes),
                    crate::word_as(batch_argument)
                )
            )
            .addr()
        } else {
            0
        };
        e.set(this, BSShaderAccumulator::pBatchRenderer1, second);
    } else {
        e.set(this, BSShaderAccumulator::pBatchRenderer1, 0);
    }
    let count = e.get(this, BSShaderAccumulator::uiBatchRendererCount);
    let passes = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, word_array_size(count)],
        )
        .u32();
    e.set(this, BSShaderAccumulator::puicurrentPassA, passes);
    let count = e.get(this, BSShaderAccumulator::uiBatchRendererCount);
    let buckets = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, word_array_size(count)],
        )
        .u32();
    e.set(this, BSShaderAccumulator::picurrentBucketA, buckets);
    let count = e.get(this, BSShaderAccumulator::uiBatchRendererCount);
    let first_pass = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, count]).u32();
    e.set(this, BSShaderAccumulator::pbcurrentFirstPassA, first_pass);
    let count = e.get(this, BSShaderAccumulator::uiBatchRendererCount);
    let active = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, count]).u32();
    e.set(this, BSShaderAccumulator::pbcurrentActiveA, active);
    e.set(this, BSShaderAccumulator::eRenderMode, 0);
    release_pointer(e, base + 0x1a0);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_WORD_2BC, 0);
    e.set(this, BSShaderAccumulator::bRenderDecals, 1);
    release_pointer(e, base + 0x198);

    let channel = x87_store32(x87_load32(e.mem.u32(SILHOUETTE_CHANNEL)));
    e.set(this, BSShaderAccumulator::bDoDepthPasses, 0);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_r, channel);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_g, channel);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_b, channel);
    e.set(this, BSShaderAccumulator::kSilhouetteColor_a, ONE_BITS);
    this
}
