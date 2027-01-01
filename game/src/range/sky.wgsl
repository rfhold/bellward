// What buildings do to the light: the moon's shadow map and the lamps. Written by src/range/sky.rs.
struct Sky {
    right: vec4f,   // place to -1..1 in the map
    up: vec4f,
    sun: vec4f,     // place to metres toward the moon
    info: vec4f,    // number of lamps, 1 with a map, texels across, seconds
    ground: vec4f,  // low corner of the ground map, then texels per metre and the number of lamps on posts, which come first
    lamps: array<vec4f,88>, // place, then strength; negative indoors
    glows: vec4f,   // number of lit windows, 1 where the lava flows; see src/range/glows.rs
    // Of a lit window: place and strength; way out in x and z, with half its width in y; how far it is to
    // the next room on its storey and on those below, and the height of its floor.
    panes: array<vec4f,72>,
}
@group(3) @binding(3) var<storage, read> sky: Sky;
@group(3) @binding(4) var moon: texture_2d<f32>;
@group(3) @binding(6) var near_moon: sampler;
// For 8 by 8 texels of the map: how high the highest and the lowest thing in and next to them is, then
// the highest and the lowest within half a metre. See nearby.wgsl.
@group(3) @binding(7) var nearby: texture_2d<f32>;
// 0 where a building stands between here and the moon. `slack` is how far a caster must be away.
fn cover(p:vec3f, slack:f32) -> f32 {
    if SOFT {return softly(p,slack);}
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
// Four texels of the map at once: the ones to the right of and below `base`, in the order of
// textureGather.
fn four(base:vec2f) -> vec4f {
    return textureGather(0,moon,near_moon,(base+1.)/sky.info.z);
}
// The moon's shadow: firm at the foot of what throws it, softer the farther away that is. It weighs
// every texel around the place, so that thin things far above keep their shape and show no grain.
fn softly(p:vec3f, slack:f32) -> f32 {
    if sky.info.y<0.5 {return 1.;}
    let v=vec4f(p,1.);
    let q=vec2f(dot(sky.right,v),dot(sky.up,v));
    if max(abs(q.x),abs(q.y))>0.99 {return 1.;}
    let at=(q*vec2f(0.5,-0.5)+0.5)*sky.info.z-0.5;
    let base=floor(at);
    let f=at-base;
    let metre=length(sky.right.xyz)*sky.info.z*0.5;
    let own=dot(sky.sun,v)+slack+1.2/metre;
    // A wide look on slanting ground needs more slack, or the ground shades itself.
    let level=own+1.4/metre;
    // Heights as distances toward the moon. A look reaches 3 texels to each side, where flat ground lies
    // that much nearer to the moon or farther from it.
    let around=(textureLoad(nearby,vec2i(base)/8,0).rg-p.y)/sky.sun.y;
    let tilt=4.3*length(sky.sun.xz)/(sky.sun.y*metre)+0.015;
    if around.x+tilt<own-dot(sky.sun,v) {return 1.;}
    if around.y-tilt>level-dot(sky.sun,v) {return 0.;}
    // Only what is near enough to be firm all over: the texels in the middle say it all.
    let near_only=around.x+tilt-(own-dot(sky.sun,v))<0.25;
    let wide_by=select(3,2,near_only);
    var firm=0.;
    var soft=0.;
    var all=0.;
    var far=0.;
    for(var j=0;j<wide_by;j++) {
        for(var i=0;i<wide_by;i++) {
            let corner=vec2f(f32(2*i+1-wide_by),f32(2*j+1-wide_by));
            let high=four(base+corner);
            let x=abs(corner.x+vec4f(0.,1.,1.,0.)-f.x);
            let y=abs(corner.y+vec4f(1.,1.,0.,0.)-f.y);
            let near=saturate(2.-x)*saturate(2.-y);
            let a=saturate(1.-x*x/9.);
            let b=saturate(1.-y*y/9.);
            let wide=a*a*b*b;
            let over=select(vec4f(0.),wide,high>vec4f(level));
            firm+=dot(near,step(high,vec4f(own)));
            soft+=dot(over,vec4f(1.));
            all+=dot(wide,vec4f(1.));
            far+=dot(over,min(high-own,vec4f(8.)));
        }
    }
    if near_only {return firm/9.;}
    return mix(firm/9.,1.-soft/all,smoothstep(0.25,2.2,far/max(soft,0.001)));
}
// How open a place is to the sky close by: less where something stands or lies on it. 1 is open.
fn nestled(p:vec3f, n:vec3f) -> f32 {
    let facing=dot(n,normalize(sky.sun.xyz));
    // Not on walls: what touches them is seen from the side, and the map knows it from above only.
    if !CONTACT || sky.info.y<0.5 || facing<0.2 || n.y<0.5 {return 1.;}
    let v=vec4f(p,1.);
    let q=vec2f(dot(sky.right,v),dot(sky.up,v));
    if max(abs(q.x),abs(q.y))>0.96 {return 1.;}
    let at=(q*vec2f(0.5,-0.5)+0.5)*sky.info.z-0.5;
    let half=1./length(sky.right.xyz);
    let metre=sky.info.z*0.5/half;
    let own=dot(sky.sun,v);
    // How the surface itself rises toward the moon along the two sides of the map.
    let rise=vec2f(dot(n,sky.right.xyz),-dot(n,sky.up.xyz))*half/facing;
    let level=vec2f(0.,-sky.up.y*half/sky.sun.y);
    let around=(textureLoad(nearby,vec2i(at)/8,0).ba-p.y)/sky.sun.y;
    let slant=0.5*distance(rise,level);
    // Nothing stands close, or all there is hangs too high to touch.
    if around.x+slant<0.065 || around.y-slant>1.315 {return 1.;}
    var sum=0.;
    for(var i=0;i<LOOKS;i++) {
        // Closer together near the middle, so that a leg counts as much as the wall behind it.
        let far=(f32(i)+0.5)/f32(LOOKS);
        let a=f32(i)*2.3999632;
        let off=far*0.5*vec2f(cos(a),sin(a));
        let spot=at+off*metre;
        let base=floor(spot);
        let f=spot-base;
        let above=four(base)-own+dot(rise,off);
        // What is high above throws a shadow but does not touch.
        let held=smoothstep(vec4f(0.08),vec4f(0.22),above)*(1.-smoothstep(vec4f(0.60),vec4f(1.30),above));
        sum+=mix(mix(held.w,held.z,f.x),mix(held.x,held.y,f.x),f.y)*(1.-0.75*far*far);
    }
    // Full early and never deep: a leg shows, and a flight of steps does not turn into dark bands.
    return 1.-0.38*smoothstep(0.,0.26,sum/f32(LOOKS));
}
const LOOKS=8;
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
// What lit windows throw before them: a patch on the ground, light on what faces them, and a faint ring
// on their own wall.
fn windows(p:vec3f, n:vec3f) -> vec3f {
    var sum=0.;
    for(var i=0u;i<u32(sky.glows.x);i++) {
        let pane=sky.panes[3u*i];
        let way=sky.panes[3u*i+1u];
        let to=pane.xyz-p;
        let far=dot(to,to);
        let before=-dot(to.xz,way.xz);
        if far>36. || before<-0.25 {continue;}
        let ends=sky.panes[3u*i+2u];
        if before>select(ends.x,ends.y,p.y<ends.z-0.05) {continue;}
        let d=sqrt(far);
        let end=1.-far/36.;
        let lands=0.12+0.88*max(dot(n,to)/max(d,0.01),0.);
        let b=max(before,0.);
        // Near the wall the patch keeps the width of its window. Farther out it runs into a soft pool.
        let aside=abs(to.x*way.z-to.z*way.x)-way.y-0.30*b;
        let shape=mix(1.,0.12+1.16*(1.-smoothstep(-0.18-0.40*b,0.18+0.40*b,aside)),exp(-0.35*b*b));
        sum+=pane.w*(6.2*b/(0.4+d)*lands*end*end/(0.9+far)*shape
            +0.42*exp2(-3.*far)*(1.-smoothstep(0.15,0.5,before)));
    }
    // A ledge right under a window levels off before it turns white.
    let over=max(sum-0.9,0.);
    return vec3f(1.16,0.62,0.27)*(sum-over+0.7*over/(0.7+over));
}
// Lava lights the faces that look at it, and no others: tops and backs keep their own color. Multiply it
// with the color of what it falls on, or dark stone turns pale.
fn molten(p:vec3f, n:vec3f) -> vec3f {
    if sky.glows.y<0.5 || p.y<-2. || any(p.xz<STREAM_BOX.xy) || any(p.xz>STREAM_BOX.zw) {return vec3f(0.);}
    var best=1000.;
    var to=vec2f(0.);
    for(var i=0;i<9;i++) {
        let a=STREAM[i]-p.xz;
        let d=STREAM[i+1]-STREAM[i];
        let q=a+d*saturate(-dot(a,d)/dot(d,d));
        let far=dot(q,q);
        if far<best {best=far;to=q;}
    }
    let middle=sqrt(best);
    // Metres from the bank, as in src/terrain/area.rs, negative in the stream.
    let bank=middle-1.65-0.45*sin(p.x*0.63+p.z*0.23);
    if bank>6. {return vec3f(0.);}
    // The nearest lava lies a little beyond the bank. What stands in the stream has it on all sides.
    let way=normalize(vec3f(to/max(middle,0.01)*(max(bank,0.)+0.6),-0.1-max(p.y,0.)).xzy);
    let lands=mix(max(dot(n,way),0.),saturate(0.55-0.75*n.y),smoothstep(0.5,-0.7,bank));
    let breath=0.94+0.06*sin(sky.info.w*1.1+p.x*0.5-p.z*0.4);
    let end=saturate(1.-bank/6.);
    return vec3f(1.45,0.29,0.03)*3.*lands*breath*end*exp(-max(bank,0.)/1.5-max(p.y,0.)/1.1);
}
