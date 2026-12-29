use engine_core::Engine;
use engine_typed::scripts::SCRIPTS;

/// Exercise the same entry point with its translation and its typed replacement,
/// independently of the process-wide NV_TYPED setting.
pub fn script_engine(typed: bool) -> Engine {
    let mut e = Engine::new_untyped_for_test();
    if typed {
        e.typed_apply_for_test(&[&SCRIPTS], "scripts");
    }
    e
}
