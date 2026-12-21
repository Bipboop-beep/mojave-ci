//! `NiStream`: the Gamebryo model-file loader and saver (`NiStream::Load`, `LoadStream`,
//! `Save`, `SaveStream` and what they run), from the Xbox PDB's `NiMain` unit of the same name
//! (`crates/engine-gamebryo/src/units/nimain/nistream.rs`).
//!
//! The stream reads and writes through an `NiBinaryStream`: slot `+4` of its virtual table says
//! whether it is usable, `+8` seeks, `+0xC` gives the position and `+0x10` sets the endian swap;
//! the object also holds the read function (`+8`) and the write function (`+0xC`) as plain
//! function pointers, which the code calls as `function(stream, buffer, bytes, element sizes,
//! count)`, adding the byte count they return to the stream's position at `+4`.
//!
//! The pooled strings (`NiFixedString`) are handles to the characters; the reference count is
//! the word 8 bytes in front of them, and the handle at `[0109b220]` stands for the empty string
//! (never counted).
//!
//! No float maths: plain Rust over the guest memory.

use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::types::{NiTArray, NiTPointerMap};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The handle of the empty `NiFixedString`.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// `NiStream::ms_pkLoaders` (Xbox PDB): the map from class name to the function that creates
/// an object of that class.
const LOADERS: u32 = 0x011f_4784;
/// `NiStream::ms_pkPostProcessFunctions` (Xbox PDB): the array of functions run on every
/// top-level object after a load.
const POST_PROCESS_FUNCTIONS: u32 = 0x011f_4788;
/// `NiStream::bUseDefaultPath` (Xbox PDB): a byte the constructor and the start-up function set
/// to 1.
const USE_DEFAULT_PATH: u32 = 0x011f_4780;

const STRCPY_S: u32 = 0x00ec_65a6;
/// The dot `GetVersionFromString` splits a version at.
const TEXT_DOT: u32 = 0x0104_4c28;

// Virtual table slots of `NiStream`.
const SLOT_LOAD: u32 = 0x04;
const SLOT_SAVE: u32 = 0x10;
const SLOT_LOAD_STREAM: u32 = 0x3c;
const SLOT_SAVE_STREAM: u32 = 0x40;
/// `RegisterStreamables` of the objects (`NiObject` and its classes).
const OBJECT_SLOT_REGISTER_STREAMABLES: u32 = 0x54;
/// `IsValid` of the binary stream.
const STREAM_SLOT_IS_VALID: u32 = 0x04;

// Constants of the third part.
/// The file versions the stream accepts: the smallest and the largest
/// (`NiStream::ms_uiNifMinVersion`, `ms_uiNifMaxVersion`) and the largest and
/// smallest user defined versions (`ms_uiNifMaxUserDefinedVersion`,
/// `ms_uiNifMinUserDefinedVersion`, Xbox PDB), named by how `LoadHeader`
/// compares against them.
const NIF_MIN_VERSION: u32 = 0x011a_9b08;
const NIF_MAX_VERSION: u32 = 0x011a_9b0c;
const NIF_MAX_USER_VERSION: u32 = 0x011a_9b10;
const NIF_MIN_USER_VERSION: u32 = 0x011f_478c;
/// `00a5b690`: the pooled string handle of a C string (null for null).
const FIXED_STRING_FROM_CSTRING: u32 = 0x00a5_b690;
/// `strcpy_s` as a forwarding function (`00404d80`), used for some error
/// messages.
const STRCPY_S_FORWARD: u32 = 0x0040_4d80;
const SLOT_LOAD_HEADER: u32 = 0x34;
const SLOT_SAVE_HEADER: u32 = 0x38;
const SLOT_REGISTER_OBJECTS: u32 = 0x44;
const SLOT_LOAD_TOP_LEVEL_OBJECTS: u32 = 0x48;
const SLOT_SAVE_TOP_LEVEL_OBJECTS: u32 = 0x4c;
const SLOT_LOAD_OBJECT: u32 = 0x50;
const SLOT_PRE_SAVE_OBJECT_SIZE_TABLE: u32 = 0x54;
const SLOT_SAVE_OBJECT_SIZE_TABLE: u32 = 0x58;
const SLOT_LOAD_OBJECT_SIZE_TABLE: u32 = 0x5c;
const OBJECT_SLOT_LOAD_BINARY: u32 = 0x4c;
const OBJECT_SLOT_LINK_OBJECT: u32 = 0x50;
const OBJECT_SLOT_SAVE_BINARY: u32 = 0x58;
const OBJECT_SLOT_POST_LINK_OBJECT: u32 = 0x6c;
const OBJECT_SLOT_IS_NULL_PLACEHOLDER: u32 = 0x70;
const OBJECT_SLOT_GET_RTTI_NAME: u32 = 0x74;
const OBJECT_SLOT_GET_BLOCK_ALLOCATION_SIZE: u32 = 0x7c;
const OBJECT_SLOT_GET_GROUP: u32 = 0x80;
const STREAM_SLOT_SET_ENDIAN_SWAP: u32 = 0x10;
const NI_STREAM_VTABLE: u32 = 0x0109_bdcc;
const GROUPS_ARRAY_VTABLE: u32 = 0x0109_bd90;
const OBJECT_ARRAY_VTABLE: u32 = 0x0109_bf6c;
const OBJECT_ARRAY_BASE_VTABLE: u32 = 0x0109_bd98;
const SIZES_ARRAY_VTABLE: u32 = 0x0108_1ef0;
const SIZES_ARRAY_BASE_VTABLE: u32 = 0x0108_1fc8;
const FIXED_STRINGS_ARRAY_VTABLE: u32 = 0x0109_bf74;
const FIXED_STRINGS_ARRAY_BASE_VTABLE: u32 = 0x0109_bd4c;
const LOADER_MAP_VTABLE: u32 = 0x0109_bf4c;
const NAME_MAP_VTABLE: u32 = 0x0109_bf7c;
const POST_PROCESS_ARRAY_VTABLE: u32 = 0x0109_bd88;
const TEXT_HEADER_LINE: u32 = 0x0109_bd9c;
const TEXT_FILE_FORMAT: u32 = 0x0109_bee8;
const TEXT_NOT_A_NIF_FILE: u32 = 0x0109_bed8;
const TEXT_VERSION_TOO_OLD: u32 = 0x0109_bec0;
const TEXT_UNKNOWN_VERSION: u32 = 0x0109_bea8;
const TEXT_ENDIAN_MISMATCH: u32 = 0x0109_be94;
const TEXT_USER_VERSION_TOO_OLD: u32 = 0x0109_be6c;
const TEXT_UNKNOWN_USER_VERSION: u32 = 0x0109_be48;
const TEXT_BS_VERSION_TOO_OLD: u32 = 0x0109_be2c;
const TEXT_OLDER_FILES: u32 = 0x0109_bef4;
const TEXT_NO_CREATE_FUNCTION: u32 = 0x0109_bc40;
const ERROR_NOT_A_NIF_FILE: u32 = 2;
const ERROR_VERSION_TOO_OLD: u32 = 3;
const ERROR_UNKNOWN_VERSION: u32 = 4;
const ERROR_NO_CREATE_FUNCTION: u32 = 5;
const ERROR_ENDIAN_MISMATCH: u32 = 6;
/// `m_eBackgroundLoadStatus` values the code compares: 2 cancels the load,
/// 3 asks for the thread to be suspended (and becomes 4).
const STATUS_CANCELLED: u32 = 2;
const STATUS_SUSPEND_REQUESTED: u32 = 3;
const STATUS_SUSPENDED: u32 = 4;

// Constants of the second part.
/// Import slots of `EnterCriticalSection` and `LeaveCriticalSection`.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The critical section (`NiStream::ms_kCleanupCriticalSection`, Xbox PDB) the stream's clean-up
/// functions hold.
const CLEANUP_CRITICAL_SECTION: u32 = 0x011f_4800;
/// The shared pool the node free list of the maps uses (`0040fbf0` locks it, `[011c5f80]` is the
/// lock, `[011c5f84]` its count, `[011c5f58]` the free list).
const POOL_LOCK: u32 = 0x011c_5f80;
const POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const POOL_FREE_LIST: u32 = 0x011c_5f58;
/// The memory manager singleton with its `Allocate` and `Deallocate` (`thiscall`, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `NiFixedString::NiFixedString()` (`007613f0`), the element constructor of the fixed strings.
const FIXED_STRING_CONSTRUCTOR: u32 = 0x0076_13f0;
/// The runtime class record of `NiNode`, the class [`fix_old_node_flags`] looks for.
const NODE_CLASS_RECORD: u32 = 0x011f_4280;
/// The "Cannot open file." text and the four bytes `SaveFixedString` writes for an empty string
/// (all ones).
const TEXT_CANNOT_OPEN_FILE: u32 = 0x0109_bd70;
const NO_STRING_INDEX: u32 = 0x0109_bc30;
/// `m_uiLastError`'s "cannot open" code and the size of the error message buffer.
const ERROR_CANNOT_OPEN: u32 = 1;
const ERROR_MESSAGE_SIZE: u32 = 0x104;
/// `DeleteThis` of the reference-counted objects.
const SLOT_DELETE_THIS: u32 = 0x04;
/// `SaveLinkID` of the stream.
const SLOT_SAVE_LINK_ID: u32 = 0x30;
/// `GetRTTI` and `AsNode` of the objects.
const OBJECT_SLOT_GET_RTTI: u32 = 0x08;
const OBJECT_SLOT_AS_NODE: u32 = 0x0c;
/// The binary stream's `Seek` and `GetPosition` slots, and its read and write function pointers.
const STREAM_SLOT_SEEK: u32 = 0x08;
const STREAM_SLOT_GET_POSITION: u32 = 0x0c;
const STREAM_READ_FUNCTION: u32 = 0x08;
const STREAM_WRITE_FUNCTION: u32 = 0x0c;
/// The maps' `Hash`, `KeysEqual` and `SetValue` slots, and `bCopyKeys`, the byte at `+0x10` of the
/// string maps.
const MAP_SLOT_HASH: u32 = 0x04;
const MAP_SLOT_KEYS_EQUAL: u32 = 0x08;
const MAP_SLOT_SET_VALUE: u32 = 0x0c;
const MAP_COPY_KEYS: u32 = 0x10;
/// The virtual tables the destructors write (named by the class the object is, where the code
/// and the Xbox PDB agree; otherwise by role).
const GROUPS_ARRAY_BASE_VTABLE: u32 = 0x0109_bc3c;
const REGISTER_MAP_BASE_VTABLE: u32 = 0x0109_bc64;
const REGISTER_MAP_VTABLE: u32 = 0x0109_bd54;
const LOADER_MAP_ROOT_VTABLE: u32 = 0x0109_bc84;
const LOADER_MAP_MIDDLE_VTABLE: u32 = 0x0109_bca4;
const LOADER_MAP_BASE_VTABLE: u32 = 0x0109_bcc4;
const NAME_MAP_ROOT_VTABLE: u32 = 0x0109_bcec;
const NAME_MAP_MIDDLE_VTABLE: u32 = 0x0109_bd0c;
const NAME_MAP_BASE_VTABLE: u32 = 0x0109_bd2c;

image! {
    /// `NiTLargeArray<T>` (Xbox PDB), 0x18 bytes: vtable, element pointer and four counts.
    pub struct NiTLargeArray / NiTLargeArrayImage: 0x18 {
        0x00 m_vtable: u32,
        /// `m_pBase` (Xbox PDB): the elements, 4 bytes each here.
        0x04 m_pBase: u32,
        /// `m_uiMaxSize` (Xbox PDB): capacity.
        0x08 m_uiMaxSize: u32,
        /// `m_uiSize` (Xbox PDB): one past the highest used index.
        0x0c m_uiSize: u32,
        /// `m_uiESize` (Xbox PDB): number of non-empty elements.
        0x10 m_uiESize: u32,
        /// `m_uiGrowBy` (Xbox PDB).
        0x14 m_uiGrowBy: u32,
    }

    /// `NiTPrimitiveSet<unsigned int>` (Xbox PDB), 0xc bytes (no vtable).
    pub struct NiTPrimitiveSet / NiTPrimitiveSetImage: 0xc {
        /// `m_pBase` (Xbox PDB).
        0x00 m_pBase: u32,
        /// `m_uiAlloced` (Xbox PDB): capacity.
        0x04 m_uiAlloced: u32,
        /// `m_uiUsed` (Xbox PDB).
        0x08 m_uiUsed: u32,
    }

    /// `NiStream` (Xbox PDB), 0x5c4 bytes; the PC offsets match the PDB's.
    pub struct NiStream / NiStreamImage: 0x5c4 {
        0x000 m_vtable: u32,
        /// `m_BSStreamHeader.uiVersion` (Xbox PDB).
        0x004 m_BSStreamHeader: u32,
        /// `m_BSStreamHeader.pAuthor` (Xbox PDB), 64 characters.
        0x008 pAuthor: [u8; 0x40],
        /// `m_BSStreamHeader.pProcessScript` (Xbox PDB), 64 characters.
        0x048 pProcessScript: [u8; 0x40],
        /// `m_BSStreamHeader.pExportScript` (Xbox PDB), 64 characters.
        0x088 pExportScript: [u8; 0x40],
        /// `m_kGroups` (Xbox PDB): `NiTPrimitiveArray<NiObjectGroup*>`.
        0x0c8 m_kGroups: Inline<NiTArray> = [u8; 0x10],
        /// `m_uiNifFileVersion` (Xbox PDB).
        0x0d8 m_uiNifFileVersion: u32,
        /// `m_uiNifFileUserDefinedVersion` (Xbox PDB).
        0x0dc m_uiNifFileUserDefinedVersion: u32,
        /// `m_acFileName` (Xbox PDB), 260 characters.
        0x0e0 m_acFileName: [u8; 0x104],
        /// `m_bSaveLittleEndian` (Xbox PDB).
        0x1e4 m_bSaveLittleEndian: u8,
        /// `m_bSourceIsLittleEndian` (Xbox PDB).
        0x1e5 m_bSourceIsLittleEndian: u8,
        0x1e6 padding_1e6: [u8; 6],
        /// `m_kObjects` (Xbox PDB): `NiTLargeObjectArray<NiPointer<NiObject>>`.
        0x1ec m_kObjects: Inline<NiTLargeArray> = NiTLargeArrayImage,
        /// `m_kObjectSizes` (Xbox PDB): `NiTLargePrimitiveArray<unsigned int>`.
        0x204 m_kObjectSizes: Inline<NiTLargeArray> = NiTLargeArrayImage,
        /// `m_kTopObjects` (Xbox PDB).
        0x21c m_kTopObjects: Inline<NiTLargeArray> = NiTLargeArrayImage,
        /// `m_kFixedStrings` (Xbox PDB): `NiTLargeObjectArray<NiFixedString>`.
        0x234 m_kFixedStrings: Inline<NiTLargeArray> = NiTLargeArrayImage,
        /// `m_pkIstr` (Xbox PDB): the stream being read.
        0x24c m_pkIstr: u32,
        /// `m_pkOstr` (Xbox PDB): the stream being written.
        0x250 m_pkOstr: u32,
        /// `m_kLinkIDs` (Xbox PDB).
        0x254 m_kLinkIDs: Inline<NiTPrimitiveSet> = NiTPrimitiveSetImage,
        /// `m_uiLinkIndex` (Xbox PDB).
        0x260 m_uiLinkIndex: u32,
        /// `m_kLinkIDBlocks` (Xbox PDB).
        0x264 m_kLinkIDBlocks: Inline<NiTPrimitiveSet> = NiTPrimitiveSetImage,
        /// `m_uiLinkBlockIndex` (Xbox PDB).
        0x270 m_uiLinkBlockIndex: u32,
        /// `m_kRegisterMap` (Xbox PDB): `NiTPointerMap<NiObject const*, unsigned int>`.
        0x274 m_kRegisterMap: Inline<NiTPointerMap> = [u8; 0x10],
        0x284 padding_284: [u8; 8],
        /// `m_eBackgroundLoadStatus` (Xbox PDB).
        0x28c m_eBackgroundLoadStatus: u32,
        0x290 padding_290: u32,
        /// `m_uiLoad` (Xbox PDB): index of the next object to load.
        0x294 m_uiLoad: u32,
        /// `m_uiLink` (Xbox PDB): index of the next object to link.
        0x298 m_uiLink: u32,
        /// `m_uiPostLink` (Xbox PDB): index of the next object to post-link.
        0x29c m_uiPostLink: u32,
        /// `m_pkThread` (Xbox PDB).
        0x2a0 m_pkThread: u32,
        /// `m_pkBGLoadProc` (Xbox PDB).
        0x2a4 m_pkBGLoadProc: u32,
        /// `m_ePriority` (Xbox PDB).
        0x2a8 m_ePriority: u32,
        /// `m_kAffinity` (Xbox PDB), two words.
        0x2ac m_kAffinity: [u32; 2],
        0x2b4 padding_2b4: [u8; 0x104],
        /// `m_uiLastError` (Xbox PDB).
        0x3b8 m_uiLastError: u32,
        /// `m_acLastErrorMessage` (Xbox PDB), 260 characters.
        0x3bc m_acLastErrorMessage: [u8; 0x104],
        /// `m_acFilePath` (Xbox PDB), 260 characters.
        0x4c0 m_acFilePath: [u8; 0x104],
    }
}

