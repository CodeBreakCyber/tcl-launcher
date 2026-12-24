// Mismo orden que el launcher original: hilos antes que libc, o los candados quedan sin iniciar.
fn main(){ for l in ["--no-as-needed","-l:libAPM.so","-l:libdirectfb-1.4.so.0","-l:libstdc++.so.6","-l:libpthread.so.0","-l:librt.so.1","-l:libdl.so.2","-l:libgcc_s.so.1","-l:libc.so.6"]{println!("cargo:rustc-link-arg={l}");} }
