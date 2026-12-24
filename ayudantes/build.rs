//! Dos programas van solos, sin ninguna biblioteca; los otros usan las de la TV.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("mips") {
        return;
    }
    // Una dependencia pide -lc, -lm... con el nombre de siempre: se le dan vacías, y lo de verdad sale de la TV.
    let vacias = std::env::var("OUT_DIR").unwrap();
    for n in ["c", "m", "rt", "pthread"] {
        std::fs::write(format!("{vacias}/lib{n}.a"), b"!<arch>\n").unwrap();
    }
    println!("cargo:rustc-link-search=native={vacias}");
    let libs = format!("-L{}/../libs", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    for solo in ["caja", "vigia"] {
        for a in ["-static", "--no-pie"] {
            println!("cargo:rustc-link-arg-bin={solo}={a}");
        }
    }
    for con_libs in ["foto", "toca", "facil"] {
        // Los hilos antes que libc, o los candados quedan sin iniciar.
        for a in [
            &libs,
            "--dynamic-linker=/lib/ld.so.1",
            "--allow-shlib-undefined",
            "--no-as-needed",
            "-l:libstdc++.so.6",
            "-l:libpthread.so.0",
            "-l:librt.so.1",
            "-l:libdl.so.2",
            "-l:libgcc_s.so.1",
            "-l:libc.so.6",
        ] {
            println!("cargo:rustc-link-arg-bin={con_libs}={a}");
        }
    }
}
