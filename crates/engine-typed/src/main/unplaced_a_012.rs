//! Steamworks singleton wrapper, its three `CCallback` classes, and packed 8-byte pair
//! constructors from batch `unplaced-a-012`.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;
use crate::{crt, draw_f};

const STEAM_API_INIT: u32 = 0x00fd_f478;
const STEAM_API_UNREGISTER_CALLBACK: u32 = 0x00fd_f47c;
const STEAM_API_SHUTDOWN: u32 = 0x00fd_f480;
const STEAM_USER: u32 = 0x00fd_f484;
const STEAM_API_RUN_CALLBACKS: u32 = 0x00fd_f488;
const STEAM_API_REGISTER_CALLBACK: u32 = 0x00fd_f48c;
const STEAM_USER_STATS: u32 = 0x00fd_f490;
const STEAM_UTILS: u32 = 0x00fd_f49c;

const STEAM_SINGLETON: u32 = 0x011d_8794;
const STEAM_SIZE: u32 = 0x44;

const VTABLE_CALLBACK_BASE: u32 = 0x0106_e7b4;
const VTABLE_USER_STATS_RECEIVED: u32 = 0x0106_e7a4;
const VTABLE_USER_STATS_STORED: u32 = 0x0106_e7c4;
const VTABLE_USER_ACHIEVEMENT_STORED: u32 = 0x0106_e7d4;

const CALLBACK_USER_STATS_RECEIVED: u32 = 0x44d;
const CALLBACK_USER_STATS_STORED: u32 = 0x44e;
const CALLBACK_USER_ACHIEVEMENT_STORED: u32 = 0x44f;

const HANDLER_STATS_RECEIVED: u32 = 0x006f_f8a0;
const HANDLER_STATS_OR_ACHIEVEMENT_STORED: u32 = 0x006f_f8f0;

const CALLBACK_SIZE_ACHIEVEMENT_STORED: u32 = 0x98;

crate::image! {
    /// Guest layout of the Steam wrapper singleton (`0x44` bytes).
    pub struct Steam / SteamImage : 0x44 {
        0x00 cb_stats_received: [u8; 0x14],
        0x14 cb_stats_stored: [u8; 0x14],
        0x28 cb_achievement_stored: [u8; 0x14],
        0x3c initialized: u8,
        0x3d stats_received: u8,
        0x3e flag_3e: u8,
        0x3f pad_3f: u8,
        0x40 app_id: u32,
    }

    /// Guest layout of a Steamworks `CCallback` member (`0x14` bytes).
    pub struct SteamCallback / SteamCallbackImage : 0x14 {
        0x00 vtable: u32,
        0x04 flags: u8,
        0x05 pad_05: [u8; 3],
        0x08 steam_value: u32,
        0x0c owner: u32,
        0x10 handler: u32,
    }

    /// Guest layout of an 8-byte packed pair (word plus 20/4/8-bit packed word).
    pub struct PackedPair / PackedPairImage : 0x08 {
        0x00 first: u32,
        0x04 packed: u32,
    }
}

fn callback_destroy(e: &mut Engine, this: Ptr<SteamCallback>, vtable: u32) {
    e.set(this, SteamCallback::vtable, vtable);
    if e.get(this, SteamCallback::flags) & 1 != 0 {
        typed_call!(FAMILY, 0x006f_fc00, callback_unregister(e, this));
    }
}

fn callback_register(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
    number: u32,
) {
    if owner == 0 || handler == 0 {
        return;
    }
    if e.get(this, SteamCallback::flags) & 1 != 0 {
        typed_call!(FAMILY, 0x006f_fc00, callback_unregister(e, this));
    }
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    e.call(STEAM_API_REGISTER_CALLBACK, &args![this, number]);
}

fn callback_invoke(e: &mut Engine, this: Ptr<SteamCallback>, data: u32) {
    let owner = e.get(this, SteamCallback::owner);
    let handler = e.get(this, SteamCallback::handler);
    e.call(handler, &args![owner, data]);
}

