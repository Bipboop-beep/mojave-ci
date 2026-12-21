//! Steam client lifetime and embedded callbacks. As in the translation, C++
//! exception unwinding around construction and destruction is unavailable.
use super::FAMILY;
use engine_core::{prelude::*, typed_call};
/// `SteamAPI_Init` (import slot, Ghidra import name): returns a `bool` in AL.
const STEAM_API_INIT: u32 = 0x00fd_f478;
/// `SteamAPI_UnregisterCallback(callback)` (import slot, cdecl).
const STEAM_API_UNREGISTER_CALLBACK: u32 = 0x00fd_f47c;
/// `SteamAPI_Shutdown` (import slot).
const STEAM_API_SHUTDOWN: u32 = 0x00fd_f480;
/// `SteamUser()` (import slot): the interface pointer, or null.
const STEAM_USER: u32 = 0x00fd_f484;
/// `SteamAPI_RunCallbacks` (import slot).
const STEAM_API_RUN_CALLBACKS: u32 = 0x00fd_f488;
/// `SteamAPI_RegisterCallback(callback, number)` (import slot, cdecl).
const STEAM_API_REGISTER_CALLBACK: u32 = 0x00fd_f48c;
/// `SteamUserStats()` (import slot): the interface pointer, or null.
const STEAM_USER_STATS: u32 = 0x00fd_f490;
/// `SteamUtils()` (import slot): the interface pointer, or null.
const STEAM_UTILS: u32 = 0x00fd_f49c;

/// The global holding the lazily created Steam wrapper (or null).
const STEAM_SINGLETON: u32 = 0x011d_8794;
/// Size of the wrapper object.
const STEAM_SIZE: u32 = 0x44;

/// Vtables of the callback classes (RTTI names in the module doc).
const VTABLE_CALLBACK_BASE: u32 = 0x0106_e7b4;
const VTABLE_USER_STATS_RECEIVED: u32 = 0x0106_e7a4;
const VTABLE_USER_STATS_STORED: u32 = 0x0106_e7c4;
const VTABLE_USER_ACHIEVEMENT_STORED: u32 = 0x0106_e7d4;

/// Callback numbers each callback class registers with.
const CALLBACK_USER_STATS_RECEIVED: u32 = 0x44d;
const CALLBACK_USER_STATS_STORED: u32 = 0x44e;
const CALLBACK_USER_ACHIEVEMENT_STORED: u32 = 0x44f;

layout! {
    /// The Steam wrapper (PC only, no Xbox PDB class): three callback
    /// objects (`SteamCallback`, at +0x00, +0x14, +0x28) followed by its
    /// state; 0x44 bytes.
    pub struct Steam: 0x44 {
        // +0x00, +0x14 and +0x28 hold the three `SteamCallback` objects.
        /// Result of `SteamAPI_Init`.
        0x3c initialized: u8,
        /// Set by the received-stats handler when the result is 1.
        0x3d stats_received: u8,
        /// Set to 1 by the constructor; written by `006ff880`.
        0x3e flag_3e: u8,
        /// `SteamUtils()`'s slot `0x24` result (application id), 0 until read.
        0x40 app_id: u32,
    }
}

layout! {
    /// A `CCallback<Steam, T, N>` object (`CCallbackBase` + handler), 0x14
    /// bytes. Layout read from the constructors; not in the Xbox PDB.
    pub struct SteamCallback: 0x14 {
        /// Vtable (one per callback class).
        0x00 vtable: u32,
        /// Callback flags byte; bit 0 means registered with Steam.
        0x04 flags: u8,
        /// Set by Steam when it registers the object (0 from the base
        /// constructor).
        0x08 steam_value: u32,
        /// The object the handler is called on (the `Steam` wrapper).
        0x0c owner: u32,
        /// The member function called with the callback data.
        0x10 handler: u32,
    }
}

// Typed from 006ff580
pub fn singleton(e: &mut Engine) -> Ptr<Steam> {
    if e.global::<u32>(STEAM_SINGLETON) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, STEAM_SIZE)
        )
        .addr();
        let created = if block != 0 {
            typed_call!(FAMILY,0x006f_f690,construct(e, Ptr::new(block)); inline).addr()
        } else {
            0
        };
        e.set_global(STEAM_SINGLETON, created);
    }
    Ptr::new(e.global::<u32>(STEAM_SINGLETON))
}

