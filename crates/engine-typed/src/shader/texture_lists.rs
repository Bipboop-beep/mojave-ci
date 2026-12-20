//! BSShader: texture lists.
use super::FAMILY;
use engine_core::prelude::*;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const RENDERER_011F9508: u32 = 0x011f_9508;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const LIST_CONSTRUCT_00B998E0: u32 = 0x00b9_98e0;

const LIST_DESTRUCT_00B5C7C0: u32 = 0x00b5_c7c0;

const OBJECT_011F4748: u32 = 0x011f_4748;

const FLAG_011BF400: u32 = 0x011b_f400;

const CLEARED_WORDS_00B6DD80: [u32; 14] = [
    0x80, 0x78, 0x7c, 0x8c, 0x84, 0x88, 0x98, 0x90, 0x94, 0xa4, 0x9c, 0xa0, 0xa8, 0xac,
];

const LOCAL_14: u32 = 0;

const LOCAL_18: u32 = 4;

const LOCAL_1C: u32 = 8;

const LOCAL_20: u32 = 0xc;

const LOCAL_24: u32 = 0x10;

const LOCAL_28: u32 = 0x14;

const LOCAL_2C: u32 = 0x18;

const LOCAL_30: u32 = 0x1c;

const LOCAL_34: u32 = 0x20;

const SETTING_011F941E: u32 = 0x011f_941e;

const SETTING_011F941F: u32 = 0x011f_941f;

const SETTING_011F9420: u32 = 0x011f_9420;

const OBJECT_011F91AC: u32 = 0x011f_91ac;

const SLOT_14: u32 = 0;

const SLOT_18: u32 = 4;

const SLOT_1C: u32 = 8;

const SLOT_20: u32 = 0xc;

const SLOT_24: u32 = 0x10;

const SLOT_28: u32 = 0x14;

struct ListKind {
    unused: u32,
    kind: u32,
    flag: u32,
    clears_flag: bool,
}

const LIST_KINDS_00B6E450: [ListKind; 4] = [
    ListKind {
        unused: 0xc,
        kind: 0x11,
        flag: 4,
        clears_flag: true,
    },
    ListKind {
        unused: 0x18,
        kind: 9,
        flag: 8,
        clears_flag: true,
    },
    ListKind {
        unused: 0x24,
        kind: 0x16,
        flag: 0x10,
        clears_flag: true,
    },
    ListKind {
        unused: 0x30,
        kind: 0x13,
        flag: 0x20,
        clears_flag: false,
    },
];

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const FLAG_011A2FE4: u32 = 0x011a_2fe4;

const NODE_POOL_FREE_011C5F58: u32 = 0x011c_5f58;

const NODE_POOL_LOCK_011C5F80: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT_011C5F84: u32 = 0x011c_5f84;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const FRAME_RENDERER: u32 = 0;

const FRAME_COUNT: u32 = 4;

const FRAME_QUERY_OUTS: [u32; 6] = [0x8, 0xc, 0x10, 0x14, 0x18, 0x1c];

const FRAME_POINTER: u32 = 0x20;
use super::bs_shader::release_reference;

