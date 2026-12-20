//! Static passes share texture stage layouts, program slots and render states. Each setup
//! holds the stage and pass references in adjacent stack words, even across program calls.
use super::{
    bs_shader::{assign_pointer, clear_pass, pass_render_state, release_held_pass, stage_release},
    decal::hold_pass,
    FAMILY,
};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, ptr::Ptr, typed_call, AbiFn, Engine};

// Typed from 00be2290
pub fn delete_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        crate::nimain::helpers::ni_sized_delete(e, this.addr(), 0x6c);
    }
    this
}

#[derive(Clone, Copy)]
struct Slots(u32);
impl Slots {
    fn pass(self, e: &Engine) -> u32 {
        e.mem.u32(self.0 + 4)
    }
    fn stage(self, e: &Engine) -> u32 {
        e.mem.u32(self.0)
    }
    fn acquire(self, e: &mut Engine, global: u32) {
        let pass = e.global::<u32>(global);
        e.mem.set_u32(self.0 + 4, pass);
        hold_pass(e, pass);
    }
    fn switch(self, e: &mut Engine, global: u32) {
        let old = self.pass(e);
        if old != e.global::<u32>(global) {
            release_held_pass(e, old);
            self.acquire(e, global);
        }
    }
    fn replace(self, e: &mut Engine, global: u32) {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_53c0,
            crate::shader::effect_passes::assign_pass(
                e,
                crate::word_as(self.0 + 4),
                crate::word_as(global)
            )
        );
    }
    fn assign(self, e: &mut Engine, offset: u32, global: u32) {
        let object = e.global::<u32>(global);
        assign_pointer(e, self.pass(e) + offset, object);
    }
    fn pixel(self, e: &mut Engine, global: u32) {
        let pass = self.pass(e);
        let shader = e.global::<u32>(global);
        typed_call!(
            FAMILY,
            0x00b8_0600,
            super::splatter::set_pixel_shader(e, Ptr::new(pass), Ptr::new(shader))
        );
    }
    fn vertex(self, e: &mut Engine, global: u32) {
        let pass = self.pass(e);
        let shader = e.global::<u32>(global);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b7_9950,
            crate::dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                e,
                Ptr::new(pass),
                Ptr::new(shader)
            )
        );
    }
    fn filter(self, e: &mut Engine) {
        let mode = u32::from(!matches!(e.global::<u32>(0x011f_91b0), 1 | 2));
        let stages = e.mem.u32(self.pass(e) + 0x24);
        let target = e.mem.u32(stages + 0x18);
        typed_call!(
            FAMILY,
            0x00e7_def0,
            super::state::set_filter_mode(e, Ptr::new(target), mode)
        );
    }
    fn states(self, e: &mut Engine, states: &[(u32, u32)]) {
        for &(state, value) in states {
            pass_render_state(e, self.pass(e), state, value);
        }
    }
    fn stage_texture(self, e: &mut Engine, global: u32, enabled: bool) {
        let texture = e.global::<u32>(global);
        e.mem.set_u32(self.stage(e) + 8, texture);
        if enabled {
            e.mem.set_u32(self.stage(e) + 12, 1);
        }
    }
    fn new_stage(self, e: &mut Engine) {
        typed_call!(
            FAMILY,
            0x00e7_edf0,
            super::d3d_shader_declaration::create_new_stage(e, Ptr::new(self.0))
        );
    }
    fn configure(self, e: &mut Engine, index: u32, kind: u32, mode: u32) {
        let stage = self.stage(e);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), crate::word_as(kind), crate::word_as(mode), crate::word_as(1u32)); words stage, index, kind, mode, 1u32);
    }
    fn address_mode(self, e: &mut Engine, mode: u32) {
        let stage = self.stage(e);
        typed_call!(
            FAMILY,
            0x00e7_de90,
            super::state::set_address_modes(e, Ptr::new(stage), mode)
        );
    }
    fn attach(self, e: &mut Engine, position: Option<u32>) {
        let pass = self.pass(e);
        let stage = self.stage(e);
        let index = position.unwrap_or_else(|| e.mem.u32(pass + 0x14));
        typed_call!(
            FAMILY,
            0x00e8_02b0,
            super::d3d_pass::set_stage(e, Ptr::new(pass), index, Ptr::new(stage))
        );
    }
    fn append(self, e: &mut Engine, count: u32) {
        for index in 0..count {
            self.new_stage(e);
            self.configure(e, index, 1, 2);
            self.attach(e, None);
        }
    }
}

fn pixel_table(e: &Engine) -> u32 {
    let index = if e.global::<u32>(0x011f_91b0) == 3 {
        e.global::<u32>(0x011f_948c)
    } else {
        0
    };
    0x011f_dd68u32.wrapping_add(index.wrapping_mul(8))
}

// Typed from 00be22b0
pub fn setup_be22b0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e01c);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        states_e01c(e, s);
        e.set_global::<u32>(0x011f_cca4, 0x800);
        e.set_global::<u32>(0x011f_c0c4, 4);
        s.switch(e, 0x011f_e158);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cde0, 0);
        e.set_global::<u32>(0x011f_c200, 4);
        s.switch(e, 0x011f_e17c);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de64);
        s.assign(e, 0x44, 0x011f_dd5c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce04, 0x0042_0304);
        e.set_global::<u32>(0x011f_c224, 4);
        e.set_global::<u32>(0x011f_b644, 0x0002_0304);
        s.switch(e, 0x011f_e180);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_ddcc);
        s.assign(e, 0x44, 0x011f_dd60);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce08, 0x300);
        e.set_global::<u32>(0x011f_c228, 4);
        s.switch(e, 0x011f_e184);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dff4);
        s.assign(e, 0x44, 0x011f_dd64);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce0c, 0x300);
        e.set_global::<u32>(0x011f_c22c, 4);
        s.switch(e, 0x011f_e15c);
        stages_e15c(e, s);
        s.assign(e, 0x5c, 0x011f_dde8);
        s.assign(e, 0x44, 0x011f_dad8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cde4, 0);
        e.set_global::<u32>(0x011f_c204, 0x14);
        e.set_global::<u32>(0x011f_aa44, 4);
        s.switch(e, 0x011f_e160);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_cde8, 0);
        e.set_global::<u32>(0x011f_c208, 4);
        s.switch(e, 0x011f_e164);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dde8);
        s.assign(e, 0x44, 0x011f_dad8);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_cdec, 0);
        e.set_global::<u32>(0x011f_c20c, 0x14);
        e.set_global::<u32>(0x011f_aa4c, 4);
        s.switch(e, 0x011f_e168);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de04);
        s.assign(e, 0x44, 0x011f_da48);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cdf0, 0x800);
        e.set_global::<u32>(0x011f_c210, 4);
        s.switch(e, 0x011f_e16c);
        stages_e15c(e, s);
        s.assign(e, 0x5c, 0x011f_de54);
        s.assign(e, 0x44, 0x011f_dad8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cdf4, 0x800);
        e.set_global::<u32>(0x011f_c214, 0x14);
        e.set_global::<u32>(0x011f_aa54, 4);
        s.switch(e, 0x011f_e170);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de04);
        s.assign(e, 0x44, 0x011f_da48);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_cdf8, 0x800);
        e.set_global::<u32>(0x011f_c218, 4);
        s.switch(e, 0x011f_e174);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_de54);
        s.assign(e, 0x44, 0x011f_dad8);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_cdfc, 0x800);
        e.set_global::<u32>(0x011f_c21c, 0x14);
        e.set_global::<u32>(0x011f_aa5c, 4);
        s.switch(e, 0x011f_eb50);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dde8);
        s.assign(e, 0x44, 0x011f_dadc);
        states_eb50(e, s);
        e.set_global::<u32>(0x011f_d7d8, 0);
        e.set_global::<u32>(0x011f_cbf8, 0x14);
        e.set_global::<u32>(0x011f_b438, 4);
        s.switch(e, 0x011f_eb54);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de54);
        s.assign(e, 0x44, 0x011f_dadc);
        states_eb50(e, s);
        e.set_global::<u32>(0x011f_d7dc, 0x800);
        e.set_global::<u32>(0x011f_cbfc, 0x14);
        e.set_global::<u32>(0x011f_b43c, 4);
        s.switch(e, 0x011f_e048);
        s.assign(e, 0x5c, 0x011f_dde8);
        s.assign(e, 0x44, 0x011f_dae0);
        states_eb50(e, s);
        e.set_global::<u32>(0x011f_ccd0, 0);
        e.set_global::<u32>(0x011f_c0f0, 0x14);
        e.set_global::<u32>(0x011f_a930, 4);
        s.switch(e, 0x011f_e04c);
        s.assign(e, 0x5c, 0x011f_de54);
        s.assign(e, 0x44, 0x011f_dae0);
        states_eb50(e, s);
        e.set_global::<u32>(0x011f_ccd4, 0x800);
        e.set_global::<u32>(0x011f_c0f4, 0x14);
        e.set_global::<u32>(0x011f_a934, 4);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be39e0