// ---------------------------------------------------------------------------
// Helpers shared by the functions of this unit.

fn empty_handle(e: &Engine) -> u32 {
    e.global(EMPTY_FIXED_STRING)
}

/// Counts one more reference to a pooled string.
fn handle_add_ref(e: &mut Engine, handle: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
}

/// Drops one reference to a pooled string.
fn handle_release(e: &mut Engine, handle: u32) {
    e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
}

// ---------------------------------------------------------------------------

// Typed from 00a632e0
/// `NiStream::SetLastError` (Xbox PDB): stores the error code.
pub fn set_last_error(e: &mut Engine, this: Ptr<NiStream>, error: u32) {
    e.set(this, NiStream::m_uiLastError, error);
}

// Typed from 00a632f0
/// `NiStream::Load` (Xbox PDB) from a memory buffer: wraps the buffer in an `NiMemStream` (a
/// 0x24-byte local) and loads from it through virtual function `+4`, whose result it returns.
pub fn load_from_buffer(e: &mut Engine, this: Ptr<NiStream>, buffer: u32, size: u32) -> u8 {
    e.with_stack(0x24, |e, memory_stream| {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2fb0,
            crate::crt::ni_mem_stream::construct(e, memory_stream.cast(), buffer, size)
        );
        let loaded = e.vcall(this.addr(), SLOT_LOAD, &args![memory_stream]).u8();
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2d30,
            crate::crt::ni_mem_stream::destructor(e, memory_stream.cast())
        );
        loaded
    })
}

// Typed from 00a63330
/// `NiStream::Load` (Xbox PDB) from a binary stream: when the stream says it is usable (slot
/// `+4`) it becomes `m_pkIstr` for the length of the call to `LoadStream` (slot `+0x3c`), whose
/// result is returned. An unusable stream clears `m_pkIstr` and fails.
pub fn load_from_stream(e: &mut Engine, this: Ptr<NiStream>, stream: Ptr) -> u8 {
    let usable = e
        .vcall(stream.addr(), STREAM_SLOT_IS_VALID, &args![])
        .bool();
    if !usable {
        e.set(this, NiStream::m_pkIstr, 0);
        return 0;
    }
    e.set(this, NiStream::m_pkIstr, stream.addr());
    let loaded = e.vcall(this.addr(), SLOT_LOAD_STREAM, &args![]).u8();
    e.set(this, NiStream::m_pkIstr, 0);
    loaded
}

// Typed from 00a63380
/// `NiStream::Save` (Xbox PDB) to a binary stream: it becomes `m_pkOstr` for the length of the
/// call to `SaveStream` (slot `+0x40`), whose `AL` is returned.
pub fn save_to_stream(e: &mut Engine, this: Ptr<NiStream>, stream: Ptr) -> u8 {
    e.set(this, NiStream::m_pkOstr, stream.addr());
    let saved = e.vcall(this.addr(), SLOT_SAVE_STREAM, &args![]).u8();
    e.set(this, NiStream::m_pkOstr, 0);
    saved
}

// Typed from 00a633b0
/// Pass the texture to the shared palette with a zero second argument.
pub fn set_texture(e: &mut Engine, _this: Ptr<NiStream>, texture: u32) {
    typed_call!(
        crate::render::FAMILY,
        0x00a6_1c50,
        crate::render::texture_palette::set_texture(e, texture, 0u32)
    );
}

// Typed from 00a633d0
/// Return the palette lookup's low byte and pass through the output slot.
pub fn get_texture(e: &mut Engine, _this: Ptr<NiStream>, key: u32, out: Ptr) -> u8 {
    let out = out.addr();
    typed_call!(
        crate::render::FAMILY,
        0x00a6_1b90,
        crate::render::texture_palette::get_texture_by_path(e, key, out); registers key, out)
    .u8()
}

// Typed from 00a633f0
/// The index of a fixed string (the `NiFixedString` at `string`) in the stream's table of fixed
/// strings: `0xffffffff` for the empty string or when it is not there.
pub fn fixed_string_index(e: &mut Engine, this: Ptr<NiStream>, string: Ptr) -> u32 {
    let handle = e.mem.u32(string.addr());
    if handle == empty_handle(e) {
        return u32::MAX;
    }
    let strings = this.at(NiStream::m_kFixedStrings);
    let count = e.get(strings, NiTLargeArray::m_uiSize);
    let base = e.get(strings, NiTLargeArray::m_pBase);
    (0..count)
        .find(|&index| e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == handle)
        .unwrap_or(u32::MAX)
}

// Typed from 00a63430
/// Consume one link ID. The all-ones sentinel resolves to a null object.
pub fn get_object_from_link_id(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    let index = e.get(this, NiStream::m_uiLinkIndex);
    e.set(this, NiStream::m_uiLinkIndex, index.wrapping_add(1));
    let ids = e.get(this.at(NiStream::m_kLinkIDs), NiTPrimitiveSet::m_pBase);
    let id = e.mem.u32(ids.wrapping_add(index.wrapping_mul(4)));
    if id == u32::MAX {
        return 0;
    }
    let objects = e.get(this.at(NiStream::m_kObjects), NiTLargeArray::m_pBase);
    e.mem.u32(objects.wrapping_add(id.wrapping_mul(4)))
}

// Typed from 00a63460
/// Advance the block cursor and return the previous block's link count.
pub fn get_number_of_link_ids(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    let index = e.get(this, NiStream::m_uiLinkBlockIndex);
    e.set(this, NiStream::m_uiLinkBlockIndex, index.wrapping_add(1));
    let blocks = e.get(this.at(NiStream::m_kLinkIDBlocks), NiTPrimitiveSet::m_pBase);
    e.mem.u32(blocks.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a63480
/// Look up the object's save ID, defaulting to all ones for null or unregistered objects.
pub fn get_link_id_from_object(e: &mut Engine, this: Ptr<NiStream>, object: u32) -> u32 {
    if object == 0 {
        return u32::MAX;
    }
    e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), u32::MAX);
        let map = this.at(NiStream::m_kRegisterMap);
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, map, object, id)
        );
        e.mem.u32(id.addr())
    })
}

// Typed from 00a634b0
/// Invoke the constructor registered for this class name, or return null on a miss.
pub fn create_object(e: &mut Engine, name: u32) -> u32 {
    e.with_stack(4, |e, function| {
        let loaders = e.mem.u32(LOADERS);
        if !typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                Ptr::new(loaders),
                name,
                function
            )
        ) {
            return 0;
        }
        let creator = e.mem.u32(function.addr());
        e.call(creator, &args![]).u32()
    })
}

// Typed from 00a634e0
/// `NiStream::GetGroupFromID` (Xbox PDB): element `id` of the groups array.
pub fn get_group_from_id(e: &mut Engine, this: Ptr<NiStream>, id: u32) -> u32 {
    let groups = e.get(this.at(NiStream::m_kGroups), NiTArray::m_pBase);
    e.mem.u32(groups.wrapping_add(id.wrapping_mul(4)))
}

// Typed from 00a634f0
/// The index of a group in the groups array, 0 when it is not there.
pub fn group_index(e: &mut Engine, this: Ptr<NiStream>, group: u32) -> u32 {
    let groups = this.at(NiStream::m_kGroups);
    let count = u32::from(e.get(groups, NiTArray::m_usSize));
    let base = e.get(groups, NiTArray::m_pBase);
    (0..count)
        .find(|&index| e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == group)
        .unwrap_or(0)
}

// Typed from 00a63520
/// Removes a class name from the loader map (cdecl): `RemoveAt` on `ms_pkLoaders`, whose result
/// is returned.
pub fn unregister_loader(e: &mut Engine, name: u32) -> u32 {
    let loaders = e.mem.u32(LOADERS);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e9_1fd0,
        crate::dispatch::object_callbacks::remove_at_get_slot(e, Ptr::new(loaders), name); registers loaders, name).u32()
}

// Typed from 00a63540
/// Clear the first matching callback and shorten the array only for a trailing match.
pub fn unregister_post_process_function(e: &mut Engine, function: u32) {
    let array = Ptr::<NiTArray>::new(e.mem.u32(POST_PROCESS_FUNCTIONS));
    let size = u32::from(e.get(array, NiTArray::m_usSize));
    let base = e.get(array, NiTArray::m_pBase);
    let Some(index) =
        (0..size).find(|&index| e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == function)
    else {
        return;
    };
    if index >= u32::from(e.get(array, NiTArray::m_usSize)) {
        return;
    }
    let slot = e
        .get(array, NiTArray::m_pBase)
        .wrapping_add(index.wrapping_mul(4));
    let old = e.mem.u32(slot);
    e.mem.set_u32(slot, 0);
    if old != 0 {
        let count = e.get(array, NiTArray::m_usESize);
        e.set(array, NiTArray::m_usESize, count.wrapping_sub(1));
    }
    let last = e.get(array, NiTArray::m_usSize).wrapping_sub(1);
    if index == u32::from(last) {
        e.set(array, NiTArray::m_usSize, last);
    }
}

// Typed from 00a635b0
/// `NiStream::RegisterObjects` (Xbox PDB): asks every top-level object to register itself and
/// its children with this stream (virtual function `+0x54`, `RegisterStreamables`). The count is
/// read again after each call.
pub fn register_objects(e: &mut Engine, this: Ptr<NiStream>) {
    let top = this.at(NiStream::m_kTopObjects);
    let mut index = 0u32;
    while index < e.get(top, NiTLargeArray::m_uiSize) {
        let base = e.get(top, NiTLargeArray::m_pBase);
        let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        e.vcall(object, OBJECT_SLOT_REGISTER_STREAMABLES, &args![this]);
        index += 1;
    }
}

// Typed from 00a635e0
/// `NiStream::Save` (Xbox PDB) to a memory buffer: saves into an empty `NiMemStream` (a
/// 0x24-byte local) through virtual function `+0x10`, writes the end of the written data
/// (`+0x18`) to `*size` and takes the stream's buffer into `*buffer`. Returns the save's result.
pub fn save_to_buffer(e: &mut Engine, this: Ptr<NiStream>, buffer: Ptr, size: Ptr) -> u8 {
    e.with_stack(0x24, |e, memory_stream| {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2ff0,
            crate::crt::ni_system::mem_stream_construct(e, memory_stream)
        );
        let saved = e.vcall(this.addr(), SLOT_SAVE, &args![memory_stream]).u8();
        let end = e.mem.u32(memory_stream.addr().wrapping_add(0x18));
        e.mem.set_u32(size.addr(), end);
        let data = typed_call!(
            crate::crt::FAMILY,
            0x00aa_2d60,
            crate::crt::ni_mem_stream::take_buffer(e, memory_stream.cast())
        );
        e.mem.set_u32(buffer.addr(), data);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2d30,
            crate::crt::ni_mem_stream::destructor(e, memory_stream.cast())
        );
        saved
    })
}

// Typed from 00a63630
/// Split the dotted version and pack successive components from the high byte down.
pub fn get_version_from_string(e: &mut Engine, text: Ptr) -> u32 {
    e.with_stack(0x14, |e, locals| {
        let copy = locals;
        let context = locals.byte_add(0x10);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, copy, 0x10u32, text)
        );
        let mut shift: u32 = 0x18;
        let mut version = 0u32;
        let mut token = typed_call!(
            crate::crt::FAMILY,
            0x00ec_c5f8,
            crate::crt::stdio_b::strtok_s(e, copy, Ptr::new(TEXT_DOT), context)
        )
        .addr();
        while token != 0 {
            let number = typed_call!(
                crate::crt::FAMILY,
                0x00ec_a6d3,
                crate::crt::str2::atol(e, Ptr::new(token))
            ) as u32;
            version |= number << (shift & 31);
            shift = shift.wrapping_sub(8);
            token = typed_call!(
                crate::crt::FAMILY,
                0x00ec_c5f8,
                crate::crt::stdio_b::strtok_s(e, Ptr::NULL, Ptr::new(TEXT_DOT), context)
            )
            .addr();
        }
        version
    })
}

// Typed from 00a636b0
/// Hands out the default path once: while `bUseDefaultPath` is set, copies the stream's file
/// path (at most 0x103 characters) into the 0x104-byte buffer and clears the flag. The second
/// stack word is not read.
pub fn take_default_path(e: &mut Engine, this: Ptr<NiStream>, buffer: Ptr, _unused: u32) -> bool {
    if e.mem.u8(USE_DEFAULT_PATH) == 0 {
        return false;
    }
    let path = this.byte_add(NiStream::m_acFilePath.off);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_8d5f,
        crate::crt::string::strncpy_s(e, buffer.addr(), 0x104u32, path.addr(), 0x103u32)
    );
    e.mem.set_u8(USE_DEFAULT_PATH, 0);
    true
}

// Typed from 00a636f0
/// Sets the stream's file path: a non-empty text is copied (at most 0x103 characters) and
/// standardized (`NiPath::Standardize`); a null or empty one empties the path.
pub fn set_file_path(e: &mut Engine, this: Ptr<NiStream>, path: Ptr) {
    copy_file_path(e, this, path);
}

// The file load and save paths inline this copy and normalization.
fn copy_file_path(e: &mut Engine, this: Ptr<NiStream>, path: Ptr) {
    let destination = this.byte_add(NiStream::m_acFilePath.off);
    if !path.is_null() && e.mem.u8(path.addr()) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(e, destination.addr(), 0x104u32, path.addr(), 0x103u32)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2a00,
            crate::crt::ni_path::standardize(e, destination)
        );
    } else {
        e.mem.set_u8(destination.addr(), 0);
    }
}

// Typed from 00a63730
/// Update the array bounds and occupancy, retaining the replacement before releasing the old
/// handle.
pub fn fixed_strings_set_at(e: &mut Engine, this: Ptr<NiTLargeArray>, index: u32, value: Ptr) {
    let used = e.get(this, NiTLargeArray::m_uiSize);
    if index >= used {
        e.set(this, NiTLargeArray::m_uiSize, index.wrapping_add(1));
        if e.mem.u32(value.addr()) != empty_handle(e) {
            let count = e.get(this, NiTLargeArray::m_uiESize);
            e.set(this, NiTLargeArray::m_uiESize, count.wrapping_add(1));
        }
    } else {
        let empty = empty_handle(e);
        let occupied = e.mem.u32(value.addr()) != empty;
        let base = e.get(this, NiTLargeArray::m_pBase);
        let was_occupied = e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) != empty;
        if occupied != was_occupied {
            let count = e.get(this, NiTLargeArray::m_uiESize);
            let count = if occupied {
                count.wrapping_add(1)
            } else {
                count.wrapping_sub(1)
            };
            e.set(this, NiTLargeArray::m_uiESize, count);
        }
    }
    let base = e.get(this, NiTLargeArray::m_pBase);
    let handle = e.mem.u32(value.addr());
    let slot = base.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(slot) != handle {
        if handle != empty_handle(e) {
            handle_add_ref(e, handle);
        }
        let old = e.mem.u32(slot);
        if old != empty_handle(e) {
            handle_release(e, old);
        }
        e.mem.set_u32(slot, handle);
    }
}

