//! Differential fixtures for Havok ragdoll controller operations.
use engine as _;
mod bhkragdollcontroller_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_controller_ops::bhkragdollcontroller_dispatch;
    use engine_typed::havok::HAVOK;
    const CONSTANT_VECTOR_A: u32 = 0x0126_7e30;

    const CONSTANT_VECTOR_B: u32 = 0x0126_83b0;

    #[test]
    fn fills_the_record_with_defaults() {
        Diff::new(entry!(0x00c7_4ed0, bhkragdollcontroller_dispatch::fills_the_record_with_defaults(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                for (index, bits) in [0x11u32, 0x22, 0x33, 0x44].into_iter().enumerate() {
                    e.mem.set_u32(CONSTANT_VECTOR_A + 4 * index as u32, bits);
                    e.mem
                        .set_u32(CONSTANT_VECTOR_B + 4 * index as u32, bits + 0x100);
                }
                e.mem.set_u32(0x0101_2054, [0x7f80_0001, 0x3f80_0000][case.word(0) as usize]);
                let this = e.mem.alloc(0x90);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkragdollcontroller_ragdoll_pose {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_controller_ops::bhkragdollcontroller_ragdoll_pose;
    use engine_typed::havok::HAVOK;
    #[test]
    fn bhk_ragdoll_controller_cast_ray() {
        Diff::new(entry!(0x00c7_7460, bhkragdollcontroller_ragdoll_pose::bhk_ragdoll_controller_cast_ray(Ptr, u32, u32, u32, u32, u32) -> u32))
            .family_with_doubles(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let base = e.mem.alloc(0x400);
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0101_2054, 1.0);
                let record = e.mem.alloc(0x200);
                e.mem.set_u32(base + 0x22c, record);
                e.mem.set_f32(record + 0x40, 1.0);
                e.mem.set_u8(base + 0x224, 1);
                e.mem.set_u32(base + 0x90, 0x3000);
                let hit = e.mem.alloc(16);
                let from = e.mem.alloc(16);
                let to = e.mem.alloc(16);
                e.mem.set_f32(from + 8, 5.0);
                if case.word(0) != 0 {
                    let pose = e.mem.alloc(0x30);
                    let flags = e.mem.alloc(4);
                    let root = e.mem.alloc(0x30);
                    e.mem.set_u32(base + 0x88, pose);
                    e.mem.set_u32(pose + 0x1c, flags);
                    e.mem.set_u32(pose + 0x10, root);
                    e.mem.set_f32(root + 0x1c, 1.0);
                    e.mem.set_f32(base + 0x2c, 1.0);
                    for lane in 0..4 {
                        e.mem.set_f32(base + 0x30 + lane*4, 1.0);
                        e.mem.set_f32(0x010c_71e0 + lane*4, -0.5);
                    }
                    e.mem.set_f32(0x0101_3ea4, 0.001);
                    for lane in 0..4 {
                        e.mem.set_u32(0x0101_7d10 + 4*lane, 0x7fff_ffff);
                        e.mem.set_f32(0x010e_c7f0 + 4*lane, 1.0);
                    }
                    e.mem.set_f32(record+0x18,5.0);
                    e.mem.set_f32(record+0x38,1.0);
                    e.mem.set_f32(record+0x40,0.25);
                }
                let fraction = e.mem.alloc(4);
                let normal = e.mem.alloc(16);
                e.register_double(0x00c8_2870, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cc_26c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![base, hit, from, to, fraction, normal].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn resolve_leg_bones() {
        Diff::new(entry!(0x00c7_7ac0, bhkragdollcontroller_ragdoll_pose::resolve_leg_bones(Ptr, u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let base = e.mem.alloc(0x400);
                e.map(0x0109_b000, 0x1000);
                e.mem.set_u32(base+0x58,case.word(0)*0x1000);let names = e.mem.alloc(8);
                let setup = e.mem.alloc(16);
                e.mem.set_u32(setup + 4, names);
                let record = e.mem.alloc(0x100);
                let top = e.mem.alloc(0xb0);
                let table = e.mem.alloc(16);
                e.mem.set_u32(top,table);
                e.mem.set_u32(table+12,0x0900_0004);
                e.register_double(0x0900_0004, |_,_| Ret::default());
                let answer = if case.word(0)==0 {0} else {top};
                e.register_double(0x00c4_b470, move |_, _| Ret {
                    eax: answer,
                    ..Ret::default()
                });

                args![base, record, setup].to_vec()
            })
            .goes_by_address(&[0x00c4_b470])
            .run()
            .assert_same();
    }
}
mod bhkragdollcontroller_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_controller_ops::bhkragdollcontroller_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const POINT_COPY: u32 = 0x0045_8620;

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn recorder(e: &mut Engine, log: &CallLog, address: u32, eax: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn floats(e: &Engine, address: u32, count: u32) -> Vec<f32> {
        (0..count).map(|i| e.mem.f32(address + 4 * i)).collect()
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    #[test]
    fn bhk_ragdoll_controller_get_eye_offset() {
        Diff::new(entry!(0x00c7_57b0, bhkragdollcontroller_sdk::bhk_ragdoll_controller_get_eye_offset(Ptr, Ptr) -> bool)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00cd_a8e0,0x00c7_f7a0,0x0045_8620]).setup(|e, case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let eye = e.mem.alloc(0x10);
        put_floats(e, eye, &[1.0+case.word(0) as f32, 2.0, 3.0, 4.0]);
        recorder(e, &log, 0x00cd_a8e0, eye);
        recorder(e, &log, 0x00cd_a180, 0xb0e);
        recorder(e, &log, POINT_COPY, 0);
        let copies = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&copies);
        e.register_double(0x00c7_f7a0, move |e, a| {
            kept.borrow_mut().push((a.to_vec(), floats(e, a[0], 4)));
            Ret::default()
        });
        let this = e.mem.alloc(0x200);
        e.mem.set_u8(this + 0x190, case.word(0) as u8);
        let skeleton = e.mem.alloc(0x40);
        let flags = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x40);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xf0, 0x4242);
        e.mem.set_u32(this + 0x88, skeleton);
        e.mem.set_u32(skeleton + 0x1c, flags);
        e.mem.set_u32(skeleton + 0x10, records);
        e.mem.set_u16(this + 0x144, 2);
args![this, out].to_vec()
}).run().assert_same();
    }
}
