use engine_core::prelude::*;
pub type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;
pub fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
    let log = log.clone();
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        eax.into_ret()
    });
}

pub fn copy_fields_input(e: &mut Engine) -> Vec<u32> {
    let from = e.mem.alloc(0x100);
    let to = e.mem.alloc(0x100);
    e.mem.set_u16(from + 0x60, 37);
    for i in 0..4 {
        e.mem.set_u32(from + 0xc4 + i * 4, i + 4);
    }
    vec![from, to, e.mem.alloc(0x100)]
}