pub fn setup_be39e0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e188);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb0);
        s.assign(e, 0x44, 0x011f_da6c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce10, 0x80);
        e.set_global::<u32>(0x011f_c230, 0xc);
        s.switch(e, 0x011f_e18c);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb8);
        s.assign(e, 0x44, 0x011f_da7c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce14, 0x80);
        e.set_global::<u32>(0x011f_c234, 0xc);
        s.switch(e, 0x011f_e1f4);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb4);
        s.assign(e, 0x44, 0x011f_da70);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce7c, 0x380);
        e.set_global::<u32>(0x011f_c29c, 0xc);
        e.set_global::<u32>(0x011f_b6bc, 0x300);
        s.switch(e, 0x011f_e1f8);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddbc);
        s.assign(e, 0x44, 0x011f_da80);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce80, 0x380);
        e.set_global::<u32>(0x011f_c2a0, 0xc);
        e.set_global::<u32>(0x011f_b6c0, 0x300);
        s.switch(e, 0x011f_e190);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddb0);
        s.assign(e, 0x44, 0x011f_da9c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce18, 0x80);
        e.set_global::<u32>(0x011f_c238, 0x1c);
        e.set_global::<u32>(0x011f_aa78, 4);
        s.switch(e, 0x011f_e194);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddb8);
        s.assign(e, 0x44, 0x011f_daac);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce1c, 0x80);
        e.set_global::<u32>(0x011f_c23c, 0x1c);
        e.set_global::<u32>(0x011f_aa7c, 4);
        s.switch(e, 0x011f_e1fc);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddb4);
        s.assign(e, 0x44, 0x011f_daa0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce84, 0x380);
        e.set_global::<u32>(0x011f_c2a4, 0xc);
        e.set_global::<u32>(0x011f_b6c4, 0x300);
        s.switch(e, 0x011f_e200);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddbc);
        s.assign(e, 0x44, 0x011f_dab0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce88, 0x380);
        e.set_global::<u32>(0x011f_c2a8, 0xc);
        e.set_global::<u32>(0x011f_b6c8, 0x300);
        s.switch(e, 0x011f_e198);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_ddc0);
        s.assign(e, 0x44, 0x011f_da8c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce20, 0x80);
        e.set_global::<u32>(0x011f_c240, 0xc);
        s.switch(e, 0x011f_e19c);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb0);
        s.assign(e, 0x44, 0x011f_da74);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce24, 0x80);
        e.set_global::<u32>(0x011f_c244, 0xc);
        s.switch(e, 0x011f_e1a0);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb8);
        s.assign(e, 0x44, 0x011f_da84);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce28, 0x80);
        e.set_global::<u32>(0x011f_c248, 0xc);
        s.switch(e, 0x011f_e204);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddb4);
        s.assign(e, 0x44, 0x011f_da78);
        states_e204(e, s);
        e.set_global::<u32>(0x011f_ce8c, 0x380);
        e.set_global::<u32>(0x011f_c2ac, 0xc);
        e.set_global::<u32>(0x011f_b6cc, 0x300);
        s.switch(e, 0x011f_e208);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddbc);
        s.assign(e, 0x44, 0x011f_da88);
        states_e204(e, s);
        e.set_global::<u32>(0x011f_ce90, 0x380);
        e.set_global::<u32>(0x011f_c2b0, 0xc);
        e.set_global::<u32>(0x011f_b6d0, 0x300);
        s.switch(e, 0x011f_e1a4);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddb0);
        s.assign(e, 0x44, 0x011f_daa4);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce2c, 0x80);
        e.set_global::<u32>(0x011f_c24c, 0x1c);
        e.set_global::<u32>(0x011f_aa8c, 4);
        s.switch(e, 0x011f_e1a8);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_ddb8);
        s.pixel(e, 0x011f_dab4);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce30, 0x80);
        e.set_global::<u32>(0x011f_c250, 0x1c);
        e.set_global::<u32>(0x011f_aa90, 4);
        s.switch(e, 0x011f_e20c);
        stages_e198(e, s);
        s.vertex(e, 0x011f_ddc4);
        s.pixel(e, 0x011f_da90);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce94, 0x380);
        e.set_global::<u32>(0x011f_c2b4, 0xc);
        e.set_global::<u32>(0x011f_b6d4, 0x300);
        s.switch(e, 0x011f_e1ac);
        stages_e198(e, s);
        s.vertex(e, 0x011f_ddc0);
        s.pixel(e, 0x011f_da94);
        states_e1ac(e, s);
        e.set_global::<u32>(0x011f_ce34, 0x80);
        e.set_global::<u32>(0x011f_c254, 0xc);
        clear_pass(e, 0x011f_e1b0);
        clear_pass(e, 0x011f_e218);
        s.switch(e, 0x011f_e1b4);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de2c);
        s.pixel(e, 0x011f_da6c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce3c, 0x880);
        e.set_global::<u32>(0x011f_c25c, 0xc);
        s.switch(e, 0x011f_e1b8);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de30);
        s.pixel(e, 0x011f_da7c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce40, 0x880);
        e.set_global::<u32>(0x011f_c260, 0xc);
        s.switch(e, 0x011f_e21c);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de34);
        s.pixel(e, 0x011f_da70);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cea4, 0xb80);
        e.set_global::<u32>(0x011f_c2c4, 0xc);
        e.set_global::<u32>(0x011f_b6e4, 0x300);
        s.switch(e, 0x011f_e220);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de38);
        s.pixel(e, 0x011f_da80);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cea8, 0xb80);
        e.set_global::<u32>(0x011f_c2c8, 0xc);
        e.set_global::<u32>(0x011f_b6e8, 0x300);
        s.switch(e, 0x011f_e1bc);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de2c);
        s.pixel(e, 0x011f_da9c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce44, 0x880);
        e.set_global::<u32>(0x011f_c264, 0x1c);
        e.set_global::<u32>(0x011f_aaa4, 4);
        s.switch(e, 0x011f_e224);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de34);
        s.pixel(e, 0x011f_daa0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ceac, 0xb80);
        e.set_global::<u32>(0x011f_c2cc, 0x1c);
        e.set_global::<u32>(0x011f_b6ec, 0x300);
        e.set_global::<u32>(0x011f_ab0c, 4);
        s.switch(e, 0x011f_e228);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de38);
        s.pixel(e, 0x011f_dab0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ceac, 0xb80);
        e.set_global::<u32>(0x011f_c2cc, 0x1c);
        e.set_global::<u32>(0x011f_b6ec, 0x300);
        e.set_global::<u32>(0x011f_ab0c, 4);
        s.switch(e, 0x011f_e1c4);
        stages_e198(e, s);
        s.vertex(e, 0x011f_de3c);
        s.pixel(e, 0x011f_da8c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce4c, 0x880);
        e.set_global::<u32>(0x011f_c26c, 0xc);
        s.switch(e, 0x011f_e234);
        stages_e198(e, s);
        s.vertex(e, 0x011f_de40);
        s.pixel(e, 0x011f_da90);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cebc, 0xb80);
        e.set_global::<u32>(0x011f_c2dc, 0xc);
        e.set_global::<u32>(0x011f_b6fc, 0x300);
        s.switch(e, 0x011f_e1c8);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de2c);
        s.pixel(e, 0x011f_da74);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce50, 0x880);
        e.set_global::<u32>(0x011f_c270, 0xc);
        s.switch(e, 0x011f_e1cc);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de30);
        s.pixel(e, 0x011f_da84);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce54, 0x880);
        e.set_global::<u32>(0x011f_c274, 0xc);
        s.switch(e, 0x011f_e22c);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de34);
        s.pixel(e, 0x011f_da78);
        states_e204(e, s);
        e.set_global::<u32>(0x011f_ceb4, 0xb80);
        e.set_global::<u32>(0x011f_c2d4, 0xc);
        e.set_global::<u32>(0x011f_b6f4, 0x300);
        s.switch(e, 0x011f_e230);
        stages_e164(e, s);
        s.vertex(e, 0x011f_de38);
        s.pixel(e, 0x011f_da88);
        states_e204(e, s);
        e.set_global::<u32>(0x011f_ceb8, 0xb80);
        e.set_global::<u32>(0x011f_c2d8, 0xc);
        e.set_global::<u32>(0x011f_b6f8, 0x300);
        s.switch(e, 0x011f_e1d0);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de2c);
        s.pixel(e, 0x011f_daa4);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce58, 0x880);
        e.set_global::<u32>(0x011f_c278, 0x1c);
        e.set_global::<u32>(0x011f_aab8, 4);
        s.switch(e, 0x011f_e1d4);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de30);
        s.pixel(e, 0x011f_dab4);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce5c, 0x880);
        e.set_global::<u32>(0x011f_c27c, 0x1c);
        e.set_global::<u32>(0x011f_aabc, 4);
        s.switch(e, 0x011f_e1d8);
        stages_e1d8(e, s);
        s.vertex(e, 0x011f_de3c);
        s.pixel(e, 0x011f_da94);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ce60, 0x880);
        e.set_global::<u32>(0x011f_c280, 0xc);
        e.set_global::<u32>(0x011f_aac0, 4);
        s.switch(e, 0x011f_e238);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de34);
        s.pixel(e, 0x011f_daa8);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_cec0, 0xb80);
        e.set_global::<u32>(0x011f_c2e0, 0x1c);
        e.set_global::<u32>(0x011f_b700, 0x300);
        e.set_global::<u32>(0x011f_ab20, 4);
        s.switch(e, 0x011f_e23c);
        stages_e190(e, s);
        s.vertex(e, 0x011f_de38);
        s.pixel(e, 0x011f_dab8);
        states_e19c(e, s);
        e.set_global::<u32>(0x011f_ab24, 4);
        e.set_global::<u32>(0x011f_cec4, 0xb80);
        e.set_global::<u32>(0x011f_c2e4, 0x1c);
        e.set_global::<u32>(0x011f_b704, 0x300);
        clear_pass(e, 0x011f_e1dc);
        clear_pass(e, 0x011f_e240);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be7420
pub fn setup_be7420(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e1e8);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_ddc8);
        s.assign(e, 0x44, 0x011f_dabc);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce70, 0x80);
        e.set_global::<u32>(0x011f_c290, 0xc);
        s.switch(e, 0x011f_e1ec);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_de44);
        s.assign(e, 0x44, 0x011f_dabc);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ce74, 0x880);
        e.set_global::<u32>(0x011f_c294, 0xc);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be78e0
pub fn setup_be78e0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e4a8);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd98);
        s.assign(e, 0x44, 0x011f_da50);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d130, 0x80);
        e.set_global::<u32>(0x011f_c550, 8);
        e.set_global::<u32>(0x011f_ad90, 8);
        s.switch(e, 0x011f_e4b0);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de14);
        s.assign(e, 0x44, 0x011f_da50);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d138, 0x880);
        e.set_global::<u32>(0x011f_c558, 8);
        e.set_global::<u32>(0x011f_ad98, 8);
        s.switch(e, 0x011f_e4ac);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_dd94);
        s.assign(e, 0x44, 0x011f_da4c);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d134, 0x80);
        e.set_global::<u32>(0x011f_c554, 8);
        e.set_global::<u32>(0x011f_ad94, 8);
        s.switch(e, 0x011f_e4b4);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_de10);
        s.assign(e, 0x44, 0x011f_da4c);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_c55c, 8);
        e.set_global::<u32>(0x011f_ad9c, 8);
        e.set_global::<u32>(0x011f_d13c, 0x880);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be7f40
pub fn setup_be7f40(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e520);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd9c);
        s.assign(e, 0x44, 0x011f_da54);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1a8, 0);
        e.set_global::<u32>(0x011f_c5c8, 0);
        s.switch(e, 0x011f_e524);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_dda4);
        s.assign(e, 0x44, 0x011f_da5c);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1ac, 0);
        e.set_global::<u32>(0x011f_c5cc, 0);
        s.switch(e, 0x011f_e528);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dda0);
        s.assign(e, 0x44, 0x011f_da60);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1b0, 0);
        e.set_global::<u32>(0x011f_c5d0, 0x10);
        s.switch(e, 0x011f_e52c);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de18);
        s.assign(e, 0x44, 0x011f_da54);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1b4, 0x800);
        e.set_global::<u32>(0x011f_c5d4, 0);
        s.switch(e, 0x011f_e530);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dda0);
        s.assign(e, 0x44, 0x011f_da58);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1b8, 0);
        e.set_global::<u32>(0x011f_c5d8, 0);
        s.switch(e, 0x011f_e534);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de1c);
        s.assign(e, 0x44, 0x011f_da58);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1bc, 0x800);
        e.set_global::<u32>(0x011f_c5dc, 0);
        s.switch(e, 0x011f_e538);
        stages_e190(e, s);
        s.assign(e, 0x5c, 0x011f_de20);
        s.assign(e, 0x44, 0x011f_da5c);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1c0, 0x800);
        e.set_global::<u32>(0x011f_c5e0, 0);
        s.switch(e, 0x011f_e540);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_de1c);
        s.assign(e, 0x44, 0x011f_da60);
        states_e520(e, s);
        e.set_global::<u32>(0x011f_d1c8, 0x800);
        e.set_global::<u32>(0x011f_c5e8, 0x10);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be8960
pub fn setup_be8960(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e548);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_ddac);
        s.assign(e, 0x44, 0x011f_da68);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1d0, 0x480);
        e.set_global::<u32>(0x011f_c5f0, 8);
        s.switch(e, 0x011f_e54c);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_dda8);
        s.assign(e, 0x44, 0x011f_da64);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1d4, 0x480);
        e.set_global::<u32>(0x011f_c5f4, 8);
        s.switch(e, 0x011f_e550);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de28);
        s.assign(e, 0x44, 0x011f_da68);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1d8, 0xc80);
        e.set_global::<u32>(0x011f_c5f8, 8);
        s.switch(e, 0x011f_e554);
        stages_e1e8(e, s);
        s.assign(e, 0x5c, 0x011f_de24);
        s.assign(e, 0x44, 0x011f_da64);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1dc, 0xc80);
        e.set_global::<u32>(0x011f_c5fc, 8);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be8fb0
pub fn setup_be8fb0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e908);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_ddd4);
        s.assign(e, 0x44, 0x011f_dac8);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d590, 0x404);
        e.set_global::<u32>(0x011f_c9b0, 0x24);
        e.set_global::<u32>(0x011f_b1f0, 4);
        s.switch(e, 0x011f_e90c);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_ddd4);
        s.assign(e, 0x44, 0x011f_dacc);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d594, 0x404);
        e.set_global::<u32>(0x011f_c9b4, 0x24);
        e.set_global::<u32>(0x011f_b1f4, 4);
        s.switch(e, 0x011f_e910);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_de48);
        s.assign(e, 0x44, 0x011f_dac8);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d598, 0xc04);
        e.set_global::<u32>(0x011f_c9b8, 0x24);
        e.set_global::<u32>(0x011f_b1f8, 4);
        s.switch(e, 0x011f_e914);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_de48);
        s.assign(e, 0x44, 0x011f_dacc);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d59c, 0xc04);
        e.set_global::<u32>(0x011f_c9bc, 0x24);
        e.set_global::<u32>(0x011f_b1fc, 4);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00be9920
pub fn setup_be9920(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e940);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_ddcc);
        s.assign(e, 0x44, 0x011f_dac0);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5c8, 0x300);
        e.set_global::<u32>(0x011f_c9e8, 0);
        e.set_global::<u32>(0x011f_be08, 0x300);
        s.switch(e, 0x011f_e944);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_ddd0);
        s.assign(e, 0x44, 0x011f_dac4);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5cc, 0x300);
        e.set_global::<u32>(0x011f_c9ec, 0);
        e.set_global::<u32>(0x011f_be0c, 0x300);
        s.switch(e, 0x011f_e948);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de08);
        s.assign(e, 0x44, 0x011f_dac0);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5d0, 0xb00);
        e.set_global::<u32>(0x011f_c9f0, 0);
        e.set_global::<u32>(0x011f_be10, 0x300);
        s.switch(e, 0x011f_e94c);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de0c);
        s.assign(e, 0x44, 0x011f_dac4);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5d4, 0xb00);
        e.set_global::<u32>(0x011f_c9f4, 0);
        e.set_global::<u32>(0x011f_be14, 0x300);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00beac70
pub fn setup_beac70(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e930);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_de00);
        s.assign(e, 0x44, 0x011f_db00);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5b8, 0);
        e.set_global::<u32>(0x011f_c9d8, 0);
        s.switch(e, 0x011f_e934);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_de58);
        s.assign(e, 0x44, 0x011f_db00);
        states_e940(e, s);
        e.set_global::<u32>(0x011f_d5bc, 0);
        e.set_global::<u32>(0x011f_c9dc, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00beb070
pub fn setup_beb070(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_dffc);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        states_dffc(e, s);
        e.set_global::<u32>(0x011f_cc84, 0);
        e.set_global::<u32>(0x011f_c0a4, 0);
        s.switch(e, 0x011f_e000);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        states_e000(e, s);
        e.set_global::<u32>(0x011f_cc88, 0);
        e.set_global::<u32>(0x011f_c0a8, 0);
        s.switch(e, 0x011f_e004);
        s.assign(e, 0x5c, 0x011f_de04);
        s.assign(e, 0x44, 0x011f_da48);
        states_dffc(e, s);
        e.set_global::<u32>(0x011f_cc8c, 0x800);
        e.set_global::<u32>(0x011f_c0ac, 0);
        s.switch(e, 0x011f_e008);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_da48);
        states_e008(e, s);
        e.set_global::<u32>(0x011f_cc90, 0);
        e.set_global::<u32>(0x011f_c0b0, 0);
        s.switch(e, 0x011f_e00c);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de04);
        s.assign(e, 0x44, 0x011f_da48);
        states_e008(e, s);
        e.set_global::<u32>(0x011f_cc94, 0x800);
        e.set_global::<u32>(0x011f_c0b4, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00beb830
pub fn setup_beb830(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e010);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_db04);
        states_e010(e, s);
        e.set_global::<u32>(0x011f_cc98, 0);
        e.set_global::<u32>(0x011f_c0b8, 4);
        s.switch(e, 0x011f_e014);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_dd88);
        s.assign(e, 0x44, 0x011f_db04);
        states_e014(e, s);
        e.set_global::<u32>(0x011f_cc9c, 0);
        e.set_global::<u32>(0x011f_c0bc, 4);
        s.switch(e, 0x011f_e018);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_de04);
        s.assign(e, 0x44, 0x011f_db04);
        states_e010(e, s);
        e.set_global::<u32>(0x011f_cca0, 0x800);
        e.set_global::<u32>(0x011f_c0c0, 4);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bebd20
