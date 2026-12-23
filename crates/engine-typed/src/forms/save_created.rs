//! Two passes over the created forms list, writing enchantments before their owners.
use super::{
    actor_base_data::{node_item, node_next},
    ammunition::cast_form,
    record_loaders::location_id,
    save_arrays::write_word,
    save_maps::{add_header, temporary},
    save_writer::{stats_ptr, write_bytes},
    FAMILY,
};
use crate::crt::low_half;
use crate::{dispatch, save};
use engine_core::{prelude::*, typed::leaf};
struct CreatedForms {
    game: Ptr,
    file: Ptr,
    handler: Ptr,
}
impl CreatedForms {
    fn created(&self, e: &mut Engine, enchantment: u32) -> bool {
        let id = location_id(e, enchantment);
        typed_call!(
            save::FAMILY,
            0x0046_9860,
            save::refs::is_created_id(e, self.handler, id)
        )
    }
    fn record(&self, e: &mut Engine, form: u32, list_id: Option<u32>) {
        e.vcall(form, 0x2c, &args![]);
        let size = typed_call!(
            FAMILY,
            0x0047_3080,
            super::fields::tesfile_read_save_buffer_size(e, Ptr::new(form))
        );
        let bytes = typed_call!(
            FAMILY,
            0x0047_3070,
            super::fields::tesfile_read_save_buffer(e, Ptr::new(form))
        );
        write_bytes(e, self.game, self.file, Ptr::new(bytes), size);
        let stats = stats_ptr(e, self.game);
        if !stats.is_null() {
            temporary(e, 12, |e, header| {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, header));
                let kind = typed_call!(
                    dispatch::FAMILY,
                    0x0040_1170,
                    dispatch::form_words::byte_at_4(e, Ptr::new(form))
                );
                e.mem.set_u8(header.addr() + 4, kind);
                let id = list_id.unwrap_or_else(|| location_id(e, form));
                e.mem.set_u32(header.addr(), id);
                e.mem.set_u16(header.addr() + 10, low_half(size));
                e.mem.set_u32(header.addr() + 5, 0);
                typed_call!(FAMILY, 0x0085_5a20, add_header(e, stats, header));
            });
        }
        typed_call!(
            FAMILY,
            0x0048_5b30,
            super::tesform::free_form_buffer(e, form)
        );
    }
    fn count_form(&self, e: &mut Engine, form: u32, eligible: bool) -> u32 {
        let part = cast_form(e, form, 0x0118_39b4);
        if part != 0 && node_next(e, part) == 0 {
            return 0;
        }
        let extra = part != 0 && node_next(e, part) != 0 && {
            let enchantment = node_next(e, part);
            self.created(e, enchantment)
        };
        u32::from(eligible) + u32::from(extra)
    }
    fn write_form(&self, e: &mut Engine, form: u32, id: u32) {
        let part = cast_form(e, form, 0x0118_39b4);
        if part != 0 {
            let enchantment = node_next(e, part);
            if enchantment == 0 {
                e.call(0x005b_5e40, &args![0x0108_1c60u32, id]);
                return;
            }
            if self.created(e, enchantment) {
                self.record(e, enchantment, None);
            }
        }
        self.record(e, form, Some(id));
    }
    fn walk(&self, e: &mut Engine, write: bool) -> u32 {
        let mut node = self.game.addr() + 0x2c;
        let mut count = 0;
        while node != 0 {
            let id = node_item(e, node);
            let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
            if form != 0 {
                let bound = cast_form(e, form, 0x0118_3108);
                let spell = cast_form(e, form, 0x0118_3060);
                let eligible = bound != 0 || spell != 0;
                if !write {
                    count += self.count_form(e, form, eligible);
                } else if eligible {
                    self.write_form(e, form, id);
                }
            }
            node = node_next(e, node);
        }
        count
    }
}
// Typed from 00861820
pub fn write_created(e: &mut Engine, game: Ptr, file: Ptr) {
    let forms = CreatedForms {
        game,
        file,
        handler: Ptr::new(e.global(0x011c_3f2c)),
    };
    let count = forms.walk(e, false);
    write_word(e, game, file, count);
    if count != 0 {
        forms.walk(e, true);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0086_1820, write_created(Ptr, Ptr))]
}
