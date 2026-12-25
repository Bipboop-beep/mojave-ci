//! Where an F12 report was taken (`place.txt` in the report's folder, and one line in the log): the
//! worldspace or interior cell (editor id and form id), the grid cell, the player's position and
//! view angles, the game hour, the weather and the lighting switches. Written by the host's main
//! loop between two of the game's frames when a report waits for it
//! (`engine_platform::d3d9real::report_place_wanted`); read only, nothing in the game changes.

use engine::Engine;

/// `PlayerCharacter` (the pointer), the reference's rotation (x, y, z radians) and position, its
/// parent cell (`008d6f30`).
const PLAYER: u32 = 0x011d_ea3c;
const ROTATION: u32 = 0x24;
const POSITION: u32 = 0x30;
const PARENT_CELL: u32 = 0x40;
/// `TESFullName`'s string in a form (the component at `+0x18`, its `BSString` at `+0x1c`: the text, then its length).
const FULL_NAME: u32 = 0x1c;
/// A form's id; `GetEditorID` (virtual at +0x130, a C string).
const FORM_ID: u32 = 0x0c;
const GET_EDITOR_ID: u32 = 0x130;
/// `TESObjectCELL`: its flags (bit 0 interior, `00425fd0`) and worldspace (`0054ddd0`).
const CELL_FLAGS: u32 = 0x24;
const CELL_WORLD_SPACE: u32 = 0xc0;
/// The calendar (`Calendar::GetHour`, `00867da0`: its `GameHour` global at +0x0c, the global's
/// value at +0x24; 12 without one).
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_HOUR: u32 = 0x0c;
const GLOBAL_VALUE: u32 = 0x24;
/// `Sky::pInstance` and its current weather (+0x10, `0044edb0`).
const SKY: u32 = 0x011c_cb78;
const SKY_WEATHER: u32 = 0x10;
/// A grid cell's side in game units.
const CELL_SIZE: f32 = 4096.0;
/// The lighting switches named in the place (the process's settings).
const SWITCHES: [&str; 8] = [
    "NV_D3D9",
    "NV_WGPU_BACKEND",
    "NV_AO",
    "NV_AO_STRENGTH",
    "NV_SUN_SHADOWS",
    "NV_SUN_SHADOWS_CHARACTERS",
    "NV_SUN_LIGHT_FROM_SKY",
    "NV_PRESET",
];

/// A form as the place names it: its editor id (none: empty) and form id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named {
    pub editor_id: String,
    pub form_id: u32,
}

/// What `place.txt` says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    /// The player's cell and whether it is an interior; its worldspace (exteriors).
    pub cell: Option<Named>,
    pub interior: bool,
    pub world_space: Option<Named>,
    /// Position (game units) and rotation (radians, x pitch and z heading as the game keeps them).
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub hour: f32,
    pub weather: Option<Named>,
    /// The lighting switches set (name, value) and the renderer's own states.
    pub switches: Vec<(String, String)>,
}

/// The exterior grid cell of a position (as the game's `coc`/`cow` count them).
pub fn grid(position: [f32; 3]) -> (i32, i32) {
    (
        (position[0] / CELL_SIZE).floor() as i32,
        (position[1] / CELL_SIZE).floor() as i32,
    )
}

/// A form's name as plain text: `EDID (0x0001abcd)`, or the id alone.
fn named(n: &Option<Named>) -> String {
    match n {
        None => "none".into(),
        Some(n) if n.editor_id.is_empty() => format!("{:#010x}", n.form_id),
        Some(n) => format!("{} ({:#010x})", n.editor_id, n.form_id),
    }
}

/// `place.txt`'s lines (`\n` ends; the report writes Windows line ends), with the console's own
/// words to stand there again (`cow`/`coc`, `player.setpos`, `player.setangle`, `set gamehour`).
pub fn text(p: &Place) -> String {
    let (gx, gy) = grid(p.position);
    let degrees = p.rotation.map(f32::to_degrees);
    let mut out = String::new();
    if p.interior {
        out += &format!("interior cell: {}\n", named(&p.cell));
    } else {
        out += &format!("worldspace: {}\n", named(&p.world_space));
        out += &format!("cell: {} at grid ({gx}, {gy})\n", named(&p.cell));
    }
    out += &format!(
        "position: {:.0} {:.0} {:.0}\n",
        p.position[0], p.position[1], p.position[2]
    );
    out += &format!(
        "view: pitch {:.1} heading {:.1} (degrees)\n",
        degrees[0], degrees[2]
    );
    out += &format!("game hour: {:.2}\n", p.hour);
    out += &format!("weather: {}\n", named(&p.weather));
    let switches: Vec<String> = p.switches.iter().map(|(k, v)| format!("{k}={v}")).collect();
    out += &format!("lighting: {}\n", switches.join(" "));
    // To stand there again from the console.
    let to = match (&p.interior, &p.cell, &p.world_space) {
        (true, Some(c), _) if !c.editor_id.is_empty() => format!("coc {}", c.editor_id),
        (false, _, Some(w)) if !w.editor_id.is_empty() => format!("cow {} {gx} {gy}", w.editor_id),
        _ => String::new(),
    };
    out += &format!(
        "console: {to}{}player.setpos x {:.0}; player.setpos y {:.0}; player.setpos z {:.0}; \
         player.setangle x {:.1}; player.setangle z {:.1}; set gamehour to {:.2}\n",
        if to.is_empty() { "" } else { "; " },
        p.position[0],
        p.position[1],
        p.position[2],
        degrees[0],
        degrees[2],
        p.hour
    );
    out
}

