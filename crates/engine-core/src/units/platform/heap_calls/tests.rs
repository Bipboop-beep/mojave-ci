#[cfg(test)]
mod cases {
    use super::super::*;
    use crate::units::platform::tests::thread_engine;
    use crate::units::platform::*;

    #[test]
    fn allocate_then_delete_through_the_game_calls() {
        let mut e = Engine::new();
        let mm = MEMORY_MANAGER;
        let p: Ptr = e.call_as(0x00aa_3e40, &args![mm, 24u32]);
        assert_eq!(e.mem.block_size(p.addr()), Some(24));
        e.call(0x0040_1030, &args![p]);
        assert_eq!(e.mem.block_size(p.addr()), None);
    }

    #[test]
    fn the_task_allocator_gives_and_takes_blocks() {
        let mut e = thread_engine();
        let block = co_task_mem_alloc(&mut e, 0x48);
        assert_ne!(block, 0);
        e.mem.set_u32(block + 0x44, 1);
        co_task_mem_free(&mut e, Ptr::new(block));
        co_task_mem_free(&mut e, Ptr::new(0));
        assert_ne!(co_task_mem_alloc(&mut e, 0), 0);
        assert_eq!(co_initialize_ex(&mut e, 0, 0), 0);
        co_uninitialize(&mut e);
        assert_eq!(
            co_initialize_ex(&mut e, 0, 2),
            0,
            "a new start after CoUninitialize"
        );
    }

    #[test]
    fn heap_alloc_on_the_crt_heap_hands_out_platform_blocks() {
        let mut e = thread_engine();
        let heap = heap_create(&mut e, 0, 0x1000, 0);
        let block = heap_alloc(&mut e, heap, 0, 0x20);
        assert_ne!(block, 0);
        assert_eq!(e.mem.asked_size(block), Some(0x20));
        e.mem.set_u32(block, 0xdead_beef);
        crate::units::crt::allocation::free(&mut e, Ptr::new(block));
        let zeroed = heap_alloc(&mut e, heap, 8, 0x10);
        assert_eq!(e.mem.u32(zeroed), 0);
    }
}
