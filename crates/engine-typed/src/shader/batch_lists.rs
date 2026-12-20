//! BSShader: batch lists.
use super::FAMILY;
use engine_core::prelude::*;

use engine_core::types::NiTPointerList;
crate::image! {
    /// `BSBatchRenderer` (Xbox PDB), using PC field offsets.
    pub struct BSBatchRenderer / BSBatchRendererImage: 0x98 {
        0x00 bytes_00: [u8; 8],
        0x08 pRenderPassA: u32,
        0x0c RenderPassMap_vtable: u32,
        0x10 RenderPassMap_m_uiHashSize: u32,
        0x14 RenderPassMap_m_ppkHashTable: u32,
        0x18 RenderPassMap_m_uiCount: u32,
        0x1c uiRenderPassCount: u32,
        0x20 bytes_20: [u8; 8],
        0x28 pInstanceRenderer: u32,
        0x2c kActivePassIndexList_item: u16,
        0x2e bytes_2e: [u8; 2],
        0x30 kActivePassIndexList_next: u32,
        0x34 iGroupingAlphas: u32,
        0x38 bytes_38: [u8; 96],
    }
}

const BATCH_RENDERER_VTABLE: u32 = 0x010b_7dc8;

const MAP_BASE_VTABLE: u32 = 0x0106_cf88;

const MAP_VTABLE: u32 = 0x0106_cf68;

const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

const ALPHA_LIST_CONSTRUCTOR: u32 = 0x00b9_98e0;

const ALPHA_LIST_DESTRUCTOR: u32 = 0x00b9_98f0;

const PASS_GROUP_CONSTRUCTOR: u32 = 0x00b9_a530;

const PASS_GROUP_DESTRUCTOR: u32 = 0x00b9_9bb0;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const TLS_WORD_2B4: u32 = 0x2b4;

const ALL_GROUPS: [(u32, u32); 15] = [
    (0x3c, 0x2f7),
    (0x40, 0x2f7),
    (0x44, 0x2f7),
    (0x48, 0x2f7),
    (0x4c, 0x2f7),
    (0x50, 0x2f7),
    (0x54, 6),
    (0x58, 1),
    (0x5c, 4),
    (0x60, 0x2f7),
    (0x64, 0x2f7),
    (0x68, 6),
    (0x6c, 4),
    (0x70, 0x2f7),
    (0x74, 0x2f7),
];

const PERSISTENT_LIST_VTABLE: u32 = 0x010b_7dc0;

const PERSISTENT_LIST_CONSTRUCTOR: u32 = 0x00b9_88c0;

const PERSISTENT_LIST_DESTRUCTOR: u32 = 0x00b6_56b0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const NODE_POOL_REFILL: u32 = 0x0043_a080;

fn new_geometry_group(e: &mut Engine, word: u32) -> u32 {
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x24]).u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x00b9_a560,
            crate::shader::batch_lists::construct_list(
                e,
                crate::word_as(block),
                crate::word_as(word)
            )
        )
        .addr()
    } else {
        0
    }
}

fn finish_alpha_groups(e: &mut Engine, base: u32) {
    for slot in [0x70, 0x74] {
        let group = e.mem.u32(base + slot);
        let flags = e.mem.u8(group);
        e.mem.set_u8(group, flags | 1);
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0x78))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0x84))
    );
}

fn camera_direction(e: &Engine, camera: u32) -> [f64; 3] {
    [0x68, 0x74, 0x80].map(|offset| x87_load32(x87_quiet_bits(e.mem.u32(camera + offset))))
}

