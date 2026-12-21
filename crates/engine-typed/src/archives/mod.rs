//! The archives family: the archive manager's question "which listed archive owns this file
//! entry?", asked for every file the game opens from a BSA (models, textures, terrain chunks,
//! sounds). The answer comes from a walk over every listed archive and, in each, over every
//! directory's block of 16-byte file entries until one holds the entry's address. On the
//! crowded Goodsprings street that walk made about 16,000 calls by address a frame on main
//! (`NV_CALL_COUNT`, 2026-11-23): one per directory asked.
//!
//! - [`lookup`]: the walk (`00af6910`), an archive's test of its directories (`00afdc00`) and a
//!   directory's test of its file entries (`00afdbc0`).
//! - [`files`]: `BSFile`, the buffered file stream (construct, read, write, seek, close).
//! - [`finder`]: the file finder (`GetFile`, the search-path walk, file lists, path hashes).
//! - [`search_paths`]: search paths and lists, the file cache, the system file's members and the
//!   archive record byte swaps.
//! - [`tasklets`]: the tasklet manager's task groups and hooks.
//!
//! Reached: `00af6910` by address from the two `GetFileIndex` virtuals (`0043bfe0`, `006fc440`),
//! the model loader and the distant terrain chunks, and from `00af6340` (`GetFile`'s step);
//! `00afdc00` from the walk only (the typed walk calls it directly); `00afdbc0` from `00afdc00`
//! only. Each stays registered at its exe address.
//!
//! Stage 1: the archives stay in guest memory where the game made them. **Integers only**, so the
//! row is [`Threads::Both`].

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod archive_object;
pub mod extension;
pub mod file_cache;
pub mod file_list;
pub mod file_queries;
pub mod files;
pub mod find;
pub mod find_file;
pub mod finder;
pub mod invalidation;
pub mod lookup;
pub mod loose;
pub mod member;
pub mod opening;
pub mod paths;
pub mod records;
pub mod registry;
pub mod search_paths;
pub mod settings;
pub mod tables;
pub mod tasklets;
pub mod unplaced_b_g3;

/// This family's bit: what each `typed_call!` of it names (32, the first id of the widened flag
/// word; the ids below it are taken or held).
pub const FAMILY: FamilyId = FamilyId::new(32);

