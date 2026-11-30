use glam::Vec2;

use crate::world::{
    Map,
    WallType,
};

/// Move the player while resolving wall contact by removing only the
/// component of movement directed into the wall. The remaining component
/// therefore slides along the wall. Repeated passes handle corners.
pub fn move_with_wall_sliding(
    start: Vec2,
    displacement: Vec2,
    map: &Map,
    collision_radius: f32,
) -> Vec2 {

    let mut position = start;
    let mut remaining = displacement;

    // A few passes allow the movement to slide along one wall and then
    // resolve a second wall at a corner without locking all movement.
    for _ in 0..4 {

        if remaining.length_squared() <= 0.000001 {
            break;
        }

        let mut candidate = position + remaining;
        let mut collided = false;

        for sector in &map.sectors {
            for wall in &sector.walls {
                if !matches!(wall.wall_type, WallType::Solid) {
                    continue;
                }

                let wall_segment = wall.end - wall.start;
                let segment_length_squared = wall_segment.length_squared();

                if segment_length_squared <= 0.000001 {
                    continue;
                }

                let projection = ((candidate - wall.start).dot(wall_segment)
                    / segment_length_squared)
                    .clamp(0.0, 1.0);

                let closest = wall.start + wall_segment * projection;
                let offset = candidate - closest;
                let distance = offset.length();

                if distance >= collision_radius {
                    continue;
                }

                let normal = if distance > 0.0001 {
                    offset / distance
                } else {
                    // If exactly on the wall line, choose the side opposing
                    // this movement so the player is pushed out consistently.
                    let perpendicular =
                        Vec2::new(-wall_segment.y, wall_segment.x).normalize();
                    if remaining.dot(perpendicular) > 0.0 {
                        -perpendicular
                    } else {
                        perpendicular
                    }
                };

                // Keep the player outside the collision radius.
                candidate += normal * (collision_radius - distance);

                // Remove only movement directed into the wall. Tangential
                // movement is retained, producing natural wall sliding.
                let into_wall = remaining.dot(normal);
                if into_wall < 0.0 {
                    remaining -= normal * into_wall;
                }

                collided = true;
            }
        }

        position = candidate;

        if !collided {
            break;
        }
    }

    position
}