fn assign(e: &mut Engine, member: u32, object: u32) {
    let old = e.mem.u32(member);
    if old != object {
        if old != 0 {
            release_reference(e, old);
        }
        e.mem.set_u32(member, object);
        if object != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
}

fn surface_format_word(e: &mut Engine, surface: u32) -> u32 {
    let inner = e.mem.u32(surface.wrapping_add(0x10));
    let format = if inner != 0 {
        e.mem.u32(inner.wrapping_add(0xc))
    } else {
        0
    };
    let object = e.global::<u32>(OBJECT_011F4748);
    e.vcall(object, 0x94, &args![format, 0x20u32, 8u32]).u32()
}

fn borrow_of_kind(e: &mut Engine, this: Ptr, renderer: u32, kind: u32, outs: [u32; 6]) -> u32 {
    typed_call!(
        FAMILY,
        0x00b6_c2c0,
        crate::shader::texture_kinds::describe(
            e,
            crate::word_as(renderer),
            crate::word_as(kind),
            crate::word_as(outs[0]),
            crate::word_as(outs[1]),
            crate::word_as(outs[2]),
            crate::word_as(outs[3]),
            crate::word_as(outs[4]),
            crate::word_as(outs[5])
        )
    );
    let answer: Vec<u32> = outs.iter().map(|out| e.mem.u32(*out)).collect();
    typed_call!(
        FAMILY,
        0x00b6_d5e0,
        crate::shader::texture_pool::borrow(
            e,
            crate::word_as(this),
            crate::word_as(renderer),
            crate::word_as(answer[0]),
            crate::word_as(answer[1]),
            crate::word_as(answer[4]),
            crate::word_as(answer[2]),
            crate::word_as(answer[3]),
            crate::word_as(kind),
            crate::word_as(answer[5]),
            0,
            0
        )
    )
}

fn remove_head_entry(e: &mut Engine, list: u32) {
    let node = e.mem.u32(list);
    let entry = e.mem.u32(node.wrapping_add(8));
    let object = e.mem.u32(entry);
    if object != 0 {
        release_reference(e, object);
        e.mem.set_u32(entry, 0);
    }
    let node = e.mem.u32(list);
    let next = e.mem.u32(node);
    e.mem.set_u32(list, next);
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(4), 0);
    } else {
        e.mem.set_u32(list.wrapping_add(4), 0);
    }
    e.mem.set_u32(node.wrapping_add(8), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(NODE_POOL_LOCK_011C5F80), 0)
    );
    e.mem.set_u32(node.wrapping_add(4), 0);
    let free = e.mem.u32(NODE_POOL_FREE_011C5F58);
    e.mem.set_u32(node, free);
    let lock_count = e.mem.u32(NODE_POOL_LOCK_COUNT_011C5F84).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT_011C5F84, lock_count);
    e.mem.set_u32(NODE_POOL_FREE_011C5F58, node);
    if lock_count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK_011C5F80, 0);
    }
    let count = e.mem.u32(list.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(list.wrapping_add(8), count);
    let object = e.mem.u32(entry);
    if object != 0 {
        release_reference(e, object);
    }
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, entry]);
}
// Typed from 00b6dd00
pub fn trim(e: &mut Engine, this: Ptr, _unused_1: u32, keep: u8) {
    let list = this.addr().wrapping_add(0x78);
    e.with_stack(4, |e, position| {
        let position = position.addr();
        let mut node = e.mem.u32(list);
        e.mem.set_u32(position, node);
        while node != 0 {
            let entry = e.mem.u32(node.wrapping_add(8));
            if keep == 0 {
                if e.mem.u8(entry.wrapping_add(0x10)) == 0
                    && e.mem.u32(entry.wrapping_add(0xc)) & 0x200 == 0
                {
                    typed_call!(
                        crate::scene_node::FAMILY,
                        0x00e7_d7f0,
                        crate::scene_node::pointer_list::remove_at(
                            e,
                            crate::word_as(list),
                            crate::word_as(position)
                        )
                    );
                    let object = e.mem.u32(entry);
                    if object != 0 {
                        release_reference(e, object);
                    }
                    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, entry]);
                    node = e.mem.u32(position);
                    continue;
                }
                e.mem.set_u8(entry.wrapping_add(0x10), 0);
            }
            node = e.mem.u32(node);
            e.mem.set_u32(position, node);
        }
    });
}

