//! The NiMain base classes' object lifecycle: their constructors, copy constructors, assignment,
//! equality, clone and deleting destructors, binary load and save, viewer strings and the small
//! maths that lives beside them (points, planes, quaternions and the Xenon fast square root).
//! The classes are `NiPalette`, `NiParticleMeshes`, `NiParticleMeshesData`, `NiParticles`,
//! `NiParticlesData`, `NiPersistentSrcTextureRendererData`, `NiPixelData`, `NiPixelFormat`,
//! `NiPlane`, `NiPoint3`, `NiPointLight`, `NiProperty` and `NiQuaternion`, from the Xbox PDB's
//! `NiMain` units (`crates/engine-gamebryo`), and `NiStream`, the model-file loader and saver.
//!
//! The objects are loaded by the main thread (and by the streaming threads when a cell's
//! textures and particle meshes load) and their maths also runs in the renderer and the scene
//! update: [`Threads::Both`].
//!
//! **Floats.** Written once over [`crate::native::Real`]: each arithmetic step is the exe's
//! x87 step at the running thread's precision (`f32` on main, 24 bits; `f64` on the other
//! threads, 53 bits) and each float the exe stores is rounded to a float. The functions with no
//! float maths are plain Rust over the guest memory.
//!
//! Stage 1: the objects stay in guest memory where the game made them, read and written through
//! the layouts declared here and in the translation units' own field lists.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod additional_geometry_data;
pub mod alpha_accumulator;
pub mod alpha_property;
pub mod ambient_light;
pub mod av_object;
pub mod av_object_palette;
pub mod back_to_front_accumulator;
pub mod billboard_node;
pub mod binary_extra_data;
pub mod boolean_extra_data;
pub mod bound;
pub mod bs_stream;
pub mod bsp_node;
pub mod camera;
pub mod collision_object;
pub mod color;
pub mod color_extra_data;
pub mod culling_property;
pub mod dds_reader;
pub mod default_av_object_palette;
pub mod depth_stencil_buffer;
pub mod dev_image_converter;
pub mod directional_light;
pub mod dither_property;
pub mod dynamic_effect;
pub mod extra_data;
pub mod flags;
pub mod float_extra_data;
pub mod floats_extra_data;
pub mod fog_property;
pub mod frustum;
pub mod geometry;
pub mod geometry_data;
pub mod geometry_group_manager;
pub mod gpu_program_cache;
pub mod helpers;
pub mod image_converter;
pub mod integer_extra_data;
pub mod integers_extra_data;
pub mod layout;
pub mod light;
pub mod lines;
pub mod lines_data;
pub mod lod_data;
pub mod lod_node;
pub mod main_sdm;
pub mod material;
pub mod material_library;
pub mod material_property;
pub mod material_resource;
pub mod math;
pub mod matrix3;
pub mod misc;
pub mod nif_image_reader;
pub mod node;
pub mod object;
pub mod object_net;
pub mod old_screen_space;
pub mod palette;
pub mod particle_meshes;
pub mod particle_meshes_data;
pub mod particles;
pub mod particles_data;
pub mod persistent_src_texture_renderer_data;
pub mod pixel_data;
pub mod pixel_data_xenon;
pub mod pixel_format;
pub mod plane;
pub mod point3;
pub mod point3_xenon;
pub mod point_light;
pub mod property;
pub mod quaternion;
pub mod range_lod_data;
pub mod render_target_group;
pub mod rendered_cube_map;
pub mod rendered_texture;
pub mod renderer;
pub mod rtti;
pub mod scm_extra_data;
pub mod screen_elements;
pub mod screen_elements_data;
pub mod screen_lod_data;
pub mod screen_texture;
pub mod shade_property;
pub mod shader;
pub mod shader_constant_map;
pub mod shader_factory;
pub mod single_shader_material;
pub mod single_shader_material_library;
pub mod skin_data;
pub mod skin_instance;
pub mod skin_partition;
pub mod sort_adjust_node;
pub mod source_cube_map;
pub mod source_texture;
pub mod specular_property;
pub mod spot_light;
pub mod stencil_property;
pub mod stream;
pub mod string;
pub mod string_extra_data;
pub mod strings_extra_data;
pub mod switch_node;
pub mod switch_string_extra_data;
pub mod texture;
pub mod texture_codec;
pub mod texture_data;
pub mod texture_effect;
pub mod texture_transform;
pub mod texturing_property;
pub mod time_controller;
pub mod transform;
pub mod tri_based_geom;
pub mod tri_based_geom_data;
pub mod tri_normals;
pub mod tri_shape;
pub mod tri_shape_data;
pub mod tri_shape_dynamic_data;
pub mod tri_strips;
pub mod tri_strips_data;
pub mod tri_strips_dynamic_data;
pub mod vector_extra_data;
pub mod vert_weights_extra_data;
pub mod vertex_color_property;
pub mod viewer_strings;
pub mod z_buffer_property;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(37);

