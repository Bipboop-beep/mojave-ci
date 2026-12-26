use super::*;

#[test]
fn hud_destructor_clears_global_and_releases_owned_containers() {
    let (mut e, menu) = destructor_engine();
    e.call_log = Some(vec![]);
    fn_0076be30(&mut e, menu);
    assert_eq!(e.mem.u32(menu.addr()), 0x0107_2df4);
    assert_eq!(e.mem.u32(0x011d_96c0), 0);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0046_ffb0)
            .count(),
        4
    );
    assert_eq!(calls.last().unwrap().0, 0x00a1_c520);
}

#[test]
fn scalar_deleting_destructor_frees_only_when_flag_is_set() {
    let (mut e, menu) = destructor_engine();
    e.register_double(0x0040_1030, move |_, words| {
        assert_eq!(words, &[menu.addr()]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    assert_eq!(
        hud_main_menu_scalar_deleting_destructor(&mut e, menu, 1),
        menu
    );
    assert_eq!(e.call_log.as_ref().unwrap().last().unwrap().0, 0x0040_1030);
    let (mut retained, retained_menu) = destructor_engine();
    retained.call_log = Some(vec![]);
    assert_eq!(
        hud_main_menu_scalar_deleting_destructor(&mut retained, retained_menu, 0),
        retained_menu
    );
    assert!(!retained
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .any(|(address, _)| *address == 0x0040_1030));
}

#[test]
fn helper_constructor_sets_vtable_and_forwards_zero_arguments() {
    let mut e = Engine::new();
    let object = e.mem.alloc(4);
    e.register_double(0x006b_3eb0, move |_, words| {
        assert_eq!(words, &[object, 0, 0]);
        Ret::default()
    });
    let result = fn_0077f970(&mut e, Ptr::new(object));
    assert_eq!(result.addr(), object);
    assert_eq!(e.mem.u32(object), 0x0107_38cc);
}

#[test]
fn helper_mode_destructor_sets_vtable_and_forwards_mode_one() {
    let mut e = Engine::new();
    let object = e.mem.alloc(4);
    e.register_double(0x0084_54f0, move |_, words| {
        assert_eq!(words, &[object, 1]);
        Ret::default()
    });
    fn_0077f9a0(&mut e, Ptr::new(object));
    assert_eq!(e.mem.u32(object), 0x0107_38cc);
}

#[test]
fn helper_scalar_destructor_clears_before_conditional_free() {
    let mut e = Engine::new();
    let object = e.mem.alloc(4);
    let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let clear_calls = calls.clone();
    e.register_double(0x0084_54f0, move |_, words| {
        clear_calls.borrow_mut().push((0x0084_54f0, words.to_vec()));
        Ret::default()
    });
    let free_calls = calls.clone();
    e.register_double(0x0040_1030, move |_, words| {
        free_calls.borrow_mut().push((0x0040_1030, words.to_vec()));
        Ret::default()
    });

    assert_eq!(fn_0077f9d0(&mut e, Ptr::new(object), 2).addr(), object);
    assert_eq!(&*calls.borrow(), &[(0x0084_54f0, vec![object, 1])]);
    calls.borrow_mut().clear();

    assert_eq!(fn_0077f9d0(&mut e, Ptr::new(object), 3).addr(), object);
    assert_eq!(
        &*calls.borrow(),
        &[(0x0084_54f0, vec![object, 1]), (0x0040_1030, vec![object]),]
    );
}
