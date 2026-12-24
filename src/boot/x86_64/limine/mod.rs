use crate::kmain;

use crate::boot::BootloaderInfo;
use crate::framebuf::{Framebuf, RgbColor};

use limine::framebuffer::Framebuffer as LimineFramebuffer;
use limine::paging::PagingMode;
use limine::request::*;
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

use core::ops::Deref;

#[unsafe(link_section = ".limine_requests_start")]
#[used]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();
#[unsafe(link_section = ".limine_requests_end")]
#[used]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

// --- Limine requests --- //
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[unsafe(link_section = ".limine_requests")]
#[used]
static PAGING_REQUEST: PagingModeRequest = PagingModeRequest::new(
    PagingMode::X86_64_5LVL,
    PagingMode::X86_64_5LVL,
    PagingMode::X86_64_5LVL,
);

#[unsafe(link_section = ".limine_requests")]
static BOOTLOADER_INFO: BootloaderInfoRequest = BootloaderInfoRequest::new();

// --- Implementations over Limine structs --- //
impl Framebuf for LimineFramebuffer {
    fn get_width(&self) -> usize {
        self.width as usize
    }

    fn get_height(&self) -> usize {
        self.height as usize
    }

    fn set_pixel(&self, x: usize, y: usize, color: RgbColor) {
        if x >= self.get_width() || y >= self.get_height() {
            return;
        }

        // TODO: support BPPs other than 32 BPP
        if self.bpp != 32 {
            panic!();
        }

        // TODO: There MUST be a more elegant way to do this...
        fn fb_channel(val: u8, mask_size: u8, mask_shift: u8) -> u32 {
            let max = (1u32 << mask_size) - 1;
            let val = val as u32;

            return (max * val / 255) << mask_shift;
        }

        // TODO: If pitch % 4 is not zero, this will result in a misaligned write
        assert!(self.pitch % 4 == 0);

        unsafe {
            (self.address() as *mut u32)
                .add((y * self.pitch as usize >> 2) + x)
                .write_volatile(
                    fb_channel(color.red, self.red_mask_size, self.red_mask_shift)
                        | fb_channel(color.green, self.green_mask_size, self.green_mask_shift)
                        | fb_channel(color.blue, self.blue_mask_size, self.blue_mask_shift),
                );
        }
    }

    fn get_bpp(&self) -> Option<u16> {
        Some(self.bpp)
    }
}

impl BootloaderInfo for BootloaderInfoRespData {
    fn boot_protocol(&self) -> &'static str {
        "Limine"
    }

    fn bl_name(&self) -> &str {
        self.name()
    }

    fn bl_version(&self) -> &str {
        self.version()
    }
}

#[unsafe(no_mangle)]
extern "C" fn _start() -> ! {
    if !BASE_REVISION.is_supported() {
        panic!();
    }

    let framebuffers = match FRAMEBUFFER_REQUEST.response() {
        Some(resp) => resp.framebuffers(),
        None => &[],
    };

    let bl_info = BOOTLOADER_INFO.response().unwrap().deref();

    kmain(framebuffers, bl_info);
}
