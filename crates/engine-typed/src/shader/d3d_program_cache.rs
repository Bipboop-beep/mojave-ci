//! `NiD3DGPUProgramCache`, `NiGPUProgramDesc`, and their resource/string/map containers
//! (`gamebryo-051`, 17 functions; `00e7cd40` is outside scope and excluded).

use crate::nimain::helpers::{
    add_ref, assign_fixed_string, binary_stream_io_one, empty_fixed_string, name_release, ni_alloc,
    ni_free, ni_new, ni_sized_delete, release_ref, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
    NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use crate::nimain::string::cstr_len;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const PROGRAM_DESC_VTABLE: u32 = 0x010f_0134;
const PROGRAM_CACHE_VTABLE: u32 = 0x010f_0094;
const PLATFORM_CODE_ID: u32 = 0x010f_0054;
const GPU_PROGRAM_CACHE_RTTI: u32 = 0x0127_0920;
const PROGRAM_CACHE_SIZE: u32 = 0x48;
const PROGRAM_DESC_SIZE: u32 = 0x18;

const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const INSERT_VERTEX_SHADER: u32 = 0x00e9_37f0;
const INSERT_PIXEL_SHADER: u32 = 0x00e9_3820;

const RENDERER_GLOBAL: u32 = 0x0126_fa3c;
const VERTEX_TYPE_NAME: u32 = 0x0126_fa48;
const PIXEL_TYPE_NAME: u32 = 0x0126_fa40;
const SHADER_TEXT_LITERAL: u32 = 0x0105_c2b0;
const FILE_NAME_FORMAT: u32 = 0x010f_0080;
const FILE_NAME_SUFFIX: u32 = 0x010f_005c;
const VERTEX_NAME_FORMAT: u32 = 0x010f_015c;
const PIXEL_NAME_FORMAT: u32 = 0x010f_013c;
const SOURCE_FORMAT: u32 = 0x010f_014c;

const PROFILE_VS_1_1: u32 = 0x010a_93ec;
const PROFILE_VS_2_0: u32 = 0x010a_93e4;
const PROFILE_VS_2_A: u32 = 0x010f_0078;
const PROFILE_VS_3_0: u32 = 0x010a_93dc;
const PROFILE_PS_1_1: u32 = 0x010f_0070;
const PROFILE_PS_1_3: u32 = 0x010f_0068;
const PROFILE_PS_1_4: u32 = 0x010a_93d4;
const PROFILE_PS_2_0: u32 = 0x010f_0060;
const PROFILE_PS_2_A: u32 = 0x010a_93cc;
const PROFILE_PS_2_B: u32 = 0x010a_93c4;
const PROFILE_PS_2_X: u32 = 0x010a_93bc;
const PROFILE_PS_3_0: u32 = 0x010a_93b4;

const PATH_BUFFER_SIZE: u32 = 0x104;
const TYPE_BUFFER_SIZE: u32 = 0x100;
const FILE_WRITE_MODE: u32 = 1;
const FILE_BUFFER_SIZE: u32 = 0x8000;
const SOURCE_HEADER_RESERVE: u32 = 0x208;

/// Assigns `NiPointer<T>` at `slot` from `source`, re-reading `source` after releasing `old`.
fn assign_ref_from_slot(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old == e.mem.u32(source) {
        return;
    }
    if old != 0 {
        release_ref(e, old);
    }
    let object = e.mem.u32(source);
    e.mem.set_u32(slot, object);
    if object != 0 {
        add_ref(e, object);
    }
}

#[derive(Clone, Copy)]
enum ProfileAdd {
    Created,
    Constructed,
    Destructed,
}

fn add_profiles(e: &mut Engine, this: Ptr, names: &[u32], how: ProfileAdd) {
    let array = Ptr::new(this.addr().wrapping_add(0x28));
    for name in names {
        e.with_stack(4, |e, local| match how {
            ProfileAdd::Created => {
                let text = e.call(FIXED_STRING_FROM_TEXT, &args![*name]).u32();
                e.mem.set_u32(local.addr(), text);
                typed_call!(
                    super::FAMILY,
                    0x00e8_e330,
                    string_set_add(e, array, local.addr())
                );
                name_release(e, text);
            }
            ProfileAdd::Constructed => {
                let at = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(e, local, *name)
                )
                .addr();
                typed_call!(super::FAMILY, 0x00e8_e330, string_set_add(e, array, at));
                let text = e.mem.u32(local.addr());
                name_release(e, text);
            }
            ProfileAdd::Destructed => {
                let at = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(e, local, *name)
                )
                .addr();
                typed_call!(super::FAMILY, 0x00e8_e330, string_set_add(e, array, at));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(e, local)
                );
            }
        });
    }
}

