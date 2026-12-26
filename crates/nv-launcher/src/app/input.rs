//! Decide whether a key or a pending paste still acts on the current screen.

use super::Kind;
use std::time::{Duration, Instant};

/// A key (or a click) as the window's handler tells them apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    Up,
    Down,
    PageUp,
    PageDown,
    Left,
    Right,
    Enter,
    Escape,
    Backspace,
    /// The left mouse button on the window.
    Click,
    /// Shift, Ctrl, Alt or the system key alone.
    Modifier,
    /// Any other key: a character for the prompt, the paste key.
    Other,
}

/// The [`Press`] of a key as winit names it.
pub fn press_of(key: &winit::keyboard::Key) -> Press {
    use winit::keyboard::{Key, NamedKey as N};
    match key {
        Key::Named(N::ArrowUp) => Press::Up,
        Key::Named(N::ArrowDown) | Key::Named(N::Tab) => Press::Down,
        Key::Named(N::PageUp) => Press::PageUp,
        Key::Named(N::PageDown) => Press::PageDown,
        Key::Named(N::ArrowLeft) => Press::Left,
        Key::Named(N::ArrowRight) => Press::Right,
        Key::Named(N::Enter) => Press::Enter,
        Key::Named(N::Escape) => Press::Escape,
        Key::Named(N::Backspace) => Press::Backspace,
        Key::Named(N::Shift | N::Control | N::Alt | N::AltGraph | N::Super | N::Meta) => {
            Press::Modifier
        }
        _ => Press::Other,
    }
}

/// What a press does on a screen that is not the intro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyAct {
    /// The screen's text shows whole at once (the launcher's shortcut, [`press_finishes_typing`]).
    FinishTyping,
    Act(Press),
    Nothing,
}

/// The launcher's own shortcut, not the game's (its terminal has no key for it): while a screen
/// types, the first press of a key (not a modifier alone, not a held key's repeat) or a click
/// shows the whole text at once and does nothing else. Without it a player would wait about 3 s
/// on Settings each time. Removing it is this one rule: [`key_act`] then gives [`gated`]'s answer.
pub fn press_finishes_typing(press: Press, repeat: bool, typing: bool) -> bool {
    typing && !repeat && press != Press::Modifier
}

/// The game's rule for a press (`repeat`: a held key's auto-repeat) while the screen types or
/// not: the entries are disabled until every line is in, so moving the focus, choosing, Esc's way
/// back and Left/Right on a row wait; a held key's repeat never chooses or goes back (Esc held to
/// skip the intro would else go on to Exit), while a held Left or Right steps a row on, once the
/// screen is whole; typing at the prompt always goes.
pub fn gated(press: Press, repeat: bool, typing: bool) -> KeyAct {
    use Press::*;
    let acts = matches!(press, Enter | Escape | Click);
    let needs_live = acts || matches!(press, Up | Down | Left | Right);
    if (repeat && acts) || (typing && needs_live) || press == Modifier {
        KeyAct::Nothing
    } else {
        KeyAct::Act(press)
    }
}

/// The key handler's decision (the window's only one): nothing for the repeats of the key whose
/// press finished the typing, until it is let go (`finisher`: this press is such a repeat), so a
/// held key that finished the typing does not go on to act; else [`press_finishes_typing`], else
/// [`gated`].
pub fn key_act(press: Press, repeat: bool, typing: bool, finisher: bool) -> KeyAct {
    if repeat && finisher {
        KeyAct::Nothing
    } else if press_finishes_typing(press, repeat, typing) {
        KeyAct::FinishTyping
    } else {
        gated(press, repeat, typing)
    }
}

/// How long a paste's answer may take: one that comes later is dropped (the player has moved on).
pub const PASTE_WAIT: Duration = Duration::from_millis(500);

/// The paste being read: its id, when it was asked, on what kind of screen, and what was typed
/// at the prompt then.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub id: u64,
    pub at: Instant,
    pub kind: Kind,
    pub typed: String,
}

/// The pastes asked so far and the one being read ([`Asked`]).
#[derive(Default)]
pub struct Pastes {
    count: u64,
    asked: Option<Asked>,
}

impl Pastes {
    /// A paste asked `now` on a screen of `kind` with `typed` at the prompt: its id.
    pub fn ask(&mut self, now: Instant, kind: Kind, typed: &str) -> u64 {
        self.count += 1;
        self.asked = Some(Asked {
            id: self.count,
            at: now,
            kind,
            typed: typed.to_string(),
        });
        self.count
    }

