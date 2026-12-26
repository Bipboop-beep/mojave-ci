//! Format a place and its console commands from the forms, position and settings supplied by
//! the host. The host reads game memory and environment variables and schedules the report.
//! The platform writes the file.

/// A grid cell's side in game units.
const CELL_SIZE: f32 = 4096.0;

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

#[cfg(test)]
mod tests {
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

    #[test]
    fn the_grid_cell_counts_as_cow_does() {
        assert_eq!(grid([-39000.0, 18200.0, 0.0]), (-10, 4));
        assert_eq!(grid([0.0, 4095.9, 0.0]), (0, 0));
        assert_eq!(grid([-0.5, 4096.0, 0.0]), (-1, 1));
    }

    #[test]
    fn an_exterior_place_names_the_worldspace_the_grid_and_how_to_stand_there() {
        assert_eq!(
            text(&quarry()),
            "worldspace: WastelandNV (0x000da726)\n\
             cell: 0x000de4c2 at grid (-10, 4)\n\
             position: -39000 18200 5800\n\
             view: pitch 15.0 heading 90.0 (degrees)\n\
             game hour: 17.50\n\
             weather: WeatherClear (0x0000015e)\n\
             lighting: NV_AO=1\n\
             console: cow WastelandNV -10 4; player.setpos x -39000; player.setpos y 18200; \
             player.setpos z 5800; player.setangle x 15.0; player.setangle z 90.0; set gamehour to 17.50\n"
        );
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
        p.weather = None;
        assert_eq!(
            text(&p),
            "interior cell: GSDocMitchellHouse (0x00104c1c)\n\
             position: -39000 18200 5800\n\
             view: pitch 15.0 heading 90.0 (degrees)\n\
             game hour: 17.50\n\
             weather: none\n\
             lighting: NV_AO=1\n\
             console: coc GSDocMitchellHouse; player.setpos x -39000; player.setpos y 18200; \
             player.setpos z 5800; player.setangle x 15.0; player.setangle z 90.0; set gamehour to 17.50\n"
        );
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

    #[test]
    fn negative_y_rounds_down_and_lighting_keeps_switch_order() {
        let mut p = quarry();
        p.position[1] = -4096.5;
        p.switches.push(("NV_PRESET".into(), "vanilla".into()));
        let report = text(&p);
        assert!(report.contains("cell: 0x000de4c2 at grid (-10, -2)\n"));
        assert!(report.contains("lighting: NV_AO=1 NV_PRESET=vanilla\n"));
    }

    #[test]
    fn an_interior_without_an_editor_id_skips_coc() {
        let mut p = quarry();
        p.interior = true;
        p.world_space = None;
        let report = text(&p);
        assert!(report.starts_with("interior cell: 0x000de4c2\n"));
        assert!(report.contains("console: player.setpos x -39000;"));
    }
}