fn is_profile(e: &mut Engine, profile: u32, literal: u32) -> bool {
    if profile == literal {
        return true;
    }
    if profile == 0 {
        return false;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, profile, literal)
    ) == 0
}

fn profile_equals(e: &mut Engine, this: Ptr, literal: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_af90,
        crate::forms::methods::ni_fixed_string_equals_no_case(
            e,
            Ptr::new(this.addr().wrapping_add(0x24)),
            literal,
        )
    )
}

// Typed from 00e8dd60
pub fn get_platform_specific_code_id(_e: &mut Engine, _this: Ptr) -> u32 {
    PLATFORM_CODE_ID
}

// Typed from 00e8dd70
pub fn save_debug_hlsl_file(e: &mut Engine, this: Ptr, name: u32, text: u32) -> bool {
    let writes_debug = typed_call!(
        crate::nimain::FAMILY,
        0x00ee_8d20,
        crate::nimain::gpu_program_cache::ensure_working_directory(e, this)
    );
    if !writes_debug {
        return false;
    }
    e.with_stack(0x108, |e, locals| {
        let element = locals.addr();
        let directory = element + 4;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                Ptr::new(directory),
                PATH_BUFFER_SIZE,
                Ptr::new(name)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2a00,
            crate::crt::ni_path::standardize(e, Ptr::new(directory))
        );
        let find_last = |e: &mut Engine, ch: u8| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6e30,
                crate::crt::unplaced_b_g5::strrchr(e, Ptr::new(directory), u32::from(ch))
            )
            .addr()
        };
        let mut cut = find_last(e, b'/');
        if cut == 0 {
            cut = find_last(e, b'\\');
        }
        if cut != 0 {
            e.mem.set_u8(cut, 0);
        }
        let valid = typed_call!(
            crate::nimain::FAMILY,
            0x00aa_1ab0,
            crate::nimain::gpu_program_cache::validate_directory(e, Ptr::new(directory))
        );
        if !valid
            && !typed_call!(
                super::FAMILY,
                0x00aa_1bb0,
                super::d3d_renderer_misc::create_directory_recursive(e, directory)
            )
        {
            return false;
        }
        let file = typed_call!(
            crate::crt::FAMILY,
            0x00aa_1a20,
            crate::crt::ni_file::get_file(e, name, FILE_WRITE_MODE, FILE_BUFFER_SIZE)
        );
        if file == 0 {
            return false;
        }
        let length = cstr_len(e, text);
        binary_stream_io_one(e, file, true, text, length, element, 1);
        e.vcall(file, 0, &args![1u32]);
        true
    })
}

// Typed from 00e8de70
pub fn resource_set_remove_all(e: &mut Engine, this: Ptr) {
    let set = this.addr();
    let mut index = 0u32;
    while index < e.mem.u32(set.wrapping_add(4)) {
        let slot = e.mem.u32(set).wrapping_add(index.wrapping_mul(4));
        let object = e.mem.u32(slot);
        if object != 0 {
            release_ref(e, object);
            e.mem.set_u32(slot, 0);
        }
        index = index.wrapping_add(1);
    }
    e.mem.set_u32(set.wrapping_add(8), 0);
}

// Typed from 00e8ded0
pub fn program_map_set_value(e: &mut Engine, _this: Ptr, item: u32, key: u32, value: u32) {
    let text = e.mem.u32(key);
    assign_fixed_string(e, item.wrapping_add(4), text);
    let old = e.mem.u32(item.wrapping_add(8));
    if old != value {
        if old != 0 {
            release_ref(e, old);
        }
        e.mem.set_u32(item.wrapping_add(8), value);
        if value == 0 {
            return;
        }
        add_ref(e, value);
    }
    if value != 0 {
        release_ref(e, value);
    }
}

