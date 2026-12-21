use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BSLinearTaskThread` (Xbox PDB), PC offsets (0x10 below the PDB's).
    pub struct BSLinearTaskThread: 0x4C {
        /// Virtual function table pointer.
        0x00 vfptr: u32,
        /// `StartProcessing` (Xbox PDB): a `BSSemaphore`, 0xC bytes.
        0x30 StartProcessing: u32,
        /// `FinishedProcessing` (Xbox PDB): a `BSSemaphore`.
        0x3C FinishedProcessing: u32,
        /// `bKillThread` (Xbox PDB).
        0x48 bKillThread: bool,
    }
}

/// `BSSemaphore` wait and release (`this` the semaphore).
const SEMAPHORE_WAIT: u32 = 0x0044_24e0;
const SEMAPHORE_RELEASE: u32 = 0x0044_2550;

// Typed from 008c7720
/// `BSLinearTaskThread::ThreadProc` (Xbox PDB): `OnStartup` (slot 8), then
/// until `bKillThread` is set (checked before and after each wait on
/// `StartProcessing`) runs `RunLinearTasks` (slot 0x10) and releases
/// `FinishedProcessing`; finally `OnShutdown` (slot 0xC) and one more
/// release. Returns 0.
pub fn bs_linear_task_thread_thread_proc(e: &mut Engine, this: Ptr<BSLinearTaskThread>) -> u32 {
    e.vcall(this.addr(), 0x08, &args![]);
    while !e.get(this, BSLinearTaskThread::bKillThread) {
        e.call(SEMAPHORE_WAIT, &args![this.addr() + 0x30]);
        if e.get(this, BSLinearTaskThread::bKillThread) {
            break;
        }
        e.vcall(this.addr(), 0x10, &args![]);
        e.call(SEMAPHORE_RELEASE, &args![this.addr() + 0x3c]);
    }
    e.vcall(this.addr(), 0x0c, &args![]);
    e.call(SEMAPHORE_RELEASE, &args![this.addr() + 0x3c]);
    0
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x008c_7720,
        bs_linear_task_thread_thread_proc(Ptr<BSLinearTaskThread>) -> u32
    )]
}
