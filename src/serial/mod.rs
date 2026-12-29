#[cfg(feature = "pc_serial")]
pub mod pc_serial;

use core::io::Write;

#[derive(Debug)]
pub enum SerialFlagsError {
    BaudTooHigh,
    BaudTooLow,
    CharSizeTooBig,
    CharSizeTooSmall,
    // Outside of niche circumstances, this will only occur when 0 stop bits are
    // specified
    TooFewStopBits,
    TooManyStopBits,
    /// If, somehow, due to some idiot designer, a UART doesn't support *every*
    /// parity type, the remaining ones can almost certainly be emulated, but
    /// we can cross that bridge when we encounter it, and there *might* be a
    /// few that somehow can't be emulated
    ParityUnsupported,
}

#[repr(u8)]
pub enum Parity {
    None = 0,
    // 1 unassigned
    Even = 2,
    Odd = 3,
    /// An extra 0 is always transmitted.
    ///
    /// Indistinguishable from adding an extra stop bit.
    Space = 4,
    /// An extra 1 is always transmitted
    Mark = 5,
}

#[repr(C)]
pub struct SerialFlags {
    pub baudrate: u32,
    /// Typical 5-8 bits, but some UARTs also support 9 bits.
    pub char_size: u8,
    /// Various shenanigans with Parity::Mark and Parity::Set can be use to
    /// achieve certain modes (most notably gaining an extra transmission or
    /// stop bit).
    ///
    /// UARTs which somehow lack support for None, Even, and/or Odd parity
    /// _must_ emulate these
    ///
    /// TODO: Should this be done automatically?
    pub parity: Parity,
    /// Typically limited to 1 or 2, but I'm aware of some UARTs supporting 3
    pub stop_bits: u8,
}

// TODO: Once we have a VFS interface, make `SerialPort`s into a file-based API
pub trait SerialPort: Write {
    fn get_flags(&self) -> SerialFlags;
    fn set_flags(&mut self, flags: SerialFlags) -> Result<(), SerialFlagsError>;

    fn get_baudrate(&self) -> u32;
    fn set_baudrate(&mut self, rate: u32) -> Result<(), SerialFlagsError>;
}
