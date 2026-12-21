//! `NiDX9ShaderDeclaration` (11; `00e76770` and `00e76a80` are already native in `draw::packing`),
//! `NiDX9PersistentSrcTextureRendererData` (7), and `NiTexture` destructor/RTTI (3)
//! (`gamebryo-058`, 21 functions).

use crate::nimain::helpers::{append_viewer_text, ni_new, ni_sized_delete, viewer_class_name};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const TEXTURE_LIST_LOCK: u32 = 0x011f_4580;
const TEXTURE_LIST_HEAD: u32 = 0x011f_4500;
const TEXTURE_LIST_TAIL: u32 = 0x011f_4504;
const TEXTURE_RTTI: u32 = 0x011f_450c;
const TEXTURE_VTABLE: u32 = 0x0109_b944;
const TEXTURE_SIZE: u32 = 0x30;

const DX9_DECLARATION_VTABLE: u32 = 0x010e_e70c;
const D3D_DECLARATION_VTABLE: u32 = 0x010e_e7cc;
const DX9_DECLARATION_SIZE: u32 = 0x38;
const STREAM_RECORD_SIZE: u32 = 0x10;
const ENTRY_RECORD_SIZE: u32 = 0x1c;
const UNUSED_ENTRY_USAGE: u32 = 0xffff_ffff;
const UNUSED_ENTRY_TYPE: u32 = 0x11;

const RENDERER_DATA_VTABLE: u32 = 0x010f_099c;
const RENDERER_DATA_RTTI: u32 = 0x0126_f9f8;
const STREAMABLE_RTTI: u32 = 0x011f_5f04;
const RENDERER_DATA_SIZE: u32 = 0x94;

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const SLOT_DELETE: u32 = 0x00;
const SLOT_SET_ENTRY_EX: u32 = 0x94;
const SLOT_BUILD_DECLARATION: u32 = 0xb4;

fn clear_decl_entry(e: &mut Engine, at: u32) {
    e.mem.set_u32(at.wrapping_add(8), UNUSED_ENTRY_USAGE);
    e.mem.set_u32(at.wrapping_add(0x0c), UNUSED_ENTRY_TYPE);
}

fn mark_decl_modified(e: &mut Engine, base: u32) {
    let built = e.mem.u32(base.wrapping_add(0x30));
    e.mem.set_u8(base.wrapping_add(0x28), 1);
    if built != 0 {
        engine_core::native_draw::release(e, built);
        e.mem.set_u32(base.wrapping_add(0x30), 0);
    }
}

// Typed from 00a5f800
pub fn texture_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![TEXTURE_LIST_LOCK]);
    if e.global::<u32>(TEXTURE_LIST_HEAD) == t {
        let next = e.mem.u32(t.wrapping_add(0x2c));
        e.set_global(TEXTURE_LIST_HEAD, next);
    }
    if e.global::<u32>(TEXTURE_LIST_TAIL) == t {
        let previous = e.mem.u32(t.wrapping_add(0x28));
        e.set_global(TEXTURE_LIST_TAIL, previous);
    }
    let previous = e.mem.u32(t.wrapping_add(0x28));
    if previous != 0 {
        let next = e.mem.u32(t.wrapping_add(0x2c));
        e.mem.set_u32(previous.wrapping_add(0x2c), next);
    }
    let next = e.mem.u32(t.wrapping_add(0x2c));
    if next != 0 {
        let previous = e.mem.u32(t.wrapping_add(0x28));
        e.mem.set_u32(next.wrapping_add(0x28), previous);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![TEXTURE_LIST_LOCK]);
}

// Typed from 00a5fc00
pub fn texture_get_rtti(_e: &mut Engine) -> u32 {
    TEXTURE_RTTI
}

// Typed from 00a60120
pub fn texture_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    let renderer_data = e.mem.u32(t.wrapping_add(0x24));
    e.mem.set_u32(t, TEXTURE_VTABLE);
    if renderer_data != 0 {
        e.vcall(renderer_data, SLOT_DELETE, &args![1u32]);
    }
    typed_call!(super::FAMILY, 0x00a5_f800, texture_destructor(e, this));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c240,
        crate::nimain::object_net::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, t, TEXTURE_SIZE);
    }
    this
}

// Typed from 00e76350
pub fn xenon_decl_set_entry(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    entry: u32,
    kind: u32,
    fourth: u32,
    fifth: u32,
) -> bool {
    let (declaration_type, index) = match kind {
        0..=3 => (kind, 0u32),
        4 => (10, 0),
        5 => (5, 0),
        6..=12 => (5, kind - 5),
        13 => (6, 0),
        14 => (7, 0),
        _ => return false,
    };
    e.vcall(
        this.addr(),
        SLOT_SET_ENTRY_EX,
        &args![
            fifth,
            stream,
            entry,
            kind,
            fourth,
            declaration_type,
            index,
            0u32
        ],
    )
    .bool()
}

