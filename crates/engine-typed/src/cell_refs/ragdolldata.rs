use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `RagDollData` (Xbox PDB), 0x14 bytes (the same on PC).
    pub struct RagDollData: 0x14 {
        /// `iBoneCount` (Xbox PDB).
        0x00 iBoneCount: u8,
        /// `pBoneArray` (Xbox PDB): `RagDollBone*`, 0x1c bytes each
        /// (`iBoneID` at +0, `BonePos` at +4, `BoneRot` at +0x10).
        0x04 pBoneArray: u32,
        /// `Bip01Rot` (Xbox PDB): `NiPoint3`, x at +8.
        0x08 Bip01Rot: f32,
    }
}

/// The size of a `RagDollBone` (Xbox PDB and PC).
const BONE_SIZE: u32 = 0x1c;
/// The point `Bip01Rot` starts at (`011f426c`, three floats).
const ORIGIN: u32 = 0x011f_426c;
/// `00401000` (cdecl: size): allocates.
const ALLOCATE: u32 = 0x0040_1000;
/// `00401030` (cdecl: block): frees it.
const FREE: u32 = 0x0040_1030;
/// `00401050` (stdcall: array, element size, count, constructor): runs the
/// constructor on each element.
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
/// `0055a400`, the per-bone constructor `00401050` is given.
const BONE_CONSTRUCT: u32 = 0x0055_a400;
/// `TESFile::GetTESChunk` (Xbox PDB name of `004726b0`; `ECX` = file).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `00401660` (`ECX` = file): the current chunk's size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData` (Xbox PDB overload `_ov3`, `00472890`; `ECX` =
/// file; buffer, size).
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `00401680` (`ECX` = file): whether the data read needs its byte order
/// swapped.
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// `004d9280` (`ECX` = bone): the bone's byte swap.
const BONE_SWAP: u32 = 0x004d_9280;
/// `00401080` (cdecl: the float, a byte): a float's byte swap.
const FLOAT_SWAP: u32 = 0x0040_1080;
/// The chunk tags.
const CHUNK_XRGD: u32 = 0x4447_5258;
const CHUNK_XRGB: u32 = 0x4247_5258;
/// `0043c490` (`ECX` = node).
const NODE_43C490: u32 = 0x0043_c490;
/// `00439090` (`ECX` = `0043c490`'s result, a word; `RET 4`): a byte.
const COMPARE_439090: u32 = 0x0043_9090;
/// `006a9540` (`ECX` = node): its rotation matrix.
const NODE_ROTATION: u32 = 0x006a_9540;
/// `00440460` (`ECX` = node, a point; `RET 4`).
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
/// `0043fa80` (`ECX` = node, a matrix; `RET 4`).
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
/// `0043d410` (`ECX` = update data; a float, two words; `RET 0xc`).
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `004a8b00` (cdecl: node).
const NODE_4A8B00: u32 = 0x004a_8b00;
/// `006fa820` (`ECX` = `004a8b00`'s result).
const OBJECT_6FA820: u32 = 0x006f_a820;
/// `0043b4f0` (`ECX` = `006fa820`'s result, a word; `RET 4`).
const OBJECT_43B4F0: u32 = 0x0043_b4f0;
/// `NiMatrix3::FromEulerAnglesXYZ` (Xbox PDB name of `00a59540`; `ECX` =
/// matrix; three floats; `RET 0xc`).
const FROM_EULER: u32 = 0x00a5_9540;
/// `0043b480` (`ECX` = node): its child count.
const CHILD_COUNT: u32 = 0x0043_b480;
/// `0043b4a0` (`ECX` = node, an index; `RET 4`): a child.
const CHILD_AT: u32 = 0x0043_b4a0;

