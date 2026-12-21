use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Scope guard constructor (`00404eb0`, `thiscall`, four stack words:
/// `0x20`, a flag, a source file name, a line number).
const GUARD_ENTER: u32 = 0x0040_4eb0;
/// Scope guard destructor (`00404ee0`, `fastcall`).
const GUARD_LEAVE: u32 = 0x0040_4ee0;
/// Smart pointer constructor from a pointer (`00633c90`, one stack word):
/// stores the pointer and adds a reference.
const POINTER_FROM: u32 = 0x0063_3c90;
/// Smart pointer assignment (`0066b0d0`, one stack word): releases the old
/// referent and references the new one.
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Smart pointer release (`0045cec0`): drops the reference held, if any.
const POINTER_RELEASE: u32 = 0x0045_cec0;
/// Default constructor of a 12-byte point, also used as the element
/// constructor of the point arrays (`006815c0`: returns `this`).
const POINT_DEFAULT: u32 = 0x0068_15c0;
/// Constructor of a 16-byte object from four floats (`00414430`, `RET 0x10`).
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// `NiFrustum::NiFrustum` (engine map; `00a71b70`, one stack word).
const FRUSTUM_CONSTRUCT: u32 = 0x00a7_1b70;
/// Reads the byte at `+0` of the object at `0x011c75a4`'s `00408d60` result
/// (`004bc400`): whether the offscreen mask can be built.
const MASK_BUILD_ENABLED: u32 = 0x004b_c400;
/// `00452dc0` (`thiscall` on a caller-provided 8-byte object, two floats):
/// writes the two floats into it and returns it.
const POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
/// Stores the two words (`004bc420`, `cdecl`) into the globals at
/// `0x011fd874`/`0x011fd878` (as floats).
const SET_MASK_ORIGIN: u32 = 0x004b_c420;
/// Stores the float word (`004bc440`, `cdecl`) into the global at
/// `0x011fd880`.
const SET_MASK_SIZE: u32 = 0x004b_c440;
/// Reads the word at `0x011f91d8` (`004bc3e0`).
const GET_MASK_FLAGS: u32 = 0x004b_c3e0;
/// Writes the word at `0x011f91d8` (`004bc3d0`, `cdecl`).
const SET_MASK_FLAGS: u32 = 0x004b_c3d0;
/// The object held by the smart pointer global at `0x011c73b4` (`004bc3f0`);
/// the code calls slots `0xac` and `0xb4` of its vtable.
const GET_RENDERER: u32 = 0x004b_c3f0;
/// Stores the word in the smart pointer global at `0x011f95e8`
/// (`00451570`, `cdecl`): the mask texture.
const SET_MASK_TEXTURE: u32 = 0x0045_1570;
/// Allocator behind `operator new` for scene objects (`00aa13e0`, `cdecl`).
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
/// The allocator `00401000` (`cdecl`) used for the vertex arrays.
const ALLOCATE_ARRAY: u32 = 0x0040_1000;
/// The allocator `00aa1070` (`cdecl`) used for the index arrays.
const ALLOCATE_INDICES: u32 = 0x00aa_1070;
/// `` `vector constructor iterator' `` (`00401050`, `stdcall`, four words:
/// the array, the element size, the element count, the element
/// constructor): calls the constructor on every element.
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
/// `NiNode` constructor (`00a5ecb0`, one stack word; engine map).
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
/// `NiCamera` constructor (`00a712f0`; engine map).
const CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;
/// `NiDirectionalLight::NiDirectionalLight` (engine map; `00a75c20`).
const LIGHT_CONSTRUCT: u32 = 0x00a7_5c20;
/// `NiMaterialProperty::NiMaterialProperty` (engine map; `00a75650`).
const MATERIAL_CONSTRUCT: u32 = 0x00a7_5650;
/// Constructor of a 0x24-byte object (`0049ec80`; engine map: in
/// `bgsautowater.cpp`), whose setter `0049ee30` gets 3.
const PROPERTY_CONSTRUCT: u32 = 0x0049_ec80;
/// The setter `0049ee30` (one stack word) the code calls with 3.
const PROPERTY_SET_MODE: u32 = 0x0049_ee30;
/// `BSShaderAccumulator::BSShaderAccumulator` (engine map; `00b660d0`,
/// three stack words).
const ACCUMULATOR_CONSTRUCT: u32 = 0x00b6_60d0;
/// `BSShaderNoLightingProperty::BSShaderNoLightingProperty` (`00b6fc90`).
const NO_LIGHTING_CONSTRUCT: u32 = 0x00b6_fc90;
/// `NiTriStrips::NiTriStrips_ov2` (engine map; `00a71cc0`, one stack word:
/// the geometry data).
const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
/// Geometry data constructor (`00a75dc0`, eleven stack words): vertex
/// count, vertices, normals, colours, texture coordinates, and so on.
const GEOMETRY_DATA_CONSTRUCT: u32 = 0x00a7_5dc0;
/// `GridCellArray::Get` (engine map, `004ba490`, two stack words): the
/// address of the cell pointer for (row, column), or 0 when out of range.
const GRID_CELL_GET: u32 = 0x004b_a490;
/// `005477f0` (`thiscall` on a cell, two out pointers): fills the two words
/// and returns a state (1: build a property from the first word, 2: the cell
/// has none).
const CELL_TEXTURE_STATE: u32 = 0x0054_77f0;
/// `D3DTexture_LockRect` (engine map; `0059bb30`): the Direct3D texture
/// object of a texture wrapper.
const TEXTURE_OBJECT: u32 = 0x0059_bb30;
/// `NiAVObject::AttachProperty` (engine map; `00439410`, one stack word).
const ATTACH_PROPERTY: u32 = 0x0043_9410;
/// `00438230`: sets the texture of a property (one stack word).
const PROPERTY_SET_TEXTURE: u32 = 0x0043_8230;
/// Sets the translation of a scene object (`00440460`, one stack word: the
/// address of three floats).
const SET_TRANSLATION: u32 = 0x0044_0460;
/// `BSShaderManager::PrepareObject` (engine map; `00b57e30`, `cdecl`, three
/// words).
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
/// Constructor of a 12-byte object from a float and two bytes (`0043d410`,
/// `RET 0xc`) that the code passes to `00a59c60`.
const ROTATION_CONSTRUCT: u32 = 0x0043_d410;
/// Sets the rotation of a scene object (`00a59c60`, one stack word).
const SET_ROTATION: u32 = 0x00a5_9c60;
/// `NiCamera::LookAtWorldPoint` (engine map; `00a701b0`, two stack words).
const LOOK_AT: u32 = 0x00a7_01b0;
/// `NiCamera::SetViewFrustum` (engine map; `00a6faf0`, one stack word).
const SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
/// Attaches a node to an effect (`00a89af0`, one stack word).
const ATTACH_AFFECTED_NODE: u32 = 0x00a8_9af0;
/// `004534f0` (one stack word: the address of three floats) on the material.
const MATERIAL_SET_COLOUR: u32 = 0x0045_34f0;
/// `NiAVObject::UpdateProperties` (engine map; `00a5a040`).
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// A function returning the word at `0x011f4748` (`0043c4b0`).
const FIRST_STATIC_OBJECT: u32 = 0x0043_c4b0;
/// A function returning the word at `0x011f91a8` (`004a0ea0`).
const SECOND_STATIC_OBJECT: u32 = 0x004a_0ea0;
/// Builds an object from the second static object (`00b6e110`, `RET 0x14`,
/// five words: the first static object, `0x17` and three zeros).
const BUILD_FROM_STATIC_OBJECTS: u32 = 0x00b6_e110;
/// `00822510` on a smart pointer: compares the pointer held with the word.
const POINTER_EQUALS: u32 = 0x0082_2510;
/// `TESRegionDataLandscape::GetDefaultFullMaskTextureProp` (engine map;
/// `004f2ee0`).
const DEFAULT_MASK_PROPERTY: u32 = 0x004f_2ee0;
/// Constructor of the 0xcc-byte object the scene is accumulated with
/// (`004a0eb0`, one stack word).
const SCENE_STATE_CONSTRUCT: u32 = 0x004a_0eb0;
/// `BSCullingProcess::~BSCullingProcess` (engine map; `004a0f60`): the
/// destructor of the 0xcc-byte object.
const SCENE_STATE_DESTRUCT: u32 = 0x004a_0f60;
/// Sets the accumulator of the 0xcc-byte object (`004a0fd0`, one stack word).
const SCENE_STATE_SET_ACCUMULATOR: u32 = 0x004a_0fd0;
/// Sets the byte at `+0x84` of the accumulator (`004bc4a0`, one stack word).
const ACCUMULATOR_SET_FLAG: u32 = 0x004b_c4a0;
/// `BSRenderedTexture::StopOffscreen` (engine map; `00b6b260`).
const RENDERED_TEXTURE_STOP: u32 = 0x00b6_b260;
/// Takes the mode 7 and the stopped texture (`00b6b8d0`, `cdecl`).
const START_OFFSCREEN: u32 = 0x00b6_b8d0;
/// `BSShaderUtil::AccumulateScene` (engine map; `00b6bee0`, `cdecl`, three
/// words: camera, node, the 0xcc-byte object).
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
/// Renders with an accumulator (`00b6c0d0`, `cdecl`, three words: camera,
/// accumulator, 0).
const RENDER_ACCUMULATED: u32 = 0x00b6_c0d0;
/// Ends the offscreen pass (`00b6b790`).
const END_OFFSCREEN: u32 = 0x00b6_b790;
/// `BSRenderedTexture::GetTexture` (engine map; `004bc320`, one stack word).
const RENDERED_TEXTURE_GET: u32 = 0x004b_c320;
/// `BSShaderManager::GetAccumulator` (engine map; `00b4f5c0`: returns the
/// word at `0x011f95ec`). The game pushes a 1 that this function ignores and
/// the next call, `004bc4a0`, consumes.
const GET_ACCUMULATOR: u32 = 0x00b4_f5c0;
/// `004bc450`: copies three floats to `+0x28` and calls `004bc480(1)`.
const MATERIAL_SET_AMBIENT: u32 = 0x004b_c450;

/// The source file name passed to the scope guard
/// (`D:\_Fallout3\Platforms\Common\Code\Fallout Shared\GridCell.cpp`).
const GUARD_SOURCE_FILE: u32 = 0x0102_06c0;
/// The byte the function clears at start (`0x01189184`).
const MASK_STATE_FLAG: u32 = 0x0118_9184;
/// `2.0` (`double`).
const TWO: u32 = 0x0101_1590;
/// `2048.0` (`double`).
const CENTRE_2048: u32 = 0x0101_6968;
/// `-1.0` (`double`).
const MINUS_ONE: u32 = 0x0101_a6b0;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// The frustum's far plane (`float`, `2.0` in the exe).
const FAR_PLANE: u32 = 0x0101_62c0;
/// Three `float`s (`0, 0, 1.0` in the exe) used as the normal of every
/// vertex.
const NORMAL: u32 = 0x011a_9484;
/// Three `float`s (`1.0` each in the exe): the light's colour.
const LIGHT_COLOUR: u32 = 0x011a_9b7c;
/// Three `float`s (`0.0` each in the exe): the renderer's new background.
const BACKGROUND_COLOUR: u32 = 0x011a_9bd0;
/// Three `float`s (zero in the exe): the point the camera looks at.
const LOOK_AT_TARGET: u32 = 0x011f_426c;
/// Three `float`s (`0, 1.0, 0` in the exe): the camera's up vector.
const LOOK_AT_UP: u32 = 0x011a_9478;

// Frame slots of `004baf10` (offsets from its `EBP`).
const GUARD: i32 = -0x148;
const POINTER_A: i32 = -0x60;
const POINTER_B: i32 = -0x170;
const POINTER_C: i32 = -0x134;
const POINTER_D: i32 = -0x16c;
const POINTER_E: i32 = -0x164;
const POINTER_F: i32 = -0x13c;
const POINTER_G: i32 = -0x174;
const SCENE_STATE: i32 = -0x12c;
const FRUSTUM: i32 = -0x44;
const FRUSTUM_ORTHO: i32 = -0x2c;
const POSITION_X: i32 = -0x1ac;
const POSITION_Y: i32 = -0x1a8;
const POSITION_Z: i32 = -0x1a4;
const SAVED_COLOUR: i32 = -0x1a0;
const HALF_SIDE: i32 = -0x130;
const CELL_TEXTURE: i32 = -0x138;
const CELL_TEXTURE_INFO: i32 = -0x140;
/// Scratch for the objects the point/rotation constructors fill in (the game
/// has one local for each call).
const SCRATCH: i32 = 0x20;

fn at(frame: u32, offset: i32) -> u32 {
    frame.wrapping_add_signed(offset)
}

/// A `float` copied through the x87 stack (`FLD` then `FSTP`): a signalling
/// NaN comes out quiet (bit 22 set).
fn copied_float_bits(value: f32) -> u32 {
    let bits = value.to_bits();
    if value.is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn pointer_assign(e: &mut Engine, slot: u32, value: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(value))
    );
}

