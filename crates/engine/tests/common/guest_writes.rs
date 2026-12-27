//! Compare intermediate stores, including locals outside the ordinary Diff's memory digest.
use engine_core::{typed::Family, Engine, Ret};

#[allow(dead_code)] // Some test programs need no doubles.
pub fn answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

pub fn compare(
    family: &Family,
    address: u32,
    prepare: impl Fn(&mut Engine) -> (Vec<u32>, u32, u32),
) {
    let run = |typed: bool| {
        let mut e = Engine::new_untyped_for_test();
        if typed {
            let (_, function) = (family.funcs)()
                .into_iter()
                .find(|(at, _)| *at == address)
                .unwrap();
            e.register(address, function);
        }
        let (args, start, size) = prepare(&mut e);
        e.mem.watch(start, size, false);
        e.call(address, &args);
        e.mem.take_watch_hits()
    };
    let expected = run(false);
    assert!(
        !expected.is_empty(),
        "translation never changed the watched bytes"
    );
    assert_eq!(run(true), expected);
}
