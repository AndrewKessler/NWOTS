use fontdue::Font;
use std::collections::HashSet;
use std::fs;
use std::sync::Arc;
use glam::Vec2;

use crate::util::raycast_wall;
use crate::engine::GameState;
use crate::engine::LevelTransition;
use crate::audio::AudioManager;
use crate::sprites::SpriteRegistry;
use crate::sprites::render_sprites;
use crate::assets::Texture;
use crate::render::render_menu;
use crate::hud::render_hud;
use crate::gameplay::pickup_items;
use crate::weapons::
    render_viewmodel;

use pixels::{
    Pixels,
    SurfaceTexture,
};

use winit::{
    dpi::LogicalSize,
    event::{
        DeviceEvent,
        ElementState,
        Event,
        MouseButton,
        WindowEvent,
    },
    event_loop::EventLoop,
    keyboard::{
        KeyCode,
        PhysicalKey,
    },
    window::{Fullscreen, WindowBuilder},
};

use crate::assets::TextureRegistry;
use crate::config::GameConfig;
use crate::map_loader::load_map;
use crate::physics::update_player;
use crate::render::render_world;
use crate::render::draw_text;
use crate::util::constants::{
    HEIGHT,
    WIDTH,
    MOUSE_SENSITIVITY_X,
    MOUSE_SENSITIVITY_Y,
    MAX_PITCH,
};
use crate::world::Player;

fn set_game_state(
    game_state: &mut GameState,
    new_state: GameState,
    audio: &mut AudioManager,
    config: &GameConfig,
) {

    if *game_state == new_state {

        return;
    }

    match new_state {

        GameState::Cutscene => {

            if let Some(
                cutscene
            ) =
                &config.cutscene
            {

                println!(
                    "CUTSCENE AUDIO PATH: '{}'",
                    cutscene.music
                );

                if !cutscene
                    .music
                    .trim()
                    .is_empty()
                {

                    audio.play_cutscene(
                        &cutscene.music
                    );

                } else {

                    audio.stop_music();
                }
            }
        }

        GameState::Menu => {

            audio.play_music(
                &config.menu.music
            );
        }

        GameState::Playing => {

            audio.play_music(
                &config
                    .episode[0]
                    .maps[0]
                    .music
            );
        }

        GameState::GameOver => {}

        GameState::Exit => {}
    }

    *game_state =
        new_state;
}

fn find_map_title(
    config: &GameConfig,
    map_file: &str,
) -> String {

    for episode in &config.episode {

        for map in &episode.maps {

            if map.file == map_file {

                return map.title.clone();
            }
        }
    }

    "Unknown Map".to_string()
}

fn play_map_enter_audio(
    audio: &AudioManager,
    enter: &str,
) {

    if enter.trim().is_empty() {
        return;
    }

    audio.play_sound(
        enter
    );
}

pub struct App;

impl App {

