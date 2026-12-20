use embedded_graphics::pixelcolor::Rgb565;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyePose {
    pub x: i16,
    pub y: i16,
    pub w: u16,
    pub h: u16,
    pub radius: u16,
    pub lid_top: u8,
    pub lid_bottom: u8,
    pub lid_tilt: i8,
    pub color: Rgb565,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ease {
    Linear,
    InQuad,
    OutQuad,
    InOutQuad,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub at_ms: u32,
    pub ease: Ease,
    pub left: EyePose,
    pub right: EyePose,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    pub looping: bool,
    pub keyframes: &'static [Keyframe],
}