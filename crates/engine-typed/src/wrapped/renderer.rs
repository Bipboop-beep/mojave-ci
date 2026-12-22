use engine_core::prelude::*;
use engine_core::x87::{fistp_chop64, x87_quiet, x87_step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The scope guard is one word.
const SCOPE_GUARD_SIZE: u32 = 4;
/// The guard's tag in `Renderer::Init`.
const SCOPE_GUARD_TAG: u32 = 4;
/// The source path string the game's logging passes.
const SOURCE_FILE: u32 = 0x0102_1584;
/// Line of the scope guard in `Renderer::Init`.
const INIT_GUARD_LINE: u32 = 0x179;
/// `sprintf(buffer, size, format, ...)` (`00406d00`).
const SPRINTF: u32 = 0x0040_6d00;
const FCLOSE: u32 = 0x00ec_9907;
const FPRINTF: u32 = 0x00ec_9774;
/// The two renderer words passed first to it.
const SHADER_MANAGER_WORD_A: u32 = 0x0118_9468;
const SHADER_MANAGER_WORD_B: u32 = 0x0118_946c;
/// The creating call of `Renderer::Init` (`00e76210`, 15 words) and the
/// objects it works with.
const CREATE_RENDERER: u32 = 0x00e7_6210;
/// Imports (call slots): `CreateWindowExA`, `GetClassLongA`,
/// `GetWindowLongA`, `AdjustWindowRect`, `SetWindowPos`, `GetSystemMetrics`,
/// `LoadLibraryA`, `GetProcAddress`, `FreeLibrary`.
const IMPORT_CREATE_WINDOW_EX: u32 = 0x00fd_f2b8;
const IMPORT_GET_CLASS_LONG: u32 = 0x00fd_f2ec;
const IMPORT_GET_WINDOW_LONG: u32 = 0x00fd_f2e8;
const IMPORT_ADJUST_WINDOW_RECT: u32 = 0x00fd_f310;
const IMPORT_SET_WINDOW_POS: u32 = 0x00fd_f2a4;
const IMPORT_GET_SYSTEM_METRICS: u32 = 0x00fd_f2b0;
const IMPORT_LOAD_LIBRARY: u32 = 0x00fd_f0b0;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const IMPORT_FREE_LIBRARY: u32 = 0x00fd_f0a8;

// ---- Constants ------------------------------------------------------------

/// `2.0` (`double`).
const TWO: u32 = 0x0101_1590;
/// `0.75` (`double`): the 4:3 height-to-width ratio.
const FOUR_BY_THREE: u32 = 0x0101_de30;
/// `"yes"` / `"no"` in `RendererInfo.txt`.
const YES: u32 = 0x0102_1388;
const NO: u32 = 0x0102_1384;
/// `"%sRendererInfo.txt"`, and the `fopen` modes `"w"` and `"a"`.
const INFO_FILE_FORMAT: u32 = 0x0102_1570;
const MODE_WRITE: u32 = 0x0102_156c;
const MODE_APPEND: u32 = 0x0102_1568;
/// `"ATIMGPUD.dll"` and `"AtiQueryMgpuCount"`.
const ATI_LIBRARY: u32 = 0x0102_148c;
const ATI_QUERY_COUNT: u32 = 0x0102_1478;
/// Error texts of `Renderer::Init` (each passed to `004dc330`).
const MESSAGE_RENDERER_CREATE: u32 = 0x0102_14e4;
const MESSAGE_ADAPTER_DESC: u32 = 0x0102_14c8;
const MESSAGE_DEVICE_CAPS: u32 = 0x0102_149c;
/// `"Multisample setting [%i] is not supported ..."`.
const MESSAGE_MULTISAMPLE: u32 = 0x0102_1518;
/// The text `004da570` puts around the device name (`01021184`).
const DEVICE_NAME_DELIMITER: u32 = 0x0102_1184;
/// Direct3D format numbers the code passes: `0x71`
/// (`D3DFMT_A16B16G16R16F`) and `0x16` (`D3DFMT_X8R8G8B8`).
const FORMAT_FP16_ARGB: u32 = 0x71;
const FORMAT_DISPLAY: u32 = 0x16;
/// FourCC `'ATOC'` (alpha to coverage).
const FORMAT_ALPHA_TO_COVERAGE: u32 = 0x434f_5441;
/// The `HRESULT` the code uses for "not available" (`0x88760866`).
const HRESULT_NOT_AVAILABLE: i32 = 0x8876_0866_u32 as i32;
/// Size of the `RendererInfo.txt` path buffer, and the capacity passed to
/// `sprintf` for it.
const PATH_BUFFER_SIZE: u32 = 0x10c;
const PATH_BUFFER_CAPACITY: u32 = 0x104;
/// `GetSystemMetrics` indices: `SM_CMONITORS`, `SM_CXSCREEN`, `SM_CYSCREEN`.
const SM_CMONITORS: u32 = 0x50;
const SM_CXSCREEN: u32 = 0;
const SM_CYSCREEN: u32 = 1;
/// `GetClassLongA` index `-8` and `GetWindowLongA` index `-16`.
const CLASS_LONG_INDEX: i32 = -8;
const WINDOW_STYLE_INDEX: i32 = -0x10;
/// Style of the render window (`0x50000000`).
const RENDER_WINDOW_STYLE: u32 = 0x5000_0000;
/// Flags (`0x40`) of the `SetWindowPos` calls.
const SET_WINDOW_POS_FLAGS: u32 = 0x40;

// ---- Settings ("name:section" as the game registers them) -----------------

/// `"iNumHWThreads:General"`.
const I_NUM_HW_THREADS: u32 = 0x011c_3ea4;
/// `"bMTRendering:Display"`.
const B_MT_RENDERING: u32 = 0x011c_710c;
/// `"fEyeEnvMapLOD1:Display"`.
const F_EYE_ENV_MAP_LOD1: u32 = 0x011c_7160;
/// `"fSunlightDimmer:BlurShader"`.
const F_SUNLIGHT_DIMMER: u32 = 0x011c_7170;
/// `"iSize H:Display"`.
const I_SIZE_H: u32 = 0x011c_718c;
/// `"fGamma:Display"`.
const F_GAMMA: u32 = 0x011c_71ac;
/// `"bShadowsOnGrass:Display"`.
const B_SHADOWS_ON_GRASS: u32 = 0x011c_71dc;
/// `"iTexMipMapMinimum:Display"`.
const I_TEX_MIP_MAP_MINIMUM: u32 = 0x011c_7254;
/// `"iWaterMultiSamples:Display"`.
const I_WATER_MULTI_SAMPLES: u32 = 0x011c_7284;
/// `"sD3DDevice:Display"` (a string setting).
const S_D3D_DEVICE: u32 = 0x011c_72c0;
/// `"fDecalLOD1:Display"`.
const F_DECAL_LOD1: u32 = 0x011c_72cc;
/// `"iActorShadowCountInt:Display"`.
const I_ACTOR_SHADOW_COUNT_INT: u32 = 0x011c_72d8;
/// `"iActorShadowCountExt:Display"`.
const I_ACTOR_SHADOW_COUNT_EXT: u32 = 0x011c_72e4;
/// `"fEyeEnvMapLOD2:Display"`.
const F_EYE_ENV_MAP_LOD2: u32 = 0x011c_72f0;
/// `"fSkinnedDecalLOD1:Display"`.
const F_SKINNED_DECAL_LOD1: u32 = 0x011c_72fc;
/// `"b30GrassVS:Grass"`.
const B_30_GRASS_VS: u32 = 0x011c_7308;
/// `"fSkinnedDecalLOD2:Display"`.
const F_SKINNED_DECAL_LOD2: u32 = 0x011c_7344;
/// `"fShadowFadeTime:Display"`.
const F_SHADOW_FADE_TIME: u32 = 0x011c_735c;
/// `"fEnvMapLOD1:Display"`.
const F_ENV_MAP_LOD1: u32 = 0x011c_7374;
/// `"bAllow20HairShader:Display"`.
const B_ALLOW_20_HAIR_SHADER: u32 = 0x011c_73a4;
/// The renderer's smart pointer.
const RENDERER_POINTER: u32 = 0x011c_73b4;
/// `"fInterfaceTintB:Interface"`.
const F_INTERFACE_TINT_B: u32 = 0x011c_73d0;
/// `"iSize W:Display"`.
const I_SIZE_W: u32 = 0x011c_73dc;
/// `"fEnvMapLOD2:Display"`.
const F_ENV_MAP_LOD2: u32 = 0x011c_73e8;
/// `"iMultiSample:Display"`.
const I_MULTI_SAMPLE: u32 = 0x011c_73f4;
/// `"fShadowLODRange:Display"`.
const F_SHADOW_LOD_RANGE: u32 = 0x011c_7400;
/// `"bAllowScreenShot:Display"`.
const B_ALLOW_SCREEN_SHOT: u32 = 0x011c_7418;
/// `"fDecalLOD2:Display"`.
const F_DECAL_LOD2: u32 = 0x011c_7428;
/// `"fLODNoiseMipBias:Display"`.
const F_LOD_NOISE_MIP_BIAS: u32 = 0x011c_7464;
/// `"bUseResolvableDepth:Display"`.
const B_USE_RESOLVABLE_DEPTH: u32 = 0x011c_747c;
/// `"fSunlightDimmer:BlurShaderHDR"`.
const F_SUNLIGHT_DIMMER_HDR: u32 = 0x011c_7488;
/// `"bForce1XShaders:Display"`.
const B_FORCE_1X_SHADERS: u32 = 0x011c_74e0;
/// `"bUseRefractionShader:Display"`.
const B_USE_REFRACTION_SHADER: u32 = 0x011c_7504;
/// `"fGrassDimmer:BlurShaderHDR"`.
const F_GRASS_DIMMER: u32 = 0x011c_7510;
/// `"iShadowMapResolution:Display"`.
const I_SHADOW_MAP_RESOLUTION: u32 = 0x011c_7520;
/// `"iShadowMode:Display"`.
const I_SHADOW_MODE: u32 = 0x011c_752c;
/// `"bForcePow2Textures:Display"`.
const B_FORCE_POW2_TEXTURES: u32 = 0x011c_7538;
/// `"fShadowLODStartFade:Display"`.
const F_SHADOW_LOD_START_FADE: u32 = 0x011c_7568;
/// `"fTreeDimmer:BlurShaderHDR"`.
const F_TREE_DIMMER: u32 = 0x011c_7574;
/// `"fSpecularLODStartFade:Display"`.
const F_SPECULAR_LOD_START_FADE: u32 = 0x011c_7598;
/// `"bUseFakeFullScreenMotionBlur:Display"`.
const B_USE_FAKE_FULL_SCREEN_MOTION_BLUR: u32 = 0x011c_75b0;
/// `"iLocation X:Display"`.
const I_LOCATION_X: u32 = 0x011c_75d4;
/// `"fLandLOFadeSeconds:Display"`.
const F_LAND_LO_FADE_SECONDS: u32 = 0x011c_75e0;
/// `"fInterfaceTintR:Interface"`.
const F_INTERFACE_TINT_R: u32 = 0x011c_75f8;
/// `"bCreateShaderPackage:General"`.
const B_CREATE_SHADER_PACKAGE: u32 = 0x011c_7610;
/// `"iPresentInterval:Display"`.
const I_PRESENT_INTERVAL: u32 = 0x011c_7628;
/// `"fSpecularLODRange:Display"`.
const F_SPECULAR_LOD_RANGE: u32 = 0x011c_7634;
/// `"iLocation Y:Display"`.
const I_LOCATION_Y: u32 = 0x011c_7654;
/// `"iWaterReflectHeight:Water"`.
const I_WATER_REFLECT_HEIGHT: u32 = 0x011c_7680;
/// `"fLightLODRange:Display"`.
const F_LIGHT_LOD_RANGE: u32 = 0x011c_76b4;
/// `"bDoHighDynamicRange:BlurShaderHDR"`.
const B_DO_HIGH_DYNAMIC_RANGE: u32 = 0x011c_76c0;
/// `"iShadowFilter:Display"`.
const I_SHADOW_FILTER: u32 = 0x011c_76cc;
/// `"bEnableEyefinity:Display"`.
const B_ENABLE_EYEFINITY: u32 = 0x011c_771c;
/// `"fLightLODStartFade:Display"`.
const F_LIGHT_LOD_START_FADE: u32 = 0x011c_7740;
/// `"bUseBlurShader:BlurShader"`.
const B_USE_BLUR_SHADER: u32 = 0x011c_7768;
/// `"bLODNoiseAniso:Display"`.
const B_LOD_NOISE_ANISO: u32 = 0x011c_7774;
/// `"iWaterReflectWidth:Water"`.
const I_WATER_REFLECT_WIDTH: u32 = 0x011c_7784;
/// `"bTransparencyMultisampling:Display"`.
const B_TRANSPARENCY_MULTISAMPLING: u32 = 0x011c_7790;
/// `"iTexMipMapSkip:Display"`.
const I_TEX_MIP_MAP_SKIP: u32 = 0x011c_779c;
/// `"bFull Screen:Display"`.
const B_FULL_SCREEN: u32 = 0x011c_77b4;
/// `"fInterfaceTintG:Interface"`.
const F_INTERFACE_TINT_G: u32 = 0x011c_77cc;
/// `"bUseWaterDisplacements:Water"`.
const B_USE_WATER_DISPLACEMENTS: u32 = 0x011c_7ac4;
/// `"bUseWaterShader:Water"`.
const B_USE_WATER_SHADER: u32 = 0x011c_7b20;
/// `"bUseWaterHiRes:Water"`.
const B_USE_WATER_HI_RES: u32 = 0x011c_7b48;
/// `"bUseWaterReflections:Water"`.
const B_USE_WATER_REFLECTIONS: u32 = 0x011c_7b6c;

// ---- Renderer globals -----------------------------------------------------

/// The window `Renderer::Init` was given (its first parameter) and the
/// module instance (second parameter).
const PARENT_WINDOW: u32 = 0x011c_6fc0;
const MODULE_INSTANCE: u32 = 0x011c_6fc4;
/// The window the renderer draws to (the parent itself when full screen).
const RENDER_WINDOW: u32 = 0x011c_6fbc;
/// The window class name pointer used for the render window.
const WINDOW_CLASS_NAME: u32 = 0x011a_2fe8;
/// Copy of `iPresentInterval`.
const PRESENT_INTERVAL: u32 = 0x011c_6fb0;
/// Window and back buffer width and height.
const RENDER_WIDTH: u32 = 0x0118_947c;
const RENDER_HEIGHT: u32 = 0x0118_9480;
/// Display flags (bit 2 set when running full screen).
const DISPLAY_FLAGS: u32 = 0x0118_9478;
/// The multisample type chosen (0, 1, 2, 4 or 8).
const MULTISAMPLE_TYPE: u32 = 0x011c_70cc;
/// Set when the render window is not 4:3.
const NOT_FOUR_BY_THREE: u32 = 0x011c_70eb;
/// Byte tested before the object at `renderer + 0x288` is adjusted at the
/// end of the renderer set-up.
const RENDER_TARGET_ADJUST_FLAG: u32 = 0x011c_6fba;
/// Device capability flags written by `Renderer::Init`.
const DYNAMIC_TEXTURES: u32 = 0x011c_6fb9;
const FP16_BLENDING: u32 = 0x011c_70ea;
const FP16_FILTERING: u32 = 0x011f_941f;
const ANISOTROPIC_MIN_FILTER: u32 = 0x011f_9420;
const TRANSPARENCY_MULTISAMPLING_ACTIVE: u32 = 0x011f_9421;
const BLOOM_LIGHTING: u32 = 0x011f_9422;
const HIGH_DYNAMIC_RANGE: u32 = 0x011f_941e;
const NON_POW2_TEXTURES: u32 = 0x011f_9183;
const SHADER_30_SUPPORT: u32 = 0x011f_94a4;
const SHADER_30_LIGHTING: u32 = 0x011f_94a6;
const HAIR_SHADER_20: u32 = 0x011f_91a3;
/// Multi-GPU (SLI / CrossFire) flag, and the flag it clears.
const MULTI_GPU: u32 = 0x011f_9440;
const MULTI_GPU_CLEARED_FLAG: u32 = 0x011f_9181;
/// The 15 formats probed in `Renderer::Init`, one byte each.
const FORMAT_SUPPORT_TABLE: u32 = 0x011f_9194;
/// Result of the post-pixel-shader-blending query of `D3DFMT_X8R8G8B8`.
const POST_PIXEL_BLEND_X8R8G8B8: u32 = 0x011a_d832;
/// Flag byte at `011c70ec` and its copy; the offscreen rectangle it enables.
const OFFSCREEN_ENABLED: u32 = 0x011c_70ec;
const OFFSCREEN_ENABLED_COPY: u32 = 0x011f_9426;
const OFFSCREEN_RECT: u32 = 0x011a_d840;
const OFFSCREEN_WIDTH: u32 = 0x011f_9430;
const OFFSCREEN_HEIGHT: u32 = 0x011f_9434;
/// Copies of the display settings (see `Renderer::Init`).
const WATER_MULTI_SAMPLES: u32 = 0x011a_d810;
const WATER_REFLECT_WIDTH: u32 = 0x011a_d814;
const WATER_REFLECT_HEIGHT: u32 = 0x011a_d818;
const TEX_MIP_MAP_SKIP: u32 = 0x0126_efc4;
const TEX_MIP_MAP_MINIMUM: u32 = 0x0126_efc8;
const RESOLVABLE_DEPTH: u32 = 0x011f_94a8;
const FAKE_MOTION_BLUR: u32 = 0x011f_94a9;
const SHADOW_MAP_RESOLUTION: u32 = 0x011a_d830;
const SUNLIGHT_DIMMER: u32 = 0x011f_9190;
const TREE_DIMMER: u32 = 0x011f_918c;
const GRASS_DIMMER: u32 = 0x011f_9188;
const LIGHT_LOD_START: u32 = 0x011f_9444;
const LIGHT_LOD_END: u32 = 0x011f_9448;
const SHADOW_LOD_START: u32 = 0x011f_944c;
const SHADOW_LOD_END: u32 = 0x011f_9450;
const SPECULAR_LOD_START: u32 = 0x011f_9454;
const SPECULAR_LOD_END: u32 = 0x011f_9458;
const ENV_MAP_LOD1: u32 = 0x011f_945c;
const ENV_MAP_LOD2: u32 = 0x011f_9460;
const EYE_ENV_MAP_LOD1: u32 = 0x011f_9464;
const EYE_ENV_MAP_LOD2: u32 = 0x011f_9468;
const DECAL_LOD1: u32 = 0x011f_946c;
const DECAL_LOD2: u32 = 0x011f_9470;
const SKINNED_DECAL_LOD1: u32 = 0x011f_9474;
const SKINNED_DECAL_LOD2: u32 = 0x011f_9478;
const CREATE_SHADER_PACKAGE: u32 = 0x011f_9488;
const SHADOW_FADE_TIME: u32 = 0x011a_d834;
const MT_RENDERING: u32 = 0x011f_94b4;
const LOD_NOISE_ANISO: u32 = 0x011f_9425;
const LOD_NOISE_MIP_BIAS: u32 = 0x011f_9428;
const LAND_LO_FADE_SECONDS: u32 = 0x011a_d838;
const SHADOW_MODE: u32 = 0x011f_91b0;
const MULTISAMPLE_COPY: u32 = 0x011f_9490;
const INTERFACE_TINT: u32 = 0x011f_961c;
const GRASS_VS_30: u32 = 0x011f_948a;
/// Byte cleared by `Renderer::Init` (its readers are not in this batch).
const CLEARED_FLAG_9489: u32 = 0x011f_9489;
// Device capability words read by `Renderer::Init` (offsets into the object
// `004dc120` returns; they coincide with fields of `D3DCAPS9`, which is not
// asserted here).
const CAPS_DYNAMIC_TEXTURE_BITS: u32 = 0x0c;
const CAPS_TEXTURE_BITS: u32 = 0x3c;
const CAPS_FILTER_BITS: u32 = 0x40;
const CAPS_VERTEX_SHADER_VERSION: u32 = 0xc4;
const CAPS_PIXEL_SHADER_VERSION: u32 = 0xcc;
const CAPS_MAX_PS_INSTRUCTIONS_LIMIT: u32 = 0x110;
const CAPS_MAX_PS_INSTRUCTIONS: u32 = 0x118;

// ---- Setting helpers --------------------------------------------------------

/// `*(int*)` of the pointer `0043d4d0(setting)` returns.
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let pointer = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(pointer)
}

