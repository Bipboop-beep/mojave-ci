//! The differential tests of the NiMain base classes' natives (`engine_typed::nimain`) against
//! their translations, in one test program: each module is one class or source unit with its own
//! world, and compares every registered address of it under the control words of the threads
//! that run it.

#[path = "gamebryo/configure.rs"]
mod configure;

#[path = "typed_nimain/bs_stream.rs"]
mod bs_stream;
use engine as _;

#[path = "typed_nimain/additional_geometry_data.rs"]
mod additional_geometry_data;
#[path = "typed_nimain/alpha_accumulator.rs"]
mod alpha_accumulator;
#[path = "typed_nimain/alpha_property.rs"]
mod alpha_property;
#[path = "typed_nimain/ambient_light.rs"]
mod ambient_light;
#[path = "typed_nimain/av_object.rs"]
mod av_object;
#[path = "typed_nimain/av_object_palette.rs"]
mod av_object_palette;
#[path = "typed_nimain/back_to_front_accumulator.rs"]
mod back_to_front_accumulator;
#[path = "typed_nimain/billboard_node.rs"]
mod billboard_node;
#[path = "typed_nimain/binary_extra_data.rs"]
mod binary_extra_data;
#[path = "typed_nimain/boolean_extra_data.rs"]
mod boolean_extra_data;
#[path = "typed_nimain/bound.rs"]
mod bound;
#[path = "typed_nimain/bsp_node.rs"]
mod bsp_node;
#[path = "typed_nimain/camera.rs"]
mod camera;
#[path = "typed_nimain/collision_object.rs"]
mod collision_object;
#[path = "typed_nimain/color.rs"]
mod color;
#[path = "typed_nimain/color_extra_data.rs"]
mod color_extra_data;
#[path = "typed_nimain/culling_property.rs"]
mod culling_property;
#[path = "typed_nimain/dds_reader.rs"]
mod dds_reader;
#[path = "typed_nimain/default_av_object_palette.rs"]
mod default_av_object_palette;
#[path = "typed_nimain/depth_stencil_buffer.rs"]
mod depth_stencil_buffer;
#[path = "typed_nimain/dev_image_converter.rs"]
mod dev_image_converter;
#[path = "typed_nimain/directional_light.rs"]
mod directional_light;
#[path = "typed_nimain/dither_property.rs"]
mod dither_property;
#[path = "typed_nimain/dynamic_effect.rs"]
mod dynamic_effect;
#[path = "typed_nimain/extra_data.rs"]
mod extra_data;
#[path = "typed_nimain/float_extra_data.rs"]
mod float_extra_data;
#[path = "typed_nimain/floats_extra_data.rs"]
mod floats_extra_data;
#[path = "typed_nimain/fog_property.rs"]
mod fog_property;
#[path = "typed_nimain/frustum.rs"]
mod frustum;
#[path = "typed_nimain/gamebryo_040.rs"]
mod gamebryo_040;
#[path = "typed_nimain/geometry.rs"]
mod geometry;
#[path = "typed_nimain/geometry_data.rs"]
mod geometry_data;
#[path = "typed_nimain/geometry_group_manager.rs"]
mod geometry_group_manager;
#[path = "typed_nimain/gpu_program_cache.rs"]
mod gpu_program_cache;
#[path = "typed_nimain/image_converter.rs"]
mod image_converter;
#[path = "typed_nimain/integer_extra_data.rs"]
mod integer_extra_data;
#[path = "typed_nimain/integers_extra_data.rs"]
mod integers_extra_data;
#[path = "typed_nimain/light.rs"]
mod light;
#[path = "typed_nimain/lines.rs"]
mod lines;
#[path = "typed_nimain/lines_data.rs"]
mod lines_data;
#[path = "typed_nimain/lod_data.rs"]
mod lod_data;
#[path = "typed_nimain/lod_node.rs"]
mod lod_node;
#[path = "typed_nimain/main_sdm.rs"]
mod main_sdm;
#[path = "typed_nimain/material.rs"]
mod material;
#[path = "typed_nimain/material_library.rs"]
mod material_library;
#[path = "typed_nimain/material_property.rs"]
mod material_property;
#[path = "typed_nimain/material_resource.rs"]
mod material_resource;
#[path = "typed_nimain/math.rs"]
mod math;
#[path = "typed_nimain/nimain_world.rs"]
mod math_world;
#[path = "typed_nimain/matrix3.rs"]
mod matrix3;
#[path = "typed_nimain/misc.rs"]
mod misc;
#[path = "typed_nimain/nif_image_reader.rs"]
mod nif_image_reader;
#[path = "typed_nimain/node.rs"]
mod node;
#[path = "typed_nimain/object.rs"]
mod object;
#[path = "typed_nimain/object_net.rs"]
mod object_net;
#[path = "typed_nimain/old_screen_space.rs"]
mod old_screen_space;
#[path = "typed_nimain/palette.rs"]
mod palette;
#[path = "typed_nimain/particle_meshes.rs"]
mod particle_meshes;
#[path = "typed_nimain/particle_meshes_data.rs"]
mod particle_meshes_data;
#[path = "typed_nimain/particles.rs"]
mod particles;
#[path = "typed_nimain/particles_data.rs"]
mod particles_data;
#[path = "typed_nimain/persistent_src_texture_renderer_data.rs"]
mod persistent_src_texture_renderer_data;
#[path = "typed_nimain/pixel_data.rs"]
mod pixel_data;
#[path = "typed_nimain/pixel_data_xenon.rs"]
mod pixel_data_xenon;
#[path = "typed_nimain/pixel_format.rs"]
mod pixel_format;
#[path = "typed_nimain/plane.rs"]
mod plane;
#[path = "typed_nimain/point3.rs"]
mod point3;
#[path = "typed_nimain/point3_xenon.rs"]
mod point3_xenon;
#[path = "typed_nimain/point_light.rs"]
mod point_light;
#[path = "typed_nimain/pointer_map.rs"]
mod pointer_map;
#[path = "typed_nimain/property.rs"]
mod property;
#[path = "typed_nimain/quaternion.rs"]
mod quaternion;
#[path = "typed_nimain/range_lod_data.rs"]
mod range_lod_data;
#[path = "typed_nimain/render_target_group.rs"]
mod render_target_group;
#[path = "typed_nimain/rendered_cube_map.rs"]
mod rendered_cube_map;
#[path = "typed_nimain/rendered_texture.rs"]
mod rendered_texture;
#[path = "typed_nimain/renderer.rs"]
mod renderer;
#[path = "typed_nimain/rtti.rs"]
mod rtti;
#[path = "typed_nimain/scm_extra_data.rs"]
mod scm_extra_data;
#[path = "typed_nimain/screen_elements.rs"]
mod screen_elements;
#[path = "typed_nimain/screen_elements_data.rs"]
mod screen_elements_data;
#[path = "typed_nimain/screen_lod_data.rs"]
mod screen_lod_data;
#[path = "typed_nimain/screen_texture.rs"]
mod screen_texture;
#[path = "typed_nimain/shade_property.rs"]
mod shade_property;
#[path = "typed_nimain/shader.rs"]
mod shader;
#[path = "typed_nimain/shader_constant_map.rs"]
mod shader_constant_map;
#[path = "typed_nimain/shader_factory.rs"]
mod shader_factory;
#[path = "typed_nimain/math_world.rs"]
mod shared_math;
#[path = "typed_nimain/single_shader_material.rs"]
mod single_shader_material;
#[path = "typed_nimain/single_shader_material_library.rs"]
mod single_shader_material_library;
#[path = "typed_nimain/skin_data.rs"]
mod skin_data;
#[path = "typed_nimain/skin_instance.rs"]
mod skin_instance;
#[path = "typed_nimain/skin_partition.rs"]
mod skin_partition;
#[path = "typed_nimain/sort_adjust_node.rs"]
mod sort_adjust_node;
#[path = "typed_nimain/source_cube_map.rs"]
mod source_cube_map;
#[path = "typed_nimain/source_texture.rs"]
mod source_texture;
#[path = "typed_nimain/specular_property.rs"]
mod specular_property;
#[path = "typed_nimain/spot_light.rs"]
mod spot_light;
#[path = "typed_nimain/stencil_property.rs"]
mod stencil_property;
#[path = "typed_nimain/stream.rs"]
mod stream;
#[path = "typed_nimain/string.rs"]
mod string;
#[path = "typed_nimain/string_extra_data.rs"]
mod string_extra_data;
#[path = "typed_nimain/strings_extra_data.rs"]
mod strings_extra_data;
#[path = "typed_nimain/switch_node.rs"]
mod switch_node;
#[path = "typed_nimain/switch_string_extra_data.rs"]
mod switch_string_extra_data;
#[path = "typed_nimain/texture.rs"]
mod texture;
#[path = "typed_nimain/texture_codec.rs"]
mod texture_codec;
#[path = "typed_nimain/texture_effect.rs"]
mod texture_effect;
#[path = "typed_nimain/texture_transform.rs"]
mod texture_transform;
#[path = "typed_nimain/texturing_property.rs"]
mod texturing_property;
#[path = "typed_nimain/time_controller.rs"]
mod time_controller;
#[path = "typed_nimain/transform.rs"]
mod transform;
#[path = "typed_nimain/tri_based_geom.rs"]
mod tri_based_geom;
#[path = "typed_nimain/tri_based_geom_data.rs"]
mod tri_based_geom_data;
#[path = "typed_nimain/tri_normals.rs"]
mod tri_normals;
#[path = "typed_nimain/tri_shape.rs"]
mod tri_shape;
#[path = "typed_nimain/tri_shape_data.rs"]
mod tri_shape_data;
#[path = "typed_nimain/tri_shape_dynamic_data.rs"]
mod tri_shape_dynamic_data;
#[path = "typed_nimain/tri_strips.rs"]
mod tri_strips;
#[path = "typed_nimain/tri_strips_data.rs"]
mod tri_strips_data;
#[path = "typed_nimain/tri_strips_dynamic_data.rs"]
mod tri_strips_dynamic_data;
#[path = "typed_nimain/vector_extra_data.rs"]
mod vector_extra_data;
#[path = "typed_nimain/vert_weights_extra_data.rs"]
mod vert_weights_extra_data;
#[path = "typed_nimain/vertex_color_property.rs"]
mod vertex_color_property;
#[path = "typed_nimain/viewer_strings.rs"]
mod viewer_strings;
#[path = "typed_nimain/z_buffer_property.rs"]
mod z_buffer_property;