// Typed from 00a637d0
/// `NiTLargeObjectArray<NiFixedString>::RemoveAll` (instance in this unit): every non-empty
/// element is replaced by the empty string (its reference dropped), and the size and the count
/// of used elements go to 0. The temporary `NiFixedString` of each assignment is destroyed
/// against the empty handle as it reads then.
pub fn fixed_strings_remove_all(e: &mut Engine, this: Ptr<NiTLargeArray>) {
    if e.get(this, NiTLargeArray::m_uiSize) != 0 {
        let mut empty = empty_handle(e);
        let mut index = 0u32;
        loop {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let handle = e.mem.u32(slot);
            let temporary = empty;
            if handle != empty {
                handle_release(e, handle);
                e.mem.set_u32(slot, empty);
                empty = empty_handle(e);
                if temporary != empty {
                    handle_release(e, temporary);
                    empty = empty_handle(e);
                }
            }
            index = index.wrapping_add(1);
            if index >= e.get(this, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
    e.set(this, NiTLargeArray::m_uiSize, 0);
    e.set(this, NiTLargeArray::m_uiESize, 0);
}

// Typed from 00a63840
/// The hash function of the pointer maps: the key modulo the number of buckets. A map without
/// buckets divides by zero, as the processor would trap on.
pub fn pointer_map_hash(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32) -> u32 {
    key % e.get(this, NiTPointerMap::m_uiHashSize)
}

// ---------------------------------------------------------------------------
// Part 2: the maps' destructors and nodes, the loads and saves through a file, the save tables,
// the object arrays and the link ids.

/// Writes `bytes` from `buffer` to the stream being saved.
fn write_from(e: &mut Engine, this: Ptr<NiStream>, buffer: u32, bytes: u32, element_size: u32) {
    let stream = e.get(this, NiStream::m_pkOstr);
    stream_transfer(
        e,
        stream,
        STREAM_WRITE_FUNCTION,
        buffer,
        bytes,
        element_size,
    );
}

/// Reads `bytes` into `buffer` from the stream being loaded.
fn read_into(e: &mut Engine, this: Ptr<NiStream>, buffer: u32, bytes: u32, element_size: u32) {
    let stream = e.get(this, NiStream::m_pkIstr);
    stream_transfer(e, stream, STREAM_READ_FUNCTION, buffer, bytes, element_size);
}

/// Calls the stream's read or write function pointer once (`function(stream, buffer, bytes,
/// element sizes, 1)`, `sizes` pointing at a local with `element_size`) and adds the byte count it
/// returns to the stream's position.
fn stream_transfer(
    e: &mut Engine,
    stream: u32,
    member: u32,
    buffer: u32,
    bytes: u32,
    element_size: u32,
) {
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), element_size);
        let function = e.mem.u32(stream.wrapping_add(member));
        let done = e
            .call(function, &args![stream, buffer, bytes, sizes, 1u32])
            .u32();
        let position = e.mem.u32(stream.wrapping_add(4));
        e.mem
            .set_u32(stream.wrapping_add(4), position.wrapping_add(done));
    });
}

/// Reads a four-byte value into a zeroed local.
fn read_u32(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    e.with_stack(4, |e, local| {
        read_into(e, this, local.addr(), 4, 4);
        e.mem.u32(local.addr())
    })
}

/// Writes a four-byte value held in a local.
fn write_u32(e: &mut Engine, this: Ptr<NiStream>, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        write_from(e, this, local.addr(), 4, 4);
    });
}

/// `MemoryManager::Allocate` on the singleton.
fn manager_allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32()
}

/// `MemoryManager::Deallocate` on the singleton (what `operator delete` does).
fn manager_deallocate(e: &mut Engine, block: u32) {
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// `InterlockedIncrement` of the reference count at `+4`.
fn add_ref(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// `InterlockedDecrement` of the reference count at `+4`; `DeleteThis` (slot 4) runs when it
/// reaches zero.
fn release(e: &mut Engine, object: u32) {
    if object == 0 {
        return;
    }
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if count == 0 {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Appends a value to a `NiTPrimitiveSet<unsigned int>`: doubles the capacity (1 from 0) through
/// `Realloc` when it is full.
fn set_add(e: &mut Engine, set: Ptr<NiTPrimitiveSet>, read_value: impl FnOnce(&Engine) -> u32) {
    let capacity = e.get(set, NiTPrimitiveSet::m_uiAlloced);
    if e.get(set, NiTPrimitiveSet::m_uiUsed) == capacity {
        let grown = if capacity == 0 {
            1
        } else {
            capacity.wrapping_add(capacity)
        };
        typed_call!(
            crate::misc_arrays::FAMILY,
            0x00a3_11e0,
            crate::misc_arrays::arrays::resize_word_set(e, set.addr(), grown)
        );
    }
    let used = e.get(set, NiTPrimitiveSet::m_uiUsed);
    let base = e.get(set, NiTPrimitiveSet::m_pBase);
    let value = read_value(e);
    e.mem
        .set_u32(base.wrapping_add(used.wrapping_mul(4)), value);
    let used = e.get(set, NiTPrimitiveSet::m_uiUsed);
    e.set(set, NiTPrimitiveSet::m_uiUsed, used.wrapping_add(1));
}

/// The inlined `NiTLargePrimitiveArray<unsigned int>::SetAt` of the object sizes: grows the used
/// size to `index + 1` when the index is past it, keeps the count of non-zero elements, stores the
/// value.
fn sizes_set_at(e: &mut Engine, sizes: Ptr<NiTLargeArray>, index: u32, value: u32) {
    let used = e.get(sizes, NiTLargeArray::m_uiSize);
    let base = e.get(sizes, NiTLargeArray::m_pBase);
    let count = e.get(sizes, NiTLargeArray::m_uiESize);
    if index >= used {
        e.set(sizes, NiTLargeArray::m_uiSize, index.wrapping_add(1));
        if value != 0 {
            e.set(sizes, NiTLargeArray::m_uiESize, count.wrapping_add(1));
        }
    } else {
        let old = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if value != 0 {
            if old == 0 {
                e.set(sizes, NiTLargeArray::m_uiESize, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.set(sizes, NiTLargeArray::m_uiESize, count.wrapping_sub(1));
        }
    }
    let base = e.get(sizes, NiTLargeArray::m_pBase);
    e.mem
        .set_u32(base.wrapping_add(index.wrapping_mul(4)), value);
}

/// What the scalar deleting destructors share after their body: frees the object through the
/// memory manager when bit 0 of the flags is set.
fn delete_if_flagged(e: &mut Engine, this: u32, flags: u32) {
    if flags & 1 != 0 {
        manager_deallocate(e, this);
    }
}

/// The body both string-keyed pointer-map destructors share: when the map copies its keys
/// (`+0x10`), frees every node's key (`+4`) bucket by bucket.
fn free_copied_keys(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    if e.mem.u8(this.addr().wrapping_add(MAP_COPY_KEYS)) == 0 {
        return;
    }
    let mut bucket = 0u32;
    while bucket < e.get(this, NiTPointerMap::m_uiHashSize) {
        let table = e.get(this, NiTPointerMap::m_ppkHashTable);
        let mut node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        while node != 0 {
            let key = e.mem.u32(node.wrapping_add(4));
            let next = e.mem.u32(node);
            super::helpers::ni_free(e, key);
            node = next;
        }
        bucket += 1;
    }
}

/// A string map's destructor body: frees the copied keys under `base`, then `RemoveAll` under the
/// `middle` and `root` virtual tables, then the bucket array.
fn string_map_destruct(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    base: u32,
    middle: u32,
    root: u32,
) {
    e.mem.set_u32(this.addr(), base);
    free_copied_keys(e, this);
    remove_all_twice(e, this, middle, root);
}

/// `RemoveAll` under each of two virtual tables, then the bucket array freed.
fn remove_all_twice(e: &mut Engine, this: Ptr<NiTPointerMap>, first: u32, second: u32) {
    e.mem.set_u32(this.addr(), first);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, this.cast())
    );
    remove_all_once(e, this, second);
}

/// `RemoveAll` under one virtual table, then the bucket array freed.
fn remove_all_once(e: &mut Engine, this: Ptr<NiTPointerMap>, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, this.cast())
    );
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    super::helpers::ni_free(e, table);
}

// Typed from 00a63850
/// The destructor body of `NiTStringTemplateMap<NiTPointerMap<char const*, NiObject*(*)()>, ..>`
/// (the loader map): frees the copied keys, then runs the base destructors one level at a time
/// (each writes its virtual table first, as the compiler does, and removes all nodes) and frees
/// the bucket array.
pub fn loader_map_destruct(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    string_map_destruct(
        e,
        this,
        LOADER_MAP_BASE_VTABLE,
        LOADER_MAP_MIDDLE_VTABLE,
        LOADER_MAP_ROOT_VTABLE,
    );
}

// Typed from 00a638c0
/// `NiTPointerMap<char const*, unsigned short>::DeleteItem` (Xbox PDB): gives a node back to the
/// shared pool of twelve-byte nodes. Under the pool lock the node's value (`u16` at `+8`) and key
/// (`+4`) are cleared and it is pushed on the free list; the lock count goes down and the owner is
/// cleared at zero. The map itself (`ECX`) is not used.
pub fn name_map_delete_item(e: &mut Engine, _this: Ptr<NiTPointerMap>, item: Ptr) {
    e.mem.set_u16(item.addr().wrapping_add(8), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(POOL_LOCK), 0u32)
    );
    e.mem.set_u32(item.addr().wrapping_add(4), 0);
    let head = e.mem.u32(POOL_FREE_LIST);
    e.mem.set_u32(item.addr(), head);
    let count = e.mem.u32(POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(POOL_LOCK_COUNT, count);
    e.mem.set_u32(POOL_FREE_LIST, item.addr());
    if count == 0 {
        e.mem.set_u32_release(POOL_LOCK, 0);
    }
}

// Typed from 00a63910
/// The destructor body of `NiTStringTemplateMap<NiTPointerMap<char const*, unsigned short>,
/// unsigned short>` (the type name map of the save): the loader map's with this map's tables.
pub fn name_map_destruct(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    string_map_destruct(
        e,
        this,
        NAME_MAP_BASE_VTABLE,
        NAME_MAP_MIDDLE_VTABLE,
        NAME_MAP_ROOT_VTABLE,
    );
}

// Typed from 00a63980
/// `NiTStringTemplateMap<NiTPointerMap<char const*, unsigned short>, unsigned short>::SetValue`
/// (Xbox PDB): fills a node. A map that copies its keys (`+0x10`) allocates a copy of the key
/// (`strcpy_s` into the Ni allocator's block); the value is the low 16 bits of the third word.
pub fn name_map_set_value(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    item: Ptr,
    key: u32,
    value: u16,
) {
    if e.mem.u8(this.addr().wrapping_add(MAP_COPY_KEYS)) != 0 {
        let mut length = 0u32;
        while e.mem.u8(key.wrapping_add(length)) != 0 {
            length += 1;
        }
        let size = length.wrapping_add(1);
        let copy = super::helpers::ni_alloc(e, size);
        e.mem.set_u32(item.addr().wrapping_add(4), copy);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(key))
        );
    } else {
        e.mem.set_u32(item.addr().wrapping_add(4), key);
    }
    e.mem.set_u16(item.addr().wrapping_add(8), value);
}

// Typed from 00a639e0
/// The scalar deleting destructor of the loader map's root class: its virtual table, `RemoveAll`,
/// the bucket array freed, and the object freed when bit 0 of `flags` is set. Returns `this`.
pub fn loader_map_root_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_once(e, this, LOADER_MAP_ROOT_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63a20
/// The scalar deleting destructor of the loader map's middle class: `RemoveAll` under the middle
/// and the root virtual tables, the bucket array and the object as above.
pub fn loader_map_middle_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_twice(e, this, LOADER_MAP_MIDDLE_VTABLE, LOADER_MAP_ROOT_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63a60
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, char const*, unsigned short>`'s scalar deleting
/// destructor (Xbox PDB): the name map's root virtual table, `RemoveAll`, the bucket array freed,
/// the object freed when bit 0 of `flags` is set.
pub fn name_map_root_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_once(e, this, NAME_MAP_ROOT_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63aa0
/// `NiTPointerMap<char const*, unsigned short>`'s scalar deleting destructor (Xbox PDB):
/// `RemoveAll` under the name map's middle and root virtual tables, then as above.
pub fn name_map_middle_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_twice(e, this, NAME_MAP_MIDDLE_VTABLE, NAME_MAP_ROOT_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63ae0
/// Allocates an array of `count` `NiFixedString`s the way `new[]` does: the count in front, the
/// elements constructed through the vector constructor iterator. Returns the first element, null
/// when the allocation fails. The byte size saturates to `0xffffffff` on overflow.
pub fn new_fixed_strings(e: &mut Engine, count: u32) -> u32 {
    let total = count.saturating_mul(4).saturating_add(4);
    let block = manager_allocate(e, total);
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let first = block.wrapping_add(4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            first,
            4u32,
            count as i32,
            FIXED_STRING_CONSTRUCTOR
        )
    );
    first
}

// Typed from 00a63b30
/// The scalar deleting destructor of the groups array's base class: its virtual table, the
/// element array freed, the object freed when bit 0 of `flags` is set. Returns `this`.
pub fn groups_array_delete(e: &mut Engine, this: Ptr<NiTArray>, flags: u32) -> Ptr<NiTArray> {
    let base = e.get(this, NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), GROUPS_ARRAY_BASE_VTABLE);
    super::helpers::ni_free(e, base);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63b60
/// The scalar deleting destructor of the registration map's base class: its virtual table,
/// `RemoveAll`, the bucket array freed, the object freed when bit 0 of `flags` is set.
pub fn register_map_base_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_once(e, this, REGISTER_MAP_BASE_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a63ba0
/// The scalar deleting destructor of the registration map (the type of `m_kRegisterMap`):
/// `RemoveAll` under its virtual table and its base's, then as above.
pub fn register_map_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    remove_all_twice(e, this, REGISTER_MAP_VTABLE, REGISTER_MAP_BASE_VTABLE);
    delete_if_flagged(e, this.addr(), flags);
    this
}

/// What the loads and saves through a path start with: the standardized path as the stream's
/// file name and, when not empty, as its file path; then the file opened with `mode`.
fn open_file(e: &mut Engine, this: Ptr<NiStream>, path: Ptr, mode: u32) -> u32 {
    let name = this.byte_add(NiStream::m_acFileName.off);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, name, 0x104u32, path)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_2a00,
        crate::crt::ni_path::standardize(e, name)
    );
    copy_file_path(e, this, name);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, name.addr(), mode, 0x8000u32)
    )
}

// Typed from 00a63be0
/// `NiStream::Load` (Xbox PDB) from a file path: stores the standardized path as the stream's
/// file name and, when not empty, as its file path, opens the file (`NiFile::GetFile(name, 0,
/// 0x8000)`) and, when it opens and says it is usable, loads from it through virtual function
/// `+4` and deletes it. Otherwise the error is 1, "Cannot open file.", and the result false.
pub fn load_from_file(e: &mut Engine, this: Ptr<NiStream>, path: Ptr) -> u8 {
    let file = open_file(e, this, path, 0);
    if file != 0 {
        if e.vcall(file, STREAM_SLOT_IS_VALID, &args![]).bool() {
            let loaded = e.vcall(this.addr(), SLOT_LOAD, &args![file]).u8();
            e.vcall(file, 0, &args![1u32]);
            return loaded;
        }
        e.vcall(file, 0, &args![1u32]);
    }
    e.set(this, NiStream::m_uiLastError, ERROR_CANNOT_OPEN);
    let message = this.byte_add(NiStream::m_acLastErrorMessage.off);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(
            e,
            message,
            ERROR_MESSAGE_SIZE,
            Ptr::new(TEXT_CANNOT_OPEN_FILE)
        )
    );
    0
}

// Typed from 00a63cb0
/// Marks an object and everything below it: the flags word at `+0x30` gets bit 4 cleared and bits
/// 1 to 3 set, then the same for each non-null child of the node the object answers to virtual
/// function `+0xc` (`AsNode`; the child count is the `u16` at `+0xa6`, the children at `+0xa0`,
/// both read again each pass). The stream (`ECX`) is only passed on.
pub fn mark_subtree(e: &mut Engine, this: Ptr<NiStream>, object: Ptr) {
    let flags_at = object.addr().wrapping_add(0x30);
    let flags = e.mem.u32(flags_at);
    e.mem.set_u32(flags_at, (flags & 0xffff_ffef) | 0xe);
    let node = e.vcall(object.addr(), OBJECT_SLOT_AS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node.wrapping_add(0xa6))) {
        let children = e.mem.u32(node.wrapping_add(0xa0));
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(
                super::FAMILY,
                0x00a6_3cb0,
                mark_subtree(e, this, Ptr::new(child))
            );
        }
        index += 1;
    }
}

