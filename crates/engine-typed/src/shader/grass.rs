//! Tall grass streaming, shader properties and the shared caches of loaded models.
use super::{
    base_property,
    bs_shader::clear_pointer,
    d3d_light_manager as pool, d3d_renderer_misc,
    d3d_shader_factory::{self as factory, release_if_non_null},
    distant, misc,
    program_factory::{free_mm_if_deleting, free_sized_if_deleting},
    sky_property::copy_pointer,
    FAMILY,
};
use crate::{
    animation, archives, cell_refs, dispatch, draw, magic, misc_arrays,
    nimain::helpers::{ni_free, ni_new},
    scene_node,
};
use engine_core::x87::{x87_fistp64_chop, x87_load32, x87_m32, x87_store32, x87_sub, X87Ext};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const PROPERTY_TABLE: u32 = 0x010a_dea8;
const PROPERTY_SIZE: u32 = 0x98;
const DATA: u32 = 0x80;
const TEXTURE: u32 = 0x84;
const NAME: u32 = 0x88;
const CLAMP: u32 = 0x90;
const STREAM: u32 = 0x30;
const GROUP_BASE: u32 = 0x010a_de18;
const NAME_BASE: u32 = 0x010a_de34;
const NAME_TABLE: u32 = 0x010a_df84;
const REF_TABLE: u32 = 0x0101_dce4;
const REF_COUNT: u32 = 0x011f_4400;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;

fn release_loader(e: &mut Engine, loader: u32) {
    if loader != 0 && e.call(DECREMENT, &args![loader + 8]).u32() == 0 {
        e.vcall(loader, 0, &args![1u32]);
    }
}

// Typed from 00b60060
pub fn load_model(e: &mut Engine, this: Ptr) {
    e.with_stack(0x104, |e, path| {
        let name = e.mem.u32(this.addr() + 0x28);
        typed_call!(
            archives::FAMILY,
            0x00af_4250,
            archives::paths::model_path(e, Ptr::new(name), path, 0x104)
        );
        e.vcall(this.addr() + STREAM, 0x60, &args![path, 0u32]);
    });
}

// Typed from 00b600c0
pub fn describe_loader(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    e.call(0x00c3_d0e0, &args![this, buffer, size, 0x010a_de08u32])
        .u32()
}

// Typed from 00b600e0
pub fn init_record(e: &mut Engine, this: Ptr) -> Ptr {
    init_fields(e, this);
    this
}

fn init_fields(e: &mut Engine, this: Ptr) {
    for offset in [8, 0, 12, 16, 20] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    e.mem.set_f32(this.addr() + 24, 1.0);
}

// Typed from 00b60100
pub fn set_clamp(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem.set_u32(
        this.addr().wrapping_add(CLAMP),
        if mode == 3 { 0 } else { 3 },
    );
}

// Typed from 00b60120
pub fn set_ranges(e: &mut Engine, a: f32, b: f32, c: f32, d: f32) {
    for (slot, low, high) in [(0x011f_9ee0, a, b), (0x011f_9ee8, c, d)] {
        let start = x87_load32(low.to_bits());
        e.mem.set_u32(slot, x87_store32(start));
        let span = x87_sub(x87_m32(high.to_bits()), start);
        e.mem.set_u32(slot + 4, x87_store32(span));
    }
}

// Typed from 00b60150
pub fn link(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_f460,
        crate::shader::texture_lists::link(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00b60160
pub fn register(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    typed_call!(dispatch::FAMILY,0x00bc_3770,dispatch::forward::forward_35(e,this,Ptr::new(stream)); registers this,stream).u32()
}

// Typed from 00b60170
pub fn instance_limit(e: &mut Engine) -> u32 {
    let value = X87Ext::load32(e.mem.u32(0x011f_d890));
    let [a, b, c, d, ..] = x87_fistp64_chop(value).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

// Typed from 00b60210
pub fn save(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00bb_7160,
        misc::shader_property_save_binary(e, this, stream)
    );
    let name = e.mem.u32(this.addr().wrapping_add(NAME));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4160,
        crate::nimain::stream::save_c_string(e, Ptr::new(stream), name)
    );
}

// Typed from 00b60240
pub fn post_link(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ba_8be0,
        base_property::post_link(e, this, stream)
    );
    let name = e.mem.u32(this.addr() + NAME);
    if name != 0 {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(name), crate::word_as(1u32), crate::word_as(this.addr() + TEXTURE), crate::word_as(1u32), crate::word_as(0u32)); words name, 1u32, this.addr() + TEXTURE, 1u32, 0u32);
    }
}