/// `NV_TYPED=archives`. A plain native conversion proved by its differential tests (real archive
/// directory tables included), so on unless `NV_TYPED` says otherwise.
pub static ARCHIVES: Family = Family {
    name: "archives",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        entry!(0x00af_bfa0, member::set_swap(Ptr, bool)),
        entry!(0x00af_c620, member::set_compressed_swap(Ptr, bool)),
        entry!(0x00af_bc70, member::transfer_30(Ptr, u32, u32) -> u32),
        entry!(0x00af_bde0, member::transfer_2c(Ptr, u32, u32) -> u32),
        entry!(0x00af_b780, member::size(Ptr) -> u32),
        entry!(0x00af_c0a0, member::unpacked_size(Ptr) -> u32),
        entry!(0x00af_c0c0, member::unpacked_length(Ptr) -> u32),
        entry!(0x00af_bf60, member::attached(Ptr) -> bool),
        entry!(0x00af_c410, member::compressed_attached(Ptr) -> bool),
        entry!(0x00af_b5f0, member::open(Ptr, u8, u8) -> bool),
        entry!(0x00af_c060, member::open_compressed(Ptr, u8, u8) -> bool),
        entry!(0x00af_b670, member::seek(Ptr, u32, u32)),
        entry!(0x00af_b520, member::destroy(Ptr)),
        entry!(0x00af_bfe0, member::destroy_compressed(Ptr)),
        entry!(0x00af_b7a0, member::read_at(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00af_bbf0, member::read(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_bf80, member::read_callback(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_c660, member::inflate_callback(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_b300, member::construct(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00af_c430, member::construct_compressed(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00af_c0e0, member::read_compressed(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_c720, records::destroy_pointer(Ptr)),
        entry!(0x00af_c770, records::copy_pointer(Ptr, Ptr) -> Ptr),
        entry!(0x00af_d1b0, records::assign(Ptr, u32) -> Ptr),
        entry!(0x00af_c7f0, records::destroy_list(Ptr)),
        entry!(0x00af_c880, records::insert_before(Ptr, Ptr)),
        entry!(0x00af_cc10, records::append(Ptr, Ptr)),
        entry!(0x00af_c960, records::remove(Ptr, Ptr)),
        entry!(0x00af_caf0, records::clear(Ptr)),
        entry!(0x00af_c680, records::delete_archive(Ptr, u32) -> Ptr),
        entry!(0x00af_ce80, records::delete_reference(u32, u32) -> Ptr),
        entry!(0x00af_cce0, records::init_hash_array(Ptr) -> Ptr),
        entry!(0x00af_cdc0, records::destroy_hash_array(Ptr) -> u32),
        entry!(0x00af_ce90, records::compare(Ptr, Ptr) -> i32),
        entry!(0x00af_cf00, records::compare_name(Ptr, Ptr) -> i32),
        entry!(0x00af_b170, records::name_mode(Ptr, u8, u32) -> u8),
        entry!(0x00af_d020, records::keeps_names(Ptr) -> bool),
        entry!(0x00af_d8b0, records::init_header(Ptr) -> Ptr),
        entry!(0x00af_a8e0, records::collision(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00b0_1510, loose::object_exists(u32, u32) -> u8),
        entry!(0x00b0_1af0, loose::exists(u32) -> u8),
        entry!(0x00b0_1b60, loose::last_write(u32, u32) -> u8),
        entry!(0x00b0_1bc0, loose::allow_loose(Ptr, u32, u32) -> u32),
        entry!(0x00b0_1be0, loose::allow_search(Ptr, u32, u32) -> u32),
        entry!(0x00b0_1590, loose::count_newer(u32, u32, u32, u32) -> u32),
        entry!(0x00b0_1930, loose::add_loose_files(u32, u32, u32)),
        entry!(0x00b0_1800, loose::buffered_read(Ptr, u32, u32) -> u32),
        entry!(0x00b0_06b0, file_cache::set_directory(Ptr, u32) -> u32),
        entry!(0x00b0_0720, file_cache::next_file(Ptr, Ptr) -> u32),
        entry!(0x00b0_07d0, file_cache::close_search(Ptr) -> u32),
        entry!(0x00b0_0820, file_cache::construct_search(Ptr, u32) -> Ptr),
        entry!(0x00b0_0860, file_cache::destroy_search(Ptr) -> u32),
        entry!(0x00b0_08d0, file_cache::package_name(Ptr) -> u32),
        entry!(0x00b0_0900, file_cache::construct_system_file(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00b0_0950, file_cache::close_system_file(Ptr)),
        entry!(0x00b0_0980, file_cache::invoke_callback(u32, u32, u32) -> u8),
        entry!(0x00b0_0ec0, file_cache::destroy_tasklet_data(Ptr)),
        entry!(0x00b0_0f20, file_cache::construct_cache(Ptr) -> Ptr),
        entry!(0x00b0_1020, file_cache::destroy_cache(Ptr)),
        entry!(0x00b0_1040, file_cache::start_cache(Ptr) -> u32),
        entry!(0x00b0_1080, file_cache::pause_worker(u32)),
        entry!(0x00b0_10d0, file_cache::request_pause(u32)),
        entry!(0x00b0_1130, file_cache::stop_worker(u32)),
        entry!(0x00b0_11b0, file_cache::is_redirected(Ptr, u32) -> bool),
        entry!(0x00b0_11e0, file_cache::redirected_at(Ptr, i32) -> bool),
        entry!(0x00b0_1220, file_cache::enter_guard(Ptr, u32) -> Ptr),
        entry!(0x00b0_12a0, file_cache::leave_guard(Ptr)),
        entry!(0x00b0_12f0, file_cache::set_paths(Ptr, u32, u32)),
        entry!(0x00b0_1c00, file_cache::construct_win32_cache(Ptr) -> Ptr),
        entry!(0x00b0_1c20, file_cache::destroy_win32_cache(Ptr)),
        entry!(0x00af_dbc0, lookup::directory_holds(u32, u32) -> bool),
        entry!(0x00af_dc00, lookup::archive_holds(Ptr, u32) -> bool),
        entry!(0x00af_6910, lookup::owner_of(Ptr, u32) -> u32),
        entry!(0x00af_4170, paths::texture_path_offset(Ptr, bool) -> u32),
        entry!(0x00af_4200, paths::data_relative_path(Ptr, Ptr, u32) -> bool),
        entry!(0x00af_4250, paths::model_path(Ptr, Ptr, u32)),
        entry!(0x00af_4310, paths::without_data(Ptr, Ptr, u32)),
        entry!(0x00af_4390, settings::profiling() -> bool),
        entry!(0x00af_43a0, settings::set_archive_settings(u8, Ptr, Ptr, u32)),
        entry!(0x00af_4460, settings::set_collision_checks(u8)),
        entry!(0x00af_4470, settings::set_three_words(u32, u32, u32)),
        entry!(0x00af_4490, settings::set_invalidation(u8, Ptr)),
        entry!(0x00af_44f0, settings::free_strings()),
        entry!(0x00af_4540, settings::default_buffer_size()),
        entry!(0x00af_4550, opening::open_master_archives() -> bool),
        entry!(0x00af_4be0, opening::open_archive(Ptr, u16, u8) -> u32),
        entry!(0x00af_5320, registry::find_by_name(Ptr) -> u32),
        entry!(0x00af_5480, registry::add(u32)),
        entry!(0x00af_5550, registry::remove(u32) -> bool),
        entry!(0x00af_56d0, registry::remove_if_listed(u32) -> bool),
        entry!(0x00af_5700, registry::remove_by_name(u32) -> bool),
        entry!(0x00af_5820, registry::shut_down()),
        entry!(0x00af_59e0, registry::cleanup_strings_after_startup()),
        entry!(0x00af_59f0, registry::build_name_tables()),
        entry!(0x00af_5ab0, invalidation::read_file(Ptr)),
        entry!(0x00af_5e40, invalidation::invalidate_file(u32) -> bool),
        entry!(0x00af_5fa0, find_file::get_file(Ptr, u32, u32) -> u32),
        entry!(0x00af_6160, find_file::archive_of(Ptr, u32) -> u32),
        entry!(0x00af_6320, find_file::has_file(Ptr, u32) -> bool),
        entry!(0x00af_6340, find_file::file_of_entry(u32, Ptr, u32, u32) -> u32),
        entry!(0x00af_6430, find_file::entry_in_slot(u32, u32, u32, u32) -> u32),
        entry!(0x00af_6540, find_file::entry_of_type(u8, u32, u32, u32) -> u32),
        entry!(0x00af_6690, file_queries::first_file_entry(u32, u32, u32, u32) -> u32),
        entry!(0x00af_67d0, file_queries::entry_name(u32, u32, u32) -> bool),
        entry!(0x00af_6ba0, file_list::add_to_file_list(u32, Ptr, Ptr, u32)),
        entry!(0x00af_6e50, file_list::sort_hashes(Ptr, i32, i32)),
        entry!(0x00af_7060, file_list::add_archive_files(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00af_7400, file_queries::random_file_in_directory(u32, u32, u32) -> bool),
        entry!(0x00af_7800, file_queries::smallest_file_in_directory(u32, u32, u32) -> bool),
        entry!(0x00af_7c40, file_queries::each_archive_per_file(u32, u32, u32)),
        entry!(0x00af_7d80, extension::type_of_name(Ptr) -> u32),
        entry!(0x00af_7db0, extension::type_of_extension(Ptr) -> u32),
        entry!(0x00af_7e80, file_queries::name_has_hash(u32, u32) -> bool),
        entry!(0x00af_7eb0, archive_object::construct(Ptr, Ptr, u32, u8, u8) -> Ptr),
        entry!(0x00af_8e60, tables::destroy(Ptr)),
        entry!(0x00af_8f10, tables::build_file_names(Ptr)),
        entry!(0x00af_9230, tables::free_directory_names(Ptr)),
        entry!(0x00af_92f0, tables::free_file_names(Ptr, bool)),
        entry!(0x00af_9410, tables::free_directories(Ptr)),
        entry!(0x00af_94c0, tables::directory_name(Ptr, u32) -> u32),
        entry!(0x00af_96d0, tables::file_name(Ptr, u32, u32) -> u32),
        entry!(0x00af_9ad0, find::directory_of(Ptr, u32) -> u32),
        entry!(0x00af_9b60, find::file_of(Ptr, u32, u32) -> u32),
        entry!(0x00af_9ba0, find::name_of(Ptr, u32) -> u32),
        entry!(0x00af_9bf0, find::find(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00af_9c50, find::find_directory(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00af_a120, find::find_file(Ptr, u32, Ptr, Ptr, Ptr, bool) -> bool),
        entry!(0x00af_a6e0, find::find_entry(Ptr, Ptr, Ptr, Ptr) -> u32),
    ];
    all.extend(files::funcs());
    all.extend(finder::funcs());
    all.extend(search_paths::funcs());
    all.extend(tasklets::funcs());
    all.extend(unplaced_b_g3::funcs());
    all
}
