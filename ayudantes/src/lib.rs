//! Lo que comparten los ayudantes: cómo arranca cada programa y cómo le habla al sistema.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(target_arch = "mips", feature(asm_experimental_arch))]

extern crate alloc;

mod bmp;
pub mod conexion;
#[cfg(target_arch = "mips")]
pub mod directo;
pub mod envivo;
pub mod imagen;
#[cfg(target_arch = "mips")]
pub mod libc;