pub fn setup_bebd20(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e3e4);
        stages_e3e4(e, s);
        s.assign(e, 0x5c, 0x011f_de5c);
        s.assign(e, 0x44, 0x011f_db08);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d06c, 0x380);
        e.set_global::<u32>(0x011f_c48c, 0x2c);
        e.set_global::<u32>(0x011f_b8ac, 0x300);
        e.set_global::<u32>(0x011f_accc, 0);
        s.switch(e, 0x011f_e3e8);
        stages_e3e4(e, s);
        s.assign(e, 0x5c, 0x011f_de5c);
        s.assign(e, 0x44, 0x011f_db0c);
        e.set_global::<u32>(0x011f_d070, 0x380);
        e.set_global::<u32>(0x011f_c490, 0x2c);
        e.set_global::<u32>(0x011f_b8b0, 0x300);
        e.set_global::<u32>(0x011f_acd0, 0x24);
        s.switch(e, 0x011f_e3ec);
        stages_e3e4(e, s);
        s.assign(e, 0x5c, 0x011f_de60);
        s.assign(e, 0x44, 0x011f_db10);
        e.set_global::<u32>(0x011f_d074, 0x380);
        e.set_global::<u32>(0x011f_c494, 0x2c);
        e.set_global::<u32>(0x011f_b8b4, 0x300);
        e.set_global::<u32>(0x011f_acd4, 0x24);
        s.switch(e, 0x011f_e8cc);
        stages_e8cc(e, s);
        s.assign(e, 0x5c, 0x011f_de78);
        s.assign(e, 0x44, 0x011f_db28);
        states_e8cc(e, s);
        e.set_global::<u32>(0x011f_d554, 0x380);
        e.set_global::<u32>(0x011f_c974, 0x0040_002c);
        e.set_global::<u32>(0x011f_bd94, 0x300);
        e.set_global::<u32>(0x011f_b1b4, 0x0040_0028);
        s.switch(e, 0x011f_e3f0);
        stages_e3f0(e, s);
        s.assign(e, 0x5c, 0x011f_de64);
        s.assign(e, 0x44, 0x011f_db14);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d078, 0x0042_0384);
        e.set_global::<u32>(0x011f_c498, 0x0020_002c);
        e.set_global::<u32>(0x011f_b8b8, 0x0002_0380);
        e.set_global::<u32>(0x011f_acd8, 0x2c);
        s.switch(e, 0x011f_e3f4);
        stages_e3e4(e, s);
        s.assign(e, 0x5c, 0x011f_de5c);
        s.assign(e, 0x44, 0x011f_db18);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d07c, 0x380);
        e.set_global::<u32>(0x011f_c49c, 0x3c);
        e.set_global::<u32>(0x011f_b8bc, 0x300);
        e.set_global::<u32>(0x011f_acdc, 0xc);
        s.switch(e, 0x011f_e408);
        stages_e3e4(e, s);
        s.assign(e, 0x5c, 0x011f_de5c);
        s.assign(e, 0x44, 0x011f_db2c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d090, 0x380);
        e.set_global::<u32>(0x011f_c4b0, 0x3c);
        e.set_global::<u32>(0x011f_b8d0, 0x300);
        e.set_global::<u32>(0x011f_acf0, 0xc);
        s.switch(e, 0x011f_e40c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de68);
        s.pixel(e, 0x011f_db08);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d094, 0xb80);
        e.set_global::<u32>(0x011f_c4b4, 0x2c);
        e.set_global::<u32>(0x011f_b8d4, 0x308);
        s.switch(e, 0x011f_e410);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de68);
        s.pixel(e, 0x011f_db18);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d098, 0xb80);
        e.set_global::<u32>(0x011f_c4b8, 0x3c);
        e.set_global::<u32>(0x011f_b8d8, 0x300);
        e.set_global::<u32>(0x011f_acf8, 0xc);
        s.switch(e, 0x011f_e41c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de68);
        s.pixel(e, 0x011f_db2c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0a4, 0xb80);
        e.set_global::<u32>(0x011f_c4c4, 0x3c);
        e.set_global::<u32>(0x011f_b8e4, 0x300);
        e.set_global::<u32>(0x011f_ad04, 0xc);
        s.switch(e, 0x011f_e420);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de6c);
        s.pixel(e, 0x011f_db1c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0a8, 0x3f0);
        e.set_global::<u32>(0x011f_c4c8, 0x2c);
        e.set_global::<u32>(0x011f_b8e8, 0x360);
        e.set_global::<u32>(0x011f_ad08, 8);
        s.switch(e, 0x011f_e424);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de70);
        s.pixel(e, 0x011f_db20);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0ac, 0x0042_03f0);
        e.set_global::<u32>(0x011f_c4cc, 0x2c);
        e.set_global::<u32>(0x011f_b8ec, 0x0002_0360);
        e.set_global::<u32>(0x011f_ad0c, 8);
        s.switch(e, 0x011f_e428);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de6c);
        s.pixel(e, 0x011f_db24);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0b0, 0x3f0);
        e.set_global::<u32>(0x011f_c4d0, 0x3c);
        e.set_global::<u32>(0x011f_b8f0, 0x360);
        e.set_global::<u32>(0x011f_ad10, 0xc);
        s.switch(e, 0x011f_e438);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de6c);
        s.pixel(e, 0x011f_db30);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0c0, 0x3f0);
        e.set_global::<u32>(0x011f_c4e0, 0x3c);
        e.set_global::<u32>(0x011f_b900, 0x360);
        e.set_global::<u32>(0x011f_ad20, 0xc);
        s.switch(e, 0x011f_e43c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de74);
        s.pixel(e, 0x011f_db1c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0c4, 0xbf0);
        e.set_global::<u32>(0x011f_c4e4, 0x2c);
        e.set_global::<u32>(0x011f_b904, 0x360);
        e.set_global::<u32>(0x011f_ad24, 8);
        s.switch(e, 0x011f_e440);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de74);
        s.pixel(e, 0x011f_db24);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0c8, 0xbf0);
        e.set_global::<u32>(0x011f_c4e8, 0x3c);
        e.set_global::<u32>(0x011f_b908, 0x360);
        e.set_global::<u32>(0x011f_ad28, 0xc);
        s.switch(e, 0x011f_e44c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de74);
        s.pixel(e, 0x011f_db30);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0d4, 0xbf0);
        e.set_global::<u32>(0x011f_c4f4, 0x3c);
        e.set_global::<u32>(0x011f_b914, 0x360);
        e.set_global::<u32>(0x011f_ad34, 0xc);
        s.switch(e, 0x011f_e450);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de7c);
        s.pixel(e, 0x011f_db34);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0d8, 0x380);
        e.set_global::<u32>(0x011f_c4f8, 0x2c);
        e.set_global::<u32>(0x011f_b918, 0x300);
        e.set_global::<u32>(0x011f_ad38, 0);
        s.switch(e, 0x011f_e454);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de7c);
        s.pixel(e, 0x011f_db38);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0dc, 0x380);
        e.set_global::<u32>(0x011f_c4fc, 0x3c);
        e.set_global::<u32>(0x011f_b91c, 0x300);
        e.set_global::<u32>(0x011f_ad3c, 4);
        s.switch(e, 0x011f_e464);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de7c);
        s.pixel(e, 0x011f_db3c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0ec, 0x380);
        e.set_global::<u32>(0x011f_c50c, 0x3c);
        e.set_global::<u32>(0x011f_b92c, 0x300);
        e.set_global::<u32>(0x011f_ad4c, 4);
        s.switch(e, 0x011f_e468);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de80);
        s.pixel(e, 0x011f_db34);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0f0, 0xb80);
        e.set_global::<u32>(0x011f_c510, 0x2c);
        e.set_global::<u32>(0x011f_b930, 0x300);
        e.set_global::<u32>(0x011f_ad50, 0);
        s.switch(e, 0x011f_e46c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de80);
        s.pixel(e, 0x011f_db38);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d0f4, 0xb80);
        e.set_global::<u32>(0x011f_c514, 0x3c);
        e.set_global::<u32>(0x011f_b934, 0x300);
        e.set_global::<u32>(0x011f_ad54, 4);
        s.switch(e, 0x011f_e478);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de80);
        s.pixel(e, 0x011f_db3c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d100, 0xb80);
        e.set_global::<u32>(0x011f_c520, 0x3c);
        e.set_global::<u32>(0x011f_b940, 0x300);
        e.set_global::<u32>(0x011f_ad60, 4);
        s.switch(e, 0x011f_e47c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de84);
        s.pixel(e, 0x011f_db40);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d104, 0x3f0);
        e.set_global::<u32>(0x011f_c524, 0x2c);
        e.set_global::<u32>(0x011f_b944, 0x360);
        e.set_global::<u32>(0x011f_ad64, 0);
        s.switch(e, 0x011f_e480);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de84);
        s.pixel(e, 0x011f_db44);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d108, 0x3f0);
        e.set_global::<u32>(0x011f_c528, 0x3c);
        e.set_global::<u32>(0x011f_b948, 0x360);
        e.set_global::<u32>(0x011f_ad68, 4);
        s.switch(e, 0x011f_e490);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de84);
        s.pixel(e, 0x011f_db48);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d118, 0x3f0);
        e.set_global::<u32>(0x011f_c538, 0x3c);
        e.set_global::<u32>(0x011f_b958, 0x360);
        e.set_global::<u32>(0x011f_ad78, 4);
        s.switch(e, 0x011f_e494);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de88);
        s.pixel(e, 0x011f_db40);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d11c, 0xbf0);
        e.set_global::<u32>(0x011f_c53c, 0x2c);
        e.set_global::<u32>(0x011f_b95c, 0x360);
        e.set_global::<u32>(0x011f_ad7c, 0);
        s.switch(e, 0x011f_e498);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de88);
        s.pixel(e, 0x011f_db44);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d120, 0xbf0);
        e.set_global::<u32>(0x011f_c540, 0x3c);
        e.set_global::<u32>(0x011f_b960, 0x360);
        e.set_global::<u32>(0x011f_ad80, 4);
        s.switch(e, 0x011f_e498);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de88);
        s.pixel(e, 0x011f_db44);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d120, 0xbf0);
        e.set_global::<u32>(0x011f_c540, 0x3c);
        e.set_global::<u32>(0x011f_b960, 0x360);
        e.set_global::<u32>(0x011f_ad80, 4);
        s.switch(e, 0x011f_e038);
        stages_e01c(e, s);
        s.vertex(e, 0x011f_df58);
        s.pixel(e, 0x011f_dc20);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ccc0, 0x4080);
        e.set_global::<u32>(0x011f_c0e0, 0);
        s.switch(e, 0x011f_e03c);
        stages_e01c(e, s);
        s.vertex(e, 0x011f_df5c);
        s.pixel(e, 0x011f_dc24);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_ccc4, 0x4080);
        e.set_global::<u32>(0x011f_c0e4, 0);
        s.switch(e, 0x011f_e040);
        stages_e01c(e, s);
        s.vertex(e, 0x011f_df60);
        s.pixel(e, 0x011f_dc28);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ccc8, 0x8880);
        e.set_global::<u32>(0x011f_c0e8, 0);
        s.replace(e, 0x011f_e044);
        stages_e01c(e, s);
        s.vertex(e, 0x011f_df64);
        s.pixel(e, 0x011f_dc2c);
        states_e160(e, s);
        e.set_global::<u32>(0x011f_cccc, 0x8880);
        e.set_global::<u32>(0x011f_c0ec, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bf0720
pub fn setup_bf0720(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e24c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de8c);
        s.pixel(e, 0x011f_db4c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ced4, 0x780);
        e.set_global::<u32>(0x011f_c2f4, 0x2c);
        e.set_global::<u32>(0x011f_b714, 0x300);
        e.set_global::<u32>(0x011f_ab34, 8);
        s.switch(e, 0x011f_e250);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de8c);
        s.pixel(e, 0x011f_db50);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ced8, 0x780);
        e.set_global::<u32>(0x011f_c2f8, 0x3c);
        e.set_global::<u32>(0x011f_b718, 0x300);
        e.set_global::<u32>(0x011f_ab38, 0xc);
        s.switch(e, 0x011f_e254);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de8c);
        s.pixel(e, 0x011f_db54);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cedc, 0x780);
        e.set_global::<u32>(0x011f_c2fc, 0x3c);
        e.set_global::<u32>(0x011f_b71c, 0x300);
        e.set_global::<u32>(0x011f_ab3c, 0xc);
        s.switch(e, 0x011f_e264);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de90);
        s.pixel(e, 0x011f_db4c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ceec, 0xf80);
        e.set_global::<u32>(0x011f_c30c, 0x2c);
        e.set_global::<u32>(0x011f_b72c, 0x300);
        e.set_global::<u32>(0x011f_ab4c, 8);
        s.switch(e, 0x011f_e268);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de90);
        s.pixel(e, 0x011f_db50);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cef0, 0xf80);
        e.set_global::<u32>(0x011f_c310, 0x3c);
        e.set_global::<u32>(0x011f_b730, 0x300);
        e.set_global::<u32>(0x011f_ab50, 0xc);
        s.switch(e, 0x011f_e26c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de90);
        s.pixel(e, 0x011f_db54);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cef4, 0xf80);
        e.set_global::<u32>(0x011f_c314, 0x3c);
        e.set_global::<u32>(0x011f_b734, 0x300);
        e.set_global::<u32>(0x011f_ab54, 0xc);
        s.switch(e, 0x011f_e278);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de94);
        s.pixel(e, 0x011f_db58);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf00, 0x7f0);
        e.set_global::<u32>(0x011f_c320, 0x2c);
        e.set_global::<u32>(0x011f_b740, 0x360);
        e.set_global::<u32>(0x011f_ab60, 8);
        s.switch(e, 0x011f_e27c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de94);
        s.pixel(e, 0x011f_db5c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf04, 0x7f0);
        e.set_global::<u32>(0x011f_c324, 0x3c);
        e.set_global::<u32>(0x011f_b744, 0x360);
        e.set_global::<u32>(0x011f_ab64, 0xc);
        s.switch(e, 0x011f_e280);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de94);
        s.pixel(e, 0x011f_db60);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf08, 0x7f0);
        e.set_global::<u32>(0x011f_c328, 0x3c);
        e.set_global::<u32>(0x011f_b748, 0x360);
        e.set_global::<u32>(0x011f_ab68, 0xc);
        s.switch(e, 0x011f_e290);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de98);
        s.pixel(e, 0x011f_db58);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf18, 0xff0);
        e.set_global::<u32>(0x011f_c338, 0x2c);
        e.set_global::<u32>(0x011f_b758, 0x360);
        e.set_global::<u32>(0x011f_ab78, 8);
        s.switch(e, 0x011f_e294);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de98);
        s.pixel(e, 0x011f_db5c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf1c, 0xff0);
        e.set_global::<u32>(0x011f_c33c, 0x3c);
        e.set_global::<u32>(0x011f_b75c, 0x360);
        e.set_global::<u32>(0x011f_ab7c, 0xc);
        s.switch(e, 0x011f_e298);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de98);
        s.pixel(e, 0x011f_db60);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf20, 0xff0);
        e.set_global::<u32>(0x011f_c340, 0x3c);
        e.set_global::<u32>(0x011f_b760, 0x360);
        e.set_global::<u32>(0x011f_ab80, 0xc);
        s.switch(e, 0x011f_e2a4);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de9c);
        s.pixel(e, 0x011f_db64);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf2c, 0x780);
        e.set_global::<u32>(0x011f_c34c, 0x2c);
        e.set_global::<u32>(0x011f_b76c, 0x300);
        e.set_global::<u32>(0x011f_ab8c, 0);
        s.switch(e, 0x011f_e2a8);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de9c);
        s.pixel(e, 0x011f_db68);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf30, 0x780);
        e.set_global::<u32>(0x011f_c350, 0x3c);
        e.set_global::<u32>(0x011f_b770, 0x300);
        e.set_global::<u32>(0x011f_ab90, 4);
        s.switch(e, 0x011f_e2ac);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_de9c);
        s.pixel(e, 0x011f_db6c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf34, 0x780);
        e.set_global::<u32>(0x011f_c354, 0x3c);
        e.set_global::<u32>(0x011f_b774, 0x300);
        e.set_global::<u32>(0x011f_ab94, 4);
        s.switch(e, 0x011f_e2bc);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea0);
        s.pixel(e, 0x011f_db64);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf44, 0xf80);
        e.set_global::<u32>(0x011f_c364, 0x2c);
        e.set_global::<u32>(0x011f_b784, 0x300);
        e.set_global::<u32>(0x011f_aba4, 0);
        s.switch(e, 0x011f_e2c0);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea0);
        s.pixel(e, 0x011f_db68);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf48, 0xf80);
        e.set_global::<u32>(0x011f_c368, 0x3c);
        e.set_global::<u32>(0x011f_b788, 0x300);
        e.set_global::<u32>(0x011f_aba8, 4);
        s.switch(e, 0x011f_e2c4);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea0);
        s.pixel(e, 0x011f_db6c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf4c, 0xf80);
        e.set_global::<u32>(0x011f_c36c, 0x3c);
        e.set_global::<u32>(0x011f_b78c, 0x300);
        e.set_global::<u32>(0x011f_abac, 4);
        s.switch(e, 0x011f_e2d0);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea4);
        s.pixel(e, 0x011f_db70);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf58, 0x7f0);
        e.set_global::<u32>(0x011f_c378, 0x2c);
        e.set_global::<u32>(0x011f_b798, 0x360);
        e.set_global::<u32>(0x011f_abb8, 8);
        s.switch(e, 0x011f_e2d4);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea4);
        s.pixel(e, 0x011f_db74);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf5c, 0x7f0);
        e.set_global::<u32>(0x011f_c37c, 0x3c);
        e.set_global::<u32>(0x011f_b79c, 0x360);
        e.set_global::<u32>(0x011f_abbc, 0xc);
        s.switch(e, 0x011f_e2d8);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea4);
        s.pixel(e, 0x011f_db78);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf60, 0x7f0);
        e.set_global::<u32>(0x011f_c380, 0x3c);
        e.set_global::<u32>(0x011f_b7a0, 0x360);
        e.set_global::<u32>(0x011f_abc0, 0xc);
        s.switch(e, 0x011f_e2e8);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea8);
        s.pixel(e, 0x011f_db70);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf70, 0xff0);
        e.set_global::<u32>(0x011f_c390, 0x2c);
        e.set_global::<u32>(0x011f_b7b0, 0x360);
        e.set_global::<u32>(0x011f_abd0, 8);
        s.switch(e, 0x011f_e2ec);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea8);
        s.pixel(e, 0x011f_db74);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf74, 0xff0);
        e.set_global::<u32>(0x011f_c394, 0x3c);
        e.set_global::<u32>(0x011f_b7b4, 0x360);
        e.set_global::<u32>(0x011f_abd4, 0xc);
        s.switch(e, 0x011f_e2f0);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dea8);
        s.pixel(e, 0x011f_db78);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf78, 0xff0);
        e.set_global::<u32>(0x011f_c398, 0x3c);
        e.set_global::<u32>(0x011f_b7b8, 0x360);
        e.set_global::<u32>(0x011f_abd8, 0xc);
        s.replace(e, 0x011f_e304);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deac);
        s.pixel(e, 0x011f_db7c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf8c, 0x0008_0380);
        e.set_global::<u32>(0x011f_c3ac, 0x13c);
        e.set_global::<u32>(0x011f_b7cc, 0x300);
        e.set_global::<u32>(0x011f_abec, 0);
        s.replace(e, 0x011f_e308);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deac);
        s.pixel(e, 0x011f_db80);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf90, 0x0008_0380);
        e.set_global::<u32>(0x011f_c3b0, 0x13c);
        e.set_global::<u32>(0x011f_b7d0, 0x300);
        e.set_global::<u32>(0x011f_abf0, 0);
        s.replace(e, 0x011f_e310);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deb0);
        s.pixel(e, 0x011f_db7c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf98, 0x0008_0b80);
        e.set_global::<u32>(0x011f_c3b8, 0x13c);
        e.set_global::<u32>(0x011f_b7d8, 0x300);
        e.set_global::<u32>(0x011f_abf8, 0);
        s.replace(e, 0x011f_e314);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deb0);
        s.pixel(e, 0x011f_db80);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cf9c, 0x0008_0b80);
        e.set_global::<u32>(0x011f_c3bc, 0x13c);
        e.set_global::<u32>(0x011f_b7dc, 0x300);
        e.set_global::<u32>(0x011f_abfc, 0);
        s.replace(e, 0x011f_e31c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deb4);
        s.pixel(e, 0x011f_db84);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfa4, 0x0008_0380);
        e.set_global::<u32>(0x011f_c3c4, 0x13c);
        e.set_global::<u32>(0x011f_b7e4, 0x300);
        e.set_global::<u32>(0x011f_ac04, 0);
        s.replace(e, 0x011f_e320);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deb8);
        s.pixel(e, 0x011f_db88);
        e.set_global::<u32>(0x011f_cfa8, 0x0008_0380);
        e.set_global::<u32>(0x011f_c3c8, 0x13c);
        e.set_global::<u32>(0x011f_b7e8, 0x300);
        e.set_global::<u32>(0x011f_ac08, 0);
        s.replace(e, 0x011f_e324);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_deb4);
        s.pixel(e, 0x011f_db8c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfac, 0x0008_0380);
        e.set_global::<u32>(0x011f_c3cc, 0x13c);
        e.set_global::<u32>(0x011f_b7ec, 0x300);
        e.set_global::<u32>(0x011f_ac0c, 0);
        s.replace(e, 0x011f_e32c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_debc);
        s.pixel(e, 0x011f_db84);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfb4, 0x0008_0b80);
        e.set_global::<u32>(0x011f_c3d4, 0x13c);
        e.set_global::<u32>(0x011f_b7f4, 0x300);
        e.set_global::<u32>(0x011f_ac14, 0);
        s.replace(e, 0x011f_e330);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_debc);
        s.pixel(e, 0x011f_db8c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfb8, 0x0008_0b80);
        e.set_global::<u32>(0x011f_c3d8, 0x13c);
        e.set_global::<u32>(0x011f_b7f8, 0x300);
        e.set_global::<u32>(0x011f_ac18, 0);
        s.replace(e, 0x011f_e338);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dec0);
        s.pixel(e, 0x011f_db90);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfc0, 0x0008_0780);
        e.set_global::<u32>(0x011f_c3e0, 0x13c);
        e.set_global::<u32>(0x011f_b800, 0x300);
        e.set_global::<u32>(0x011f_ac20, 0);
        s.replace(e, 0x011f_e33c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dec4);
        s.pixel(e, 0x011f_db94);
        e.set_global::<u32>(0x011f_cfc4, 0x0008_0780);
        e.set_global::<u32>(0x011f_c3e4, 0x13c);
        e.set_global::<u32>(0x011f_b804, 0x300);
        e.set_global::<u32>(0x011f_ac24, 0);
        s.replace(e, 0x011f_e340);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dec0);
        s.pixel(e, 0x011f_db98);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfc8, 0x0008_0780);
        e.set_global::<u32>(0x011f_c3e8, 0x13c);
        e.set_global::<u32>(0x011f_b808, 0x300);
        e.set_global::<u32>(0x011f_ac28, 0);
        s.replace(e, 0x011f_e348);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dec8);
        s.pixel(e, 0x011f_db90);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfd0, 0x0008_0f80);
        e.set_global::<u32>(0x011f_c3f0, 0x13c);
        e.set_global::<u32>(0x011f_b810, 0x300);
        e.set_global::<u32>(0x011f_ac30, 0);
        s.replace(e, 0x011f_e34c);
        stages_e3e4(e, s);
        s.vertex(e, 0x011f_dec8);
        s.pixel(e, 0x011f_db98);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfd4, 0x0008_0f80);
        e.set_global::<u32>(0x011f_c3f4, 0x13c);
        e.set_global::<u32>(0x011f_b814, 0x300);
        e.set_global::<u32>(0x011f_ac34, 0);
        s.replace(e, 0x011f_e8bc);
        stages_e3e4(e, s);
        s.filter(e);
        s.vertex(e, 0x011f_dfc0);
        s.pixel(e, pixel_table(e));
        states_e8bc(e, s);
        e.set_global::<u32>(0x011f_d544, 0x184);
        e.set_global::<u32>(0x011f_c964, 8);
        e.set_global::<u32>(0x011f_bd84, 0x100);
        s.replace(e, 0x011f_e8c0);
        stages_e3e4(e, s);
        s.filter(e);
        s.vertex(e, 0x011f_dfc4);
        s.pixel(e, pixel_table(e));
        states_e8c0(e, s);
        e.set_global::<u32>(0x011f_d548, 0x984);
        e.set_global::<u32>(0x011f_c968, 8);
        e.set_global::<u32>(0x011f_bd88, 0x100);
        s.replace(e, 0x011f_e8c4);
        stages_e8c4(e, s);
        s.filter(e);
        s.vertex(e, 0x011f_dfc8);
        s.pixel(e, pixel_table(e));
        states_e8c0(e, s);
        e.set_global::<u32>(0x011f_d54c, 0x184);
        e.set_global::<u32>(0x011f_c96c, 8);
        e.set_global::<u32>(0x011f_bd8c, 0x100);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bf66c0
