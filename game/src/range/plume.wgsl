// Burning gas, smoke, sparks and hot air. See plumes.rs and src/plume.rs.
struct Piece {
    at: vec3f, deep: f32,
    x: vec3f, show: f32,
    y: vec3f, age: f32,
    heat: f32, cover: f32, worn: f32, seed: f32,
    tint: vec3f, lit: f32,
    hollow: vec3f, open: f32,
}
@group(0) @binding(0) var<storage, read> rows: array<vec4f>;
@group(0) @binding(1) var<storage, read> pieces: array<Piece>;
@group(0) @binding(2) var sheets: texture_2d_array<f32>;
@group(0) @binding(3) var soft: sampler;
@group(0) @binding(4) var solid: texture_depth_multisampled_2d;

// The world's depth counts 50 m from 0 to 1, and more is nearer.
const METRE: f32 = 0.02;
const SIDE: f32 = 8.;
// Rows of the frame. After them come the people inside a blast.
const ROWS: u32 = 44u;

struct Card {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) id: u32,
    @location(2) world: vec3f,
}
@vertex
fn vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Card {
    let p = pieces[id];
    let corner = vec2f(f32((0x32u >> i) & 1u), f32((0x2cu >> i) & 1u)) * 2. - 1.;
    if p.show > 11.5 && p.show < 13.5 {
        // A card in the plane of the picture, wide enough for the glow.
        let side = normalize(rows[0].xyz);
        let up = normalize(rows[1].xyz);
        let half = vec2f(dot(side, p.x), dot(up, p.x));
        let way = normalize(half + vec2f(0.00001, 0.));
        let more = glow_end(p);
        let q = way * corner.x * (length(half) + more) + vec2f(-way.y, way.x) * corner.y * more;
        let at = p.at + side * q.x + up * q.y;
        let v = vec4f(at, 1.);
        return Card(vec4f(dot(rows[0], v), dot(rows[1], v), 0.5, 1.), q, id, at);
    }
    var at = p.at + p.x * corner.x + p.y * corner.y;
    if p.show > 4.5 && p.show < 5.5 && corner.x > 0. {
        // The far side of a piece of beam leans its own way, `hollow` is its upper end.
        at = select(2. * (p.at + p.x) - p.hollow, p.hollow, corner.y > 0.);
    }
    if p.show > 19.5 && p.show < 20.5 { at += p.hollow * (corner.x * corner.y); }
    let v = vec4f(at, 1.);
    // Nothing is clipped by depth; the fragment compares it.
    return Card(vec4f(dot(rows[0], v), dot(rows[1], v), 0.5, 1.), corner, id, at);
}

fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.103, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3. - 2. * f);
    return mix(mix(hash(i), hash(i + vec2f(1., 0.)), u.x), mix(hash(i + vec2f(0., 1.)), hash(i + 1.), u.x), u.y);
}

// How much of a piece is seen before solid things. It ends softly where it meets them.
fn clear_of(clip: vec4f, world: vec3f, bulge: f32, edge: f32) -> f32 {
    let wall = textureLoad(solid, vec2i(clip.xy), 0);
    let here = dot(rows[2], vec4f(world, 1.)) + bulge * METRE;
    return smoothstep(0., 1., (here - wall) / (max(edge, 0.02) * METRE));
}

// Glow of soot by its temperature: black, deep red, orange, amber, white.
// Only the last two pass the bloom threshold, so the body keeps its color and the core shines.
fn furnace(t: f32) -> vec3f {
    var c = mix(vec3f(0.), vec3f(0.055, 0.005, 0.001), smoothstep(0.05, 0.22, t));
    c = mix(c, vec3f(0.27, 0.022, 0.003), smoothstep(0.18, 0.42, t));
    c = mix(c, vec3f(0.70, 0.105, 0.008), smoothstep(0.36, 0.68, t));
    c = mix(c, vec3f(0.98, 0.27, 0.022), smoothstep(0.62, 0.95, t));
    // Green stays well below red until blue follows, or the fire turns lemon.
    c = mix(c, vec3f(1.15, 0.50, 0.10), smoothstep(0.92, 1.25, t));
    return mix(c, vec3f(1.9, 1.35, 0.85), smoothstep(1.25, 1.75, t));
}

fn cell(uv: vec2f, frame: f32, layer: i32, dx: vec2f, dy: vec2f) -> vec4f {
    let at = vec2f(frame % SIDE, floor(frame / SIDE));
    // Half a texel of the smallest copy stays free at the border.
    let q = (at + clamp(uv, vec2f(0.04), vec2f(0.96))) / SIDE;
    return textureSampleGrad(sheets, soft, q, layer, dx / SIDE, dy / SIDE);
}

