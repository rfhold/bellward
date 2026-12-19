#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings::view}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> tint: vec4<f32>;

struct Fragment {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput) -> Fragment {
    let front = abs(dot(view.world_from_view[2].xyz, normalize(in.world_normal)));
    let rim = pow(1.0 - clamp(front, 0.0, 1.0), 2.0);
    // Leave room for the keeper's own limbs, shield and cloak.
    let depth = in.position.z + 1.12 * view.clip_from_view[2][2];
    return Fragment(vec4(tint.rgb * (0.59 + rim), 0.21 + 0.43 * rim), depth);
}
