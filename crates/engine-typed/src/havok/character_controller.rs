//! `bhkCharacterController` and the objects around it (`bhkcharactercontroller.obj`, the character
//! proxy, the closest-point collector, the caching shape phantom's inlined constructors): the
//! controller's state and velocity modifiers, the proxy's constructors and integration, the
//! shape and display geometry, the support and step probes and the movement.
//!
//! **Threads.** The controller is updated and moved on the game's main thread and its proxies are
//! integrated on the Havok threads too: `Threads::Both` as the family. **Floats.** The SSE code
//! computes in `f32` lane by lane; the x87 steps run at the running thread's precision
//! ([`crate::native::Real`], `at_precision!`), and a float becomes an integer through
//! [`engine_core::x87::fistp_chop`], never `as`.

use super::actions::count_up as increment_count;
use super::actions::enter_scope;
use engine_core::ptr::Ptr;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `hkRefPtr` / `hkReferencedObject` release (`00c905b0`, overridable).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

layout! {
    /// `bhkCharacterController` (Xbox PDB), 0x650 bytes; the fields these functions read.
    pub struct BhkCharacterController: 0x650 {
        0x008 phkObject: u32,
        0x00c pInfo: u32,
        0x3ec m_stateManager: u32,
        0x3f0 m_currentState: u32,
        0x414 iFlags: u32,
        0x434 eSupportMaterial: u32,
        0x438 eSupportLayer: u32,
        0x450 hkSupportNorm: [f32; 4],
        0x460 SupportHeight: [f32; 4],
        0x470 fStepHeight: f32,
        0x474 fCastDepth: f32,
        0x4d0 ForwardVec: [f32; 4],
        0x4e8 StepDeltaTime: f32,
        0x520 eWantState: u32,
        0x524 fVelocityTime: f32,
        0x528 fRotMod: f32,
        0x52c fRotModTime: f32,
        0x530 fCalculatePitchTimer: f32,
        0x540 fJumpHeight: f32,
        0x544 fFallStartHeight: f32,
        0x548 fFallTime: f32,
        0x550 fPitchAngle: f32,
        0x554 fRollAngle: f32,
        0x558 fPitchMult: f32,
        0x564 fActorHeight: f32,
        0x580 PushDelta: [f32; 4],
        0x590 iPushCount: u32,
        0x594 spShapePhantom: u32,
        0x598 spCollisionBox: u32,
        0x59c eShapeType: i32,
        0x5a0 eSizedShapeType: i32,
        0x5a4 spShapes: u32,
        0x5b0 FrontBack: [f32; 4],
        0x5f0 fRadius: f32,
        0x5f4 fHeight: f32,
        0x5f8 fDestRadius: f32,
        0x600 eSize: u32,
        0x604 iPriority: u32,
        0x60c spSupportBody: u32,
        0x630 spBumpedBody: u32,
        0x634 fBumpedForce: f32,
        0x638 spBumpedCharProxy: u32,
        0x63c LastManifold: u32,
        0x640 LastManifoldSize: u32,
        0x644 LastManifoldCapacity: u32,
        0x648 DamageImpacts: u32,
        0x64c DamageImpactsNext: u32,
    }
}

pub type Ctl = BhkCharacterController;

/// Four floats at `a`, bit for bit.
pub(super) fn load4(e: &Engine, a: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(a.wrapping_add(o)))
}

pub(super) fn store4(e: &mut Engine, a: u32, v: [f32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(a.wrapping_add(4 * crate::crt::small(lane)), value);
    }
}

/// `n` words from `src` to `dst` (`MOVAPS`/`MOV` copies).
pub(super) fn copy_words(e: &mut Engine, dst: u32, src: u32, n: u32) {
    for i in 0..n {
        let w = e.mem.u32(src.wrapping_add(4 * i));
        e.mem.set_u32(dst.wrapping_add(4 * i), w);
    }
}

/// Frees `bytes` at `block` through the current Havok allocator (slot 8).
fn havok_free(e: &mut Engine, block: u32, bytes: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 8, &args![block, bytes]);
}

// Typed from 00c6cba0
pub fn bhk_character_controller_update_state(e: &mut Engine, this: Ptr<Ctl>) {
    let wanted = e.get(this, Ctl::eWantState);
    if wanted != 0xb {
        e.set(this, Ctl::m_currentState, wanted);
        e.set(this, Ctl::eWantState, 0xb);
    }
}

// Typed from 00c6cbc0
pub fn fn_00c6cbc0(e: &mut Engine, this: Ptr<Ctl>, rot_mod: f32, time: f32) {
    let rot_mod = x87_quiet(rot_mod);
    let current = x87_quiet(e.get(this, Ctl::fRotMod)).abs();
    if current < rot_mod.abs() {
        e.set(this, Ctl::fRotMod, rot_mod);
        e.set(this, Ctl::fRotModTime, x87_quiet(time));
    }
}

// Typed from 00c6cc10
#[allow(clippy::neg_cmp_op_on_partial_ord)] // the x87 compare treats NaN as "not above 0"
pub fn bhk_character_controller_apply_rotation_modifier(
    e: &mut Engine,
    this: Ptr<Ctl>,
    value: f32,
    time: f32,
) -> f32 {
    let value = x87_quiet(value);
    let remaining = e.get(this, Ctl::fRotModTime);
    if !(0.0 < remaining) {
        e.set(this, Ctl::fRotMod, 0.0);
        return value;
    }
    let remaining = x87_quiet(remaining);
    let time = x87_quiet(time);
    let used = if remaining > time { time } else { remaining };
    let rot_mod = x87_load32(e.get(this, Ctl::fRotMod).to_bits());
    let product = x87_mul(rot_mod, x87_m32(used.to_bits()));
    let result = f32::from_bits(x87_store32(x87_add(f64::from(value), product)));
    let remaining_field = x87_m32(e.get(this, Ctl::fRotModTime).to_bits());
    let left = x87_store32(x87_sub(remaining_field, f64::from(time)));
    e.set(this, Ctl::fRotModTime, f32::from_bits(left));
    let decay: f64 = e.global(ROT_MOD_DECAY);
    let rot_mod = x87_load32(e.get(this, Ctl::fRotMod).to_bits());
    e.set(
        this,
        Ctl::fRotMod,
        f32::from_bits(x87_store32(x87_sub(rot_mod, decay))),
    );
    result
}

/// `double` 0.05 (as a float).
const ROT_MOD_DECAY: u32 = 0x0103_c7c8;

// Typed from 00c6cca0
pub fn fn_00c6cca0(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00c6ccc0
/// cdecl `(out, a, b)`: `out = a` with its first lane `a.x - b.x` (`SUBSS`).
pub fn fn_00c6ccc0(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr) {
    let mut v = load4(e, a.addr());
    v[0] -= e.mem.f32(b.addr());
    store4(e, out.addr(), v);
}

// Typed from 00c6cce0
pub fn fn_00c6cce0(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    let mut v = load4(e, a.addr());
    v[0] += e.mem.f32(b.addr());
    store4(e, out.addr(), v);
    out
}

// Typed from 00c6cd00
/// Copies the 0x30 bytes at `source` to `this` (three `MOVAPS`).
pub fn fn_00c6cd00(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_words(e, this.addr(), source.addr(), 12);
}

// Typed from 00c6cd30
/// Copies the 0x30 bytes at `source` to `this`; returns `this`.
pub fn fn_00c6cd30(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    copy_words(e, this.addr(), source.addr(), 12);
    this
}

// Typed from 00c6cd60
/// Copies the 0x40 bytes at `source` to `this`; returns `this`.
pub fn fn_00c6cd60(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    copy_words(e, this.addr(), source.addr(), 16);
    this
}

/// `bhkShapeCollection`'s RTTI.
const SHAPE_COLLECTION_RTTI: u32 = 0x0126_86d4;

// Typed from 00c6cd90
/// `bhkShapeCollection::GetRTTI` (Xbox PDB).
pub fn bhk_shape_collection_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    SHAPE_COLLECTION_RTTI
}

// Typed from 00c6cda0
pub fn bhk_shape_collection_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_2de0,
        crate::havok::lifecycle::bhk_shape_collection_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14u32)
        );
    }
    this
}

// Typed from 00c6cdc0
pub fn fn_00c6cdc0(e: &mut Engine, block: u32) {
    if block != 0 {
        havok_free(e, block, 0x80);
    }
}

/// `float` constants: `0.0`, `1.0`, `0.1`, `0.05`, `10.0` and pi/2.
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_TENTH: u32 = 0x0101_e2bc;
const FLOAT_TWENTIETH: u32 = 0x0101_81bc;
const FLOAT_TEN: u32 = 0x0101_7b78;
const FLOAT_HALF_PI: u32 = 0x0101_ff38;
/// `float` `0x7f7fffee` the collector reset stores as its distances.
const COLLECTOR_FAR: u32 = 0x0104_da48;

// Typed from 00c6cde0
pub fn fn_00c6cde0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let zero = e.global::<u32>(FLOAT_ZERO);
    let one = e.global::<u32>(FLOAT_ONE);
    e.mem.set_f32(me + 0x20, 1.0);
    e.mem.set_f32(me + 0x24, 0.0);
    let tenth = x87_quiet_bits(e.global::<u32>(FLOAT_TENTH));
    e.mem.set_u32(me + 0x28, tenth);
    e.mem.set_u32(me + 0x48, 0);
    e.mem.set_u32(me + 0x54, 4);
    e.mem.set_f32(me + 0x40, 0.0);
    e.mem.set_f32(me + 0x44, 0.0);
    e.mem.set_u32(me + 0x6c, 10);
    let twentieth = x87_quiet_bits(e.global::<u32>(FLOAT_TWENTIETH));
    e.mem.set_u32(me + 0x4c, twentieth);
    let ten = x87_quiet_bits(e.global::<u32>(FLOAT_TEN));
    e.mem.set_u32(me + 0x50, ten);
    for word in 0..8 {
        e.mem.set_u32(me + 4 * word, zero);
    }
    e.mem.set_u32(me + 0x58, ten);
    let far = x87_quiet_bits(e.global::<u32>(COLLECTOR_FAR));
    e.mem.set_u32(me + 0x5c, far);
    e.mem.set_u8(me + 0x70, 0);
    e.mem.set_f32(me + 0x60, 0.0);
    let half_pi = x87_quiet_bits(e.global::<u32>(FLOAT_HALF_PI));
    e.mem.set_u32(me + 0x64, half_pi);
    e.mem.set_f32(me + 0x68, 1.0);
    for (lane, word) in [zero, one, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(me + 0x30 + 4 * crate::crt::small(lane), word);
    }
}

/// Base constructor every `bhkRefObject`-derived constructor here starts with
/// (`00c87c30`: vtable `010c5b54`, clears `+8`).
/// `bhkCharacterProxy`'s vtable and object counter.
const VTABLE_CHARACTER_PROXY: u32 = 0x010c_45cc;
const COUNT_CHARACTER_PROXY: u32 = 0x0126_8340;

// Typed from 00c6ce80
pub fn fn_00c6ce80(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me, VTABLE_CHARACTER_PROXY);
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_3410,
        crate::havok::character_point_collector::bhk_character_point_collector_ctor(
            e,
            crate::word_as(me + 0x10),
            engine_core::Ptr::new(0)
        )
    );
    increment_count(e, COUNT_CHARACTER_PROXY);
    this
}

// Typed from 00c6cee0
/// `bhkCharacterProxy::QCinfoSize` (Xbox PDB): 0x80.
pub fn bhk_character_proxy_q_cinfo_size(_e: &mut Engine, _this: Ptr) -> u32 {
    0x80
}

// Typed from 00c6cef0
pub fn bhk_character_proxy_check_support(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    if this.addr() == 0 {
        return;
    }
    let proxy = e.mem.u32(this.addr() + 8);
    if proxy == 0 {
        return;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c110,
        crate::havok::bodies::un_mark_write(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_fd00,
        crate::havok::world_queries::hkp_character_proxy_check_support(
            e,
            crate::word_as(proxy),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c110,
        crate::havok::bodies::un_mark_write(e, crate::word_as(this))
    );
}

// Typed from 00c6cf30
pub fn bhk_character_proxy_integrate(e: &mut Engine, this: Ptr, step_info: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c110,
        crate::havok::bodies::un_mark_write(e, crate::word_as(this))
    );
    if this.addr() != 0 {
        let proxy = e.mem.u32(this.addr() + 8);
        if proxy != 0 {
            let owner = this.addr() + 0x10;
            e.with_stack(0x3dc, |e, collector| {
                typed_call!(crate::havok::FAMILY, 0x00cd_3410, crate::havok::character_point_collector::bhk_character_point_collector_ctor(e, crate::word_as(collector), crate::word_as(owner)));
                let world = e.vcall(this.addr(), 0x94, &args![]).u32();
                typed_call!(crate::havok::FAMILY, 0x00ca_fbd0, crate::havok::operations::hkp_character_proxy_integrate_with_collectors(e, crate::word_as(proxy), crate::word_as(step_info), crate::word_as(world.wrapping_add(0x10)), crate::word_as(collector), crate::word_as(owner)));
                typed_call!(crate::havok::FAMILY, 0x00cd_32b0, crate::havok::character_point_collector::bhk_character_point_collector_handle_collisions(e, crate::word_as(owner)));
                typed_call!(crate::havok::FAMILY, 0x00cd_3490, crate::havok::character_point_collector::bhk_character_point_collector_dtor(e, crate::word_as(collector)));
            });
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c110,
        crate::havok::bodies::un_mark_write(e, crate::word_as(this))
    );
}

// Typed from 00c6d010
pub fn bhk_character_proxy_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_bf50,
        crate::dispatch::object_callbacks::bhk_character_proxy_destroy(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x3e0u32)
        );
    }
    this
}

/// Vtables of the phantom base chain, the caching shape phantom and its object counters.
const VTABLE_WORLD_OBJECT: u32 = 0x0103_0394;
const VTABLE_PHANTOM: u32 = 0x0103_078c;
const VTABLE_SHAPE_PHANTOM: u32 = 0x0103_06b4;
const VTABLE_SIMPLE_SHAPE_PHANTOM: u32 = 0x0103_05dc;
const VTABLE_CACHING_SHAPE_PHANTOM: u32 = 0x010c_4694;
const VTABLE_COLLISION_BOX: u32 = 0x010c_477c;
const COUNT_WORLD_OBJECT: u32 = 0x0126_810c;
const COUNT_PHANTOM: u32 = 0x0126_8238;
const COUNT_SHAPE_PHANTOM: u32 = 0x0126_8208;
const COUNT_SIMPLE_SHAPE_PHANTOM: u32 = 0x0126_822c;
const COUNT_CACHING_SHAPE_PHANTOM: u32 = 0x0126_85a0;

/// The inlined `bhkWorldObject`/`bhkPhantom`/`bhkShapePhantom` constructor chain.
fn construct_shape_phantom_bases(e: &mut Engine, me: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(me))
    );
    e.mem.set_u32(me, VTABLE_WORLD_OBJECT);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    increment_count(e, COUNT_WORLD_OBJECT);
    e.mem.set_u32(me, VTABLE_PHANTOM);
    increment_count(e, COUNT_PHANTOM);
    e.mem.set_u32(me, VTABLE_SHAPE_PHANTOM);
    increment_count(e, COUNT_SHAPE_PHANTOM);
    e.mem.set_u8(me + 0x14, 0);
}