// Typed from 00a63d10
/// For files older than version `0x0401000c`, marks ([`mark_subtree`]) every loaded object whose
/// class chain (virtual function `+8`, then the base class link at `+4`) reaches `NiNode`'s class
/// record and whose word at `+0x18` is 0.
pub fn fix_old_node_flags(e: &mut Engine, this: Ptr<NiStream>) {
    if e.get(this, NiStream::m_uiNifFileVersion) >= 0x0401_000c {
        return;
    }
    let objects = this.at(NiStream::m_kObjects);
    let mut index = 0u32;
    while index < e.get(objects, NiTLargeArray::m_uiSize) {
        let base = e.get(objects, NiTLargeArray::m_pBase);
        let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if object != 0 {
            let mut class = e.vcall(object, OBJECT_SLOT_GET_RTTI, &args![]).u32();
            while class != 0 {
                if class == NODE_CLASS_RECORD {
                    if e.mem.u32(object.wrapping_add(0x18)) == 0 {
                        typed_call!(
                            super::FAMILY,
                            0x00a6_3cb0,
                            mark_subtree(e, this, Ptr::new(object))
                        );
                    }
                    break;
                }
                class = e.mem.u32(class.wrapping_add(4));
            }
        }
        index += 1;
    }
}

// Typed from 00a63d80
/// Write the root count, then dispatch a link write for each root.
pub fn save_top_level_objects(e: &mut Engine, this: Ptr<NiStream>) {
    let top = this.at(NiStream::m_kTopObjects);
    let count = e.get(top, NiTLargeArray::m_uiSize);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), count);
        write_from(e, this, local.addr(), 4, 4);
        let mut index = 0u32;
        while index < e.mem.u32(local.addr()) {
            let base = e.get(top, NiTLargeArray::m_pBase);
            let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            e.vcall(this.addr(), SLOT_SAVE_LINK_ID, &args![object]);
            index += 1;
        }
    });
}

// Typed from 00a63df0
/// Reserve a zero word per object and return the starting output position.
pub fn pre_save_object_size_table(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    let stream = e.get(this, NiStream::m_pkOstr);
    let position = e.vcall(stream, STREAM_SLOT_GET_POSITION, &args![]).u32();
    let objects = this.at(NiStream::m_kObjects);
    e.with_stack(4, |e, placeholder| {
        e.mem.set_u32(placeholder.addr(), 0);
        let mut index = 0u32;
        while index < e.get(objects, NiTLargeArray::m_uiSize) {
            write_from(e, this, placeholder.addr(), 4, 4);
            index += 1;
        }
    });
    position
}

// Typed from 00a63e60
/// Seek back to the reserved table and fill in the measured object sizes.
pub fn save_object_size_table(e: &mut Engine, this: Ptr<NiStream>, position: u32) -> bool {
    let stream = e.get(this, NiStream::m_pkOstr);
    let current = e.vcall(stream, STREAM_SLOT_GET_POSITION, &args![]).u32();
    let stream = e.get(this, NiStream::m_pkOstr);
    e.vcall(
        stream,
        STREAM_SLOT_SEEK,
        &args![position.wrapping_sub(current)],
    );
    let sizes = this.at(NiStream::m_kObjectSizes);
    let mut index = 0u32;
    while index < e.get(sizes, NiTLargeArray::m_uiSize) {
        let base = e.get(sizes, NiTLargeArray::m_pBase);
        let size = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        write_u32(e, this, size);
        index += 1;
    }
    true
}

// Typed from 00a63ee0
/// Write the count and maximum string length before the length-prefixed strings.
pub fn save_fixed_strings(e: &mut Engine, this: Ptr<NiStream>) {
    let strings = this.at(NiStream::m_kFixedStrings);
    let count = e.get(strings, NiTLargeArray::m_uiSize);
    write_u32(e, this, count);
    let mut longest = 0u32;
    if e.get(strings, NiTLargeArray::m_uiSize) != 0 {
        let mut counter = 0u32;
        let mut index = 0u32;
        loop {
            let base = e.get(strings, NiTLargeArray::m_pBase);
            let handle = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if handle != empty_handle(e) {
                longest = longest.max(e.mem.u32(handle.wrapping_sub(4)));
            }
            counter = counter.wrapping_add(1);
            index = counter & 0xffff;
            if index >= e.get(strings, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
    write_u32(e, this, longest);
    if e.get(strings, NiTLargeArray::m_uiSize) != 0 {
        let mut counter = 0u32;
        let mut index = 0u32;
        loop {
            let base = e.get(strings, NiTLargeArray::m_pBase);
            let handle = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            let length = if handle == empty_handle(e) {
                0
            } else {
                e.mem.u32(handle.wrapping_sub(4))
            };
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), length);
                write_from(e, this, local.addr(), 4, 4);
                let length = e.mem.u32(local.addr());
                write_from(e, this, handle, length, 1);
            });
            counter = counter.wrapping_add(1);
            index = counter & 0xffff;
            if index >= e.get(strings, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
}

// Typed from 00a64010
/// Omit the reserved group at index zero when writing group counts and sizes.
pub fn save_groups(e: &mut Engine, this: Ptr<NiStream>) {
    let groups = this.at(NiStream::m_kGroups);
    let count = u32::from(e.get(groups, NiTArray::m_usSize));
    write_u32(e, this, count.wrapping_sub(1));
    if 1 < e.get(groups, NiTArray::m_usSize) {
        let mut index = 1u32;
        loop {
            let base = e.get(groups, NiTArray::m_pBase);
            let group = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            let first = e.mem.u32(group);
            write_u32(e, this, first);
            index += 1;
            if index >= u32::from(e.get(groups, NiTArray::m_usSize)) {
                break;
            }
        }
    }
}

// Typed from 00a640b0
/// `NiStream::Save` (Xbox PDB) to a file path: like [`load_from_file`] (the file is opened with
/// `NiFile::GetFile(name, 1, 0x8000)` and saved to through virtual function `+0x10`), but a file
/// that cannot be opened only makes it return false, with no error recorded.
pub fn save_to_file(e: &mut Engine, this: Ptr<NiStream>, path: Ptr) -> u8 {
    let file = open_file(e, this, path, 1);
    if file == 0 {
        return 0;
    }
    if !e.vcall(file, STREAM_SLOT_IS_VALID, &args![]).bool() {
        e.vcall(file, 0, &args![1u32]);
        return 0;
    }
    let saved = e.vcall(this.addr(), SLOT_SAVE, &args![file]).u8();
    e.vcall(file, 0, &args![1u32]);
    saved
}

// Typed from 00a64160
/// Writes a C string: its length (0 for a null pointer), then, when it is not 0, the characters
/// without the terminator.
pub fn save_c_string(e: &mut Engine, this: Ptr<NiStream>, string: u32) {
    let mut length = 0u32;
    if string != 0 {
        while e.mem.u8(string.wrapping_add(length)) != 0 {
            length += 1;
        }
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), length);
        write_from(e, this, local.addr(), 4, 4);
        let length = e.mem.u32(local.addr());
        if length != 0 {
            write_from(e, this, string, length, 1);
        }
    });
}

// Typed from 00a641f0
/// Write the table index of the handle, including the sentinel for a missing string.
pub fn save_fixed_string(e: &mut Engine, this: Ptr<NiStream>, string: Ptr) {
    if e.mem.u32(string.addr()) == empty_handle(e) {
        write_from(e, this, NO_STRING_INDEX, 4, 4);
        return;
    }
    let index = typed_call!(
        super::FAMILY,
        0x00a6_33f0,
        fixed_string_index(e, this, string)
    );
    write_u32(e, this, index);
}

// Typed from 00a64250
/// Release the objects in the used slots and reset both array counts.
pub fn object_array_remove_all(e: &mut Engine, this: Ptr<NiTLargeArray>) {
    let mut index = 0u32;
    while index < e.get(this, NiTLargeArray::m_uiSize) {
        let base = e.get(this, NiTLargeArray::m_pBase);
        let slot = base.wrapping_add(index.wrapping_mul(4));
        let object = e.mem.u32(slot);
        if object != 0 {
            release(e, object);
            e.mem.set_u32(slot, 0);
        }
        index += 1;
    }
    e.set(this, NiTLargeArray::m_uiESize, 0);
    e.set(this, NiTLargeArray::m_uiSize, 0);
}

