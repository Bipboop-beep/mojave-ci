//! Task queues and navigation records. These follow normal completion, as do the
//! translations. There is no guest C++ exception unwinding on this path.

use super::layout::NavMeshGrid;
use engine_core::prelude::*;

// The serialized record has a bounds pointer just past the live mesh pointer.
// Its first word is the form ID, unlike the usual runtime object header.
engine_core::layout! {
    pub struct MeshRecord: 0x5c {
        0x00 id: u32,
        0x54 mesh: Ptr,
        0x58 bounds: Ptr,
    }
}
const BOUNDS_BYTES: u32 = 0x38;
const CELL_DESTRUCT: u32 = 0x0069_1800;
const CELL_SIZE: u32 = 0x10;
const COMPLETIONS: u32 = 0x0c10;
const DESTROY_MESSAGE: u32 = 0x0048_3710;
const FIRST_BLOCK: u32 = 0x00;
const INITIALIZE_MESSAGE: u32 = 0x006e_d0e0;
const KIND: u32 = 0x20;
const LINKED_QUEUE_VTABLE: u32 = 0x0106_d678;
const LOCK_LABEL: u32 = 0x0106_d5f8;
const MANAGER_BYTES: u32 = 0x14c0;
const MANAGER_FILE: u32 = 0x0106_d560;
const MATCH: u32 = 0x0069_b1b0;
const MESSAGE_BYTES: u32 = 12;
const MESSAGE_POOL_VTABLE: u32 = 0x0106_d634;
const MISSING_DOOR_FORMAT: u32 = 0x0106_bb08;
const NAVMESH: u32 = 0x00;
const NAV_MESH_INFO_MAP_VTABLE: u32 = 0x0106_bb8c;
const PATHING_TASK_DATA_VTABLE: u32 = 0x0106_d550;
const PATH_LISTENER: u32 = 0x011d_6e5c;
const PATH_MANAGER_IMPL_CANCEL_PATHS: u32 = 0x0c34;
const PATH_MANAGER_IMPL_PAUSE_RETRIES: u32 = 0x0c28;
const PATH_MANAGER_IMPL_STATE: u32 = 0x0c24;
const PENDING_QUEUE: u32 = 0x0c50;
const POOL_CAPACITY: u32 = 256;
const PRINT_LINE: u32 = 0x005b_5e40;
const REMOVE_QUEUE: u32 = 0x1064;
const REQUEST_LOCK: u32 = 0x0c38;
const SECOND_BLOCK: u32 = 0x0c;
const SLOT_BYTES: u32 = 4;
const STATIC_QUEUE_VTABLE: u32 = 0x0106_d6d0;
const TASK_DATA_BYTES: u32 = 0x80;
const TASK_GROUP: u32 = 0x0c2c;
const TASK_INDEX: u32 = 0x1480;
const TES_POINTER: u32 = 0x011d_ea10;
const THREAD_SAFE_STRUCTURES_FILE: u32 = 0x0101_73f8;
const TRIANGLE: u32 = 0x04;
const VTABLE_CLOSE_POINT: u32 = 0x0106_b6fc;
const WORD_18: u32 = 0x18;
const WORD_1C: u32 = 0x1c;

fn read_count(e: &mut Engine, array: u32, cursor: &mut u32, file: Ptr) -> u32 {
    let count = e.with_stack(4, |e, local| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(local),
                crate::word_as(*cursor),
                4u32
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(local), 0u32)
            );
        }
        e.mem.u32(local.addr())
    });
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(array), crate::word_as(count), crate::word_as(1u32)); words array, count, 1u32);
    *cursor = cursor.wrapping_add(4);
    count
}

fn read_form_id(e: &mut Engine, file: Ptr, address: u32) -> u32 {
    e.with_stack(4, |e, local| {
        let value = e.mem.u32(address);
        e.mem.set_u32(local.addr(), value);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(local), 0u32)
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(local),
                crate::word_as(file)
            )
        );
        e.mem.u32(local.addr())
    })
}

fn read_nav_mesh_list(e: &mut Engine, array: u32, cursor: &mut u32, file: Ptr) {
    let count = read_count(e, array, cursor, file);
    for index in 0..count {
        let id = read_form_id(e, file, *cursor);
        if id == 0 {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            e.mem.set_u32(slot, 0);
        } else {
            let tes = e.global::<u32>(TES_POINTER);
            let map = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_af00,
                crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
            )
            .addr();
            let info = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_3d70,
                crate::pathing::navmesh::reference_by_id(
                    e,
                    crate::word_as(map),
                    crate::word_as(id)
                )
            );
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            e.mem.set_u32(slot, info);
        }
        *cursor = cursor.wrapping_add(4);
    }
}

// Typed from 0069d9a0
pub fn delete_triangle_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 != 0 {
        let count = e.mem.u32(this.addr().wrapping_sub(4));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(this),
                crate::word_as(CELL_SIZE),
                crate::word_as(count),
                crate::word_as(CELL_DESTRUCT)
            )
        );
        let block = this.addr().wrapping_sub(4);
        if flags & 1 != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
        }
        Ptr::new(block)
    } else {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_1800,
            crate::pathing::search::index_array_drop(e, crate::word_as(this))
        );
        if flags & 1 != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0069da10
pub fn cell_includes_triangle(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    triangle: u32,
    cell_index: u32,
) -> bool {
    let grid = e.get(this, NavMeshGrid::cells);
    let cell = cell_index.wrapping_mul(CELL_SIZE).wrapping_add(grid);
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), triangle);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_dee0,
            crate::pathing::path_messages::has_triangle_key(
                e,
                crate::word_as(cell),
                crate::word_as(word)
            )
        )
    })
}