// Typed from 00c6d040
pub fn bhk_caching_shape_phantom_construct(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let me = this.addr();
    construct_shape_phantom_bases(e, me);
    e.mem.set_u32(me, VTABLE_CACHING_SHAPE_PHANTOM);
    typed_call!(
        FAMILY,
        0x00cc_2530,
        super::caching_shape_phantom::bhk_caching_shape_phantom_init(
            e,
            this.cast(),
            Ptr::new(info)
        )
    );
    increment_count(e, COUNT_CACHING_SHAPE_PHANTOM);
    e.mem.set_u8(me + 0x14, 0);
    this
}

// Typed from 00c6d0e0
/// `bhkCachingShapePhantom::GetRTTI` (Xbox PDB).
pub fn bhk_caching_shape_phantom_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0126_85a4
}

// Typed from 00c6d0f0
/// Returns 0x60 (a size query; the slot is not named in the map).
pub fn fn_00c6d0f0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x60
}

// Typed from 00c6d100
pub fn bhk_caching_shape_phantom_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cc_2350,
        super::caching_shape_phantom::bhk_caching_shape_phantom_destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x18u32)
        );
    }
    this
}

// Typed from 00c6d120
/// True when the `hkpCharacterContext` (+0x3E0) state is 4, 5 or 6.
pub fn fn_00c6d120(e: &mut Engine, this: Ptr<Ctl>) -> bool {
    let state = typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(e, crate::word_as(this.addr() + 0x3e0))
    );
    matches!(state, 4..=6)
}

// Typed from 00c6d150
/// Clears `PushDelta` and `iPushCount` when `iPushCount` is not 0.
pub fn fn_00c6d150(e: &mut Engine, this: Ptr<Ctl>) {
    if e.get(this, Ctl::iPushCount) != 0 {
        for word in 0..4 {
            e.mem.set_u32(this.addr() + 0x580 + 4 * word, 0);
        }
        e.set(this, Ctl::iPushCount, 0);
    }
}

// Typed from 00c6d170
pub fn hkp_closest_cd_point_collector_reset(e: &mut Engine, this: Ptr) {
    let far = x87_quiet_bits(e.global::<u32>(COLLECTOR_FAR));
    e.mem.set_u32(this.addr() + 0x30, 0);
    e.mem.set_u32(this.addr() + 0x2c, far);
    e.mem.set_u32(this.addr() + 4, far);
}

// Typed from 00c6d190
pub fn fn_00c6d190(e: &mut Engine, this: Ptr) -> Ptr {
    construct_shape_phantom_bases(e, this.addr());
    e.mem.set_u32(this.addr(), VTABLE_SIMPLE_SHAPE_PHANTOM);
    increment_count(e, COUNT_SIMPLE_SHAPE_PHANTOM);
    e.mem.set_u8(this.addr() + 0x14, 0);
    this
}

// Typed from 00c6d1e0
pub fn fn_00c6d1e0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_d190, fn_00c6d190(e, this));
    e.mem.set_u32(this.addr(), VTABLE_COLLISION_BOX);
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_e9f0,
        crate::havok::collision_box::bhk_collision_box_init(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

/// `bhkCollisionBox`'s RTTI and destructor.
const COLLISION_BOX_RTTI: u32 = 0x0126_8444;
/// `MemoryManager` deallocation (`00aa4060`, `this` = the manager at `011f6238`).
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;

// Typed from 00c6d250
/// `bhkCollisionBox::GetRTTI` (Xbox PDB).
pub fn bhk_collision_box_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    COLLISION_BOX_RTTI
}

// Typed from 00c6d260
pub fn bhk_collision_box_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_e880,
        crate::havok::collision_box::bhk_collision_box_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 && this.addr() != 0 {
        let offset = e.mem.u8(this.addr().wrapping_sub(1));
        let block = this.addr().wrapping_sub(u32::from(offset));
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    this
}

/// `bhkListShape`'s RTTI, vtable, `Init` and destructor.
const LIST_SHAPE_RTTI: u32 = 0x0126_81a8;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SHAPE_COLLECTION: u32 = 0x010c_44e4;
const VTABLE_LIST_SHAPE: u32 = 0x010c_485c;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SHAPE_COLLECTION: u32 = 0x0126_86d0;
const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;

// Typed from 00c6d290
pub fn fn_00c6d290(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let me = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me, VTABLE_SHAPE);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(me, VTABLE_SHAPE_COLLECTION);
    increment_count(e, COUNT_SHAPE_COLLECTION);
    e.mem.set_u32(me, VTABLE_LIST_SHAPE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_b090,
        crate::havok::world_shapes::bhk_list_shape_init(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    increment_count(e, COUNT_LIST_SHAPE);
    this
}

// Typed from 00c6d310
/// `bhkListShape::GetRTTI` (Xbox PDB).
pub fn bhk_list_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    LIST_SHAPE_RTTI
}

// Typed from 00c6d320
pub fn bhk_list_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_adf0,
        crate::havok::lifecycle::bhk_list_shape_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14u32)
        );
    }
    this
}

/// Globals the static tear-downs release.
const STATIC_REFERENCED_OBJECT: u32 = 0x0126_7bb8;
const STATIC_NI_POINTER: u32 = 0x0126_7be0;
/// `kernel32` `InterlockedDecrement` import slot.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// `NiPointer` release: `InterlockedDecrement(&object->m_uiRefCount)`, then
/// `DeleteThis` (slot 4) when it reached 0.
pub(in crate::havok) fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}

// Typed from 00c6d340
pub fn fn_00c6d340(e: &mut Engine) {
    let (word, saved) = enter_scope(e);
    let object: u32 = e.global(STATIC_REFERENCED_OBJECT);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c6d3c0
pub fn fn_00c6d3c0(e: &mut Engine) {
    let object: u32 = e.global(STATIC_NI_POINTER);
    if object != 0 {
        release_ni_object(e, object);
        e.set_global(STATIC_NI_POINTER, 0u32);
    }
}

const UN_MARK_READ: u32 = 0x00c8_9720;

// Typed from 00c6d3f0
pub fn bhk_character_controller_set_shape(
    e: &mut Engine,
    this: Ptr<Ctl>,
    shape: u32,
    _unused_2: u32,
) -> bool {
    let proxy = e.get(this, Ctl::phkObject);
    if proxy == 0 {
        return false;
    }
    let phantom = typed_call!(
        crate::havok::FAMILY,
        0x00ca_c980,
        crate::havok::bodies::proxy_phantom(e, crate::word_as(proxy))
    );
    if phantom == 0 {
        return false;
    }
    let hk_shape = if shape != 0 { e.mem.u32(shape + 8) } else { 0 };
    if e.mem.u32(phantom + 0x10) == hk_shape {
        return false;
    }
    let proxy = e.get(this, Ctl::phkObject);
    let world = e.mem.u32(phantom + 8);
    if proxy != 0 {
        e.call(UN_MARK_READ, &args![this]);
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c910,
            crate::havok::methods::hkp_character_proxy_get_position(e, crate::word_as(proxy))
        );
        e.call(UN_MARK_READ, &args![this]);
    }
    if world != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_2c70,
            crate::havok::hkpworld_h::remove_phantom(
                e,
                crate::word_as(world),
                crate::word_as(phantom)
            )
        );
    }
    let hk_shape = if shape != 0 { e.mem.u32(shape + 8) } else { 0 };
    e.vcall(phantom, 0xc, &args![hk_shape]);
    if world != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(
                e,
                crate::word_as(world),
                crate::word_as(phantom)
            )
        );
    }
    true
}

// Typed from 00c6d4a0
pub fn fn_00c6d4a0(e: &mut Engine, this: Ptr<Ctl>) {
    let collision_box = e.get(this, Ctl::spCollisionBox);
    if collision_box != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00cb_e8d0,
            crate::havok::collision_box::bhk_collision_box_update(e, crate::word_as(collision_box))
        );
    }
}

/// `float` global: `1 / (float at 011b0194)`, set by the static initializer `00fbccd0`.
const INVERSE_SCALE: u32 = 0x0126_7bcc;

// Typed from 00c6d4b0
/// Sets `eWantState` to 1 and `fJumpHeight` to `height` times the inverse scale.
pub fn fn_00c6d4b0(e: &mut Engine, this: Ptr<Ctl>, height: f32) {
    let scale = e.global::<f32>(INVERSE_SCALE);
    e.set(this, Ctl::eWantState, 1);
    e.set(
        this,
        Ctl::fJumpHeight,
        crate::native::to_float(scale as f64 * height as f64),
    );
}

/// The 16-byte vector at `01267e30` (zero in the exe).
const ZERO_VECTOR: u32 = 0x0126_7e30;
const LAYER_CALLBACK: u32 = 0x0126_7bc8;
/// Property key `00c6d900` looks for.
const PROPERTY_KEY: u32 = 0x1300;
/// The vector `00c6d9f0` copies three times.
const POINT_DEFAULT: u32 = 0x011f_426c;
/// `hkpCdPointCollector`'s vtable.
const VTABLE_CD_POINT_COLLECTOR: u32 = 0x0104_da3c;

// Typed from 00c6d5c0
#[allow(clippy::neg_cmp_op_on_partial_ord)] // the x87 compare treats NaN as "not above 0"
pub fn bhk_character_controller_apply_velocity_mod(e: &mut Engine, this: Ptr<Ctl>) {
    let time = e.get(this, Ctl::fVelocityTime);
    if !(0.0 < time) {
        copy_words(e, this.addr() + 0x500, ZERO_VECTOR, 4);
        return;
    }
    if e.get(this, Ctl::iFlags) & 0x1800 != 0 {
        return;
    }
    let modifier = load4(e, this.addr() + 0x500);
    let velocity = load4(e, this.addr() + 0x4f0);
    let out: [f32; 4] = std::array::from_fn(|lane| time * modifier[lane] + velocity[lane]);
    store4(e, this.addr() + 0x4f0, out);
}

// Typed from 00c6d620
pub fn fn_00c6d620(e: &mut Engine, source: Ptr, transform: u32, out: u32) {
    let s = source.addr();
    e.with_stack(0x10, |e, point| {
        copy_words(e, point.addr(), s + 0x20, 4);
        let z = crate::native::to_float(e.mem.f32(s + 0x10) as f64 + e.mem.f32(s + 0x28) as f64);
        e.mem.set_f32(point.addr() + 8, z);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            super::maths::set_transformed_pos(e, Ptr::new(out), Ptr::new(transform), point)
        );
    });
}

// Typed from 00c6d670
pub fn fn_00c6d670(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (t, s) = (this.addr(), source.addr());
    copy_words(e, t, s, 8);
    for o in [0x20, 0x24, 0x28, 0x2c] {
        let w = x87_quiet_bits(e.mem.u32(s + o));
        e.mem.set_u32(t + o, w);
    }
    let w = e.mem.u32(s + 0x30);
    e.mem.set_u32(t + 0x30, w);
    this
}

// Typed from 00c6d770
pub fn fn_00c6d770(e: &mut Engine, this: Ptr<Ctl>, value: u32) {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5ce0,
            crate::havok::world_object::set_filter_group(
                e,
                crate::word_as(phantom),
                crate::word_as(value)
            )
        );
    }
    let collision_box = e.get(this, Ctl::spCollisionBox);
    if collision_box != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5ce0,
            crate::havok::world_object::set_filter_group(
                e,
                crate::word_as(collision_box),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00c6d7a0
pub fn bhk_character_controller_set_ni_object(e: &mut Engine, this: Ptr<Ctl>, object: u32) {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5c10,
            crate::havok::world_object::set_av_object(
                e,
                crate::word_as(phantom),
                crate::word_as(object),
                0u32
            )
        );
    }
    let collision_box = e.get(this, Ctl::spCollisionBox);
    if collision_box != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5c10,
            crate::havok::world_object::set_av_object(
                e,
                crate::word_as(collision_box),
                crate::word_as(object),
                0u32
            )
        );
    }
}

// Typed from 00c6d7e0
pub fn fn_00c6d7e0(e: &mut Engine, shape: u32, check: u8, fallback: u8, layer: i32) -> u8 {
    if check == 0 {
        return u8::from(fallback != 0);
    }
    if shape == 0 {
        return check;
    }
    let hk = e.mem.u32(shape + 8);
    if hk == 0 {
        return check;
    }
    let number = if layer == -1 {
        e.mem.u32(hk + 0x10) & 0x1f
    } else {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_4f10,
            crate::havok::methods::bhkshape_get_slot(e, crate::word_as(hk), crate::word_as(layer))
        )
    };
    let callback: u32 = e.global(LAYER_CALLBACK);
    let blocked = if callback != 0 {
        e.call(callback, &args![number]).u8()
    } else {
        0
    };
    u8::from(blocked == 0)
}

/// Whether the Havok world object `hk` has a property with `key`.
fn has_property(e: &Engine, hk: u32, key: u32) -> bool {
    let count = e.mem.i32(hk + 0x7c);
    let data = e.mem.u32(hk + 0x78);
    let mut index = 0;
    while index < count {
        if e.mem.u32(data.wrapping_add((index as u32) << 4)) == key {
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 00c6d8a0
pub fn fn_00c6d8a0(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let hk = e.mem.u32(this.addr() + 8);
    if hk == 0 {
        return false;
    }
    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    let found = has_property(e, hk, key);
    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    found
}

// Typed from 00c6d900
pub fn fn_00c6d900(e: &mut Engine, object: u32) -> u32 {
    if object == 0 || !has_property(e, object, PROPERTY_KEY) {
        return 0;
    }
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00c6_d840,
            super::bodies::get_property(e, Ptr::new(object), out, PROPERTY_KEY, 0)
        );
        let target = e.mem.u32(out.addr());
        e.mem.u32(target.wrapping_add(0xc0))
    })
}

// Typed from 00c6d960
pub fn bhk_character_controller_get_shape(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let kind = e.get(this, Ctl::eShapeType);
    if kind < 2 {
        let slot = (this.addr() + Ctl::spShapes.off).wrapping_add((kind as u32).wrapping_mul(4));
        e.mem.u32(slot)
    } else {
        0
    }
}

// Typed from 00c6d9c0
pub fn hkp_closest_cd_point_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CD_POINT_COLLECTOR);
    if flags & 1 != 0 {
        havok_free(e, this.addr(), 0x80);
    }
    this
}

// Typed from 00c6d9f0
pub fn fn_00c6d9f0(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0);
    for copy in 0..3 {
        copy_words(e, me + 4 + 12 * copy, POINT_DEFAULT, 3);
    }
    this
}

const BLOCKING_MASS: u32 = 0x0126_7bc0;

// Typed from 00c6dec0
pub fn bhk_character_controller_find_bs_reference(e: &mut Engine, key: u32, object: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00c6_d840,
            super::bodies::get_property(e, Ptr::new(object), out, key, 0)
        );
        e.mem.u32(out.addr())
    })
}