// Typed from 00e76450
#[allow(clippy::too_many_arguments)]
pub fn xenon_decl_set_entry_ex(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    entry: u32,
    _unused_3: u32,
    usage: u32,
    kind: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> bool {
    let base = this.addr();
    if entry >= e.mem.u32(base.wrapping_add(0x1c)) || stream >= e.mem.u32(base.wrapping_add(0x20)) {
        return false;
    }
    let streams = e.mem.u32(base.wrapping_add(0x24));
    let entries = e.mem.u32(
        stream
            .wrapping_mul(STREAM_RECORD_SIZE)
            .wrapping_add(streams)
            .wrapping_add(8),
    );
    let at = entries.wrapping_add(entry.wrapping_mul(ENTRY_RECORD_SIZE));
    let same = e.mem.u32(at.wrapping_add(8)) == usage
        && e.mem.u32(at.wrapping_add(0x0c)) == kind
        && e.mem.u32(at.wrapping_add(0x14)) == third
        && e.mem.u32(at.wrapping_add(0x18)) == fourth
        && e.mem.u32(at.wrapping_add(0x10)) == fifth;
    if same {
        return true;
    }
    e.mem.set_u32(at.wrapping_add(8), usage);
    e.mem.set_u32(at.wrapping_add(0x0c), kind);
    e.mem.set_u32(at.wrapping_add(0x14), third);
    e.mem.set_u32(at.wrapping_add(0x18), fourth);
    e.mem.set_u32(at.wrapping_add(0x10), fifth);
    if usage == 1 && kind != 0x10 {
        e.mem.set_u32(at.wrapping_add(0x0c), 2);
    }
    mark_decl_modified(e, base);
    true
}

// Typed from 00e76500
pub fn xenon_decl_remove_entry(e: &mut Engine, this: Ptr, entry: u32, stream: u32) -> bool {
    let base = this.addr();
    if entry >= e.mem.u32(base.wrapping_add(0x1c)) || stream >= e.mem.u32(base.wrapping_add(0x20)) {
        return false;
    }
    let streams = e.mem.u32(base.wrapping_add(0x24));
    let entries = e.mem.u32(
        streams
            .wrapping_add(stream.wrapping_mul(STREAM_RECORD_SIZE))
            .wrapping_add(8),
    );
    clear_decl_entry(
        e,
        entries.wrapping_add(entry.wrapping_mul(ENTRY_RECORD_SIZE)),
    );
    mark_decl_modified(e, base);
    true
}

// Typed from 00e76570
pub fn xenon_decl_clear_all_entries(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    let base = this.addr();
    if stream >= e.mem.u32(base.wrapping_add(0x20)) {
        return false;
    }
    let record = stream
        .wrapping_mul(STREAM_RECORD_SIZE)
        .wrapping_add(e.mem.u32(base.wrapping_add(0x24)));
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < e.mem.u32(base.wrapping_add(0x1c)) {
        let at = e.mem.u32(record.wrapping_add(8)).wrapping_add(offset);
        index += 1;
        clear_decl_entry(e, at);
        offset = offset.wrapping_add(ENTRY_RECORD_SIZE);
    }
    mark_decl_modified(e, base);
    true
}

// Typed from 00e765e0
pub fn xenon_decl_get_vertex_stride(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    let base = this.addr();
    if stream >= e.mem.u32(base.wrapping_add(0x20)) {
        return 0;
    }
    e.vcall(base, SLOT_BUILD_DECLARATION, &args![]);
    let streams = e.mem.u32(base.wrapping_add(0x24));
    e.mem.u32(
        streams
            .wrapping_add(stream.wrapping_mul(STREAM_RECORD_SIZE))
            .wrapping_add(0x0c),
    )
}

// Typed from 00e76610
pub fn xenon_decl_set_software_vp(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x34), value);
}

// Typed from 00e76620
pub fn xenon_decl_get_software_vp(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x34))
}

// Typed from 00e76630
pub fn xenon_decl_get_d3d_declaration(
    e: &mut Engine,
    this: Ptr,
    declaration: Ptr,
    streams: Ptr,
) -> bool {
    let base = this.addr();
    let built = e.vcall(base, SLOT_BUILD_DECLARATION, &args![]).u32();
    e.mem.set_u32(declaration.addr(), built);
    let count = e.mem.u32(base.wrapping_add(0x20));
    e.mem.set_u32(streams.addr(), count);
    e.mem.u32(declaration.addr()) != 0
}

