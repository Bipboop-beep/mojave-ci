//! `NiShaderConstantMap` (`gamebryo-033`, 15 functions):
//! SDM constant-table initialization, table-entry construction/assignment, key parsing,
//! predefined/object mapping lookups, dynamic effect selection, and base entry stubs.

use super::helpers::{empty_fixed_string, name_add_ref, name_release, INTERLOCKED_INCREMENT};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const FIRST_TABLE: u32 = 0x011f_6024;
const FIRST_TABLE_COUNT: u32 = 0x011f_6028;
const SECOND_TABLE: u32 = 0x011f_602c;
const SECOND_TABLE_COUNT: u32 = 0x011f_6030;

const FIRST_TABLE_LEN: u32 = 0x88;
const SECOND_TABLE_LEN: u32 = 0x19;
const ENTRY_SIZE: u32 = 8;

/// Overridable `MemoryManager` singleton and allocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

const ENTRY_CONSTRUCTOR: u32 = 0x00a9_bdf0;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const UNDERSCORE_DELIM: u32 = 0x0106_3a04;
const PARSE_BUFFER_LEN: u32 = 0x104;
const ADD_ENTRY_RESULT: u32 = 0x30;

const EFFECT_ON: u32 = 0x9c;
const EFFECT_TYPE: u32 = 0x9d;

const INLINE_ENTRIES: [(u32, u32); 20] = [
    (0x0104_8858, 0),
    (0x010a_2074, 1),
    (0x010a_2068, 1),
    (0x010a_2060, 2),
    (0x010a_2050, 2),
    (0x010a_2048, 3),
    (0x010a_2040, 4),
    (0x0108_2c9c, 5),
    (0x010a_2034, 6),
    (0x010a_2028, 7),
    (0x010a_2018, 8),
    (0x010a_200c, 9),
    (0x010a_1ffc, 9),
    (0x010a_1ff0, 10),
    (0x010a_1fdc, 10),
    (0x010a_1fcc, 11),
    (0x010a_1fb8, 11),
    (0x010a_1fa4, 12),
    (0x010a_1f8c, 12),
    (0x010a_1f7c, 13),
];

