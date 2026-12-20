use embedded_graphics::pixelcolor::{Rgb565, WebColors};

pub enum State {
    Idle(Idle),
    Happy(Happy),
    Angry(Angry),
    Sleepy(Sleepy),
    WakingUp(WakingUp)
}

impl State {}

pub struct Idle;
pub struct Happy;
pub struct Angry;
pub struct Sleepy;
pub struct WakingUp;

