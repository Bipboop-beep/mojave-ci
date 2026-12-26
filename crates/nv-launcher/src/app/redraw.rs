//! Choose when to wake, redraw or replace a device from frame outcomes and elapsed time.

use crate::screen;
use std::time::{Duration, Instant};

/// What the window's surface gave for a frame (wgpu's answer without the texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Got {
    Texture,
    Outdated,
    Lost,
    Timeout,
    Occluded,
    Validation,
}

/// What a redraw does next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FrameStep {
    Draw,
    /// The surface set up again for the window, and drawn at the next redraw.
    Reconfigure,
    /// Nothing this time; the next redraw tries again.
    Skip,
    /// The device or the surface is gone: the drawing chosen again ([`gpu::choose`]), else the
    /// launcher goes on without its window.
    ChooseAgain,
}

/// The next step for a frame the surface answered `got`, with the device `lost` or not: a lost
/// device or surface is never drawn on, whatever the surface said.
pub fn frame_step(lost: bool, got: Got) -> FrameStep {
    match got {
        _ if lost => FrameStep::ChooseAgain,
        Got::Texture => FrameStep::Draw,
        Got::Outdated => FrameStep::Reconfigure,
        Got::Lost | Got::Validation => FrameStep::ChooseAgain,
        Got::Timeout | Got::Occluded => FrameStep::Skip,
    }
}

/// Whether the window can show a frame: not stepped aside (`hidden`), not minimised, not of no
/// size. Otherwise nothing is drawn or asked for (a surface that stays outdated would else be
/// asked again nonstop beside the game).
pub fn drawable(hidden: bool, minimised: bool, size: (u32, u32)) -> bool {
    !hidden && !minimised && size.0 > 0 && size.1 > 0
}

/// How long after a frame that was not drawn (its surface set up again, or skipped) the next try
/// waits: never nonstop, and never left for good (the intro's last picture, a message that came
/// in the same moment, must still be drawn).
pub const RETRY_AFTER: Duration = Duration::from_millis(100);

/// When a frame not drawn at `now` is tried again: at once only after a drawing chosen again.
pub fn retry_after(step: FrameStep, now: Instant) -> Option<Instant> {
    match step {
        FrameStep::Draw | FrameStep::ChooseAgain => None,
        FrameStep::Reconfigure | FrameStep::Skip => Some(now + RETRY_AFTER),
    }
}

/// What a frame's step leaves for the next wake, for `key` (what shows now) at `now`: what was
/// last put on screen and when a frame not drawn is tried again. A frame drawn: its key, no
/// retry. A frame not drawn: nothing counts as drawn (so a change the key does not track is
/// drawn too) and a retry after [`RETRY_AFTER`]. A drawing chosen again: nothing drawn, no wait.
pub fn frame_outcome(
    step: FrameStep,
    key: (usize, bool),
    now: Instant,
) -> (Option<(usize, bool)>, Option<Instant>) {
    match step {
        FrameStep::Draw => (Some(key), None),
        _ => (None, retry_after(step, now)),
    }
}

/// What the event loop knows before it waits ([`next_wake`]).
pub struct Waiting {
    /// The window can show a frame ([`drawable`]: not stepped aside, not minimised, not 0x0).
    pub can_draw: bool,
    /// Text is still being typed in (or the intro runs): woken every character.
    pub typing: bool,
    /// How long the screen has shown, for the cursor's blink.
    pub shown_ms: u64,
    pub drawn: Option<(usize, bool)>,
    pub key: (usize, bool),
    pub retry_at: Option<Instant>,
    pub now: Instant,
}

