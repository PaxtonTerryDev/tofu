use embedded_graphics::pixelcolor::{Rgb565, WebColors};

pub const COLOR_NEUTRAL: Rgb565 = Rgb565::CSS_GHOST_WHITE;
pub const COLOR_HAPPY: Rgb565 = Rgb565::CSS_CHARTREUSE;
pub const COLOR_ANGRY: Rgb565 = Rgb565::CSS_RED;
pub const COLOR_SLEEPY: Rgb565 = Rgb565::CSS_AQUA;

/// Mood determines eye color and behavior
pub enum Mood {
    Neutral,
    Happy,
    Angry,
    Sleepy,
}

impl Mood {
    pub fn color(&self) -> Rgb565 {
        match self {
            Self::Neutral => COLOR_NEUTRAL,
            Self::Happy => COLOR_HAPPY,
            Self::Angry => COLOR_ANGRY,
            Self::Sleepy => COLOR_SLEEPY
        }
    }
}