// Typed from 0069dee0
pub fn has_triangle_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let index = typed_call!(
        crate::pathing::FAMILY,
        0x0069_b240,
        crate::pathing::simple_arrays::find_word(e, this, Ptr::new(key), 0, MATCH)
    );
    index != -1
}

// Typed from 0069df10
pub fn copy_triangle_cell(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (t, s) = (this.addr(), source.addr());
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let first = e.mem.u32(s);
    let word = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0068_efb0,
        crate::pathing::navmesh::info(e, crate::word_as(first))
    );
    e.mem.set_u32(t, word);
    let half = e.mem.u16(s + 4);
    e.mem.set_u16(t + 4, half);
    let last = e.mem.u32(s + 8);
    e.mem.set_u32(t + 8, last);
    this
}

// Typed from 0069df60
pub fn copy_triangle_point(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (t, s) = (this.addr(), source.addr());
    typed_call!(
        crate::pathing::FAMILY,
        0x0069_df10,
        crate::pathing::path_messages::copy_triangle_cell(e, this, source)
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0xc));
    for offset in [0xc, 0x10, 0x14] {
        let word = e.mem.u32(s + offset);
        e.mem.set_u32(t + offset, word);
    }
    this
}

// Typed from 0069dfd0
pub fn nav_mesh_triangle_edge_portal_load(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    file: Ptr,
    data: Ptr,
) {
    let base = this.addr();
    let form_id = e.mem.u32(data.addr());
    let navmesh = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), form_id);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1680, crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file)); registers file).u32() & 0xff != 0 {
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1080, crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(local), 0u32));
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5d50, crate::forms::tesform::add_compile_index(e, crate::word_as(local), crate::word_as(file)));
        e.mem.u32(local.addr())
    });
    if navmesh == 0 {
        e.mem.set_u32(base + NAVMESH, 0);
    } else {
        let tes = e.global::<u32>(TES_POINTER);

        let map = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_af00,
            crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
        )
        .addr();
        let pointer = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_3d70,
            crate::pathing::navmesh::reference_by_id(
                e,
                crate::word_as(map),
                crate::word_as(navmesh)
            )
        );
        e.mem.set_u32(base + NAVMESH, pointer);
    }
    let triangle = e.mem.u16(data.addr().wrapping_add(4));
    e.mem.set_u16(base + TRIANGLE, triangle);
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1680, crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file)); registers file).u32() & 0xff != 0 {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_7a90, crate::magic::effect_setting::swap_half(e, crate::word_as(base + TRIANGLE), 0u32));
    }
}

// Typed from 006a8a80
pub fn new_close_point_search(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7b10,
        crate::pathing::search::search_new(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_CLOSE_POINT);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x2074));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x2080));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x208c));
    e.mem.set_u32(base + 0x2058, 0);
    this
}

// Typed from 006a8b10
pub fn delete_close_point_search(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_8b40,
        crate::pathing::path_messages::destroy_close_point_search(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006a8b40
pub fn destroy_close_point_search(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLOSE_POINT);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7bc0,
        crate::pathing::navmesh_search::search_dtor(e, crate::word_as(this))
    );
}

// Typed from 006b4790
pub fn destroy_mesh_info(e: &mut Engine, this: Ptr<MeshRecord>) {
    let mesh = e.get(this, MeshRecord::mesh);
    if !mesh.is_null() {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_3100,
            crate::pathing::pathfind_cover::set_cover_location(e, crate::word_as(mesh), 0u32)
        );
    }
    let bounds = e.get(this, MeshRecord::bounds);
    if !bounds.is_null() {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_4850,
            crate::pathing::loadsave::scalar_delete(e, crate::word_as(bounds), 1u32)
        );
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04f0,
        crate::scripts::operations::bs_simple_array_destruct(
            e,
            crate::word_as(base.wrapping_add(0x44))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0069_af10,
        crate::dispatch::refs::info_array_drop(e, crate::word_as(base.wrapping_add(0x34)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0069_af10,
        crate::dispatch::refs::info_array_drop(e, crate::word_as(base.wrapping_add(0x24)))
    );
}

// Typed from 006b51a0
pub fn nav_mesh_info_set_from_portal_chunk(
    e: &mut Engine,
    this: Ptr<MeshRecord>,
    data: u32,
    file: Ptr,
    version: i32,
) {
    let base = this.addr();
    let mut cursor = data;
    read_nav_mesh_list(e, base.wrapping_add(0x24), &mut cursor, file);
    if version >= 11 {
        read_nav_mesh_list(e, base.wrapping_add(0x34), &mut cursor, file);
    }
    let doors = base.wrapping_add(0x44);
    let count = read_count(e, doors, &mut cursor, file);
    for index in 0..count {
        let id = read_form_id(e, file, cursor);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        e.mem.set_u32(slot, id);
        cursor = cursor.wrapping_add(4);
    }
}

// Typed from 006b5490
pub fn nav_mesh_info_init_door_pointers(e: &mut Engine, this: Ptr<MeshRecord>) {
    let doors = this.addr().wrapping_add(0x44);
    let mut count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors));
    let mut index = 0u32;
    while index < count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        let door_id = e.mem.u32(slot);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(door_id))
        );
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        e.mem.set_u32(slot, form);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        if e.mem.u32(slot) == 0 {
            let info_id = e.get(this, MeshRecord::id);
            e.call(PRINT_LINE, &args![MISSING_DOOR_FORMAT, info_id, door_id]);
            engine_core::typed_call!(crate::ai::FAMILY, 0x006b_f8f0, crate::ai::methods::bs_simple_array_item_change_remove(e, crate::word_as(doors), crate::word_as(index), true); words doors, index, 1u32);
            count = count.wrapping_sub(1);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 006b5a90
pub fn bounds_array_count(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.byte_add(0x58))
    )
}

