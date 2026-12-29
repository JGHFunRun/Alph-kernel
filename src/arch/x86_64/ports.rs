//! Note that the `out*` functions use the MS-DOS style ordering of
//! `out*(data, port)`

#![allow(unsafe_op_in_unsafe_fn)]

use core::arch::asm;

pub type PortAddr = u16;

#[inline(always)]
pub unsafe fn outb(port: PortAddr, val: u8) {
    asm!("out %al, %dx", in("dx") port, in("al") val, options(att_syntax));
}

#[inline(always)]
pub unsafe fn outw(port: PortAddr, val: u16) {
    asm!("out %ax, %dx", in("dx") port, in("ax") val, options(att_syntax));
}

#[inline(always)]
pub unsafe fn outl(port: PortAddr, val: u32) {
    asm!("out %eax, %dx", in("dx") port, in("eax") val, options(att_syntax));
}

#[inline(always)]
pub unsafe fn inb(port: PortAddr) -> u8 {
    let mut val: u8;
    asm!("in %dx, %al", in("dx") port, out("al") val, options(att_syntax));
    val
}
