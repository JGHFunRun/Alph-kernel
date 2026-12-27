use core::io::{Result, prelude::*};

use super::ports::{PortAddr, outb};

use spin::Mutex;

pub static PORT_E9: Mutex<PortE9Logger> = Mutex::new(unsafe { PortE9Logger::new() });

#[derive(Copy, Clone)]
pub struct PortE9Logger {
    port_e9: PortAddr,
}

impl PortE9Logger {
    pub const unsafe fn new() -> Self {
        PortE9Logger { port_e9: 0xE9 }
    }
}

impl Write for PortE9Logger {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let mut len = 0;
        for &c in buf {
            if c == b'\n' {
                unsafe {
                    outb(self.port_e9, b'\r');
                }
            }
            unsafe {
                outb(self.port_e9, c);
            }
            len += 1;
        }
        Ok(len)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