// Typed from 006b5ab0
pub fn copy_mesh_info(e: &mut Engine, this: Ptr, destination: Ptr) {
    let source = this.addr();
    let target = destination.addr();
    for offset in [0x0u32, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x54] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(target + offset, word);
    }
    for offset in [0x24u32, 0x34, 0x44] {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_5330,
            crate::pathing::covered_move::uint_array_copy_to(
                e,
                crate::word_as(source + offset),
                crate::word_as(target + offset)
            )
        );
    }
    let own = e.mem.u32(source + 0x58);
    if own != 0 {
        if e.mem.u32(target + 0x58) == 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(BOUNDS_BYTES))
            )
            .addr();
            let created = if block == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_bcf0,
                    crate::pathing::navmesh_bounds::new(e, crate::word_as(block))
                )
                .addr()
            };
            e.mem.set_u32(target + 0x58, created);
        }
        let own = e.mem.u32(source + 0x58);
        let theirs = e.mem.u32(target + 0x58);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_cc80,
            crate::pathing::navmesh_bounds::copy(e, crate::word_as(own), crate::word_as(theirs))
        );
    } else {
        let theirs = e.mem.u32(target + 0x58);
        if theirs != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_4850,
                crate::pathing::loadsave::scalar_delete(e, crate::word_as(theirs), 1u32)
            );
        }
        e.mem.set_u32(target + 0x58, 0);
    }
}

// Typed from 006b5cd0
pub fn delete_info_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_5d00,
        crate::pathing::path_messages::destroy_info_map(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006b5d00
pub fn destroy_info_map(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NAV_MESH_INFO_MAP_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_6b20,
        crate::pathing::navmesh_info_map::clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_80d0,
        crate::pathing::navmesh_info_map::world_map_dtor(e, crate::word_as(this.addr() + 0x2c))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_7fd0,
        crate::pathing::navmesh_info_map::info_map_dtor(e, crate::word_as(this.addr() + 0x1c))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 006b6390
pub fn nav_mesh_info_destructor(
    e: &mut Engine,
    this: Ptr<MeshRecord>,
    flags: u32,
) -> Ptr<MeshRecord> {
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_4790,
        crate::pathing::path_messages::destroy_mesh_info(e, this)
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 006c75c0
pub fn delete_work_list(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_75f0,
        crate::pathing::path_messages::clear_work_list(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006c75f0
pub fn clear_work_list(e: &mut Engine, this: Ptr) {
    while e.mem.u32(this.addr() + 0xc) != 0 {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_7610,
            crate::pathing::path_messages::prune_work_list(e, this)
        );
    }
}

// Typed from 006c7610
pub fn prune_work_list(e: &mut Engine, this: Ptr) {
    let base = this.addr();

    e.with_stack(4, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), 6u32, 1u8, crate::word_as(THREAD_SAFE_STRUCTURES_FILE), 0xd0u32); words scope, 6u32, 1u32, THREAD_SAFE_STRUCTURES_FILE, 0xd0u32);
        let owner = e.mem.u32(base);
        let words = engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_f3e0, crate::lockfree::queue::thread_count(e, crate::word_as(owner))) << 1;
        // `new[]`'s size: an overflowing count asks for 0xffffffff bytes (006c766e..006c7675).
        let size = words.saturating_mul(SLOT_BYTES);
        let copy = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(size))).addr();
        let owner = e.mem.u32(base);
        let source = e.mem.u32(owner + 0x10);
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(copy), crate::word_as(source), crate::word_as(words << 2)));
        let mut kept = 0u32;
        let mut kept_count = 0u32;
        while e.mem.u32(base + 0x10) != 0 {
            let node = e.mem.u32(base + 0x10);
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            e.mem.set_u32(base + 0x10, next);
            let mut found = false;
            let mut index = 0u32;
            while index < words {
                if node == e.mem.u32(copy.wrapping_add(index.wrapping_mul(4))) {
                    found = true;
                    break;
                }
                index += 1;
            }
            if found {
                engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(node), crate::word_as(kept)));
                kept = node;
                kept_count = kept_count.wrapping_add(1);
            } else {
                engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(node), 0u32));
                engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(node)));
            }
        }
        engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(copy)));
        e.mem.set_u32(base + 0x10, kept);
        e.mem.set_u32(base + 0xc, kept_count);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

// Typed from 006dc890
pub fn save_path_record(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    let kind_byte = e.mem.u8(base + KIND);
    e.with_stack(4, |e, local| {
        e.mem.set_u8(local.addr(), kind_byte);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(local),
                1u32,
                0u32
            )
        );
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + WORD_18),
            4u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + WORD_1C),
            4u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FIRST_BLOCK),
            0xcu32,
            0u32
        )
    );
    if e.mem.u32(base + KIND) == 1 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + SECOND_BLOCK),
                0xcu32,
                0u32
            )
        );
    }
}

// Typed from 006dc910
pub fn load_path_record(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    let kind = e.with_stack(4, |e, local| {
        e.mem.set_u8(local.addr(), 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(local),
                1u32
            )
        );
        e.mem.u8(local.addr())
    });
    e.mem.set_u32(base + KIND, u32::from(kind));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + WORD_18),
            4u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + WORD_1C),
            4u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FIRST_BLOCK),
            0xcu32
        )
    );
    if e.mem.u32(base + KIND) == 1 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + SECOND_BLOCK),
                0xcu32
            )
        );
    }
}

