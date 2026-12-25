//! Faces of different color that lie over each other in one plane flicker, unless something always
//! puts the same one in front.
use bellward_effects::build::{RANKS, TOWN, shape::shared};
use glam::{Quat, Vec3, Vec3Swizzles, vec2, vec3};
use std::collections::HashMap;

#[test]
fn no_two_faces_fight_for_the_front() {
    let mut faults = vec![];
    for place in TOWN.iter() {
        type Face = (usize, [Vec3; 3], [u8; 4]);
        let mut planes: HashMap<[i32; 4], Vec<Face>> = HashMap::new();
        for (i, part) in place.house.parts.iter().enumerate() {
            let mesh = part.recipe.mesh();
            let at = place.site.to_world(part.at.xz());
            let turn = Quat::from_rotation_y(place.site.turn.to_radians() + part.turn);
            for t in mesh.indices.as_chunks::<3>().0 {
                let corners = t.map(|k| &mesh.corners[k as usize]);
                let points =
                    corners.map(|c| vec3(at.x, part.at.y, at.y) + turn * Vec3::from(c.position));
                let n = (points[1] - points[0]).cross(points[2] - points[0]);
                // What looks down is never seen.
                if n.length() < 2e-3 || n.normalize().y < -0.5 {
                    continue;
                }
                let n = n.normalize();
                let key = (n * 200.).round().as_ivec3();
                let far = (n.dot(points[0]) / 0.004).round() as i32;
                let plane = planes.entry([key.x, key.y, key.z, far]).or_default();
                plane.push((i, points, corners[0].color));
            }
        }
        for faces in planes.values() {
            for (k, a) in faces.iter().enumerate() {
                let n = (a.1[1] - a.1[0]).cross(a.1[2] - a.1[0]).normalize();
                let u = (a.1[1] - a.1[0]).normalize();
                let v = n.cross(u);
                let flat = |p: Vec3| vec2((p - a.1[0]).dot(u), (p - a.1[0]).dot(v));
                for b in &faces[k + 1..] {
                    if a.0 % RANKS == b.0 % RANKS
                        && a.2[..3] != b.2[..3]
                        && n.dot(b.1[0] - a.1[0]).abs() < 2e-4
                        && shared(a.1.map(flat), b.1.map(flat)) > 4e-3
                    {
                        faults.push(format!("{} parts {} and {}", place.label, a.0, b.0));
                    }
                }
            }
        }
    }
    faults.dedup();
    assert!(faults.is_empty(), "{faults:#?}");
}