pub fn setup_bf66c0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e354);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_decc);
        s.assign(e, 0x44, 0x011f_db9c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfdc, 0x480);
        e.set_global::<u32>(0x011f_c3fc, 0xc);
        e.set_global::<u32>(0x011f_ac3c, 0);
        s.switch(e, 0x011f_e358);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_decc);
        s.assign(e, 0x44, 0x011f_dba0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cfe0, 0x480);
        e.set_global::<u32>(0x011f_c400, 0x1c);
        e.set_global::<u32>(0x011f_ac40, 4);
        s.switch(e, 0x011f_e368);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded0);
        s.assign(e, 0x44, 0x011f_db9c);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cff0, 0xc80);
        e.set_global::<u32>(0x011f_c410, 0xc);
        e.set_global::<u32>(0x011f_ac50, 0);
        s.switch(e, 0x011f_e36c);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded0);
        s.assign(e, 0x44, 0x011f_dba0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cff4, 0xc80);
        e.set_global::<u32>(0x011f_c414, 0x1c);
        e.set_global::<u32>(0x011f_ac54, 4);
        s.switch(e, 0x011f_e378);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded4);
        s.assign(e, 0x44, 0x011f_dba4);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d000, 0x4f0);
        e.set_global::<u32>(0x011f_c420, 0xc);
        e.set_global::<u32>(0x011f_b840, 0x60);
        e.set_global::<u32>(0x011f_ac60, 0);
        s.switch(e, 0x011f_e37c);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded4);
        s.assign(e, 0x44, 0x011f_dba8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d004, 0x4f0);
        e.set_global::<u32>(0x011f_c424, 0x1c);
        e.set_global::<u32>(0x011f_b844, 0x60);
        e.set_global::<u32>(0x011f_ac64, 4);
        s.switch(e, 0x011f_e38c);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded8);
        s.assign(e, 0x44, 0x011f_dba4);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d014, 0xcf0);
        e.set_global::<u32>(0x011f_c424, 0xc);
        e.set_global::<u32>(0x011f_b844, 0x60);
        e.set_global::<u32>(0x011f_ac64, 0);
        s.switch(e, 0x011f_e390);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_ded8);
        s.assign(e, 0x44, 0x011f_dba8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d018, 0xcf0);
        e.set_global::<u32>(0x011f_c438, 0x1c);
        e.set_global::<u32>(0x011f_b858, 0x60);
        e.set_global::<u32>(0x011f_ac78, 4);
        s.switch(e, 0x011f_e39c);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dedc);
        s.assign(e, 0x44, 0x011f_dbac);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d024, 0x480);
        e.set_global::<u32>(0x011f_c444, 0xc);
        e.set_global::<u32>(0x011f_ac84, 0);
        s.switch(e, 0x011f_e3a0);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dedc);
        s.assign(e, 0x44, 0x011f_dbb0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d028, 0x480);
        e.set_global::<u32>(0x011f_c448, 0x1c);
        e.set_global::<u32>(0x011f_ac88, 4);
        s.switch(e, 0x011f_e3b0);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee0);
        s.assign(e, 0x44, 0x011f_dbac);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d038, 0xc80);
        e.set_global::<u32>(0x011f_c458, 0xc);
        e.set_global::<u32>(0x011f_ac98, 0);
        s.switch(e, 0x011f_e3b4);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee0);
        s.assign(e, 0x44, 0x011f_dbb0);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d03c, 0xc80);
        e.set_global::<u32>(0x011f_c45c, 0x1c);
        e.set_global::<u32>(0x011f_ac9c, 4);
        s.switch(e, 0x011f_e3c0);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee4);
        s.assign(e, 0x44, 0x011f_dbb4);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d048, 0x4f0);
        e.set_global::<u32>(0x011f_c468, 0xc);
        e.set_global::<u32>(0x011f_b888, 0x60);
        e.set_global::<u32>(0x011f_aca8, 0);
        s.switch(e, 0x011f_e3c4);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee4);
        s.assign(e, 0x44, 0x011f_dbb8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d04c, 0x4f0);
        e.set_global::<u32>(0x011f_c46c, 0x1c);
        e.set_global::<u32>(0x011f_b88c, 0x60);
        e.set_global::<u32>(0x011f_acac, 4);
        s.switch(e, 0x011f_e3d4);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee8);
        s.assign(e, 0x44, 0x011f_dbb4);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d05c, 0xcf0);
        e.set_global::<u32>(0x011f_c47c, 0xc);
        e.set_global::<u32>(0x011f_b89c, 0x60);
        e.set_global::<u32>(0x011f_acbc, 0);
        s.switch(e, 0x011f_e3d8);
        stages_e354(e, s);
        s.assign(e, 0x5c, 0x011f_dee8);
        s.assign(e, 0x44, 0x011f_dbb8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d060, 0xcf0);
        e.set_global::<u32>(0x011f_c480, 0x1c);
        e.set_global::<u32>(0x011f_b8a0, 0x60);
        e.set_global::<u32>(0x011f_acc0, 4);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bf8f70