// Typed from 006e9bd0
pub fn actor_pathing_message_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), u32::MAX);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 4),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 006e9cc0
pub fn pathing_task_data_construct(e: &mut Engine, this: Ptr, request: u32, source: u32) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_7850,
        crate::pathing::search::win32_tasklet_data_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), PATHING_TASK_DATA_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 0x18),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 0x1c),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + 0x20))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_be90,
        crate::pathing::ray_arrays::ray_request_array_new(e, crate::word_as(this.addr() + 0x40))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bee0,
        crate::pathing::ray_arrays::ray_result_array_new(e, crate::word_as(this.addr() + 0x50))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf60,
        crate::pathing::path_holders::holder_new(e, crate::word_as(this.addr() + 0x60), 0u32)
    );
    e.mem.set_u8(this.addr() + 0x64, 0);
    e.with_stack(8, |e, temporaries| {
        e.mem.set_u32(temporaries.addr() + 4, source);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bf30,
            crate::pathing::path_holders::holder_copy(
                e,
                crate::word_as(temporaries),
                crate::word_as(Ptr::<()>::new(temporaries.addr() + 4))
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_9db0,
            crate::pathing::path_messages::assign_task_data(
                e,
                this,
                Ptr::new(request),
                e.mem.u32(temporaries.addr())
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bf90,
            crate::pathing::path_holders::holder_drop(
                e,
                crate::word_as(Ptr::<()>::new(temporaries.addr() + 4))
            )
        );
    });
    this
}

// Typed from 006e9db0
pub fn assign_task_data(e: &mut Engine, this: Ptr, request: Ptr, source: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(this.addr() + 0x18),
            crate::word_as(request)
        )
    );
    e.with_stack(4, |e, source_slot| {
        e.mem.set_u32(source_slot.addr(), source);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bfb0,
            crate::pathing::search::assign_token(
                e,
                crate::word_as(this.addr() + 0x60),
                crate::word_as(source_slot)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bf90,
            crate::pathing::path_holders::holder_drop(e, crate::word_as(source_slot))
        );
    });
}

// Typed from 006e9e20
pub fn release_task_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PATHING_TASK_DATA_VTABLE);
    let mut index = 0u32;
    while index
        < typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, this.addr() + 0x40)
        )
    {
        let request_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x40, index)
        );
        let request = e.mem.u32(request_slot);
        if request != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_9f60,
                crate::pathing::task_data::request_delete(e, crate::word_as(request), 1u32)
            );
        }
        let path_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x50, index)
        );
        let path = e.mem.u32(path_slot);
        if path != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_9f90,
                crate::pathing::task_data::ray_cast_path_delete(e, crate::word_as(path), 1u32)
            );
        }
        index = index.wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf90,
        crate::pathing::path_holders::holder_drop(e, crate::word_as(this.addr() + 0x60))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf10,
        crate::pathing::ray_arrays::ray_result_array_destruct(
            e,
            crate::word_as(this.addr() + 0x50)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bec0,
        crate::pathing::ray_arrays::ray_request_array_destruct(
            e,
            crate::word_as(this.addr() + 0x40)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + 0x1c))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + 0x18))
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0ec0,
        crate::archives::file_cache::destroy_tasklet_data(e, crate::word_as(this))
    );
}

// Typed from 006eaa30
pub fn path_manager_impl_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c000,
        crate::pathing::path_messages::new_message_pool(e, crate::word_as(this.addr() + 4))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c090,
        crate::pathing::path_messages::new_linked_queue(
            e,
            crate::word_as(this.addr() + COMPLETIONS),
            crate::word_as(this.addr() + 4)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5fc0,
        crate::bs_core::pair::fn_00aa5fc0(e, crate::word_as(this.addr() + TASK_GROUP))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_fae0,
        crate::forms::lifecycle::initialize_critical_section_construct(
            e,
            crate::word_as(this.addr() + REQUEST_LOCK)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c340,
        crate::pathing::path_messages::new_static_queue(
            e,
            crate::word_as(this.addr() + PENDING_QUEUE)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c340,
        crate::pathing::path_messages::new_static_queue(
            e,
            crate::word_as(this.addr() + REMOVE_QUEUE)
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x006e_c660,
        crate::lockfree::map::construct_pathing_task_map(
            e,
            crate::word_as(this.addr() + TASK_INDEX),
            0x0cu32,
            0x25u32,
            0x0cu32
        )
    );
    e.mem.set_u32(this.addr() + PATH_MANAGER_IMPL_STATE, 0);
    e.mem
        .set_u32(this.addr() + PATH_MANAGER_IMPL_PAUSE_RETRIES, 0);
    e.mem
        .set_u8(this.addr() + PATH_MANAGER_IMPL_CANCEL_PATHS, 0);
    this
}

// Typed from 006eab30
pub fn path_manager_impl_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x006e_c870,
        crate::lockfree::map::destroy_pathing_task_map(e, crate::word_as(this.addr() + TASK_INDEX))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c3f0,
        crate::pathing::path_messages::destroy_static_queue(
            e,
            crate::word_as(this.addr() + REMOVE_QUEUE)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c3f0,
        crate::pathing::path_messages::destroy_static_queue(
            e,
            crate::word_as(this.addr() + PENDING_QUEUE)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0044_fb00,
        crate::dispatch::forward::forward_delete_critical_section(
            e,
            crate::word_as(this.addr() + REQUEST_LOCK)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c130,
        crate::pathing::path_messages::destroy_linked_queue(
            e,
            crate::word_as(this.addr() + COMPLETIONS)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bd30,
        crate::pathing::path_messages::destroy_message_pool(e, crate::word_as(this.addr() + 4))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 006eac70
pub fn submit_task(e: &mut Engine, this: Ptr, source_a: u32, source_b: u32) -> bool {
    e.with_stack(0x50, |e, locals| {
        let request_slot = locals.addr();
        let token_slot = locals.addr() + 4;
        let token_copy = locals.addr() + 8;
        let data_ref = locals.addr() + 12;
        let guard = locals.addr() + 16;


        e.mem.set_u32(request_slot, source_a);
        e.mem.set_u32(token_slot, source_b);
        let allocation = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(TASK_DATA_BYTES))).addr();
        let data = if allocation == 0 {
            0
        } else {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_bf30, crate::pathing::path_holders::holder_copy(e, crate::word_as(token_copy), crate::word_as(token_slot)));
            typed_call!(crate::pathing::FAMILY, 0x006e_9cc0, crate::pathing::path_messages::pathing_task_data_construct(e,
                Ptr::new(allocation),
                request_slot,
                e.mem.u32(token_copy)))
            .addr()
        };
        e.mem.set_u32(data_ref, data);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5e40, crate::pathing::tasklet::new(e, crate::word_as(guard)));
        engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(guard), crate::word_as(data)));
        let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, request_slot));
        let map = this.addr() + TASK_INDEX;
        e.vcall(map, 0x10, &args![key, data_ref, 1u32]);
        let cancelled = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5ec0, crate::pathing::tasklet::group_add(e, crate::word_as(this), crate::word_as(guard), 0u8); words this, guard, 0u32);
        if !cancelled {
            let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, request_slot));
            e.vcall(map, 0x14, &args![key]);
            let retained = e.mem.u32(data_ref);
            if retained != 0 {
                e.vcall(retained, 0, &args![1u32]);
            }
        }
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5e70, crate::pathing::tasklet::dtor(e, crate::word_as(guard)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(request_slot)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_bf90, crate::pathing::path_holders::holder_drop(e, crate::word_as(token_slot)));
        cancelled
    })
}

