//! The dispatch family (speed batch D1 of the migration, stage 1): the functions the town calls by
//! address most often, picked by calls by address a frame in a profiled Goodsprings run, each with
//! the callers whose call sites make those calls, so that the calls become Rust calls. A typed
//! callee reached by address from a translation still pays the call by address; a typed caller
//! calling it with `typed_call!` doesn't. The list with each function's calls a frame is
//! `measure/typed/hand/batchD1.tsv` (private).
//!
//! - [`math`]: the transforms' and matrices' arithmetic (compose, invert, transpose, matrix times
//!   matrix and vector), points scaled and normalised, the multi-bound box's corners, the 4x4
//!   inverse for the shaders, the Havok vector scale, float closeness; a point divided by its length,
//!   the identity transform, the clamped arc cosine;
//! - [`ray`]: the ray-triangle test every pick of a triangle runs (the crosshair's pick of the actors in
//!   view, VATS, the decals), at the running thread's precision ([`crate::native::Real`]);
//! - [`scene`]: the scene graph's walks and getters: an object's controllers, children and their
//!   updates, the collision object and its RTTI cast, a reference's 3D, the frustum test of a bound,
//!   the geometry's immediate render;
//! - [`refs`]: the counted references, the recursive spin lock, lists, arrays and the small getters
//!   the AI, the inventory, the HUD's compass and the process levels call on every actor; and the
//!   word map's lookup (`00853130`), which a quicksave makes about 230,000 times in its one frame
//!   (2026-11-10: about 30 ms of the 120 ms save frame by address), registered too at `00a1e380`,
//!   the exe's second copy of the same body (the menus' maps and the threads' scrap heaps).
//! - [`extra`]: the extra data lookup (`00410220`) and four getters over it, which the process lists
//!   ask for every actor when a reference goes away.
//! - [`saveload`]: the clean-up of expired cells' data that every save runs first (`0084ab20`), its
//!   expiry queue a native hash map.
//! - [`tile`]: the menus' tile values (the sorted trait array's find, with the C runtime's
//!   `bsearch`, and insert, `GetValue`, `GetOrCreateValue`), the reaction map's `AddReaction` and
//!   `ClearActions`, the pointer maps' `SetAt` and the menu string map's and integer maps' hash and
//!   compare, which the map lookup calls directly; and the tiles' trait getters and setters
//!   (`GetFloat`, `GetString`, `IsTrue`, `SetFloat`, `SetString`, `SetInt`, `Poke`, the absolute
//!   position sums, `Lock`/`Unlock`) and `ValueChangeEvent`, which the HUD's update calls on every
//!   frame (its compass alone about 1,700 calls a frame on the street). The value's own `SetFloat`
//!   and `SetString` are the wrapped family's and are called by address (overridable). `CalculateValue`
//!   (`00a09410`) is typed here too and is still always called by address, its translated callers
//!   included, since it is overridable: a built-in or plugin that registers over it is what runs.
//!   Such a registration over a member sends the whole family's `typed_call!`s by address for the
//!   rest of the run (`State::replaced` in engine-core), so it costs the family its direct calls,
//!   not only this function; no built-in replaces it today.
//! - [`form_words`]: the small form functions at the start of the exe: `BGSDehydrationStage`'s
//!   constructor, the two form vtable slots most classes share, the byte at +4 and the tests of one
//!   flag of the flag word at +8.
//! - [`string_map`]: the constructors of the game setting collection's string-keyed hash map and its
//!   deleting destructor.
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays
//! registered at its exe address; a call inside the family, or into another family, is a
//! `typed_call!`.
//!
//! **Floats.** These run on the main thread and on others ([`Threads::Both`]; the thread census has a
//! quarter of the transforms' calls and most of the reference location's off the main thread), so
//! their maths is native by ADR-0014's float rule: `f64` locals rounded where the exe stores a float
//! ([`crate::anim_keys::wide`], [`crate::anim_keys::narrow`]), in the exe's order. On the other
//! threads' 53-bit precision that is the exe's arithmetic bit for bit. A single operation on two
//! floats stored at once (a product, a quotient, a difference) is plain `f32`: its `f64` form rounds
//! to the same float (a product of two floats is exact in an `f64`; a quotient or a difference rounded
//! to 53 bits and then to 24 rounds as once, since 53 >= 2 * 24 + 2), and on the main thread's 24-bit
//! precision it is the exe's float too while the result stays in the float's normal range. The matrix
//! and vector products' sums (`dot3`) are where the main thread's result may differ from the exe's in
//! its last bits: the exe rounds each product and each sum to 24 bits there, native code once. No x87
//! helper is left in the family; a float the exe copies through the x87 stack is copied as it is (a
//! signalling NaN keeps its payload).

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

use crate::culling::layout::{NiAVObject, NiMatrix3, NiNode, NiPoint3, NiTransform};

pub mod answers;
pub mod callbacks;
pub mod components;
pub mod debug_queue;
pub mod debug_text;
pub mod decal_node;
pub mod deleting;
pub mod extra;
pub mod fields;
pub mod font;
pub mod form_words;
pub mod forward;
pub mod layout;
pub mod lifecycle;
pub mod loaded_refs;
pub mod math;
pub mod menu_archive;
pub mod menu_arrays;
pub mod menu_lifetime;
pub mod menu_maps;
pub mod methods;
pub mod misc_018;
pub mod object_callbacks;
pub mod operations;
pub mod platform;
pub mod radial_tile;
pub mod ray;
pub mod refs;
pub mod runtime_objects;
pub mod saveload;
pub mod scene;
pub mod settings;
pub mod string_map;
pub mod templates;
pub mod text_layout;
pub mod text_traits;
pub mod tile;
pub mod tile_3d;
pub mod tile_graph;
pub mod tile_image;
pub mod tile_menu;
pub mod tile_rect;
pub mod tile_text;
pub mod unplaced_a_011;
pub mod unplaced_b_g1;
pub mod unplaced_b_g2;
pub mod unplaced_b_g4_a;
pub mod unplaced_b_g4_b;
pub mod unplaced_b_g4_c;
pub mod widget;
pub mod xui;

use layout::{LightLock, RefObject};

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(9);

