#!/bin/sh
# Compila los ayudantes para la TV. Pide clang, rust-lld (viene con Rust) y la carpeta libs/ (ver COMPILAR.md).
cd "$(dirname "$0")" || exit 1; L=../libs; LLD=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/host: //p')/bin/rust-lld
C="clang --target=mipsel-linux-gnu -march=mips32r2 -msoft-float -mabicalls -fPIC"; mkdir -p salida
cd foto || exit 1
$C -c ini.s -o ../salida/ini.o || exit 1
for n in foto toca; do $C -O2 -ffreestanding -Iinc -I. -fno-stack-protector -w -c $n.c -o ../salida/$n.o || exit 1
 "$LLD" -flavor gnu -pie --hash-style=sysv --dynamic-linker=/lib/ld.so.1 -e __start --allow-shlib-undefined --gc-sections -s -o ../../tv/$n ../salida/ini.o ../salida/$n.o ../$L/libstdc++.so.6 ../$L/libpthread.so.0 ../$L/librt.so.1 ../$L/libdl.so.2 ../$L/libgcc_s.so.1 ../$L/libc.so.6 || exit 1; done
cd ..
for n in caja vigia; do clang --target=mipsel-linux-gnu -mips32r2 -mabi=32 -mno-abicalls -fno-pic -G0 -Os -ffreestanding -fno-builtin -fno-stack-protector -DLIM=64 -w -c $n/$n.c -o salida/$n.o || exit 1
 "$LLD" -flavor gnu -static -m elf32ltsmip -e inicio -o ../tv/$n salida/$n.o || exit 1; done
(cd facil && cargo build --release) && cp facil/target/mipsel-unknown-linux-gnu/release/facil ../tv/facil && ls -l ../tv
