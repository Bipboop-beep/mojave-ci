//! Object methods with fixed control flow. A witness at each outgoing call
//! makes writes before the call observable even if the caller overwrites them.
use engine as _;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};

const WORD: u32 = 4;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const VALUES: &[u32] = &[0, 1, 0x80ff_0100, 0x1234_5679, u32::MAX];
// Pointer fields and allocator results must leave room for member offsets.
const ADDRESSES: &[u32] = &[0x3000_1120, 0x7fff_ffc0, 0x8000_0080, 0xf000_c040];
const REALS: &[u32] = &[
    0x8000_0000,
    0x3f80_0001,
    0x7f80_0000,
    0x7f80_0101,
    0xffc0_1234,
];
const STRIDE: u32 = 0x9e37_79b9;

#[derive(Clone, Copy)]
enum Arg {
    Object(u32),
    Word,
    Float,
}
use Arg::{Float, Object, Word};

fn argument(e: &mut Engine, kind: Arg, value: u32, seed: u32) -> u32 {
    match kind {
        Word => value,
        Float => seed,
        Object(bytes) => {
            let length = bytes.next_multiple_of(WORD);
            let ptr = e.mem.alloc(length);
            for offset in (0..length).step_by(WORD as usize) {
                e.mem.set_u32(
                    ptr + offset,
                    value.wrapping_add(offset.wrapping_mul(STRIDE)),
                );
            }
            ptr
        }
    }
}

fn witness(e: &mut Engine, regions: &[(u32, u32)]) {
    for &(p, bytes) in regions {
        let snapshot = e.mem.alloc(bytes);
        for offset in (0..bytes).step_by(WORD as usize) {
            e.mem.set_u32(snapshot + offset, e.mem.u32(p + offset));
        }
    }
}

fn observe(e: &mut Engine, targets: &[u32], regions: &[(u32, u32)], word: u32, bits: u32) {
    let count = e.mem.alloc(WORD);
    e.mem.set_u32(count, 0);
    for &target in targets {
        let seen = regions.to_vec();
        e.register_double(target, move |e, _| {
            witness(e, &seen);
            let index = e.mem.u32(count);
            e.mem.set_u32(count, index + 1);
            let eax = word.wrapping_add(index.wrapping_mul(STRIDE));
            Ret {
                eax,
                edx: !eax,
                st0: f64::from(f32::from_bits(bits.wrapping_add(index))),
            }
        });
    }
}

trait MethodDiff: Sized {
    fn with_method(
        self,
        args: &'static [Arg],
        globals: &'static [u32],
        targets: &'static [u32],
        float: bool,
    ) -> Self {
        self.with_values(args, globals, targets, float, VALUES)
    }
    fn with_values(
        self,
        args: &'static [Arg],
        globals: &'static [u32],
        targets: &'static [u32],
        float: bool,
        values: &'static [u32],
    ) -> Self;
}
impl MethodDiff for Diff {
    fn with_values(
        self,
        args: &'static [Arg],
        globals: &'static [u32],
        targets: &'static [u32],
        float: bool,
        values: &'static [u32],
    ) -> Self {
        let d = if float {
            self.control_words(ROUNDING_BY_THREAD)
        } else {
            self
        };
        d.goes_by_address(targets)
            .inputs(&[
                Input::Of(values),
                Input::Of(if float { REALS } else { &[0] }),
            ])
            .setup(move |e, c| {
                let value = c.word(0);
                let bits = c.word(1);
                let mut regions = Vec::new();
                let mut words = Vec::new();
                let mut seed = value;
                for &kind in args {
                    let v = argument(e, kind, seed, bits);
                    if let Object(size) = kind {
                        regions.push((v, size.next_multiple_of(WORD)));
                    }
                    seed = seed.wrapping_add(STRIDE);
                    words.push(v);
                }
                for &global in globals {
                    e.map(global, WORD);
                    e.mem.set_u32(global, if float { bits } else { seed });
                    regions.push((global, WORD));
                    seed = seed.wrapping_add(STRIDE);
                }
                if !targets.is_empty() {
                    observe(e, targets, &regions, value, bits);
                }
                words
            })
    }
}

#[path = "typed_lifecycle/ai.rs"]
mod ai;

#[path = "typed_lifecycle/cell_refs.rs"]
mod cell_refs;

#[path = "typed_lifecycle/dispatch.rs"]
mod dispatch;

#[path = "typed_lifecycle/forms.rs"]
mod forms;

#[path = "typed_lifecycle/havok.rs"]
mod havok;

#[path = "typed_lifecycle/interface.rs"]
mod interface;

#[path = "typed_lifecycle/magic.rs"]
mod magic;

#[path = "typed_lifecycle/misc.rs"]
mod misc;

#[path = "typed_lifecycle/scripts.rs"]
mod scripts;