// Typed from 004d94a0
/// Reads the current chunk (`thiscall`, the file; `RET 4`; the engine map
/// gives it no name):
/// - `XRGD`: the bone count is the chunk's size over 0x1c (as a byte); when
///   the size divides by that count, an array of that many bones (0x1c
///   bytes each, all ones on overflow) is allocated and each bone
///   constructed (`00401050` with `0055a400`; no array when the allocation
///   fails), the chunk read into it, and each bone byte-swapped
///   (`004d9280`) when the file needs it; otherwise the count goes back to
///   0. A chunk shorter than one bone makes the count 0 and the exe's `DIV`
///   by it faults; so does this translation (Rust's remainder by zero).
/// - Then, on the same chunk, `XRGB`: 12 bytes into `Bip01Rot`, each float
///   byte-swapped (`00401080` with 0) when the file needs it.
///
/// Returns 1 when either chunk was read.
pub fn fn_004d94a0(e: &mut Engine, this: Ptr<RagDollData>, file: Ptr) -> u8 {
    let base = this.addr();
    let mut read = 0u8;
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    )
    .into_ret()
    .u32()
        == CHUNK_XRGD
    {
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        e.set(this, RagDollData::iBoneCount, (size / BONE_SIZE) as u8);
        let count = u32::from(e.get(this, RagDollData::iBoneCount));
        // `DIV` by the count: a count of 0 faults, as Rust's `%` panics.
        let remainder = size % count;
        if remainder == 0 {
            let count = u32::from(e.get(this, RagDollData::iBoneCount));
            let bytes = count.checked_mul(BONE_SIZE).unwrap_or(u32::MAX);
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
            )
            .into_ret()
            .u32();
            let bones = if block != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1050,
                    crate::dispatch::math::construct_array(
                        e,
                        crate::word_as(block),
                        crate::word_as(BONE_SIZE),
                        crate::word_as(count),
                        crate::word_as(BONE_CONSTRUCT)
                    )
                );
                block
            } else {
                0
            };
            e.set(this, RagDollData::pBoneArray, bones);
            let bones = e.get(this, RagDollData::pBoneArray);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(bones),
                    crate::word_as(size)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                let mut index = 0u32;
                while index < u32::from(e.get(this, RagDollData::iBoneCount)) {
                    let bones = e.get(this, RagDollData::pBoneArray);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_9280,
                        crate::cell_refs::reference_lifecycle::ragdolldata_invoke_float_swap(
                            e,
                            crate::word_as(index.wrapping_mul(BONE_SIZE).wrapping_add(bones))
                        )
                    );
                    index += 1;
                }
            }
            read = 1;
        } else {
            e.set(this, RagDollData::iBoneCount, 0);
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    )
    .into_ret()
    .u32()
        == CHUNK_XRGB
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(base + 8),
                crate::word_as(0xcu32)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            for offset in [8, 0xc, 0x10] {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1080,
                    crate::crt::game_wrappers::swap_word_in_place(
                        e,
                        crate::word_as(base + offset),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        read = 1;
    }
    read
}