// Typed from 006eae40
pub fn update_requests(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(this.addr() + REQUEST_LOCK),
            0x0106_d5b0u32
        )
    );
    match e.mem.u32(this.addr() + PATH_MANAGER_IMPL_STATE) {
        1 => {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_6220,
                crate::bs_core::lock_ops::fn_00aa6220(e, crate::word_as(this.addr() + TASK_GROUP))
            ))
            .bool()
            {
                e.mem.set_u32(this.addr() + PATH_MANAGER_IMPL_STATE, 2);
            } else {
                let retries = e.mem.u32(this.addr() + PATH_MANAGER_IMPL_PAUSE_RETRIES);
                e.mem.set_u32(
                    this.addr() + PATH_MANAGER_IMPL_PAUSE_RETRIES,
                    retries.wrapping_add(1),
                );
            }
        }
        3 => {
            engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_62e0,
                crate::bs_core::lock_ops::fn_00aa62e0(e, crate::word_as(this.addr() + TASK_GROUP))
            );
            e.mem.set_u32(this.addr() + PATH_MANAGER_IMPL_STATE, 0);
            e.mem
                .set_u32(this.addr() + PATH_MANAGER_IMPL_PAUSE_RETRIES, 0);
        }
        _ => {}
    }
    e.with_stack(0x70, |e, locals| {
        let task_stack = locals.addr();
        let completion = locals.addr() + 0x20;
        let status_out = locals.addr() + 0x30;
        let task_out = locals.addr() + 0x34;
        let path_holder = locals.addr() + 0x38;
        let changed = locals.addr() + 0x3c;
        let point = locals.addr() + 0x40;
        e.mem.set_u32(locals.addr() + 0x48, 0);
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_c970, crate::lockfree::map::iterator_new(e, crate::word_as(task_stack)));
        while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(task_stack))) {
            let popped = engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c640, crate::lockfree::map::iterate_words(e, crate::word_as(this.addr() + TASK_INDEX), crate::word_as(task_stack), crate::word_as(status_out), crate::word_as(task_out), 1u8); words this.addr() + TASK_INDEX, task_stack, status_out, task_out, 1u32);
            if popped {


                let task_data: Ptr = Ptr::new(e.mem.u32(task_out));
                if (engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_c980, crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(task_data))) != 0) {
                    let built = engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_a350, crate::pathing::ray_build::build_pending(e, crate::word_as(task_data)));
                    let total = e.mem.u32(locals.addr() + 0x48).wrapping_add(built as u32);
                    e.mem.set_u32(locals.addr() + 0x48, total);
                    if total > 10 {
                        break;
                    }
                    if engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_a490, crate::pathing::search::all_paths_ready(e, crate::word_as(task_data))) {
                        engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_d4b0, crate::scripts::quest_state::stage_item_set_index(e, crate::word_as(task_data), 0u8); words task_data, 0u32);
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5e40, crate::pathing::tasklet::new(e, crate::word_as(point)));
                        engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(point), crate::word_as(task_data)));
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5ec0, crate::pathing::tasklet::group_add(e, crate::word_as(this), crate::word_as(point), 0u8); words this, point, 0u32);
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_5e70, crate::pathing::tasklet::dtor(e, crate::word_as(point)));
                    }
                }
            }
        }
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_a9d0, crate::pathing::manager_result::completion_init(e, crate::word_as(completion)));
        while e
            .vcall(this.addr() + COMPLETIONS, 0x10, &args![completion])
            .bool()
        {
            let kind = e.mem.i32(completion);
            if (0..=1).contains(&kind) {

                let data = e.mem.u32(completion + 4);
                let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data + 0x18));
                e.vcall(this.addr() + TASK_INDEX, 0x14, &args![key]);
                let reference = e.mem.u32(completion + 4);
                if reference != 0 {
                    e.vcall(reference, 0, &args![1u32]);
                }
            }
        }
        e.mem.set_u8(changed, 0);
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(path_holder), engine_core::Ptr::new(0)));
        while e
            .vcall(this.addr() + REMOVE_QUEUE, 0x10, &args![path_holder])
            .bool()
        {
            if engine_core::typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) {
                let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path_holder));


                let resolved = engine_core::typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e));
                engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_ac60, crate::task_queue::interface::fn_0087ac60(e, crate::word_as(resolved), crate::word_as(item)));
            } else {
                let listener = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, PATH_LISTENER)
                );
                let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path_holder));
                e.vcall(listener, 0xe8, &args![item]);
            }
            e.mem.set_u8(changed, 1);
        }
        while e
            .vcall(this.addr() + PENDING_QUEUE, 0x10, &args![path_holder])
            .bool()
        {
            if engine_core::typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) {
                let global = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, PATH_LISTENER)
                );
                let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path_holder));


                let resolved = engine_core::typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e));
                engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_ac00, crate::task_queue::interface::task_queue_interface_queue_node_attach(e, crate::word_as(resolved), crate::word_as(item), crate::word_as(global), 1u8, 0u8); words resolved, item, global, 1u32, 0u32);
            } else {
                let listener = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, PATH_LISTENER)
                );
                let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path_holder));
                e.vcall(listener, 0xdc, &args![item, 1u32]);
            }
            e.mem.set_u8(changed, 1);
        }
        if e.mem.u8(changed) != 0 {
            if engine_core::typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) {
                let global = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, PATH_LISTENER)
                );

                let resolved = engine_core::typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e));
                engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_ad50, crate::task_queue::interface::fn_0087ad50(e, crate::word_as(resolved), crate::word_as(global)));
            } else {
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), 0.0f32, 0u8, 0u8); words point, 0.0f32, 0u32, 0u32);
                let global = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, PATH_LISTENER)
                );
                engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(global), crate::word_as(point)));
            }
        }
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_38c0, crate::game_update::tes_helpers::leave_lock(e, crate::word_as(this.addr() + REQUEST_LOCK)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(path_holder)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(completion)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_bdc0, crate::pathing::storage::task_stack_base_destruct(e, crate::word_as(task_stack)));
    });
}

