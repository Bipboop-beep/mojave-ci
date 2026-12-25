//! Tests for `uncap`.

use super::*;

const SLEEP: u32 = 0x00fd_f104;
const MILLISECONDS_TO_SECONDS: u32 = 0x0101_6978;

/// An engine with the globals the step reads, a `Sleep` that moves the clock and logs its
/// time, and a real-time timer whose steps start at clock 1000 ms.
fn timer_engine() -> (
    Engine,
    Ptr<BSTimer>,
    std::rc::Rc<std::cell::RefCell<Vec<u32>>>,
) {
    let mut e = Engine::new();
    e.map(ZERO, 8);
    e.map(MILLISECONDS_TO_SECONDS, 8);
    e.mem.set_u64(MILLISECONDS_TO_SECONDS, 0.001f64.to_bits());
    e.map(GLOBAL_TIME_MULTIPLIER, 4);
    e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 1.0);
    let slept = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = slept.clone();
    e.register_double(SLEEP, move |e, a| {
        log.borrow_mut().push(a[0]);
        e.advance_clock_us(u64::from(a[0]) * 1000);
        Ret::default()
    });
    let timer = e.new_object::<BSTimer>();
    e.clock_ms = 1000;
    e.set(timer, BSTimer::iFirstTime, 0);
    e.set(timer, BSTimer::iLastTime, 1000);
    (e, timer, slept)
}

/// The translation lifts steps 4 ms apart to 10 ms by sleeping and reports 10 ms; the uncapped step
/// neither sleeps nor rounds up: 4 ms each (the first, with nothing before it, answers as the
/// translation does: 10 ms).
#[test]
fn the_uncapped_step_does_not_sleep_and_reports_the_real_time() {
    let (mut e, timer, slept) = timer_engine();
    for _ in 0..3 {
        e.advance_clock_us(4000);
        let now = e.clock_ms;
        e.call(BS_TIMER_STEP, &[timer.addr(), now]);
        assert_eq!(e.get(timer, BSTimer::fDelta), 0.01);
    }
    // The second step's 10 ms include the first one's sleep.
    assert_eq!(*slept.borrow(), [6, 6]);

    let (mut e, timer, slept) = timer_engine();
    install(&mut e);
    for step in 0..3 {
        e.advance_clock_us(4000);
        let now = e.clock_ms;
        e.call(BS_TIMER_STEP, &[timer.addr(), now]);
        let expected = if step == 0 { 0.01 } else { 0.004 };
        assert_eq!(e.get(timer, BSTimer::fDelta), expected);
        assert_eq!(e.get(timer, BSTimer::fDeltaUnmodified), expected);
        assert_eq!(e.get(timer, BSTimer::iLastTime), now);
        assert!(!e.get(timer, BSTimer::bZeroDelta));
    }
    // No real sleep: only a pass for the other threads where the original sleeps.
    assert_eq!(*slept.borrow(), [0, 0, 0]);
    // Under a millisecond: the microsecond clock still sees it.
    e.advance_clock_us(250);
    let now = e.clock_ms;
    e.call(BS_TIMER_STEP, &[timer.addr(), now]);
    assert_eq!(e.get(timer, BSTimer::fDelta), 0.00025);
    // A long pause is cut to 166 ms, as the translation cuts it.
    e.advance_clock_us(2_000_000);
    let now = e.clock_ms;
    e.call(BS_TIMER_STEP, &[timer.addr(), now]);
    assert_eq!(e.get(timer, BSTimer::fDelta), 0.166);
    // Steps of 10 ms and more by the tick count get no pass: the original doesn't sleep there.
    let passes = slept.borrow().len();
    e.advance_clock_us(12_000);
    let now = e.clock_ms;
    e.call(BS_TIMER_STEP, &[timer.addr(), now]);
    assert_eq!(e.get(timer, BSTimer::fDelta), 0.012);
    assert_eq!(slept.borrow().len(), passes);
}

