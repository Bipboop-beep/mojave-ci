use super::*;

mod accessors;
mod actions;
mod camera;
mod compass;
mod creation;
mod experience;
mod fades;
mod hotkeys;
mod idle;
mod indicators;
mod lifecycle;
mod messages;
mod meters;
mod quest_popups;
mod quests;
mod references;
mod reminders;
mod shake;
mod status;

fn destructor_engine() -> (Engine, Ptr<HUDMainMenu>) {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let audio = e.mem.alloc(4);
    let table = e.mem.alloc(0xec);
    e.mem.set_u32(audio, table);
    e.mem.set_u32(table + 0xe8, 0x0f00_0030);
    let empty_list_item = e.mem.alloc(4);
    e.register_double(0x0072_6070, |_, _| Ret::default());
    e.register_double(0x0045_0b80, move |_, _| Ret {
        eax: audio,
        ..Ret::default()
    });
    e.register_double(0x0055_9450, |_, _| Ret::default());
    e.register_double(0x0f00_0030, |_, _| Ret::default());
    e.register_double(0x0066_b0d0, |_, _| Ret::default());
    e.register_double(0x0068_15c0, move |_, _| Ret {
        eax: empty_list_item,
        ..Ret::default()
    });
    for address in [
        0x0046_ffb0,
        0x0070_1520,
        0x0048_3710,
        0x0084_54f0,
        0x00a1_c520,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    (e, menu)
}

fn meter_engine() -> (Engine, Ptr) {
    let mut e = Engine::new();
    e.map(0x0101_2000, 0x1000);
    e.map(0x011d_9000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_u32(0x011d_96c0, 1);
    e.mem.set_u32(0x011d_9c18, 7);
    e.mem.set_u32(0x011d_9c14, 0x101);
    e.mem.set_u32(0x011d_9c10, 0x102);
    e.mem.set_u32(0x011d_9c0c, 0x103);
    e.register_double(0x00ec_62c0, |_, words| {
        let bits = u64::from(words[0]) | (u64::from(words[1]) << 32);
        Ret {
            eax: f64::from_bits(bits).round_ties_even() as i32 as u32,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    let target = Ptr::new(e.mem.alloc(0x20));
    (e, target)
}

/// The words of every call to `addr` in the log.
fn calls_of(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(at, _)| *at == addr)
        .map(|(_, w)| w.clone())
        .collect()
}
