use embedded_graphics::{Drawable, draw_target::DrawTarget, pixelcolor::Rgb565, primitives::{Circle, Primitive, PrimitiveStyle, Rectangle}};

pub struct Eye {
    pub color: Rgb565,
}

impl Eye {
    pub fn new(color: Rgb565) -> Self {
        Self { color }
    }

    pub fn draw<D>(&self, target: &mut D, bounding_box: Rectangle, diameter: u32) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        Circle::with_center(bounding_box.center(), diameter)
            .into_styled(PrimitiveStyle::with_fill(self.color))
            .draw(target)?;

    Ok(())
    }
}
