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
    pub eye_cfg: EyeCfg
}

#[derive(Clone, Copy)]
pub struct Color(u8, u8, u8);

pub struct EyeCfg {
    pub iris_color: Color,
    pub pupil_color: Color,
}

impl Default for EyeCfg {
    fn default() -> Self {
        Self {
            iris_color: Color(56, 91, 106),
            pupil_color: Color(219, 219, 207)
        }
    }
}

impl Into<Rgb565> for Color {
    fn into(self) -> Rgb565 {
        Rgb565::new(self.0, self.1, self.2)
    }
}

impl Pet {
    pub fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let tbb = target.bounding_box();
        
        let iris_diameter = tbb.size.width / 3 as u32;

        target.clear(Rgb565::BLACK)?;
        Circle::with_center(tbb.center(), iris_diameter)
        .into_styled(PrimitiveStyle::with_fill(self.eye_cfg.iris_color.into()))
        .draw(target)?;

        Ok(())
    }
}
