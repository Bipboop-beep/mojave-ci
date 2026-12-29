//! The translation: 32-bit x86 code becomes 64-bit x86 code the first time it is reached.
//!
//! Guest eax..edi stay in rax..rdi, guest esp is r13, r15 is the host address of guest 0, r12 the
//! thread block's host
//! address, r11 the code cache; r8 r10 r14 are free. The host's own stack stays in rsp, so a call
//! of the engine is a call.
//!
//! Every guest address has a word in one table: where its translation starts in the cache, 0 for
//! none.
//!
//! **Threads.** All threads share the cache and the table and read them without a lock. [`Jit`] is
//! changed under the lock of `x86.rs` (`State`) only, by these rules:
//! - Code is written to a part of the cache no thread has been sent to, then its table word is set.
//!   Code that is dropped stays as it is: a thread may still be in it.
//! - A jump out of a translation is turned while threads may run it, so its four bytes lie on a
//!   four-byte boundary and are written at once ([`Jit::link`]).
//! - The pages code was translated from are only readable. A write to one is noted by the fault
//!   handler, which takes no lock ([`wrote`]), and every thread looks for notes before it goes on
//!   into the host ([`news`]).
//! - Everything else (registers, FPU, stacks, [`Ctx`]) is the thread's own, in its thread block.
use super::counts::{self, Failure};
use engine_core::prelude::*;
use iced_x86::{
    BlockEncoder, BlockEncoderOptions as BO, Code, Decoder, FlowControl, Instruction as I,
    InstructionBlock, MemoryOperand as M, Mnemonic, OpKind, Register as R,
};
use std::collections::{BTreeMap, HashMap};
use std::string::String;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, Ordering::*};

const CACHE: usize = 0x1000_0000; // 256 MB of code, then the table: 4 bytes for each guest address
pub const CTX: u32 = 0x1c00; // the context, in the thread block's page
#[repr(C)]
pub struct Ctx {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: u32,
    pub esp: u32,
    pub ebp: u32,
    pub esi: u32,
    pub edi: u32, // 0..32
    pub eip: u32,
    pub float: u32,
    pub st0: f64,
    pub host_sp: u64,
    pub cache: u64,
    pub engine: *mut Engine,
    pub thrown: u64, // 32..80
    pub had: u32,
    pub k: u32,
    pub fx: [u8; 0],
}
pub const KNOWN_THREAD: u32 = 0x15f0; // the thread's id, 0 until it was asked for