// Typed from 00e8df70
pub fn save_gpu_program(e: &mut Engine, _this: Ptr, file: u32, program: u32) -> bool {
    if program == 0 {
        return false;
    }
    let name_slot = e.vcall(program, 8, &args![]).u32();
    let name = e.mem.u32(name_slot);
    typed_call!(
        crate::nimain::FAMILY,
        0x00ee_9230,
        crate::nimain::gpu_program_cache::save_string(e, Ptr::new(file), Ptr::new(name))
    );
    let size = e.vcall(program, 0x60, &args![]).u32();
    let code = e.vcall(program, 0x64, &args![]).u32();
    e.with_stack(8, |e, slots| {
        let element = slots.addr();
        let size_slot = element + 4;
        e.mem.set_u32(size_slot, size);
        binary_stream_io_one(e, file, true, size_slot, 4, element, 4);
        let size = e.mem.u32(size_slot);
        binary_stream_io_one(e, file, true, code, size, element, 1);
    });
    true
}

// Typed from 00e8e000
pub fn load_gpu_program(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    name: u32,
    output: u32,
    skip: u8,
) -> bool {
    e.mem.set_u32(output, 0);
    e.with_stack(0x110, |e, locals| {
        let size_slot = locals.addr();
        let buffer_slot = size_slot + 4;
        let element = size_slot + 8;
        let kind = size_slot + 0x10;
        e.mem.set_u32(size_slot, 0);
        typed_call!(
            crate::nimain::FAMILY,
            0x00ee_92d0,
            crate::nimain::gpu_program_cache::load_string(
                e,
                Ptr::new(file),
                Ptr::new(kind),
                TYPE_BUFFER_SIZE,
            )
        );
        let vertex_name = e.global::<u32>(VERTEX_TYPE_NAME);
        let vertex = if typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, kind, vertex_name)
        ) == 0
        {
            true
        } else {
            let pixel_name = e.global::<u32>(PIXEL_TYPE_NAME);
            if typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, kind, pixel_name)
            ) != 0
            {
                return false;
            }
            false
        };
        binary_stream_io_one(e, file, false, size_slot, 4, element, 4);
        let size = e.mem.u32(size_slot);
        if skip != 0 {
            e.vcall(file, 8, &args![size]);
            return true;
        }
        e.mem.set_u32(buffer_slot, 0);
        let hr = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e3a,
            crate::dispatch::forward::forward_72(e, size, Ptr::new(buffer_slot))
        );
        if hr < 0 {
            return false;
        }
        let buffer = e.mem.u32(buffer_slot);
        let size = e.mem.u32(size_slot);
        let data = e.vcall(buffer, 0xc, &args![]).u32();
        binary_stream_io_one(e, file, false, data, size, element, 1);
        let renderer = e.global::<u32>(RENDERER_GLOBAL);
        let extra_slot = e.vcall(this.addr(), 0x54, &args![]).u32();
        let extra = e.mem.u32(extra_slot);
        let text = e.mem.u32(name);
        let buffer = e.mem.u32(buffer_slot);
        let size = e.mem.u32(size_slot);
        let shader = if vertex {
            e.vcall(
                renderer,
                0x24,
                &args![
                    buffer,
                    size,
                    text,
                    SHADER_TEXT_LITERAL,
                    extra,
                    0u32,
                    0u32,
                    0u32,
                    0u32
                ],
            )
            .u32()
        } else {
            e.vcall(
                renderer,
                0x28,
                &args![buffer, size, text, SHADER_TEXT_LITERAL, extra, 0u32],
            )
            .u32()
        };
        e.mem.set_u32(output, shader);
        if shader != 0 {
            let factory = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e9_2eb0,
                crate::shader::program_factory::get_instance(e)
            ))
            .u32();
            let insert = if vertex {
                INSERT_VERTEX_SHADER
            } else {
                INSERT_PIXEL_SHADER
            };
            e.call(insert, &args![factory, shader]);
        }
        let buffer = e.mem.u32(buffer_slot);
        e.vcall(buffer, 8, &args![]);
        true
    })
}