// Typed from 004d9dc0
/// Applies the saved bones to a node and its children (`thiscall`; the
/// node, the address of the count of bones placed; `RET 8`; the engine map
/// gives it no name). With a node and bones left: when `004a8b00` gives
/// an object for the node, the value `004d9da0` reads from `0043b4f0` (with
/// a stack word) of the object's `006fa820` must match the next saved
/// bone's `iBoneID` (signed), else the result is 0 at once; the node gets
/// the bone's position (`00440460`) and the rotation built from its three
/// angles (`NiMatrix3::FromEulerAnglesXYZ` into a stack matrix,
/// `0043fa80`); the object gets `004d9fa0` with 1 and its slot `0xb0`
/// with (1, 0, 0), and the count goes up. Then the node is updated (its slot
/// `0xb8` with update data `0043d410(0.0, 0, 0)`) and each child's slot
/// `0xc` object, when there is one, is visited in turn (a failure makes the
/// result 0), stopping once all bones are placed. The result is 1 unless a
/// bone failed.
pub fn fn_004d9dc0(e: &mut Engine, this: Ptr<RagDollData>, node: Ptr, placed: Ptr) -> u8 {
    let mut result = 1u8;
    if node.is_null() {
        return result;
    }
    if e.mem.u32(placed.addr()) >= u32::from(e.get(this, RagDollData::iBoneCount)) {
        return result;
    }
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body != 0 {
        let id = e.with_stack(4, |e, word| {
            let object = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(body))
            )
            .into_ret()
            .u32();
            let info = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(object), crate::word_as(word))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_9da0,
                crate::cell_refs::methods::ragdolldata_get_shift(
                    e,
                    crate::word_as(Ptr::<()>::new(info))
                )
            )
            .into_ret()
            .u32()
        });
        let bone = |e: &Engine| {
            e.mem
                .u32(placed.addr())
                .wrapping_mul(BONE_SIZE)
                .wrapping_add(e.get(this, RagDollData::pBoneArray))
        };
        let saved = i32::from(e.mem.u8(bone(e)) as i8);
        if saved != id as i32 {
            return 0;
        }
        let position = bone(e) + 4;
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(position)
            )
        );
        e.with_stack(0x24, |e, matrix| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            let x = x87_quiet_bits(e.mem.u32(bone(e) + 0x10));
            let y = x87_quiet_bits(e.mem.u32(bone(e) + 0x14));
            let z = x87_quiet_bits(e.mem.u32(bone(e) + 0x18));
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_9540,
                crate::nimain::matrix3::from_euler_angles_xyz(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(matrix)
                )
            );
        });
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_9fa0,
            crate::cell_refs::operations::ragdolldata_invoke_argument(
                e,
                crate::word_as(Ptr::<()>::new(body)),
                crate::word_as(1u8)
            )
        );
        e.vcall(body, 0xb0, &args![1u32, 0u32, 0u32]);
        let count = e.mem.u32(placed.addr()).wrapping_add(1);
        e.mem.set_u32(placed.addr(), count);
    }
    e.with_stack(0xc, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(x87_store32(0.0)),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        e.vcall(node.addr(), 0xb8, &args![update]);
    });
    let children = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let mut index = 0u32;
    while index < children {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
        )
        .addr();
        let object = if child != 0 {
            e.vcall(child, 0xc, &[]).u32()
        } else {
            0
        };
        if object != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_9dc0,
                crate::cell_refs::ragdolldata::fn_004d9dc0(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(object)),
                    crate::word_as(placed)
                )
            )
            .into_ret()
            .u8()
                == 0
        {
            result = 0;
        }
        if e.mem.u32(placed.addr()) >= u32::from(e.get(this, RagDollData::iBoneCount)) {
            break;
        }
        index += 1;
    }
    result
}

/// `00401500` (no parameters): whether saved data is byte-swapped (`AL`).
const NEEDS_SWAP: u32 = 0x0040_1500;
/// `TESForm::__AddChunkData` (engine map, `00485990`, `cdecl`: type, data,
/// size).
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
/// `TESForm::AddChunkArray_ov2` (engine map, `00485710`, `cdecl`: type,
/// floats, count).
const ADD_CHUNK_FLOATS: u32 = 0x0048_5710;
/// `00401460` (`cdecl`: destination, source, size): copies bytes.
const COPY_BYTES: u32 = 0x0040_1460;
/// `NiMatrix3::ToEulerAnglesXYZ` (engine map, `00a592c0`; `ECX` = matrix;
/// the addresses of the three angles; `RET 0xc`).
const TO_EULER: u32 = 0x00a5_92c0;
/// The log call (`005b5e40`, `cdecl` with a format).
const LOG: u32 = 0x005b_5e40;
/// `"HAVOK: Failed to initialize RagDollData."`.
const INIT_FAILED: u32 = 0x0102_1060;

