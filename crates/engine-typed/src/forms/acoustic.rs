//! BGSAcousticSpace record operations. The game shares its field accessors
//! with a number of unrelated classes through identical code folding.
use super::{components, fields, operations, plugin_loading, records, tesform, FAMILY};
use crate::{ai, ai_queries, crt, interface, magic, multibound, sky, task_queue};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_9d30,load(Ptr,Ptr)->bool),
        entry!(0x0058_9f70, save(Ptr)),
        entry!(0x0058_a120, copy(Ptr, u32)),
        entry!(0x0058_a220,differs(Ptr,u32)->bool),
    ]
}

const SNAM: u32 = u32::from_le_bytes(*b"SNAM");
const WNAM: u32 = u32::from_le_bytes(*b"WNAM");
const ANAM: u32 = u32::from_le_bytes(*b"ANAM");
const INAM: u32 = u32::from_le_bytes(*b"INAM");
const RDAT: u32 = u32::from_le_bytes(*b"RDAT");
const EDID: u32 = u32::from_le_bytes(*b"EDID");
const OBND: u32 = u32::from_le_bytes(*b"OBND");

fn sound(e: &mut Engine, space: Ptr, index: usize) -> u32 {
    match index {
        0 => typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, space)),
        1 => typed_call!(
            ai::FAMILY,
            0x009e_32d0,
            ai::fields::detailedactorpathhandler_read_u32_at_38(e, space)
        ),
        2 => typed_call!(
            sky::FAMILY,
            0x0063_9b40,
            sky::precipitation::word_at_3c(e, space)
        ),
        3 => typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, space.addr())
        ),
        _ => typed_call!(
            ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, space)
        ),
    }
}

fn set_sound(e: &mut Engine, space: Ptr, index: usize, value: u32) {
    match index {
        1 => typed_call!(
            magic::FAMILY,
            0x0040_e500,
            magic::fields::spellitem_write_u32_at_38(e, space, value)
        ),
        2 => typed_call!(
            magic::FAMILY,
            0x0040_9480,
            magic::enchantment_item::set_cost_override(e, space.cast(), value)
        ),
        3 => typed_call!(
            task_queue::FAMILY,
            0x0087_ce80,
            task_queue::interface::fn_0087ce80(e, space, value)
        ),
        4 => typed_call!(
            ai::FAMILY,
            0x008d_8040,
            ai::records::low_process_set_generic_location(e, space, Ptr::new(value))
        ),
        // Additional SNAM chunks overwrite the first sound.
        _ => typed_call!(
            ai::FAMILY,
            0x008d_7dc0,
            ai::records::low_process_set_item_being_used(e, space, Ptr::new(value))
        ),
    }
}

fn region(e: &mut Engine, space: Ptr) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0067_33e0,
        multibound::getters::word_at_48(e, space)
    )
}
fn set_region(e: &mut Engine, space: Ptr, value: u32) {
    typed_call!(
        ai::FAMILY,
        0x0067_3400,
        ai::fields::low_process_set_second_generic_location(e, space, Ptr::new(value))
    );
}
fn environment(e: &mut Engine, space: Ptr) -> u32 {
    typed_call!(
        magic::FAMILY,
        0x0068_a810,
        magic::fields::bstempeffectparticle_read_u32_at_4c(e, space)
    )
}
fn set_environment(e: &mut Engine, space: Ptr, value: u32) {
    typed_call!(
        FAMILY,
        0x0058_9f50,
        records::set_bgs_acoustic_space_e_env_type(e, space, value)
    );
}
fn population(e: &mut Engine, space: Ptr) -> u32 {
    typed_call!(
        magic::FAMILY,
        0x0068_a830,
        magic::fields::bstempeffectparticle_read_u32_at_50(e, space)
    )
}
fn acoustic_space(e: &mut Engine, form: u32) -> Ptr {
    Ptr::new(typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, 0x0118_3028u32, 0x0118_4134u32, 0u32)
    ))
}