pub fn setup_bf8f70(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e4c0);
        stages_e4c0(e, s);
        s.assign(e, 0x5c, 0x011f_deec);
        s.assign(e, 0x44, 0x011f_dbbc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d148, 0x80);
        e.set_global::<u32>(0x011f_c568, 8);
        s.switch(e, 0x011f_e4cc);
        stages_e4c0(e, s);
        s.assign(e, 0x5c, 0x011f_def0);
        s.assign(e, 0x44, 0x011f_dbbc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d154, 0x880);
        e.set_global::<u32>(0x011f_c574, 8);
        s.switch(e, 0x011f_e4f0);
        stages_e4c0(e, s);
        s.assign(e, 0x5c, 0x011f_def4);
        s.assign(e, 0x44, 0x011f_dbc0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d178, 0x80);
        e.set_global::<u32>(0x011f_c598, 8);
        s.switch(e, 0x011f_e4fc);
        stages_e4fc(e, s);
        s.assign(e, 0x5c, 0x011f_def8);
        s.assign(e, 0x44, 0x011f_dbc0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d184, 0x880);
        e.set_global::<u32>(0x011f_c5a4, 8);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bf96b0
pub fn setup_bf96b0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e560);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_defc);
        s.assign(e, 0x44, 0x011f_dbc4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1e8, 0x480);
        e.set_global::<u32>(0x011f_c608, 0x28);
        s.switch(e, 0x011f_e564);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_defc);
        s.assign(e, 0x44, 0x011f_dbc8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1ec, 0x480);
        e.set_global::<u32>(0x011f_c60c, 0x28);
        s.switch(e, 0x011f_e56c);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df00);
        s.assign(e, 0x44, 0x011f_dbc4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1f4, 0xc80);
        e.set_global::<u32>(0x011f_c614, 0x28);
        s.switch(e, 0x011f_e570);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df00);
        s.assign(e, 0x44, 0x011f_dbc8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d1f8, 0xc80);
        e.set_global::<u32>(0x011f_c618, 0x28);
        s.switch(e, 0x011f_e578);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df04);
        s.assign(e, 0x44, 0x011f_dbcc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d200, 0x4f0);
        e.set_global::<u32>(0x011f_c620, 0x28);
        e.set_global::<u32>(0x011f_ba40, 0x60);
        s.switch(e, 0x011f_e57c);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df04);
        s.assign(e, 0x44, 0x011f_dbd0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d204, 0x4f0);
        e.set_global::<u32>(0x011f_c624, 0x28);
        e.set_global::<u32>(0x011f_ba40, 0x60);
        s.switch(e, 0x011f_e584);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df08);
        s.assign(e, 0x44, 0x011f_dbcc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d20c, 0xcf0);
        e.set_global::<u32>(0x011f_c62c, 0x28);
        e.set_global::<u32>(0x011f_ba4c, 0x60);
        s.switch(e, 0x011f_e588);
        stages_e560(e, s);
        s.assign(e, 0x5c, 0x011f_df08);
        s.assign(e, 0x44, 0x011f_dbd0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d210, 0xcf0);
        e.set_global::<u32>(0x011f_c630, 0x28);
        e.set_global::<u32>(0x011f_ba4c, 0x60);
        s.switch(e, 0x011f_e590);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df0c);
        s.assign(e, 0x44, 0x011f_dbd4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d218, 0x480);
        e.set_global::<u32>(0x011f_c638, 0x28);
        s.switch(e, 0x011f_e594);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df0c);
        s.assign(e, 0x44, 0x011f_dbd8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d21c, 0x480);
        e.set_global::<u32>(0x011f_c63c, 0x28);
        s.switch(e, 0x011f_e59c);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df10);
        s.assign(e, 0x44, 0x011f_dbd4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d224, 0xc80);
        e.set_global::<u32>(0x011f_c644, 0x28);
        s.switch(e, 0x011f_e5a0);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df10);
        s.assign(e, 0x44, 0x011f_dbd8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d228, 0xc80);
        e.set_global::<u32>(0x011f_c648, 0x28);
        s.switch(e, 0x011f_e5a8);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df14);
        s.assign(e, 0x44, 0x011f_dbdc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d230, 0x480);
        e.set_global::<u32>(0x011f_c650, 0x28);
        s.switch(e, 0x011f_e5ac);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df14);
        s.assign(e, 0x44, 0x011f_dbe0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d234, 0x480);
        e.set_global::<u32>(0x011f_c654, 0x28);
        s.switch(e, 0x011f_e5b4);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df18);
        s.assign(e, 0x44, 0x011f_dbdc);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d23c, 0xc80);
        e.set_global::<u32>(0x011f_c65c, 0x28);
        s.switch(e, 0x011f_e5b8);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df18);
        s.assign(e, 0x44, 0x011f_dbe0);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d240, 0xc80);
        e.set_global::<u32>(0x011f_c660, 0x28);
        s.switch(e, 0x011f_e5c0);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df1c);
        s.assign(e, 0x44, 0x011f_dbe4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d248, 0x480);
        e.set_global::<u32>(0x011f_c668, 0x28);
        s.switch(e, 0x011f_e5c4);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df1c);
        s.assign(e, 0x44, 0x011f_dbe8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d24c, 0x480);
        e.set_global::<u32>(0x011f_c66c, 0x28);
        s.switch(e, 0x011f_e5cc);
        stages_e590(e, s);
        s.assign(e, 0x5c, 0x011f_df20);
        s.assign(e, 0x44, 0x011f_dbe4);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d254, 0xc80);
        e.set_global::<u32>(0x011f_c674, 0x28);
        s.switch(e, 0x011f_e5d0);
        stages_e590(e, s);
        s.vertex(e, 0x011f_df20);
        s.pixel(e, 0x011f_dbe8);
        states_e4a8(e, s);
        e.set_global::<u32>(0x011f_d258, 0xc80);
        e.set_global::<u32>(0x011f_c678, 0x28);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bfbf60
pub fn setup_bfbf60(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e918);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_df24);
        s.assign(e, 0x44, 0x011f_dbec);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d5a0, 0x704);
        e.set_global::<u32>(0x011f_c9c0, 0x24);
        s.switch(e, 0x011f_e91c);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_df28);
        s.assign(e, 0x44, 0x011f_dbec);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d5a4, 0x2f00);
        e.set_global::<u32>(0x011f_c9c4, 0x24);
        s.switch(e, 0x011f_e920);
        stages_e198(e, s);
        s.assign(e, 0x5c, 0x011f_df24);
        s.assign(e, 0x44, 0x011f_dbf0);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d5a8, 0x704);
        e.set_global::<u32>(0x011f_c9c8, 0x24);
        s.switch(e, 0x011f_e924);
        stages_e924(e, s);
        s.assign(e, 0x5c, 0x011f_df2c);
        s.assign(e, 0x44, 0x011f_dbf4);
        states_e908(e, s);
        e.set_global::<u32>(0x011f_d5ac, 0x0004_0704);
        e.set_global::<u32>(0x011f_c9cc, 0x2c);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bfc860