/// A guest C string (at most 256 bytes).
fn guest_text(e: &mut Engine, at: u32) -> String {
    if at == 0 {
        return String::new();
    }
    let bytes: Vec<u8> = (0..256)
        .map(|i| e.mem.u8(at.wrapping_add(i)))
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The form at `form` named (none for a null pointer).
fn form(e: &mut Engine, form: u32) -> Option<Named> {
    if form == 0 {
        return None;
    }
    let name = e.vcall(form, GET_EDITOR_ID, &[]).u32();
    Some(Named {
        editor_id: guest_text(e, name),
        form_id: e.mem.u32(form.wrapping_add(FORM_ID)),
    })
}

/// A form's full name as `TESFullName` keeps it (its string at the form's `+0x1c`, the length at `+0x20`), read
/// from guest memory only (no guest code runs); empty without one.
fn full_name(e: &Engine, form: u32) -> String {
    if form == 0 {
        return String::new();
    }
    let at = e.mem.u32(form + FULL_NAME);
    let len = u32::from(e.mem.u16(form + FULL_NAME + 4)).min(256);
    if at == 0 || len == 0 {
        return String::new();
    }
    let bytes: Vec<u8> = (0..len).map(|i| e.mem.u8(at.wrapping_add(i))).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Where the player stands as the hitch log names it (`crate::hitch_log`), from guest memory only (no guest code
/// runs, so a recorded run is the same with the log on or off): `interior Doc Mitchell's House (0x...)`, or outside
/// `Mojave Wasteland (0x...) grid (x, y)`; a form without a full name by its id alone; `no cell` for a null pointer.
pub fn cell_place(e: &Engine, cell: u32, position: [f32; 3]) -> String {
    if cell == 0 {
        return "no cell".into();
    }
    let name = |e: &Engine, form: u32| {
        let id = e.mem.u32(form + FORM_ID);
        match full_name(e, form) {
            n if n.is_empty() => format!("{id:#010x}"),
            n => format!("{n} ({id:#010x})"),
        }
    };
    if e.mem.u8(cell + CELL_FLAGS) & 1 != 0 {
        return format!("interior {}", name(e, cell));
    }
    let world = e.mem.u32(cell + CELL_WORLD_SPACE);
    let (gx, gy) = grid(position);
    let world = if world == 0 {
        "no worldspace".to_string()
    } else {
        name(e, world)
    };
    format!("{world} grid ({gx}, {gy})")
}

/// The place read from the game (none before there is a player).
pub fn read(e: &mut Engine) -> Option<Place> {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return None;
    }
    let position = [0, 4, 8].map(|o| e.mem.f32(player + POSITION + o));
    let rotation = [0, 4, 8].map(|o| e.mem.f32(player + ROTATION + o));
    let cell_at = e.mem.u32(player + PARENT_CELL);
    let interior = cell_at != 0 && e.mem.u8(cell_at + CELL_FLAGS) & 1 != 0;
    let world_at = if cell_at == 0 || interior {
        0
    } else {
        e.mem.u32(cell_at + CELL_WORLD_SPACE)
    };
    let global = e.mem.u32(CALENDAR + CALENDAR_HOUR);
    let hour = if global == 0 {
        12.0
    } else {
        e.mem.f32(global + GLOBAL_VALUE)
    };
    let sky = e.mem.u32(SKY);
    let weather_at = if sky == 0 {
        0
    } else {
        e.mem.u32(sky + SKY_WEATHER)
    };
    let mut switches: Vec<(String, String)> = SWITCHES
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_string(), v)))
        .collect();
    switches.push((
        "new lighting".into(),
        d3d9_wgpu::scene_light::enabled().to_string(),
    ));
    switches.push((
        "sun shadows".into(),
        d3d9_wgpu::sun_shadow::enabled().to_string(),
    ));
    switches.push((
        "characters cast".into(),
        d3d9_wgpu::sun_shadow::characters().to_string(),
    ));
    Some(Place {
        cell: form(e, cell_at),
        interior,
        world_space: form(e, world_at),
        position,
        rotation,
        hour,
        weather: form(e, weather_at),
        switches,
    })
}

/// Between two of the game's frames: when an F12 report waits for its place, it is written. Each
/// call also says a host writes places, so the session's first report waits for its place too.
pub fn note(e: &mut Engine) {
    place_for_report(e);
    // Its time is a part of the host's time between two frames (the hitch log's split).
    engine_core::stage_time::host_mark(engine_core::stage_time::HostMark::Report);
}

/// [`note`]'s work.
fn place_for_report(e: &mut Engine) {
    engine_platform::d3d9real::report_place_writer();
    if !engine_platform::d3d9real::report_place_wanted() {
        return;
    }
    let text = read(e).map_or_else(|| "no player yet\n".to_string(), |p| text(&p));
    engine_platform::d3d9real::set_report_place(text);
}

#[cfg(test)]
mod tests;
