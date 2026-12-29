//! Driver for 8250, 16x60, and compatible UARTs
//home/jghfunrun/.local/state/nvim/swap/%home%jghfunrun%dev%alph-kernel%src%serial%pc_serial.rs.swp/!
//! TODO: Figure out which UARTs have what features

use crate::serial::*;

use crate::arch::IOAddr;
use crate::logging::GLOBAL_LOGGER;

use core::io::{Write, Error as IOError};

use spin::{Mutex, Once};

#[cfg(target_arch = "x86_64")]
const PC_PORT_ADDRS: [IOAddr; 8] = [
    IOAddr::Port(0x3F8),
    IOAddr::Port(0x2F8),
    IOAddr::Port(0x3E8),
    IOAddr::Port(0x2E8),
    IOAddr::Port(0x5F8),
    IOAddr::Port(0x4F8),
    IOAddr::Port(0x5E8),
    IOAddr::Port(0x4E8),
];

pub static PC_SERIAL_PORTS: Once<[Option<Mutex<PcSerial>>; 8]> = Once::new();

// TODO: Use ACPI
// TODO: Allow for config to be specified on a per-port basis
// TODO: I don't like using unwrap() this much, especially in a function that
//       should be called early on (it'll often be THE first logger initialized
//       on real hardware)
pub fn init_pc_serial_ports() {
    PC_SERIAL_PORTS.call_once(|| {
        let mut pc_serial_ports = [const { None }; 8];
        let mut i = 0;
        for io_addr in PC_PORT_ADDRS {
            if let Some(mut serial_port) = unsafe { PcSerial::new(io_addr) } {
                serial_port.set_flags(SerialFlags {
                    baudrate: 9600,
                    char_size: 8,
                    parity:  Parity::None,
                    stop_bits: 1,
                }).unwrap();
                pc_serial_ports[i] = Some(Mutex::new(serial_port));
            }
            i += 1;
        }
        pc_serial_ports
    });

    for serial_port in PC_SERIAL_PORTS.poll().unwrap() {
        let mut global_logger = GLOBAL_LOGGER.lock();
        if let Some(serial_port) = serial_port.as_ref() {
            global_logger.enroll(serial_port);
        }
    }
}

// TODO: When the code base is ready, integrate with interrupts and allocators
#[derive(Copy, Clone)]
pub struct PcSerial {
    base: IOAddr,
    clock: u32,
}

impl PcSerial {
    const PARITY_ENABLE: u8 = 1 << 3;
    const PARITY_EVEN_BIT: u8 = 1 << 4;
    const PARITY_STICKY: u8 = 1 << 5;

    const PARITY_NONE: u8 = 0;
    const PARITY_EVEN: u8 = Self::PARITY_ENABLE | Self::PARITY_EVEN_BIT;
    const PARITY_ODD: u8 = Self::PARITY_ENABLE;
    const PARITY_SPACE: u8 = Self::PARITY_ENABLE | Self::PARITY_STICKY | Self::PARITY_EVEN_BIT;
    const PARITY_MARK: u8 = Self::PARITY_ENABLE | Self::PARITY_STICKY;

    // We should all be glad I didn't call this `chip_parity_flags_from_os_parity_enum`
    fn chip_parity_from_os_parity(sys_parity: Parity) -> u8 {
        match sys_parity {
            Parity::None => Self::PARITY_NONE,
            Parity::Even => Self::PARITY_EVEN,
            Parity::Odd => Self::PARITY_ODD,
            Parity::Space => Self::PARITY_SPACE,
            Parity::Mark => Self::PARITY_MARK,
        }
    }

    fn os_parity_from_lcr(lcr: u8) -> Parity {
        let chip_parity = lcr & 0x1C;
        match chip_parity {
            Self::PARITY_NONE => Parity::None,
            Self::PARITY_EVEN => Parity::Even,
            Self::PARITY_ODD => Parity::Odd,
            Self::PARITY_SPACE => Parity::Space,
            Self::PARITY_MARK => Parity::Mark,
            _ => panic!("Questionable parity configuration for 8250-derived UART: {chip_parity}"),
        }
    }

    /// VERY unsafe. No checking or initialization is performed. Should only be
    /// used by `new()`. Seriously, don't use it anywhere else.
    const unsafe fn new_raw(addr: IOAddr) -> Self {
        Self {
            base: addr,
            clock: 1_843_200,
        }
    }