// Typed from 006ff580
/// Returns the lazily allocated Steam wrapper singleton at `011d8794`.
pub fn steam_get_singleton(e: &mut Engine) -> Ptr<Steam> {
    if e.global::<u32>(STEAM_SINGLETON) == 0 {
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, STEAM_SIZE)
        )
        .addr();
        let created = if block != 0 {
            typed_call!(FAMILY, 0x006f_f690, steam_ctor(e, Ptr::new(block))).addr()
        } else {
            0
        };
        e.set_global(STEAM_SINGLETON, created);
    }
    Ptr::new(e.global::<u32>(STEAM_SINGLETON))
}

// Typed from 006ff610
/// Returns the Steam wrapper's `initialized` flag byte (`+0x3c`).
pub fn steam_is_initialized(e: &mut Engine) -> u8 {
    let steam = typed_call!(FAMILY, 0x006f_f580, steam_get_singleton(e));
    e.get(steam, Steam::initialized)
}

// Typed from 006ff620
/// Destroys and clears the Steam wrapper singleton if present.
pub fn steam_destroy_singleton(e: &mut Engine) {
    let steam = e.global::<u32>(STEAM_SINGLETON);
    if steam != 0 {
        typed_call!(
            FAMILY,
            0x006f_f660,
            steam_scalar_delete(e, Ptr::new(steam), 1)
        );
    }
    e.set_global(STEAM_SINGLETON, 0u32);
}

// Typed from 006ff660
/// Scalar deleting destructor of the Steam wrapper.
pub fn steam_scalar_delete(e: &mut Engine, this: Ptr<Steam>, flags: u32) -> Ptr<Steam> {
    typed_call!(FAMILY, 0x006f_f7b0, steam_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}

// Typed from 006ff690
/// Constructs the Steam wrapper, initializes SteamAPI, queries app id, and requests stats.
pub fn steam_ctor(e: &mut Engine, this: Ptr<Steam>) -> Ptr<Steam> {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x006f_f920,
        cb_stats_received_ctor(e, Ptr::new(base), base, HANDLER_STATS_RECEIVED)
    );
    typed_call!(
        FAMILY,
        0x006f_f9f0,
        cb_stats_stored_ctor(
            e,
            Ptr::new(base + 0x14),
            base,
            HANDLER_STATS_OR_ACHIEVEMENT_STORED
        )
    );
    typed_call!(
        FAMILY,
        0x006f_fa70,
        cb_achievement_stored_ctor(
            e,
            Ptr::new(base + 0x28),
            base,
            HANDLER_STATS_OR_ACHIEVEMENT_STORED
        )
    );
    e.set(this, Steam::initialized, 0);
    e.set(this, Steam::stats_received, 0);
    e.set(this, Steam::flag_3e, 1);
    e.set(this, Steam::app_id, 0);
    let initialized = e.call(STEAM_API_INIT, &args![]).u8();
    e.set(this, Steam::initialized, initialized);
    if e.get(this, Steam::initialized) != 0 {
        let logged_on = typed_call!(FAMILY, 0x006f_f820, steam_is_logged_on(e, this));
        if e.call(STEAM_UTILS, &args![]).u32() != 0 {
            let utils = e.call(STEAM_UTILS, &args![]).u32();
            let app_id = e.vcall(utils, 0x24, &args![]).u32();
            e.set(this, Steam::app_id, app_id);
        }
        if logged_on != 0 && e.call(STEAM_USER_STATS, &args![]).u32() != 0 {
            let stats = e.call(STEAM_USER_STATS, &args![]).u32();
            e.vcall(stats, 0, &args![]);
        }
    }
    this
}

// Typed from 006ff7b0
/// Shuts down SteamAPI and destroys the three embedded callback objects in reverse order.
pub fn steam_dtor(e: &mut Engine, this: Ptr<Steam>) {
    e.call(STEAM_API_SHUTDOWN, &args![]);
    typed_call!(
        FAMILY,
        0x006f_fac0,
        cb_achievement_stored_dtor(e, Ptr::new(this.addr() + 0x28))
    );
    typed_call!(
        FAMILY,
        0x006f_fa40,
        cb_stats_stored_dtor(e, Ptr::new(this.addr() + 0x14))
    );
    typed_call!(
        FAMILY,
        0x006f_f9a0,
        cb_stats_received_dtor(e, Ptr::new(this.addr()))
    );
}

