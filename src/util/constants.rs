pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;

pub const TEXTURE_SIZE: usize = 64;

pub const FOV: f32 =
    std::f32::consts::PI / 3.0;

pub const WALK_SPEED: f32 = 3.0;
pub const RUN_MULTIPLIER: f32 = 2.0;

pub const MOUSE_SENSITIVITY_X: f32 = 0.003;
pub const MOUSE_SENSITIVITY_Y: f32 = 0.003;

// Maximum camera pitch: 50 degrees up or down, expressed in radians.
pub const MAX_PITCH: f32 = 50.0 * std::f32::consts::PI / 180.0;