// Typed from 00c6def0
pub fn fn_00c6def0(e: &mut Engine, body: u32) -> bool {
    if body == 0 {
        return false;
    }
    let motion_type = u32::from(e.mem.u8(body + 0xe8));
    let passes = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), motion_type);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_cce0,
            crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(slot))
        )
    });
    if passes {
        let mass = x87_quiet(engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6430, crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e,crate::word_as(body + 0xe0)); registers body + 0xe0).f32());
        let limit: f32 = e.global(BLOCKING_MASS);
        if limit < mass {
            return true;
        }
    }
    e.mem.u32(body + 0x2c) & 0x7f == 6
}

// Typed from 00c6e030
pub fn fn_00c6e030(e: &mut Engine, this: Ptr) {
    if this.addr() == 0 {
        return;
    }
    let proxy = e.mem.u32(this.addr() + 8);
    if proxy != 0 {
        let part = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_c900,
            crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
        )
        .addr();
        e.mem.set_u32(part.wrapping_add(4), 0);
    }
}

// Typed from 00c6e050
pub fn fn_00c6e050(e: &mut Engine, this: Ptr<Ctl>, key: u32, value: i32) {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom == 0
        || engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_d8a0,
            fn_00c6d8a0(e, Ptr::new(phantom), key)
        )
    {
        return;
    }
    let hk = e.mem.u32(phantom + 8);
    if hk != 0 {
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words phantom);
        let high = (value >> 31) as u32;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_2be0,
            crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_add_property(
                e,
                crate::word_as(hk),
                crate::word_as(key),
                crate::word_as(value as u32),
                crate::word_as(high)
            )
        );
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words phantom);
    }
}

// Typed from 00c6e2e0
/// Adds the step's delta time (`+0x4E8`) to `fFallTime`.
pub fn fn_00c6e2e0(e: &mut Engine, this: Ptr<Ctl>) {
    let sum = crate::native::to_float(
        e.get(this, Ctl::StepDeltaTime) as f64 + e.get(this, Ctl::fFallTime) as f64,
    );
    e.set(this, Ctl::fFallTime, sum);
}

// Typed from 00c6fd20
/// The word at `+0xC` of `spSupportBody`, 0 without one.
pub fn fn_00c6fd20(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let body = e.get(this, Ctl::spSupportBody);
    if body != 0 {
        e.mem.u32(body + 0xc)
    } else {
        0
    }
}

// Typed from 00c6fd40
/// The word at `+0xC` of `spBumpedBody`, 0 without one.
pub fn fn_00c6fd40(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let body = e.get(this, Ctl::spBumpedBody);
    if body != 0 {
        e.mem.u32(body + 0xc)
    } else {
        0
    }
}

// Typed from 00c6fd60
pub fn fn_00c6fd60(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let proxy = e.get(this, Ctl::spBumpedCharProxy);
    if proxy != 0 {
        e.mem.u32(proxy + 0xc0)
    } else {
        0
    }
}

/// Frees an `hkArray` (`array`: data, size, capacity-and-flags) as its inlined destructor
/// does: size 0, the buffer (`capacity * element` bytes) freed through the Havok
/// allocator's slot 0x10 unless the flags word is negative, then pointer 0 and capacity
/// word 0x80000000.
fn free_hk_array(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.mem.set_u32(array.wrapping_add(4), 0);
    let capacity = e.mem.i32(array.wrapping_add(8));
    if capacity >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity as u32 & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
}

// Typed from 00c72210
/// Frees the `hkArray` of 8-byte entries at `+0xC`.
pub fn fn_00c72210(e: &mut Engine, this: Ptr) {
    free_hk_array(e, this.addr() + 0xc, 8);
}

// Typed from 00c71120
/// Frees the two word arrays of `this` (`hkArray`s at `+0x10` and `+4`, in that order).
pub fn fn_00c71120(e: &mut Engine, this: Ptr) {
    free_hk_array(e, this.addr() + 0x10, 4);
    free_hk_array(e, this.addr() + 4, 4);
}

/// `hkpAllCdPointCollector`'s vtable.
const VTABLE_ALL_CD_POINT_COLLECTOR: u32 = 0x0104_da28;
/// `float` start-point tolerance of the projectile cast (written twice).
const CAST_TOLERANCE: u32 = 0x0104_da4c;

// Typed from 00c72250
pub fn bhk_character_controller_move_as_projectile(e: &mut Engine, this: Ptr<Ctl>, time: f32) {
    let flags = e.get(this, Ctl::iFlags);
    if (flags >> 0x13) & 1 == 0 || e.get(this, Ctl::spShapePhantom) == 0 {
        e.with_stack(0x10, |e, position| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_e300,
                bhk_character_controller_get_position_ov2(e, this, position)
            );
            let velocity = load4(e, this.addr() + 0x4f0);
            let p = load4(e, position.addr());
            let target: [f32; 4] = std::array::from_fn(|lane| time * velocity[lane] + p[lane]);
            store4(e, position.addr(), target);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_e390,
                bhk_character_controller_set_position_ov2(e, this, position)
            );
        });
        return;
    }
    e.with_stack(0x3d0, |e, frame| {
        let position = frame.addr();
        let input = position + 0x10;
        let collector = position + 0x30;
        let far = x87_quiet_bits(e.global::<u32>(COLLECTOR_FAR));
        e.mem.set_u32(collector + 4, far);
        e.mem.set_u32(collector, VTABLE_ALL_CD_POINT_COLLECTOR);
        e.mem.set_u32(collector + 0x10, collector + 0x20);
        e.mem.set_u32(collector + 0x18, 0x8000_0008);
        e.mem.set_u32(collector + 0x14, 0);
        let tolerance = x87_quiet_bits(e.global::<u32>(CAST_TOLERANCE));
        e.mem.set_u32(input + 0x10, tolerance);
        e.mem.set_u32(input + 0x14, tolerance);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_e300,
            bhk_character_controller_get_position_ov2(e, this, frame)
        );
        let velocity = load4(e, this.addr() + 0x4f0);
        let p = load4(e, position);
        let target: [f32; 4] = std::array::from_fn(|lane| p[lane] + velocity[lane] * time);
        store4(e, input, target);
        let phantom = e.get(this, Ctl::spShapePhantom);
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_eba0,
            crate::havok::camera_caster::world_linear_cast(
                e,
                crate::word_as(phantom),
                crate::word_as(position),
                crate::word_as(input),
                crate::word_as(collector),
                0u32
            )
        );
        if e.mem.i32(collector + 0x14) > 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_bad0,
                crate::havok::entity_simulation::hkp_all_cd_point_collector_sort_hits(
                    e,
                    crate::word_as(collector)
                )
            );
            let mut index = 0;
            let mut offset = 0u32;
            while index < e.mem.i32(collector + 0x14) {
                let hits = e.mem.u32(collector + 0x10);
                e.vcall(
                    this.addr() + 0x410,
                    8,
                    &args![0u32, hits.wrapping_add(offset)],
                );
                index += 1;
                offset += 0x70;
            }
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_e390,
            bhk_character_controller_set_position_ov2(e, this, Ptr::new(input))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_11b0,
            crate::havok::camera_caster::all_cd_point_collector_destructor(
                e,
                crate::word_as(collector)
            )
        );
    });
}

/// The last object of the `+0xC` parent chain starting at `object`.
fn root_of(e: &Engine, object: u32) -> u32 {
    let mut root = object;
    loop {
        let parent = e.mem.u32(root + 0xc);
        if parent == 0 {
            return root;
        }
        root = parent;
    }
}

/// `float` 100.0, the `double` 31.0 and the 16-bit counter `00c6da50` advances.
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const THIRTY_ONE: u32 = 0x0103_5828;
const FILTER_COUNTER: u32 = 0x011b_0808;
/// Vtables of `bhkCharacterStateClimbing` and `bhkCharacterStateFlying` (RTTI).
const VTABLE_STATE_CLIMBING: u32 = 0x010c_4944;
const VTABLE_STATE_FLYING: u32 = 0x010c_496c;
/// `hkReferencedObject` reference counting (`00c90510` takes one, `00c905b0` releases).
const ADD_REFERENCE: u32 = 0x00c9_0510;

/// A Havok object of `bytes` bytes from the current allocator (slot 4), its `+4`
/// half-word set to the size, as the inlined `hkReferencedObject` operator new does.
fn havok_new(e: &mut Engine, bytes: u16) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![u32::from(bytes)]).u32();
    e.mem.set_u16(block.wrapping_add(4), bytes);
    block
}

// Typed from 00c6da50
pub fn fn_00c6da50(e: &mut Engine, this: Ptr, with_states: u8) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_cde0, fn_00c6cde0(e, this));
    e.mem.set_u32(me + 0x80, 0);
    e.mem.set_u32(me + 0x84, 0);
    e.mem.set_f32(me + 0x8c, 0.0);
    e.mem.set_u32(me + 0x88, 0);
    e.mem.set_f32(me + 0x90, 1.0);
    for byte in 0x95..=0x98 {
        e.mem.set_u8(me + byte, 0);
    }
    for word in [0x9c, 0xa0, 0xa4] {
        e.mem.set_u32(me + word, 0);
    }
    let thirty_one: f64 = e.global(THIRTY_ONE);
    let wall = (x87_step(e.global::<f32>(INVERSE_SCALE) as f64) * thirty_one).single();
    e.mem.set_f32(me + 0xa8, wall);
    e.mem.set_u32(me + 0xb0, 1);
    e.mem.set_u32(me + 0xb4, 0);
    e.mem.set_f32(me + 0xac, 1.0);
    let (word, saved) = enter_scope(e);
    let mut group = e.global::<u32>(FILTER_COUNTER).wrapping_add(1) & 0xffff;
    e.set_global(FILTER_COUNTER, group);
    if group == 0 {
        group = 10;
        e.set_global(FILTER_COUNTER, group);
    }
    let hundred = x87_quiet_bits(e.global::<u32>(FLOAT_HUNDRED));
    e.mem.set_u32(me + 0x58, hundred);
    e.mem.set_u32(me + 0x84, (group << 16) | 0x1e);
    e.mem.set_u32(me + 0x54, 4);
    copy_words(e, me, ZERO_VECTOR, 4);
    e.mem.set_f32(me + 0x24, 0.0);
    e.mem.set_f32(me + 0x40, 0.0);
    copy_words(e, me + 0x10, ZERO_VECTOR, 4);
    e.mem.set_f32(me + 0x44, 0.0);
    e.mem.set_u32(me + 0x48, 0);
    e.mem.set_f32(me + 0x20, 1.0);
    if with_states != 0 {
        if e.global::<u32>(STATIC_REFERENCED_OBJECT) == 0 {
            let block = havok_new(e, 0x34);
            let manager = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cb_c460,
                crate::dispatch::runtime_objects::hkp_character_state_manager_destruct(
                    e,
                    crate::word_as(block)
                )
            ))
            .u32();
            e.set_global(STATIC_REFERENCED_OBJECT, manager);
            const SHORT_STATE: u16 = 8;
            const EXTENDED_STATE: u16 = SHORT_STATE + 4;
            let block = havok_new(e, EXTENDED_STATE);
            let state = typed_call!(
                super::FAMILY,
                0x00cd_47e0,
                super::lifecycle::construct_character_state_0(e, block)
            );
            register_state(e, state, 0);
            let block = havok_new(e, SHORT_STATE);
            let state = typed_call!(
                super::FAMILY,
                0x00cd_44c0,
                super::lifecycle::construct_character_state_5(e, block)
            );
            register_state(e, state, 5);
            let block = havok_new(e, SHORT_STATE);
            let state = typed_call!(
                super::FAMILY,
                0x00cd_4260,
                super::lifecycle::construct_character_state_1(e, block)
            );
            register_state(e, state, 1);
            let block = havok_new(e, EXTENDED_STATE);
            let state = typed_call!(
                crate::havok::FAMILY,
                0x00cd_3f90,
                crate::havok::methods::construct(e, crate::word_as(block))
            );
            register_state(e, state, 2);
            for (vtable, slot) in [(VTABLE_STATE_CLIMBING, 3u32), (VTABLE_STATE_FLYING, 4)] {
                let state = havok_new(e, 8);
                e.mem.set_u16(state.wrapping_add(6), 1);
                e.mem.set_u32(state, vtable);
                register_state(e, state, slot);
            }
            let block = havok_new(e, 8);
            let state = typed_call!(
                crate::havok::FAMILY,
                0x00cd_3c90,
                crate::havok::character_states::fn_00cd3c90(e, crate::word_as(block))
            )
            .addr();
            register_state(e, state, 6);
        }
        let manager: u32 = e.global(STATIC_REFERENCED_OBJECT);
        if manager != 0 {
            e.call(ADD_REFERENCE, &args![manager]);
        }
        let old = e.mem.u32(me + 0xa4);
        if old != 0 {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        e.mem.set_u32(me + 0xa4, manager);
    }
    e.mem.set_u32(word, saved);
    this
}

/// `00cbc4e0(state, slot)` on the shared state manager, then the state's own reference
/// dropped.
fn register_state(e: &mut Engine, state: u32, slot: u32) {
    let manager: u32 = e.global(STATIC_REFERENCED_OBJECT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_c4e0,
        crate::dispatch::components::update_referenced_object_add_reference(
            e,
            crate::word_as(manager),
            crate::word_as(state),
            crate::word_as(slot)
        )
    );
    e.call(REMOVE_REFERENCE, &args![state]);
}

// Typed from 00c6df60
pub fn fn_00c6df60(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let block = e.vcall(allocator, 4, &args![0xc0u32]).u32();
        let info = if block != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_da50,
                fn_00c6da50(e, Ptr::new(block), 1)
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(me + 0xc, info);
        if e.mem.u32(me + 8) != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00ca_bfd0,
                crate::dispatch::methods::invoke_proxy_fill_info(
                    e,
                    crate::word_as(this),
                    crate::word_as(info)
                )
            );
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00c70830
pub fn bhk_character_controller_set_shape_type(e: &mut Engine, this: Ptr<Ctl>, shape_type: i32) {
    if e.get(this, Ctl::eShapeType) == shape_type || shape_type >= 2 {
        return;
    }
    let slot = (this.addr() + 0x5a4).wrapping_add((shape_type as u32).wrapping_mul(4));
    if e.mem.u32(slot) == 0 {
        return;
    }
    let displayed = (e.get(this, Ctl::iFlags) >> 0xf) & 1 != 0;
    if displayed {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_ffc0,
            bhk_character_controller_kill_display_geometry(e, this)
        );
    }
    e.set(this, Ctl::eShapeType, shape_type);
    let position = typed_call!(
        crate::havok::FAMILY,
        0x0062_1a40,
        crate::havok::camera_caster::character_proxy_hk_position(e, crate::word_as(this))
    );
    let shape = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d960,
        bhk_character_controller_get_shape(e, this)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d3f0,
        bhk_character_controller_set_shape(e, this, shape, position)
    );
    if displayed {
        e.vcall(this.addr(), 0xd0, &args![0u32]);
    }
}

