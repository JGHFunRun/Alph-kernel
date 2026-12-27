pub mod paging;
pub mod ports;

#[cfg(feature = "port_e9")]
pub mod port_e9;

use core::arch::asm;

use common::*;

/// This is to be initialized before *anything* happens.
///
/// It is initialized using some VERY unsafe code:
///
/// ```
/// // lol, lmfao even
/// // "Let's get down to business to defeat the borrow checker"
/// unsafe {
///     (&crate::arch::x86_64::HHDMM_BASE as *mut usize).write(...);
/// }
/// ```
///
/// This allows for `HHDMM_BASE` to be immutable for all but a moment at the start.
///
/// TODO: Remember to change this to OnceCell<> at some point
#[unsafe(link_section = ".data")]
pub static HHDMM_BASE: usize = 0;

#[inline(always)]
pub fn get_cr3() -> PAddr {
    let mut cr3: usize;
    unsafe {
        asm!("mov %cr3, {}", out(reg) cr3, options(att_syntax));
    }
    cr3
}

#[unsafe(no_mangle)]
pub extern "C" fn get_pmlmax() -> usize {
    get_cr3() & !(1 << 12 - 1)
}

pub mod common {
    use super::*;

    use ports::*;

    pub type PAddr = usize;

    pub enum IOAddr {
        VAddr(*mut ()),
        PAddr(PAddr),
        Port(PortAddr),
    }

    pub unsafe fn paddr_read<T>(paddr: PAddr) -> T {
        unsafe {
            ((HHDMM_BASE + paddr) as *const T).read_volatile()
        }
    }

    pub unsafe fn paddr_write<T>(paddr: PAddr, val: T) {
        unsafe {
            ((HHDMM_BASE + paddr) as *mut T).write_volatile(val);
        }
    }
}