/// `operator new` through `00aa13e0`, then the constructor (the game uses its
/// result, so a constructor that returns something else is honoured); a null
/// allocation gives null.
fn new_object(e: &mut Engine, size: u32, constructor: u32, arguments: &[u32]) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if object == 0 {
        return 0;
    }
    let mut words = vec![object];
    words.extend_from_slice(arguments);
    e.call(constructor, &words).u32()
}

/// A freshly allocated array of `count` default-constructed points of
/// `element` bytes (the allocation `00401000`, then `00401050`).
fn new_point_array(e: &mut Engine, bytes: u32, element: u32) -> u32 {
    let array = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    if array != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(array),
                crate::word_as(element),
                crate::word_as(4u32),
                crate::word_as(POINT_DEFAULT)
            )
        );
    }
    array
}

/// Copies the three words at `source` to `destination` (integer moves).
fn copy_words(e: &mut Engine, destination: u32, source: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Builds a point with `00416870` in the scratch object and stores its three
/// words at `destination`.
fn store_point3(e: &mut Engine, scratch: u32, destination: u32, x: f32, y: f32, z: f32) {
    let point = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, scratch, x.to_bits(), y.to_bits(), z.to_bits())
    );
    copy_words(e, destination, point, 3);
}

/// Builds a 2D point with `00452dc0` and stores its two words.
fn store_point2(e: &mut Engine, scratch: u32, destination: u32, x: f32, y: f32) {
    let point = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_2dc0,
        crate::dispatch::math::point2_new(
            e,
            crate::word_as(scratch),
            crate::word_as(x.to_bits()),
            crate::word_as(y.to_bits())
        )
    )
    .addr();
    copy_words(e, destination, point, 2);
}

