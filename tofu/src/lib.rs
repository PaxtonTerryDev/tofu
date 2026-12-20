#![no_std]
use embedded_graphics::{
    draw_target,
    geometry::AnchorX,
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle},
};

use crate::states::State;

pub mod animation;
pub mod states;

pub struct Tofu<'a, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    /// Display draw target. Borrowed mutably so drawing can occur here
    pub display: &'a mut D,
}

impl<'a, D> Tofu<'a, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    pub fn new(display: &'a mut D) -> Self {
        Self { display }
    }

    /// Processes state changes.  Requires delta (f32) frame time to be passed as an argument. In the simulator, this is with std::time.  On the chip, it's provided by the hardware clock
    pub fn update(&mut self, _delta: f32) -> Result<(), D::Error> {
        self.draw()?;
        Ok(())
    }

    fn draw(&mut self) -> Result<(), D::Error> {
        self.display.clear(Rgb565::BLACK)?;
        let diameter = self.display.bounding_box().size.width / 3 as u32;
        Circle::with_center(self.display.bounding_box().center(), diameter)
            .into_styled(PrimitiveStyle::with_fill(Rgb565::BLUE))
            .draw(self.display)?;
        Ok(())
    }
}