// Typed from 0058a120
pub fn copy(e: &mut Engine, space: Ptr, source: u32) {
    let other = acoustic_space(e, source);
    if other.is_null() {
        return;
    }
    let interior = e.mem.u8(other.addr() + 0x30);
    typed_call!(
        interface::FAMILY,
        0x0079_2780,
        interface::fields::lovetestermenu_write_u8_at_30(e, space, interior)
    );
    for i in 0..5 {
        let value = sound(e, other, i);
        set_sound(e, space, i, value);
    }
    let value = population(e, other);
    typed_call!(
        FAMILY,
        0x0058_e430,
        fields::write_u32_at_50(e, space, value)
    );
    let value = region(e, other);
    set_region(e, space, value);
    let value = environment(e, other);
    set_environment(e, space, value);
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, space.addr(), other.addr())
    );
}

// Typed from 0058a220
pub fn differs(e: &mut Engine, space: Ptr, form: u32) -> bool {
    let other = acoustic_space(e, form);
    other.is_null()
        || e.mem.u8(space.addr() + 0x30) != e.mem.u8(other.addr() + 0x30)
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, space.addr(), other.addr())
        ) != 0
        || (0..5).any(|i| sound(e, space, i) != sound(e, other, i))
        || population(e, space) != population(e, other)
        || region(e, space) != region(e, other)
        || environment(e, space) != environment(e, other)
}

fn write(e: &mut Engine, tag: u32, value: u32) {
    typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, tag, value));
}

// Typed from 00589f70
pub fn save(e: &mut Engine, space: Ptr) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, space.addr()));
    for index in 0..5 {
        let id = if sound(e, space, index) == 0 {
            0
        } else {
            let form = sound(e, space, index);
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
        };
        write(e, SNAM, id);
    }
    let walla = e.mem.u32(space.addr() + 0x50);
    write(e, WNAM, walla);
    if region(e, space) != 0 {
        let form = region(e, space);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        write(e, RDAT, id);
    }
    let env = environment(e, space);
    write(e, ANAM, env);
    let interior = e.mem.u8(space.addr() + 0x30) != 0;
    write(e, INAM, u32::from(interior));
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, space.addr()));
}

fn read_word(e: &mut Engine, file: Ptr, out: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, out)
    );
    e.mem.u32(out.addr())
}

// Typed from 00589d30
pub fn load(e: &mut Engine, space: Ptr, file: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, space.addr(), file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, space.addr(), false)
    );
    e.with_stack(8, |e, word| {
        let mut sounds = 0u32;
        loop {
            let tag = typed_call!(
                FAMILY,
                0x0047_26b0,
                operations::tes_file_get_tes_chunk(e, file)
            );
            match tag {
                0 => break,
                EDID => {
                    let size = typed_call!(
                        FAMILY,
                        0x0040_1660,
                        records::get_tes_file_m_actual_chunk_size(e, file)
                    );
                    e.with_stack(size, |e, name| {
                        typed_call!(
                            FAMILY,
                            0x0047_2890,
                            plugin_loading::read_sized_chunk(e, file.cast(), name, 0x200u32)
                        );
                        e.vcall(space.addr(), 0x134, &args![name]);
                    });
                }
                OBND => {
                    e.vcall(space.addr(), 0xe0, &args![file]);
                }
                INAM => {
                    let flag = read_word(e, file, word.byte_add(4));
                    e.mem.set_u8(space.addr() + 0x30, u8::from(flag != 0));
                }
                WNAM => {
                    typed_call!(
                        FAMILY,
                        0x0047_27f0,
                        operations::tes_file_get_chunk_data(e, file, space.byte_add(0x50))
                    );
                }
                ANAM | SNAM | RDAT => {
                    // ANAM retains the previous bytes on a short read.
                    if tag != ANAM {
                        e.mem.set_u32(word.addr(), 0);
                    }
                    let value = read_word(e, file, word);
                    match tag {
                        ANAM => set_environment(e, space, value),
                        RDAT => set_region(e, space, value),
                        _ => {
                            set_sound(e, space, sounds as usize, value);
                            sounds = sounds.wrapping_add(1);
                        }
                    }
                }
                _ => {}
            }
            if !typed_call!(
                FAMILY,
                0x0047_26f0,
                components::tes_file_next_chunk(e, file)
            ) {
                break;
            }
        }
    });
    true
}