// Typed from 006eb440
pub fn cancel_requests(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(this.addr() + REQUEST_LOCK),
            crate::word_as(LOCK_LABEL)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_09d0,
        crate::pathing::obstacle_manager::flush_tasklet_group(e, crate::word_as(this))
    );
    e.mem
        .set_u8(this.addr() + PATH_MANAGER_IMPL_CANCEL_PATHS, 1);
    engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_b670, crate::pathing::manager_state::cancel_unless_complete(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    e.with_stack(0x70, |e, locals| {
        let completion = locals.addr();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_a9d0, crate::pathing::manager_result::completion_init(e, crate::word_as(completion)));
        loop {
            if !e
                .vcall(this.addr() + COMPLETIONS, 0x10, &args![completion])
                .bool()
            {
                break;
            }
            let kind = e.mem.i32(completion);
            if (0..=1).contains(&kind) {

                let data = e.mem.u32(completion + 4);
                let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data + 0x18));
                e.vcall(this.addr() + TASK_INDEX, 0x14, &args![key]);
                let reference = e.mem.u32(completion + 4);
                if reference != 0 {
                    e.vcall(reference, 0, &args![1u32]);
                }
            }
        }
        let task_stack = locals.addr() + 0x20;
        let first_out = locals.addr() + 0x40;
        let task_out = locals.addr() + 0x44;
        let actor_message = locals.addr() + 0x50;
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_c970, crate::lockfree::map::iterator_new(e, crate::word_as(task_stack)));
        while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(task_stack))) {
            if engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c640, crate::lockfree::map::iterate_words(e, crate::word_as(this.addr() + TASK_INDEX), crate::word_as(task_stack), crate::word_as(first_out), crate::word_as(task_out), 1u8); words this.addr() + TASK_INDEX, task_stack, first_out, task_out, 1u32)
            {
                let data = e.mem.u32(task_out);
                let listener =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data + 0x60));
                let _: u32 = e
                    .call(0x006e_9c00, &args![actor_message, 1u32, data + 0x1c])
                    .u32();
                e.vcall(listener, 4, &args![actor_message]);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0080_0190, crate::pathing::path_messages::actor_pathing_message_destruct(e, crate::word_as(actor_message)));
                if data != 0 {
                    e.vcall(data, 0, &args![1u32]);
                }
            }
        }
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c480, crate::lockfree::map::clear(e, crate::word_as(this.addr() + TASK_INDEX), 0u8); words this.addr() + TASK_INDEX, 0u32);
        engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_6060, crate::bs_core::bsreadwritelock::bs_read_write_lock_lock_for_write(e,crate::word_as(this.addr() + TASK_GROUP)));
        e.mem.set_u32(this.addr() + PATH_MANAGER_IMPL_STATE, 2);
        e.mem
            .set_u8(this.addr() + PATH_MANAGER_IMPL_CANCEL_PATHS, 0);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_08e0, crate::pathing::obstacle_manager::check_tasklet_group(e, crate::word_as(this)));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_38c0, crate::game_update::tes_helpers::leave_lock(e, crate::word_as(this.addr() + REQUEST_LOCK)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_bdc0, crate::pathing::storage::task_stack_base_destruct(e, crate::word_as(task_stack)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(completion)));
    });
}

// Typed from 006eb6b0
pub fn clear_task_matches(e: &mut Engine, this: Ptr, key: u32) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(this.addr() + REQUEST_LOCK),
            crate::word_as(LOCK_LABEL)
        )
    );
    e.with_stack(0x30, |e, locals| {
        let task_stack = locals.addr();
        let first_out = locals.addr() + 0x20;
        let task_out = locals.addr() + 0x24;
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_c970, crate::lockfree::map::iterator_new(e, crate::word_as(task_stack)));
        while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(task_stack))) {
            if engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c640, crate::lockfree::map::iterate_words(e, crate::word_as(this.addr() + TASK_INDEX), crate::word_as(task_stack), crate::word_as(task_out), crate::word_as(first_out), 1u8); words this.addr() + TASK_INDEX, task_stack, task_out, first_out, 1u32)
            {
                let data = e.mem.u32(task_out);
                let cancel_data = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_9900, crate::pathing::search::at_5c(e, crate::word_as(data)));
                if e.mem.u32(cancel_data + 4) == key {
                    let cancel_data = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_9900, crate::pathing::search::at_5c(e, crate::word_as(data)));
                    e.mem.set_u32(cancel_data + 4, 0);
                    let cancel_data = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_9900, crate::pathing::search::at_5c(e, crate::word_as(data)));
                    e.mem.set_u32(cancel_data, 0);
                }
            }
        }
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_38c0, crate::game_update::tes_helpers::leave_lock(e, crate::word_as(this.addr() + REQUEST_LOCK)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_bdc0, crate::pathing::storage::task_stack_base_destruct(e, crate::word_as(task_stack)));
    });
}