    /// The prompt the paste was asked for is gone (Enter took it, Esc left it, another screen
    /// shows): its answer, when it comes, is dropped.
    pub fn forget(&mut self) {
        self.asked = None;
    }

    /// The clipboard's answer for paste `id`, arriving `now` on a screen of `kind` with `typed`
    /// at the prompt: whether it is added there ([`accept_paste`]). The paste being read is done
    /// with once its own answer has come, added or not.
    pub fn answer(&mut self, id: u64, now: Instant, kind: Kind, typed: &str) -> bool {
        let accept = accept_paste(self.asked.as_ref(), id, now, kind, typed);
        if self.asked.as_ref().is_some_and(|a| a.id == id) {
            self.asked = None;
        }
        accept
    }
}

/// Whether the clipboard's answer for paste `id`, arriving `now` on a screen of `kind` with
/// `typed` at the prompt, is added there: it is the paste asked last (`asked`) and still being
/// read, within [`PASTE_WAIT`], the screen is still of the kind it was asked on, and nothing was
/// typed or taken at the prompt since (the player has gone on without it).
pub fn accept_paste(asked: Option<&Asked>, id: u64, now: Instant, kind: Kind, typed: &str) -> bool {
    asked.is_some_and(|a| {
        a.id == id
            && now.saturating_duration_since(a.at) <= PASTE_WAIT
            && a.kind == kind
            && a.typed == typed
    })
}

#[cfg(test)]
mod tests {
    use super::{
        accept_paste, gated, key_act, press_finishes_typing, press_of, Asked, Duration, Instant,
        KeyAct, Kind, Pastes, Press,
    };

    /// A paste's answer is added only for the paste asked last, within half a second, on the
    /// same kind of screen; a late one, an older one, or one after the screen changed is dropped.
    #[test]
    fn a_late_or_stale_paste_is_dropped() {
        let t0 = Instant::now();
        let asked = Asked {
            id: 3,
            at: t0,
            kind: Kind::Folder,
            typed: "C:/made".into(),
        };
        let a = Some(&asked);
        let at = |ms| t0 + Duration::from_millis(ms);
        assert!(accept_paste(a, 3, at(20), Kind::Folder, "C:/made"));
        assert!(accept_paste(a, 3, at(500), Kind::Folder, "C:/made"));
        assert!(!accept_paste(a, 3, at(501), Kind::Folder, "C:/made"));
        assert!(!accept_paste(a, 2, at(20), Kind::Folder, "C:/made"));
        assert!(!accept_paste(a, 3, at(20), Kind::Start, "C:/made"));
        // Typed on, or the prompt taken, since the paste was asked.
        assert!(!accept_paste(a, 3, at(20), Kind::Folder, "C:/made/up"));
        assert!(!accept_paste(a, 3, at(20), Kind::Folder, ""));
        assert!(!accept_paste(None, 3, at(20), Kind::Folder, "C:/made"));
    }

    /// The key handler's decision: while a screen types, the first press of a key (not a
    /// modifier) only finishes the typing (the launcher's shortcut), and no key that acts does
    /// anything else; held keys' repeats never choose or go back (Enter, Esc), while a held Left or
    /// Right steps on once the screen is whole; the key that finished the typing does nothing more
    /// while it is held; a whole screen takes every key.
    #[test]
    fn while_typing_a_press_only_finishes_it_and_repeats_never_act() {
        use Press::*;
        for p in [
            Escape, Enter, Left, Right, Up, Down, Click, Other, Backspace,
        ] {
            assert_eq!(
                key_act(p, false, true, false),
                KeyAct::FinishTyping,
                "{p:?}"
            );
        }
        assert_eq!(key_act(Modifier, false, true, false), KeyAct::Nothing);
        // A held key's repeat during typing: Esc, Enter, Left/Right and the focus do nothing.
        for p in [Escape, Enter, Left, Right, Up, Down, Click] {
            assert_eq!(key_act(p, true, true, false), KeyAct::Nothing, "{p:?}");
        }
        // Esc held past the intro: its repeats on the start screen never give Exit, typed or not.
        assert_eq!(key_act(Escape, true, false, false), KeyAct::Nothing);
        assert_eq!(key_act(Enter, true, false, false), KeyAct::Nothing);
        assert_eq!(key_act(Left, true, false, false), KeyAct::Act(Left));
        assert_eq!(key_act(Right, true, false, false), KeyAct::Act(Right));
        // Repeats that only move or type still do once the screen is whole.
        assert_eq!(key_act(Down, true, false, false), KeyAct::Act(Down));
        assert_eq!(
            key_act(Backspace, true, false, false),
            KeyAct::Act(Backspace)
        );
        assert_eq!(key_act(Other, true, false, false), KeyAct::Act(Other));
        for p in [Escape, Enter, Left, Right, Up, Down, Click] {
            assert_eq!(key_act(p, false, false, false), KeyAct::Act(p), "{p:?}");
        }
        // The held key that finished the typing: its repeats do nothing until it is let go, even
        // those that would act on the whole screen; a new press of it acts.
        for p in [Left, Right, Down, Other, Backspace] {
            assert_eq!(key_act(p, true, false, true), KeyAct::Nothing, "{p:?}");
        }
        assert_eq!(key_act(Right, false, false, true), KeyAct::Act(Right));
    }