fn pool_node(e: &mut Engine) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(NODE_POOL_LOCK), 0)
    );
    let mut node = e.mem.u32(NODE_POOL_FREE_LIST);
    if node == 0 {
        e.call(NODE_POOL_REFILL, &args![]);
        node = e.mem.u32(NODE_POOL_FREE_LIST);
    }
    let next = e.mem.u32(node);
    e.mem.set_u32(NODE_POOL_FREE_LIST, next);
    e.mem.set_u32(node + 8, 0);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 4, 0);
    let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
    node
}
// Typed from 00b98e20
pub fn push_front(e: &mut Engine, this: Ptr, item: Ptr) {
    let head = this.addr();
    let value = e.mem.u16(item.addr());
    if value == 0 {
        return;
    }
    if e.mem.u16(head) != 0 {
        let node = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 8]).u32();
        if node != 0 {
            let old = e.mem.u16(head);
            e.mem.set_u16(node, old);
            e.mem.set_u32(node + 4, 0);
            let link = e.mem.u32(head + 4);
            e.mem.set_u32(node + 4, link);
            e.mem.set_u32(head + 4, node);
            let value = e.mem.u16(item.addr());
            e.mem.set_u16(head, value);
            return;
        }
        let link = e.mem.u32(head + 4);
        e.mem.set_u32(4, link);
        e.mem.set_u32(head + 4, 0);
        let value = e.mem.u16(item.addr());
        e.mem.set_u16(head, value);
        return;
    }
    e.mem.set_u16(head, value);
}

// Typed from 00b998e0
pub fn reset(e: &mut Engine, this: Ptr<NiTPointerList>) -> u32 {
    use NiTPointerList;
    e.set(this, NiTPointerList::m_uiCount, 0);
    e.set(this, NiTPointerList::m_pkHead, 0);
    e.set(this, NiTPointerList::m_pkTail, 0);
    this.addr()
}

// Typed from 00b998f0
pub fn clear(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, this.addr())
    );
}

// Typed from 00b99b70
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let element = this.addr();
    e.mem.set_u32(element, PERSISTENT_LIST_VTABLE);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(element))
    );
    let head = e.mem.u32(element + 4);
    e.mem.set_u32(element + 0xc, head);
    e.mem.set_u32(element + 4, 0);
    e.mem.set_u32(element + 8, 0);
    e.mem.set_u32(element + 0x10, 0);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(element))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, element]);
    }
    this
}

// Typed from 00b99bb0
pub fn destroy(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(this.addr()), 0x14, crate::word_as(5u32), crate::word_as(PERSISTENT_LIST_DESTRUCTOR)); registers this.addr(), 0x14u32, 5u32, PERSISTENT_LIST_DESTRUCTOR)
    .u32()
}

// Typed from 00b9a410
pub fn destroy_group(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let renderer = e.mem.u32(base + 8);
    if renderer != 0 {
        e.vcall(renderer, 0, &[1]);
        e.mem.set_u32(base + 8, 0);
    }
    let element = base + 0xc;
    e.mem.set_u32(element, PERSISTENT_LIST_VTABLE);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(element))
    );
    let head = e.mem.u32(element + 4);
    e.mem.set_u32(element + 0xc, head);
    e.mem.set_u32(element + 4, 0);
    e.mem.set_u32(element + 8, 0);
    e.mem.set_u32(element + 0x10, 0);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(element))
    );
}

// Typed from 00b9a530
pub fn construct_lists(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            this.addr(),
            0x14,
            5,
            PERSISTENT_LIST_CONSTRUCTOR,
            PERSISTENT_LIST_DESTRUCTOR
        ],
    );
    e.mem.set_u32(this.addr() + 0x64, 0);
    this
}

// Typed from 00b9a560
pub fn construct_list(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    let base = this.addr();
    let element = base + 0xc;
    e.mem.set_u32(element, PERSISTENT_LIST_VTABLE);
    e.mem.set_u32(element + 4, 0);
    e.mem.set_u32(element + 8, 0);
    e.mem.set_u32(element + 0xc, 0);
    e.mem.set_u16(base + 2, 0);
    e.mem.set_u8(base, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 4, word);
    typed_call!(
        FAMILY,
        0x00b6_3e90,
        crate::shader::batch::release_spare(e, crate::word_as(element))
    );
    let first = e.mem.u32(element + 4);
    e.mem.set_u32(element + 4, 0);
    e.mem.set_u32(element + 8, 0);
    e.mem.set_u32(element + 0x10, 0);
    e.mem.set_u32(element + 0xc, first);
    this
}