// Typed from 006ff610
pub fn initialized(e: &mut Engine) -> u8 {
    let steam = typed_call!(FAMILY,0x006f_f580,singleton(e); inline);
    e.get(steam, Steam::initialized)
}

// Typed from 006ff620
pub fn release(e: &mut Engine) {
    let steam = e.global::<u32>(STEAM_SINGLETON);
    if steam != 0 {
        typed_call!(FAMILY,0x006f_f660,delete(e, Ptr::new(steam), 1u32); inline);
    }
    e.set_global(STEAM_SINGLETON, 0u32);
}

// Typed from 006ff660
pub fn delete(e: &mut Engine, this: Ptr<Steam>, flags: u32) -> Ptr<Steam> {
    typed_call!(FAMILY,0x006f_f7b0,destroy(e, this); inline);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(this.addr()))
        );
    }
    this
}

// Typed from 006ff690
pub fn construct(e: &mut Engine, this: Ptr<Steam>) -> Ptr<Steam> {
    let base = this.addr();
    typed_call!(FAMILY,0x006f_f920,construct_received(e, Ptr::new(base), this.addr(), 0x006f_f8a0u32); inline);
    typed_call!(FAMILY,0x006f_f9f0,construct_stored(e, Ptr::new(base + 0x14), this.addr(), 0x006f_f8f0u32); inline);
    typed_call!(FAMILY,0x006f_fa70,construct_achievement(e, Ptr::new(base + 0x28), this.addr(), 0x006f_f8f0u32); inline);
    e.set(this, Steam::initialized, 0);
    e.set(this, Steam::stats_received, 0);
    e.set(this, Steam::flag_3e, 1);
    e.set(this, Steam::app_id, 0);
    let initialized = e.call(STEAM_API_INIT, &args![]).u8();
    e.set(this, Steam::initialized, initialized);
    if initialized != 0 {
        let logged_on = typed_call!(FAMILY,0x006f_f820,logged_on(e, this); inline);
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
pub fn destroy(e: &mut Engine, this: Ptr<Steam>) {
    e.call(STEAM_API_SHUTDOWN, &args![]);
    typed_call!(FAMILY,0x006f_fac0,destroy_achievement(e, Ptr::new(this.addr() + 0x28)); inline);
    typed_call!(FAMILY,0x006f_fa40,destroy_stored(e, Ptr::new(this.addr() + 0x14)); inline);
    typed_call!(FAMILY,0x006f_f9a0,destroy_received(e, Ptr::new(this.addr())); inline);
}

// Typed from 006ff820
pub fn logged_on(e: &mut Engine, this: Ptr<Steam>) -> u8 {
    if e.get(this, Steam::initialized) != 0 && e.call(STEAM_USER, &args![]).u32() != 0 {
        let user = e.call(STEAM_USER, &args![]).u32();
        return e.vcall(user, 4, &args![]).u8();
    }
    0
}

// Typed from 006ff860
pub fn pump(e: &mut Engine, _this: Ptr<Steam>) {
    e.call(STEAM_API_RUN_CALLBACKS, &args![]);
}

// Typed from 006ff880
pub fn set_flag(e: &mut Engine, this: Ptr<Steam>, value: u8) {
    e.set(this, Steam::flag_3e, value);
}

// Typed from 006ff8a0
pub fn stats_received(e: &mut Engine, this: Ptr<Steam>, data: Ptr) {
    let low = e.get(this, Steam::app_id);
    if low == e.mem.u32(data.addr()) && e.mem.u32(data.addr() + 4) == 0 {
        let matched = e.mem.u32(data.addr() + 8) == 1;
        e.set(this, Steam::stats_received, matched as u8);
    }
}

// Stored notifications only copy data to unused locals in the executable.
// Typed from 006ff8f0
pub fn stored(_e: &mut Engine, _this: Ptr<Steam>, _data: Ptr) {}

/// Constructor shared by the three `CCallback` classes: base constructor
/// (`006ff970`), the class's vtable, the owner and handler, then the
/// registration (`register`) when both are non-null.
fn callback_construct(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    vtable: u32,
    owner: u32,
    handler: u32,
    subscribe_callback: impl FnOnce(&mut Engine, Ptr<SteamCallback>, u32, u32),
) -> Ptr<SteamCallback> {
    typed_call!(FAMILY,0x006f_f970,construct_base(e, this); inline);
    e.set(this, SteamCallback::vtable, vtable);
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    if owner != 0 && handler != 0 {
        subscribe_callback(e, this, owner, handler);
    }
    this
}

/// Destructor shared by the three classes: sets the class's vtable and
/// unregisters (`006ffc00`) when bit 0 of the flags byte is set.
fn callback_destroy(e: &mut Engine, this: Ptr<SteamCallback>, vtable: u32) {
    e.set(this, SteamCallback::vtable, vtable);
    if e.get(this, SteamCallback::flags) & 1 != 0 {
        typed_call!(FAMILY,0x006f_fc00,unregister(e, this); inline);
    }
}

/// Registration shared by the three classes. The code that sets bit 1 of the
/// flags was folded away by the compiler (a mask of 0), so it is not here.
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
        typed_call!(FAMILY,0x006f_fc00,unregister(e, this); inline);
    }
    e.set(this, SteamCallback::owner, owner);
    e.set(this, SteamCallback::handler, handler);
    e.call(STEAM_API_REGISTER_CALLBACK, &args![this, number]);
}