    /// winit's keys as the handler tells them apart: modifiers alone never finish the typing.
    #[test]
    fn keys_are_told_apart_as_the_handler_needs() {
        use winit::keyboard::{Key, NamedKey as N};
        assert_eq!(press_of(&Key::Named(N::Escape)), Press::Escape);
        assert_eq!(press_of(&Key::Named(N::Enter)), Press::Enter);
        assert_eq!(press_of(&Key::Named(N::Tab)), Press::Down);
        assert_eq!(press_of(&Key::Named(N::ArrowLeft)), Press::Left);
        assert_eq!(press_of(&Key::Named(N::Control)), Press::Modifier);
        assert_eq!(press_of(&Key::Named(N::Shift)), Press::Modifier);
        assert_eq!(press_of(&Key::Character("v".into())), Press::Other);
    }

    /// Without the launcher's shortcut (the game's rule alone) the keys that act wait while a
    /// screen types, and typing at the prompt goes on.
    #[test]
    fn the_games_rule_alone_holds_the_keys_that_act_while_typing() {
        use Press::*;
        for p in [Escape, Enter, Left, Right, Up, Down, Click] {
            assert_eq!(gated(p, false, true), KeyAct::Nothing, "{p:?}");
        }
        assert_eq!(gated(Other, false, true), KeyAct::Act(Other));
        assert_eq!(gated(Backspace, true, true), KeyAct::Act(Backspace));
        assert!(press_finishes_typing(Enter, false, true));
        assert!(!press_finishes_typing(Enter, true, true));
        assert!(!press_finishes_typing(Enter, false, false));
        assert!(!press_finishes_typing(Modifier, false, true));
    }

    /// A paste asked at one prompt never lands in the next prompt of the same kind: once Enter,
    /// Esc or another screen has taken the prompt ([`Pastes::forget`]) its answer is dropped, even
    /// when the new prompt is as empty as the old one was; a paste's own answer ends it, and
    /// only the paste asked last is added.
    #[test]
    fn a_paste_is_only_for_the_prompt_it_was_asked_at() {
        let t0 = Instant::now();
        let soon = t0 + Duration::from_millis(30);
        let mut p = Pastes::default();
        let id = p.ask(t0, Kind::Output, "");
        assert!(p.answer(id, soon, Kind::Output, ""));
        // Its answer came: a second copy of it is not added again.
        assert!(!p.answer(id, soon, Kind::Output, ""));

        let id = p.ask(t0, Kind::Output, "");
        p.forget();
        assert!(!p.answer(id, soon, Kind::Output, ""));

        // Two pastes: the older one's answer is dropped and leaves the newer one waiting.
        let old = p.ask(t0, Kind::Folder, "x");
        let new = p.ask(t0, Kind::Folder, "x");
        assert_ne!(old, new);
        assert!(!p.answer(old, soon, Kind::Folder, "x"));
        assert!(p.answer(new, soon, Kind::Folder, "x"));

        // Typed on before the answer came: dropped.
        let id = p.ask(t0, Kind::Start, "ab");
        assert!(!p.answer(id, soon, Kind::Start, "abc"));
    }

    #[test]
    fn page_down_repeats_and_rejected_replies_remember_the_first_event() {
        let key = Press::PageDown;
        assert_eq!(key_act(key, false, true, false), KeyAct::FinishTyping);
        assert_eq!(key_act(key, true, true, true), KeyAct::Nothing);
        assert_eq!(
            key_act(key, true, true, false),
            KeyAct::Act(Press::PageDown)
        );
        let now = Instant::now();
        let mut pastes = Pastes::default();
        let id = pastes.ask(now, Kind::Folder, "a");
        assert!(!pastes.answer(id, now + Duration::from_millis(20), Kind::Folder, "ab"));
        assert!(!pastes.answer(id, now + Duration::from_millis(21), Kind::Folder, "a"));
    }
}