const PAIR_ENTRIES: [(u32, u32); 116] = [
    (0x010a_1f68, 13),
    (0x010a_1f54, 14),
    (0x010a_1f3c, 14),
    (0x010a_1f2c, 15),
    (0x010a_1f18, 16),
    (0x010a_1f08, 17),
    (0x010a_1ef4, 18),
    (0x010a_1ee0, 19),
    (0x010a_1ec8, 20),
    (0x010a_1eb4, 21),
    (0x010a_1e9c, 21),
    (0x010a_1e84, 22),
    (0x010a_1e68, 22),
    (0x010a_1e50, 23),
    (0x010a_1e30, 23),
    (0x010a_1e14, 24),
    (0x010a_1df4, 24),
    (0x010a_1de4, 25),
    (0x010a_1dd0, 26),
    (0x010a_1db8, 27),
    (0x010a_1d9c, 28),
    (0x010a_1d88, 29),
    (0x010a_1d70, 29),
    (0x010a_1d58, 30),
    (0x010a_1d3c, 30),
    (0x010a_1d20, 31),
    (0x010a_1cfc, 31),
    (0x010a_1cdc, 32),
    (0x010a_1cb8, 32),
    (0x010a_1cac, 33),
    (0x010a_1ca0, 34),
    (0x010a_1c90, 35),
    (0x010a_1c80, 36),
    (0x010a_1c6c, 37),
    (0x010a_1c58, 38),
    (0x010a_1c3c, 39),
    (0x010a_1c1c, 40),
    (0x010a_1c08, 41),
    (0x010a_1bf4, 42),
    (0x010a_1bd8, 43),
    (0x010a_1bb8, 44),
    (0x010a_1ba4, 45),
    (0x010a_1b8c, 46),
    (0x010a_1b70, 47),
    (0x010a_1b50, 48),
    (0x010a_1b3c, 49),
    (0x010a_1b24, 50),
    (0x010a_1b08, 51),
    (0x010a_1ae8, 52),
    (0x010a_1ad4, 53),
    (0x010a_1ac0, 54),
    (0x010a_1aa4, 55),
    (0x010a_1a84, 56),
    (0x010a_1a70, 57),
    (0x010a_1a5c, 58),
    (0x010a_1a40, 59),
    (0x010a_1a20, 60),
    (0x010a_1a0c, 61),
    (0x010a_19f4, 62),
    (0x010a_19d8, 63),
    (0x010a_19b8, 64),
    (0x010a_19a4, 65),
    (0x010a_198c, 66),
    (0x010a_1970, 67),
    (0x010a_1950, 68),
    (0x010a_1944, 69),
    (0x010a_1938, 70),
    (0x010a_192c, 71),
    (0x010a_1920, 72),
    (0x010a_1910, 73),
    (0x0109_8dbc, 73),
    (0x010a_1900, 74),
    (0x0109_8dc4, 74),
    (0x010a_18ec, 75),
    (0x010a_18e0, 75),
    (0x010a_18cc, 76),
    (0x010a_18bc, 77),
    (0x010a_18ac, 77),
    (0x010a_18a4, 78),
    (0x010a_189c, 79),
    (0x010a_1890, 80),
    (0x010a_1884, 81),
    (0x010a_187c, 82),
    (0x010a_1870, 83),
    (0x010a_1864, 84),
    (0x010a_1858, 85),
    (0x010a_1844, 86),
    (0x010a_1834, 87),
    (0x010a_181c, 92),
    (0x010a_1804, 93),
    (0x010a_17e4, 94),
    (0x010a_17c0, 95),
    (0x010a_17ac, 88),
    (0x010a_1794, 89),
    (0x010a_1778, 90),
    (0x010a_1758, 91),
    (0x010a_174c, 96),
    (0x010a_173c, 97),
    (0x010a_1728, 98),
    (0x010a_1710, 99),
    (0x010a_1704, 100),
    (0x010a_16f8, 101),
    (0x010a_16ec, 102),
    (0x010a_16e0, 103),
    (0x010a_16cc, 104),
    (0x010a_16bc, 105),
    (0x010a_16b0, 106),
    (0x010a_16a4, 107),
    (0x010a_1694, 108),
    (0x010a_1684, 109),
    (0x010a_1678, 110),
    (0x010a_166c, 111),
    (0x010a_165c, 111),
    (0x010a_164c, 111),
    (0x010a_163c, 114),
    (0x010a_162c, 115),
];

const SECOND_PAIR_STRINGS: [u32; 12] = [
    0x010a_1624,
    0x010a_1614,
    0x010a_1604,
    0x010a_15f0,
    0x0109_8dc4,
    0x0109_8dbc,
    0x010a_18e0,
    0x010a_15e0,
    0x010a_15d0,
    0x010a_15c0,
    0x010a_15b0,
    0x010a_15a0,
];

const SECOND_CONSTRUCTED_STRINGS: [u32; 12] = [
    0x010a_1590,
    0x010a_1580,
    0x010a_1574,
    0x010a_155c,
    0x010a_1544,
    0x010a_1528,
    0x010a_150c,
    0x010a_14f8,
    0x010a_14e4,
    0x010a_14d8,
    0x010a_14bc,
    0x010a_14a0,
];

fn set_entry_inline(e: &mut Engine, slot: u32, string: u32, value: u32) {
    let result = e.call(GET_FIXED_STRING, &args![string]).u32();
    let mut local = empty_fixed_string(e);
    if local != result {
        e.call(INTERLOCKED_INCREMENT, &args![result.wrapping_sub(8)]);
        name_release(e, local);
        local = result;
    }
    e.mem.set_u32(slot, value);
    if e.mem.u32(slot + 4) != local {
        name_add_ref(e, local);
        let old = e.mem.u32(slot + 4);
        name_release(e, old);
        e.mem.set_u32(slot + 4, local);
    }
    name_release(e, local);
    name_release(e, result);
}