// Typed from 00c708a0
pub fn bhk_character_controller_set_size(e: &mut Engine, this: Ptr<Ctl>, size: f32) {
    if e.get(this, Ctl::iFlags) & 1 != 0 {
        return;
    }
    let half: f64 = e.global(HALF);
    let limit = (x87_step(e.get(this, Ctl::fHeight) as f64) * half).value();
    let wanted = if size as f64 > limit {
        crate::native::to_float(limit)
    } else {
        size
    };
    let wanted = if 0.0 < wanted || wanted.is_nan() {
        wanted
    } else {
        e.get(this, Ctl::fRadius)
    };
    let wanted = x87_quiet(wanted);
    if e.get(this, Ctl::fDestRadius) == wanted {
        return;
    }
    if e.get(this, Ctl::eSizedShapeType) == 2 {
        let current = e.get(this, Ctl::eShapeType);
        e.set(this, Ctl::eSizedShapeType, current);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_0830,
            bhk_character_controller_set_shape_type(e, this, 0)
        );
    }
    e.set(this, Ctl::eSize, 2);
    e.set(this, Ctl::fDestRadius, wanted);
}

const HUNDREDTH: u32 = 0x0101_6408;
const DEBUG_ALPHA: u32 = 0x010c_44ac;

/// The world at `+0x350` of the Havok world the phantom is in, or 0.
fn proxy_world(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let proxy = e.get(this, Ctl::phkObject);
    let phantom = if proxy != 0 {
        typed_call!(
            FAMILY,
            0x00ca_c980,
            super::bodies::proxy_phantom(e, Ptr::new(proxy))
        )
    } else {
        0
    };
    let world = e.mem.u32(phantom.wrapping_add(8));
    if world != 0 {
        e.mem.u32(world + 0x350)
    } else {
        0
    }
}

/// `hkColor::rgbFromFloats(1, 1, 0, 0.75)` given to `bhkWorld::SetDebugObjectColor` for
/// the phantom.
pub(super) fn set_phantom_debug_color(e: &mut Engine, world: u32, phantom: u32) {
    let alpha = x87_quiet_bits(e.global::<u32>(DEBUG_ALPHA));
    let one = 1.0f32.to_bits();
    let color = engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_bb30, crate::havok::command_and_memory_ops::hkcolor_service::hk_color_rgb_from_floats(e,crate::word_as(one),crate::word_as(one),crate::word_as(0.0f32.to_bits()),crate::word_as(alpha)); registers one, one, 0.0f32.to_bits(), alpha)
        .u32();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_8e30,
        crate::havok::components::bhk_world_set_debug_object_color(
            e,
            crate::word_as(world),
            crate::word_as(phantom),
            crate::word_as(color)
        )
    );
}

// Typed from 00c70c90
pub fn bhk_character_controller_set_world(e: &mut Engine, this: Ptr<Ctl>, world: u32) {
    let current = proxy_world(e, this);
    if current == world {
        return;
    }
    if current != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c680,
            crate::havok::character_proxy::fn_00cac680(e, crate::word_as(this))
        );
        for field in [Ctl::spShapePhantom, Ctl::spCollisionBox] {
            let object = e.get(this, field);
            if object != 0 {
                e.vcall(object, 0xa0, &args![]);
            }
        }
    }
    let proxy = e.get(this, Ctl::phkObject);
    if proxy != 0 {
        let part = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_c900,
            crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
        )
        .addr();
        e.mem.set_u32(part.wrapping_add(4), 0);
    }
    if world == 0 {
        return;
    }
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom != 0 {
        let flags = e.get(this, Ctl::iFlags);
        if flags & 1 == 0 && (flags >> 0x14) & 1 == 0 {
            let hundredth: f64 = e.global(HUNDREDTH);
            let size = (x87_step(e.global::<f32>(INVERSE_SCALE) as f64) * hundredth).single();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_08a0,
                bhk_character_controller_set_size(e, this, size)
            );
            let radius = (x87_step(e.global::<f32>(INVERSE_SCALE) as f64) * hundredth).single();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_e180,
                bhk_character_controller_set_radius(e, this, radius)
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_08a0,
                bhk_character_controller_set_size(e, this, 0.0)
            );
        }
        e.vcall(phantom, 0x9c, &args![world]);
        let phantom = e.get(this, Ctl::spShapePhantom);
        set_phantom_debug_color(e, world, phantom);
    }
    let collision_box = e.get(this, Ctl::spCollisionBox);
    if collision_box != 0 {
        e.vcall(collision_box, 0x9c, &args![world]);
    }
}

/// `double` 5.0.
const FIVE: u32 = 0x0102_0998;

// Typed from 00c70940
pub fn bhk_character_controller_change_size(e: &mut Engine, this: Ptr<Ctl>, rate: f32) {
    if e.get(this, Ctl::eSize) != 2 {
        return;
    }
    let shape = e.get(this, Ctl::spShapes);
    let capsule = if shape != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(shape),
                crate::word_as(CAPSULE_SHAPE_RTTI)
            )
        )
        .addr()
    } else {
        0
    };
    let target = if capsule == 0 {
        x87_quiet(e.get(this, Ctl::fDestRadius))
    } else {
        step_capsule_radius(e, this, capsule, rate)
    };
    if e.get(this, Ctl::fDestRadius) != target {
        return;
    }
    if e.get(this, Ctl::fRadius) != target {
        e.set(this, Ctl::eSize, 1);
        return;
    }
    let sized = e.get(this, Ctl::eSizedShapeType);
    if sized != 2 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_0830,
            bhk_character_controller_set_shape_type(e, this, sized)
        );
        e.set(this, Ctl::eSizedShapeType, 2);
    }
    e.set(this, Ctl::eSize, 0);
}

fn step_capsule_radius(e: &mut Engine, this: Ptr<Ctl>, capsule: u32, rate: f32) -> f32 {
    let rate = if (e.get(this, Ctl::iFlags) >> 0x14) & 1 != 0 {
        x87_quiet(e.global::<f32>(FLOAT_HUNDRED))
    } else {
        rate
    };
    let hk = e.mem.u32(capsule + 8);
    let current = if hk != 0 {
        x87_quiet(e.mem.f32(hk + 0x10))
    } else {
        x87_quiet(e.global::<f32>(DEFAULT_RADIUS))
    };
    let five: f64 = e.global(FIVE);
    let step = (x87_step(rate as f64) * five).single();
    let destination = e.get(this, Ctl::fDestRadius);
    let (delta, target) = if destination < current {
        let next = crate::native::to_float(current as f64 - step as f64);
        if destination < next || next.is_nan() {
            (-step, next)
        } else {
            (
                crate::native::to_float(destination as f64 - current as f64),
                x87_quiet(destination),
            )
        }
    } else {
        let next = crate::native::to_float(step as f64 + current as f64);
        if destination <= next {
            (
                crate::native::to_float(destination as f64 - current as f64),
                x87_quiet(destination),
            )
        } else {
            (step, next)
        }
    };
    let first_source = if hk != 0 { hk + 0x20 } else { ZERO_VECTOR };
    let mut first = load4(e, first_source);
    let second_source = if hk != 0 { hk + 0x30 } else { ZERO_VECTOR };
    let mut second = load4(e, second_source);
    first[2] = crate::native::to_float(x87_quiet(first[2]) as f64 - delta as f64);
    second[2] = crate::native::to_float(delta as f64 + x87_quiet(second[2]) as f64);
    if hk != 0 {
        let w = x87_quiet(e.mem.f32(hk + 0x10));
        store4(e, hk + 0x20, first);
        e.mem.set_f32(hk + 0x2c, w);
    }
    let hk = e.mem.u32(capsule + 8);
    if hk != 0 {
        let w = x87_quiet(e.mem.f32(hk + 0x10));
        store4(e, hk + 0x30, second);
        e.mem.set_f32(hk + 0x3c, w);
    }
    let hk = e.mem.u32(capsule + 8);
    if hk != 0 {
        e.mem.set_f32(hk + 0x10, target);
    }
    target
}

// Typed from 00c70b60
pub fn bhk_character_controller_move_immobile(
    e: &mut Engine,
    this: Ptr<Ctl>,
    params: Ptr,
    flag: u8,
) {
    let state = typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(e, crate::word_as(this.addr() + 0x3e0))
    );
    if flag != 0 && state == 2 {
        copy_words(e, params.addr() + 0x10, POINT_DEFAULT, 3);
        e.vcall(this.addr(), 0xc8, &args![params]);
        return;
    }
    let rate = x87_quiet(e.mem.f32(params.addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_0940,
        bhk_character_controller_change_size(e, this, rate)
    );
}

/// `x2*x2 + (x1*x1 + x0*x0)` in single precision, the `MULPS`/`SHUFPS`/`ADDSS` sum.
pub(crate) fn sum_of_squares3(v: [f32; 4]) -> f32 {
    v[2] * v[2] + (v[1] * v[1] + v[0] * v[0])
}

/// The `RSQRTSS` estimate refined once, with the `CMPEQSS`/`ANDNPS` zero guard:
/// `(half * r) * (three - (sum * r) * r)`, `+0.0` when `sum == zero`.
pub(crate) fn inverse_length(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// `float` 3.0, the impulse default (2.0), the ratio limit (1000.0), the height fraction
/// (0.9) and the half (0.5).
const FLOAT_THREE: u32 = 0x0101_7718;
const IMPULSE_DEFAULT: u32 = 0x0101_62c0;
const RATIO_LIMIT: u32 = 0x0101_7b70;
const HEIGHT_FRACTION: u32 = 0x0106_b9e8;
const FLOAT_HALF: u32 = 0x0101_6248;
/// The mass limit of the object callback.
const MAX_PUSH_MASS: u32 = 0x011b_0128;

/// The listener `this` of a callback back to its controller.
fn controller_of(listener: Ptr) -> Ptr<Ctl> {
    Ptr::new(listener.addr().wrapping_sub(0x410))
}

// Typed from 00c6f280
pub fn bhk_character_controller_object_interaction_callback(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    event: Ptr,
    impulse: Ptr,
) {
    let controller = controller_of(this);
    let impulse = impulse.addr();
    let body = e.mem.u32(event.addr() + 0x30);
    let mass = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6430, crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e,crate::word_as(body + 0xe0)); registers body + 0xe0).f32();
    let length = sum_of_squares3(load4(e, impulse)).sqrt();
    let mut force = x87_quiet(length);
    let max_mass: f32 = e.global(MAX_PUSH_MASS);
    if mass > 0.0 && max_mass > mass {
        let motion = e.mem.u32(body + 0x2c) & 0x7f;
        let light = x87_quiet(e.global::<f32>(FLOAT_TENTH));
        let mut factor = match motion {
            6 => 0.0,
            10 => {
                let half: f64 = e.global(HALF);
                if (x87_step(max_mass as f64) * half).value() < mass as f64 {
                    light
                } else {
                    x87_quiet(e.global::<f32>(FLOAT_THREE))
                }
            }
            0xe => light,
            _ => x87_quiet(e.global::<f32>(IMPULSE_DEFAULT)),
        };
        let ratio = crate::native::to_float(length as f64 / mass as f64);
        let limit: f64 = e.global(RATIO_LIMIT);
        if limit < ratio as f64 {
            factor = (x87_step(limit) / ratio as f64 * factor as f64).single();
        }
        let flags = e.get(controller, Ctl::iFlags);
        if flags & 1 == 0 && (flags >> 3) & 1 != 0 {
            e.with_stack(0x10, |e, position| {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_e300,
                    bhk_character_controller_get_position_ov2(e, controller, position)
                );
                let point = load4(e, event.addr());
                let here = load4(e, position.addr());
                let rise = point[2] - here[2];
                let fraction: f64 = e.global(HEIGHT_FRACTION);
                if (x87_step(e.get(controller, Ctl::fHeight) as f64) * fraction).value()
                    < rise as f64
                {
                    let velocity = load4(e, controller.addr() + 0x4f0);
                    let zero: f32 = e.global(FLOAT_ZERO);
                    let three: f32 = e.global(FLOAT_THREE);
                    let half: f32 = e.global(FLOAT_HALF);
                    let inverse = inverse_length(sum_of_squares3(velocity), zero, half, three);
                    store4(e, impulse, velocity.map(|v| inverse * v * force));
                }
            });
        }
        force = crate::native::to_float(length as f64 * factor as f64);
        let scaled = load4(e, impulse).map(|v| factor * v);
        store4(e, impulse, scaled);
    } else {
        store4(e, impulse, [0.0; 4]);
    }
    let best = e.get(controller, Ctl::fBumpedForce);
    if best < force {
        e.set(controller, Ctl::fBumpedForce, force);
        let body = e.mem.u32(event.addr() + 0x30);
        if body != 0 {
            e.call(ADD_REFERENCE, &args![body]);
        }
        let old = e.get(controller, Ctl::spBumpedBody);
        if old != 0 {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        e.set(controller, Ctl::spBumpedBody, body);
    }
}

/// Eight `float` x and y factors of the vertex rings `00c70de0` builds.
const RING_X: u32 = 0x011b_0154;
const RING_Y: u32 = 0x011b_0174;
/// `double` 0.1.
const TENTH: u32 = 0x0101_ffa0;

/// `point` times the inverse scale (the x87 order: `x*k`, `y*k`, `k*z`), `w` 0.
fn scaled_point(e: &Engine, point: u32) -> [f32; 4] {
    let k = e.global::<f32>(INVERSE_SCALE) as f64;
    let p = load4(e, point);
    [
        crate::native::to_float(p[0] as f64 * k),
        crate::native::to_float(p[1] as f64 * k),
        crate::native::to_float(k * p[2] as f64),
        0.0,
    ]
}

/// `hkArray<hkVector4>` push-back as inlined: room for one more through `00c90940` when
/// the size reached the capacity, then the vector stored and the size raised.
fn push_vector(e: &mut Engine, array: u32, v: [f32; 4]) {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            super::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 0x10)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    store4(e, data.wrapping_add(size.wrapping_mul(0x10)), v);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00c70de0
pub fn fn_00c70de0(e: &mut Engine, upper: Ptr, lower: Ptr, radius: f32, height: f32) -> u32 {
    let (word, saved) = enter_scope(e);
    let r = crate::native::to_float(e.global::<f32>(INVERSE_SCALE) as f64 * radius as f64);
    let shape = e.with_stack(0xc, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < 0x12 {
            let wanted = (capacity * 2).max(0x12);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                super::world::reserve(e, Ptr::new(allocator), Ptr::new(array), wanted, 0x10)
            );
        }
        let mut point = scaled_point(e, lower.addr());
        point[2] = crate::native::to_float(point[2] as f64 - r as f64);
        push_vector(e, array, point);
        let tenth: f64 = e.global(TENTH);
        point[2] = (x87_step(x87_quiet(height) as f64) + tenth + point[2] as f64).single();
        for i in 0..8 {
            let x: f32 = e.global(RING_X + 4 * i);
            let y: f32 = e.global(RING_Y + 4 * i);
            let mut vertex = point;
            vertex[0] = (x87_step(x as f64) * r as f64 + point[0] as f64).single();
            vertex[1] = (x87_step(r as f64) * y as f64 + point[1] as f64).single();
            push_vector(e, array, vertex);
        }
        let mut top = scaled_point(e, upper.addr());
        let half: f64 = e.global(HALF);
        let half_radius = (x87_step(half) * r as f64).value();
        top[2] = (x87_step(half_radius) + top[2] as f64).single();
        for i in 0..8 {
            let x: f32 = e.global(RING_X + 4 * i);
            let y: f32 = e.global(RING_Y + 4 * i);
            let mut vertex = top;
            vertex[0] = crate::native::to_float(x as f64 * r as f64);
            vertex[1] = crate::native::to_float(r as f64 * y as f64);
            push_vector(e, array, vertex);
        }
        top[2] = (x87_step(top[2] as f64) + half_radius).single();
        push_vector(e, array, top);
        let shape = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cd_7f50,
            crate::dispatch::runtime_objects::update_compute_planes(e, crate::word_as(array))
        ))
        .u32();
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.mem.set_u32(array + 4, 0);
        let capacity = e.mem.i32(array + 8);
        if capacity >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity as u32 & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        shape
    });
    e.mem.set_u32(word, saved);
    shape
}

