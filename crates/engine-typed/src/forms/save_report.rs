//! Text report of saved form sizes, grouped by form type.
use super::{
    actor_base_data::{node_item, node_next},
    ammunition::cast_form,
    save_files::{exists, path_append, path_copy},
    save_maps::temporary,
    FAMILY,
};
use crate::{archives, cell_refs, dispatch, scene};
use engine_core::x87::x87_step;
use engine_core::{prelude::*, typed::leaf};
const FORMAT: u32 = 0x0040_6d00;
const LINE_BYTES: u32 = 0x208;

struct Totals {
    count: i32,
    bytes: i32,
    minimum: u16,
    maximum: u16,
}
impl Totals {
    fn read(e: &Engine, at: u32) -> Self {
        Self {
            count: crate::crt::signed(e.mem.u32(at)),
            bytes: crate::crt::signed(e.mem.u32(at + 4)),
            minimum: e.mem.u16(at + 8),
            maximum: e.mem.u16(at + 10),
        }
    }
    fn average(&self) -> f64 {
        (x87_step(f64::from(self.bytes)) / f64::from(self.count)).value()
    }
    fn merge(&self, e: &mut Engine, at: u32) {
        let old = Self::read(e, at);
        if self.maximum > old.maximum {
            e.mem.set_u16(at + 10, self.maximum);
        }
        if self.minimum < old.minimum {
            e.mem.set_u16(at + 8, self.minimum);
        }
        e.mem.set_u32(
            at + 4,
            crate::crt::unsigned(old.bytes.wrapping_add(self.bytes)),
        );
        e.mem
            .set_u32(at, crate::crt::unsigned(old.count.wrapping_add(self.count)));
    }
}

fn empty(e: &mut Engine, name: u32) -> bool {
    name == 0
        || typed_call!(
            dispatch::FAMILY,
            0x0040_8b20,
            dispatch::forward::forward_strcmp(e, name, 0x0101_1584u32)
        ) == 0
}

fn form_name(e: &mut Engine, form: u32) -> u32 {
    let marker = cast_form(e, form, 0x0118_3158);
    let reference = cast_form(e, form, 0x0118_41cc);
    if form == 0 {
        return 0x0108_063c;
    }
    let mut name = if reference == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
        )
    };
    if marker != 0 && empty(e, name) {
        name = typed_call!(
            cell_refs::FAMILY,
            0x0040_8da0,
            cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(marker))
        );
    }
    if empty(e, name) {
        e.vcall(form, 0x130, &args![]).u32()
    } else {
        name
    }
}

