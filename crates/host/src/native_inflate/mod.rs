//! zlib's inflate on the host (on unless `NV_NATIVE_INFLATE=0`): FalloutNV.exe's own zlib 1.2.1
//! (`00b43fe0` `inflateInit_`, `00b44000` `inflate`, `00b45db0` `inflateEnd`) decodes the
//! compressed BSA files (`CompressedArchiveFile`, `00afc0e0`) and records (`DecompressCurrentForm`);
//! the translation of its decoding loop (`00b49070`, zlib's `inflate_fast`) was about half of the
//! IO thread's time in a cell load (measure/stutter/REAL-THREADS.md). Here `inflate` runs on
//! zlib-rs (a Rust zlib), one decoder per stream, with the stream's fields (`next_in` +0,
//! `avail_in` +4, `total_in` +8, `next_out` +0xc, `avail_out` +0x10, `total_out` +0x14) moved as
//! zlib moves them and zlib's answers: the bytes out are the format's, the same as the exe's.
//! The exe's zlib reads the trailer's checksum but never compares it, and leaves the stream's
//! checksum word (+0x30) 0 once output was counted: a trailer that does not match ends the stream
//! here too, and the word is left 0. `inflateInit_` and `inflateEnd` still run their translations
//! (the stream's own state block stays what the exe makes) and start or drop the host decoder.

use engine::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;
use zlib_rs::{Inflate, InflateError, InflateFlush, Status};

const INFLATE_INIT: u32 = 0x00b4_3fe0;
const INFLATE: u32 = 0x00b4_4000;
const INFLATE_END: u32 = 0x00b4_5db0;

const NEXT_IN: u32 = 0x0;
const AVAIL_IN: u32 = 0x4;
const TOTAL_IN: u32 = 0x8;
const NEXT_OUT: u32 = 0xc;
const AVAIL_OUT: u32 = 0x10;
const TOTAL_OUT: u32 = 0x14;
const ADLER: u32 = 0x30;

/// zlib-rs's message for a trailer whose checksum does not match the data (a data error like any
/// other otherwise): the exe's zlib reads the checksum and ends the stream without comparing it.
/// `a_wrong_checksum_still_ends_the_stream` fails if zlib-rs words it otherwise.
const CHECKSUM_MISMATCH: &str = "incorrect data check";

/// The most input or output one step of a call moves through the host's buffers: a call takes as
/// many steps as zlib's one call goes on for (until the input runs out, the output is full, the
/// stream ends or an error), so a call with a large `avail_in` or `avail_out` (a whole plugin
/// record at once, as `DecompressCurrentForm` asks) neither allocates nor clears that much.
const STEP: usize = 256 << 10;

thread_local! {
    /// This thread's step buffers (input, output), made once.
    static STEP_BUFFERS: std::cell::RefCell<(Vec<u8>, Vec<u8>)> =
        std::cell::RefCell::new((vec![0; STEP], vec![0; STEP]));
}

/// One stream's host decoder.
struct Decoder {
    inflate: Inflate,
    /// The stream ended (a call answered 1): later calls answer 1 again, as zlib's done mode does.
    ended: bool,
}

impl Decoder {
    fn new() -> Box<Self> {
        // A zlib header, a window of up to 32 KB: the exe's `inflateInit_` (window bits 15).
        Box::new(Decoder {
            inflate: Inflate::new(true, 15),
            ended: false,
        })
    }
}

/// Decoders by (kernel table, stream).
type Decoders = HashMap<(usize, u32), Box<Decoder>>;

/// The run's decoders by (kernel table, stream): every thread's engine context of a run shares
/// them. `inflateInit_` puts a new one in (a stream block at an address used before gets a new
/// decoder, whatever the old one's state), `inflateEnd` takes it out; one whose stream the game
/// frees without `inflateEnd` stays until its address is initialised again, as the exe's zlib
/// keeps that stream's window.
fn decoders() -> std::sync::MutexGuard<'static, Decoders> {
    static DECODERS: std::sync::OnceLock<Mutex<Decoders>> = std::sync::OnceLock::new();
    DECODERS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Whether the host decoder is on: unless `NV_NATIVE_INFLATE=0` (the exe's zlib, its translation,
/// for a comparison). The bytes out are the same (`the_host_decoder_matches_the_exes_zlib_over_the_bsas`).
pub fn wanted() -> bool {
    std::env::var("NV_NATIVE_INFLATE").map_or(true, |v| v.trim() != "0")
}

/// Registers the three entry points over their translations. The exe's other zlib entries
/// (`inflateInit2_` `00b43e70`, `inflateReset` `00b43db0`, `inflateSetDictionary` `00b45e30`,
/// `inflateSync` `00b45f50`, `inflateSyncPoint` `00b46170`, `inflateCopy` `00b461c0`) are called
/// only from these zlib functions themselves or not at all (Ghidra, every reference).
pub fn install(e: &mut Engine) {
    e.register(INFLATE_INIT, inflate_init_entry);
    e.register(INFLATE, inflate_entry);
    e.register(INFLATE_END, inflate_end_entry);
}

fn inflate_init_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let key = (e.kernel.id(), a[0]);
    decoders().remove(&key);
    let ret = engine::units::unplaced::run_00b43db0::fn_00b43fe0(e, a[0], a[1], a[2]);
    if ret == 0 {
        decoders().insert(key, Decoder::new());
    }
    Ret {
        eax: ret as u32,
        ..Ret::default()
    }
}

