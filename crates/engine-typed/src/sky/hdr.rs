//! Time-of-day image space modifiers for current and previous weather.
use super::{colors, runs, FAMILY};
use crate::{animation, cell_refs, crt, dispatch, forms, native::to_float, scripts};
use engine_core::x87::x87_step;
use engine_core::{extend::jip_patches, prelude::*};

const CURRENT: u32 = 0x11c;
const PREVIOUS: u32 = 0x124;
const INSTALL_ORDER: [u32; 4] = [CURRENT, PREVIOUS, CURRENT + 4, PREVIOUS + 4];

fn create(e: &mut Engine) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x30));
    if block == 0 {
        return 0;
    }
    typed_call!(
        cell_refs::FAMILY,
        0x0052_9490,
        cell_refs::scene_effects::construct_default_modifier(e, Ptr::new(block))
    )
    .addr()
}

fn attach(e: &mut Engine, instance: u32) {
    e.with_stack(4, |e, temp| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, temp, Ptr::new(instance))
        );
        let owner = e.global::<u32>(0x011d_ea10);
        let manager = typed_call!(
            dispatch::FAMILY,
            0x0043_b5d0,
            dispatch::scene::loaded_lock(e, Ptr::new(owner))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0063_1540,
            crate::havok::unplaced_a_006::ni_pointer_list_push_front(
                e,
                crate::word_as(manager),
                crate::word_as(temp)
            )
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, temp)
        );
    });
}

fn initialize(e: &mut Engine, sky: u32) {
    // Construct current first but register previous first, one time slot at a time.
    for slot in [0, 4] {
        for base in [CURRENT, PREVIOUS] {
            let instance = create(e);
            e.mem.set_u32(sky + base + slot, instance);
        }
        for base in [PREVIOUS, CURRENT] {
            let instance = e.mem.u32(sky + base + slot);
            attach(e, instance);
        }
    }
    for offset in INSTALL_ORDER {
        let instance = Ptr::new(e.mem.u32(sky + offset));
        typed_call!(
            scripts::FAMILY,
            0x005b_bd60,
            scripts::methods::tesscriptfunctions_clear_offset(e, instance, 1)
        );
    }
    for offset in INSTALL_ORDER {
        let instance = e.mem.u32(sky + offset);
        e.mem.set_u8(instance + 8, 1);
    }
}

struct Light {
    first: u32,
    second: Option<u32>,
    blend: f64,
}

fn twilight(hour: f32, start: f32, end: f32, half: f64, dawn: bool) -> Light {
    let span = f64::from(((x87_step(f64::from(end)) - f64::from(start)) * half).single());
    let middle = f64::from(to_float(f64::from(start) + span));
    let hour = f64::from(hour);
    let before = middle > hour;
    let distance = if before {
        (x87_step(middle) - hour).value()
    } else {
        (x87_step(hour) - middle).value()
    };
    Light {
        first: if dawn { 0 } else { 2 },
        second: Some(if before == dawn { 3 } else { 1 }),
        blend: f64::from((x87_step(1.0) - x87_step(distance) / span).single()),
    }
}

fn daylight(
    e: &mut Engine,
    site: u32,
    hour: f32,
    start: f32,
    end: f32,
    (mut first, mut second): (u32, u32),
) -> Light {
    // G19 returns the two time indices packed into the low bytes.
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(pair) = e.site(site, &[]) {
            first = pair & 255;
            second = (pair >> 8) & 255;
        }
    }
    let end = f64::from(end);
    let span = f64::from(to_float(end - f64::from(start)));
    Light {
        first,
        second: Some(second),
        blend: f64::from((x87_step(1.0) - (x87_step(end) - f64::from(hour)) / span).single()),
    }
}

