//! Ordered nodes: alpha sorting bounds, cloning and stream I/O.
use super::FAMILY;
use crate::shader::layout::NiTArray;
use engine_core::prelude::*;

const STRINGS_SET_SIZE: u32 = 0x0096_ad30;

fn viewer_strings_add(e: &mut Engine, strings: u32, string: u32) {
    let array = Ptr::<NiTArray>::new(strings);
    let index = u32::from(e.get(array, NiTArray::m_usSize));
    if index >= u32::from(e.get(array, NiTArray::m_usMaxSize)) {
        let grow = u32::from(e.get(array, NiTArray::m_usGrowBy));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(grow.wrapping_add(index))
            )
        );
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), string);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(index),
                crate::word_as(local)
            )
        );
    });
}

const LAST_VERSION_WITHOUT_FLAG: u32 = 0x17;
const DEFAULT_BOUND: u32 = 0x011f_4288;
const CLASS_RTTI: u32 = 0x0120_1f84;
const LABEL_HAS_STATIC_BOUND: u32 = 0x010b_a848;
const LABEL_ALPHA_SORT_BOUND: u32 = 0x010b_a834;

// Typed from 00bc2e80
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_dd40,
        crate::nimain::node::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00a6_9ac0,
        crate::collision::primitives::sphere_load_binary(
            e,
            crate::word_as(this.addr() + 0xac),
            crate::word_as(stream)
        )
    );
    if e.mem.u32(stream.addr() + 4) <= LAST_VERSION_WITHOUT_FLAG {
        e.mem.set_u8(this.addr() + 0xbc, 1);
        return;
    }
    let file = e.mem.u32(stream.addr() + 0x24c);
    let read = e.mem.u32(file + 8);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        let got = e
            .call(read, &args![file, this.addr() + 0xbc, 1u32, count, 1u32])
            .u32();
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(got));
    });
}

// Typed from 00bc2c50
pub fn copy_members(e: &mut Engine, this: Ptr, dest: u32, process: u32) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_fb60,
        crate::scene::bsninode::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(dest),
            crate::word_as(process)
        )
    );
    let radius = x87_quiet_bits(e.mem.u32(base + 0xb8));
    let v = e.mem.u32(base + 0xac);
    e.mem.set_u32(dest.wrapping_add(0xac), v);
    let v = e.mem.u32(base + 0xb0);
    e.mem.set_u32(dest.wrapping_add(0xb0), v);
    let v = e.mem.u32(base + 0xb4);
    e.mem.set_u32(dest.wrapping_add(0xb8), radius);
    e.mem.set_u32(dest.wrapping_add(0xb4), v);
    let flag = e.mem.u8(base + 0xbc);
    e.mem.set_u8(dest.wrapping_add(0xbc), flag);
}

fn world_static_bound(e: &mut Engine, this: u32, scratch: u32, sphere: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4c40,
        crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
            e,
            crate::word_as(this + 0x68),
            crate::word_as(scratch),
            crate::word_as(this + 0xac)
        )
    );
    let radius = x87_store32(x87_mul(
        x87_m32(e.mem.u32(this + 0xb8)),
        x87_m32(e.mem.u32(this + 0x98)),
    ));
    for k in 0..3u32 {
        let v = e.mem.u32(scratch + 4 * k);
        e.mem.set_u32(sphere + 4 * k, v);
    }
    e.mem.set_u32(sphere + 0xc, radius);
}

// Typed from 00bc2d70
pub fn on_visible(e: &mut Engine, this: Ptr, culler: u32) {
    let base = this.addr();
    let accumulator = e.mem.u32(culler.wrapping_add(0xc4));
    e.with_stack(0x1c, |e, locals| {
        let bound = if e.mem.u8(base + 0xbc) != 0 {
            let sphere = locals.addr() + 0xc;
            world_static_bound(e, base, locals.addr(), sphere);
            sphere
        } else {
            let bound = e.mem.u32(base + 0x20);
            if bound != 0 {
                bound
            } else {
                DEFAULT_BOUND
            }
        };
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_3500,
            crate::shader::accumulator_passes::start_grouping(
                e,
                crate::word_as(accumulator),
                crate::word_as(bound),
                0
            )
        );
    });
    typed_call!(
        crate::culling::FAMILY,
        0x00a5_dbe0,
        crate::culling::visible::node_on_visible(e, crate::word_as(this), crate::word_as(culler))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_3090,
        crate::shader::accumulator_passes::stop_grouping(e, crate::word_as(accumulator))
    );
}

// Typed from 00bc2e00
pub fn clone_node(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc0)
    );
    let copy = if block != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_2bd0,
            crate::shader::effect_node::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(FAMILY, 0x00bc_2c50, copy_members(e, this, copy, process));
    copy
}

// Typed from 00bc2ee0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_e880,
        crate::nimain::node::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00eb_5410,
        crate::collision::primitives::sphere_save_binary(
            e,
            crate::word_as(this.addr() + 0xac),
            crate::word_as(stream)
        )
    );
    let file = e.mem.u32(stream.wrapping_add(0x250));
    let write = e.mem.u32(file.wrapping_add(0xc));
    let written = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        e.call(write, &args![file, this.addr() + 0xbc, 1u32, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(written));
}

// Typed from 00bc2f30
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_ea70,
        crate::nimain::node::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings))
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name))
    )
    .addr();
    viewer_strings_add(e, strings, text);
    let flag = u32::from(e.mem.u8(base + 0xbc));
    let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(LABEL_HAS_STATIC_BOUND), crate::word_as(flag)); words LABEL_HAS_STATIC_BOUND, flag).addr();
    viewer_strings_add(e, strings, text);
    let text = e.with_stack(0x1c, |e, locals| {
        let sphere = locals.addr() + 0xc;
        world_static_bound(e, base, locals.addr(), sphere);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_fb20,
            crate::nimain::bound::get_viewer_string(
                e,
                crate::word_as(sphere),
                crate::word_as(LABEL_ALPHA_SORT_BOUND)
            )
        )
        .addr()
    });
    viewer_strings_add(e, strings, text);
}
