#![no_std]
#![no_main]

#[cfg(not(target_os = "alphos"))]
compile_error!(
    "You are not targeted for alphos. Please use `./cargo-args` (or `./a`), or use --target."
);

pub mod arch;
pub mod boot;

pub mod framebuf;

pub mod kcrt;
pub mod panic;

use framebuf::{Framebuf, RgbColor};

fn write_pattern<FbT: Framebuf, F>(fb: &FbT, x: usize, y: usize, f: F)
where
    F: Fn(u8, u8) -> RgbColor,
{
    for i in 0u8..u8::MAX {
        for j in 0u8..u8::MAX {
            fb.set_pixel(x + i as usize, y + j as usize, f(i, j));
        }
    }
}

fn kmain<FbT: Framebuf>(boot_fbs: &[&FbT]) -> ! {
    for &fb in boot_fbs {
        write_pattern(fb, 0, 0, |i, j| RgbColor::new(i, j, 0));
        write_pattern(fb, 256, 0, |i, j| RgbColor::new(i, 0, j));
        write_pattern(fb, 0, 256, |i, j| RgbColor::new(0, i, j));

        write_pattern(fb, 256, 256, |i, j| RgbColor::new(i, j, j));
        write_pattern(fb, 512, 0, |i, j| RgbColor::new(i, i, j));
        write_pattern(fb, 512, 256, |i, j| RgbColor::new(i, j, i));
    }

    loop {}
}
