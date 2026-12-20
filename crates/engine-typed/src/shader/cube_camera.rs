//! BSShader: cube camera.
use super::FAMILY;
use engine_core::prelude::*;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VTABLE: u32 = 0x010b_c470;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const POINTER_CONSTRUCT: u32 = 0x00b5_4620;

const POINTER_DESTRUCT: u32 = 0x0045_cec0;

const HALF_FIELD_OF_VIEW: u32 = 0x0103_b100;

const FAR_DISTANCE: u32 = 0x0101_8bfc;

const ACCUMULATOR_CONSTRUCTOR: u32 = 0x00b6_60d0;

const FACES: u32 = 0x118;

const OWNER: u32 = 0x114;

const POINTER_130: u32 = 0x130;

const POINTER_138: u32 = 0x138;

const ACCUMULATOR: u32 = 0x13c;

const VIEW_FRUSTUM: u32 = 0xdc;

const AXIS_011A946C: u32 = 0x011a_946c;

const AXIS_011A9478: u32 = 0x011a_9478;

const AXIS_011A9484: u32 = 0x011a_9484;

const RENDERER_011F9508: u32 = 0x011f_9508;

const CULLING_VTABLE_0101E2EC: u32 = 0x0101_e2ec;

const BACKGROUND_011A9BD0: u32 = 0x011a_9bd0;

const GREY_01017A3C: u32 = 0x0101_7a3c;

const MODE_011F91B8: u32 = 0x011f_91b8;

const IMAGE_SPACE_RENDER_00B975F0: u32 = 0x00b9_75f0;

const IMAGE_SPACE_MANAGER_011F91AC: u32 = 0x011f_91ac;

const SOURCE_011F9520: u32 = 0x011f_9520;

const COUNTER_011FF9F0: u32 = 0x011f_f9f0;

const ANGLE_01030F30: u32 = 0x0103_0f30;

const ANGLE_01030F38: u32 = 0x0103_0f38;

const ANGLE_0101FF40: u32 = 0x0101_ff40;
fn release(e: &mut Engine, object: u32) {
    let left = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn release_and_clear(e: &mut Engine, member: u32) {
    let object = e.mem.u32(member);
    if object != 0 {
        release(e, object);
        e.mem.set_u32(member, 0);
    }
}

fn release_member(e: &mut Engine, member: u32) {
    let object = e.mem.u32(member);
    if object != 0 {
        release(e, object);
    }
}

fn assign_from(e: &mut Engine, slot: u32, source: u32) {
    if e.mem.u32(slot) == e.mem.u32(source) {
        return;
    }
    release_member(e, slot);
    let new = e.mem.u32(source);
    e.mem.set_u32(slot, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
    }
}

fn update_with_zero_record(e: &mut Engine, node: u32) {
    e.with_stack(0xc, |e, record| {
        e.mem.set_u32(record.addr(), x87_store32(0.0));
        for offset in 4..9u32 {
            e.mem.set_u8(record.addr() + offset, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
        );
    });
}

fn face_bit(face: u32) -> u32 {
    match face {
        0 => 1,
        1 => 2,
        2 => 4,
        3 => 8,
        4 => 0x10,
        5 => 0x20,
        _ => 0,
    }
}

fn save_background(e: &mut Engine) -> [u32; 4] {
    let saved = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(BACKGROUND_011A9BD0 + offset));
    let renderer = e.global::<u32>(RENDERER_011F9508);
    e.with_stack(0x10, |e, local| {
        for (index, word) in saved.iter().enumerate() {
            e.mem
                .set_u32(local.addr() + 4 * u32::try_from(index).unwrap(), *word);
        }
        e.vcall(renderer, 0xb4, &args![local]);
        [0u32, 4, 8, 0xc].map(|offset| e.mem.u32(local.addr() + offset))
    })
}

fn set_grey(e: &mut Engine) {
    let value = x87_quiet_bits(e.global::<u32>(GREY_01017A3C));
    let renderer = e.global::<u32>(RENDERER_011F9508);
    e.with_stack(0x10, |e, local| {
        for (index, word) in [value, value, value, x87_store32(1.0)].iter().enumerate() {
            e.mem
                .set_u32(local.addr() + 4 * u32::try_from(index).unwrap(), *word);
        }
        e.vcall(renderer, 0xac, &args![local]);
    });
}

fn restore_background(e: &mut Engine, saved: [u32; 4]) {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    e.with_stack(0x10, |e, local| {
        for (index, word) in saved.iter().enumerate() {
            e.mem
                .set_u32(local.addr() + 4 * u32::try_from(index).unwrap(), *word);
        }
        e.vcall(renderer, 0xac, &args![local]);
    });
}

fn begin_face(e: &mut Engine, this: Ptr, face: u32) {
    let base = this.addr();
    typed_call!(FAMILY, 0x00bd_7200, set_face(e, this, face));
    let target = e.mem.u32(base + POINTER_130);
    let rendered = if target != 0 {
        e.mem.u32(target + 0x30)
    } else {
        0
    };
    e.mem.set_u32(rendered + 0x48, face);
    assign_from(e, rendered + 0x30, rendered + 4 * face + 0x4c);
    let target = e.mem.u32(base + POINTER_130);
    let group = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(target))
    );
    typed_call!(
        FAMILY,
        0x00b6_b8d0,
        crate::shader::render_targets::begin_default(e, 7, crate::word_as(group))
    );
}

