//! Rebuild climate geometry and reload textures when the sky becomes visible.
use super::{clouds, moon, pointer_get, stars, state, weather_fields, FAMILY};
use crate::{
    cell_refs, crt, dispatch, distant_terrain, extra_data, forms, game_update, magic, multibound,
    scene,
};
use engine_core::{extend::jip_patches, prelude::*};

fn text_buffer(e: &mut Engine, work: impl FnOnce(&mut Engine, Ptr)) {
    e.with_stack(8, |e, text| {
        typed_call!(
            magic::FAMILY,
            0x0040_37b0,
            magic::lifecycle::calendar_get_date_string(e, text)
        );
        work(e, text);
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, text)
        );
    });
}

fn with_texture(e: &mut Engine, work: impl FnOnce(&mut Engine, Ptr)) {
    e.with_stack(4, |e, slot| {
        super::pointer_make(e, slot.addr());
        work(e, slot);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, slot)
        );
    });
}

fn property(e: &mut Engine, node: u32, kind: i32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, node, kind)
    )
}

fn texture(e: &mut Engine, slot: Ptr, path: u32) -> u32 {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(path), crate::word_as(1u32), crate::word_as(slot), crate::word_as(1u32), crate::word_as(0u32)); words path, 1u32, slot, 1u32, 0u32);
    pointer_get(e, slot.addr())
}

fn bind(e: &mut Engine, material: u32, image: u32) {
    typed_call!(
        FAMILY,
        0x0063_48e0,
        clouds::base_map_assign(e, Ptr::new(material), image)
    );
}

fn load_if_present(e: &mut Engine, slot: Ptr, path: u32, material: u32) -> bool {
    let image = texture(e, slot, path);
    if image == 0 {
        return false;
    }
    bind(e, material, image);
    true
}

fn show(e: &mut Engine, node: u32, found: bool) {
    typed_call!(
        FAMILY,
        0x0063_5fe0,
        moon::moon_set_object_flag(e, Ptr::new(node), u8::from(found))
    );
}

fn valid(e: &mut Engine, entry: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0048_cee0,
        forms::component_parts::string_part_length(e, entry)
    ) != 0
}
fn name(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0040_8da0,
        cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(entry))
    )
}

fn path_for_sun(e: &mut Engine, text: Ptr, entry: u32, glare: bool) {
    let substitute = glare && e.global::<u8>(0x011f_941e) == 0 && {
        let file = name(e, entry);
        e.call(0x0040_4dc0, &args![file, 0x0102_d7c4u32]).u32() == 0
    };
    let prefix = if substitute {
        0x0104_eeb8
    } else {
        e.vcall(entry, 0x18, &[]).u32()
    };
    typed_call!(
        extra_data::FAMILY,
        0x0043_8390,
        extra_data::object_templates::fn_00438390(e, text.addr(), prefix)
    );
    if !substitute {
        let file = name(e, entry);
        typed_call!(
            magic::FAMILY,
            0x0040_4820,
            magic::operations::bs_string_append(e, text, Ptr::new(file))
        );
    }
}

fn entry_at(e: &mut Engine, climate: u32, index: i32) -> Option<u32> {
    let entry = typed_call!(
        FAMILY,
        0x0063_cfa0,
        weather_fields::climate_entry(e, climate, index)
    );
    (!entry.is_null() && valid(e, entry.addr())).then_some(entry.addr())
}

fn glare_index(e: &mut Engine) -> i32 {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(word) = e.site(0x0063_e705, &[]) {
            return i32::from(i8::from_le_bytes([word.to_le_bytes()[0]]));
        }
    }
    0
}

enum SunSource {
    Climate(u32),
    VisibleSky(u32),
}
impl SunSource {
    fn climate(&self, e: &Engine) -> u32 {
        match *self {
            Self::Climate(climate) => climate,
            Self::VisibleSky(sky) => e.mem.u32(sky + 12),
        }
    }
}

fn disc(e: &mut Engine, text: Ptr, entry: u32, slot: Ptr, material: u32) -> bool {
    path_for_sun(e, text, entry, false);
    let path = pointer_get(e, text.addr());
    load_if_present(e, slot, path, material)
}

