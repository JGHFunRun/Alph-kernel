pub mod ports;

#[cfg(feature = "port_e9")]
pub mod port_e9;

pub mod common {
    use super::ports::*;

    pub enum CpuAddr {
        Memory(*mut ()),
        Port(PortAddr),
    }

    impl CpuAddr {
        #[inline(always)]
        unsafe fn writeb(&self, val: u8) {
            unsafe {
                match *self {
                    CpuAddr::Memory(addr) => {
                        (addr as *mut u8).write_volatile(val);
                    }
                    CpuAddr::Port(addr) => {
                        outb(addr, val);
                    }
                }
            }
        }
    }
}