fn set_entry_pair(e: &mut Engine, slot: u32, string: u32, value: u32) {
    let name = e.call(GET_FIXED_STRING, &args![string]).u32();
    e.with_stack(0x0c, |e, locals| {
        e.mem.set_u32(locals.addr(), name);
        let entry = locals.addr() + 4;
        let made = typed_call!(
            super::FAMILY,
            0x00a9_bda0,
            entry_construct_from_name(e, Ptr::new(entry), value, locals)
        );
        typed_call!(
            super::FAMILY,
            0x00a9_be30,
            entry_assign(e, Ptr::new(slot), made)
        );
        let entry_handle = e.mem.u32(entry + 4);
        name_release(e, entry_handle);
        name_release(e, name);
    });
}

fn set_entry_constructed(e: &mut Engine, slot: u32, string: u32, value: u32) {
    e.with_stack(0x0c, |e, locals| {
        let text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(e, locals, string)
        );
        let entry = locals.addr() + 4;
        let made = typed_call!(
            super::FAMILY,
            0x00a9_bda0,
            entry_construct_from_name(e, Ptr::new(entry), value, text)
        );
        typed_call!(
            super::FAMILY,
            0x00a9_be30,
            entry_assign(e, Ptr::new(slot), made)
        );
        let entry_handle = e.mem.u32(entry + 4);
        name_release(e, entry_handle);
        let local_handle = e.mem.u32(locals.addr());
        name_release(e, local_handle);
    });
}

fn allocate_table(e: &mut Engine, count_slot: u32, table_slot: u32, count: u32) -> u32 {
    e.mem.set_u32(count_slot, count);
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, count * ENTRY_SIZE + 4],
        )
        .u32();
    let table = if block == 0 {
        0
    } else {
        e.mem.set_u32(block, count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                block.wrapping_add(4),
                ENTRY_SIZE,
                i32::from_ne_bytes(count.to_ne_bytes()),
                ENTRY_CONSTRUCTOR
            )
        );
        block.wrapping_add(4)
    };
    e.mem.set_u32(table_slot, table);
    table
}

fn nth_effect_on(e: &Engine, list: u32, index: u32) -> u32 {
    let mut node = list;
    let mut seen = 0u32;
    while node != 0 {
        let effect = e.mem.u32(node + 4);
        node = e.mem.u32(node);
        if effect != 0 && e.mem.u8(effect + EFFECT_ON) != 0 {
            let at = seen;
            seen += 1;
            if at == index {
                return effect;
            }
        }
    }
    0
}

fn effect_if_on(e: &Engine, effect: u32) -> u32 {
    if effect == 0 || e.mem.u8(effect + EFFECT_ON) == 0 {
        0
    } else {
        effect
    }
}

// Typed from 00a9bbf0
pub fn look_up_predefined_mapping_type(_e: &mut Engine, mapping: u32, object_type: u32) -> u32 {
    match mapping {
        1..=24 | 37..=68 | 88..=95 => u32::from(object_type != 3) + 8,
        25..=32 | 34 | 36 | 96..=99 => 9,
        33 | 35 => 8,
        69..=87 | 100..=103 => 7,
        104 | 106..=115 => 5,
        105 => 4,
        _ => 0,
    }
}

// Typed from 00a9bcd0
pub fn look_up_object_mapping_type(e: &mut Engine, mapping: u32, count: Ptr, size: Ptr) -> u32 {
    e.mem.set_u32(count.addr(), 1);
    e.mem.set_u32(size.addr(), 4);
    match mapping {
        1 | 22 => {
            e.mem.set_u32(size.addr(), 1);
            4
        }
        2..=11 | 14 | 15 | 18..=21 => 7,
        12 | 13 | 23 | 24 => {
            e.mem.set_u32(count.addr(), 4);
            e.mem.set_u32(size.addr(), 0x10);
            9
        }
        16 | 17 => {
            e.mem.set_u32(count.addr(), 3);
            e.mem.set_u32(size.addr(), 0x0c);
            8
        }
        _ => 0,
    }
}