/// `NV_TYPED=nimain:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static NIMAIN: Family = Family {
    name: "nimain",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = additional_geometry_data::funcs();
    all.extend(alpha_accumulator::funcs());
    all.extend(alpha_property::funcs());
    all.extend(ambient_light::funcs());
    all.extend(av_object::funcs());
    all.extend(av_object_palette::funcs());
    all.extend(back_to_front_accumulator::funcs());
    all.extend(billboard_node::funcs());
    all.extend(binary_extra_data::funcs());
    all.extend(boolean_extra_data::funcs());
    all.extend(bound::funcs());
    all.extend(bsp_node::funcs());
    all.extend(bs_stream::funcs());
    all.extend(camera::funcs());
    all.extend(collision_object::funcs());
    all.extend(color::funcs());
    all.extend(color_extra_data::funcs());
    all.extend(culling_property::funcs());
    all.extend(dds_reader::funcs());
    all.extend(default_av_object_palette::funcs());
    all.extend(depth_stencil_buffer::funcs());
    all.extend(dev_image_converter::funcs());
    all.extend(directional_light::funcs());
    all.extend(dither_property::funcs());
    all.extend(dynamic_effect::funcs());
    all.extend(extra_data::funcs());
    all.extend(texture_data::funcs());
    all.extend(flags::funcs());
    all.extend(float_extra_data::funcs());
    all.extend(floats_extra_data::funcs());
    all.extend(fog_property::funcs());
    all.extend(frustum::funcs());
    all.extend(geometry::funcs());
    all.extend(geometry_data::funcs());
    all.extend(geometry_group_manager::funcs());
    all.extend(gpu_program_cache::funcs());
    all.extend(image_converter::funcs());
    all.extend(integer_extra_data::funcs());
    all.extend(integers_extra_data::funcs());
    all.extend(light::funcs());
    all.extend(lines::funcs());
    all.extend(lines_data::funcs());
    all.extend(lod_data::funcs());
    all.extend(lod_node::funcs());
    all.extend(main_sdm::funcs());
    all.extend(material::funcs());
    all.extend(material_library::funcs());
    all.extend(material_property::funcs());
    all.extend(material_resource::funcs());
    all.extend(math::funcs());
    all.extend(matrix3::funcs());
    all.extend(misc::funcs());
    all.extend(nif_image_reader::funcs());
    all.extend(node::funcs());
    all.extend(object::funcs());
    all.extend(object_net::funcs());
    all.extend(old_screen_space::funcs());
    all.extend(palette::funcs());
    all.extend(particle_meshes::funcs());
    all.extend(particle_meshes_data::funcs());
    all.extend(particles::funcs());
    all.extend(particles_data::funcs());
    all.extend(persistent_src_texture_renderer_data::funcs());
    all.extend(pixel_data::funcs());
    all.extend(pixel_data_xenon::funcs());
    all.extend(pixel_format::funcs());
    all.extend(plane::funcs());
    all.extend(point3::funcs());
    all.extend(point3_xenon::funcs());
    all.extend(point_light::funcs());
    all.extend(property::funcs());
    all.extend(quaternion::funcs());
    all.extend(range_lod_data::funcs());
    all.extend(render_target_group::funcs());
    all.extend(rendered_cube_map::funcs());
    all.extend(rendered_texture::funcs());
    all.extend(renderer::funcs());
    all.extend(rtti::funcs());
    all.extend(scm_extra_data::funcs());
    all.extend(screen_elements::funcs());
    all.extend(screen_elements_data::funcs());
    all.extend(screen_lod_data::funcs());
    all.extend(screen_texture::funcs());
    all.extend(shade_property::funcs());
    all.extend(shader::funcs());
    all.extend(shader_constant_map::funcs());
    all.extend(shader_factory::funcs());
    all.extend(single_shader_material::funcs());
    all.extend(single_shader_material_library::funcs());
    all.extend(skin_data::funcs());
    all.extend(skin_instance::funcs());
    all.extend(skin_partition::funcs());
    all.extend(sort_adjust_node::funcs());
    all.extend(source_cube_map::funcs());
    all.extend(source_texture::funcs());
    all.extend(specular_property::funcs());
    all.extend(spot_light::funcs());
    all.extend(stencil_property::funcs());
    all.extend(stream::funcs());
    all.extend(string::funcs());
    all.extend(string_extra_data::funcs());
    all.extend(strings_extra_data::funcs());
    all.extend(switch_node::funcs());
    all.extend(switch_string_extra_data::funcs());
    all.extend(texture::funcs());
    all.extend(texture_codec::funcs());
    all.extend(texture_effect::funcs());
    all.extend(texture_transform::funcs());
    all.extend(texturing_property::funcs());
    all.extend(time_controller::funcs());
    all.extend(transform::funcs());
    all.extend(tri_based_geom::funcs());
    all.extend(tri_based_geom_data::funcs());
    all.extend(tri_normals::funcs());
    all.extend(tri_shape::funcs());
    all.extend(tri_shape_data::funcs());
    all.extend(tri_shape_dynamic_data::funcs());
    all.extend(tri_strips::funcs());
    all.extend(tri_strips_data::funcs());
    all.extend(tri_strips_dynamic_data::funcs());
    all.extend(vector_extra_data::funcs());
    all.extend(vert_weights_extra_data::funcs());
    all.extend(vertex_color_property::funcs());
    all.extend(viewer_strings::funcs());
    all.extend(z_buffer_property::funcs());
    all
}
