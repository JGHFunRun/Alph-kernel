use core::arch::asm;
use core::panic::PanicInfo;

#[cfg(feature = "port_e9")]
use crate::arch::x86_64::port_e9::*;

#[allow(unused_imports)]
use core::io::Write;

#[panic_handler]
fn panic(
    #[allow(unused_variables)]
    info: &PanicInfo) -> ! {
    #[cfg(feature = "port_e9")]
    let _ = writeln!(
        unsafe { PortE9Logger::new() },
        "Kernel panicked: {}",
        info);

    loop {
        unsafe {
            asm!("cli",
                "hlt");
        }
    }
}