/// The address of bone `index` of the array.
fn bone_at(e: &Engine, this: Ptr<RagDollData>, index: u32) -> u32 {
    index
        .wrapping_mul(BONE_SIZE)
        .wrapping_add(e.get(this, RagDollData::pBoneArray))
}

/// `count` bones of 0x1c bytes from `00401000` (all ones when the size
/// overflows, as the compiler's `MUL`/`SETO` makes it), each constructed
/// (`00401050` with `0055a400`); 0 when the allocation fails.
fn allocate_bones(e: &mut Engine, count: u32) -> u32 {
    let bytes = count.checked_mul(BONE_SIZE).unwrap_or(u32::MAX);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                crate::word_as(BONE_SIZE),
                crate::word_as(count),
                crate::word_as(BONE_CONSTRUCT)
            )
        );
        block
    } else {
        0
    }
}

/// The object a node's virtual slot `0xc` answers, 0 for no node.
fn node_object(e: &mut Engine, node: u32) -> u32 {
    if node != 0 {
        e.vcall(node, 0xc, &[]).u32()
    } else {
        0
    }
}

// Typed from 004d93c0
/// `RagDollData::Save` (Xbox PDB name in the engine map; no stack word):
/// with bones, the array as chunk `XRGD` (`00485990`, count * 0x1c bytes),
/// each bone byte-swapped (`004d9280`) before and after when `00401500`
/// says so; then, when `Bip01Rot` differs from the point at `011f426c`
/// (`00439090`), its three floats as `XRGB` (`00485710`).
pub fn rag_doll_data_save(e: &mut Engine, this: Ptr<RagDollData>) {
    let swap_all = |e: &mut Engine| {
        let mut index = 0u32;
        while index < u32::from(e.get(this, RagDollData::iBoneCount)) {
            let bone = bone_at(e, this, index);
            e.inline_helper()
                .call(0x004d_9280, &args![Ptr::<()>::new(bone)]);
            index += 1;
        }
    };
    if e.get(this, RagDollData::iBoneCount) != 0 {
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            swap_all(e);
        }
        let size = u32::from(e.get(this, RagDollData::iBoneCount)) * BONE_SIZE;
        let bones = e.get(this, RagDollData::pBoneArray);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_XRGD),
                crate::word_as(bones),
                crate::word_as(size)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            swap_all(e);
        }
    }
    let rotation = this.addr() + 8;
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            crate::word_as(rotation),
            crate::word_as(ORIGIN)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5710,
            crate::forms::tesform::add_chunk_array_words(
                e,
                crate::word_as(CHUNK_XRGB),
                crate::word_as(rotation),
                crate::word_as(3u32)
            )
        );
    }
}

// Typed from 004d9670
/// `RagDollData::Copy` (Xbox PDB name in the engine map; `thiscall`, `RET
/// 4`): nothing for a null `other`. Otherwise the bone array is freed
/// (`00401030`), the count and `Bip01Rot` copied, a new array of that many
/// constructed bones made (`00401000`, `00401050` with `0055a400`; null
/// when the allocation fails) and the other's bones copied into it
/// (`00401460`, count * 0x1c bytes).
pub fn rag_doll_data_copy(e: &mut Engine, this: Ptr<RagDollData>, other: Ptr<RagDollData>) {
    if other.is_null() {
        return;
    }
    let bones = e.get(this, RagDollData::pBoneArray);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(bones))
    );
    let count = e.get(other, RagDollData::iBoneCount);
    e.set(this, RagDollData::iBoneCount, count);
    for offset in [8u32, 0xc, 0x10] {
        let word = e.mem.u32(other.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    let count = u32::from(e.get(this, RagDollData::iBoneCount));
    let bones = allocate_bones(e, count);
    e.set(this, RagDollData::pBoneArray, bones);
    let size = u32::from(e.get(this, RagDollData::iBoneCount)) * BONE_SIZE;
    let theirs = e.get(other, RagDollData::pBoneArray);
    let mine = e.get(this, RagDollData::pBoneArray);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(mine),
            crate::word_as(theirs),
            crate::word_as(size)
        )
    );
}