fn render_face_mode_7(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let list = e.mem.u32(base + 0x134);
    if list == 0 {
        return;
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1360,
        crate::draw::speedtree::scene_light(
            e,
            0,
            crate::word_as(list),
            crate::word_as(x87_store32(1.0))
        )
    );
    let list = e.mem.u32(base + 0x134);
    assign_from(e, base + POINTER_130, list + 0x10c);
    let list = e.mem.u32(base + 0x134);
    typed_call!(FAMILY, 0x00bd_7620, accumulate(e, this, list));
}

fn make_culler(e: &mut Engine, culler: u32, camera: u32) {
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9400,
        crate::culling::process::process_new(e, crate::word_as(culler), 0)
    );
    e.mem.set_u32(culler, CULLING_VTABLE_0101E2EC);
    for offset in [0x90u32, 0xbc, 0xc0, 0xc4] {
        e.mem.set_u32(culler + offset, 0);
    }
    e.mem.set_u32(culler + 0xc, camera);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_94a0,
        crate::culling::process::set_frustum(
            e,
            crate::word_as(culler),
            crate::word_as(camera + VIEW_FRUSTUM)
        )
    );
}
// Typed from 00bd7200
pub fn set_face(e: &mut Engine, this: Ptr, face: u32) {
    let base = this.addr();
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let m32 = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let negated =
        |e: &Engine, axis: u32| [0u32, 4, 8].map(|offset| x87_store32(-ld(e, axis + offset)));
    let position = base + 0x8c;
    let moved = |e: &Engine, axis: u32, subtract: bool| {
        [0u32, 4, 8].map(|offset| {
            let value = if subtract {
                x87_sub(ld(e, position + offset), m32(e, axis + offset))
            } else {
                x87_add(ld(e, position + offset), m32(e, axis + offset))
            };
            x87_store32(value)
        })
    };
    let (point, up) = match face {
        0 => (
            moved(e, AXIS_011A946C, true),
            Some(negated(e, AXIS_011A9478)),
        ),
        1 => {
            let up = negated(e, AXIS_011A9478);
            let x = x87_add(ld(e, AXIS_011A946C), m32(e, position));
            let y = x87_add(ld(e, position + 4), m32(e, AXIS_011A946C + 4));
            let z = x87_add(ld(e, position + 8), m32(e, AXIS_011A946C + 8));
            ([x, y, z].map(x87_store32), Some(up))
        }
        2 => (moved(e, AXIS_011A9478, true), None),
        3 => (
            moved(e, AXIS_011A9478, false),
            Some(negated(e, AXIS_011A9484)),
        ),
        4 => (
            moved(e, AXIS_011A9484, true),
            Some(negated(e, AXIS_011A9478)),
        ),
        5 => (
            moved(e, AXIS_011A9484, false),
            Some(negated(e, AXIS_011A9478)),
        ),
        _ => return,
    };
    e.with_stack(0x18, |e, local| {
        let point_at = local.addr();
        for (index, word) in point.iter().enumerate() {
            e.mem
                .set_u32(point_at + 4 * u32::try_from(index).unwrap(), *word);
        }
        let up_at = match up {
            Some(up) => {
                for (index, word) in up.iter().enumerate() {
                    e.mem
                        .set_u32(point_at + 0xc + 4 * u32::try_from(index).unwrap(), *word);
                }
                point_at + 0xc
            }
            None => AXIS_011A9484,
        };
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_01b0,
            crate::nimain::camera::look_at_world_point(
                e,
                crate::word_as(base),
                crate::word_as(point_at),
                crate::word_as(up_at)
            )
        );
    });
}