// Typed from 00b9a5b0
pub fn construct_group(
    e: &mut Engine,
    this: Ptr<BSBatchRenderer>,
    pass_count: u32,
    kind: i32,
) -> Ptr<BSBatchRenderer> {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, BATCH_RENDERER_VTABLE);

    e.set(this, BSBatchRenderer::RenderPassMap_vtable, MAP_BASE_VTABLE);
    e.set(this, BSBatchRenderer::RenderPassMap_m_uiHashSize, 0x25);
    e.set(this, BSBatchRenderer::RenderPassMap_m_uiCount, 0);
    let buckets = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, 0x94)
    )
    .addr();
    let hash_size = e.get(this, BSBatchRenderer::RenderPassMap_m_uiHashSize);
    e.set(this, BSBatchRenderer::RenderPassMap_m_ppkHashTable, buckets);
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
    e.set(this, BSBatchRenderer::RenderPassMap_vtable, MAP_VTABLE);
    e.set(this, BSBatchRenderer::kActivePassIndexList_item, 0);
    e.set(this, BSBatchRenderer::kActivePassIndexList_next, 0);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            base + 0x78,
            0xc,
            2,
            ALPHA_LIST_CONSTRUCTOR,
            ALPHA_LIST_DESTRUCTOR
        ],
    );
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_WORD_2B4);
    e.mem.set_u32(tls + TLS_WORD_2B4, 0x26);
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
    e.set(this, BSBatchRenderer::pInstanceRenderer, instance);
    let groups_size = pass_count.checked_mul(0x68).unwrap_or(u32::MAX);
    let size = groups_size.checked_add(4).unwrap_or(u32::MAX);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    let groups = if block != 0 {
        e.mem.set_u32(block, pass_count);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0x68,
                pass_count,
                PASS_GROUP_CONSTRUCTOR,
                PASS_GROUP_DESTRUCTOR
            ],
        );
        block + 4
    } else {
        0
    };
    e.set(this, BSBatchRenderer::pRenderPassA, groups);
    e.set(this, BSBatchRenderer::uiRenderPassCount, pass_count);
    e.set(this, BSBatchRenderer::iGroupingAlphas, 0);
    typed_call!(
        FAMILY,
        0x00b9_9bc0,
        crate::shader::batch::clear_renderer(e, crate::word_as(base), 0)
    );
    match kind {
        99 => {
            for (slot, word) in ALL_GROUPS {
                let group = new_geometry_group(e, word);
                e.mem.set_u32(base + slot, group);
            }
            finish_alpha_groups(e, base);
        }
        100 => {
            for (slot, _) in ALL_GROUPS {
                e.mem.set_u32(base + slot, 0);
            }
        }
        101 => {
            for (slot, _) in &ALL_GROUPS[..9] {
                e.mem.set_u32(base + slot, 0);
            }
            let group = new_geometry_group(e, 0x2f7);
            e.mem.set_u32(base + 0x60, group);
            for slot in [0x64, 0x68, 0x6c] {
                e.mem.set_u32(base + slot, 0);
            }
            let group = new_geometry_group(e, 0x2f7);
            e.mem.set_u32(base + 0x70, group);
            let group = new_geometry_group(e, 0x2f7);
            e.mem.set_u32(base + 0x74, group);
            finish_alpha_groups(e, base);
        }
        _ => {}
    }
    e.mem.set_u32(tls + TLS_WORD_2B4, saved);
    this
}