// Typed from 00b60280
pub fn assign_loader(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    let old = e.mem.u32(this.addr());
    if old != object {
        release_loader(e, old);
        e.mem.set_u32(this.addr(), object);
        if object != 0 {
            e.call(INCREMENT, &args![object + 8]);
        }
    }
    this
}

// Typed from 00b60360
pub fn destroy_groups(e: &mut Engine, this: Ptr) {
    factory::map_level_down(e, this, 0x010a_de50);
    factory::map_level_down(e, this, GROUP_BASE);
    factory::map_free(e, this, 0);
}

// Typed from 00b603e0
pub fn destroy_group_base(e: &mut Engine, this: Ptr) {
    factory::map_level_down(e, this, GROUP_BASE);
    factory::map_free(e, this, 0);
}

// Typed from 00b605a0
pub fn delete_group_base(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    factory::map_level_down(e, this, GROUP_BASE);
    factory::map_free(e, this, u32::from(flags))
}

// Typed from 00b60400
pub fn destroy_name_base(e: &mut Engine, this: Ptr) {
    factory::map_level_down(e, this, NAME_BASE);
    factory::map_free(e, this, 0);
}

// Typed from 00b605e0
pub fn delete_name_base(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    factory::map_level_down(e, this, NAME_BASE);
    factory::map_free(e, this, u32::from(flags))
}

// Typed from 00b60420
pub fn destroy_names(e: &mut Engine, this: Ptr) {
    factory::free_string_keys(e, this, NAME_TABLE);
    typed_call!(FAMILY, 0x00b5_80a0, distant::destroy_map(e, this));
}

// Typed from 00b604b0
pub fn set_name_item(e: &mut Engine, this: Ptr, item: Ptr, key: u32, value: u32) {
    factory::set_string_item(e, this, item.addr(), key, value);
}

// Typed from 00b60640
pub fn new_loader(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(e, crate::word_as(base), 2u32)
    );
    e.mem.set_u32(base, 0x010a_de6c);
    let stream = base + STREAM;
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_6150,
        crate::nimain::stream::construct(e, Ptr::new(stream))
    );
    e.mem.set_u32(stream, 0x0101_6904);
    e.mem.set_u32(stream + 0x5c8, 0);
    e.mem.set_u32(stream + 0x5c4, 0);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(base), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(base), 0u32)
    );
    this
}

// Typed from 00b606f0
pub fn destroy_loader(e: &mut Engine, this: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_d090,
        cell_refs::operations::bs_stream_destructor(e, Ptr::new(this.addr() + STREAM))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 00b60750
pub fn first_object(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let object = if e.mem.u32(this.addr() + 0x258) == 0 {
        0
    } else {
        e.mem.u32(e.mem.u32(this.addr() + 0x250))
    };
    e.mem.set_u32(out.addr(), object);
    if object != 0 {
        e.call(INCREMENT, &args![object + 4]);
    }
    out
}

// Typed from 00b60a50
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    for offset in [DATA, TEXTURE] {
        copy_pointer(e, this.addr() + offset, clone.addr() + offset);
    }
    for offset in [CLAMP, 0x94, 0x7c] {
        e.mem
            .set_u32(clone.addr() + offset, e.mem.u32(this.addr() + offset));
    }
}

// Typed from 00b60b10
pub fn new_entry(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, REF_TABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INCREMENT, &args![REF_COUNT]);
    e.mem.set_u32(base, 0x010a_de9c);
    for offset in [8, 0x14, 0x18, 0x1c, 0x20, 0x24] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00b60b50