// Typed from 00bd74a0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for face in 0..6 {
        release_and_clear(e, base + FACES + 4 * face);
    }
    release_and_clear(e, base + POINTER_130);
    release_and_clear(e, base + ACCUMULATOR);
    release_member(e, base + ACCUMULATOR);
    release_member(e, base + POINTER_138);
    release_member(e, base + POINTER_130);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FACES),
            4,
            crate::word_as(6u32),
            crate::word_as(POINTER_DESTRUCT)
        )
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_fae0,
        crate::geometry::nimain_objects::av_object_construct(e, crate::word_as(this))
    );
}

// Typed from 00bd7620
pub fn accumulate(e: &mut Engine, this: Ptr, object: u32) {
    if object == 0 {
        return;
    }
    let base = this.addr();
    let column = |e: &Engine, first: u32| {
        [0u32, 0xc, 0x18].map(|step| x87_quiet_bits(e.mem.u32(base + first + step)))
    };
    let third = column(e, 0x70);
    let second = column(e, 0x6c);
    let first = column(e, 0x68);
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let mode = e.mem.u32(renderer + 0x200);
    if (mode == 1 || mode == 2) && e.mem.u8(renderer + 0x208) == 1 {
        e.with_stack(0x24, |e, local| {
            let at = local.addr();
            for (index, word) in first.iter().chain(&second).chain(&third).enumerate() {
                e.mem.set_u32(at + 4 * u32::try_from(index).unwrap(), *word);
            }
            e.vcall(
                renderer,
                0x18c,
                &args![
                    base + 0x8c,
                    at,
                    at + 0xc,
                    at + 0x18,
                    base + 0xdc,
                    base + 0x100
                ],
            );
        });
    }
    let accumulator = e.mem.u32(base + ACCUMULATOR);
    e.vcall(accumulator, 0x8c, &args![this]);
    let accumulator = e.mem.u32(base + ACCUMULATOR);
    e.mem.set_u8(accumulator + 0x84, 1);
    e.with_stack(0x90, |e, culler| {
        let culler = culler.addr();
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9400,
            crate::culling::process::process_new(e, crate::word_as(culler), 0)
        );
        update_with_zero_record(e, base);
        e.mem.set_u32(culler + 0xc, base);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_94a0,
            crate::culling::process::set_frustum(
                e,
                crate::word_as(culler),
                crate::word_as(base + VIEW_FRUSTUM)
            )
        );
        typed_call!(
            crate::lights::FAMILY,
            0x00b9_d020,
            crate::lights::scene_light::cull_geometries(
                e,
                crate::word_as(object),
                crate::word_as(culler)
            )
        );
        let accumulator = e.mem.u32(base + ACCUMULATOR);
        e.vcall(accumulator, 0x90, &args![]);
        let accumulator = e.mem.u32(base + ACCUMULATOR);
        if e.mem.u32(accumulator + 4) < 2 {
            e.call(INTERLOCKED_INCREMENT, &args![accumulator + 4]);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a6_93e0,
            crate::scene::frame::culling_process_base(e, crate::word_as(culler))
        );
    });
}

