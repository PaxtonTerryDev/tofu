use embedded_graphics::pixelcolor::{Rgb565, WebColors};

use crate::eyes::Eye;

pub trait State {
    fn eye(&self) -> Eye;
}

pub struct Idle;

impl State for Idle {
    fn eye(&self) -> Eye {
        Eye::new(Rgb565::CSS_CHARTREUSE)
    }
}
