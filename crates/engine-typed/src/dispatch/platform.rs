//! Lifetimes and callbacks of the platform utilities.
use super::FAMILY;
use super::{
    answers, callbacks, fields,
    tile::{allocate, deallocate},
};
use crate::{crt, extra_data::save::list_empty, interface::stats_menu::list_count, scene};
use engine_core::prelude::*;
const AWARDS: u32 = 0x011f_7178;
const DLC: u32 = 0x011f_7244;
const DLC_TABLE: u32 = 0x011a_ccb8;
const STATS: u32 = 0x00fd_f490;
const APPS: u32 = 0x00fd_f494;
const FRIENDS: u32 = 0x00fd_f474;
const UTILS: u32 = 0x00fd_f49c;
const USER: u32 = 0x00fd_f484;
const PACKAGES: u32 = 0xc;
const STRINGS: u32 = 8;

fn instance(
    e: &mut Engine,
    slot: u32,
    size: u32,
    init_utility: fn(&mut Engine, u32) -> u32,
) -> u32 {
    if e.global::<u32>(slot) == 0 {
        let block = allocate(e, size);
        let object = if block == 0 {
            0
        } else {
            init_utility(e, block)
        };
        e.set_global(slot, object);
    }
    e.global(slot)
}
fn release(e: &mut Engine, slot: u32, destroy_instance: fn(&mut Engine, u32)) {
    if e.global::<u32>(slot) != 0 {
        let object = e.global::<u32>(slot);
        if object != 0 {
            destroy_instance(e, object);
            deallocate(e, object);
        }
        e.set_global(slot, 0u32);
    }
}
fn append(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            FAMILY,
            0x00af_25b0,
            add_tail(e, Ptr::new(list), slot.addr())
        );
    });
}

// Typed from 00af22d0
pub fn awards(e: &mut Engine) -> u32 {
    instance(e, AWARDS, 8, |e, p| {
        typed_call!(FAMILY, 0x00af_23d0, fields::init_award_pair(e, p))
    })
}

// Typed from 00af2360
pub fn start_awards(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00af_22d0, awards(e))
}

// Typed from 00af2370
pub fn stop_awards(e: &mut Engine) {
    release(e, AWARDS, |e, p| {
        typed_call!(FAMILY, 0x00af_2400, callbacks::clear_awards(e, p))
    })
}

// Typed from 00af2420
pub fn unlock(e: &mut Engine, this: u32, award: u32) -> u8 {
    let item = allocate(e, 4);
    if item != 0 {
        e.mem.set_u32(item, award);
    }
    append(e, this, item);
    1
}

// Typed from 00af2480
pub fn submit_awards(e: &mut Engine, this: u32) {
    if list_empty(e, this) {
        return;
    }
    let mut node = this;
    while node != 0 && !list_empty(e, node) {
        let item = e.mem.u32(node);
        let award = e.mem.u32(item);
        deallocate(e, item);
        if i32::from_le_bytes(award.to_le_bytes()) > 100 {
            // The diagnostic returns to the current node, before the link load.
            e.call(0x005b_5e40, &args![0x010a_4244u32, award]);
            continue;
        }
        if e.call(STATS, &args![]).u32() != 0 {
            e.with_stack(4, |e, name| {
                e.call(
                    0x0040_6d00,
                    &args![name.addr(), 4u32, 0x010a_427cu32, award],
                );
                e.mem.set_u8(name.addr() + 3, 0);
                let stats = e.call(STATS, &args![]).u32();
                e.vcall(stats, 0x1c, &args![name.addr()]);
            });
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    if e.call(STATS, &args![]).u32() != 0 {
        let stats = e.call(STATS, &args![]).u32();
        e.vcall(stats, 0x28, &args![]);
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(this))
    );
}

// Typed from 00af25b0
pub fn add_tail(e: &mut Engine, this: Ptr, item: u32) {
    if e.mem.u32(item) == 0 {
        return;
    }
    let mut node = this.addr();
    while e.mem.u32(node.wrapping_add(4)) != 0 {
        node = e.mem.u32(node.wrapping_add(4));
    }
    if e.mem.u32(node) == 0 {
        let value = e.mem.u32(item);
        e.mem.set_u32(node, value);
        return;
    }
    let link = allocate(e, 8);
    if link != 0 {
        let value = e.mem.u32(item);
        e.mem.set_u32(link, value);
        e.mem.set_u32(link.wrapping_add(4), 0);
    }
    e.mem.set_u32(node.wrapping_add(4), link);
}

// Typed from 00af26c0
pub fn dlc(e: &mut Engine) -> u32 {
    instance(e, DLC, 0x24, |e, p| {
        typed_call!(FAMILY, 0x00af_27c0, init_dlc(e, p))
    })
}

// Typed from 00af2750
pub fn start_dlc(e: &mut Engine) -> u32 {
    (typed_call!(FAMILY, 0x00af_26c0, dlc(e)) & 0xffff_ff00) | 1
}

// Typed from 00af2760
pub fn stop_dlc(e: &mut Engine) {
    release(e, DLC, |e, p| {
        typed_call!(FAMILY, 0x00af_2850, destroy_dlc(e, p))
    })
}

// Typed from 00af27c0
pub fn init_dlc(e: &mut Engine, this: u32) -> u32 {
    for offset in (0..0x24).step_by(4) {
        e.mem.set_u32(this.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00af2850
pub fn destroy_dlc(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x00af_2a60, clear_packages(e, this, 0));
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(this.wrapping_add(0x1c)))
    );
    for offset in [0x14, PACKAGES] {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ae_83e0,
            crate::bs_audio::bsaudiomanager::fn_00ae83e0(
                e,
                crate::word_as(this.wrapping_add(offset))
            )
        );
    }
}