/// The first step after a disable gives the translation's answer, not the tick count's raw
/// milliseconds: none passed is a zero delta of 10 ms, a few are 10 ms, many at most 166.
#[test]
fn the_first_step_answers_as_the_original_does() {
    let first = |gap_ms: u32| {
        let (mut e, timer, _) = timer_engine();
        install(&mut e);
        e.set(timer, BSTimer::cDisableCounter, 1);
        e.call(BS_TIMER_STEP, &[timer.addr(), e.clock_ms]);
        e.set(timer, BSTimer::cDisableCounter, 0);
        e.advance_clock_us(u64::from(gap_ms) * 1000);
        let now = e.clock_ms;
        e.call(BS_TIMER_STEP, &[timer.addr(), now]);
        (
            e.get(timer, BSTimer::fDelta),
            e.get(timer, BSTimer::bZeroDelta),
        )
    };
    assert_eq!(first(0), (0.01, true));
    assert_eq!(first(3), (0.01, false));
    assert_eq!(first(40), (0.04, false));
    assert_eq!(first(900), (0.166, false));
}

/// A disabled timer and a fixed step run the translation itself.
#[test]
fn disabled_and_fixed_step_timers_run_the_translation() {
    let (mut e, timer, slept) = timer_engine();
    install(&mut e);
    e.set(timer, BSTimer::cDisableCounter, 1);
    e.advance_clock_us(4000);
    e.call(BS_TIMER_STEP, &[timer.addr(), e.clock_ms]);
    assert_eq!(e.get(timer, BSTimer::fDelta), 0.0);
    e.set(timer, BSTimer::cDisableCounter, 0);
    e.set(timer, BSTimer::fClamp, 16.0);
    e.call(BS_TIMER_STEP, &[timer.addr(), e.clock_ms]);
    assert_eq!(e.get(timer, BSTimer::fDelta), 0.016);
    assert!(slept.borrow().is_empty());
}

/// The padding bytes hold the last step, and no field moves.
#[test]
fn the_last_step_lives_in_padding() {
    let (mut e, timer, _) = timer_engine();
    e.set(timer, BSTimer::fClamp, 2.5);
    e.set(timer, BSTimer::bZeroDelta, true);
    let us = 0x1234_5678 * 1000 + 789;
    set_last_step_us(&mut e, timer, Some(us));
    assert_eq!(last_step_us(&e, timer), Some(us));
    set_last_step_us(&mut e, timer, Some(0));
    assert_eq!(last_step_us(&e, timer), Some(0));
    set_last_step_us(&mut e, timer, None);
    assert_eq!(last_step_us(&e, timer), None);
    assert_eq!(e.get(timer, BSTimer::fClamp), 2.5);
    assert!(e.get(timer, BSTimer::bZeroDelta));
    assert_eq!(e.get(timer, BSTimer::cDisableCounter), 0);
}

/// The machine's uptime in milliseconds (the clock's start) times 1000 passes 2^40 after 12.7
/// days, and the clock itself wraps at 49.7 days: the step stays what really passed.
#[test]
fn long_uptime_keeps_the_step() {
    for start_ms in [1_200_000_000u32, 3_000_000_000, u32::MAX - 6, 0] {
        let (mut e, timer, _) = timer_engine();
        install(&mut e);
        e.clock_ms = start_ms;
        e.set(timer, BSTimer::iFirstTime, 0);
        e.set(timer, BSTimer::iLastTime, start_ms);
        for step in 0..6 {
            e.advance_clock_us(4000);
            let now = e.clock_ms;
            e.call(BS_TIMER_STEP, &[timer.addr(), now]);
            let expected = if step == 0 { 0.01 } else { 0.004 };
            assert_eq!(e.get(timer, BSTimer::fDelta), expected, "{start_ms} {step}");
        }
    }
}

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

/// Menus at the menu limit unless the player's is lower, loading never limited, play at the
/// player's limit; either 0 is no limit of its own.
#[test]
fn the_limit_is_chosen_by_the_screen() {
    use Screen::*;
    assert_eq!(frame_limit_for(Play, 0, 120), 0);
    assert_eq!(frame_limit_for(Play, 144, 120), 144);
    assert_eq!(frame_limit_for(Menu, 0, 120), 120);
    assert_eq!(frame_limit_for(Menu, 60, 120), 60);
    assert_eq!(frame_limit_for(Menu, 144, 120), 120);
    assert_eq!(frame_limit_for(Menu, 144, 0), 144);
    assert_eq!(frame_limit_for(Menu, 0, 0), 0);
    assert_eq!(frame_limit_for(Loading, 0, 120), 0);
    assert_eq!(frame_limit_for(Loading, 60, 30), 0);

    // With the row off the player's limit holds on every screen, as before it.
    let e = screen_engine();
    e.mem.set_u8(MENU_MODE, 1);
    assert_eq!(limit_this_frame(&e, 0, None), 0);
    assert_eq!(limit_this_frame(&e, 90, None), 90);
    assert_eq!(limit_this_frame(&e, 0, Some(120)), 120);
    e.mem.set_u32(LOADING_MENU, 0x5000);
    assert_eq!(limit_this_frame(&e, 90, None), 90);
    assert_eq!(limit_this_frame(&e, 90, Some(120)), 0);
    e.mem.set_u32(LOADING_MENU, 0);
    e.mem.set_u8(MENU_MODE, 0);
    assert_eq!(limit_this_frame(&e, 90, Some(120)), 90);
}