// Glow of arcane plasma by its temperature: indigo, violet, magenta, hot pink, white.
fn ember_of(t: f32) -> vec3f {
    var c = mix(vec3f(0.), vec3f(0.022, 0.004, 0.080), smoothstep(0.04, 0.20, t));
    c = mix(c, vec3f(0.135, 0.008, 0.34), smoothstep(0.16, 0.40, t));
    c = mix(c, vec3f(0.56, 0.012, 0.43), smoothstep(0.34, 0.66, t));
    c = mix(c, vec3f(0.98, 0.055, 0.44), smoothstep(0.62, 0.95, t));
    c = mix(c, vec3f(1.2, 0.34, 0.76), smoothstep(0.92, 1.25, t));
    return mix(c, vec3f(1.9, 1.35, 1.8), smoothstep(1.25, 1.7, t));
}
// How far a filament has jumped aside at `x`, with sharp bends.
// The dense inside of a jet. It runs far ahead of the gas round it, so what it shows is drawn out
// over the way it covers while a picture is taken.
const CORE: f32 = 46.;
fn core_of(d: f32, uv: vec2f, sway: f32, p: Piece, len: f32, root: f32, stopped: f32, dx: vec2f, dy: vec2f) -> vec4f {
    let time = rows[3].x;
    let half = p.tint.x;
    let key = p.age * 57. + 31.;
    let run = (d - CORE * time) / half;
    // Clumps of uneven length and strength.
    let clump = 0.62 * noise(vec2f(run * 0.30, key)) + 0.38 * noise(vec2f(run * 0.50 + 3., key + 5.));
    let dense = smoothstep(0.25, 0.66, clump);
    let drift = ((noise(vec2f(run * 0.24, key + 11.)) - 0.5) * 0.40 + (noise(vec2f(run * 0.75, key + 17.)) - 0.5) * 0.20)
        * smoothstep(0., 3. * half, d);
    let left = len - d;
    var wide = mix(0.40, 0.74, dense) * mix(1., mix(0.62, 1., smoothstep(0., 2. * half, d)), root);
    wide *= 1. + 0.7 * stopped * smoothstep(0.7 * half, 0., left);
    // Folds, long along the flow and narrow across it. Bent by each other, they are never stripes.
    let own = uv.y - 0.75 * sway - drift;
    let ripple = noise(vec2f(run * 0.70, own * 5. + key));
    let bent = own * 7. + 2.6 * (ripple - 0.5) + key;
    let fold = noise(vec2f(run * 0.72 + 1.4 * ripple, bent)) * 0.6 + 0.4 * noise(vec2f(run * 1.15 - 1.3 * ripple, bent * 1.8 + 7.));
    let y = own / wide + (ripple - 0.5) * 0.42 + (fold - 0.5) * 0.30;
    let f = floor(fract(time * 0.9 + p.age + 0.61) * 64.);
    let along = run * 0.17 + (ripple - 0.5) * 0.02;
    var s = vec4f(0.);
    for (var i = 0; i < 4; i++) {
        let k = f32(i) / 3. - 0.5;
        let st = vec2f(0.04 + 0.92 * fract(along + k * 0.20 / half * 0.17), 0.5 - 0.5 * y);
        s += 0.25 * cell(st, f, 5, dx * 0.5, dy / wide);
    }
    if s.a < 0.004 { return vec4f(0.); }
    let gas = s.rgb / max(s.a, 0.004);
    let open = (1. - stopped) * smoothstep(min(3. * half, 0.5 * len), 0., left);
    let held = saturate(1. - 1.6 * p.worn);
    var cover = smoothstep(0.08, 0.58, s.a - 0.30 * (1. - fold)) * smoothstep(-0.18, 0.50, dense) * p.lit * held * (1. - open);
    let hot = (0.42 + 1.05 * gas.r * gas.r) * mix(0.80, 1.38, dense) * mix(0.42, 1.40, smoothstep(0.30, 0.70, fold)) * mix(0.6, 1., smoothstep(0.1, 0.7, s.a));
    // White only where folds meet, so a dense clump keeps its inner shapes.
    let warm = 1.75 * (1. - exp(-hot * p.heat / 1.75));
    return arcane(gas, warm, cover * p.cover, vec3f(0.105, 0.052, 0.20));
}
fn jag(at: f32, seed: f32) -> f32 {
    var sum = 0.;
    var size = 0.5;
    // Long and short stretches, so its corners never come at an even pace.
    let x = at + 0.34 * (noise(vec2f(at * 2.6, seed * 57.)) - 0.5) + 0.10 * (noise(vec2f(at * 8., seed * 23.)) - 0.5);
    var q = x * 5.3 + seed * 91.;
    for (var i = 0; i < 4; i++) {
        let k = floor(q);
        sum += size * (mix(hash(vec2f(k, seed)), hash(vec2f(k + 1., seed)), fract(q)) - 0.5);
        size *= 0.55;
        q = q * 2.17 + 11.;
    }
    return sum;
}
// The driven jet. The sheet rides along with its gas; `d` counts metres from the hand.
// Three runs of gas: a slow one behind, the body, and the core that tears both along.
fn jet(v: Card, p: Piece) -> vec4f {
    let time = rows[3].x;
    let half = p.tint.x;
    let len = p.tint.y;
    let root = f32(p.tint.z == 1. || p.tint.z == 3.);
    let stopped = f32(p.tint.z > 1.5);
    let d = mix(p.seed, p.open, 0.5 + 0.5 * v.uv.x);
    let key = p.age * 57.;
    // Fine streams run slower, or their folds would leap past each other.
    let pace = clamp(half / 0.3, 0.25, 1.);
    let run = (d - 22. * pace * time) / half;
    // Pressure runs down it in waves, so neither its width nor its light is ever even.
    let press = 0.62 * noise(vec2f(run * 0.40, key)) + 0.38 * noise(vec2f(run * 0.80 + 5., key + 7.));
    let start = smoothstep(0., 1.5 * half, d);
    let left = len - d;
    var wide = mix(0.62, 1.34, press) * mix(1., mix(0.42, 1., start), root);
    wide *= 1. + 0.55 * stopped * smoothstep(0.9 * half, 0., left);
    wide *= 1. + 0.35 * p.worn;
    let sway = (noise(vec2f(run * 0.55, key + 3.)) - 0.5) * 0.34 * smoothstep(0., 2.5 * half, d);
    let grid = vec2f(run, v.uv.y) * half;
    let coarse = vec2f(noise(grid * 4.1 + key), noise(grid.yx * 4.1 + key + 9.));
    let fine = noise(grid * 10. + 2.4 * coarse + vec2f(0., time * 3.));
    let y = (v.uv.y - sway) / wide + (coarse.y - 0.5) * 0.14 + (fine - 0.5) * 0.05;
    // One round of the sheet is as long as its picture is wide.
    let round = half / 0.24;
    let along = run * 0.24 + (coarse.x - 0.5) * 0.03;
    let lane = vec2f(d / round * 0.92, -0.5 * v.uv.y / wide);
    let dx = dpdx(lane);
    let dy = dpdy(lane);
    let f = fract(time * 0.72 + p.age) * 64.;
    let st = vec2f(0.04 + 0.92 * fract(along), 0.5 - 0.5 * y);
    let near = mix(cell(st, floor(f), 5, dx, dy), cell(st, (floor(f) + 1.) % 64., 5, dx, dy), fract(f));
    // A second run lies behind it, wider, slower and turned over, so no round is seen twice.
    let g = fract(time * 0.61 + p.age + 0.37) * 64.;
    let slow = (d - 13. * pace * time) / round * 0.77 + 0.43;
    let su = vec2f(0.04 + 0.92 * fract(slow), 0.5 + 0.40 * y);
    let far = mix(cell(su, floor(g), 5, dx, dy), cell(su, (floor(g) + 1.) % 64., 5, dx, dy), fract(g));
    let s = near + far * (1. - near.a);
    var core = vec4f(0.);
    if p.lit > 0.01 {
        core = core_of(d, v.uv, sway, p, len, root, stopped, dx, dy) * clear_of(v.clip, v.world, p.deep, 0.10);
    }
    if s.a < 0.004 && core.a < 0.004 { discard; }
    let gas = s.rgb / max(s.a, 0.004);
    // Its ends fray where nothing holds them.
    let open = max((1. - stopped) * smoothstep(min(3.6 * half, 0.5 * len), 0., left), (1. - root) * smoothstep(min(3. * half, 0.5 * len), 0., d));
    let eaten = 0.9 * open + 0.75 * p.worn + 0.30 * smoothstep(0.55, 0.15, press);
    let bite = eaten * (0.35 + 1.1 * mix(coarse.x, fine, 0.4));
    var cover = smoothstep(bite, bite + 0.5, s.a) * smoothstep(1., 0.75, abs(v.uv.y)) * smoothstep(1., 0.8, open);
    cover *= clear_of(v.clip, v.world, p.deep, 0.10) * p.cover;
    var warm = gas.r * gas.r * 1.2 * p.heat * (0.42 + 0.80 * press + 0.34 * fine);
    warm *= 1.18 + 0.35 * root * smoothstep(2.2 * half, 0., d) + 0.30 * stopped * smoothstep(1.6 * half, 0., left);
    warm *= mix(0.55, 1., smoothstep(0.1, 0.7, cover)) * (1. - 0.45 * open);
    // Where a core runs, the gas round it is the cooler part: only the core is white-hot.
    warm *= 1. - 0.20 * p.lit * smoothstep(0.1, 0.45, abs(y));
    warm = mix(warm, 0.96 * (1. - exp(-1.2 * warm / 0.96)), p.lit);
    let outer = arcane(gas, warm, cover, vec3f(0.105, 0.052, 0.20));
    return core + outer * (1. - core.a);
}
fn arcane(gas: vec3f, warm: f32, cover: f32, tint: vec3f) -> vec4f {
    // Folds in the shade go darker and hot ones brighter than the sheet has them.
    let heat = warm * mix(0.72, 1.12, smoothstep(0.25, 0.95, warm));
    let sky = gas.g * gas.g * vec3f(0.62, 0.66, 0.9) + 0.05;
    let own = gas.b * gas.b * vec3f(0.62, 0.05, 0.95);
    let body = tint * (sky + 1.6 * own * smoothstep(0.75, 0.2, heat));
    return vec4f((body + ember_of(heat)) * cover, cover * mix(0.80, 0.94, smoothstep(0.2, 0.7, heat)));
}
// Glow of air torn open by lightning, by its temperature: indigo, violet blue, blue, pale blue, white.
fn storm_of(t: f32) -> vec3f {
    var c = mix(vec3f(0.), vec3f(0.010, 0.006, 0.075), smoothstep(0.04, 0.20, t));
    c = mix(c, vec3f(0.060, 0.030, 0.36), smoothstep(0.16, 0.40, t));
    c = mix(c, vec3f(0.022, 0.16, 0.86), smoothstep(0.34, 0.66, t));
    c = mix(c, vec3f(0.10, 0.46, 1.15), smoothstep(0.60, 0.95, t));
    c = mix(c, vec3f(0.55, 0.95, 1.45), smoothstep(0.92, 1.25, t));
    return mix(c, vec3f(1.6, 1.8, 2.1), smoothstep(1.25, 1.7, t));
}
fn storm(gas: vec3f, warm: f32, cover: f32, tint: vec3f) -> vec4f {
    let heat = warm * mix(0.68, 1.14, smoothstep(0.25, 0.95, warm));
    let sky = gas.g * gas.g * vec3f(0.62, 0.68, 0.9) + 0.05;
    let own = gas.b * gas.b * vec3f(0.12, 0.34, 1.1);
    let body = tint * (sky + 1.6 * own * smoothstep(0.75, 0.2, heat));
    return vec4f((body + storm_of(heat)) * cover, cover * mix(0.72, 0.94, smoothstep(0.2, 0.7, heat)));
}
fn plasma(v: Card, p: Piece) -> vec4f {
    let uv = v.uv;
    let time = rows[3].x;
    if p.show > 18.5 {
        let seen = clear_of(v.clip, v.world, p.deep, 0.1);
        let x = 0.5 + 0.5 * uv.x;
        let pin = smoothstep(0., 0.16, x) * smoothstep(1., 0.84, x);
        let bow = 4. * x * (1. - x) * p.worn;
        let long = length(p.x);
        let high = length(p.y);
        let y = bow + jag(x, p.seed) * pin * 0.62 * min(1., long / high);
        let next = 4. * (x + 0.01) * (0.99 - x) * p.worn + jag(x + 0.01, p.seed) * pin * 0.62 * min(1., long / high);
        let steep = (next - y) * high / (0.02 * long);
        let off = abs(uv.y - y) * high / sqrt(1. + steep * steep);
        // Thick and thin along its way, never one even line.
        let vigor = 0.35 + 0.9 * noise(vec2f(x * 7., p.seed * 40.));
        // A short one is thin as well.
        let thin = clamp(long * 2.2, 0.35, 1.);
        let line = smoothstep((0.022 * vigor + 0.006) * thin, 0.003 * thin, off);
        let rim = smoothstep(1., 0.8, abs(uv.y));
        let halo = exp(-off * off / (0.0032 * thin * thin)) * vigor * rim;
        let a = p.heat * p.cover * seen * smoothstep(0., 0.05, x) * smoothstep(1., 0.95, x);
        if p.lit > 1.5 {
            return vec4f((line * vec3f(1.5, 2.0, 2.7) * vigor + halo * vec3f(0.03, 0.20, 0.72)) * a, 0.55 * line * a);
        }
        return vec4f((line * vec3f(1.9, 1.1, 1.8) * vigor + halo * vec3f(0.42, 0.02, 0.40)) * a, 0.55 * line * a);
    }
    if p.show > 16. {
        let seen = clear_of(v.clip, v.world, p.deep, 0.1);
        let along = 0.5 + 0.5 * uv.x;
        // Round in front, drawn out behind.
        let wide = 1. - abs(uv.y) / max(2.6 * pow(along, 1.3) * sqrt(max(1. - along, 0.)), 0.02);
        let c = saturate(wide) * smoothstep(0., 0.75, along) * p.cover * seen;
        if p.lit > 1.5 {
            let t = p.heat * (0.55 + 0.45 * along * saturate(wide * 1.5));
            return vec4f(mix(furnace(t), storm_of(t), smoothstep(0.80, 1.25, t)) * c, 0.8 * c);
        }
        return vec4f(ember_of(p.heat * (0.55 + 0.45 * along * saturate(wide * 1.5))) * c, 0.6 * c);
    }
    let size = length(p.x);
    let away = vec2f(p.seed * 61., p.seed * 37.);
    let grid = uv * vec2f(1., length(p.y) / size) * size;
    let star = p.show < 6.5;
    let torn = p.show > 8.5 && p.show < 9.5;
    let wall = p.show > 9.5;
    // Whirls that the sheet is too coarse for.
    let coarse = vec2f(noise(grid * 4.3 + away + 1.7 * time), noise(grid.yx * 4.3 + away.yx - 1.5 * time));
    let fine = noise(grid * 11. + away + 2.6 * coarse - 2.1 * time);
    let broad = vec2f(noise(uv * 1.3 + away), noise(uv.yx * 1.3 + away + 5.)) - 0.5;
    // A torn piece is small, so it needs whirls of its own size, or it looks like a leaf.
    let rip = vec2f(noise(uv * vec2f(2.3, 1.5) + away + 2. * time), noise(uv.yx * vec2f(1.5, 2.6) + away.yx - 2. * time)) - 0.5;
    let shift = broad * select(0.12, 0.03, star) + (coarse - 0.5) * 0.07 + (fine - 0.5) * 0.034
        + rip * select(0., 0.34, torn);
    let st = vec2f(0.5 + 0.5 * uv.x, 0.5 - 0.5 * uv.y);
    let dx = dpdx(st);
    let dy = dpdy(st);
    let layer = i32(p.show + 0.5);
    let f = select(clamp(p.age, 0., 1.) * 63., p.age * 64., star);
    let next = select(min(floor(f) + 1., 63.), (floor(f) + 1.) % 64., star);
    let s = mix(cell(st + shift, floor(f) % 64., layer, dx, dy), cell(st + shift, next, layer, dx, dy), fract(f));
    if s.a < 0.004 { discard; }
    let gas = s.rgb / max(s.a, 0.004);
    var bite = p.worn * (0.45 + 1.0 * mix(coarse.x, fine, 0.45));
    let burst = !star && !torn;
    // A torn gap round whoever was struck.
    var gap = 0.;
    if p.open > 0.01 {
        let to = v.world - p.hollow;
        let far = length(vec2f(dot(normalize(rows[0].xyz), to), dot(normalize(rows[1].xyz), to))) / p.open;
        let fray = 0.9 * (coarse.x - 0.5) + 0.4 * (fine - 0.5);
        gap = smoothstep(1.35, 0.65, far + fray);
        if wall {
            // It has rolled over everybody it passed and opens behind them.
            for (var i = ROWS; i < arrayLength(&rows); i++) {
                let to = v.world - rows[i].xyz;
                let far = length(vec2f(dot(normalize(rows[0].xyz), to), dot(normalize(rows[1].xyz), to))) / max(rows[i].w, 0.01);
                gap = max(gap, smoothstep(1.35, 0.65, far + fray));
            }
        }
        bite += 1.4 * gap;
    }
    var pocket = 0.5;
    var shade = 1.;
    if burst {
        // Clumps cool one after the other, and it tears open from its middle.
        let q = uv * 3.1 + 1.9 * away + 0.6 * coarse;
        pocket = 0.72 * noise(q) + 0.28 * fine;
        let hole = noise(uv * 2.7 + away.yx + 0.5 * coarse + 3.) + 0.35 * smoothstep(0.75, 0.1, length(uv));
        bite += 0.95 * smoothstep(0.28, 0.75, p.age) * smoothstep(0.62, 0.95, hole);
        let behind = cell(st + shift + vec2f(-0.025, -0.04), floor(f), layer, dx, dy).a;
        shade = mix(0.55, 1.35, smoothstep(-0.35, 0.45, 1.5 * (pocket - noise(q + vec2f(-0.35, 0.5))) + 1.2 * (s.a - behind)));
    }
    // A wall is hot and closed at its front and hangs in rags behind it.
    let lead = smoothstep(-0.55, 0.55, uv.x + 0.55 * (coarse.x - 0.5) + 0.7 * broad.y);
    if wall { bite += (1. - lead) * (0.30 + 0.95 * smoothstep(0.35, 0.75, noise(uv * vec2f(1.6, 3.4) + away.yx + 0.7 * coarse))); }
    if star { bite += 0.75 * smoothstep(0.42, 0.68, length(uv) + 0.36 * (coarse.x - 0.5) + 0.22 * (fine - 0.5)); }
    var cover = smoothstep(bite, bite + 0.5, s.a * (1. + 0.4 * (1. - p.worn))) * (1. - gap);
    let rim = max(abs(uv.x), abs(uv.y));
    cover *= smoothstep(0.98, 0.8, rim + 0.1 * (coarse.y - 0.5));
    if torn { cover *= smoothstep(0.95, 0.25, length(uv) + 1.1 * rip.y + 0.5 * (fine - 0.5)); }
    let bulge = p.deep * sqrt(saturate(1. - dot(uv, uv)));
    cover *= clear_of(v.clip, v.world, bulge, 0.55 * p.deep) * p.cover;
    var warm = gas.r * gas.r * 1.2 * p.heat * (0.30 + 0.78 * coarse.x + 0.62 * fine) * 1.12;
    if star {
        // Its surface cracks open where the pressure is highest, and closes again.
        let bent = uv + 0.16 * (coarse - 0.5) + 0.10 * (fine - 0.5) + 0.5 * uv * dot(uv, uv);
        let wide = abs(2. * noise(bent * 3.6 + away + vec2f(1.3, -0.9) * time) - 1.);
        // Each opens for a part of its length only.
        let gate = smoothstep(0.42, 0.75, noise(uv * 2.6 - away + 2.2 * time));
        let crack = smoothstep(0.17, 0.02, wide);
        // Patches of it are white-hot, others almost dark, and they wander.
        let hotter = noise(bent * 2.3 + away.yx + vec2f(-1.1, 1.7) * time) * 0.7 + 0.3 * fine;
        warm *= mix(0.62, 1.55, smoothstep(0.30, 0.68, hotter));
        warm += 0.45 * crack * gate * smoothstep(0.72, 0.35, length(uv)) * smoothstep(0.3, 0.5, size);
        warm *= mix(0.72, 1.12, smoothstep(0.3, 0.9, s.a));
    } else {
        warm *= mix(0.6, 1., smoothstep(0.05, 0.6, s.a));
    }
    if burst {
        let cool = saturate(1.25 - p.heat);
        warm *= mix(1., mix(0.35, 1.75, smoothstep(0.42, 0.66, pocket)), smoothstep(0., 0.45, cool));
        warm *= mix(1., shade, 0.75);
        if wall { warm *= mix(0.42, 1.42, lead); }
        // The last pockets glow, but none stays white when the rest has cooled.
        let most = mix(5., 0.80, smoothstep(0.02, 0.44, cool));
        warm = most * (1. - exp(-warm / most));
        // What has cooled is thin vapor and no longer hides.
        cover *= mix(1., mix(0.16, 1., smoothstep(0.16, 0.66, warm)), smoothstep(0.05, 0.45, cool));
    }
    if p.lit > 1.5 { return storm(gas, warm, cover, p.tint); }
    return arcane(gas, warm, cover, p.tint);
}

