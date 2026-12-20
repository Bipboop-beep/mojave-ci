//! BSShader: distant tree property.
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `BSDistantTreeShaderProperty` (Xbox PDB), using PC field offsets.
    pub struct BSDistantTreeShaderProperty / BSDistantTreeShaderPropertyImage: 0x68 {
        0x00 bytes_00: [u8; 28],
        0x1c iShaderPropertyType: u32,
        0x20 bytes_20: [u8; 56],
        0x58 iShader: u32,
        0x5c bytes_5c: [u8; 4],
        0x60 uiInstanceCount: u32,
        0x64 pInstancesA: u32,
    }
}

const VTABLE: u32 = 0x010b_9c40;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00bb7170
pub fn construct(
    e: &mut Engine,
    this: Ptr<BSDistantTreeShaderProperty>,
) -> Ptr<BSDistantTreeShaderProperty> {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE);
    e.set(this, BSDistantTreeShaderProperty::iShader, 8);
    let count = typed_call!(
        FAMILY,
        0x00bb_6030,
        crate::shader::tree_programs::max_instances(e)
    );
    e.set(this, BSDistantTreeShaderProperty::uiInstanceCount, count);
    let size = count.saturating_mul(0x20);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.set(this, BSDistantTreeShaderProperty::pInstancesA, block);
    e.set(this, BSDistantTreeShaderProperty::iShaderPropertyType, 0x18);
    this
}
