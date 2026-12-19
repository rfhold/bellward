#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Lens {
    projection: vec4<f32>,
    grading: vec4<f32>,
}

@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var image_filter: sampler;
@group(0) @binding(2) var depth: texture_depth_multisampled_2d;
@group(0) @binding(3) var<uniform> lens: Lens;

fn z_at(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth));
    let z = textureLoad(depth, clamp(p, vec2(0), size - vec2(1)), 0);
    return z * lens.projection.y - lens.projection.z;
}

// Use the flatter side of each derivative to keep silhouettes out of the normal.
fn slope(p: vec2<i32>, delta: vec2<i32>, z: f32) -> f32 {
    let a = z - z_at(p - delta);
    let b = z_at(p + delta) - z;
    return select(b, a, abs(a) < abs(b));
}

fn ambient_shadow(p: vec2<i32>, z: f32, metre: f32) -> f32 {
    let n = normalize(vec3(-slope(p, vec2(1, 0), z), -slope(p, vec2(0, 1), z), metre));
    let radius = clamp(lens.projection.x * 0.053, 0.24, 1.1);
    let seed = fract(52.982 * fract(dot(vec2<f32>(p), vec2(0.06711, 0.005837))));
    var dir = vec2(cos(seed * 6.283), sin(seed * 6.283));
    var occ = 0.0;
    for (var i = 0; i < 20; i++) {
        let t = (f32(i) + 0.5) * 0.05;
        let delta = vec2<i32>(round(dir * (1.25 + t * t * 0.91 * radius / metre)));
        let d = vec3(vec2<f32>(delta) * metre, z_at(p + delta) - z);
        let facing = (dot(d, n) - metre * 0.21) * inverseSqrt(max(0.000001, dot(d, d)));
        let range = max(0.0, 1.0 - dot(d, d) / (radius * radius));
        occ += max(0.0, facing - 0.055) * range;
        dir = vec2(-0.73737 * dir.x - 0.67549 * dir.y, 0.67549 * dir.x - 0.73737 * dir.y);
    }
    return min(0.65, occ * 0.156);
}

fn colour(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(frame, image_filter, uv, 0.0).rgb;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let pixel = 1.0 / vec2<f32>(textureDimensions(frame));
    let metre = lens.projection.x * pixel.y;
    let z = z_at(p);
    let ao = ambient_shadow(p, z, metre);
    let uv = in.uv;
    let center = uv - 0.5;
    let edge = dot(center, center);
    var c = colour(uv);
    let blur = lens.projection.w * smoothstep(0.85, 4.6, abs(z));
    if blur > 0.02 {
        var sum = c;
        var weight = 1.0;
        for (var i = 0; i < 16; i++) {
            let phi = f32(i) * 2.39996;
            let delta = vec2(cos(phi), sin(phi)) * sqrt(f32(i) + 0.5) * 1.7 * blur;
            let w = smoothstep(0.52, 1.25, abs(z_at(p + vec2<i32>(round(delta)))));
            sum += colour(uv + delta * pixel) * w;
            weight += w;
        }
        c = sum / weight;
    }
    let kick = lens.grading.x * smoothstep(0.015, 0.38, edge);
    if kick > 0.001 {
        let delta = center * kick * 0.009;
        let streak = colour(uv + delta) + colour(uv + delta * 2.0) + colour(uv + delta * 3.0);
        c = mix(c, streak / 3.0, kick * 0.53);
    }
    let light = dot(c, vec3(0.2126, 0.7152, 0.0722));
    let shade = (1.0 - smoothstep(0.65, 2.0, light)) * ao * (1.0 - 0.8 * blur);
    c *= vec3(1.0) - vec3(1.0, 0.96, 0.91) * shade;
    c = mix(vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), c, 1.085);
    c = max(c, vec3(0.0));
    c = c * pow(clamp(c * 2.5, vec3(0.001), vec3(1.85)), vec3(0.073));
    c *= mix(vec3(0.86, 0.94, 1.09), vec3(1.055, 1.022, 0.968), smoothstep(0.045, 0.48, light));
    let haze = lens.grading.zw;
    let mist = smoothstep(3.5, 19.0, -z) * (0.11 + lens.grading.y * 0.19 + dot(haze, vec2(0.16, 0.11)));
    let mist_colour = mix(mix(vec3(0.35, 0.444, 0.61), vec3(0.11, 0.205, 0.32), haze.x), vec3(0.73, 0.32, 0.21), haze.y);
    c = mix(c, mist_colour, mist);
    c *= 1.0 - smoothstep(0.047, 0.53, edge) * 0.31;
    return vec4(c, 1.0);
}