/// The controller's three base vtables, the proxy listener vtable, and the CRT helpers its
/// destructor runs.
const VTABLE_CONTROLLER: u32 = 0x010c_49c4;
const VTABLE_CONTROLLER_CONTEXT: u32 = 0x010c_49b4;
const VTABLE_CONTROLLER_LISTENER: u32 = 0x010c_4998;
const VTABLE_PROXY_LISTENER: u32 = 0x010c_446c;
const NI_POINTER_DESTRUCT: u32 = 0x00b6_6f20;

/// Releases an `hkRefPtr` member at `slot` and clears it (`00c6cca0`'s body).
fn release_ref_slot(e: &mut Engine, slot: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_cca0,
        fn_00c6cca0(e, Ptr::new(slot));
        inline
    );
}

// Typed from 00c705c0
pub fn fn_00c705c0(e: &mut Engine, this: Ptr<Ctl>) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_CONTROLLER);
    e.mem.set_u32(me + 0x3e0, VTABLE_CONTROLLER_CONTEXT);
    e.mem.set_u32(me + 0x410, VTABLE_CONTROLLER_LISTENER);
    let (word, saved) = enter_scope(e);
    e.set(this, Ctl::LastManifoldSize, 0);
    if proxy_world(e, this) != 0 {
        let proxy = e.get(this, Ctl::phkObject);
        if proxy != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c110,
                crate::havok::bodies::un_mark_write(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_d6f0,
                crate::havok::world_queries::remove_proxy_listener(
                    e,
                    crate::word_as(proxy),
                    crate::word_as(me + 0x410)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c110,
                crate::havok::bodies::un_mark_write(e, crate::word_as(this))
            );
        }
    }
    for field in [
        Ctl::spBumpedBody,
        Ctl::spBumpedCharProxy,
        Ctl::spSupportBody,
    ] {
        release_ref_slot(e, me + field.off);
    }
    e.mem.set_u32(word, saved);
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00b4_df30,
        crate::culling::fade::clear_parents(e, crate::word_as(me + Ctl::DamageImpacts.off))
    );
    free_hk_array(e, me + Ctl::LastManifold.off, 0x70);
    for field in [
        Ctl::spBumpedCharProxy,
        Ctl::spBumpedBody,
        Ctl::spSupportBody,
    ] {
        release_ref_slot(e, me + field.off);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(me + Ctl::spShapes.off),
            4u32,
            crate::word_as(2u32),
            crate::word_as(NI_POINTER_DESTRUCT)
        )
    );
    for field in [Ctl::spCollisionBox, Ctl::spShapePhantom] {
        let object = e.get(this, field);
        if object != 0 {
            release_ni_object(e, object);
        }
    }
    e.mem.set_u32(me + 0x410, VTABLE_PROXY_LISTENER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_95e0,
        crate::dispatch::lifecycle::hk_base_object_destruct(e, crate::word_as(me + 0x3e0))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_bf50,
        crate::dispatch::object_callbacks::bhk_character_proxy_destroy(e, crate::word_as(this))
    );
}

// Typed from 00c70c60
pub fn fn_00c70c60(e: &mut Engine, this: Ptr<Ctl>, flags: u8) -> Ptr<Ctl> {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_05c0, fn_00c705c0(e, this));
    if flags & 1 != 0 && this.addr() != 0 {
        let offset = e.mem.u8(this.addr().wrapping_sub(1));
        let block = this.addr().wrapping_sub(u32::from(offset));
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    this
}

// Typed from 00c70810
pub fn fn_00c70810(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_0c60,
        fn_00c70c60(e, Ptr::new(this.addr().wrapping_sub(0x410)), flags)
    )
    .cast()
}

// Typed from 00c70820
pub fn fn_00c70820(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_0c60,
        fn_00c70c60(e, Ptr::new(this.addr().wrapping_sub(0x3e0)), flags)
    )
    .cast()
}

// Typed from 00c6e980
pub fn fn_00c6e980(e: &mut Engine, this: Ptr<Ctl>, info: u32) {
    if e.get(this, Ctl::eSupportMaterial) == 0xf {
        return;
    }
    let body = e.mem.u32(info + 0x48);
    if body == 0 {
        return;
    }
    let mut material = 0x24;
    let root = root_of(e, body);
    let layer = e.mem.u32(root + 0x1c) & 0x7f;
    e.set(this, Ctl::eSupportLayer, layer);
    let root = root_of(e, body);
    let mut velocity = ZERO_VECTOR;
    if e.mem.u8(root + 0x18) == 1 {
        let offset = e.mem.u8(root + 0x10) as i8 as i32 as u32;
        let base = offset.wrapping_add(root);
        if base != 0 {
            velocity = base + 0x1b0;
        }
    }
    copy_words(e, this.addr() + 0x440, velocity, 4);
    let key = e.mem.i32(info + 0x4c);
    if key == -1 {
        let shape = e.mem.u32(body);
        if shape != 0 {
            let hk = e.mem.u32(shape + 8);
            if hk != 0 {
                material = e.mem.u32(hk + 0x10) & 0x1f;
            }
        }
    } else if layer != 0x11 {
        let source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_ffd0,
            crate::havok::world_queries::kind_payload(e, crate::word_as(body))
        ))
        .u32();
        if source != 0 {
            material = e.vcall(source, 0xe0, &args![key as u32]).u32();
        }
    }
    if e.get(this, Ctl::eSupportMaterial) != 0x24 && material != 0xf {
        return;
    }
    e.set(this, Ctl::eSupportMaterial, material);
    let callback: u32 = e.global(LAYER_CALLBACK);
    let blocked = if callback != 0 {
        e.call(callback, &args![material]).u8()
    } else {
        0
    };
    let flags = e.get(this, Ctl::iFlags);
    let flags = if blocked != 0 {
        flags | 0x0100_0000
    } else {
        flags & 0xfeff_ffff
    };
    e.set(this, Ctl::iFlags, flags);
    if (flags >> 16) & 1 != 0 || material == 0xf {
        let flags = if e.get(this, Ctl::eSupportMaterial) == 0xf {
            flags | 0x2_0000
        } else {
            flags & 0xfffd_ffff
        };
        e.set(this, Ctl::iFlags, flags);
    }
}

/// The closest-ray-hit collector's vtable and the probe's depth.
const VTABLE_CLOSEST_RAY_HIT_COLLECTOR: u32 = 0x0103_4ec4;
const PROBE_DEPTH: u32 = 0x0104_f2f0;

// Typed from 00c6e680
pub fn fn_00c6e680(e: &mut Engine, this: Ptr<Ctl>, index: u32, out: Ptr) {
    let me = this.addr();
    let out = out.addr();
    e.with_stack(0x130, |e, frame| {
        let at = |o: u32| frame.addr() + o;
        let one = 0x3f80_0000u32;
        e.mem.set_u32(at(0x54), one);
        e.mem.set_u32(at(0xe4), one);
        e.mem.set_u32(at(0xc8), one);
        e.mem.set_u8(at(0x34), 0);
        e.mem.set_u32(at(0x38), 0);
        e.mem.set_u32(at(0x58), u32::MAX);
        e.mem.set_u32(at(0x84), 0);
        e.mem.set_u32(at(0x64), u32::MAX);
        e.mem.set_u32(at(0x94), 0);
        e.mem.set_u32(at(0xb4), 0);
        e.mem.set_u8(at(0xc0), 0);
        e.mem.set_u32(at(0xc4), VTABLE_CLOSEST_RAY_HIT_COLLECTOR);
        e.mem.set_u32(at(0x124), 0);
        e.mem.set_u32(at(0xe8), u32::MAX);
        e.mem.set_u32(at(0x114), 0);
        e.mem.set_u32(at(0xf4), u32::MAX);
        let point = me.wrapping_add(index.wrapping_add(0x5b).wrapping_shl(4));
        copy_words(e, out, point, 4);
        copy_words(e, at(0x14), point, 4);
        let depth: f64 = e.global(PROBE_DEPTH);
        let lowered = (x87_step(e.mem.f32(out + 8) as f64) - depth).single();
        e.mem.set_f32(out + 8, lowered);
        copy_words(e, at(0xa4), ZERO_VECTOR, 4);
        e.mem.set_u32(at(0xb8), at(0xc4));
        e.mem.set_u32(at(0xbc), 0);
        copy_words(e, at(0x24), out, 4);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0070_c440,
            crate::main_unit::activate_pick::fn_0070c440(
                e,
                crate::word_as(this),
                crate::word_as(at(0x10))
            )
        );
        let filter = e.mem.u32(at(0x10));
        e.mem.set_u32(at(0x38), filter);
        let proxy = e.get(this, Ctl::phkObject);
        let phantom = if proxy != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c980,
                crate::havok::bodies::proxy_phantom(e, crate::word_as(proxy))
            )
        } else {
            0
        };
        let world = e.mem.u32(phantom.wrapping_add(8));
        let caster = if world != 0 {
            e.mem.u32(world + 0x350)
        } else {
            0
        };
        if e.vcall(caster, 0xc8, &args![at(0x14)]).bool() {
            let fraction = e.mem.f32(at(0xe4));
            let rest = crate::native::to_float(1.0 - fraction as f64);
            let z = (x87_step(rest as f64) * depth + e.mem.f32(out + 8) as f64).single();
            e.mem.set_f32(out + 8, z);
        }
    });
}

// Typed from 00c70bd0
pub fn fn_00c70bd0(e: &mut Engine, this: Ptr<Ctl>) {
    loop {
        let next = e.get(this, Ctl::DamageImpactsNext);
        if next == 0 && e.get(this, Ctl::DamageImpacts) == 0 {
            return;
        }
        let item = e.get(this, Ctl::DamageImpacts);
        if item != 0 {
            let object = e.mem.u32(item);
            if object != 0 {
                release_ni_object(e, object);
            }
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, item]);
        }
        let next = e.get(this, Ctl::DamageImpactsNext);
        if next != 0 {
            let following = e.mem.u32(next + 4);
            e.set(this, Ctl::DamageImpactsNext, following);
            let moved = e.mem.u32(next);
            e.set(this, Ctl::DamageImpacts, moved);
            e.mem.set_u32(next + 4, 0);
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00b4_df30,
                crate::culling::fade::clear_parents(e, crate::word_as(next))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, next]);
        } else {
            e.set(this, Ctl::DamageImpacts, 0);
        }
    }
}

/// `float` default radius when the capsule has no Havok shape (0.1) and the capsule's RTTI.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const CAPSULE_SHAPE_RTTI: u32 = 0x0126_832c;
/// `NiNode::ms_RTTI`, `NiObject` cast (`00653290`), `NiFixedString` creation and the
/// display node's name.
const NODE_RTTI: u32 = 0x011f_4428;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const DISPLAY_NAME: u32 = 0x010c_43d8;
/// The empty fixed-string handle the string releases compare against.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

/// The phantom's Havok object (`spShapePhantom + 8`), or 0 without a phantom.
pub(crate) fn phantom_object(e: &Engine, this: Ptr<Ctl>) -> u32 {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom != 0 {
        e.mem.u32(phantom + 8)
    } else {
        0
    }
}

/// Releases a fixed-string handle unless it is the empty one.
pub(super) fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

// Typed from 00c6e0b0
pub fn bhk_character_controller_find_display_geometry(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    if e.get(this, Ctl::iFlags) & 0x8000 == 0 {
        return 0;
    }
    let found = find_display_child(e, this);
    if found == 0 {
        let flags = e.get(this, Ctl::iFlags);
        e.set(this, Ctl::iFlags, flags & 0xffff_7fff);
    }
    found
}

fn find_display_child(e: &mut Engine, this: Ptr<Ctl>) -> u32 {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom == 0 {
        return 0;
    }
    let object = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5c80,
        crate::havok::world_object::get_av_object(e, crate::word_as(phantom), 0u32)
    );
    if object == 0 {
        return 0;
    }
    let root = e.vcall(object, 0xc, &args![]).u32();
    if root == 0 || e.mem.u16(root + 0xa6) == 0 {
        return 0;
    }
    let first = e.mem.u32(e.mem.u32(root + 0xa0));
    if first == 0 {
        return 0;
    }
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(first), crate::word_as(NODE_RTTI))
    )
    .addr();
    if node == 0 {
        return 0;
    }
    let name = e.call(FIXED_STRING_CREATE, &args![DISPLAY_NAME]).u32();
    let count = u32::from(e.mem.u16(node + 0xa6));
    let mut found = 0;
    let mut index = 0;
    while index < count && found == 0 {
        let child = e.mem.u32(e.mem.u32(node + 0xa0).wrapping_add(index * 4));
        if child != 0 && e.mem.u32(child + 8) == name {
            found = child;
        }
        index += 1;
    }
    release_fixed_string(e, name);
    found
}

// Typed from 00c6e180
pub fn bhk_character_controller_set_radius(e: &mut Engine, this: Ptr<Ctl>, radius: f32) {
    let shape = e.get(this, Ctl::spShapes);
    if shape == 0 {
        return;
    }
    let capsule = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(shape), crate::word_as(CAPSULE_SHAPE_RTTI))
    )
    .addr();
    if capsule == 0 {
        return;
    }
    let hk = e.mem.u32(capsule + 8);
    let old = if hk != 0 {
        x87_quiet(e.mem.f32(hk + 0x10))
    } else {
        x87_quiet(e.global::<f32>(DEFAULT_RADIUS))
    };
    let radius = x87_quiet(radius);
    let change = crate::native::to_float(old as f64 - radius as f64);
    let first_source = if hk != 0 { hk + 0x20 } else { ZERO_VECTOR };
    let mut first = load4(e, first_source);
    let second_source = if hk != 0 { hk + 0x30 } else { ZERO_VECTOR };
    let mut second = load4(e, second_source);
    first[2] = crate::native::to_float(x87_quiet(first[2]) as f64 + change as f64);
    second[2] = crate::native::to_float(x87_quiet(second[2]) as f64 - change as f64);
    if hk != 0 {
        let w = x87_quiet(e.mem.f32(hk + 0x10));
        store4(e, hk + 0x20, first);
        e.mem.set_f32(hk + 0x2c, w);
    }
    let hk = e.mem.u32(capsule + 8);
    if hk != 0 {
        let w = x87_quiet(e.mem.f32(hk + 0x10));
        store4(e, hk + 0x30, second);
        e.mem.set_f32(hk + 0x3c, w);
    }
    let hk = e.mem.u32(capsule + 8);
    if hk != 0 {
        e.mem.set_f32(hk + 0x10, radius);
    }
}