// Typed from 00b6dd80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for array in [base, base.wrapping_add(0x3c)] {
        e.call(
            VECTOR_CONSTRUCT,
            &args![
                array,
                0xcu32,
                5u32,
                LIST_CONSTRUCT_00B998E0,
                LIST_DESTRUCT_00B5C7C0
            ],
        );
    }
    for offset in CLEARED_WORDS_00B6DD80 {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let depth_member = base.wrapping_add(0xa8);
    e.with_stack(0x24, |e, frame| {
        let local = |offset: u32| frame.addr().wrapping_add(offset);
        typed_call!(
            FAMILY,
            0x00b6_c2c0,
            crate::shader::texture_kinds::describe(
                e,
                crate::word_as(renderer),
                0x2b,
                crate::word_as(local(LOCAL_1C)),
                crate::word_as(local(LOCAL_20)),
                crate::word_as(local(LOCAL_28)),
                crate::word_as(local(LOCAL_14)),
                crate::word_as(local(LOCAL_24)),
                crate::word_as(local(LOCAL_18))
            )
        );
        let device = e.vcall(renderer, 0xc8, &args![]).u32();
        let samples = match e.mem.u32(local(LOCAL_18)) {
            2 => 1,
            4 => 2,
            8 => 3,
            _ => 0,
        };
        e.mem.set_u32(local(LOCAL_14), samples);
        if e.vcall(device, 0xb4, &args![]).u32() != 0 {
            let buffer = e.vcall(device, 0xb4, &args![]).u32();
            assign(e, depth_member, buffer);
        } else if e.mem.u32(local(LOCAL_14)) == 0 {
            let width = e.vcall(device, 0x8c, &args![0u32]).u32();
            let wanted = e.mem.u32(local(LOCAL_1C));
            e.mem
                .set_u32(local(LOCAL_18), if wanted > width { wanted } else { width });
            let height = e.vcall(device, 0x90, &args![0u32]).u32();
            let wanted = e.mem.u32(local(LOCAL_20));
            e.mem.set_u32(
                local(LOCAL_14),
                if wanted > height { wanted } else { height },
            );
            let surface = e.vcall(device, 0xb0, &args![0u32]).u32();
            let format = surface_format_word(e, surface);
            let width = e.mem.u32(local(LOCAL_18));
            let height = e.mem.u32(local(LOCAL_14));
            e.set_global(FLAG_011BF400, 0u32);
            let buffer = typed_call!(
                crate::nimain::FAMILY,
                0x00a9_fe90,
                crate::nimain::depth_stencil_buffer::create_from_format(
                    e,
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(renderer),
                    crate::word_as(format),
                    0
                )
            )
            .addr();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(depth_member),
                    crate::word_as(buffer)
                )
            );
            e.set_global(FLAG_011BF400, 1u32);
            let held = e.mem.u32(depth_member);
            e.vcall(device, 0xac, &args![held]);
        } else {
            let surface = e.vcall(device, 0xb0, &args![0u32]).u32();
            let format = surface_format_word(e, surface);
            let samples = e.mem.u32(local(LOCAL_14));
            e.set_global(FLAG_011BF400, 0u32);
            e.mem.set_u32(local(LOCAL_34), format);
            let height = e.vcall(device, 0x90, &args![0u32]).u32();
            let width = e.vcall(device, 0x8c, &args![0u32]).u32();
            let buffer = typed_call!(
                crate::nimain::FAMILY,
                0x00a9_fe90,
                crate::nimain::depth_stencil_buffer::create_from_format(
                    e,
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(renderer),
                    crate::word_as(format),
                    crate::word_as(samples)
                )
            )
            .addr();
            e.set_global(FLAG_011BF400, 1u32);
            e.vcall(device, 0xac, &args![buffer]);
            typed_call!(
                FAMILY,
                0x00b6_c2c0,
                crate::shader::texture_kinds::describe(
                    e,
                    crate::word_as(renderer),
                    4,
                    crate::word_as(local(LOCAL_2C)),
                    crate::word_as(local(LOCAL_30)),
                    crate::word_as(local(LOCAL_28)),
                    crate::word_as(local(LOCAL_14)),
                    crate::word_as(local(LOCAL_24)),
                    crate::word_as(local(LOCAL_18))
                )
            );
            let first = e.mem.u32(local(LOCAL_1C));
            let second = e.mem.u32(local(LOCAL_2C));
            let width = if first > second { first } else { second };
            let first = e.mem.u32(local(LOCAL_20));
            let second = e.mem.u32(local(LOCAL_30));
            let height = if first > second { first } else { second };
            let format = e.mem.u32(local(LOCAL_34));
            e.set_global(FLAG_011BF400, 0u32);
            let buffer = typed_call!(
                crate::nimain::FAMILY,
                0x00a9_fe90,
                crate::nimain::depth_stencil_buffer::create_from_format(
                    e,
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(renderer),
                    crate::word_as(format),
                    0
                )
            )
            .addr();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(depth_member),
                    crate::word_as(buffer)
                )
            );
            e.set_global(FLAG_011BF400, 1u32);
        }
    });
    let held = e.mem.u32(base.wrapping_add(0xac));
    if held != 0 {
        release_reference(e, held);
        e.mem.set_u32(base.wrapping_add(0xac), 0);
    }
    for list in 0..5u32 {
        let unused = base.wrapping_add(0xc * list);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_4d40,
            crate::scene_node::lists::remove_all(e, crate::word_as(unused))
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_4d40,
            crate::scene_node::lists::remove_all(e, crate::word_as(unused.wrapping_add(0x3c)))
        );
    }
    this
}

