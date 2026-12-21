//! Collision attachment and traversal of scene nodes.
use crate::{dispatch, distant_terrain, scene};
use engine_core::{prelude::*, typed::leaf};

// Typed from 0062bc90
pub fn set_collision(e: &mut Engine, node: Ptr, collision: Ptr) {
    let slot = node.byte_add(0x1c);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, slot, collision)
    );
    let stored = |e: &mut Engine| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    if stored(e) != 0 {
        let object = stored(e);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object)) != node.addr() {
            let target = stored(e);
            e.vcall(target, 0x8c, &args![node]);
        }
    }
}

fn visit_children(e: &mut Engine, node: Ptr, mut visit: impl FnMut(&mut Engine, Ptr)) {
    // The virtual result is a predicate. The array belongs to the original node.
    if e.vcall(node.addr(), 12, &[]).u32() == 0 {
        return;
    }
    let mut index = 0;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0043_b480,
            dispatch::scene::child_count(e, node.cast())
        ))
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, node.cast(), index)
        );
        visit(e, child);
        index += 1;
    }
}

// Typed from 0062bc10
pub fn remove_havok(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    if typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, node)
    ) != 0
    {
        typed_call!(super::FAMILY,0x0062_bc90,set_collision(e,node,Ptr::NULL);inline);
    }
    visit_children(e, node, |e, child| {
        typed_call!(super::FAMILY,0x0062_bc10,remove_havok(e,child);inline);
    });
}

fn add_count(e: &mut Engine, object: u32, slot: u32, counter: Ptr) {
    let count = e.vcall(object, slot, &[]).u32();
    let total = e.mem.u32(counter.addr()).wrapping_add(count);
    e.mem.set_u32(counter.addr(), total);
}

fn count_shape(e: &mut Engine, object: u32, first: Ptr, second: Ptr) {
    let kind = |e: &mut Engine| {
        typed_call!(
            dispatch::FAMILY,
            0x0043_b230,
            dispatch::scene::first_controller(e, Ptr::new(object))
        )
        .addr()
    };
    if kind(e) == 0x17 {
        add_count(e, object + 16, 4, second);
    } else if kind(e) == 6 {
        add_count(e, object, 0x2c, first);
    } else if kind(e) == 10 {
        let inner = typed_call!(super::FAMILY,0x0062_be70,super::shape::inner_shape(e,Ptr::new(object));inline);
        if inner != 0 {
            add_count(e, inner + 16, 4, second);
        }
    }
}

// Typed from 0062bd00
pub fn inspect_havok(e: &mut Engine, node: Ptr, first: Ptr, second: Ptr) {
    if node.is_null() {
        return;
    }
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0043_b610,
        dispatch::scene::collision_object(e, node.cast())
    );
    if !collision.is_null() {
        let body = typed_call!(
            distant_terrain::FAMILY,
            0x006f_a820,
            distant_terrain::runs::held_at_10(e, collision)
        );
        if body != 0 {
            let holder = typed_call!(
                scene::FAMILY,
                0x004a_e6a0,
                scene::containers::proxy_list_count(e, Ptr::new(body))
            );
            if holder != 0 {
                let object = typed_call!(
                    dispatch::FAMILY,
                    0x0062_0b80,
                    dispatch::scene::word_8(e, holder)
                );
                if object != 0 {
                    count_shape(e, object, first, second);
                }
            }
        }
    }
    visit_children(e, node, |e, child| {
        typed_call!(super::FAMILY,0x0062_bd00,inspect_havok(e,child,first,second);inline);
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_bc10, remove_havok(Ptr)),
        entry!(0x0062_bc90, set_collision(Ptr, Ptr)),
        entry!(0x0062_bd00, inspect_havok(Ptr, Ptr, Ptr)),
    ]
}
