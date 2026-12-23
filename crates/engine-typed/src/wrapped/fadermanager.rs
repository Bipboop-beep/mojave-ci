use engine_core::prelude::*;
use engine_core::x87::{x87_quiet, x87_step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `FaderManager` (Xbox PDB), 8 bytes.
    pub struct FaderManager: 0x8 {
        /// `pRootBelowMenus` (Xbox PDB): `NiNode *`.
        0x00 pRootBelowMenus: Ptr,
        /// `pRootAboveMenus` (Xbox PDB): `NiNode *`.
        0x04 pRootAboveMenus: Ptr,
    }
}

const TWENTY: u32 = 0x0102_fc70;
const THREE_QUARTERS: u32 = 0x0101_de30;
const WIDE_WIDTH: u32 = 0x0106_e960;
const FOUR_THIRDS: u32 = 0x0106_e968;

/// The source file name the profiling scope is opened with.
const SOURCE_FILE: u32 = 0x0106_e9b0;
/// `"FaderNode Below Menus"`, `"FaderNode Above Menus"`, `"FaderNodeLight"`.
const NAME_BELOW_MENUS: u32 = 0x0106_e994;
const NAME_ABOVE_MENUS: u32 = 0x0106_e97c;
const NAME_LIGHT: u32 = 0x0106_e96c;

/// `NiNode::SetName` with a temporary `NiFixedString` built from `text` in the caller's local
/// `name`.
fn set_name(e: &mut Engine, name: u32, object: u32, text: u32) {
    let built = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(name),
            crate::word_as(text)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(built))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
    );
}

// Typed from 007006c0
/// `FaderManager::AddRoot`: makes a lit root node for the menus, scaled to the screen's shape, and attaches it to the
/// scene.
pub fn fader_manager_add_root(
    e: &mut Engine,
    this: Ptr<FaderManager>,
    graph: Ptr,
    mut distance: f32,
    below_menus: bool,
) {
    e.with_stack(0x88, |e, frame| {
        let local = |offset: u32| frame.addr() + offset;
        let guard = local(0x6c);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xdu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x50u32)
            )
        );

        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
        )
        .into_ret()
        .u32();
        let root = if memory != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(memory), crate::word_as(0u32))
            )
            .addr()
        } else {
            0
        };
        if below_menus {
            e.set(this, FaderManager::pRootBelowMenus, Ptr::new(root));
            set_name(e, local(0x58), root, NAME_BELOW_MENUS);
        } else {
            e.set(this, FaderManager::pRootAboveMenus, Ptr::new(root));
            set_name(e, local(0x54), root, NAME_ABOVE_MENUS);
            let twenty: f64 = e.global(TWENTY);
            distance = (x87_step(f64::from(distance)) - twenty).single();
        }

        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xfcu32))
        )
        .into_ret()
        .u32();
        let light = if memory != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_5c20,
                crate::nimain::directional_light::construct(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0
        };
        set_name(e, local(0x48), light, NAME_LIGHT);
        let color = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(0x3c), 1.0f32, 1.0f32, 1.0f32)
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c280,
            crate::forms::record_values::update_offset(
                e,
                crate::word_as(light),
                crate::word_as(color)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a8_9af0,
            crate::scene::helpers::nothing(e, crate::word_as(light), crate::word_as(root))
        );
        e.vcall(root, 0xdc, &args![light, 1u32]);

        let width = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        )
        .into_ret()
        .i32() as f32;
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        )
        .into_ret()
        .i32() as f32;
        let mut scale = 1.0f32;
        let three_quarters: f64 = e.global(THREE_QUARTERS);
        if (x87_step(f64::from(height)) / f64::from(width)).value() != three_quarters {
            scale = x87_quiet(e.global(FOUR_THIRDS));
        }
        let wide_width: f64 = e.global(WIDE_WIDTH);
        if f64::from(width) != wide_width {
            scale = (x87_step(wide_width) / f64::from(width) * f64::from(scale)).single();
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e070,
            crate::cell_refs::fields::renderer_read_eyefinity_flag(e)
        )
        .into_ret()
        .bool()
        {
            scale = 1.0;
        }
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(
                e,
                crate::word_as(root),
                crate::word_as(x87_quiet(scale))
            )
        );
        let position = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(0x30), 0.0f32, x87_quiet(distance), 0.0f32)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(root),
                crate::word_as(position)
            )
        );
        e.vcall(graph.addr(), 0xdc, &args![root, 1u32]);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0070_06c0,
        fader_manager_add_root(Ptr<FaderManager>, Ptr, f32, bool)
    )]
}
