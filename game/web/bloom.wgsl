@group(0) @binding(0) var linear: sampler;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var veil: texture_2d<f32>;
struct Pixel {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn screen(@builtin(vertex_index) i:u32) -> Pixel {
    let p = vec2f(f32(i&1u),f32(i>>1u))*2.;
    return Pixel(vec4f(p*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),p);
}
fn blur(uv:vec2f, axis:vec2f, extract:bool)->vec3f {
    var sum=vec3f(0.);
    var weight=0.;
    for (var j=-7;j<=7;j++){
        let u=f32(j);
        let w=exp(-u*u*0.058);
        var value=textureSample(source,linear,uv+axis*u).rgb;
        if extract {
            let threshold=smoothstep(0.57,1.25,max(value.x,max(value.y,value.z)));
            value *= threshold;
        }
        sum+=value*w;
        weight+=w;
    }
    return sum/weight;
}
@fragment
fn horizontal(v:Pixel)->@location(0) vec4f {
    let dx=1.46/f32(textureDimensions(source).x);
    return vec4f(blur(v.uv,vec2f(dx,0.),true),1.);
}
@fragment
fn vertical(v:Pixel)->@location(0) vec4f {
    let dy=0.73/f32(textureDimensions(source).y);
    return vec4f(blur(v.uv,vec2f(0.,dy),false),1.);
}
@fragment
fn composite(v:Pixel)->@location(0) vec4f {
    let col=textureSample(source,linear,v.uv).rgb;
    let haze=textureSample(veil,linear,v.uv).rgb;
    let xy=v.uv*2.-1.;
    let vig=1.-0.16*smoothstep(0.48,1.65,dot(xy,xy));
    let scene=max(vec3f(0.),col+haze*0.25)*vig;
    return vec4f(pow(scene,vec3f(0.46)),1.);
}