/// `*(bool byte*)` of the pointer `00408d60(setting)` returns.
fn setting_flag(e: &mut Engine, setting: u32) -> u8 {
    let pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(pointer)
}

/// `*(float*)` of the pointer `00403e20(setting)` returns.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_quiet(e.mem.f32(pointer))
}

/// The `int` value getter (`004503f0`).
fn setting_value(e: &mut Engine, setting: u32) -> i32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(e, crate::word_as(setting))
    )
    .into_ret()
    .i32()
}

/// The `bool` value getter (`00454af0`).
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(setting))
    )
    .into_ret()
    .bool()
}

/// `"yes"` or `"no"` as `RendererInfo.txt` prints a flag.
fn yes_no(flag: bool) -> u32 {
    if flag {
        YES
    } else {
        NO
    }
}

/// A `float` global copied from a `float` setting.
fn copy_float_setting(e: &mut Engine, destination: u32, setting: u32) {
    let value = setting_float(e, setting);
    e.set_global(destination, value);
}

/// `fprintf(file, format, value)`.
fn report(e: &mut Engine, file: u32, format: u32, value: u32) {
    e.call(FPRINTF, &args![file, format, value]);
}

/// Formats the `RendererInfo.txt` path into `buffer` and opens it.
fn open_info_file(e: &mut Engine, buffer: u32, mode: u32) -> u32 {
    let directory = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c110,
        crate::cell_refs::fields::renderer_return_constant_1(e)
    );
    e.call(
        SPRINTF,
        &args![buffer, PATH_BUFFER_CAPACITY, INFO_FILE_FORMAT, directory],
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_9a47,
        crate::crt::stdio::fopen(e, crate::word_as(buffer), crate::word_as(mode))
    )
    .addr()
}

