//! Differential fixtures for Havok job queue ops.
use engine as _;
mod hkjobqueue_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_queue_ops::hkjobqueue_object;
    use engine_typed::havok::HAVOK;
    #[test]
    fn jumps_to_hook_a_of_the_jobs_type() {
        Diff::new(entry!(0x00d0_4550, hkjobqueue_object::jumps_to_hook_a_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let job_type: u32 = 3;

                let queue = e.mem.alloc(0x200);
                let job = e.mem.alloc(0x80);
                e.mem.set_u8(job + 1, job_type as u8);
                e.mem.set_u32(queue + 0xf8 + 16 * job_type, 0x0900_0201);
                e.mem.set_u32(queue + 0xfc + 16 * job_type, 0x0900_0202);
                e.register(0x0900_0201, |_, _| Ret {
                    eax: 42,
                    ..Ret::default()
                });
                e.register(0x0900_0202, |_, _| Ret {
                    eax: 43,
                    ..Ret::default()
                });


                args![queue, 0x1111u32, job, 0x2222u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn jumps_to_hook_b_of_the_jobs_type() {
        Diff::new(entry!(0x00d0_4570, hkjobqueue_object::jumps_to_hook_b_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let job_type: u32 = 5;

                let queue = e.mem.alloc(0x200);
                let job = e.mem.alloc(0x80);
                e.mem.set_u8(job + 1, job_type as u8);
                e.mem.set_u32(queue + 0xf8 + 16 * job_type, 0x0900_0201);
                e.mem.set_u32(queue + 0xfc + 16 * job_type, 0x0900_0202);
                e.register(0x0900_0201, |_, _| Ret {
                    eax: 42,
                    ..Ret::default()
                });
                e.register(0x0900_0202, |_, _| Ret {
                    eax: 43,
                    ..Ret::default()
                });


                args![queue, 0x1111u32, job, 0x2222u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