/// The pull of a held body: the setting scaled by the frame's seconds times 60 while the grab
/// update runs, at most 4, given back afterwards.
#[test]
fn the_pull_follows_the_frame_time() {
    let mut e = Engine::new();
    e.map(HELPER_SCALE & !0xfff, 0x1000);
    e.mem.set_f32(HELPER_SCALE, 2.0);
    let seen =
        |e: &mut Engine, seconds: f32| with_grab_scale(e, seconds, |e| e.mem.f32(HELPER_SCALE));
    assert!((seen(&mut e, 1.0 / 60.0) - 2.0).abs() < 1e-6);
    let at_144 = seen(&mut e, 1.0 / 144.0);
    assert!((at_144 - 2.0 * 60.0 / 144.0).abs() < 1e-6, "{at_144}");
    // A second's pull is the same: 144 frames of it against 60 at 60 frames a second.
    assert!((144.0 * at_144 - 60.0 * 2.0).abs() < 1e-3);
    // A slow frame (50 ms) pulls three frames' worth; 100 ms stops at 4 (TEMPO's cap).
    assert!((seen(&mut e, 0.05) - 6.0).abs() < 1e-5);
    assert_eq!(seen(&mut e, 0.1), 8.0);
    // No time passed: no pull; a time that isn't a number: the pull as it is.
    assert_eq!(seen(&mut e, 0.0), 0.0);
    assert_eq!(seen(&mut e, f32::NAN), 2.0);
    assert_eq!(e.mem.f32(HELPER_SCALE), 2.0);
    // A nested entry keeps the outer scale.
    let nested = with_grab_scale(&mut e, 1.0 / 120.0, |e| {
        with_grab_scale(e, 1.0 / 30.0, |e| e.mem.f32(HELPER_SCALE))
    });
    assert_eq!(nested, 1.0);
    assert_eq!(e.mem.f32(HELPER_SCALE), 2.0);
    // Something that sets the setting meanwhile keeps its value.
    with_grab_scale(&mut e, 1.0 / 144.0, |e| e.mem.set_f32(HELPER_SCALE, 3.0));
    assert_eq!(e.mem.f32(HELPER_SCALE), 3.0);
    // A throw through it gives the setting back.
    e.mem.set_f32(HELPER_SCALE, 2.0);
    let thrown = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_grab_scale(&mut e, 1.0 / 144.0, |_| panic!("thrown"))
    }));
    assert!(thrown.is_err());
    assert_eq!(e.mem.f32(HELPER_SCALE), 2.0);
    assert_eq!(seen(&mut e, 1.0 / 30.0), 4.0);
}

/// The limit holds whole frames at the main timer only, gives the other threads their turn
/// first, and doesn't catch up after a long frame.
#[test]
fn the_frame_limit_paces_the_main_timer() {
    let (mut e, _, slept) = timer_engine();
    e.map(MAIN_TIMER & !0xfff, 0x1000);
    // The pages the menu frame limit reads, should another test have bound it: all zero, play.
    for page in [LOADING_MENU, START_MENU, MENU_MODE] {
        e.map(page & !0xfff, 0x1000);
    }
    let main: Ptr<BSTimer> = Ptr::new(MAIN_TIMER);
    e.set(main, BSTimer::iLastTime, 1000);
    NEXT_FRAME_US.store(0, Ordering::Relaxed);
    let mut starts = Vec::new();
    for work_us in [2000, 2000, 2000, 35_000, 2000] {
        e.advance_clock_us(work_us);
        wait_for_frame_limit(&mut e, 100);
        starts.push(e.clock_now_us());
        let now = e.clock_ms;
        uncapped_step(&mut e, main, now);
    }
    assert_eq!(starts[1] - starts[0], 10_000);
    assert_eq!(starts[2] - starts[1], 10_000);
    assert_eq!(starts[3] - starts[2], 35_000);
    assert_eq!(starts[4] - starts[3], 10_000);
    assert_eq!(e.get(main, BSTimer::fDeltaUnmodified), 0.01);
    // One pass per frame from the wait; the step itself adds one where the original would sleep.
    assert!(slept.borrow().len() >= 5);
    assert!(slept.borrow().iter().all(|&ms| ms == 0));
    // The clock wraps: the old start time is about 49.7 days ahead, and nothing waits for it.
    NEXT_FRAME_US.store(u64::from(u32::MAX) * 1000, Ordering::Relaxed);
    let before = e.clock_now_us();
    wait_for_frame_limit(&mut e, 100);
    assert_eq!(e.clock_now_us(), before);
    assert_eq!(NEXT_FRAME_US.load(Ordering::Relaxed), before + 10_000);
}