// Typed from 00b6e110
pub fn by_kind(
    e: &mut Engine,
    this: Ptr,
    renderer: u32,
    kind: u32,
    extra_flags: u32,
    must_be_zero: u32,
    last: u32,
) -> u32 {
    if must_be_zero != 0 {
        return 0;
    }
    let base = this.addr();

    e.with_stack(0x4c, |e, frame| {
        let frame = frame.addr();
        let argument_slot = |index: u32| frame + 0x34 + 4 * index;
        for (index, word) in [renderer, kind, extra_flags, must_be_zero, last]
            .iter()
            .enumerate()
        {
            e.mem
                .set_u32(argument_slot(u32::try_from(index).unwrap() + 1), *word);
        }

        let taken_case = match kind {
            0x2b => Some((0x0u32, 0x3cu32, 2u32)),
            0x11 => Some((0xc, 0x48, 1)),
            9 => Some((0x18, 0x54, 5)),
            0x16 => Some((0x24, 0x60, 3)),
            0x13 => Some((0x30, 0x6c, 0)),
            _ => None,
        };
        if let Some((free_list, used_list, slot)) = taken_case {
            if e.mem.u32(base + free_list + 8) != 0 {
                let head = e.mem.u32(base + free_list);
                let texture = e.mem.u32(head + 8);
                let temporary = argument_slot(4);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(temporary),
                        crate::word_as(texture)
                    )
                );
                typed_call!(
                    crate::scene_node::FAMILY,
                    0x00c1_b4a0,
                    crate::scene_node::pointer_list::add_head(
                        e,
                        crate::word_as(base + used_list),
                        crate::word_as(temporary)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(temporary))
                );
                let taken = if slot == 0 {
                    frame + 0x10
                } else {
                    argument_slot(slot)
                };
                typed_call!(
                    crate::lights::FAMILY,
                    0x00b9_e7c0,
                    crate::lights::scene_light::pop_head(
                        e,
                        crate::word_as(base + free_list),
                        crate::word_as(taken)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(taken))
                );
                return texture;
            }
        }
        let (width, height, format, word, flags) = (
            frame + 0x24,
            frame + 0x20,
            frame + 0x18,
            frame + 0x14,
            frame + 0x1c,
        );
        let slot = argument_slot(4);
        typed_call!(
            FAMILY,
            0x00b6_c2c0,
            crate::shader::texture_kinds::describe(
                e,
                crate::word_as(renderer),
                crate::word_as(kind),
                crate::word_as(width),
                crate::word_as(height),
                crate::word_as(format),
                crate::word_as(word),
                crate::word_as(flags),
                crate::word_as(slot)
            )
        );
        let made_flags = e.mem.u32(flags) | e.mem.u32(argument_slot(3));
        let words = [
            base,
            renderer,
            e.mem.u32(width),
            e.mem.u32(height),
            made_flags,
            e.mem.u32(format),
            e.mem.u32(word),
            kind,
            e.mem.u32(slot),
            0,
            e.mem.u32(argument_slot(5)),
        ];
        typed_call!(
            FAMILY,
            0x00b6_d5e0,
            super::texture_pool::borrow(
                e,
                Ptr::new(words[0]),
                Ptr::new(words[1]),
                words[2],
                words[3],
                words[4],
                words[5],
                words[6],
                words[7],
                words[8],
                words[9],
                words[10]
            )
        )
    })
}