// How far from the core of a wire anything is drawn.
// Living light by its strength: deep green, fresh green, pale gold. Or honey, when it raises the dead.
fn life_of(t: f32, gold: f32) -> vec3f {
    var a = mix(vec3f(0.), vec3f(0.008, 0.050, 0.022), smoothstep(0.01, 0.15, t));
    a = mix(a, vec3f(0.036, 0.225, 0.080), smoothstep(0.12, 0.38, t));
    a = mix(a, vec3f(0.155, 0.560, 0.200), smoothstep(0.32, 0.64, t));
    a = mix(a, vec3f(0.60, 0.88, 0.36), smoothstep(0.58, 0.92, t));
    a = mix(a, vec3f(1.12, 1.06, 0.58), smoothstep(0.88, 1.22, t));
    var b = mix(vec3f(0.), vec3f(0.070, 0.045, 0.010), smoothstep(0.01, 0.15, t));
    b = mix(b, vec3f(0.300, 0.200, 0.060), smoothstep(0.12, 0.38, t));
    b = mix(b, vec3f(0.62, 0.43, 0.150), smoothstep(0.32, 0.64, t));
    b = mix(b, vec3f(0.98, 0.76, 0.34), smoothstep(0.58, 0.92, t));
    b = mix(b, vec3f(1.22, 1.05, 0.64), smoothstep(0.88, 1.22, t));
    return mix(mix(a, b, gold), vec3f(1.8, 1.6, 1.1), smoothstep(1.22, 1.75, t));
}
// Heavy glowing mist. The sheet turns over slowly, and what lies behind it stays in sight.
fn balm(v: Card, p: Piece) -> vec4f {
    let uv = v.uv;
    let time = rows[3].x;
    let size = length(p.x);
    let away = vec2f(p.seed * 61., p.seed * 37.);
    let grid = uv * vec2f(1., length(p.y) / size) * size;
    let coarse = vec2f(noise(grid * 1.9 + away + 0.22 * time), noise(grid.yx * 1.9 + away.yx - 0.19 * time));
    let broad = vec2f(noise(uv * 1.2 + away), noise(uv.yx * 1.2 + away + 5.)) - 0.5;
    let shift = broad * 0.16 + (coarse - 0.5) * 0.08;
    let st = vec2f(0.5 + 0.5 * uv.x, 0.5 - 0.5 * uv.y);
    // Soft copies of the sheet: its finest folds would look like smoke.
    let dx = dpdx(st) * 3.2;
    let dy = dpdy(st) * 3.2;
    let f = p.age * 64.;
    let s = mix(cell(st + shift, floor(f) % 64., 11, dx, dy), cell(st + shift, (floor(f) + 1.) % 64., 11, dx, dy), fract(f));
    if s.a < 0.004 { discard; }
    let gas = s.rgb / max(s.a, 0.004);
    let side = normalize(rows[0].xyz);
    let up = normalize(rows[1].xyz);
    var gap = 0.;
    if p.open > 0.01 {
        let to = v.world - p.hollow;
        gap = smoothstep(1.3, 0.5, length(vec2f(dot(side, to), dot(up, to))) / p.open + 0.7 * (coarse.x - 0.5));
    }
    let bite = p.worn * (0.35 + 0.75 * coarse.x) + 0.9 * gap;
    let rim = length(uv);
    // It thins out toward its rim and never ends at an outline.
    let haze = smoothstep(1., 0.15, rim + 0.35 * (coarse.y - 0.5));
    var cover = smoothstep(bite * 0.8, bite * 0.8 + 1.0, s.a * 0.75 + 0.45 * haze) * haze;
    let bulge = p.deep * sqrt(saturate(1. - rim * rim));
    cover *= clear_of(v.clip, v.world, bulge, 1.3 * p.deep) * p.cover;
    let own = gas.r * gas.r * 1.2;
    // Lit from within, darker under its folds.
    let t = p.heat * (0.24 + 0.86 * own) * mix(0.62, 1.12, smoothstep(0.25, 0.85, gas.g)) * mix(0.6, 1., smoothstep(0.05, 0.6, s.a));
    var body = life_of(t, saturate(p.lit + 0.35 * smoothstep(0.55, 0.95, t) * (1. - p.lit)));
    // A quarter more marks mist in a color of its own, such as that of a teleport circle.
    if p.show > 14.1 { body = p.tint * (0.10 + 0.95 * t) + vec3f(0.45) * smoothstep(1.1, 1.7, t); }
    return vec4f(body * cover, cover * mix(0.12, 0.50, smoothstep(0.2, 0.9, t)) * mix(1., 0.45, p.lit));
}
// Silk by its strength: deep green, clear green, pale green. Or gold, when it raises the dead.
fn silk_of(t: f32, gold: f32) -> vec3f {
    var a = mix(vec3f(0.006, 0.060, 0.030), vec3f(0.030, 0.230, 0.092), smoothstep(0.05, 0.34, t));
    a = mix(a, vec3f(0.130, 0.560, 0.200), smoothstep(0.28, 0.60, t));
    a = mix(a, vec3f(0.56, 0.86, 0.36), smoothstep(0.55, 0.95, t));
    var b = mix(vec3f(0.080, 0.045, 0.008), vec3f(0.280, 0.160, 0.030), smoothstep(0.05, 0.34, t));
    b = mix(b, vec3f(0.66, 0.41, 0.085), smoothstep(0.28, 0.60, t));
    b = mix(b, vec3f(1.15, 0.86, 0.34), smoothstep(0.55, 0.95, t));
    return mix(a, b, gold) * (1. + 0.45 * smoothstep(0.9, 1.4, t));
}
// Which way a corner of cloth looks: right, up, toward the eye.
fn looks(k: f32) -> vec3f {
    let front = k % 2.;
    let both = floor(k * 0.5);
    let q = vec2f(floor(both / 1024.), both % 1024.) / 1023. * 2. - 1.;
    return vec3f(q, sqrt(max(1. - dot(q, q), 0.)) * (2. * front - 1.));
}
// One layer of fine grains that lie in the cloth, `m` in metres along and across it. x is how thick they are,
// 1 on average. y is the rank by which they go out, z the rank by which they are gold. w is 1 where they are too
// small to be seen one by one, there they are an even haze.
fn motes(m: vec2f, turn: vec2f, cell: f32, foot: vec4f, key: f32) -> vec4f {
    // Turned, so that the rows of no two layers line up.
    let spin = mat2x2f(turn.x, turn.y, -turn.y, turn.x);
    let g = spin * m / cell;
    let along = spin * foot.xy / cell;
    let down = spin * foot.zw / cell;
    let blur = sqrt(along * along + down * down);
    let far = smoothstep(0.45, 1.2, max(blur.x, blur.y));
    if far >= 1. { return vec4f(1., 0., 0., 1.); }
    // On cloth that is seen steeply they stay nearly round in the picture, or they look like threads.
    let area = along.x * down.y - along.y * down.x;
    let scale = max(abs(area), 0.0001);
    var all = vec4f(0.);
    var most = 0.;
    // Each lies anywhere in its cell, so the four nearest cells count.
    for (var j = 0; j < 2; j++) {
        let row = floor(g.y - 0.5) + f32(j);
        let x = g.x + 61. * hash(vec2f(row, key + 3.));
        for (var k = 0; k < 2; k++) {
            let col = floor(x - 0.5) + f32(k);
            let id = vec2f(col - 4096. * floor(col / 4096.), row + key);
            let a = hash(id);
            let b = hash(id + vec2f(17.3, 41.7));
            let c = hash(id + vec2f(73.1, 9.4));
            let e = vec2f(x - col, g.y - row) - vec2f(a, b);
            let pixel = vec2f(down.y * e.x - down.x * e.y, along.x * e.y - along.y * e.x);
            let size = mix(0.20, 0.40, c * c);
            let r = size + 0.45 * sqrt(scale);
            let d = 0.2 * dot(e, e) + 0.8 * dot(pixel, pixel) / scale;
            let s = max(1. - d / (r * r), 0.);
            let thick = s * s * size * size / (r * r);
            all.x += thick;
            if thick > most {
                most = thick;
                all = vec4f(all.x, fract(7. * a + 3. * c), fract(5. * b + 11. * c), 0.);
            }
        }
    }
    let wide = dot(along, along) + dot(down, down);
    // How much larger a squashed grain is than a round one of the same size.
    let form = sqrt(max(0.68 + 0.16 * wide / scale, 1.));
    return vec4f(mix(all.x * form / 0.078, 1., far), all.yz, far);
}
// The mist that the cloth is woven from: x how thick it is, y how much of it is gold. `left` is the share of
// grains that is still there, `gold` the share that is gold. Each layer runs a little faster or slower.
fn mist(m: vec2f, foot: vec4f, left: f32, gold: f32, key: f32) -> vec2f {
    let time = rows[3].x;
    // Never in straight lines.
    let bow = 0.030 * vec2f(noise(m * 11. + key), noise(m.yx * 11. + key + 31.));
    let a = motes(m + bow + vec2f(0.22 * time, 0.), vec2f(0.80, 0.60), 0.0086, foot, key);
    let b = motes(m - bow - vec2f(0.17 * time, 0.), vec2f(0.47, -0.88), 0.0062, foot, key + 91.);
    let c = motes(m + bow.yx + vec2f(0.05 * time, 0.), vec2f(0.95, -0.31), 0.0136, foot, key + 197.);
    let k = vec3f(a.x, b.x, c.x) * vec3f(0.40, 0.42, 0.18);
    let far = vec3f(a.w, b.w, c.w);
    let on = mix(smoothstep(vec3f(a.y, b.y, c.y) - 0.10, vec3f(a.y, b.y, c.y) + 0.10, vec3f(1.2 * left - 0.1)), vec3f(left), far);
    let lit = mix(step(vec3f(a.z, b.z, c.z), vec3f(gold)), vec3f(gold), far);
    let all = dot(k, on);
    return vec2f(all, dot(k * on, lit) / max(all, 0.001));
}
// A piece of a thin folded sheet of light, see cloth.rs. Where it turns its edge to the eye one looks through
// more of it, so every fold has a bright edge that moves with it.
fn cloth(v: Card, p: Piece) -> vec4f {
    let uv = 0.5 + 0.5 * v.uv;
    let look = mix(mix(looks(p.tint.x), looks(p.tint.y), uv.y), mix(looks(p.tint.z), looks(p.worn), uv.y), uv.x);
    let n = normalize(look + vec3f(0., 0., 0.0001));
    let time = rows[3].x;
    let b = p.age + p.deep * uv.y;
    let tau = mix(p.heat, p.lit, uv.x);
    let power = mix(p.cover, p.open, uv.x);
    let key = floor(p.seed / 4096.) % 64.;
    let loose = p.seed % 524288. >= 262144.;
    let golden = step(524288., p.seed % 1048576.);
    // What lies over the ground thins out as a whole, what flies tears.
    let calm = step(1048576., p.seed);
    let gold = mix(p.seed % 64., floor(p.seed / 64.) % 64., uv.x) / 63.;
    let rim = min(b, 1. - b);
    // Metres in the cloth. What hangs out over its rim trails behind.
    let m = vec2f(4.8 * tau + 1.6 * min(rim, 0.), 1.05 * b);
    let foot = vec4f(dpdx(m), dpdy(m));
    // Everything below lies in the cloth itself and travels with it.
    let q = vec2f(tau, b);
    let bent = noise(q * vec2f(3.1, 3.) + key);
    let grain = noise(q * vec2f(4.6, 11.) + vec2f(key, 2.2 * bent));
    let fine = noise(q * vec2f(10., 27.) + vec2f(3. * bent, key));
    // It tears along the way it runs, first at its sides and where it is weak.
    let hole = 0.62 * noise(q * vec2f(5.2, 5.4) + vec2f(1.6 * bent, key * 3. + 0.35 * time)) + 0.38 * grain;
    let side = smoothstep(0., 0.24, rim + 0.12 * (fine - 0.5));
    let bite = mix(mix(1.12, 0.62, calm), 0.20, power) + 0.40 * (1. - side);
    var whole = smoothstep(bite - 0.04, bite + 0.20, hole + 0.10) * smoothstep(0., 0.09, rim) * smoothstep(0., 0.12, power);
    // Its rims and holes end in single grains.
    var left = smoothstep(bite - mix(0.12, 0.20, calm), bite + 0.18, hole + 0.10) * smoothstep(-0.070, 0.10, rim + 0.05 * (fine - 0.5)) * smoothstep(0., 0.12, power);
    // They never stay where the sheet itself is gone.
    left *= max(calm, smoothstep(0.10, 0.45, power));
    let f = abs(n.z);
    // Seen from its edge no grain hangs over the rim, or they pile up to a spike.
    left = mix(whole, left, smoothstep(0.12, 0.45, f) * mix(smoothstep(0.35, 0.80, f), 1., smoothstep(0., 0.4, whole)));
    if loose {
        // A few grains that have left the sheet.
        whole = 0.;
        left = power * smoothstep(0., 0.9, 1. - abs(2. * b / 0.19 - 1.)) * (0.5 + 0.5 * hole);
    }
    let shown = clear_of(v.clip, v.world, 0.05, 0.12);
    if left < 0.004 || shown <= 0. { discard; }
    let turned = 1. - f;
    // Light falls on it from above. The far side is deeper.
    let sun = saturate(0.5 + 0.62 * dot(n.xy * sign(n.z), vec2f(-0.35, 0.90)));
    let body = 0.38 + 0.26 * grain + 0.16 * gold;
    let deep = body / max(f, 0.18);
    // Grains that have no sheet round them never pile up to a line.
    let thin = body / max(f, mix(0.75, 0.18, smoothstep(0., 0.5, whole)));
    let line = max(saturate(f / (1.3 * fwidth(n.z) + 0.02)), 0.5);
    var t = 0.26 + 0.20 * grain + 0.08 * fine + (0.14 + 0.52 * sun) * turned + 0.22 * sun * sun + 0.15 * gold;
    t *= select(0.78, 1., n.z > 0.);
    // Gold runs in it in broad veins, strongest in a surge.
    let vein = smoothstep(0.53, 0.77, noise(q * vec2f(2.0, 9.5) + vec2f(2.2 * bent, key + 9.)));
    var warm = min(vein * (0.32 + 0.34 * gold) + 0.12 * gold * smoothstep(0.6, 1., t), 0.68);
    t += 0.20 * warm;
    // Where it folds one looks through more grains, so they close up there.
    let drift = vec2f(0.22 * time, 0.);
    let lump = 0.18 + 0.90 * noise((m + drift) * vec2f(7., 12.) + key) + 0.74 * noise((m - 0.7 * drift) * vec2f(17., 28.) + key);
    let woven = mist(m, foot, left, 0.04 + 1.05 * warm, key);
    let part = mix(0.90, 1., 1. - smoothstep(0.35, 0.95, left));
    let haze = 0.40 * whole + 0.68 * woven.x * lump;
    warm = mix(warm, 0.80 * woven.y, 0.40 * part);
    t += 0.07 * part * (min(woven.x, 2.) - 1.);
    // Gold through and through, paler in its veins.
    warm = mix(warm, 0.80 + 0.20 * vein, golden);
    t += 0.10 * golden * vein;
    let wrap = select(mix(whole, 1., smoothstep(0.12, 0.45, f)), 1., loose);
    var a = mix((1. - exp(-deep)) * whole, (1. - exp(-thin * haze)) * wrap, part) * line * shown;
    if a < 0.004 { discard; }
    a *= mix(1., smoothstep(0., 0.75, power), calm);
    let tint = mix(vec3f(1.), vec3f(1.06, 0.87, 0.92), golden);
    // Under and over the cloth of others only its folds stay bright, and all of it is clearer.
    let among = max(p.show - 20., 0.) / 0.4;
    t *= 1. - 0.40 * among * f;
    a *= 1. - 0.38 * among;
    return vec4f(silk_of(t, warm) * tint * (a * (1. - 0.30 * among)), a * mix(0.42, 0.72, smoothstep(0.2, 0.8, t)));
}
fn glow_end(p: Piece) -> f32 {
    return max(p.age, p.worn) + 3.6 * p.heat + 0.02;
}
fn beside(q: vec2f, a: vec2f, b: vec2f) -> vec2f {
    let d = b - a;
    let t = saturate(dot(q - a, d) / max(dot(d, d), 0.0000001));
    return vec2f(length(q - a - d * t), t);
}
// One straight piece of a wire. Each point of the picture belongs to the nearest piece alone, so
// the kinks stay hard and the joints are not brighter than the rest.
fn bolt(v: Card, p: Piece) -> vec4f {
    let side = normalize(rows[0].xyz);
    let up = normalize(rows[1].xyz);
    let q = v.uv;
    let b = vec2f(dot(side, p.x), dot(up, p.x));
    let before = vec2f(dot(side, p.y), dot(up, p.y));
    let after = vec2f(dot(side, p.tint), dot(up, p.tint));
    let px = max(fwidth(q.x), 0.0001);
    let near = beside(q, -b, b);
    if distance(before, -b) > 0.0001 && beside(q, before, -b).x < near.x { discard; }
    if distance(after, b) > 0.0001 && beside(q, b, after).x <= near.x { discard; }
    let place = p.at + p.x * (2. * near.y - 1.);
    let seen = clear_of(v.clip, place, 0.07, 0.02);
    let run = mix(p.hollow.x, p.hollow.y, near.y);
    let wide = mix(p.age, p.worn, near.y);
    if p.show > 12.5 {
        // Burnt ground: the middle of the line stays hot longest.
        let rough = noise(place.xz * 23. + p.hollow.z) - 0.5;
        let d = near.x + rough * 0.8 * wide;
        let half = max(wide, 0.7 * px);
        let line = saturate((half - d) / max(px, 0.35 * half) + 0.5);
        let heat = p.lit * (1.15 - 0.55 * saturate(d / half) + 0.7 * rough);
        var col = furnace(1.55 * heat);
        col = mix(col, vec3f(2.6, 2.8, 3.2), smoothstep(0.72, 0.98, heat));
        let warm = furnace(0.62 * p.lit) * exp(-max(d - half, 0.) / 0.018) * (1. - line) * 0.5;
        return vec4f(col + vec3f(0.006, 0.0045, 0.004), 1.) * line * p.cover * seen + vec4f(warm * p.cover * seen, 0.);
    }
    // Never thinner than a pixel and a half; what would be thinner is dimmer instead.
    let half = max(wide, 0.75 * px);
    let faint = clamp(wide / half, 0.34, 1.);
    let core = saturate((half - near.x) / px + 0.5);
    var left = 1.;
    if p.open > 0.001 {
        let n = 0.65 * noise(vec2f(run * 4.3, p.hollow.z)) + 0.35 * noise(vec2f(run * 13., p.hollow.z + 5.));
        left = smoothstep(p.open - 0.03, p.open + 0.03, 0.12 + 0.88 * n);
    }
    let out = max(near.x - half, 0.);
    let end = smoothstep(glow_end(p), 0.55 * glow_end(p), near.x);
    let tight = exp(-out / (0.42 * p.heat)) * end;
    let loose = exp(-out / (1.05 * p.heat)) * end;
    // Violet, pale blue, and only the main path of a stroke is white-hot. Above 1 a knot burns.
    let level = p.lit * faint;
    var white = mix(vec3f(0.26, 0.24, 1.25), vec3f(0.50, 0.78, 1.75), smoothstep(0.10, 0.42, level));
    white = mix(white, vec3f(3.5, 3.9, 4.7), smoothstep(0.52, 0.90, level)) * (1. + 0.7 * max(p.lit - 1., 0.));
    let lit = min(p.lit, 1.) * faint;
    let glow = (vec3f(0.035, 0.30, 1.85) * tight * 0.85 + vec3f(0.075, 0.035, 0.62) * loose * 0.42) * (1. - 0.45 * p.seed);
    // On pale ground the glow is a dark blue edge instead of a light.
    let hides = saturate(mix(0.62, 1.15, p.seed) * tight + mix(0.20, 0.62, p.seed) * loose);
    let power = lit * p.cover * left * seen * (1. + 0.6 * max(p.lit - 1., 0.));
    // More than all of it hidden would turn the ground negative.
    let shine = vec4f(glow * power, saturate(hides * power));
    let line = core * left * seen * p.cover * smoothstep(0., 0.30, lit);
    return vec4f(white * line, line) + shine * (1. - line);
}
@fragment
fn puff(v: Card) -> @location(0) vec4f {
    let p = pieces[v.id];
    if p.show > 4.5 && p.show < 5.5 { return jet(v, p); }
    if p.show > 11.5 && p.show < 13.5 { return bolt(v, p); }
    if p.show > 13.5 && p.show < 14.5 { return balm(v, p); }
    if p.show > 19.5 && p.show < 20.5 { return cloth(v, p); }
    if p.show > 5.5 && p.show < 15.5 || p.show > 17.5 { return plasma(v, p); }
    let uv = v.uv;
    let r2 = dot(uv, uv);
    if p.show > 15.5 {
        let seen = clear_of(v.clip, v.world, p.deep, 0.1);
        if p.show < 16.5 {
            // A spark is a drop of light with a cooling tail.
            let along = 0.5 + 0.5 * uv.x;
            let wide = 1. - abs(uv.y) / max(0.12 + 0.88 * along, 0.01);
            let c = saturate(wide) * smoothstep(0., 0.75, along) * smoothstep(1., 0.86, along);
            return vec4f(furnace(p.heat * (0.55 + 0.45 * along * saturate(wide * 1.5))) * c * p.cover * seen, 0.6 * c * p.cover * seen);
        }
        let fall = pow(saturate(1. - r2), 2.5);
        return vec4f(p.tint * (p.heat * fall * p.cover * mix(seen, 1., 0.35)), 0.);
    }
    let size = length(p.x);
    let time = rows[3].x;
    let grid = uv * vec2f(1., length(p.y) / size) * size;
    let away = vec2f(p.seed * 61., p.seed * 37.);
    // Fine whirls that the sheet is too coarse for. They ride on the gas and drift slowly.
    // Each piece turns them its own way and large ones have larger whirls, so no rows show.
    let turn = p.seed * 6.283;
    let spin = mat2x2f(cos(turn), sin(turn), -sin(turn), cos(turn));
    let rise = vec2f(0., time) * spin;
    let ride = grid * spin * mix(1., 0.8, smoothstep(1.5, 4., size));
    let wide = mat2x2f(0.8, 0.6, -0.6, 0.8) * ride * 1.7;
    let coarse = 0.62 * vec2f(noise(ride * 3.1 + away - 1.7 * rise), noise(ride * 3.1 + away.yx + 9. - 1.3 * rise))
        + 0.38 * vec2f(noise(wide * 3.1 + away.yx - 1.9 * rise), noise(wide * 3.1 + away + 23. - 1.6 * rise));
    let fine = noise(wide * 6.2 + away + 2.6 * coarse - 2.4 * rise);
    // A slow broad bend gives every copy of a run its own outline.
    let broad = vec2f(noise(uv * 1.3 + away), noise(uv.yx * 1.3 + away + 5.)) - 0.5;
    let shift = broad * select(0.13, 0.05, p.show > 3.5) + (coarse - 0.5) * 0.05 + (fine - 0.5) * 0.022;
    let st = vec2f(0.5 + 0.5 * uv.x, 0.5 - 0.5 * uv.y);
    let dx = dpdx(st);
    let dy = dpdy(st);
    let layer = i32(p.show + 0.5);
    let endless = layer == 4;
    let f = select(clamp(p.age, 0., 1.) * 63., p.age * 64., endless);
    let next = select(min(floor(f) + 1., 63.), (floor(f) + 1.) % 64., endless);
    let a = cell(st + shift, floor(f) % 64., layer, dx, dy);
    let b = cell(st + shift, next, layer, dx, dy);
    let s = mix(a, b, fract(f));
    if s.a < 0.004 { discard; }
    let gas = s.rgb / max(s.a, 0.004);
    // Noise eats the thin parts first.
    var bite = p.worn * (0.55 + 0.9 * mix(coarse.x, fine, 0.45));
    // A young blast is round. Its corners go first.
    if p.show < 1.5 {
        let round = 0.36 + 0.88 * p.age;
        bite += smoothstep(round, round + 0.2, sqrt(r2) + 0.25 * (coarse.x - 0.5)) * smoothstep(0.42, 0.25, p.age);
    }
    let gust = p.show > 1.5 && p.show < 3.5;
    // A torn gap that grows round a place, seen from the camera.
    var gap = 0.;
    if p.open > 0.01 {
        let side = normalize(rows[0].xyz);
        let up = normalize(rows[1].xyz);
        let to = v.world - p.hollow;
        let d = vec2f(dot(side, to), dot(up, to));
        let torn = 1.3 * (noise(d * 1.7 + away) - 0.5) + 1.1 * (coarse.x - 0.5) + 0.4 * (fine - 0.5);
        // Smoke frays more softly than fire.
        let fray = 0.3 * saturate(1. - p.heat);
        gap = smoothstep(1.2 + fray, 0.7 - fray, length(d) / p.open + torn);
        for (var i = ROWS; i < arrayLength(&rows); i++) {
            let to = v.world - rows[i].xyz;
            let far = length(vec2f(dot(side, to), dot(up, to))) / min(p.open, rows[i].w);
            if far < 2.6 { gap = max(gap, smoothstep(1.2 + fray, 0.7 - fray, far + 0.7 * torn)); }
        }
        bite += 1.5 * gap;
    }
    var cover = smoothstep(bite, bite + select(0.42, 0.72, gust) + 0.3 * p.worn + 0.8 * saturate(1. - p.heat), s.a * (1. + 0.42 * (1. - p.worn)));
    // The thin rim has cooled in the air, so every mass has a dark red edge.
    let grit = noise(grid * 19. + away.yx + 3.4 * fine + vec2f(0., -3.1 * time));
    var heat = p.heat;
    var shade = 1.;
    var left = 1.;
    var burns = 0.;
    let cool = saturate(1. - p.heat);
    if p.show < 1.5 && cool > 0. {
        // Each clump cools and thins in its own time, so the last fire lives in shrinking pockets.
        let q = uv * 2.5 + 1.7 * away + 0.45 * coarse;
        let clump = noise(q);
        let last = smoothstep(0.12, 0.88, 0.88 * clump + 0.12 * fine);
        let edge = 1.45 * cool - 0.12;
        burns = smoothstep(edge - 0.2, edge + 0.26, last) * smoothstep(0., 0.15, cool);
        heat = mix(max(p.heat - 0.5 * smoothstep(0., 0.3, cool), 0.12), 1. + 0.45 * cool, burns);
        // Lit from above on the left, dark on the far side.
        let away_from = cell(st + shift + vec2f(-0.03, -0.05), floor(f) % 64., layer, dx, dy).a;
        let relief = 1.9 * (clump - noise(q + vec2f(-0.35, 0.5))) + 1.1 * (s.a - away_from);
        shade = mix(1., mix(0.4, 1.7, smoothstep(-0.55, 0.65, relief)), smoothstep(0.1, 0.5, cool));
        let gone = noise(uv * 2.3 + away.yx + 7.);
        left = 1. - smoothstep(gone, gone + 0.35, 1.9 * (p.worn - 0.08));
    }
    var warm = gas.r * gas.r * 1.2 * heat * (0.34 + 0.62 * coarse.x + 0.42 * fine + 0.28 * grit) * mix(select(0.45, 0.75, gust), 1., smoothstep(0.05, 0.6, s.a));
    if p.show < 1.5 {
        // A cooling mass gets a dark crust, and fire is left only in its cracks.
        warm = max(warm - 0.42 * saturate(1. - heat), 0.);
    }
    warm *= 1. - 0.75 * smoothstep(0., 0.5, gap);
    // Whatever drifts out of the picture thins out before its border.
    let rim = max(abs(uv.x), abs(uv.y));
    cover *= smoothstep(0.98, select(0.84, 0.5, p.show > 3.5), rim + 0.1 * (coarse.y - 0.5));
    let bulge = p.deep * sqrt(saturate(1. - r2));
    cover *= clear_of(v.clip, v.world, bulge, 0.55 * p.deep) * mix(p.cover, sqrt(p.cover), 0.8 * burns) * (1. - gap) * left;
    // Moonlight from above, and the fire's own light from within.
    let sky = gas.g * gas.g * vec3f(0.62, 0.72, 0.9) + 0.05;
    let own = gas.b * gas.b * vec3f(1.25, 0.36, 0.075) * p.lit * min(p.heat, 1.3);
    // Gas that glows by itself is not lit on top of that.
    let body = p.tint * (sky * shade * (1. - 0.85 * burns) + 1.7 * own * smoothstep(0.75, 0.2, warm)) * (0.82 + 0.36 * coarse.y);
    // Thin flames shine through each other. Only soot and thick masses hide.
    let hides = select(1., mix(1., 0.6, smoothstep(0.3, 0.75, warm)), gust);
    return vec4f((body * hides + furnace(warm)) * cover, cover * hides);
}