// Typed from 006ff920
pub fn construct_received(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    callback_construct(
        e,
        this,
        VTABLE_USER_STATS_RECEIVED,
        owner,
        handler,
        |e, callback, owner, handler| typed_call!(FAMILY,0x006f_fb20,register_received(e,callback,owner,handler); inline),
    )
}

// Typed from 006ff970
pub fn construct_base(e: &mut Engine, this: Ptr<SteamCallback>) -> Ptr<SteamCallback> {
    e.set(this, SteamCallback::vtable, VTABLE_CALLBACK_BASE);
    e.set(this, SteamCallback::flags, 0);
    e.set(this, SteamCallback::steam_value, 0);
    this
}

// Typed from 006ff9a0
pub fn destroy_received(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_STATS_RECEIVED);
}

// Typed from 006ff9d0
pub fn dispatch(e: &mut Engine, this: Ptr<SteamCallback>, data: u32) {
    let owner = e.get(this, SteamCallback::owner);
    let handler = e.get(this, SteamCallback::handler);
    e.call(handler, &args![owner, data]);
}

// Typed from 006ff9f0
pub fn construct_stored(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    callback_construct(
        e,
        this,
        VTABLE_USER_STATS_STORED,
        owner,
        handler,
        |e, callback, owner, handler| typed_call!(FAMILY,0x006f_fb90,register_stored(e,callback,owner,handler); inline),
    )
}

// Typed from 006ffa40
pub fn destroy_stored(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_STATS_STORED);
}

// Typed from 006ffa70
pub fn construct_achievement(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    owner: u32,
    handler: u32,
) -> Ptr<SteamCallback> {
    callback_construct(
        e,
        this,
        VTABLE_USER_ACHIEVEMENT_STORED,
        owner,
        handler,
        |e, callback, owner, handler| typed_call!(FAMILY,0x006f_fc20,register_achievement(e,callback,owner,handler); inline),
    )
}

// Typed from 006ffac0
pub fn destroy_achievement(e: &mut Engine, this: Ptr<SteamCallback>) {
    callback_destroy(e, this, VTABLE_USER_ACHIEVEMENT_STORED);
}

// Typed from 006ffaf0
pub fn dispatch_result(
    e: &mut Engine,
    this: Ptr<SteamCallback>,
    data: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    typed_call!(FAMILY,0x006f_f9d0,dispatch(e, this, data); inline);
}

// Typed from 006ffb10
pub fn achievement_size(_e: &mut Engine, _this: Ptr<SteamCallback>) -> u32 {
    0x98
}

// Typed from 006ffb20
pub fn register_received(e: &mut Engine, this: Ptr<SteamCallback>, owner: u32, handler: u32) {
    callback_register(e, this, owner, handler, CALLBACK_USER_STATS_RECEIVED);
}

// Typed from 006ffb90
pub fn register_stored(e: &mut Engine, this: Ptr<SteamCallback>, owner: u32, handler: u32) {
    callback_register(e, this, owner, handler, CALLBACK_USER_STATS_STORED);
}

// Typed from 006ffc00
pub fn unregister(e: &mut Engine, this: Ptr<SteamCallback>) {
    e.call(STEAM_API_UNREGISTER_CALLBACK, &args![this]);
}