// Typed from 00b6e450
pub fn warm_up(e: &mut Engine, this: Ptr, renderer: u32) {
    let base = this.addr();
    e.with_stack(0x18, |e, frame| {
        let slot = |offset: u32| frame.addr().wrapping_add(offset);
        let mut flags = 0u32;
        let mut borrowed = [0u32; 13];
        let mut count = 0usize;
        if e.global::<u8>(SETTING_011F941E) != 0 {
            for (size, format) in [
                (1u32, 0x24u32),
                (1, 0x24),
                (1, 0x24),
                (4, 0x26),
                (0x10, 0x26),
                (0x40, 0x26),
            ] {
                let main = e.global::<u32>(RENDERER_011F9508);
                borrowed[count] = typed_call!(
                    FAMILY,
                    0x00b6_d5e0,
                    crate::shader::texture_pool::borrow(
                        e,
                        crate::word_as(this),
                        crate::word_as(main),
                        crate::word_as(size),
                        crate::word_as(size),
                        crate::word_as(format),
                        0x71,
                        0,
                        0xffff_ffff,
                        0,
                        0,
                        0
                    )
                );
                count += 1;
            }
            let main = e.global::<u32>(RENDERER_011F9508);
            borrowed[count] = borrow_of_kind(
                e,
                this,
                main,
                2,
                [
                    slot(SLOT_14),
                    slot(SLOT_18),
                    slot(SLOT_20),
                    slot(SLOT_24),
                    slot(SLOT_28),
                    slot(SLOT_1C),
                ],
            );
            count += 1;
            let later_outs = [
                slot(SLOT_1C),
                slot(SLOT_24),
                slot(SLOT_28),
                slot(SLOT_18),
                slot(SLOT_20),
                slot(SLOT_14),
            ];
            for kind in [0u32, 4] {
                let main = e.global::<u32>(RENDERER_011F9508);
                borrowed[count] = borrow_of_kind(e, this, main, kind, later_outs);
                count += 1;
            }
            borrowed[count] =
                if e.global::<u8>(SETTING_011F941F) != 0 && e.global::<u8>(SETTING_011F9420) != 0 {
                    let main = e.global::<u32>(RENDERER_011F9508);
                    borrow_of_kind(e, this, main, 1, later_outs)
                } else {
                    0
                };
            count = 10;
        }
        let later_outs = [
            slot(SLOT_1C),
            slot(SLOT_24),
            slot(SLOT_28),
            slot(SLOT_18),
            slot(SLOT_20),
            slot(SLOT_14),
        ];
        for kind in [3u32, 6, 6] {
            let main = e.global::<u32>(RENDERER_011F9508);
            borrowed[count] = borrow_of_kind(e, this, main, kind, later_outs);
            count += 1;
        }
        for texture in borrowed.iter().take(count) {
            if *texture != 0 {
                typed_call!(
                    FAMILY,
                    0x00b6_da10,
                    crate::shader::texture_pool::give_back(
                        e,
                        crate::word_as(this),
                        crate::word_as(*texture)
                    )
                );
            }
        }

        let holder = e
            .mem
            .u32(e.global::<u32>(OBJECT_011F91AC).wrapping_add(0x318));
        let (source, kept) = if holder != 0 {
            (holder.wrapping_add(0x30), e.mem.u32(slot(SLOT_1C)))
        } else {
            e.mem.set_u32(slot(SLOT_1C), 0);
            flags = 1;
            (slot(SLOT_1C), 0)
        };
        let object = e.mem.u32(source);
        if flags & 1 != 0 {
            flags &= !1;
            if kept != 0 {
                release_reference(e, kept);
            }
        }
        let inner = e.mem.u32(object.wrapping_add(0x24));
        e.vcall(inner, 0x94, &args![]);

        for list in &LIST_KINDS_00B6E450 {
            let unused = base.wrapping_add(list.unused);
            let texture = if e.mem.u32(unused.wrapping_add(8)) == 0 {
                borrow_of_kind(e, this, renderer, list.kind, later_outs)
            } else {
                let head = e.mem.u32(unused);
                let texture = e.mem.u32(head.wrapping_add(8));
                e.mem.set_u32(slot(SLOT_14), texture);
                if texture != 0 {
                    e.call(
                        IMPORT_INTERLOCKED_INCREMENT,
                        &args![texture.wrapping_add(4)],
                    );
                }
                typed_call!(
                    crate::scene_node::FAMILY,
                    0x00c1_b4a0,
                    crate::scene_node::pointer_list::add_head(
                        e,
                        crate::word_as(unused.wrapping_add(0x3c)),
                        crate::word_as(slot(SLOT_14))
                    )
                );
                if texture != 0 {
                    release_reference(e, texture);
                }
                typed_call!(
                    crate::lights::FAMILY,
                    0x00b9_e7c0,
                    crate::lights::scene_light::pop_head(
                        e,
                        crate::word_as(unused),
                        crate::word_as(slot(SLOT_18))
                    )
                );
                let taken = e.mem.u32(slot(SLOT_18));
                if taken != 0 {
                    release_reference(e, taken);
                }
                texture
            };
            if texture == 0 {
                continue;
            }
            e.mem.set_u32(slot(SLOT_14), texture);
            e.call(
                IMPORT_INTERLOCKED_INCREMENT,
                &args![texture.wrapping_add(4)],
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00c1_b4a0,
                crate::scene_node::pointer_list::add_head(
                    e,
                    crate::word_as(unused),
                    crate::word_as(slot(SLOT_14))
                )
            );
            release_reference(e, texture);
            let flagged = flags & list.flag != 0;
            e.mem.set_u32(texture.wrapping_add(0x2c), list.kind);
            let owner = e.mem.u32(texture.wrapping_add(0x30));
            if flagged {
                if list.clears_flag {
                    flags &= !list.flag;
                }
                let temporary = e.mem.u32(slot(SLOT_14));
                if temporary != 0 {
                    release_reference(e, temporary);
                }
            }
            let inner = e.mem.u32(owner.wrapping_add(0x24));
            e.vcall(inner, 0x94, &args![]);
        }
    });
}