/// When the event loop wakes next (`None`: only for an event) and whether a redraw is asked now.
/// Nothing to draw (minimised, 0x0, stepped aside): no wake, no redraw; restoring the window
/// sends an event (its size) that draws it again. Typing: every character (the menus' 6 ms);
/// otherwise at the cursor's next blink; a frame not drawn is tried again once its short wait is
/// over, even with nothing else to wake for.
pub fn next_wake(w: &Waiting) -> (Option<Instant>, bool) {
    if !w.can_draw {
        return (None, false);
    }
    let next = if w.typing {
        w.now + Duration::from_millis(crate::intro::ms_per_char(crate::intro::DISPLAY_RATE_MENUS))
    } else {
        w.now + Duration::from_millis(screen::BLINK_MS - w.shown_ms % screen::BLINK_MS)
    };
    let next = match w.retry_at {
        Some(at) if w.drawn != Some(w.key) => next.min(at),
        _ => next,
    };
    (Some(next), wants_redraw(w.drawn, w.key, w.retry_at, w.now))
}

/// The redraw's bookkeeping, kept apart from the window so that what the window does with it is
/// tested: what was last put on screen and when a frame not drawn is tried again. The redraw
/// tells it each frame's step ([`FrameState::on_frame`]), a new screen that something else shows
/// ([`FrameState::changed`]), and the event loop asks it when to wake ([`FrameState::wake`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameState {
    pub drawn: Option<(usize, bool)>,
    pub retry_at: Option<Instant>,
}

impl FrameState {
    /// A frame's `step` for `key` (what shows) at `now` ([`frame_outcome`]).
    pub fn on_frame(&mut self, step: FrameStep, key: (usize, bool), now: Instant) {
        (self.drawn, self.retry_at) = frame_outcome(step, key, now);
    }

    /// Something else shows (a new screen, a resize): drawn at the next wake, whatever its key.
    pub fn changed(&mut self) {
        self.drawn = None;
    }

    /// When the event loop wakes next and whether it asks for a redraw now ([`next_wake`]).
    pub fn wake(
        &self,
        can_draw: bool,
        typing: bool,
        shown_ms: u64,
        key: (usize, bool),
        now: Instant,
    ) -> (Option<Instant>, bool) {
        next_wake(&Waiting {
            can_draw,
            typing,
            shown_ms,
            drawn: self.drawn,
            key,
            retry_at: self.retry_at,
            now,
        })
    }
}

/// Whether a redraw is asked for `now`: what shows (`key`) is not what was last put on screen
/// (`drawn`), and no wait after a frame not drawn (`retry_at`) is still running.
pub fn wants_redraw(
    drawn: Option<(usize, bool)>,
    key: (usize, bool),
    retry_at: Option<Instant>,
    now: Instant,
) -> bool {
    drawn != Some(key) && retry_at.is_none_or(|at| now >= at)
}

/// The span within which the drawing is chosen again at most [`CHOOSE_AGAIN_LIMIT`] times.
pub const CHOOSE_AGAIN_SPAN: Duration = Duration::from_secs(1);
/// How often within [`CHOOSE_AGAIN_SPAN`] the drawing may be chosen again.
pub const CHOOSE_AGAIN_LIMIT: usize = 2;

/// Whether the drawing may be chosen again `now`, given when it was (`recent`): a driver that
/// loses each new device at once goes to the no-window way instead of a loop.
pub fn may_choose_again(recent: &[Instant], now: Instant) -> bool {
    recent
        .iter()
        .filter(|t| now.duration_since(**t) < CHOOSE_AGAIN_SPAN)
        .count()
        < CHOOSE_AGAIN_LIMIT
}

#[cfg(test)]
mod tests {
    use super::{
        drawable, frame_outcome, frame_step, may_choose_again, next_wake, retry_after,
        wants_redraw, Duration, FrameState, FrameStep, Got, Instant, Waiting, RETRY_AFTER,
    };

