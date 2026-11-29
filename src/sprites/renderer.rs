use glam::Vec2;

use crate::assets::Texture;
use crate::sprites::{
    SpriteDirection,
    SpriteRegistry,
};
use crate::util::constants::{
    WIDTH,
    HEIGHT,
    FOV,
};
use crate::world::{
    Map,
    Player,
};

#[derive(Clone, Copy)]
enum RenderSprite {
    Item(usize),
    Enemy(usize),
}

pub struct SpriteRenderWorkspace {
    sprites: Vec<(f32, RenderSprite)>,
}

impl SpriteRenderWorkspace {
    pub fn new() -> Self {
        Self {
            sprites: Vec::new(),
        }
    }
}

pub fn render_sprites(
    frame: &mut [u8],
    player: &Player,
    map: &Map,
    registry: &SpriteRegistry,
    zbuffer: &[f32],
    item_spin_angle: f32,
    workspace: &mut SpriteRenderWorkspace,
) {
    workspace.sprites.clear();

    // ITEMS

    for (index, item) in map.items.iter().enumerate() {
        let dx =
            item.position.x
                - player.position.x;

        let dy =
            item.position.y
                - player.position.y;

        let distance_squared =
            dx * dx
                + dy * dy;

        workspace.sprites.push((
            distance_squared,
            RenderSprite::Item(index),
        ));
    }

    // ENEMIES

    for (index, enemy) in map.enemies.iter().enumerate() {
        let dx =
            enemy.position.x
                - player.position.x;

        let dy =
            enemy.position.y
                - player.position.y;

        let distance_squared =
            dx * dx
                + dy * dy;

        workspace.sprites.push((
            distance_squared,
            RenderSprite::Enemy(index),
        ));
    }

    // FAR → NEAR
    //
    // Farther sprites are drawn first.
    // Nearer sprites are drawn afterwards,
    // so opaque pixels correctly occlude
    // farther sprites.

    workspace.sprites.sort_by(
        |a, b| {
            b.0.partial_cmp(
                &a.0
            )
            .unwrap()
        }
    );

    for (_, sprite) in workspace.sprites.iter().copied() {
        match sprite {

            // =========================================================
            // ITEM
            // =========================================================

            RenderSprite::Item(item_index) => {
                let item = &map.items[item_index];
                let position = item.position;
                let sprite_id = item.sprite_id.as_str();
                let rotation = item.rotation;
                let spin = item.spin;

                let definition =
                    match registry.get(
                        sprite_id
                    ) {

                        Some(def) =>
                            def,

                        None =>
                            continue,
                    };

                let dx =
                    player.position.x
                        - position.x;

                let dy =
                    player.position.y
                        - position.y;

                let angle_to_player =
                    dy.atan2(dx);

                let effective_rotation =
                    if spin {

                        rotation
                            - item_spin_angle

                    } else {

                        rotation
                    };

                let mut relative_angle =
                    angle_to_player
                        - effective_rotation;

                while relative_angle
                    > std::f32::consts::PI
                {
                    relative_angle -=
                        std::f32::consts::TAU;
                }

                while relative_angle
                    < -std::f32::consts::PI
                {
                    relative_angle +=
                        std::f32::consts::TAU;
                }

                let direction =
                    SpriteDirection::from_angle(
                        relative_angle
                    );

                let animation =
                    match definition
                        .animations
                        .get("idle")
                    {

                        Some(animation) =>
                            animation,

                        None =>
                            continue,
                    };

                let sprite_frames =
                    match animation
                        .frames
                        .get(&direction)
                    {

                        Some(frames) =>
                            frames,

                        None =>
                            continue,
                    };

                let sprite_frame =
                    match sprite_frames
                        .first()
                    {

                        Some(frame) =>
                            frame,

                        None =>
                            continue,
                    };

                render_sprite(
                    frame,
                    player,
                    position,
                    &sprite_frame.image,
                    definition.height,
                    definition.ground_offset,
                    definition.scale_x,
                    definition.scale_y,
                    sprite_frame.offset_x,
                    sprite_frame.offset_y,
                    zbuffer,
                );
            }

            // =========================================================
            // ENEMY
            // =========================================================

            RenderSprite::Enemy(enemy_index) => {
                let enemy = &map.enemies[enemy_index];
                let position = enemy.position;
                let enemy_id = enemy.enemy_id.as_str();
                let angle = enemy.angle;
                let animation = enemy.animation.as_str();
                let animation_frame = enemy.animation_frame;

                let definition =
                    match registry.get(
                        enemy_id
                    ) {

                        Some(def) =>
                            def,

                        None =>
                            continue,
                    };

                let dx =
                    player.position.x
                        - position.x;

                let dy =
                    player.position.y
                        - position.y;

                let angle_to_player =
                    dy.atan2(dx);

                let mut relative_angle =
                    angle_to_player
                        - angle;

                while relative_angle
                    > std::f32::consts::PI
                {
                    relative_angle -=
                        std::f32::consts::TAU;
                }

                while relative_angle
                    < -std::f32::consts::PI
                {
                    relative_angle +=
                        std::f32::consts::TAU;
                }

                let selected_animation =
                    match definition
                        .animations
                        .get(animation)
                    {

                        Some(animation) =>
                            animation,

                        None =>
                            continue,
                    };

                let direction =
                    if animation == "exploding" {

                        SpriteDirection::F

                    } else {

                        SpriteDirection::from_angle(
                            relative_angle
                        )
                    };

                let sprite_frames =
                    match selected_animation
                        .frames
                        .get(&direction)
                    {

                        Some(frames) =>
                            frames,

                        None =>
                            continue,
                    };

                let sprite_frame =
                    match sprite_frames
                        .get(animation_frame)
                    {

                        Some(frame) =>
                            frame,

                        None =>
                            continue,
                    };

                render_sprite(
                    frame,
                    player,
                    position,
                    &sprite_frame.image,
                    definition.height,
                    selected_animation.ground_offset,
                    definition.scale_x,
                    definition.scale_y,
                    sprite_frame.offset_x,
                    sprite_frame.offset_y,
                    zbuffer,
                );
            }
        }
    }
}