// Typed from 00e8e1d0
pub fn program_map_set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let map = this.addr();
    let text = e.mem.u32(key);
    let bucket = text % e.mem.u32(map.wrapping_add(4));
    let table = e.mem.u32(map.wrapping_add(8));
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 && text != e.mem.u32(item.wrapping_add(4)) {
        item = e.mem.u32(item);
    }
    if item != 0 {
        if value != 0 {
            add_ref(e, value);
        }
        typed_call!(
            super::FAMILY,
            0x00e8_ded0,
            program_map_set_value(e, this, item, key, value)
        );
    } else {
        let item = e.vcall(map, 4, &args![]).u32();
        if value != 0 {
            add_ref(e, value);
        }
        typed_call!(
            super::FAMILY,
            0x00e8_ded0,
            program_map_set_value(e, this, item, key, value)
        );
        let table = e.mem.u32(map.wrapping_add(8));
        let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        e.mem.set_u32(item, head);
        let table = e.mem.u32(map.wrapping_add(8));
        e.mem
            .set_u32(table.wrapping_add(bucket.wrapping_mul(4)), item);
        let count = e.mem.u32(map.wrapping_add(0xc)).wrapping_add(1);
        e.mem.set_u32(map.wrapping_add(0xc), count);
    }
    if value != 0 {
        release_ref(e, value);
    }
}

// Typed from 00e8e290
pub fn string_set_realloc(e: &mut Engine, this: Ptr, new_max: u32) {
    let array = this.addr();
    if new_max == e.mem.u32(array.wrapping_add(4)) {
        return;
    }
    let base = if new_max != 0 {
        let base = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3ae0,
            crate::nimain::stream::new_fixed_strings(e, new_max)
        );
        let mut index = 0u32;
        while index < e.mem.u32(array.wrapping_add(8)) {
            let text = e
                .mem
                .u32(e.mem.u32(array).wrapping_add(index.wrapping_mul(4)));
            assign_fixed_string(e, base.wrapping_add(index.wrapping_mul(4)), text);
            index = index.wrapping_add(1);
        }
        base
    } else {
        0
    };
    let old = e.mem.u32(array);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_44a0,
        crate::dispatch::unplaced_b_g2::fixed_string_array_free(e, crate::word_as(old))
    );
    e.mem.set_u32(array, base);
    e.mem.set_u32(array.wrapping_add(4), new_max);
}

// Typed from 00e8e330
pub fn string_set_add(e: &mut Engine, this: Ptr, text: u32) {
    let array = this.addr();
    let alloced = e.mem.u32(array.wrapping_add(4));
    if e.mem.u32(array.wrapping_add(8)) == alloced {
        let grown = if alloced != 0 {
            alloced.wrapping_add(alloced)
        } else {
            1
        };
        typed_call!(
            super::FAMILY,
            0x00e8_e290,
            string_set_realloc(e, this, grown)
        );
    }
    let used = e.mem.u32(array.wrapping_add(8));
    let slot = e.mem.u32(array).wrapping_add(used.wrapping_mul(4));
    e.mem.set_u32(array.wrapping_add(8), used.wrapping_add(1));
    let text = e.mem.u32(text);
    assign_fixed_string(e, slot, text);
}

// Typed from 00e8e3a0
pub fn resource_set_realloc(e: &mut Engine, this: Ptr, new_max: u32) {
    let set = this.addr();
    if new_max == e.mem.u32(set + 4) {
        return;
    }
    let base = if new_max != 0 {
        let base = typed_call!(
            crate::particles::FAMILY,
            0x00c1_d790,
            crate::particles::mesh_emitter_ops::alloc_ref_array_elements(e, new_max)
        )
        .addr();
        let mut index = 0u32;
        while index < e.mem.u32(set + 8) {
            let old = e.mem.u32(set).wrapping_add(index.wrapping_mul(4));
            assign_ref_from_slot(e, base.wrapping_add(index.wrapping_mul(4)), old);
            index += 1;
        }
        base
    } else {
        0
    };
    let old = e.mem.u32(set);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(old))
    );
    e.mem.set_u32(set, base);
    e.mem.set_u32(set + 4, new_max);
}

