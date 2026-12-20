//! The base tile fields shared by menu widgets.
use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSStringT, NiTPointerList};

crate::image! {
    /// `Tile` (Xbox PDB), using PC field offsets.
    pub struct Tile / TileImage: 0x38 {
        0x00 vtable: u32,
        0x04 xChildren: Inline<NiTPointerList> = [u8; 12],
        0x10 xTraits: Inline<BSSimpleArray> = [u8; 16],
        0x20 xName: Inline<BSStringT> = [u8; 8],
        0x28 pParent: Ptr<Tile>,
        0x2c spModel: Ptr,
        0x30 uiFlags: u32,
        0x34 bNeedsNiUpdate: bool,
        0x35 bSpeechChallengeFailure: bool,
        0x36 bytes_36: [u8; 2],
    }
}
pub(super) const FLAG_RELEASED: u32 = 0x2000;
pub(super) const TRAIT_ALPHA: i32 = 0xfa9;
pub(super) const TRAIT_BLUE: i32 = 0xfb4;
pub(super) const TRAIT_BRIGHTNESS: i32 = 0xff5;
pub(super) const TRAIT_CLASS: i32 = 0xfa4;
pub(super) const TRAIT_CLIPS: i32 = 0xfae;
pub(super) const TRAIT_DEPTH: i32 = 0xfad;
pub(super) const TRAIT_FILENAME: i32 = 0xfcc;
pub(super) const TRAIT_FONT: i32 = 0xfb9;
pub(super) const TRAIT_GREEN: i32 = 0xfb3;
pub(super) const TRAIT_HEIGHT: i32 = 0xfb0;
pub(super) const TRAIT_IS_HTML: i32 = 0xfbe;
pub(super) const TRAIT_JUSTIFY: i32 = 0xfb7;
pub(super) const TRAIT_LINE_GAP: i32 = 0xff7;
pub(super) const TRAIT_LOCUS: i32 = 0xfa8;
pub(super) const TRAIT_PAGE_NUM: i32 = 0xfbd;
pub(super) const TRAIT_RED: i32 = 0xfb2;
pub(super) const TRAIT_STACKING_TYPE: i32 = 0xfa7;
pub(super) const TRAIT_STRING: i32 = 0xfc4;
pub(super) const TRAIT_SYSTEM_COLOR: i32 = 0xff4;
pub(super) const TRAIT_TEX_ATLAS: i32 = 0xff9;
pub(super) const TRAIT_VISIBLE: i32 = 0xfa3;
pub(super) const TRAIT_WIDTH: i32 = 0xfb1;
pub(super) const TRAIT_WRAP_LIMIT: i32 = 0xfbb;
pub(super) const TRAIT_WRAP_LINES: i32 = 0xfbc;
pub(super) const TRAIT_WRAP_WIDTH: i32 = 0xfba;
pub(super) const TRAIT_X: i32 = 0xfa1;
pub(super) const TRAIT_Y: i32 = 0xfa2;