// Typed from 00af28f0
pub fn open_store(e: &mut Engine, _this: u32, _word: u32) {
    if e.call(FRIENDS, &args![]).u32() == 0 || e.call(UTILS, &args![]).u32() == 0 {
        return;
    }
    let utils = e.call(UTILS, &args![]).u32();
    let friends = e.call(FRIENDS, &args![]).u32();
    let id = e.vcall(utils, 0x24, &args![]).u32();
    e.vcall(friends, 0x58, &args![id]);
}

// Typed from 00af2940
pub fn scan_packages(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    typed_call!(FAMILY, 0x00af_2a60, clear_packages(e, this.addr(), 1));
    if e.call(APPS, &args![]).u32() == 0 {
        return 0;
    }
    let mut count = 0u32;
    let mut entry = DLC_TABLE;
    while e.mem.u32(entry) != u32::MAX {
        let apps = e.call(APPS, &args![]).u32();
        let id = e.mem.u32(entry);
        if e.vcall(apps, 0x1c, &args![id]).u8() != 0 {
            count = count.wrapping_add(1);
            let block = allocate(e, 8);
            let package = if block == 0 {
                0
            } else {
                let name = e.mem.u32(entry.wrapping_add(4));
                typed_call!(
                    FAMILY,
                    0x00b0_08b0,
                    fields::set_package_word(e, Ptr::new(block), name)
                )
                .addr()
            };
            append(e, this.addr().wrapping_add(PACKAGES), package);
        }
        entry = entry.wrapping_add(8);
    }
    count
}

// Typed from 00af2a60
pub fn clear_packages(e: &mut Engine, this: u32, flag: u32) {
    if flag & 0xff != 0 {
        typed_call!(FAMILY, 0x00af_2c20, answers::dlc_callback_one(e, this));
    }
    let head = this.wrapping_add(PACKAGES);
    let mut node = head;
    while node != 0 && !list_empty(e, node) {
        let item = e.mem.u32(node);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x00b0_08a0,
                answers::package_idle(e, Ptr::new(item))
            );
            deallocate(e, item);
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(head))
    );
}

// Typed from 00af2b10
pub fn report_packages(e: &mut Engine, this: Ptr, _unused: u32, callback: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_2c20,
        answers::dlc_callback_one(e, this.addr())
    );
    let mut node = this.addr().wrapping_add(PACKAGES);
    let count = list_count(e, node);
    if callback == 0 {
        return list_count(e, node);
    }
    let mut index = 0u32;
    while node != 0 && !list_empty(e, node) {
        let item = e.mem.u32(node);
        e.call(callback, &args![index, count.wrapping_sub(1), 1u32, item]);
        index = index.wrapping_add(1);
        node = e.mem.u32(node.wrapping_add(4));
    }
    e.call(callback, &args![u32::MAX, u32::MAX, 0u32, 0u32]);
    0
}