// Typed from 00a9bd60
pub fn add_predefined_entry(
    _e: &mut Engine,
    _this: Ptr,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
) -> u32 {
    ADD_ENTRY_RESULT
}

// Typed from 00a9bd70
#[allow(clippy::too_many_arguments)]
pub fn add_entry(
    _e: &mut Engine,
    _this: Ptr,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
    _a6: u32,
    _a7: u32,
    _a8: u32,
    _a9: u32,
    _a10: u32,
) -> u32 {
    ADD_ENTRY_RESULT
}

// Typed from 00a9bd80
#[allow(clippy::too_many_arguments)]
pub fn add_operator_entry(
    _e: &mut Engine,
    _this: Ptr,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
    _a6: u32,
) -> u32 {
    ADD_ENTRY_RESULT
}

// Typed from 00a9bd90
pub fn add_object_entry(
    _e: &mut Engine,
    _this: Ptr,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
) -> u32 {
    ADD_ENTRY_RESULT
}

// Typed from 00a9bda0
pub fn entry_construct_from_name(e: &mut Engine, this: Ptr, value: u32, name: Ptr) -> Ptr {
    let empty = empty_fixed_string(e);
    e.mem.set_u32(this.addr() + 4, empty);
    e.mem.set_u32(this.addr(), value);
    let handle = e.mem.u32(name.addr());
    if e.mem.u32(this.addr() + 4) != handle {
        name_add_ref(e, handle);
        let current = e.mem.u32(this.addr() + 4);
        name_release(e, current);
        e.mem.set_u32(this.addr() + 4, handle);
    }
    this
}

// Typed from 00a9bdf0
pub fn entry_construct_default(e: &mut Engine, this: Ptr) -> Ptr {
    let empty = empty_fixed_string(e);
    e.mem.set_u32(this.addr() + 4, empty);
    e.mem.set_u32(this.addr(), 0);
    let old = e.mem.u32(this.addr() + 4);
    if old != 0 {
        let handle = e.call(GET_FIXED_STRING, &args![0u32]).u32();
        e.mem.set_u32(this.addr() + 4, handle);
        name_release(e, old);
    }
    this
}

// Typed from 00a9be30
pub fn entry_assign(e: &mut Engine, this: Ptr, entry: Ptr) -> Ptr {
    let value = e.mem.u32(entry.addr());
    e.mem.set_u32(this.addr(), value);
    let handle = e.mem.u32(entry.addr() + 4);
    if e.mem.u32(this.addr() + 4) != handle {
        name_add_ref(e, handle);
        let current = e.mem.u32(this.addr() + 4);
        name_release(e, current);
        e.mem.set_u32(this.addr() + 4, handle);
    }
    this
}

// Typed from 00a9bee0
pub fn parse_key_name(e: &mut Engine, key: u32, buffer: u32, size: u32, index: Ptr) -> bool {
    if size.wrapping_add(1) < PARSE_BUFFER_LEN {
        return false;
    }
    e.with_stack(PARSE_BUFFER_LEN + 4, |e, locals| {
        let context = locals.addr();
        let copy = context + 4;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, Ptr::new(copy), PARSE_BUFFER_LEN, Ptr::new(key))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, Ptr::new(buffer), PARSE_BUFFER_LEN, Ptr::new(key))
        );
        let underscore = typed_call!(
            crate::crt::FAMILY,
            0x00ec_7690,
            crate::crt::string::strchr(e, copy, u32::from(b'_'))
        );
        if underscore == 0 {
            return;
        }
        let digit = u32::from_ne_bytes(i32::from(e.mem.i8(underscore + 1)).to_ne_bytes());
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_8860,
            crate::crt::scanf::isdigit(e, digit)
        ) == 0
        {
            return;
        }
        if e.mem.u8(underscore + 2) != 0 {
            return;
        }
        let first = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c5f8,
            crate::crt::stdio_b::strtok_s(e, Ptr::new(copy), Ptr::new(UNDERSCORE_DELIM), locals)
        );
        let second = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c5f8,
            crate::crt::stdio_b::strtok_s(e, Ptr::NULL, Ptr::new(UNDERSCORE_DELIM), locals)
        );
        if second.is_null() {
            return;
        }
        let value = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a6d3,
            crate::crt::str2::atol(e, second)
        );
        e.mem
            .set_u32(index.addr(), u32::from_ne_bytes(value.to_ne_bytes()));
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4d80,
            crate::magic::lifecycle::effectitem_query(e, Ptr::new(buffer), size, first)
        );
    });
    true
}

