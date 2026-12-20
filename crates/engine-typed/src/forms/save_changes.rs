//! Save statistics for individual changed parts of forms.
use super::{
    ammunition::cast_form,
    initial_data::{check_flags, process_of},
    save_maps::temporary,
    save_names::label_length,
    FAMILY,
};
use crate::{crt, dispatch, scripts};
use engine_core::{prelude::*, typed::leaf};
const FORMAT: u32 = 0x0040_6d00;
const SPACE: u32 = 0x0102_0770;
const LINE_SIZE: u32 = 50;
const CAPACITY: u32 = 500;
// Mask, verbose label and compact format. A zero format reuses the last line.
#[derive(Clone, Copy)]
struct Line(u32, u32, u32);
const FORM_FLAGS: Line = Line(0x1, 0x0108_1910, 0x0108_1900);
const ACTOR_BASE_DATA: Line = Line(0x2, 0x0108_1884, 0x0108_1874);
const ACTOR_SPELL_LIST: Line = Line(0x10, 0x0108_1854, 0x0108_1844);
const ACTOR_FULL_NAME: Line = Line(0x20, 0x0108_1798, 0x0108_1788);
const NPC_SKILLS: Line = Line(0x200, 0x0108_1774, 0x0108_1768);
const CREATURE_SKILLS: Line = Line(0x200, 0x0108_16fc, 0x0108_1768);
const QUEST_FLAGS: Line = Line(0x2, 0x0108_16c4, 0x0108_16b4);
const QUEST_STAGES: Line = Line(0x8000_0000, 0x0108_169c, 0);
const QUEST_SCRIPT: Line = Line(0x4000_0000, 0x0108_1684, 0x0108_1670);
const TOPIC_SAID_ONCE: Line = Line(0x8000_0000, 0x0108_162c, 0);
const PACKAGE_NEVER_RUN: Line = Line(0x8000_0000, 0x0108_1610, 0x0108_15fc);
const PACKAGE_WAITING: Line = Line(0x4000_0000, 0x0108_15e0, 0x0108_15cc);
const CELL_FLAGS: Line = Line(0x2, 0x0108_15b8, 0x0108_15a8);
const CELL_SEEN_DATA: Line = Line(0x8000_0000, 0x0108_1564, 0x0108_1554);
const CELL_DETACH_TIME: Line = Line(0x4000_0000, 0x0108_1538, 0x0108_1528);
const CELL_OWNERSHIP: Line = Line(0x8, 0x0108_1510, 0x0108_1500);
const CELL_FULL_NAME: Line = Line(0x4, 0x0108_14e8, 0x0108_1788);
const FACTION_FLAGS: Line = Line(0x2, 0x0108_14d0, 0x0108_14bc);
const FACTION_REACTIONS: Line = Line(0x4, 0x0108_14a0, 0x0108_1488);
const BOOK_SKILL: Line = Line(0x20, 0x0108_146c, 0x0108_145c);
const REFR_ANIMATION: Line = Line(0x1000_0000, 0x0108_1314, 0x0108_1304);
const REFR_SCALE: Line = Line(0x10, 0x0108_12f0, 0x0108_12e4);
const REFR_INVENTORY: Line = Line(0x20, 0x0108_1214, 0x0108_1204);
const ACTOR_DAMAGE_MODIFIERS: Line = Line(0x20_0000, 0x0108_1154, 0x0108_113c);
const ACTOR_SCRIPT_MODIFIERS: Line = Line(0x80_0000, 0x0108_1118, 0x0108_1100);
const ACTOR_TEMP_MODIFIERS: Line = Line(0x10_0000, 0x0108_10e0, 0x0108_10cc);
const ACTOR_DISPOSITION: Line = Line(0x8_0000, 0x0108_0fb4, 0x0108_0fa0);
const OBJECT_LOCK: Line = Line(0x1000, 0x0108_0e20, 0x0108_0e14);
const OBJECT_EMPTY: Line = Line(0x20_0000, 0x0108_0d30, 0x0108_0d20);
const DOOR_TELEPORT: Line = Line(0x2_0000, 0x0108_0d00, 0x0108_0cf0);
const OPEN_STATE: Line = Line(0x80_0000, 0x0108_0cdc, 0x0108_0ccc);
const OPEN_DEFAULT_STATE: Line = Line(0x40_0000, 0x0108_0cb0, 0x0108_0c98);
const PROCESS_LEVEL_HIGH: (u32, u32) = (0x0108_193c, 0x0108_1930);
const PROCESS_LEVEL_MID_HIGH: (u32, u32) = (0x0108_1964, 0x0108_1954);
const PROCESS_LEVEL_MID_LOW: (u32, u32) = (0x0108_1990, 0x0108_1984);
const PROCESS_LEVEL_LOW: (u32, u32) = (0x0108_19b4, 0x0108_19ac);
const PROCESS_LEVEL_NONE: (u32, u32) = (0x0108_19d8, 0x0108_19cc);
struct Report {
    game: Ptr,
    buffer: Ptr,
    scratch: Ptr,
    form: Ptr,
    flags: u32,
    base: u32,
    verbose: bool,
}
fn append_text(e: &mut Engine, to: Ptr, capacity: u32, text: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_6d50,
        crt::game_wrappers::strcat_s(e, to, capacity, Ptr::new(text))
    );
}
impl Report {
    fn append_scratch(&self, e: &mut Engine) {
        if !self.verbose {
            while label_length(e, self.scratch.addr()) < 25 {
                append_text(e, self.scratch, LINE_SIZE, SPACE);
            }
            append_text(e, self.scratch, LINE_SIZE, SPACE);
        }
        append_text(e, self.buffer, CAPACITY, self.scratch.addr());
    }
    fn write_size(&self, e: &mut Engine, format: u32, size: u32) {
        e.call(FORMAT, &args![self.scratch, LINE_SIZE, format, size]);
        self.append_scratch(e);
    }
    fn process_line(&self, e: &mut Engine, mobile: u32) {
        if mobile == 0 {
            if !self.verbose && self.base != 0 {
                self.write_size(e, 0x0108_1924, self.base);
            }
            return;
        }
        let level = if process_of(e, mobile) == 0 {
            u32::MAX
        } else {
            let process = process_of(e, mobile);
            typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
        };
        let labels = [
            PROCESS_LEVEL_NONE,
            PROCESS_LEVEL_HIGH,
            PROCESS_LEVEL_MID_HIGH,
            PROCESS_LEVEL_MID_LOW,
            PROCESS_LEVEL_LOW,
        ];
        if let Some(&(text, format)) = labels.get(level.wrapping_add(1) as usize) {
            if self.verbose {
                e.call(FORMAT, &args![self.scratch, LINE_SIZE, text]);
            } else {
                e.call(FORMAT, &args![self.scratch, LINE_SIZE, format, self.base]);
            }
        }
        self.append_scratch(e);
    }
    fn size(&self, e: &mut Engine, mask: u32) -> u32 {
        if self.form.is_null() {
            0
        } else {
            u32::from(e.vcall(self.form.addr(), 0x50, &args![mask]).u16())
        }
    }
    fn initial_size(&self, e: &mut Engine, mask: u32) -> u32 {
        if self.form.is_null() {
            return 0;
        }
        u32::from(typed_call!(
            FAMILY,
            0x0085_a450,
            super::components::tes_save_load_game_get_initial_data_save_size(
                e, self.game, self.form, mask
            )
        ))
    }
    fn compact(&self, e: &mut Engine, mask: u32, format: u32) {
        let size = self.size(e, mask).wrapping_sub(self.base);
        self.write_size(e, format, size);
    }
    fn lines(&self, e: &mut Engine, lines: &[Line]) {
        for &Line(mask, text, format) in lines {
            if self.flags & mask == 0 {
                continue;
            }
            if self.verbose {
                append_text(e, self.buffer, CAPACITY, text);
            } else if format == 0 {
                self.append_scratch(e);
            } else {
                self.compact(e, mask, format);
            }
        }
    }
    fn quest(&self, e: &mut Engine) {
        self.lines(e, &[QUEST_FLAGS, QUEST_STAGES]);
        let Line(mask, text, format) = QUEST_SCRIPT;
        if self.flags & mask == 0 {
            return;
        }
        if self.verbose {
            append_text(e, self.buffer, CAPACITY, text);
            return;
        }
        let quest = cast_form(e, self.form.addr(), 0x0118_6500);
        if quest == 0
            || typed_call!(
                scripts::FAMILY,
                0x0059_e300,
                scripts::conditions::fn_0059e300(e, Ptr::new(quest))
            ) != 0
        {
            self.compact(e, mask, format);
        } else {
            if !self.form.is_null() {
                e.call(FORMAT, &args![self.scratch, LINE_SIZE, 0x0108_1644u32]);
            }
            self.append_scratch(e);
        }
    }
    fn actor(&self, e: &mut Engine) {
        self.lines(
            e,
            &[
                ACTOR_DAMAGE_MODIFIERS,
                ACTOR_SCRIPT_MODIFIERS,
                ACTOR_TEMP_MODIFIERS,
                ACTOR_DISPOSITION,
            ],
        );
        if self.flags & 0x400 == 0 {
            return;
        }
        if self.verbose {
            append_text(e, self.buffer, CAPACITY, 0x0108_0f14);
        } else {
            let physics = self.flags & 4;
            let without = self.size(e, physics);
            let size = self.size(e, physics | 0x400).wrapping_sub(without);
            self.write_size(e, 0x0108_0f04, size);
        }
    }
    fn reference(&self, e: &mut Engine, r: u32, kind: u8) {
        if self.flags & 2 != 0 {
            if self.verbose {
                append_text(e, self.buffer, CAPACITY, 0x0108_13e8);
            } else {
                let size = self.initial_size(e, 2);
                self.write_size(e, 0x0108_13dc, size);
            }
        }
        if self.flags & 4 != 0 {
            if self.verbose {
                append_text(e, self.buffer, CAPACITY, 0x0108_13c0);
            } else {
                let initial = if self.flags & 2 == 0 {
                    self.initial_size(e, 4)
                } else {
                    0
                };
                let size = initial
                    .wrapping_add(self.size(e, 4))
                    .wrapping_sub(self.base);
                self.write_size(e, 0x0108_13b0, size);
            }
        }
        self.lines(e, &[REFR_ANIMATION, REFR_SCALE, REFR_INVENTORY]);
        if matches!(kind, 0x3b | 0x3c) {
            self.actor(e);
            return;
        }
        self.lines(e, &[OBJECT_LOCK, OBJECT_EMPTY]);
        let teleport = r == 0
            || (typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, r)) != 0
                && {
                    let object = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, r));
                    typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,Ptr::new(object));registers object).u32()==0x1c
                });
        if teleport {
            self.lines(e, &[DOOR_TELEPORT]);
        }
        self.lines(e, &[OPEN_STATE, OPEN_DEFAULT_STATE]);
    }
}
// Typed from 0085b320
pub fn build_changes(
    e: &mut Engine,
    game: Ptr,
    buffer: Ptr,
    form: Ptr,
    flags: u32,
    kind: u8,
    verbose: u8,
) {
    temporary(e, LINE_SIZE + 2, |e, scratch| {
        typed_call!(
            crt::FAMILY,
            0x0040_6d30,
            crt::game_wrappers::strcpy_s(e, buffer, CAPACITY, Ptr::new(0x0101_1584))
        );
        let verbose = verbose != 0;
        let flags = if form.is_null() {
            flags
        } else {
            typed_call!(FAMILY, 0x0085_91b0, check_flags(e, game, form, flags))
        };
        let base = if !verbose && !form.is_null() {
            u32::from(e.vcall(form.addr(), 0x50, &args![0u32]).u16())
        } else {
            0
        };
        let reference = cast_form(e, form.addr(), 0x0118_41cc);
        let mobile = cast_form(e, form.addr(), 0x0118_4920);
        cast_form(e, form.addr(), 0x0118_46d4);
        let report = Report {
            game,
            buffer,
            form,
            scratch,
            base,
            flags,
            verbose,
        };
        report.process_line(e, mobile);
        report.lines(e, &[FORM_FLAGS]);
        match kind {
            0x2a | 0x2b => report.lines(
                e,
                &[
                    ACTOR_BASE_DATA,
                    ACTOR_SPELL_LIST,
                    ACTOR_FULL_NAME,
                    if kind == 0x2a {
                        NPC_SKILLS
                    } else {
                        CREATURE_SKILLS
                    },
                ],
            ),
            0x47 => report.quest(e),
            0x46 => report.lines(e, &[TOPIC_SAID_ONCE]),
            0x49 => report.lines(e, &[PACKAGE_NEVER_RUN, PACKAGE_WAITING]),
            0x39 => report.lines(
                e,
                &[
                    CELL_FLAGS,
                    CELL_SEEN_DATA,
                    CELL_DETACH_TIME,
                    CELL_OWNERSHIP,
                    CELL_FULL_NAME,
                ],
            ),
            8 => report.lines(e, &[FACTION_FLAGS, FACTION_REACTIONS]),
            0x19 => report.lines(e, &[BOOK_SKILL]),
            0x3a..=0x40 | 0x69 => report.reference(e, reference, kind),
            _ => {}
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0085_b320,
        build_changes(Ptr, Ptr, Ptr, u32, u8, u8)
    )]
}