/// Releases the six smart pointers and the scope guard in the order every
/// exit of `004baf10` does.
fn release_locals(e: &mut Engine, frame: u32) {
    for offset in [
        POINTER_F, POINTER_E, POINTER_D, POINTER_C, POINTER_B, POINTER_A,
    ] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(at(frame, offset)))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(at(frame, GUARD)))
    );
}

/// Clears bit 5 of the mask flags and empties the mask texture: the exit
/// `004baf10` takes when the grid has no cells or there is no renderer, and
/// when no cell had a texture state.
fn disable_mask(e: &mut Engine) {
    let flags = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3e0,
        crate::forms::fields::read_global_u32_1(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c3d0,
        crate::forms::fields::write_global_u32_1(e, crate::word_as(flags & 0xffff_ffdf))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_1570,
        crate::dispatch::forward::tes_forward(e, crate::word_as(0u32))
    );
}

// Typed from 004baf10
/// Builds the mask texture of the grid (the source file the scope guard
/// names is `GridCell.cpp`, line 0x220). The engine map has no name for it.
///
/// `this` (`ECX`, no stack words) is the grid object. When the mask can be
/// built (`004bc400`) the function sets the mask origin and size from the
/// grid, sets bit 5 of the mask flags, and, if the grid has cells and a
/// renderer exists, builds a unit quad (four points, normals, texture
/// coordinates and a four-vertex strip) and, for every cell, asks
/// `005477f0` for its texture state: state 1 with a texture makes a
/// `BSShaderNoLightingProperty` for the cell (after unlocking the cell's
/// Direct3D texture when its info word is set), which is attached to a
/// `NiTriStrips` placed at the cell's position under a root node; state 2
/// only counts as a texture state. Afterwards: if the first flag is still set
/// (every cell kept the defaults; the code clears it for every cell of a
/// grid that has cells, so this branch cannot run) the default mask
/// property is used (`004f2ee0`, `004bc240`, `00451570`); if no cell had a
/// texture state of 1 (with a texture) or 2 the mask is cleared; otherwise the scene is rendered offscreen: a camera
/// looking at the origin with an orthographic frustum of the grid's size, a
/// directional light, a material and a second property are attached to the
/// root, the renderer's background colour is saved and set, the scene is
/// accumulated and rendered into the grid's texture (created at `+0x24` when
/// empty), and the background colour and accumulator flag are restored.
///
/// The smart pointers and the scope guard are released on every exit. The
/// exception-unwinding frame is not translated. The decompiler hangs the
/// words pushed for `00b6e110` on `0043c4b0`/`004a0ea0`, which take none.
pub fn fn_004baf10(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let frame = e.mem.alloc(0x200);
    let ebp = frame + 0x1c0;
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(at(ebp, GUARD)),
            crate::word_as(0x20u32),
            crate::word_as(1u32),
            crate::word_as(GUARD_SOURCE_FILE),
            crate::word_as(0x220u32)
        )
    );
    for offset in [POINTER_A, POINTER_B, POINTER_C, POINTER_D, POINTER_E] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(at(ebp, offset)),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_1b70,
        crate::culling::camera::frustum_new(
            e,
            crate::word_as(at(ebp, FRUSTUM)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(at(ebp, POINTER_F)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at(ebp, POSITION_X))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(at(ebp, SAVED_COLOUR)),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let mut everything_default = true;
    let mut no_cell_state = true;
    e.mem.set_u8(MASK_STATE_FLAG, 0);
    if !typed_call!(
        crate::forms::FAMILY,
        0x004b_c400,
        crate::forms::methods::query_setting_value_byte(e)
    )
    .into_ret()
    .bool()
    {
        release_locals(e, ebp);
        e.mem.free(frame);
        return;
    }

    // The grid's size in world units and its corner.
    let side = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let size = ((side << 12) as f64) as f32;
    let two = e.global::<f64>(TWO);
    let corner = (x87_step(e.global::<f64>(CENTRE_2048)) - x87_step(size as f64) / two).single();
    let origin_y = (e.mem.f32(this + 0x18) as f64 + corner as f64) as f32;
    let origin_x = (e.mem.f32(this + 0x14) as f64 + corner as f64) as f32;
    let origin = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_2dc0,
        crate::dispatch::math::point2_new(
            e,
            crate::word_as(at(ebp, SCRATCH)),
            crate::word_as(copied_float_bits(origin_x)),
            crate::word_as(copied_float_bits(origin_y))
        )
    )
    .addr();
    let origin_words = (e.mem.u32(origin), e.mem.u32(origin + 4));
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c420,
        crate::forms::methods::initialize_value_pair_first(
            e,
            crate::word_as(origin_words.0),
            crate::word_as(origin_words.1)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c440,
        crate::forms::fields::write_value_single(e, crate::word_as(copied_float_bits(size)))
    );
    let flags = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3e0,
        crate::forms::fields::read_global_u32_1(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c3d0,
        crate::forms::fields::write_global_u32_1(e, crate::word_as(flags | 0x20))
    );
    if count == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        )
        .into_ret()
        .u32()
            == 0
    {
        disable_mask(e);
        release_locals(e, ebp);
        e.mem.free(frame);
        return;
    }

    // The root node, the quad and the per-cell objects.
    let half = (x87_step(count as f64) / two).single();
    e.mem.set_f32(at(ebp, HALF_SIDE), half);
    let minus_one = e.global::<f64>(MINUS_ONE);
    let one = e.global::<f64>(ONE);
    let low = (x87_step(half as f64) * minus_one).single();
    e.mem.set_f32(at(ebp, POSITION_Y), low);
    e.mem.set_u32(at(ebp, POSITION_X), copied_float_bits(low));
    e.mem.set_f32(at(ebp, POSITION_Z), 0.0);
    let root = new_object(e, 0xac, NODE_CONSTRUCT, &[0]);
    pointer_assign(e, at(ebp, POINTER_A), root);

    let vertices = new_point_array(e, 0x30, 0xc);
    store_point3(e, at(ebp, SCRATCH), vertices, 0.0, 0.0, 0.0);
    store_point3(e, at(ebp, SCRATCH), vertices + 0xc, 1.0, 0.0, 0.0);
    store_point3(e, at(ebp, SCRATCH), vertices + 0x18, 1.0, 1.0, 0.0);
    store_point3(e, at(ebp, SCRATCH), vertices + 0x24, 0.0, 1.0, 0.0);
    let normals = new_point_array(e, 0x30, 0xc);
    copy_words(e, normals + 0x24, NORMAL, 3);
    copy_words(e, normals + 0x18, normals + 0x24, 3);
    copy_words(e, normals + 0xc, normals + 0x18, 3);
    copy_words(e, normals, normals + 0xc, 3);
    let texture_coordinates = new_point_array(e, 0x20, 8);
    store_point2(e, at(ebp, SCRATCH), texture_coordinates, 0.0, 0.0);
    store_point2(e, at(ebp, SCRATCH), texture_coordinates + 8, 1.0, 0.0);
    store_point2(e, at(ebp, SCRATCH), texture_coordinates + 0x10, 1.0, 1.0);
    store_point2(e, at(ebp, SCRATCH), texture_coordinates + 0x18, 0.0, 1.0);
    let indices = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(8u32))
    )
    .addr();
    for (i, index) in [1u16, 0, 2, 3].into_iter().enumerate() {
        e.mem.set_u16(indices + 2 * i as u32, index);
    }
    let strip_lengths = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(2u32))
    )
    .addr();
    e.mem.set_u16(strip_lengths, 4);
    let data = new_object(
        e,
        0x50,
        GEOMETRY_DATA_CONSTRUCT,
        &[
            4,
            vertices,
            normals,
            0,
            texture_coordinates,
            1,
            0,
            2,
            1,
            strip_lengths,
            indices,
        ],
    );
    pointer_assign(e, at(ebp, POINTER_D), data);

    for row in 0..count {
        for column in 0..count {
            let mut property = 0u32;
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x004b_a490,
                crate::multibound::getters::grid_cell(
                    e,
                    crate::word_as(this),
                    crate::word_as(row),
                    crate::word_as(column)
                )
            )
            .into_ret()
            .u32();
            let cell = e.mem.u32(slot);
            if cell != 0 {
                let state = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_77f0,
                    crate::cell_refs::components::tesobjectcell_query_extra_list_get_canopy_mask(
                        e,
                        crate::word_as(cell),
                        crate::word_as(at(ebp, CELL_TEXTURE)),
                        crate::word_as(at(ebp, CELL_TEXTURE_INFO))
                    )
                )
                .into_ret()
                .u32();
                let texture = e.mem.u32(at(ebp, CELL_TEXTURE));
                let info = e.mem.u32(at(ebp, CELL_TEXTURE_INFO));
                if texture != 0 && info != 0 && e.mem.u32(info + 4) != 0 {
                    // Unlock the Direct3D texture: `texture->GetTexture()`
                    // slot 0x9c, then the COM method at slot 0x50 with level 0.
                    let wrapper = typed_call!(
                        crate::forms::FAMILY,
                        0x0059_bb30,
                        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                            e,
                            crate::word_as(texture)
                        )
                    )
                    .into_ret()
                    .u32();
                    let direct3d = e.vcall(wrapper, 0x9c, &args![]).u32();
                    let method = e.mem.u32(e.mem.u32(direct3d) + 0x50);
                    e.call(method, &args![direct3d, 0u32]);
                    e.mem.set_u32(info + 4, 0);
                }
                if state == 1 && e.mem.u32(at(ebp, CELL_TEXTURE)) != 0 {
                    property = new_object(e, 0x80, NO_LIGHTING_CONSTRUCT, &[]);
                    let texture = e.mem.u32(at(ebp, CELL_TEXTURE));
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8230,
                        crate::cell_refs::lifecycle::extradataobjects_update_ni_pointer_assign(
                            e,
                            crate::word_as(property),
                            crate::word_as(texture)
                        )
                    );
                    e.vcall(property, 0xd0, &args![0u32]);
                    no_cell_state = false;
                    everything_default = false;
                } else if state == 2 {
                    no_cell_state = false;
                }
            }
            if property == 0 {
                let y = e.mem.f32(at(ebp, POSITION_Y));
                e.mem
                    .set_f32(at(ebp, POSITION_Y), (x87_step(y as f64) + one).single());
                everything_default = false;
                continue;
            }
            let data = pointer_get(e, at(ebp, POINTER_D));
            let strips = new_object(e, 0xc4, TRI_STRIPS_CONSTRUCT, &[data]);
            pointer_assign(e, at(ebp, POINTER_C), strips);
            let strips = pointer_get(e, at(ebp, POINTER_C));
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(strips),
                    crate::word_as(at(ebp, POSITION_X))
                )
            );
            let strips = pointer_get(e, at(ebp, POINTER_C));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9410,
                crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    crate::word_as(strips),
                    crate::word_as(property)
                )
            );
            let strips = pointer_get(e, at(ebp, POINTER_C));
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_7e30,
                crate::shader::manager::prepare_object(
                    e,
                    crate::word_as(strips),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let root = pointer_get(e, at(ebp, POINTER_A));
            let strips = pointer_get(e, at(ebp, POINTER_C));
            // Attach the strips to the root (vtable slot 0xdc: child, flag).
            e.vcall(root, 0xdc, &args![strips, 1u32]);
            let y = e.mem.f32(at(ebp, POSITION_Y));
            e.mem
                .set_f32(at(ebp, POSITION_Y), (x87_step(y as f64) + one).single());
        }
        let x = e.mem.f32(at(ebp, POSITION_X));
        e.mem
            .set_f32(at(ebp, POSITION_X), (x87_step(x as f64) + one).single());
        let reset = (x87_step(e.mem.f32(at(ebp, HALF_SIDE)) as f64) * minus_one).single();
        e.mem.set_f32(at(ebp, POSITION_Y), reset);
    }

    if everything_default {
        let holder = typed_call!(
            crate::forms::FAMILY,
            0x004f_2ee0,
            crate::forms::region::default_full_mask(e)
        )
        .into_ret()
        .u32();
        let mask = typed_call!(
            crate::forms::FAMILY,
            0x004b_c240,
            crate::forms::components::query_offset(e, crate::word_as(Ptr::<()>::new(holder)))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_1570,
            crate::dispatch::forward::tes_forward(e, crate::word_as(mask))
        );
    } else if no_cell_state {
        // No cell had a texture state: clear the mask.
        disable_mask(e);
    } else {
        render_mask(e, this, ebp);
    }
    release_locals(e, ebp);
    e.mem.free(frame);
}