fn glare(e: &mut Engine, text: Ptr, sun: u32, source: &SunSource, mut found: bool) {
    let node = typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(sun))
    );
    show(e, node, found);
    let mesh = typed_call!(FAMILY, 0x0063_d040, state::word_at_14(e, sun));
    let material = property(e, mesh, 3);
    let climate = source.climate(e);
    let index = match source {
        SunSource::Climate(_) => 1,
        SunSource::VisibleSky(_) => glare_index(e),
    };
    // A missing entry leaves the disc's success flag in place.
    if let Some(entry) = entry_at(e, climate, index) {
        path_for_sun(e, text, entry, true);
        with_texture(e, |e, slot| {
            let path = pointer_get(e, text.addr());
            found = load_if_present(e, slot, path, material);
        });
    }
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(sun))
    );
    show(e, node.addr(), found);
}

fn sun_textures(e: &mut Engine, sun: u32, source: SunSource) {
    text_buffer(e, |e, text| {
        let mesh = typed_call!(
            distant_terrain::FAMILY,
            0x006f_a820,
            distant_terrain::runs::held_at_10(e, Ptr::new(sun))
        );
        let material = property(e, mesh, 3);
        let mut found = false;
        // On a visibility change the disc reference survives through the glare load.
        match source {
            SunSource::Climate(climate) => {
                if let Some(entry) = entry_at(e, climate, 0) {
                    with_texture(e, |e, slot| found = disc(e, text, entry, slot, material));
                }
                glare(e, text, sun, &source, found);
            }
            SunSource::VisibleSky(_) => with_texture(e, |e, slot| {
                let climate = source.climate(e);
                if let Some(entry) = entry_at(e, climate, 0) {
                    found = disc(e, text, entry, slot, material);
                }
                glare(e, text, sun, &source, found);
            }),
        }
    });
}

fn star_geometry(e: &mut Engine, stars: u32, climate: u32) {
    let file = typed_call!(
        FAMILY,
        0x0063_cfe0,
        weather_fields::climate_geometry(e, climate)
    );
    typed_call!(
        FAMILY,
        0x0063_fdb0,
        stars::stars_load_geometry(e, Ptr::new(stars), file)
    );
}

struct Orbit {
    slot: u32,
    name: u32,
    size: u32,
    settings: [u32; 5],
}
const MASSER: Orbit = Orbit {
    slot: 0x30,
    name: 0x0104_eeb0,
    size: 0x011c_cc18,
    settings: [
        0x011c_cc54,
        0x011c_cbfc,
        0x011c_cba4,
        0x011c_cc94,
        0x011c_ccb8,
    ],
};
const SECUNDA: Orbit = Orbit {
    slot: 0x34,
    name: 0x0104_eea8,
    size: 0x011c_ccec,
    settings: [
        0x011c_cc7c,
        0x011c_cbcc,
        0x011c_cc64,
        0x011c_cbe8,
        0x011c_cb98,
    ],
};

fn create_moon(e: &mut Engine, orbit: &Orbit) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x7c));
    if block.is_null() {
        return 0;
    }
    let slot = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(orbit.size))
    );
    let size = e.mem.u32(slot);
    let [z, speed, shadow, end, start] = orbit.settings.map(|key| {
        let slot = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, key)
        );
        e.mem.f32(slot)
    });
    typed_call!(
        FAMILY,
        0x0063_4a70,
        moon::moon_constructor(
            e,
            block,
            Ptr::new(orbit.name),
            start,
            end,
            shadow,
            speed,
            z,
            size
        )
    )
    .addr()
}

fn sync_moon(e: &mut Engine, sky: u32, orbit: &Orbit, wanted: bool) {
    let old = e.mem.u32(sky + orbit.slot);
    if !wanted {
        if old != 0 {
            e.vcall(old, 0, &args![1u32]);
        }
        e.mem.set_u32(sky + orbit.slot, 0);
    } else if old == 0 {
        let moon = create_moon(e, orbit);
        e.mem.set_u32(sky + orbit.slot, moon);
        let root = pointer_get(e, sky + 8);
        e.vcall(moon, 0x10, &args![root, orbit.name]);
    }
}

