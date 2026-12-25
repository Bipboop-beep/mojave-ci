//! Tests for `report_place`.

use super::*;

fn quarry() -> Place {
    Place {
        cell: Some(Named {
            editor_id: String::new(),
            form_id: 0x000d_e4c2,
        }),
        interior: false,
        world_space: Some(Named {
            editor_id: "WastelandNV".into(),
            form_id: 0x000d_a726,
        }),
        position: [-39000.4, 18200.0, 5800.0],
        rotation: [0.2618, 0.0, std::f32::consts::FRAC_PI_2],
        hour: 17.5,
        weather: Some(Named {
            editor_id: "WeatherClear".into(),
            form_id: 0x0000_015e,
        }),
        switches: vec![("NV_AO".into(), "1".into())],
    }
}

use engine::prelude::*;

/// A test form's vtable and its `GetEditorID` stand-in (the name at the form's +0x100).
const FORM_VTABLE: u32 = 0x00d0_0000;
const EDITOR_ID: u32 = 0x00d8_0130;

/// An engine with the game's globals mapped and forms that name themselves.
fn guest() -> Box<Engine> {
    let mut e = Box::new(Engine::new());
    e.map(0x011c_0000, 0x6_0000);
    let mut slots = [0u32; 0x130 / 4 + 1];
    slots[0x130 / 4] = EDITOR_ID;
    e.put_vtable(FORM_VTABLE, &slots);
    e.register(EDITOR_ID, |_, a| (a[0] + 0x100).into_ret());
    e
}

/// A form with `id` and editor id `name` (0x200 bytes, zeroed past what is set).
fn new_form(e: &mut Engine, id: u32, name: &str) -> u32 {
    let f = e.mem.alloc(0x200);
    for o in (0..0x200).step_by(4) {
        e.mem.set_u32(f + o, 0);
    }
    e.mem.set_u32(f, FORM_VTABLE);
    e.mem.set_u32(f + 0x0c, id);
    for (i, b) in name.bytes().enumerate() {
        e.mem.set_u8(f + 0x100 + i as u32, b);
    }
    f
}

/// The player at the quarry spot in an exterior cell of WastelandNV at 17:30 under a clear
/// sky (written at the exe's own offsets and globals as numbers, so a wrong constant above
/// fails); the player's cell's pointer returned.
fn player_outside(e: &mut Engine) -> u32 {
    let player = new_form(e, 0x14, "");
    for (i, v) in [-39000.0f32, 18200.0, 5800.0].iter().enumerate() {
        e.mem.set_f32(player + 0x30 + 4 * i as u32, *v);
    }
    for (i, v) in [0.25f32, 0.0, 1.5].iter().enumerate() {
        e.mem.set_f32(player + 0x24 + 4 * i as u32, *v);
    }
    let world = new_form(e, 0x000d_a726, "WastelandNV");
    let cell = new_form(e, 0x000d_e4c2, "");
    e.mem.set_u32(cell + 0xc0, world);
    e.mem.set_u32(player + 0x40, cell);
    e.mem.set_u32(0x011d_ea3c, player);
    let hour = new_form(e, 0x38, "GameHour");
    e.mem.set_f32(hour + 0x24, 17.5);
    e.mem.set_u32(0x011d_e7b8 + 0x0c, hour);
    let sky = e.mem.alloc(0x40);
    let weather = new_form(e, 0x15e, "WeatherClear");
    e.mem.set_u32(sky + 0x10, weather);
    e.mem.set_u32(0x011c_cb78, sky);
    cell
}

/// The game's own memory read as `place.txt` names it: the player's position and angles at
/// their offsets, the parent cell and its worldspace, the calendar's hour global, the sky's
/// weather, each by editor id and form id.
#[test]
fn the_place_is_read_from_the_games_player_cell_calendar_and_sky() {
    let mut e = guest();
    e.mem.set_u32(0x011d_ea3c, 0);
    assert_eq!(read(&mut e), None, "no player yet");
    player_outside(&mut e);
    let p = read(&mut e).expect("a player");
    assert_eq!(p.position, [-39000.0, 18200.0, 5800.0]);
    assert_eq!(p.rotation, [0.25, 0.0, 1.5]);
    assert!(!p.interior);
    assert_eq!(
        p.cell,
        Some(Named {
            editor_id: String::new(),
            form_id: 0x000d_e4c2
        })
    );
    assert_eq!(
        p.world_space,
        Some(Named {
            editor_id: "WastelandNV".into(),
            form_id: 0x000d_a726
        })
    );
    assert_eq!(p.hour, 17.5);
    assert_eq!(
        p.weather,
        Some(Named {
            editor_id: "WeatherClear".into(),
            form_id: 0x15e
        })
    );
}

