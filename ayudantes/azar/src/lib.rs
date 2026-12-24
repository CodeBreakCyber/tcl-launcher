//! Sustituye a `getrandom` en la TV: Linux 3.1 no trae esa llamada y TCL quitó `/dev/random`. Se lee `/dev/urandom`, como haría la original.
#![no_std]
use core::ffi::*;
use core::num::NonZeroU32;

extern "C" {
    fn open(n: *const c_char, f: c_int, ...) -> c_int;
    fn read(f: c_int, b: *mut c_void, n: usize) -> isize;
    fn close(f: c_int) -> c_int;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error(NonZeroU32);
impl Error {
    pub const fn code(self) -> NonZeroU32 {
        self.0
    }
}
impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("no se pudo leer /dev/urandom")
    }
}
const MAL: Error = Error(NonZeroU32::MIN);

/// Llena `d` entero o falla: nunca deja una parte sin azar.
pub fn getrandom(mut d: &mut [u8]) -> Result<(), Error> {
    unsafe {
        let f = open(c"/dev/urandom".as_ptr(), 0);
        if f < 0 {
            return Err(MAL);
        }
        while !d.is_empty() {
            let n = read(f, d.as_mut_ptr() as _, d.len());
            if n <= 0 {
                close(f);
                return Err(MAL);
            }
            d = &mut d[n as usize..]
        }
        close(f);
    }
    Ok(())
}
impl From<NonZeroU32> for Error {
    fn from(n: NonZeroU32) -> Error {
        Error(n)
    }
}