pub fn setup_bfc860(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e244);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_df94);
        s.assign(e, 0x44, 0x011f_dc48);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cecc, 0x80);
        e.set_global::<u32>(0x011f_c2ec, 0xc);
        e.set_global::<u32>(0x011f_b70c, 0x80);
        e.set_global::<u32>(0x011f_ab2c, 4);
        s.switch(e, 0x011f_e7c0);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_df98);
        s.assign(e, 0x44, 0x011f_dc4c);
        states_e7c0(e, s);
        e.set_global::<u32>(0x011f_d448, 0x80);
        e.set_global::<u32>(0x011f_c868, 0xc);
        e.set_global::<u32>(0x011f_bc88, 0x80);
        e.set_global::<u32>(0x011f_b0a8, 4);
        s.switch(e, 0x011f_e8b8);
        stages_e8b8(e, s);
        s.assign(e, 0x5c, 0x011f_df9c);
        s.assign(e, 0x44, 0x011f_dc50);
        states_e7c0(e, s);
        e.set_global::<u32>(0x011f_d540, 0x0040_0380);
        e.set_global::<u32>(0x011f_c960, 0xc);
        e.set_global::<u32>(0x011f_bd80, 0x80);
        e.set_global::<u32>(0x011f_b1a0, 0x304);
        s.switch(e, 0x011f_e7bc);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfa0);
        s.assign(e, 0x44, 0x011f_dc54);
        states_e7bc(e, s);
        e.set_global::<u32>(0x011f_d444, 0);
        e.set_global::<u32>(0x011f_c864, 8);
        s.switch(e, 0x011f_e7c8);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfa0);
        s.assign(e, 0x44, 0x011f_dc58);
        states_e7c8(e, s);
        e.set_global::<u32>(0x011f_d450, 0);
        e.set_global::<u32>(0x011f_c870, 8);
        s.switch(e, 0x011f_e7b4);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfa4);
        s.assign(e, 0x44, 0x011f_dc5c);
        states_e7bc(e, s);
        e.set_global::<u32>(0x011f_d43c, 0x80);
        e.set_global::<u32>(0x011f_c85c, 8);
        e.set_global::<u32>(0x011f_b09c, 0);
        s.switch(e, 0x011f_e7cc);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfa8);
        s.assign(e, 0x44, 0x011f_dc60);
        states_e7c8(e, s);
        e.set_global::<u32>(0x011f_d454, 0x80);
        e.set_global::<u32>(0x011f_c874, 0x1c);
        e.set_global::<u32>(0x011f_b0b4, 0);
        s.switch(e, 0x011f_e248);
        stages_e248(e, s);
        s.assign(e, 0x5c, 0x011f_df30);
        s.assign(e, 0x44, 0x011f_dbf8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_ced0, 0xf0);
        e.set_global::<u32>(0x011f_c2f0, 0xc);
        e.set_global::<u32>(0x011f_b710, 0xe0);
        e.set_global::<u32>(0x011f_ab30, 4);
        s.switch(e, 0x011f_e7d4);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dc78);
        e.set_global::<u32>(0x011f_d45c, 0x300);
        e.set_global::<u32>(0x011f_c87c, 0xac);
        e.set_global::<u32>(0x011f_bc9c, 0x300);
        e.set_global::<u32>(0x011f_b0bc, 0x84);
        s.switch(e, 0x011f_e7dc);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dc80);
        e.set_global::<u32>(0x011f_d464, 0x300);
        e.set_global::<u32>(0x011f_c884, 0xac);
        e.set_global::<u32>(0x011f_bca4, 0x300);
        e.set_global::<u32>(0x011f_b0c4, 0x84);
        s.switch(e, 0x011f_e7d8);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dc7c);
        e.set_global::<u32>(0x011f_d460, 0x370);
        e.set_global::<u32>(0x011f_c880, 0xac);
        e.set_global::<u32>(0x011f_bca0, 0x360);
        e.set_global::<u32>(0x011f_b0c0, 0x84);
        s.switch(e, 0x011f_e7e0);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dc84);
        e.set_global::<u32>(0x011f_d468, 0x370);
        e.set_global::<u32>(0x011f_c888, 0xac);
        e.set_global::<u32>(0x011f_bca8, 0x360);
        e.set_global::<u32>(0x011f_b0c8, 0x84);
        s.switch(e, 0x011f_e7e4);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dc88);
        e.set_global::<u32>(0x011f_d46c, 0x300);
        e.set_global::<u32>(0x011f_c88c, 0xfac);
        e.set_global::<u32>(0x011f_bcac, 0x300);
        e.set_global::<u32>(0x011f_b0cc, 0x84);
        s.switch(e, 0x011f_e7ec);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dc90);
        e.set_global::<u32>(0x011f_d474, 0x300);
        e.set_global::<u32>(0x011f_c894, 0xfac);
        e.set_global::<u32>(0x011f_bcb4, 0x300);
        e.set_global::<u32>(0x011f_b0d4, 0x84);
        s.switch(e, 0x011f_e7e8);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dc8c);
        e.set_global::<u32>(0x011f_d470, 0x370);
        e.set_global::<u32>(0x011f_c890, 0x7ac);
        e.set_global::<u32>(0x011f_bcb0, 0x360);
        e.set_global::<u32>(0x011f_b0d0, 0x84);
        s.switch(e, 0x011f_e7f0);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dc94);
        e.set_global::<u32>(0x011f_d478, 0x370);
        e.set_global::<u32>(0x011f_c898, 0x7ac);
        e.set_global::<u32>(0x011f_bcb8, 0x360);
        e.set_global::<u32>(0x011f_b0d8, 0x84);
        s.switch(e, 0x011f_e7f4);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dc98);
        e.set_global::<u32>(0x011f_d47c, 0x300);
        e.set_global::<u32>(0x011f_c89c, 0xac);
        e.set_global::<u32>(0x011f_bcbc, 0x300);
        e.set_global::<u32>(0x011f_b0dc, 0x84);
        s.switch(e, 0x011f_e7fc);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dca0);
        e.set_global::<u32>(0x011f_d484, 0x300);
        e.set_global::<u32>(0x011f_c8a4, 0xac);
        e.set_global::<u32>(0x011f_bcc4, 0x300);
        e.set_global::<u32>(0x011f_b0e4, 0x84);
        s.switch(e, 0x011f_e7f8);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dc9c);
        e.set_global::<u32>(0x011f_d480, 0x370);
        e.set_global::<u32>(0x011f_c8a0, 0xac);
        e.set_global::<u32>(0x011f_bcc0, 0x360);
        e.set_global::<u32>(0x011f_b0e0, 0x84);
        s.switch(e, 0x011f_e800);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dca4);
        e.set_global::<u32>(0x011f_d488, 0x370);
        e.set_global::<u32>(0x011f_c8a8, 0xac);
        e.set_global::<u32>(0x011f_bcc8, 0x360);
        e.set_global::<u32>(0x011f_b0e8, 0x84);
        s.switch(e, 0x011f_e804);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dca8);
        e.set_global::<u32>(0x011f_d48c, 0x300);
        e.set_global::<u32>(0x011f_c8ac, 0xfac);
        e.set_global::<u32>(0x011f_bccc, 0x300);
        e.set_global::<u32>(0x011f_b0ec, 0x84);
        s.switch(e, 0x011f_e80c);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcb0);
        e.set_global::<u32>(0x011f_d494, 0x300);
        e.set_global::<u32>(0x011f_c8b4, 0xfac);
        e.set_global::<u32>(0x011f_bcd4, 0x300);
        e.set_global::<u32>(0x011f_b0f4, 0x84);
        s.switch(e, 0x011f_e808);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dcac);
        e.set_global::<u32>(0x011f_d490, 0x370);
        e.set_global::<u32>(0x011f_c8b0, 0x7ac);
        e.set_global::<u32>(0x011f_bcd0, 0x360);
        e.set_global::<u32>(0x011f_b0f0, 0x84);
        s.switch(e, 0x011f_e810);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dcb4);
        e.set_global::<u32>(0x011f_d498, 0x370);
        e.set_global::<u32>(0x011f_c8b8, 0x7ac);
        e.set_global::<u32>(0x011f_bcd8, 0x360);
        e.set_global::<u32>(0x011f_b0f8, 0x84);
        s.switch(e, 0x011f_e814);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcb8);
        e.set_global::<u32>(0x011f_d49c, 0x300);
        e.set_global::<u32>(0x011f_c8bc, 0xac);
        e.set_global::<u32>(0x011f_bcdc, 0x300);
        e.set_global::<u32>(0x011f_b0fc, 0x84);
        s.switch(e, 0x011f_e81c);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcc0);
        e.set_global::<u32>(0x011f_d4a4, 0x300);
        e.set_global::<u32>(0x011f_c8c4, 0xac);
        e.set_global::<u32>(0x011f_bce4, 0x300);
        e.set_global::<u32>(0x011f_b104, 0x84);
        s.switch(e, 0x011f_e818);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dcbc);
        e.set_global::<u32>(0x011f_d4a0, 0x370);
        e.set_global::<u32>(0x011f_c8c0, 0xac);
        e.set_global::<u32>(0x011f_bce0, 0x360);
        e.set_global::<u32>(0x011f_b100, 0x84);
        s.switch(e, 0x011f_e820);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dcc4);
        e.set_global::<u32>(0x011f_d4a8, 0x370);
        e.set_global::<u32>(0x011f_c8c8, 0xac);
        e.set_global::<u32>(0x011f_bce8, 0x360);
        e.set_global::<u32>(0x011f_b108, 0x84);
        s.switch(e, 0x011f_e824);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcc8);
        e.set_global::<u32>(0x011f_d4ac, 0x300);
        e.set_global::<u32>(0x011f_c8cc, 0xfac);
        e.set_global::<u32>(0x011f_bcec, 0x300);
        e.set_global::<u32>(0x011f_b10c, 0x84);
        s.switch(e, 0x011f_e82c);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcd0);
        e.set_global::<u32>(0x011f_d4b4, 0x300);
        e.set_global::<u32>(0x011f_c8d4, 0xfac);
        e.set_global::<u32>(0x011f_bcf4, 0x300);
        e.set_global::<u32>(0x011f_b114, 0x84);
        s.switch(e, 0x011f_e828);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dccc);
        e.set_global::<u32>(0x011f_d4b0, 0x370);
        e.set_global::<u32>(0x011f_c8d0, 0x7ac);
        e.set_global::<u32>(0x011f_bcf0, 0x360);
        e.set_global::<u32>(0x011f_b110, 0x84);
        s.switch(e, 0x011f_e830);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.assign(e, 0x44, 0x011f_dcd4);
        e.set_global::<u32>(0x011f_d4b8, 0x370);
        e.set_global::<u32>(0x011f_c8d8, 0x7ac);
        e.set_global::<u32>(0x011f_bcf8, 0x360);
        e.set_global::<u32>(0x011f_b118, 0x84);
        s.switch(e, 0x011f_e834);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dcd8);
        e.set_global::<u32>(0x011f_d4bc, 0x300);
        e.set_global::<u32>(0x011f_c8dc, 0xac);
        e.set_global::<u32>(0x011f_bcfc, 0x300);
        e.set_global::<u32>(0x011f_b11c, 0x84);
        s.switch(e, 0x011f_e83c);
        stages_e7d4(e, s);
        s.assign(e, 0x5c, 0x011f_dfec);
        s.assign(e, 0x44, 0x011f_dce0);
        e.set_global::<u32>(0x011f_d4c4, 0x300);
        e.set_global::<u32>(0x011f_c8e4, 0xac);
        e.set_global::<u32>(0x011f_bd04, 0x300);
        e.set_global::<u32>(0x011f_b124, 0x84);
        s.switch(e, 0x011f_e838);
        stages_e7d8(e, s);
        s.assign(e, 0x5c, 0x011f_dff0);
        s.pixel(e, 0x011f_dcdc);
        e.set_global::<u32>(0x011f_d4c0, 0x370);
        e.set_global::<u32>(0x011f_c8e0, 0xac);
        e.set_global::<u32>(0x011f_bd00, 0x360);
        e.set_global::<u32>(0x011f_b120, 0x84);
        s.switch(e, 0x011f_e840);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dce4);
        e.set_global::<u32>(0x011f_d4c8, 0x370);
        e.set_global::<u32>(0x011f_c8e8, 0xac);
        e.set_global::<u32>(0x011f_bd08, 0x360);
        e.set_global::<u32>(0x011f_b128, 0x84);
        s.switch(e, 0x011f_e844);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dce8);
        e.set_global::<u32>(0x011f_d4cc, 0x300);
        e.set_global::<u32>(0x011f_c8ec, 0xfac);
        e.set_global::<u32>(0x011f_bd0c, 0x300);
        e.set_global::<u32>(0x011f_b12c, 0x84);
        s.switch(e, 0x011f_e84c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dcf0);
        e.set_global::<u32>(0x011f_d4d4, 0x300);
        e.set_global::<u32>(0x011f_c8f4, 0xfac);
        e.set_global::<u32>(0x011f_bd14, 0x300);
        e.set_global::<u32>(0x011f_b134, 0x84);
        s.switch(e, 0x011f_e848);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dcec);
        e.set_global::<u32>(0x011f_d4d0, 0x370);
        e.set_global::<u32>(0x011f_c8f0, 0x7ac);
        e.set_global::<u32>(0x011f_bd10, 0x360);
        e.set_global::<u32>(0x011f_b130, 0x84);
        s.switch(e, 0x011f_e850);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dcf4);
        e.set_global::<u32>(0x011f_d4d8, 0x370);
        e.set_global::<u32>(0x011f_c8f8, 0x7ac);
        e.set_global::<u32>(0x011f_bd18, 0x360);
        e.set_global::<u32>(0x011f_b138, 0x84);
        s.switch(e, 0x011f_e854);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dcf8);
        e.set_global::<u32>(0x011f_d4dc, 0x300);
        e.set_global::<u32>(0x011f_c8fc, 0xac);
        e.set_global::<u32>(0x011f_bd1c, 0x300);
        e.set_global::<u32>(0x011f_b13c, 0x84);
        s.switch(e, 0x011f_e85c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd00);
        e.set_global::<u32>(0x011f_d4e4, 0x300);
        e.set_global::<u32>(0x011f_c904, 0xac);
        e.set_global::<u32>(0x011f_bd24, 0x300);
        e.set_global::<u32>(0x011f_b144, 0x84);
        s.switch(e, 0x011f_e858);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dcfc);
        e.set_global::<u32>(0x011f_d4e0, 0x370);
        e.set_global::<u32>(0x011f_c900, 0xac);
        e.set_global::<u32>(0x011f_bd20, 0x360);
        e.set_global::<u32>(0x011f_b140, 0x84);
        s.switch(e, 0x011f_e860);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd04);
        e.set_global::<u32>(0x011f_d4e8, 0x370);
        e.set_global::<u32>(0x011f_c908, 0xac);
        e.set_global::<u32>(0x011f_bd28, 0x360);
        e.set_global::<u32>(0x011f_b148, 0x84);
        s.switch(e, 0x011f_e864);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd08);
        e.set_global::<u32>(0x011f_d4ec, 0x300);
        e.set_global::<u32>(0x011f_c90c, 0xfac);
        e.set_global::<u32>(0x011f_bd2c, 0x300);
        e.set_global::<u32>(0x011f_b14c, 0x84);
        s.switch(e, 0x011f_e86c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd10);
        e.set_global::<u32>(0x011f_d4f4, 0x300);
        e.set_global::<u32>(0x011f_c914, 0xfac);
        e.set_global::<u32>(0x011f_bd34, 0x300);
        e.set_global::<u32>(0x011f_b154, 0x84);
        s.switch(e, 0x011f_e868);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd0c);
        e.set_global::<u32>(0x011f_d4f0, 0x370);
        e.set_global::<u32>(0x011f_c910, 0x7ac);
        e.set_global::<u32>(0x011f_bd30, 0x360);
        e.set_global::<u32>(0x011f_b150, 0x84);
        s.switch(e, 0x011f_e870);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd14);
        e.set_global::<u32>(0x011f_d4f8, 0x370);
        e.set_global::<u32>(0x011f_c918, 0x7ac);
        e.set_global::<u32>(0x011f_bd38, 0x360);
        e.set_global::<u32>(0x011f_b158, 0x84);
        s.switch(e, 0x011f_e874);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd18);
        e.set_global::<u32>(0x011f_d4fc, 0x300);
        e.set_global::<u32>(0x011f_c91c, 0xac);
        e.set_global::<u32>(0x011f_bd3c, 0x300);
        e.set_global::<u32>(0x011f_b15c, 0x84);
        s.switch(e, 0x011f_e87c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd20);
        e.set_global::<u32>(0x011f_d504, 0x300);
        e.set_global::<u32>(0x011f_c924, 0xac);
        e.set_global::<u32>(0x011f_bd44, 0x300);
        e.set_global::<u32>(0x011f_b164, 0x84);
        s.switch(e, 0x011f_e878);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd1c);
        e.set_global::<u32>(0x011f_d500, 0x370);
        e.set_global::<u32>(0x011f_c920, 0xac);
        e.set_global::<u32>(0x011f_bd40, 0x360);
        e.set_global::<u32>(0x011f_b160, 0x84);
        s.switch(e, 0x011f_e880);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd24);
        e.set_global::<u32>(0x011f_d508, 0x370);
        e.set_global::<u32>(0x011f_c928, 0xac);
        e.set_global::<u32>(0x011f_bd48, 0x360);
        e.set_global::<u32>(0x011f_b168, 0x84);
        s.switch(e, 0x011f_e884);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd28);
        e.set_global::<u32>(0x011f_d50c, 0x300);
        e.set_global::<u32>(0x011f_c92c, 0xfac);
        e.set_global::<u32>(0x011f_bd4c, 0x300);
        e.set_global::<u32>(0x011f_b16c, 0x84);
        s.switch(e, 0x011f_e88c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd30);
        e.set_global::<u32>(0x011f_d514, 0x300);
        e.set_global::<u32>(0x011f_c934, 0xfac);
        e.set_global::<u32>(0x011f_bd54, 0x300);
        e.set_global::<u32>(0x011f_b174, 0x84);
        s.switch(e, 0x011f_e888);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd2c);
        e.set_global::<u32>(0x011f_d510, 0x370);
        e.set_global::<u32>(0x011f_c930, 0x7ac);
        e.set_global::<u32>(0x011f_bd50, 0x360);
        e.set_global::<u32>(0x011f_b170, 0x84);
        s.switch(e, 0x011f_e888);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd34);
        e.set_global::<u32>(0x011f_d518, 0x370);
        e.set_global::<u32>(0x011f_c938, 0x7ac);
        e.set_global::<u32>(0x011f_bd58, 0x360);
        e.set_global::<u32>(0x011f_b178, 0x84);
        s.switch(e, 0x011f_e894);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd38);
        e.set_global::<u32>(0x011f_d51c, 0x300);
        e.set_global::<u32>(0x011f_c93c, 0xac);
        e.set_global::<u32>(0x011f_bd5c, 0x300);
        e.set_global::<u32>(0x011f_b17c, 0x84);
        s.switch(e, 0x011f_e89c);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd40);
        e.set_global::<u32>(0x011f_d524, 0x300);
        e.set_global::<u32>(0x011f_c944, 0xac);
        e.set_global::<u32>(0x011f_bd64, 0x300);
        e.set_global::<u32>(0x011f_b184, 0x84);
        s.switch(e, 0x011f_e898);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd3c);
        e.set_global::<u32>(0x011f_d520, 0x370);
        e.set_global::<u32>(0x011f_c940, 0xac);
        e.set_global::<u32>(0x011f_bd60, 0x360);
        e.set_global::<u32>(0x011f_b180, 0x84);
        s.switch(e, 0x011f_e8a0);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd44);
        e.set_global::<u32>(0x011f_d528, 0x370);
        e.set_global::<u32>(0x011f_c948, 0xac);
        e.set_global::<u32>(0x011f_bd68, 0x360);
        e.set_global::<u32>(0x011f_b188, 0x84);
        s.switch(e, 0x011f_e8a4);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd48);
        e.set_global::<u32>(0x011f_d52c, 0x300);
        e.set_global::<u32>(0x011f_c94c, 0xfac);
        e.set_global::<u32>(0x011f_bd6c, 0x300);
        e.set_global::<u32>(0x011f_b18c, 0x84);
        s.switch(e, 0x011f_e8ac);
        stages_e7d4(e, s);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd50);
        e.set_global::<u32>(0x011f_d534, 0x300);
        e.set_global::<u32>(0x011f_c954, 0xfac);
        e.set_global::<u32>(0x011f_bd74, 0x300);
        e.set_global::<u32>(0x011f_b194, 0x84);
        s.switch(e, 0x011f_e8a8);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd4c);
        e.set_global::<u32>(0x011f_d530, 0x370);
        e.set_global::<u32>(0x011f_c950, 0x7ac);
        e.set_global::<u32>(0x011f_bd70, 0x360);
        e.set_global::<u32>(0x011f_b190, 0x84);
        s.switch(e, 0x011f_e8b0);
        stages_e7d8(e, s);
        s.vertex(e, 0x011f_dff0);
        s.pixel(e, 0x011f_dd54);
        e.set_global::<u32>(0x011f_d538, 0x370);
        e.set_global::<u32>(0x011f_c958, 0x7ac);
        e.set_global::<u32>(0x011f_bd78, 0x360);
        e.set_global::<u32>(0x011f_b198, 0x84);
        s.switch(e, 0x011f_e8b4);
        s.vertex(e, 0x011f_dfec);
        s.pixel(e, 0x011f_dd58);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d53c, 0x300);
        e.set_global::<u32>(0x011f_c95c, 4);
        e.set_global::<u32>(0x011f_bd7c, 0x300);
        e.set_global::<u32>(0x011f_b19c, 4);
        s.switch(e, 0x011f_e7c4);
        stages_e248(e, s);
        s.vertex(e, 0x011f_df34);
        s.pixel(e, 0x011f_dbfc);
        states_e7c0(e, s);
        e.set_global::<u32>(0x011f_d44c, 0xf0);
        e.set_global::<u32>(0x011f_c86c, 0xc);
        e.set_global::<u32>(0x011f_bc8c, 0xe0);
        e.set_global::<u32>(0x011f_b0ac, 4);
        s.switch(e, 0x011f_e7b8);
        stages_e7b8(e, s);
        s.vertex(e, 0x011f_df38);
        s.pixel(e, 0x011f_dc00);
        states_e7b8(e, s);
        e.set_global::<u32>(0x011f_c860, 0xc);
        e.set_global::<u32>(0x011f_d440, 0x80);
        e.set_global::<u32>(0x011f_b0a0, 4);
        s.switch(e, 0x011f_e7d0);
        stages_e7b8(e, s);
        s.vertex(e, 0x011f_df44);
        s.pixel(e, 0x011f_dc0c);
        states_e7c8(e, s);
        e.set_global::<u32>(0x011f_d458, 0x80);
        e.set_global::<u32>(0x011f_c878, 0x1c);
        e.set_global::<u32>(0x011f_b0b8, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c00be0
pub fn setup_c00be0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e938);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfb8);
        s.assign(e, 0x44, 0x011f_dc6c);
        states_e938(e, s);
        e.set_global::<u32>(0x011f_d5c0, 0);
        e.set_global::<u32>(0x011f_c9e0, 0);
        s.switch(e, 0x011f_e93c);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_dfbc);
        s.assign(e, 0x44, 0x011f_dc6c);
        states_e938(e, s);
        e.set_global::<u32>(0x011f_d5c4, 0);
        e.set_global::<u32>(0x011f_c9e4, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c01020
pub fn setup_c01020(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e780);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_df6c);
        s.assign(e, 0x44, 0x011f_dc34);
        states_e780(e, s);
        e.set_global::<u32>(0x011f_d408, 0x4000);
        e.set_global::<u32>(0x011f_c828, 0x0002_0000);
        s.switch(e, 0x011f_e784);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_df70);
        s.assign(e, 0x44, 0x011f_dc34);
        states_e780(e, s);
        e.set_global::<u32>(0x011f_d40c, 0x8800);
        e.set_global::<u32>(0x011f_c82c, 0x0002_0000);
        s.switch(e, 0x011f_e788);
        stages_e01c(e, s);
        s.assign(e, 0x5c, 0x011f_df74);
        s.assign(e, 0x44, 0x011f_dc38);
        states_e788(e, s);
        e.set_global::<u32>(0x011f_d410, 0x0001_4400);
        e.set_global::<u32>(0x011f_c830, 0x0002_0000);
        s.switch(e, 0x011f_e78c);
        s.assign(e, 0x5c, 0x011f_df78);
        s.assign(e, 0x44, 0x011f_dc3c);
        states_e78c(e, s);
        e.set_global::<u32>(0x011f_d414, 0);
        e.set_global::<u32>(0x011f_c834, 0);
        s.switch(e, 0x011f_e790);
        s.assign(e, 0x5c, 0x011f_df7c);
        s.assign(e, 0x44, 0x011f_dc3c);
        states_e78c(e, s);
        e.set_global::<u32>(0x011f_d418, 0x800);
        e.set_global::<u32>(0x011f_c838, 0);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c017c0
