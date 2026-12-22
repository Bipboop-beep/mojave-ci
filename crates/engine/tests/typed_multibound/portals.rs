use super::configure::Configure;
use super::{object, ret, set_slot};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::multibound::{portals, MULTIBOUND};
fn portal(diff: Diff) -> Diff {
    diff.family(&MULTIBOUND).goes_by_address(&[0x00c3_35d0])
}
fn set(e: &mut Engine, p: u32, v: u32) {
    e.mem.set_u32(p, v);
}
fn counted(e: &mut Engine, count: u32) -> u32 {
    let p = object(e, 0x40, 0);
    set_slot(e, p, 4, 0x0310_0100);
    e.register(0x0310_0100, |e, a| {
        set(e, a[0] + 8, 0xdead);
        ret(0)
    });
    set(e, p + 4, count);
    set(e, p + 0x30, 0x803);
    p
}
fn counters(e: &mut Engine) {
    for (addr, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(addr, move |e, a| {
            let next = e.mem.u32(a[0]).wrapping_add(delta);
            set(e, a[0], next);
            ret(next)
        });
    }
    for addr in [0x00fd_f05c, 0x00fd_f100] {
        e.register(addr, |_, _| ret(0));
    }
    e.register(0x0066_b0d0, |e, a| {
        set(e, a[0], a[1]);
        ret(a[0])
    });
    e.register(0x006e_5cc0, |e, a| {
        let v = e.mem.u32(a[1]);
        set(e, a[0], v);
        ret(a[0])
    });
    e.register(0x0045_cee0, |e, a| {
        set(e, a[1] + 8, 0xfeed);
        ret(0)
    });
}
fn link(e: &mut Engine, list: u32, node: u32) {
    let tail = e.mem.u32(list + 4);
    set(e, node + 4, tail);
    if tail == 0 {
        set(e, list, node);
    } else {
        set(e, tail, node);
    }
    set(e, list + 4, node);
    let n = e.mem.u32(list + 8);
    set(e, list + 8, n + 1);
}
fn push(e: &mut Engine, list: u32, value: u32) -> u32 {
    let node = e.mem.alloc(12);
    set(e, node + 8, value);
    link(e, list, node);
    node
}
fn queue(e: &mut Engine, n: u32) -> (u32, u32, u32) {
    counters(e);
    let list = e.mem.alloc(12);
    let pos = e.mem.alloc(4);
    let mut nodes = Vec::new();
    for i in 0..n {
        let p = if i == 1 { 0 } else { counted(e, 1) };
        nodes.push(push(e, list, p));
    }
    set(e, pos, nodes[0]);
    (list, pos, e.mem.alloc(4))
}
#[test]
fn list_ownership() {
    Diff::new(entry!(0x00c5_c160, portals::take_head(Ptr, u32) -> u32))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cee0])
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, c| {
            let (list, _, out) = queue(e, c.word(0));
            vec![list, out]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_c290, portals::take_tail(Ptr, u32) -> u32))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cee0])
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, c| {
            let (list, _, out) = queue(e, c.word(0));
            vec![list, out]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_bfb0, portals::take_at(Ptr, u32, u32) -> u32))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cee0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let (list, pos, out) = queue(e, 3);
            let mut node = e.mem.u32(list);
            for _ in 0..c.word(0) {
                node = e.mem.u32(node);
            }
            set(e, pos, node);
            vec![list, out, pos]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_bda0, portals::take_room(Ptr, u32, u32) -> u32))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cee0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let (list, arg, out) = queue(e, 3);
            let value = match c.word(0) {
                0 => 0,
                1 => e.mem.u32(e.mem.u32(list) + 8),
                2 => e.mem.u32(e.mem.u32(list + 4) + 8),
                _ => counted(e, 1),
            };
            set(e, arg, value);
            vec![list, out, arg]
        })
        .run()
        .assert_same();
}
fn graph(e: &mut Engine, mode: u32) -> (u32, u32) {
    counters(e);
    let graph = e.mem.alloc(0x78);
    let node = counted(e, 2);
    let other = counted(e, 1);
    e.register(0x0043_a010, |e, _| ret(e.mem.alloc(12)));
    for addr in [0x0055_9a70, 0x00b5_a9a0] {
        e.register(addr, |e, a| {
            link(e, a[0], a[1]);
            ret(0)
        });
    }
    for addr in [0x00c3_a250, 0x0057_c730] {
        e.register(addr, |e, a| {
            let v = e.mem.u32(a[1]);
            set(e, a[0], v);
            ret(v)
        });
    }
    e.register(0x00a5_a310, |e, a| {
        let v = e.mem.u32(a[1]);
        push(e, a[0], v);
        ret(0)
    });
    for addr in [0x00e7_4d40, 0x004a_4650, 0x004e_d900, 0x00b7_1300] {
        e.register(addr, |e, a| {
            e.mem.write(a[0], &[0; 12]);
            ret(0)
        });
    }
    for addr in [0x004d_ffa0, 0x0087_d480, 0x0066_7120] {
        e.register(addr, |e, a| {
            set(e, a[0] + 8, 0);
            ret(0)
        });
    }
    e.register(0x00a5_eb20, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        let value = e.mem.u32(a[1]);
        set(e, base + 4, value);
        ret(1)
    });
    e.register(0x006c_61b0, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        let value = e.mem.u32(a[1]);
        set(e, base + 12, value);
        set(e, a[0] + 8, 4);
        ret(3)
    });
    e.register(0x0082_28f0, |e, a| {
        set(e, a[0], 0);
        ret(a[0])
    });
    e.register(0x0042_fb60, |e, a| {
        for i in 0..a[3] {
            let v = e.mem.u32(a[2] + 4 * i);
            set(e, a[1] + 4 * i, v);
        }
        ret(0)
    });
    let visible = e.mem.alloc(16);
    let unbound = e.mem.alloc(16);
    set(e, graph + 0x40, visible);
    set(e, graph + 0x6c, unbound);
    for base in [visible, unbound] {
        set(e, base, other);
        set(e, base + 8, node);
    }
    e.mem.set_u16(graph + 0x46, 3);
    e.mem.set_u16(graph + 0x48, 2);
    set(e, graph + 0x70, 3);
    for offset in [0x20, 0x50, 0x5c] {
        let list = graph + offset;
        if mode != 0 {
            push(e, list, other);
            push(e, list, 0);
        }
        if mode >= 2 {
            push(e, list, node);
        }
        if mode == 3 {
            push(e, list, node);
        }
    }
    (
        graph,
        match mode {
            0 => 0,
            1 => counted(e, 0),
            _ => node,
        },
    )
}
#[test]
fn graph_membership() {
    Diff::new(entry!(0x00c5_ae70, portals::add_occluder(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x0043_a010])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .goes_by_address(&[0x0055_9a70])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b140, portals::add_portal(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x0043_a010])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .goes_by_address(&[0x0055_9a70])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_aec0, portals::remove_occluder(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x00c3_a250])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b190, portals::remove_portal(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x0057_c730])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_aef0, portals::add_room(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x00a5_a310])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b060, portals::remove_room(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cee0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b1c0, portals::queue_attach(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[
            0x0043_a010,
            0x006e_5cc0,
            0x00b5_a9a0,
            0x0066_b0d0,
            0x0045_cee0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b370, portals::queue_detach(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[
            0x0043_a010,
            0x006e_5cc0,
            0x00b5_a9a0,
            0x0066_b0d0,
            0x0045_cee0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b5f0, portals::attach(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x00a5_eb20])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b740, portals::detach(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x006e_5cc0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b9a0, portals::add_unbound(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x006c_61b0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_ba50, portals::remove_unbound(Ptr, u32)))
        .with(portal)
        .goes_by_address(&[0x0082_28f0, 0x0042_fb60])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(graph_case)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b4d0, portals::reset_visible(Ptr)))
        .with(portal)
        .goes_by_address(&[0x004d_ffa0])
        .setup(|e, _| vec![graph(e, 1).0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_b8d0, portals::drain_queues(Ptr)))
        .with(portal)
        .goes_by_address(&[0x00a5_eb20, 0x006e_5cc0, 0x00e7_4d40])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![graph(e, c.word(0)).0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_bb60, portals::take_visible(Ptr, Ptr, u32) -> Ptr))
        .with(portal)
        .goes_by_address(&[0x006e_5cc0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![graph(e, 1).0 + 0x3c, e.mem.alloc(4), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_bef0, portals::remove_range(Ptr, u32, u32)))
        .with(portal)
        .goes_by_address(&[0x0082_28f0, 0x0042_fb60])
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![graph(e, 1).0 + 0x68, c.word(0), c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_ac00, portals::destroy_graph(Ptr)))
        .with(portal)
        .goes_by_address(&[
            0x00b7_1300,
            0x004a_4650,
            0x004d_ffa0,
            0x0066_b0d0,
            0x0087_d480,
            0x00e7_4d40,
            0x0066_7120,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = graph(e, 2).0;
            e.map(0x011f_4400, 4);
            set(e, 0x011f_4400, 1);
            if c.word(0) == 0 {
                set(e, p + 0x40, 0);
            }
            vec![p]
        })
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();
}
fn graph_case(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let (p, node) = graph(e, c.word(0));
    vec![p, node]
}
fn shared(e: &mut Engine, mode: u32) -> u32 {
    counters(e);
    let p = e.mem.alloc(0x108);
    set(e, p + 0x30, 0x41);
    set(e, p + 0xc0, 0x6543);
    for addr in [0x00aa_13e0, 0x00aa_3e40] {
        e.register_double(addr, move |e, a| {
            if mode == 0 {
                ret(0)
            } else {
                ret(e.mem.alloc(*a.last().unwrap()))
            }
        });
    }
    for addr in [
        0x00c3_35d0,
        0x00a5_ecb0,
        0x00c4_7660,
        0x00c4_7770,
        0x00b5_af80,
        0x00a5_e930,
        0x00aa_4060,
        0x00c4_9850,
        0x00c4_f6c0,
        0x00c4_f420,
    ] {
        e.register(addr, |_, a| ret(a[0]));
    }
    e.register(0x00a5_9e00, |e, a| {
        let f = e.mem.u32(a[1] + 0xc0);
        set(e, a[0], f);
        ret(0)
    });
    if mode != 0 {
        let f = e.mem.alloc(0xa4);
        set(e, p + 0xac, f);
    }
    p
}
fn side(e: &mut Engine, mode: u32) -> u32 {
    let p = e.mem.alloc(0xb0);
    let b = e.mem.alloc(16);
    let shape = e.mem.alloc(12);
    if mode != 0 {
        set(e, p + 0xac, b);
    }
    if mode >= 2 {
        set(e, b + 12, shape);
        set(e, shape + 8, mode - 1);
    }
    p
}
#[test]
fn portal_visibility() {
    Diff::new(entry!(0x00c4_f390, portals::clone_portal(Ptr, Ptr) -> Ptr))
        .with(portal)
        .goes_by_address(&[0x00aa_13e0, 0x00c4_f420, 0x0066_b0d0])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![shared(e, c.word(0)), 0x5555])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f460, portals::new_shared(Ptr, u32) -> Ptr))
        .with(portal)
        .goes_by_address(&[0x00a5_ecb0, 0x00c4_7660])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![shared(e, c.word(0)), 0xaaaa])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f550, portals::destroy_shared(Ptr)))
        .with(portal)
        .goes_by_address(&[0x00c4_7770, 0x00b5_af80, 0x00a5_e930])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![shared(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f620, portals::clone_shared(Ptr, Ptr) -> Ptr))
        .with(portal)
        .goes_by_address(&[0x00aa_13e0, 0x00c4_f6c0, 0x00a5_ecb0, 0x00c4_7660])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![shared(e, c.word(0)), 0x9999])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f8e0, portals::construct(Ptr) -> Ptr))
        .with(portal)
        .goes_by_address(&[0x0066_b0d0])
        .setup(|e, _| vec![shared(e, 1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f860, portals::bound_kind(Ptr) -> u32))
        .with(portal)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![side(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f7b0, portals::either_side(Ptr) -> u32))
        .with(portal)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let p = e.mem.alloc(0x108);
            for (i, off) in [0xfc, 0x100].into_iter().enumerate() {
                if c.word(i) != 0 {
                    let s = side(e, c.word(i));
                    set(e, p + off, s);
                }
            }
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_f6d0, portals::cull_children(Ptr, Ptr)))
        .with(portal)
        .goes_by_address(&[0x00a5_9e00])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let p = shared(e, c.word(0));
            let children = e.mem.alloc(12);
            let culler = e.mem.alloc(0xc4);
            set(e, culler + 0xc0, 0x5566);
            set(e, p + 0xa0, children);
            set(e, children, p + 8);
            set(e, children + 8, p + 12);
            e.mem.set_u16(p + 0xa6, 3);
            e.mem.set_u16(p + 0xa8, c.word(1) as u16);
            vec![p, culler]
        })
        .goes_by_address(&[0x00c4_9850])
        .run()
        .assert_same();
}
fn query(e: &mut Engine, state: u32) -> u32 {
    e.map(0x0120_30a4, 1);
    e.mem.set_u8(0x0120_30a4, state as u8);
    let p = e.mem.alloc(4);
    let q = object(e, 12, 0);
    set(e, p, q);
    for slot in [8, 0x18, 0x1c, 0x1d8] {
        let addr = 0x0311_0100 + slot;
        set_slot(e, q, slot, addr);
        e.register_double(addr, move |e, a| {
            if slot == 0x1c {
                set(e, a[1], 0x1234);
            }
            if slot == 0x1d8 {
                set(e, a[2], q);
            }
            ret(state)
        });
    }
    p
}
#[test]
fn hardware_queries() {
    Diff::new(entry!(0x00c4_ecf0, portals::new_query(Ptr) -> Ptr))
        .with(portal)
        .setup(|e, _| {
            let p = query(e, 0);
            let r = e.mem.alloc(0x28c);
            e.map(0x011f_4748, 4);
            set(e, 0x011f_4748, r);
            let device = e.mem.u32(p);
            set(e, r + 0x288, device);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_ed40, portals::release_query(Ptr)))
        .with(portal)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = query(e, 0);
            if c.word(0) == 0 {
                set(e, p, 0);
            }
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_ed70, portals::begin_query(Ptr) -> bool))
        .with(portal)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![query(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_edb0, portals::end_query(Ptr)))
        .with(portal)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![query(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_edf0, portals::query_status(Ptr, Ptr, u8) -> u8))
        .with(portal)
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(|e, c| vec![query(e, c.word(0)), e.mem.alloc(4), c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_ee40, portals::query_ready(Ptr, Ptr, u8) -> bool))
        .with(portal)
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1, 0x100, 0x101])])
        .setup(|e, c| vec![query(e, c.word(0)), e.mem.alloc(4), c.word(1)])
        .run()
        .assert_same();
}