fn lighting(e: &mut Engine, sky: u32) -> Light {
    let dawn = typed_call!(FAMILY, 0x0063_b9b0, colors::dawn(e, sky));
    let day = typed_call!(
        forms::FAMILY,
        0x0059_5f50,
        forms::media::level_1(e, Ptr::new(sky))
    );
    let evening = typed_call!(
        forms::FAMILY,
        0x0059_5fc0,
        forms::media::level_2(e, Ptr::new(sky))
    );
    let dusk = typed_call!(FAMILY, 0x0063_ba30, colors::dusk(e, sky));
    let hour = e.mem.f32(sky + 0xec);
    let noon = e.mem.f32(sky + 0x12c);
    let half = e.global::<f64>(0x0101_1588);
    if dawn < hour && hour < day {
        return twilight(hour, dawn, day, half, true);
    }
    if day < hour && hour < noon {
        return daylight(e, 0x0063_f385, hour, day, noon, (1, 4));
    }
    if noon < hour && hour < evening {
        return daylight(e, 0x0063_f3f7, hour, noon, evening, (4, 1));
    }
    if evening < hour && hour < dusk {
        return twilight(hour, evening, dusk, half, false);
    }
    let first = if dusk <= hour || hour <= dawn {
        3
    } else {
        e.call(0x005b_5e40, &args![0x0104_ee38u32]);
        1
    };
    Light {
        first,
        second: None,
        blend: 1.0,
    }
}

fn weight(e: &mut Engine, instance: u32, value: f32) {
    typed_call!(
        FAMILY,
        0x0063_f790,
        runs::store_float_at_0c(e, Ptr::new(instance), value)
    );
}

fn apply(e: &mut Engine, slot: u32, weather: u32, index: Option<u32>, amount: f64) {
    let Some(index) = index else {
        let instance = e.mem.u32(slot);
        weight(e, instance, 0.0);
        return;
    };
    let mut form = if weather == 0 {
        0
    } else {
        typed_call!(
            forms::FAMILY,
            0x0058_22a0,
            forms::components::copy_component_get_stride(e, Ptr::new(weather + 0x18), index)
        )
    };
    if form == 0 {
        form = typed_call!(
            forms::FAMILY,
            0x0053_2ff0,
            forms::fallout_shared::modifier_default(e)
        );
    }
    let instance = e.mem.u32(slot);
    if form != 0 {
        weight(e, instance, to_float(amount));
        typed_call!(
            forms::FAMILY,
            0x0050_f9a0,
            forms::object::set_previous(e, instance, form)
        );
    }
}

// Typed from 0063ef20
pub fn update(e: &mut Engine, sky: u32) {
    if e.mem.u32(sky + CURRENT) == 0 {
        initialize(e, sky);
    }
    if e.mem.u32(sky + 0xf8) <= 1 {
        for offset in [CURRENT, CURRENT + 4, PREVIOUS, PREVIOUS + 4] {
            let instance = e.mem.u32(sky + offset);
            weight(e, instance, 0.0);
        }
        return;
    }
    let light = lighting(e, sky);
    let current = e.mem.u32(sky + 0x10);
    let pct = f64::from(e.mem.f32(sky + 0xf4));
    apply(
        e,
        sky + CURRENT,
        current,
        Some(light.first),
        pct * light.blend,
    );
    let current = if light.second.is_some() {
        e.mem.u32(sky + 0x10)
    } else {
        0
    };
    apply(
        e,
        sky + CURRENT + 4,
        current,
        light.second,
        (1.0 - light.blend) * pct,
    );
    let previous = e.mem.u32(sky + 0x14);
    let one = e.global::<f64>(0x0101_2070);
    if previous != 0 && pct < one {
        apply(
            e,
            sky + PREVIOUS,
            previous,
            Some(light.first),
            (1.0 - pct) * light.blend,
        );
        apply(
            e,
            sky + PREVIOUS + 4,
            previous,
            light.second,
            (1.0 - pct) * (1.0 - light.blend),
        );
    } else {
        for offset in [PREVIOUS, PREVIOUS + 4] {
            let instance = e.mem.u32(sky + offset);
            weight(e, instance, 0.0);
        }
    }
}
