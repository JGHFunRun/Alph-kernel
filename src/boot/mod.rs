#[cfg(target_arch = "x86_64")]
pub mod x86_64;

pub trait BootloaderInfo {
    fn boot_protocol(&self) -> &'static str;
    fn bl_name(&self) -> &str;
    fn bl_version(&self) -> &str;
}