pub fn destroy_entry(e: &mut Engine, this: Ptr) {
    let loader = e.mem.u32(this.addr() + 0x24);
    release_loader(e, loader);
    for offset in [0x20, 0x1c, 0x18, 0x14, 8] {
        let member = e.mem.u32(this.addr() + offset);
        release_if_non_null(e, member);
    }
    e.mem.set_u32(this.addr(), REF_TABLE);
    e.call(DECREMENT, &args![REF_COUNT]);
}

// Typed from 00b60cb0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        scene_node::FAMILY,
        0x00b7_1720,
        scene_node::property::construct(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, PROPERTY_TABLE);
    for offset in [DATA, TEXTURE, NAME] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u16(base + 0x8c, 0);
    e.mem.set_u16(base + 0x8e, 0);
    clear_pointer(e, base + DATA);
    e.mem.set_u32(base + 0x7c, 0);
    e.mem.set_u32(base + 0x1c, 4);
    this
}

// Typed from 00b60d80
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PROPERTY_TABLE);
    clear_pointer(e, base + DATA);
    e.mem.set_u32(base + 0x7c, 0);
    let name = e.mem.u32(base + NAME);
    if name != 0 {
        e.call(0x00aa_4060, &args![0x011f_6238u32, name]);
    }
    e.mem.set_u32(base + NAME, 0);
    e.mem.set_u16(base + 0x8e, 0);
    e.mem.set_u16(base + 0x8c, 0);
    for offset in [TEXTURE, DATA] {
        let member = e.mem.u32(base + offset);
        release_if_non_null(e, member);
    }
    typed_call!(
        dispatch::FAMILY,
        0x00b7_1410,
        dispatch::lifecycle::destruct_8(e, this)
    );
}

fn allocate_property(e: &mut Engine) -> Ptr {
    let block = Ptr::new(ni_new(e, PROPERTY_SIZE));
    if block.is_null() {
        return block;
    }
    typed_call!(FAMILY, 0x00b6_0cb0, construct(e, block))
}

// Typed from 00b60e80
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let context = e.tls() + 0x2b4;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, 0x1c);
    let clone = allocate_property(e);
    typed_call!(FAMILY, 0x00b6_0a50, copy_members(e, this, clone, cloning));
    e.mem.set_u32(context, saved);
    clone.addr()
}

// Typed from 00b60f50
pub fn create(e: &mut Engine) -> u32 {
    allocate_property(e).addr()
}

// Typed from 00b60fc0
pub fn load(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_0260,
        crate::shader::lod_stream::load(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4ce0,
            crate::nimain::stream::load_c_string(e, Ptr::new(stream), slot)
        );
        let text = e.mem.u32(slot.addr());
        typed_call!(
            magic::FAMILY,
            0x0040_37f0,
            magic::effect_processing::bs_string_set(
                e,
                Ptr::new(this.addr() + NAME),
                Ptr::new(text),
                0
            )
        );
        let text = e.mem.u32(slot.addr());
        ni_free(e, text);
    });
}

// Typed from 00b61010
pub fn set_entry(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    factory::set_counted(e, this, key, value, true);
}

// Typed from 00b61170
pub fn groups(e: &mut Engine) -> u32 {
    distant::static_map(e, 0x011f_9f08, GROUP_BASE, 0x010a_f6b0, 0x00fd_cc80, false)
}

// Typed from 00b61890
pub fn names(e: &mut Engine) -> u32 {
    distant::static_map(e, 0x011f_9f1c, NAME_BASE, NAME_TABLE, 0x00fd_cc90, true)
}

// Typed from 00b61250
pub fn destroy_record(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    clear_pointer(e, base + 0x2c);
    factory::map_remove_all(e, base + 0x30);
    let list = base + 0x20;
    let mut node = e.mem.u32(list);
    while node != 0 {
        let element = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if element != 0 {
            free_element(e, element);
        }
    }
    typed_call!(draw::FAMILY, 0x00b7_1300, draw::own::remove_all(e, list));
    clear_pointer(e, base + 0x2c);
    factory::map_remove_all(e, base + 0x30);
    typed_call!(
        FAMILY,
        0x00b6_0360,
        destroy_groups(e, Ptr::new(base + 0x30))
    );
    let held = e.mem.u32(base + 0x2c);
    release_if_non_null(e, held);
    typed_call!(draw::FAMILY, 0x00b7_1300, draw::own::remove_all(e, list));
}

