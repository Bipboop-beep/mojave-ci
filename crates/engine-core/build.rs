//! The workspace's test profile builds this crate at opt-level 1, and for an optimised build rustc
//! asks MSVC's linker to fold identical functions (`/OPT:ICF`). The harness's own tests pair typed
//! and translation functions whose bodies are alike, so folding gives each pair one address and
//! `Diff::translation`'s guard against comparing a function with itself refuses them. This crate's
//! test binaries link without folding, so the guard sees the two functions the tests wrote. Release
//! builds keep folding.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let debug = std::env::var("PROFILE").as_deref() == Ok("debug");
    if msvc && debug {
        println!("cargo:rustc-link-arg=/OPT:NOICF");
    }
}