// Typed from 00b9aa80
pub fn construct(e: &mut Engine, this: Ptr<BSBatchRenderer>) {
    let base = this.addr();
    e.mem.set_u32(base, BATCH_RENDERER_VTABLE);
    typed_call!(
        FAMILY,
        0x00b9_9bc0,
        crate::shader::batch::clear_renderer(e, this.cast(), 0)
    );
    let groups = e.mem.u32(base + 8);
    if groups != 0 {
        let count = e.mem.u32(groups - 4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(groups),
                0x68,
                crate::word_as(count),
                crate::word_as(PASS_GROUP_DESTRUCTOR)
            )
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, groups - 4]);
    }
    let instance = e.mem.u32(base + 0x28);
    e.mem.set_u32(base + 0x1c, 0);
    if instance != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00bd_9150,
            crate::dispatch::callbacks::free_shader_block(e, crate::word_as(instance))
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instance]);
        e.mem.set_u32(base + 0x28, 0);
    }
    for slot in (0x3c..=0x6c).step_by(4).chain([0x70, 0x74]) {
        let group = e.mem.u32(base + slot);
        if group != 0 {
            typed_call!(FAMILY, 0x00b9_a410, destroy_group(e, Ptr::new(group)));
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, group]);
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x78),
            0xc,
            crate::word_as(2u32),
            crate::word_as(ALPHA_LIST_DESTRUCTOR)
        )
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_4ec0,
        crate::draw::lists::clear_simple_list(e, crate::word_as(base + 0x2c))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2150,
        crate::pathing::los_map::ni_t_map_dtor(e, crate::word_as(base + 0xc))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, crate::word_as(base))
    );
}

