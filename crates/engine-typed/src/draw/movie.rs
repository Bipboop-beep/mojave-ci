//! Movie playback, sequence threads and the player’s file map.
use super::FAMILY;
use crate::{
    crt,
    dispatch::{
        self,
        tile::{allocate, deallocate},
    },
    game_update, pathing,
    shader::program_factory::{copy_cstr, free_mm_if_deleting, ni_free_bytes},
};
use engine_core::prelude::*;
use engine_core::x87::{x87_fadd, x87_fdiv, x87_fmul, x87_fsub};

const BEGIN_SCENE: u32 = 0xa4;
const BGS_MOVIE_PLAYER_VTABLE: u32 = 0x0108_2564;
const BINK_CLOSE: u32 = 0x00fd_f3a4;
const BINK_COPY_TO_BUFFER_RECT: u32 = 0x00fd_f3c0;
const BINK_DO_FRAME: u32 = 0x00fd_f3bc;
const BINK_NEXT_FRAME: u32 = 0x00fd_f3a8;
const BINK_OPEN_DIRECT_SOUND: u32 = 0x00fd_f3b4;
const BINK_SET_SOUND_SYSTEM: u32 = 0x00fd_f3a0;
const BINK_WAIT: u32 = 0x00fd_f3ac;
const CHECK_CONTINUE_PLAYING: u32 = 0x40;
const CLEAR: u32 = 0xac;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;
const CREATE_THREAD: u32 = 0x00fd_f124;
const DEFAULT_PRIORITY: u32 = 0x0126_fae4;
const DISPATCH_MESSAGE: u32 = 0x00fd_f294;
const DIVISOR: u32 = 0x0101_1590;
const END_SCENE: u32 = 0xa8;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const GET_EXIT_CODE_THREAD: u32 = 0x00fd_f168;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LETTERBOX: u32 = 0x011f_9426;
const LOCK_RENDERER: u32 = 0x20;
const LOG: u32 = 0x005b_5e40;
const MAIN_THREAD_ID: u32 = 0x3c;
const MAP_BASE_VTABLE: u32 = 0x010f_1cc4;
const MAP_ROOT_VTABLE: u32 = 0x010f_1ca4;
const MAP_VTABLE: u32 = 0x010f_1d04;
const MOVIE_CONTEXT: u32 = 0x14;
const MOVIE_SETTINGS: u32 = 0x0126_fac4;
const MOVIE_THREAD_NAME: u32 = 0x010f_1c94;
const MOVIE_THREAD_PROC: u32 = 0x00ec_2ca0;
const NAME_MAP_VTABLE: u32 = 0x010f_1c20;
const PEEK_MESSAGE: u32 = 0x00fd_f29c;
const PLAYER_VTABLE: u32 = 0x010f_1c44;
const PLAY_SETTING: u32 = 0x0126_facc;
const PRESENT: u32 = 0x44;
const RENDERER: u32 = 0x011f_4748;
const RESUME_THREAD: u32 = 0x00fd_f158;
const SEQUENCE_THREAD_NAME: u32 = 0x010f_1c88;
const SEQUENCE_THREAD_PROC: u32 = 0x00ec_16b0;
const SET_RENDER_STATE: u32 = 0xe4;
const SET_RENDER_TARGET: u32 = 0x94;
const SET_TEXTURE: u32 = 0x104;
const SET_THREAD_PRIORITY: u32 = 0x00fd_f11c;
const SET_VIEWPORT: u32 = 0xbc;
const SKIPPED_FRAME_MESSAGE: u32 = 0x010f_1be4;
const SLEEP: u32 = 0x00fd_f104;
const SLOT_28: u32 = 0x28;
const SLOT_2C: u32 = 0x2c;
const SLOT_34: u32 = 0x34;
const STILL_ACTIVE: u32 = 0x103;
const STRING_MAP_VTABLE: u32 = 0x010f_1ce4;
const TARGET_RTTI: u32 = 0x0126_f59c;
const TEXT_BIK: u32 = 0x010f_1d48;
const TEXT_COMMA: u32 = 0x0106_3cd8;
const TEXT_PAUSE_WHILE_PAUSED: u32 = 0x010f_1d50;
const TEXT_UNKNOWN_FILE_TYPE: u32 = 0x010f_1d20;
const THOUSAND: u32 = 0x0101_7b70;
const TICK_COUNT: u32 = 0x00fd_f060;
const TLS_CONTEXT: u32 = 0x2b4;
const TRANSLATE_MESSAGE: u32 = 0x00fd_f298;
const UNLOCK_RENDERER: u32 = 0x24;
const VIEW_BOTTOM: u32 = 0x011a_d848;
const VIEW_LEFT: u32 = 0x011a_d840;
const VIEW_RIGHT: u32 = 0x011a_d844;
const VIEW_TOP: u32 = 0x011a_d84c;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const ZERO: u32 = 0x0101_2060;

fn destroy_buckets(e: &mut Engine, this: Ptr, derived: bool) {
    let map = this.addr();
    if derived {
        e.mem.set_u32(map, MAP_BASE_VTABLE);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0043_8af0, crate::forms::shared_queries::clear_buckets(e, crate::word_as(map)); registers map);
    }
    e.mem.set_u32(map, MAP_ROOT_VTABLE);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0043_8af0, crate::forms::shared_queries::clear_buckets(e, crate::word_as(map)); registers map);
    let buckets = e.mem.u32(map + 8);
    ni_free_bytes(e, buckets);
}

// Typed from 00ec1a90
pub fn destroy_strings(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    crate::shader::program_factory::free_owned_keys(e, this.cast());
    destroy_buckets(e, this, true);
}