// Typed from 00a643e0
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, char const*, unsigned short>::SetAt` (Xbox
/// PDB): sets the value of a key. The hash and the comparison are virtual functions of the map
/// (`+4`, `+8`); an existing node keeps its key when the map copies keys, otherwise gets the new
/// one. A new node comes from the pool (on the map's allocator at `+0xc`), is filled by
/// `SetValue` (`+0xc`) and put at the head of its bucket.
pub fn name_map_set_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, value: u32) {
    let hash = e.vcall(this.addr(), MAP_SLOT_HASH, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut node = e.mem.u32(table.wrapping_add(hash.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node.wrapping_add(4));
        let equal = e
            .vcall(this.addr(), MAP_SLOT_KEYS_EQUAL, &args![key, node_key])
            .bool();
        if equal {
            if e.mem.u8(this.addr().wrapping_add(MAP_COPY_KEYS)) == 0 {
                e.mem.set_u32(node.wrapping_add(4), key);
            }
            e.mem.set_u16(node.wrapping_add(8), low16(value));
            return;
        }
        node = e.mem.u32(node);
    }
    let allocator = this.addr().wrapping_add(0xc);
    let item = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(allocator))
    )
    .addr();
    e.vcall(this.addr(), MAP_SLOT_SET_VALUE, &args![item, key, value]);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let head = e.mem.u32(table.wrapping_add(hash.wrapping_mul(4)));
    e.mem.set_u32(item, head);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    e.mem
        .set_u32(table.wrapping_add(hash.wrapping_mul(4)), item);
    let count = e.get(this, NiTPointerMap::m_uiCount);
    e.set(this, NiTPointerMap::m_uiCount, count.wrapping_add(1));
}

/// Enters the stream clean-up critical section.
fn enter_cleanup(e: &mut Engine) {
    e.call(ENTER_CRITICAL_SECTION, &args![CLEANUP_CRITICAL_SECTION]);
}

/// Leaves the stream clean-up critical section.
fn leave_cleanup(e: &mut Engine) {
    e.call(LEAVE_CRITICAL_SECTION, &args![CLEANUP_CRITICAL_SECTION]);
}

// Typed from 00a644f0
/// Clear roots, pooled strings and object sizes while holding the cleanup lock.
pub fn remove_all_objects(e: &mut Engine, this: Ptr<NiStream>) {
    enter_cleanup(e);
    typed_call!(
        super::FAMILY,
        0x00a6_4250,
        object_array_remove_all(e, this.at(NiStream::m_kTopObjects))
    );
    typed_call!(
        super::FAMILY,
        0x00a6_37d0,
        fixed_strings_remove_all(e, this.at(NiStream::m_kFixedStrings))
    );
    let sizes = this.at(NiStream::m_kObjectSizes);
    let mut index = 0u32;
    while index < e.get(sizes, NiTLargeArray::m_uiSize) {
        let base = e.get(sizes, NiTLargeArray::m_pBase);
        e.mem.set_u32(base.wrapping_add(index.wrapping_mul(4)), 0);
        index += 1;
    }
    e.set(sizes, NiTLargeArray::m_uiSize, 0);
    e.set(sizes, NiTLargeArray::m_uiESize, 0);
    leave_cleanup(e);
}

// Typed from 00a64550
/// Replace the object at the current load index through the counted array setter.
pub fn change_object(e: &mut Engine, this: Ptr<NiStream>, object: u32) {
    add_ref(e, object);
    let index = e.get(this, NiStream::m_uiLoad);
    e.with_stack(4, |e, holder| {
        e.mem.set_u32(holder.addr(), object);
        let objects = this.at(NiStream::m_kObjects);
        typed_call!(
            super::FAMILY,
            0x00cc_1a10,
            super::bs_stream::set_at(e, objects.cast(), index, holder)
        );
    });
    release(e, object);
}

// Typed from 00a645b0
/// Append the next input word to the link IDs, growing their storage if needed.
pub fn read_link_id(e: &mut Engine, this: Ptr<NiStream>) {
    e.with_stack(4, |e, id| {
        read_into(e, this, id.addr(), 4, 4);
        set_add(e, this.at(NiStream::m_kLinkIDs), |e| e.mem.u32(id.addr()));
    });
}

// Typed from 00a64620
/// Read an ID directly from the input and resolve it without advancing the link cursor.
pub fn resolve_link_id(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    let id = read_u32(e, this);
    if id == u32::MAX {
        return 0;
    }
    let base = e.get(this.at(NiStream::m_kObjects), NiTLargeArray::m_pBase);
    e.mem.u32(base.wrapping_add(id.wrapping_mul(4)))
}

// Typed from 00a64670
/// `NiStream::ReadMultipleLinkIDs` (Xbox PDB): reads a count, records it in the set of block
/// sizes, and reads that many link ids. Answers the count, which `NiFlipController::LoadBinary`
/// (`00a4f6b3`) keeps: the code leaves its count local in `EAX` on both paths.
pub fn read_multiple_link_ids(e: &mut Engine, this: Ptr<NiStream>) -> u32 {
    e.with_stack(4, |e, local| {
        read_into(e, this, local.addr(), 4, 4);
        set_add(e, this.at(NiStream::m_kLinkIDBlocks), |e| {
            e.mem.u32(local.addr())
        });
        let mut count = e.mem.u32(local.addr());
        let mut index = 0u32;
        while index < count {
            typed_call!(super::FAMILY, 0x00a6_45b0, read_link_id(e, this));
            count = e.mem.u32(local.addr());
            index += 1;
        }
        count
    })
}

// Typed from 00a64700
/// Append a block count, growing the block table when it fills.
pub fn set_number_of_link_ids(e: &mut Engine, this: Ptr<NiStream>, count: u32) {
    set_add(e, this.at(NiStream::m_kLinkIDBlocks), |_| count);
}

// Typed from 00a64740
/// Resize the size table and read one word for each object.
pub fn load_object_size_table(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    let sizes = this.at(NiStream::m_kObjectSizes);
    let objects = this.at(NiStream::m_kObjects);
    let count = e.get(objects, NiTLargeArray::m_uiSize);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4280,
        crate::dispatch::unplaced_b_g2::large_array_set_size(
            e,
            crate::word_as(sizes),
            crate::word_as(count)
        )
    );
    let mut index = 0u32;
    while index < e.get(objects, NiTLargeArray::m_uiSize) {
        let size = read_u32(e, this);
        sizes_set_at(e, sizes, index, size);
        index += 1;
    }
    true
}

// ---------------------------------------------------------------------------
// Part 3: the groups, the header, the loads of strings and objects, the stream's construction,
// destruction and its load and save drivers.

/// The low 16 bits of a word, which the exe stores in a 16-bit field.
#[allow(clippy::cast_possible_truncation)]
fn low16(value: u32) -> u16 {
    value as u16
}

/// The low 8 bits of a word, which the exe stores in a byte.
#[allow(clippy::cast_possible_truncation)]
fn low8(value: u32) -> u8 {
    value as u8
}

/// Reads a two-byte value into a zeroed local.
fn read_u16(e: &mut Engine, this: Ptr<NiStream>) -> u16 {
    e.with_stack(4, |e, local| {
        read_into(e, this, local.addr(), 2, 2);
        e.mem.u16(local.addr())
    })
}
/// Writes a two-byte value held in a local.
fn write_u16(e: &mut Engine, this: Ptr<NiStream>, value: u16) {
    e.with_stack(4, |e, local| {
        e.mem.set_u16(local.addr(), value);
        write_from(e, this, local.addr(), 2, 2);
    });
}
/// Records an error: the code, then the message copied with `copy`
/// (`cdecl(destination, 0x104, text)`).
fn set_error(e: &mut Engine, this: Ptr<NiStream>, code: u32, copy: u32, text: u32) {
    e.set(this, NiStream::m_uiLastError, code);
    let message = this.byte_add(NiStream::m_acLastErrorMessage.off);
    if copy == STRCPY_S_FORWARD {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4d80,
            crate::magic::lifecycle::effectitem_query(
                e,
                message,
                ERROR_MESSAGE_SIZE,
                Ptr::new(text)
            )
        );
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, message, ERROR_MESSAGE_SIZE, Ptr::new(text))
        );
    }
}
/// Appends an object to a `NiTLargeArray<NiPointer<NiObject>>`: the array
/// grows by its grow-by when full, and the array holds a counted reference.
fn object_array_append(e: &mut Engine, array: Ptr<NiTLargeArray>, object: u32) {
    let index = e.get(array, NiTLargeArray::m_uiSize);
    if index >= e.get(array, NiTLargeArray::m_uiMaxSize) {
        let grow = e.get(array, NiTLargeArray::m_uiGrowBy);
        typed_call!(
            super::FAMILY,
            0x00a6_4fe0,
            super::bs_stream::resize(e, array.cast(), grow.wrapping_add(index))
        );
    }
    e.with_stack(4, |e, holder| {
        e.mem.set_u32(holder.addr(), object);
        typed_call!(
            super::FAMILY,
            0x00cc_1a10,
            super::bs_stream::set_at(e, array.cast(), index, holder)
        );
    });
}

// Typed from 00a647f0
/// Reserve slot zero and construct groups from the sizes read for the remaining slots.
pub fn load_groups(e: &mut Engine, this: Ptr<NiStream>) {
    let groups = this.at(NiStream::m_kGroups);
    let count = read_u32(e, this).wrapping_add(1);
    typed_call!(
        super::FAMILY,
        0x00a9_0180,
        super::old_screen_space::element_array_set_size(e, groups.cast(), count)
    );
    e.with_stack(4, |e, zero| {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, groups.cast(), 0u32, zero)
        );
    });
    let mut index = 1u32;
    while index < count {
        let size = read_u32(e, this);
        let memory = super::helpers::ni_new(e, 0x10);
        let group = if memory == 0 {
            0
        } else {
            typed_call!(
                crate::geometry::FAMILY,
                0x00a8_a620,
                crate::geometry::nimain_lifecycle::pool_block_construct(e, Ptr::new(memory), size)
            )
            .addr()
        };
        if index < u32::from(e.get(groups, NiTArray::m_usSize)) {
            let base = e.get(groups, NiTArray::m_pBase);
            let old = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            let used = e.get(groups, NiTArray::m_usESize);
            if group == 0 {
                if old != 0 {
                    e.set(groups, NiTArray::m_usESize, used.wrapping_sub(1));
                }
            } else if old == 0 {
                e.set(groups, NiTArray::m_usESize, used.wrapping_add(1));
            }
        } else {
            e.set(groups, NiTArray::m_usSize, low16(index).wrapping_add(1));
            if group != 0 {
                let used = e.get(groups, NiTArray::m_usESize);
                e.set(groups, NiTArray::m_usESize, used.wrapping_add(1));
            }
        }
        let base = e.get(groups, NiTArray::m_pBase);
        e.mem
            .set_u32(base.wrapping_add(index.wrapping_mul(4)), group);
        index += 1;
    }
}

// Typed from 00a64900
/// Store the class constructor in the global loader map and return zero.
pub fn register_loader(e: &mut Engine, name: u32, creator: u32) -> u32 {
    let loaders = e.mem.u32(LOADERS);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_42a0,
        crate::dispatch::object_callbacks::set_at_update_allocate_node(
            e,
            Ptr::new(loaders),
            name,
            creator
        )
    );
    0
}

// Typed from 00a64920
/// Append a callback to the shared postprocessing array and return its index.
pub fn register_post_process_function(e: &mut Engine, function: u32) -> u32 {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), function);
        let array = e.mem.u32(POST_PROCESS_FUNCTIONS);
        typed_call!(
            crate::collision::FAMILY,
            0x00a6_4330,
            crate::collision::union_bv::array_add_first_empty(e, Ptr::new(array), local)
        )
    })
}

// Typed from 00a64940
/// Write the version banner, binary version fields, object count and Bethesda metadata.
pub fn save_header(e: &mut Engine, this: Ptr<NiStream>) {
    let stream = e.get(this, NiStream::m_pkOstr);
    e.vcall(stream, STREAM_SLOT_SET_ENDIAN_SWAP, &args![0u32]);
    let stream = e.get(this, NiStream::m_pkOstr);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1fd0,
        crate::crt::ni_system::write_string(e, Ptr::new(stream), Ptr::new(TEXT_HEADER_LINE))
    );
    write_from(e, this, NIF_MAX_VERSION, 4, 4);
    let endian = this.addr().wrapping_add(NiStream::m_bSaveLittleEndian.off);
    write_from(e, this, endian, 1, 1);
    write_from(e, this, NIF_MAX_USER_VERSION, 4, 4);
    let count = e.get(this.at(NiStream::m_kObjects), NiTLargeArray::m_uiSize);
    write_u32(e, this, count);
    if e.mem.u32(NIF_MAX_USER_VERSION) != 0 {
        let version = this.addr().wrapping_add(NiStream::m_BSStreamHeader.off);
        write_from(e, this, version, 4, 4);
        for field in [
            NiStream::pAuthor.off,
            NiStream::pProcessScript.off,
            NiStream::pExportScript.off,
        ] {
            let text = this.addr().wrapping_add(field);
            let mut length = 0u32;
            while e.mem.u8(text.wrapping_add(length)) != 0 {
                length += 1;
            }
            let prefixed = low8(length).wrapping_add(1);
            e.with_stack(4, |e, local| {
                e.mem.set_u8(local.addr(), prefixed);
                write_from(e, this, local.addr(), 1, 1);
                let length = u32::from(e.mem.u8(local.addr()));
                write_from(e, this, text, length, 1);
            });
        }
    }
    let swap = (e.mem.u8(endian) ^ 1) as u32;
    let stream = e.get(this, NiStream::m_pkOstr);
    e.vcall(stream, STREAM_SLOT_SET_ENDIAN_SWAP, &args![swap]);
}

// Typed from 00a64b80
/// Rebuild the save groups from the objects, starting with a null group.
pub fn prepare_groups(e: &mut Engine, this: Ptr<NiStream>) {
    let groups = this.at(NiStream::m_kGroups);
    typed_call!(
        super::FAMILY,
        0x00a9_0180,
        super::old_screen_space::element_array_set_size(e, groups.cast(), 1u32)
    );
    e.with_stack(4, |e, zero| {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, groups.cast(), 0u32, zero)
        );
    });
    let objects = this.at(NiStream::m_kObjects);
    let mut index = 0u32;
    if e.get(objects, NiTLargeArray::m_uiSize) != 0 {
        loop {
            let base = e.get(objects, NiTLargeArray::m_pBase);
            let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if object != 0 {
                let group = e.vcall(object, OBJECT_SLOT_GET_GROUP, &args![]).u32();
                if group != 0 {
                    let mut known = false;
                    if e.get(groups, NiTArray::m_usSize) != 0 {
                        let mut at = 0u32;
                        let table = e.get(groups, NiTArray::m_pBase);
                        loop {
                            if group == e.mem.u32(table.wrapping_add(at.wrapping_mul(4))) {
                                known = at != 0;
                                break;
                            }
                            at += 1;
                            if at >= u32::from(e.get(groups, NiTArray::m_usSize)) {
                                break;
                            }
                        }
                    }
                    if !known {
                        let size = u32::from(e.get(groups, NiTArray::m_usSize));
                        if u32::from(e.get(groups, NiTArray::m_usMaxSize)) <= size {
                            let grow = u32::from(e.get(groups, NiTArray::m_usGrowBy));
                            typed_call!(
                                super::FAMILY,
                                0x00a9_0180,
                                super::old_screen_space::element_array_set_size(
                                    e,
                                    groups.cast(),
                                    grow.wrapping_add(size)
                                )
                            );
                        }
                        e.with_stack(4, |e, holder| {
                            e.mem.set_u32(holder.addr(), group);
                            typed_call!(
                                crate::scene::FAMILY,
                                0x00ba_3aa0,
                                crate::scene::frame::texture_array_set_at(
                                    e,
                                    groups.cast(),
                                    size,
                                    holder
                                )
                            );
                        });
                        e.mem.set_u32(group, 0);
                    }
                }
            }
            index += 1;
            if index >= e.get(objects, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
    let mut index = 0u32;
    if e.get(objects, NiTLargeArray::m_uiSize) != 0 {
        loop {
            let base = e.get(objects, NiTLargeArray::m_pBase);
            let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if object != 0 {
                let group = e.vcall(object, OBJECT_SLOT_GET_GROUP, &args![]).u32();
                if group != 0 {
                    let before = e.mem.u32(group);
                    let size = e
                        .vcall(object, OBJECT_SLOT_GET_BLOCK_ALLOCATION_SIZE, &args![])
                        .u32();
                    e.mem.set_u32(group, size.wrapping_add(before));
                }
            }
            index += 1;
            if index >= e.get(objects, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
}

// Typed from 00a64ca0
/// Release the loaded objects and reset the link tables and cursors under the cleanup lock.
pub fn free_load_data(e: &mut Engine, this: Ptr<NiStream>) {
    enter_cleanup(e);
    typed_call!(
        super::FAMILY,
        0x00a6_4250,
        object_array_remove_all(e, this.at(NiStream::m_kObjects))
    );
    reset_link_data(e, this);
    leave_cleanup(e);
}

/// Sets the used counts of the two sets of link data and both link indices
/// to 0.
fn reset_link_data(e: &mut Engine, this: Ptr<NiStream>) {
    e.set(this.at(NiStream::m_kLinkIDs), NiTPrimitiveSet::m_uiUsed, 0);
    e.set(
        this.at(NiStream::m_kLinkIDBlocks),
        NiTPrimitiveSet::m_uiUsed,
        0,
    );
    e.set(this, NiStream::m_uiLinkIndex, 0);
    e.set(this, NiStream::m_uiLinkBlockIndex, 0);
}

// Typed from 00a64ce0
/// Allocate space for the length-prefixed text and its terminator when the length is positive.
pub fn load_c_string(e: &mut Engine, this: Ptr<NiStream>, out: Ptr) {
    e.with_stack(4, |e, local| {
        read_into(e, this, local.addr(), 4, 4);
        let length = e.mem.u32(local.addr());
        if (length as i32) > 0 {
            let text = super::helpers::ni_alloc(e, length.wrapping_add(1));
            let length = e.mem.u32(local.addr());
            e.mem.set_u32(out.addr(), text);
            read_into(e, this, text, length, 1);
            let text = e.mem.u32(out.addr());
            let length = e.mem.u32(local.addr());
            e.mem.set_u8(text.wrapping_add(length), 0);
        } else {
            e.mem.set_u32(out.addr(), 0);
        }
    });
}

// Typed from 00a64d80
/// Read length-prefixed bytes into the caller's buffer and append a null byte.
pub fn load_c_string_into(e: &mut Engine, this: Ptr<NiStream>, destination: u32) {
    e.with_stack(4, |e, local| {
        read_into(e, this, local.addr(), 4, 4);
        let length = e.mem.u32(local.addr());
        read_into(e, this, destination, length, 1);
        let length = e.mem.u32(local.addr());
        e.mem.set_u8(destination.wrapping_add(length), 0);
    });
}

/// Replaces the handle at `*slot` with the pooled string of `text`
/// (`00a5b690`; null for a null `text`) and drops the reference on the old
/// one unless it is the empty string.
fn replace_with_pooled(e: &mut Engine, slot: u32, old: u32, text: u32) {
    let handle = e.call(FIXED_STRING_FROM_CSTRING, &args![text]).u32();
    e.mem.set_u32(slot, handle);
    if old != empty_handle(e) {
        handle_release(e, old);
    }
}

// Typed from 00a64df0
/// Replace the destination handle from the string table, treating all ones as an empty string.
pub fn load_fixed_string(e: &mut Engine, this: Ptr<NiStream>, out: Ptr) {
    let index = read_u32(e, this);
    if index == u32::MAX {
        let old = e.mem.u32(out.addr());
        if old != 0 {
            replace_with_pooled(e, out.addr(), old, 0);
        }
        return;
    }
    let base = e.get(this.at(NiStream::m_kFixedStrings), NiTLargeArray::m_pBase);
    let handle = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
    if e.mem.u32(out.addr()) != handle {
        if handle != empty_handle(e) {
            handle_add_ref(e, handle);
        }
        let current = e.mem.u32(out.addr());
        if current != empty_handle(e) {
            handle_release(e, current);
        }
        e.mem.set_u32(out.addr(), handle);
    }
}

// Typed from 00a64ea0
// Translation incomplete: 00a64ea0 - the /GS stack cookie check (00ec408c) is not translated.
/// Intern the input text, using heap storage for lengths of 1024 bytes or more.
pub fn load_c_string_as_fixed_string(e: &mut Engine, this: Ptr<NiStream>, out: Ptr) {
    let length = read_u32(e, this) as i32;
    if length >= 0x400 {
        let buffer = super::helpers::ni_alloc(e, (length as u32).wrapping_add(1));
        read_into(e, this, buffer, length as u32, 1);
        e.mem.set_u8(buffer.wrapping_add(length as u32), 0);
        let old = e.mem.u32(out.addr());
        if old != buffer {
            replace_with_pooled(e, out.addr(), old, buffer);
        }
        super::helpers::ni_free(e, buffer);
    } else if length > 0 {
        e.with_stack(0x400, |e, local| {
            read_into(e, this, local.addr(), length as u32, 1);
            e.mem.set_u8(local.addr().wrapping_add(length as u32), 0);
            let old = e.mem.u32(out.addr());
            if old != local.addr() {
                replace_with_pooled(e, out.addr(), old, local.addr());
            }
        });
    } else {
        let old = e.mem.u32(out.addr());
        if old != 0 {
            replace_with_pooled(e, out.addr(), old, 0);
        }
    }
}

// Typed from 00a65140
/// Resize the handle array, retaining the surviving prefix and releasing discarded strings.
pub fn fixed_strings_set_size(e: &mut Engine, this: Ptr<NiTLargeArray>, new_size: u32) {
    if new_size == e.get(this, NiTLargeArray::m_uiMaxSize) {
        return;
    }
    if new_size < e.get(this, NiTLargeArray::m_uiSize) {
        let mut index = new_size;
        loop {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let empty = empty_handle(e);
            if e.mem.u32(slot) != empty {
                let old = e.mem.u32(slot);
                handle_release(e, old);
                e.mem.set_u32(slot, empty);
                if empty != empty_handle(e) {
                    handle_release(e, empty);
                }
                let count = e.get(this, NiTLargeArray::m_uiESize);
                e.set(this, NiTLargeArray::m_uiESize, count.wrapping_sub(1));
            }
            index += 1;
            if index >= e.get(this, NiTLargeArray::m_uiSize) {
                break;
            }
        }
        e.set(this, NiTLargeArray::m_uiSize, new_size);
    }
    let old_base = e.get(this, NiTLargeArray::m_pBase);
    e.set(this, NiTLargeArray::m_uiMaxSize, new_size);
    if new_size == 0 {
        e.set(this, NiTLargeArray::m_pBase, 0);
    } else {
        let created = typed_call!(super::FAMILY, 0x00a6_3ae0, new_fixed_strings(e, new_size));
        e.set(this, NiTLargeArray::m_pBase, created);
        let mut index = 0u32;
        if e.get(this, NiTLargeArray::m_uiSize) != 0 {
            loop {
                let value = e.mem.u32(old_base.wrapping_add(index.wrapping_mul(4)));
                let base = e.get(this, NiTLargeArray::m_pBase);
                let slot = base.wrapping_add(index.wrapping_mul(4));
                if e.mem.u32(slot) != value {
                    if value != empty_handle(e) {
                        handle_add_ref(e, value);
                    }
                    let current = e.mem.u32(slot);
                    if current != empty_handle(e) {
                        handle_release(e, current);
                    }
                    e.mem.set_u32(slot, value);
                }
                index += 1;
                if index >= e.get(this, NiTLargeArray::m_uiSize) {
                    break;
                }
            }
        }
        let mut index = e.get(this, NiTLargeArray::m_uiSize);
        while index < e.get(this, NiTLargeArray::m_uiMaxSize) {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            let empty = empty_handle(e);
            let current = e.mem.u32(slot);
            if current != empty {
                handle_release(e, current);
                e.mem.set_u32(slot, empty);
                if empty != empty_handle(e) {
                    handle_release(e, empty);
                }
            }
            index += 1;
        }
    }
    if old_base != 0 {
        let count = e.mem.u32(old_base.wrapping_sub(4)) as i32;
        let mut element = count;
        while element > 0 {
            element -= 1;
            let handle = e
                .mem
                .u32(old_base.wrapping_add((element as u32).wrapping_mul(4)));
            if handle != empty_handle(e) {
                handle_release(e, handle);
            }
        }
        manager_deallocate(e, old_base.wrapping_sub(4));
    }
}

// Typed from 00a652d0
/// Destroy the object array storage and optionally free the array itself.
pub fn object_array_base_delete(
    e: &mut Engine,
    this: Ptr<NiTLargeArray>,
    flags: u32,
) -> Ptr<NiTLargeArray> {
    e.mem.set_u32(this.addr(), OBJECT_ARRAY_BASE_VTABLE);
    let base = e.get(this, NiTLargeArray::m_pBase);
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, Ptr::new(base))
    );
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a65300
/// Dispose of the binary streams, then tear down the registration map and owned arrays.
pub fn destruct(e: &mut Engine, this: Ptr<NiStream>) {
    e.mem.set_u32(this.addr(), NI_STREAM_VTABLE);
    for member in [NiStream::m_pkIstr, NiStream::m_pkOstr] {
        let stream = e.get(this, member);
        if stream != 0 {
            e.vcall(stream, 0, &args![1u32]);
        }
    }
    typed_call!(super::FAMILY, 0x00a6_44f0, remove_all_objects(e, this));
    let procedure = e.get(this, NiStream::m_pkBGLoadProc);
    if procedure != 0 {
        e.vcall(procedure, 0, &args![1u32]);
    }
    let map = this.at(NiStream::m_kRegisterMap);
    e.mem.set_u32(map.addr(), REGISTER_MAP_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, map.cast())
    );
    e.mem.set_u32(map.addr(), REGISTER_MAP_BASE_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, map.cast())
    );
    let table = e.get(map, NiTPointerMap::m_ppkHashTable);
    super::helpers::ni_free(e, table);
    let blocks = e.get(this.at(NiStream::m_kLinkIDBlocks), NiTPrimitiveSet::m_pBase);
    super::helpers::ni_free(e, blocks);
    let ids = e.get(this.at(NiStream::m_kLinkIDs), NiTPrimitiveSet::m_pBase);
    super::helpers::ni_free(e, ids);
    let strings = this.at(NiStream::m_kFixedStrings);
    e.mem
        .set_u32(strings.addr(), FIXED_STRINGS_ARRAY_BASE_VTABLE);
    let base = e.get(strings, NiTLargeArray::m_pBase);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_44a0,
        crate::dispatch::unplaced_b_g2::fixed_string_array_free(e, crate::word_as(base))
    );
    let top = this.at(NiStream::m_kTopObjects);
    e.mem.set_u32(top.addr(), OBJECT_ARRAY_BASE_VTABLE);
    let base = e.get(top, NiTLargeArray::m_pBase);
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, Ptr::new(base))
    );
    let sizes = this.at(NiStream::m_kObjectSizes);
    e.mem.set_u32(sizes.addr(), SIZES_ARRAY_BASE_VTABLE);
    let base = e.get(sizes, NiTLargeArray::m_pBase);
    super::helpers::ni_free(e, base);
    let objects = this.at(NiStream::m_kObjects);
    e.mem.set_u32(objects.addr(), OBJECT_ARRAY_BASE_VTABLE);
    let base = e.get(objects, NiTLargeArray::m_pBase);
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, Ptr::new(base))
    );
    let groups = this.at(NiStream::m_kGroups);
    e.mem.set_u32(groups.addr(), GROUPS_ARRAY_BASE_VTABLE);
    let base = e.get(groups, NiTArray::m_pBase);
    super::helpers::ni_free(e, base);
}

// Typed from 00a65400
// Translation incomplete: 00a65400 - the /GS stack cookie check (00ec408c) is not translated.
/// Validate the banner and version bounds, read the object count and optional metadata, then set
/// byte swapping.
pub fn load_header(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    e.with_stack(0x84, |e, line| {
        let stream = e.get(this, NiStream::m_pkIstr);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1f10,
            crate::crt::ni_system::read_line(e, Ptr::new(stream), line, 0x80u32)
        );
        let found = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7750,
            crate::crt::unplaced_b_g5::strstr(e, line, Ptr::new(TEXT_FILE_FORMAT))
        )
        .addr();
        if found == 0 {
            set_error(e, this, ERROR_NOT_A_NIF_FILE, STRCPY_S, TEXT_NOT_A_NIF_FILE);
            return false;
        }
        header_after_banner(e, this)
    })
}

/// The rest of [`load_header`], after the banner line is checked.
fn header_after_banner(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    let stream = e.get(this, NiStream::m_pkIstr);
    e.vcall(stream, STREAM_SLOT_SET_ENDIAN_SWAP, &args![0u32]);
    let version_at = this.addr().wrapping_add(NiStream::m_uiNifFileVersion.off);
    read_into(e, this, version_at, 4, 4);
    let version = e.get(this, NiStream::m_uiNifFileVersion);
    if version < e.mem.u32(NIF_MIN_VERSION) {
        set_error(
            e,
            this,
            ERROR_VERSION_TOO_OLD,
            STRCPY_S,
            TEXT_VERSION_TOO_OLD,
        );
        return false;
    }
    if e.mem.u32(NIF_MAX_VERSION) < version {
        set_error(
            e,
            this,
            ERROR_UNKNOWN_VERSION,
            STRCPY_S,
            TEXT_UNKNOWN_VERSION,
        );
        return false;
    }
    let endian = this
        .addr()
        .wrapping_add(NiStream::m_bSourceIsLittleEndian.off);
    e.mem.set_u8(endian, 1);
    if version >= 0x1400_0003 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a6_43b0,
            crate::scene::value_node::read_byte(e, this.cast(), Ptr::new(endian))
        );
    }
    if e.mem.u8(endian) != 1
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1d40,
            crate::dispatch::lifecycle::read_global_endian_flag(e)
        ) != 0
    {
        set_error(
            e,
            this,
            ERROR_ENDIAN_MISMATCH,
            STRCPY_S_FORWARD,
            TEXT_ENDIAN_MISMATCH,
        );
        return false;
    }
    let user_at = this
        .addr()
        .wrapping_add(NiStream::m_uiNifFileUserDefinedVersion.off);
    if e.get(this, NiStream::m_uiNifFileVersion) >= 0x0a00_0108 {
        typed_call!(
            crate::anim_keys::FAMILY,
            0x00a2_6df0,
            crate::anim_keys::key_ops::stream_read_u32(e, this.cast(), Ptr::new(user_at))
        );
        if e.get(this, NiStream::m_uiNifFileVersion) == 0x0a00_0165 {
            e.mem.set_u32(user_at, 1);
        }
    }
    let user = e.mem.u32(user_at);
    if user < e.mem.u32(NIF_MIN_USER_VERSION) {
        set_error(
            e,
            this,
            ERROR_VERSION_TOO_OLD,
            STRCPY_S,
            TEXT_USER_VERSION_TOO_OLD,
        );
        return false;
    }
    if e.mem.u32(NIF_MAX_USER_VERSION) < user {
        set_error(
            e,
            this,
            ERROR_UNKNOWN_VERSION,
            STRCPY_S_FORWARD,
            TEXT_UNKNOWN_USER_VERSION,
        );
        return false;
    }
    let objects = e.with_stack(4, |e, count| {
        typed_call!(
            crate::anim_keys::FAMILY,
            0x00a2_6df0,
            crate::anim_keys::key_ops::stream_read_u32(e, this.cast(), count)
        );
        e.mem.u32(count.addr())
    });
    typed_call!(
        super::FAMILY,
        0x00a6_4fe0,
        super::bs_stream::resize(e, this.at(NiStream::m_kObjects).cast(), objects)
    );
    let version = e.get(this, NiStream::m_uiNifFileVersion);
    e.set(this, NiStream::m_BSStreamHeader, 0);
    let user = e.get(this, NiStream::m_uiNifFileUserDefinedVersion);
    if version > 0x0a00_0100 && (version <= 0x0a00_0108 || user != 0) {
        if version > 0x0a00_0101 {
            let at = this.addr().wrapping_add(NiStream::m_BSStreamHeader.off);
            typed_call!(
                crate::anim_keys::FAMILY,
                0x00a2_6df0,
                crate::anim_keys::key_ops::stream_read_u32(e, this.cast(), Ptr::new(at))
            );
            if e.get(this, NiStream::m_uiNifFileVersion) == 0x0a00_0102 {
                e.set(this, NiStream::m_uiNifFileVersion, 0x0a00_0101);
            }
        }
        for field in [
            NiStream::pAuthor.off,
            NiStream::pProcessScript.off,
            NiStream::pExportScript.off,
        ] {
            e.with_stack(4, |e, length| {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a6_43b0,
                    crate::scene::value_node::read_byte(e, this.cast(), length)
                );
                let length = u32::from(e.mem.u8(length.addr()));
                let destination = this.addr().wrapping_add(field);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a4_71d0,
                    crate::dispatch::object_callbacks::ni_stream_load_binary_u8(
                        e,
                        this.cast(),
                        destination,
                        length
                    )
                );
            });
        }
        if e.get(this, NiStream::m_BSStreamHeader) < 0x15 {
            set_error(
                e,
                this,
                ERROR_VERSION_TOO_OLD,
                STRCPY_S_FORWARD,
                TEXT_BS_VERSION_TOO_OLD,
            );
            return false;
        }
    }
    let swap = (e.mem.u8(endian) != 1) as u32;
    let stream = e.get(this, NiStream::m_pkIstr);
    e.vcall(stream, STREAM_SLOT_SET_ENDIAN_SWAP, &args![swap]);
    true
}

// Typed from 00a65720
/// Read root IDs and store their resolved objects in the top-level array.
pub fn load_top_level_objects(e: &mut Engine, this: Ptr<NiStream>) {
    let top = this.at(NiStream::m_kTopObjects);
    let count = read_u32(e, this);
    typed_call!(
        super::FAMILY,
        0x00a6_4fe0,
        super::bs_stream::resize(e, top.cast(), count)
    );
    for index in 0..count {
        let id = read_u32(e, this);
        let object = if id == u32::MAX {
            0
        } else {
            let base = e.get(this.at(NiStream::m_kObjects), NiTLargeArray::m_pBase);
            e.mem.u32(base.wrapping_add(id.wrapping_mul(4)))
        };
        add_ref(e, object);
        e.with_stack(4, |e, holder| {
            e.mem.set_u32(holder.addr(), object);
            typed_call!(
                super::FAMILY,
                0x00cc_1a10,
                super::bs_stream::set_at(e, top.cast(), index, holder)
            );
        });
        release(e, object);
    }
}

// Typed from 00a65800
// Translation incomplete: 00a65800 - the /GS stack cookie check (00ec408c) is not translated.
/// Resolve class names to constructors and populate the object slots, allowing flagged
/// placeholders.
pub fn load_rtti(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    let count = u32::from(read_u16(e, this));
    let table = super::helpers::ni_alloc(e, count.wrapping_mul(4));
    let mut index = 0u32;
    while index < count {
        let length = read_u32(e, this);
        let loaded = e.with_stack(0x100 + 0x100, |e, name| {
            read_into(e, this, name.addr(), length, 1);
            e.mem.set_u8(name.addr().wrapping_add(length), 0);
            let version = e.get(this, NiStream::m_uiNifFileVersion);
            if version < 0x1401_0001 && e.mem.cstr(name.addr()) == b"NiControllerManager" {
                set_error(e, this, ERROR_VERSION_TOO_OLD, STRCPY_S, TEXT_OLDER_FILES);
                return false;
            }
            let slot = table.wrapping_add(index.wrapping_mul(4));
            let loaders = e.mem.u32(LOADERS);
            let found = typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(
                    e,
                    Ptr::new(loaders),
                    name.addr(),
                    Ptr::new(slot)
                )
            );
            if !found {
                e.set(this, NiStream::m_uiLastError, ERROR_NO_CREATE_FUNCTION);
                let message = this.byte_add(NiStream::m_acLastErrorMessage.off);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(e, message, ERROR_MESSAGE_SIZE, name)
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(
                        e,
                        message.addr(),
                        ERROR_MESSAGE_SIZE,
                        TEXT_NO_CREATE_FUNCTION
                    )
                );
                e.mem.set_u32(slot, 0);
            }
            if e.mem.cstr(name.addr()) == b"bhkConvexListShape" {
                e.mem.set_u32(slot, 0);
            }
            true
        });
        if !loaded {
            return false;
        }
        index += 1;
    }
    let objects = this.at(NiStream::m_kObjects);
    let mut index = 0u32;
    if e.get(objects, NiTLargeArray::m_uiMaxSize) != 0 {
        loop {
            let mut class = u32::from(read_u16(e, this));
            let mut placeholder = false;
            if 0x1402_0004 < e.get(this, NiStream::m_uiNifFileVersion) && class & 0x8000 != 0 {
                class &= 0x7fff;
                placeholder = true;
            }
            let function = e.mem.u32(table.wrapping_add(class.wrapping_mul(4)));
            if function == 0 {
                if !placeholder {
                    super::helpers::ni_free(e, table);
                    return false;
                }
                e.with_stack(4, |e, holder| {
                    typed_call!(
                        super::FAMILY,
                        0x00cc_1a10,
                        super::bs_stream::set_at(e, objects.cast(), index, holder)
                    );
                });
            } else {
                let object = e.call(function, &args![]).u32();
                add_ref(e, object);
                e.with_stack(4, |e, holder| {
                    e.mem.set_u32(holder.addr(), object);
                    typed_call!(
                        super::FAMILY,
                        0x00cc_1a10,
                        super::bs_stream::set_at(e, objects.cast(), index, holder)
                    );
                });
                release(e, object);
            }
            index += 1;
            if index >= e.get(objects, NiTLargeArray::m_uiMaxSize) {
                break;
            }
        }
    }
    super::helpers::ni_free(e, table);
    true
}

// Typed from 00a65b00
/// Read the string table through a shared scratch buffer and retain the pooled handles.
pub fn load_fixed_strings(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    let strings = this.at(NiStream::m_kFixedStrings);
    let count = read_u32(e, this);
    typed_call!(
        super::FAMILY,
        0x00a6_5140,
        fixed_strings_set_size(e, strings, count)
    );
    let longest = read_u32(e, this);
    let buffer = super::helpers::ni_alloc(e, longest.wrapping_add(1));
    let mut counter = 0u32;
    if count != 0 {
        let mut index = 0u32;
        loop {
            let length = read_u32(e, this);
            read_into(e, this, buffer, length, 1);
            e.mem.set_u8(buffer.wrapping_add(length), 0);
            let handle = if buffer == 0 {
                empty_handle(e)
            } else {
                e.call(FIXED_STRING_FROM_CSTRING, &args![buffer]).u32()
            };
            e.with_stack(4, |e, holder| {
                e.mem.set_u32(holder.addr(), handle);
                typed_call!(
                    super::FAMILY,
                    0x00a6_3730,
                    fixed_strings_set_at(e, strings, index, holder)
                );
            });
            if handle != empty_handle(e) {
                handle_release(e, handle);
            }
            counter = counter.wrapping_add(1);
            index = counter & 0xffff;
            if index >= count {
                break;
            }
        }
    }
    super::helpers::ni_free(e, buffer);
    true
}

/// What `LoadStream` does when the load is stopped or has ended: the same
/// clean-up as `FreeLoadData`.
fn clean_up_after_load(e: &mut Engine, this: Ptr<NiStream>) {
    enter_cleanup(e);
    typed_call!(
        super::FAMILY,
        0x00a6_4250,
        object_array_remove_all(e, this.at(NiStream::m_kObjects))
    );
    reset_link_data(e, this);
    leave_cleanup(e);
}

/// The check each pass of the load loops makes: status 3 (suspend requested)
/// becomes 4 and the loading thread is suspended.
fn suspend_if_requested(e: &mut Engine, this: Ptr<NiStream>, status: u32) {
    if status == STATUS_SUSPEND_REQUESTED {
        let thread = e.get(this, NiStream::m_pkThread);
        e.set(this, NiStream::m_eBackgroundLoadStatus, STATUS_SUSPENDED);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_3040,
            crate::crt::ni_system::suspend_thread_jump(e, Ptr::new(thread))
        );
    }
}

// Typed from 00a65c60
/// Load objects, skipping absent ones by size, then run the link, post-link and postprocessing
/// passes.
pub fn load_stream(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    if !e.vcall(this.addr(), SLOT_LOAD_HEADER, &args![]).bool() {
        return false;
    }
    e.set(this, NiStream::m_uiPostLink, 0);
    e.set(this, NiStream::m_uiLink, 0);
    e.set(this, NiStream::m_uiLoad, 0);
    typed_call!(super::FAMILY, 0x00a6_44f0, remove_all_objects(e, this));
    let version = e.get(this, NiStream::m_uiNifFileVersion);
    let has_class_table = version >= 0x0500_0001;
    if has_class_table && !typed_call!(super::FAMILY, 0x00a6_5800, load_rtti(e, this)) {
        return false;
    }
    if e.get(this, NiStream::m_uiNifFileVersion) > 0x1402_0004
        && !e
            .vcall(this.addr(), SLOT_LOAD_OBJECT_SIZE_TABLE, &args![])
            .bool()
    {
        return false;
    }
    if e.get(this, NiStream::m_uiNifFileVersion) > 0x1401_0000
        && !typed_call!(super::FAMILY, 0x00a6_5b00, load_fixed_strings(e, this))
    {
        return false;
    }
    if e.get(this, NiStream::m_uiNifFileVersion) > 0x0500_0005 {
        typed_call!(super::FAMILY, 0x00a6_47f0, load_groups(e, this));
    }
    let objects = this.at(NiStream::m_kObjects);
    let total = e.get(objects, NiTLargeArray::m_uiMaxSize);
    while e.get(this, NiStream::m_uiLoad) < total {
        let status = e.get(this, NiStream::m_eBackgroundLoadStatus);
        if status == STATUS_CANCELLED {
            clean_up_after_load(e, this);
            return false;
        }
        suspend_if_requested(e, this, status);
        if has_class_table {
            let index = e.get(this, NiStream::m_uiLoad);
            let base = e.get(objects, NiTLargeArray::m_pBase);
            let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if object == 0 {
                let stream = e.get(this, NiStream::m_pkIstr);
                e.vcall(stream, STREAM_SLOT_GET_POSITION, &args![]);
                let index = e.get(this, NiStream::m_uiLoad);
                let sizes = e.get(this.at(NiStream::m_kObjectSizes), NiTLargeArray::m_pBase);
                let size = e.mem.u32(sizes.wrapping_add(index.wrapping_mul(4)));
                let stream = e.get(this, NiStream::m_pkIstr);
                e.vcall(stream, STREAM_SLOT_SEEK, &args![size]);
            } else {
                e.vcall(object, OBJECT_SLOT_LOAD_BINARY, &args![this]);
            }
        } else if !e.vcall(this.addr(), SLOT_LOAD_OBJECT, &args![]).bool() {
            typed_call!(super::FAMILY, 0x00a6_4ca0, free_load_data(e, this));
            return false;
        }
        let index = e.get(this, NiStream::m_uiLoad);
        e.set(this, NiStream::m_uiLoad, index.wrapping_add(1));
    }
    e.vcall(this.addr(), SLOT_LOAD_TOP_LEVEL_OBJECTS, &args![]);
    for (member, slot) in [
        (NiStream::m_uiLink, OBJECT_SLOT_LINK_OBJECT),
        (NiStream::m_uiPostLink, OBJECT_SLOT_POST_LINK_OBJECT),
    ] {
        while e.get(this, member) < total {
            let status = e.get(this, NiStream::m_eBackgroundLoadStatus);
            suspend_if_requested(e, this, status);
            let index = e.get(this, member);
            let base = e.get(objects, NiTLargeArray::m_pBase);
            let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if object != 0 {
                e.vcall(object, slot, &args![this]);
            }
            let index = e.get(this, member);
            e.set(this, member, index.wrapping_add(1));
        }
    }
    let status = e.get(this, NiStream::m_eBackgroundLoadStatus);
    if status != STATUS_CANCELLED {
        suspend_if_requested(e, this, status);
        run_post_process_functions(e, this);
        if e.get(this, NiStream::m_eBackgroundLoadStatus) != STATUS_CANCELLED {
            typed_call!(super::FAMILY, 0x00a6_3d10, fix_old_node_flags(e, this));
            clean_up_after_load(e, this);
            return true;
        }
    }
    clean_up_after_load(e, this);
    false
}

/// Calls every function of the post process array on every top-level
/// object, as `function(stream, object)`.
fn run_post_process_functions(e: &mut Engine, this: Ptr<NiStream>) {
    let mut array = Ptr::<NiTArray>::new(e.mem.u32(POST_PROCESS_FUNCTIONS));
    let top = this.at(NiStream::m_kTopObjects);
    if e.get(array, NiTArray::m_usESize) == 0 || e.get(top, NiTLargeArray::m_uiSize) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let base = e.get(top, NiTLargeArray::m_pBase);
        let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if object != 0 && e.get(array, NiTArray::m_usSize) != 0 {
            let mut at = 0u32;
            loop {
                let functions = e.get(array, NiTArray::m_pBase);
                let function = e.mem.u32(functions.wrapping_add(at.wrapping_mul(4)));
                if function != 0 {
                    e.call(function, &args![this, object]);
                    array = Ptr::new(e.mem.u32(POST_PROCESS_FUNCTIONS));
                }
                at += 1;
                if at >= u32::from(e.get(array, NiTArray::m_usSize)) {
                    break;
                }
            }
        }
        index += 1;
        if index >= e.get(top, NiTLargeArray::m_uiSize) {
            break;
        }
    }
}

// Typed from 00a65f80
/// Append a counted handle, expanding the array when the next slot would exceed capacity.
pub fn fixed_strings_add(e: &mut Engine, this: Ptr<NiTLargeArray>, value: Ptr) -> u32 {
    let handle = e.mem.u32(value.addr());
    if handle == empty_handle(e) {
        return u32::MAX;
    }
    let size = e.get(this, NiTLargeArray::m_uiSize);
    let mut index = 0u32;
    if size != 0 {
        loop {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(4));
            if e.mem.u32(slot) == empty_handle(e) {
                if e.mem.u32(slot) != handle {
                    if handle != empty_handle(e) {
                        handle_add_ref(e, handle);
                    }
                    let old = e.mem.u32(slot);
                    if old != empty_handle(e) {
                        handle_release(e, old);
                    }
                    e.mem.set_u32(slot, handle);
                }
                let count = e.get(this, NiTLargeArray::m_uiESize);
                e.set(this, NiTLargeArray::m_uiESize, count.wrapping_add(1));
                return index;
            }
            index += 1;
            if index >= size {
                break;
            }
        }
    }
    if e.get(this, NiTLargeArray::m_uiMaxSize) <= size {
        let grow = e.get(this, NiTLargeArray::m_uiGrowBy);
        typed_call!(
            super::FAMILY,
            0x00a6_5140,
            fixed_strings_set_size(e, this, grow.wrapping_add(size))
        );
    }
    typed_call!(
        super::FAMILY,
        0x00a6_3730,
        fixed_strings_set_at(e, this, size, value)
    );
    size
}

// Typed from 00a66030
/// Scalar deleting destructor of the loader map: [`loader_map_destruct`], then the
/// object freed when bit 0 of `flags` is set. Returns `this`.
pub fn loader_map_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    typed_call!(super::FAMILY, 0x00a6_3850, loader_map_destruct(e, this));
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a66050
/// Scalar deleting destructor of the type name map: [`name_map_destruct`], then
/// the object freed when bit 0 of `flags` is set. Returns `this`.
pub fn name_map_delete(e: &mut Engine, this: Ptr<NiTPointerMap>, flags: u32) -> Ptr<NiTPointerMap> {
    typed_call!(super::FAMILY, 0x00a6_3910, name_map_destruct(e, this));
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a66070
/// Destroy the fixed-string storage and free the array object if requested.
pub fn fixed_strings_array_base_delete(
    e: &mut Engine,
    this: Ptr<NiTLargeArray>,
    flags: u32,
) -> Ptr<NiTLargeArray> {
    e.mem.set_u32(this.addr(), FIXED_STRINGS_ARRAY_BASE_VTABLE);
    let base = e.get(this, NiTLargeArray::m_pBase);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_44a0,
        crate::dispatch::unplaced_b_g2::fixed_string_array_free(e, crate::word_as(base))
    );
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a660a0
/// Allocate the shared loader map and postprocessing array and enable the default path.
pub fn create_registries(e: &mut Engine) {
    let map = manager_allocate(e, 0x14);
    if map != 0 {
        e.mem.set_u32(map, LOADER_MAP_ROOT_VTABLE);
        e.mem.set_u32(map.wrapping_add(4), 0x3b);
        e.mem.set_u32(map.wrapping_add(0xc), 0);
        let buckets = super::helpers::ni_alloc(e, 0xec);
        e.mem.set_u32(map.wrapping_add(8), buckets);
        let count = e.mem.u32(map.wrapping_add(4));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, buckets, 0u32, count.wrapping_mul(4))
        );
        e.mem.set_u8(map.wrapping_add(MAP_COPY_KEYS), 0);
        e.mem.set_u32(map, LOADER_MAP_VTABLE);
        e.mem.set_u32(LOADERS, map);
    } else {
        e.mem.set_u32(LOADERS, 0);
    }
    let array = manager_allocate(e, 0x10);
    if array != 0 {
        e.mem.set_u16(array.wrapping_add(0xe), 3);
        e.mem.set_u32(array.wrapping_add(4), 0);
        e.mem.set_u16(array.wrapping_add(8), 0);
        e.mem.set_u16(array.wrapping_add(0xa), 0);
        e.mem.set_u16(array.wrapping_add(0xc), 0);
        e.mem.set_u32(array, POST_PROCESS_ARRAY_VTABLE);
        e.mem.set_u32(POST_PROCESS_FUNCTIONS, array);
    } else {
        e.mem.set_u32(POST_PROCESS_FUNCTIONS, 0);
    }
    e.mem.set_u8(USE_DEFAULT_PATH, 1);
}

// Typed from 00a66150
/// Initialize the stream's tables, version fields, path state and load cursors.
pub fn construct(e: &mut Engine, this: Ptr<NiStream>) -> Ptr<NiStream> {
    let at = this.addr();
    let put =
        |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(at.wrapping_add(offset), value);
    put(e, 0, NI_STREAM_VTABLE);
    put(e, 4, 0x22);
    for offset in [0x08, 0x48, 0x88] {
        e.mem.set_u8(at.wrapping_add(offset), 0);
    }
    put(e, 0xcc, 0);
    put(e, 0xc8, GROUPS_ARRAY_VTABLE);
    for (offset, value) in [(0xd0, 0u16), (0xd6, 1), (0xd4, 0), (0xd2, 0)] {
        e.mem.set_u16(at.wrapping_add(offset), value);
    }
    put(e, 0x1f4, 0);
    put(e, 0x200, 0x400);
    put(e, 0x1f8, 0);
    put(e, 0x1fc, 0);
    put(e, 0x1f0, 0);
    put(e, 0x1ec, OBJECT_ARRAY_VTABLE);
    put(e, 0x20c, 0);
    put(e, 0x218, 1);
    put(e, 0x210, 0);
    put(e, 0x214, 0);
    put(e, 0x208, 0);
    put(e, 0x204, SIZES_ARRAY_VTABLE);
    put(e, 0x224, 0);
    put(e, 0x230, 1);
    put(e, 0x228, 0);
    put(e, 0x22c, 0);
    put(e, 0x220, 0);
    put(e, 0x21c, OBJECT_ARRAY_VTABLE);
    put(e, 0x23c, 0);
    put(e, 0x248, 0x80);
    put(e, 0x240, 0);
    put(e, 0x244, 0);
    put(e, 0x238, 0);
    put(e, 0x234, FIXED_STRINGS_ARRAY_VTABLE);
    for offset in [0x254, 0x258, 0x25c, 0x264, 0x268, 0x26c] {
        put(e, offset, 0);
    }
    put(e, 0x274, REGISTER_MAP_BASE_VTABLE);
    put(e, 0x278, 0x25);
    put(e, 0x280, 0);
    let buckets = super::helpers::ni_alloc(e, 0x94);
    let count = e.mem.u32(at.wrapping_add(0x278));
    put(e, 0x27c, buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, buckets, 0u32, count.wrapping_mul(4))
    );
    put(e, 0x274, REGISTER_MAP_VTABLE);
    put(e, 0x2a0, 0);
    put(e, 0x2a4, 0);
    put(e, 0x2a8, 2);
    put(e, 0x2ac, u32::MAX);
    put(e, 0x2b0, u32::MAX);
    put(e, 0x3b8, 0);
    e.mem.set_u8(at.wrapping_add(0x3bc), 0);
    put(e, 0x24c, 0);
    put(e, 0x250, 0);
    let version = e.mem.u32(NIF_MAX_VERSION);
    put(e, 0xd8, version);
    let user = e.mem.u32(NIF_MAX_USER_VERSION);
    put(e, 0xdc, user);
    e.mem.set_u8(at.wrapping_add(0x1e4), 1);
    e.mem.set_u8(at.wrapping_add(0xe0), 0);
    put(e, 0x260, 0);
    put(e, 0x270, 0);
    e.mem.set_u8(at.wrapping_add(0x1e5), 1);
    e.mem.set_u8(USE_DEFAULT_PATH, 1);
    put(e, 0x28c, 0);
    put(e, 0x3b8, 0);
    e.mem.set_u8(at.wrapping_add(0x3bc), 0);
    this
}

// Typed from 00a66350
/// `NiStream::_scalar_deleting_destructor_` (Xbox PDB): [`destruct`],
/// then the stream freed when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiStream>,
    flags: u32,
) -> Ptr<NiStream> {
    typed_call!(super::FAMILY, 0x00a6_5300, destruct(e, this));
    delete_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00a66370
/// Append a root while holding a temporary reference across any array growth.
pub fn insert_object(e: &mut Engine, this: Ptr<NiStream>, object: u32) {
    add_ref(e, object);
    object_array_append(e, this.at(NiStream::m_kTopObjects), object);
    release(e, object);
}

// Typed from 00a663e0
/// Assign a new save ID and append the object only if the registration map has no entry.
pub fn register_save_object(e: &mut Engine, this: Ptr<NiStream>, object: u32) -> bool {
    let map = this.at(NiStream::m_kRegisterMap);
    let known = e.with_stack(4, |e, id| {
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, map, object, id)
        )
    });
    if known {
        return false;
    }
    let objects = this.at(NiStream::m_kObjects);
    let next = e.get(objects, NiTLargeArray::m_uiSize);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b5_7ea0,
        crate::dispatch::object_callbacks::set_at_initialize_slot(e, map.cast(), object, next)
    );
    add_ref(e, object);
    object_array_append(e, objects, object);
    release(e, object);
    true
}

// Typed from 00a66480
/// Search for an existing nonempty handle before asking the string array to append it.
pub fn register_fixed_string(e: &mut Engine, this: Ptr<NiStream>, string: Ptr) -> bool {
    let strings = this.at(NiStream::m_kFixedStrings);
    let handle = e.mem.u32(string.addr());
    if handle != empty_handle(e) {
        let count = e.get(strings, NiTLargeArray::m_uiSize);
        let base = e.get(strings, NiTLargeArray::m_pBase);
        for index in 0..count {
            if e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == handle {
                return true;
            }
        }
    }
    typed_call!(
        super::FAMILY,
        0x00a6_5f80,
        fixed_strings_add(e, strings, string)
    );
    true
}

// Typed from 00a664e0
// Translation incomplete: 00a664e0 - the /GS stack cookie check (00ec408c) is not translated.
/// Read a class name, create and append its object, then dispatch the object's binary load.
pub fn load_object(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    e.with_stack(0x100 + 0x100, |e, name| {
        typed_call!(
            super::FAMILY,
            0x00a6_4d80,
            load_c_string_into(e, this, name.addr())
        );
        let loaders = e.mem.u32(LOADERS);
        let function = e.with_stack(4, |e, function| {
            let found = typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(
                    e,
                    Ptr::new(loaders),
                    name.addr(),
                    function
                )
            );
            found.then(|| e.mem.u32(function.addr()))
        });
        let Some(function) = function else {
            e.set(this, NiStream::m_uiLastError, ERROR_NO_CREATE_FUNCTION);
            let message = this.byte_add(NiStream::m_acLastErrorMessage.off);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, message, ERROR_MESSAGE_SIZE, name)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(
                    e,
                    message.addr(),
                    ERROR_MESSAGE_SIZE,
                    TEXT_NO_CREATE_FUNCTION
                )
            );
            return false;
        };
        let object = e.call(function, &args![]).u32();
        add_ref(e, object);
        object_array_append(e, this.at(NiStream::m_kObjects), object);
        release(e, object);
        e.vcall(object, OBJECT_SLOT_LOAD_BINARY, &args![this]);
        true
    })
}

// Typed from 00a665f0
/// Collect unique class names and write the name table followed by each object's class index.
pub fn save_rtti(e: &mut Engine, this: Ptr<NiStream>) {
    e.with_stack(0x14, |e, map| {
        let map = map.cast::<NiTPointerMap>();
        e.mem.set_u32(map.addr(), NAME_MAP_ROOT_VTABLE);
        e.set(map, NiTPointerMap::m_uiHashSize, 0x25);
        e.set(map, NiTPointerMap::m_uiCount, 0);
        let buckets = super::helpers::ni_alloc(e, 0x94);
        e.set(map, NiTPointerMap::m_ppkHashTable, buckets);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, buckets, 0u32, 0x25u32 * 4)
        );
        e.mem.set_u8(map.addr().wrapping_add(MAP_COPY_KEYS), 0);
        e.mem.set_u32(map.addr(), NAME_MAP_VTABLE);
        let objects = this.at(NiStream::m_kObjects);
        let mut index = 0u32;
        if e.get(objects, NiTLargeArray::m_uiSize) != 0 {
            loop {
                let base = e.get(objects, NiTLargeArray::m_pBase);
                let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
                let name = class_name_of(e, object);
                let known = e.with_stack(4, |e, found| {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_4990,
                        crate::havok::inertia_vectors::get_at_get_slot(e, map.cast(), name, found)
                    )
                });
                if !known {
                    let count = e.get(map, NiTPointerMap::m_uiCount);
                    typed_call!(
                        super::FAMILY,
                        0x00a6_43e0,
                        name_map_set_at(e, map, name, count)
                    );
                }
                index += 1;
                if index >= e.get(objects, NiTLargeArray::m_uiSize) {
                    break;
                }
            }
        }
        let total = e.get(map, NiTPointerMap::m_uiCount) & 0xffff;
        let names = super::helpers::ni_alloc(e, total.wrapping_mul(4));
        let hash_size = e.get(map, NiTPointerMap::m_uiHashSize);
        let table = e.get(map, NiTPointerMap::m_ppkHashTable);
        let mut node = 0u32;
        let mut bucket = 0u32;
        while bucket < hash_size {
            node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
            if node != 0 {
                break;
            }
            bucket += 1;
        }
        while node != 0 {
            let key = e.mem.u32(node.wrapping_add(4));
            let value = u32::from(e.mem.u16(node.wrapping_add(8)));
            node = e.mem.u32(node);
            if node == 0 {
                let hash = e.vcall(map.addr(), MAP_SLOT_HASH, &args![key]).u32();
                let hash_size = e.get(map, NiTPointerMap::m_uiHashSize);
                let mut next = hash.wrapping_add(1);
                if next < hash_size {
                    let table = e.get(map, NiTPointerMap::m_ppkHashTable);
                    while next < hash_size {
                        node = e.mem.u32(table.wrapping_add(next.wrapping_mul(4)));
                        if node != 0 {
                            break;
                        }
                        next += 1;
                    }
                }
            }
            e.mem
                .set_u32(names.wrapping_add(value.wrapping_mul(4)), key);
        }
        e.with_stack(4, |e, count| {
            e.mem.set_u16(count.addr(), low16(total));
            write_from(e, this, count.addr(), 2, 2);
            let mut at = 0u32;
            while at < u32::from(e.mem.u16(count.addr())) {
                let name = e.mem.u32(names.wrapping_add(at.wrapping_mul(4)));
                typed_call!(super::FAMILY, 0x00a6_4160, save_c_string(e, this, name));
                at += 1;
            }
        });
        super::helpers::ni_free(e, names);
        let mut written = 2u32;
        let mut index = 0u32;
        if e.get(objects, NiTLargeArray::m_uiSize) != 0 {
            loop {
                let base = e.get(objects, NiTLargeArray::m_pBase);
                let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
                let name = class_name_of(e, object);
                let hash = e.vcall(map.addr(), MAP_SLOT_HASH, &args![name]).u32();
                let table = e.get(map, NiTPointerMap::m_ppkHashTable);
                let mut node = e.mem.u32(table.wrapping_add(hash.wrapping_mul(4)));
                while node != 0 {
                    let node_key = e.mem.u32(node.wrapping_add(4));
                    let equal = e
                        .vcall(map.addr(), MAP_SLOT_KEYS_EQUAL, &args![name, node_key])
                        .bool();
                    if equal {
                        written = u32::from(e.mem.u16(node.wrapping_add(8)));
                        break;
                    }
                    node = e.mem.u32(node);
                }
                if e.vcall(object, OBJECT_SLOT_IS_NULL_PLACEHOLDER, &args![])
                    .bool()
                {
                    written |= 0x8000;
                }
                write_u16(e, this, low16(written));
                index += 1;
                if index >= e.get(objects, NiTLargeArray::m_uiSize) {
                    break;
                }
            }
        }
        typed_call!(super::FAMILY, 0x00a6_3910, name_map_destruct(e, map));
    });
}

/// The class name of an object: the string its virtual function `+0x74`
/// points at (the function returns the address of the name's pointer).
fn class_name_of(e: &mut Engine, object: u32) -> u32 {
    let at = e.vcall(object, OBJECT_SLOT_GET_RTTI_NAME, &args![]).u32();
    e.mem.u32(at)
}

// Typed from 00a66850
/// Register objects, write the tables and object data, then clear the save registrations.
pub fn save_stream(e: &mut Engine, this: Ptr<NiStream>) -> bool {
    e.vcall(this.addr(), SLOT_REGISTER_OBJECTS, &args![]);
    let objects = this.at(NiStream::m_kObjects);
    let count = e.get(objects, NiTLargeArray::m_uiSize);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4280,
        crate::dispatch::unplaced_b_g2::large_array_set_size(
            e,
            crate::word_as(this.at(NiStream::m_kObjectSizes)),
            crate::word_as(count)
        )
    );
    e.vcall(this.addr(), SLOT_SAVE_HEADER, &args![]);
    typed_call!(super::FAMILY, 0x00a6_65f0, save_rtti(e, this));
    let position = e
        .vcall(this.addr(), SLOT_PRE_SAVE_OBJECT_SIZE_TABLE, &args![])
        .u32();
    typed_call!(super::FAMILY, 0x00a6_3ee0, save_fixed_strings(e, this));
    typed_call!(super::FAMILY, 0x00a6_4b80, prepare_groups(e, this));
    typed_call!(super::FAMILY, 0x00a6_4010, save_groups(e, this));
    let sizes = this.at(NiStream::m_kObjectSizes);
    let mut index = 0u32;
    while index < e.get(objects, NiTLargeArray::m_uiSize) {
        let base = e.get(objects, NiTLargeArray::m_pBase);
        let object = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        let stream = e.get(this, NiStream::m_pkOstr);
        let start = e.vcall(stream, STREAM_SLOT_GET_POSITION, &args![]).u32();
        e.vcall(object, OBJECT_SLOT_SAVE_BINARY, &args![this]);
        let stream = e.get(this, NiStream::m_pkOstr);
        let end = e.vcall(stream, STREAM_SLOT_GET_POSITION, &args![]).u32();
        sizes_set_at(e, sizes, index, end.wrapping_sub(start));
        index += 1;
    }
    e.vcall(this.addr(), SLOT_SAVE_TOP_LEVEL_OBJECTS, &args![]);
    e.vcall(this.addr(), SLOT_SAVE_OBJECT_SIZE_TABLE, &args![position]);
    typed_call!(
        super::FAMILY,
        0x00a6_4250,
        object_array_remove_all(e, objects)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            this.at(NiStream::m_kRegisterMap).cast()
        )
    );
    true
}

/// The family's functions in this unit, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_32e0, set_last_error(Ptr<NiStream>, u32)),
        entry!(0x00a6_32f0, load_from_buffer(Ptr<NiStream>, u32, u32) -> u8),
        entry!(0x00a6_3330, load_from_stream(Ptr<NiStream>, Ptr) -> u8),
        entry!(0x00a6_3380, save_to_stream(Ptr<NiStream>, Ptr) -> u8),
        entry!(0x00a6_33b0, set_texture(Ptr<NiStream>, u32)),
        entry!(0x00a6_33d0, get_texture(Ptr<NiStream>, u32, Ptr) -> u8),
        entry!(0x00a6_33f0, fixed_string_index(Ptr<NiStream>, Ptr) -> u32),
        entry!(0x00a6_3430, get_object_from_link_id(Ptr<NiStream>) -> u32),
        entry!(0x00a6_3460, get_number_of_link_ids(Ptr<NiStream>) -> u32),
        entry!(
            0x00a6_3480,
            get_link_id_from_object(Ptr<NiStream>, u32) -> u32
        ),
        entry!(0x00a6_34b0, create_object(u32) -> u32),
        entry!(0x00a6_34e0, get_group_from_id(Ptr<NiStream>, u32) -> u32),
        entry!(0x00a6_34f0, group_index(Ptr<NiStream>, u32) -> u32),
        entry!(0x00a6_3520, unregister_loader(u32) -> u32),
        entry!(0x00a6_3540, unregister_post_process_function(u32)),
        entry!(0x00a6_35b0, register_objects(Ptr<NiStream>)),
        entry!(0x00a6_35e0, save_to_buffer(Ptr<NiStream>, Ptr, Ptr) -> u8),
        entry!(0x00a6_3630, get_version_from_string(Ptr) -> u32),
        entry!(
            0x00a6_36b0,
            take_default_path(Ptr<NiStream>, Ptr, u32) -> bool
        ),
        entry!(0x00a6_36f0, set_file_path(Ptr<NiStream>, Ptr)),
        entry!(
            0x00a6_3730,
            fixed_strings_set_at(Ptr<NiTLargeArray>, u32, Ptr)
        ),
        entry!(0x00a6_37d0, fixed_strings_remove_all(Ptr<NiTLargeArray>)),
        entry!(
            0x00a6_3840,
            pointer_map_hash(Ptr<NiTPointerMap>, u32) -> u32
        ),
        entry!(0x00a6_3850, loader_map_destruct(Ptr<NiTPointerMap>)),
        entry!(0x00a6_38c0, name_map_delete_item(Ptr<NiTPointerMap>, Ptr)),
        entry!(0x00a6_3910, name_map_destruct(Ptr<NiTPointerMap>)),
        entry!(
            0x00a6_3980,
            name_map_set_value(Ptr<NiTPointerMap>, Ptr, u32, u16)
        ),
        entry!(
            0x00a6_39e0,
            loader_map_root_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_3a20,
            loader_map_middle_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_3a60,
            name_map_root_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_3aa0,
            name_map_middle_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(0x00a6_3ae0, new_fixed_strings(u32) -> u32),
        entry!(
            0x00a6_3b30,
            groups_array_delete(Ptr<NiTArray>, u32) -> Ptr<NiTArray>
        ),
        entry!(
            0x00a6_3b60,
            register_map_base_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_3ba0,
            register_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(0x00a6_3be0, load_from_file(Ptr<NiStream>, Ptr) -> u8),
        entry!(0x00a6_3cb0, mark_subtree(Ptr<NiStream>, Ptr)),
        entry!(0x00a6_3d10, fix_old_node_flags(Ptr<NiStream>)),
        entry!(0x00a6_3d80, save_top_level_objects(Ptr<NiStream>)),
        entry!(
            0x00a6_3df0,
            pre_save_object_size_table(Ptr<NiStream>) -> u32
        ),
        entry!(
            0x00a6_3e60,
            save_object_size_table(Ptr<NiStream>, u32) -> bool
        ),
        entry!(0x00a6_3ee0, save_fixed_strings(Ptr<NiStream>)),
        entry!(0x00a6_4010, save_groups(Ptr<NiStream>)),
        entry!(0x00a6_40b0, save_to_file(Ptr<NiStream>, Ptr) -> u8),
        entry!(0x00a6_4160, save_c_string(Ptr<NiStream>, u32)),
        entry!(0x00a6_41f0, save_fixed_string(Ptr<NiStream>, Ptr)),
        entry!(0x00a6_4250, object_array_remove_all(Ptr<NiTLargeArray>)),
        entry!(0x00a6_43e0, name_map_set_at(Ptr<NiTPointerMap>, u32, u32)),
        entry!(0x00a6_44f0, remove_all_objects(Ptr<NiStream>)),
        entry!(0x00a6_4550, change_object(Ptr<NiStream>, u32)),
        entry!(0x00a6_45b0, read_link_id(Ptr<NiStream>)),
        entry!(0x00a6_4620, resolve_link_id(Ptr<NiStream>) -> u32),
        entry!(0x00a6_4670, read_multiple_link_ids(Ptr<NiStream>) -> u32),
        entry!(0x00a6_4700, set_number_of_link_ids(Ptr<NiStream>, u32)),
        entry!(0x00a6_4740, load_object_size_table(Ptr<NiStream>) -> bool),
        entry!(0x00a6_47f0, load_groups(Ptr<NiStream>)),
        entry!(0x00a6_4900, register_loader(u32, u32) -> u32),
        entry!(0x00a6_4920, register_post_process_function(u32) -> u32),
        entry!(0x00a6_4940, save_header(Ptr<NiStream>)),
        entry!(0x00a6_4b80, prepare_groups(Ptr<NiStream>)),
        entry!(0x00a6_4ca0, free_load_data(Ptr<NiStream>)),
        entry!(0x00a6_4ce0, load_c_string(Ptr<NiStream>, Ptr)),
        entry!(0x00a6_4d80, load_c_string_into(Ptr<NiStream>, u32)),
        entry!(0x00a6_4df0, load_fixed_string(Ptr<NiStream>, Ptr)),
        entry!(
            0x00a6_4ea0,
            load_c_string_as_fixed_string(Ptr<NiStream>, Ptr)
        ),
        entry!(0x00a6_5140, fixed_strings_set_size(Ptr<NiTLargeArray>, u32)),
        entry!(
            0x00a6_52d0,
            object_array_base_delete(Ptr<NiTLargeArray>, u32) -> Ptr<NiTLargeArray>
        ),
        entry!(0x00a6_5300, destruct(Ptr<NiStream>)),
        entry!(0x00a6_5400, load_header(Ptr<NiStream>) -> bool),
        entry!(0x00a6_5720, load_top_level_objects(Ptr<NiStream>)),
        entry!(0x00a6_5800, load_rtti(Ptr<NiStream>) -> bool),
        entry!(0x00a6_5b00, load_fixed_strings(Ptr<NiStream>) -> bool),
        entry!(0x00a6_5c60, load_stream(Ptr<NiStream>) -> bool),
        entry!(
            0x00a6_5f80,
            fixed_strings_add(Ptr<NiTLargeArray>, Ptr) -> u32
        ),
        entry!(
            0x00a6_6030,
            loader_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_6050,
            name_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00a6_6070,
            fixed_strings_array_base_delete(Ptr<NiTLargeArray>, u32) -> Ptr<NiTLargeArray>
        ),
        entry!(0x00a6_60a0, create_registries()),
        entry!(0x00a6_6150, construct(Ptr<NiStream>) -> Ptr<NiStream>),
        entry!(
            0x00a6_6350,
            scalar_deleting_destructor(Ptr<NiStream>, u32) -> Ptr<NiStream>
        ),
        entry!(0x00a6_6370, insert_object(Ptr<NiStream>, u32)),
        entry!(
            0x00a6_63e0,
            register_save_object(Ptr<NiStream>, u32) -> bool
        ),
        entry!(
            0x00a6_6480,
            register_fixed_string(Ptr<NiStream>, Ptr) -> bool
        ),
        entry!(0x00a6_64e0, load_object(Ptr<NiStream>) -> bool),
        entry!(0x00a6_65f0, save_rtti(Ptr<NiStream>)),
        entry!(0x00a6_6850, save_stream(Ptr<NiStream>) -> bool),
    ]
}
