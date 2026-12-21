//! Trailing words of cdecl calls: take the entire tail at a registered entry,
//! or supply a fixed number of words directly from a typed caller.
use engine_core::abi::{Arg, Words};
pub struct Arguments(Words);

impl Arg for Arguments {
    const WORDS: usize = 0;

    fn take(words: &[u32], index: &mut usize) -> Self {
        let arguments = Words::from(&words[*index..]);
        *index = words.len();
        Self(arguments)
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// A variadic argument list, provided in calls from a slice or as one word.
pub trait ArgumentWords {
    fn words(&self) -> &[u32];
}

impl ArgumentWords for Arguments {
    fn words(&self) -> &[u32] {
        &self.0
    }
}

/// The variadic words a native call supplies after the fixed arguments.
#[derive(Clone, Copy)]
pub(crate) struct Call<const N: usize>(pub(crate) [u32; N]);

impl<const N: usize> Arg for Call<N> {
    const WORDS: usize = N;

    fn take(words: &[u32], index: &mut usize) -> Self {
        Self(core::array::from_fn(|_| u32::take(words, index)))
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }

    fn put_words(self, out: &mut Words) {
        out.extend_from_slice(&self.0);
    }
}

impl<const N: usize> ArgumentWords for Call<N> {
    fn words(&self) -> &[u32] {
        &self.0
    }
}

impl ArgumentWords for u32 {
    fn words(&self) -> &[u32] {
        core::slice::from_ref(self)
    }
}
