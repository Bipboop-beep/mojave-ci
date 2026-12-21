use super::configure::Configure;
use super::*;

fn property(e: &mut Engine, case: u32) -> Vec<u32> {
    let owner = e.mem.alloc(0x38);
    let target = e.mem.alloc(0x180);
    let data = e.mem.alloc(4);
    let bits = [
        0, 0x80000000, 0x7f801234, 0x7fffffff, 0xbf000000, 0x3fc00000, 0xc0200000, 0x7f800000,
        0x3f000000, 0xff800000,
    ][case as usize];
    e.mem.set_u32(owner + 0x2c, target);
    e.mem.set_u32(target + 0xe0, bits);
    e.mem.set_u32(target + 0xe4, bits);
    e.mem.set_u32(target + 0x44, u32::MAX);
    e.mem.set_u32(data, bits);
    for page in [0x0109_6000, 0x0101_6000, 0x0102_2000] {
        e.map(page, 4096);
    }
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0102_295c, -0.5);
    e.mem.set_f32(0x0109_6324, -1.0);
    e.mem.set_u8(owner + 8, if case == 5 { 32 } else { 0 });
    e.register_double(0x00a3_6250, move |_, _| ret(u32::from(case < 3)));
    e.register_double(0x0130_0040, move |_, _| ret(u32::from(case == 2)));
    e.register_double(0x0130_0080, move |e, a| {
        e.mem.set_u32(a[3], bits);
        ret(u32::from(case != 3))
    });
    e.map(0x0101_2000, 4096);
    e.mem.set_f64(0x0101_2060, 0.0);
    if case != 0 {
        let curve = e.mem.alloc(24);
        let vt = vtable(e, &[(0x9c, 0x0130_0080), (0xd4, 0x0130_0040)]);
        e.mem.set_u32(curve, vt);
        e.mem.set_u32(owner + 0x34, curve);
    }
    vec![owner, data]
}

fn legacy(e: &mut Engine, case: u32) -> Vec<u32> {
    let owner = e.mem.alloc(0x38);
    let stream = e.mem.alloc(0xdc);
    let block = e.mem.alloc(24);
    let previous = e.mem.alloc(24);
    let vt = vtable(e, &[(4, 0x0130_0020), (0xbc, 0x0130_0020)]);
    e.register(0x0130_0020, |_, _| ret(0));
    for ptr in [previous, block] {
        e.mem.set_u32(ptr, vt);
    }
    if case != 1 {
        e.mem.set_u32(owner + 0x34, previous);
    }
    e.mem.set_u32(
        stream + 0xd8,
        if case == 0 { 0x0a01_0068 } else { 0x0a01_0067 },
    );
    e.register(0x00a5_7630, |_, _| ret(0));
    e.register(0x00a6_3430, |_, _| ret(123));
    e.register_double(0x00aa_13e0, move |_, _| {
        ret(if case == 4 { 0 } else { block })
    });
    e.register_double(0x00a3_c340, move |_, a| {
        ret(if case == 3 { previous } else { a[0] })
    });
    e.register(0x00fd_f1c0, |_, _| ret(1));
    e.register_double(0x00fd_f1c4, move |_, _| ret(u32::from(case == 5)));
    vec![owner, stream]
}

fn fog(e: &mut Engine, case: u32) -> Vec<u32> {
    let src = e.mem.alloc(112);
    let dest = e.mem.alloc(112);
    for i in 0..4 {
        e.mem.set_u32(src + 96 + i * 4, 0x7f800001 + i);
    }
    e.register_double(0x00aa_13e0, move |_, _| {
        ret(if case == 0 { 0 } else { dest })
    });
    e.register(0x00bc_37b0, |_, a| ret(a[0]));
    e.register(0x00a5_d7a0, |_, _| ret(0));
    vec![src, 123]
}

fn hair(e: &mut Engine, case: u32) -> Vec<u32> {
    super::lighting_textures::engine(e);
    let hair = e.mem.alloc(0x180);
    for off in (0..0x180).step_by(4) {
        e.mem.set_u32(hair + off, 0xffaabbcc);
    }
    for (i, offset) in [0x104, 0x108, 0x17c].into_iter().enumerate() {
        let obj = e.mem.alloc(8);
        let vt = vtable(e, &[(4, 0x0130_0020)]);
        e.mem.set_u32(obj, vt);
        e.mem
            .set_u32(hair + offset, if case == 0 { 0 } else { obj });
        e.mem.set_u32(0x011f_426c + i as u32 * 4, 100 + i as u32);
    }
    e.register(0x0130_0020, |_, _| ret(0));
    e.register_double(0x00fd_f1c4, move |_, _| ret(case.saturating_sub(1)));
    for offset in [0xa4, 0xac, 0xd0, 0xdc, 0x100] {
        e.mem.set_u32(hair + offset, 0);
    }
    e.register(0x00b7_1720, |_, a| ret(a[0]));
    e.register(0x00b7_1410, |_, _| ret(0));
    vec![hair]
}
#[test]
fn update_emittance() {
    Diff::new(entry!(
        0x00bc_3080,
        engine_typed::shader::unplaced_b_014::emittance_mult_update(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00a3_6250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| property(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn fire_period() {
    Diff::new(entry!(
        0x00bc_3240,
        engine_typed::shader::unplaced_b_014::fire_period_get_target_float(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00a3_6250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| property(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn update_period() {
    Diff::new(entry!(
        0x00bc_3290,
        engine_typed::shader::unplaced_b_014::fire_period_update(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .family(&crt::CRT)
    .goes_by_address(&[0x00a3_6250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| property(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn strength() {
    Diff::new(entry!(
        0x00bc_34a0,
        engine_typed::shader::unplaced_b_014::refraction_strength_get_target_float(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00a3_6250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| property(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn update_strength() {
    Diff::new(entry!(
        0x00bc_34c0,
        engine_typed::shader::unplaced_b_014::refraction_strength_update(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00a3_6250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| property(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn load_controller() {
    Diff::new(entry!(
        0x00bc_3540,
        engine_typed::shader::unplaced_b_014::shader_controller_load_binary(Ptr, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00a5_7630, 0x00aa_13e0, 0x00a3_c340, 0x00a6_3430])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| legacy(e, c.word(0)))
    .expect_stops(|c| c.word(0) == 4)
    .run()
    .assert_same();
}
#[test]
fn clone_fog() {
    Diff::new(entry!(0x00bc_3830, engine_typed::shader::unplaced_b_014::volumetric_fog_create_clone(Ptr, u32) -> u32))
        .family(&shader::SHADER)
        .goes_by_address(&[0x00aa_13e0, 0x00bc_37b0, 0x00a5_d7a0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| fog(e, c.word(0)))
        .expect_stops(|c| c.word(0) == 0)
        .run()
        .assert_same();
}
#[test]
fn destroy_hair() {
    Diff::new(entry!(
        0x00bc_39f0,
        engine_typed::shader::unplaced_b_014::hair_shader_property_destroy(Ptr)
    ))
    .with(super::lighting_textures::check)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| hair(e, c.word(0)))
    .run()
    .assert_same();
}
#[test]
fn construct_hair() {
    Diff::new(entry!(0x00bc_3bb0, engine_typed::shader::unplaced_b_014::hair_shader_property_construct(Ptr) -> Ptr))
        .with(super::lighting_textures::check)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| hair(e, c.word(0)))
        .run()
        .assert_same();
}