// Typed from 00a9bfd0
pub fn look_up_predefined_mapping(e: &mut Engine, key: u32, mapping: Ptr, index: Ptr) -> bool {
    e.with_stack(PARSE_BUFFER_LEN, |e, name| {
        if !typed_call!(
            super::FAMILY,
            0x00a9_bee0,
            parse_key_name(e, key, name.addr(), PARSE_BUFFER_LEN, index)
        ) {
            return false;
        }
        let mut entry = 0u32;
        while entry < e.mem.u32(FIRST_TABLE_COUNT) {
            let table = e.mem.u32(FIRST_TABLE);
            let slot = table.wrapping_add(entry.wrapping_mul(ENTRY_SIZE));
            let entry_name = e.mem.u32(slot + 4);
            if typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, entry_name, name.addr())
            ) == 0
            {
                let number = e.mem.u32(slot);
                e.mem.set_u32(mapping.addr(), number);
                return true;
            }
            entry += 1;
        }
        false
    })
}

// Typed from 00a9c0a0
pub fn look_up_predefined_mapping_type_by_key(e: &mut Engine, key: u32) -> u32 {
    e.with_stack(8, |e, locals| {
        let (mapping, index) = (locals.addr(), locals.addr() + 4);
        if !typed_call!(
            super::FAMILY,
            0x00a9_bfd0,
            look_up_predefined_mapping(e, key, Ptr::new(mapping), Ptr::new(index))
        ) {
            return 0;
        }
        let found = e.mem.u32(mapping);
        if found == 0 {
            return 0;
        }
        let object_type = e.mem.u32(index);
        typed_call!(
            super::FAMILY,
            0x00a9_bbf0,
            look_up_predefined_mapping_type(e, found, object_type)
        )
    })
}

// Typed from 00a9c0e0
pub fn look_up_object_mapping(e: &mut Engine, name: u32, mapping: Ptr) -> bool {
    let mut entry = 0u32;
    while entry < e.mem.u32(SECOND_TABLE_COUNT) {
        let slot = e
            .mem
            .u32(SECOND_TABLE)
            .wrapping_add(entry.wrapping_mul(ENTRY_SIZE));
        let entry_name = e.mem.u32(slot + 4);
        if typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, entry_name, name)
        ) == 0
        {
            let number = e.mem.u32(slot);
            e.mem.set_u32(mapping.addr(), number);
            return true;
        }
        entry += 1;
    }
    false
}

