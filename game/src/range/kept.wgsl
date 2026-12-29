// The wind of spells at a root, between the four nodes round it. See `Air` in world/kept.rs.
fn blown(root: vec2f) -> vec2f {
    if scene.air.w < 0.5 { return vec2f(0.); }
    let q = (root - scene.air.xy)/scene.air.z;
    if any(q < vec2f(0.)) || any(q >= vec2f(127.)) { return vec2f(0.); }
    let cell = vec2u(q);
    let m = fract(q);
    let i = cell.y*128u + cell.x;
    return mix(mix(scene.wind[i], scene.wind[i + 1u], m.x), mix(scene.wind[i + 128u], scene.wind[i + 129u], m.x), m.y);
}
@vertex
fn vertex(@builtin(instance_index) instance: u32, @location(0) at: vec3f, @location(1) c: vec4f,
          @location(2) ink: vec4f, @location(3) bend: vec4f) -> Surface {
    var p = at;
    if bend.y > 1e5 {
        // A plant: `bend` holds its root. Whoever walks through pushes it aside.
        let root = bend.xz;
        var shift = vec2f(sin(scene.row[3].x*1.7 + root.x + root.y*1.7)*0.10, 0.);
        var low = 1.;
        if bend.w > 0. {
            let wind = blown(root);
            shift += wind*1.5;
            low = 1. - 0.6*min(length(wind), 1.);
            for (var i = 0; i < 8; i++) {
                let person = scene.people[i];
                if person.w < 0.5 { break; }
                let off = root - person.xz;
                let far = length(off);
                let push = 1. - far/0.62;
                if push > 0. {
                    shift += select(vec2f(1.,0.), off/max(far,1e-6), far > 1e-6)*push*0.95;
                    low *= 1. - 0.45*push;
                }
            }
        }
        p.x += shift.x*ink.x;
        p.z += shift.y*ink.x;
        let rise = bend.y - 131072.;
        if p.y > rise { p.y = rise + (p.y - rise)*low; }
    } else {
        // The place of a piece is not a place but its sway: east, gust, south.
        let sway = get_world_from_local(instance)[3].xyz;
        p += vec3f(sway.x, 0., sway.z)*bend.w + bend.xyz*sway.y;
    }
    let v = vec4f(p, 1.);
    let clip = vec4f(dot(scene.row[0], v), dot(scene.row[1], v), dot(scene.row[2], v), 1.);
    return landscape_vertex(clip, p, c, ink);
}

