use embedded_graphics::pixelcolor::Rgb565;

pub struct Eye {
    pub color: Rgb565
}

impl Eye {
    pub fn new(color: Rgb565) -> Self {
        Self {
            color
        }
    }
}