// Typed from 006ffc20
pub fn register_achievement(e: &mut Engine, this: Ptr<SteamCallback>, owner: u32, handler: u32) {
    callback_register(e, this, owner, handler, CALLBACK_USER_ACHIEVEMENT_STORED);
}

layout! {
    /// An 8-byte value of unknown class: a word, then a word packing a
    /// 20-bit field (bits 0..19), a 4-bit field (bits 20..23) and a byte
    /// (bits 24..31).
    pub struct PackedPair: 0x08 {
        /// The first word.
        0x00 first: u32,
        /// The packed word.
        0x04 packed: u32,
    }
}

// Typed from 006ffc90
pub fn clear_pair(e: &mut Engine, this: Ptr<PackedPair>) -> Ptr<PackedPair> {
    // The compiler ANDs the first word with 0 (it ends up cleared).
    e.set(this, PackedPair::first, 0);
    // The three cleared bit fields occupy the entire second word.
    let packed = 0;
    e.set(this, PackedPair::packed, packed);
    this
}

// Typed from 006ffcf0
pub fn construct_pair(
    e: &mut Engine,
    this: Ptr<PackedPair>,
    first: u32,
    low_bits: u32,
    high_byte: u32,
    nibble: u32,
) -> Ptr<PackedPair> {
    typed_call!(FAMILY,0x006f_fd20,set_pair(e, this, first, low_bits, high_byte, nibble); inline);
    this
}

// Typed from 006ffd20
pub fn set_pair(
    e: &mut Engine,
    this: Ptr<PackedPair>,
    first: u32,
    low_bits: u32,
    high_byte: u32,
    nibble: u32,
) {
    // The compiler ANDs the old word with 0 before OR-ing the argument in.
    e.set(this, PackedPair::first, first);
    let packed = (high_byte << 24) | ((nibble & 15) << 20) | (low_bits & 0xf_ffff);
    e.set(this, PackedPair::packed, packed);
}

/// This unit's translated functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_f580, singleton() -> Ptr<Steam>),
        entry!(0x006f_f610, initialized() -> u8),
        entry!(0x006f_f620, release()),
        entry!(0x006f_f660, delete(Ptr<Steam>, u32) -> Ptr<Steam>),
        entry!(0x006f_f690, construct(Ptr<Steam>) -> Ptr<Steam>),
        entry!(0x006f_f7b0, destroy(Ptr<Steam>)),
        entry!(0x006f_f820, logged_on(Ptr<Steam>) -> u8),
        entry!(0x006f_f860, pump(Ptr<Steam>)),
        entry!(0x006f_f880, set_flag(Ptr<Steam>, u8)),
        entry!(0x006f_f8a0, stats_received(Ptr<Steam>, Ptr)),
        entry!(0x006f_f8f0, stored(Ptr<Steam>, Ptr)),
        entry!(
            0x006f_f920,
            construct_received(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(
            0x006f_f970,
            construct_base(Ptr<SteamCallback>) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_f9a0, destroy_received(Ptr<SteamCallback>)),
        entry!(0x006f_f9d0, dispatch(Ptr<SteamCallback>, u32)),
        entry!(
            0x006f_f9f0,
            construct_stored(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_fa40, destroy_stored(Ptr<SteamCallback>)),
        entry!(
            0x006f_fa70,
            construct_achievement(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
        ),
        entry!(0x006f_fac0, destroy_achievement(Ptr<SteamCallback>)),
        entry!(
            0x006f_faf0,
            dispatch_result(Ptr<SteamCallback>, u32, u32, u32, u32)
        ),
        entry!(0x006f_fb10, achievement_size(Ptr<SteamCallback>) -> u32),
        entry!(0x006f_fb20, register_received(Ptr<SteamCallback>, u32, u32)),
        entry!(0x006f_fb90, register_stored(Ptr<SteamCallback>, u32, u32)),
        entry!(0x006f_fc00, unregister(Ptr<SteamCallback>)),
        entry!(
            0x006f_fc20,
            register_achievement(Ptr<SteamCallback>, u32, u32)
        ),
        entry!(0x006f_fc90, clear_pair(Ptr<PackedPair>) -> Ptr<PackedPair>),
        entry!(
            0x006f_fcf0,
            construct_pair(Ptr<PackedPair>, u32, u32, u32, u32) -> Ptr<PackedPair>
        ),
        entry!(0x006f_fd20, set_pair(Ptr<PackedPair>, u32, u32, u32, u32)),
    ]
}