// Typed from 00b6ee70
pub fn resize(e: &mut Engine, this: Ptr, renderer: u32, count: u32) {
    let base = this.addr();
    let context = e.tls().wrapping_add(TLS_ALLOCATION_CONTEXT);
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, 0x20);
    if e.mem.u32(base.wrapping_add(0xa4)) != 0 {
        e.mem.set_u32(context, saved);
        return;
    }
    e.with_stack(0x24, |e, frame| {
        let frame = frame.addr();
        let renderer_slot = frame + FRAME_RENDERER;
        let count_slot = frame + FRAME_COUNT;
        let pointer = frame + FRAME_POINTER;
        e.mem.set_u32(renderer_slot, renderer);
        e.mem.set_u32(count_slot, count);
        let wanted = count.wrapping_add(1);
        let have = e.mem.u32(base.wrapping_add(0x98));
        if have > wanted {
            let mut left = have - wanted;
            loop {
                typed_call!(
                    crate::lights::FAMILY,
                    0x00b9_e850,
                    crate::lights::scene_light::pop_tail(
                        e,
                        crate::word_as(base.wrapping_add(0x90)),
                        crate::word_as(count_slot)
                    )
                );
                let texture = e.mem.u32(count_slot);
                let target = typed_call!(
                    crate::scene::FAMILY,
                    0x00b6_b260,
                    crate::scene::frame::render_target_group(e, crate::word_as(texture))
                );
                e.vcall(target, 0xac, &args![0u32]);
                let texture = e.mem.u32(count_slot);
                typed_call!(
                    FAMILY,
                    0x00b6_da10,
                    crate::shader::texture_pool::give_back(
                        e,
                        crate::word_as(this),
                        crate::word_as(texture)
                    )
                );
                let texture = e.mem.u32(count_slot);
                if texture != 0 {
                    release_reference(e, texture);
                }
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        } else if have < wanted {
            let mut left = wanted - have;
            loop {
                let texture = if e.mem.u32(base.wrapping_add(8)) != 0 {
                    let head = e.mem.u32(base);
                    let texture = e.mem.u32(head.wrapping_add(8));
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(count_slot),
                            crate::word_as(texture)
                        )
                    );
                    typed_call!(
                        crate::scene_node::FAMILY,
                        0x00c1_b4a0,
                        crate::scene_node::pointer_list::add_head(
                            e,
                            crate::word_as(base.wrapping_add(0x3c)),
                            crate::word_as(count_slot)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_cec0,
                        crate::dispatch::refs::release_held(e, crate::word_as(count_slot))
                    );
                    typed_call!(
                        crate::lights::FAMILY,
                        0x00b9_e7c0,
                        crate::lights::scene_light::pop_head(
                            e,
                            crate::word_as(base),
                            crate::word_as(renderer_slot)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_cec0,
                        crate::dispatch::refs::release_held(e, crate::word_as(renderer_slot))
                    );
                    texture
                } else {
                    let outs = FRAME_QUERY_OUTS.map(|offset| frame + offset);
                    borrow_of_kind(e, this, renderer, 0x2b, outs)
                };
                e.mem.set_u32(pointer, texture);
                if texture != 0 {
                    e.call(
                        IMPORT_INTERLOCKED_INCREMENT,
                        &args![texture.wrapping_add(4)],
                    );
                }
                let target = typed_call!(
                    crate::scene::FAMILY,
                    0x00b6_b260,
                    crate::scene::frame::render_target_group(e, crate::word_as(texture))
                );
                let word = e.mem.u32(base.wrapping_add(0xa8));
                e.vcall(target, 0xac, &args![word]);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_a310,
                    crate::cell_refs::lighting::list_add_tail(
                        e,
                        crate::word_as(base.wrapping_add(0x90)),
                        crate::word_as(pointer)
                    )
                );
                if texture != 0 {
                    release_reference(e, texture);
                }
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        }
    });
    e.mem.set_u32(context, saved);
}