// Typed from 00b60620
pub fn delete_names(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b6_0420, destroy_names(e, this));
    free_mm_if_deleting(e, this, u32::from(flags))
}

// Typed from 00b60c70
pub fn delete_groups(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b6_0360, destroy_groups(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b60c90
pub fn delete_loader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b6_06f0, destroy_loader(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b60f30
pub fn delete_entry(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b6_0b50, destroy_entry(e, this));
    free_sized_if_deleting(e, this, flags, 0x38)
}

// Typed from 00b61220
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b6_0d80, destroy(e, this));
    free_sized_if_deleting(e, this, flags, PROPERTY_SIZE)
}

const ELEMENTS: u32 = 0x011f_9ef4;

fn free_element(e: &mut Engine, element: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_8f90,
        crate::shader::cube_entries::destroy(e, crate::word_as(element))
    );
    e.call(0x00aa_4060, &args![0x011f_6238u32, element]);
}

fn lookup(e: &mut Engine, map: u32, key: u32, out: Ptr) -> bool {
    typed_call!(
        animation::FAMILY,
        0x00a5_3c30,
        animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), key, out)
    )
}

fn contains_key(e: &mut Engine, key: u32, inner: u32) -> bool {
    e.with_stack(4, |e, out| {
        let map = typed_call!(FAMILY, 0x00b6_1170, groups(e));
        if !lookup(e, map, key, out) {
            return false;
        }
        let record = e.mem.u32(out.addr());
        lookup(e, record + 0x30, inner, out)
    })
}

// Typed from 00b617b0
pub fn contains(e: &mut Engine, key: u32, inner: u32) -> bool {
    contains_key(e, key, inner)
}

// Typed from 00b61940
pub fn contains_object(e: &mut Engine, object: u32, inner: u32) -> bool {
    let key = e.mem.u32(object + 4);
    contains_key(e, key, inner)
}

// Typed from 00b617f0
pub fn new_record(e: &mut Engine, this: Ptr) -> Ptr {
    init_fields(e, this);
    for at in [0x28, 0x20, 0x24, 0x2c] {
        e.mem.set_u32(this.addr() + at, 0);
    }
    distant::init_buckets(e, this.addr() + 0x30, GROUP_BASE, 0x65);
    e.mem.set_u32(this.addr() + 0x30, 0x010a_de50);
    this
}

fn visit_records(e: &mut Engine, bytes: u32, mut visit: impl FnMut(&mut Engine, u32, u32)) {
    let map = typed_call!(FAMILY, 0x00b6_1170, groups(e));
    let first = factory::first_map_item(e, map);
    e.with_stack(bytes, |e, frame| {
        let position = frame.addr();
        let value = position + 8;
        e.mem.set_u32(position, first);
        e.mem.set_u32(value, 0);
        let map = typed_call!(FAMILY, 0x00b6_1170, groups(e));
        if e.mem.u32(map + 12) == 0 || first == 0 {
            return;
        }
        loop {
            let map = typed_call!(FAMILY, 0x00b6_1170, groups(e));
            typed_call!(
                misc_arrays::FAMILY,
                0x00b5_7f20,
                misc_arrays::arrays::next_word(e, map, position, position + 4, value)
            );
            let record = e.mem.u32(value);
            if record != 0 {
                visit(e, record, value);
            }
            if e.mem.u32(position) == 0 {
                break;
            }
        }
    });
}

