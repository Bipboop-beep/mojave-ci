//! nv-viewer-se: runs Fallout: New Vegas through the engine port with the player's own xNVSE and
//! its 32-bit plugins. Experimental; Linux on x86-64 with GOG's FalloutNV.exe only (README.md).

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod bridge;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod checks;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod play;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() {
    play::main();
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    eprintln!("error: the experimental script extender mode is not available on this system (Linux on x86-64 only)");
    std::process::exit(2);
}