// Typed from 00b6f0b0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0xc, |e, frame| {
        let frame = frame.addr();
        for (list, count, slot) in [(0x9cu32, 0xa4u32, frame), (0x90, 0x98, frame + 4)] {
            if e.mem.u32(base.wrapping_add(count)) == 0 {
                continue;
            }
            loop {
                typed_call!(
                    crate::lights::FAMILY,
                    0x00b9_e850,
                    crate::lights::scene_light::pop_tail(
                        e,
                        crate::word_as(base.wrapping_add(list)),
                        crate::word_as(slot)
                    )
                );
                let taken = e.mem.u32(slot);
                if taken != 0 {
                    release_reference(e, taken);
                }
                if e.mem.u32(base.wrapping_add(count)) == 0 {
                    break;
                }
            }
        }
        for list in [0x84u32, 0x78] {
            let list = base.wrapping_add(list);
            if e.mem.u32(list.wrapping_add(8)) == 0 {
                continue;
            }
            loop {
                remove_head_entry(e, list);
                if e.mem.u32(list.wrapping_add(8)) == 0 {
                    break;
                }
            }
        }
        if e.mem.u8(FLAG_011A2FE4) == 0 {
            let renderer = e.mem.u32(OBJECT_011F4748);
            typed_call!(FAMILY, 0x00b6_ee70, resize(e, this, renderer, 0));
        }
        let taken = frame + 8;
        for index in 0..5u32 {
            let list = base.wrapping_add(index * 0xc);
            if e.mem.u32(list.wrapping_add(8)) == 0 {
                continue;
            }
            loop {
                typed_call!(
                    crate::lights::FAMILY,
                    0x00b9_e7c0,
                    crate::lights::scene_light::pop_head(
                        e,
                        crate::word_as(list),
                        crate::word_as(taken)
                    )
                );
                let object = e.mem.u32(taken);
                if object != 0 {
                    release_reference(e, object);
                }
                if e.mem.u32(list.wrapping_add(8)) == 0 {
                    break;
                }
            }
        }
    });
    for offset in [0xa8u32, 0xac] {
        let member = base.wrapping_add(offset);
        let object = e.mem.u32(member);
        if object != 0 {
            release_reference(e, object);
            e.mem.set_u32(member, 0);
        }
    }
    for offset in [0xacu32, 0xa8] {
        let object = e.mem.u32(base.wrapping_add(offset));
        if object != 0 {
            release_reference(e, object);
        }
    }
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, crate::word_as(base.wrapping_add(0x9c)))
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, crate::word_as(base.wrapping_add(0x90)))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base.wrapping_add(0x84)))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base.wrapping_add(0x78)))
    );
    for array in [base.wrapping_add(0x3c), base] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(array),
                0xc,
                crate::word_as(5u32),
                crate::word_as(LIST_DESTRUCT_00B5C7C0)
            )
        );
    }
}

// Typed from 00b6f460
pub fn link(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ba_8a70,
        crate::shader::creators::link_object(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00b6f470
pub fn enabled(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00b6f480
pub fn update(e: &mut Engine, this: Ptr, mode: u32) {
    let value: u32 = if mode.wrapping_sub(3) != 0 { 3 } else { 0 };
    e.mem.set_u32(this.addr().wrapping_add(0x6c), value);
}