#[test]
fn only_a_short_standing_landing_falls_on() {
    let ground = STATE_ON_GROUND;
    let air = STATE_IN_AIR;
    // A 5 ms frame: the rest of two 16 ms frames.
    let rest = landing_time(0.005, air, ground, false, -64.0).unwrap();
    assert!((rest - 0.027).abs() < 1e-6, "{rest}");
    // 16 ms frames and longer land as they always did.
    assert_eq!(landing_time(0.016, air, ground, false, -64.0), None);
    assert_eq!(landing_time(0.031, air, ground, false, -64.0), None);
    // Asked to move: the ground state's own velocity takes it down.
    assert_eq!(landing_time(0.005, air, ground, true, -64.0), None);
    // Going up, already on the ground, still in the air: nothing.
    assert_eq!(landing_time(0.005, air, ground, false, 3.0), None);
    assert_eq!(landing_time(0.005, ground, ground, false, -64.0), None);
    assert_eq!(landing_time(0.005, air, air, false, -64.0), None);
    // A controller that didn't step.
    assert_eq!(landing_time(0.0, air, ground, false, -64.0), None);
}

/// A controller whose proxy logs what `fall_on` does to it, in order.
fn landing_setup(
    flags: u32,
) -> (
    Engine,
    Ptr<Controller>,
    std::rc::Rc<std::cell::RefCell<Vec<String>>>,
) {
    const HALF: u32 = 0x0900_0094;
    const PROXY: u32 = 0x7700;
    let mut e = Engine::new();
    let this: Ptr<Controller> = e.new_object();
    let me = this.addr();
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    e.put_vtable(0x0900_0000, &[HALF; 0x26]);
    e.mem.set_u32(me, 0x0900_0000);
    e.map(PROXY & !0xfff, 0x1000);
    e.mem.set_u32(PROXY + PROXY_MODE, 4);
    e.set(this, Controller::phkObject, PROXY);
    e.set(this, Controller::iFlags, flags);
    e.set(this, Controller::StepDeltaTime, 0.005);
    e.set(this, Controller::StepInvDeltaTime, 200.0);
    let velocity = me + Controller::OutVelocity.off;
    e.mem.set_f32(velocity, 1.5);
    e.mem.set_f32(velocity + 4, 3.0);
    e.register_double(HALF, |_, _| 0x6600u32.into_ret());
    for address in [0x00ca_c110, 0x00cd_3410, 0x00cd_32b0, 0x00cd_3490] {
        e.register_double(address, |_, _| Ret::default());
    }
    let seen = log.clone();
    e.register_double(SET_LINEAR_VELOCITY, move |e, a| {
        assert_eq!(a[0], PROXY);
        seen.borrow_mut().push(format!(
            "velocity {} {} {}",
            e.mem.f32(a[1]),
            e.mem.f32(a[1] + 4),
            e.mem.f32(a[1] + 8)
        ));
        Ret::default()
    });
    let seen = log.clone();
    e.register_double(0x00ca_fbd0, move |e, a| {
        seen.borrow_mut().push(format!(
            "integrate {} {} mode {}",
            e.mem.f32(a[1] + 8),
            e.mem.f32(a[1] + 12),
            e.mem.u32(PROXY + PROXY_MODE)
        ));
        Ret::default()
    });
    (e, this, log)
}