/// An interior (the cell's flag bit 0) names its cell and no worldspace, whatever its
/// worldspace word holds; no cell, no sky and no hour global read as none, none and noon.
#[test]
fn an_interior_a_null_cell_a_null_sky_and_no_hour_global() {
    let mut e = guest();
    let cell = player_outside(&mut e);
    e.mem.set_u8(cell + 0x24, 1);
    let p = read(&mut e).expect("a player");
    assert!(p.interior);
    assert_eq!(p.cell.map(|c| c.form_id), Some(0x000d_e4c2));
    assert_eq!(p.world_space, None);
    let player = e.mem.u32(0x011d_ea3c);
    e.mem.set_u32(player + 0x40, 0);
    e.mem.set_u32(0x011c_cb78, 0);
    e.mem.set_u32(0x011d_e7b8 + 0x0c, 0);
    let p = read(&mut e).expect("a player");
    assert_eq!((p.cell, p.interior, p.world_space), (None, false, None));
    assert_eq!(p.weather, None);
    assert_eq!(p.hour, 12.0);
    // A sky with no weather yet.
    let sky = e.mem.alloc(0x40);
    e.mem.set_u32(sky + 0x10, 0);
    e.mem.set_u32(0x011c_cb78, sky);
    assert_eq!(read(&mut e).expect("a player").weather, None);
}

/// The host says it writes places on each of its frames (`note`), before any report is asked
/// for, so the first F12 waits for its place; the next `note` writes it and the report takes it.
/// (The only test in this binary that asks a report: the report's state is the process's.)
#[test]
fn note_makes_the_first_report_wait_and_gives_it_the_place() {
    let mut e = guest();
    player_outside(&mut e);
    note(&mut e);
    engine_platform::d3d9real::report_ask_for_test();
    assert_eq!(
        engine_platform::d3d9real::report_take_place_for_test(),
        None,
        "the report waits for its place"
    );
    note(&mut e);
    let place = engine_platform::d3d9real::report_take_place_for_test().expect("the place");
    assert!(
        place.contains("position: -39000 18200 5800\n") && place.contains("game hour: 17.50\n"),
        "{place}"
    );
}

/// The hitch log's cell name: an exterior by its worldspace, an interior by its own editor id.
#[test]
fn the_hitch_log_names_the_place_from_memory_alone() {
    let mut e = guest();
    let cell = player_outside(&mut e);
    // No full names: the ids, and the grid outside.
    assert_eq!(
        cell_place(&e, cell, [-39000.0, 18200.0, 0.0]),
        "0x000da726 grid (-10, 4)"
    );
    let world = e.mem.u32(cell + 0xc0);
    let text = e.mem.alloc(0x20);
    e.mem.write(text, b"Mojave Wasteland");
    e.mem.set_u32(world + 0x1c, text);
    e.mem.set_u16(world + 0x20, 16);
    assert_eq!(
        cell_place(&e, cell, [-39000.0, 18200.0, 0.0]),
        "Mojave Wasteland (0x000da726) grid (-10, 4)"
    );
    let room = new_form(&mut e, 0x0010_4c1c, "GSDocMitchellHouse");
    e.mem.set_u8(room + 0x24, 1);
    let text = e.mem.alloc(0x20);
    e.mem.write(text, b"Doc Mitchell's House");
    e.mem.set_u32(room + 0x1c, text);
    e.mem.set_u16(room + 0x20, 20);
    assert_eq!(
        cell_place(&e, room, [0.0; 3]),
        "interior Doc Mitchell's House (0x00104c1c)"
    );
    assert_eq!(cell_place(&e, 0, [0.0; 3]), "no cell");
}

#[test]
fn the_grid_cell_counts_as_cow_does() {
    assert_eq!(grid([-39000.0, 18200.0, 0.0]), (-10, 4));
    assert_eq!(grid([0.0, 4095.9, 0.0]), (0, 0));
    assert_eq!(grid([-0.5, 4096.0, 0.0]), (-1, 1));
}

#[test]
fn an_exterior_place_names_the_worldspace_the_grid_and_how_to_stand_there() {
    let t = text(&quarry());
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[0], "worldspace: WastelandNV (0x000da726)");
    assert_eq!(lines[1], "cell: 0x000de4c2 at grid (-10, 4)");
    assert_eq!(lines[2], "position: -39000 18200 5800");
    assert_eq!(lines[3], "view: pitch 15.0 heading 90.0 (degrees)");
    assert_eq!(lines[4], "game hour: 17.50");
    assert_eq!(lines[5], "weather: WeatherClear (0x0000015e)");
    assert_eq!(lines[6], "lighting: NV_AO=1");
    assert_eq!(
        lines[7],
        "console: cow WastelandNV -10 4; player.setpos x -39000; player.setpos y 18200; \
         player.setpos z 5800; player.setangle x 15.0; player.setangle z 90.0; set gamehour to 17.50"
    );
    assert_eq!(lines.len(), 8);
}

#[test]
fn an_interior_place_names_its_cell_and_coc() {
    let mut p = quarry();
    p.interior = true;
    p.world_space = None;
    p.cell = Some(Named {
        editor_id: "GSDocMitchellHouse".into(),
        form_id: 0x0010_4c1c,
    });
    let t = text(&p);
    assert!(t.starts_with("interior cell: GSDocMitchellHouse (0x00104c1c)\n"));
    assert!(t.contains("console: coc GSDocMitchellHouse; player.setpos x -39000"));
    assert!(!t.contains("worldspace"));
}

#[test]
fn a_form_without_an_editor_id_is_its_id_and_none_is_none() {
    let mut p = quarry();
    p.weather = None;
    p.world_space = Some(Named {
        editor_id: String::new(),
        form_id: 0x0100_0d7e,
    });
    let t = text(&p);
    assert!(t.contains("worldspace: 0x01000d7e\n"));
    assert!(t.contains("weather: none\n"));
    // No editor id: no cow line, the positions still.
    assert!(t.contains("console: player.setpos x -39000"));
}
