use crate::arch::PAddr;

pub trait MemEnt {
    fn base_addr(&self) -> PAddr;
    fn length(&self) -> usize;
    fn mem_use(&self) -> MemUse;
}

#[derive(Debug)]
pub enum MemUse {
    Usable,
    Kernel,
    Reserved,
    AcpiNvs,
    AcpiReclaimable,
    BootloaderReclaimable,
    Framebuffer,
    MappedReserved,
    BadMem,
    Unknown,
}