pub fn setup_c017c0(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e794);
        s.assign(e, 0x5c, 0x011f_df80);
        s.assign(e, 0x44, 0x011f_dc40);
        states_e794(e, s);
        e.set_global::<u32>(0x011f_d41c, 0x0008_4000);
        e.set_global::<u32>(0x011f_c83c, 0);
        s.switch(e, 0x011f_e798);
        s.assign(e, 0x5c, 0x011f_df84);
        s.assign(e, 0x44, 0x011f_dc40);
        states_e794(e, s);
        e.set_global::<u32>(0x011f_d420, 0x0008_8800);
        e.set_global::<u32>(0x011f_c840, 0);
        s.switch(e, 0x011f_e79c);
        s.assign(e, 0x5c, 0x011f_df88);
        s.assign(e, 0x44, 0x011f_dc40);
        states_e794(e, s);
        e.set_global::<u32>(0x011f_d424, 0x0008_4000);
        e.set_global::<u32>(0x011f_c844, 0);
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c01c20
pub fn setup_c01c20(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e7a0);
        s.assign(e, 0x5c, 0x011f_df8c);
        s.assign(e, 0x44, 0x011f_dc44);
        states_e7a0(e, s);
        e.set_global::<u32>(0x011f_d428, 0x0038_4000);
        e.set_global::<u32>(0x011f_c848, 0);
        s.switch(e, 0x011f_e7a4);
        s.assign(e, 0x5c, 0x011f_df90);
        s.assign(e, 0x44, 0x011f_dc44);
        states_e7a0(e, s);
        e.set_global::<u32>(0x011f_d42c, 0x0038_9800);
        e.set_global::<u32>(0x011f_c84c, 0);
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c01f60
pub fn setup_c01f60(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e7a8);
        s.assign(e, 0x5c, 0x011f_dfac);
        s.assign(e, 0x44, 0x011f_dc64);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d430, 0x4000);
        e.set_global::<u32>(0x011f_c850, 0);
        s.switch(e, 0x011f_e7ac);
        s.assign(e, 0x5c, 0x011f_dfb0);
        s.assign(e, 0x44, 0x011f_dc64);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_d434, 0x8800);
        e.set_global::<u32>(0x011f_c854, 0);
        s.switch(e, 0x011f_e7b0);
        s.assign(e, 0x5c, 0x011f_dfb4);
        s.assign(e, 0x44, 0x011f_dc68);
        states_e7b0(e, s);
        e.set_global::<u32>(0x011f_d438, 0);
        e.set_global::<u32>(0x011f_c858, 0);
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00c02340
pub fn setup_c02340(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_eb58);
        s.assign(e, 0x5c, 0x011f_dfcc);
        s.assign(e, 0x44, 0x011f_dc70);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d7e0, 0x4004);
        e.set_global::<u32>(0x011f_cc00, 0x0014_0040);
        s.switch(e, 0x011f_eb5c);
        s.assign(e, 0x5c, 0x011f_dfd0);
        s.assign(e, 0x44, 0x011f_dc70);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d7e4, 0x8800);
        e.set_global::<u32>(0x011f_cc04, 0x0014_0040);
        s.switch(e, 0x011f_eb70);
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.assign(e, 0x5c, 0x011f_dfd4);
        s.assign(e, 0x44, 0x011f_dc74);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d7f8, 0x4004);
        e.set_global::<u32>(0x011f_cc18, 0x0014_0040);
        s.switch(e, 0x011f_eb74);
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.assign(e, 0x5c, 0x011f_dfd8);
        s.assign(e, 0x44, 0x011f_dc74);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d7fc, 0x8800);
        e.set_global::<u32>(0x011f_cc1c, 0x0014_0040);
        s.switch(e, 0x011f_eb88);
        s.assign(e, 0x5c, 0x011f_dfdc);
        s.assign(e, 0x44, 0x011f_dc70);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d810, 0x4004);
        e.set_global::<u32>(0x011f_cc30, 0x0014_0040);
        s.switch(e, 0x011f_eb8c);
        s.assign(e, 0x5c, 0x011f_dfe0);
        s.assign(e, 0x44, 0x011f_dc70);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d814, 0x8800);
        e.set_global::<u32>(0x011f_cc34, 0x0014_0040);
        s.switch(e, 0x011f_eba0);
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.assign(e, 0x5c, 0x011f_dfe4);
        s.assign(e, 0x44, 0x011f_dc74);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d828, 0x4004);
        e.set_global::<u32>(0x011f_cc48, 0x0014_0040);
        s.switch(e, 0x011f_eba4);
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.assign(e, 0x5c, 0x011f_dfe8);
        s.assign(e, 0x44, 0x011f_dc74);
        states_eb58(e, s);
        e.set_global::<u32>(0x011f_d82c, 0x8800);
        e.set_global::<u32>(0x011f_cc4c, 0x0014_0040);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Typed from 00bea040
