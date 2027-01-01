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
// A piece of a plant, seen from its root, bent by a wind. It keeps its length. See `bowed` in world/ground.rs.
fn bowed(p: vec3f, wind: vec2f, lean: f32) -> vec3f {
    let force = length(wind);
    if force < 1e-5 { return p; }
    let way = wind/force;
    let along = dot(p.xz, way);
    let long = length(vec2f(along, p.y));
    if long < 1e-4 { return p; }
    let share = min(0.55 + 0.45*lean/long, 1.);
    let old = atan2(along, p.y);
    // Most of it turns as a whole, or broad leaves grow thin.
    let new_ = min(old + (1.35 - 0.45*old)*share*(1. - exp(-1.7*force)), max(1.48, old));
    let out = way*(long*sin(new_) - along);
    return p + vec3f(out.x, long*cos(new_) - p.y, out.y);
}
// How much frost lies on a plant, 0 to 1. The same as `iced` in spells/frost.rs.
fn iced(root: vec2f) -> f32 {
    var most = 0.;
    for (var i = 0; i < 16; i++) {
        let f = scene.frost[i];
        if f.w <= 0. { break; }
        let odd = fract(sin(dot(root, vec2f(12.99, 78.23)))*437.5);
        most = max(most, f.w*smoothstep(0., 0.45, f.z*(0.90 + 0.10*odd) - distance(root, f.xy))*(0.55 + 0.45*odd));
    }
    return most;
}
@vertex
fn vertex(@builtin(instance_index) instance: u32, @location(0) at: vec3f, @location(1) c: vec4f,
          @location(2) ink: vec4f, @location(3) bend: vec4f) -> Surface {
    var p = at;
    var tone = c;
    if bend.y > 1e5 {
        // A plant: `bend` holds its root. Whoever walks through pushes it aside.
        let root = bend.xz;
        var shift = vec2f(sin(scene.row[3].x*1.7 + root.x + root.y*1.7)*0.10, 0.);
        var low = 1.;
        var wind = vec2f(0.);
        if bend.w > 0. {
            wind = blown(root)*bend.w;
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
        let ice = iced(root)*(0.35 + 0.65*bend.w);
        if ice > 0. {
            // Rime covers the blade from its tip down and weighs it down a little.
            tone = vec4f(mix(c.rgb, vec3f(0.56, 0.62, 0.50), ice*(0.10 + 0.72*saturate((at.y - rise)*2.6))), c.a);
            if p.y > rise { p.y = rise + (p.y - rise)*(1. - 0.13*ice); }
        }
        if any(wind != vec2f(0.)) {
            let foot = vec3f(root.x + ink.y, rise, root.y + ink.w);
            p = foot + bowed(p - foot, wind, ink.x);
        }
    } else {
        // The place of a piece is not a place but its sway: east, gust, south.
        let sway = get_world_from_local(instance)[3].xyz;
        p += vec3f(sway.x, 0., sway.z)*bend.w + bend.xyz*sway.y;
    }
    let v = vec4f(p, 1.);
    let clip = vec4f(dot(scene.row[0], v), dot(scene.row[1], v), dot(scene.row[2], v), 1.);
    return landscape_vertex(clip, p, tone, ink);
}

