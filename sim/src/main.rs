use std::time::Instant;

use embedded_graphics::{pixelcolor::Rgb565, prelude::*};
use embedded_graphics_simulator::{
    OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window,
};
use tofu::{Tofu, mood::Mood};

fn main() -> Result<(), core::convert::Infallible> {
    // Setup simulator display target
    let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(448, 368));
    let output_settings = OutputSettingsBuilder::new().build();
    let mut window = Window::new("Tofu Simulation", &output_settings);

    let mut tofu = Tofu::new(
        &mut display,
        tofu::Mood::Neutral,
        tofu::AnimationController::default(),
    );

    let mut last_frame = Instant::now();

    loop {
        let current_frame = Instant::now();
        let delta = current_frame.duration_since(last_frame).as_secs_f32();
        last_frame = current_frame;

        // apply state updates
        tofu.update(delta)?;

        window.update(&tofu.display);

        if window.events().any(|e| e == SimulatorEvent::Quit) {
            break;
        }
    }

    Ok(())
}