// =============================================================
// SPRITE PROJECTION / RENDERING
// =============================================================

fn render_sprite(
    frame: &mut [u8],
    player: &Player,
    sprite_pos: Vec2,
    texture: &Texture,
    world_height: f32,
    ground_offset: f32,
    scale_x: f32,
    scale_y: f32,
    offset_x: i32,
    offset_y: i32,
    zbuffer: &[f32],
) {
    let dx =
        sprite_pos.x
            - player.position.x;

    let dy =
        sprite_pos.y
            - player.position.y;

    let distance =
        (dx * dx + dy * dy)
            .sqrt();

    if distance < 1.0 {
        return;
    }

    let angle_to_sprite =
        dy.atan2(dx);

    let mut relative_angle =
        angle_to_sprite
            - player.angle;

    while relative_angle
        > std::f32::consts::PI
    {
        relative_angle -=
            std::f32::consts::TAU;
    }

    while relative_angle
        < -std::f32::consts::PI
    {
        relative_angle +=
            std::f32::consts::TAU;
    }

    if relative_angle.abs()
        > FOV / 2.0
    {
        return;
    }

    let focal_length =
        (WIDTH as f32 / 2.0) / (FOV / 2.0).tan();

    // Match the wall renderer's rectilinear pinhole projection.
    let screen_x =
        WIDTH as f32 / 2.0
            + focal_length * relative_angle.tan();

    let base_sprite_height =
        (focal_length
            * world_height)
            / distance;

    let base_sprite_width =
        base_sprite_height
            * texture.width as f32
            / texture.height as f32;

    let sprite_height =
        base_sprite_height
            * scale_y;

    let sprite_width =
        base_sprite_width
            * scale_x;

    let left =
        (screen_x
            - sprite_width / 2.0)
            as i32
            + offset_x;

    let projected_ground_offset =
        (ground_offset
            / distance)
            * focal_length;

    let top =
        ((HEIGHT as f32
            - sprite_height)
            / 2.0
            + player.pitch_offset_pixels()
            - projected_ground_offset)
            as i32
            + offset_y;

    for sx in 0..sprite_width as i32 {

        let screen_col =
            left + sx;

        if screen_col < 0
            || screen_col
                >= WIDTH as i32
        {
            continue;
        }

        let col =
            screen_col as usize;

        // Wall geometry always wins.

        if distance
            >= zbuffer[col]
        {
            continue;
        }

        let tex_x =
            ((sx as f32
                / sprite_width)
                * texture.width as f32)
                as usize;

        for sy in 0..sprite_height as i32 {

            let screen_row =
                top + sy;

            if screen_row < 0
                || screen_row
                    >= HEIGHT as i32
            {
                continue;
            }

            let tex_y =
                ((sy as f32
                    / sprite_height)
                    * texture.height as f32)
                    as usize;

            let color =
                texture.sample(
                    tex_x,
                    tex_y,
                );

            if color[3] == 0 {
                continue;
            }

            let idx =
                ((screen_row as usize
                    * WIDTH as usize)
                    + col)
                    * 4;

            frame[idx] =
                color[0];

            frame[idx + 1] =
                color[1];

            frame[idx + 2] =
                color[2];

            frame[idx + 3] =
                255;
        }
    }
}