// Typed from 00ec1b80
pub fn destroy_root(e: &mut Engine, this: Ptr) {
    destroy_buckets(e, this, false);
}

// Typed from 00ec1bb0
pub fn destroy_map(e: &mut Engine, this: Ptr) {
    destroy_buckets(e, this, true);
}

// Typed from 00ec1c30
pub fn hash(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    dispatch::menu_maps::hash_key(e, this, Ptr::new(key))
}

// Typed from 00ec1cc0
pub fn store_value(e: &mut Engine, this: Ptr, item: u32, key: u32, value: u32) {
    dispatch::menu_maps::store_key(e, this, item, key, value);
}

fn destroy_names(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NAME_MAP_VTABLE);
    typed_call!(FAMILY, 0x00ec_1a90, destroy_strings(e, this));
}

// Typed from 00ec1d30
pub fn destroy_name_map(e: &mut Engine, this: Ptr) {
    destroy_names(e, this);
}

// Typed from 00ec1d50
pub fn hash_folded(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    dispatch::tile::hash_folded(e, this, Ptr::new(key))
}

// Typed from 00ec1dc0
pub fn same_name(e: &mut Engine, _this: Ptr, first: u32, second: u32) -> bool {
    typed_call!(
        crt::FAMILY,
        0x00ec_68e4,
        crt::string::stricmp(e, first, second)
    ) == 0
}

// Typed from 00ec1df0
pub fn delete_root(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_buckets(e, this, false);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ec1e40
pub fn delete_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_buckets(e, this, true);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ec1ee0
pub fn delete_names(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_names(e, this);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ec2f00
pub fn set_path(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    dispatch::object_callbacks::store_map_value(e, this, key, value, |e, _| allocate(e, 12));
}

// Typed from 00ec2e50
pub fn free_paths(e: &mut Engine, this: Ptr) {
    let map = this.addr() + 0x40;
    let mut bucket = 0;
    let mut first = 0;
    while bucket < e.mem.u32(map + 4) {
        let table = e.mem.u32(map + 8);
        first = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if first != 0 {
            break;
        }
        bucket += 1;
    }
    e.with_stack(12, |e, position| {
        let p = position.addr();
        e.mem.set_u32(p, first);
        while e.mem.u32(p) != 0 {
            e.mem.set_u32(p + 4, 0);
            e.mem.set_u32(p + 8, 0);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(
                    e,
                    Ptr::new(map),
                    position,
                    Ptr::new(p + 4),
                    Ptr::new(p + 8)
                )
            );
            let value = e.mem.u32(p + 8);
            deallocate(e, value);
        }
    });
    engine_core::typed_call!(crate::forms::FAMILY, 0x0043_8af0, crate::forms::shared_queries::clear_buckets(e, crate::word_as(map)); registers map);
}

// Typed from 00ec2d80
pub fn add_path(e: &mut Engine, this: Ptr, key: u32, text: u32) {
    let size = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text)).wrapping_add(1);
    let copy = allocate(e, size);
    copy_cstr(e, copy, size, text);
    typed_call!(
        FAMILY,
        0x00ec_2f00,
        set_path(e, Ptr::new(this.addr() + 0x40), key, copy)
    );
}

// Typed from 00ec2df0
pub fn find_path(e: &mut Engine, this: Ptr, name: u32, buffer: u32) -> bool {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(
                e,
                Ptr::new(this.addr().wrapping_add(0x40)),
                name,
                local.cast()
            )
        );
        if found == 0 {
            return false;
        }
        let path = e.mem.u32(local.addr());
        copy_cstr(e, buffer, 0x104, path);
        true
    })
}

// Typed from 00ec20c0
pub fn construct_player(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, PLAYER_VTABLE);
    for offset in (4..=0x14).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    e.mem.set_u8(at + 0x18, 0);
    e.mem.set_u8(at + 0x19, 0);
    e.mem.set_u32(at + 0x1c, 0);
    e.mem.set_u8(at + 0x20, 0);
    e.mem.set_u8(at + 0x21, 0);
    e.mem.set_u8(at + 0x22, 0);
    e.mem.set_u8(at + 0x23, 1);
    e.mem.set_u8(at + 0x24, 1);
    e.mem.set_u32(at + 0x2c, 0);
    let semaphore = at + 0x30;
    e.mem.set_u32(semaphore, 0);
    e.mem.set_u32(semaphore + 8, 1);
    let maximum = e.mem.u32(semaphore + 8);
    let initial = e.mem.u32(semaphore);
    let handle = e
        .call(CREATE_SEMAPHORE, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(semaphore + 4, handle);
    let map = at + 0x40;
    typed_call!(
        dispatch::FAMILY,
        0x00ec_3020,
        dispatch::methods::ni_t_map_base_construct(e, Ptr::new(map), 0x25)
    );
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.mem.set_u32(map, STRING_MAP_VTABLE);
    e.mem.set_u8(map + 0x10, 1);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map, NAME_MAP_VTABLE);
    this
}

// Typed from 008670e0
pub fn construct_game_player(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ec_20c0, construct_player(e, this));
    e.mem.set_u32(this.addr(), BGS_MOVIE_PLAYER_VTABLE);
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    let flag = typed_call!(
        dispatch::FAMILY,
        0x004f_1540,
        dispatch::refs::extra_kind(e, Ptr::new(audio))
    );
    typed_call!(FAMILY, 0x00ec_1680, set_sound(e, this, flag));
    this
}

// Typed from 00ec15e0
pub fn destroy_player(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, PLAYER_VTABLE);
    while e.mem.u32(at + 12) != 0 {
        typed_call!(FAMILY, 0x00ec_25e0, stop(e, this));
    }
    typed_call!(FAMILY, 0x00ec_2e50, free_paths(e, this));
    destroy_names(e, Ptr::new(at + 0x40));
    let handle = e.mem.u32(at + 0x34);
    e.call(CLOSE_HANDLE, &args![handle]);
}

