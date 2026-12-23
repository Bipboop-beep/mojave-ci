//! Debug output for packed menu tiles.
use crate::{cell_refs, dispatch, scene};
use engine_core::prelude::*;

fn node_coordinate(e: &mut Engine, entry: Ptr, offset: u32) -> f64 {
    let tile = Ptr::new(e.mem.u32(entry.byte_add(0x18).addr()));
    let node = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, tile)
    );
    let position = typed_call!(
        cell_refs::FAMILY,
        0x0043_c490,
        cell_refs::fields::modelloader_member_address_at_58(e, Ptr::new(node))
    );
    x87_load32(e.mem.u32(position.byte_add(offset).addr()))
}

fn name(e: &mut Engine, tile: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0070_0300,
        super::interface_ranges::fn_00700300(e, Ptr::new(tile))
    )
}

// Typed from 00700350
pub fn dump_info(e: &mut Engine, packer: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0070_3c00,
        super::interface_cpp::fn_00703c00(e, &args![0x0106_e8acu32]); words
        0x0106_e8acu32
    );
    let mut index = 0i32;
    loop {
        let count = typed_call!(
            dispatch::FAMILY,
            0x0065_8930,
            dispatch::scene::array_size(e, packer); registers
            packer
        )
        .i32();
        if index >= count {
            break;
        }
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, packer, index)
        );
        let entry: Ptr = Ptr::new(e.mem.u32(slot));
        let tile = entry.byte_add(0x18).addr();
        let current = e.mem.u32(tile);
        let related = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, current));
        let parent = name(e, related);
        let current = e.mem.u32(tile);
        let child = name(e, current);
        typed_call!(
            super::FAMILY,
            0x0070_3c00,
            super::interface_cpp::fn_00703c00(e, &args![0x0106_e87cu32, child, parent]); words
            0x0106_e87cu32,
            child,
            parent
        );
        let field = |e: &Engine, offset| x87_load32(e.mem.u32(entry.byte_add(offset).addr()));
        let (x, y, old_x, old_y) = (field(e, 0), field(e, 4), field(e, 16), field(e, 20));
        typed_call!(
            super::FAMILY,
            0x0070_3c00,
            super::interface_cpp::fn_00703c00(e, &args![0x0106_e84cu32, x, y, old_x, old_y]); words
            0x0106_e84cu32,
            x,
            y,
            old_x,
            old_y
        );
        // Fetch the node anew for each component, in right-to-left argument order.
        let z = node_coordinate(e, entry, 8);
        let x = node_coordinate(e, entry, 0);
        let (width, height) = (field(e, 8), field(e, 12));
        typed_call!(
            super::FAMILY,
            0x0070_3c00,
            super::interface_cpp::fn_00703c00(e, &args![0x0106_e820u32, width, height, x, z]); words
            0x0106_e820u32,
            width,
            height,
            x,
            z
        );
        index += 1;
    }
    typed_call!(
        super::FAMILY,
        0x0070_3c00,
        super::interface_cpp::fn_00703c00(e, &args![0x0106_e800u32]); words
        0x0106_e800u32
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x007f_7610,
            construct_hud(Ptr<HudEffects>) -> Ptr<HudEffects>
        ),
        entry!(0x0070_0350, dump_info(Ptr)),
    ]
}

layout! {
    pub struct HudEffects: 0x64 {
        0x28 shudder: bool,
        0x48 position_x: u32,
        0x4c position_y: u32,
        0x50 params: Ptr,
        0x54 hidden: bool,
        0x58 radius: u32,
        0x5c frequency: u32,
        0x60 intensity: u32,
    }
}

fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    x87_quiet_bits(super::control::component_setting_float(e, setting).to_bits())
}

// Typed from 007f7610
/// Initialize the HUD geometry, packing state and image-space shader parameters.
pub fn construct_hud(e: &mut Engine, hud: Ptr<HudEffects>) -> Ptr<HudEffects> {
    let geometry = Ptr::new(hud.addr());
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, geometry, Ptr::NULL)
    );
    typed_call!(
        super::FAMILY,
        0x0070_02d0,
        super::interface_ranges::fn_007002d0(e, geometry.byte_add(4))
    );
    for offset in [0x30, 0x38, 0x40, 0x48] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, geometry.byte_add(offset))
        );
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x88)
    );
    let params = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, block)
        )
    };
    e.set(hud, HudEffects::params, params);
    typed_call!(
        crate::shader::FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, params, 0, 0)
    );
    for offset in [0x55, 0x56] {
        let current = e.get(hud, HudEffects::params);
        e.mem.set_u8(current.byte_add(offset).addr(), 0);
    }
    let current = e.get(hud, HudEffects::params);
    e.mem.set_u32(current.byte_add(0x24).addr(), 1);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, geometry, Ptr::NULL)
    );
    e.set(hud, HudEffects::shudder, false);
    let x = e.global::<u32>(0x011f_4980);
    e.set(hud, HudEffects::position_x, x);
    let y = e.global::<u32>(0x011f_4984);
    e.set(hud, HudEffects::position_y, y);
    e.set(hud, HudEffects::hidden, false);
    for (field, setting) in [
        (HudEffects::frequency, 0x011d_b25c),
        (HudEffects::intensity, 0x011d_b238),
        (HudEffects::radius, 0x011d_b200),
    ] {
        let bits = setting_bits(e, setting);
        e.set(hud, field, bits);
    }
    hud
}