/// Four words read back from the `float` quadruple `00414430` built.
fn read_float4(e: &Engine, base: u32) -> [u32; 4] {
    [
        e.mem.u32(base),
        e.mem.u32(base + 4),
        e.mem.u32(base + 8),
        e.mem.u32(base + 12),
    ]
}

/// Whether `Direct3D::CheckDeviceFormat(adapter 0, HAL, X8R8G8B8, usage,
/// resource type, format)` succeeds, as the code asks it: `smart pointer
/// get` first (its result is unused), then the object of `004dc040`.
fn check_device_format(e: &mut Engine, usage: u32, resource_type: u32, format: u32) -> i32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, RENDERER_POINTER)
    );
    let direct3d = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c040,
        crate::cell_refs::fields::renderer_read_direct3d_object(e)
    );
    e.vcall(
        direct3d,
        0x28,
        &args![0u32, 1u32, FORMAT_DISPLAY, usage, resource_type, format],
    )
    .i32()
}

// Typed from 004da570
/// Whether the display adapter is another one than last time. Writes the setting anew when it is not.
pub fn fn_004da570(e: &mut Engine) -> bool {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_ce30,
        crate::cell_refs::methods::renderer_initialize_globals(e)
    )
    .into_ret()
    .u32()
        != 0
    {
        let adapter = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_cdb0,
            crate::cell_refs::operations::renderer_query_adapter_list_pointer(
                e,
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if adapter != 0 {
            let name: Ptr = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_a650,
                crate::cell_refs::fields::renderer_member_address_at_204(
                    e,
                    crate::word_as(Ptr::<()>::new(adapter))
                )
            )
            .into_ret()
            .ptr();
            // The result is unused by the original (kept in a local).
            typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, adapter)
            );
            let current = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(S_D3D_DEVICE))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_68e4,
                crate::crt::string::stricmp(e, crate::word_as(current), crate::word_as(name))
            )
            .into_ret()
            .i32()
                != 0
            {
                return true;
            }
        }
    }
    e.with_stack(0x110, |e, text| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(text),
                crate::word_as(DEVICE_NAME_DELIMITER)
            )
        );
        let current = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(S_D3D_DEVICE))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6380,
            crate::crt::text::strcat(e, crate::word_as(text), crate::word_as(current))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6380,
            crate::crt::text::strcat(
                e,
                crate::word_as(text),
                crate::word_as(DEVICE_NAME_DELIMITER)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_0190,
            crate::scripts::lifecycle::tesscriptfunctions_query_message_set_text(
                e,
                crate::word_as(S_D3D_DEVICE),
                crate::word_as(text)
            )
        );
    });
    false
}

