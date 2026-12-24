# Compilar

Hace falta Rust *nightly* con `rust-src`, `clang`, Python 3 y, para letras y fondos, `pillow` y `numpy`.

```sh
rustup toolchain install nightly --component rust-src
python3 launcher/herr/fondos.py          # crea los fondos a partir de fotos/
(cd vista && cargo +nightly run --release)   # pruebas en la computadora; termina en «azar y guardado: bien»
python3 libs/traer.py DIRECCION_DE_LA_TV # copia de tu TV las dos bibliotecas para enlazar
(cd launcher && cargo +nightly build --release)
cp launcher/target/mipsel-unknown-linux-gnu/release/indice tv/
sh ayudantes/compilar.sh
sh empacar.sh                            # crea los paquetes en salida/
```

La web: `cd demo && cargo +nightly build --release` y copia `demo.wasm` a `docs/menu.wasm`.

Las `lib*.so` de `libs/` son cáscaras vacías que solo sirven para enlazar.