    /// A frame's next step: a lost device or surface is chosen again (whatever the surface
    /// said), an outdated one set up again, a busy or hidden one skipped.
    #[test]
    fn a_lost_device_is_chosen_again_never_drawn_on() {
        assert_eq!(frame_step(false, Got::Texture), FrameStep::Draw);
        assert_eq!(frame_step(true, Got::Texture), FrameStep::ChooseAgain);
        assert_eq!(frame_step(false, Got::Lost), FrameStep::ChooseAgain);
        assert_eq!(frame_step(false, Got::Validation), FrameStep::ChooseAgain);
        assert_eq!(frame_step(false, Got::Outdated), FrameStep::Reconfigure);
        assert_eq!(frame_step(true, Got::Outdated), FrameStep::ChooseAgain);
        assert_eq!(frame_step(false, Got::Timeout), FrameStep::Skip);
        assert_eq!(frame_step(false, Got::Occluded), FrameStep::Skip);
    }

    /// No redraw loop: a window stepped aside, minimised or of no size is not drawn; a frame set
    /// up again or skipped is tried again after a short wait, not at once; a drawing chosen again
    /// twice within a second is not chosen a third time.
    #[test]
    fn a_surface_that_stays_outdated_is_not_asked_again_nonstop() {
        assert!(drawable(false, false, (960, 720)));
        assert!(!drawable(true, false, (960, 720)));
        assert!(!drawable(false, true, (960, 720)));
        assert!(!drawable(false, false, (0, 0)));
        assert!(!drawable(false, false, (960, 0)));
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        assert_eq!(retry_after(FrameStep::Draw, t0), None);
        assert_eq!(retry_after(FrameStep::ChooseAgain, t0), None);
        for step in [FrameStep::Reconfigure, FrameStep::Skip] {
            let at = retry_after(step, t0);
            assert_eq!(at, Some(t0 + RETRY_AFTER));
            // Not at once (the 6 ms typing wake does not ask again)...
            assert!(!wants_redraw(None, (12, true), at, ms(6)));
        }
        assert!(may_choose_again(&[], t0));
        assert!(may_choose_again(&[t0], ms(100)));
        assert!(!may_choose_again(&[t0, ms(100)], ms(200)));
        // A second later the budget is there again.
        assert!(may_choose_again(&[t0, ms(100)], ms(1150)));
    }

    /// The intro's last picture (its key never changes again: no blink, nothing more typed) whose
    /// frame came back out of date or skipped is still drawn once the short wait is over, so the
    /// intro ends; so is a new screen with the same key as the last one drawn. Nothing changed
    /// and drawn: no redraw.
    #[test]
    fn a_frame_not_drawn_is_drawn_after_its_wait_even_with_no_later_change() {
        let t0 = Instant::now();
        let last = (57, false);
        for step in [FrameStep::Reconfigure, FrameStep::Skip] {
            let at = retry_after(step, t0);
            assert!(wants_redraw(None, last, at, t0 + RETRY_AFTER), "{step:?}");
            assert!(
                wants_redraw(None, last, at, t0 + Duration::from_secs(5)),
                "{step:?}"
            );
        }
        assert!(wants_redraw(None, last, None, t0));
        assert!(!wants_redraw(Some(last), last, None, t0));
    }