// Typed from 00a9c130
pub fn get_dynamic_effect_for_object(
    e: &mut Engine,
    state: Ptr,
    object_type: u32,
    index: u32,
) -> Ptr {
    let state = state.addr();
    if state == 0 {
        return Ptr::NULL;
    }
    let found = match object_type {
        1..=4 => {
            let mut node = e.mem.u32(state + 0x0c);
            if node == 0 {
                return Ptr::NULL;
            }
            let mut seen = 0u32;
            let mut effect = e.mem.u32(node + 4);
            node = e.mem.u32(node);
            loop {
                let kind = u32::from(e.mem.u8(effect.wrapping_add(EFFECT_TYPE)));
                let on = e.mem.u8(effect.wrapping_add(EFFECT_ON));
                let above = kind > object_type && object_type == 1;
                if (kind == object_type) != above && on != 0 {
                    let at = seen;
                    seen += 1;
                    if at == index {
                        break effect;
                    }
                }
                if node == 0 {
                    break 0;
                }
                effect = e.mem.u32(node + 4);
                node = e.mem.u32(node);
            }
        }
        5 => effect_if_on(e, e.mem.u32(state + 0x18)),
        6 => nth_effect_on(e, e.mem.u32(state + 0x14), index),
        7 => nth_effect_on(e, e.mem.u32(state + 0x10), index),
        8 => effect_if_on(e, e.mem.u32(state + 0x1c)),
        _ => 0,
    };
    Ptr::new(found)
}

// Typed from 00a9c2a0
pub fn sdm_init(e: &mut Engine) {
    let first = allocate_table(e, FIRST_TABLE_COUNT, FIRST_TABLE, FIRST_TABLE_LEN);
    let (string, value) = INLINE_ENTRIES[0];
    set_entry_inline(e, first, string, value);
    for (index, (string, value)) in INLINE_ENTRIES.into_iter().enumerate().skip(1) {
        let slot = e.mem.u32(FIRST_TABLE) + ENTRY_SIZE * u32::try_from(index).unwrap_or(0);
        set_entry_inline(e, slot, string, value);
    }
    let base_idx = u32::try_from(INLINE_ENTRIES.len()).unwrap_or(0);
    for (index, (string, value)) in PAIR_ENTRIES.into_iter().enumerate() {
        let slot =
            e.mem.u32(FIRST_TABLE) + ENTRY_SIZE * (base_idx + u32::try_from(index).unwrap_or(0));
        set_entry_pair(e, slot, string, value);
    }
    let second = allocate_table(e, SECOND_TABLE_COUNT, SECOND_TABLE, SECOND_TABLE_LEN);
    set_entry_pair(e, second, 0x0104_8858, 0);
    for (index, string) in SECOND_PAIR_STRINGS.into_iter().enumerate() {
        let number = u32::try_from(index).unwrap_or(0) + 1;
        let slot = e.mem.u32(SECOND_TABLE) + ENTRY_SIZE * number;
        set_entry_pair(e, slot, string, number);
    }
    let second_base = u32::try_from(SECOND_PAIR_STRINGS.len()).unwrap_or(0) + 1;
    for (index, string) in SECOND_CONSTRUCTED_STRINGS.into_iter().enumerate() {
        let number = second_base + u32::try_from(index).unwrap_or(0);
        let slot = e.mem.u32(SECOND_TABLE) + ENTRY_SIZE * number;
        set_entry_constructed(e, slot, string, number);
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_bbf0, look_up_predefined_mapping_type(u32, u32) -> u32),
        entry!(0x00a9_bcd0, look_up_object_mapping_type(u32, Ptr, Ptr) -> u32),
        entry!(0x00a9_bd60, add_predefined_entry(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00a9_bd70, add_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a9_bd80, add_operator_entry(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a9_bd90, add_object_entry(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a9_bda0, entry_construct_from_name(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00a9_bdf0, entry_construct_default(Ptr) -> Ptr),
        entry!(0x00a9_be30, entry_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_bee0, parse_key_name(u32, u32, u32, Ptr) -> bool),
        entry!(0x00a9_bfd0, look_up_predefined_mapping(u32, Ptr, Ptr) -> bool),
        entry!(0x00a9_c0a0, look_up_predefined_mapping_type_by_key(u32) -> u32),
        entry!(0x00a9_c0e0, look_up_object_mapping(u32, Ptr) -> bool),
        entry!(0x00a9_c130, get_dynamic_effect_for_object(Ptr, u32, u32) -> Ptr),
        entry!(0x00a9_c2a0, sdm_init()),
    ]
}
