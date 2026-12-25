// What buildings do to the light: the moon's shadow map and the lamps. Written by src/range/sky.rs.
struct Sky {
    right: vec4f,   // place to -1..1 in the map
    up: vec4f,
    sun: vec4f,     // place to metres toward the moon
    info: vec4f,    // number of lamps, 1 with a map, texels across, seconds
    ground: vec4f,  // low corner of the ground map, then texels per metre and the number of lamps on posts, which come first
    lamps: array<vec4f,88>, // place, then strength; negative indoors
}
@group(3) @binding(3) var<storage, read> sky: Sky;
@group(3) @binding(4) var moon: texture_2d<f32>;
// 0 where a building stands between here and the moon. `slack` is how far a caster must be away.
fn cover(p:vec3f, slack:f32) -> f32 {
    if sky.info.y<0.5 {return 1.;}
    let v=vec4f(p,1.);
    let q=vec2f(dot(sky.right,v),dot(sky.up,v));
    if max(abs(q.x),abs(q.y))>0.995 {return 1.;}
    let at=(q*vec2f(0.5,-0.5)+0.5)*sky.info.z-0.5;
    let base=vec2i(floor(at));
    let f=fract(at);
    // Three texels wide, so edges are soft and show no steps. A wide look needs more slack.
    let own=dot(sky.sun,v)+slack+2.4/(length(sky.right.xyz)*sky.info.z);
    let x=vec4f(1.-f.x,1.,1.,f.x);
    let y=vec4f(1.-f.y,1.,1.,f.y);
    var sum=0.;
    for(var j=0;j<4;j++) {
        var row=vec4f(0.);
        for(var i=0;i<4;i++) {row[i]=step(textureLoad(moon,base+vec2i(i-1,j-1),0).r,own);}
        sum+=dot(row,x)*y[j];
    }
    return sum/9.;
}
// Distances in metres to paths, gravel, mulch and buildings, see src/build/land.rs.
@group(3) @binding(5) var ground: texture_2d<f32>;
fn land(p:vec2f) -> vec4f {
    let at=(p-sky.ground.xy)*sky.ground.z-0.5;
    let base=vec2i(floor(at));
    let size=vec2i(textureDimensions(ground));
    if min(base.x,base.y)<0 || base.x+1>=size.x || base.y+1>=size.y {return vec4f(4.);}
    let f=fract(at);
    let a=mix(textureLoad(ground,base,0),textureLoad(ground,base+vec2i(1,0),0),f.x);
    let b=mix(textureLoad(ground,base+vec2i(0,1),0),textureLoad(ground,base+vec2i(1,1),0),f.x);
    return mix(a,b,f.y);
}
// Lamps of buildings on open ground, as strong and wide as the lanterns of the training grounds.
fn hearth(p:vec3f) -> vec3f {
    var sum=0.;
    for(var i=0u;i<u32(sky.info.x);i++) {
        let lamp=sky.lamps[i];
        let to=lamp.xz-p.xz;
        let far=dot(to,to)/select(7.5,12.5,f32(i)<sky.ground.w);
        sum+=max(lamp.w,0.)*(0.82*exp2(-2.6*far)+0.18*exp2(-0.53*far));
    }
    return vec3f(1.16,0.62,0.27)*sum*1.64;
}