// Typed from 00e8e450
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    directory: u32,
    kind: u32,
    profile: u32,
    path: u32,
    sixth: u32,
    flag: u8,
    eighth: u32,
    load: u8,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00ee_9bf0,
        crate::nimain::gpu_program_cache::construct(e, this, first, sixth, eighth)
    );
    e.mem.set_u32(base, PROGRAM_CACHE_VTABLE);
    let empty = empty_fixed_string(e);
    e.mem.set_u32(base + 0x44, empty);
    e.mem.set_u8(base + 0x40, flag);
    e.mem.set_u32(base + 0x3c, kind);
    let old = e.mem.u32(base + 0x44);
    if old != path {
        let text = e.call(FIXED_STRING_FROM_TEXT, &args![path]).u32();
        e.mem.set_u32(base + 0x44, text);
        name_release(e, old);
    }
    e.with_stack(0x108, |e, locals| {
        let directory_slot = locals.addr();
        let file_name = directory_slot + 4;
        let profile_text = e.mem.u32(profile);
        typed_call!(
            super::FAMILY,
            0x00a3_05b0,
            super::d3d_shader_factory::ni_sprintf_entry(e, &args![file_name, PATH_BUFFER_SIZE, FILE_NAME_FORMAT, path, profile_text, FILE_NAME_SUFFIX]);
            words file_name, PATH_BUFFER_SIZE, FILE_NAME_FORMAT, path, profile_text, FILE_NAME_SUFFIX
        );
        let old = e.mem.u32(base + 0x18);
        if old != file_name {
            let text = e.call(FIXED_STRING_FROM_TEXT, &args![file_name]).u32();
            e.mem.set_u32(base + 0x18, text);
            name_release(e, old);
        }
        let working = if directory == 0 {
            empty_fixed_string(e)
        } else {
            e.call(FIXED_STRING_FROM_TEXT, &args![directory]).u32()
        };
        e.mem.set_u32(directory_slot, working);
        typed_call!(
            crate::nimain::FAMILY,
            0x00ee_8af0,
            crate::nimain::gpu_program_cache::set_working_directory(
                e,
                this,
                Ptr::new(directory_slot),
            )
        );
        let working = e.mem.u32(directory_slot);
        name_release(e, working);
    });
    let profile_text = e.mem.u32(profile);
    assign_fixed_string(e, base + 0x24, profile_text);
    if kind == 0 {
        let current = e.mem.u32(base + 0x24);
        if is_profile(e, current, PROFILE_VS_1_1) {
            add_profiles(e, this, &[PROFILE_VS_1_1], ProfileAdd::Created);
        } else if is_profile(e, e.mem.u32(base + 0x24), PROFILE_VS_2_0) {
            add_profiles(
                e,
                this,
                &[PROFILE_VS_2_0, PROFILE_VS_1_1],
                ProfileAdd::Created,
            );
        } else if profile_equals(e, this, PROFILE_VS_2_A) {
            add_profiles(
                e,
                this,
                &[PROFILE_VS_2_A, PROFILE_VS_2_0, PROFILE_VS_1_1],
                ProfileAdd::Constructed,
            );
        } else if profile_equals(e, this, PROFILE_VS_3_0) {
            add_profiles(
                e,
                this,
                &[
                    PROFILE_VS_3_0,
                    PROFILE_VS_2_A,
                    PROFILE_VS_2_0,
                    PROFILE_VS_1_1,
                ],
                ProfileAdd::Destructed,
            );
        }
    } else if kind == 2 {
        const FROM_PS_1_4: [u32; 3] = [PROFILE_PS_1_4, PROFILE_PS_1_3, PROFILE_PS_1_1];
        let current = e.mem.u32(base + 0x24);
        if is_profile(e, current, PROFILE_PS_1_1) {
            add_profiles(e, this, &[PROFILE_PS_1_1], ProfileAdd::Created);
        } else if profile_equals(e, this, PROFILE_PS_1_3) {
            add_profiles(
                e,
                this,
                &[PROFILE_PS_1_3, PROFILE_PS_1_1],
                ProfileAdd::Constructed,
            );
        } else {
            let start: Option<&[u32]> = if profile_equals(e, this, PROFILE_PS_1_4) {
                Some(&[])
            } else if profile_equals(e, this, PROFILE_PS_2_0) {
                Some(&[PROFILE_PS_2_0])
            } else if profile_equals(e, this, PROFILE_PS_2_A) {
                Some(&[PROFILE_PS_2_A, PROFILE_PS_2_0])
            } else if profile_equals(e, this, PROFILE_PS_2_B) {
                Some(&[PROFILE_PS_2_B, PROFILE_PS_2_A, PROFILE_PS_2_0])
            } else if profile_equals(e, this, PROFILE_PS_2_X) {
                Some(&[PROFILE_PS_2_X, PROFILE_PS_2_A, PROFILE_PS_2_0])
            } else if profile_equals(e, this, PROFILE_PS_3_0) {
                Some(&[
                    PROFILE_PS_3_0,
                    PROFILE_PS_2_B,
                    PROFILE_PS_2_A,
                    PROFILE_PS_2_0,
                ])
            } else {
                None
            };
            if let Some(start) = start {
                add_profiles(e, this, start, ProfileAdd::Destructed);
                add_profiles(e, this, &FROM_PS_1_4, ProfileAdd::Destructed);
            }
        }
    }
    if load != 0 && directory != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00ee_9350,
            crate::nimain::gpu_program_cache::load(e, this)
        );
    }
    this
}