// Typed from 00c6e300
pub fn bhk_character_controller_get_position_ov2(e: &mut Engine, this: Ptr<Ctl>, out: Ptr) {
    let hk = phantom_object(e, this);
    e.with_stack(0x10, |e, rotated| {
        typed_call!(
            FAMILY,
            0x00c7_f700,
            super::maths::set_rotated_dir(
                e,
                rotated,
                Ptr::new(hk.wrapping_add(0xb0)),
                Ptr::new(this.addr() + 0x570)
            )
        );
        let proxy = e.get(this, Ctl::phkObject);
        let mut base = ZERO_VECTOR;
        if proxy != 0 {
            e.call(UN_MARK_READ, &args![this]);
            base = typed_call!(
                crate::havok::FAMILY,
                0x00ca_c910,
                crate::havok::methods::hkp_character_proxy_get_position(e, crate::word_as(proxy))
            )
            .addr();
            e.call(UN_MARK_READ, &args![this]);
        }
        let position = load4(e, base);
        let offset = load4(e, rotated.addr());
        let result: [f32; 4] = std::array::from_fn(|lane| position[lane] - offset[lane]);
        store4(e, out.addr(), result);
    });
}

// Typed from 00c6e390
pub fn bhk_character_controller_set_position_ov2(e: &mut Engine, this: Ptr<Ctl>, position: Ptr) {
    let hk = phantom_object(e, this);
    e.with_stack(0x20, |e, frame| {
        let rotated = frame.addr();
        typed_call!(
            FAMILY,
            0x00c7_f700,
            super::maths::set_rotated_dir(
                e,
                Ptr::new(rotated),
                Ptr::new(hk.wrapping_add(0xb0)),
                Ptr::new(this.addr() + 0x570)
            )
        );
        let p = load4(e, position.addr());
        let offset = load4(e, rotated);
        let target: [f32; 4] = std::array::from_fn(|lane| p[lane] + offset[lane]);
        store4(e, rotated + 0x10, target);
        let proxy = e.get(this, Ctl::phkObject);
        if proxy != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c110,
                crate::havok::bodies::un_mark_write(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_c920,
                crate::havok::world_shapes::hkp_character_proxy_set_position(
                    e,
                    crate::word_as(proxy),
                    crate::word_as(rotated + 0x10)
                )
            );
            for word in 0..4 {
                e.mem.set_u32(proxy + 0x20 + 4 * word, 0);
            }
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c110,
                crate::havok::bodies::un_mark_write(e, crate::word_as(this))
            );
        }
    });
}

// Typed from 00c70550
pub fn bhk_character_controller_get_fall_distance(e: &mut Engine, this: Ptr<Ctl>) -> f32 {
    if e.get(this, Ctl::fFallStartHeight) == 0.0 {
        return 0.0;
    }
    e.with_stack(0x20, |e, frame| {
        let position = frame.addr();
        let copy = position + 0x10;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_e300,
            bhk_character_controller_get_position_ov2(e, this, frame)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(copy),
                crate::word_as(position)
            )
        );
        let start = e.get(this, Ctl::fFallStartHeight) as f64;
        crate::native::to_float(start - e.mem.f32(copy + 8) as f64)
    })
}

// Typed from 00c6de10
pub fn fn_00c6de10(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for _ in 0..2 {
        let object = e.mem.u32(me + 0xa4);
        if object != 0 {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
        e.mem.set_u32(me + 0xa4, 0);
    }
    let object = e.mem.u32(me + 0xa0);
    if object != 0 {
        release_ni_object(e, object);
    }
}

// Typed from 00c6ead0
pub fn fn_00c6ead0(e: &mut Engine, shape: u32) -> u32 {
    if shape == 0 {
        return 0;
    }
    let mut shape = shape;
    let mut kind = e.mem.u32(shape + 0xc);
    if kind == 10 {
        shape = e.mem.u32(shape + 0x34);
        kind = e.mem.u32(shape + 0xc);
    }
    if matches!(kind, 0x17 | 0x1e | 0x1f) {
        shape
    } else {
        0
    }
}

/// `float` `-0.0`.
const FLOAT_NEGATIVE_ZERO: u32 = 0x010c_4990;
/// `double` 0.5 and -1.0.
const HALF: u32 = 0x0101_1588;
const MINUS_ONE: u32 = 0x0101_a6b0;

// Typed from 00c6e420
pub fn bhk_character_controller_apply_pitch_and_roll(
    e: &mut Engine,
    this: Ptr<Ctl>,
    rotation: Ptr,
) {
    e.with_stack(0x90, |e, frame| {
        let at = |o: u32| frame.addr() + o;
        copy_words(e, at(0x10), rotation.addr(), 4);
        typed_call!(
            FAMILY,
            0x0056_11c0,
            super::maths::normalize(e, Ptr::new(at(0x10)))
        );
        let phantom = e.get(this, Ctl::spShapePhantom);
        let hk = if phantom != 0 {
            e.mem.u32(phantom + 8)
        } else {
            0
        };
        copy_words(e, at(0x50), hk.wrapping_add(0xb0), 16);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            super::maths::rotation_from_quaternion(e, Ptr::new(at(0x50)), Ptr::new(at(0x10)))
        );
        let zero: f32 = e.global(FLOAT_ZERO);
        let one: f32 = e.global(FLOAT_ONE);
        let negative_zero: f32 = e.global(FLOAT_NEGATIVE_ZERO);

        let pitch = e.get(this, Ctl::fPitchAngle);
        if pitch != 0.0 && (e.get(this, Ctl::iFlags) >> 0x19) & 1 != 0 {
            let angle = x87_quiet(pitch) as f64;
            let c = x87_quiet(x87_quiet(engine_core::abi::RetVal::into_ret(typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e, angle))).f32()));
            let s = x87_quiet(x87_quiet(engine_core::abi::RetVal::into_ret(typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e, angle))).f32()));
            store4(e, at(0x20), [one, zero, zero, zero]);
            store4(e, at(0x30), [zero, c, negative_zero - s, zero]);
            store4(e, at(0x40), [zero, s, c, zero]);
            typed_call!(
                FAMILY,
                0x00cd_5680,
                crate::havok::constraint_context::hk_matrix3_mul(e, Ptr::new(at(0x50)), Ptr::new(at(0x20)))
            );
        }
        let roll = e.get(this, Ctl::fRollAngle);
        if roll != 0.0 && (e.get(this, Ctl::iFlags) >> 0x1a) & 1 != 0 {
            let angle = x87_quiet(roll) as f64;
            let c = x87_quiet(x87_quiet(engine_core::abi::RetVal::into_ret(typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e, angle))).f32()));
            let s = x87_quiet(x87_quiet(engine_core::abi::RetVal::into_ret(typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e, angle))).f32()));
            store4(e, at(0x20), [c, zero, s, zero]);
            store4(e, at(0x30), [zero, one, zero, zero]);
            store4(e, at(0x40), [negative_zero - s, zero, c, zero]);
            typed_call!(
                FAMILY,
                0x00cd_5680,
                crate::havok::constraint_context::hk_matrix3_mul(e, Ptr::new(at(0x50)), Ptr::new(at(0x20)))
            );
        }
        if phantom != 0 {
            let hk = e.mem.u32(phantom + 8);
            if hk != 0 {
                typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words phantom);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_e910,
                    crate::havok::world_shapes::hkp_shape_phantom_set_transform(
                        e,
                        crate::word_as(hk),
                        crate::word_as(at(0x50))
                    )
                );
                typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words phantom);
            }
        }
    });
}

// Typed from 00c6e820
pub fn bhk_character_controller_init_front_back(e: &mut Engine, this: Ptr<Ctl>) {
    if e.get(this, Ctl::iFlags) & 1 == 0 {
        return;
    }
    let me = this.addr();
    let proxy = e.get(this, Ctl::phkObject);
    let phantom = if proxy != 0 {
        typed_call!(
            FAMILY,
            0x00ca_c980,
            super::bodies::proxy_phantom(e, Ptr::new(proxy))
        )
    } else {
        0
    };
    let radius = x87_quiet(e.get(this, Ctl::fRadius));
    let shape_type = e.mem.u32(e.mem.u32(phantom.wrapping_add(0x10)) + 0xc);
    let half: f64 = e.global(HALF);
    let depth = (x87_step(e.get(this, Ctl::fHeight) as f64) * half - radius as f64).single();
    let minus_one: f64 = e.global(MINUS_ONE);
    let back = (x87_step(depth as f64) * minus_one).single();
    let side = if shape_type == 9 {
        radius
    } else {
        (-x87_step(e.get(this, Ctl::fRadius) as f64) * half).single()
    };
    let zero: f32 = e.global(FLOAT_ZERO);
    let transform = phantom.wrapping_add(0xb0);
    e.with_stack(0x10, |e, point| {
        let p = point.addr();
        store4(e, p, [zero, depth, side, zero]);
        for i in 0..2 {
            let out = me + 0x5b0 + 0x10 * i;
            typed_call!(
                FAMILY,
                0x00c7_f640,
                super::maths::set_transformed_pos(
                    e,
                    Ptr::new(out),
                    Ptr::new(transform),
                    Ptr::new(p)
                )
            );
            let z = crate::native::to_float(
                e.get(this, Ctl::fStepHeight) as f64 + e.mem.f32(out + 8) as f64,
            );
            e.mem.set_f32(out + 8, z);
            e.mem.set_f32(p + 4, x87_quiet(back));
        }
        store4(e, p, [back, zero, side, zero]);
        for i in 2..4 {
            let out = me + 0x5b0 + 0x10 * i;
            typed_call!(
                FAMILY,
                0x00c7_f640,
                super::maths::set_transformed_pos(
                    e,
                    Ptr::new(out),
                    Ptr::new(transform),
                    Ptr::new(p)
                )
            );
            let z = crate::native::to_float(
                e.mem.f32(out + 8) as f64 + e.get(this, Ctl::fStepHeight) as f64,
            );
            e.mem.set_f32(out + 8, z);
            e.mem.set_f32(p, x87_quiet(depth));
        }
    });
}

const NODE_SIZE: u32 = 0xac;
const DISPLAY_ARGUMENT: u32 = 0x011a_9b7c;

// Typed from 00c6fd80
pub fn bhk_character_controller_build_display_geometry(e: &mut Engine, this: Ptr<Ctl>, node: u32) {
    let (word, saved) = enter_scope(e);
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_e0b0,
        bhk_character_controller_find_display_geometry(e, this)
    ) == 0
    {
        build_display_node(e, this, node);
    }
    e.mem.set_u32(word, saved);
}

fn build_display_node(e: &mut Engine, this: Ptr<Ctl>, node: u32) {
    let mut node = node;
    if node == 0 {
        let phantom = e.get(this, Ctl::spShapePhantom);
        if phantom == 0 {
            return;
        }
        let object = typed_call!(
            crate::havok::FAMILY,
            0x00c8_5c80,
            crate::havok::world_object::get_av_object(e, crate::word_as(phantom), 0u32)
        );
        if object == 0 {
            return;
        }
        node = e.vcall(object, 0xc, &args![]).u32();
        if node == 0 {
            return;
        }
        if e.mem.u16(node + 0xa6) != 0 {
            let child = typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
            );
            if child == 0 {
                return;
            }
            node = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(e, crate::word_as(child), crate::word_as(NODE_RTTI))
            )
            .addr();
        }
        if node == 0 {
            return;
        }
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d960,
        bhk_character_controller_get_shape(e, this)
    ) == 0
    {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(NODE_SIZE))
    );
    let display = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    } else {
        0
    };
    e.vcall(node, 0xdc, &args![display, 1u32]);
    let name = e.call(FIXED_STRING_CREATE, &args![DISPLAY_NAME]).u32();
    let name = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), name);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(display), crate::word_as(slot)); registers display, slot);
        e.mem.u32(slot.addr())
    });
    release_fixed_string(e, name);
    let inverse = crate::native::to_float(1.0 / e.mem.f32(node + 0x98) as f64);
    let center = e.with_stack(0x10, |e, copy| {
        let at = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(copy),
                crate::word_as(this.addr() + 0x570)
            )
        )
        .addr();
        [0, 4, 8].map(|o| e.mem.f32(at + o))
    });
    let x = crate::native::to_float(center[0] as f64 * inverse as f64);
    let y = crate::native::to_float(center[1] as f64 * inverse as f64);
    let z = crate::native::to_float(inverse as f64 * center[2] as f64);
    e.mem.set_f32(display.wrapping_add(0x58), x);
    e.mem.set_f32(display.wrapping_add(0x5c), y);
    e.mem.set_f32(display.wrapping_add(0x60), z);
    let scale = e.mem.f32(node + 0x98);
    if 0.0 != scale {
        let inverse = crate::native::to_float(1.0 / scale as f64);
        e.mem.set_f32(
            display.wrapping_add(0x64),
            x87_quiet(x87_quiet(inverse).abs()),
        );
    }
    let shape = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d960,
        bhk_character_controller_get_shape(e, this)
    );
    e.vcall(shape, 0xd4, &args![display, DISPLAY_ARGUMENT]);
    let flags = e.get(this, Ctl::iFlags);
    e.set(this, Ctl::iFlags, flags | 0x8000);
}

// Typed from 00c6ffc0
pub fn bhk_character_controller_kill_display_geometry(e: &mut Engine, this: Ptr<Ctl>) {
    let node = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_e0b0,
        bhk_character_controller_find_display_geometry(e, this)
    );
    let removed = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if node != 0 {
            let parent = e.mem.u32(node + 0x18);
            if parent != 0 {
                e.vcall(parent, 0xe4, &args![node, slot]);
            }
        }
        e.mem.u32(slot.addr())
    });
    let flags = e.get(this, Ctl::iFlags);
    e.set(this, Ctl::iFlags, flags & 0xffff_7fff);
    if removed != 0 {
        release_ni_object(e, removed);
    }
}

/// Offset of the `bhkCharacterListener` base in the controller: the listener callbacks
/// get `controller + 0x410` as `this`.
const LISTENER: u32 = 0x410;
/// The triangle preparation (`00cd72a0`) and the capsule-triangle collision (`00cd6520`).
/// `double` 3.0.
const DOUBLE_THREE: u32 = 0x0102_1928;

/// The Havok object (`+8`) of a shape, or 0 for a null shape.
pub(crate) fn hk_of(e: &Engine, shape: u32) -> u32 {
    if shape != 0 {
        e.mem.u32(shape + 8)
    } else {
        0
    }
}

/// The owner of an `hkpCollidable` (`collidable + (signed byte +0x10)`) when its type byte
/// (`+0x18`) is `kind`, else 0.
pub(crate) fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        let offset = e.mem.u8(collidable + 0x10) as i8 as i32 as u32;
        offset.wrapping_add(collidable)
    } else {
        0
    }
}