fn remove_element(e: &mut Engine, list: u32, item: u32, element: u32, inline_head: bool) {
    if item == e.mem.u32(list) {
        if inline_head {
            pool::unlink_head(e, list, item);
            pool::return_node_to_pool(e, list, item);
        } else {
            typed_call!(
                scene_node::FAMILY,
                0x00b6_02d0,
                scene_node::pointer_list::remove_head(e, Ptr::new(list))
            );
        }
    } else if item == e.mem.u32(list + 4) {
        typed_call!(
            scene_node::FAMILY,
            0x00e7_d5b0,
            scene_node::pointer_list::remove_tail(e, Ptr::new(list))
        );
    } else {
        pool::unlink_middle(e, list, item);
    }
    free_element(e, element);
    e.mem.set_u32(ELEMENTS, e.mem.u32(ELEMENTS).wrapping_sub(1));
}

// Typed from 00b61370
pub fn remove_key(e: &mut Engine, key: u32) {
    let context = e.tls() + 0x2b4;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, 0x1c);
    visit_records(e, 16, |e, record, value| {
        if !lookup(e, record + 0x30, key, Ptr::new(value + 4)) {
            return;
        }
        let list = record + 0x20;
        let mut item = e.mem.u32(list);
        while item != 0 {
            let element = e.mem.u32(item + 8);
            let next = e.mem.u32(item);
            if element != 0
                && u32::from(engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00bd_8670,
                    crate::shader::cube_entries::remove_word(
                        e,
                        crate::word_as(element),
                        crate::word_as(key)
                    )
                )) == 0
            {
                remove_element(e, list, item, element, false);
            }
            item = next;
        }
        factory::map_remove_at(e, record + 0x30, key);
    });
    e.mem.set_u32(context, saved);
}

// Typed from 00b61570
pub fn remove_cell(e: &mut Engine, first: u32, second: u32) {
    let context = e.tls() + 0x2b4;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, 0x1c);
    visit_records(e, 12, |e, record, value| {
        let mut item = e.mem.u32(record + 0x20);
        while item != 0 {
            let next = e.mem.u32(item);
            let element = e.mem.u32(item + 8);
            if element != 0
                && first == e.mem.u32(element + 0x3c)
                && second == e.mem.u32(element + 0x40)
            {
                let count = u32::from(e.mem.u16(element + 0x12));
                let keys = e.mem.u32(element + 0x18);
                for index in 0..count {
                    let key = e.mem.u32(keys + 4 * index);
                    let current = e.mem.u32(value);
                    factory::map_remove_at(e, current + 0x30, key);
                }
                let current = e.mem.u32(value);
                remove_element(e, current + 0x20, item, element, true);
            }
            item = next;
        }
    });
    e.mem.set_u32(context, saved);
}

// Typed from 00b62970
pub fn clear_records(e: &mut Engine) {
    visit_records(e, 12, |e, record, _| {
        typed_call!(FAMILY, 0x00b6_1250, destroy_record(e, Ptr::new(record)));
        e.call(0x00aa_4060, &args![0x011f_6238u32, record]);
    });
    let map = typed_call!(FAMILY, 0x00b6_1170, groups(e));
    factory::map_remove_all(e, map);
    e.mem.set_u32(ELEMENTS, 0);
    e.mem.set_u32(0x011f_9ef8, 0);
}

