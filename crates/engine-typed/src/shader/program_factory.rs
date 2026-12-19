//! `NiD3DShaderProgramFactory`, its string-keyed shader and creator maps, and the pointer list
//! head removal it shares (`NiXenonRenderer`, `gamebryo-054`).
//!
//! No floating-point maths; all operations are pointer, string, map and list manipulations in
//! guest memory.

use super::d3d_shader_factory::{map_remove_all, map_remove_at};
use super::layout::{MapItem, NiD3DShaderProgramFactory, NiDX9Renderer, PointerList, StringMap};
use super::{batch, low8, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiD3DShaderProgramFactory` singleton globals (`0126fa10`..`0126fa20`).
const FACTORY_INSTANCE: u32 = 0x0126_fa10;
const CREATOR_MAP_SLOT: u32 = 0x0126_fa14;
const FACTORY_DEVICE: u32 = 0x0126_fa18;
const FACTORY_RENDERER: u32 = 0x0126_fa1c;
const FACTORY_LIBRARY: u32 = 0x0126_fa20;

/// The memory manager singleton (`011f6238`) and its overridable allocate (`00aa3e40`) / free
/// (`00aa4060`).
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

/// Global `NiRefObject` live count (`011f4400`) and its base vtable (`0101dce4`).
const OBJECT_COUNT: u32 = 0x011f_4400;
const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Non-native callees kept as `e.call`.
const NI_SPRINTF: u32 = 0x00a3_05b0;
pub(crate) const REPORT_ERROR: u32 = 0x00aa_0020;

/// String constants in `.rdata`.
pub(crate) const EMPTY_STRING: u32 = 0x0101_1584;
const JOIN: u32 = 0x0104_f208;
const INVALID_DIRECTORY: u32 = 0x010f_0d64;
const FILE_NOT_FOUND: u32 = 0x010f_0d8c;
const JOIN_WITH_SEPARATOR: u32 = 0x010f_0dc0;
const NO_VALID_FACTORY: u32 = 0x010f_0dc8;

/// Vtables for `NiD3DShaderProgramFactory` and its three `NiTStringTemplateMap` hierarchies.
const VERTEX_MAP_BASE_VTABLE: u32 = 0x010f_0df0;
const VERTEX_POINTER_MAP_VTABLE: u32 = 0x010f_0e10;
const VERTEX_TEMPLATE_MAP_VTABLE: u32 = 0x010f_0e30;
const VERTEX_MAP_VTABLE: u32 = 0x010f_0f10;

const PIXEL_MAP_BASE_VTABLE: u32 = 0x010f_0e50;
const PIXEL_POINTER_MAP_VTABLE: u32 = 0x010f_0e70;
const PIXEL_TEMPLATE_MAP_VTABLE: u32 = 0x010f_0e90;
const PIXEL_MAP_VTABLE: u32 = 0x010f_0f30;

const CREATOR_MAP_BASE_VTABLE: u32 = 0x010f_0eb0;
const CREATOR_POINTER_MAP_VTABLE: u32 = 0x010f_0ed0;
const CREATOR_TEMPLATE_MAP_VTABLE: u32 = 0x010f_0ef0;
const CREATOR_MAP_VTABLE: u32 = 0x010f_0f50;

const PROGRAM_FACTORY_VTABLE: u32 = 0x010f_0f70;

/// Object sizes, bucket counts and buffer capacities.
const STRING_MAP_SIZE: u32 = 0x14;
const FACTORY_SIZE: u32 = 0x1c;
const CREATOR_HASH_BUCKETS: u32 = 0x25;
const SHADER_HASH_BUCKETS: u32 = 0x3b;
const WORD_SIZE: u32 = 4;
const DIRECTORY_LIST_OFFSET: u32 = 8;
const LIST_ALLOCATOR_OFFSET: u32 = 8;
const FACTORY_ALLOCATOR_OFFSET: u32 = 0x10;
const NODE_PREV_OFFSET: u32 = 4;
const NODE_ELEMENT_OFFSET: u32 = 8;
const LOWER_BUFFER_LIMIT: u32 = 0x100;
const PATH_BUFFER_SIZE: u32 = 0x104;
const DRIVE_BUFFER_SIZE: u32 = 4;
const EXT_BUFFER_SIZE: u32 = 0x100;
/// Stack locals frame before the `/GS` cookie at `[esp+0x310]` in `00e930a0`: drive (4),
/// extension (0x100), name (0x104), directory (0x104), plus 4-byte alignment padding.
const SPLIT_PATH_FRAME_SIZE: u32 =
    DRIVE_BUFFER_SIZE + EXT_BUFFER_SIZE + PATH_BUFFER_SIZE + PATH_BUFFER_SIZE + WORD_SIZE;
const VERTEX_MAP_OFFSET: u32 = 0x14;
const PIXEL_MAP_OFFSET: u32 = 0x18;

/// Virtual slots.
const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_CREATOR_CREATE_VS_BUF: u32 = 0x10;
const SLOT_CREATOR_CREATE_PS_BUF: u32 = 0x18;
const SLOT_CREATOR_RECREATE_VS: u32 = 0x1c;
const SLOT_CREATOR_RECREATE_PS: u32 = 0x20;
const SLOT_SHADER_GET_NAME: u32 = 0x50;
const SLOT_SHADER_GET_CREATOR: u32 = 0x6c;
const SLOT_PS_GET_HANDLE: u32 = 0x7c;
const SLOT_VS_GET_HANDLE: u32 = 0x84;

const DELETE_FLAG: u32 = 1;
const ERROR_KIND_SHADER: u32 = 1;
const DOT_CHAR: u32 = b'.' as u32;

/// Gamebryo raw block allocation (`00aa1070`).
#[inline(always)]
pub(crate) fn ni_alloc_bytes(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, size)
    )
    .addr()
}

/// Gamebryo raw block free (`00aa10f0`).
#[inline(always)]
pub(crate) fn ni_free_bytes(e: &mut Engine, block: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(block))
    );
}

/// Gamebryo sized delete (`00aa1460`).
#[inline(always)]
pub(crate) fn ni_free_sized(e: &mut Engine, block: u32, size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1460,
        crate::crt::ni_file::free_sized(e, block, size)
    );
}

/// `_strcpy_s` (`00ec65a6`).
#[inline(always)]
pub(crate) fn copy_cstr(e: &mut Engine, destination: u32, size: u32, source: u32) {
    let _ = typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, Ptr::new(destination), size, Ptr::new(source))
    );
}

/// Length in bytes of a NUL-terminated string in guest memory.
pub(crate) fn cstr_len(e: &Engine, text: u32) -> u32 {
    let mut len = 0u32;
    while e.mem.u8(text.wrapping_add(len)) != 0 {
        len = len.wrapping_add(1);
    }
    len
}

/// Allocates a `len + 1` byte block via `00aa1070` and copies `source` into it with `_strcpy_s`.
pub(crate) fn alloc_cstr_copy(e: &mut Engine, source: u32) -> u32 {
    let size = cstr_len(e, source).wrapping_add(1);
    let copy = ni_alloc_bytes(e, size);
    copy_cstr(e, copy, size, source);
    copy
}

/// True when `text` is null or byte-equal to the executable's empty string (`01011584`).
pub(crate) fn is_null_or_empty_global(e: &Engine, text: u32) -> bool {
    text == 0 || e.mem.cstr(text) == e.mem.cstr(EMPTY_STRING)
}

/// COM `IUnknown::AddRef` (vtable slot +0x04).
#[inline(always)]
pub(crate) fn com_add_ref(e: &mut Engine, object: u32) {
    e.vcall(object, SLOT_COM_ADD_REF, &[]);
}

/// COM `IUnknown::Release` (vtable slot +0x08).
#[inline(always)]
pub(crate) fn com_release(e: &mut Engine, object: u32) {
    e.vcall(object, SLOT_COM_RELEASE, &[]);
}

/// Virtual deleting destructor (`vtable[0](1)`).
#[inline(always)]
pub(crate) fn delete_virtual(e: &mut Engine, object: u32) {
    e.vcall(object, SLOT_DELETE, &[DELETE_FLAG]);
}

/// Scalar deleting destructor tail for `NiFreeSized` (`00aa1460`).
pub(crate) fn free_sized_if_deleting<T>(
    e: &mut Engine,
    this: Ptr<T>,
    flags: u32,
    size: u32,
) -> Ptr<T> {
    if flags & DELETE_FLAG != 0 {
        ni_free_sized(e, this.addr(), size);
    }
    this
}

/// Scalar deleting destructor tail for `MemoryManager::Deallocate` (`00aa4060`, overridable).
pub(crate) fn free_mm_if_deleting<T>(e: &mut Engine, this: Ptr<T>, flags: u32) -> Ptr<T> {
    if flags & DELETE_FLAG != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

/// Stores `value` under `key` in a map via `NiTMapBase::SetAt` (`00a642a0`).
fn map_set_at(e: &mut Engine, map: u32, key: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_42a0,
        crate::dispatch::object_callbacks::set_at_update_allocate_node(
            e,
            Ptr::new(map),
            key,
            value
        )
    );
}

/// `tolower` (`00ec67aa`) with sign-extended guest byte (`MOVSX`).
fn tolower_byte(e: &mut Engine, byte: u8) -> u8 {
    let extended = i32::from(byte as i8) as u32;
    low8(typed_call!(
        crate::crt::FAMILY,
        0x00ec_67aa,
        crate::crt::string::tolower(e, extended)
    ))
}

/// `NiFile::Access` (`00aa1a30`).
fn file_access(e: &mut Engine, path: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a30,
        crate::crt::ni_file::access(e, path, 0u32)
    )
}

/// Allocates and initializes a `StringMap` (`0x14` bytes from the memory manager).
/// `bucket_count_before_memset` preserves the exact store/read sequence of both `00e93d80`
/// (stores `slots` after computing `bytes`) and `00e93ad0` (stores `slots` before computing `bytes`).
fn alloc_string_map(
    e: &mut Engine,
    base_vtable: u32,
    final_vtable: u32,
    bucket_count: u32,
    copy_keys: u8,
    bytes_before_store: bool,
) -> Ptr<StringMap> {
    let raw = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, STRING_MAP_SIZE],
        )
        .u32();
    if raw == 0 {
        return Ptr::NULL;
    }
    let map = Ptr::<StringMap>::new(raw);
    e.set(map, StringMap::vtable, base_vtable);
    e.set(map, StringMap::m_uiHashSize, bucket_count);
    e.set(map, StringMap::m_uiCount, 0);
    let slots = ni_alloc_bytes(e, bucket_count.wrapping_mul(WORD_SIZE));
    let bytes = if bytes_before_store {
        let bytes = e.get(map, StringMap::m_uiHashSize).wrapping_mul(WORD_SIZE);
        e.set(map, StringMap::m_ppkHashTable, slots);
        bytes
    } else {
        e.set(map, StringMap::m_ppkHashTable, slots);
        e.get(map, StringMap::m_uiHashSize).wrapping_mul(WORD_SIZE)
    };
    let _ = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, slots, 0u32, bytes)
    );
    e.set(map, StringMap::m_bCopy, copy_keys);
    e.set(map, StringMap::vtable, final_vtable);
    map
}

pub(crate) fn free_owned_keys(e: &mut Engine, this: Ptr<StringMap>) {
    if e.get(this, StringMap::m_bCopy) != 0 {
        let mut index = 0u32;
        while index < e.get(this, StringMap::m_uiHashSize) {
            let buckets = e.get(this, StringMap::m_ppkHashTable);
            let mut item = e
                .mem
                .u32(buckets.wrapping_add(index.wrapping_mul(WORD_SIZE)));
            while item != 0 {
                let entry = Ptr::<MapItem>::new(item);
                let key = e.get(entry, MapItem::m_key);
                item = e.get(entry, MapItem::m_pkNext);
                ni_free_bytes(e, key);
            }
            index = index.wrapping_add(1);
        }
    }
}

/// Shared destructor body for the three `NiTStringTemplateMap` instances (`00e93400`, `00e934d0`,
/// `00e93540`).
fn string_template_map_destruct(e: &mut Engine, this: Ptr<StringMap>, vtables: [u32; 3]) {
    e.set(this, StringMap::vtable, vtables[0]);
    free_owned_keys(e, this);
    e.set(this, StringMap::vtable, vtables[1]);
    map_remove_all(e, this.addr());
    e.set(this, StringMap::vtable, vtables[2]);
    map_remove_all(e, this.addr());
    let buckets = e.get(this, StringMap::m_ppkHashTable);
    ni_free_bytes(e, buckets);
}

/// Shared body for the six `NiTMapBase`/`NiTPointerMap` scalar deleting destructors.
fn delete_pointer_map(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
    vtables: &[u32],
) -> Ptr<StringMap> {
    for &vtable in vtables {
        e.set(this, StringMap::vtable, vtable);
        map_remove_all(e, this.addr());
    }
    let buckets = e.get(this, StringMap::m_ppkHashTable);
    ni_free_bytes(e, buckets);
    free_mm_if_deleting(e, this, flags)
}

/// Shared body for `RecreateVertexShader` (`00e92ee0`) and `RecreatePixelShader` (`00e92f30`).
fn recreate_shader(e: &mut Engine, shader: u32, handle_slot: u32, recreate_slot: u32) -> u8 {
    if e.global::<u32>(FACTORY_INSTANCE) == 0 || shader == 0 {
        return 0;
    }
    if e.vcall(shader, handle_slot, &[]).u32() != 0 {
        return 1;
    }
    let creator = e.vcall(shader, SLOT_SHADER_GET_CREATOR, &[]).u32();
    if creator == 0 {
        return 0;
    }
    e.vcall(creator, recreate_slot, &[shader]).u8()
}

/// Shared lookup for `GetVertexShader` (`00e93020`) and `GetPixelShader` (`00e93060`).
fn find_shader(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    map_offset: u32,
    name: u32,
) -> u32 {
    let map = e.mem.u32(this.addr().wrapping_add(map_offset));
    if map == 0 {
        return 0;
    }
    e.with_stack(WORD_SIZE, |e, value| {
        e.mem.set_u32(value.addr(), 0);
        let found = super::dx9_renderer::map_get_at(e, map, name, value);
        if found {
            e.mem.u32(value.addr())
        } else {
            0
        }
    })
}

/// Shared removal for `00e93790` (vertex shader) and `00e937c0` (pixel shader).
fn remove_shader_name(e: &mut Engine, shader: u32, map_offset: u32) {
    if e.global::<u32>(FACTORY_INSTANCE) == 0 || shader == 0 {
        return;
    }
    let name = e.vcall(shader, SLOT_SHADER_GET_NAME, &[]).u32();
    if name == 0 {
        return;
    }
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    let map = e.mem.u32(instance.wrapping_add(map_offset));
    if map != 0 {
        map_remove_at(e, map, name);
    }
}

/// Shared insertion for `InsertVertexShaderIntoMap` (`00e937f0`) and
/// `InsertPixelShaderIntoMap` (`00e93820`).
fn insert_shader(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    map_offset: u32,
    shader: u32,
) {
    if shader == 0 || e.mem.u32(this.addr().wrapping_add(map_offset)) == 0 {
        return;
    }
    let name = e.vcall(shader, SLOT_SHADER_GET_NAME, &[]).u32();
    let map = e.mem.u32(this.addr().wrapping_add(map_offset));
    map_set_at(e, map, name, shader);
}

/// Copies `directory` into a `PATH_BUFFER_SIZE`-byte stack buffer and normalizes `/` to `\`.
fn copy_directory(e: &mut Engine, buffer: u32, directory: u32) {
    copy_cstr(e, buffer, PATH_BUFFER_SIZE, directory);
    if e.mem.u8(buffer) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        if e.mem.u8(buffer.wrapping_add(index)) == b'/' {
            e.mem.set_u8(buffer.wrapping_add(index), b'\\');
        }
        index = index.wrapping_add(1);
        if index >= cstr_len(e, buffer) {
            break;
        }
    }
}

// Typed from 00ae7f90
pub fn pointer_list_remove_head(e: &mut Engine, this: Ptr<PointerList>) -> u32 {
    let node = e.get(this, PointerList::m_pkHead);
    let head = e.get(this, PointerList::m_pkHead);
    let next = e.mem.u32(head);
    e.set(this, PointerList::m_pkHead, next);
    let updated_head = e.get(this, PointerList::m_pkHead);
    if updated_head != 0 {
        e.mem
            .set_u32(updated_head.wrapping_add(NODE_PREV_OFFSET), 0);
    } else {
        e.set(this, PointerList::m_pkTail, 0);
    }
    let element = e.mem.u32(node.wrapping_add(NODE_ELEMENT_OFFSET));
    e.mem.set_u32(node.wrapping_add(NODE_ELEMENT_OFFSET), 0);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            Ptr::new(this.addr().wrapping_add(LIST_ALLOCATOR_OFFSET)),
            Ptr::new(node),
        )
    );
    let count = e.get(this, PointerList::m_uiCount);
    e.set(this, PointerList::m_uiCount, count.wrapping_sub(1));
    element
}

// Typed from 00e92eb0
pub fn get_instance(e: &mut Engine) -> u32 {
    e.global::<u32>(FACTORY_INSTANCE)
}

// Typed from 00e92ec0
pub fn delete_instance(e: &mut Engine) {
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    if instance != 0 {
        delete_virtual(e, instance);
    }
    e.set_global(FACTORY_INSTANCE, 0u32);
}

// Typed from 00e92ee0
pub fn recreate_vertex_shader(e: &mut Engine, shader: u32) -> u8 {
    recreate_shader(e, shader, SLOT_VS_GET_HANDLE, SLOT_CREATOR_RECREATE_VS)
}

// Typed from 00e92f30
pub fn recreate_pixel_shader(e: &mut Engine, shader: u32) -> u8 {
    recreate_shader(e, shader, SLOT_PS_GET_HANDLE, SLOT_CREATOR_RECREATE_PS)
}

// Typed from 00e92f70
pub fn set_renderer(e: &mut Engine, renderer: u32) {
    e.mem.set_u32(FACTORY_RENDERER, renderer);
    if renderer != 0 {
        let renderer_ptr = Ptr::<NiDX9Renderer>::new(renderer);
        let device = e.get(renderer_ptr, NiDX9Renderer::m_pkD3DDevice9);
        let held = e.mem.u32(FACTORY_DEVICE);
        if held != 0 {
            com_release(e, held);
        }
        e.mem.set_u32(FACTORY_DEVICE, device);
        if device != 0 {
            com_add_ref(e, device);
        }
        let reloaded = Ptr::<NiDX9Renderer>::new(e.mem.u32(FACTORY_RENDERER));
        let library = e.get(reloaded, NiDX9Renderer::m_pkRenderState).addr();
        e.mem.set_u32(FACTORY_LIBRARY, library);
    } else {
        let held = e.mem.u32(FACTORY_DEVICE);
        e.mem.set_u32(FACTORY_LIBRARY, 0);
        if held != 0 {
            com_release(e, held);
        }
        e.mem.set_u32(FACTORY_DEVICE, 0);
    }
}

// Typed from 00e92fe0
pub fn get_first_program_directory(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    position: u32,
) -> u32 {
    let head = e.mem.u32(this.addr().wrapping_add(DIRECTORY_LIST_OFFSET));
    e.mem.set_u32(position, head);
    if head == 0 {
        return 0;
    }
    let next = e.mem.u32(head);
    e.mem.set_u32(position, next);
    e.mem.u32(head.wrapping_add(NODE_ELEMENT_OFFSET))
}

// Typed from 00e93000
pub fn get_next_program_directory(e: &mut Engine, position: u32) -> u32 {
    let node = e.mem.u32(position);
    if node == 0 {
        return 0;
    }
    let next = e.mem.u32(node);
    e.mem.set_u32(position, next);
    e.mem.u32(node.wrapping_add(NODE_ELEMENT_OFFSET))
}

// Typed from 00e93020
pub fn get_vertex_shader(e: &mut Engine, this: Ptr<NiD3DShaderProgramFactory>, name: u32) -> u32 {
    find_shader(e, this, VERTEX_MAP_OFFSET, name)
}

// Typed from 00e93060
pub fn get_pixel_shader(e: &mut Engine, this: Ptr<NiD3DShaderProgramFactory>, name: u32) -> u32 {
    find_shader(e, this, PIXEL_MAP_OFFSET, name)
}

// Typed from 00e930a0
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
pub fn resolve_shader_file_name(e: &mut Engine, file: u32, path: u32, size: u32) -> bool {
    if file_access(e, file) {
        copy_cstr(e, path, size, file);
        return true;
    }
    if e.global::<u32>(FACTORY_INSTANCE) == 0 {
        e.call(REPORT_ERROR, &[ERROR_KIND_SHADER, 0, NO_VALID_FACTORY]);
        return false;
    }
    e.with_stack(SPLIT_PATH_FRAME_SIZE, |e, locals| {
        let drive = locals.addr();
        let extension = drive.wrapping_add(DRIVE_BUFFER_SIZE);
        let name = extension.wrapping_add(EXT_BUFFER_SIZE);
        let directory_part = name.wrapping_add(PATH_BUFFER_SIZE);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e9_83f0,
            crate::shader::d3d_renderer_helpers::split_shader_path(
                e,
                crate::word_as(file),
                crate::word_as(drive),
                crate::word_as(directory_part),
                crate::word_as(name),
                crate::word_as(extension)
            )
        );
        let instance = e.global::<u32>(FACTORY_INSTANCE);
        let head = e.mem.u32(instance.wrapping_add(DIRECTORY_LIST_OFFSET));
        if head == 0 {
            return false;
        }
        let mut directory = e.mem.u32(head.wrapping_add(NODE_ELEMENT_OFFSET));
        let mut next = e.mem.u32(head);
        while directory != 0 {
            if e.mem.u8(directory) == 0 {
                e.call(REPORT_ERROR, &[ERROR_KIND_SHADER, 0, INVALID_DIRECTORY]);
            } else {
                let len = cstr_len(e, directory);
                let last = e.mem.u8(directory.wrapping_add(len.wrapping_sub(1)));
                let format = if last == b'/' || last == b'\\' {
                    JOIN
                } else {
                    JOIN_WITH_SEPARATOR
                };
                e.call(
                    NI_SPRINTF,
                    &[path, size, format, directory, name, extension],
                );
                if file_access(e, path) {
                    return true;
                }
                e.call(
                    REPORT_ERROR,
                    &[ERROR_KIND_SHADER, 1, FILE_NOT_FOUND, file, directory],
                );
            }
            if next == 0 {
                return false;
            }
            directory = e.mem.u32(next.wrapping_add(NODE_ELEMENT_OFFSET));
            next = e.mem.u32(next);
        }
        false
    })
}

// Typed from 00e93260
pub fn unregister_shader_creator(e: &mut Engine, creator: u32) {
    let raw_map = e.mem.u32(CREATOR_MAP_SLOT);
    if raw_map == 0 {
        return;
    }
    let map = Ptr::<StringMap>::new(raw_map);
    let size = e.get(map, StringMap::m_uiHashSize);
    let mut first = 0u32;
    let mut index = 0u32;
    while index < size {
        let buckets = e.get(map, StringMap::m_ppkHashTable);
        let bucket = e
            .mem
            .u32(buckets.wrapping_add(index.wrapping_mul(WORD_SIZE)));
        if bucket != 0 {
            first = bucket;
            break;
        }
        index = index.wrapping_add(1);
    }
    if first == 0 {
        return;
    }
    e.with_stack(WORD_SIZE * 3, |e, locals| {
        let value_slot = locals.addr();
        let key_slot = value_slot.wrapping_add(WORD_SIZE);
        let position = key_slot.wrapping_add(WORD_SIZE);
        e.mem.set_u32(position, first);
        loop {
            let map = e.mem.u32(CREATOR_MAP_SLOT);
            e.mem.set_u32(key_slot, 0);
            e.mem.set_u32(value_slot, 0);
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00b5_7f20,
                crate::misc_arrays::arrays::next_word(e, map, position, key_slot, value_slot)
            );
            if e.mem.u32(value_slot) == creator {
                let key = e.mem.u32(key_slot);
                let map = e.mem.u32(CREATOR_MAP_SLOT);
                map_remove_at(e, map, key);
            }
            if e.mem.u32(position) == 0 {
                break;
            }
        }
    });
}

// Typed from 00e932f0
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
pub fn get_shader_creator(e: &mut Engine, name: u32) -> u32 {
    let map = e.mem.u32(CREATOR_MAP_SLOT);
    if map == 0 || name == 0 || e.mem.u8(name) == 0 {
        return 0;
    }
    e.with_stack(WORD_SIZE + LOWER_BUFFER_LIMIT, |e, locals| {
        let value = locals.addr();
        let buffer = value.wrapping_add(WORD_SIZE);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e9_8430,
            crate::shader::d3d_shader_declaration::get_file_extension(
                e,
                crate::word_as(name),
                crate::word_as(buffer),
                crate::word_as(LOWER_BUFFER_LIMIT)
            )
        );
        let source = if e.mem.u8(buffer.wrapping_add(1)) != 0 {
            buffer.wrapping_add(1)
        } else {
            name
        };
        let mut index = 0u32;
        loop {
            let character = e.mem.u8(source.wrapping_add(index));
            let lower = tolower_byte(e, character);
            e.mem.set_u8(buffer.wrapping_add(index), lower);
            if lower == 0 {
                break;
            }
            index = index.wrapping_add(1);
            if index >= LOWER_BUFFER_LIMIT {
                break;
            }
        }
        e.mem.set_u32(value, 0);
        let map = e.mem.u32(CREATOR_MAP_SLOT);
        let found = super::dx9_renderer::map_get_at(e, map, buffer, locals);
        if found {
            e.mem.u32(value)
        } else {
            0
        }
    })
}

// Typed from 00e933d0
pub fn destroy_shader_creator_map(e: &mut Engine) {
    let map = e.mem.u32(CREATOR_MAP_SLOT);
    map_remove_all(e, map);
    let map = e.mem.u32(CREATOR_MAP_SLOT);
    if map != 0 {
        delete_virtual(e, map);
    }
    e.mem.set_u32(CREATOR_MAP_SLOT, 0);
}

// Typed from 00e93400
pub fn vertex_shader_map_destruct(e: &mut Engine, this: Ptr<StringMap>) {
    string_template_map_destruct(
        e,
        this,
        [
            VERTEX_TEMPLATE_MAP_VTABLE,
            VERTEX_POINTER_MAP_VTABLE,
            VERTEX_MAP_BASE_VTABLE,
        ],
    );
}

// Typed from 00e93470
pub fn string_map_set_value(e: &mut Engine, this: Ptr<StringMap>, item: u32, key: u32, value: u32) {
    let entry = Ptr::<MapItem>::new(item);
    if e.get(this, StringMap::m_bCopy) == 0 {
        e.set(entry, MapItem::m_key, key);
        e.set(entry, MapItem::m_val, value);
        return;
    }
    let size = cstr_len(e, key).wrapping_add(1);
    let copy = ni_alloc_bytes(e, size);
    // The executable writes `m_key` before calling `_strcpy_s`.
    e.set(entry, MapItem::m_key, copy);
    copy_cstr(e, copy, size, key);
    e.set(entry, MapItem::m_val, value);
}

// Typed from 00e934d0
pub fn pixel_shader_map_destruct(e: &mut Engine, this: Ptr<StringMap>) {
    string_template_map_destruct(
        e,
        this,
        [
            PIXEL_TEMPLATE_MAP_VTABLE,
            PIXEL_POINTER_MAP_VTABLE,
            PIXEL_MAP_BASE_VTABLE,
        ],
    );
}

// Typed from 00e93540
pub fn creator_map_destruct(e: &mut Engine, this: Ptr<StringMap>) {
    string_template_map_destruct(
        e,
        this,
        [
            CREATOR_TEMPLATE_MAP_VTABLE,
            CREATOR_POINTER_MAP_VTABLE,
            CREATOR_MAP_BASE_VTABLE,
        ],
    );
}

// Typed from 00e935b0
pub fn string_map_clear_value(e: &mut Engine, this: Ptr<StringMap>, item: u32) {
    if e.get(this, StringMap::m_bCopy) != 0 {
        let key = e.get(Ptr::<MapItem>::new(item), MapItem::m_key);
        ni_free_bytes(e, key);
    }
}

// Typed from 00e935d0
pub fn vertex_map_base_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(e, this, flags, &[VERTEX_MAP_BASE_VTABLE])
}

// Typed from 00e93610
pub fn vertex_pointer_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(
        e,
        this,
        flags,
        &[VERTEX_POINTER_MAP_VTABLE, VERTEX_MAP_BASE_VTABLE],
    )
}

// Typed from 00e93650
pub fn vertex_shader_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    typed_call!(FAMILY, 0x00e9_3400, vertex_shader_map_destruct(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00e93670
pub fn pixel_map_base_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(e, this, flags, &[PIXEL_MAP_BASE_VTABLE])
}

// Typed from 00e936b0
pub fn pixel_pointer_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(
        e,
        this,
        flags,
        &[PIXEL_POINTER_MAP_VTABLE, PIXEL_MAP_BASE_VTABLE],
    )
}

// Typed from 00e936f0
pub fn pixel_shader_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    typed_call!(FAMILY, 0x00e9_34d0, pixel_shader_map_destruct(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00e93710
pub fn creator_map_base_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(e, this, flags, &[CREATOR_MAP_BASE_VTABLE])
}

// Typed from 00e93750
pub fn creator_pointer_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    delete_pointer_map(
        e,
        this,
        flags,
        &[CREATOR_POINTER_MAP_VTABLE, CREATOR_MAP_BASE_VTABLE],
    )
}

// Typed from 00e93790
pub fn remove_vertex_shader_from_map(e: &mut Engine, shader: u32) {
    remove_shader_name(e, shader, VERTEX_MAP_OFFSET);
}

// Typed from 00e937c0
pub fn remove_pixel_shader_from_map(e: &mut Engine, shader: u32) {
    remove_shader_name(e, shader, PIXEL_MAP_OFFSET);
}

// Typed from 00e937f0
pub fn insert_vertex_shader_into_map(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    shader: u32,
) {
    insert_shader(e, this, VERTEX_MAP_OFFSET, shader);
}

// Typed from 00e93820
pub fn insert_pixel_shader_into_map(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    shader: u32,
) {
    insert_shader(e, this, PIXEL_MAP_OFFSET, shader);
}

// Typed from 00e93850
#[allow(clippy::too_many_arguments)]
pub fn create_vertex_shader_from_buffer(
    e: &mut Engine,
    code: u32,
    size: u32,
    kind: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    declaration: u32,
    usage: u32,
    software_vp: u32,
    recoverable: u32,
) -> u32 {
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    if instance == 0 || code == 0 || size == 0 {
        return 0;
    }
    let held = typed_call!(
        FAMILY,
        0x00e9_3020,
        get_vertex_shader(e, Ptr::new(instance), name)
    );
    if held != 0 {
        return held;
    }
    let creator = typed_call!(FAMILY, 0x00e9_32f0, get_shader_creator(e, kind));
    if creator == 0 {
        return 0;
    }
    let shader = e
        .vcall(
            creator,
            SLOT_CREATOR_CREATE_VS_BUF,
            &[
                code,
                size,
                name,
                entry_point,
                shader_target,
                declaration,
                usage,
                software_vp,
                recoverable,
            ],
        )
        .u32();
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    typed_call!(
        FAMILY,
        0x00e9_37f0,
        insert_vertex_shader_into_map(e, Ptr::new(instance), shader)
    );
    shader
}

// Typed from 00e938e0
#[allow(clippy::too_many_arguments)]
pub fn create_pixel_shader_from_buffer(
    e: &mut Engine,
    code: u32,
    size: u32,
    kind: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    recoverable: u32,
) -> u32 {
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    if instance == 0 || code == 0 || size == 0 {
        return 0;
    }
    let held = typed_call!(
        FAMILY,
        0x00e9_3060,
        get_pixel_shader(e, Ptr::new(instance), name)
    );
    if held != 0 {
        return held;
    }
    let creator = typed_call!(FAMILY, 0x00e9_32f0, get_shader_creator(e, kind));
    if creator == 0 {
        return 0;
    }
    let shader = e
        .vcall(
            creator,
            SLOT_CREATOR_CREATE_PS_BUF,
            &[code, size, name, entry_point, shader_target, recoverable],
        )
        .u32();
    let instance = e.global::<u32>(FACTORY_INSTANCE);
    typed_call!(
        FAMILY,
        0x00e9_3820,
        insert_pixel_shader_into_map(e, Ptr::new(instance), shader)
    );
    shader
}

// Typed from 00e93960
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
pub fn add_program_directory(e: &mut Engine, this: Ptr<NiD3DShaderProgramFactory>, directory: u32) {
    if is_null_or_empty_global(e, directory) {
        return;
    }
    let factory = this.addr();
    let list_head_slot = factory.wrapping_add(DIRECTORY_LIST_OFFSET);
    let list_tail_slot = list_head_slot.wrapping_add(WORD_SIZE);
    let list_count_slot = factory.wrapping_add(FACTORY_ALLOCATOR_OFFSET);
    e.with_stack(PATH_BUFFER_SIZE, |e, buffer| {
        let buffer = buffer.addr();
        copy_directory(e, buffer, directory);
        let mut node = e.mem.u32(list_head_slot);
        while node != 0 {
            let held = e.mem.u32(node.wrapping_add(NODE_ELEMENT_OFFSET));
            node = e.mem.u32(node);
            if held != 0
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, held, buffer)
                ) == 0
            {
                return;
            }
        }
        let copy = alloc_cstr_copy(e, buffer);
        let node = typed_call!(
            crate::draw_f::FAMILY,
            0x0043_a010,
            crate::draw_f::helpers::allocate_node(e, Ptr::new(list_count_slot))
        )
        .addr();
        e.mem.set_u32(node.wrapping_add(NODE_ELEMENT_OFFSET), copy);
        e.mem.set_u32(node.wrapping_add(NODE_PREV_OFFSET), 0);
        let head = e.mem.u32(list_head_slot);
        e.mem.set_u32(node, head);
        let head = e.mem.u32(list_head_slot);
        if head != 0 {
            e.mem.set_u32(head.wrapping_add(NODE_PREV_OFFSET), node);
        } else {
            e.mem.set_u32(list_tail_slot, node);
        }
        let items = e.mem.u32(list_count_slot).wrapping_add(1);
        e.mem.set_u32(list_count_slot, items);
        e.mem.set_u32(list_head_slot, node);
    });
}

// Typed from 00e93ab0
pub fn creator_map_deleting_destructor(
    e: &mut Engine,
    this: Ptr<StringMap>,
    flags: u32,
) -> Ptr<StringMap> {
    typed_call!(FAMILY, 0x00e9_3540, creator_map_destruct(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00e93ad0
pub fn construct(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
) -> Ptr<NiD3DShaderProgramFactory> {
    let base = this.addr();
    e.set(
        this,
        NiD3DShaderProgramFactory::vtable,
        NI_REF_OBJECT_VTABLE,
    );
    e.set(this, NiD3DShaderProgramFactory::m_uiRefCount, 0);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![OBJECT_COUNT]);
    e.set(
        this,
        NiD3DShaderProgramFactory::vtable,
        PROGRAM_FACTORY_VTABLE,
    );
    // Matches the executable's store order: count (+0x10), head (+0x08), tail (+0x0c).
    e.mem
        .set_u32(base.wrapping_add(FACTORY_ALLOCATOR_OFFSET), 0);
    e.mem.set_u32(base.wrapping_add(DIRECTORY_LIST_OFFSET), 0);
    e.mem
        .set_u32(base.wrapping_add(DIRECTORY_LIST_OFFSET + WORD_SIZE), 0);
    let vertex_map = alloc_string_map(
        e,
        VERTEX_MAP_BASE_VTABLE,
        VERTEX_MAP_VTABLE,
        SHADER_HASH_BUCKETS,
        0,
        false,
    );
    e.set(
        this,
        NiD3DShaderProgramFactory::m_kVertexShaderMap,
        vertex_map,
    );
    let pixel_map = alloc_string_map(
        e,
        PIXEL_MAP_BASE_VTABLE,
        PIXEL_MAP_VTABLE,
        SHADER_HASH_BUCKETS,
        0,
        false,
    );
    e.set(
        this,
        NiD3DShaderProgramFactory::m_kPixelShaderMap,
        pixel_map,
    );
    this
}

// Typed from 00e93bb0
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
pub fn remove_program_directory(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    directory: u32,
) {
    if is_null_or_empty_global(e, directory) {
        return;
    }
    let list = this.addr().wrapping_add(DIRECTORY_LIST_OFFSET);
    e.with_stack(WORD_SIZE + PATH_BUFFER_SIZE, |e, locals| {
        let held_slot = locals.addr();
        let buffer = held_slot.wrapping_add(WORD_SIZE);
        copy_directory(e, buffer, directory);
        let mut node = e.mem.u32(list);
        while node != 0 {
            let held = e.mem.u32(node.wrapping_add(NODE_ELEMENT_OFFSET));
            node = e.mem.u32(node);
            e.mem.set_u32(held_slot, held);
            if held != 0
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, held, buffer)
                ) == 0
            {
                let _ = typed_call!(
                    crate::scene_node::FAMILY,
                    0x00e7_db70,
                    crate::scene_node::pointer_list::remove_element(
                        e,
                        Ptr::new(list),
                        Ptr::new(held_slot),
                    )
                );
                return;
            }
        }
    });
}

// Typed from 00e93cc0
pub fn remove_all_program_directories(e: &mut Engine, this: Ptr<NiD3DShaderProgramFactory>) {
    let list = this.addr().wrapping_add(DIRECTORY_LIST_OFFSET);
    let mut node = e.mem.u32(list);
    while node != 0 {
        let directory = e.mem.u32(node.wrapping_add(NODE_ELEMENT_OFFSET));
        node = e.mem.u32(node);
        if directory == 0 {
            continue;
        }
        let head = e.mem.u32(list);
        let mut cursor = head;
        let mut found = 0u32;
        while cursor != 0 {
            let candidate = cursor;
            cursor = e.mem.u32(cursor);
            if directory == e.mem.u32(candidate.wrapping_add(NODE_ELEMENT_OFFSET)) {
                found = candidate;
                break;
            }
        }
        if found != 0 {
            if found == head {
                let _ = typed_call!(
                    crate::scene_node::FAMILY,
                    0x00b6_02d0,
                    crate::scene_node::pointer_list::remove_head(e, Ptr::new(list))
                );
            } else if found == e.mem.u32(list.wrapping_add(WORD_SIZE)) {
                let _ = typed_call!(
                    crate::scene_node::FAMILY,
                    0x00e7_d5b0,
                    crate::scene_node::pointer_list::remove_tail(e, Ptr::new(list))
                );
            } else {
                let previous = e.mem.u32(found.wrapping_add(NODE_PREV_OFFSET));
                let next = e.mem.u32(found);
                if previous != 0 {
                    e.mem.set_u32(previous, next);
                }
                if next != 0 {
                    e.mem.set_u32(next.wrapping_add(NODE_PREV_OFFSET), previous);
                }
                e.mem.set_u32(found.wrapping_add(NODE_ELEMENT_OFFSET), 0);
                batch::pool_lock(e);
                batch::pool_give(e, found);
                let count_slot = list.wrapping_add(NODE_ELEMENT_OFFSET);
                let remaining = e.mem.u32(count_slot);
                e.mem.set_u32(count_slot, remaining.wrapping_sub(1));
            }
        }
        ni_free_bytes(e, directory);
    }
}

// Typed from 00e93d80
pub fn create_shader_creator_map(e: &mut Engine) {
    let map = alloc_string_map(
        e,
        CREATOR_MAP_BASE_VTABLE,
        CREATOR_MAP_VTABLE,
        CREATOR_HASH_BUCKETS,
        1,
        true,
    );
    e.mem.set_u32(CREATOR_MAP_SLOT, map.addr());
}

// Typed from 00e93df0
pub fn ensure_shader_creator_map(e: &mut Engine) {
    if e.mem.u32(CREATOR_MAP_SLOT) == 0 {
        typed_call!(FAMILY, 0x00e9_3d80, create_shader_creator_map(e));
    }
}

// Typed from 00e93e00
pub fn destruct(e: &mut Engine, this: Ptr<NiD3DShaderProgramFactory>) {
    e.set(
        this,
        NiD3DShaderProgramFactory::vtable,
        PROGRAM_FACTORY_VTABLE,
    );
    for offset in [VERTEX_MAP_OFFSET, PIXEL_MAP_OFFSET] {
        let slot = this.addr().wrapping_add(offset);
        let map = e.mem.u32(slot);
        if map != 0 {
            map_remove_all(e, map);
        }
        let map = e.mem.u32(slot);
        if map != 0 {
            delete_virtual(e, map);
        }
    }
    typed_call!(FAMILY, 0x00e9_3cc0, remove_all_program_directories(e, this));
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, this.addr().wrapping_add(DIRECTORY_LIST_OFFSET))
    );
    e.set(
        this,
        NiD3DShaderProgramFactory::vtable,
        NI_REF_OBJECT_VTABLE,
    );
    e.call(IMPORT_INTERLOCKED_DECREMENT, &args![OBJECT_COUNT]);
}

// Typed from 00e93e70
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
pub fn register_shader_creator(e: &mut Engine, name: Ptr, creator: u32) -> bool {
    if name.is_null() {
        return false;
    }
    if typed_call!(
        crate::crt::FAMILY,
        0x00ec_7690,
        crate::crt::string::strchr(e, name.addr(), DOT_CHAR)
    ) != 0
    {
        return false;
    }
    e.with_stack(PATH_BUFFER_SIZE, |e, buffer| {
        let mut index = 0u32;
        let mut source = name.addr();
        loop {
            let character = e.mem.u8(source);
            let lower = tolower_byte(e, character);
            e.mem.set_u8(buffer.addr().wrapping_add(index), lower);
            if character == 0 {
                break;
            }
            index = index.wrapping_add(1);
            source = source.wrapping_add(1);
            if index >= LOWER_BUFFER_LIMIT {
                break;
            }
        }
        if e.mem.u32(CREATOR_MAP_SLOT) == 0 {
            typed_call!(FAMILY, 0x00e9_3d80, create_shader_creator_map(e));
        }
        let map = e.mem.u32(CREATOR_MAP_SLOT);
        map_set_at(e, map, buffer.addr(), creator);
    });
    true
}

// Typed from 00e93f30
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramFactory>,
    flags: u32,
) -> Ptr<NiD3DShaderProgramFactory> {
    typed_call!(FAMILY, 0x00e9_3e00, destruct(e, this));
    free_sized_if_deleting(e, this, flags, FACTORY_SIZE)
}

/// The 43 functions of `gamebryo-054`, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_7f90, pointer_list_remove_head(Ptr<_>) -> u32),
        entry!(0x00e9_2eb0, get_instance() -> u32),
        entry!(0x00e9_2ec0, delete_instance()),
        entry!(0x00e9_2ee0, recreate_vertex_shader(u32) -> u8),
        entry!(0x00e9_2f30, recreate_pixel_shader(u32) -> u8),
        entry!(0x00e9_2f70, set_renderer(u32)),
        entry!(0x00e9_2fe0, get_first_program_directory(Ptr<_>, u32) -> u32),
        entry!(0x00e9_3000, get_next_program_directory(u32) -> u32),
        entry!(0x00e9_3020, get_vertex_shader(Ptr<_>, u32) -> u32),
        entry!(0x00e9_3060, get_pixel_shader(Ptr<_>, u32) -> u32),
        entry!(0x00e9_30a0, resolve_shader_file_name(u32, u32, u32) -> bool),
        entry!(0x00e9_3260, unregister_shader_creator(u32)),
        entry!(0x00e9_32f0, get_shader_creator(u32) -> u32),
        entry!(0x00e9_33d0, destroy_shader_creator_map()),
        entry!(0x00e9_3400, vertex_shader_map_destruct(Ptr<_>)),
        entry!(0x00e9_3470, string_map_set_value(Ptr<_>, u32, u32, u32)),
        entry!(0x00e9_34d0, pixel_shader_map_destruct(Ptr<_>)),
        entry!(0x00e9_3540, creator_map_destruct(Ptr<_>)),
        entry!(0x00e9_35b0, string_map_clear_value(Ptr<_>, u32)),
        entry!(
            0x00e9_35d0,
            vertex_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_3610,
            vertex_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_3650,
            vertex_shader_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_3670,
            pixel_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_36b0,
            pixel_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_36f0,
            pixel_shader_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_3710,
            creator_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_3750,
            creator_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00e9_3790, remove_vertex_shader_from_map(u32)),
        entry!(0x00e9_37c0, remove_pixel_shader_from_map(u32)),
        entry!(0x00e9_37f0, insert_vertex_shader_into_map(Ptr<_>, u32)),
        entry!(0x00e9_3820, insert_pixel_shader_into_map(Ptr<_>, u32)),
        entry!(
            0x00e9_3850,
            create_vertex_shader_from_buffer(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00e9_38e0,
            create_pixel_shader_from_buffer(u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e9_3960, add_program_directory(Ptr<_>, u32)),
        entry!(
            0x00e9_3ab0,
            creator_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00e9_3ad0, construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00e9_3bb0, remove_program_directory(Ptr<_>, u32)),
        entry!(0x00e9_3cc0, remove_all_program_directories(Ptr<_>)),
        entry!(0x00e9_3d80, create_shader_creator_map()),
        entry!(0x00e9_3df0, ensure_shader_creator_map()),
        entry!(0x00e9_3e00, destruct(Ptr<_>)),
        entry!(0x00e9_3e70, register_shader_creator(Ptr, u32) -> bool),
        entry!(
            0x00e9_3f30,
            scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
    ]
}