// Typed from 00af2db0
pub fn update_network(e: &mut Engine, this: u32) {
    let previous = e.mem.u8(this);
    let online = e.call(0x00fd_f498, &args![]).u8() != 0 && e.call(USER, &args![]).u32() != 0 && {
        let user = e.call(USER, &args![]).u32();
        e.vcall(user, 4, &args![]).u8() != 0
    };
    e.mem.set_u8(this, u8::from(online));
    let state = e.mem.u8(this);
    let callback = e.mem.u32(this.wrapping_add(4));
    if state != previous && callback != 0 {
        e.call(callback, &args![0u32, u32::from(state != 0)]);
    }
}

fn copy_text(e: &mut Engine, dest: u32, size: u32, src: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(dest), size, Ptr::new(src))
    );
}

// Typed from 00af2f80
pub fn save_name(e: &mut Engine, this: u32, destination: u32) -> u8 {
    let text = this.wrapping_add(12);
    if typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text)) == 0 {
        return 0;
    }
    copy_text(e, destination, 32, text);
    1
}

fn visit_storage(e: &mut Engine, slot: u32) {
    let save = typed_call!(
        crt::FAMILY,
        0x00af_2e50,
        crt::platform::save_data_utility(e)
    );
    e.vcall(save.addr(), slot, &args![]);
    let text = typed_call!(FAMILY, 0x00af_35e0, strings(e));
    e.vcall(text, slot, &args![]);
    let data = typed_call!(FAMILY, 0x00af_34f0, game_data(e));
    e.vcall(data, slot, &args![]);
    let cache = typed_call!(FAMILY, 0x00af_3470, cache_drive(e));
    e.vcall(cache, slot, &args![]);
}

// Typed from 00af3140
pub fn start_system(e: &mut Engine, this: u32, name: u32, a: u32, b: u32) -> u32 {
    e.vcall(this, 8, &args![]);
    if name != 0 {
        let count = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, name)).min(127);
        typed_call!(
            crt::FAMILY,
            0x00ec_8d5f,
            crt::string::strncpy_s(e, this.wrapping_add(4), count + 1, name, count)
        );
    }
    let info = typed_call!(FAMILY, 0x00af_3850, system_info(e));
    e.vcall(info, 4, &args![]);
    let boot = typed_call!(FAMILY, 0x00af_37d0, disc_boot(e));
    e.vcall(boot, 4, &args![a, b]);
    visit_storage(e, 4);
    typed_call!(FAMILY, 0x00af_22d0, awards(e));
    typed_call!(FAMILY, 0x00af_2360, start_awards(e));
    typed_call!(crt::FAMILY, 0x00af_2c90, crt::platform::network_utility(e));
    typed_call!(FAMILY, 0x00af_2d20, fields::utility_ready(e));
    typed_call!(FAMILY, 0x00af_26c0, dlc(e));
    typed_call!(FAMILY, 0x00af_2750, start_dlc(e))
}

// Typed from 00af3250
pub fn stop_system(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x00af_26c0, dlc(e));
    typed_call!(FAMILY, 0x00af_2760, stop_dlc(e));
    typed_call!(crt::FAMILY, 0x00af_2c90, crt::platform::network_utility(e));
    typed_call!(FAMILY, 0x00af_2d30, answers::utility_callback(e));
    typed_call!(FAMILY, 0x00af_22d0, awards(e));
    typed_call!(FAMILY, 0x00af_2370, stop_awards(e));
    let info = typed_call!(FAMILY, 0x00af_3850, system_info(e));
    e.vcall(info, 8, &args![]);
    let boot = typed_call!(FAMILY, 0x00af_37d0, disc_boot(e));
    e.vcall(boot, 8, &args![]);
    visit_storage(e, 8);
    typed_call!(
        crt::FAMILY,
        0x00ec_61c0,
        crt::mem::memset(e, this.wrapping_add(4), 0, 128)
    );
    e.mem.set_u8(this.wrapping_add(0x94), 0);
    for offset in [0x90, 0x84, 0x88] {
        e.mem.set_u32(this.wrapping_add(offset), 0);
    }
}

