//! Discard stale movement and created actors in cells past their reset time.
use super::{
    actor_base_data::{node_item, node_next},
    door_travel::{interior, parent},
    models::{allocate, free},
    record_loaders::location_id,
    save_maps::{self, temporary, visit_entries},
    FAMILY,
};
use crate::crt::{low_byte, low_half};
use crate::{ai, cell_refs, crt, dispatch, game_update, save, scene, sky};
use engine_core::{prelude::*, typed::leaf};
const UNSET: u32 = 0x7fff_ffff;
const MOVED: u32 = 4;
const CREATED: u32 = 2;
const DATA: u32 = 28;

#[derive(Clone, Copy)]
struct Location {
    id: u32,
    x: u32,
    y: u32,
}
impl Location {
    fn by_id(id: u32) -> Self {
        Self {
            id,
            x: UNSET,
            y: UNSET,
        }
    }
    fn exterior(e: &mut Engine, cell: u32) -> Self {
        let world = typed_call!(
            cell_refs::FAMILY,
            0x0054_ddd0,
            cell_refs::cell_members::world_space(e, cell)
        );
        Self {
            id: location_id(e, world),
            x: typed_call!(
                game_update::FAMILY,
                0x0054_4c30,
                game_update::frame::cell_grid_x(e, cell)
            ) as u32,
            y: typed_call!(
                game_update::FAMILY,
                0x0054_4c60,
                game_update::frame::cell_grid_y(e, cell)
            ) as u32,
        }
    }
    fn lookup(self, e: &mut Engine, map: Ptr, out: Ptr) -> bool {
        typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, map, self.id, out.cast())
        ) != 0
    }
    fn insert(self, e: &mut Engine, map: Ptr, list: u32) {
        typed_call!(
            save::FAMILY,
            0x0084_4700,
            save::refs::set_at(e, map, self.id, list)
        );
    }
    fn remember(self, e: &mut Engine, map: Ptr) {
        if self.x == UNSET {
            return self.insert(e, map, 0);
        }
        let coords = allocate(e, 8);
        e.mem.set_u32(coords, self.x);
        e.mem.set_u32(coords + 4, self.y);
        temporary(e, 4, |e, out| {
            if !self.lookup(e, map, out) {
                let block = allocate(e, 8);
                let list = if block == 0 {
                    0
                } else {
                    typed_call!(
                        ai::FAMILY,
                        0x0096_a2d0,
                        ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(block))
                    )
                    .addr()
                };
                e.mem.set_u32(out.addr(), list);
                self.insert(e, map, list);
            }
            let list = e.mem.u32(out.addr());
            temporary(e, 4, |e, item| {
                e.mem.set_u32(item.addr(), coords);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(list),
                        crate::word_as(item)
                    )
                );
            });
        });
    }
    fn expired(self, e: &mut Engine, map: Ptr) -> bool {
        if self.id == 0 || self.x == UNSET || self.y == UNSET {
            return false;
        }
        let Some(mut node) = temporary(e, 4, |e, out| {
            self.lookup(e, map, out).then(|| e.mem.u32(out.addr()))
        }) else {
            return false;
        };
        if node == 0 {
            return true;
        }
        while node != 0 && node_item(e, node) != 0 {
            let pair = node_item(e, node);
            if pair != 0 && e.mem.u32(pair) == self.x && e.mem.u32(pair + 4) == self.y {
                return true;
            }
            node = node_next(e, node);
        }
        false
    }
}
fn read(e: &mut Engine, game: Ptr, out: Ptr, size: u32) {
    typed_call!(
        FAMILY,
        0x0085_79e0,
        super::operations::tessaveloadgame_invoke_memcpy_2(e, game, out, size)
    );
}
fn singleton(e: &mut Engine) -> Ptr {
    Ptr::new(e.global(0x011d_e45c))
}
fn flags(e: &mut Engine, change: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change.addr()))
}
fn form(e: &mut Engine, key: u32) -> (u32, u32) {
    let addr = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, key));
    let form: Ptr = Ptr::new(addr);
    let kind = if addr == 0 {
        0
    } else {
        typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,form);registers form).u32()
    };
    (addr, kind)
}
fn collect(e: &mut Engine, game: Ptr, map: Ptr, now: u32, key: u32, change: Ptr) {
    if flags(e, change) & 0x4000_0000 == 0 {
        return;
    }
    let mut location = Location::by_id(key);
    let time = if node_next(e, change.addr()) != 0 {
        let buf = node_next(e, change.addr());
        e.mem.set_u32(game.addr() + 0x14, buf);
        let time = temporary(e, 4, |e, header| {
            let source = singleton(e);
            read(e, source, header, 4);
            if e.mem.u8(header.addr() + 2) != 0x39 || e.mem.u8(header.addr() + 3) < 0x5b {
                return 0;
            }
            temporary(e, 4, |e, out| {
                read(e, game, out, 4);
                e.mem.u32(out.addr())
            })
        });
        e.mem.set_u32(game.addr() + 0x14, 0);
        time
    } else {
        let (cell, kind) = form(e, key);
        if kind != 0x39 {
            return;
        }
        let time = typed_call!(
            cell_refs::FAMILY,
            0x0054_6af0,
            cell_refs::methods::tes_object_cell_get_detach_time(e, Ptr::new(cell))
        );
        if !interior(e, cell) {
            location = Location::exterior(e, cell)
        }
        time
    };
    if time != 0
        && now.wrapping_sub(time)
            > typed_call!(
                FAMILY,
                0x0052_6100,
                super::bgs_encounter_zone::reset_time_setting(e)
            )
    {
        location.remember(e, map)
    }
}
fn coordinate(e: &mut Engine, addr: u32) -> u32 {
    let value = f64::from(e.mem.f32(addr));
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    let signed = i32::from_ne_bytes(crt::low_word(whole).to_ne_bytes());
    u32::from_ne_bytes((signed >> 12).to_ne_bytes())
}
fn is_reference(kind: u32) -> bool {
    matches!(low_byte(kind), 0x3a..=0x40 | 0x69)
}
fn saved_location(e: &mut Engine, game: Ptr, header: Ptr, flags: u32) -> (Location, u32) {
    let source = singleton(e);
    read(e, source, header, 4);
    let kind = u32::from(e.mem.u8(header.addr() + 2));
    let mut location = Location::by_id(0);
    if is_reference(kind) {
        if flags & (MOVED | CREATED) != 0 {
            location = temporary(e, DATA, |e, data| {
                typed_call!(
                    FAMILY,
                    0x0085_72f0,
                    super::methods::tessaveloadgame_construct(e, data)
                );
                let source = singleton(e);
                read(e, source, data, DATA);
                Location {
                    id: e.mem.u32(data.addr()),
                    x: coordinate(e, data.addr() + 4),
                    y: coordinate(e, data.addr() + 8),
                }
            });
        }
        location.id = typed_call!(FAMILY,0x0086_1c00,super::record_streams::tessaveloadgame_query_data_handler_has_form(e,game,location.id);inline);
    }
    e.mem.set_u32(game.addr() + 0x14, 0);
    (location, kind)
}
fn strip_location(e: &mut Engine, game: Ptr, change: Ptr, header: Ptr, flags: u32) {
    let old = node_next(e, change.addr());
    let size = e.mem.u16(header.addr()).wrapping_sub(low_half(DATA));
    e.mem.set_u16(header.addr(), size);
    let size = u32::from(size);
    let buffer = typed_call!(
        FAMILY,
        0x0085_8600,
        super::save_sections::create_buffer(e, game, size + 4)
    );
    let dest = singleton(e);
    typed_call!(
        FAMILY,
        0x0085_79b0,
        super::operations::tessaveloadgame_invoke_memcpy(e, dest, header, 4)
    );
    typed_call!(
        FAMILY,
        0x0085_79b0,
        super::operations::tessaveloadgame_invoke_memcpy(e, game, Ptr::new(old + DATA + 4), size)
    );
    free(e, old);
    typed_call!(
        ai::FAMILY,
        0x006e_cd40,
        ai::fields::combatprocedureattackmelee_write_u32_at_4(e, change, buffer.addr())
    );
    typed_call!(
        save::FAMILY,
        0x0053_7e90,
        save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            change.cast(),
            flags & !MOVED
        )
    );
    e.mem.set_u32(game.addr() + 0x14, 0);
}
fn remove(e: &mut Engine, map: Ptr, key: u32) {
    typed_call!(
        FAMILY,
        0x0085_5220,
        save_maps::remove_by_key(e, map, key, 1u8)
    );
}
fn prune(e: &mut Engine, game: Ptr, map: Ptr, key: u32, change: Ptr) {
    let bits = flags(e, change);
    temporary(e, 4, |e, header| {
        let (place, kind, reference) = if node_next(e, change.addr()) != 0 {
            let buffer = node_next(e, change.addr());
            e.mem.set_u32(game.addr() + 0x14, buffer);
            let (loc, kind) = saved_location(e, game, header, bits);
            (loc, kind, 0)
        } else {
            let (r, kind) = form(e, key);
            if !is_reference(kind) {
                return;
            }
            let cell = parent(e, r);
            if cell == 0 {
                return;
            }
            let loc = if interior(e, cell) {
                Location {
                    id: location_id(e, cell),
                    x: 0,
                    y: 0,
                }
            } else {
                Location::exterior(e, cell)
            };
            (loc, kind, r)
        };
        if !place.expired(e, map) {
            return;
        }
        let changes = Ptr::new(e.mem.u32(game.addr()));
        if bits & (MOVED | CREATED) == MOVED {
            if bits == MOVED {
                remove(e, changes, key)
            } else if node_next(e, change.addr()) != 0 {
                strip_location(e, game, change, header, bits)
            } else if reference != 0 {
                typed_call!(
                    FAMILY,
                    0x0085_5150,
                    save_maps::clear_flags(e, changes, Ptr::new(reference), MOVED)
                );
            }
            if reference != 0 {
                typed_call!(
                    FAMILY,
                    0x0085_7d10,
                    super::load_location::restore_location(e, game, Ptr::new(reference), false)
                );
            }
        }
        if matches!(kind, 0x3b | 0x3c) {
            let handler = Ptr::new(e.global(0x011c_3f2c));
            if typed_call!(
                save::FAMILY,
                0x0046_9860,
                save::refs::is_created_id(e, handler, key)
            ) {
                let changes = Ptr::new(e.mem.u32(game.addr()));
                remove(e, changes, key);
                if reference != 0 {
                    e.vcall(reference, 0x10, &args![1u32]);
                }
            }
        }
    });
}
fn release(e: &mut Engine, list: Ptr) {
    if list.is_null() {
        return;
    }
    while node_item(e, list.addr()) != 0 {
        let item = node_item(e, list.addr());
        free(e, item);
        typed_call!(sky::FAMILY, 0x0063_f7b0, sky::runs::pop_first_node(e, list));
    }
    typed_call!(
        scene::FAMILY,
        0x0047_02f0,
        scene::containers::list_delete(e, list, 1u32)
    );
}
fn allow_changes(e: &mut Engine, game: Ptr, value: u8) {
    typed_call!(
        dispatch::FAMILY,
        0x008a_8150,
        dispatch::lifecycle::set_field_1c(e, game, value)
    );
}
// Typed from 008627b0
pub fn prune_changes(e: &mut Engine, game: Ptr) {
    let saved = typed_call!(
        save::FAMILY,
        0x008a_81c0,
        save::load_form_buffer::get_version(e, game)
    );
    allow_changes(e, game, 0);
    temporary(e, 16, |e, cells| {
        typed_call!(
            FAMILY,
            0x0086_3450,
            super::lifecycle::tessaveloadgame_construct_4(e, cells, 0x25u32)
        );
        let now = typed_call!(
            dispatch::FAMILY,
            0x0086_7e30,
            dispatch::misc_018::fn_00867e30(e, Ptr::new(0x011d_e7b8))
        );
        let changes = Ptr::new(e.mem.u32(game.addr()));
        visit_entries(e, changes, |e, key, change| {
            collect(e, game, cells, now, key, change)
        });
        visit_entries(e, changes, |e, key, change| {
            prune(e, game, cells, key, change)
        });
        visit_entries(e, cells, |e, _, list| release(e, list));
        typed_call!(
            FAMILY,
            0x0043_8af0,
            super::shared_queries::clear_buckets(e, cells)
        );
        allow_changes(e, game, saved);
        typed_call!(
            FAMILY,
            0x0086_3ea0,
            super::record_streams::tessaveloadgame_destruct_11(e, cells)
        );
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0086_27b0, prune_changes(Ptr))]
}
