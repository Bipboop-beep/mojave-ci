use engine_core::prelude::*;
fn set_cd_body(e: &mut Engine, body: u32, shape: u32, key: u32, motion: u32, parent: u32) {
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 4, key);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body + 0xc, parent);
}

const BV_AGENT_VTABLE: u32 = 0x010c_f3cc;

fn create_function(e: &Engine, input: u32, type_a: u32, type_b: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let row = if e.mem.u32(input + 0x14) == 0 {
        0x1a0
    } else {
        0x5a0
    };
    let index = u32::from(
        e.mem.u8((type_a << 5)
            .wrapping_add(dispatcher.wrapping_add(row))
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(0x9a0),
    )
}

fn shape_type(e: &Engine, shape: u32) -> u32 {
    e.mem.u32(shape + 0xc)
}

const LABEL_BV_AGENT: u32 = 0x010c_f414;

const LABEL_CHECK_BV_SHAPE: u32 = 0x010c_f404;

const LABEL_CHILD: u32 = 0x010c_ec4c;

const LABEL_END: u32 = 0x0107_6f38;

fn flag_hit(e: &Engine, collector: u32) -> bool {
    e.mem.u8(collector + 4) != 0
}

fn init_flag_collector(e: &mut Engine, collector: u32) {
    e.mem.set_u32(collector, FLAG_COLLECTOR_VTABLE);
    e.mem.set_u8(collector + 4, 0);
}

fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

const FLAG_COLLECTOR_VTABLE: u32 = 0x010c_ebd0;

fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

const PROFILE_SLOT: u32 = 0x0126_835c;

const TLS_GET_VALUE: u32 = 0x00fd_f044;

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

fn init_closest_contact_collector(e: &mut Engine, collector: u32) {
    let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
    e.mem.set_u32(collector, CLOSEST_CONTACT_COLLECTOR_VTABLE);
    e.mem.set_u32(collector + 4, large);
    e.mem.set_u8(collector + 8, 0);
    e.mem.set_u32(collector + 0x2c, large);
}

const CLOSEST_CONTACT_COLLECTOR_VTABLE: u32 = 0x010c_ebe0;

const LARGE_FLOAT: u32 = 0x0104_da48;

fn static_function(e: &Engine, input: u32, type_a: u32, type_b: u32, slot: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let index = u32::from(
        e.mem.u8((type_a.wrapping_add(0xd) << 5)
            .wrapping_add(dispatcher)
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(slot),
    )
}

// Typed from 00d453d0
pub fn constructor_makes_the_first_agent_for_the_bounding_volume(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), BV_AGENT_VTABLE);
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 8, contact_mgr);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let first = e.with_stack(0x10, |e, body| {
        let body = body.addr();
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let shape_b = e.mem.u32(body_b.addr());
        let type_b = shape_type(e, shape_b);
        let function = create_function(e, input.addr(), type_a, type_b);
        e.call(function, &args![body, body_b, input, contact_mgr])
            .u32()
    });
    e.mem.set_u32(this.addr() + 0xc, first);
    e.mem.set_u32(this.addr() + 0x10, 0);
    this
}

// Typed from 00d454c0
pub fn hkp_bv_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x18, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        init_flag_collector(e, collector);
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(first, 0xc, &args![body, body_b, input, collector]);
        if flag_hit(e, collector) {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            if e.mem.u32(this.addr() + 0x10) == 0 {
                let type_a = shape_type(e, child_shape);
                let shape_b = e.mem.u32(body_b.addr());
                let type_b = shape_type(e, shape_b);
                let function = create_function(e, input.addr(), type_a, type_b);
                let contact_mgr = e.mem.u32(this.addr() + 8);
                let second = e
                    .call(function, &args![body, body_b, input, contact_mgr])
                    .u32();
                e.mem.set_u32(this.addr() + 0x10, second);
            }
            let second = e.mem.u32(this.addr() + 0x10);
            e.vcall(second, 0x18, &args![body, body_b, input, output]);
        } else {
            let second = e.mem.u32(this.addr() + 0x10);
            if second != 0 {
                let owner = e.mem.u32(output.addr() + 4);
                e.vcall(second, 0x1c, &args![owner]);
                e.mem.set_u32(this.addr() + 0x10, 0);
            }
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45660
pub fn hkp_bv_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x40, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        init_closest_contact_collector(e, collector);
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(
            first,
            0x14,
            &args![body, body_b, input, collector, collector],
        );
        if e.mem.u8(collector + 8) != 0 {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            if e.mem.u32(this.addr() + 0x10) == 0 {
                let shape_b = e.mem.u32(body_b.addr());
                let type_b = shape_type(e, shape_b);
                let type_a = shape_type(e, child_shape);
                let function = create_function(e, input.addr(), type_a, type_b);
                let contact_mgr = e.mem.u32(this.addr() + 8);
                let second = e
                    .call(function, &args![body, body_b, input, contact_mgr])
                    .u32();
                e.mem.set_u32(this.addr() + 0x10, second);
            }
            let second = e.mem.u32(this.addr() + 0x10);
            e.vcall(
                second,
                0x14,
                &args![body, body_b, input, cast_collector, start_collector],
            );
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45800
pub fn static_linear_cast_goes_through_the_static_table(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    e.with_stack(0x40, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let type_b = shape_type(e, shape_b);
        let function = static_function(e, input.addr(), type_a, type_b, 0x9ac);
        init_closest_contact_collector(e, collector);
        e.call(function, &args![body, body_b, input, collector, collector]);
        if e.mem.u8(collector + 8) != 0 {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            let type_a = shape_type(e, child_shape);
            let function = static_function(e, input.addr(), type_a, type_b, 0x9ac);
            e.call(
                function,
                &args![body, body_b, input, cast_collector, start_collector],
            );
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45f80
pub fn registration_hands_the_dispatcher_both_entries(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, flag_b, type_a, type_b) in [
            (
                [0x00d4_5f30, 0x00d4_6010, 0x00d4_6050, 0x00d4_6090],
                1u8,
                1u8,
                0xffff_ffffu32,
                0x1bu32,
            ),
            (
                [0x00d4_5480, 0x00d4_5dd0, 0x00d4_5af0, 0x00d4_5800],
                0,
                1,
                0x1b,
                0xffff_ffff,
            ),
        ] {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    entry + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, flag_b);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(dispatcher),
                    Ptr::new(entry),
                    type_a as i32,
                    type_b as i32
                )
            );
        }
    });
}
