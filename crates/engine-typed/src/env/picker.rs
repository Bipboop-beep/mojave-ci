//! ViewCaster hit selection, shape rays and ground overrides.
//! The translation omits the exception frame and stack cookie.
use engine_core::{prelude::*, typed::leaf};
const VIEW_CASTER_FILE: u32 = 0x0104_e588;
const CAST_INPUT_SET_END: u32 = 0x004a_3f10;
const SWITCH_OBJECT: u32 = 0x011c_c628;
const LIMIT_OBJECT_GROUP: u32 = 0x011c_c61c;
const LIMIT_OBJECT_REFERENCE: u32 = 0x011c_c644;
const LIMIT_OBJECT_RAY: u32 = 0x011c_c668;
const SKIPPED_REFERENCE: u32 = 0x011d_ea3c;
const COMPARED_FORM: u32 = 0x011c_a240;
const ACTOR_SLOT_100: u32 = 0x100;
const ACTOR_SLOT_1D0: u32 = 0x1d0;
const ACTOR_SLOT_4BC: u32 = 0x4bc;
const BODY_TRANSFORM: u32 = 0x004b_4f00;
const RAY_INPUT_CONSTRUCT: u32 = 0x004a_3c20;
const WORLD_CAST_RAY_SLOT: u32 = 0xc8;
const LAST_GROUND_VALUE: u32 = 0x011c_c5ec;
const STEP_NUMBER: u32 = 0x011d_8a90;
const FLOAT_MAX: u32 = 0x0101_6970;
const CAST_RADIUS: u32 = 0x0101_3ea4;
const HIT_COLLIDABLE: u32 = 0x48;
struct Cast {
    top: u32,
    this: u32,
    world: u32,
}
impl Cast {
    fn group_distance(&self, e: &mut Engine, group: u32, collidable: u32) -> Option<f32> {
        let this = self.this;
        let at = |down: u32| self.top - down;
        let origin4 = at(0x420);
        let target4 = at(0x430);
        let ray_start = at(0x570);
        let ray_end = at(0x560);
        let transform = at(0x5c0);
        let ray_result = at(0x610);
        let ray_hit_flag = at(0x616);
        let shape_flag = at(0x615);
        typed_call!(crate::env::FAMILY,0x0063_2ca0,crate::env::cast::initialize_ray(e,Ptr::new(ray_start));inline);
        let holder = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        let word = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, Ptr::new(holder), Ptr::new(at(0x574)))
        )
        .addr();
        let filter_word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, word));
        e.mem.set_u32(at(0x550), filter_word);
        let body_transform = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4f00,
            crate::scene::unplaced_a_004::motion_member_at_10(e, crate::word_as(group))
        )
        .addr();
        typed_call!(crate::env::FAMILY,0x0063_2b40,crate::env::view::copy_transform(e,Ptr::new(transform),Ptr::new(body_transform));inline);
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(ray_start),
                Ptr::new(transform),
                Ptr::new(origin4)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(ray_end),
                Ptr::new(transform),
                Ptr::new(target4)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3d20,
            crate::cell_refs::operations::hkp_shape_ray_cast_output_construct(
                e,
                Ptr::new(ray_result)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a2d0,
            crate::havok::ray_collector::reset_hit(e, Ptr::new(ray_result))
        );
        let shape = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collidable));
        typed_call!(crate::env::FAMILY,0x0063_2c30,crate::env::cast::cast_ray(e,Ptr::new(shape),Ptr::new(shape_flag),Ptr::new(ray_start),Ptr::new(ray_result));inline);
        let flag = typed_call!(crate::env::FAMILY,0x0063_2c60,crate::env::cast::ray_hit(e,Ptr::new(ray_result),Ptr::new(ray_hit_flag));inline);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, flag)
        ) {
            Some(e.mem.f32(ray_result + 0x10))
        } else {
            None
        }
    }
}
fn counts_as_ground(e: &mut Engine, filter: u32, current_reference: u32, group: u32) -> bool {
    let mut counts = true;
    let kind = (typed_call!(
        crate::havok::FAMILY,
        0x0043_b4d0,
        crate::havok::filter::layer_of(e, Ptr::new(filter))
    ) as i32)
        .wrapping_sub(1) as u32;
    if kind <= 0x1d {
        match kind {
            0 | 12 | 16 | 17 => counts = false,
            5 => {
                if group == 0 {
                    counts = false;
                }
            }
            29 => {
                if e.vcall(current_reference, ACTOR_SLOT_100, &args![]).bool() {
                    let process = typed_call!(
                        leaf::FAMILY,
                        0x008d_8520,
                        leaf::word_at_68(e, current_reference)
                    );
                    let controller = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_06d0,
                        crate::ai::mobile_object::char_controller(e, Ptr::new(current_reference))
                    );
                    if process != 0
                        && controller != 0
                        && typed_call!(crate::env::FAMILY,0x0063_2d00,crate::env::cast::controller_state(e,Ptr::new(controller));inline)
                            == 1
                    {
                        let state = e.vcall(process, ACTOR_SLOT_4BC, &args![]).u32();
                        if state == 9 || state == 4 {
                            counts = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    counts
}
struct Ground {
    reference: u32,
    distance: f32,
    nearest: f32,
    value: u32,
    casts: i32,
}
impl Ground {
    fn consider(&mut self, e: &mut Engine, cast: &Cast, current_reference: u32, group: u32) {
        let Cast { top, this, world } = *cast;
        let at = |down: u32| top - down;
        let origin4 = at(0x420);
        let target4 = at(0x430);
        let hit = at(0x510);
        let delta = at(0x640);
        let direction4 = at(0x650);
        let projected = at(0x660);
        let offset = at(0x670);
        let ray_input = at(0x750);
        let ray_collector = at(0xa80);
        // Vector from the start to the hit, and the length
        // measured along the direction.
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, delta));
        let hit_point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                Ptr::new(delta),
                Ptr::new(hit_point),
                Ptr::new(origin4)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction4));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                Ptr::new(direction4),
                Ptr::new(target4),
                Ptr::new(origin4)
            )
        );
        typed_call!(
            crate::env::FAMILY,
            0x0062_aea0,
            crate::env::vector::normalize(e, Ptr::new(direction4))
        );
        let along = typed_call!(
            crate::env::FAMILY,
            0x0062_b0a0,
            crate::env::vector::dot(
                e,
                Ptr::new(direction4),
                Ptr::new(projected),
                Ptr::new(delta)
            )
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, Ptr::new(direction4), Ptr::new(along))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                Ptr::new(offset),
                Ptr::new(delta),
                Ptr::new(direction4)
            )
        );
        let length_source = typed_call!(
            crate::env::FAMILY,
            0x0063_0b40,
            crate::env::water::vector_length(e, offset, at(0x680))
        );
        let squared = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(length_source))
        );
        let distance = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_87d0,
            crate::cell_refs::tes_p2::fn_004587d0(e, squared)
        );

        let may_cast = self.nearest > distance && {
            let limit = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, Ptr::new(LIMIT_OBJECT_RAY))
            );
            self.casts < e.mem.i32(limit)
        };
        if may_cast {
            if self.reference != 0 && self.reference == current_reference {
                let source = typed_call!(
                    crate::env::FAMILY,
                    0x0063_0b40,
                    crate::env::water::vector_length(e, delta, at(0x6a0))
                );
                let squared = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_86d0,
                    crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(source))
                );
                self.distance = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_87d0,
                    crate::cell_refs::tes_p2::fn_004587d0(e, squared)
                );
                self.nearest = x87_quiet(distance);
            } else {
                self.casts += 1;
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3c20,
                    crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray_input))
                );
                let holder = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
                let word_pointer = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(e, Ptr::new(holder), Ptr::new(at(0x754)))
                )
                .addr();
                let word = e.mem.u32(word_pointer);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3f70,
                    crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                        e,
                        Ptr::new(ray_input),
                        word
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_d340,
                    crate::cell_refs::havok_members::copy_vector4(
                        e,
                        Ptr::new(ray_input),
                        Ptr::new(origin4)
                    )
                );
                let hit_point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3f40,
                    crate::cell_refs::operations::hk_length_call_member_default_length_vector(
                        e,
                        Ptr::new(ray_input),
                        Ptr::new(hit_point)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a70,
                    crate::cell_refs::operations::bgsdecalmanager_construct(
                        e,
                        Ptr::new(ray_collector)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3fb0,
                    crate::cell_refs::lifecycle::clear_p_all_collector(
                        e,
                        Ptr::new(ray_input),
                        Ptr::new(ray_collector)
                    )
                );
                e.vcall(world, WORLD_CAST_RAY_SLOT, &args![ray_input]);
                if typed_call!(crate::env::FAMILY,0x0063_2ce0,crate::env::cast::pick_result(e,Ptr::new(ray_input));inline)
                    == 0
                {
                    let hits = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, Ptr::new(ray_collector))
                    )
                    .addr();
                    let ray_hits =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32;
                    if ray_hits < 1 {
                        self.reference = current_reference;
                        let source = typed_call!(
                            crate::env::FAMILY,
                            0x0063_0b40,
                            crate::env::water::vector_length(e, delta, at(0xab0))
                        );
                        let squared = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_86d0,
                            crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(source))
                        );
                        self.distance = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_87d0,
                            crate::cell_refs::tes_p2::fn_004587d0(e, squared)
                        );
                        self.nearest = x87_quiet(distance);
                        self.value = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5a80,
                            crate::forms::operations::globalfunc_query_3(e, Ptr::new(group))
                        );
                    } else {
                        let hits = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0046_0140,
                            crate::dispatch::refs::at_10(e, Ptr::new(ray_collector))
                        )
                        .addr();
                        let first = typed_call!(
                            crate::forms::FAMILY,
                            0x004a_46b0,
                            crate::forms::methods::get_stride(e, Ptr::new(hits), 0i32)
                        );
                        let ray_collidable = e.mem.u32(first + 0x50);
                        let ray_object = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5820,
                            crate::forms::file_records::get_av_object_for_collidable(
                                e,
                                Ptr::new(ray_collidable)
                            )
                        );
                        let mut ray_reference = 0;
                        if ray_object != 0 {
                            ray_reference = typed_call!(
                                crate::scene::FAMILY,
                                0x0056_f930,
                                crate::scene::helpers::reference_for_3d(e, ray_object)
                            );
                        }
                        if ray_object != 0
                            && ray_reference != 0
                            && ray_reference == current_reference
                        {
                            self.reference = current_reference;
                            let source = typed_call!(
                                crate::env::FAMILY,
                                0x0063_0b40,
                                crate::env::water::vector_length(e, delta, at(0xaa0))
                            );
                            let squared = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_86d0,
                                crate::cell_refs::tes_p2::fn_004586d0(e, Ptr::new(source))
                            );
                            self.distance = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_87d0,
                                crate::cell_refs::tes_p2::fn_004587d0(e, squared)
                            );
                            self.nearest = x87_quiet(distance);
                            self.value = typed_call!(
                                crate::forms::FAMILY,
                                0x004b_5a80,
                                crate::forms::operations::globalfunc_query_3(e, Ptr::new(group))
                            );
                        }
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3bc0,
                    crate::cell_refs::operations::bgsdecalmanager_destruct_2(
                        e,
                        Ptr::new(ray_collector)
                    )
                );
            }
        }
    }
}
// Typed from 00631d60
pub fn pick(
    e: &mut Engine,
    caster: Ptr,
    start: Ptr,
    direction: Ptr,
    range: f32,
    out_distance: Ptr,
    out_flag: Ptr,
) -> u32 {
    let this = caster.addr();
    let start = start.addr();
    let direction = direction.addr();
    let out_distance = out_distance.addr();
    let out_flag = out_flag.addr();
    e.with_stack(0xb00,|e,frame|{
 let top=frame.addr()+0xb00;
 let at=|down:u32|top-down;
    let scope = at(0x1c);
    let collector = at(0x3c0);
    let end_point = at(0x3d0);
    let far_point = at(0x3dc);
    let picker = at(0x410);
    let origin4 = at(0x420);
    let target4 = at(0x430);
    let cast_input = at(0x460);
    let hit = at(0x510);
    typed_call!(crate::scene::FAMILY,0x0040_4eb0,crate::scene::helpers::scope_enter(e,Ptr::new(scope),0x10u32,1u8,VIEW_CASTER_FILE,0x9bu32));
    e.set_global(LAST_GROUND_VALUE, 0u32);
    let mut result = 0u32;
    let runs = (typed_call!(crate::dispatch::FAMILY,0x004f_1540,crate::dispatch::refs::extra_kind(e,Ptr::new(this)))!=0)
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this)) != 0
        && typed_call!(crate::env::FAMILY,0x0062_1440,crate::env::cast::caster_world(e,Ptr::new(this))) != 0;
    if runs {
        typed_call!(crate::havok::FAMILY,0x0062_0ff0,crate::havok::camera_caster::all_cd_point_collector_construct(e,collector));
        let world = typed_call!(crate::env::FAMILY,0x0062_1440,crate::env::cast::caster_world(e,Ptr::new(this)));
        let scaled = typed_call!(crate::dispatch::FAMILY,0x0045_bb20,crate::dispatch::math::times(e,Ptr::new(direction),Ptr::new(end_point),x87_quiet(range))).addr();
        typed_call!(crate::pathing::FAMILY,0x0043_9e90,crate::pathing::point::add(e,Ptr::new(start),Ptr::new(far_point),Ptr::new(scaled)));
        e.mem.set_u8(out_flag, 0);
        let max = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
        e.mem.set_u32(out_distance, max);
        typed_call!(crate::collision::FAMILY,0x00e9_8f20,crate::collision::pick_results::pick_construct(e,Ptr::new(picker),0u32,8u32));
        typed_call!(crate::env::FAMILY,0x0063_2d20,crate::env::cast::set_pick_mode(e,Ptr::new(picker),0u8);inline);
        typed_call!(crate::cell_refs::FAMILY,0x0045_8b30,crate::cell_refs::tes_p2::fn_00458b30(e,Ptr::new(picker),1u8));
        e.set_global(STEP_NUMBER, 0xdadu32);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin4));
        typed_call!(crate::dispatch::FAMILY,0x004a_3e00,crate::dispatch::math::havok_vector(e,Ptr::new(origin4),Ptr::new(start)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target4));
        typed_call!(crate::dispatch::FAMILY,0x004a_3e00,crate::dispatch::math::havok_vector(e,Ptr::new(target4),Ptr::new(far_point)));
        e.mem.set_u8(at(0x431), 0);
        typed_call!(crate::havok::FAMILY,0x0062_1290,crate::havok::camera_caster::linear_cast_input_init(e,cast_input));
        let radius = x87_quiet_bits(e.mem.u32(CAST_RADIUS));
        e.mem.set_u32(at(0x44c), radius);
        let radius = x87_quiet_bits(e.mem.u32(CAST_RADIUS));
        e.mem.set_u32(at(0x450), radius);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(cast_input), crate::word_as(target4)));
        typed_call!(crate::env::FAMILY,0x0063_2df0,crate::env::cast::set_cast_layers(e,Ptr::new(this));inline);
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        typed_call!(crate::havok::FAMILY,0x00c9_eba0,crate::havok::camera_caster::world_linear_cast(e,phantom,origin4,cast_input,collector,0u32));
        let has_hits = typed_call!(crate::havok::FAMILY,0x0062_1210,crate::havok::camera_caster::has_hits(e,collector,at(0x461)));
        if typed_call!(crate::cell_refs::FAMILY,0x0056_09f0,crate::cell_refs::fields::tesobjectrefr_read_i8(e,Ptr::new(has_hits))) {
            typed_call!(crate::havok::FAMILY,0x00ca_bad0,crate::havok::entity_simulation::hkp_all_cd_point_collector_sort_hits(e,Ptr::new(collector)));
            e.mem.set_u8(at(0x431), 1);
        }

        // Best hit so far (reference and distance), the nearest "ground"
        // candidate (reference, its distances and group value) and the
        // counters of the three limits.
        let mut best_reference = 0u32;
        let mut best_distance = x87_quiet(f32::from_bits(e.mem.u32(FLOAT_MAX)));

