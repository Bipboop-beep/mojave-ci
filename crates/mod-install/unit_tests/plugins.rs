use super::*;

// ------------------------------------------------------------------------------------------------
// Plugins

#[test]
fn a_plugins_masters_are_read() {
    assert_eq!(
        masters(&plugin(&["FalloutNV.esm", "DeadMoney.esm"])),
        ["FalloutNV.esm", "DeadMoney.esm"]
    );
    assert!(masters(b"not a plugin").is_empty());
}

#[test]
fn the_list_has_named_masters_then_esm_then_esp() {
    let list = plugin_list(
        &Default::default(),
        &[
            (
                "b.esp".into(),
                plugin(&["FalloutNV.esm", "lonesomeroad.esm"]),
            ),
            ("A.ESP".into(), plugin(&["FalloutNV.esm"])),
            ("Own.esm".into(), plugin(&["DeadMoney.esm"])),
        ],
    );
    assert_eq!(
        list,
        "DeadMoney.esm\r\nLonesomeRoad.esm\r\nOwn.esm\r\nA.ESP\r\nb.esp\r\n"
    );
}

/// Every official master in the game's Data stays on, named by a mod or not, in the official
/// order; a mod's copy of one is not listed twice.
#[test]
fn official_masters_present_stay_on() {
    let present = ["gunrunnersarsenal.esm", "deadmoney.esm"]
        .map(String::from)
        .into_iter()
        .collect();
    let list = plugin_list(
        &present,
        &[
            ("Gun.esp".into(), plugin(&["FalloutNV.esm"])),
            ("DEADMONEY.ESM".into(), plugin(&["FalloutNV.esm"])),
        ],
    );
    assert_eq!(
        list,
        "DeadMoney.esm\r\nGunRunnersArsenal.esm\r\nGun.esp\r\n"
    );
}

/// The whole way: DeadMoney.esm in the game's Data, a mod that does not name it, no loose
/// plugin list: Dead Money is on.
#[test]
fn play_with_mods_keeps_the_dlc_on() {
    let dir = Scratch::new("dlc-on");
    let game = game(&dir.0);
    write(&game.join("Data").join("DeadMoney.esm"), b"dm");
    let mods = dir.0.join("mods");
    write(&mods.join("Gun.esp"), &plugin(&["FalloutNV.esm"]));
    let plugins = dir.0.join("p").join("plugins.txt");
    build(
        &game,
        std::slice::from_ref(&mods),
        &dir.0.join("modgame"),
        &plugins,
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(&plugins).unwrap(),
        "DeadMoney.esm\r\nGun.esp\r\n"
    );
}

/// The loose folder's own plugins.txt: the installed mods' plugins it does not name are added
/// after it, masters first, and said.
#[test]
fn installed_plugins_follow_a_loose_plugin_list() {
    let dir = Scratch::new("plugins-list");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    write(
        &installs.join("01 Mod").join("Mod.esp"),
        &plugin(&["FalloutNV.esm", "DeadMoney.esm"]),
    );
    write(
        &installs.join("01 Mod").join("Base.esm"),
        &plugin(&["FalloutNV.esm"]),
    );
    write(&installs.join("01 Mod").join(RECORD), b"name: Mod\n");
    write(&loose.join("Plugins.txt"), b"Mine.esp\r\nBase.esm");
    write(&loose.join("Optional.esp"), &plugin(&[]));
    let layers = layers(&installs, &loose).unwrap();
    let plugins = dir.0.join("plugins.txt");
    for _ in 0..2 {
        let built = build(&game, &layers, &dir.0.join("modgame"), &plugins).unwrap();
        assert_eq!(built.added_plugins, ["DeadMoney.esm", "Mod.esp"]);
        assert_eq!(
            std::fs::read_to_string(&plugins).unwrap(),
            "Mine.esp\r\nBase.esm\r\nDeadMoney.esm\r\nMod.esp\r\n"
        );
    }
}