fn inflate_end_entry(e: &mut Engine, a: &[u32]) -> Ret {
    decoders().remove(&(e.kernel.id(), a[0]));
    let ret = engine::units::unplaced::run_00b45c00::fn_00b45db0(e, a[0]);
    Ret {
        eax: ret as u32,
        ..Ret::default()
    }
}

fn inflate_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let (stream, flush) = (a[0], a[1] as i32);
    Ret {
        eax: inflate(e, stream, flush) as u32,
        ..Ret::default()
    }
}

/// `inflate(stream, flush)`: the stream's decoder is taken out of the run's table while it works,
/// so two threads' streams decode at the same time. A stream the host did not start (its
/// `inflateInit_` ran before the host decoder was installed) keeps the translation.
fn inflate(e: &mut Engine, stream: u32, flush: i32) -> i32 {
    let key = (e.kernel.id(), stream);
    let Some(mut d) = decoders().remove(&key) else {
        return engine::units::unplaced::run_00b45c00::inflate(e, stream, flush);
    };
    let answer = decode(e, stream, flush, &mut d);
    decoders().insert(key, d);
    answer
}

fn decode(e: &mut Engine, stream: u32, flush: i32, d: &mut Decoder) -> i32 {
    // zlib's stream checks: no output, or input missing that is said to be there.
    if stream == 0
        || e.mem.u32(stream + NEXT_OUT) == 0
        || (e.mem.u32(stream + NEXT_IN) == 0 && e.mem.u32(stream + AVAIL_IN) != 0)
    {
        return -2;
    }
    if d.ended {
        return 1;
    }
    let (next_in, avail_in) = (e.mem.u32(stream + NEXT_IN), e.mem.u32(stream + AVAIL_IN));
    let (next_out, avail_out) = (e.mem.u32(stream + NEXT_OUT), e.mem.u32(stream + AVAIL_OUT));
    // Inflate's output does not depend on the flush kind; `Z_BLOCK` (5) stops at a block's end.
    let block = flush == 5;
    let step_flush = if block {
        InflateFlush::Block
    } else {
        InflateFlush::NoFlush
    };
    let (mut read, mut written) = (0u32, 0u32);
    let result = STEP_BUFFERS.with(|buffers| {
        let (input, output) = &mut *buffers.borrow_mut();
        loop {
            let n_in = ((avail_in - read) as usize).min(STEP);
            let n_out = ((avail_out - written) as usize).min(STEP);
            e.mem.read(next_in.wrapping_add(read), &mut input[..n_in]);
            let (in_before, out_before) = (d.inflate.total_in(), d.inflate.total_out());
            let step = d
                .inflate
                .decompress(&input[..n_in], &mut output[..n_out], step_flush);
            let used = (d.inflate.total_in() - in_before) as u32;
            let made = (d.inflate.total_out() - out_before) as u32;
            e.mem
                .write(next_out.wrapping_add(written), &output[..made as usize]);
            read += used;
            written += made;
            match step {
                Ok(Status::Ok | Status::BufError) => {
                    let stuck = used == 0 && made == 0;
                    if block || stuck || read == avail_in || written == avail_out {
                        break Ok(Status::Ok);
                    }
                }
                other => break other,
            }
        }
    });
    e.mem.set_u32(stream + NEXT_IN, next_in.wrapping_add(read));
    e.mem.set_u32(stream + AVAIL_IN, avail_in - read);
    e.mem.set_u32(
        stream + TOTAL_IN,
        e.mem.u32(stream + TOTAL_IN).wrapping_add(read),
    );
    e.mem
        .set_u32(stream + NEXT_OUT, next_out.wrapping_add(written));
    e.mem.set_u32(stream + AVAIL_OUT, avail_out - written);
    e.mem.set_u32(
        stream + TOTAL_OUT,
        e.mem.u32(stream + TOTAL_OUT).wrapping_add(written),
    );
    e.mem.set_u32(stream + ADLER, 0);
    match result {
        // zlib's answer for a call that went on without ending: no progress, or `Z_FINISH` (4)
        // that did not finish, is `Z_BUF_ERROR`.
        Ok(Status::Ok | Status::BufError) => {
            if (read == 0 && written == 0) || flush == 4 {
                -5
            } else {
                0
            }
        }
        Ok(Status::StreamEnd) => {
            d.ended = true;
            1
        }
        Err(InflateError::DataError) if d.inflate.error_message() == Some(CHECKSUM_MISMATCH) => {
            d.ended = true;
            1
        }
        Err(InflateError::NeedDict { .. }) => 2,
        Err(InflateError::DataError) => -3,
        Err(InflateError::MemError) => -4,
        Err(InflateError::StreamError) => -2,
    }
}

#[cfg(test)]
mod tests;
