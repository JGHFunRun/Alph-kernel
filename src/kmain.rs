#![no_std]
#![no_main]
#![feature(core_io)]

#[cfg(not(target_os = "alphos"))]
compile_error!(
    "You are not targeted for alphos. Please use `./cargo-args` (or `./a`), or use --target (not recommended)."
);

pub mod arch;
pub mod boot;
pub mod logging;
pub mod memory;
pub mod serial;

pub mod framebuf;

pub mod kcrt;
pub mod panic;

use boot::BootloaderInfo;
use framebuf::{Framebuf, RgbColor};
use logging::*;
use memory::MemEnt;

use arch::IOAddr;

#[cfg(feature = "pc_serial")]
use serial::pc_serial::init_pc_serial_ports;

#[cfg(feature = "port_e9")]
use arch::x86_64::port_e9::*;

use core::io::Write;

fn write_pattern<FbT: Framebuf, F>(fb: &FbT, x: usize, y: usize, f: F)
where
    F: Fn(u8, u8) -> RgbColor,
{
    for j in 0u8..u8::MAX {
        for i in 0u8..u8::MAX {
            fb.set_pixel(x + i as usize, y + j as usize, f(i, j));
        }
    }
}

fn kmain<FbT, BlIT, MemEntT>(boot_fbs: &[&FbT], bl_info: &BlIT, mem_info: &[&MemEntT]) -> !
where
    FbT: Framebuf,
    BlIT: BootloaderInfo,
    MemEntT: MemEnt,
{
    #[cfg(feature = "port_e9")]
    GLOBAL_LOGGER.lock().enroll(&PORT_E9);

    #[cfg(feature = "pc_serial")]
    init_pc_serial_ports();

    writeln!(
        GLOBAL_LOGGER.lock(),
        "Bootloader:
  protocol = {0}
  name = {1}
  version = {2}\n",
        bl_info.boot_protocol(),
        bl_info.bl_name(),
        bl_info.bl_version()
    )
    .unwrap();

    let mut i = 0;
    for &fb in boot_fbs {
        write_pattern(fb, 0, 0, |i, j| RgbColor::new(i, j, 0));
        write_pattern(fb, 256, 0, |i, j| RgbColor::new(i, 0, j));
        write_pattern(fb, 0, 256, |i, j| RgbColor::new(0, i, j));

        write_pattern(fb, 256, 256, |i, j| RgbColor::new(i, j, j));
        write_pattern(fb, 512, 0, |i, j| RgbColor::new(i, i, j));
        write_pattern(fb, 512, 256, |i, j| RgbColor::new(i, j, i));

        writeln!(GLOBAL_LOGGER.lock(), "Framebuffer {}:", i).unwrap();
        writeln!(
            GLOBAL_LOGGER.lock(),
            "  resolution = {}x{}",
            fb.get_width(),
            fb.get_height()
        )
        .unwrap();
        if let Some(bpp) = fb.get_bpp() {
            writeln!(GLOBAL_LOGGER.lock(), "  bpp = {bpp}").unwrap();
        }
        writeln!(GLOBAL_LOGGER.lock()).unwrap();

        i += 1;
    }

    writeln!(GLOBAL_LOGGER.lock(), "Memory entries:").unwrap();
    for &mement in mem_info {
        writeln!(
            GLOBAL_LOGGER.lock(),
            "base {:16x}, len {:16x}, type {:?}",
            mement.base_addr(),
            mement.length(),
            mement.mem_use()
        )
        .unwrap();
    }
    writeln!(GLOBAL_LOGGER.lock()).unwrap();

    loop {}
}