// Typed from 00ec1680
pub fn set_sound(e: &mut Engine, _this: Ptr, use_sound: u8) {
    if use_sound != 0 {
        let open = e.mem.u32(BINK_OPEN_DIRECT_SOUND);
        e.call(BINK_SET_SOUND_SYSTEM, &args![open, 0u32]);
    }
}

// Typed from 00ec17c0
pub fn sequence_active(e: &mut Engine, this: Ptr) -> bool {
    let thread = e.mem.u32(this.addr() + 8);
    if thread == 0 {
        return false;
    }
    e.with_stack(4, |e, code| {
        e.call(GET_EXIT_CODE_THREAD, &args![thread, code]);
        e.mem.u32(code.addr()) == STILL_ACTIVE
    })
}

// Typed from 00ec1840
pub fn continue_playing(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    e.with_stack(0x1c, |e, message| {
        let message = message.addr();
        while e
            .call(PEEK_MESSAGE, &args![message, 0u32, 0u32, 0u32, 1u32])
            .u32()
            != 0
        {
            e.call(TRANSLATE_MESSAGE, &args![message]);
            e.call(DISPATCH_MESSAGE, &args![message]);
        }
    });
    e.mem.u8(this.addr() + 0x21) == 0
}

// Typed from 00ec18a0
pub fn set_priority(e: &mut Engine, this: Ptr, setting: u32) -> u32 {
    let priority = match setting {
        0..=4 => setting.wrapping_sub(2),
        5 => 15,
        _ => 0,
    };
    let at = this.addr();
    e.mem.set_u32(at + 0x2c, setting);
    let handle = e.mem.u32(at + 8);
    e.call(SET_THREAD_PRIORITY, &args![handle, priority]).u32()
}

fn start_thread(e: &mut Engine, slot: u32, proc: u32, parameter: u32, name: u32, id: Ptr) {
    let handle = e
        .call(CREATE_THREAD, &args![0u32, 0u32, proc, parameter, 4u32, id])
        .u32();
    e.mem.set_u32(slot, handle);
    let thread = e.mem.u32(id.addr());
    typed_call!(
        crt::FAMILY,
        0x00aa_2740,
        crt::ni_system::set_thread_name(e, thread, Ptr::new(name))
    );
}

// Typed from 00ec1940
pub fn start_loader(e: &mut Engine, this: Ptr, parameter: u32, callback: u32) -> u32 {
    let at = this.addr();
    e.mem.set_u32(at + 0x1c, callback);
    e.with_stack(4, |e, id| {
        start_thread(
            e,
            at + 4,
            MOVIE_THREAD_PROC,
            parameter,
            MOVIE_THREAD_NAME,
            id,
        );
        let handle = e.mem.u32(at + 4);
        let answer = e.call(RESUME_THREAD, &args![handle]).u32();
        e.mem.set_u32(id.addr(), 0);
        answer
    })
}

// Typed from 00ec19a0
pub fn wait_for_loader(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + 4) != 0 {
        let handle = e.mem.u32(at + 4);
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, 0xffff_ffffu32]);
    }
}

// Typed from 00ec16d0
#[allow(clippy::too_many_arguments)]
pub fn start_sequence(
    e: &mut Engine,
    this: Ptr,
    parameter: u32,
    byte_22: u8,
    priority: u32,
    byte_23: u8,
    byte_24: u8,
    value_28: f32,
) -> u32 {
    let at = this.addr();
    e.with_stack(4, |e, id| {
        start_thread(
            e,
            at + 8,
            SEQUENCE_THREAD_PROC,
            parameter,
            SEQUENCE_THREAD_NAME,
            id,
        );
        e.mem.set_u8(at + 0x22, byte_22);
        e.mem.set_u8(at + 0x23, byte_23);
        e.mem.set_u8(at + 0x24, byte_24);
        e.mem.set_u32(at + 0x28, x87_quiet_bits(value_28.to_bits()));
        let priority = if priority == u32::MAX {
            e.mem.u32(DEFAULT_PRIORITY)
        } else {
            priority
        };
        typed_call!(FAMILY, 0x00ec_18a0, set_priority(e, this, priority));
        let handle = e.mem.u32(at + 8);
        e.call(RESUME_THREAD, &args![handle]);
        e.mem.set_u32(id.addr(), 0);
        let semaphore = e.mem.u32(at + 0x34);
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![semaphore, u32::MAX]);
        e.call(INTERLOCKED_DECREMENT, &args![at + 0x30]).u32()
    })
}

// Typed from 00ec2c10
pub fn raise_priority(e: &mut Engine, this: Ptr) {
    let slot = this.addr() + 0x2c;
    if e.mem.i32(slot) < 5 {
        let setting = e.mem.u32(slot).wrapping_add(1);
        typed_call!(FAMILY, 0x00ec_18a0, set_priority(e, this, setting));
    }
}

// Typed from 00ec2c40
pub fn lower_priority(e: &mut Engine, this: Ptr) {
    let slot = this.addr() + 0x2c;
    if e.mem.i32(slot) > e.mem.i32(DEFAULT_PRIORITY) {
        let setting = e.mem.u32(slot).wrapping_sub(1);
        typed_call!(FAMILY, 0x00ec_18a0, set_priority(e, this, setting));
    }
}

// Typed from 00ec29b0
pub fn stop_sequence(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x21, 1);
}

