#![no_std]
use embedded_graphics::{
    geometry::AnchorX, pixelcolor::Rgb565, prelude::*,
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

        // define the left and right bounding boxes
        let left_bb = tbb.resized_width(tbb.size.width / 2, AnchorX::Left);
        let right_bb = tbb.resized_width(tbb.size.width / 2, AnchorX::Right);

        eye.draw(target, left_bb, diameter)?;
        eye.draw(target, right_bb, diameter)?;

        Ok(())
    }

    fn derive_state(&self) -> impl State {
        // Stub 
        states::Idle {}
    }
}