    pub fn run() {

        println!("================================");
        println!("NWOTS Engine Starting");
        println!("================================");

        let config: GameConfig =
            toml::from_str(
                &fs::read_to_string(
                    "config/game.toml"
                )
                .expect(
                    "Failed to load config/game.toml"
                ),
            )
            .expect(
                "Failed to parse game.toml"
            );

        crate::authentication::authenticate_game(&config)
            .expect("NWOTs authentication failed");

        let font_bytes =
            fs::read(
                &config.menu.font
            )
            .unwrap();

        let menu_font =
            Font::from_bytes(
                font_bytes,
                fontdue::FontSettings::default(),
            )
            .unwrap();

        let menu_background =
            Texture::load(
                &config.menu.background
            );

        let map_complete_background =
            Texture::load(
                "assets/menu/map01_complete.png"
            );

        let textures =
            TextureRegistry::load(
                "config/textures.txt"
            );

        let mut sprite_registry =
            SpriteRegistry::new();

        sprite_registry
            .load_registry(
                "config/items.txt"
            );

        let mut weapon_registry =
            crate::weapons::
                WeaponRegistry::new();

        weapon_registry
            .load_registry(
                "config/weapons.txt"
            );

        let colt_weapon =
            weapon_registry
                .get("colt")
                .unwrap()
                .clone();

        let mut audio =
            AudioManager::new();

        let hud_texture =
            Texture::load(
                "assets/hud/default/hud.png"
            );

        let colt_icon =
            Texture::load(
                "assets/items/weapons/colt/icon.png"
            );

        let colt_idle =
            Texture::load(
                "assets/items/weapons/colt/idle_0.png"
            );

        let colt_fire_0 =
            Texture::load(
                "assets/items/weapons/colt/fire_0.png"
            );

        let colt_fire_1 =
            Texture::load(
                "assets/items/weapons/colt/fire_1.png"
            );

        let colt_fire_2 =
            Texture::load(
                "assets/items/weapons/colt/fire_2.png"
            );

        let colt_fire_3 =
            Texture::load(
                "assets/items/weapons/colt/fire_3.png"
            );

        let mut cutscene_player =

        if let Some(
            cutscene
        ) =
            &config.cutscene
        {

            if cutscene
                .path
                .trim()
                .is_empty()
            {

                None

            } else {

                Some(

                    crate::cutscene::
                        CutscenePlayer::new(
                            &cutscene.path,
                            cutscene.fps,
                        )
                )
            }

        } else {

            None
        };

        let mut map =
            load_map(
                &config
                    .episode[0]
                    .maps[0]
                    .file,
                &sprite_registry,
            );

        let mut skybox =

            if let Some(path)
                =
                &map.skybox_path
            {

                Some(
                    crate::render::Skybox::load(
                        path
                    )
                )

            } else {

                None
            };

        let mut player =
            Player::new(
                map.spawn,
                map.spawn_angle,
            );

        let mut transition =
            LevelTransition::new();

        let mut keys =
            HashSet::<KeyCode>::new();

        let mut game_state =

        if let Some(cutscene) =
            &config.cutscene
        {

            if cutscene
                .path
                .trim()
                .is_empty()
            {

                GameState::Menu

            } else {

                GameState::Cutscene
            }

        } else {

            GameState::Menu
        };

        if game_state == GameState::Cutscene {

            if let Some(
                cutscene
            ) =
                &config.cutscene
            {

                if !cutscene
                    .music
                    .trim()
                    .is_empty()
                {

                    audio.play_cutscene(
                        &cutscene.music
                    );
                }
            }
        }

        

        if game_state
            ==
            GameState::Menu
        {

                audio.play_music(
                    &config.menu.music
                );
            }

        let mut menu_index =
            0usize;
        
        let mut right_mouse =
            false;

        let mut death_timer =
            0.0f32;

        let mut item_spin_angle =
            0.0f32;

        // Reuse renderer scratch buffers across redraws.
        let mut render_workspace =
            crate::render::world::RenderWorkspace::new();

        let mut sprite_workspace =
            crate::sprites::SpriteRenderWorkspace::new();

        // Keep only the current cutscene frame decoded; do not retain every
        // frame in a long sequence in memory.
        let mut cutscene_texture: Option<(String, Texture)> = None;

        let mut use_pressed =
            false;

        let mut is_fullscreen = false;

        let event_loop =
            EventLoop::new()
                .unwrap();

        let window =
            Arc::new(
                WindowBuilder::new()
                    .with_title(
                        "NWOTS"
                    )
                    .with_inner_size(
                        LogicalSize::new(
                            WIDTH,
                            HEIGHT,
                        ),
                    )
                    .build(
                        &event_loop
                    )
                    .unwrap()
            );

        let surface_texture =
            SurfaceTexture::new(
                WIDTH,
                HEIGHT,
                window.clone(),
            );

        let mut pixels =
            Pixels::new(
                WIDTH,
                HEIGHT,
                surface_texture,
            )
            .unwrap();

event_loop
    .run(
        move |event, target| {

            match event {

                Event::DeviceEvent {

                    event:
                        DeviceEvent::MouseMotion {

                            delta,
                        },

                    ..
                } => {

                    if game_state
                        ==
                        GameState::Playing
                        &&
                        right_mouse
                    {

                        player.angle +=
                            delta.0 as f32
                                * MOUSE_SENSITIVITY_X;

                        player.pitch +=
                            -delta.1 as f32
                                * MOUSE_SENSITIVITY_Y;

                        player.pitch =
                            player.pitch.clamp(
                                -MAX_PITCH,
                                MAX_PITCH,
                            );
                    }
                }

                Event::WindowEvent {
                    event: WindowEvent::Resized(size),
                    ..
                } => {
                    if size.width > 0 && size.height > 0 {
                        pixels.resize_surface(size.width, size.height).unwrap();
                    }
                }

                Event::WindowEvent {

                    event:
                        WindowEvent::CloseRequested,

                    ..
                } => {

                    target.exit();
                }

                Event::WindowEvent {

                    event:
                        WindowEvent::MouseInput {

                            state,

                            button,

                            ..

                        },

                    ..

                } => {

                    if button
                        ==
                        MouseButton::Right
                    {

                        right_mouse =
                            state
                                ==
                                ElementState::Pressed;
                    }

                    if button
                        ==
                        MouseButton::Left
                        &&
                        state
                            ==
                            ElementState::Pressed
                    {

                        if game_state
                            ==
                            GameState::Playing
                        {

                            if player
                                .inventory
                                .equipped_weapon
                                .is_some()
                                &&
                                player
                                    .weapon_state
                                    ==
                                    crate::weapons::
                                        WeaponState::Idle
                            {

                                if player
                                    .stats
                                    .ammo
                                    > 0
                                {

                                    player.stats.ammo -=
                                        1;

                                    // HITS CAN

                                    let shoot_direction =
                                        Vec2::new(
                                            player.angle.cos(),
                                            player.angle.sin(),
                                        );

                                    // Find nearest solid wall.

                                    let mut wall_distance =
                                        f32::MAX;

                                    for sector in
                                        &map.sectors
                                    {

                                        for wall in
                                            &sector.walls
                                        {

                                            if !matches!(
                                                wall.wall_type,
                                                crate::world::WallType::Solid
                                            ) {
                                                continue;
                                            }

                                            if let Some(
                                                (distance, _)
                                            ) =
                                                raycast_wall(
                                                    player.position,
                                                    shoot_direction,
                                                    wall,
                                                )
                                            {

                                                if distance
                                                    <
                                                    wall_distance
                                                {

                                                    wall_distance =
                                                        distance;
                                                }
                                            }
                                        }
                                    }

                                    // Find nearest enemy.

                                    let mut closest_enemy =
                                        None;

                                    let mut closest_enemy_index =
                                        None;

                                    let mut closest_distance =
                                        f32::MAX;

                                    for (
                                        index,
                                        enemy
                                    ) in
                                        map.enemies
                                            .iter()
                                            .enumerate()
                                    {

                                        if enemy.health <=
                                            0.0
                                        {
                                            continue;
                                        }

                                        let definition =
                                            match sprite_registry
                                                .get(
                                                    &enemy.enemy_id
                                                )
                                            {

                                                Some(definition) =>
                                                    definition,

                                                None =>
                                                    continue,
                                            };

                                        if let Some(
                                            distance
                                        ) =
                                            crate::enemies::
                                                hitscan_enemy(
                                                    player.position,
                                                    shoot_direction,
                                                    enemy.position,
                                                    definition.radius,
                                                )
                                        {

                                            if distance
                                                <
                                                closest_distance
                                            {

                                                closest_distance =
                                                    distance;

                                                closest_enemy =
                                                    Some(distance);

                                                closest_enemy_index =
                                                    Some(index);
                                            }
                                        }
                                    }

                                    if let Some(
                                        enemy_distance
                                    ) =
                                        closest_enemy
                                    {

                                        if enemy_distance
                                            <
                                            wall_distance
                                        {

                                            if let Some(
                                                index
                                            ) =
                                                closest_enemy_index
                                            {

                                                let enemy =
                                                    &mut map.enemies[
                                                        index
                                                    ];

                                                if let Some(
                                                    definition
                                                ) =
                                                    sprite_registry
                                                        .get(
                                                            &enemy.enemy_id
                                                        )
                                                {

                                                    let actor_type =
                                                        definition
                                                            .actor_type
                                                            .clone();

                                                    let explosion_sound =
                                                        definition
                                                            .explosion_sound
                                                            .clone();

                                                    let died =
                                                        crate::enemies::
                                                            damage_enemy(
                                                                enemy,
                                                                25.0,
                                                                &actor_type,
                                                            );

                                                    if died {

                                                        if actor_type
                                                            ==
                                                            "explosive"
                                                        {

                                                            if let Some(
                                                                sound
                                                            ) =
                                                                explosion_sound
                                                            {

                                                                let sound_path =
                                                                    format!(
                                                                        "assets/enemies/{}/{}",
                                                                        enemy.enemy_id,
                                                                        sound
                                                                    );

                                                                audio.play_sound(
                                                                    &sound_path
                                                                );
                                                            }

                                                            println!(
                                                                "Explosive barrel triggered"
                                                            );

                                                        } else {

                                                            println!(
                                                                "Crawler killed"
                                                            );
                                                        }

                                                    } else {

                                                        println!(
                                                            "Enemy hit: health = {}",
                                                            enemy.health
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    player.weapon_state =
                                        crate::weapons::
                                            WeaponState::Firing;

                                    audio.play_sound(
                                        &colt_weapon.fire_sound
                                    );

                                    println!("Bang!");

                                } else {

                                    println!(
                                        "Click!"
                                    );
                                }
                            }
                        }

                    }
                }

                Event::WindowEvent {

                    event:
                        WindowEvent::KeyboardInput {

                            event,

                            ..
                        },

                    ..
                } => {

                    if let PhysicalKey::Code(
                        keycode
                    ) =
                        event.physical_key
                    {

                        match event.state {

                            ElementState::Pressed => {

                                if keycode == KeyCode::F11 && !event.repeat {
                                    if is_fullscreen {
                                        window.set_fullscreen(None);
                                        window.request_inner_size(LogicalSize::new(WIDTH, HEIGHT));
                                    } else {
                                        window.set_fullscreen(Some(
                                            Fullscreen::Borderless(window.current_monitor())
                                        ));
                                    }

                                    is_fullscreen = !is_fullscreen;
                                }

                                keys.insert(
                                    keycode
                                );

                                if game_state
                                    ==
                                    GameState::GameOver
                                {

                                    if keycode
                                        ==
                                        KeyCode::Space
                                    {

                                        println!(
                                            "Restarting game..."
                                        );

                                        // ================================================================
                                        // STOP AUDIO
                                        // ================================================================

                                        audio.stop_music();


                                        // ================================================================
                                        // RELOAD MAP 01
                                        // ================================================================

                                        map =
                                            load_map(
                                                &config
                                                    .episode[0]
                                                    .maps[0]
                                                    .file,
                                                &sprite_registry,
                                            );


                                        // ================================================================
                                        // RELOAD SKYBOX
                                        // ================================================================

                                        skybox =

                                            if let Some(path)
                                                =
                                                &map.skybox_path
                                            {

                                                Some(
                                                    crate::render::
                                                        Skybox::load(
                                                            path
                                                        )
                                                )

                                            } else {

                                                None
                                            };


                                        // ================================================================
                                        // RESET PLAYER
                                        // ================================================================

                                        player =
                                            Player::new(
                                                map.spawn,
                                                map.spawn_angle,
                                            );


                                        // ================================================================
                                        // RESET TRANSITION
                                        // ================================================================

                                        transition =
                                            LevelTransition::new();


                                        // ================================================================
                                        // RESET DEATH TIMER
                                        // ================================================================

                                        death_timer =
                                            0.0;


                                        // ================================================================
                                        // RESET MENU SELECTION
                                        // ================================================================

                                        menu_index =
                                            0;


                                        // ================================================================
                                        // RETURN TO MENU
                                        // ================================================================

                                        set_game_state(
                                            &mut game_state,
                                            GameState::Menu,
                                            &mut audio,
                                            &config,
                                        );
                                    }
                                }

                                if keycode
                                    ==
                                    KeyCode::KeyE
                                {

                                    use_pressed =
                                        true;
                                }

                                if game_state
                                    ==
                                    GameState::Cutscene
                                {

                                    if keycode
                                        ==
                                        KeyCode::Space
                                    {

                                        audio.stop_cutscene();

                                        set_game_state(
                                            &mut game_state,
                                            GameState::Menu,
                                            &mut audio,
                                            &config,
                                        );
                                    }
                                }

                                if game_state
                                    ==
                                    GameState::Menu
                                {

                                    match keycode {

                                        KeyCode::ArrowUp => {

                                            if menu_index > 0 {

                                                menu_index -= 1;

                                                audio.play_sound(
                                                    &config.menu.move_sound
                                                );
                                            }
                                        }

                                        KeyCode::ArrowDown => {

                                            if menu_index < 3 {

                                                menu_index += 1;

                                                audio.play_sound(
                                                    &config.menu.move_sound
                                                );
                                            }
                                        }

                                        KeyCode::Enter => {

                                            match menu_index {

                                                0 => {

                                                    println!(
                                                        "Starting game..."
                                                    );

                                                    set_game_state(
                                                        &mut game_state,
                                                        GameState::Playing,
                                                        &mut audio,
                                                        &config,
                                                    );

                                                    play_map_enter_audio(
                                                        &audio,
                                                        &config
                                                            .episode[0]
                                                            .maps[0]
                                                            .enter,
                                                    );
                                                }

                                                1 => {

                                                    println!(
                                                        "Save Game placeholder"
                                                    );
                                                }

                                                2 => {

                                                    println!(
                                                        "Load Game placeholder"
                                                    );
                                                }

                                                3 => {

                                                    game_state =
                                                        GameState::Exit;
                                                }

                                                _ => {}
                                            }
                                        }

                                        _ => {}
                                    }
                                }

                                else {

                                    match keycode {

                                        KeyCode::Escape => {

                                            set_game_state(
                                                &mut game_state,
                                                GameState::Menu,
                                                &mut audio,
                                                &config,
                                            );
                                        }

                                        _ => {}
                                    }
                                }
                            }

                            ElementState::Released => {

                                keys.remove(
                                    &keycode
                                );
                            }
                        }
                    }
                }

                Event::AboutToWait => {

                    if game_state
                        ==
                        GameState::Playing
                    {

                        item_spin_angle +=
                            config.spin.to_radians()
                                * (8.0 / 60.0);

                        while item_spin_angle
                            >= std::f32::consts::TAU
                        {
                            item_spin_angle -=
                                std::f32::consts::TAU;
                        }

                        if transition.active {

                            transition.timer -=
                                1.0 / 60.0;

                            if transition.timer <= 0.0 {

                                map =
                                    load_map(
                                        &transition.next_map,
                                        &sprite_registry,
                                    );

                                let enter_audio =
                                    config
                                        .episode
                                        .iter()
                                        .flat_map(
                                            |episode|
                                                episode.maps.iter()
                                        )
                                        .find(
                                            |map_config|
                                                map_config.file
                                                    ==
                                                transition.next_map
                                        )
                                        .map(
                                            |map_config|
                                                map_config.enter.clone()
                                        )
                                        .unwrap_or_default();

                                play_map_enter_audio(
                                    &audio,
                                    &enter_audio,
                                );

                                skybox =

                                    if let Some(path)
                                        =
                                        &map.skybox_path
                                    {

                                        Some(
                                            crate::render::Skybox::load(
                                                path
                                            )
                                        )

                                    } else {

                                        None
                                    };

                                player.position =
                                    map.spawn;

                                player.angle =
                                    map.spawn_angle;

                                transition.active =
                                    false;
                            }
                        }

                        // Keep player clearance at half the crawler's
                        // collision radius (2x the crawler's sprite radius).
                        let player_collision_radius =
                            map.enemies
                                .iter()
                                .find(|enemy|
                                    enemy.enemy_id
                                        .to_ascii_lowercase()
                                        .contains("crawler")
                                )
                                .and_then(|enemy|
                                    sprite_registry.get(&enemy.enemy_id)
                                )
                                .map(|definition|
                                    definition.radius * 2.0
                                )
                                .unwrap_or(16.0);

                        update_player(
                            &mut player,
                            &keys,
                            &map,
                            player_collision_radius,
                        );

                        map.enemies.retain(
                            |enemy| {
                                enemy.animation != "destroyed"
                            }
                        );

                        for enemy in &mut map.enemies {

                            let definition =
                                match sprite_registry
                                    .get(&enemy.enemy_id)
                                {

                                    Some(definition) =>
                                        definition,

                                    None =>
                                        continue,
                                };

                            // Keep the general enemy clearance at 2x, and
                            // give the crawler another 2x increase (4x total).
                            let radius =
                                if enemy.enemy_id
                                    .to_ascii_lowercase()
                                    .contains("crawler")
                                {
                                    definition.radius * 4.0
                                } else {
                                    definition.radius * 2.0
                                };

                            let speed =
                                definition.speed;

                            let attack_radius =
                                definition.attack_radius;

                            let damage =
                                definition.damage;

                            let run_frame_duration =
                                definition
                                    .animations
                                    .get("run")
                                    .map(|animation|
                                        animation.frame_duration
                                    )
                                    .unwrap_or(0.20);

                            let attack_frame_duration =
                                definition
                                    .animations
                                    .get("attack1")
                                    .map(|animation|
                                        animation.frame_duration
                                    )
                                    .unwrap_or(0.10);

                            let shot_frame_duration =
                                definition
                                    .animations
                                    .get("shot")
                                    .map(|animation|
                                        animation.frame_duration
                                    )
                                    .unwrap_or(0.15);

                            let dying_frame_duration =
                                definition
                                    .animations
                                    .get("dying")
                                    .map(|animation|
                                        animation.frame_duration
                                    )
                                    .unwrap_or(0.15);

                            let exploding_frame_duration =
                                definition
                                    .animations
                                    .get("exploding")
                                    .map(|animation|
                                        animation.frame_duration
                                    )
                                    .unwrap_or(0.12);

                        let attack_damage =
                            crate::enemies::update_enemy(
                                enemy,
                                1.0 / 60.0,
                                player.position,
                                &map.sectors,
                                radius,
                                speed,
                                attack_radius,
                                damage,
                                run_frame_duration,
                                shot_frame_duration,
                                attack_frame_duration,
                                dying_frame_duration,
                                exploding_frame_duration,
                            );

                            if let Some(
                                damage
                            ) =
                                attack_damage
                            {

                                player.stats.health -=
                                    damage;

                                println!(
                                    "Crawler attacked! Player health = {}",
                                    player.stats.health
                                );

                                if player.stats.health <= 0 {

                                    player.stats.health =
                                        0;

                                    println!(
                                        "Player died."
                                    );

                                    death_timer =
                                        0.0;

                                    audio.stop_music();

                                    audio.play_sound(
                                        "assets/music/player/death.mp3"
                                    );

                                    game_state =
                                        GameState::GameOver;

                                    break;
                                }
                            }
                        }

                        pickup_items(
                            &mut player,
                            &mut map,
                            &weapon_registry,
                            &mut audio,
                        );

                        for exit in
                            &map.exits
                        {

                            let distance =

                                player.position
                                    .distance(
                                        exit.position
                                    );

                            if distance
                                <=
                                exit.radius
                                &&
                                use_pressed
                            {

                                transition.active =
                                    true;

                                transition.timer =
                                    2.0;

                                transition.next_map =
                                    exit.target_map.clone();

                                transition.title =
                                    find_map_title(
                                        &config,
                                        &exit.target_map,
                                    );

                                break;
                            }
                        }

                        if keys.contains(
                            &KeyCode::ArrowLeft
                        ) {

                            player.angle -=
                                0.05;
                        }

                        if keys.contains(
                            &KeyCode::ArrowRight
                        ) {

                            player.angle +=
                                0.05;
                        }

                        match player.weapon_state {

                            crate::weapons::
                                WeaponState::Idle => {}

                            crate::weapons::
                                WeaponState::Firing => {

                                //println!("Entering Cooldown");

                                player.weapon_frame = 0;

                                player.weapon_anim_timer =
                                    colt_weapon
                                        .fire_rate
                                        /
                                        colt_weapon
                                            .fire_frames
                                            as f32;

                                player.weapon_timer =
                                    colt_weapon
                                        .fire_rate;

                                player.weapon_state =
                                    crate::weapons::
                                        WeaponState::Cooldown;
                            }

                            crate::weapons::
                                WeaponState::Cooldown => {

                               // println!(
                               //     "Cooldown: {}",
                               //     player.weapon_timer
                               // );

                                player.weapon_timer -=
                                    1.0 / 60.0;

                                player.weapon_anim_timer -=
                                    1.0 / 60.0;

                                if player
                                    .weapon_anim_timer
                                    <= 0.0
                                {

                                    player.weapon_anim_timer =
                                        colt_weapon
                                            .fire_rate
                                            /
                                            colt_weapon
                                                .fire_frames
                                                as f32;

                                    if player.weapon_frame + 1
                                        <
                                        colt_weapon
                                            .fire_frames
                                    {

                                        player.weapon_frame += 1;
                                    }
                                }

                                if player
                                    .weapon_timer
                                    <= 0.0
                                {

                                //    println!("Ready");

                                    player.weapon_state =
                                        crate::weapons::
                                            WeaponState::Idle;

                                    player.weapon_frame =
                                        0;
                                }
                            }
                        }
                                        }

                    if game_state
                        ==
                        GameState::GameOver
                    {

                        death_timer +=
                            1.0 / 60.0;

                        player.pitch =
                            (player.pitch + 0.015).min(MAX_PITCH);
                    }

                    use_pressed =
                        false;

                    window
                        .request_redraw();
                }

                Event::WindowEvent {

                    event:
                        WindowEvent::RedrawRequested,

                    ..
                } => {

                    let frame =
                        pixels.frame_mut();

                    match game_state {

                            GameState::Cutscene => {

                                frame.fill(0);

                                if let Some(
                                    cutscene
                                ) =
                                    &mut cutscene_player
                                {

                                    cutscene.update();

                                    if cutscene.finished()
                                    {

                                        audio.stop_cutscene();

                                        set_game_state(
                                            &mut game_state,
                                            GameState::Menu,
                                            &mut audio,
                                            &config,
                                        );
                                    }

                                    else if let Some(
                                        path
                                    ) =
                                        cutscene.current_path()
                                    {

                                        let texture_key =
                                            path.to_string_lossy().into_owned();

                                        if cutscene_texture
                                            .as_ref()
                                            .map(|(cached_path, _)| cached_path.as_str())
                                            != Some(texture_key.as_str())
                                        {
                                            cutscene_texture = Some((
                                                texture_key.clone(),
                                                Texture::load(path.to_str().unwrap()),
                                            ));
                                        }

                                        let texture =
                                            &cutscene_texture.as_ref().unwrap().1;

                                        let copy_len =
                                            frame.len()
                                                .min(
                                                    texture
                                                        .data
                                                        .len()
                                                );

                                        frame[..copy_len]
                                            .copy_from_slice(
                                                &texture.data[
                                                    ..copy_len
                                                ]
                                            );
                                    }
                                }
                            }

                            GameState::Menu => {

                            render_menu(
                                frame,
                                &menu_background,
                                &menu_font,
                                &config,
                                menu_index,
                            );
                        }

                        GameState::Playing => {

                            if transition.active {

                                let copy_len =
                                    frame.len()
                                        .min(
                                            map_complete_background
                                                .data
                                                .len()
                                        );

                                frame[..copy_len]
                                    .copy_from_slice(
                                        &map_complete_background
                                            .data[..copy_len]
                                    );

                                draw_text(
                                    frame,
                                    &menu_font,
                                    "Entering",
                                    220,
                                    180,
                                    32.0,
                                    [255,255,255],
                                );

                                draw_text(
                                    frame,
                                    &menu_font,
                                    &transition
                                        .title
                                        .to_uppercase(),
                                    180,
                                    240,
                                    48.0,
                                    [255,255,0],
                                );
                            }

                            else {

                                let zbuffer =
                                render_world(
                                    frame,
                                    &player,
                                    &map,
                                    &textures.textures,
                                    skybox.as_ref(),
                                    &mut render_workspace,
                                );

                                render_sprites(
                                    frame,
                                    &player,
                                    &map,
                                    &sprite_registry,
                                    &zbuffer,
                                    item_spin_angle,
                                    &mut sprite_workspace,
                                );

                                for exit in &map.exits {

                                    let distance =
                                        player.position
                                            .distance(
                                                exit.position
                                            );

                                    if distance
                                        <=
                                        exit.radius
                                        &&
                                        !exit.prompt.is_empty()
                                    {

                                        let prompt_width: f32 = exit
                                            .prompt
                                            .chars()
                                            .map(|character| {
                                                menu_font
                                                    .metrics(character, 20.0)
                                                    .advance_width
                                            })
                                            .sum();

                                        let prompt_x =
                                            ((WIDTH as f32 - prompt_width) / 2.0) as i32;

                                        draw_text(
                                            frame,
                                            &menu_font,
                                            &exit.prompt,
                                            prompt_x,
                                            HEIGHT as i32 - 80,
                                            20.0,
                                            [255, 255, 0],
                                        );
                                    }
                                }

                                if player
                                    .inventory
                                    .equipped_weapon
                                    .is_some()
                                {

                                    let current_viewmodel =

                                        match player.weapon_state {

                                            crate::weapons::
                                                WeaponState::Idle => {

                                                &colt_idle
                                            }

                                            crate::weapons::
                                                WeaponState::Firing
                                            |
                                            crate::weapons::
                                                WeaponState::Cooldown => {

                                                match player.weapon_frame {

                                                    0 => &colt_fire_0,
                                                    1 => &colt_fire_1,
                                                    2 => &colt_fire_2,
                                                    _ => &colt_fire_3,
                                                }
                                            }
                                        };

                                    render_viewmodel(
                                        frame,
                                        current_viewmodel,
                                        235,
                                        290,
                                        0.7,
                                    );
                                }

                                render_hud(
                                    frame,
                                    &hud_texture,
                                    &colt_icon,
                                    &player,
                                    &menu_font,
                                );
                            }
                        }

                       GameState::GameOver => {

                            let zbuffer =
                                render_world(
                                    frame,
                                    &player,
                                    &map,
                                    &textures.textures,
                                    skybox.as_ref(),
                                    &mut render_workspace,
                                );

                            render_sprites(
                                frame,
                                &player,
                                &map,
                                &sprite_registry,
                                &zbuffer,
                                item_spin_angle,
                                    &mut sprite_workspace,
                            );

                            if player
                                .inventory
                                .equipped_weapon
                                .is_some()
                            {

                                let current_viewmodel =
                                    match player.weapon_state {

                                        crate::weapons::
                                            WeaponState::Idle => {
                                            &colt_idle
                                        }

                                        crate::weapons::
                                            WeaponState::Firing
                                        |
                                        crate::weapons::
                                            WeaponState::Cooldown => {

                                            match player.weapon_frame {

                                                0 => &colt_fire_0,

                                                1 => &colt_fire_1,

                                                2 => &colt_fire_2,

                                                _ => &colt_fire_3,
                                            }
                                        }
                                    };

                                render_viewmodel(
                                    frame,
                                    current_viewmodel,
                                    235,
                                    290,
                                    0.7,
                                );
                            }

                            render_hud(
                                frame,
                                &hud_texture,
                                &colt_icon,
                                &player,
                                &menu_font,
                            );

                            draw_text(
                                frame,
                                &menu_font,
                                "GAME OVER",
                                220,
                                210,
                                32.0,
                                [255, 255, 255],
                            );
                        }

                        GameState::Exit => {

                            target.exit();
                        }
                    }

                    pixels
                        .render()
                        .unwrap();
                }

                _ => {}
            }
        }
    )
    .unwrap();
    }
}