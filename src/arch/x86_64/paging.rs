pub const PAGE_SIZE: usize = 4096;
pub const ENTRY_COUNT: usize = PAGE_SIZE / size_of::<PageEnt>();

pub type PageEnt = u64;
pub type PageTable = [PageEnt; ENTRY_COUNT];