// Typed from 00ec29d0
pub fn wait_until_ready(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    while e.mem.u32(p + 8) != 0 {
        let movie = e.mem.u32(p + 12);
        if movie != 0 && e.mem.u8(movie + 0x24) == 0 {
            break;
        }
        e.call(SLEEP, &args![1u32]);
    }
}

// Typed from 00ec2d40
pub fn publish_movie(e: &mut Engine, this: Ptr, movie: u32) {
    let at = this.addr();
    e.mem.set_u32(at + 0x14, movie);
    e.mem.set_u32(at + 4, 0);
    let callback = e.mem.u32(at + 0x1c);
    e.call(callback, &args![]);
    e.mem.set_u32(at + 0x1c, 0);
}

fn new_movie(e: &mut Engine) -> u32 {
    let block = allocate(e, 0x28);
    if block == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x00ec_1f20,
        dispatch::callbacks::reset_movie(e, Ptr::new(block))
    )
    .addr()
}
fn prepare_player(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00ec_2a10, pause(e, this));
    let at = this.addr();
    if e.mem.u8(at + 0x18) != 0 && e.mem.u32(at + 0x14) != 0 {
        let saved = e.mem.u32(at + 0x14);
        e.mem.set_u32(at + 12, saved);
        e.mem.set_u32(at + 0x14, 0);
        e.mem.set_u8(at + 0x18, 0);
    } else {
        let movie = new_movie(e);
        e.mem.set_u32(at + 12, movie);
    }
}
fn in_movie_heap<T>(e: &mut Engine, work: impl FnOnce(&mut Engine) -> T) -> T {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, MOVIE_CONTEXT);
    let answer = work(e);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    answer
}

// Typed from 00ec2ca0
pub fn load_movie(e: &mut Engine, file: u32) -> u32 {
    let movie = new_movie(e);
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_0ac0,
        crate::draw::unplaced_b_g5::open_bink_movie(
            e,
            crate::word_as(movie),
            crate::word_as(file),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    let settings = e.mem.u32(MOVIE_SETTINGS);
    typed_call!(
        FAMILY,
        0x00ec_2d40,
        publish_movie(e, Ptr::new(settings), movie)
    );
    0
}

// Typed from 00ec1ff0
pub fn allocate_movie(e: &mut Engine, size: u32) -> u32 {
    in_movie_heap(e, |e| allocate(e, size))
}

// Typed from 00ec2200
pub fn open_file(e: &mut Engine, this: Ptr, file: u32, a: u32, b: u32, c: u32) -> u8 {
    in_movie_heap(e, |e| {
        let movie = new_movie(e);
        let slot = this.addr() + 12;
        e.mem.set_u32(slot, movie);
        let movie = e.mem.u32(slot);
        let opened = typed_call!(
            FAMILY,
            0x00ec_0ac0,
            super::unplaced_b_g5::open_bink_movie(
                e,
                Ptr::new(movie),
                file,
                a & 255,
                b & 255,
                c & 255
            )
        );
        if opened == 0 {
            typed_call!(FAMILY, 0x00ec_25e0, stop(e, this));
        }
        opened
    })
}

// Typed from 00ec1f60
pub fn open_stream(e: &mut Engine, this: Ptr, file: u32, flag: u32) -> bool {
    let at = this.addr();
    e.mem.set_u32(at + 0x20, 2);
    e.mem.set_u8(at + 0x24, 1);
    let result = typed_call!(
        dispatch::FAMILY,
        0x00ec_0cd0,
        dispatch::runtime_objects::update_movie_manager(e, this, file, 1, flag & 255, 0)
    );
    e.mem.set_u8(at + 0x24, 0);
    result != 0
}

// Typed from 00ec2490
pub fn open(e: &mut Engine, this: Ptr, file: u32, flag: u32) -> bool {
    in_movie_heap(e, |e| {
        prepare_player(e, this);
        let movie = e.mem.u32(this.addr() + 12);
        let opened = typed_call!(
            FAMILY,
            0x00ec_1f60,
            open_stream(e, Ptr::new(movie), file, flag & 255)
        );
        if !opened {
            typed_call!(FAMILY, 0x00ec_25e0, stop(e, this));
        }
        opened
    })
}

// Typed from 00ec25e0
pub fn stop(e: &mut Engine, this: Ptr) {
    let slot = this.addr() + 12;
    if e.mem.u32(slot) != 0 {
        let movie = e.mem.u32(slot);
        if movie != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x00ec_1f40,
                dispatch::callbacks::close_movie(e, Ptr::new(movie))
            );
            deallocate(e, movie);
        }
        e.mem.set_u32(slot, 0);
    }
    typed_call!(FAMILY, 0x00ec_2a60, resume(e, this));
}

// Typed from 00ec2a10
pub fn pause(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + 0xc) == 0 {
        return;
    }
    if e.mem.u32(at + 0x10) != 0 {
        e.call(LOG, &args![TEXT_PAUSE_WHILE_PAUSED]);
    }
    let movie = e.mem.u32(at + 0xc);
    typed_call!(
        dispatch::FAMILY,
        0x00ec_1fb0,
        dispatch::callbacks::pause_movie(e, Ptr::new(movie))
    );
    let movie = e.mem.u32(at + 0xc);
    e.mem.set_u32(at + 0x10, movie);
    e.mem.set_u32(at + 0xc, 0);
}

// Typed from 00ec2a60
pub fn resume(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + 0xc) != 0 || e.mem.u32(at + 0x10) == 0 {
        return;
    }
    let paused = e.mem.u32(at + 0x10);
    e.mem.set_u32(at + 0xc, paused);
    e.mem.set_u32(at + 0x10, 0);
    let movie = e.mem.u32(at + 0xc);
    typed_call!(
        dispatch::FAMILY,
        0x00ec_1fd0,
        dispatch::callbacks::resume_movie(e, Ptr::new(movie))
    );
}

