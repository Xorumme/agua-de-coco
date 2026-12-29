//! Compiles D3D12 Memory Allocator and the layer's two C functions over it (`d3d12ma/`), for
//! `src/texheap.rs`. Only a Windows target has D3D12.
//!
//! Also stamps a fingerprint of what decides a pipeline, for the warm manifest
//! (`src/pipeline/manifest.rs`).

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=d3d12ma");
    // The manifest keys its cache by this, so a change to either directory has
    // to re-run this script.
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../larp-shader/src");
    println!("cargo:rerun-if-changed=../../shaders");
    println!("cargo:rustc-env=LARP_SHADER_FINGERPRINT={}", fingerprint());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        // Avoid MSVC 17.10+ constexpr std::mutex ABI break (0xc0000005 in MSVCP140.dll!_Mtx_lock
        // on machines with Visual C++ Redistributable < 14.40).
        .define("_DISABLE_CONSTEXPR_MUTEX_CONSTRUCTOR", None)
        .include("d3d12ma")
        .file("d3d12ma/D3D12MemAlloc.cpp")
        .file("d3d12ma/shim.cpp")
        .warnings(false);
    // The shim catches what its counts throw (`d3d12ma/shim.cpp`); without
    // `/EHsc` MSVC catches it but runs no destructor on the way, so a lock
    // taken by a guard stays taken. GCC and Clang unwind by default.
    // (LarpCity PR #5691.)
    if build.get_compiler().is_like_msvc() {
        build.flag("/EHsc");
    }
    build.compile("larp_d3d12ma");
    // Keep MSVC's SEH in plain C, separate from the C++ shim's /EHsc.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
    {
        cc::Build::new().file("d3d12ma/seh_guard.c").compile("larp_seh_guard");
    }
    // MinGW needs libuuid.a for D3D12MA's IID_IUnknown (PR #356).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        println!("cargo:rustc-link-lib=uuid");
    }
}

/// A fingerprint of everything whose change alters an emitted shader or the way
/// a pipeline is described: the translator and this crate's own sources and
/// shaders. Text, menus and overlays live in other crates, so a build that only
/// touches them reuses the pipelines already compiled.
///
/// Two independent FNV-1a passes with different seeds, so the stamp is 128 bits
/// wide and a collision is not a practical risk; the standard library has no
/// hasher worth trusting here and a build-dependency would change the lockfile.
fn fingerprint() -> String {
    let mut files = Vec::new();
    for dir in ["src", "../larp-shader/src", "../../shaders"] {
        collect(Path::new(dir), &mut files);
    }
    // The order the file system gives varies; the stamp must not.
    files.sort();

    let mut a: u64 = 0xcbf2_9ce4_8422_2325;
    let mut b: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut feed = |bytes: &[u8]| {
        for &byte in bytes {
            a = (a ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
            b = (b ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(7);
        }
        // The separator keeps "ab" + "c" from hashing as "a" + "bc".
        a = (a ^ 0xff).wrapping_mul(0x0000_0100_0000_01b3);
        b = (b ^ 0xff).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(7);
    };
    for path in &files {
        feed(path.to_string_lossy().as_bytes());
        match std::fs::read(path) {
            Ok(bytes) => feed(&bytes),
            // A file listed and then gone is a change like any other.
            Err(_) => feed(b"<unreadable>"),
        }
    }
    format!("{a:016x}{b:016x}")
}

/// Every file under `dir`, added to `out`; a missing directory adds nothing.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}