// Typed from 006ff820
/// Queries `SteamUser()->BLoggedOn()` when Steam is initialized and `SteamUser()` is non-null.
pub fn steam_is_logged_on(e: &mut Engine, this: Ptr<Steam>) -> u8 {
    if e.get(this, Steam::initialized) != 0 && e.call(STEAM_USER, &args![]).u32() != 0 {
        let user = e.call(STEAM_USER, &args![]).u32();
        return e.vcall(user, 4, &args![]).u8();
    }
    0
}

// Typed from 006ff860
/// Dispatches pending Steam callbacks via `SteamAPI_RunCallbacks`.
pub fn steam_run_callbacks(e: &mut Engine, _this: Ptr<Steam>) {
    e.call(STEAM_API_RUN_CALLBACKS, &args![]);
}

// Typed from 006ff880
/// Stores `value` in byte `+0x3e` of the Steam wrapper.
pub fn steam_set_flag_3e(e: &mut Engine, this: Ptr<Steam>, value: u8) {
    e.set(this, Steam::flag_3e, value);
}

// Typed from 006ff8a0
/// Handles `UserStatsReceived_t`, recording whether result equals 1 for matching 64-bit game id.
pub fn steam_on_stats_received(e: &mut Engine, this: Ptr<Steam>, data: Ptr) {
    let low = e.get(this, Steam::app_id);
    if low == e.mem.u32(data.addr()) && e.mem.u32(data.addr() + 4) == 0 {
        let ok = e.mem.u32(data.addr() + 8) == 1;
        e.set(this, Steam::stats_received, u8::from(ok));
    }
}

// Typed from 006ff8f0
/// Reads the application ID for stored stats and achievements without changing state.
pub fn steam_on_stored_noop(e: &mut Engine, this: Ptr<Steam>, _data: Ptr) {
    let _ = e.get(this, Steam::app_id);
}

// Typed from 006ff920
/// Constructs the `UserStatsReceived_t` callback object and registers it if owner/handler are set.
pub fn cb_stats_received_ctor(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    typed_call!(FAMILY, 0x006f_f970, callback_base_ctor(e, this));
    e.set(this, SteamCallback::vtable, VTABLE_USER_STATS_RECEIVED);
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    if owner != 0 && handler != 0 {
        typed_call!(
            FAMILY,
            0x006f_fb20,
            cb_stats_received_register(e, this, owner, handler)
        );
    }
    this
}

// Typed from 006ff970
/// Constructs `CCallbackBase` with its vtable and zeroed flags and callback id.
pub fn callback_base_ctor(e: &mut Engine, this: Ptr<SteamCallback>) -> Ptr<SteamCallback> {
    e.set(this, SteamCallback::vtable, VTABLE_CALLBACK_BASE);
    e.set(this, SteamCallback::flags, 0);
    e.set(this, SteamCallback::steam_value, 0);
    this
}

// Typed from 006ff9a0
/// Destroys the `UserStatsReceived_t` callback, unregistering if active.
pub fn cb_stats_received_dtor(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_STATS_RECEIVED);
}

// Typed from 006ff9d0
/// Invokes the callback member function (`+0x10`) on `owner` (`+0x0c`) with `data`.
pub fn callback_run(e: &mut Engine, this: Ptr<SteamCallback>, data: u32) {
    callback_invoke(e, this, data);
}

// Typed from 006ff9f0
/// Constructs the `UserStatsStored_t` callback object and registers it if owner/handler are set.
pub fn cb_stats_stored_ctor(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    typed_call!(FAMILY, 0x006f_f970, callback_base_ctor(e, this));
    e.set(this, SteamCallback::vtable, VTABLE_USER_STATS_STORED);
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    if owner != 0 && handler != 0 {
        typed_call!(
            FAMILY,
            0x006f_fb90,
            cb_stats_stored_register(e, this, owner, handler)
        );
    }
    this
}

