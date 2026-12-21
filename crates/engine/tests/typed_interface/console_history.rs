use engine_core::{
    entry,
    typed::diff::{Case, Diff, Input},
    types::NiTPointerList,
    Engine, Ptr, Ret,
};
use engine_typed::interface::{console_history as history, INTERFACE};

fn history_list(e: &mut Engine, c: &Case) -> (u32, u32, u32) {
    let list = e.mem.alloc(12);
    let head = e.mem.alloc(16);
    let tail = e.mem.alloc(16);
    let fresh = e.mem.alloc(16);
    let text = e.mem.alloc(8);
    let mode = c.word(0);
    e.mem.set_u32(text, 0x00636261);
    e.mem.set_u32(head + 8, text);
    e.mem.set_u32(list, head);
    e.mem.set_u32(list + 4, head);
    e.mem.set_u32(list + 8, 1);
    if mode >= 2 {
        e.mem.set_u32(head, tail);
        e.mem.set_u32(tail + 4, head);
        e.mem.set_u32(list + 4, tail);
        e.mem.set_u32(list + 8, 2);
    }
    for addr in [
        0x0048_3710,
        0x0050_1c10,
        0x0049_fa20,
        0x0055_9a70,
        0x0040_37d0,
        0x0043_8390,
        0x0040_1030,
        0x0040_37b0,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: if mode == 0 { 0 } else { fresh },
        ..Ret::default()
    });
    e.register_double(0x0040_47f0, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], word);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    (list, head, text)
}

fn log_args(e: &mut Engine, c: &Case) -> Vec<u32> {
    let manager = e.mem.alloc(0x914);
    let text = e.mem.alloc(4);
    let mode = c.word(0);
    e.mem.set_u32(text, 0x00636261);
    e.mem
        .set_u8(manager + 0x810, if mode == 0 { 0 } else { 0x80 });
    e.map(0x010a_2000, 4096);
    e.mem.set_u32(0x010a_2488, 2);
    for addr in [
        0x0040_6d30,
        0x00b0_0260,
        0x00b0_0590,
        0x00af_f950,
        0x00af_fd10,
        0x00af_f240,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x00ec_6130, move |_, _| Ret {
        eax: if mode == 2 { 0 } else { 3 },
        ..Ret::default()
    });
    e.register_double(0x00af_f300, move |_, _| Ret {
        eax: if mode == 3 { 0x100 } else { 0x101 },
        ..Ret::default()
    });
    vec![manager, if mode == 1 { 0 } else { text }]
}

trait HistoryCases {
    fn history_case(self) -> Diff;
}
impl HistoryCases for Diff {
    fn history_case(self) -> Diff {
        self.family_with_doubles(&INTERFACE)
            .goes_by_address(&[
                0x0040_6d30,
                0x00ec_6130,
                0x00b0_0260,
                0x00b0_0590,
                0x00af_f950,
                0x00af_fd10,
                0x00af_f240,
                0x0048_3710,
                0x0050_1c10,
                0x0049_fa20,
                0x0040_47f0,
                0x0040_37d0,
                0x0043_8390,
                0x0040_1000,
                0x0040_1030,
                0x0040_37b0,
            ])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    }
}
#[test]
fn set_log_path_diff() {
    Diff::new(entry!(0x0071_dd50, history::set_log_path(Ptr, Ptr)))
        .history_case()
        .setup(log_args)
        .run()
        .assert_same();
}

#[test]
fn append_line_diff() {
    Diff::new(entry!(0x0071_dd90, history::append_line(Ptr, Ptr)))
        .history_case()
        .setup(log_args)
        .run()
        .assert_same();
}

#[test]
fn destroy_list_diff() {
    Diff::new(entry!(
        0x0071_dec0,
        history::destroy_list(Ptr<NiTPointerList>)
    ))
    .history_case()
    .setup(|e, c| {
        let (list, _, _) = history_list(e, c);
        if c.word(0) == 0 {
            e.mem.set_u32(list, 0);
        }
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn push_front_diff() {
    Diff::new(entry!(
        0x0071_df20,
        history::push_front(Ptr<NiTPointerList>, Ptr)
    ))
    .history_case()
    .setup(|e, c| {
        let (list, _, text) = history_list(e, c);
        vec![list, text]
    })
    .run()
    .assert_same();
}

#[test]
fn push_back_diff() {
    Diff::new(entry!(
        0x0071_df60,
        history::push_back(Ptr<NiTPointerList>, Ptr)
    ))
    .history_case()
    .setup(|e, c| {
        let (list, _, text) = history_list(e, c);
        vec![list, text]
    })
    .run()
    .assert_same();
}

#[test]
fn pop_front_diff() {
    Diff::new(entry!(
        0x0071_dfa0,
        history::pop_front(Ptr<NiTPointerList>, Ptr) -> Ptr
    ))
    .history_case()
    .setup(|e, c| {
        let (list, _, _) = history_list(e, c);
        vec![list, e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_diff() {
    Diff::new(entry!(0x0071_e070, history::clear(Ptr<NiTPointerList>)))
        .history_case()
        .setup(|e, c| {
            let (list, _, _) = history_list(e, c);
            if c.word(0) == 0 {
                e.mem.set_u32(list, 0);
            }
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_node_diff() {
    Diff::new(entry!(
        0x0071_e0d0,
        history::allocate_node(Ptr<NiTPointerList>) -> Ptr
    ))
    .history_case()
    .setup(|e, c| {
        let (list, _, _) = history_list(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn release_node_diff() {
    Diff::new(entry!(
        0x0071_e0f0,
        history::release_node(Ptr<NiTPointerList>, Ptr)
    ))
    .history_case()
    .setup(|e, c| {
        let (list, head, _) = history_list(e, c);
        vec![list, head]
    })
    .run()
    .assert_same();
}

#[test]
fn allocate_diff() {
    Diff::new(entry!(0x0071_e120, history::allocate(Ptr) -> Ptr))
        .history_case()
        .setup(|e, c| {
            let (list, _, _) = history_list(e, c);
            vec![list + 8]
        })
        .run()
        .assert_same();
}

#[test]
fn release_diff() {
    Diff::new(entry!(0x0071_e1a0, history::release(Ptr, Ptr)))
        .history_case()
        .setup(|e, c| {
            let (list, head, _) = history_list(e, c);
            vec![list + 8, if c.word(0) == 0 { 0 } else { head }]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_node_diff() {
    Diff::new(entry!(0x0071_e1e0, history::construct_node(Ptr) -> Ptr))
        .history_case()
        .setup(|e, c| {
            let (_, head, _) = history_list(e, c);
            vec![head]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_node_diff() {
    Diff::new(entry!(0x0071_e200, history::delete_node(Ptr, u32) -> Ptr))
        .history_case()
        .setup(|e, c| {
            let (_, head, _) = history_list(e, c);
            vec![head, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_string_diff() {
    Diff::new(entry!(0x0071_e230, history::construct_string(Ptr) -> Ptr))
        .history_case()
        .setup(|e, c| {
            let (_, head, _) = history_list(e, c);
            vec![head]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_node_diff() {
    Diff::new(entry!(0x0071_e250, history::destroy_node(Ptr)))
        .history_case()
        .setup(|e, c| {
            let (_, head, _) = history_list(e, c);
            vec![head]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_string_diff() {
    Diff::new(entry!(0x0071_e270, history::destroy_string(Ptr)))
        .history_case()
        .setup(|e, c| {
            let (_, head, _) = history_list(e, c);
            vec![head]
        })
        .run()
        .assert_same();
}
