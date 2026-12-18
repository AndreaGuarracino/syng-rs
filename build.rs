//! Build script for syng-rs.
//!
//! Compiles the vendored syng C sources (`vendor/syng/*.c`) into a static
//! library `libsyng_rs.a` that the Rust FFI bindings in `src/lib.rs` link
//! against.
//!
//! Mirrors the syng project's own `vendor/syng/Makefile`: O3, no special
//! defines except `ONEIO` for the C files that use ONElib I/O.

use std::path::Path;

fn main() {
    let syng_dir = Path::new("vendor/syng");

    // Rebuild when any of the syng C/H sources change.
    for entry in std::fs::read_dir(syng_dir).expect("vendor/syng missing — did you `git submodule update --init`?") {
        let entry = entry.expect("read_dir entry failed");
        let path = entry.path();
        if let Some(ext) = path.extension() {
            if ext == "c" || ext == "h" {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }

    // C files compiled into libsyng_rs.a.
    // Mirrors the upstream syng Makefile's compile units, omitting the
    // standalone-binary entry points (syng.c, syngmap.c, syngpath2gbwt.c,
    // syngstat.c, k31type.c, ONEview.c) which contain `main`.
    let c_files = [
        "seqio.c",
        "kmerhash.c",
        "syngbwt3.c",
        "rskip.c",
        "syncmerset.c",
        "seqhash.c",
        "hash.c",
        "dict.c",
        "array.c",
        "utils.c",
        "impg_syng_helpers.c",
    ];

    let mut build = cc::Build::new();
    build
        .include(syng_dir)
        .opt_level(3)
        // syng assumes signed char (unsigned on aarch64)
        .flag_if_supported("-fsigned-char")
        .flag_if_supported("-fPIC")
        .flag_if_supported("-Wno-unused-parameter")
        .flag_if_supported("-Wno-unused-variable")
        .flag_if_supported("-Wno-unused-but-set-variable")
        .flag_if_supported("-Wno-sign-compare")
        .flag_if_supported("-Wno-implicit-fallthrough")
        .flag_if_supported("-Wno-format-truncation")
        .flag_if_supported("-Wno-stringop-truncation")
        .flag_if_supported("-Wno-stringop-overflow")
        .warnings(false);

    for f in &c_files {
        build.file(syng_dir.join(f));
    }
    // Off when another crate (onecode) already links ONElib
    if std::env::var_os("CARGO_FEATURE_ONELIB").is_some() {
        build.file(syng_dir.join("ONElib.c"));
    }
    // Our own helper that re-exports static globals from syng.h.
    println!("cargo:rerun-if-changed=src/syng_helpers.c");
    // ONEIO for all files, as impg did: one copy of each object
    build.file("src/syng_helpers.c").define("ONEIO", None);
    build.compile("syng_core");

    // Link system libs syng depends on.
    println!("cargo:rustc-link-lib=z");
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rustc-link-lib=m");
}