// Typed from 00e8ea10
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    GPU_PROGRAM_CACHE_RTTI
}

// Typed from 00e8ea20
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let path = e.mem.u32(this.addr().wrapping_add(0x44));
    name_release(e, path);
    typed_call!(
        crate::nimain::FAMILY,
        0x00ee_9a60,
        crate::nimain::gpu_program_cache::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), PROGRAM_CACHE_SIZE);
    }
    this
}

// Typed from 00e8ea60
pub fn resource_set_add(e: &mut Engine, this: Ptr, element: u32) {
    let set = this.addr();
    let alloced = e.mem.u32(set + 4);
    if e.mem.u32(set + 8) == alloced {
        let grown = if alloced != 0 {
            alloced.wrapping_add(alloced)
        } else {
            1
        };
        typed_call!(
            super::FAMILY,
            0x00e8_e3a0,
            resource_set_realloc(e, this, grown)
        );
    }
    let used = e.mem.u32(set + 8);
    let slot = e.mem.u32(set).wrapping_add(used.wrapping_mul(4));
    e.mem.set_u32(set + 8, used.wrapping_add(1));
    assign_ref_from_slot(e, slot, element);
}

// Typed from 00e8ead0
pub fn program_desc_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, PROGRAM_DESC_VTABLE);
    for offset in [8u32, 0xc, 0x10, 0x14] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00e8eb10
pub fn program_desc_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00e8_de70,
        resource_set_remove_all(e, Ptr::new(base + 0xc))
    );
    let array = e.mem.u32(base + 0xc);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(array))
    );
    let program = e.mem.u32(base + 8);
    if program != 0 {
        release_ref(e, program);
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, PROGRAM_DESC_SIZE);
    }
    this
}