// Typed from 0063ca20
pub fn rebuild(e: &mut Engine, sky: u32) {
    if e.mem.u32(sky + 0x118) & 0x40 == 0 {
        return;
    }
    let mode = e.mem.u32(sky + 0xf8);
    let climate = e.mem.u32(sky + 12);
    let stars = e.mem.u32(sky + 0x24);
    if stars != 0 && matches!(mode, 2 | 3) {
        star_geometry(e, stars, climate);
    }
    let sun = e.mem.u32(sky + 0x28);
    if sun != 0 && matches!(mode, 2 | 3) {
        sun_textures(e, sun, SunSource::Climate(climate));
    }
    let big = typed_call!(FAMILY, 0x0063_d000, weather_fields::has_masser(e, climate));
    sync_moon(e, sky, &MASSER, big);
    let small = typed_call!(FAMILY, 0x0063_d020, weather_fields::has_secunda(e, climate));
    sync_moon(e, sky, &SECUNDA, small);
    let root = pointer_get(e, sky + 4);
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(root))
    );
    e.with_stack(12, |e, data| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data.addr(), 0.0, 0, 0)
        );
        let root = pointer_get(e, sky + 4);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(root), data.addr())
        );
    });
    let flags = e.mem.u32(sky + 0x118);
    e.mem.set_u32(sky + 0x118, flags & !0x40);
}

fn layer_entry(e: &mut Engine, sky: u32, layer: i32) -> u32 {
    let weather = e.mem.u32(sky + 0x10);
    typed_call!(
        FAMILY,
        0x0063_47a0,
        clouds::cloud_texture(e, weather, layer)
    )
}

fn layer_material(e: &mut Engine, sky: u32, layer: i32, kind: i32) -> u32 {
    let bank = e.mem.u32(sky + 0x2c);
    let node = typed_call!(FAMILY, 0x0063_c440, state::cloud_node(e, bank, layer));
    property(e, node.addr(), kind)
}

fn cloud_layer(e: &mut Engine, sky: u32, layer: i32) {
    if layer_entry(e, sky, layer) == 0 {
        return;
    }
    let entry = layer_entry(e, sky, layer);
    if !valid(e, entry) {
        return;
    }
    text_buffer(e, |e, text| {
        let first = layer_entry(e, sky, layer);
        let second = layer_entry(e, sky, layer);
        let file = name(e, second);
        let prefix = e.vcall(first, 0x18, &[]).u32();
        typed_call!(magic::FAMILY,0x0040_6f60,magic::methods::format_string(e,&args![text,0x0101_996cu32,prefix,file]); words text,0x0101_996cu32,prefix,file);
        let path = pointer_get(e, text.addr());
        if typed_call!(
            game_update::FAMILY,
            0x0045_6a20,
            game_update::tes_helpers::file_finder_exist(e, path, 0, 0, u32::MAX)
        ) != 0
            && layer_material(e, sky, layer, 5) != 0
        {
            with_texture(e, |e, slot| {
                let path = pointer_get(e, text.addr());
                let image = texture(e, slot, path);
                let material = layer_material(e, sky, layer, 3);
                bind(e, material, image);
            });
        }
    });
}

fn shadow(e: &mut Engine, sky: u32, offset: u32) {
    let moon = e.mem.u32(sky + offset);
    if moon == 0 {
        return;
    }
    let mesh = pointer_get(e, moon + 0x14);
    let material = property(e, mesh, 3);
    with_texture(e, |e, slot| {
        let found = load_if_present(e, slot, 0x0104_ed3c, material);
        let node = pointer_get(e, moon + 0x14);
        show(e, node, found);
        let current = e.mem.u32(sky + offset);
        e.mem.set_u32(current + 0x70, 2);
    });
}

// Typed from 0063e2f0
pub fn load(e: &mut Engine, sky: u32) {
    state::timed(e, 0x8dc, |e| {
        if e.mem.u32(sky + 0x2c) != 0 && e.mem.u32(sky + 0x10) != 0 {
            let world = e.global::<u32>(0x011d_df38);
            if !typed_call!(
                extra_data::FAMILY,
                0x0042_ce10,
                extra_data::classes::flag_2_of_244(e, world)
            ) {
                let mut layer = 0;
                loop {
                    let bank = e.mem.u32(sky + 0x2c);
                    let count = typed_call!(
                        FAMILY,
                        0x0063_4830,
                        clouds::clouds_get_num_layers(e, Ptr::new(bank))
                    );
                    if layer >= i32::from_ne_bytes(count.to_ne_bytes()) {
                        break;
                    }
                    cloud_layer(e, sky, layer);
                    layer += 1;
                }
            }
        }
        for offset in [0x30, 0x34] {
            shadow(e, sky, offset);
        }
        let sun = e.mem.u32(sky + 0x28);
        if sun != 0 && e.mem.u32(sky + 12) != 0 {
            sun_textures(e, sun, SunSource::VisibleSky(sky));
        }
        let stars = e.mem.u32(sky + 0x24);
        let climate = e.mem.u32(sky + 12);
        if stars != 0 && climate != 0 {
            star_geometry(e, stars, climate);
        }
    });
}
