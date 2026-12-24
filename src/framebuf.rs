pub struct RgbColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl RgbColor {
    pub fn new(red: u8, green: u8, blue: u8) -> Self {
        RgbColor {
            red: red,
            blue: blue,
            green: green,
        }
    }
}

pub trait Framebuf {
    fn get_width(&self) -> usize;
    fn get_height(&self) -> usize;

    fn set_pixel(&self, x: usize, y: usize, color: RgbColor);

    fn get_bpp(&self) -> Option<u16>;
}
