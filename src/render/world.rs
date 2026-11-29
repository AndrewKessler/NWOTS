use std::collections::HashMap;

use glam::Vec2;

use crate::assets::Texture;
use crate::render::Skybox;

use crate::world::{
    Map,
    Player,
    Sector,
    Wall,
    WallType,
};

use crate::util::{
    point_in_sector,
    raycast_wall,
};

use crate::util::constants::{
    WIDTH,
    HEIGHT,
    FOV,
    TEXTURE_SIZE,
};

pub struct RenderWorkspace {
    zbuffer: Vec<f32>,
    ray_directions: Vec<Vec2>,
    row_distances: Vec<Option<f32>>,
}

impl RenderWorkspace {
    pub fn new() -> Self {
        Self {
            zbuffer: Vec::new(),
            ray_directions: Vec::new(),
            row_distances: Vec::new(),
        }
    }
}

pub fn render_world<'a>(
        frame: &mut [u8],
        player: &Player,
        map: &Map,
        textures: &HashMap<String, Texture>,
        skybox: Option<&Skybox>,
        workspace: &'a mut RenderWorkspace,
    ) -> &'a [f32] {

    for pixel in frame.chunks_exact_mut(4) {
        pixel[0] = 0;
        pixel[1] = 0;
        pixel[2] = 0;
        pixel[3] = 255;
    }

    workspace.zbuffer.resize(WIDTH as usize, f32::MAX);
    workspace.zbuffer.fill(f32::MAX);

    // Use one pinhole-camera focal length for both horizontal and vertical
    // projection. Pixel columns map to angles with atan(x / focal_length),
    // rather than distributing angles linearly (which is equidistant).
    let focal_length =
        (WIDTH as f32 / 2.0) / (FOV / 2.0).tan();

    // Build each horizontal camera ray once. Pixel-centre sampling keeps
    // the left and right halves symmetric around the optical axis.
    workspace.ray_directions.resize(WIDTH as usize, Vec2::ZERO);
    for x in 0..WIDTH as usize {
        let screen_offset =
            x as f32 + 0.5 - WIDTH as f32 / 2.0;

        let ray_angle =
            player.angle
                + (screen_offset / focal_length).atan();

        workspace.ray_directions[x] =
            Vec2::new(ray_angle.cos(), ray_angle.sin());
    }

    // Use the same pinhole-camera focal length for vertical projection.

    workspace.row_distances.resize(HEIGHT as usize, None);
    for y in 0..HEIGHT as usize {
        let screen_offset =
            y as f32 - HEIGHT as f32 / 2.0;

        let ray_angle =
            (screen_offset / focal_length).atan()
                - player.pitch;

        let vertical_slope =
            ray_angle.tan();

        workspace.row_distances[y] =
            if vertical_slope.abs() < 0.001 {
                None
            } else {
                // The camera is 32 world units above the floor/ceiling;
                // world coordinates below are scaled by 64.
                Some(0.5 / vertical_slope.abs())
            };
    }

    // SKYBOX BACKGROUND
    //
    // Render the skybox first so that transparent wall pixels can reveal it later.
    if let Some(skybox) = skybox {
        let focal_length =
            (WIDTH as f32 / 2.0) / (FOV / 2.0).tan();

        for y in 0..HEIGHT as usize {
            let vertical =
                y as f32 - HEIGHT as f32 / 2.0;

            let vertical_ray_angle =
                (vertical / focal_length).atan()
                    - player.pitch;

            let sky_z =
                -vertical_ray_angle.tan();

            for (x, ray_dir) in workspace.ray_directions.iter().enumerate() {
                let direction =
                    glam::Vec3::new(ray_dir.x, ray_dir.y, sky_z);

                let color = skybox.sample_direction(direction);

                let idx = (y * WIDTH as usize + x) * 4;
                frame[idx] = color[0];
                frame[idx + 1] = color[1];
                frame[idx + 2] = color[2];
                frame[idx + 3] = 255;
            }
        }
    }

    for x in 0..WIDTH as usize {
        let ray_dir = workspace.ray_directions[x];
        let ray_angle =
            ray_dir.y.atan2(ray_dir.x);

        let mut closest_distance =
            f32::MAX;

        let mut hit_wall: Option<&Wall> =
            None;

        let mut hit_sector: Option<&Sector> =
            None;

        let mut hit_point =
            Vec2::ZERO;

        for sector in &map.sectors {

            for wall in &sector.walls {

                if let Some((distance, point)) =
                    raycast_wall(
                        player.position,
                        ray_dir,
                        wall,
                    )
                {
                    match &wall.wall_type {

                        WallType::Solid => {

                            if distance < closest_distance {

                                closest_distance =
                                    distance;

                                hit_wall =
                                    Some(wall);

                                hit_sector =
                                    Some(sector);

                                hit_point =
                                    point;
                            }
                        }

                        WallType::Portal(_) => {
                            continue;
                        }
                    }
                }
            }
        }

        if hit_wall.is_none() {
            continue;
        }

        let wall =
            hit_wall.unwrap();

        let sector =
            hit_sector.unwrap();

        let wall_texture =
            textures
                .get(&wall.texture)
                .or_else(|| textures.get("textureN"))
                .unwrap();

        let corrected_distance =
            closest_distance
                * (player.angle - ray_angle)
                    .cos();

        workspace.zbuffer[x] =
            corrected_distance;

        // Project the wall's floor and ceiling edges using the same
        // angular camera model as the floor/ceiling rays.
        let half_wall_angle =
            (32.0 / corrected_distance.max(1.0)).atan();

        let top_angle =
            (player.pitch - half_wall_angle)
                .clamp(-1.5533, 1.5533);

        let bottom_angle =
            (player.pitch + half_wall_angle)
                .clamp(-1.5533, 1.5533);

        let wall_top_f =
            HEIGHT as f32 / 2.0
                + focal_length * top_angle.tan();

        let wall_bottom_f =
            HEIGHT as f32 / 2.0
                + focal_length * bottom_angle.tan();

        let wall_height =
            (wall_bottom_f - wall_top_f).max(1.0);

        let wall_top = wall_top_f as i32;
        let wall_bottom = wall_bottom_f as i32;

        // Row distances are camera-forward depths. Convert them to
        // distances along this column's horizontal ray for world sampling.
        let ray_depth_scale =
            1.0 / (player.angle - ray_angle).cos();

        let dx =
            (wall.end.x - wall.start.x).abs();

        let dy =
            (wall.end.y - wall.start.y).abs();

        let hit_u =
            if dx > dy {
                hit_point.x
            } else {
                hit_point.y
            };

        let texture_x =
            hit_u.abs() as usize
                % TEXTURE_SIZE;

        // CEILING

    for y in 0..wall_top {

        if y < 0
            || y >= HEIGHT as i32
        {
            continue;
        }

        let idx =
            ((y as usize * WIDTH as usize)
                + x)
                * 4;

        let mut active_sector =
            sector;

        let row_distance = match workspace.row_distances[y as usize] {
            Some(distance) => distance,
            None => continue,
        };

        let world_x =
            player.position.x
                + ray_dir.x
                    * row_distance
                    * ray_depth_scale
                    * 64.0;

        let world_y =
            player.position.y
                + ray_dir.y
                    * row_distance
                    * ray_depth_scale
                    * 64.0;

        for test_sector in &map.sectors {

            if point_in_sector(
                Vec2::new(
                    world_x,
                    world_y,
                ),
                test_sector,
            ) {

                active_sector =
                    test_sector;

                break;
            }
        }

        if active_sector.ceiling_texture == "sky" {
            continue;
        }

        let tex_x =
            world_x.abs() as usize
                % TEXTURE_SIZE;

        let tex_y =
            world_y.abs() as usize
                % TEXTURE_SIZE;

        let ceiling_texture =
            textures
                .get(
                    &active_sector
                        .ceiling_texture
                )
                .or_else(
                    ||
                    textures.get(
                        "textureU"
                    )
                )
                .unwrap();

        let color =
            apply_light(
                ceiling_texture.sample(
                    tex_x,
                    tex_y,
                ),
                active_sector.light_level,
            );

        frame[idx] =
            color[0];

        frame[idx + 1] =
            color[1];

        frame[idx + 2] =
            color[2];

        frame[idx + 3] =
            255;
    }

        // WALL

        match wall.wall_type {

            WallType::Solid => {

                for y in wall_top..wall_bottom {

                    if y < 0
                        || y >= HEIGHT as i32
                    {
                        continue;
                    }

                    let wall_y =
                        y as f32
                            - wall_top as f32;

                    let texture_y =
                        ((wall_y / wall_height)
                            * TEXTURE_SIZE as f32)
                            .clamp(0.0, 63.0)
                            as usize;

                    let color =
                        apply_light(
                            wall_texture.sample(
                                texture_x,
                                texture_y,
                            ),
                            sector.light_level,
                        );

                    // Alpha-mask support.
                    //
                    // Fully transparent pixels are not drawn,
                    // allowing whatever was rendered behind
                    // the wall to remain visible.
                    if color[3] < 128 {
                        continue;
                    }

                    let idx =
                        ((y as usize * WIDTH as usize)
                            + x)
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

            WallType::Portal(_) => {}
        }

        // FLOOR

        for y in wall_bottom..HEIGHT as i32 {

            if y < 0
                || y >= HEIGHT as i32
            {
                continue;
            }

            let row_distance = match workspace.row_distances[y as usize] {
                Some(distance) => distance,
                None => continue,
            };

            let world_x =
                player.position.x
                    + ray_dir.x
                        * row_distance
                        * ray_depth_scale
                        * 64.0;

            let world_y =
                player.position.y
                    + ray_dir.y
                        * row_distance
                        * ray_depth_scale
                        * 64.0;

            let tex_x =
                world_x.abs() as usize
                    % TEXTURE_SIZE;

            let tex_y =
                world_y.abs() as usize
                    % TEXTURE_SIZE;

            let mut active_sector =
                sector;

            for test_sector in &map.sectors {

                if point_in_sector(
                    Vec2::new(
                        world_x,
                        world_y,
                    ),
                    test_sector,
                ) {

                    active_sector =
                        test_sector;

                    break;
                }
            }

            let floor_texture =
                textures
                    .get(&active_sector.floor_texture)
                    .or_else(|| textures.get("textureD"))
                    .unwrap();

            let color =
                apply_light(
                    floor_texture.sample(
                        tex_x,
                        tex_y,
                    ),
                    active_sector.light_level,
                );

            let idx =
                ((y as usize * WIDTH as usize)
                    + x)
                    * 4;

            frame[idx] = color[0];
            frame[idx + 1] = color[1];
            frame[idx + 2] = color[2];
            frame[idx + 3] = 255;
                }
    }

    &workspace.zbuffer
}

fn apply_light(
    color: [u8; 4],
    light_level: u8,
) -> [u8; 4] {

    let factor =
        light_level as f32
            / 255.0;

    [
        (color[0] as f32 * factor) as u8,
        (color[1] as f32 * factor) as u8,
        (color[2] as f32 * factor) as u8,
        color[3],
    ]
}