/// One more integration the way `Move` does its own: the sideways velocity `Move` left, the fall
/// speed down, the proxy's mode word 4 (1 for a large creature) and only the step's delta
/// changed; then the step, the mode and both velocities as `Move` left them.
#[test]
fn falling_on_integrates_once_as_move_does() {
    let (mut e, this, log) = landing_setup(0);
    let velocity = this.addr() + Controller::OutVelocity.off;
    fall_on(&mut e, this, -64.0, 0.025);
    assert_eq!(
        *log.borrow(),
        [
            "velocity 1.5 3 -64",
            "integrate 0.025 40 mode 4",
            "velocity 1.5 3 0"
        ]
    );
    assert_eq!(e.get(this, Controller::StepDeltaTime), 0.005);
    assert_eq!(e.get(this, Controller::StepInvDeltaTime), 200.0);
    assert_eq!(e.mem.f32(velocity), 1.5);
    assert_eq!(e.mem.f32(velocity + 4), 3.0);
    assert_eq!(e.mem.f32(velocity + 8), 0.0);
    assert_eq!(e.mem.u32(0x7700 + PROXY_MODE), 4);

    // A large creature integrates in mode 1, and the mode word goes back to 4.
    let (mut e, this, log) = landing_setup(FLAG_LARGE);
    fall_on(&mut e, this, -64.0, 0.025);
    assert_eq!(log.borrow()[1], "integrate 0.025 40 mode 1");
    assert_eq!(e.mem.u32(0x7700 + PROXY_MODE), 4);
}

/// The proxy's velocity goes back to the controller's out-velocity, not to zero: a character
/// standing on something that moves keeps the motion `Move` gave it.
#[test]
fn falling_on_gives_the_proxy_move_s_velocity_back() {
    let (mut e, this, log) = landing_setup(0);
    let velocity = this.addr() + Controller::OutVelocity.off;
    e.mem.set_f32(velocity + 8, 2.0);
    fall_on(&mut e, this, -64.0, 0.025);
    assert_eq!(log.borrow().last().unwrap(), "velocity 1.5 3 2");
}

/// Only the player's controller gets the landing (the others have no measurement).
#[test]
fn only_the_players_controller_is_a_landing_candidate() {
    let (mut e, this, _) = landing_setup(0);
    e.map(PLAYER & !0xfff, 0x1000);
    assert!(!is_player_controller(&mut e, this));
    e.mem.set_u32(PLAYER, 0x5500);
    let me = this.addr();
    e.register_double(GET_CHAR_CONTROLLER, move |_, a| {
        assert_eq!(a[0], 0x5500);
        me.into_ret()
    });
    assert!(is_player_controller(&mut e, this));
    let other: Ptr<Controller> = e.new_object();
    assert!(!is_player_controller(&mut e, other));
}

/// The multiplier's frame-rate-free move: three 5.33 ms frames go as far as one 16 ms frame
/// of the translation, and 16 ms frames are the translation's.
#[test]
fn the_time_multiplier_moves_by_time() {
    let setup = |step: f32| {
        let mut e = Engine::new();
        e.map(MAIN_TIMER & !0xfff, 0x1000);
        e.map(GLOBAL_TIME_MULTIPLIER & !0xfff, 0x1000);
        e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 1.0);
        e.mem.set_f32(TIME_MULTIPLIER_TARGET, 0.25);
        e.mem.set_f32(TIME_MULTIPLIER_RATE, 0.1);
        e.mem
            .set_f32(MAIN_TIMER + BSTimer::fDeltaUnmodified.off, step);
        e
    };
    let mut e = setup(0.016);
    e.call(TIME_MULTIPLIER_RAMP, &args![]);
    let one_frame = e.mem.f32(GLOBAL_TIME_MULTIPLIER);
    assert_eq!(one_frame, 0.9);
    install_slow_motion(&mut e);
    e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 1.0);
    e.call(TIME_MULTIPLIER_RAMP, &args![]);
    assert_eq!(e.mem.f32(GLOBAL_TIME_MULTIPLIER), one_frame);

    let mut e = setup(0.016 / 3.0);
    install_slow_motion(&mut e);
    for _ in 0..3 {
        e.call(TIME_MULTIPLIER_RAMP, &args![]);
    }
    assert!((e.mem.f32(GLOBAL_TIME_MULTIPLIER) - 0.9).abs() < 1e-5);
    // Up to the target and no further; at the target it stays.
    e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 0.2499);
    e.call(TIME_MULTIPLIER_RAMP, &args![]);
    assert_eq!(e.mem.f32(GLOBAL_TIME_MULTIPLIER), 0.25);
    e.call(TIME_MULTIPLIER_RAMP, &args![]);
    assert_eq!(e.mem.f32(GLOBAL_TIME_MULTIPLIER), 0.25);
}
