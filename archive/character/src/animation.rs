pub struct Controller {
    pub current: Option<Animation>,
}

impl Default for Controller {
    fn default() -> Self {
        Self { current: None }
    }
}

impl Controller {
    pub fn get_pose(&self, delta: f32) -> (EyePose, EyePose) {
        (EyePose::default(), EyePose::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyePose {
    pub x_offset: i32,
    pub y_offset: i32,
    pub w: u32,
    pub h: u32,
    pub radius: u32,
    pub lid_top: u8,
    pub lid_bottom: u8,
    pub lid_tilt: i8,
}

impl Default for EyePose {
    fn default() -> Self {
        Self {
            x_offset: 0,
            y_offset: 0,
            w: 50,
            h: 150,
            radius: 75,
            lid_top: 0,
            lid_bottom: 0,
            lid_tilt: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub at_ms: u32,
    pub left: EyePose,
    pub right: EyePose,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    pub looping: bool,
    pub keyframes: &'static [Keyframe],
    pub started: bool,
    pub elapsed: f32,
}

impl Animation {
    pub fn blink() -> Animation {
        const KEYFRAMES: &[Keyframe] = &[
            Keyframe {
                at_ms: 0,
                left: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 138,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
                right: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 138,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
            },
            Keyframe {
                at_ms: 80,
                left: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 0,
                    radius: 6,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
                right: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 0,
                    radius: 6,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
            },
            Keyframe {
                at_ms: 120,
                left: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 0,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
                right: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 0,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
            },
            Keyframe {
                at_ms: 200,
                left: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 138,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
                right: EyePose {
                    x_offset: 0,
                    y_offset: 0,
                    w: 50,
                    h: 138,
                    radius: 75,
                    lid_top: 0,
                    lid_bottom: 0,
                    lid_tilt: 0,
                },
            },
        ];
        Animation {
            looping: false,
            keyframes: KEYFRAMES,
            started: false,
            elapsed: 0.0,
        }
    }
}
