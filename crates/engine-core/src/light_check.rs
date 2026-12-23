//! Shared NV_LIGHT_CHECK output for shadow nodes and the character preview.
use crate::Engine;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

const LIGHT_SP_LIGHT: u32 = 0xf8;

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NV_LIGHT_CHECK").is_some())
}

/// Prints one line while under the cap.
pub fn say(text: &str) {
    static LINES: AtomicU32 = AtomicU32::new(0);
    if LINES.fetch_add(1, Ordering::Relaxed) < 400 {
        println!("light check: {text}");
    }
}

pub fn word(e: &Engine, a: u32) -> Option<u32> {
    e.mem.is_mapped(a).then(|| e.mem.u32(a))
}

pub fn float(e: &Engine, a: u32) -> String {
    word(e, a).map_or("?".into(), |w| format!("{}", f32::from_bits(w)))
}

/// A light's `NiLight` in words.
pub fn light_text(e: &Engine, light: u32) -> String {
    let Some(ni) = word(e, light.wrapping_add(LIGHT_SP_LIGHT)) else {
        return format!("light {light:08x} (unmapped)");
    };
    if ni == 0 || !e.mem.is_mapped(ni) {
        return format!("light {light:08x} NiLight {ni:08x}");
    }
    format!(
        "light {light:08x} NiLight {ni:08x} culled {} dimmer {} radius {} at ({}, {}, {}) shadow {}",
        e.mem.u32(ni + 0x30) & 1,
        float(e, ni + 0xc4),
        float(e, ni + 0xe0),
        float(e, ni + 0x8c),
        float(e, ni + 0x90),
        float(e, ni + 0x94),
        e.mem.u8(light.wrapping_add(0xec)),
    )
}

/// Diagnostic only, not exe behaviour (`NV_LIGHT_CHECK`, see
/// `engine_bs::units::bsshader::shadowscenenode::light_check`): after `OnMenuOpen` added the
/// face lights to scene node 3, prints the loaded model and its node, how many lights
/// `AddAllLightsFromNode_Recurse` found, the radius it gave them (3 x the player's bound
/// radius), the player's bound, and each light in node 3's light list (+0xb4) and add queue (+0xe4).
pub fn race_menu_light_check(
    e: &Engine,
    me: u32,
    model: u32,
    light_node: u32,
    graph: u32,
    found: u32,
    radius: f32,
) {
    if !on() {
        return;
    }
    let player = e.mem.u32(me + 0xfc);
    let bound = if player != 0 {
        e.mem.u32(player + 0x20)
    } else {
        0
    };
    let bound_text = if bound != 0 && e.mem.is_mapped(bound) {
        format!(
            "({}, {}, {}) r {}",
            e.mem.f32(bound),
            e.mem.f32(bound + 4),
            e.mem.f32(bound + 8),
            e.mem.f32(bound + 0xc)
        )
    } else {
        format!("{bound:08x}")
    };
    say(&format!(
        "race menu open: face-light model {model:08x} node {light_node:08x}, scene node 3 \
         {graph:08x}: {found} lights found, radius {radius}; player {player:08x} bound {bound_text}"
    ));
    if graph == 0 {
        return;
    }
    for (list, label) in [(0xb4u32, "light list"), (0xe4, "queued to add")] {
        let mut item = e.mem.u32(graph + list);
        while item != 0 && e.mem.is_mapped(item) {
            let light = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if light != 0 {
                say(&format!("  node 3 {label}: {}", light_text(e, light)));
            }
        }
    }
}