// Typed from 00bd77c0
pub fn render_faces(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let saved = save_background(e);
    let mode_7 = e.global::<u32>(MODE_011F91B8) == 7;
    let mut mask = 0;
    if mode_7 {
        mask = u32::from(e.mem.u16(e.mem.u32(base + 0x134) + 0x110));
        set_grey(e);
    }
    for face in 0..6u32 {
        begin_face(e, this, face);
        if face_bit(face) & mask & 0xffff == 0 {
            update_with_zero_record(e, base);
            if e.global::<u32>(MODE_011F91B8) == 7 {
                render_face_mode_7(e, this);
            } else if e.mem.u32(base + POINTER_138) != 0 {
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                if e.mem.u32(accumulator + 4) == 1 {
                    e.call(INTERLOCKED_INCREMENT, &args![accumulator + 4]);
                }
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                e.vcall(accumulator, 0x8c, &args![this]);
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                e.mem.set_u8(accumulator + 0x84, 1);
                e.with_stack(0xc8, |e, culler| {
                    let culler = culler.addr();
                    make_culler(e, culler, base);
                    assign_from(e, culler + 0xc4, base + ACCUMULATOR);
                    let scene = e.mem.u32(base + POINTER_138);
                    typed_call!(FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(this), crate::word_as(scene), crate::word_as(culler)));
                    let accumulator = e.mem.u32(base + ACCUMULATOR);
                    typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e,crate::word_as(this), crate::word_as(accumulator)); words this, accumulator, 0u32);
                    if e.mem.u32(culler + 0xc4) != 0 {
                        release_member(e, culler + 0xc4);
                        e.mem.set_u32(culler + 0xc4, 0);
                    }
                    typed_call!(crate::scene::FAMILY, 0x004a_0f60, crate::scene::frame::culling_process_destruct(e, crate::word_as(culler)));
                });
            }
        }
        typed_call!(
            FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
    }
    restore_background(e, saved);
}

// Typed from 00bd7bb0
pub fn render_selected(e: &mut Engine, this: Ptr, selected: u32) {
    let base = this.addr();
    let saved = save_background(e);
    let accumulator = e.mem.u32(base + ACCUMULATOR);
    let mut mask = 0;
    if e.mem.u32(accumulator + 0x19c) == 7 {
        mask = u32::from(e.mem.u16(e.mem.u32(base + 0x134) + 0x110));
        set_grey(e);
    }
    for face in 0..6u32 {
        if selected != u32::MAX && face != selected {
            continue;
        }
        begin_face(e, this, face);
        if face_bit(face) & mask & 0xffff == 0 {
            update_with_zero_record(e, base);
            if e.global::<u32>(MODE_011F91B8) == 7 {
                render_face_mode_7(e, this);
            } else if e.mem.u32(base + POINTER_138) != 0 {
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                let raised = e.mem.u32(accumulator + 4) == 1;
                if raised {
                    e.call(INTERLOCKED_INCREMENT, &args![accumulator + 4]);
                }
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                e.vcall(accumulator, 0x8c, &args![this]);
                let accumulator = e.mem.u32(base + ACCUMULATOR);
                e.mem.set_u8(accumulator + 0x84, 1);
                e.with_stack(0xc8, |e, culler| {
                    let culler = culler.addr();
                    make_culler(e, culler, base);
                    let accumulator = e.mem.u32(base + ACCUMULATOR);
                    typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culler), crate::word_as(accumulator)));
                    let scene = e.mem.u32(base + POINTER_138);
                    typed_call!(FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(this), crate::word_as(scene), crate::word_as(culler)));
                    let accumulator = e.mem.u32(base + ACCUMULATOR);
                    typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e,crate::word_as(this), crate::word_as(accumulator)); words this, accumulator, 0u32);
                    if e.mem.u32(culler + 0xc4) != 0 {
                        release_member(e, culler + 0xc4);
                        e.mem.set_u32(culler + 0xc4, 0);
                    }
                    if raised {
                        let accumulator = e.mem.u32(base + ACCUMULATOR);
                        release(e, accumulator);
                    }
                    typed_call!(crate::scene::FAMILY, 0x004a_0f60, crate::scene::frame::culling_process_destruct(e, crate::word_as(culler)));
                });
            }
        }
        typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(1u32), 1); words 1u32, 1u32);
        typed_call!(
            FAMILY,
            0x00b9_7ff0,
            crate::shader::state::set_blend(e, 6, 7, 0)
        );
        let word = e.global::<u32>(SOURCE_011F9520);
        e.with_stack(0x90, |e, param| {
            let param = param.addr();
            typed_call!(FAMILY, 0x00b8_a9e0, crate::shader::effect_parameters::construct(e, crate::word_as(param)));
            let manager = e.global::<u32>(IMAGE_SPACE_MANAGER_011F91AC);
            let renderer = e.global::<u32>(RENDERER_011F9508);
            typed_call!(FAMILY, 0x00b8_ab10, crate::shader::effect_parameters::init_map(e, crate::word_as(param), 2, 0));
            let angle = match face {
                0 => Some(x87_load64(e.global::<u64>(ANGLE_01030F30))),
                1 => Some(x87_load64(e.global::<u64>(ANGLE_01030F38))),
                2 => Some(0.0),
                3 => Some(x87_load64(e.global::<u64>(ANGLE_0101FF40))),
                _ => None,
            };
            if let Some(angle) = angle {
                let sine = typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e, angle));
                let sine = x87_quiet_bits(x87_store32(sine));
                let cosine = typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e, angle));
                let cosine = x87_quiet_bits(x87_store32(cosine));
                typed_call!(FAMILY, 0x00b8_a760, crate::shader::effect_parameters::set_vertex(e, crate::word_as(param), 0, crate::word_as(cosine), crate::word_as(sine), crate::word_as(0u32), crate::word_as(0u32)));
                let minus_sine = x87_store32(-x87_load32(sine));
                typed_call!(FAMILY, 0x00b8_a760, crate::shader::effect_parameters::set_vertex(e, crate::word_as(param), 1, crate::word_as(minus_sine), crate::word_as(cosine), crate::word_as(0u32), crate::word_as(0u32)));
            }
            if face <= 4 {
                let target = e.mem.u32(base + POINTER_130);
                e.call(
                    IMAGE_SPACE_RENDER_00B975F0,
                    &args![manager, 0x2fu32, renderer, word, target, param, 0u32],
                );
            }
            let count: u32 = e.global(COUNTER_011FF9F0);
            e.set_global(COUNTER_011FF9F0, count.wrapping_sub(1));
            typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(0u32), 0); words 0u32, 0u32);
            typed_call!(FAMILY, 0x00b6_b790, crate::shader::render_targets::leave_mode(e));
            typed_call!(FAMILY, 0x00b8_a8e0, crate::shader::effect_parameters::delete(e, crate::word_as(param)));
        });
    }
    restore_background(e, saved);
}