// Typed from 00e8eb80
pub fn generate_program(e: &mut Engine, this: Ptr, name: u32, code: u32, resources: u32) -> u32 {
    let base = this.addr();
    if e.mem.u8(base + 0x3a) != 0 {
        return 0;
    }
    e.with_stack(0x110, |e, locals| {
        let key_slot = locals.addr();
        let program_slot = key_slot + 4;
        let program_name = key_slot + 0x10;
        e.mem.set_u32(program_slot, 0);
        let length = cstr_len(e, code);
        let size = length.wrapping_add(SOURCE_HEADER_RESERVE);
        let block = ni_alloc(e, size);
        let kind = e.mem.u32(base + 0x3c);
        if kind == 0 || kind == 2 {
            let target = e.vcall(base, 0x58, &args![]).u32();
            let version = e.vcall(base, 0x60, &args![]).u32();
            let target_text = e.mem.u32(target);
            let path = e.mem.u32(base + 0x44);
            let format = if kind == 0 {
                VERTEX_NAME_FORMAT
            } else {
                PIXEL_NAME_FORMAT
            };
            typed_call!(
                super::FAMILY,
                0x00a3_05b0,
                super::d3d_shader_factory::ni_sprintf_entry(e, &args![program_name, PATH_BUFFER_SIZE, format, target_text, path, name, version]);
                words program_name, PATH_BUFFER_SIZE, format, target_text, path, name, version
            );
            typed_call!(
                super::FAMILY,
                0x00a3_05b0,
                super::d3d_shader_factory::ni_sprintf_entry(e, &args![block, size, SOURCE_FORMAT, program_name, code]);
                words block, size, SOURCE_FORMAT, program_name, code
            );
            let source_length = cstr_len(e, block);
            let profile = e.mem.u32(base + 0x24);
            let program = if kind == 0 {
                engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_3850, crate::shader::program_factory::create_vertex_shader_from_buffer(e, crate::word_as(block), crate::word_as(source_length), crate::word_as(program_name), crate::word_as(program_name), crate::word_as(SHADER_TEXT_LITERAL), crate::word_as(profile), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32)); registers block, source_length, program_name, program_name, SHADER_TEXT_LITERAL, profile, 0u32, 0u32, 0u32, 1u32)
                .u32()
            } else {
                engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_38e0, crate::shader::program_factory::create_pixel_shader_from_buffer(e, crate::word_as(block), crate::word_as(source_length), crate::word_as(program_name), crate::word_as(program_name), crate::word_as(SHADER_TEXT_LITERAL), crate::word_as(profile), crate::word_as(1u32)); registers block, source_length, program_name, program_name, SHADER_TEXT_LITERAL, profile, 1u32)
                .u32()
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(program_slot),
                    Ptr::new(program),
                )
            );
        }
        if e.mem.u8(base + 0x40) != 0 {
            e.vcall(base, 0x98, &args![program_name, block]);
        }
        let mut program = e.mem.u32(program_slot);
        if program != 0 && e.vcall(base, 0x7c, &args![program, resources]).bool() {
            let desc_block = ni_new(e, PROGRAM_DESC_SIZE);
            let description = if desc_block == 0 {
                0
            } else {
                typed_call!(
                    super::FAMILY,
                    0x00e8_ead0,
                    program_desc_construct(e, Ptr::new(desc_block))
                )
                .addr()
            };
            let mut index = 0u32;
            while index < e.mem.u32(resources.wrapping_add(8)) {
                let element = e.mem.u32(resources).wrapping_add(index.wrapping_mul(4));
                typed_call!(
                    super::FAMILY,
                    0x00e8_ea60,
                    resource_set_add(e, Ptr::new(description.wrapping_add(0xc)), element)
                );
                index = index.wrapping_add(1);
            }
            let held = e.mem.u32(description.wrapping_add(8));
            let program_now = e.mem.u32(program_slot);
            if held != program_now {
                if held != 0 {
                    release_ref(e, held);
                }
                let program_now = e.mem.u32(program_slot);
                e.mem.set_u32(description.wrapping_add(8), program_now);
                add_ref(e, program_now);
            }
            let key = if name == 0 {
                empty_fixed_string(e)
            } else {
                e.call(FIXED_STRING_FROM_TEXT, &args![name]).u32()
            };
            e.mem.set_u32(key_slot, key);
            if e.mem.u8(base + 0x38) != 0 {
                e.vcall(base, 0x84, &args![description, key_slot]);
            }
            if description != 0 {
                add_ref(e, description);
            }
            typed_call!(
                super::FAMILY,
                0x00e8_e1d0,
                program_map_set_at(e, Ptr::new(base + 8), key_slot, description)
            );
            let key = e.mem.u32(key_slot);
            name_release(e, key);
            program = e.mem.u32(program_slot);
        }
        ni_free(e, block);
        if program != 0 {
            release_ref(e, program);
            program
        } else {
            typed_call!(
                super::FAMILY,
                0x00e8_de70,
                resource_set_remove_all(e, Ptr::new(resources))
            );
            0
        }
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_dd60, get_platform_specific_code_id(Ptr) -> u32),
        entry!(0x00e8_dd70, save_debug_hlsl_file(Ptr, u32, u32) -> bool),
        entry!(0x00e8_de70, resource_set_remove_all(Ptr)),
        entry!(0x00e8_ded0, program_map_set_value(Ptr, u32, u32, u32)),
        entry!(0x00e8_df70, save_gpu_program(Ptr, u32, u32) -> bool),
        entry!(0x00e8_e000, load_gpu_program(Ptr, u32, u32, u32, u8) -> bool),
        entry!(0x00e8_e1d0, program_map_set_at(Ptr, u32, u32)),
        entry!(0x00e8_e290, string_set_realloc(Ptr, u32)),
        entry!(0x00e8_e330, string_set_add(Ptr, u32)),
        entry!(0x00e8_e3a0, resource_set_realloc(Ptr, u32)),
        entry!(
            0x00e8_e450,
            construct(Ptr, u32, u32, u32, u32, u32, u32, u8, u32, u8) -> Ptr
        ),
        entry!(0x00e8_ea10, get_rtti(Ptr) -> u32),
        entry!(0x00e8_ea20, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_ea60, resource_set_add(Ptr, u32)),
        entry!(0x00e8_ead0, program_desc_construct(Ptr) -> Ptr),
        entry!(
            0x00e8_eb10,
            program_desc_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e8_eb80, generate_program(Ptr, u32, u32, u32) -> u32),
    ]
}
