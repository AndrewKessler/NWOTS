use glam::Vec2;

use crate::world::{
    Map,
    WallType,
};

/// Resolve the desired player position against solid walls. The correction
/// is applied along the wall-contact normal, preserving the tangential
/// component of movement so the player naturally slides along walls.
/// Repeated passes resolve two-wall corners.
pub fn move_with_wall_sliding(
    start: Vec2,
    displacement: Vec2,
    map: &Map,
    collision_radius: f32,
) -> Vec2 {

    let mut candidate = start + displacement;

    // Re-project the candidate out of overlapping wall clearance zones.
    // Multiple passes allow two intersecting walls to constrain a corner.
    for _ in 0..4 {
        let mut corrected = false;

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
                    // If exactly on the wall line, push away from it using
                    // a stable perpendicular direction.
                    let perpendicular =
                        Vec2::new(-wall_segment.y, wall_segment.x).normalize();
                    let movement_direction = displacement;
                    if movement_direction.dot(perpendicular) > 0.0 {
                        -perpendicular
                    } else {
                        perpendicular
                    }
                };

                // Correct only the component normal to the wall. The
                // candidate's tangential position is preserved (sliding).
                candidate += normal * (collision_radius - distance);
                corrected = true;
            }
        }

        if !corrected {
            break;
        }
    }

    candidate
}