// Typed from 006ffa40
/// Destroys the `UserStatsStored_t` callback, unregistering if active.
pub fn cb_stats_stored_dtor(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_STATS_STORED);
}

// Typed from 006ffa70
/// Constructs the `UserAchievementStored_t` callback and registers it if owner/handler are set.
pub fn cb_achievement_stored_ctor(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    typed_call!(FAMILY, 0x006f_f970, callback_base_ctor(e, this));
    e.set(this, SteamCallback::vtable, VTABLE_USER_ACHIEVEMENT_STORED);
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    if owner != 0 && handler != 0 {
        typed_call!(
            FAMILY,
            0x006f_fc20,
            cb_achievement_stored_register(e, this, owner, handler)
        );
    }
    this
}

// Typed from 006ffac0
/// Destroys the `UserAchievementStored_t` callback, unregistering if active.
pub fn cb_achievement_stored_dtor(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_ACHIEVEMENT_STORED);
}

// Typed from 006ffaf0
/// Virtual `Run(data, io_failure, api_call)` slot: dispatches `data` to `owner` via `handler`.
pub fn callback_run_call_result(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    data: u32,
    _io_failure: u32,
    _api_call_lo: u32,
    _api_call_hi: u32,
) {
    callback_invoke(e, this, data);
}

// Typed from 006ffb10
/// Returns `sizeof(UserAchievementStored_t)` (`0x98`).
pub fn cb_achievement_stored_size(_e: &mut Engine, _this: Ptr<SteamCallback>) -> u32 {
    CALLBACK_SIZE_ACHIEVEMENT_STORED
}

// Typed from 006ffb20
/// Registers the `UserStatsReceived_t` callback (`0x44d`), unregistering any prior registration.
pub fn cb_stats_received_register(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) {
    callback_register(e, this, owner, handler, CALLBACK_USER_STATS_RECEIVED);
}

// Typed from 006ffb90
/// Registers the `UserStatsStored_t` callback (`0x44e`), unregistering any prior registration.
pub fn cb_stats_stored_register(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) {
    callback_register(e, this, owner, handler, CALLBACK_USER_STATS_STORED);
}

// Typed from 006ffc00
/// Unregisters `this` callback through `SteamAPI_UnregisterCallback`.
pub fn callback_unregister(e: &mut Engine, this: Ptr<SteamCallback>) {
    e.call(STEAM_API_UNREGISTER_CALLBACK, &args![this]);
}

// Typed from 006ffc20
/// Registers the `UserAchievementStored_t` callback (`0x44f`), unregistering any prior one.
pub fn cb_achievement_stored_register(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) {
    callback_register(e, this, owner, handler, CALLBACK_USER_ACHIEVEMENT_STORED);
}

// Typed from 006ffc90
/// Default-constructs an 8-byte `PackedPair` by zeroing both words.
pub fn packed_pair_default_ctor(e: &mut Engine, this: Ptr<PackedPair>) -> Ptr<PackedPair> {
    let _ = e.get(this, PackedPair::first);
    e.set(this, PackedPair::first, 0);
    let packed = e.get(this, PackedPair::packed) & 0xff0f_ffff;
    e.set(this, PackedPair::packed, packed);
    let packed = e.get(this, PackedPair::packed) & 0x00ff_ffff;
    e.set(this, PackedPair::packed, packed);
    let packed = e.get(this, PackedPair::packed) & 0xfff0_0000;
    e.set(this, PackedPair::packed, packed);
    this
}

// Typed from 006ffcf0
/// Constructs a `PackedPair` by forwarding all four fields to `006ffd20`.
pub fn packed_pair_ctor(
    e: &mut Engine,
    this: Ptr<PackedPair>,
    first: u32,
    low_bits: u32,
    high_byte: u32,
    nibble: u32,
) -> Ptr<PackedPair> {
    typed_call!(
        FAMILY,
        0x006f_fd20,
        packed_pair_set(e, this, first, low_bits, high_byte, nibble)
    );
    this
}