    /// The redraw's bookkeeping as the window uses it, over several retry periods: a surface that
    /// keeps skipping is asked once each wait (never in between, never left), the frame that is
    /// drawn at last ends the retries, a new screen with the same key is drawn, a minimised
    /// window asks nothing whatever is pending.
    #[test]
    fn the_frame_state_retries_each_wait_until_a_frame_is_drawn() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let key = (57, false);
        let mut f = FrameState::default();
        let mut asked = Vec::new();
        // Every 6 ms (the intro's typing wake) for half a second; each asked redraw is skipped
        // until 350 ms, then drawn.
        for t in (0..500).step_by(6) {
            let now = ms(t);
            let (_, redraw) = f.wake(true, true, t, key, now);
            if redraw {
                asked.push(t);
                let step = if t < 350 {
                    FrameStep::Skip
                } else {
                    FrameStep::Draw
                };
                f.on_frame(step, key, now);
            }
        }
        // At once, then once a retry period (the first wake at or after each wait), then drawn.
        assert_eq!(asked, [0, 102, 204, 306, 408], "{asked:?}");
        assert_eq!(
            f,
            FrameState {
                drawn: Some(key),
                retry_at: None
            }
        );
        assert!(!f.wake(true, false, 0, key, ms(600)).1);
        // A new screen that happens to have the same key: drawn.
        f.changed();
        assert!(f.wake(true, false, 0, key, ms(600)).1);
        // Minimised: nothing asked, no wake.
        f.on_frame(FrameStep::Skip, key, ms(600));
        assert_eq!(f.wake(false, true, 0, key, ms(900)), (None, false));
    }

    /// The whole wake decision, as the event loop takes it: the intro's last frame skipped is
    /// asked again once the wait is over (the 6 ms typing wakes in between ask nothing); a
    /// finished screen's frame skipped wakes at the retry, not at the next blink, and is
    /// asked again then, even when its key equals the last one drawn; a drawn screen waits for the
    /// blink; a minimised (or stepped aside, or 0x0) window neither wakes nor draws.
    #[test]
    fn the_event_loop_wakes_for_a_retry_and_never_for_a_hidden_window() {
        let t0 = Instant::now();
        let ms = |n| Duration::from_millis(n);
        let key = (57, false);
        // The intro over, its last frame skipped.
        let (drawn, retry_at) = frame_outcome(FrameStep::Skip, key, t0);
        assert_eq!((drawn, retry_at), (None, Some(t0 + RETRY_AFTER)));
        let at = |now, typing, shown_ms| {
            next_wake(&Waiting {
                can_draw: true,
                typing,
                shown_ms,
                drawn,
                key,
                retry_at,
                now,
            })
        };
        assert_eq!(at(t0 + ms(6), true, 2006), (Some(t0 + ms(12)), false));
        // The wait is over: the redraw is asked now (it then clears the retry).
        assert_eq!(
            at(t0 + RETRY_AFTER, true, 2100),
            (Some(t0 + RETRY_AFTER), true)
        );
        // A finished screen (the cursor blinks every 400 ms; 100 ms into it): woken at the retry.
        assert_eq!(at(t0, false, 100), (Some(t0 + RETRY_AFTER), false));
        assert!(at(t0 + RETRY_AFTER, false, 200).1);
        // Drawn and unchanged: the blink, no redraw.
        let drawn_now = next_wake(&Waiting {
            can_draw: true,
            typing: false,
            shown_ms: 100,
            drawn: Some(key),
            key,
            retry_at: None,
            now: t0,
        });
        assert_eq!(drawn_now, (Some(t0 + ms(300)), false));
        // A frame drawn after the retry: its key, no retry left.
        assert_eq!(frame_outcome(FrameStep::Draw, key, t0), (Some(key), None));
        assert_eq!(frame_outcome(FrameStep::ChooseAgain, key, t0), (None, None));
        // Minimised: no wake, no redraw, whatever is pending.
        let hidden = next_wake(&Waiting {
            can_draw: false,
            typing: true,
            shown_ms: 0,
            drawn: None,
            key,
            retry_at: None,
            now: t0,
        });
        assert_eq!(hidden, (None, false));
    }

    #[test]
    fn changes_keep_the_retry_deadline_and_the_oldest_choice_expires() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut frame = FrameState::default();
        frame.on_frame(FrameStep::Skip, (0, false), start);
        frame.changed();
        let due = |ms| frame.wake(true, false, ms, (1, false), at(ms)).1;
        assert!(!due(50));
        assert!(!due(99));
        assert!(due(100));
        let recent = [start, at(1)];
        assert!(!may_choose_again(&recent, at(999)));
        assert!(may_choose_again(&recent, at(1000)));
    }
}