pub fn setup_bea040(e: &mut Engine) {
    e.with_stack(8, |e, frame| {
        let s = Slots(frame.addr());
        s.acquire(e, 0x011f_e244);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddec);
        s.assign(e, 0x44, 0x011f_dae8);
        states_e158(e, s);
        e.set_global::<u32>(0x011f_cecc, 0x80);
        e.set_global::<u32>(0x011f_c2ec, 0xc);
        e.set_global::<u32>(0x011f_b70c, 0x80);
        e.set_global::<u32>(0x011f_ab2c, 0xc);
        s.switch(e, 0x011f_e7c0);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddf0);
        s.assign(e, 0x44, 0x011f_daec);
        states_e7c0(e, s);
        e.set_global::<u32>(0x011f_d448, 0x80);
        e.set_global::<u32>(0x011f_c868, 0xc);
        e.set_global::<u32>(0x011f_bc88, 0x80);
        e.set_global::<u32>(0x011f_b0a8, 4);
        s.switch(e, 0x011f_e7bc);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddf4);
        s.assign(e, 0x44, 0x011f_daf0);
        states_e7bc(e, s);
        e.set_global::<u32>(0x011f_d444, 0);
        e.set_global::<u32>(0x011f_c864, 8);
        s.switch(e, 0x011f_e7c8);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddf4);
        s.assign(e, 0x44, 0x011f_daf4);
        states_e7c8(e, s);
        e.set_global::<u32>(0x011f_d450, 0);
        e.set_global::<u32>(0x011f_c870, 8);
        s.switch(e, 0x011f_e7b4);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddf8);
        s.assign(e, 0x44, 0x011f_daf8);
        states_e7bc(e, s);
        e.set_global::<u32>(0x011f_b70c, 0x80);
        e.set_global::<u32>(0x011f_d43c, 0x80);
        e.set_global::<u32>(0x011f_c85c, 8);
        s.switch(e, 0x011f_e7cc);
        stages_e164(e, s);
        s.assign(e, 0x5c, 0x011f_ddfc);
        s.assign(e, 0x44, 0x011f_dafc);
        states_e7c8(e, s);
        e.set_global::<u32>(0x011f_d454, 0x80);
        e.set_global::<u32>(0x011f_c874, 8);
        stage_release(e, s.stage(e));
        release_held_pass(e, s.pass(e));
    });
}

// Layouts and state groups are named after the first pass slot that uses them.
fn stages_e01c(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 1 {
        s.append(e, 1);
    }
}
fn stages_e15c(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 1 {
        s.append(e, 2);
    }
}
fn stages_e164(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 2 {
        s.append(e, 2);
    }
}
fn stages_e190(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 3 {
        s.append(e, 3);
    }
}
fn stages_e198(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 4 {
        s.append(e, 4);
    }
}
fn stages_e1d8(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 3 {
        s.append(e, 4);
    }
}
fn stages_e1e8(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 4 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 3, 2);
        s.stage_texture(e, 0x011f_9534, false);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 2, 3, 2);
        s.stage_texture(e, 0x011f_9538, false);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.stage_texture(e, 0x011f_950c, false);
        s.attach(e, None);
    }
}
fn stages_e3e4(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 8 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, Some(5));
        s.new_stage(e);
        s.configure(e, 6, 1, 2);
        s.attach(e, Some(6));
        s.new_stage(e);
        s.configure(e, 7, 3, 0);
        s.attach(e, Some(7));
    }
}
fn stages_e8cc(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 8 {
        s.new_stage(e);
        s.configure(e, 0, 3, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 3, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, Some(5));
        s.new_stage(e);
        s.configure(e, 6, 1, 2);
        s.attach(e, Some(6));
        s.new_stage(e);
        s.configure(e, 7, 3, 0);
        s.attach(e, Some(7));
    }
}
fn stages_e3f0(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 8 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.address_mode(e, 0);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.address_mode(e, 0);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, Some(5));
        s.new_stage(e);
        s.configure(e, 6, 1, 2);
        s.attach(e, Some(6));
        s.new_stage(e);
        s.configure(e, 7, 1, 0);
        s.attach(e, Some(7));
    }
}
fn stages_e8c4(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 8 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, Some(5));
        s.new_stage(e);
        s.configure(e, 6, 1, 2);
        s.address_mode(e, 0);
        s.attach(e, Some(6));
        s.new_stage(e);
        s.configure(e, 7, 3, 0);
        s.attach(e, Some(7));
    }
}
fn stages_e354(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 7 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.configure(e, 3, 1, 2);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 1, 2);
        s.attach(e, Some(5));
        s.new_stage(e);
        s.configure(e, 6, 3, 0);
        s.attach(e, Some(6));
    }
}
fn stages_e4c0(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 4 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.stage_texture(e, 0x011f_9534, true);
        s.configure(e, 3, 3, 0);
        s.attach(e, Some(3));
    }
}
fn stages_e4fc(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 4 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, Some(0));
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.stage_texture(e, 0x011f_9534, false);
        s.configure(e, 3, 3, 0);
        s.attach(e, Some(3));
    }
}
fn stages_e560(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 6 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.stage_texture(e, 0x011f_9534, true);
        s.configure(e, 3, 3, 0);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 3, 0);
        s.attach(e, Some(5));
    }
}
fn stages_e590(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 6 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, Some(1));
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, Some(2));
        s.new_stage(e);
        s.stage_texture(e, 0x011f_9534, true);
        s.configure(e, 3, 3, 0);
        s.attach(e, Some(3));
        s.new_stage(e);
        s.configure(e, 4, 1, 2);
        s.attach(e, Some(4));
        s.new_stage(e);
        s.configure(e, 5, 1, 2);
        s.attach(e, Some(5));
    }
}
fn stages_e924(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 2 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.stage_texture(e, 0x011f_9544, true);
        s.attach(e, None);
    }
}
fn stages_e8b8(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 2 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.address_mode(e, 0);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.address_mode(e, 0);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        let texture = if e.global::<u8>(0x011a_d80c) != 0 {
            0x011f_953c
        } else {
            0x011f_9540
        };
        s.stage_texture(e, texture, true);
        s.address_mode(e, 3);
        s.attach(e, None);
    }
}
fn stages_e248(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 4 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 2, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 3, 3, 0);
        s.attach(e, None);
    }
}
fn stages_e7d4(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 14 {
        s.append(e, 14);
    }
}
fn stages_e7d8(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 16 {
        s.append(e, 16);
    }
}
fn stages_e7b8(e: &mut Engine, s: Slots) {
    if e.mem.u32(s.pass(e) + 0x18) < 3 {
        s.new_stage(e);
        s.configure(e, 0, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 1, 1, 2);
        s.attach(e, None);
        s.new_stage(e);
        s.configure(e, 2, 3, 0);
        s.stage_texture(e, 0x011f_9534, true);
        s.attach(e, None);
    }
}
fn states_e01c(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (7, 1), (0x17, 2), (0xe, 0), (0x16, 1)]);
}
fn states_e158(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 4), (0xe, 1)]);
}
fn states_e160(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 1), (7, 1), (0x17, 4), (0xe, 1)]);
}
fn states_eb50(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 1), (7, 1), (0x17, 4), (0xe, 0)]);
}
fn states_e19c(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xf, 1),
            (7, 1),
            (0x17, 4),
            (0xe, 1),
        ],
    );
}
fn states_e204(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 0),
            (0x13, 5),
            (0x14, 6),
            (0xf, 1),
            (7, 1),
            (0x17, 4),
            (0xe, 1),
        ],
    );
}
fn states_e1ac(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xf, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 1),
        ],
    );
}
fn states_e4a8(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x13, 2), (0x14, 2)]);
}
fn states_e520(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x13, 9), (0x14, 1)]);
}
fn states_e908(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 2),
            (0x14, 2),
            (0xf, 0),
            (7, 1),
            (0x17, 3),
            (0xe, 0),
        ],
    );
}
fn states_e940(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xf, 0),
            (7, 1),
            (0x17, 3),
            (0xe, 0),
        ],
    );
}
fn states_dffc(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 4), (0xe, 1), (0xa8, 0)],
    );
}
fn states_e000(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 0), (0xf, 1), (7, 1), (0x17, 4), (0xe, 1), (0xa8, 0)],
    );
}
fn states_e008(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 0), (0xf, 1), (7, 1), (0x17, 4), (0xe, 1), (0xa8, 0)],
    );
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
}
fn states_e010(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 4), (0xe, 1), (0xa8, 3)],
    );
}
fn states_e014(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 0), (0xf, 1), (7, 1), (0x17, 4), (0xe, 1), (0xa8, 3)],
    );
}
fn states_e8cc(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (7, 1), (0x17, 4), (0xe, 1)]);
}
fn states_e8bc(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x1b, 1), (0x13, 9), (0x14, 1), (0xe, 0), (0x98, 0x3f)],
    );
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
}
fn states_e8c0(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 1), (0x13, 9), (0x14, 1), (0xe, 0)]);
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
    s.states(e, &[(0x98, 0x3f)]);
}
fn states_e7c0(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xf, 1),
            (0x19, 5),
            (0x18, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 0),
        ],
    );
}
fn states_e7bc(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x13, 5),
            (0x14, 2),
            (0xf, 1),
            (0x19, 5),
            (0x18, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 0),
        ],
    );
}
fn states_e7c8(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 2),
            (0xf, 1),
            (0x19, 5),
            (0x18, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 0),
        ],
    );
}
fn states_e7b8(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[(0x13, 5), (0x14, 2), (0xf, 0), (7, 1), (0x17, 4), (0xe, 0)],
    );
}
fn states_e938(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xab, 1),
            (0xf, 0),
            (7, 1),
            (0x17, 3),
            (0xe, 0),
        ],
    );
}
fn states_e780(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 0),
            (0xf, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 1),
            (0xa8, 0xf),
        ],
    );
}
fn states_e788(e: &mut Engine, s: Slots) {
    s.states(
        e,
        &[
            (0x1b, 1),
            (0x13, 5),
            (0x14, 6),
            (0xf, 0),
            (7, 1),
            (0x17, 4),
            (0xe, 0),
            (0xa8, 0xf),
        ],
    );
}
fn states_e78c(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 0), (7, 0), (0xe, 0), (0xa8, 0xf)]);
}
fn states_e794(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 4), (0xe, 1)]);
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
}
fn states_e7a0(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 4), (0xe, 1)]);
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
    s.states(e, &[(0x16, 1)]);
}
fn states_e7b0(e: &mut Engine, s: Slots) {
    s.states(e, &[(0x1b, 0), (0xf, 0), (7, 1), (0x17, 8), (0xe, 1)]);
}
fn states_eb58(e: &mut Engine, s: Slots) {
    s.states(e, &[(0xa8, 3)]);
    let value = x87_quiet_bits(e.global::<u32>(0x0120_0458));
    pass_render_state(e, s.pass(e), 0xc3, value);
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00be_2290,delete_shader(Ptr,u32)->Ptr),
        entry!(0x00be_22b0, setup_be22b0()),
        entry!(0x00be_39e0, setup_be39e0()),
        entry!(0x00be_7420, setup_be7420()),
        entry!(0x00be_78e0, setup_be78e0()),
        entry!(0x00be_7f40, setup_be7f40()),
        entry!(0x00be_8960, setup_be8960()),
        entry!(0x00be_8fb0, setup_be8fb0()),
        entry!(0x00be_9920, setup_be9920()),
        entry!(0x00be_ac70, setup_beac70()),
        entry!(0x00be_b070, setup_beb070()),
        entry!(0x00be_b830, setup_beb830()),
        entry!(0x00be_bd20, setup_bebd20()),
        entry!(0x00bf_0720, setup_bf0720()),
        entry!(0x00bf_66c0, setup_bf66c0()),
        entry!(0x00bf_8f70, setup_bf8f70()),
        entry!(0x00bf_96b0, setup_bf96b0()),
        entry!(0x00bf_bf60, setup_bfbf60()),
        entry!(0x00bf_c860, setup_bfc860()),
        entry!(0x00c0_0be0, setup_c00be0()),
        entry!(0x00c0_1020, setup_c01020()),
        entry!(0x00c0_17c0, setup_c017c0()),
        entry!(0x00c0_1c20, setup_c01c20()),
        entry!(0x00c0_1f60, setup_c01f60()),
        entry!(0x00c0_2340, setup_c02340()),
        entry!(0x00be_a040, setup_bea040()),
    ]
}