/// `NV_TYPED=dispatch`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `dispatch:off`).
pub static DISPATCH: Family = Family {
    name: "dispatch",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// Copies `count` words from `from` to `to` (`MOVSD`/`REP MOVSD`, never through the x87 stack).
#[inline(always)]
pub(crate) fn copy_words(e: &mut engine_core::Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut funcs = vec![
        entry!(0x009f_f340, tile_graph::destructor(Ptr<tile_graph::Tile>)),
        entry!(0x009f_f600, tile_graph::init(Ptr<tile_graph::Tile>, Ptr<tile_graph::Tile>, Ptr, u32)),
        entry!(0x009f_f690, tile_graph::release(Ptr<tile_graph::Tile>)),
        entry!(0x009f_f8a0, tile_graph::register_name(Ptr, i32)),
        entry!(0x009f_f970, tile_graph::load_text_table()),
        entry!(0x00a0_0940, tile_graph::add_user_trait(Ptr, i32) -> i32),
        entry!(0x00a0_0a30, tile_graph::free_trait_list()),
        entry!(0x00a0_0b50, tile_graph::set_menu_deleting(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_0c20, tile_graph::build_tile(u32) -> Ptr),
        entry!(0x00a0_14b0, tile_graph::depth(Ptr<tile_graph::Tile>) -> f32),
        entry!(0x00a0_1530, tile_graph::get_maximum_depth() -> f32),
        entry!(0x00a0_1540, tile_graph::subtree_depth(Ptr<tile_graph::Tile>) -> f32),
        entry!(0x00a0_1630, tile_graph::get_tile_from_node(Ptr) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_1750, tile_graph::sever_extra_data(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_18d0, tile_graph::split_argument(Ptr, Ptr) -> i32),
        entry!(0x00a0_1a70, tile_graph::name_for_trait(i32) -> Ptr),
        entry!(0x00a0_1b00, tile_graph::read_file(Ptr<tile_graph::Tile>, Ptr) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_1e20, tile_graph::parse_file(Ptr, Ptr, u32) -> Ptr<tile_graph::BuildStorage>),
        entry!(0x00a0_2d40, tile_graph::insert_included_files(Ptr<tile_graph::XmlStorage>) -> bool),
        entry!(0x00a0_31b0, tile_graph::build_and_name_tree(Ptr<tile_graph::Tile>, Ptr<tile_graph::TileTemplate>) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_33b0, tile_graph::connect_traits_to_tree(Ptr<tile_graph::Tile>, Ptr<tile_graph::TileTemplate>)),
        entry!(0x00a0_37e0, tile_graph::final_post_parse(Ptr<tile_graph::Tile>, i32, f32, u32) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_3c60, tile_graph::get_rendered_menu(Ptr<tile_graph::Tile>) -> u8),
        entry!(0x00a0_3c90, tile_graph::get_menu(Ptr<tile_graph::Tile>) -> Ptr),
        entry!(0x00a0_3d40, tile_graph::get_menu_tile(Ptr<tile_graph::Tile>) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_3eb0, tile_graph::get_child_by_id(Ptr<tile_graph::Tile>, i32) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_3f70, tile_graph::get_first_ref_copy(Ptr<tile_graph::Tile>, i32, Ptr) -> u32),
        entry!(0x00a0_40a0, tile_graph::is_visible(Ptr<tile_graph::Tile>) -> bool),
        entry!(0x00a0_4100, tile_graph::ancestor_by_id(Ptr<tile_graph::Tile>) -> bool),
        entry!(0x00a0_4150, tile_graph::delete_children(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_4200, tile_graph::update_all(bool)),
        entry!(0x00a0_4510, tile_graph::wake_tiles()),
        entry!(0x00a0_4620, tile_graph::update_children(Ptr<tile_graph::Tile>, u32)),
        entry!(0x00a0_4640, tile_graph::update_tile(Ptr<tile_graph::Tile>, bool) -> bool),
        entry!(0x00a0_6dd0, tile_graph::get_texture_atlas_info(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a0_74d0, tile_graph::set_needs_update(Ptr<tile_graph::Tile>, u32)),
        entry!(0x00a0_7530, tile_graph::add_needs_update(Ptr<tile_graph::Tile>, u32)),
        entry!(0x00a0_7580, tile_graph::get_next_dirty_tile(bool) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_7690, tile_graph::add_dirty_tile(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_77c0, tile_graph::hibernate(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_78e0, tile_graph::check_hibernating_tiles()),
        entry!(0x00a0_79d0, tile_graph::update_clipwindows(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_7a40, tile_graph::re_clip_children(Ptr<tile_graph::Tile>, f32, f32, f32, f32)),
        entry!(0x00a0_7c60, tile_graph::add_fade_control(Ptr<tile_graph::Tile>, i32, f32, f32, f32, i32)),
        entry!(0x00a0_7dc0, tile_graph::remove_fade_control(Ptr<tile_graph::Tile>, i32)),
        entry!(0x00a0_7ed0, tile_graph::has_fade_control(Ptr<tile_graph::Tile>, i32) -> bool),
        entry!(0x00a0_7f30, tile_graph::get_fade_end_for(Ptr<tile_graph::Tile>, i32) -> f32),
        entry!(0x00a0_7fc0, tile_graph::get_fade_finished(Ptr<tile_graph::Tile>, i32) -> bool),
        entry!(0x00a0_8070, tile_graph::get_fade_type(Ptr<tile_graph::Tile>, i32) -> i32),
        entry!(0x00a0_80d0, tile_graph::update_fade_controls()),
        entry!(0x00a0_8720, tile_graph::fade_in_3d(Ptr<tile_graph::Tile>, Ptr, f32)),
        entry!(0x00a0_87d0, tile_graph::set_parent(Ptr<tile_graph::Tile>, Ptr<tile_graph::Tile>, Ptr<tile_graph::Tile>)),
        entry!(0x00a0_89c0, tile_graph::get_parent_model(Ptr<tile_graph::Tile>) -> Ptr),
        entry!(0x00a0_8a20, tile_graph::delete_model(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_8fb0, tile_graph::find_id(Ptr<tile_graph::Tile>, i32) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_9030, tile_graph::get_menu_by_class(i32) -> u32),
        entry!(0x00a0_9080, tile_graph::value_add_action(Ptr<tile_graph::TileValue>, i32, f32)),
        entry!(0x00a0_9130, tile_graph::add_reference_action(Ptr<tile_graph::TileValue>, i32, Ptr<tile_graph::Tile>, i32)),
        entry!(0x00a0_a0b0, tile_graph::get_underscore_value(Ptr<tile_graph::Tile>, i32, i32) -> Ptr),
        entry!(0x00a0_a410, tile_graph::template_add_pair(Ptr<tile_graph::TileTemplate>, i32, Ptr, i32, bool)),
        entry!(0x00a0_abe0, tile_graph::extra_destructor(Ptr<tile_graph::Extra>)),
        entry!(0x00a0_b020, tile_graph::force_texture_release(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_b110, tile_graph::play_tile_sound(Ptr<tile_graph::Tile>, i32)),
        entry!(0x00a0_b1f0, tile_graph::get_shader_property(Ptr<tile_graph::Tile>) -> Ptr),
        entry!(0x00a0_b280, tile_graph::set_alpha_and_color(Ptr<tile_graph::Tile>, Ptr, f32, Ptr)),
        entry!(0x00a0_b350, tile_graph::apply_system_color(Ptr<tile_graph::Tile>, i32, f32)),
        entry!(0x00a0_b420, tile_graph::queue_system_color(Ptr<tile_graph::Tile>, Ptr, f32)),
        entry!(0x00a0_b520, tile_graph::recursive_rotation_update(Ptr<tile_graph::Tile>)),
        entry!(0x00a0_b950, tile_graph::make_item(i32, f32, Ptr, i32, i32) -> Ptr<tile_graph::TileTemplateItem>),
        entry!(0x00a0_bbf0, tile_graph::text_scalar_deleting_destructor(Ptr<tile_graph::Tile>, u32) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_bc80, tile_graph::construct_3d(Ptr<tile_graph::Tile>) -> Ptr<tile_graph::Tile>),
        entry!(0x00a0_c220, tile_graph::init_item(Ptr<tile_graph::TileTemplateItem>, i32, f32, Ptr, u32, i32) -> Ptr<tile_graph::TileTemplateItem>),
        entry!(0x00a0_c850, tile_graph::next_entry(Ptr<engine_core::types::NiTPointerMap>, u32, u32, u32)),
        entry!(0x00a0_c900, tile_graph::set_at(Ptr<engine_core::types::NiTPointerMap>, u32, u32)),
        entry!(0x00a0_c9f0, tile_graph::prepend(Ptr<engine_core::types::NiTPointerList>, Ptr)),
        entry!(0x00a0_ca70, tile_graph::insert_after(Ptr<engine_core::types::NiTPointerList>, u32, Ptr) -> u32),
        entry!(0x00a0_cbe0, tile_graph::bs_simple_list_fade_control_remove(Ptr<engine_core::types::BSSimpleList>, Ptr)),
        entry!(0x00a0_d280, tile_graph::alloc_node(Ptr) -> u32),
        entry!(0x00a0_d7c0, tile_graph::free_node(Ptr, u32)),
        entry!(0x00a0_1860, text_traits::lookup(Ptr) -> i32),
        entry!(0x00a0_1a20, text_traits::suffix(Ptr) -> i32),
        entry!(0x00a1_2370, text_layout::get_line_offsets(Ptr<text_layout::Font>, u32, Ptr, u32, u32, u32)),
        entry!(0x00a1_2460, text_layout::make_string(Ptr<text_layout::Font>, f32, f32, f32, Ptr<engine_core::types::BSStringT>, Ptr, u32, u32, u8, u8) -> u32),
        entry!(0x00a1_2880, text_layout::create_text(Ptr<text_layout::Font>, Ptr, Ptr, Ptr, i32, i32, i32, u8, u32, Ptr, Ptr)),
        entry!(0x00a1_2fb0, text_layout::prep_text(Ptr<text_layout::Font>, u32, Ptr<text_layout::TextData>)),
        entry!(0x00a1_4170, text_layout::measure_icon(Ptr<text_layout::Font>, Ptr, u32)),
        entry!(0x00a1_42d0, text_layout::add_char(Ptr<text_layout::Font>, u32, u32, u32, Ptr, u32)),
        entry!(0x00a1_4650, text_layout::add_icon(Ptr<text_layout::Font>, u32, u32, Ptr)),
        entry!(0x00a1_4a20, text_layout::make_tri_shape(Ptr<text_layout::Font>, u32, u32, u8) -> u32),
        entry!(0x00a1_4da0, text_layout::make_icons_tri_shape(Ptr<text_layout::Font>) -> u32),
        entry!(0x00a1_5320, text_layout::load(Ptr<text_layout::Font>)),
        entry!(0x00a1_5ee0, text_layout::keep_line(u32, Ptr<engine_core::types::BSStringT>, i32)),
        entry!(0x00a1_60c0, text_layout::line_break_text(Ptr<text_layout::Font>, Ptr<engine_core::types::BSStringT>, Ptr, Ptr, u32, u8) -> i32),
        entry!(0x00a1_6ea0, text_layout::manager_collect_to(Ptr<text_layout::FontManager>, Ptr<engine_core::types::BSStringT>, u32, Ptr, u32, u32, Ptr, Ptr, u8) -> Ptr<engine_core::types::BSStringT>),
        entry!(0x00a1_7390, text_layout::manager_prep_hypertext(Ptr<text_layout::FontManager>, Ptr<engine_core::types::BSStringT>, Ptr<text_layout::ManagerTextData>) -> Ptr<text_layout::TextDoc>),
        entry!(0x00a1_8a30, text_layout::manager_prep_text(Ptr<text_layout::FontManager>, Ptr<engine_core::types::BSStringT>, u32) -> Ptr<text_layout::TextDoc>),
        entry!(0x00a1_8f00, text_layout::manager_create_text(Ptr<text_layout::FontManager>, u32, u32, u32, u32) -> bool),
        entry!(0x00a1_9060, text_layout::manager_text_doc_render(Ptr<text_layout::TextDoc>, u32, u32)),
        entry!(0x00a1_9a10, text_layout::manager_text_doc_add_char(Ptr<text_layout::TextDoc>, u32, u32, u8)),
        entry!(0x00a1_9b00, text_layout::manager_text_page_get_char_count_for_font(Ptr<text_layout::TextPage>, i32) -> i32),
        entry!(0x00a1_9c00, text_layout::page_add_char(Ptr<text_layout::TextPage>, u32, u32) -> u32),
        entry!(0x00a1_9f70, text_layout::line_add_char(Ptr<text_layout::TextLine>, u32, u8) -> u32),
        entry!(0x00a1_a800, text_layout::manager_make_image(Ptr<text_layout::FontManager>, u32, u32, f32, f32, f32, i32, i32) -> u32),
        entry!(0x00a1_aee0, text_layout::add_text_icon(Ptr<text_layout::Font>, u32)),
        entry!(0x00a1_b020, text_layout::manager_calculate_string_dimensions(Ptr<text_layout::FontManager>, Ptr, u32, i32, f32, i32) -> Ptr),
        entry!(0x00a1_b450, text_layout::construct_char(Ptr<text_layout::CharData>, i32, u8, u32, u32, u32, u32, i32) -> Ptr<text_layout::CharData>),
        entry!(0x00a1_b660, text_layout::copy_char(Ptr<text_layout::CharData>) -> Ptr<text_layout::CharData>),
        entry!(0x00a1_b7f0, text_layout::set_char(Ptr<text_layout::CharData>, u8)),
        entry!(0x00a1_be10, text_layout::split_page(Ptr<text_layout::TextPage>, Ptr<text_layout::TextDoc>, Ptr<text_layout::TextLine>, i32, i32) -> Ptr<text_layout::TextPage>),
        entry!(0x00a0_df80, debug_queue::tick()),
        entry!(0x00a0_e2a0, debug_queue::reset(Ptr<debug_queue::DebugText>)),
        entry!(0x00a0_e770, debug_queue::drain(Ptr<debug_queue::DebugText>)),
        entry!(0x00a0_f730, debug_queue::queue_update(Ptr<debug_queue::DebugText>, u32, i32) -> i32),
        entry!(0x00a0_f8b0, debug_queue::print(Ptr<debug_queue::DebugText>, u32, f32, f32, i32, i32, f32, i32, Ptr) -> u32),
        entry!(0x00a0_fe20, debug_queue::create(Ptr<debug_queue::DebugText>, u32, f32, f32, i32, i32, Ptr) -> Ptr),
        entry!(0x00a1_03e0, debug_queue::copy_at(Ptr<debug_queue::DebugText>, u32, f32, f32, i32) -> bool),
        entry!(0x00a1_0630, debug_queue::text_at(Ptr<debug_queue::DebugText>, f32, f32, i32) -> u32),
        entry!(0x00a1_0770, debug_queue::create_floating(u32, f32, f32, f32, u32, u32, u32, u8) -> Ptr),
        entry!(0x00a1_0c00, debug_queue::update_floating(Ptr, u32, i32, f32) -> bool),
        entry!(0x00a1_c4a0, menu_lifetime::construct(Ptr<menu_lifetime::Menu>) -> Ptr<menu_lifetime::Menu>),
        entry!(0x00a1_c520, menu_lifetime::destroy(Ptr<menu_lifetime::Menu>)),
        entry!(0x00a1_c6f0, menu_archive::init_tile_name()),
        entry!(0x00a1_c790, menu_archive::release_tile_name()),
        entry!(0x00a1_c800, menu_archive::clear()),
        entry!(0x00a1_c970, menu_archive::strip_file_name(Ptr) -> Ptr),
        entry!(0x00a1_c9b0, menu_archive::get_xml(Ptr, bool) -> Ptr<menu_archive::XmlStorage>),
        entry!(0x00a1_ca20, menu_archive::remove_xml(Ptr, Ptr<menu_archive::Menu>)),
        entry!(0x00a1_cb30, menu_archive::parsed_template(Ptr) -> Ptr<menu_archive::BuildStorage>),
        entry!(0x00a1_cb80, menu_archive::read_master() -> i32),
        entry!(0x00a1_ce70, menu_archive::compress_and_store(Ptr, Ptr) -> Ptr<menu_archive::XmlStorage>),
        entry!(0x00a1_d280, menu_archive::read_packed() -> bool),
        entry!(0x00a1_d410, menu_archive::write_packed() -> bool),
        entry!(0x00a1_d910, menu_archive::start_fade_out(Ptr<menu_archive::Menu>)),
        entry!(0x00a1_d9e0, menu_archive::hide_now(Ptr<menu_archive::Menu>)),
        entry!(0x00a1_daa0, menu_archive::end_fade_out(Ptr<menu_archive::Menu>)),
        entry!(0x00a1_db20, menu_archive::start_fade_in(Ptr<menu_archive::Menu>)),
        entry!(0x00a1_dba0, menu_archive::end_fade_in(Ptr<menu_archive::Menu>)),
        entry!(0x00a1_dc20, menu_archive::prepare_visibility(Ptr<menu_archive::Menu>, bool)),
        entry!(0x00a1_dc70, menu_archive::set_tile(Ptr<menu_archive::Menu>, Ptr<widget::Tile>, bool)),
        entry!(0x00a1_ddb0, menu_archive::render_template(Ptr<menu_archive::Menu>, Ptr<widget::Tile>, Ptr, Ptr<widget::Tile>) -> Ptr<widget::Tile>),
        entry!(0x00a1_dfb0, menu_archive::max_depth() -> f32),
        entry!(0x00a2_1a10, tile_text::init(Ptr<tile_text::TileText>, Ptr<widget::Tile>, Ptr, u32)),
        entry!(0x00a2_1af0, tile_text::make_node(Ptr<tile_text::TileText>) -> Ptr),
        entry!(0x00a2_25b0, tile_text::post_parse(Ptr<tile_text::TileText>, i32, f32, Ptr) -> Ptr<tile_text::TileText>),
        entry!(0x00a2_1660, radial_tile::construct(Ptr) -> Ptr),
        entry!(0x00a2_1690, radial_tile::destroy(Ptr) -> u32),
        entry!(0x00a2_16b0, radial_tile::contains(Ptr, f32, f32) -> bool),
        entry!(0x00a2_0650, tile_3d::destroy(Ptr<tile_3d::Tile3D>)),
        entry!(0x00a2_0720, tile_3d::init(Ptr<tile_3d::Tile3D>, Ptr<widget::Tile>, Ptr, u32)),
        entry!(0x00a2_0800, tile_3d::make_node(Ptr<tile_3d::Tile3D>) -> Ptr),
        entry!(0x00a2_0980, tile_3d::update_nif(Ptr<tile_3d::Tile3D>)),
        entry!(0x00a2_0ba0, tile_3d::remove_properties(Ptr<tile_3d::Tile3D>, Ptr)),
        entry!(0x00a2_0c50, tile_3d::post_parse(Ptr<tile_3d::Tile3D>, i32, u32, u32) -> u32),
        entry!(0x00a2_0c80, tile_3d::find_manager(Ptr<tile_3d::Tile3D>, Ptr) -> bool),
        entry!(0x00a2_0cc0, tile_3d::play(Ptr<tile_3d::Tile3D>, Ptr) -> bool),
        entry!(0x00a2_0ed0, tile_3d::update_sequence(Ptr<tile_3d::Tile3D>, f32, bool) -> bool),
        entry!(0x00a2_1340, tile_3d::setup_shaders(Ptr<tile_3d::Tile3D>, Ptr)),
        entry!(0x00a2_1570, tile_3d::set_color(Ptr<tile_3d::Tile3D>, Ptr, f32, Ptr)),
        entry!(0x00a1_f6e0, tile_image::init(Ptr<tile_image::TileImage>, Ptr<widget::Tile>, Ptr, u32)),
        entry!(0x00a1_f7d0, tile_image::resolve_path(Ptr, Ptr, u32, Ptr)),
        entry!(0x00a1_fa20, tile_image::register_texture(Ptr, Ptr, Ptr, f32, Ptr)),
        entry!(0x00a1_fd50, tile_image::make_node(Ptr<tile_image::TileImage>) -> Ptr),
        entry!(0x00a2_0580, tile_image::post_parse(Ptr<tile_image::TileImage>, i32, u32, u32) -> u32),
        entry!(0x00a2_0610, tile_image::set_source_texture(Ptr<tile_image::TileImage>, Ptr)),
        entry!(0x00a1_f370, tile_rect::init(Ptr<widget::Tile>, Ptr<widget::Tile>, Ptr, u32)),
        entry!(0x00a1_f3b0, tile_rect::make_node(Ptr<widget::Tile>) -> Ptr),
        entry!(0x00a1_f610, tile_rect::extra(Ptr<tile_rect::TileExtra>, Ptr<widget::Tile>, Ptr) -> Ptr<tile_rect::TileExtra>),
        entry!(0x00a1_ef30, tile_menu::init(Ptr<tile_menu::TileMenu>, Ptr<widget::Tile>, Ptr, u32)),
        entry!(0x00a1_eff0, tile_menu::destroy(Ptr<tile_menu::TileMenu>)),
        entry!(0x00a1_f160, tile_menu::post_parse(Ptr<tile_menu::TileMenu>, i32, f32, u32) -> Ptr<tile_menu::TileMenu>),
        entry!(0x00a1_f310, tile_menu::force_texture_release(Ptr<tile_menu::TileMenu>)),
        entry!(0x0070_edf0, xui::xui_up() -> bool),
        entry!(0x00af_22d0, platform::awards() -> u32),
        entry!(0x00af_2360, platform::start_awards() -> u32),
        entry!(0x00af_2370, platform::stop_awards()),
        entry!(0x00af_2420, platform::unlock(u32, u32) -> u8),
        entry!(0x00af_2480, platform::submit_awards(u32)),
        entry!(0x00af_25b0, platform::add_tail(Ptr, u32)),
        entry!(0x00af_26c0, platform::dlc() -> u32),
        entry!(0x00af_2750, platform::start_dlc() -> u32),
        entry!(0x00af_2760, platform::stop_dlc()),
        entry!(0x00af_27c0, platform::init_dlc(u32) -> u32),
        entry!(0x00af_2850, platform::destroy_dlc(u32)),
        entry!(0x00af_28f0, platform::open_store(u32, u32)),
        entry!(0x00af_2940, platform::scan_packages(Ptr, u32, u32) -> u32),
        entry!(0x00af_2a60, platform::clear_packages(u32, u32)),
        entry!(0x00af_2b10, platform::report_packages(Ptr, u32, u32) -> u32),
        entry!(0x00af_2db0, platform::update_network(u32)),
        entry!(0x00af_2f80, platform::save_name(u32, u32) -> u8),
        entry!(0x00af_3140, platform::start_system(u32, u32, u32, u32) -> u32),
        entry!(0x00af_3250, platform::stop_system(u32)),
        entry!(0x00af_3340, platform::update_system(u32)),
        entry!(0x00af_3370, platform::change_state(u32, u32)),
        entry!(0x00af_3470, platform::cache_drive() -> u32),
        entry!(0x00af_34f0, platform::game_data() -> u32),
        entry!(0x00af_35e0, platform::strings() -> u32),
        entry!(0x00af_37d0, platform::disc_boot() -> u32),
        entry!(0x00af_3850, platform::system_info() -> u32),
        entry!(0x00af_3570, platform::init_strings(u32) -> u32),
        entry!(0x00af_3680, platform::free_strings(u32)),
        entry!(0x00af_36e0, platform::set_string(u32, u32, u32)),
        entry!(0x00af_3aa0, platform::start_disc_boot(u32, u32, u32) -> u32),
        entry!(0x004e_e050, decal_node::construct(u32) -> u32),
        entry!(0x004e_e0d0, decal_node::get_rtti(u32) -> u32),
        entry!(0x004e_e0e0, decal_node::scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_e120, decal_node::construct_from(u32, u32, u8) -> u32),
        entry!(0x004e_e1e0, decal_node::destructor(u32)),
        entry!(0x004e_e2e0, decal_node::release_object(u32)),
        entry!(0x004e_e360, decal_node::free_list(Ptr, u32) -> Ptr),
        entry!(0x004e_e390, decal_node::make_decal_list(u32)),
        entry!(0x004e_e440, decal_node::default_node_value() -> u32),
        entry!(0x004e_e450, decal_node::attach_child(u32, u32, u8)),
        entry!(0x004e_e4b0, decal_node::set_property_float(u32, f32)),
        entry!(0x004e_e4d0, decal_node::attach_child_ov2(u32, u32, u8)),
        entry!(0x004e_e4f0, decal_node::remove_object(u32, u32)),
        entry!(0x004e_e560, decal_node::detach_with_holder(u32, u32)),
        entry!(0x004e_e5d0, decal_node::detach_object(u32, u32, u32)),
        entry!(0x004e_e610, decal_node::on_visible(u32, u32)),
        entry!(0x004e_e6f0, decal_node::create_clone(u32, u32) -> u32),
        entry!(0x004e_e770, decal_node::clear_and_detach(u32)),
        entry!(0x004e_e7d0, decal_node::clear_all_nodes()),
        entry!(0x004e_e810, decal_node::list_node_construct(Ptr) -> Ptr),
        entry!(0x004e_e840, decal_node::destroy_list(Ptr)),
        entry!(0x004e_e8a0, decal_node::remove_head(Ptr)),
        entry!(0x0052_6b00, loaded_refs::map_construct(u32) -> u32),
        entry!(0x0052_6b40, loaded_refs::map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0052_6b70, loaded_refs::map_destruct(u32)),
        entry!(0x0052_6bd0, loaded_refs::map_add(u32, u32) -> bool),
        entry!(0x0052_6c40, loaded_refs::map_remove(u32, u32) -> bool),
        entry!(0x0052_6c90, loaded_refs::collection_construct(u32) -> u32),
        entry!(0x0052_6d50, loaded_refs::collection_destruct(u32)),
        entry!(0x0052_6e10, loaded_refs::collection_new()),
        entry!(0x0052_6eb0, loaded_refs::collection_delete()),
        entry!(0x0052_6ef0, loaded_refs::collection_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0052_6f20, loaded_refs::collection_add(u32, u32)),
        entry!(0x0052_7080, loaded_refs::extra_data_lookup(u32, u8) -> u32),
        entry!(0x0052_70b0, loaded_refs::collection_remove(u32, u32)),
        entry!(0x0052_71b0, loaded_refs::map_of_type(u32, u32) -> u32),
        entry!(0x0052_71f0, loaded_refs::iterator_new(u32, u32, u32) -> u32),
        entry!(0x0052_7270, loaded_refs::item_change_init(u32) -> u32),
        entry!(0x0052_72b0, loaded_refs::item_change_cleanup(u32)),
        entry!(0x0052_72d0, loaded_refs::iterator_new_for_form(u32, u32, u32) -> u32),
        entry!(0x0052_7350, loaded_refs::iterator_reset(u32)),
        entry!(0x0052_73c0, loaded_refs::iterator_next(u32, u32, u32, u32, u32) -> bool),
        entry!(0x0052_7740, loaded_refs::inventory_clear(u32)),
        entry!(0x0052_7770, loaded_refs::ni_t_map_construct(u32, u32) -> u32),
        entry!(0x0052_77a0, loaded_refs::ni_t_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0052_77d0, loaded_refs::ni_t_map_base_construct(u32, u32) -> u32),
        entry!(0x0052_7840, loaded_refs::ni_t_map_destruct(u32)),
        entry!(0x0052_78a0, loaded_refs::ni_t_map_base_destruct(u32)),
        entry!(0x0052_78d0, loaded_refs::ni_t_map_base_scalar_deleting_destructor(u32, u32) -> u32),

        // The arithmetic.
        entry!(0x0062_c250, math::compose(Ptr<NiTransform>, Ptr<NiTransform>, Ptr<NiTransform>) -> Ptr<NiTransform>),
        entry!(0x004b_4880, math::invert_non_uniform(Ptr<NiTransform>, Ptr<NiTransform>)),
        entry!(0x004b_4500, math::rotate(Ptr<NiMatrix3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0043_f8d0, math::multiply(Ptr<NiMatrix3>, Ptr<NiMatrix3>, Ptr<NiMatrix3>) -> Ptr<NiMatrix3>),
        entry!(0x0047_68c0, math::transpose(Ptr<NiMatrix3>, Ptr<NiMatrix3>) -> Ptr<NiMatrix3>),
        entry!(0x0040_1050, math::construct_array(u32, u32, i32, u32)),
        entry!(0x0047_6930, math::row(Ptr<NiMatrix3>, u32, Ptr<NiPoint3>)),
        entry!(0x0047_6980, math::set_columns(Ptr<NiMatrix3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiMatrix3>),
        entry!(0x0047_69c0, math::set_column(Ptr<NiMatrix3>, u32, Ptr<NiPoint3>)),
        entry!(0x0047_6a80, math::transform_new(Ptr<NiTransform>) -> Ptr<NiTransform>),
        entry!(0x0045_bb20, math::times(Ptr<NiPoint3>, Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
        entry!(0x004a_0c10, math::normalize(Ptr<NiPoint3>)),
        entry!(0x00c3_9270, math::box_corners(Ptr, Ptr)),
        entry!(0x00c4_c2d0, math::inverse_4x4(Ptr<NiTransform>, u32, Ptr)),
        entry!(0x004a_3e00, math::havok_vector(Ptr, Ptr<NiPoint3>) -> Ptr),
        entry!(0x004a_3e90, math::havok_scale(f32) -> f32),
        entry!(0x0056_0d30, math::lane(Ptr, u32) -> Ptr),
        entry!(0x004a_3c90, math::copy_16(Ptr, Ptr) -> Ptr),
        entry!(0x0045_2dc0, math::point2_new(Ptr, f32, f32) -> Ptr),
        entry!(0x0049_e2f0, math::points_close(Ptr<NiPoint3>, Ptr<NiPoint3>, f32) -> bool),
        entry!(0x0049_e390, math::floats_close(f32, f32, f32) -> bool),
        entry!(0x0053_d280, math::divided(Ptr<NiPoint3>, Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
        entry!(0x00a8_6bf0, math::make_identity(Ptr<NiTransform>)),
        entry!(0x00a5_8510, math::clamped_acos(f32) -> f32),
        // The ray-triangle test of the picks.
        entry!(0x00ea_db90, ray::ray_hits_triangle(Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> bool),
        // The scene graph.
        entry!(0x0043_b230, scene::first_controller(Ptr<NiAVObject>) -> Ptr),
        entry!(0x004a_8a90, scene::next_controller(Ptr) -> u32),
        entry!(0x004e_ff50, scene::update_object_controllers(Ptr<NiAVObject>, Ptr, u8)),
        entry!(0x004f_0000, scene::has_property_controllers(Ptr<NiAVObject>) -> bool),
        entry!(0x0043_b480, scene::child_count(Ptr<NiNode>) -> u16),
        entry!(0x0043_b4a0, scene::child(Ptr<NiNode>, u32) -> Ptr),
        entry!(0x0065_8930, scene::array_size(Ptr) -> u16),
        entry!(0x00a5_dd70, scene::update_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00a5_ded0, scene::update_selected_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00a5_e0b0, scene::update_transform_and_bounds(Ptr<NiNode>, u32)),
        entry!(0x00a8_0610, scene::geometry_render_immediate(Ptr, Ptr)),
        entry!(0x00a7_1d70, scene::tri_strips_render_immediate(Ptr, Ptr)),
        entry!(0x0043_fcd0, scene::reference_3d(Ptr) -> Ptr),
        entry!(0x0043_b4f0, scene::loaded_3d(Ptr, Ptr) -> Ptr),
        entry!(0x0043_b540, scene::handle_3d(Ptr) -> u32),
        entry!(0x0043_b560, scene::loaded_handle(Ptr) -> u32),
        entry!(0x0043_b5b0, scene::lock_loaded(Ptr)),
        entry!(0x0043_b5d0, scene::loaded_lock(Ptr) -> Ptr),
        entry!(0x0043_b5f0, scene::unlock_loaded(Ptr)),
        entry!(0x0043_b610, scene::collision_object(Ptr<NiAVObject>) -> Ptr),
        entry!(0x0068_38b0, scene::collision_word(Ptr) -> u32),
        entry!(0x0065_3270, scene::cast_if(u32, u32) -> u32),
        entry!(0x0065_3290, scene::cast(Ptr, u32) -> Ptr),
        entry!(0x0065_32c0, scene::is_kind_of(Ptr, u32) -> bool),
        entry!(0x0045_3470, scene::esize_of_children(Ptr) -> u32),
        entry!(0x0099_38b0, scene::esize(Ptr) -> u16),
        entry!(0x004b_5fc0, scene::bound_in_frustum(Ptr<NiAVObject>, Ptr) -> bool),
        entry!(0x004b_5ff0, scene::in_frustum(Ptr, Ptr) -> bool),
        entry!(0x004b_4cf0, scene::plane(Ptr, u32) -> Ptr),
        entry!(0x0062_0b80, scene::word_8(u32) -> u32),
        entry!(0x004a_e750, scene::character_proxy(Ptr) -> u32),
        entry!(0x0056_0e10, scene::body_vector(Ptr) -> Ptr),
        entry!(0x0056_0e50, scene::body_vector_of(Ptr) -> Ptr),
        entry!(0x009d_9f40, scene::part_e0(Ptr) -> Ptr),
        // References, locks, lists and getters.
        entry!(0x0040_b460, refs::increment(Ptr) -> i32),
        entry!(0x0040_19a0, refs::decrement(Ptr) -> i32),
        entry!(0x0040_f6e0, refs::add_reference(Ptr<RefObject>)),
        entry!(0x0040_1970, refs::release(Ptr<RefObject>)),
        entry!(0x0045_cec0, refs::release_held(Ptr)),
        entry!(0x0049_68b0, refs::ref_object_new(Ptr<RefObject>) -> Ptr<RefObject>),
        entry!(0x0049_6910, refs::ref_object_drop(Ptr<RefObject>)),
        entry!(0x0040_fc90, refs::current_thread() -> u32),
        entry!(0x0043_b460, refs::compare_exchange(Ptr, i32, i32) -> i32),
        entry!(0x0040_fbf0, refs::lock(Ptr<LightLock>, u32)),
        entry!(0x0040_fba0, refs::unlock(Ptr<LightLock>)),
        entry!(0x0045_34f0, refs::nothing_2(u32, u32)),
        entry!(0x0048_3710, refs::nothing_1(u32)),
        entry!(0x0046_0140, refs::at_10(Ptr) -> Ptr),
        entry!(0x008c_71b0, refs::store_word(Ptr, u32) -> Ptr),
        entry!(0x0048_c1b0, refs::reaction(Ptr, u32) -> u32),
        entry!(0x008f_6650, refs::detection_state(Ptr, u32, i32) -> Ptr),
        entry!(0x0096_8670, refs::array_item(Ptr, u32) -> u32),
        entry!(0x004c_8f30, refs::item_count(Ptr, u32) -> i32),
        entry!(0x004b_ffb0, refs::container_of(Ptr) -> u32),
        entry!(0x004b_fba0, refs::entry_for(Ptr, u32, u32, u32) -> u32),
        entry!(0x008a_e4c0, refs::location_on_reference(Ptr) -> u32),
        entry!(0x0043_6aa0, refs::position(Ptr) -> Ptr),
        entry!(0x005a_2030, refs::byte_14d(Ptr) -> u8),
        entry!(0x0088_44f0, refs::in_state(Ptr, bool) -> bool),
        entry!(0x004f_8960, refs::word_108(Ptr) -> u32),
        entry!(0x0090_7650, refs::compute_last_time_processed(Ptr)),
        entry!(0x0069_3d50, refs::set_hour(Ptr, f32)),
        entry!(0x0070_37c0, refs::set_date(Ptr, u32)),
        entry!(0x0077_b300, refs::compass_order(Ptr<u32>, Ptr<u32>) -> i32),
        entry!(0x0086_a050, refs::object_factor(u32) -> f64),
        entry!(0x009a_d610, refs::word_cc(Ptr) -> Ptr),
        entry!(0x0084_54f0, refs::array_clear(Ptr, u8)),
        entry!(0x0069_aee0, refs::order_array_new(Ptr) -> Ptr),
        entry!(0x0069_af10, refs::info_array_drop(Ptr) -> Ptr),
        entry!(0x004f_1540, refs::extra_kind(Ptr) -> u8),
        // The extra data lookup and the getters over it the reference clean-up asks for every actor.
        entry!(0x0041_0220, extra::get_extra_data(Ptr, u8) -> Ptr),
        entry!(0x0042_2700, extra::followers(Ptr) -> Ptr),
        entry!(0x0041_9ea0, extra::head_track_target(Ptr) -> u32),
        entry!(0x0042_12b0, extra::actor_package_data(Ptr) -> u32),
        entry!(0x0041_cb70, extra::package_target(Ptr) -> u32),
        entry!(0x0084_ab20, saveload::cleanup_expired_data(Ptr)),
        entry!(0x0084_b930, saveload::queue_hash(Ptr, u32, u32) -> u32),
        entry!(0x0084_b950, saveload::queue_keys_equal(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x0084_b7c0, saveload::queue_insert(Ptr, u32, u32, u32)),
        // The menus' tile values and their reaction map (Engine Optimizations, item 7).
        entry!(0x00a0_c000, tile::literal_float(Ptr) -> f32),
        entry!(0x00a0_c020, tile::referenced_float(Ptr) -> f32),
        entry!(0x00a0_c060, tile::referenced_trait(Ptr) -> Ptr),
        entry!(0x00a0_1160, tile::compare_values(Ptr, Ptr) -> i32),
        entry!(0x00a0_cb90, tile::sorted_find(Ptr, u32, u32) -> i32),
        entry!(0x00ec_716d, tile::bsearch(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a0_caf0, tile::sorted_insert(Ptr, u32, u32)),
        entry!(0x00a0_0e90, tile::get_value_q(Ptr, i32) -> Ptr),
        entry!(0x00a0_0f30, tile::get_value(Ptr, i32) -> Ptr),
        entry!(0x00a0_1000, tile::get_or_create_value(Ptr, i32) -> Ptr),
        entry!(0x00a0_d1b0, tile::string_hash(Ptr, Ptr) -> u32),
        entry!(0x00a0_d180, tile::string_keys_equal(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a0_d260, tile::int_hash(Ptr, u32) -> u32),
        entry!(0x00ae_8dc0, tile::int_keys_equal(u32, u32, u32) -> bool),
        entry!(0x00a0_c6c0, tile::map_set_at(Ptr, u32, u32)),
        entry!(0x00a0_a130, tile::add_reaction(Ptr, Ptr)),
        entry!(0x00a0_9200, tile::clear_actions(Ptr)),
        entry!(0x00a0_9330, tile::value_destructor(Ptr)),
        // The tiles' trait getters and setters the menus and the HUD call on every update.
        entry!(0x00a0_44f0, tile::lock()),
        entry!(0x00a0_4500, tile::unlock()),
        entry!(0x00a0_11b0, tile::get_float(Ptr, i32) -> f32),
        entry!(0x00a0_11f0, tile::get_string(Ptr, i32) -> Ptr),
        entry!(0x00a0_1230, tile::is_true(Ptr, i32) -> bool),
        entry!(0x00a0_12d0, tile::set_float(Ptr, i32, f32, u8)),
        entry!(0x00a0_1350, tile::set_string(Ptr, i32, Ptr, u8)),
        entry!(0x0070_0320, tile::set_int(Ptr, i32, i32)),
        entry!(0x00a0_1290, tile::poke(Ptr, i32, f32)),
        entry!(0x00a0_13d0, tile::absolute_x(Ptr) -> f32),
        entry!(0x00a0_1440, tile::absolute_y(Ptr) -> f32),
        entry!(0x00a0_a220, tile::value_change_event(Ptr)),
        // The values' calculation every menu's build runs for each value (and its readers').
        entry!(0x00a0_9410, tile::calculate_value(Ptr, u8)),
        // The action links' tile search a menu's build makes for every link (every menu's opening).
        entry!(0x00a0_8b20, tile::find_by_path(Ptr, Ptr) -> Ptr),
        entry!(0x00a0_8f20, tile::find_named_in_tree(Ptr, Ptr) -> Ptr),
        entry!(0x00a0_3da0, tile::child_by_name(Ptr, Ptr) -> Ptr),
        entry!(0x0049_c680, refs::list_find(Ptr, Ptr<u32>, u32) -> u32),
        entry!(0x0071_9b20, refs::array_find(Ptr, u32, u32, u32) -> i32),
        entry!(0x0085_3130, refs::map_lookup(Ptr, u32, Ptr<u32>) -> u8),
        // The same function at a second address: instruction for instruction the same body.
        entry!(0x00a1_e380, refs::map_lookup(Ptr, u32, Ptr<u32>) -> u8),
        // The small form functions at the start of the exe.
        entry!(0x0040_10b0, form_words::dehydration_stage_new(Ptr) -> Ptr),
        entry!(0x0040_1130, form_words::forward_to_slot_20(Ptr, u32)),
        entry!(0x0040_1150, form_words::byte_at_4_forwarded(Ptr) -> u8),
        entry!(0x0040_1170, form_words::byte_at_4(Ptr) -> u8),
        entry!(0x0040_1190, form_words::flag_400(Ptr) -> bool),
        entry!(0x0040_11b0, form_words::flag_10000(Ptr) -> bool),
        entry!(0x0040_11d0, form_words::flag_20000(Ptr) -> bool),
        entry!(0x0040_11f0, form_words::flag_80000(Ptr) -> bool),
        entry!(0x0040_1210, form_words::flag_2000000(Ptr) -> bool),
        entry!(0x0040_1230, form_words::flag_40000000(Ptr) -> bool),
        entry!(0x0040_1250, form_words::flag_200(Ptr) -> bool),
        entry!(0x0040_13e0, form_words::flag_8(Ptr) -> bool),
        entry!(0x0040_1270, form_words::no_five(Ptr, u32, u32, u32, u32, u32) -> bool),
        // The game setting collection's string map.
        entry!(0x0040_5570, string_map::map_new(Ptr, u32, u8) -> Ptr),
        entry!(0x0040_55a0, string_map::map_delete(Ptr, u32) -> Ptr),
        entry!(0x0040_55d0, string_map::string_map_new(Ptr, u32, u8) -> Ptr),
        entry!(0x0040_5600, string_map::map_base_new(Ptr, u32) -> Ptr),
        entry!(0x0040_5630, string_map::hash_map_new(Ptr, u32) -> Ptr),
    ];
    funcs.extend(misc_018::funcs());
    funcs.extend(object_callbacks::funcs());
    funcs.extend(forward::funcs());
    funcs.extend(lifecycle::funcs());
    funcs.extend(methods::funcs());
    funcs.extend(operations::funcs());
    funcs.extend(runtime_objects::funcs());
    funcs.extend(answers::funcs());
    funcs.extend(callbacks::funcs());
    funcs.extend(debug_text::funcs());
    funcs.extend(font::funcs());
    funcs.extend(fields::funcs());
    funcs.extend(settings::funcs());
    funcs.extend(deleting::funcs());
    funcs.extend(menu_arrays::funcs());
    funcs.extend(menu_maps::funcs());
    funcs.extend(templates::funcs());
    funcs.extend(components::funcs());
    funcs.extend(unplaced_a_011::funcs());
    funcs.extend(unplaced_b_g1::funcs());
    funcs.extend(unplaced_b_g2::funcs());
    funcs.extend(unplaced_b_g4_a::funcs());
    funcs.extend(unplaced_b_g4_b::funcs());
    funcs.extend(unplaced_b_g4_c::funcs());
    funcs
}