// Typed from 006eb890
pub fn delete_manager_impl(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_ab30,
        crate::pathing::path_messages::path_manager_impl_destruct(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006eb8c0
pub fn initialize_manager(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0x2du32, 1u8, crate::word_as(MANAGER_FILE), 0x56au32); words guard, 0x2du32, 1u32, MANAGER_FILE, 0x56au32);
        let allocation = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(MANAGER_BYTES))).addr();
        let implementation = if allocation == 0 {
            Ptr::NULL
        } else {
            typed_call!(crate::pathing::FAMILY, 0x006e_aa30, crate::pathing::path_messages::path_manager_impl_construct(e, Ptr::new(allocation)))
        };
        e.mem.set_u32(this.addr(), implementation.addr());
        let initialized = engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_abe0, crate::pathing::task_group::initialize(e, crate::word_as(implementation)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        initialized
    })
}

// Typed from 006eb980
pub fn stop_manager(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_ac40,
        crate::pathing::task_group::destroy(e, crate::word_as(e.mem.u32(this.addr())))
    );
    let implementation = e.mem.u32(this.addr());
    if implementation != 0 {
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_b890,
            crate::pathing::path_messages::delete_manager_impl(e, Ptr::new(implementation), 1)
        );
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 006ebc50
pub fn update_manager(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_ae40,
        crate::pathing::path_messages::update_requests(e, Ptr::new(e.mem.u32(this.addr())))
    )
}

// Typed from 006ebcf0
pub fn cancel_manager(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_b440,
        crate::pathing::path_messages::cancel_requests(e, Ptr::new(e.mem.u32(this.addr())))
    )
}

// Typed from 006ebd10
pub fn clear_request_references(e: &mut Engine, this: Ptr, key: u32) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_b6b0,
        crate::pathing::path_messages::clear_task_matches(e, Ptr::new(e.mem.u32(this.addr())), key)
    )
}

// Typed from 006ebd30
pub fn destroy_message_pool(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MESSAGE_POOL_VTABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + 12),
            crate::word_as(MESSAGE_BYTES),
            crate::word_as(POOL_CAPACITY),
            crate::word_as(DESTROY_MESSAGE)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bda0,
        crate::pathing::storage::free_list_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 006ebe00
pub fn delete_message_pool(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bd30,
        crate::pathing::path_messages::destroy_message_pool(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006ec000
pub fn new_message_pool(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cc40,
        crate::pathing::manager_lists::free_list_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), MESSAGE_POOL_VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            this.addr() + 12,
            MESSAGE_BYTES,
            POOL_CAPACITY,
            INITIALIZE_MESSAGE,
            DESTROY_MESSAGE
        ],
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_d040,
        crate::pathing::message_pool::link_elements(e, this, POOL_CAPACITY, this.addr() + 12)
    );
    this
}

// Typed from 006ec090
pub fn new_linked_queue(e: &mut Engine, this: Ptr, pool: u32) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cb40,
        crate::pathing::queue::linked_queue_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), LINKED_QUEUE_VTABLE);
    e.mem.set_u32(this.addr() + 8, pool);
    e.mem.set_u32(this.addr() + 12, 0);
    e.mem.set_u32(this.addr() + 16, this.addr() + 12);
    this
}

// Typed from 006ec130
pub fn destroy_linked_queue(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LINKED_QUEUE_VTABLE);
    e.with_stack(8, |e, message| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_a9d0,
            crate::pathing::manager_result::completion_init(e, crate::word_as(message))
        );
        while engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_c390,
            crate::ai::combat_behavior::bst_common_message_queue_actor_pathing_message_try_pop(
                e,
                crate::word_as(this),
                crate::word_as(message)
            )
        ) {}
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(message))
        );
    });
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c1c0,
        crate::pathing::path_holders::pathing_message_queue_drop(e, crate::word_as(this))
    );
}

// Typed from 006ec230
pub fn delete_queue_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c1e0,
        crate::pathing::path_holders::pathing_message_queue_base_drop(e, crate::word_as(this))
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006ec340
pub fn new_static_queue(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cb70,
        crate::pathing::queue::static_queue_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), STATIC_QUEUE_VTABLE);
    for offset in [0x408, 0x40c, 0x410] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    this
}

// Typed from 006ec3f0
pub fn destroy_static_queue(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), STATIC_QUEUE_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_c410,
        crate::pathing::path_holders::av_object_queue_drop(e, crate::word_as(this))
    );
}

// Typed from 006ec7e0
pub fn evaluate_request(
    e: &mut Engine,
    this: Ptr,
    manager: u32,
    request: u32,
    context: u32,
    mode: u8,
) -> u8 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(this.addr() + 0x20), 0u32)
    );

    let candidate = engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_9f80,
        crate::lockfree::map::interface_of(e, crate::word_as(this))
    )
    .addr();
    let result = e
        .call(
            0x0044_d240,
            &args![candidate, manager, request, context, mode],
        )
        .u8();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(this.addr() + 0x20))
    );
    result
}