// Typed from 00c6eb00
pub fn bhk_character_controller_is_step(e: &mut Engine, this: Ptr<Ctl>, point: Ptr) -> bool {
    e.with_stack(0x370, |e, frame| {
        is_step(e, this, point.addr(), frame.addr())
    })
}

fn is_step(e: &mut Engine, this: Ptr<Ctl>, point: u32, f: u32) -> bool {
    let collidable_a = e.mem.u32(point + 0x20);
    let phantom = collidable_owner(e, collidable_a, 2);
    let collidable_b = e.mem.u32(point + 0x48);
    let body = collidable_owner(e, collidable_b, 1);
    let mut index = 0;
    let mut result = false;
    if body != 0 {
        let terrain_shape = e.mem.u32(collidable_b);
        let terrain = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_ead0,
            fn_00c6ead0(e, terrain_shape)
        );
        let hk = hk_of(e, terrain);
        if hk != 0 {
            let key = e.mem.i32(point + 0x4c);
            let layer = if key == -1 {
                e.mem.u32(hk + 0x10) & 0x1f
            } else {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_4f10,
                    crate::havok::methods::bhkshape_get_slot(
                        e,
                        crate::word_as(hk),
                        crate::word_as(key as u32)
                    )
                )
            };
            let callback: u32 = e.global(LAYER_CALLBACK);
            if callback != 0 {
                result = e.call(callback, &args![layer]).u8() != 0;
            }
        }
    }
    if !result && phantom != 0 && body != 0 {
        result = step_test(e, this, point, f, phantom, body, &mut index);
    }
    if e.get(this, Ctl::iFlags) & 1 != 0 && result {
        let z = x87_quiet(e.mem.f32(point + 8));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_c720,
            crate::havok::world_shapes::flt_min_initialize_step(
                e,
                crate::word_as(this.addr() + LISTENER),
                crate::word_as(index),
                crate::word_as(z.to_bits())
            )
        );
    }
    result
}

fn step_test(
    e: &mut Engine,
    this: Ptr<Ctl>,
    point: u32,
    f: u32,
    phantom: u32,
    body: u32,
    index: &mut u32,
) -> bool {
    let me = this.addr();
    let shape = e.mem.u32(e.mem.u32(point + 0x48));
    let mut radius = x87_quiet(e.get(this, Ctl::fRadius));
    let phantom_shape = e.mem.u32(e.mem.u32(point + 0x20));
    let mut capsule = 0;
    if e.mem.u32(phantom_shape + 0xc) == 5 {
        radius = x87_quiet(e.mem.f32(phantom_shape + 0x10));
        capsule = phantom_shape;
    }
    e.mem.set_f32(f + 0x30, radius);
    copy_words(e, f + 0xb0, point, 4);
    let contact_z = e.mem.f32(point + 8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_e300,
        bhk_character_controller_get_position_ov2(e, this, Ptr::new(f + 0x60))
    );
    let zero = f32::from_bits(e.global::<u32>(FLOAT_ZERO));
    if e.get(this, Ctl::iFlags) & 1 != 0 {
        let contact = load4(e, f + 0xb0);
        let mut distances = [0.0f32; 2];
        for i in 0..2u32 {
            let v = if capsule != 0 {
                load4(e, capsule + (i + 2) * 0x10)
            } else {
                let half: f64 = e.global(HALF);
                let reach = (x87_step(e.get(this, Ctl::fHeight) as f64) * half).single();
                let mut v = [zero, reach, radius, zero];
                if i == 1 {
                    let minus_one: f64 = e.global(MINUS_ONE);
                    v[1] = (x87_step(reach as f64) * minus_one).single();
                }
                v
            };
            store4(e, f + 0x50, v);
            let foot = me + Ctl::FrontBack.off + 0x10 * i;
            typed_call!(
                FAMILY,
                0x00c7_f640,
                super::maths::set_transformed_pos(
                    e,
                    Ptr::new(foot),
                    Ptr::new(phantom + 0xb0),
                    Ptr::new(f + 0x50)
                )
            );
            let raised = crate::native::to_float(
                e.mem.f32(foot + 8) as f64 + e.get(this, Ctl::fStepHeight) as f64,
            );
            e.mem.set_f32(foot + 8, raised);
            let at = load4(e, foot);
            let delta: [f32; 4] = std::array::from_fn(|lane| contact[lane] - at[lane]);
            store4(e, f + 0x80 + 0x10 * i, delta);
            distances[i as usize] = sum_of_squares3(delta);
        }
        *index = if distances[1] > distances[0] { 0 } else { 1 };
        let foot = me + Ctl::FrontBack.off + 0x10 * *index;
        let x = x87_quiet(e.mem.f32(foot));
        e.mem.set_f32(f + 0x60, x);
        let y = x87_quiet(e.mem.f32(foot + 4));
        e.mem.set_f32(f + 0x64, y);
    }
    let position = load4(e, f + 0x60);
    let contact = load4(e, f + 0xb0);
    let mut direction: [f32; 4] = std::array::from_fn(|lane| position[lane] - contact[lane]);
    direction[2] = 0.0;
    let raised = crate::native::to_float(position[2] as f64 + e.get(this, Ctl::fStepHeight) as f64);
    e.mem.set_f32(f + 0x68, raised);
    let three: f32 = e.global(FLOAT_THREE);
    let half: f32 = e.global(FLOAT_HALF);
    let inverse = inverse_length(sum_of_squares3(direction), zero, half, three);
    let direction = direction.map(|lane| inverse * lane);
    store4(e, f + 0x50, direction);
    e.mem.set_f32(f + 0xb8, raised);
    let rise = crate::native::to_float(contact_z as f64 - raised as f64);
    let mut stepped = rise > 0.0;
    let third =
        (x87_step(e.get(this, Ctl::fStepHeight) as f64) / e.global::<f64>(DOUBLE_THREE)).single();
    if third < rise {
        if e.get(this, Ctl::iFlags) & 1 == 0 {
            return false;
        }
        let foot_z = e.mem.f32(me + Ctl::FrontBack.off + 0x10 * *index + 8);
        let above = ((x87_step(contact_z as f64) - foot_z as f64)
            + e.get(this, Ctl::fStepHeight) as f64)
            .single();
        if above > 0.0 {
            if third < above {
                return false;
            }
            stepped = true;
        }
    }
    let key = e.mem.i32(point + 0x4c);
    let container = if key != -1 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_ead0, fn_00c6ead0(e, shape))
    } else {
        0
    };
    if container != 0 {
        capsule_against_triangle(e, this, f, body, container, key as u32)
    } else {
        ray_against_body(e, this, f, body, shape, stepped)
    }
}

/// The triangle path of `IsStep`: the triangle `key` of the container (slot 0x14 of its
/// `+0x10`, built into the frame's `+0x160`) in world space by the body's transform rows
/// (`+0xF0..+0x12C`, single precision, vertices last to first), prepared by `00cd72a0`,
/// against the capsule from the contact (raised) to it minus `fCastDepth` along the
/// direction, radius 0.05; true when both distances of the result (`+0x1C`, `+0x3C`) are
/// at least 0.
fn capsule_against_triangle(
    e: &mut Engine,
    this: Ptr<Ctl>,
    f: u32,
    body: u32,
    container: u32,
    key: u32,
) -> bool {
    let triangle = e
        .vcall(container + 0x10, 0x14, &args![key, f + 0x160])
        .u32();
    let rows = [0xf0, 0x100, 0x110, 0x120].map(|o| load4(e, body + o));
    for k in (0..3).rev() {
        let v = load4(e, triangle + 0x20 + 0x10 * k);
        let out: [f32; 4] = std::array::from_fn(|lane| {
            (v[1] * rows[1][lane] + v[0] * rows[0][lane]) + (v[2] * rows[2][lane] + rows[3][lane])
        });
        store4(e, f + 0xc0 + 0x10 * k, out);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_72a0, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::edge_lengths_and_normal_length_are_inverted(e,crate::word_as(f + 0xc0),crate::word_as(f + 0x3c)));
    let contact = load4(e, f + 0xb0);
    store4(e, f + 0x80, contact);
    store4(e, f + 0x90, contact);
    let direction = load4(e, f + 0x50);
    let depth = e.get(this, Ctl::fCastDepth) as f64;
    let x = (x87_step(contact[0] as f64) - x87_step(direction[0] as f64) * depth).single();
    e.mem.set_f32(f + 0x90, x);
    let y = (x87_step(contact[1] as f64) - x87_step(direction[1] as f64) * depth).single();
    e.mem.set_f32(f + 0x94, y);
    let triangle_radius = x87_quiet_bits(e.mem.u32(triangle + 0x10));
    let capsule_radius = x87_quiet_bits(e.global::<u32>(FLOAT_TWENTIETH));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_6520, crate::havok::collision_utilities::hkpcollidecapsuleutil_callback::hk_collide_capsule_util_caps_vs_tri(e,crate::word_as(f + 0x80),crate::word_as(capsule_radius),crate::word_as(f + 0xc0),crate::word_as(triangle_radius),crate::word_as(f + 0x3c),crate::word_as(0u32),crate::word_as(0u32),crate::word_as(f + 0x100),crate::word_as(0u32)));
    let first = e.mem.f32(f + 0x11c);
    let second = e.mem.f32(f + 0x13c);
    0.0 <= first && 0.0 <= second
}

/// The ray path of `IsStep`: an `hkpShapeRayCastInput` (frame `+0x80`) from the raised
/// position to it minus `(fCastDepth + radius)` along the direction, both in the body's
/// local space (`setTransformedInversePos` with its rows copied to `+0xC0`), cast by the
/// body's shape (slot 0x20, the `hkBool` result into the frame's `+0x1B`, output at
/// `+0x100`: fraction 1, keys -1). No hit is a step; a hit is one when `00c6d7e0` (with
/// the last valid shape key) refuses its layer.
fn ray_against_body(
    e: &mut Engine,
    this: Ptr<Ctl>,
    f: u32,
    body: u32,
    shape: u32,
    stepped: bool,
) -> bool {
    let position = load4(e, f + 0x60);
    let direction = load4(e, f + 0x50);
    e.mem.set_f32(f + 0x110, 1.0);
    store4(e, f + 0x70, position);
    let reach =
        crate::native::to_float(e.get(this, Ctl::fCastDepth) as f64 + e.mem.f32(f + 0x30) as f64);
    e.mem.set_u32(f + 0xa0, 0);
    e.mem.set_u32(f + 0xa4, 0);
    e.mem.set_f32(f + 0x30, reach);
    e.mem.set_u32(f + 0x140, 0);
    copy_words(e, f + 0xc0, body + 0xf0, 16);
    e.mem.set_u32(f + 0x114, u32::MAX);
    e.mem.set_u32(f + 0x120, u32::MAX);
    let x = (x87_step(position[0] as f64) - x87_step(direction[0] as f64) * reach as f64).single();
    e.mem.set_f32(f + 0x70, x);
    let y = (x87_step(position[1] as f64) - x87_step(reach as f64) * direction[1] as f64).single();
    e.mem.set_f32(f + 0x74, y);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(f + 0x80),
            crate::word_as(f + 0xc0),
            crate::word_as(f + 0x60)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(f + 0x90),
            crate::word_as(f + 0xc0),
            crate::word_as(f + 0x70)
        )
    );
    e.vcall(shape, 0x20, &args![f + 0x1b, f + 0x80, f + 0x100]);
    let hit = 1.0 > e.mem.f32(f + 0x110);
    if !hit {
        return true;
    }
    let mut key = u32::MAX;
    for slot in 0..8 {
        let candidate = e.mem.u32(f + 0x120 + 4 * slot);
        if candidate == u32::MAX {
            break;
        }
        key = candidate;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d7e0,
        fn_00c6d7e0(e, shape, 1, u8::from(stepped), key as i32)
    ) == 0
}

const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MAX: u32 = 0x0040_4010;
/// `float` velocity-modifier time (0.01), rotation time (0.2), push scale (20.0), the
/// size bonus (20.0), the dot base (0.0) and the hit direction's zero vector.
const MODIFIER_TIME: u32 = 0x0101_3ea4;
const ROT_MOD_TIME: u32 = 0x0101_df44;
const PUSH_SCALE: u32 = 0x0109_c9e0;
const LARGE_SIZE_BONUS: u32 = 0x0102_fc70;
const DOT_BASE: u32 = 0x010c_7160;

