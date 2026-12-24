#!/bin/sh
# Compila los ayudantes para la TV y los deja en tv/. Antes hay que llenar libs/ (ver COMPILAR.md).
cd "$(dirname "$0")" || exit 1
cargo build --release || exit 1
for n in caja facil foto toca vigia; do cp target/mipsel-unknown-linux-gnu/release/$n ../tv/ || exit 1; done