// Typed from 004d9bd0
/// `RagDollData::UpdateRagDollDataFromNode` (Xbox PDB name in the engine
/// map; `thiscall`: the node, the address of the count of bones read, a
/// byte flag; `RET 0xc`). With a node and bones left: when `004a8b00` gives
/// an object for the node, the value `004d9da0` reads from `0043b4f0` (with
/// a stack word) of the object's `006fa820` is, with the flag, stored as the
/// next bone's `iBoneID` byte, or, without it, must equal that byte (as a
/// signed byte) or the answer is 0 at once; the bone takes the node's
/// position (the three words `0043c490` points at) and its rotation's Euler
/// angles (`006a9540`, `ToEulerAnglesXYZ`), and the count goes up. Then each
/// child's slot `0xc` object, when there is one, is visited (a failure
/// makes the answer 0), stopping once every bone is read. The answer is 1
/// unless a bone failed.
pub fn rag_doll_data_update_rag_doll_data_from_node(
    e: &mut Engine,
    this: Ptr<RagDollData>,
    node: Ptr,
    placed: Ptr,
    flag: u32,
) -> u8 {
    let mut result = 1u8;
    if node.is_null() {
        return result;
    }
    let all_read =
        |e: &Engine| e.mem.u32(placed.addr()) >= u32::from(e.get(this, RagDollData::iBoneCount));
    if all_read(e) {
        return result;
    }
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body != 0 {
        let read_id = |e: &mut Engine| {
            e.with_stack(4, |e, word| {
                let object = typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_a820,
                    crate::distant_terrain::runs::held_at_10(e, crate::word_as(body))
                )
                .into_ret()
                .u32();
                let info = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(object),
                        crate::word_as(word)
                    )
                )
                .addr();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_9da0,
                    crate::cell_refs::methods::ragdolldata_get_shift(
                        e,
                        crate::word_as(Ptr::<()>::new(info))
                    )
                )
                .into_ret()
                .u32()
            })
        };
        if flag as u8 != 0 {
            let id = read_id(e);
            let bone = bone_at(e, this, e.mem.u32(placed.addr()));
            e.mem.set_u8(bone, id as u8);
        } else {
            let bone = bone_at(e, this, e.mem.u32(placed.addr()));
            let saved = i32::from(e.mem.u8(bone) as i8);
            if saved != read_id(e) as i32 {
                return 0;
            }
        }
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        let bone = bone_at(e, this, e.mem.u32(placed.addr()));
        for offset in [0u32, 4, 8] {
            let word = e.mem.u32(position + offset);
            e.mem.set_u32(bone + 4 + offset, word);
        }
        let bone = bone_at(e, this, e.mem.u32(placed.addr()));
        let rotation = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_92c0,
            crate::nimain::matrix3::to_euler_angles_xyz(
                e,
                crate::word_as(rotation),
                crate::word_as(bone + 0x10),
                crate::word_as(bone + 0x14),
                crate::word_as(bone + 0x18)
            )
        );
        let count = e.mem.u32(placed.addr()).wrapping_add(1);
        e.mem.set_u32(placed.addr(), count);
    }
    let children = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let mut index = 0u32;
    while index < children {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
        )
        .addr();
        let object = node_object(e, child);
        if object != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_9bd0,
                crate::cell_refs::ragdolldata::rag_doll_data_update_rag_doll_data_from_node(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(object)),
                    crate::word_as(placed),
                    crate::word_as(u32::from(flag as u8))
                )
            )
            .into_ret()
            .u8()
                == 0
        {
            result = 0;
        }
        if all_read(e) {
            break;
        }
        index += 1;
    }
    result
}