// Typed from 00bd8290
pub fn construct(e: &mut Engine, this: Ptr, owner: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_12f0,
        crate::culling::camera::camera_new(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + FACES,
            4u32,
            6u32,
            POINTER_CONSTRUCT,
            POINTER_DESTRUCT
        ],
    );
    e.mem.set_u32(base + POINTER_130, 0);
    e.mem.set_u32(base + POINTER_138, 0);
    e.mem.set_u32(base + ACCUMULATOR, 0);
    e.mem.set_u32(base + OWNER, owner);
    for face in 0..6 {
        release_and_clear(e, base + FACES + 4 * face);
    }
    release_and_clear(e, base + POINTER_130);
    release_and_clear(e, base + POINTER_138);
    e.with_stack(0x1c, |e, frustum| {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, crate::word_as(frustum), 0)
        );
        let angle = f64::from_bits(e.global::<u64>(HALF_FIELD_OF_VIEW));
        let tangent = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a5d0,
            crate::crt::trig::ci_tan(e, angle)
        );
        let tangent = x87_store32(tangent);
        let tangent = x87_store32(x87_load32(tangent));
        let negative = x87_store32(-x87_load32(tangent));
        let negative = x87_quiet_bits(negative);
        let f = frustum.addr();
        e.mem.set_u32(f, negative);
        e.mem.set_u32(f + 0xc, negative);
        e.mem.set_u32(f + 4, x87_quiet_bits(tangent));
        e.mem.set_u32(f + 8, x87_quiet_bits(tangent));
        e.mem.set_u32(f + 0x10, 1.0f32.to_bits());
        e.mem
            .set_u32(f + 0x14, x87_quiet_bits(e.global::<u32>(FAR_DISTANCE)));
        let bytes = e.mem.bytes(f, 0x1c);
        e.mem.write(base + VIEW_FRUSTUM, &bytes);
    });
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x280)
    );
    let accumulator = if block == 0 {
        0
    } else {
        e.call(
            ACCUMULATOR_CONSTRUCTOR,
            &args![block, 0x63u32, 1u32, 0x2f7u32],
        )
        .u32()
    };
    let old = e.mem.u32(base + ACCUMULATOR);
    if old != accumulator {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(base + ACCUMULATOR, accumulator);
        if accumulator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![accumulator + 4]);
        }
    }
    this
}