// Typed from 00ec2650
pub fn advance_player(e: &mut Engine, this: Ptr, first: u32, second: u32) -> bool {
    in_movie_heap(e, |e| {
        let slot = this.addr() + 12;
        let movie = e.mem.u32(slot);
        if movie == 0 || e.mem.u32(movie + 0x20) == 0 {
            return false;
        }
        let movie = e.mem.u32(slot);
        typed_call!(
            FAMILY,
            0x00ec_1060,
            update(
                e,
                Ptr::new(movie),
                first.to_le_bytes()[0],
                second.to_le_bytes()[0],
                0
            )
        )
    })
}

// Typed from 00ec2320
#[allow(clippy::too_many_arguments)]
pub fn play(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    b0c: u8,
    b10: u8,
    b14: u8,
    b18: u8,
    b1c: u8,
    keep_movie: u8,
    b24: u8,
    b28: u8,
) -> bool {
    in_movie_heap(e, |e| {
        if keep_movie == 0 {
            prepare_player(e, this);
        }
        let at = this.addr();
        let value = x87_quiet(e.mem.f32(at + 0x28));
        let movie = e.mem.u32(at + 12);
        let shown = typed_call!(
            FAMILY,
            0x00ec_0e00,
            play_frames(
                e,
                Ptr::new(movie),
                file,
                b0c,
                b10,
                b14,
                b18,
                b1c,
                b24,
                b28,
                value
            )
        );
        typed_call!(FAMILY, 0x00ec_25e0, stop(e, this));
        shown
    })
}

fn token(e: &mut Engine, text: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_e23e,
        crt::stat::mbstok(e, Ptr::new(text), Ptr::new(TEXT_COMMA))
    )
    .addr()
}

// Typed from 00ec2760
pub fn play_sequence(e: &mut Engine, this: Ptr, files: u32) {
    in_movie_heap(e, |e| {
        let at = this.addr();
        e.vcall(at, LOCK_RENDERER, &[]);
        let size =
            typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, files)).wrapping_add(1);
        let copy = allocate(e, size);
        typed_call!(
            crt::FAMILY,
            0x00ec_6370,
            crt::string::strcpy(e, copy, files)
        );
        let mut file = token(e, copy);
        e.mem.set_u8(at + 0x3c, 0);
        while file != 0 {
            if e.mem.u8(at + 0x21) == 0
                && e.vcall(at, CHECK_CONTINUE_PLAYING, &args![1u32]).u8() != 0
            {
                let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, file));
                let extension = file.wrapping_add(length).wrapping_sub(3);
                if typed_call!(
                    dispatch::FAMILY,
                    0x00ec_858a,
                    dispatch::operations::mbsicmp(e, Ptr::new(extension), Ptr::new(TEXT_BIK))
                ) == 0
                {
                    let end = e.mem.u8(at + 0x24);
                    let start = e.mem.u8(at + 0x23);
                    let viewport = e.mem.u8(at + 0x22);
                    let setting = e.mem.u8(PLAY_SETTING);
                    typed_call!(
                        FAMILY,
                        0x00ec_2320,
                        play(e, this, file, 1, 1, 0, setting, viewport, 0, start, end)
                    );
                } else {
                    e.call(LOG, &args![TEXT_UNKNOWN_FILE_TYPE, file]);
                }
            }
            file = token(e, 0);
        }
        deallocate(e, copy);
        e.mem.set_u8(at + 0x21, 0);
        if e.mem.u8(at + 0x20) == 0 {
            e.mem.set_u32(at + 8, 0);
        }
        let current = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
        let main = e.vcall(at, MAIN_THREAD_ID, &[]).u32();
        if current != main && e.mem.u8(at + 0x3c) == 0 {
            typed_call!(
                dispatch::FAMILY,
                0x00ec_1a00,
                dispatch::lifecycle::interlocked_increment_release(e, this)
            );
        }
        e.vcall(at, UNLOCK_RENDERER, &[]);
    });
}

fn dimension(size: u32) -> X87Ext {
    X87Ext::load64(f64::from(size))
}
fn centered(e: &Engine, size: u32, extent: u32, scale: u32) -> X87Ext {
    let scaled = x87_fmul(dimension(extent), X87Ext::load32(scale));
    let difference = x87_fsub(dimension(size), scaled);
    x87_fdiv(
        difference,
        X87Ext::load64(f64::from_bits(e.mem.u64(DIVISOR))),
    )
}

// Typed from 00ec2aa0
pub fn scale(e: &mut Engine, this: Ptr, width: u32, height: u32, flag: u32) -> f64 {
    let (slot, extent) = if flag & 255 != 0 {
        (SLOT_28, width)
    } else {
        (SLOT_2C, height)
    };
    let size = e.vcall(this.addr(), slot, &[]).u32();
    x87_load32(x87_fdiv(dimension(size), dimension(extent)).store32())
}

// Typed from 00ec2b20
pub fn offset_x(e: &mut Engine, this: Ptr, scale: u32, width: u32, flag: u32) -> f64 {
    let origin = e.vcall(this.addr(), SLOT_34, &[]).u32();
    let offset = dimension(origin).store64();
    if flag & 255 != 0 {
        return offset;
    }
    let size = e.vcall(this.addr(), SLOT_28, &[]).u32();
    x87_load32(x87_fadd(centered(e, size, width, scale), X87Ext::load64(offset)).store32())
}