// Typed from 00b62a20
pub fn clear_caches(e: &mut Engine) {
    typed_call!(FAMILY, 0x00b6_2970, clear_records(e));
    let map = typed_call!(FAMILY, 0x00b6_1890, names(e));
    let first = factory::first_map_item(e, map);
    e.with_stack(12, |e, position| {
        let value = position.addr() + 8;
        e.mem.set_u32(position.addr(), first);
        e.mem.set_u32(value, 0);
        let map = typed_call!(FAMILY, 0x00b6_1890, names(e));
        if e.mem.u32(map + 12) == 0 {
            return;
        }
        let mut entry = 0;
        if first != 0 {
            loop {
                let map = typed_call!(FAMILY, 0x00b6_1890, names(e));
                typed_call!(
                    FAMILY,
                    0x00e6_e630,
                    d3d_renderer_misc::pointer_map_get_next_ref(
                        e,
                        Ptr::new(map),
                        position,
                        Ptr::new(position.addr() + 4),
                        Ptr::new(value)
                    )
                );
                entry = e.mem.u32(value);
                if entry != 0 && e.mem.u8(entry + 0x32) == 0 {
                    clear_pointer(e, entry + 8);
                    let buffer = e.mem.u32(entry + 12);
                    e.call(0x00aa_4060, &args![0x011f_6238u32, buffer]);
                    e.mem.set_u32(entry + 12, 0);
                    for at in [0x14, 0x1c, 0x18, 0x20] {
                        clear_pointer(e, entry + at);
                    }
                }
                if e.mem.u32(position.addr()) == 0 {
                    break;
                }
            }
        }
        let map = typed_call!(FAMILY, 0x00b6_1890, names(e));
        factory::map_remove_all(e, map);
        release_if_non_null(e, entry);
    });
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b6_0060, load_model(Ptr)),
        entry!(0x00b6_00c0,describe_loader(Ptr,u32,u32) -> u32),
        entry!(0x00b6_00e0,init_record(Ptr) -> Ptr),
        entry!(0x00b6_0100, set_clamp(Ptr, u32)),
        entry!(0x00b6_0120, set_ranges(f32, f32, f32, f32)),
        entry!(0x00b6_0150, link(Ptr, u32)),
        entry!(0x00b6_0160,register(Ptr,u32) -> u32),
        entry!(0x00b6_0170,instance_limit() -> u32),
        entry!(0x00b6_0210, save(Ptr, u32)),
        entry!(0x00b6_0240, post_link(Ptr, u32)),
        entry!(0x00b6_0280,assign_loader(Ptr,u32) -> Ptr),
        entry!(0x00b6_0360, destroy_groups(Ptr)),
        entry!(0x00b6_03e0, destroy_group_base(Ptr)),
        entry!(0x00b6_0400, destroy_name_base(Ptr)),
        entry!(0x00b6_0420, destroy_names(Ptr)),
        entry!(0x00b6_04b0, set_name_item(Ptr, Ptr, u32, u32)),
        entry!(0x00b6_05a0,delete_group_base(Ptr,u8) -> Ptr),
        entry!(0x00b6_05e0,delete_name_base(Ptr,u8) -> Ptr),
        entry!(0x00b6_0620,delete_names(Ptr,u8) -> Ptr),
        entry!(0x00b6_0640,new_loader(Ptr,u32) -> Ptr),
        entry!(0x00b6_06f0, destroy_loader(Ptr)),
        entry!(0x00b6_0750,first_object(Ptr,Ptr) -> Ptr),
        entry!(0x00b6_0a50, copy_members(Ptr, Ptr, u32)),
        entry!(0x00b6_0b10,new_entry(Ptr) -> Ptr),
        entry!(0x00b6_0b50, destroy_entry(Ptr)),
        entry!(0x00b6_0c70,delete_groups(Ptr,u32) -> Ptr),
        entry!(0x00b6_0c90,delete_loader(Ptr,u32) -> Ptr),
        entry!(0x00b6_0cb0,construct(Ptr) -> Ptr),
        entry!(0x00b6_0d80, destroy(Ptr)),
        entry!(0x00b6_0e80,create_clone(Ptr,u32) -> u32),
        entry!(0x00b6_0f30,delete_entry(Ptr,u32) -> Ptr),
        entry!(0x00b6_0f50,create() -> u32),
        entry!(0x00b6_0fc0, load(Ptr, u32)),
        entry!(0x00b6_1010, set_entry(Ptr, u32, u32)),
        entry!(0x00b6_1170,groups() -> u32),
        entry!(0x00b6_1220,delete(Ptr,u32) -> Ptr),
        entry!(0x00b6_1250, destroy_record(Ptr)),
        entry!(0x00b6_1890,names() -> u32),
        entry!(0x00b6_1370, remove_key(u32)),
        entry!(0x00b6_1570, remove_cell(u32, u32)),
        entry!(0x00b6_17b0, contains(u32, u32) -> bool),
        entry!(0x00b6_17f0, new_record(Ptr) -> Ptr),
        entry!(0x00b6_1940, contains_object(u32, u32) -> bool),
        entry!(0x00b6_2970, clear_records()),
        entry!(0x00b6_2a20, clear_caches()),
    ]
}
