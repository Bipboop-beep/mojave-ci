use super::guest_writes::compare;
use engine_typed::scripts::SCRIPTS;

#[test]
fn eval_copies_operands_on_pop() {
    compare(&SCRIPTS, 0x0059_3db0, |e| {
        super::world(e);
        let w = super::script_world(e, 0);
        let args = super::eval_words(e, b" 1 2 +", [0x0070_0000, 0, w.script, w.locals], 0);
        let out = e.with_stack(0x48 + 0x208 + 16 + 16, |e, _| e.next_stack_local(16));
        (args, out, 16)
    });
}