/// The part of `004baf10` that renders the mask: every cell had a texture
/// state and at least one made a property.
fn render_mask(e: &mut Engine, this: u32, ebp: u32) {
    let root_node = new_object(e, 0xac, NODE_CONSTRUCT, &[0]);
    pointer_assign(e, at(ebp, POINTER_B), root_node);
    let camera = new_object(e, 0x114, CAMERA_CONSTRUCT, &[]);
    pointer_assign(e, at(ebp, POINTER_E), camera);

    // The camera hangs under the second node, which sits one unit above.
    let second_node = pointer_get(e, at(ebp, POINTER_B));
    let camera = pointer_get(e, at(ebp, POINTER_E));
    e.vcall(second_node, 0xdc, &args![camera, 1u32]);
    let second_node = pointer_get(e, at(ebp, POINTER_B));
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(Ptr::<()>::new(second_node)),
            crate::word_as(0.0),
            crate::word_as(0.0),
            crate::word_as(1.0)
        )
    );
    let rotation = |e: &mut Engine, slot: i32, target: i32| {
        let scratch = at(ebp, slot);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(scratch),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let object = pointer_get(e, at(ebp, target));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(object), crate::word_as(scratch))
        );
    };
    rotation(e, -0x24, POINTER_B);
    let camera = pointer_get(e, at(ebp, POINTER_E));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_01b0,
        crate::nimain::camera::look_at_world_point(
            e,
            crate::word_as(camera),
            crate::word_as(LOOK_AT_TARGET),
            crate::word_as(LOOK_AT_UP)
        )
    );
    rotation(e, -0x18, POINTER_E);
    rotation(e, -0x54, POINTER_B);

    // The orthographic frustum: the grid size on both axes.
    let frustum = at(ebp, FRUSTUM);
    e.mem.set_u8(at(ebp, FRUSTUM_ORTHO), 1);
    let half = e.mem.f32(at(ebp, HALF_SIDE));
    let minus_one = e.global::<f64>(MINUS_ONE);
    let left = (half as f64 * minus_one) as f32;
    e.mem.set_f32(frustum, left);
    e.mem.set_u32(frustum + 0xc, copied_float_bits(left));
    e.mem.set_u32(frustum + 4, copied_float_bits(half));
    let right = e.mem.f32(frustum + 4);
    e.mem.set_u32(frustum + 8, copied_float_bits(right));
    e.mem.set_f32(frustum + 0x10, 1.0);
    let far_plane = e.global::<f32>(FAR_PLANE);
    e.mem.set_u32(frustum + 0x14, copied_float_bits(far_plane));
    let camera = pointer_get(e, at(ebp, POINTER_E));
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_faf0,
        crate::culling::camera::set_view_frustum(
            e,
            crate::word_as(camera),
            crate::word_as(frustum)
        )
    );

    // The light.
    let light = new_object(e, 0xfc, LIGHT_CONSTRUCT, &[]);
    pointer_assign(e, at(ebp, POINTER_F), light);
    let light = pointer_get(e, at(ebp, POINTER_F));
    e.inline_helper()
        .call(0x004b_c280, &args![light, LIGHT_COLOUR]);
    let light = pointer_get(e, at(ebp, POINTER_F));
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2e0,
        crate::game_update::cell_frame::light_set_color(
            e,
            crate::word_as(light),
            crate::word_as(LIGHT_COLOUR)
        )
    );
    let root = pointer_get(e, at(ebp, POINTER_A));
    let light = pointer_get(e, at(ebp, POINTER_F));
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(light), crate::word_as(root))
    );

    // The material and the second property on the root.
    let material = new_object(e, 0x4c, MATERIAL_CONSTRUCT, &[]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(material), crate::word_as(LIGHT_COLOUR))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(material), crate::word_as(LIGHT_COLOUR))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c450,
        crate::forms::run_004bc3d0::fn_004bc450(
            e,
            crate::word_as(material),
            crate::word_as(LIGHT_COLOUR)
        )
    );
    let root = pointer_get(e, at(ebp, POINTER_A));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(root),
            crate::word_as(material)
        )
    );
    let property = new_object(e, 0x24, PROPERTY_CONSTRUCT, &[]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_ee30,
        crate::dispatch::forward::bgsautowater_forward_5(
            e,
            crate::word_as(property),
            crate::word_as(3u32)
        )
    );
    let root = pointer_get(e, at(ebp, POINTER_A));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(root),
            crate::word_as(property)
        )
    );

    // The grid texture is created when it is empty.
    let texture_slot = this + 0x24;
    if typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(texture_slot), crate::word_as(0u32))
    )
    .into_ret()
    .bool()
    {
        let first = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        )
        .into_ret()
        .u32();
        let texture = typed_call!(
            crate::shader::FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(0x17u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        pointer_assign(e, texture_slot, texture);
    }

    // Save the background colour of the renderer and set the mask one.
    let renderer = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32();
    e.vcall(renderer, 0xb4, &args![at(ebp, SAVED_COLOUR)]);
    let renderer = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32();
    e.vcall(renderer, 0xac, &args![BACKGROUND_COLOUR]);
    let root = pointer_get(e, at(ebp, POINTER_A));
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(root))
    );
    rotation(e, -0x180, POINTER_A);
    rotation(e, -0x15c, POINTER_B);
    rotation(e, -0x18c, POINTER_E);

    // Render.
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0eb0,
        crate::cell_refs::lifecycle::ni_pointer_construct(
            e,
            crate::word_as(at(ebp, SCENE_STATE)),
            crate::word_as(0u32)
        )
    );
    let accumulator = new_object(e, 0x280, ACCUMULATOR_CONSTRUCT, &[0x63, 1, 0x2f7]);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(at(ebp, POINTER_G)),
            crate::word_as(accumulator)
        )
    );
    let accumulator = pointer_get(e, at(ebp, POINTER_G));
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(
            e,
            crate::word_as(at(ebp, SCENE_STATE)),
            crate::word_as(accumulator)
        )
    );
    let accumulator = pointer_get(e, at(ebp, POINTER_G));
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c4a0,
        crate::forms::lifecycle::set_flag(e, crate::word_as(accumulator), crate::word_as(0u32))
    );
    let texture = pointer_get(e, texture_slot);
    let stopped = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(texture))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_b8d0,
        crate::shader::render_targets::begin_default(
            e,
            crate::word_as(7u32),
            crate::word_as(stopped)
        )
    );
    let root = pointer_get(e, at(ebp, POINTER_A));
    let camera = pointer_get(e, at(ebp, POINTER_E));
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_bee0,
        crate::shader::shader_util::accumulate_scene(
            e,
            crate::word_as(camera),
            crate::word_as(root),
            crate::word_as(at(ebp, SCENE_STATE))
        )
    );
    let accumulator = pointer_get(e, at(ebp, POINTER_G));
    let camera = pointer_get(e, at(ebp, POINTER_E));
    engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(accumulator)); words camera, accumulator ; unused 0u32);
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_b790,
        crate::shader::render_targets::leave_mode(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(
            e,
            crate::word_as(at(ebp, SCENE_STATE)),
            crate::word_as(0u32)
        )
    );
    pointer_assign(e, at(ebp, POINTER_G), 0);

    // Hand the rendered texture over and restore.
    let texture = pointer_get(e, texture_slot);
    let rendered = typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(e, crate::word_as(texture), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_1570,
        crate::dispatch::forward::tes_forward(e, crate::word_as(rendered))
    );
    let default_accumulator = engine_core::typed_call!(crate::render::FAMILY, 0x00b4_f5c0, crate::render::passes::shader_accumulator(e); words 1u32);
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c4a0,
        crate::forms::lifecycle::set_flag(
            e,
            crate::word_as(default_accumulator),
            crate::word_as(1u32)
        )
    );
    let renderer = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32();
    e.vcall(renderer, 0xac, &args![at(ebp, SAVED_COLOUR)]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(at(ebp, POINTER_G)))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0f60,
        crate::scene::frame::culling_process_destruct(e, crate::word_as(at(ebp, SCENE_STATE)))
    );
}

// Typed from 004bc1f0
/// Sets the three floats at `+0x58` of `this` (the engine map has no name; on
/// a scene node that is its local translation): builds a point with
/// `00416870` from the three arguments, which the game copies through the
/// x87 stack (a signalling NaN comes out quiet), and copies its three words.
/// `__thiscall`, three stack words (`RET 0xc`).
pub fn fn_004bc1f0(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let scratch = e.mem.alloc(12);
    let point = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(
            e,
            scratch,
            copied_float_bits(x),
            copied_float_bits(y),
            copied_float_bits(z)
        )
    );
    copy_words(e, this.addr() + 0x58, point, 3);
    e.mem.free(scratch);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_af10, fn_004baf10(Ptr)),
        entry!(0x004b_c1f0, fn_004bc1f0(Ptr, f32, f32, f32)),
    ]
}
