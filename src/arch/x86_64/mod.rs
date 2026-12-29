pub mod paging;
pub mod ports;

#[cfg(feature = "port_e9")]
pub mod port_e9;

use core::arch::asm;

use core::ops::Add;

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

    pub type VAddr = usize;
    pub type PAddr = usize;

    #[derive(Debug, Copy, Clone)]
    pub enum IOAddr {
        VAddr(usize),
        PAddr(PAddr),
        Port(PortAddr),
    }

    impl IOAddr {
        pub unsafe fn writeb(self, val: u8) {
            unsafe {
                match self {
                    Self::VAddr(vaddr) => {
                        (vaddr as *mut u8).write_volatile(val);
                    },
                    Self::PAddr(paddr) => {
                        paddr_write(paddr, val);
                    },
                    Self::Port(port) => {
                        outb(port, val);
                    },
                }
            }
        }

        pub unsafe fn readb(self) -> u8 {
            unsafe {
                match self {
                    Self::VAddr(vaddr) => {
                        (vaddr as *mut u8).read_volatile()
                    },
                    Self::PAddr(paddr) => {
                        paddr_read(paddr)
                    },
                    Self::Port(port) => {
                        inb(port)
                    },
                }
            }
        }
    }

    impl Add<usize> for IOAddr {
        type Output = IOAddr;

        fn add(self, offset: usize) -> Self {
            match self {
                Self::VAddr(vaddr) => Self::VAddr(vaddr + offset),
                Self::PAddr(paddr) => Self::PAddr(paddr + offset),
                Self::Port(port) => Self::Port(port + (offset as u16)),
            }
        }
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
