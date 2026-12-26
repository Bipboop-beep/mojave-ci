use super::*;

#[test]
fn shake_uses_cached_origin_and_resets_the_one_frame_amount() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(hud.addr() + 4, 0x5000);
    e.mem.set_f32(hud.addr() + 0x274, 0.5);
    e.mem.set_u32(0x011d_9e9c, 3);
    e.mem.set_u8(0x011d_9e91, 0);
    e.mem.set_f32(0x011d_9e98, 100.0);
    e.mem.set_f32(0x011d_9e94, 200.0);
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let captured = writes.clone();
    e.register_double(0x004a_4240, |_, words| {
        assert!(words.is_empty());
        Ret {
            st0: 6.0,
            ..Ret::default()
        }
    });
    e.register_double(0x0041_69a0, |e, words| {
        assert_eq!(words[0], 6.0_f32.to_bits());
        assert_eq!(words.len(), 3);
        assert_ne!(words[1], words[2]);
        e.mem.set_f32(words[1], 2.0);
        e.mem.set_f32(words[2], -4.0);
        e.mem.set_f64(0x0101_2060, 0.5);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        captured.borrow_mut().push(words.to_vec());
        Ret::default()
    });

    fn_0077f700(&mut e, hud);
    assert_eq!(
        &*writes.borrow(),
        &[
            vec![0x5000, 0xfa1, 101.0_f32.to_bits(), 1],
            vec![0x5000, 0xfa2, 198.0_f32.to_bits(), 1]
        ]
    );
    assert_eq!(e.mem.f32(hud.addr() + 0x274), 0.0);
    assert_eq!(e.mem.u8(0x011d_9e91), 0);

    writes.borrow_mut().clear();
    fn_0077f700(&mut e, hud);
    assert!(writes.borrow().is_empty());
    assert_eq!(e.mem.u8(0x011d_9e91), 0);
}

#[test]
fn shake_reloads_lazy_flags_root_tile_and_final_amount_after_callbacks() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    let hud = e.new_object::<HUDMainMenu>();
    let first_root = 0x5100;
    let second_root = 0x5200;
    e.mem.set_u32(hud.addr() + 4, first_root);
    e.mem.set_u32(0x011d_9e9c, 0);
    e.mem.set_u8(0x011d_9e91, 1);
    e.mem.set_f32(hud.addr() + 0x274, 0.0);
    let traits = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let observed_traits = traits.clone();
    e.register_double(0x00a0_11b0, move |e, words| {
        observed_traits.borrow_mut().push(words.to_vec());
        match words {
            [tile, 0xfa1] if *tile == first_root => {
                e.mem.set_u32(0x011d_9e9c, 0);
                e.mem.set_u32(hud.addr() + 4, second_root);
                Ret {
                    st0: 10.0,
                    ..Ret::default()
                }
            }
            [tile, 0xfa2] if *tile == second_root => Ret {
                st0: 20.0,
                ..Ret::default()
            },
            args => panic!("unexpected shake trait getter args: {args:?}"),
        }
    });
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let observed_writes = writes.clone();
    e.register_double(0x00a0_12d0, move |e, words| {
        let mut captured = observed_writes.borrow_mut();
        captured.push(words.to_vec());
        if captured.len() == 1 {
            e.mem.set_f32(hud.addr() + 0x274, 1.0);
        }
        Ret::default()
    });

    fn_0077f700(&mut e, hud);

    assert_eq!(
        &*traits.borrow(),
        &[vec![first_root, 0xfa1], vec![second_root, 0xfa2]]
    );
    assert_eq!(
        &*writes.borrow(),
        &[
            vec![second_root, 0xfa1, 10.0_f32.to_bits(), 1],
            vec![second_root, 0xfa2, 20.0_f32.to_bits(), 1],
        ]
    );
    assert_eq!(e.mem.u8(0x011d_9e91), 1);
    assert_eq!(e.mem.f32(hud.addr() + 0x274), 0.0);
    assert_eq!(e.mem.u32(0x011d_9e9c), 2);
}