// Typed from 00c6f500
#[allow(clippy::neg_cmp_op_on_partial_ord)] // the x87 compare treats NaN as "not above 0"
pub fn bhk_character_controller_character_interaction_callback(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    proxy: Ptr,
    event: Ptr,
) {
    let controller = controller_of(this);
    let other = e.mem.u32(proxy.addr() + 0xc0);
    e.call(ADD_REFERENCE, &args![proxy]);
    let old = e.get(controller, Ctl::spBumpedCharProxy);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.set(controller, Ctl::spBumpedCharProxy, proxy.addr());
    if other == 0 {
        return;
    }
    let other = Ptr::<Ctl>::new(other);
    let size = e.get(controller, Ctl::eSize);
    if e.get(other, Ctl::iPriority) > e.get(controller, Ctl::iPriority) {
        return;
    }
    if e.get(other, Ctl::iFlags) & 0x4000 != 0 {
        return;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c950,
        crate::havok::methods::hkp_character_proxy_get_linear_velocity(e, crate::word_as(proxy))
    );
    let zero: f32 = e.global(FLOAT_ZERO);
    let three: f32 = e.global(FLOAT_THREE);
    let half: f32 = e.global(FLOAT_HALF);
    let event = event.addr();

    e.with_stack(0x60, |e, frame| {
        let at = |o: u32| frame.addr() + o;
        // The event's normal, horizontal, normalized when it is not zero.
        let mut normal = load4(e, event + 0x10);
        normal[2] = 0.0;
        let sum = sum_of_squares3(normal);
        if 0.0 < sum {
            let inverse = inverse_length(sum, zero, half, three);
            normal = normal.map(|v| inverse * v);
        }
        // Our horizontal speed.
        let velocity_at = typed_call!(
            crate::magic::FAMILY,
            0x0080_7080,
            crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
                e,
                crate::word_as(controller)
            )
        );
        let mut velocity = load4(e, velocity_at);
        velocity[2] = 0.0;
        let speed = sum_of_squares3(velocity).sqrt();
        let mut scale = x87_quiet(speed);
        if size == 2 {
            let bonus: f64 = e.global(LARGE_SIZE_BONUS);
            scale = (x87_step(speed as f64) + bonus).single();
        }
        let push_scale: f64 = e.global(PUSH_SCALE);
        let factor = (x87_step(scale as f64) * push_scale).single();
        store4(e, at(0x20), normal.map(|v| factor * v));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(at(0x40)),
                crate::word_as(at(0x20))
            )
        );
        let modifier_time = x87_quiet_bits(e.global::<u32>(MODIFIER_TIME));
        let push = load4(e, other.addr() + Ctl::PushDelta.off);
        let delta = load4(e, at(0x20));
        let sum: [f32; 4] = std::array::from_fn(|lane| push[lane] + delta[lane]);
        store4(e, other.addr() + Ctl::PushDelta.off, sum);
        let count = e.get(other, Ctl::iPushCount);
        e.set(other, Ctl::iPushCount, count.wrapping_add(1));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_d4d0, crate::havok::character_controller_steps::bhk_character_controller_set_velocity_modifier(e, crate::word_as(other), crate::word_as(at(0x40)), crate::word_as(f32::from_bits(modifier_time))));
        if e.get(other, Ctl::iFlags) & 1 == 0 {
            return;
        }

        // The contact point relative to the other character, horizontal.
        let point = load4(e, event);
        let position_at = typed_call!(
            crate::havok::FAMILY,
            0x0062_1a40,
            crate::havok::camera_caster::character_proxy_hk_position(e, crate::word_as(other))
        );
        let position = load4(e, position_at);
        let mut offset: [f32; 4] = std::array::from_fn(|lane| point[lane] - position[lane]);
        offset[2] = 0.0;
        // Its projection on the other's horizontal forward vector.
        let mut forward = load4(e, other.addr() + Ctl::ForwardVec.off);
        forward[2] = 0.0;
        let inverse = inverse_length(sum_of_squares3(forward), zero, half, three);
        let unit = forward.map(|v| inverse * v);
        let products = [0, 1, 2, 3].map(|lane| unit[lane] * offset[lane]);
        let along = x87_quiet(products[2] + (products[1] + products[0]));
        let projection = unit.map(|v| along * v);
        let distance = sum_of_squares3(projection).sqrt();
        let half_double: f64 = e.global(HALF);
        let decay: f64 = e.global(ROT_MOD_DECAY);
        let reach = (x87_step(distance as f64)
            / (x87_step(e.get(other, Ctl::fHeight) as f64) * half_double)
            - decay)
            .single();
        // The normal again, horizontal and normalized.
        let mut normal = load4(e, event + 0x10);
        normal[2] = 0.0;
        let inverse = inverse_length(sum_of_squares3(normal), zero, half, three);
        let normal = normal.map(|v| inverse * v);
        // Minus the cosine between our horizontal velocity and the normal.
        let velocity_at = typed_call!(
            crate::magic::FAMILY,
            0x0080_7080,
            crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
                e,
                crate::word_as(controller)
            )
        );
        let mut velocity = load4(e, velocity_at);
        velocity[2] = 0.0;
        let mut facing = 0.0f32;
        let sum = sum_of_squares3(velocity);
        if sum != 0.0 {
            let root = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, x87_quiet(sum) as f64)
            ))
            .f32();
            let inverse = crate::native::to_float(1.0 / root as f64);
            let products = [0, 1, 2, 3].map(|lane| inverse * velocity[lane] * normal[lane]);
            let base: f32 = e.global(DOT_BASE);
            facing = x87_quiet(base - (products[2] + (products[1] + products[0])));
        }
        let product = x87_quiet(crate::native::to_float(facing as f64 * reach as f64));
        let one = 0x3f80_0000u32;
        let upper = e
            .call(FLOAT_MIN, &args![one, x87_quiet_bits(product.to_bits())])
            .f32();
        let clamped = e
            .call(FLOAT_MAX, &args![0u32, x87_quiet_bits(upper.to_bits())])
            .f32();
        if !(clamped > 0.0) {
            return;
        }
        let side = projection[1] * offset[0] - projection[0] * offset[1];
        let mut turn = clamped;
        if 0.0 < side {
            let minus_one: f64 = e.global(MINUS_ONE);
            turn = x87_quiet((x87_step(clamped as f64) * minus_one).single());
        }
        let time = x87_quiet(e.global::<f32>(ROT_MOD_TIME));
        let doubled = x87_quiet(crate::native::to_float(turn as f64 + turn as f64));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_cbc0,
            fn_00c6cbc0(e, other, doubled, time)
        );
    });
}

/// `float` 0.25 and 32.0.
const QUARTER: u32 = 0x0102_90b0;
const THIRTY_TWO: u32 = 0x0102_f070;

/// Whether `CheckInsideOfObject` tests a collidable of the layer `layer - 4` (`0..=0x1a`):
/// the compiler's switch skips the other layers.
fn inside_layer_tested(layer: u32) -> bool {
    matches!(layer, 5 | 9..=11 | 14..=17 | 21..=24)
}

/// Three ray casts of `shape` (slot 0x20) from the input at `frame + 0x20`, each first
/// lifting both ends (z at `+0x28` and `+0x38`) by `step`; true at the first hit (hit
/// fraction below 1).
fn cast_three_rays(e: &mut Engine, frame: u32, shape: u32, step: f32, result: u32) -> bool {
    for _ in 0..3 {
        e.mem.set_u32(frame + 0x80, 0x3f80_0000);
        let from = crate::native::to_float(e.mem.f32(frame + 0x28) as f64 + step as f64);
        e.mem.set_u32(frame + 0x84, u32::MAX);
        e.mem.set_u32(frame + 0x90, u32::MAX);
        e.mem.set_f32(frame + 0x28, from);
        let to = crate::native::to_float(step as f64 + e.mem.f32(frame + 0x38) as f64);
        e.mem.set_f32(frame + 0x38, to);
        e.mem.set_u32(frame + 0xb0, 0);
        e.vcall(shape, 0x20, &args![result, frame + 0x20, frame + 0x70]);
        if 1.0 > e.mem.f32(frame + 0x80) {
            return true;
        }
    }
    false
}

// Typed from 00c6fa20
pub fn bhk_character_controller_check_inside_of_object(e: &mut Engine, this: Ptr<Ctl>) -> bool {
    let phantom = e.get(this, Ctl::spShapePhantom);
    let hk = if phantom != 0 {
        e.mem.u32(phantom + 8)
    } else {
        0
    };
    let quarter: f64 = e.global(QUARTER);
    let step = (x87_step(e.get(this, Ctl::fActorHeight) as f64) * quarter).single();
    let radius = typed_call!(
        FAMILY,
        0x00c6_e280,
        super::world::controller_radius(e, this.cast())
    ) as f64;
    let thirty_two: f64 = e.global(THIRTY_TWO);
    let lift =
        (x87_step(radius) + x87_step(e.global::<f32>(INVERSE_SCALE) as f64) * thirty_two).single();
    let zero: f32 = e.global(FLOAT_ZERO);
    e.with_stack(0xd0, |e, frame| {
        let f = frame.addr();
        store4(e, f + 0x50, [zero, lift, zero, zero]);
        let rotation_owner = if phantom != 0 {
            e.mem.u32(phantom + 8)
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00c7_f700,
            super::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x50),
                Ptr::new(rotation_owner.wrapping_add(0xb0)),
                Ptr::new(f + 0x50)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_e300,
            bhk_character_controller_get_position_ov2(e, this, Ptr::new(f + 0x60))
        );
        let position = load4(e, f + 0x60);
        let direction = load4(e, f + 0x50);
        let end: [f32; 4] = std::array::from_fn(|lane| position[lane] + direction[lane]);
        store4(e, f + 0xc0, end);
        let mut index: i32 = 0;
        if e.mem.i32(hk + 0x164) <= 0 {
            return false;
        }
        loop {
            let entries = e.mem.u32(hk + 0x160);
            let collidable = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            if collidable != 0 {
                let layer = (e.mem.u32(collidable + 0x1c) & 0x7f).wrapping_sub(4);
                let tested = layer > 0x1a || inside_layer_tested(layer);
                let shape = e.mem.u32(collidable);
                if tested && matches!(e.mem.u32(shape + 0xc), 6 | 8 | 10) {
                    e.mem.set_u32(f + 0x80, 0x3f80_0000);
                    e.mem.set_u32(f + 0x84, u32::MAX);
                    e.mem.set_u32(f + 0x90, u32::MAX);
                    e.mem.set_u32(f + 0x40, 0);
                    e.mem.set_u32(f + 0x44, 0);
                    e.mem.set_u32(f + 0xb0, 0);
                    let transform = e.mem.u32(collidable + 8);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f690,
                        crate::havok::vector_geometry::set_transformed_inverse_pos(
                            e,
                            crate::word_as(f + 0x20),
                            crate::word_as(transform),
                            crate::word_as(f + 0x60)
                        )
                    );
                    let transform = e.mem.u32(collidable + 8);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f690,
                        crate::havok::vector_geometry::set_transformed_inverse_pos(
                            e,
                            crate::word_as(f + 0x30),
                            crate::word_as(transform),
                            crate::word_as(f + 0xc0)
                        )
                    );
                    let outward = cast_three_rays(e, f, shape, step, f + 0x1b);
                    let transform = e.mem.u32(collidable + 8);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f690,
                        crate::havok::vector_geometry::set_transformed_inverse_pos(
                            e,
                            crate::word_as(f + 0x20),
                            crate::word_as(transform),
                            crate::word_as(f + 0xc0)
                        )
                    );
                    let transform = e.mem.u32(collidable + 8);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f690,
                        crate::havok::vector_geometry::set_transformed_inverse_pos(
                            e,
                            crate::word_as(f + 0x30),
                            crate::word_as(transform),
                            crate::word_as(f + 0x60)
                        )
                    );
                    if !outward && cast_three_rays(e, f, shape, step, f + 0x1a) {
                        return true;
                    }
                }
            }
            index += 1;
            if index >= e.mem.i32(hk + 0x164) {
                return false;
            }
        }
    })
}

/// `float` 1.1754944e-38 (`0x00800000`): a `SupportHeight` lane equal to it is probed.
const SUPPORT_UNSET: u32 = 0x0102_efc4;
/// `float` global, the largest pitch or roll in degrees (47.0 in the exe image).
const MAX_TILT_DEGREES: u32 = 0x011b_0148;
/// `double` degrees-to-radians factor and its negation.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const NEGATIVE_DEGREES_TO_RADIANS: u32 = 0x0106_4f68;

/// Moves `field` (pitch or roll) towards `target`: when the difference is not 0 (NaN
/// counts), `fPitchMult` is first capped at 1.0 and the angle becomes
/// `difference * fPitchMult + angle`.
fn approach_angle(e: &mut Engine, this: Ptr<Ctl>, field: u32, target: f32) {
    let current = e.mem.f32(this.addr() + field);
    let difference = crate::native::to_float(target as f64 - current as f64);
    if difference == 0.0 {
        return;
    }
    if 1.0 < e.get(this, Ctl::fPitchMult) {
        e.set(this, Ctl::fPitchMult, 1.0);
    }
    let multiplier = e.get(this, Ctl::fPitchMult);
    let value = (x87_step(difference as f64) * multiplier as f64
        + e.mem.f32(this.addr() + field) as f64)
        .single();
    e.mem.set_f32(this.addr() + field, value);
}

/// `value` kept below `limit` (`limit` when not below it, NaN included), then above
/// `-limit`.
fn clamp_tilt(value: f32, limit: f32) -> f32 {
    let capped = if value < limit { value } else { limit };
    let floor = -limit;
    if floor < capped {
        capped
    } else {
        floor
    }
}

/// The z of the ground probe (`00c6e680`) under `FrontBack[index]`.
fn probe_height(e: &mut Engine, this: Ptr<Ctl>, index: u32) -> f32 {
    e.with_stack(0x10, |e, out| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_e680,
            fn_00c6e680(e, this, index, out)
        );
        x87_quiet(e.mem.f32(out.addr() + 8))
    })
}

/// The tilt from two `SupportHeight` lanes (`first`, `first + 1`; a lane equal to the
/// float at `0102efc4` is probed again with `00c6e680`): 0 when they are equal, else the
/// helper `00ec9050` of `rise / fHeight`, limited to `MAX_TILT_DEGREES` (radians) on its
/// side of 0.
fn support_tilt(e: &mut Engine, this: Ptr<Ctl>, first: u32) -> f32 {
    let lanes = this.addr() + Ctl::SupportHeight.off + 4 * first;
    let mut low = x87_quiet(e.mem.f32(lanes));
    let mut high = x87_quiet(e.mem.f32(lanes + 4));
    let unset: f32 = e.global(SUPPORT_UNSET);
    if unset == low {
        low = probe_height(e, this, first);
    }
    if unset == high {
        high = probe_height(e, this, first + 1);
    }
    let rise = crate::native::to_float(high as f64 - low as f64);
    if rise == 0.0 {
        return 0.0;
    }
    let slope = crate::native::to_float(rise as f64 / e.get(this, Ctl::fHeight) as f64);
    let angle = x87_quiet(
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_9050,
            crate::crt::math_a::ci_atan(e, slope as f64)
        ))
        .f32(),
    );
    let degrees = e.global::<f32>(MAX_TILT_DEGREES) as f64;
    if angle > 0.0 {
        let limit = (x87_step(degrees) * e.global::<f64>(DEGREES_TO_RADIANS)).value();
        if limit < angle as f64 {
            return crate::native::to_float(limit);
        }
    } else {
        let limit = (x87_step(degrees) * e.global::<f64>(NEGATIVE_DEGREES_TO_RADIANS)).value();
        if limit > angle as f64 {
            return crate::native::to_float(limit);
        }
    }
    angle
}

/// From `hkSupportNorm` brought into the phantom's frame (`004b4ab0` with its transform
/// `+0xB0`): roll (bit 26) from `-x`, pitch (bit 25) from `y`, each within
/// `±MAX_TILT_DEGREES` in radians.
fn tilt_from_support_normal(e: &mut Engine, this: Ptr<Ctl>) {
    let hk = phantom_object(e, this);
    let normal = e.with_stack(0x10, |e, out| {
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            super::maths::rows_times_vector(
                e,
                out,
                Ptr::new(hk.wrapping_add(0xb0)),
                Ptr::new(this.addr() + Ctl::hkSupportNorm.off)
            )
        );
        load4(e, out.addr())
    });
    let degrees = e.global::<f32>(MAX_TILT_DEGREES) as f64;
    let limit = (x87_step(degrees) * e.global::<f64>(DEGREES_TO_RADIANS)).single();
    let flags = e.get(this, Ctl::iFlags);
    if (flags >> 0x1a) & 1 != 0 {
        let minus_one: f64 = e.global(MINUS_ONE);
        let across = (x87_step(x87_quiet(normal[0]) as f64) * minus_one).single();
        approach_angle(e, this, Ctl::fRollAngle.off, clamp_tilt(across, limit));
    }
    if (flags >> 0x19) & 1 != 0 {
        let along = x87_quiet(normal[1]);
        approach_angle(e, this, Ctl::fPitchAngle.off, clamp_tilt(along, limit));
    }
}

// Typed from 00c70060
pub fn fn_00c70060(e: &mut Engine, this: Ptr<Ctl>) {
    let flags = e.get(this, Ctl::iFlags);
    if (flags >> 0x12) & 1 != 0 {
        return;
    }
    let timer = e.get(this, Ctl::fCalculatePitchTimer);
    if timer.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    if flags & 1 == 0 {
        tilt_from_support_normal(e, this);
        return;
    }
    if (flags >> 0x19) & 1 != 0 {
        let target = support_tilt(e, this, 0);
        approach_angle(e, this, Ctl::fPitchAngle.off, target);
    }
    if (e.get(this, Ctl::iFlags) >> 0x1a) & 1 != 0 {
        let target = support_tilt(e, this, 2);
        approach_angle(e, this, Ctl::fRollAngle.off, target);
    }
}