// Typed from 006ffd20
/// Packs `first`, `low_bits` (20 bits), `nibble` (4 bits), and `high_byte` (8 bits) into `this`.
pub fn packed_pair_set(
    e: &mut Engine,
    this: Ptr<PackedPair>,
    first: u32,
    low_bits: u32,
    high_byte: u32,
    nibble: u32,
) {
    let _ = e.get(this, PackedPair::first);
    e.set(this, PackedPair::first, first);
    let packed = e.get(this, PackedPair::packed);
    let packed = (packed & 0x00ff_ffff) | ((high_byte & 0xff) << 24);
    e.set(this, PackedPair::packed, packed);
    let packed = (e.get(this, PackedPair::packed) & 0xff0f_ffff) | ((nibble & 0xf) << 20);
    e.set(this, PackedPair::packed, packed);
    let packed = (e.get(this, PackedPair::packed) & 0xfff0_0000) | (low_bits & 0xf_ffff);
    e.set(this, PackedPair::packed, packed);
}

/// Registered native entries for this batch's main-family functions.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_f580, steam_get_singleton() -> Ptr<Steam>),
        entry!(0x006f_f610, steam_is_initialized() -> u8),
        entry!(0x006f_f620, steam_destroy_singleton()),
        entry!(
            0x006f_f660,
            steam_scalar_delete(Ptr<Steam>, u32) -> Ptr<Steam>
        ),
        entry!(0x006f_f690, steam_ctor(Ptr<Steam>) -> Ptr<Steam>),
        entry!(0x006f_f7b0, steam_dtor(Ptr<Steam>)),
        entry!(0x006f_f820, steam_is_logged_on(Ptr<Steam>) -> u8),
        entry!(0x006f_f860, steam_run_callbacks(Ptr<Steam>)),
        entry!(0x006f_f880, steam_set_flag_3e(Ptr<Steam>, u8)),
        entry!(0x006f_f8a0, steam_on_stats_received(Ptr<Steam>, Ptr)),
        entry!(0x006f_f8f0, steam_on_stored_noop(Ptr<Steam>, Ptr)),
        entry!(
            0x006f_f920,
            cb_stats_received_ctor(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(
            0x006f_f970,
            callback_base_ctor(Ptr<SteamCallback>) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_f9a0, cb_stats_received_dtor(Ptr<SteamCallback>)),
        entry!(0x006f_f9d0, callback_run(Ptr<SteamCallback>, u32)),
        entry!(
            0x006f_f9f0,
            cb_stats_stored_ctor(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_fa40, cb_stats_stored_dtor(Ptr<SteamCallback>)),
        entry!(
            0x006f_fa70,
            cb_achievement_stored_ctor(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_fac0, cb_achievement_stored_dtor(Ptr<SteamCallback>)),
        entry!(
            0x006f_faf0,
            callback_run_call_result(Ptr<SteamCallback>, u32, u32, u32, u32)
        ),
        entry!(
            0x006f_fb10,
            cb_achievement_stored_size(Ptr<SteamCallback>) -> u32
        ),
        entry!(
            0x006f_fb20,
            cb_stats_received_register(Ptr<SteamCallback>, u32, u32)
        ),
        entry!(
            0x006f_fb90,
            cb_stats_stored_register(Ptr<SteamCallback>, u32, u32)
        ),
        entry!(0x006f_fc00, callback_unregister(Ptr<SteamCallback>)),
        entry!(
            0x006f_fc20,
            cb_achievement_stored_register(Ptr<SteamCallback>, u32, u32)
        ),
        entry!(
            0x006f_fc90,
            packed_pair_default_ctor(Ptr<PackedPair>) -> Ptr<PackedPair>
        ),
        entry!(
            0x006f_fcf0,
            packed_pair_ctor(Ptr<PackedPair>, u32, u32, u32, u32) -> Ptr<PackedPair>
        ),
        entry!(
            0x006f_fd20,
            packed_pair_set(Ptr<PackedPair>, u32, u32, u32, u32)
        ),
    ]
}