    /// Because testing the serial port requires interacting with several
    /// registers (including writing, but even reading can be dangerous), this
    /// is still consider unsafe, but is milder in that as long as the IO
    /// address is correct, it *shouldn't* cause issues
    pub unsafe fn new(addr: IOAddr) -> Option<Self> {
        let trial = unsafe { Self::new_raw(addr) };

        if !trial.test_scratch() {
            return None;
        }

        unsafe {
            trial.set_int_enable_reg(0x00);
        }

        trial.set_div_latch(6); // 9600 baud

        // TODO: Loopback test and the rest of the configuration

        Some(trial)
    }

    #[inline(always)]
    fn get_line_ctrl_reg(&self) -> u8 {
        unsafe {
            (self.base + 3).readb()
        }
    }

    #[inline(always)]
    unsafe fn set_line_ctrl_reg(&self, lcr: u8) {
        unsafe {
            (self.base + 3).writeb(lcr);
        }
    }

    //#[inline(always)]
    //fn get_int_enable_reg(&self) -> u8 {
    //    unsafe {
    //        self.clear_dlab();
    //        (self.base + 1).readb()
    //    }
    //}

    #[inline(always)]
    unsafe fn set_int_enable_reg(&self, ier: u8) {
        unsafe {
            self.clear_dlab();
            (self.base + 1).writeb(ier)
        }
    }

    /// rate = clock / (div * 16)
    #[inline(always)]
    fn get_div_latch(&self) -> u16 {
        unsafe {
            self.set_dlab();
            u16::from_le_bytes([self.base.readb(), (self.base + 1).readb()])
        }
    }

    /// div = clock / (rate * 16)
    #[inline(always)]
    fn set_div_latch(&self, dl: u16) {
        let [div_lo, div_hi] = dl.to_le_bytes();
        unsafe {
            self.set_dlab();
            self.base.writeb(div_lo);
            self.base.writeb(div_hi);
        }
    }

    #[inline(always)]
    unsafe fn set_dlab(&self) {
        unsafe {
            self.set_line_ctrl_reg(self.get_line_ctrl_reg() | 0x80);
        }
    }

    #[inline(always)]
    unsafe fn clear_dlab(&self) {
        unsafe {
            self.set_line_ctrl_reg(self.get_line_ctrl_reg() & 0x7F);
        }
    }

    fn test_scratch(&self) -> bool {
        unsafe {
            (self.base + 7).writeb(0xEA);
            (self.base + 7).readb() == 0xEA
        }
    }
}

impl SerialPort for PcSerial {
    fn get_flags(&self) -> SerialFlags {
        let lcr = self.get_line_ctrl_reg();

        SerialFlags {
            baudrate: self.get_baudrate(),
            char_size: (lcr & 0x03) + 5,
            parity: Self::os_parity_from_lcr(lcr),
            stop_bits: (lcr & 0x04 >> 2) + 1,
        }
    }

    fn set_flags(&mut self, flags: SerialFlags) -> Result<(), SerialFlagsError> {
        if flags.char_size > 8 {
            return Err(SerialFlagsError::CharSizeTooBig);
        }

        if flags.char_size < 5 {
            return Err(SerialFlagsError::CharSizeTooSmall);
        }

        if flags.stop_bits < 1 {
            return Err(SerialFlagsError::TooFewStopBits);
        }

        if flags.stop_bits > 2 {
            return Err(SerialFlagsError::TooManyStopBits);
        }

        self.set_baudrate(flags.baudrate)?;

        let lcr = flags.char_size-5 | flags.stop_bits-1 | Self::chip_parity_from_os_parity(flags.parity);
        unsafe {
            self.set_line_ctrl_reg(lcr);
        }

        Ok(())
    }

    fn get_baudrate(&self) -> u32 {
        // TODO: check for rounding errors
        self.clock / (self.get_div_latch() << 4) as u32
    }

    fn set_baudrate(&mut self, rate: u32) -> Result<(), SerialFlagsError> {
        if rate > self.clock >> 4 {
            return Err(SerialFlagsError::BaudTooHigh);
        }

        // TODO: check for rounding errors
        self.set_div_latch((self.clock / (rate << 4)).try_into().unwrap());

        Ok(())
    }
}

impl Write for PcSerial {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IOError> {
        unsafe { self.clear_dlab(); }
        for &c in buf {
            if c == b'\n' {
                unsafe {
                    self.base.writeb(b'\r');
                }
            }
            unsafe {
                self.base.writeb(c);
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), IOError> {
        Ok(())
    }
}