// Typed from 006eca80
pub fn linked_message_queue_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_c130,
        crate::pathing::path_messages::destroy_linked_queue(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006ecab0
pub fn static_message_queue_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_c3f0,
        crate::pathing::path_messages::destroy_static_queue(e, this)
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006ecae0
pub fn path_manager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x006e_c870,
        crate::lockfree::map::destroy_pathing_task_map(e, crate::word_as(this))
    );
    super::smoother_arrays::free_if_flagged(e, this, flags)
}

// Typed from 006ecb10
pub fn recycle_message_node(e: &mut Engine, this: Ptr, node: Ptr) {
    let item = e.mem.u32(node.addr());
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cce0,
        crate::pathing::manager_lists::tls_data_init(e, crate::word_as(Ptr::<()>::new(item)))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cc70,
        crate::pathing::manager_lists::free_list_prepend(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
}

// Typed from 006ecd00
pub fn allocate_message_node(e: &mut Engine, pool: Ptr, output: Ptr, message: u32) -> bool {
    if !engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cd60,
        crate::pathing::message_pool::take_message(e, pool, output)
    ) {
        return false;
    }
    let node = e.mem.u32(output.addr());
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_ce00,
        crate::pathing::message_pool::replace_message(e, Ptr::new(node), Ptr::new(message))
    );
    true
}

// Typed from 00800190
pub fn actor_pathing_message_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + 4))
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0069_d9a0, delete_triangle_array(Ptr, u32) -> Ptr),
        entry!(
            0x0069_da10,
            cell_includes_triangle(Ptr<NavMeshGrid>, u32, u32) -> bool
        ),
        entry!(0x0069_dee0, has_triangle_key(Ptr, u32) -> bool),
        entry!(0x0069_df10, copy_triangle_cell(Ptr, Ptr) -> Ptr),
        entry!(0x0069_df60, copy_triangle_point(Ptr, Ptr) -> Ptr),
        entry!(
            0x0069_dfd0,
            nav_mesh_triangle_edge_portal_load(Ptr, u32, Ptr, Ptr)
        ),
        entry!(0x006a_8a80, new_close_point_search(Ptr) -> Ptr),
        entry!(0x006a_8b10, delete_close_point_search(Ptr, u32) -> Ptr),
        entry!(0x006a_8b40, destroy_close_point_search(Ptr)),
        entry!(0x006b_4790, destroy_mesh_info(Ptr<MeshRecord>)),
        entry!(
            0x006b_51a0,
            nav_mesh_info_set_from_portal_chunk(Ptr<MeshRecord>, u32, Ptr, i32)
        ),
        entry!(
            0x006b_5490,
            nav_mesh_info_init_door_pointers(Ptr<MeshRecord>)
        ),
        entry!(0x006b_5a90, bounds_array_count(Ptr) -> u32),
        entry!(0x006b_5ab0, copy_mesh_info(Ptr, Ptr)),
        entry!(0x006b_5cd0, delete_info_map(Ptr, u32) -> Ptr),
        entry!(0x006b_5d00, destroy_info_map(Ptr)),
        entry!(
            0x006b_6390,
            nav_mesh_info_destructor(Ptr<MeshRecord>, u32) -> Ptr<MeshRecord>
        ),
        entry!(0x006c_75c0, delete_work_list(Ptr, u32) -> Ptr),
        entry!(0x006c_75f0, clear_work_list(Ptr)),
        entry!(0x006c_7610, prune_work_list(Ptr)),
        entry!(0x006d_c890, save_path_record(Ptr, Ptr)),
        entry!(0x006d_c910, load_path_record(Ptr, Ptr)),
        entry!(0x006e_9bd0, actor_pathing_message_construct(Ptr) -> Ptr),
        entry!(0x006e_9cc0, pathing_task_data_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x006e_9db0, assign_task_data(Ptr, Ptr, u32)),
        entry!(0x006e_9e20, release_task_data(Ptr)),
        entry!(0x006e_aa30, path_manager_impl_construct(Ptr) -> Ptr),
        entry!(0x006e_ab30, path_manager_impl_destruct(Ptr)),
        entry!(0x006e_ac70, submit_task(Ptr, u32, u32) -> bool),
        entry!(0x006e_ae40, update_requests(Ptr)),
        entry!(0x006e_b440, cancel_requests(Ptr)),
        entry!(0x006e_b6b0, clear_task_matches(Ptr, u32)),
        entry!(0x006e_b890, delete_manager_impl(Ptr, u32) -> Ptr),
        entry!(0x006e_b8c0, initialize_manager(Ptr) -> bool),
        entry!(0x006e_b980, stop_manager(Ptr)),
        entry!(0x006e_bc50, update_manager(Ptr)),
        entry!(0x006e_bcf0, cancel_manager(Ptr)),
        entry!(0x006e_bd10, clear_request_references(Ptr, u32)),
        entry!(0x006e_bd30, destroy_message_pool(Ptr)),
        entry!(0x006e_be00, delete_message_pool(Ptr, u32) -> Ptr),
        entry!(0x006e_c000, new_message_pool(Ptr) -> Ptr),
        entry!(0x006e_c090, new_linked_queue(Ptr, u32) -> Ptr),
        entry!(0x006e_c130, destroy_linked_queue(Ptr)),
        entry!(0x006e_c230, delete_queue_base(Ptr, u32) -> Ptr),
        entry!(0x006e_c340, new_static_queue(Ptr) -> Ptr),
        entry!(0x006e_c3f0, destroy_static_queue(Ptr)),
        entry!(0x006e_c7e0, evaluate_request(Ptr, u32, u32, u32, u8) -> u8),
        entry!(0x006e_ca80, linked_message_queue_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006e_cab0, static_message_queue_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006e_cae0, path_manager_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006e_cb10, recycle_message_node(Ptr, Ptr)),
        entry!(0x006e_cd00, allocate_message_node(Ptr, Ptr, u32) -> bool),
        entry!(0x0080_0190, actor_pathing_message_destruct(Ptr)),
    ]
}