// Typed from 00b9ac80
pub fn start_grouping(
    e: &mut Engine,
    this: Ptr<BSBatchRenderer>,
    point: Ptr,
    keep: u8,
    camera: Ptr,
    subtract: u8,
) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) != 0 || camera.addr() == 0 {
        let level = e.mem.u32(base + 0x34).wrapping_add(1);
        e.mem.set_u32(base + 0x34, level);
        return;
    }
    let mut slot = base + 0x90;
    let mut tail_slot = base + 0x7c;
    for _ in 0..2 {
        let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x24]).u32();
        let group = if block != 0 {
            let element = block + 0xc;
            e.mem.set_u32(element, PERSISTENT_LIST_VTABLE);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, 0);
            e.mem.set_u32(element + 0xc, 0);
            e.mem.set_u16(block + 2, 0);
            e.mem.set_u8(block, 0);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u32(block + 4, 0x2f7);
            typed_call!(
                FAMILY,
                0x00b6_3e90,
                crate::shader::batch::release_spare(e, crate::word_as(element))
            );
            let head = e.mem.u32(element + 4);
            e.mem.set_u32(element + 0xc, head);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, 0);
            e.mem.set_u32(element + 0x10, 0);
            block
        } else {
            0
        };
        let element = group.wrapping_add(0xc);
        typed_call!(
            FAMILY,
            0x00b6_3e90,
            crate::shader::batch::release_spare(e, crate::word_as(element))
        );
        let head = e.mem.u32(element.wrapping_add(4));
        e.mem.set_u32(element.wrapping_add(0xc), head);
        e.mem.set_u32(element.wrapping_add(4), 0);
        e.mem.set_u32(element.wrapping_add(8), 0);
        e.mem.set_u32(element.wrapping_add(0x10), 0);
        let renderer = e.mem.u32(group.wrapping_add(8));
        if renderer != 0 {
            typed_call!(
                FAMILY,
                0x00b9_9bc0,
                crate::shader::batch::clear_renderer(e, Ptr::new(renderer), 0)
            );
        }
        e.mem.set_u16(group.wrapping_add(2), 0);
        let cam = camera.addr();
        let d = camera_direction(e, cam);
        let p = point.addr();
        let c = |e: &Engine, i: u32| x87_load32(e.mem.u32(p + i * 4));
        let sum = x87_add(
            x87_mul(c(e, 0), x87_m32(x87_store32(d[0]))),
            x87_mul(c(e, 1), x87_m32(x87_store32(d[1]))),
        );
        let dot = x87_add(sum, x87_mul(c(e, 2), x87_m32(x87_store32(d[2]))));
        let distance = if subtract != 0 {
            let dot = x87_store32(dot);
            x87_store32(x87_sub(x87_load32(dot), x87_m32(e.mem.u32(p + 0xc))))
        } else {
            x87_store32(dot)
        };
        e.mem.set_u32(group.wrapping_add(0x20), distance);
        let flags = e.mem.u8(group);
        e.mem
            .set_u8(group, if keep == 0 { flags | 1 } else { flags & 0xfe });
        let head_slot = tail_slot - 4;
        let count_slot = tail_slot + 4;
        let mut node = e.mem.u32(head_slot);
        let mut inserted = false;
        while node != 0 {
            let other = e.mem.u32(node + 8);
            let other_distance = x87_load32(e.mem.u32(other + 0x20));
            let own = x87_load32(e.mem.u32(group.wrapping_add(0x20)));
            if own > other_distance {
                let added = pool_node(e);
                e.mem.set_u32(added + 8, group);
                e.mem.set_u32(added, node);
                let previous = e.mem.u32(node + 4);
                e.mem.set_u32(added + 4, previous);
                let previous = e.mem.u32(node + 4);
                if previous != 0 {
                    e.mem.set_u32(previous, added);
                } else {
                    e.mem.set_u32(head_slot, added);
                }
                e.mem.set_u32(node + 4, added);
                let count = e.mem.u32(count_slot).wrapping_add(1);
                e.mem.set_u32(count_slot, count);
                inserted = true;
            }
            node = e.mem.u32(node);
            if inserted {
                break;
            }
        }
        if !inserted {
            let added = typed_call!(
                crate::draw_f::FAMILY,
                0x0043_a010,
                crate::draw_f::helpers::allocate_node(e, crate::word_as(count_slot))
            )
            .addr();
            e.mem.set_u32(added + 8, group);
            e.mem.set_u32(added, 0);
            let tail = e.mem.u32(tail_slot);
            e.mem.set_u32(added + 4, tail);
            let tail = e.mem.u32(tail_slot);
            if tail != 0 {
                e.mem.set_u32(tail, added);
            } else {
                e.mem.set_u32(head_slot, added);
            }
            let count = e.mem.u32(count_slot).wrapping_add(1);
            e.mem.set_u32(count_slot, count);
            e.mem.set_u32(tail_slot, added);
        }
        e.mem.set_u32(slot, group);
        slot += 4;
        tail_slot += 0xc;
    }
    let level = e.mem.u32(base + 0x34).wrapping_add(1);
    e.mem.set_u32(base + 0x34, level);
    e.mem.set_u8(base + 0x38, keep);
}

// Typed from 00b9aec0
pub fn stop_grouping(e: &mut Engine, this: Ptr<BSBatchRenderer>) {
    let base = this.addr();
    let level = e.mem.u32(base + 0x34).wrapping_sub(1).cast_signed();
    let level = if level < 0 { 0 } else { level };
    e.mem.set_u32(base + 0x34, level.cast_unsigned());
    if level > 0 {
        return;
    }
    for (slot, list) in [(0x90, 0x78), (0x94, 0x84)] {
        let group = e.mem.u32(base + slot);
        if e.mem.u16(group.wrapping_add(2)) == 0 {
            typed_call!(
                crate::scene_node::FAMILY,
                0x00e7_db70,
                crate::scene_node::pointer_list::remove_element(
                    e,
                    crate::word_as(base + list),
                    crate::word_as(base + slot)
                )
            );
            let group = e.mem.u32(base + slot);
            if group != 0 {
                typed_call!(FAMILY, 0x00b9_a410, destroy_group(e, Ptr::new(group)));
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, group]);
            }
        }
        e.mem.set_u32(base + slot, 0);
    }
    e.mem.set_u8(base + 0x38, 0);
}