// Typed from 00ec2bb0
pub fn offset_y(e: &mut Engine, this: Ptr, scale: u32, height: u32, flag: u32) -> f64 {
    if flag & 255 == 0 {
        return 0.0;
    }
    let size = e.vcall(this.addr(), SLOT_2C, &[]).u32();
    x87_load32(centered(e, size, height, scale).store32())
}

// Typed from 00ebfd20
pub fn release_textures(e: &mut Engine, set: Ptr) {
    let at = set.addr();
    if e.mem.u32(at + 0x40) != 0 {
        let mut i = 0u32;
        while i < e.mem.u32(at + 0x20) {
            let slot = e.mem.u32(at + 0x40).wrapping_add(i.wrapping_mul(4));
            let texture = e.mem.u32(slot);
            if texture != 0 {
                engine_core::native_draw::release(e, texture);
            }
            i = i.wrapping_add(1);
        }
        e.mem.set_u32(at + 0x40, 0);
        deallocate(e, at);
    }
}

// Typed from 00ebff00
pub fn unlock_tile(e: &mut Engine, set: Ptr) -> u32 {
    let at = set.addr();
    let cursor = e.mem.u32(at + 0x14);
    let slot = e
        .mem
        .u32(at + 0x40)
        .wrapping_add(cursor.wrapping_mul(4))
        .wrapping_sub(4);
    let texture = e.mem.u32(slot);
    engine_core::native_draw::unlock_rect(e, texture, 0).u32()
}

// Typed from 00ebfda0
#[allow(clippy::too_many_arguments)]
pub fn lock_tile(
    e: &mut Engine,
    set: Ptr,
    bits: u32,
    pitch: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> u32 {
    let at = set.addr();
    let locked = if e.mem.u32(at + 0x14) < e.mem.u32(at + 0x20) {
        e.with_stack(8, |e, rect| {
            let cursor = e.mem.u32(at + 0x14);
            let slots = e.mem.u32(at + 0x40);
            let texture = e.mem.u32(slots.wrapping_add(cursor.wrapping_mul(4)));
            let result =
                engine_core::native_draw::lock_rect(e, texture, 0, rect.addr(), 0, 0).i32();
            (result >= 0).then(|| (e.mem.u32(rect.addr() + 4), e.mem.u32(rect.addr())))
        })
    } else {
        None
    };
    let Some((data, stride)) = locked else {
        e.mem.set_u32(at + 0x14, 0);
        return 0;
    };
    if bits != 0 {
        e.mem.set_u32(bits, data);
    }
    if pitch != 0 {
        e.mem.set_u32(pitch, stride);
    }
    let columns = u32::from(e.mem.u32(at + 0x2c) != 0).wrapping_add(e.mem.u32(at + 0x24));
    let cursor = e.mem.u32(at + 0x14);
    let row = cursor / columns;
    let column = cursor % columns;
    for (dest, index) in [(x, column), (y, row)] {
        if dest != 0 {
            let value = index.wrapping_mul(e.mem.u32(at + 0x3c));
            e.mem.set_u32(dest, value);
        }
    }
    for (dest, index, limit, edge) in [(width, column, 0x24, 0x2c), (height, row, 0x28, 0x30)] {
        if dest != 0 {
            let size = if index < e.mem.u32(at + limit) {
                0x3c
            } else {
                edge
            };
            let value = e.mem.u32(at + size);
            e.mem.set_u32(dest, value);
        }
    }
    let next = e.mem.u32(at + 0x14).wrapping_add(1);
    e.mem.set_u32(at + 0x14, next);
    1
}

// Typed from 00ec14d0
pub fn copy_frame(e: &mut Engine, bink: u32, textures: u32, flag: u32) -> bool {
    e.call(BINK_DO_FRAME, &args![bink]);
    e.with_stack(0x18, |e, locals| {
        let b = locals.addr();
        let mut skipped = true;
        while typed_call!(
            FAMILY,
            0x00eb_fda0,
            lock_tile(
                e,
                Ptr::new(textures),
                b,
                b + 12,
                b + 4,
                b + 20,
                b + 8,
                b + 16
            )
        ) != 0
        {
            let flags = if flag == 0 { 3 } else { 0x8000_0003 };
            let height = e.mem.u32(bink.wrapping_add(4));
            let rect = [
                bink,
                e.mem.u32(b),
                e.mem.u32(b + 12),
                height,
                0,
                0,
                e.mem.u32(b + 4),
                e.mem.u32(b + 20),
                e.mem.u32(b + 8),
                e.mem.u32(b + 16),
                flags,
            ];
            skipped = e.call(BINK_COPY_TO_BUFFER_RECT, &rect).u32() != 0;
            typed_call!(FAMILY, 0x00eb_ff00, unlock_tile(e, Ptr::new(textures)));
        }
        skipped
    })
}

// Typed from 00ec1570
pub fn reset(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    for offset in (0..=16).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    e.mem.set_f32(at + 0x14, 1.0);
    e.mem.set_f32(at + 0x18, 0.0);
    e.mem.set_f32(at + 0x1c, 0.0);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u8(at + 0x24, 0);
}

// Typed from 00ec1020
pub fn close(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.u32(at) != 0 {
        let bink = e.mem.u32(at);
        e.call(BINK_CLOSE, &args![bink]);
    }
    if e.mem.u32(at + 8) != 0 {
        let textures = e.mem.u32(at + 8);
        typed_call!(FAMILY, 0x00eb_fd20, release_textures(e, Ptr::new(textures)));
    }
    typed_call!(FAMILY, 0x00ec_1570, reset(e, this));
}

fn advance(position: u32, step: u32) -> u32 {
    x87_store32(x87_add(x87_load32(position), x87_m32(step)))
}
fn device_call(e: &mut Engine, set: u32, slot: u32, words: &[u32]) {
    let device = e.mem.u32(set);
    e.vcall(device, slot, words);
}

// Typed from 00ebff30
pub fn draw_tiles(e: &mut Engine, set: Ptr, x: f32, y: f32, width: f32, height: f32) {
    let set = set.addr();
    let device = e.mem.u32(set);
    typed_call!(
        dispatch::FAMILY,
        0x00ec_0460,
        dispatch::runtime_objects::i_direct3_d_device9_set_slot(e, device)
    );
    for (state, value) in [(7, 0), (14, 0), (0xa8, 15)] {
        device_call(e, set, SET_RENDER_STATE, &[state, value]);
    }
    let mut texture = e.mem.u32(set + 0x40);
    let step_x = x87_store32(x87_mul(
        f64::from(e.mem.u32(set + 0x3c)),
        x87_m32(width.to_bits()),
    ));
    let step_y = x87_store32(x87_mul(
        f64::from(e.mem.u32(set + 0x3c)),
        x87_m32(height.to_bits()),
    ));
    let mut row_y = x87_quiet_bits(y.to_bits());
    let width = x87_quiet_bits(width.to_bits());
    let height = x87_quiet_bits(height.to_bits());
    let x = x87_quiet_bits(x.to_bits());
    let mut draw = |e: &mut Engine, left: u32, top: u32, w: u32, h: u32| {
        let current = e.mem.u32(texture);
        device_call(e, set, SET_TEXTURE, &[0, current]);
        texture = texture.wrapping_add(4);
        let device = e.mem.u32(set);
        engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_0280,
            crate::draw::unplaced_b_g5::draw_bink_quad(
                e,
                crate::word_as(device),
                crate::word_as(left),
                crate::word_as(top),
                crate::word_as(width),
                crate::word_as(height),
                crate::word_as(w),
                crate::word_as(h)
            )
        );
    };
    let mut draw_row = |e: &mut Engine, top: u32, partial: bool| {
        let mut left = x;
        let mut column = 0;
        while column < e.mem.u32(set + 0x24) {
            let w = e.mem.u32(set + 0x3c);
            let h = if partial { e.mem.u32(set + 0x30) } else { w };
            draw(e, left, top, w, h);
            left = advance(left, step_x);
            column += 1;
        }
        if e.mem.u32(set + 0x2c) != 0 {
            let w = e.mem.u32(set + 0x2c);
            let h = e.mem.u32(set + if partial { 0x30 } else { 0x3c });
            draw(e, left, top, w, h);
        }
    };
    let mut row = 0;
    while row < e.mem.u32(set + 0x28) {
        draw_row(e, row_y, false);
        row_y = advance(row_y, step_y);
        row += 1;
    }
    if e.mem.u32(set + 0x30) != 0 {
        draw_row(e, row_y, true);
    }
    device_call(e, set, SET_RENDER_STATE, &[7, 1]);
    device_call(e, set, SET_RENDER_STATE, &[14, 1]);
    device_call(e, set, SET_TEXTURE, &[0, 0]);
}

