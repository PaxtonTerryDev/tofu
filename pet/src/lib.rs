#![no_std]
use embedded_graphics::{
    geometry::AnchorX, mono_font::{MonoTextStyle, ascii::FONT_6X9}, pixelcolor::{BinaryColor, Rgb565}, prelude::*, primitives::{Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle}, text::Text,
};

#[derive(Default)]
pub enum PetState {
    #[default]
    Idle,
}

#[derive(Default)]
pub struct Pet {
    pub current_state: PetState,
}

impl Pet {
    pub fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let tbb = target.bounding_box();
        
        let diameter = tbb.size.width / 3 as u32;

        target.clear(Rgb565::BLACK)?;
        Circle::with_center(tbb.center(), diameter)
        .into_styled(PrimitiveStyle::with_fill(Rgb565::new(183, 242, 100)))
        .draw(target)?;

        Ok(())
    }
}
