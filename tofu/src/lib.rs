#![no_std]
use embedded_graphics::{
    geometry::AnchorX,
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{
        CornerRadii, CornerRadiiBuilder, PrimitiveStyleBuilder, Rectangle, RoundedRectangle,
    },
};

pub mod animation;
pub use animation::Controller as AnimationController;

pub mod mood;
pub use mood::Mood;

use crate::animation::EyePose;

pub struct Tofu<'a, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    /// Display draw target. Borrowed mutably so drawing can occur here
    pub display: &'a mut D,
    /// Tofu's current mood
    pub mood: Mood,
    /// Interface into controlling and managing the state of any animations
    pub animation_controller: animation::Controller,
}

impl<'a, D> Tofu<'a, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    pub fn new(
        display: &'a mut D,
        mood: Mood,
        animation_controller: animation::Controller,
    ) -> Self {
        Self {
            display,
            mood,
            animation_controller,
        }
    }

    /// Processes state changes.  Requires delta (f32) frame time to be passed as an argument. In the simulator, this is with std::time.  On the chip, it's provided by the hardware clock
    pub fn update(&mut self, _delta: f32) -> Result<(), D::Error> {
        self.draw()?;
        Ok(())
    }

    fn draw(&mut self) -> Result<(), D::Error> {
        self.display.clear(Rgb565::BLACK)?;

        // // Check if there is a current animation, and if so draw it at the position relative to it's started frame time
        // if let Some(animation) = self.animation_controller.current {
        // } else {
        //     // Draw default eye pose for mood

        // }

        // stub - will dynamically get pose later
        let default_pose = EyePose::default();
        self.draw_eye(self.half_bb(AnchorX::Left), default_pose)?;
        self.draw_eye(self.half_bb(AnchorX::Right), default_pose)?;
        Ok(())
    }

    fn draw_eye(&mut self, bb: Rectangle, pose: EyePose) -> Result<(), D::Error> {
        let style = PrimitiveStyleBuilder::new()
            .fill_color(self.mood.color())
            .build();
        RoundedRectangle::new(
            Rectangle::with_center(bb.center(), Size::new(pose.w, pose.h)),
            CornerRadiiBuilder::new()
                .all(Size::new_equal(pose.radius))
                .build(),
        )
        .into_styled(style)
        .draw(self.display)
    }

    fn half_bb(&self, anchor: AnchorX) -> Rectangle {
        let bb = self.display.bounding_box();
        bb.resized_width(bb.size.width / 2, anchor)
    }
}