let mut ground=Ground{reference:0,distance:x87_quiet(e.mem.f32(FLOAT_MAX)),nearest:x87_quiet(e.mem.f32(FLOAT_MAX)),value:0,casts:0};
let cast=Cast{top,this,world};
        let switch = typed_call!(crate::game_update::FAMILY,0x0040_8d60,crate::game_update::readers::setting_byte(e,SWITCH_OBJECT));
        let rays_enabled = e.mem.u8(switch);
        let mut group_count = 0i32;
        let mut reference_count = 0i32;

        if e.mem.u8(at(0x431)) != 0 {
            e.set_global(STEP_NUMBER, 0xdaeu32);
            let mut last_reference = 0u32;
            let mut current_reference = 0u32;
            let mut last_group = 0u32;
            let mut index = 0i32;
            loop {
                let hits = typed_call!(crate::dispatch::FAMILY,0x0046_0140,crate::dispatch::refs::at_10(e,Ptr::new(collector))).addr();
                let total = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
                     as i32;
                if index >= total {
                    break;
                }
                e.set_global(STEP_NUMBER, 0xdafu32);
                let hits = typed_call!(crate::dispatch::FAMILY,0x0046_0140,crate::dispatch::refs::at_10(e,Ptr::new(collector))).addr();
                let entry = typed_call!(crate::magic::FAMILY,0x0080_7770,crate::magic::telekinesis::element_at(e,Ptr::new(hits),index as u32));
                typed_call!(crate::env::FAMILY,0x0063_2d40,crate::env::cast::copy_contact(e,Ptr::new(hit),Ptr::new(entry));inline);
                'body: {
                    let collidable = e.mem.u32(hit + HIT_COLLIDABLE);
                    if collidable == 0 {
                        break 'body;
                    }
                    e.set_global(STEP_NUMBER, 0xdb0u32);
                    let av_object = typed_call!(crate::forms::FAMILY,0x004b_5820,crate::forms::file_records::get_av_object_for_collidable(e,Ptr::new(collidable)));
                    e.set_global(STEP_NUMBER, 0xdb1u32);
                    if av_object != 0 {
                        current_reference =
                            typed_call!(crate::scene::FAMILY,0x0056_f930,crate::scene::helpers::reference_for_3d(e,av_object));
                    }
                    if current_reference == 0 || current_reference == e.mem.u32(SKIPPED_REFERENCE) {
                        break 'body;
                    }
                    // Walk from the object up to the reference's own root.
                    let mut found = 0u8;
                    let mut node = av_object;
                    let root = e.vcall(current_reference, ACTOR_SLOT_1D0, &args![]).u32();
                    while found == 0 && node != 0 && node != root {
                        let tested = u8::from(typed_call!(crate::forms::FAMILY,0x0045_6610,crate::forms::unplaced_members::flag_bit_0(e,node)));
                        found |= tested;
                        node = typed_call!(crate::ai::FAMILY,0x0096_11e0,crate::ai::actor_frame::word_at_18(e,Ptr::new(node)));
                    }
                    if found != 0 {
                        break 'body;
                    }
                    let group = typed_call!(crate::forms::FAMILY,0x004b_59f0,crate::forms::operations::globalfunc_query_in_order(e,Ptr::new(collidable)));
                    let mut interesting = false;
                    let type_value = typed_call!(crate::dispatch::FAMILY,0x0043_b540,crate::dispatch::scene::handle_3d(e,Ptr::new(collidable)));
                    typed_call!(crate::dispatch::FAMILY,0x008c_71b0,crate::dispatch::refs::store_word(e,Ptr::new(at(0x530)),type_value));
                    let type_code = typed_call!(crate::havok::FAMILY,0x0043_b4d0,crate::havok::filter::layer_of(e,Ptr::new(at(0x530)))) as i32;
                    if type_code == 1 {
                        let target =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collidable));
                        if target != 0 && typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,Ptr::new(target))).addr() == 10 {
                            interesting = true;
                        }
                    } else if type_code > 3 && type_code <= 6 {
                        interesting = true;
                    }
                    if typed_call!(
                        leaf::FAMILY,
                        0x007a_f430,
                        leaf::word_at_20(e, current_reference)
                    ) == e.mem.u32(COMPARED_FORM)
                    {
                        interesting = true;
                    }

                    if group != 0 && group != last_group && interesting {
                        last_group = group;
                        let limit = typed_call!(crate::multibound::FAMILY,0x0043_d4d0,crate::multibound::getters::setting_value(e,Ptr::new(LIMIT_OBJECT_GROUP)));
                        if group_count < e.mem.i32(limit) {
                            group_count += 1;

 if let Some(hit_distance)=cast.group_distance(e,group,collidable){
                                if best_distance > hit_distance {
                                    best_reference = current_reference;
                                    best_distance = x87_quiet(hit_distance);
                                }
                            }
                        }
                    } else {
                        e.set_global(STEP_NUMBER, 0xdb2u32);
                        if last_reference != current_reference
                            && e.vcall(current_reference, ACTOR_SLOT_1D0, &args![]).u32() != 0
                        {
                            let limit = typed_call!(crate::multibound::FAMILY,0x0043_d4d0,crate::multibound::getters::setting_value(e,Ptr::new(LIMIT_OBJECT_REFERENCE)));
                            if reference_count < e.mem.i32(limit) {
                                reference_count += 1;
                                let name =
                                    e.vcall(current_reference, ACTOR_SLOT_1D0, &args![]).u32();
                                typed_call!(crate::forms::FAMILY,0x004b_2780,crate::forms::inventory_updates::globalfunc_test_pick_set_root(e,Ptr::new(picker),Ptr::new(start),Ptr::new(direction),x87_quiet(range),Ptr::new(name),false));
                            }
                        }
                    }


 if counts_as_ground(e,at(0x530),current_reference,group)&&rays_enabled!=0&&world!=0{
 ground.consider(e,&cast,current_reference,group);
 }
                    e.set_global(STEP_NUMBER, 0xdb3u32);
                    last_reference = current_reference;
                }
                index += 1;
            }
        }

        // The nearest hit's distance is scaled by the range.
        best_distance = (f64::from(best_distance) * f64::from(range)) as f32;
        e.set_global(STEP_NUMBER, 0xdb5u32);
        let results = typed_call!(crate::scripts::FAMILY,0x0050_0940,crate::scripts::run::plus_18(e,Ptr::new(picker)));
        if typed_call!(crate::facegen::FAMILY,0x0044_edb0,crate::facegen::keyframe::word_at_10(e,Ptr::new(results))) > 0 {
            e.set_global(STEP_NUMBER, 0xdb6u32);
            let results = typed_call!(crate::scripts::FAMILY,0x0050_0940,crate::scripts::run::plus_18(e,Ptr::new(picker)));
            let entry = typed_call!(crate::dispatch::FAMILY,0x0096_8670,crate::dispatch::refs::array_item(e,Ptr::new(results),0u32));
            let picked = typed_call!(crate::cell_refs::FAMILY,0x0045_8b50,crate::cell_refs::tes_p2::fn_00458b50(e,Ptr::new(entry)));
            e.set_global(STEP_NUMBER, 0xdb7u32);
            result = typed_call!(crate::scene::FAMILY,0x0056_f930,crate::scene::helpers::reference_for_3d(e,picked));
            e.set_global(STEP_NUMBER, 0xdb8u32);
            let results = typed_call!(crate::scripts::FAMILY,0x0050_0940,crate::scripts::run::plus_18(e,Ptr::new(picker)));
            let entry = typed_call!(crate::dispatch::FAMILY,0x0096_8670,crate::dispatch::refs::array_item(e,Ptr::new(results),0u32));
            let karma = typed_call!(crate::forms::FAMILY,0x0047_c860,crate::forms::actor_base_data::karma(e,entry));
            e.mem.set_f32(out_distance, karma);
            e.set_global(STEP_NUMBER, 0xdb9u32);
            if best_distance < e.mem.f32(out_distance) {
                e.mem
                    .set_u32(out_distance, x87_quiet_bits(best_distance.to_bits()));
                result = best_reference;
            }
        } else if best_reference != 0 {
            e.mem
                .set_u32(out_distance, x87_quiet_bits(best_distance.to_bits()));
            result = best_reference;
        }

        e.set_global(STEP_NUMBER, 0xdbau32);
        if rays_enabled != 0 {
            let mut allowed = true;
            if result != 0 {
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, result));
                if form != 0 {
                    allowed = false;
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, result));
                    let kind = u32::from(typed_call!(crate::dispatch::FAMILY,0x0040_1170,crate::dispatch::form_words::byte_at_4(e,Ptr::new(form)))).wrapping_sub(0x1e);
                    if kind <= 7 {
                        match kind {
                            0 => {
                                let form = typed_call!(
                                    leaf::FAMILY,
                                    0x007a_f430,
                                    leaf::word_at_20(e, result)
                                );
                                if !typed_call!(crate::forms::FAMILY,0x0046_f070,crate::forms::fields::tesdatahandler_test_bit_1_at_a8(e,Ptr::new(form))) {
                                    allowed = true;
                                }
                            }
                            2 | 3 | 7 => allowed = true,
                            _ => {}
                        }
                    }
                }
            }
            if allowed && ground.reference != 0 && result != ground.reference {
                e.mem
                    .set_u32(out_distance, x87_quiet_bits(ground.distance.to_bits()));
                result = ground.reference;
                e.mem.set_u8(out_flag, 1);
                e.set_global(LAST_GROUND_VALUE, ground.value);
            }
        }
        typed_call!(crate::collision::FAMILY,0x00e9_8fa0,crate::collision::pick_results::pick_destruct(e,Ptr::new(picker)));
        typed_call!(crate::havok::FAMILY,0x0062_11b0,crate::havok::camera_caster::all_cd_point_collector_destructor(e,collector));
    }
    typed_call!(crate::scene::FAMILY,0x0040_4ee0,crate::scene::helpers::scope_leave(e,Ptr::new(scope)));
    result
})
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0063_1d60,pick(Ptr,Ptr,Ptr,f32,Ptr,Ptr)->u32)]
}