fn chop(value: f64) -> u32 {
    let bytes = x87_fistp64_chop(X87Ext::from(value)).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}
fn viewport(e: &mut Engine, at: u32, letterbox: bool) {
    let renderer = e.mem.u32(RENDERER);
    let desc = e.vcall(renderer, 0xd4, &[]).u32();
    let width = e.mem.u32(desc + 8);
    let renderer = e.mem.u32(RENDERER);
    let desc = e.vcall(renderer, 0xd4, &[]).u32();
    let height = e.mem.u32(desc + 12);
    let (x, y, w, h) = if letterbox {
        let left = e.mem.u32(VIEW_LEFT);
        let right = e.mem.u32(VIEW_RIGHT);
        let bottom = e.mem.u32(VIEW_BOTTOM);
        let top = e.mem.u32(VIEW_TOP);
        let x = chop(x87_mul(f64::from(width), x87_m32(left)));
        let w = chop(x87_mul(
            x87_sub(x87_load32(right), x87_m32(left)),
            f64::from(width),
        ));
        let y = chop(x87_mul(f64::from(height), x87_m32(top)));
        let h = chop(x87_mul(
            x87_sub(x87_load32(bottom), x87_m32(top)),
            f64::from(height),
        ));
        (x, y, w, h)
    } else {
        (0, 0, width, height)
    };
    e.with_stack(24, |e, rect| {
        for (i, value) in (0u32..).zip([x, y, w, h, 0, 1.0f32.to_bits()]) {
            e.mem.set_u32(rect.addr() + 4 * i, value);
        }
        let device = e.mem.u32(at + 4);
        e.vcall(device, SET_VIEWPORT, &args![rect]);
    });
}
fn draw_frame(e: &mut Engine, at: u32, no_viewport: u8) {
    let device = e.mem.u32(at + 4);
    e.vcall(
        device,
        CLEAR,
        &args![0u32, 0u32, 1u32, 0xff00_0000u32, 1.0f32, 0u32],
    );
    if no_viewport == 0 && e.mem.u8(LETTERBOX) != 0 {
        viewport(e, at, true);
    }
    let settings = e.mem.u32(MOVIE_SETTINGS);
    if !e.vcall(settings, 0x30, &[]).bool() {
        let device = e.mem.u32(at + 4);
        e.vcall(device, BEGIN_SCENE, &[]);
    }
    let textures = e.mem.u32(at + 8);
    let x = x87_quiet(e.mem.f32(at + 0x18));
    let y = x87_quiet(e.mem.f32(at + 0x1c));
    let scale = x87_quiet(e.mem.f32(at + 0x14));
    typed_call!(
        FAMILY,
        0x00eb_ff30,
        draw_tiles(e, Ptr::new(textures), x, y, scale, scale)
    );
    let settings = e.mem.u32(MOVIE_SETTINGS);
    if !e.vcall(settings, 0x30, &[]).bool() {
        let device = e.mem.u32(at + 4);
        e.vcall(device, END_SCENE, &[]);
    }
}

