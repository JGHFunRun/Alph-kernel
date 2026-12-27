//! Rust & the core crate require these symbols from the C standard library.

#![allow(unsafe_op_in_unsafe_fn)]

use core::ffi::{c_int, c_void};

#[unsafe(no_mangle)]
unsafe extern "C" fn bcmp(x: *const c_void, y: *const c_void, n: usize) -> c_int {
    memcmp(x, y, n)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn memcmp(x: *const c_void, y: *const c_void, n: usize) -> c_int {
    let x = x as *const i8;
    let y = y as *const i8;

    for i in 0..n {
        let xi = x.add(i).read_volatile();
        let yi = y.add(i).read_volatile();

        if xi != yi {
            return (xi as c_int - yi as c_int) & 0xFF;
        }
    }

    0
}

#[unsafe(no_mangle)]
unsafe extern "C" fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    let d = dest as *mut u8;
    let s = src as *mut u8;

    for i in 0..(n - 1) {
        d.add(i).write_volatile(s.add(i).read_volatile());
    }

    dest
}

// TODO: Implement memmove

// TODO: Implement memset

#[unsafe(no_mangle)]
unsafe extern "C" fn strlen(s: *const i8) -> usize {
    let mut i = 0;
    while unsafe { s.add(i).read_volatile() != 0 } {
        i += 1;
    }

    i
}