// Typed from 00e76700
pub fn xenon_shader_declaration_create(
    e: &mut Engine,
    renderer: Ptr,
    entry_count: u32,
    stream_count: u32,
) -> Ptr {
    if stream_count > e.mem.u32(renderer.addr().wrapping_add(0x6e8)) {
        return Ptr::NULL;
    }
    let declaration = ni_new(e, DX9_DECLARATION_SIZE);
    if declaration == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00e7_8840,
        d3d_declaration_construct(e, Ptr::new(declaration))
    );
    e.mem.set_u32(declaration, DX9_DECLARATION_VTABLE);
    e.mem.set_u32(declaration.wrapping_add(0x2c), 0);
    e.mem.set_u32(declaration.wrapping_add(0x30), 0);
    e.mem.set_u8(declaration.wrapping_add(0x34), 0);
    let ready = typed_call!(
        super::FAMILY,
        0x00e7_8c60,
        super::d3d_shader_declaration::initialize(
            e,
            Ptr::new(declaration),
            renderer,
            entry_count,
            stream_count,
        )
    );
    if !ready {
        e.vcall(declaration, SLOT_DELETE, &args![1u32]);
        return Ptr::NULL;
    }
    Ptr::new(declaration)
}

// Typed from 00e78510
pub fn xenon_decl_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let elements = e.mem.u32(base.wrapping_add(0x2c));
    e.mem.set_u32(base, DX9_DECLARATION_VTABLE);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, elements]);
    let built = e.mem.u32(base.wrapping_add(0x30));
    if built != 0 {
        engine_core::native_draw::release(e, built);
        e.mem.set_u32(base.wrapping_add(0x30), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e7_8be0,
        super::d3d_shader_declaration::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, DX9_DECLARATION_SIZE);
    }
    this
}

// Typed from 00e78840
pub fn d3d_declaration_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00ee_88b0,
        crate::nimain::shader::declaration_construct(e, this)
    );
    for offset in (0x08u32..=0x24).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(0x28), 0);
    e.mem.set_u32(base, D3D_DECLARATION_VTABLE);
    this
}

// Typed from 00e91700
pub fn dx9_persistent_src_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_8110,
        crate::nimain::persistent_src_texture_renderer_data::link_object(e, this.cast(), stream)
    );
}

// Typed from 00e91710
pub fn dx9_persistent_src_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_8170,
        crate::nimain::persistent_src_texture_renderer_data::register_streamables(
            e,
            this.cast(),
            stream,
        )
    )
}

// Typed from 00e91730
pub fn dx9_persistent_src_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_84b0,
        crate::nimain::persistent_src_texture_renderer_data::save_binary(e, this.cast(), stream)
    );
}

// Typed from 00e91740
pub fn dx9_persistent_src_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RENDERER_DATA_RTTI)
}

// Typed from 00e91750
pub fn dx9_persistent_src_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, RENDERER_DATA_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_8240,
        crate::dispatch::unplaced_b_g2::persistent_src_renderer_data_destruct(
            e,
            crate::word_as(this)
        )
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, RENDERER_DATA_SIZE);
    }
    this
}

// Typed from 00e91780
pub fn dx9_persistent_src_get_streamable_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(STREAMABLE_RTTI)
}

// Typed from 00e91a90
pub fn dx9_persistent_src_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_8740,
        crate::nimain::persistent_src_texture_renderer_data::get_viewer_strings(
            e,
            this.cast(),
            strings,
        )
    );
    let name = e.mem.u32(RENDERER_DATA_RTTI);
    let text = viewer_class_name(e, Ptr::new(name));
    append_viewer_text(e, strings, text);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_f800, texture_destructor(Ptr)),
        entry!(0x00a5_fc00, texture_get_rtti() -> u32),
        entry!(
            0x00a6_0120,
            texture_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e7_6350,
            xenon_decl_set_entry(Ptr, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e7_6450,
            xenon_decl_set_entry_ex(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00e7_6500, xenon_decl_remove_entry(Ptr, u32, u32) -> bool),
        entry!(0x00e7_6570, xenon_decl_clear_all_entries(Ptr, u32) -> bool),
        entry!(0x00e7_65e0, xenon_decl_get_vertex_stride(Ptr, u32) -> u32),
        entry!(0x00e7_6610, xenon_decl_set_software_vp(Ptr, u8)),
        entry!(0x00e7_6620, xenon_decl_get_software_vp(Ptr) -> u8),
        entry!(
            0x00e7_6630,
            xenon_decl_get_d3d_declaration(Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e7_6700,
            xenon_shader_declaration_create(Ptr, u32, u32) -> Ptr
        ),
        entry!(
            0x00e7_8510,
            xenon_decl_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e7_8840, d3d_declaration_construct(Ptr) -> Ptr),
        entry!(0x00e9_1700, dx9_persistent_src_link_object(Ptr, Ptr)),
        entry!(
            0x00e9_1710,
            dx9_persistent_src_register_streamables(Ptr, Ptr) -> bool
        ),
        entry!(0x00e9_1730, dx9_persistent_src_save_binary(Ptr, Ptr)),
        entry!(0x00e9_1740, dx9_persistent_src_get_rtti() -> Ptr),
        entry!(
            0x00e9_1750,
            dx9_persistent_src_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_1780, dx9_persistent_src_get_streamable_rtti() -> Ptr),
        entry!(0x00e9_1a90, dx9_persistent_src_get_viewer_strings(Ptr, Ptr)),
    ]
}