// Typed from 004da010
/// `RagDollData::CreateRagDollBoneArray` (Xbox PDB name in the engine map;
/// `thiscall`, `RET 4`): the count goes to 0 and the bone array is freed
/// (`00401030`; the pointer is left as it was). With a reference whose
/// slot `0x1d0` answers a root, the count becomes the number of bodies
/// under the root's slot `0xc` object (`004da180`, a byte); with any, a new
/// array of constructed bones is made and filled from the object down
/// (`004d9bd0` with flag 1, from a stack count of 0), logging the failure
/// message (`005b5e40`) when that fails.
pub fn rag_doll_data_create_rag_doll_bone_array(
    e: &mut Engine,
    this: Ptr<RagDollData>,
    reference: Ptr,
) {
    e.set(this, RagDollData::iBoneCount, 0);
    let bones = e.get(this, RagDollData::pBoneArray);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(bones))
    );
    if reference.is_null() || e.vcall(reference.addr(), 0x1d0, &[]).u32() == 0 {
        return;
    }
    let root = e.vcall(reference.addr(), 0x1d0, &[]).u32();
    let object = node_object(e, root);
    let count = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_a180,
        crate::cell_refs::ragdolldata::fn_004da180(e, crate::word_as(object))
    )
    .into_ret()
    .u8();
    e.set(this, RagDollData::iBoneCount, count);
    if e.get(this, RagDollData::iBoneCount) == 0 {
        return;
    }
    let count = u32::from(e.get(this, RagDollData::iBoneCount));
    let bones = allocate_bones(e, count);
    e.set(this, RagDollData::pBoneArray, bones);
    let ok = e.with_stack(4, |e, placed| {
        e.mem.set_u32(placed.addr(), 0);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_9bd0,
            crate::cell_refs::ragdolldata::rag_doll_data_update_rag_doll_data_from_node(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(object)),
                crate::word_as(placed),
                crate::word_as(1)
            )
        )
        .into_ret()
        .u8()
    });
    if ok == 0 {
        e.call(LOG, &args![INIT_FAILED]);
    }
}

// Typed from 004da180
/// The number of bodies in a node tree (`cdecl`, the node; a byte, adding
/// with wraparound; the engine map gives it no name): 0 for no node;
/// otherwise 1 when `004a8b00` gives the node an object, plus the count of
/// each child's slot `0xc` object.
pub fn fn_004da180(e: &mut Engine, node: u32) -> u8 {
    let mut count = 0u8;
    if node == 0 {
        return count;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(node))
    )
    .into_ret()
    .u32()
        != 0
    {
        count = count.wrapping_add(1);
    }
    let children = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let mut index = 0u32;
    while index < children {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
        )
        .addr();
        let object = node_object(e, child);
        if object != 0 {
            count = count.wrapping_add(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_a180,
                    crate::cell_refs::ragdolldata::fn_004da180(e, crate::word_as(object))
                )
                .into_ret()
                .u8(),
            );
        }
        index += 1;
    }
    count
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_93c0, rag_doll_data_save(Ptr<RagDollData>)),
        entry!(0x004d_94a0, fn_004d94a0(Ptr<RagDollData>, Ptr) -> u8),
        entry!(
            0x004d_9670,
            rag_doll_data_copy(Ptr<RagDollData>, Ptr<RagDollData>)
        ),
        entry!(
            0x004d_9bd0,
            rag_doll_data_update_rag_doll_data_from_node(Ptr<RagDollData>, Ptr, Ptr, u32) -> u8
        ),
        entry!(0x004d_9dc0, fn_004d9dc0(Ptr<RagDollData>, Ptr, Ptr) -> u8),
        entry!(
            0x004d_a010,
            rag_doll_data_create_rag_doll_bone_array(Ptr<RagDollData>, Ptr)
        ),
        entry!(0x004d_a180, fn_004da180(u32) -> u8),
    ]
}
