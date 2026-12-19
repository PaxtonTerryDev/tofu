#![no_std]
use embedded_graphics::{
    geometry::AnchorX, pixelcolor::Rgb565, prelude::*, primitives::{Circle, PrimitiveStyle},
};

use crate::states::State;

pub mod eyes;
pub mod states;
#[derive(Default)]
pub struct Tofu {}

impl Tofu {
    pub fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let tbb = target.bounding_box();

        let diameter = tbb.size.width / 3 as u32;

        target.clear(Rgb565::BLACK)?;

        let state = self.derive_state();
        let eye = state.eye();
        let left = tbb.resized_width(tbb.size.width / 2, AnchorX::Left);
        let right = tbb.resized_width(tbb.size.width / 2, AnchorX::Right);

        Circle::with_center(left.center(), diameter)
            .into_styled(PrimitiveStyle::with_fill(eye.color))
            .draw(target)?;

        Circle::with_center(right.center(), diameter)
            .into_styled(PrimitiveStyle::with_fill(eye.color))
            .draw(target)?;

        Ok(())
    }

    fn derive_state(&self) -> impl State {
        states::Idle {}
    }
}