// Typed from 004da670
/// `Renderer::Init` (Xbox PDB): creates the render window and the Gamebryo
/// renderer for `window` / `instance`, probes the device and fills the
/// renderer's globals from the settings. Returns the renderer (the smart
/// pointer's content), or null after a failure (the reason is left in the
/// error text by `004dc330`).
///
/// The scope guard (`00404eb0`, tag 4, line `0x179`) wraps
/// the whole body; its destructor runs on every return path.
pub fn renderer_init(e: &mut Engine, window: u32, instance: u32) -> Ptr {
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(SCOPE_GUARD_TAG),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(INIT_GUARD_LINE)
            )
        );
        let renderer = e.with_stack(PATH_BUFFER_SIZE, |e, path| {
            renderer_init_body(e, window, instance, path.addr())
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        Ptr::new(renderer)
    })
}

/// Places and sizes the window as `Renderer::Init` and `004dc360` do:
/// `AdjustWindowRect` for the client size `(right, bottom)` with the style
/// of `window` and the menu flag of the render window's class, then
/// `SetWindowPos` at (`iLocation X`, `iLocation Y`).
fn place_window(e: &mut Engine, right: i32, bottom: i32) {
    e.with_stack(16, |e, rect| {
        e.mem.set_i32(rect.addr(), 0);
        e.mem.set_i32(rect.addr() + 4, 0);
        e.mem.set_i32(rect.addr() + 8, right);
        e.mem.set_i32(rect.addr() + 12, bottom);
        let render_window = e.global::<u32>(RENDER_WINDOW);
        let menu = e
            .call(
                IMPORT_GET_CLASS_LONG,
                &args![render_window, CLASS_LONG_INDEX],
            )
            .u32();
        let window = e.global::<u32>(PARENT_WINDOW);
        let style = e
            .call(IMPORT_GET_WINDOW_LONG, &args![window, WINDOW_STYLE_INDEX])
            .u32();
        e.call(IMPORT_ADJUST_WINDOW_RECT, &args![rect, style, menu]);
        let left = e.mem.i32(rect.addr());
        let top = e.mem.i32(rect.addr() + 4);
        let right = e.mem.i32(rect.addr() + 8);
        let bottom = e.mem.i32(rect.addr() + 12);
        let width = right.wrapping_sub(left);
        let height = bottom.wrapping_sub(top);
        let y = setting_value(e, I_LOCATION_Y);
        let x = setting_value(e, I_LOCATION_X);
        let window = e.global::<u32>(PARENT_WINDOW);
        e.call(
            IMPORT_SET_WINDOW_POS,
            &args![window, 0u32, x, y, width, height, SET_WINDOW_POS_FLAGS],
        );
    });
}

/// The multi-GPU probe for the vendor with selector 1 (`004dc0b0() == 1`):
/// asks the vendor library for the adapters, the names and the device state
/// and sets the multi-GPU flag when it reports more than one.
///
/// The library thunks (`009fea2a` .. `009febd8`) are named by address only;
/// what they call is not confirmed from the exe.
fn probe_multi_gpu_first_vendor(e: &mut Engine) {
    const ARRAY: u32 = 0x90;
    const NAMES_A: u32 = 0x290;
    const NAMES_B: u32 = 0x394;
    const COUNT_A: u32 = 0x498;
    const COUNT_B: u32 = 0x49c;
    const DEVICE_INFO: u32 = 0x4a0;
    e.with_stack(0x4c0, |e, block| {
        let at = |offset: u32| block.addr() + offset;
        typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ea2a,
            crate::dispatch::object_callbacks::initialize_globals(e)
        );
        // The first 0x8c bytes: a size word, then 0x88 zero bytes.
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(at(4)),
                crate::word_as(0u32),
                crate::word_as(0x88u32)
            )
        );
        e.mem.set_u32(at(0), 0x1008c);
        let mut status = typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ead0,
            crate::dispatch::object_callbacks::query_pointer_cell(
                e,
                crate::word_as(0u32),
                crate::word_as(at(0))
            )
        )
        .into_ret()
        .u32();
        if status != 0 {
            return;
        }
        let mut index = 0u32;
        while status == 0 && index < 0x80 {
            status = typed_call!(
                crate::dispatch::FAMILY,
                0x009f_ead6,
                crate::dispatch::object_callbacks::query_pointer_cell_2(
                    e,
                    crate::word_as(index),
                    crate::word_as(at(ARRAY + 4 * index))
                )
            )
            .into_ret()
            .u32();
            index += 1;
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x009f_eae8,
            crate::dispatch::object_callbacks::query_pointer_cell_4(
                e,
                crate::word_as(at(NAMES_A)),
                crate::word_as(at(COUNT_A))
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            return;
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x009f_eae2,
            crate::dispatch::object_callbacks::query_pointer_cell_3(
                e,
                crate::word_as(at(NAMES_B)),
                crate::word_as(at(COUNT_B))
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            return;
        }
        e.mem.set_u32(at(DEVICE_INFO), 0x1001c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        let device = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c040,
            crate::cell_refs::fields::renderer_read_direct3d_object(e)
        );
        let status = typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ebd8,
            crate::dispatch::object_callbacks::query_library_cell(
                e,
                crate::word_as(device),
                crate::word_as(at(DEVICE_INFO))
            )
        )
        .into_ret()
        .u32();
        let count_a = e.mem.u32(at(COUNT_A));
        let count_b = e.mem.u32(at(COUNT_B));
        let multi_gpu = if status == 0 {
            count_b > 0
        } else {
            count_a < count_b
        };
        if multi_gpu {
            e.set_global(MULTI_GPU, 1u8);
            e.set_global(MULTI_GPU_CLEARED_FLAG, 0u8);
        }
    });
}

