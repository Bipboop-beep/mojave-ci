//! Tests for `draw_thread`.

use super::*;

/// With the hand-off in, the default families decide: since the geometry family's gate (2026-11-16) every family
/// the draw runs in is on by default, so the families no longer keep the draw on main (the row itself stays off in
/// every preset).
#[test]
fn the_default_families_leave_the_draw_free_to_post() {
    let mut e = Engine::new_untyped_for_test();
    let families: Vec<&engine::typed::Family> = vec![
        &engine_typed::draw::DRAW,
        &engine_typed::draw_f::DRAW_F,
        &engine_typed::shader::SHADER,
        &engine_typed::render::RENDER,
        &engine_typed::dispatch::DISPATCH,
        &engine_typed::crt::CRT,
        &engine_typed::pathing::PATHING,
        &engine_typed::geometry::GEOMETRY,
    ];
    e.typed_apply_for_test(&families, "all");
    assert!(e.typed_family_direct(engine_typed::geometry::FAMILY));
    assert_eq!(families_reason(|f| e.typed_family_direct(f)), None);
}

/// A real default engine (`Engine::new()`, every crate's families at their defaults, whatever registers over them)
/// has every family the draw runs in direct. Skipped when the test's environment sets `NV_TYPED`.
#[test]
fn a_default_engine_has_every_draw_family_direct() {
    if std::env::var_os("NV_TYPED").is_some() {
        return;
    }
    let e = Engine::new();
    for (name, family) in draw_families() {
        assert!(e.typed_family_direct(family), "{name}");
    }
    assert_eq!(families_reason(|f| e.typed_family_direct(f)), None);
}

/// Without `NV_DRAW_THREAD_CHECK=1` the row is refused, so even `poison` on stepped threads takes no capture mode.
#[test]
fn a_refused_row_takes_no_capture_mode() {
    let choice = crate::fixes::Choice::from_parts(None, |n: &str| match n {
        "NV_DRAW_THREAD" => Some("poison".into()),
        "NV_THREADS" => Some("stepped".into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(refusal(&choice), Some(NOT_WORKING_YET));
    assert_eq!(
        capture_mode(&choice),
        engine_typed::draw::capture::Mode::Off
    );
}

/// A registration over a member of a family the draw runs in (a fix row, a wrap) sends that family by address,
/// and the draw stays on main; so does a family switched off.
#[test]
fn a_registration_over_a_draw_member_keeps_the_draw_on_main() {
    fn stand_in(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    // The eight families applied, each on.
    let mut e = Engine::new_untyped_for_test();
    let families: Vec<&engine::typed::Family> = vec![
        &engine_typed::draw::DRAW,
        &engine_typed::draw_f::DRAW_F,
        &engine_typed::shader::SHADER,
        &engine_typed::render::RENDER,
        &engine_typed::dispatch::DISPATCH,
        &engine_typed::crt::CRT,
        &engine_typed::pathing::PATHING,
        &engine_typed::geometry::GEOMETRY,
    ];
    e.typed_apply_for_test(&families, "all,geometry");
    assert_eq!(serial_families_and_hooks(&e), None);
    e.register(engine::draw_thread::WORLD_DRAW_FIRST, stand_in);
    assert!(!e.typed_family_direct(engine_typed::draw::FAMILY));
    assert_eq!(
        serial_families_and_hooks(&e),
        Some("a family the world draw runs in is not direct (switched off, or a hook or a fix row on it)")
    );
}

/// No row today replaces a function of the hooked drawing set, so the fixes preset does not refuse it.
#[test]
fn no_fix_row_sits_on_the_hooked_drawing_set() {
    for fix in crate::fixes::FIXES {
        for a in fix.addresses {
            assert!(!HOOKED_DRAW_SET.contains(a), "{}: {a:08x}", fix.name);
        }
    }
}
