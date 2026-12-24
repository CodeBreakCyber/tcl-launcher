fn main(){ for l in ["-l:libc.so.6","-l:libdl.so.2","-l:libgcc_s.so.1"]{println!("cargo:rustc-link-arg={l}");} }
