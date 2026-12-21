use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicLight` (Xbox PDB), 0x1C bytes; the PC code uses the PDB's
    /// offsets.
    pub struct MagicLight: 0x1c {
        /// `pParent` (Xbox PDB): `NiPointer<NiNode>`.
        0x00 pParent: u32,
        /// `pLightObject` (Xbox PDB): `TESObjectLIGH*`.
        0x04 pLightObject: u32,
        /// `LightData` (Xbox PDB): a `REFR_LIGHT`, its light pointer first.
        0x08 LightData: u32,
        /// `LightData`'s second word (a `float` the code sets to 1.0).
        0x0C fLightDataFade: u32,
        /// `fFadeTimer` (Xbox PDB).
        0x10 fFadeTimer: u32,
        /// `fFadeTargetTime` (Xbox PDB).
        0x14 fFadeTargetTime: u32,
        /// `bFadeIn` (Xbox PDB).
        0x18 bFadeIn: u8,
    }
}

/// `LightData`'s offset.
const LIGHT_DATA: u32 = 0x08;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `004839c0` (`cdecl`, one word: the form of an id), `__RTDynamicCast`
/// (`00ec43fb`) and the type descriptors `01183028` (`TESForm`) and
/// `01183938` (`TESObjectLIGH`).
const LOOKUP_FORM_004839C0: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_LIGH: u32 = 0x0118_3938;
/// The allocator `00aa13e0` (`cdecl`, the size) and the point light
/// constructor `00a7d670` (`thiscall`).
const ALLOCATE: u32 = 0x00aa_13e0;
const POINT_LIGHT_CONSTRUCT: u32 = 0x00a7_d670;
/// `005e3fc0` (`thiscall` on the light form: its colour word, red in the
/// low byte) and `006d2c40` (`thiscall` on the light form: a `float` in
/// `ST0`).
const LIGHT_COLOUR_005E3FC0: u32 = 0x005e_3fc0;
const LIGHT_VALUE_006D2C40: u32 = 0x006d_2c40;
const POINT_DIVIDE_0080ED20: u32 = 0x0080_ed20;
const POINT_SCALE_00439180: u32 = 0x0043_9180;
/// `004bc2e0`, `0050dd50` (`thiscall` on the light, one word: a point) and
/// `0050dd20` (`thiscall` on the light, one `float`).
const LIGHT_SET_COLOUR_004BC2E0: u32 = 0x004b_c2e0;
const LIGHT_SET_POINT_0050DD50: u32 = 0x0050_dd50;
const LIGHT_SET_VALUE_0050DD20: u32 = 0x0050_dd20;
/// The floats 255.0 (`01023cd8`) and 500.0 (`01013d84`), the `double`s
/// 0.0 (`01012060`), 1.0 (`01012070`) and 255.0 (`0101e568`).
const COLOUR_SCALE: u32 = 0x0102_3cd8;
const LIGHT_POINT_X: u32 = 0x0101_3d84;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const COLOUR_SCALE_DOUBLE: u32 = 0x0101_e568;
/// `00450b80` (`cdecl`, one word: the shadow scene node),
/// `ShadowSceneNode::AddLight` (engine map, `00b5c940`, `thiscall`, two
/// words) and `ShadowSceneNode::RemoveLight` (`00b5eed0`, one word).
const SHADOW_SCENE_NODE: u32 = 0x0045_0b80;
const ADD_LIGHT: u32 = 0x00b5_c940;
/// `0050de20` (`thiscall` on the light form, two words).
const LIGHT_UPDATE_0050DE20: u32 = 0x0050_de20;

/// Sets `point` to the light form's colour (the colour word's low, middle
/// and high bytes as floats, `FILD`/`FSTP`).
fn colour_point(e: &mut Engine, light: u32, point: u32) {
    let colour = typed_call!(
        crate::forms::FAMILY,
        0x005e_3fc0,
        crate::forms::run_005e::impact_set_id(e, crate::word_as(light))
    )
    .into_ret()
    .u32();
    let blue = x87_store32(f64::from((colour >> 16) & 0xff));
    let green = x87_store32(f64::from(((colour & 0xffff) >> 8) & 0xff));
    let red = x87_store32(f64::from(colour & 0xff));
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, point, red, green, blue)
    );
}

/// The light (`LightData`'s pointer).
fn light(e: &mut Engine, this: Ptr<MagicLight>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
    )
}

/// The size `Init` allocates the magic light's point light at (the `PUSH 0xFC` at `0x81C094`):
/// 0xFC. JIP's H03 (group GL's row and handler) writes 0x110 into the push (its light data after
/// the game's object); the seam `0x81C095` answers the size (no words). One load while JIP is not
/// installed.
fn point_light_size(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0081_c095, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    }
}

// Typed from 0081c030
/// `MagicLight::Init` (engine map; `thiscall`, `RET 8`: the light form's id
/// word and the parent node): `pLightObject` is the form (`004839c0`) cast
/// to `TESObjectLIGH`; with one, a new point light (0xFC bytes, `00a7d670`)
/// becomes `LightData`'s light with the fade word 1.0, its colour the
/// form's colour divided by 255 (`0080ed20`), its point (500, 0, 0)
/// (`0050dd50`), its value the form's `006d2c40` (`0050dd20`); it is added
/// to the shadow scene node when there is one (`AddLight` with 1), the
/// parent is stored and its slot +0xDC attaches the light (with 1).
pub fn magic_light_init(e: &mut Engine, this: Ptr<MagicLight>, form: u32, parent: u32) {
    let base = this.addr();
    let found = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(found),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_LIGH),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.set(this, MagicLight::pLightObject, object);
    if e.get(this, MagicLight::pLightObject) == 0 {
        return;
    }
    let size = point_light_size(e);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    let created = if block != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_d670,
            crate::geometry::nimain_objects::point_light_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(LIGHT_DATA)),
            crate::word_as(created)
        )
    );
    e.set(this, MagicLight::fLightDataFade, 1.0f32.to_bits());
    e.with_stack(0x18, |e, locals| {
        // `[EBP-0x1c]` (the colour) and `[EBP-0x28]` (the point).
        let colour = locals.addr().wrapping_add(0xc);
        let point = locals.addr();
        let object = e.get(this, MagicLight::pLightObject);
        colour_point(e, object, colour);
        let scale = x87_quiet_bits(e.global::<u32>(COLOUR_SCALE));
        typed_call!(
            crate::magic::FAMILY,
            0x0080_ed20,
            crate::magic::light_effect::fn_0080ed20(
                e,
                crate::word_as(colour),
                crate::word_as(scale)
            )
        );
        let light_object = light(e, this);
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_c2e0,
            crate::game_update::cell_frame::light_set_color(
                e,
                crate::word_as(light_object),
                crate::word_as(colour)
            )
        );
        let x = x87_quiet_bits(e.global::<u32>(LIGHT_POINT_X));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, x, 0u32, 0u32)
        );
        let light_object = light(e, this);
        typed_call!(
            crate::forms::FAMILY,
            0x0050_dd50,
            crate::forms::file_records::update_after_change(
                e,
                crate::word_as(light_object),
                crate::word_as(point)
            )
        );
    });
    let object = e.get(this, MagicLight::pLightObject);
    let value = typed_call!(
        crate::pathing::FAMILY,
        0x006d_2c40,
        crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(object))
    )
    .into_ret()
    .st0;
    let value = x87_store32(value);
    let light_object = light(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd20,
        crate::forms::methods::update_after_change(
            e,
            crate::word_as(light_object),
            crate::word_as(value)
        )
    );
    let shadow = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    if shadow != 0 {
        let light_object = light(e, this);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_c940,
            crate::scene_node::lists::add_light(
                e,
                crate::word_as(shadow),
                crate::word_as(light_object),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base), crate::word_as(parent))
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base));
    let light_object = light(e, this);
    e.vcall(node, 0xdc, &args![light_object, 1u32]);
}

// Typed from 0081c320
/// The `MagicLight` update (`thiscall`, `RET 4`: the elapsed seconds;
/// unnamed in the engine map). With a light form: while
/// `fFadeTargetTime` is above 0, the fade timer advances, the light's
/// colour becomes the form's colour scaled by the fade (`timer / target`
/// fading in, `1 - timer / target` fading out, ended at 1 or 0, which
/// clears the target time) divided by 255; then `0050de20` on the form
/// with `LightData` and 0.
pub fn fn_0081c320(e: &mut Engine, this: Ptr<MagicLight>, seconds: f32) {
    let base = this.addr();
    if e.get(this, MagicLight::pLightObject) == 0 {
        return;
    }
    let target = e.get(this, MagicLight::fFadeTargetTime);
    if x87_load32(target) > e.global::<f64>(ZERO_DOUBLE) {
        let timer = e.get(this, MagicLight::fFadeTimer);
        let timer = x87_store32(x87_add(x87_load32(timer), x87_m32(seconds.to_bits())));
        e.set(this, MagicLight::fFadeTimer, timer);
        e.with_stack(0xc, |e, colour| {
            let colour = colour.addr();
            let object = e.get(this, MagicLight::pLightObject);
            colour_point(e, object, colour);
            let timer = x87_load32(e.get(this, MagicLight::fFadeTimer));
            let target = x87_m32(e.get(this, MagicLight::fFadeTargetTime));
            let mut fade = if e.get(this, MagicLight::bFadeIn) != 0 {
                x87_store32(x87_div(timer, target))
            } else {
                x87_store32(x87_sub(1.0, x87_div(timer, target)))
            };
            if x87_load32(fade) > e.global::<f64>(ONE_DOUBLE) {
                e.set(this, MagicLight::fFadeTargetTime, 0);
                fade = 1.0f32.to_bits();
            } else if x87_load32(fade) < e.global::<f64>(ZERO_DOUBLE) {
                e.set(this, MagicLight::fFadeTargetTime, 0);
                fade = 0;
            }
            let scale = x87_store32(x87_div(
                x87_load32(fade),
                e.global::<f64>(COLOUR_SCALE_DOUBLE),
            ));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(colour),
                    crate::word_as(x87_quiet_bits(scale))
                )
            );
            let light_object = light(e, this);
            typed_call!(
                crate::game_update::FAMILY,
                0x004b_c2e0,
                crate::game_update::cell_frame::light_set_color(
                    e,
                    crate::word_as(light_object),
                    crate::word_as(colour)
                )
            );
        });
    }
    let object = e.get(this, MagicLight::pLightObject);
    e.call(
        LIGHT_UPDATE_0050DE20,
        &args![object, base.wrapping_add(LIGHT_DATA), 0u32],
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_c030, magic_light_init(Ptr<MagicLight>, u32, u32)),
        entry!(0x0081_c320, fn_0081c320(Ptr<MagicLight>, f32)),
    ]
}
