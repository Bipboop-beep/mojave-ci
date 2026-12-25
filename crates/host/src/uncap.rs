//! What a frame of the main loop shows: play, a menu or a loading screen ([`screen`]), as the game
//! itself tells (`Main::OnIdle`, `0086e650`). A menu is the menu-mode byte `011dea2b` the frame set
//! at its start (`Interface::IsInMenuMode` or the Pip-Boy opening); loading is the loading menu up
//! (`LoadingMenu::pMe`) with neither the main menu (`XUIIsUp`) nor the credits (`0086efa0`) over it,
//! the frames in which `OnIdle` asks whether the load is done. Only read, by the hitch log and the
//! frame log.

use engine::prelude::*;

/// What a frame of the main loop shows, as the game tells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Play,
    Menu,
    Loading,
}

impl Screen {
    /// Its name in the frame log.
    pub fn name(self) -> &'static str {
        match self {
            Screen::Play => "play",
            Screen::Menu => "menu",
            Screen::Loading => "loading",
        }
    }
}

/// The menu-mode byte `Main::OnIdle` sets at the start of each frame.
const MENU_MODE: u32 = 0x011d_ea2b;
/// `LoadingMenu::pMe`.
const LOADING_MENU: u32 = 0x011d_a0c0;
/// `StartMenu::pMe` and its flag word: `XUIIsUp` (`0070edf0`) is the menu there without bit 0 (the
/// main menu, not the pause menu), `0086efa0` the menu with bit `0x10000` (the credits).
const START_MENU: u32 = 0x011d_aac0;
const START_MENU_FLAGS: u32 = 0x1a8;
const START_MENU_IN_GAME: u32 = 1;
const START_MENU_CREDITS: u32 = 0x1_0000;

/// What this frame shows: `OnIdle`'s own tests, read from memory (`0086e89c` to `0086e8d3` for
/// loading, `011dea2b` for a menu).
pub fn screen(e: &Engine) -> Screen {
    if e.mem.u32(LOADING_MENU) != 0 {
        let start = e.mem.u32(START_MENU);
        let flags = if start == 0 {
            0
        } else {
            e.mem.u32(start + START_MENU_FLAGS)
        };
        let credits = start != 0 && flags & START_MENU_CREDITS != 0;
        let main_menu = start != 0 && flags & START_MENU_IN_GAME == 0;
        if !credits && !main_menu {
            return Screen::Loading;
        }
    }
    if e.mem.u8(MENU_MODE) != 0 {
        Screen::Menu
    } else {
        Screen::Play
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An engine with the pages `screen` reads, and a start menu object at `0x7000`.
    fn screen_engine() -> Engine {
        let mut e = Engine::new();
        for page in [LOADING_MENU, START_MENU, MENU_MODE] {
            e.map(page & !0xfff, 0x1000);
        }
        e.map(0x7000, 0x1000);
        e
    }

    /// `OnIdle`'s own tests: the menu byte is a menu; the loading menu is loading unless the main
    /// menu or the credits are over it (the pause menu isn't).
    #[test]
    fn the_screen_is_what_the_main_loop_tests() {
        let e = screen_engine();
        assert_eq!(screen(&e), Screen::Play);
        e.mem.set_u8(MENU_MODE, 1);
        assert_eq!(screen(&e), Screen::Menu);
        // A load: menu mode too, but loading first.
        e.mem.set_u32(LOADING_MENU, 0x5000);
        assert_eq!(screen(&e), Screen::Loading);
        // The main menu over the loading menu (its background): a menu.
        e.mem.set_u32(START_MENU, 0x7000);
        e.mem.set_u32(0x7000 + START_MENU_FLAGS, 0);
        assert_eq!(screen(&e), Screen::Menu);
        // The pause menu (bit 0) doesn't hide a load; the credits do.
        e.mem.set_u32(0x7000 + START_MENU_FLAGS, START_MENU_IN_GAME);
        assert_eq!(screen(&e), Screen::Loading);
        e.mem.set_u32(
            0x7000 + START_MENU_FLAGS,
            START_MENU_IN_GAME | START_MENU_CREDITS,
        );
        assert_eq!(screen(&e), Screen::Menu);
        e.mem.set_u32(LOADING_MENU, 0);
        e.mem.set_u8(MENU_MODE, 0);
        assert_eq!(screen(&e), Screen::Play);
    }
}
