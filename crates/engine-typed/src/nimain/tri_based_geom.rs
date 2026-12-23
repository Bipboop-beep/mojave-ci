//! `NiTriBasedGeom`: constructor, RTTI, scalar deleting destructor and viewer strings
//! (`00a89720`, `00a89780`, `00a89790`, `00a897c0`).

use super::geometry;
use super::helpers::{append_viewer_class_name, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiTriBasedGeom` vtable, RTTI and object size.
const TRI_BASED_GEOM_VTABLE: u32 = 0x0109_ed94;
const TRI_BASED_GEOM_RTTI: u32 = 0x011f_5b70;
const TRI_BASED_GEOM_SIZE: u32 = 0xc4;

// Typed from 00a89720
/// `NiTriBasedGeom::NiTriBasedGeom`: constructs the `NiGeometry` base with `model_data` and installs the vtable.
pub fn construct(e: &mut Engine, this: Ptr, model_data: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a8_04e0,
        geometry::construct_with_data(e, this, model_data)
    );
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_VTABLE);
    this
}

// Typed from 00a89780
/// `NiTriBasedGeom::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_BASED_GEOM_RTTI)
}

// Typed from 00a89790
/// `NiTriBasedGeom` scalar deleting destructor: runs `NiGeometry::~NiGeometry` and frees 0xc4 bytes if bit 0 is set.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_VTABLE);
    typed_call!(super::FAMILY, 0x00a8_0580, geometry::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_BASED_GEOM_SIZE);
    }
    this
}

// Typed from 00a897c0
/// `NiTriBasedGeom::GetViewerStrings`: appends `NiGeometry` viewer strings and the class name.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0e70,
        geometry::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, TRI_BASED_GEOM_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_9720, construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9780, get_rtti() -> Ptr),
        entry!(0x00a8_9790, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_97c0, get_viewer_strings(Ptr, Ptr)),
    ]
}