struct Report {
    stats: Ptr,
    game: u32,
    file: Ptr,
    total: u32,
    line: u32,
    changes: u32,
    title: u32,
    group: u32,
}
fn reset_totals(e: &mut Engine, at: u32) {
    typed_call!(
        FAMILY,
        0x0085_62c0,
        super::lifecycle::tessaveloadgame_initialize_i_max_size(e, Ptr::new(at))
    );
}
impl Report {
    fn emit(&self, e: &mut Engine, text: u32) {
        typed_call!(FAMILY,0x0085_6300,super::record_streams::tessaveloadgame_do_write(e,self.stats,self.file,Ptr::new(text));inline);
    }
    fn header(&self, e: &mut Engine, h: u32) {
        let id = e.mem.u32(h);
        let size = e.mem.u16(h.wrapping_add(10));
        let flags = e.mem.u32(h.wrapping_add(5));
        let version = e.mem.u8(h.wrapping_add(9));
        let kind = e.mem.u8(h.wrapping_add(4));
        let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
        Totals {
            count: 1,
            bytes: i32::from(size),
            minimum: size,
            maximum: size,
        }
        .merge(e, self.group);
        typed_call!(
            FAMILY,
            0x0085_b320,
            super::save_changes::build_changes(
                e,
                Ptr::new(self.game),
                Ptr::new(self.changes),
                Ptr::new(form),
                flags,
                kind,
                0u8
            )
        );
        let name = form_name(e, form);
        e.call(
            FORMAT,
            &args![
                self.line,
                LINE_BYTES,
                0x0108_0648u32,
                id,
                u32::from(size),
                flags,
                u32::from(version),
                name,
                self.changes
            ],
        );
        self.emit(e, self.line);
    }
    fn section(&self, e: &mut Engine, kind: u8, mut node: u32) {
        let title = self.title;
        match kind {
            0 => {
                e.call(FORMAT, &args![title, 10u32, 0x0104_469cu32]);
            }
            0x79 => {
                e.call(FORMAT, &args![title, 10u32, 0x0108_0668u32]);
            }
            _ => {
                let name = e.mem.u32(0x0118_7004 + u32::from(kind) * 12);
                e.call(FORMAT, &args![title, 10u32, 0x0101_9f08u32, name]);
            }
        }
        e.call(FORMAT, &args![self.line, LINE_BYTES, 0x0108_03e4u32, title]);
        self.emit(e, self.line);
        reset_totals(e, self.group);
        while node != 0 {
            let h = node_item(e, node);
            if h != 0 {
                self.header(e, h);
            }
            node = node_next(e, node);
        }
        let t = Totals::read(e, self.group);
        e.call(
            FORMAT,
            &args![
                self.line,
                LINE_BYTES,
                0x0108_05d8u32,
                title,
                t.count,
                title,
                t.bytes,
                title,
                u32::from(t.minimum),
                title,
                u32::from(t.maximum),
                title,
                t.average()
            ],
        );
        self.emit(e, self.line);
        t.merge(e, self.total);
    }
    fn contents(&self, e: &mut Engine, cursor: Ptr) {
        reset_totals(e, self.total);
        e.call(
            FORMAT,
            &args![
                self.line,
                LINE_BYTES,
                0x0108_0670u32,
                0x0108_0414u32,
                0x0108_041cu32,
                0x0104_4aecu32,
                0x0106_3d04u32,
                0x0105_ac4cu32,
                0x0108_0428u32
            ],
        );
        self.emit(e, self.line);
        let map = Ptr::new(e.mem.u32(self.stats.addr()));
        let first = typed_call!(scene::FAMILY, 0x004b_9ba0, scene::maths::map_first(e, map));
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 {
            typed_call!(
                FAMILY,
                0x0086_3bc0,
                super::component_queries::tessaveloadgame_initialize_offset(
                    e,
                    map,
                    cursor,
                    cursor.byte_add(4),
                    cursor.byte_add(8)
                )
            );
            self.section(e, e.mem.u8(cursor.addr() + 4), e.mem.u32(cursor.addr() + 8));
        }
        self.emit(e, 0x0108_05c4);
        let mut node = e.mem.u32(self.stats.addr().wrapping_add(4));
        while node != 0 {
            let stat = node_item(e, node);
            if stat != 0 {
                let size = e.mem.u32(stat);
                let text = e.mem.u32(stat.wrapping_add(4));
                e.call(
                    FORMAT,
                    &args![self.line, LINE_BYTES, 0x0108_0254u32, size, text],
                );
                self.emit(e, self.line);
                let sum = e.mem.u32(self.total + 4).wrapping_add(size);
                e.mem.set_u32(self.total + 4, sum);
            }
            node = node_next(e, node);
        }
        let t = Totals::read(e, self.total);
        e.call(
            FORMAT,
            &args![
                self.line,
                LINE_BYTES,
                0x0108_0570u32,
                t.count,
                t.bytes,
                u32::from(t.minimum),
                u32::from(t.maximum),
                t.average()
            ],
        );
        self.emit(e, self.line);
    }
}

// Typed from 00855ba0
pub fn print_stats(e: &mut Engine, stats: Ptr, path: Ptr) {
    temporary(e, 0x570, |e, frame| {
        let base = frame.addr();
        let report = Report {
            stats,
            game: e.global(0x011d_e45c),
            file: frame.byte_add(0x108),
            total: base + 0x128,
            line: base + 0x138,
            changes: base + 0x340,
            title: base + 0x538,
            group: base + 0x548,
        };
        path_copy(e, frame, path);
        path_append(e, frame, Ptr::new(0x0103_9788));
        if exists(e, frame) {
            typed_call!(
                archives::FAMILY,
                0x00af_f0b0,
                archives::search_paths::system_file_delete(e, frame)
            );
        }
        engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0900, crate::archives::file_cache::construct_system_file(e, crate::word_as(report.file), crate::word_as(frame), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(0u32)); words report.file, frame, 1u32, 2u32, 0u32);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, report.file)) == 0 {
            report.contents(e, frame.byte_add(0x558));
        }
        engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0950, crate::archives::file_cache::close_system_file(e, crate::word_as(report.file)); words report.file);
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_5ba0, print_stats(Ptr, Ptr))]
}