// Typed from 00af3340
pub fn update_system(e: &mut Engine, _this: u32) {
    let queue = typed_call!(FAMILY, 0x00af_22d0, awards(e));
    typed_call!(FAMILY, 0x00af_2480, submit_awards(e, queue));
    let network = typed_call!(crt::FAMILY, 0x00af_2c90, crt::platform::network_utility(e));
    typed_call!(FAMILY, 0x00af_2db0, update_network(e, network.addr()));
    let store = typed_call!(FAMILY, 0x00af_26c0, dlc(e));
    typed_call!(FAMILY, 0x00af_2c80, answers::dlc_idle(e, store));
}

// Typed from 00af3370
pub fn change_state(e: &mut Engine, this: u32, state: u32) {
    let state = state.to_le_bytes()[0];
    let current = this.wrapping_add(0x94);
    let slot = this.wrapping_add(0x88);
    if state != e.mem.u8(current) && e.mem.u32(slot) != 0 {
        let callback = e.mem.u32(slot);
        e.call(callback, &args![u32::from(state)]);
    }
    e.mem.set_u8(current, state);
}

fn static_utility(
    e: &mut Engine,
    guard: u32,
    object: u32,
    exit: u32,
    init_utility: fn(&mut Engine, u32) -> u32,
) -> u32 {
    let flags = e.global::<u32>(guard);
    if flags & 1 == 0 {
        e.set_global(guard, flags | 1);
        init_utility(e, object);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(exit))
        );
    }
    object
}

// Typed from 00af3470
pub fn cache_drive(e: &mut Engine) -> u32 {
    static_utility(e, 0x011f_7724, 0x011f_72f8, 0x00fd_c320, |e, p| {
        typed_call!(FAMILY, 0x00af_38d0, fields::init_cache_drive(e, p))
    })
}

// Typed from 00af34f0
pub fn game_data(e: &mut Engine) -> u32 {
    static_utility(e, 0x011f_7f78, 0x011f_7728, 0x00fd_c330, |e, p| {
        typed_call!(FAMILY, 0x00af_3980, fields::init_game_data(e, p))
    })
}

// Typed from 00af35e0
pub fn strings(e: &mut Engine) -> u32 {
    static_utility(e, 0x011f_7fa0, 0x011f_7f7c, 0x00fd_c340, |e, p| {
        typed_call!(FAMILY, 0x00af_3570, init_strings(e, p))
    })
}

// Typed from 00af37d0
pub fn disc_boot(e: &mut Engine) -> u32 {
    static_utility(e, 0x011f_7ff8, 0x011f_7fa8, 0x00fd_c350, |e, p| {
        typed_call!(FAMILY, 0x00af_3a40, fields::init_disc_boot(e, p))
    })
}

// Typed from 00af3850
pub fn system_info(e: &mut Engine) -> u32 {
    static_utility(e, 0x011f_8048, 0x011f_8000, 0x00fd_c360, |e, p| {
        typed_call!(FAMILY, 0x00af_3b20, fields::init_system_info(e, p))
    })
}

// Typed from 00af3570
pub fn init_strings(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0x010a_42dc);
    for i in 1..=STRINGS {
        e.mem.set_u32(this.wrapping_add(i * 4), 0);
    }
    this
}

fn free_string(e: &mut Engine, slot: u32) {
    if e.mem.u32(slot) != 0 {
        let text = e.mem.u32(slot);
        deallocate(e, text);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00af3680
pub fn free_strings(e: &mut Engine, this: u32) {
    for i in 1..=STRINGS {
        free_string(e, this.wrapping_add(i * 4));
    }
}

// Typed from 00af36e0
pub fn set_string(e: &mut Engine, this: u32, index: u32, text: u32) {
    let slot = this.wrapping_add(index.wrapping_mul(4)).wrapping_add(4);
    free_string(e, slot);
    if text != 0 {
        let size =
            typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text)).wrapping_add(1);
        let block = allocate(e, size);
        e.mem.set_u32(slot, block);
        let block = e.mem.u32(slot);
        typed_call!(
            crt::FAMILY,
            0x00ec_61c0,
            crt::mem::memset(e, block, 0, size)
        );
        let block = e.mem.u32(slot);
        copy_text(e, block, size, text);
    }
}

// Typed from 00af3aa0
pub fn start_disc_boot(e: &mut Engine, this: u32, name: u32, value: u32) -> u32 {
    e.vcall(this, 8, &args![]);
    if name != 0 {
        copy_text(e, this.wrapping_add(4), 64, name);
    }
    e.mem.set_u32(this.wrapping_add(0x44), value);
    this
}
