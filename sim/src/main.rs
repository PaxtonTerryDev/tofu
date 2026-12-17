use embedded_graphics::{pixelcolor::{Rgb565}, prelude::*};
use embedded_graphics_simulator::{BinaryColorTheme, OutputSettingsBuilder, SimulatorDisplay, Window};

fn main() -> Result<(), core::convert::Infallible> {
    let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(448, 368));
    let p = tofu::Pet::default();
    p.draw(&mut display);
    let output_settings = OutputSettingsBuilder::new()
        .build();
    Window::new("Tofu Simulation", &output_settings).show_static(&display);
    Ok(())
}
