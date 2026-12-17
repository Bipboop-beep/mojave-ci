use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn rotate(rows: &[Vec4; 4], v: Vec4) -> Vec4 {
    let by_y = mul(splat(v, 1), rows[1]);
    let by_x = mul(splat(v, 0), rows[0]);
    let by_z = mul(splat(v, 2), rows[2]);
    add_lanes(add_lanes(by_y, by_x), by_z)
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}

type Vec4 = [f32; 4];

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

const LABEL_PROCESS: u32 = 0x010c_eae0;

fn sphere_buffer_size(count: i32) -> u32 {
    ((count as u32) << 4).wrapping_add(0x7f) & 0xffff_ff80
}

fn stack_reset(e: &mut Engine, top: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}

fn stack_take(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(size));
    top
}

fn transform_spheres(e: &mut Engine, rows: &[Vec4; 4], from: u32, to: u32, count: i32) {
    let mut index = count.wrapping_sub(1);
    loop {
        let offset = (index as u32) << 4;
        let sphere = load_vec(e, from.wrapping_add(offset));
        let mut moved = transform_point(rows, sphere);
        moved[3] = sphere[3];
        store_vec(e, to.wrapping_add(offset), moved);
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
}

fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}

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

const PROFILE_END: u32 = 0x010c_41f8;

// Typed from 00d31770
pub fn hkp_height_field_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let this = this.addr();
    if e.mem.u32(this + 8) != 0 && e.mem.i32(this + 0x10) > 0 {
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(this + 0xc);
            let id = e.mem.u16(data.wrapping_add((index as u32) << 1));
            if id != 0xffff {
                let manager = e.mem.u32(this + 8);
                e.vcall(manager, 0x14, &args![u32::from(id), param]);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
    e.vcall(this, 0, &args![1u32]);
}

// Typed from 00d32270
pub fn hk_height_field_ray_forwarding_collector_add_ray_hit(
    e: &mut Engine,
    this: Ptr,
    cd_body: Ptr,
    hit_info: Ptr,
) {
    let this = this.addr();
    let body_a = e.mem.u32(this + 0x40);
    let reach = -x87_quiet(e.mem.f32(this + 0x20));
    let fraction = e.mem.f32(hit_info.addr() + 0x10);
    let fraction_lane = x87_quiet_bits(fraction.to_bits());
    let motion = e.mem.u32(cd_body.addr() + 8);
    let cast_collector = e.mem.u32(this + 0x44);
    let path = load_vec(e, this + 0x30);
    let start = load_vec(e, this + 0x10);
    let point = add_lanes(mul([fraction; 4], path), start);
    let rows = load_matrix(e, motion);
    let normal_in = load_vec(e, hit_info.addr());
    let normal = rotate(&rows, normal_in);
    e.with_stack(0x28, |e, contact| {
        let contact = contact.addr();
        e.mem.set_u32(contact + 0x20, body_a);
        e.mem.set_u32(contact + 0x24, cd_body.addr());
        store_vec(e, contact + 0x10, normal);
        e.mem.set_u32(contact + 0x1c, fraction_lane);
        store_vec(e, contact, add_lanes(mul([reach; 4], normal), point));
        e.vcall(cast_collector, 4, &args![contact]);
    });
    let cast_fraction = x87_quiet(e.mem.f32(e.mem.u32(this + 0x44) + 4));
    let own_fraction = x87_quiet(e.mem.f32(this + 4));
    // `FCOM; TEST AH,0x41`: the cast collector's fraction is taken only when the collector's
    // own is above it.
    let kept = if own_fraction > cast_fraction {
        cast_fraction
    } else {
        own_fraction
    };
    e.mem.set_u32(this + 4, x87_quiet_bits(kept.to_bits()));
}

// Typed from 00d324e0
pub fn hkp_height_field_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let output = output.addr();
    profile_record(e, LABEL_PROCESS);
    let shape_a = e.mem.u32(body_a.addr());
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let (count, size, top, ids) = e.with_stack(0x40, |e, matrix| {
        let matrix = matrix.addr();
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(matrix),
                Ptr::new(motion_b),
                Ptr::new(motion_a)
            )
        );
        let count = e.mem.i32(this + 0x10);
        let size = sphere_buffer_size(count);
        let top = stack_take(e, size);
        let ids = e.mem.u32(this + 0xc);
        let spheres = e.vcall(shape_a, 0x30, &args![top]).u32();
        let rows = load_matrix(e, matrix);
        transform_spheres(e, &rows, spheres, top, count);
        (count, size, top, ids)
    });
    let results = stack_take(e, size);
    let tolerance_bits = x87_quiet_bits(e.mem.u32(input.addr() + 8));
    e.with_stack(0xc, |e, request| {
        let request = request.addr();
        e.mem.set_u32(request, top);
        e.mem.set_u32(request + 4, count as u32);
        e.mem.set_u32(request + 8, tolerance_bits);
        e.vcall(shape_b, 0x2c, &args![request, results]);
    });
    let tolerance = f32::from_bits(x87_quiet_bits(e.mem.u32(input.addr() + 8)));
    let mut remaining = count.wrapping_sub(1);
    if remaining >= 0 {
        let offset = top.wrapping_sub(results);
        let mut at = results;
        let mut id_at = ids;
        loop {
            let distance = e.mem.f32(at.wrapping_add(0xc));
            // `FCOMPP; TEST AH,5; JP`: the contact is made unless the tolerance is below the
            // distance (a NaN makes one).
            if tolerance < distance {
                let id = e.mem.u16(id_at);
                if id != 0xffff {
                    let word = e.mem.u32(output + 4);
                    let manager = e.mem.u32(this + 8);
                    e.vcall(manager, 0x14, &args![u32::from(id), word]);
                    e.mem.set_u16(id_at, 0xffff);
                }
            } else {
                let radius = x87_quiet(e.mem.f32(at.wrapping_add(offset).wrapping_add(0xc)));
                let point = e.mem.u32(output);
                let direction = load_vec(e, at);
                let centre = load_vec(e, at.wrapping_add(offset));
                let rows = load_matrix(e, motion_b);
                let moved = add_lanes(mul([-radius; 4], direction), centre);
                store_vec(e, point, transform_point(&rows, moved));
                store_vec(e, point + 0x10, rotate(&rows, direction));
                e.mem
                    .set_u32(point + 0x1c, x87_quiet_bits(distance.to_bits()));
                if e.mem.u16(id_at) == 0xffff {
                    let manager = e.mem.u32(this + 8);
                    let made = u16::from_le_bytes(
                        (e.vcall(
                            manager,
                            0xc,
                            &args![body_a, body_b, input, output, 0u32, point],
                        )
                        .u32())
                        .to_le_bytes()[..2]
                            .try_into()
                            .unwrap(),
                    );
                    e.mem.set_u16(id_at, made);
                    if made != 0xffff {
                        let next = e.mem.u32(output);
                        e.mem.set_u32(output, next.wrapping_add(0x30));
                    }
                } else {
                    let next = e.mem.u32(output);
                    e.mem.set_u32(output, next.wrapping_add(0x30));
                }
                let id = u32::from(e.mem.u16(id_at));
                e.mem.set_u32(point + 0x20, id);
            }
            at = at.wrapping_add(0x10);
            id_at = id_at.wrapping_add(2);
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
        }
    }
    stack_reset(e, results);
    stack_reset(e, top);
    profile_record(e, PROFILE_END);
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