/// The multi-GPU probe for the vendor with selector 2: loads `ATIMGPUD.dll`
/// and asks `AtiQueryMgpuCount` for the adapter count.
fn probe_multi_gpu_second_vendor(e: &mut Engine) {
    let library = e.call(IMPORT_LOAD_LIBRARY, &args![ATI_LIBRARY]).u32();
    if library == 0 {
        return;
    }
    let query = e
        .call(IMPORT_GET_PROC_ADDRESS, &args![library, ATI_QUERY_COUNT])
        .u32();
    if query != 0 && e.call(query, &args![]).i32() > 1 {
        e.set_global(MULTI_GPU, 1u8);
        e.set_global(MULTI_GPU_CLEARED_FLAG, 0u8);
    }
    e.call(IMPORT_FREE_LIBRARY, &args![library]);
}

/// The `fprintf` lines of the "Renderer Device Information" block of
/// `RendererInfo.txt`, in the game's order. The file stays open for the
/// caller to close.
fn write_device_report(
    e: &mut Engine,
    file: u32,
    names: (u32, u32),
    shader_level: u32,
    caps: u32,
    max_ps_instructions: u16,
    non_pow2: bool,
) {
    e.call(FPRINTF, &args![file, 0x0102_1450u32, names.0, names.1]);
    report(e, file, 0x0102_1434, shader_level);
    let pixel_version = e.mem.u32(caps + CAPS_PIXEL_SHADER_VERSION) & 0xffff;
    report(e, file, 0x0102_1418, pixel_version);
    let vertex_version = e.mem.u32(caps + CAPS_VERTEX_SHADER_VERSION) & 0xffff;
    report(e, file, 0x0102_13fc, vertex_version);
    let target = typed_call!(
        crate::shader::FAMILY,
        0x00b4_f3e0,
        crate::shader::manager::vertex_profile(e)
    )
    .into_ret()
    .u32();
    report(e, file, 0x0102_13e0, target);
    let target = typed_call!(
        crate::shader::FAMILY,
        0x00b4_f380,
        crate::shader::manager::pixel_profile(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    report(e, file, 0x0102_13c4, target);
    let target = typed_call!(
        crate::shader::FAMILY,
        0x00b4_f380,
        crate::shader::manager::pixel_profile(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    report(e, file, 0x0102_13a8, target);
    report(e, file, 0x0102_138c, max_ps_instructions as u32);
    let value = e.global::<u8>(SHADER_30_SUPPORT) != 0;
    report(e, file, 0x0102_1368, yes_no(value));
    let value = e.global::<u8>(SHADER_30_LIGHTING) != 0;
    report(e, file, 0x0102_134c, yes_no(value));
    report(e, file, 0x0102_1330, yes_no(non_pow2));
    let value = e.global::<u8>(FP16_BLENDING) != 0;
    report(e, file, 0x0102_1314, yes_no(value));
    let value = e.global::<u8>(FP16_FILTERING) != 0;
    report(e, file, 0x0102_12f8, yes_no(value));
    let value = e.global::<u8>(HIGH_DYNAMIC_RANGE) != 0;
    report(e, file, 0x0102_12dc, yes_no(value));
    let value = e.global::<u8>(BLOOM_LIGHTING) != 0;
    report(e, file, 0x0102_12c0, yes_no(value));
    let value = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0a0,
        crate::cell_refs::fields::renderer_read_refraction(e)
    ) != 0;
    report(e, file, 0x0102_12a4, yes_no(value));
    let value = e.global::<u8>(HAIR_SHADER_20) != 0;
    report(e, file, 0x0102_1284, yes_no(value));
    let value = e.global::<u8>(MULTI_GPU) != 0;
    report(e, file, 0x0102_1268, yes_no(value));
    for (format, setting) in [
        (0x0102_124cu32, B_USE_WATER_SHADER),
        (0x0102_1230, B_USE_WATER_REFLECTIONS),
        (0x0102_1214, B_USE_WATER_DISPLACEMENTS),
        (0x0102_11f8, B_USE_WATER_HI_RES),
    ] {
        let value = setting_bool(e, setting);
        report(e, file, format, yes_no(value));
    }
    let multisample = e.global::<u32>(MULTISAMPLE_TYPE);
    report(e, file, 0x0102_11dc, multisample);
    let value = e.global::<u8>(TRANSPARENCY_MULTISAMPLING_ACTIVE) != 0;
    report(e, file, 0x0102_11c0, yes_no(value));
    let package = typed_call!(
        crate::shader::FAMILY,
        0x00b7_faf0,
        crate::shader::package::index(e)
    )
    .into_ret()
    .u32();
    report(e, file, 0x0102_11a4, package);
    let threads = setting_int(e, I_NUM_HW_THREADS);
    report(e, file, 0x0102_1188, threads as u32);
}

/// The body of `Renderer::Init` inside the scope guard; `path` is the
/// 0x10c-byte buffer for the `RendererInfo.txt` path.
fn renderer_init_body(e: &mut Engine, window: u32, instance: u32, path: u32) -> u32 {
    e.set_global(PARENT_WINDOW, window);
    e.set_global(MODULE_INSTANCE, instance);

    // RendererInfo.txt is created empty.
    let file = open_info_file(e, path, MODE_WRITE);
    if file != 0 {
        e.call(FCLOSE, &args![file]);
    }

    let present_interval = setting_int(e, I_PRESENT_INTERVAL);
    e.set_global(PRESENT_INTERVAL, present_interval);
    let width = setting_value(e, I_SIZE_W);
    e.set_global(RENDER_WIDTH, width);
    let height = setting_value(e, I_SIZE_H);
    e.set_global(RENDER_HEIGHT, height);
    if setting_bool(e, B_ENABLE_EYEFINITY) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e100,
            crate::cell_refs::cell_renderer::fn_004de100(e)
        );
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_e070,
        crate::cell_refs::fields::renderer_read_eyefinity_flag(e)
    )
    .into_ret()
    .bool()
    {
        let width = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e0c0,
            crate::cell_refs::methods::renderer_read_global_eyefinity_total_width(e)
        )
        .into_ret()
        .f32();
        e.set_global(
            RENDER_WIDTH,
            crate::pathing::low_word(fistp_chop64(f64::from(width))),
        );
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e0d0,
            crate::cell_refs::methods::renderer_read_global_eyefinity_total_height(e)
        )
        .into_ret()
        .f32();
        e.set_global(
            RENDER_HEIGHT,
            crate::pathing::low_word(fistp_chop64(f64::from(height))),
        );
        let samples = if setting_int(e, I_MULTI_SAMPLE) < 2 {
            setting_int(e, I_MULTI_SAMPLE)
        } else {
            2
        };
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(I_MULTI_SAMPLE),
                crate::word_as(samples)
            )
        );
    }

    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c710,
        crate::cell_refs::cell_renderer::fn_004dc710(e, crate::word_as(1u32))
    )
    .into_ret()
    .bool()
    {
        return 0;
    }

    // The render window: the given window itself when full screen, else a
    // child sized for the client area.
    if setting_bool(e, B_FULL_SCREEN) {
        let flags = e.global::<u32>(DISPLAY_FLAGS);
        e.set_global(DISPLAY_FLAGS, flags | 4);
        let window = e.global::<u32>(PARENT_WINDOW);
        e.set_global(RENDER_WINDOW, window);
    } else {
        let module = e.global::<u32>(MODULE_INSTANCE);
        let parent = e.global::<u32>(PARENT_WINDOW);
        let height = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        );
        let width = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        );
        let class_name = e.global::<u32>(WINDOW_CLASS_NAME);
        let created = e
            .call(
                IMPORT_CREATE_WINDOW_EX,
                &args![
                    0u32,
                    class_name,
                    0u32,
                    RENDER_WINDOW_STYLE,
                    0u32,
                    0u32,
                    width,
                    height,
                    parent,
                    0u32,
                    module,
                    0u32
                ],
            )
            .u32();
        e.set_global(RENDER_WINDOW, created);
        let right = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        );
        let bottom = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        );
        place_window(e, right, bottom);
    }

    e.set_global(MULTISAMPLE_TYPE, 0u32);
    if setting_flag(e, B_ALLOW_SCREEN_SHOT) != 0 && e.global::<u32>(MULTISAMPLE_TYPE) == 0 {
        e.set_global(MULTISAMPLE_TYPE, 1u32);
    }

    // `true` when the window is full screen on a multi-monitor desktop and
    // the primary screen differs in size from the requested one.
    let mut size_differs = false;
    if setting_bool(e, B_FULL_SCREEN)
        && e.call(IMPORT_GET_SYSTEM_METRICS, &args![SM_CMONITORS])
            .i32()
            > 1
    {
        let screen_height = e.call(IMPORT_GET_SYSTEM_METRICS, &args![SM_CYSCREEN]).i32();
        let screen_width = e.call(IMPORT_GET_SYSTEM_METRICS, &args![SM_CXSCREEN]).i32();
        // (The game tests the height first, then the width.)
        size_differs = screen_height
            != engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            )
            || screen_width
                != engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c1f0,
                    crate::cell_refs::fields::renderer_read_render_width(e)
                );
    }

    // The renderer is created from fifteen words, all of them getters of
    // this unit (the game pushes them in this order, so the call receives
    // them reversed).
    let word_1 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c260,
        crate::cell_refs::fields::renderer_read_renderer_arg_4(e)
    );
    let word_2 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c250,
        crate::cell_refs::fields::renderer_read_renderer_arg_3(e)
    );
    let word_3 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c290,
        crate::cell_refs::fields::renderer_read_multisample_type(e)
    );
    let word_4 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c240,
        crate::cell_refs::fields::renderer_read_renderer_arg_2(e)
    );
    let word_5 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c2a0,
        crate::cell_refs::fields::renderer_read_present_interval(e)
    );
    let word_6 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c280,
        crate::cell_refs::fields::renderer_read_renderer_arg_6(e)
    );
    let word_7 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c270,
        crate::cell_refs::fields::renderer_read_renderer_arg_5(e)
    );
    let word_8 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c230,
        crate::cell_refs::fields::renderer_read_renderer_arg_1(e)
    );
    let word_9 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c210,
        crate::cell_refs::components::renderer_query_i_adapter(e)
    );
    let word_10 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1e0,
        crate::cell_refs::fields::renderer_read_render_window(e)
    );
    let word_11 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1e0,
        crate::cell_refs::fields::renderer_read_render_window(e)
    );
    let word_12 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c220,
        crate::cell_refs::fields::renderer_read_display_flags(e)
    );
    let word_13 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    );
    let word_14 = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1f0,
        crate::cell_refs::fields::renderer_read_render_width(e)
    );
    let created = e
        .call(
            CREATE_RENDERER,
            &args![
                word_14,
                word_13,
                word_12,
                word_11,
                word_10,
                word_9,
                word_8,
                word_7,
                word_6,
                word_5,
                word_4,
                word_3,
                word_2,
                word_1,
                size_differs as u32
            ],
        )
        .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(RENDERER_POINTER),
            crate::word_as(created)
        )
    );

    // Multisampling: the mode must be supported by the device.
    if setting_int(e, I_MULTI_SAMPLE) > 0 {
        let requested = setting_int(e, I_MULTI_SAMPLE);
        let supported = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_d180,
            crate::cell_refs::reference_lifecycle::renderer_test_windowed_from_setting(
                e,
                crate::word_as(requested),
                crate::word_as(FORMAT_FP16_ARGB)
            )
        )
        .into_ret()
        .bool();
        if !supported && setting_flag(e, B_DO_HIGH_DYNAMIC_RANGE) != 0 {
            // Unsupported: say so in RendererInfo.txt (the file is not
            // closed afterwards, as in the game) and switch it off.
            typed_call!(
                crate::shader::FAMILY,
                0x00b4_f4a0,
                crate::shader::manager::shader_level_string(e)
            );
            let file = open_info_file(e, path, MODE_APPEND);
            if file != 0 {
                let requested = setting_int(e, I_MULTI_SAMPLE);
                report(e, file, MESSAGE_MULTISAMPLE, requested as u32);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_e2d0,
                crate::cell_refs::operations::renderer_query(
                    e,
                    crate::word_as(B_TRANSPARENCY_MULTISAMPLING),
                    crate::word_as(0u32)
                )
            );
            e.set_global(TRANSPARENCY_MULTISAMPLING_ACTIVE, 0u8);
        } else {
            let mode = match setting_value(e, I_MULTI_SAMPLE) {
                2 | 3 => 2,
                4 => 4,
                8 => 8,
                _ => 0,
            };
            e.set_global(MULTISAMPLE_TYPE, mode);
        }
    }

    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, RENDERER_POINTER)
    ) == 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_RENDERER_CREATE))
        );
        return 0;
    }
    let renderer = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, RENDERER_POINTER)
    );
    let table = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c2c0,
        crate::cell_refs::fields::renderer_return_constant_2(e)
    );
    e.vcall(renderer, 0xb0, &args![table]);
    if e.global::<u8>(RENDER_TARGET_ADJUST_FLAG) != 0 {
        let renderer = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, RENDERER_POINTER)
        );
        let object: Ptr = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c020,
            crate::cell_refs::fields::renderer_read_u32_at_288(
                e,
                crate::word_as(Ptr::<()>::new(renderer))
            )
        )
        .into_ret()
        .ptr();
        if !object.is_null() {
            let value = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c2b0,
                crate::cell_refs::components::renderer_query_i_n_patches(e)
            );
            e.vcall(
                object.addr(),
                0x13c,
                &args![x87_step(f64::from(value)).single()],
            );
        }
    }

    // The image converter (a 0xa00-byte object) is installed.
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0xa00u32))
    )
    .into_ret()
    .u32();
    let converter = if memory != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b110,
            crate::nimain::dev_image_converter::construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_6b60,
        crate::nimain::image_converter::set_image_converter(e, crate::word_as(converter))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c050,
        crate::cell_refs::fields::renderer_write_global_u8_2(e, crate::word_as(1u8))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c010,
        crate::cell_refs::fields::renderer_write_global_u8_1(e, crate::word_as(0u8))
    );

    let adapter_index = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c210,
        crate::cell_refs::components::renderer_query_i_adapter(e)
    );
    let adapter = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_cdb0,
        crate::cell_refs::operations::renderer_query_adapter_list_pointer(
            e,
            crate::word_as(adapter_index)
        )
    )
    .into_ret()
    .u32();
    let device_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_a650,
        crate::cell_refs::fields::renderer_member_address_at_204(
            e,
            crate::word_as(Ptr::<()>::new(adapter))
        )
    )
    .addr();
    let driver_name = typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, adapter)
    );
    if adapter == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_ADAPTER_DESC))
        );
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9968,
        crate::dispatch::forward::forward_25(e, crate::word_as(1u32))
    );
    let caps = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c120,
        crate::cell_refs::cell_renderer::fn_004dc120(
            e,
            crate::word_as(Ptr::<()>::new(adapter)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .ptr::<()>()
    .addr();
    if caps == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_DEVICE_CAPS))
        );
        return 0;
    }

    let dynamic_textures = setting_bool(e, B_FULL_SCREEN)
        && e.mem.u32(caps + CAPS_DYNAMIC_TEXTURE_BITS) & 0x20000 != 0;
    e.set_global(DYNAMIC_TEXTURES, dynamic_textures as u8);
    let mut max_ps_instructions = e.mem.u16(caps + CAPS_MAX_PS_INSTRUCTIONS);
    if max_ps_instructions > 0x60 && e.mem.i32(caps + CAPS_MAX_PS_INSTRUCTIONS_LIMIT) < 0x20 {
        max_ps_instructions = 0x60;
    }

    // Capability queries on the Direct3D object.
    let result = check_device_format(e, 0x80000, 3, FORMAT_FP16_ARGB);
    e.set_global(FP16_BLENDING, (result >= 0) as u8);
    let result = check_device_format(e, 0x20000, 3, FORMAT_FP16_ARGB);
    e.set_global(FP16_FILTERING, (result >= 0) as u8);

    let value = setting_int(e, I_WATER_MULTI_SAMPLES);
    e.set_global(WATER_MULTI_SAMPLES, value);
    let value = setting_int(e, I_WATER_REFLECT_WIDTH);
    e.set_global(WATER_REFLECT_WIDTH, value);
    let value = setting_int(e, I_WATER_REFLECT_HEIGHT);
    e.set_global(WATER_REFLECT_HEIGHT, value);

    let filter_caps = e.mem.u32(caps + CAPS_FILTER_BITS);
    e.set_global(ANISOTROPIC_MIN_FILTER, (filter_caps & 0x400 != 0) as u8);
    let texture_caps = e.mem.u32(caps + CAPS_TEXTURE_BITS);
    let non_pow2 = texture_caps & 2 == 0 || texture_caps & 0x100 != 0;
    let non_pow2_allowed = non_pow2 && setting_flag(e, B_FORCE_POW2_TEXTURES) == 0;
    e.set_global(NON_POW2_TEXTURES, non_pow2_allowed as u8);
    let value = setting_int(e, I_TEX_MIP_MAP_SKIP);
    e.set_global(TEX_MIP_MAP_SKIP, value);
    let value = setting_int(e, I_TEX_MIP_MAP_MINIMUM);
    e.set_global(TEX_MIP_MAP_MINIMUM, value);

    let offscreen = e.global::<u8>(OFFSCREEN_ENABLED);
    e.set_global(OFFSCREEN_ENABLED_COPY, offscreen);
    if e.global::<u8>(OFFSCREEN_ENABLED) != 0 {
        // The offscreen rectangle: the fraction of the height not covered
        // by `iSize H`, halved, as a (0, 1, 1 - f, f) quadruple.
        let full_height = f64::from(e.global::<u32>(RENDER_HEIGHT));
        let requested_height = f64::from(setting_int(e, I_SIZE_H));
        let two: f64 = e.global(TWO);
        let height_again = f64::from(e.global::<u32>(RENDER_HEIGHT));
        let fraction = ((x87_step(full_height) - requested_height) / height_again / two).single();
        let remainder = (x87_step(1.0) - f64::from(fraction)).single();
        let rect = e.with_stack(16, |e, out| {
            let result = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(out),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(remainder),
                    crate::word_as(fraction)
                )
            );
            read_float4(e, result)
        });
        for (i, word) in rect.into_iter().enumerate() {
            e.set_global(OFFSCREEN_RECT + 4 * crate::crt::small(i), word);
        }
        let value = setting_int(e, I_SIZE_W);
        e.set_global(OFFSCREEN_WIDTH, value);
        let value = setting_int(e, I_SIZE_H);
        e.set_global(OFFSCREEN_HEIGHT, value);
    }

    let hdr = setting_flag(e, B_DO_HIGH_DYNAMIC_RANGE) != 0 && e.global::<u8>(FP16_BLENDING) != 0;
    e.set_global(HIGH_DYNAMIC_RANGE, hdr as u8);
    let value = setting_flag(e, B_USE_RESOLVABLE_DEPTH);
    e.set_global(RESOLVABLE_DEPTH, value);
    let value = setting_flag(e, B_USE_FAKE_FULL_SCREEN_MOTION_BLUR);
    e.set_global(FAKE_MOTION_BLUR, value);
    let bloom = e.global::<u8>(HIGH_DYNAMIC_RANGE) == 0 && setting_flag(e, B_USE_BLUR_SHADER) != 0;
    e.set_global(BLOOM_LIGHTING, bloom as u8);
    let value = setting_flag(e, B_ALLOW_20_HAIR_SHADER);
    e.set_global(HAIR_SHADER_20, value);

    let force_1x_shaders = setting_flag(e, B_FORCE_1X_SHADERS);
    let word_a = e.global::<u32>(SHADER_MANAGER_WORD_A);
    let word_b = e.global::<u32>(SHADER_MANAGER_WORD_B);
    typed_call!(
        crate::shader::FAMILY,
        0x00b4_f710,
        crate::shader::manager::configure_device(
            e,
            crate::word_as(word_a),
            crate::word_as(word_b),
            crate::word_as(force_1x_shaders as u32),
            crate::word_as(device_name),
            crate::word_as(driver_name),
            crate::word_as(max_ps_instructions as u32)
        )
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c060,
        crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u8))
    )
    .into_ret()
    .i32()
        < 5
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e2d0,
            crate::cell_refs::operations::renderer_query(
                e,
                crate::word_as(B_SHADOWS_ON_GRASS),
                crate::word_as(0u32)
            )
        );
    }
    let resolution = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(I_SHADOW_MAP_RESOLUTION))
    )
    .into_ret()
    .u32();
    let value = e.mem.u16(resolution);
    e.set_global(SHADOW_MAP_RESOLUTION, value);

    // Alpha-to-coverage support depends on the vendor selector.
    // The game asks for it again before each comparison.
    let alpha_to_coverage: i32 = if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0b0,
        crate::cell_refs::fields::renderer_read_vendor(e)
    ) == 1
    {
        check_device_format(e, 0, 1, FORMAT_ALPHA_TO_COVERAGE)
    } else if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0b0,
        crate::cell_refs::fields::renderer_read_vendor(e)
    ) == 2
    {
        0
    } else {
        // Compared with 3 too; both outcomes give this result.
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c0b0,
            crate::cell_refs::fields::renderer_read_vendor(e)
        );
        HRESULT_NOT_AVAILABLE
    };
    let transparency = alpha_to_coverage >= 0
        && setting_flag(e, B_TRANSPARENCY_MULTISAMPLING) != 0
        && setting_int(e, I_MULTI_SAMPLE) > 1;
    e.set_global(TRANSPARENCY_MULTISAMPLING_ACTIVE, transparency as u8);

    let shadow_count_interior = setting_int(e, I_ACTOR_SHADOW_COUNT_INT);
    let shadow_count_exterior = setting_int(e, I_ACTOR_SHADOW_COUNT_EXT);
    let pair = typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(
            e,
            crate::word_as(shadow_count_exterior),
            crate::word_as(shadow_count_interior)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c100,
        crate::cell_refs::fields::renderer_write_actor_shadow_pair_result(e, crate::word_as(pair))
    );

    // Multi-GPU probe.
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0b0,
        crate::cell_refs::fields::renderer_read_vendor(e)
    ) == 2
    {
        probe_multi_gpu_second_vendor(e);
    } else if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0b0,
        crate::cell_refs::fields::renderer_read_vendor(e)
    ) == 1
    {
        probe_multi_gpu_first_vendor(e);
    } else {
        // Compared with 3 too; both arms call the same function.
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c0b0,
            crate::cell_refs::fields::renderer_read_vendor(e)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c310,
            crate::cell_refs::methods::renderer_read_global_multisample_type(e)
        );
    }
    // (The game tests a local that is always true here before the setting.)
    let refraction = setting_flag(e, B_USE_REFRACTION_SHADER) != 0;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c090,
        crate::cell_refs::fields::renderer_write_refraction(e, crate::word_as(refraction as u8))
    );

    let height = f64::from(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    ));
    let width = f64::from(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1f0,
        crate::cell_refs::fields::renderer_read_render_width(e)
    ));
    let four_by_three: f64 = e.global(FOUR_BY_THREE);
    e.set_global(
        NOT_FOUR_BY_THREE,
        ((x87_step(height) / width).value() != four_by_three) as u8,
    );

    // The 15 formats the shaders use, probed one by one.
    const FORMATS: [u32; 15] = [
        0x17, 0x18, 0x19, 0x1a, 0x51, 0x14, 0x15, 0x16, 0x72, 0x71, 0x24, 0x74, 0x32, 0x22, 0x70,
    ];
    for (i, format) in FORMATS.into_iter().enumerate() {
        let result = check_device_format(e, 0, 3, format);
        e.set_global(
            FORMAT_SUPPORT_TABLE + crate::crt::small(i),
            (result >= 0) as u8,
        );
    }
    let result = check_device_format(e, 0x80000, 3, 0x24);
    e.set_global(POST_PIXEL_BLEND_X8R8G8B8, (result >= 0) as u8);

    let gamma = setting_float(e, F_GAMMA);
    typed_call!(crate::cell_refs::FAMILY, 0x004d_c2d0, crate::cell_refs::reference_updates::renderer_initialize_gamma(e, crate::word_as(gamma)); inline);

    // RendererInfo.txt: the device information block.
    let shader_level = typed_call!(
        crate::shader::FAMILY,
        0x00b4_f4a0,
        crate::shader::manager::shader_level_string(e)
    )
    .into_ret()
    .u32();
    let file = open_info_file(e, path, MODE_APPEND);
    if file != 0 {
        write_device_report(
            e,
            file,
            (device_name, driver_name),
            shader_level,
            caps,
            max_ps_instructions,
            non_pow2,
        );
        e.call(FCLOSE, &args![file]);
    }

    // Lighting and level-of-detail distances.
    let sunlight = if setting_flag(e, B_DO_HIGH_DYNAMIC_RANGE) != 0 {
        setting_float(e, F_SUNLIGHT_DIMMER_HDR)
    } else {
        setting_float(e, F_SUNLIGHT_DIMMER)
    };
    e.set_global(SUNLIGHT_DIMMER, sunlight);
    copy_float_setting(e, TREE_DIMMER, F_TREE_DIMMER);
    copy_float_setting(e, GRASS_DIMMER, F_GRASS_DIMMER);
    copy_float_setting(e, LIGHT_LOD_START, F_LIGHT_LOD_START_FADE);
    let start = setting_float(e, F_LIGHT_LOD_START_FADE);
    let range = setting_float(e, F_LIGHT_LOD_RANGE);
    e.set_global(
        LIGHT_LOD_END,
        (x87_step(f64::from(start)) + f64::from(range)).single(),
    );
    copy_float_setting(e, SHADOW_LOD_START, F_SHADOW_LOD_START_FADE);
    let start = setting_float(e, F_SHADOW_LOD_START_FADE);
    let range = setting_float(e, F_SHADOW_LOD_RANGE);
    e.set_global(
        SHADOW_LOD_END,
        (x87_step(f64::from(start)) + f64::from(range)).single(),
    );
    copy_float_setting(e, SPECULAR_LOD_START, F_SPECULAR_LOD_START_FADE);
    let start = setting_float(e, F_SPECULAR_LOD_START_FADE);
    let range = setting_float(e, F_SPECULAR_LOD_RANGE);
    e.set_global(
        SPECULAR_LOD_END,
        (x87_step(f64::from(start)) + f64::from(range)).single(),
    );
    copy_float_setting(e, ENV_MAP_LOD1, F_ENV_MAP_LOD1);
    copy_float_setting(e, ENV_MAP_LOD2, F_ENV_MAP_LOD2);
    copy_float_setting(e, EYE_ENV_MAP_LOD1, F_EYE_ENV_MAP_LOD1);
    copy_float_setting(e, EYE_ENV_MAP_LOD2, F_EYE_ENV_MAP_LOD2);
    copy_float_setting(e, DECAL_LOD1, F_DECAL_LOD1);
    copy_float_setting(e, DECAL_LOD2, F_DECAL_LOD2);
    copy_float_setting(e, SKINNED_DECAL_LOD1, F_SKINNED_DECAL_LOD1);
    copy_float_setting(e, SKINNED_DECAL_LOD2, F_SKINNED_DECAL_LOD2);
    let value = setting_flag(e, B_CREATE_SHADER_PACKAGE);
    e.set_global(CREATE_SHADER_PACKAGE, value);
    copy_float_setting(e, SHADOW_FADE_TIME, F_SHADOW_FADE_TIME);
    e.set_global(CLEARED_FLAG_9489, 0u8);
    let value = setting_flag(e, B_MT_RENDERING);
    e.set_global(MT_RENDERING, value);
    let value = setting_flag(e, B_LOD_NOISE_ANISO);
    e.set_global(LOD_NOISE_ANISO, value);
    copy_float_setting(e, LOD_NOISE_MIP_BIAS, F_LOD_NOISE_MIP_BIAS);
    copy_float_setting(e, LAND_LO_FADE_SECONDS, F_LAND_LO_FADE_SECONDS);

    // `iShadowMode` outside 0..=3 means 3.
    let mode = if setting_int(e, I_SHADOW_MODE) < 0 || setting_int(e, I_SHADOW_MODE) > 3 {
        3
    } else {
        setting_int(e, I_SHADOW_MODE)
    };
    e.set_global(SHADOW_MODE, mode);
    let multisample = e.global::<u32>(MULTISAMPLE_TYPE);
    e.set_global(MULTISAMPLE_COPY, multisample);

    // The interface tint (red, green, blue, 1.0).
    let blue = setting_float(e, F_INTERFACE_TINT_B);
    let green = setting_float(e, F_INTERFACE_TINT_G);
    let red = setting_float(e, F_INTERFACE_TINT_R);
    let tint = e.with_stack(16, |e, out| {
        let result = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(out),
                crate::word_as(red),
                crate::word_as(green),
                crate::word_as(blue),
                crate::word_as(1.0f32)
            )
        );
        read_float4(e, result)
    });
    for (i, word) in tint.into_iter().enumerate() {
        e.set_global(INTERFACE_TINT + 4 * crate::crt::small(i), word);
    }
    let filter = setting_int(e, I_SHADOW_FILTER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0c0,
        crate::cell_refs::methods::renderer_update_shadow_filter_map(e, crate::word_as(filter))
    );
    let value = setting_flag(e, B_30_GRASS_VS);
    e.set_global(GRASS_VS_30, value);

    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, RENDERER_POINTER)
    )
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_a570, fn_004da570() -> bool),
        entry!(0x004d_a670, renderer_init(u32, u32) -> Ptr),
    ]
}