// Typed from 00ec1060
pub fn update(e: &mut Engine, this: Ptr, go_on: u8, keep_going: u8, no_viewport: u8) -> bool {
    let at = this.addr();
    let settings = e.mem.u32(MOVIE_SETTINGS);
    if !e.vcall(settings, 0x40, &args![u32::from(go_on)]).bool() {
        return false;
    }
    let settings = e.mem.u32(MOVIE_SETTINGS);
    if e.mem.u8(settings + 0x19) == 0 {
        let bink = e.mem.u32(at);
        if e.call(BINK_WAIT, &args![bink]).u32() == 0 {
            let bink = e.mem.u32(at);
            let textures = e.mem.u32(at + 8);
            let skipped = typed_call!(FAMILY, 0x00ec_14d0, copy_frame(e, bink, textures, 0));
            if skipped {
                let count = e.mem.u32(at + 0x10).wrapping_add(1);
                e.mem.set_u32(at + 0x10, count);
                let frame = e.mem.u32(at + 0xc);
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SKIPPED_FRAME_MESSAGE, frame, count);
            }
            let bink = e.mem.u32(at);
            e.call(BINK_NEXT_FRAME, &args![bink]);
            let shown = e.mem.u32(at + 0xc).wrapping_add(1);
            e.mem.set_u32(at + 0xc, shown);
        } else if e.mem.u32(at + 0x20) != 2 {
            e.call(SLEEP, &args![1u32]);
            return true;
        }
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Movie, |e| {
        draw_frame(e, at, no_viewport)
    });
    if e.mem.u32(at + 0x20) != 2 {
        let device = e.mem.u32(at + 4);
        e.vcall(device, PRESENT, &args![0u32, 0u32, 0u32, 0u32]);
    }
    if no_viewport == 0 && e.mem.u8(LETTERBOX) != 0 {
        viewport(e, at, false);
    }
    let bink = e.mem.u32(at);
    e.mem.u32(at + 0xc) < e.mem.u32(bink + 8) || keep_going != 0
}

// Typed from 00ec0e00
#[allow(clippy::too_many_arguments)]
pub fn play_frames(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    go_on: u8,
    open_1: u8,
    keep_going: u8,
    open_2: u8,
    open_3: u8,
    notify_a: u8,
    notify_b: u8,
    duration: f32,
) -> bool {
    let at = this.addr();
    e.mem.set_u32(at + 0x20, 1);
    e.mem.set_u8(at + 0x24, 1);
    let opened = typed_call!(
        dispatch::FAMILY,
        0x00ec_0cd0,
        dispatch::runtime_objects::update_movie_manager(
            e,
            this,
            name,
            u32::from(open_1),
            u32::from(open_2),
            u32::from(open_3)
        )
    );
    if opened == 0 {
        e.mem.set_u8(at + 0x24, 0);
        return false;
    }
    e.mem.set_u8(at + 0x24, 0);
    if notify_a != 0 {
        let settings = e.mem.u32(MOVIE_SETTINGS);
        e.vcall(settings, 0x4, &[]);
    }
    if notify_b != 0 {
        let settings = e.mem.u32(MOVIE_SETTINGS);
        e.vcall(settings, 0xc, &[]);
    }
    let renderer = e.mem.u32(RENDERER);
    let group = e.vcall(renderer, 0xc8, &[]).u32();
    let target = e.vcall(group, 0xc8, &args![0u32]).u32();
    let matching = if target == 0 {
        0
    } else {
        let mut rtti = e.vcall(target, 0xc, &[]).u32();
        let mut found = false;
        while rtti != 0 {
            if rtti == TARGET_RTTI {
                found = true;
                break;
            }
            rtti = e.mem.u32(rtti + 4);
        }
        if found {
            target
        } else {
            0
        }
    };
    if matching != 0 {
        let surface = e.mem.u32(matching + 0x14);
        let device = e.mem.u32(at + 4);
        e.vcall(device, SET_RENDER_TARGET, &args![0u32, surface]);
    }
    let mut go_on = go_on;
    let mut duration = duration.to_bits();
    if x87_load32(duration) != f64::from_bits(e.mem.u64(ZERO)) {
        go_on = 0;
    }
    let start = e.call(TICK_COUNT, &[]).u32();
    while typed_call!(
        FAMILY,
        0x00ec_1060,
        update(e, this, go_on, keep_going, open_3)
    ) {
        if x87_load32(duration) != f64::from_bits(e.mem.u64(ZERO)) {
            let now = e.call(TICK_COUNT, &[]).u32();
            let elapsed = now.wrapping_sub(start);
            let thousand = f64::from_bits(e.mem.u64(THOUSAND));
            let limit = chop(x87_mul(x87_load32(duration), thousand));
            if elapsed > limit {
                go_on = 1;
                duration = 0.0f32.to_bits();
            }
        }
    }
    let bink = e.mem.u32(at);
    let shown_all = e.mem.u32(at + 0xc) >= e.mem.u32(bink + 8);
    typed_call!(FAMILY, 0x00ec_1020, close(e, this));
    if notify_a != 0 {
        let settings = e.mem.u32(MOVIE_SETTINGS);
        e.vcall(settings, 0x8, &[]);
    }
    if notify_b != 0 {
        let settings = e.mem.u32(MOVIE_SETTINGS);
        e.vcall(settings, 0x10, &[]);
    }
    shown_all
}
