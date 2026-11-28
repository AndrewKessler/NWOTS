use glam::Vec2;

use crate::weapons::WeaponState;
use crate::util::constants::{FOV, WIDTH};
use crate::world::{
    Inventory,
    PlayerStats,
};

pub struct Player {

    pub position: Vec2,

    pub angle: f32,

    pub pitch: f32,

    pub stats: PlayerStats,

    pub inventory: Inventory,

    pub weapon_state: WeaponState,

    pub weapon_timer: f32,

    pub weapon_frame: usize,

    pub weapon_anim_timer: f32,
}

impl Player {

    /// Convert the camera pitch angle into a vertical screen-space offset.
    /// The renderer uses this offset to project the world at the pitched view.
    pub fn pitch_offset_pixels(&self) -> f32 {
        let focal_length =
            (WIDTH as f32 / 2.0) / (FOV / 2.0).tan();

        focal_length * self.pitch.tan()
    }

    pub fn new(
        position: Vec2,
        angle: f32,
    ) -> Self {

        Self {

            position,

            angle,

            pitch: 0.0,

            stats:
                PlayerStats::default(),

            inventory:
                Inventory::default(),

            weapon_state:
                WeaponState::Idle,

            weapon_timer:
                0.0,

            weapon_frame:
                0,

            weapon_anim_timer:
                0.0,
        }
    }
}