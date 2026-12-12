use engine_core::prelude::*;
use engine_core::typed::diff::Diff;

pub(super) fn text(e: &mut Engine, s: &str) -> u32 {
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, s.as_bytes());
    p
}

pub(super) fn names_world(e: &mut Engine) {
    e.map(0x0107_f000, 0x1000);
    e.mem.set_cstr(0x0107_fae0, b"autosave");
    e.mem.set_cstr(0x0107_fad4, b"quicksave");
    e.mem.set_cstr(0x0107_faec, b"systemsave");
}

pub(super) trait SaveNames {
    fn checking_name(self) -> Diff;
}

impl SaveNames for Diff {
    fn checking_name(self) -> Diff {
        self.family(&engine_typed::save::SAVE)
            .family(&engine_typed::forms::FORMS)
            .family(&engine_typed::game_update::GAME_UPDATE)
            .family(&engine_typed::crt::CRT)
    }
}