core::arch::global_asm!(r#"
.set C, 0x1c00
.globl se_enter
se_enter: # rdi: thread block, rsi: guest 0
 push rbx; push rbp; push r12; push r13; push r14; push r15
 sub rsp, 24
 fnstcw [rsp]
 mov r12, rdi
 mov rax, [r12+C+48]; mov [rsp+8], rax
 mov [r12+C+48], rsp
 fnstsw ax; movzx eax, ax; mov [rsp+16], eax
 mov dword ptr [rsp+4], 0x27f
 fldcw [rsp+4]
 mov r15, rsi
 mov r13d, [r12+C+16]
 mov ecx, [r12+C+4]
 mov edx, [r12+C+8]
 mov eax, [r12+C]; xor ebx, ebx; xor ebp, ebp; xor esi, esi; xor edi, edi
 mov r14d, [r12+C+32]
 mov r11, [r12+C+56]
 mov r10d, [r11+r14*4+0x10000000]
 lea r10, [r11+r10]
 jmp r10
.globl se_exit
se_exit: # the code came back to where the run began
 mov [r12+C], eax
 mov [r12+C+8], edx
 mov [r12+C+16], r13d
 mov dword ptr [r12+C+80], 0
 fnstsw ax # a number was left if the FPU's stack stands elsewhere than at the start
 xor eax, [rsp+16]
 and eax, 0x3800
 jz 2f
 fstp qword ptr [r12+C+40]
 mov dword ptr [r12+C+80], 1
2: xor eax, eax
3: mov rcx, [rsp+8]; mov [r12+C+48], rcx
 fldcw [rsp]
 add rsp, 24
 pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx
 ret
.globl se_leaf
se_leaf: # rdi: thread block, rsi: guest 0, edx: where, ecx: guest esp, r8d: ecx (and eax),
 # r9d: edx. For code that calls nothing: rax = eax, edx above it
 push rbx; push rbp; push r12; push r13; push r14; push r15
 sub rsp, 24
 mov dword ptr [rsp], 0x37f
8: mov r12, rdi
 mov r15, rsi
 mov r13d, ecx
 mov r14d, edx
 mov r11, [r12+C+56]
 mov rax, [r12+C+48]; mov [rsp+8], rax
 mov ecx, r8d
 mov eax, r8d
 mov edx, r9d
 mov r10d, [r11+r14*4+0x10000000]
 lea r10, [r11+r10]
 jmp r10
.globl se_leaf_fp
se_leaf_fp: # the same for code that uses the FPU
 push rbx; push rbp; push r12; push r13; push r14; push r15
 sub rsp, 24
 fnstcw [rsp]
 fnstsw ax; movzx eax, ax; mov [rsp+16], eax
 mov dword ptr [rsp+4], 0x27f
 fldcw [rsp+4]
 jmp 8b
.globl se_leaf_fp_exit
se_leaf_fp_exit:
 mov r10d, eax
 mov dword ptr [r12+C+80], 0
 fnstsw ax
 xor eax, [rsp+16]
 and eax, 0x3800
 jz 2f
 fstp qword ptr [r12+C+40]
 mov dword ptr [r12+C+80], 1
2: fldcw [rsp]
 mov eax, r10d
.globl se_leaf_exit
se_leaf_exit:
 shl rdx, 32
 mov eax, eax
 or rax, rdx
 add rsp, 24
 pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx
 ret
.globl se_cross
se_cross: # r8: the site
 mov [r12+C], eax
 mov [r12+C+4], ecx
 mov [r12+C+8], edx
 mov [r12+C+16], r13d
 push rsi; push rdi; push rcx; push rax
 # The game's own functions use the FPU: hooks written by hand keep numbers in xmm registers
 sub rsp, 128
 movups [rsp], xmm0; movups [rsp+16], xmm1; movups [rsp+32], xmm2; movups [rsp+48], xmm3
 movups [rsp+64], xmm4; movups [rsp+80], xmm5; movups [rsp+96], xmm6; movups [rsp+112], xmm7
 lea rdi, [r12+C]
 mov rsi, r8
 call {cross}
 movups xmm0, [rsp]; movups xmm1, [rsp+16]; movups xmm2, [rsp+32]; movups xmm3, [rsp+48]
 movups xmm4, [rsp+64]; movups xmm5, [rsp+80]; movups xmm6, [rsp+96]; movups xmm7, [rsp+112]
 add rsp, 128
 pop rcx; pop rcx; pop rdi; pop rsi
 test eax, eax
 jnz 5f
4: mov r13d, [r12+C+16]
 mov eax, [r12+C]
 mov edx, [r12+C+8]
 mov r14d, [r12+C+32]
 mov r11, [r12+C+56]
 mov r10d, [r11+r14*4+0x10000000]
 lea r10, [r11+r10]
 jmp r10
5: cmp eax, 1
 jne 6f
 fld qword ptr [r12+C+40]
 jmp 4b
6: mov eax, 2
 emms
 jmp 3b
.globl se_miss
se_miss: # r14d: where the code wants to go and nothing is yet
 pushfq
 sub rsp, 8
 mov [r12+C], eax
 mov [r12+C+4], ecx
 mov [r12+C+8], edx
 mov [r12+C+12], ebx
 mov [r12+C+16], r13d
 mov [r12+C+20], ebp
 mov [r12+C+24], esi
 mov [r12+C+28], edi
 mov [r12+C+32], r14d
 fxsave64 [r12+0x1d00]
 fninit
 lea rdi, [r12+C]
 cld
 call {miss}
 test eax, eax
 jnz 7f
 fxrstor64 [r12+0x1d00]
 mov eax, [r12+C]
 mov ecx, [r12+C+4]
 mov edx, [r12+C+8]
 mov esi, [r12+C+24]
 mov edi, [r12+C+28]
 mov r14d, [r12+C+32]
 mov r11, [r12+C+56]
 add rsp, 8
 popfq
 mov r10d, [r11+r14*4+0x10000000]
 lea r10, [r11+r10]
 jmp r10
7: add rsp, 16
 jmp 6b
"#, cross = sym crate::bridge::x86::cross, miss = sym crate::bridge::x86::miss);
unsafe extern "sysv64" {
    fn se_enter(teb: *mut u8, base: *mut u8) -> u32;
    fn se_exit();
    fn se_cross();
    fn se_miss();
    fn se_leaf(teb: *mut u8, base: *mut u8, at: u32, esp: u32, ecx: u32, edx: u32) -> u64;
    fn se_leaf_exit();
    fn se_leaf_fp(teb: *mut u8, base: *mut u8, at: u32, esp: u32, ecx: u32, edx: u32) -> u64;
    fn se_leaf_fp_exit();
}
unsafe extern "C" {
    fn mmap(a: *mut u8, n: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
    fn mprotect(a: *mut u8, n: usize, p: i32) -> i32;
    fn madvise(a: *mut u8, n: usize, w: i32) -> i32;
    fn syscall(n: i64, ...) -> i64;
    fn _exit(c: i32) -> !;
    fn alarm(seconds: u32) -> u32;
    fn sigaction(s: i32, new: *const Action, old: *mut Action) -> i32;
}
#[repr(C)]
struct Action {
    f: usize,
    mask: [u64; 16],
    flags: i32,
    restorer: usize,
}

pub struct Unit {
    entries: Vec<u32>,
    lo: u32,
    hi: u32,
    at: u32,
    len: u32,
    map: Vec<(u32, u32)>,
}
pub struct Jit {
    cache: *mut u8,
    table: *const AtomicU32,
    base: *mut u8,
    top: usize,
    units: Vec<Unit>,
    pages: HashMap<u32, Vec<u32>>,
    starts: BTreeMap<u32, u32>,
    links: HashMap<u32, Vec<u32>>,
    ways: HashMap<u32, u32>,
}
// Its pointers are to memory every thread may use, by the rules above.
unsafe impl Send for Jit {}
/// The host address of guest 0 and of the cache, set once at the start.
static mut BASE: *mut u8 = std::ptr::null_mut();
static mut CACHE_AT: *mut u8 = std::ptr::null_mut();
#[inline(always)]
pub fn base() -> *mut u8 {
    unsafe { BASE }
}
pub fn cache_at() -> u64 {
    unsafe { CACHE_AT as u64 }
}
/// What is known of a guest page. A page that was ever [`HELD`] may fault late: a thread wrote to
/// it while another made it writable.
const NEVER: u8 = 0;
/// Only readable, because its code was translated.
const HELD: u8 = 1;
/// Written since, and noted.
const WRITTEN: u8 = 2;
/// The note was taken, and the page is writable.
const OPEN: u8 = 3;
const PAGES: usize = 1 << 20;
static PROT: [AtomicU8; PAGES] = [const { AtomicU8::new(NEVER) }; PAGES];
/// How often a page was written while held.
static TIMES: [AtomicU8; PAGES] = [const { AtomicU8::new(0) }; PAGES];
/// The notes: a bit for each page, and a bit for each word of those bits.
static NOTED: [AtomicU64; PAGES / 64] = [const { AtomicU64::new(0) }; PAGES / 64];
static NOTED_WORDS: [AtomicU64; PAGES / 4096] = [const { AtomicU64::new(0) }; PAGES / 4096];
/// 1: there are notes; 2: a thread is at work on some it took; and 4 for each thread that is making
/// one ([`wrote`]).
static NEWS: AtomicU32 = AtomicU32::new(0);
/// Whether translated code was written to and what follows from it is not done yet, here or on
/// another thread.
#[inline(always)]
pub fn news() -> bool {
    NEWS.load(Acquire) != 0
}

/// Guest memory below the game is closed, so that a null pointer faults in translated code too.
const LOW: u32 = 0x40_0000;
/// Opens what a DLL was given there.
pub fn open_low(at: u32, end: u32) {
    if at < LOW {
        let n = (end - at) as usize;
        let opened = unsafe { mprotect(base().add(at as usize), n, 3) };
        assert!(opened == 0, "no access to a plugin's memory at {at:08x}");
    }
}

/// Starts the translator over the guest memory at `base`. Once in a process.
pub fn start(base: *mut u8) -> Jit {
    unsafe {
        let n = CACHE + (4usize << 32);
        let cache = mmap(std::ptr::null_mut(), n, 7, 0x4022, -1, 0);
        assert!(cache as isize != -1, "no room for the code cache");
        // Offset 0 (an empty table word) leads to the miss.
        let mut b = vec![0x49, 0xba];
        b.extend((se_miss as *const () as u64).to_le_bytes());
        b.extend([0x41, 0xff, 0xe2]);
        std::ptr::copy_nonoverlapping(b.as_ptr(), cache, b.len());
        let table = cache.add(CACHE).cast::<AtomicU32>();
        (BASE, CACHE_AT) = (base, cache);
        madvise(cache, CACHE + (0x1000_0000usize << 2), 14); // large pages
        mprotect(base, LOW as usize, 0);
        let a = Action {
            f: fault as *const () as usize,
            mask: [0; 16],
            flags: 0x0800_0004 | 0x4000_0000,
            restorer: 0,
        };
        for (k, sig) in SIGNALS.into_iter().enumerate() {
            assert!(
                sigaction(sig, &a, (&raw mut OLD).cast::<Action>().add(k)) == 0,
                "no handler for signal {sig}"
            );
        }
        Jit {
            cache,
            table,
            base,
            top: 64,
            units: vec![],
            pages: HashMap::new(),
            starts: BTreeMap::new(),
            links: HashMap::new(),
            ways: HashMap::new(),
        }
    }
}
/// Segment, bus, instruction, arithmetic and trap faults, and what was there for each before.
const SIGNALS: [i32; 5] = [11, 7, 4, 8, 5];
static mut OLD: std::mem::MaybeUninit<[Action; 5]> = std::mem::MaybeUninit::uninit();
pub fn zeroed(n: usize) -> *mut u8 {
    let p = unsafe { mmap(std::ptr::null_mut(), n, 3, 0x4022, -1, 0) };
    assert!(p as isize != -1);
    p
}
/// Runs code that calls nothing ([`is_leaf`]), without a context of its own.
#[inline(always)]
pub fn leaf(teb: u32, at: u32, esp: u32, ecx: u32, edx: u32) -> u64 {
    let b = base();
    unsafe { se_leaf(b.add(teb as usize), b, at, esp, ecx, edx) }
}
#[inline(always)]
pub fn leaf_fp(teb: u32, at: u32, esp: u32, ecx: u32, edx: u32) -> u64 {
    let b = base();
    unsafe { se_leaf_fp(b.add(teb as usize), b, at, esp, ecx, edx) }
}
/// Code that calls nothing, touches no FS and no FPU, and comes back within 200 instructions, jumps
/// to elsewhere included.
pub fn is_leaf(at: u32, fpu: bool) -> bool {
    let mut todo = vec![at];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(mut a) = todo.pop() {
        loop {
            if !seen.insert(a) {
                break;
            }
            if seen.len() > 200 {
                return false;
            }
            let i = Decoder::with_ip(
                32,
                unsafe { std::slice::from_raw_parts(base().add(a as usize), 15) },
                a as u64,
                0,
            )
            .decode();
            if i.is_invalid() || i.segment_prefix() == R::FS || i.segment_prefix() == R::GS {
                return false;
            }
            let m = format!("{:?}", i.mnemonic());
            if !fpu && (m.starts_with('F') || m.starts_with("Emms"))
                || m.starts_with("Int")
                || m == "Cpuid"
            {
                return false;
            }
            match i.flow_control() {
                FlowControl::Next => {}
                FlowControl::Return => break,
                FlowControl::ConditionalBranch => todo.push(i.near_branch_target() as u32),
                FlowControl::UnconditionalBranch => {
                    todo.push(i.near_branch_target() as u32);
                    break;
                }
                _ => return false,
            }
            a = i.next_ip32();
        }
    }
    true
}
/// Runs the guest from its context until it returns; true: something was thrown on the way.
#[inline(always)]
pub fn enter(teb: u32) -> bool {
    unsafe { se_enter(base().add(teb as usize), base()) != 0 }
}

// ---- writes to translated code ----
/// A write to a page that is, or just was, only readable because its code was translated: the page
/// may be written now, and that is noted. Runs in a signal handler, so it takes no lock.
fn wrote(addr: usize) -> bool {
    let g = addr.wrapping_sub(base() as usize);
    if g >= 1 << 32 {
        return false;
    }
    let p = g >> 12;
    if PROT[p].load(SeqCst) == NEVER {
        return false;
    }
    // Writable first, noted after: the page may be held again in between by a thread that took an
    // earlier note, and then this note makes it look once more. A third thread that can write now
    // without a fault sees that a note is on its way.
    NEWS.fetch_add(4, SeqCst);
    if unsafe { mprotect(base().add(p << 12), 4096, 3) } != 0 {
        // The same write would fault for ever: this ends with the report.
        NEWS.fetch_sub(4, SeqCst);
        return false;
    }
    PROT[p].store(WRITTEN, SeqCst);
    NOTED[p / 64].fetch_or(1 << (p % 64), SeqCst);
    NOTED_WORDS[p / 4096].fetch_or(1 << (p / 64 % 64), SeqCst);
    NEWS.fetch_or(1, SeqCst);
    NEWS.fetch_sub(4, SeqCst);
    true
}
/// Takes these pages as written to where code was translated from them.
pub fn touch(pages: std::ops::Range<u32>) {
    for p in pages.start >> 12..pages.end.div_ceil(4096) {
        if PROT[p as usize].load(SeqCst) == HELD {
            wrote(base() as usize + ((p as usize) << 12));
        }
    }
}
unsafe extern "C" fn fault(sig: i32, info: *mut u8, uc: *mut u8) {
    let addr = unsafe { *info.add(16).cast::<usize>() };
    if sig == 11 && wrote(addr) {
        return;
    }
    unsafe { ended(sig, addr, uc) }
}
/// Says what can be said about a fault that ends the run. What it calls is not made for a signal
/// handler, so an alarm ends the process if it hangs.
#[cold]
#[inline(never)]
unsafe fn ended(sig: i32, addr: usize, uc: *mut u8) {
    if !crate::bridge::x86::started() {
        return unsafe { hand_back(sig) };
    }
    unsafe {
        alarm(10);
    }
    let g = addr.wrapping_sub(base() as usize);
    // Everything else ends the run with what can be said about it. r8..r15 rdi rsi rbp rbx rdx rax
    // rcx rsp rip
    let r: [u64; 17] = unsafe { std::ptr::read(uc.add(40).cast()) };
    let ip = r[16];
    let c = ip.wrapping_sub(cache_at());
    let place = if c < CACHE as u64 {
        crate::bridge::x86::guest_of(c as u32)
            .map_or("in the cache, unknown".into(), crate::bridge::x86::place)
    } else {
        format!("host {ip:x}")
    };
    if !(c < CACHE as u64) {
        let m = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let near = |a: u64| {
            m.lines()
                .filter(|l| {
                    let (x, y) = l.split(' ').next().unwrap().split_once('-').unwrap();
                    let (x, y) = (
                        u64::from_str_radix(x, 16).unwrap(),
                        u64::from_str_radix(y, 16).unwrap(),
                    );
                    x < a + 0x10000 && a < y + 0x10000
                })
                .collect::<Vec<_>>()
                .join("\n    ")
        };
        eprintln!("script extender: a fault outside the DLLs' code: rip {ip:x} rsp {:x} rbp {:x} address {addr:x}\n    {}\n  rip\n    {}\n  rsp\n    {}", r[15], r[10], near(addr as u64), near(ip), near(r[15]));
    }
    eprintln!("script extender: signal {sig} at {place}, address {g:x}: eax {:x} ecx {:x} edx {:x} ebx {:x} esp {:x} ebp {:x} esi {:x} edi {:x} r14 {:x}", r[13], r[14], r[12], r[11], r[5], r[10], r[9], r[8], r[6]);
    if c < CACHE as u64 {
        let w = |a: u64| unsafe { *(base().add((a & 0xffff_ffff) as usize) as *const u32) };
        let st: Vec<String> = (0..400)
            .map(|i| w(r[5] + 4 * i))
            .filter(|&v| crate::bridge::x86::is_code(v))
            .take(14)
            .map(crate::bridge::x86::place)
            .collect();
        eprintln!("  stack: {}", st.join(", "));
        let at = crate::bridge::x86::guest_of(c as u32).unwrap_or(0);
        counts::failed(crate::bridge::x86::owner(at), Failure::Fault, 1, || {
            format!("signal {sig} at {place}")
        });
        let x = unsafe { &*(r[4] as usize as *const u8).add(CTX as usize).cast::<Ctx>() };
        if !x.engine.is_null() {
            let s = unsafe { &(*x.engine).call_stack };
            eprintln!(
                "  engine calls: {}",
                s.iter()
                    .rev()
                    .take(14)
                    .map(|&a| crate::bridge::x86::place(a))
                    .collect::<Vec<_>>()
                    .join(" < ")
            );
        }
    }
    if c < CACHE as u64 {
        counts::finish();
        unsafe { _exit(139) }
    }
    unsafe {
        alarm(0);
        hand_back(sig);
    }
}
/// Not the DLLs' fault: what was there before this program's handler gets it again.
unsafe fn hand_back(sig: i32) {
    unsafe {
        let k = SIGNALS.iter().position(|s| *s == sig).unwrap_or(0);
        sigaction(
            sig,
            (&raw const OLD).cast::<Action>().add(k),
            std::ptr::null_mut(),
        );
    }
}
/// Takes the notes, under the lock: the pages written since, whose translations are to go. Until
/// [`done`], [`news`] keeps every other thread from going on as if there were none.
pub fn written() -> Vec<u32> {
    while NEWS.load(SeqCst) >= 4 {
        std::thread::yield_now();
    }
    NEWS.fetch_or(2, SeqCst);
    NEWS.fetch_and(!1, SeqCst);
    let mut v = vec![];
    for (i, words) in NOTED_WORDS.iter().enumerate() {
        let mut words = words.swap(0, SeqCst);
        while words != 0 {
            let w = i * 64 + words.trailing_zeros() as usize;
            words &= words - 1;
            let mut pages = NOTED[w].swap(0, SeqCst);
            while pages != 0 {
                v.push((w * 64) as u32 + pages.trailing_zeros());
                pages &= pages - 1;
            }
        }
    }
    for &p in &v {
        let p = p as usize;
        PROT[p].store(OPEN, SeqCst);
        TIMES[p].store(TIMES[p].load(Relaxed).saturating_add(1), Relaxed);
    }
    v
}
/// What follows from the notes taken is done.
pub fn done() {
    NEWS.fetch_and(!2, SeqCst);
}
/// Only readable from now on, so that a write to it is noted. True if it was writable until now:
/// what was read from it before may have changed. A page of data beside code that was written forty
/// times stays writable. Under the lock.
pub fn protect(p: u32) -> bool {
    let i = p as usize;
    let free = matches!(PROT[i].load(SeqCst), NEVER | OPEN);
    if !free || TIMES[i].load(Relaxed) >= 40 && !crate::bridge::x86::is_code(p << 12) {
        return false;
    }
    PROT[i].store(HELD, SeqCst);
    unsafe {
        mprotect(base().add(i << 12), 4096, 1);
    }
    true
}

/// The room for a jump out of a translation and what puts its address on a four-byte boundary.
const WAY: usize = 8;
const G: R = R::R14D;
/// The GS base of each thread that runs translated code is guest 0, so an address with an index
/// needs no `lea` before it.
#[inline(always)]
pub fn own_gs() {
    thread_local!(static MINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !MINE.get() {
        MINE.set(true);
        assert!(
            unsafe { syscall(158, 0x1001i64, base() as usize) } == 0,
            "no GS base"
        );
    }
}
fn mem(b: R, i: R, s: u32, d: i64) -> M {
    M::new(
        b,
        i,
        s,
        d,
        if b == R::None {
            8
        } else if d == 0 {
            0
        } else if (-128..128).contains(&d) {
            1
        } else {
            8
        },
        false,
        R::None,
    )
}
fn wide(r: R) -> R {
    if r == R::None {
        r
    } else if r == R::ESP {
        R::R13
    } else {
        r.full_register()
    }
}
macro_rules! two {
    ($o:expr, $c:expr, $a:expr, $b:expr) => {
        $o.put(I::with2($c, $a, $b).unwrap())
    };
}
struct Out {
    v: Vec<I>,
    ip: u64,
    links: Vec<(usize, u32)>,
}
impl Out {
    fn put(&mut self, mut i: I) {
        i.set_ip(self.ip);
        self.v.push(i);
        self.ip += 1;
    }
}
impl Jit {
    fn byte(&self, a: u32) -> *const u8 {
        unsafe { self.base.add(a as usize) }
    }
    pub fn at(&self, a: u32) -> u32 {
        unsafe { (*self.table.add(a as usize)).load(Relaxed) }
    }
    pub fn set(&mut self, a: u32, v: u32) {
        unsafe {
            (*self.table.add(a as usize)).store(v, Release);
        }
        if let Some(l) = self.links.get(&a) {
            for at in l.clone() {
                self.link(at, a);
            }
        }
    }
    /// The jump at `at` in the cache goes to what stands for guest address `t` now: its
    /// translation, or the way through the table. Other threads may be running it.
    fn link(&mut self, at: u32, t: u32) {
        let mut to = self.at(t);
        if to == 0 {
            to = match self.ways.get(&t) {
                Some(&w) => w,
                None => {
                    let mut o = Out {
                        v: vec![],
                        ip: 1,
                        links: vec![],
                    };
                    two!(o, Code::Mov_r32_imm32, G, t);
                    self.go(&mut o);
                    let (w, _, _) = self.code(&o.v);
                    self.ways.insert(t, w);
                    w
                }
            };
        }
        unsafe {
            let word = self.cache.add(at as usize + 1).cast::<AtomicU32>();
            debug_assert!(word.is_aligned());
            (*word).store(to.wrapping_sub(at + 5), Release);
        }
    }
    pub fn guest_of(&self, c: u32) -> Option<u32> {
        let (_, &u) = self.starts.range(..=c).next_back()?;
        let u = &self.units[u as usize];
        if c >= u.at + u.len {
            return None;
        }
        let i = u.map.partition_point(|m| m.0 <= c - u.at);
        (i > 0).then(|| u.map[i - 1].1)
    }
    /// Drops every translation made from these guest bytes, and the crossings that start there.
    pub fn forget(&mut self, lo: u32, hi: u32) {
        let mut us: Vec<u32> = (lo >> 12..=(hi - 1) >> 12)
            .flat_map(|p| self.pages.get(&p).cloned().unwrap_or_default())
            .collect();
        us.sort();
        us.dedup();
        for u in us {
            let u = &self.units[u as usize];
            if u.lo < hi && lo < u.hi {
                let (at, end, e) = (u.at, u.at + u.len, u.entries.clone());
                for a in e {
                    let v = self.at(a);
                    if v >= at && v < end {
                        self.set(a, 0);
                    }
                }
            }
        }
        if hi - lo <= 0x10_0000 {
            for a in lo..hi {
                if self.at(a) != 0 {
                    self.set(a, 0);
                }
            }
        }
    }
    /// Drops what was translated from the pages of this range that are not held: a write to them
    /// made no note ([`protect`]).
    pub fn forget_open(&mut self, r: std::ops::Range<u32>) {
        let mut open: Vec<u32> = self.pages.keys().copied().collect();
        open.retain(|&p| {
            let at = p << 12;
            at < r.end && r.start <= at + 0xfff && PROT[p as usize].load(SeqCst) != HELD
        });
        for p in open {
            self.forget(p << 12, (p + 1) << 12);
        }
    }
    fn code(&mut self, v: &[I]) -> (u32, Vec<u32>, u32) {
        let rip = self.cache as u64 + self.top as u64;
        let r = match BlockEncoder::encode(
            64,
            InstructionBlock::new(v, rip),
            BO::RETURN_NEW_INSTRUCTION_OFFSETS,
        ) {
            Ok(r) => r,
            Err(_) => {
                // Bytes that are no code (after a call that never returns), or something with no
                // 64-bit form: it stops there if it is ever reached.
                let v: Vec<I> = v
                    .iter()
                    .map(|i| {
                        if i.op0_kind() != OpKind::NearBranch64
                            && iced_x86::Encoder::new(64).encode(i, rip).is_err()
                        {
                            let mut u = I::with(Code::Ud2);
                            u.set_ip(i.ip());
                            u
                        } else {
                            *i
                        }
                    })
                    .collect();
                BlockEncoder::encode(
                    64,
                    InstructionBlock::new(&v, rip),
                    BO::RETURN_NEW_INSTRUCTION_OFFSETS,
                )
                .unwrap_or_else(|e| panic!("encode: {e}"))
            }
        };
        assert!(
            self.top + r.code_buffer.len() + 64 < CACHE,
            "the code cache is full"
        );
        unsafe {
            std::ptr::copy_nonoverlapping(
                r.code_buffer.as_ptr(),
                self.cache.add(self.top),
                r.code_buffer.len(),
            );
        }
        let at = self.top as u32;
        self.top = (self.top + r.code_buffer.len() + 15) & !15;
        (at, r.new_instruction_offsets, r.code_buffer.len() as u32)
    }
    /// A crossing: whoever comes to `a` calls the host with `site`.
    pub fn crossing(&mut self, a: u32, site: u64) {
        let mut o = Out {
            v: vec![],
            ip: 1,
            links: vec![],
        };
        two!(o, Code::Mov_r64_imm64, R::R8, site);
        two!(o, Code::Mov_r64_imm64, R::R10, se_cross as *const () as u64);
        o.put(I::with1(Code::Jmp_rm64, R::R10).unwrap());
        let (at, _, _) = self.code(&o.v);
        self.set(a, at);
    }
    /// GetCurrentThreadId, answered from the thread block once a crossing has put the answer there
    /// ([`KNOWN_THREAD`]).
    pub fn known_thread(&mut self, a: u32, site: u64) {
        let mut o = Out {
            v: vec![],
            ip: 1,
            links: vec![],
        };
        two!(
            o,
            Code::Mov_r32_rm32,
            R::EAX,
            mem(R::R12, R::None, 1, KNOWN_THREAD as i64)
        );
        two!(o, Code::Test_rm32_r32, R::EAX, R::EAX);
        o.put(I::with_branch(Code::Je_rel32_64, 1000).unwrap());
        two!(o, Code::Mov_r32_rm32, G, mem(R::R15, R::R13, 1, 0));
        two!(o, Code::Lea_r32_m, R::R13D, mem(R::R13, R::None, 1, 4));
        self.go(&mut o);
        let k = o.v.len();
        two!(o, Code::Mov_r64_imm64, R::R8, site);
        two!(o, Code::Mov_r64_imm64, R::R10, se_cross as *const () as u64);
        o.put(I::with1(Code::Jmp_rm64, R::R10).unwrap());
        o.v[k].set_ip(1000);
        let (at, _, _) = self.code(&o.v);
        self.set(a, at);
    }
    /// Where the return of a function run by [`leaf`] (or [`leaf_fp`]) goes.
    pub fn leaf_leaving(&mut self, a: u32, fp: bool) {
        self.way_out(
            a,
            if fp {
                se_leaf_fp_exit as *const () as u64
            } else {
                se_leaf_exit as *const () as u64
            },
        );
    }
    /// Where the return of a function run by [`enter`] goes.
    pub fn leaving(&mut self, a: u32) {
        self.way_out(a, se_exit as *const () as u64);
    }
    fn way_out(&mut self, a: u32, to: u64) {
        let mut o = Out {
            v: vec![],
            ip: 1,
            links: vec![],
        };
        two!(o, Code::Mov_r64_imm64, R::R10, to);
        o.put(I::with1(Code::Jmp_rm64, R::R10).unwrap());
        let (at, _, _) = self.code(&o.v);
        self.set(a, at);
    }

    /// Translates the code reached from `start` without leaving `within`. Answers where it had to
    /// leave an instruction out: a thread that comes there ends the run.
    pub fn translate(&mut self, start: u32, within: std::ops::Range<u32>) -> Vec<u32> {
        let mut got: BTreeMap<u32, I>;
        let mut entries: Vec<u32>;
        let mut pages: Vec<u32>;
        // What is read counts only if its pages were held already: another thread may be writing.
        loop {
            let mut todo = vec![start];
            got = BTreeMap::new();
            entries = vec![start];
            while let Some(mut a) = todo.pop() {
                while !got.contains_key(&a) && within.contains(&a) && got.len() < 6000 {
                    let b = unsafe { std::slice::from_raw_parts(self.byte(a), 15) };
                    let mut d = Decoder::with_ip(32, b, a as u64, 0);
                    let i = d.decode();
                    got.insert(a, i);
                    if i.is_invalid() {
                        break;
                    }
                    let next = i.next_ip32();
                    match i.flow_control() {
                        FlowControl::Next => {}
                        FlowControl::ConditionalBranch => {
                            todo.push(i.near_branch_target() as u32);
                        }
                        FlowControl::UnconditionalBranch => {
                            let t = i.near_branch_target() as u32;
                            if t.abs_diff(a) < 0x8000 {
                                todo.push(t);
                            }
                            break;
                        }
                        FlowControl::Call | FlowControl::IndirectCall => {
                            entries.push(next);
                        }
                        _ => break,
                    }
                    a = next;
                }
            }
            pages = got
                .iter()
                .flat_map(|(a, i)| [a >> 12, (a + i.len().max(1) as u32 - 1) >> 12])
                .collect();
            pages.sort();
            pages.dedup();
            let mut held = true;
            for &p in &pages {
                held &= !protect(p);
            }
            if held {
                break;
            }
        }
        // Overlapping decodings: keep them all, each falls through by address below.
        let mut o = Out {
            v: vec![],
            ip: 1 << 40,
            links: vec![],
        };
        let mut first: Vec<(u32, usize)> = vec![];
        let lab = |a: u32| 0x10_0000_0000_0000u64 + a as u64;
        let mut left_out = vec![];
        let list: Vec<(u32, I)> = got.iter().map(|(a, i)| (*a, *i)).collect();
        for (n, (a, i)) in list.iter().enumerate() {
            first.push((*a, o.v.len()));
            let mark = o.v.len();
            if !self.one(&mut o, i, &got) {
                if counts::on() {
                    left_out.push(*a);
                }
                o.v.truncate(mark);
                o.links.retain(|l| l.0 < mark);
                o.put(I::with(Code::Ud2));
            }
            let flows = matches!(
                i.flow_control(),
                FlowControl::Next | FlowControl::ConditionalBranch
            ) && !i.is_invalid();
            if flows && list.get(n + 1).map(|x| x.0) != Some(i.next_ip32()) {
                let t = i.next_ip32();
                if got.contains_key(&t) {
                    o.put(I::with_branch(Code::Jmp_rel32_64, lab(t)).unwrap());
                } else {
                    self.leave(&mut o, t);
                }
            }
            if o.v.len() == mark {
                o.put(I::with(Code::Nopd));
            }
            o.v[mark].set_ip(lab(*a));
        }
        let (at, off, len) = self.code(&o.v);
        for &(k, t) in &o.links {
            let here = self.lay(at + off[k]);
            self.links.entry(t).or_default().push(here);
            self.link(here, t);
        }
        let u = self.units.len() as u32;
        let map: Vec<(u32, u32)> = first.iter().map(|&(a, k)| (off[k], a)).collect();
        let place: HashMap<u32, u32> = first.iter().map(|&(a, k)| (a, off[k])).collect();
        entries.retain(|e| place.contains_key(e));
        entries.sort();
        entries.dedup();
        for (n, &e) in entries.iter().enumerate() {
            let _ = n;
            if self.at(e) == 0 || e == start {
                self.set(e, at + place[&e]);
            }
        }
        let (lo, hi) = (list[0].0, {
            let l = list.last().unwrap();
            l.0 + l.1.len().max(1) as u32
        });
        for p in pages {
            self.pages.entry(p).or_default().push(u);
        }
        self.starts.insert(at, u);
        self.units.push(Unit {
            entries,
            lo,
            hi,
            at,
            len,
            map,
        });
        left_out
    }
    /// To a guest address outside the unit: a jump that [`Jit::link`] turns.
    fn leave(&self, o: &mut Out, t: u32) {
        o.links.push((o.v.len(), t));
        o.put(I::with_declare_byte(&[0xcc; WAY]).unwrap());
    }
    /// Lays the jump of [`Jit::leave`] into its room at `at` so that its address lies on a
    /// four-byte boundary, and answers where the jump is. No thread runs it yet.
    fn lay(&mut self, at: u32) -> u32 {
        let front = (3 - at % 4) as usize;
        let nops: &[u8] = [&[][..], &[0x90], &[0x66, 0x90], &[0x0f, 0x1f, 0x00]][front];
        unsafe {
            let to = self.cache.add(at as usize);
            std::ptr::copy_nonoverlapping(nops.as_ptr(), to, front);
            to.add(front).write(0xe9);
        }
        at + front as u32
    }
    fn go(&self, o: &mut Out) {
        two!(
            o,
            Code::Mov_r32_rm32,
            R::R10D,
            M::new(R::R11, R::R14, 4, CACHE as i64, 8, false, R::None)
        );
        two!(o, Code::Lea_r64_m, R::R10, mem(R::R11, R::R10, 1, 0));
        o.put(I::with1(Code::Jmp_rm64, R::R10).unwrap());
    }
    /// The host place of a memory operand; may put its address in r14 first.
    fn place(&self, o: &mut Out, i: &I) -> M {
        let (b, x, s, d) = (
            wide(i.memory_base()),
            wide(i.memory_index()),
            i.memory_index_scale(),
            i.memory_displacement32() as i32 as i64,
        );
        let fs = i.memory_segment() == R::FS;
        assert!(i.memory_segment() != R::GS, "gs at {:x}", i.ip());
        let seg = if fs { R::R12 } else { R::R15 };
        if b == R::None && x == R::None {
            if d >= 0 {
                return mem(seg, R::None, 1, d);
            }
            two!(o, Code::Mov_r32_imm32, G, d as u32);
            return mem(seg, R::R14, 1, 0);
        }
        if x == R::None && (-0x1_0000..0x1_0000).contains(&d) {
            return mem(seg, b, 1, d);
        }
        let high = (0..i.op_count()).any(|k| {
            i.op_kind(k) == OpKind::Register
                && matches!(i.op_register(k), R::AH | R::BH | R::CH | R::DH)
        });
        if !fs && !high {
            let n = |r: R| if r == R::None { r } else { r.full_register32() };
            return M::new(
                n(b),
                n(x),
                s,
                d,
                if d == 0 {
                    0
                } else if (-128..128).contains(&d) {
                    1
                } else {
                    4
                },
                false,
                R::GS,
            );
        }
        two!(o, Code::Lea_r32_m, G, mem(b, x, s, d));
        mem(seg, R::R14, 1, 0)
    }
    fn push(&self, o: &mut Out) {
        two!(o, Code::Lea_r32_m, R::R13D, mem(R::R13, R::None, 1, -4));
    }
    fn one(&self, o: &mut Out, i: &I, got: &BTreeMap<u32, I>) -> bool {
        let top = mem(R::R15, R::R13, 1, 0);
        let lab = |a: u32| 0x10_0000_0000_0000u64 + a as u64;
        let next = i.next_ip32();
        let grow =
            |o: &mut Out, n: i64| two!(o, Code::Lea_r32_m, R::R13D, mem(R::R13, R::None, 1, n));
        let g = |r: R| if r == R::ESP { R::R13D } else { r };
        if i.is_invalid() {
            return false;
        }
        // The system's own calls, ports and far jumps (which could leave this mode): never part of
        // a mod, and a way around MCI's own file functions.
        if matches!(
            i.mnemonic(),
            Mnemonic::Int
                | Mnemonic::Int1
                | Mnemonic::Int3
                | Mnemonic::Into
                | Mnemonic::Hlt
                | Mnemonic::Syscall
                | Mnemonic::Sysenter
                | Mnemonic::Sysret
                | Mnemonic::Sysexit
                | Mnemonic::In
                | Mnemonic::Out
                | Mnemonic::Insb
                | Mnemonic::Insw
                | Mnemonic::Insd
                | Mnemonic::Outsb
                | Mnemonic::Outsw
                | Mnemonic::Outsd
                | Mnemonic::Retf
                | Mnemonic::Iret
                | Mnemonic::Iretd
        ) || matches!(
            i.code(),
            Code::Call_ptr1616
                | Code::Call_ptr1632
                | Code::Jmp_ptr1616
                | Code::Jmp_ptr1632
                | Code::Call_m1616
                | Code::Call_m1632
                | Code::Jmp_m1616
                | Code::Jmp_m1632
        ) {
            return false;
        }
        match i.code() {
            Code::Push_r32 | Code::Push_rm32 | Code::Pushd_imm8 | Code::Pushd_imm32 => {
                match i.op0_kind() {
                    OpKind::Register => {
                        let r = i.op0_register();
                        if r == R::ESP {
                            two!(o, Code::Mov_r32_rm32, G, R::R13D);
                            self.push(o);
                            two!(o, Code::Mov_rm32_r32, top, G);
                        } else {
                            self.push(o);
                            two!(o, Code::Mov_rm32_r32, top, r);
                        }
                    }
                    OpKind::Memory => {
                        let m = self.place(o, i);
                        two!(o, Code::Mov_r32_rm32, G, m);
                        self.push(o);
                        two!(o, Code::Mov_rm32_r32, top, G);
                    }
                    _ => {
                        self.push(o);
                        two!(o, Code::Mov_rm32_imm32, top, i.immediate(0) as u32);
                    }
                }
                return true;
            }
            Code::Pop_r32 | Code::Pop_rm32 => {
                match i.op0_kind() {
                    OpKind::Register => {
                        let r = i.op0_register();
                        if r == R::ESP {
                            two!(o, Code::Mov_r32_rm32, R::R13D, top);
                        } else {
                            two!(o, Code::Mov_r32_rm32, r, top);
                            grow(o, 4);
                        }
                    }
                    _ => {
                        two!(o, Code::Mov_r32_rm32, R::R10D, top);
                        grow(o, 4);
                        let m = self.place(o, i);
                        two!(o, Code::Mov_rm32_r32, m, R::R10D);
                    }
                }
                return true;
            }
            Code::Pushad => {
                two!(o, Code::Mov_r32_rm32, G, R::R13D);
                for r in [R::EAX, R::ECX, R::EDX, R::EBX, G, R::EBP, R::ESI, R::EDI] {
                    self.push(o);
                    two!(o, Code::Mov_rm32_r32, top, r);
                }
                return true;
            }
            Code::Popad => {
                for r in [
                    R::EDI,
                    R::ESI,
                    R::EBP,
                    R::None,
                    R::EBX,
                    R::EDX,
                    R::ECX,
                    R::EAX,
                ] {
                    if r != R::None {
                        two!(o, Code::Mov_r32_rm32, r, top);
                    }
                    grow(o, 4);
                }
                return true;
            }
            Code::Pushfd => {
                o.put(I::with(Code::Pushfq));
                o.put(I::with1(Code::Pop_r64, R::R14).unwrap());
                self.push(o);
                two!(o, Code::Mov_rm32_r32, top, G);
                return true;
            }
            Code::Popfd => {
                two!(o, Code::Mov_r32_rm32, G, top);
                grow(o, 4);
                o.put(I::with1(Code::Push_r64, R::R14).unwrap());
                o.put(I::with(Code::Popfq));
                return true;
            }
            Code::Leaved => {
                two!(o, Code::Mov_r32_rm32, R::R13D, R::EBP);
                two!(o, Code::Mov_r32_rm32, R::EBP, top);
                grow(o, 4);
                return true;
            }
            Code::Enterd_imm16_imm8 => {
                if i.immediate8_2nd() != 0 {
                    return false;
                }
                self.push(o);
                two!(o, Code::Mov_rm32_r32, top, R::EBP);
                two!(o, Code::Mov_r32_rm32, R::EBP, R::R13D);
                grow(o, -(i.immediate16() as i64));
                return true;
            }
            Code::Retnd | Code::Retnd_imm16 => {
                two!(o, Code::Mov_r32_rm32, G, top);
                grow(
                    o,
                    4 + if i.code() == Code::Retnd {
                        0
                    } else {
                        i.immediate16() as i64
                    },
                );
                self.go(o);
                return true;
            }
            Code::Call_rel32_32 => {
                self.push(o);
                two!(o, Code::Mov_rm32_imm32, top, next);
                self.leave(o, i.near_branch_target() as u32);
                return true;
            }
            Code::Call_rm32 | Code::Jmp_rm32 => {
                if i.op0_kind() == OpKind::Register {
                    two!(o, Code::Mov_r32_rm32, G, g(i.op0_register()));
                } else {
                    let m = self.place(o, i);
                    two!(o, Code::Mov_r32_rm32, G, m);
                }
                if i.code() == Code::Call_rm32 {
                    self.push(o);
                    two!(o, Code::Mov_rm32_imm32, top, next);
                }
                self.go(o);
                return true;
            }
            Code::Jmp_rel8_32 | Code::Jmp_rel32_32 => {
                let t = i.near_branch_target() as u32;
                if got.contains_key(&t) {
                    o.put(I::with_branch(Code::Jmp_rel32_64, lab(t)).unwrap());
                } else {
                    self.leave(o, t);
                }
                return true;
            }
            Code::Mov_AL_moffs8
            | Code::Mov_AX_moffs16
            | Code::Mov_EAX_moffs32
            | Code::Mov_moffs8_AL
            | Code::Mov_moffs16_AX
            | Code::Mov_moffs32_EAX => {
                let m = self.place(o, i);
                match i.code() {
                    Code::Mov_AL_moffs8 => two!(o, Code::Mov_r8_rm8, R::AL, m),
                    Code::Mov_AX_moffs16 => two!(o, Code::Mov_r16_rm16, R::AX, m),
                    Code::Mov_EAX_moffs32 => two!(o, Code::Mov_r32_rm32, R::EAX, m),
                    Code::Mov_moffs8_AL => two!(o, Code::Mov_rm8_r8, m, R::AL),
                    Code::Mov_moffs16_AX => two!(o, Code::Mov_rm16_r16, m, R::AX),
                    _ => two!(o, Code::Mov_rm32_r32, m, R::EAX),
                }
                return true;
            }
            Code::Xlat_m8 => {
                two!(o, Code::Movzx_r32_rm8, G, R::AL);
                two!(o, Code::Lea_r32_m, G, mem(R::R14, R::RBX, 1, 0));
                two!(o, Code::Mov_r8_rm8, R::AL, mem(R::R15, R::R14, 1, 0));
                return true;
            }
            _ => {}
        }
        if i.flow_control() == FlowControl::ConditionalBranch {
            let t = i.near_branch_target() as u32;
            let mut j = *i;
            j.set_code(match i.code() {
                c if c.is_jcc_short() => {
                    let mut k = *i;
                    k.as_near_branch();
                    near64(k.code())
                }
                c if c.is_jcc_near() => near64(c),
                Code::Jecxz_rel8_32 => Code::Jecxz_rel8_64,
                Code::Loop_rel8_32_ECX => Code::Loop_rel8_64_ECX,
                Code::Loope_rel8_32_ECX => Code::Loope_rel8_64_ECX,
                Code::Loopne_rel8_32_ECX => Code::Loopne_rel8_64_ECX,
                c => panic!("branch {c:?} at {:x}", i.ip()),
            });
            j.set_op0_kind(OpKind::NearBranch64);
            if got.contains_key(&t) {
                j.set_near_branch64(lab(t));
                o.put(j);
            } else {
                // over a way out
                let (yes, no) = (o.ip + 1000, o.ip + 1001);
                j.set_near_branch64(yes);
                o.put(j);
                o.put(I::with_branch(Code::Jmp_rel32_64, no).unwrap());
                let k = o.v.len();
                self.leave(o, t);
                o.v[k].set_ip(yes);
                let mut n = I::with(Code::Nopd);
                n.set_ip(no);
                o.v.push(n);
                o.ip += 2000;
            }
            return true;
        }
        // The string instructions work through rsi and rdi: host addresses while they run.
        if matches!(
            i.mnemonic(),
            Mnemonic::Movsb
                | Mnemonic::Movsw
                | Mnemonic::Movsd
                | Mnemonic::Stosb
                | Mnemonic::Stosw
                | Mnemonic::Stosd
                | Mnemonic::Lodsb
                | Mnemonic::Lodsw
                | Mnemonic::Lodsd
                | Mnemonic::Scasb
                | Mnemonic::Scasw
                | Mnemonic::Scasd
                | Mnemonic::Cmpsb
                | Mnemonic::Cmpsw
                | Mnemonic::Cmpsd
        ) && (0..i.op_count())
            .any(|k| matches!(i.op_kind(k), OpKind::MemorySegESI | OpKind::MemoryESEDI))
        {
            let (si, di) = (
                (0..i.op_count()).any(|k| i.op_kind(k) == OpKind::MemorySegESI),
                (0..i.op_count()).any(|k| i.op_kind(k) == OpKind::MemoryESEDI),
            );
            let back = -(self.base as usize as u32 as i32) as i64;
            if si {
                two!(o, Code::Lea_r64_m, R::RSI, mem(R::R15, R::RSI, 1, 0));
            }
            if di {
                two!(o, Code::Lea_r64_m, R::RDI, mem(R::R15, R::RDI, 1, 0));
            }
            let b = unsafe { std::slice::from_raw_parts(self.byte(i.ip32()), i.len()) };
            o.put(I::with_declare_byte(b).unwrap());
            if si {
                two!(o, Code::Lea_r32_m, R::ESI, mem(R::RSI, R::None, 1, back));
            }
            if di {
                two!(o, Code::Lea_r32_m, R::EDI, mem(R::RDI, R::None, 1, back));
            }
            return true;
        }
        if i.mnemonic() == Mnemonic::Nop {
            o.put(I::with(Code::Nopd));
            return true;
        }
        let mut j = *i;
        if let c @ (Code::Inc_r16 | Code::Inc_r32 | Code::Dec_r16 | Code::Dec_r32) = i.code() {
            j.set_code(match c {
                Code::Inc_r16 => Code::Inc_rm16,
                Code::Inc_r32 => Code::Inc_rm32,
                Code::Dec_r16 => Code::Dec_rm16,
                _ => Code::Dec_rm32,
            });
        }
        let has = (0..i.op_count()).any(|k| i.op_kind(k) == OpKind::Memory);
        let mut high = R::None;
        for k in 0..i.op_count() {
            if i.op_kind(k) == OpKind::Register {
                let r = i.op_register(k);
                if r == R::ESP {
                    j.set_op_register(k, R::R13D);
                } else if r == R::SP {
                    j.set_op_register(k, R::R13W);
                }
                if has && matches!(r, R::AH | R::BH | R::CH | R::DH) {
                    high = r;
                }
                if r.is_segment_register() {
                    return false;
                }
            }
        }
        if has {
            let m = if i.mnemonic() == Mnemonic::Lea {
                mem(
                    wide(i.memory_base()),
                    wide(i.memory_index()),
                    i.memory_index_scale(),
                    i.memory_displacement32() as i32 as i64,
                )
            } else {
                self.place(o, i)
            };
            j.set_segment_prefix(m.segment_prefix);
            j.set_memory_base(m.base);
            j.set_memory_index(m.index);
            j.set_memory_index_scale(m.scale);
            j.set_memory_displacement64(if m.segment_prefix == R::GS {
                m.displacement as u32 as u64
            } else {
                m.displacement as u64
            });
            j.set_memory_displ_size(m.displ_size);
        }
        // The engine's own locals are not on 16-byte boundaries, which SSE's whole-register
        // operands want.
        if has
            && i.memory_size().size() == 16
            && (0..i.op_count())
                .any(|k| i.op_kind(k) == OpKind::Register && i.op_register(k).is_xmm())
            && !(i.code().encoding() != iced_x86::EncodingKind::Legacy)
        {
            let load = i.op_kind(1) == OpKind::Memory;
            match i.mnemonic() {
                Mnemonic::Movups | Mnemonic::Movupd | Mnemonic::Movdqu | Mnemonic::Lddqu => {}
                Mnemonic::Movaps
                | Mnemonic::Movapd
                | Mnemonic::Movdqa
                | Mnemonic::Movntps
                | Mnemonic::Movntpd
                | Mnemonic::Movntdq
                | Mnemonic::Movntdqa => {
                    j.set_code(if load {
                        Code::Movups_xmm_xmmm128
                    } else {
                        Code::Movups_xmmm128_xmm
                    });
                }
                _ => {
                    let m = M::new(
                        j.memory_base(),
                        j.memory_index(),
                        j.memory_index_scale(),
                        if j.segment_prefix() == R::GS {
                            j.memory_displacement64() as i32 as i64
                        } else {
                            j.memory_displacement64() as i64
                        },
                        j.memory_displ_size(),
                        false,
                        j.segment_prefix(),
                    );
                    two!(o, Code::Movups_xmm_xmmm128, R::XMM15, m);
                    j.set_segment_prefix(R::None);
                    j.set_op1_kind(OpKind::Register);
                    j.set_op1_register(R::XMM15);
                    j.set_memory_base(R::None);
                    j.set_memory_index(R::None);
                    j.set_memory_displacement64(0);
                    j.set_memory_displ_size(0);
                }
            }
        }
        if high != R::None {
            let low = match high {
                R::AH => R::AL,
                R::BH => R::BL,
                R::CH => R::CL,
                _ => R::DL,
            };
            // Its address is worked out first when it uses the same register.
            if j.memory_base().full_register() != R::R14 && j.memory_index() != R::R14 {
                two!(
                    o,
                    Code::Lea_r64_m,
                    R::R14,
                    M::new(
                        j.memory_base(),
                        j.memory_index(),
                        j.memory_index_scale(),
                        j.memory_displacement64() as i64,
                        j.memory_displ_size(),
                        false,
                        R::None
                    )
                );
                j.set_memory_base(R::R14);
                j.set_memory_index(R::None);
                j.set_memory_index_scale(1);
                j.set_memory_displacement64(0);
                j.set_memory_displ_size(0);
            }
            for k in 0..j.op_count() {
                if j.op_kind(k) == OpKind::Register && j.op_register(k) == high {
                    j.set_op_register(k, low);
                }
            }
            two!(o, Code::Xchg_rm8_r8, low, high);
            o.put(j);
            two!(o, Code::Xchg_rm8_r8, low, high);
            return true;
        }
        o.put(j);
        true
    }
}
fn near64(c: Code) -> Code {
    match c {
        Code::Jo_rel32_32 => Code::Jo_rel32_64,
        Code::Jno_rel32_32 => Code::Jno_rel32_64,
        Code::Jb_rel32_32 => Code::Jb_rel32_64,
        Code::Jae_rel32_32 => Code::Jae_rel32_64,
        Code::Je_rel32_32 => Code::Je_rel32_64,
        Code::Jne_rel32_32 => Code::Jne_rel32_64,
        Code::Jbe_rel32_32 => Code::Jbe_rel32_64,
        Code::Ja_rel32_32 => Code::Ja_rel32_64,
        Code::Js_rel32_32 => Code::Js_rel32_64,
        Code::Jns_rel32_32 => Code::Jns_rel32_64,
        Code::Jp_rel32_32 => Code::Jp_rel32_64,
        Code::Jnp_rel32_32 => Code::Jnp_rel32_64,
        Code::Jl_rel32_32 => Code::Jl_rel32_64,
        Code::Jge_rel32_32 => Code::Jge_rel32_64,
        Code::Jle_rel32_32 => Code::Jle_rel32_64,
        Code::Jg_rel32_32 => Code::Jg_rel32_64,
        c => panic!("{c:?}"),
    }
}