// Where to the picture is pushed, in metres on the screen.
@fragment
fn warp(v: Card) -> @location(0) vec4f {
    let p = pieces[v.id];
    let r = length(v.uv);
    let seen = clear_of(vec4f(v.clip.xy * 4., 0., 0.), v.world, p.deep, 0.3);
    if p.show > 35.5 {
        // The picture is drawn together, unevenly.
        let way = v.uv / max(r, 0.01);
        let pull = r * smoothstep(1., 0.45, r) * (0.55 + 0.9 * noise(way * 1.7 + vec2f(p.seed * 31., rows[3].x * 2.6)));
        // `worn` is how much more it is turned than drawn in.
        let turn = way + vec2f(-way.y, way.x) * p.worn;
        return vec4f(0., 0., turn * vec2f(1., -1.) * (1.2 * pull * p.cover * seen));
    }
    if p.show > 34.5 {
        // The front of a Push. `x` lies across it, `y` along its way. An open, uneven bow.
        let w = v.uv.x;
        let key = p.seed * 57.;
        let bow = 0.70 - 0.60 * w * w + 0.42 * (noise(vec2f(w * 2.3 + key, rows[3].x * 5.)) - 0.5);
        let z = v.uv.y - bow;
        // It grows more slowly than it pushes, or the picture folds and shows a hard edge.
        let front = smoothstep(0.62, -0.20, z) * exp(min(z, 0.) * 2.4);
        let ends = 1. - smoothstep(0.45, 0.98, abs(w) + 0.45 * (noise(vec2f(w * 1.7 + key, 3.)) - 0.5));
        let wild = vec2f(noise(v.world.xz * 2.6 + key), noise(v.world.zx * 2.6 + key + 9.)) - 0.5;
        let way = normalize(vec2f(dot(normalize(rows[0].xyz), p.y), dot(normalize(rows[1].xyz), p.y)) + 0.0001);
        let push = (way * 0.62 + wild * 0.22) * front * ends * smoothstep(-1., -0.4, v.uv.y);
        return vec4f(0., 0., push * vec2f(-1., 1.) * (p.cover * seen));
    }
    if p.show > 33.5 {
        // Cut glass. Every plane shifts the picture by its own bit and stands still.
        let g = v.world.xz * 0.8 + vec2f(v.world.y * 0.45, -v.world.y * 0.45) + p.seed * 17.;
        let tilt = vec2f(noise(g), noise(g.yx + 5.)) - 0.5;
        let edge = smoothstep(1., 0.94, max(abs(v.uv.x), abs(v.uv.y)));
        return vec4f(tilt * (2. * edge * p.cover * seen), 0., 0.);
    }
    if p.show > 32.5 {
        // A thin lens along the front of the wave.
        let ring = smoothstep(0.72, 0.9, r) * smoothstep(1., 0.92, r);
        return vec4f(v.uv / max(r, 0.01) * vec2f(1., -1.) * (ring * p.cover * seen), 0., 0.);
    }
    let q = v.world.xz * 1.5 + vec2f(v.world.y * 0.8, -v.world.y * 1.5) + p.seed * 17.;
    let time = rows[3].x;
    let n = vec2f(noise(q + vec2f(0., time * 4.1)), noise(q.yx + vec2f(time * 3.7, 5.)))
        + 0.2 * vec2f(noise(q * 2.3 + vec2f(3., time * 7.)), noise(q.yx * 2.3 + vec2f(time * 6.4, 1.))) - 0.6;
    return vec4f(n * (smoothstep(1., 0.2, r) * p.cover * seen), 0., 0.);
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var pushed: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;
@group(0) @binding(3) var walls: texture_depth_multisampled_2d;
@group(0) @binding(4) var<storage, read> view: array<vec4f>;
struct Screen {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}
// Height of the picture at the usual zoom, in metres.
const USUAL: f32 = 11.3;
// How far a wind shifts the ground at most, in metres.
const DRIFT: f32 = 0.24;
// Only open ground gives way to a wind. Whatever stands on it stays as it is, see `ground` in ink.wgsl.
fn open_ground(at: vec2i) -> f32 {
    let last = vec2i(textureDimensions(scene)) - 1;
    return step(1.98, textureLoad(scene, clamp(at, vec2i(0), last), 0).a);
}
@fragment
fn bend(v: Screen) -> @location(0) vec4f {
    // Wind has two channels of its own.
    let both = textureSampleLevel(pushed, smooth_, v.uv, 0.);
    let size = vec2f(textureDimensions(scene));
    let pixel = vec2i(v.clip.xy);
    let still = textureLoad(scene, pixel, 0);
    if dot(both, both) < 1e-6 { return still; }
    // A shift is as long in the world at every zoom.
    let high = 2. / length(view[1].xyz);
    var nearer = USUAL / high;
    if abs(nearer - 1.) < 0.001 { nearer = 1.; }
    var far = clamp(both.xy, vec2f(-1.), vec2f(1.)) * 0.03 * min(nearer, 1.7);
    if dot(both.zw, both.zw) > 1e-6 && open_ground(pixel) > 0.5 {
        // It fades out toward everything that stands, or the ground tears there.
        let metre = size.y / high;
        var free = 0.;
        for (var i = 0; i < 24; i++) {
            let turn = f32(i) * 2.39996;
            let o = vec2f(cos(turn), sin(turn)) * (DRIFT * 1.15 * metre * f32(i + 1) / 24.);
            free += open_ground(pixel + vec2i(round(o)));
        }
        let push = both.zw * 0.24;
        let long = length(push);
        let drift = push * (DRIFT * tanh(long / DRIFT) / max(long, 1e-5) * smoothstep(0.45, 1., free / 24.) / high);
        let to = vec2i((v.uv + drift * vec2f(size.y / size.x, 1.)) * size);
        // Nor does the soft rim of what stands come along.
        var whole = 1.;
        for (var i = 0; i < 4; i++) {
            whole *= open_ground(to + vec2i(select(-2, 2, (i & 1) == 1), select(-2, 2, i > 1)));
        }
        far += drift * whole;
    }
    let uv = v.uv + far * vec2f(size.y / size.x, 1.);
    // Things that stand before the hot air do not smear into it.
    let here = textureLoad(walls, pixel, 0);
    let there = textureLoad(walls, clamp(vec2i(uv * size), vec2i(0), vec2i(size) - 1), 0);
    if there > here + 0.016 || all(far == vec2f(0.)) { return still; }
    return textureSampleLevel(scene, smooth_, uv, 0.);
}
