// Buildings. houses.rs puts the scene, spill, grain and Lantern dusk parts of web/ink.wgsl before
// this text, so walls stand in the same light as the ground.
struct Wall {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) @interpolate(flat) matter: f32, // see BUILT, GROUND and LEAF in src/build/shape.rs
}
@vertex fn vertex(@builtin(instance_index) instance: u32,
                  @location(0) p: vec3f, @location(1) n: vec4f, @location(2) color: vec4f) -> Wall {
    let place=get_world_from_local(instance);
    var v=place*vec4f(p,1.);
    if n.w>0.9 {
        // Leaves keep how far they lean in the last byte of their color.
        let time=sky.info.w;
        let gust=0.5+0.5*sin(time*0.6-v.x*0.35-v.z*0.2);
        v.x+=color.a*2.*(0.03+0.09*gust)*sin(time*1.7+v.x*1.3+v.z*0.9);
        v.z+=color.a*2.*0.05*gust*sin(time*2.3+v.x*0.7);
    }
    let normal=(place*vec4f(n.xyz,0.)).xyz;
    var clip=project(v,scene.row[0],scene.row[1],scene.row[2]);
    // Where faces of two parts lie in one plane, always the same one is in front.
    if !from_moon() {clip.z+=f32(get_tag(instance))*0.000002;}
    // The top of a high tower would reach in front of the near plane, so depth is pressed together there.
    if !from_moon() && clip.z>0.9 {clip.z=1.-0.1*exp((0.9-clip.z)*10.);}
    return Wall(clip,v.xyz,normal,color,n.w);
}
// Fire and candles. They have a height, so a table shades the floor side of itself.
fn lamps(p:vec3f, n:vec3f) -> vec3f {
    var sum=0.;
    for(var i=0u;i<u32(sky.info.x);i++) {
        let lamp=sky.lamps[i];
        let to=lamp.xyz-p;
        let d=length(to);
        let reach=saturate(1.-d/6.5);
        let faces=0.12+0.88*max(dot(n,to/max(d,0.001)),0.);
        sum+=abs(lamp.w)*faces*reach*reach/(0.45+0.55*d*d);
    }
    return vec3f(1.,0.55,0.235)*sum*3.4;
}
@fragment fn fragment(v:Wall)->@location(0) vec4f {
    let p=v.world;
    if from_moon() {return vec4f(dot(sky.sun,vec4f(p,1.)),0.,0.,1.);}
    let eye=normalize(scene.row[2].xyz);
    let n=normalize(v.normal);
    var base=pow(v.color.rgb,vec3f(2.2));
    if v.matter>0.9 {return vec4f(vista(p,base,146,0.,n),1.);}
    if v.matter>0.3 {return vec4f(vista(p,base,145,0.,n),1.);}
    if v.color.a>0.02 {
        // Flames, and windows with a light behind them.
        return vec4f(distance_of(base*(0.5+2.6*v.color.a),p,vec3f(0.)),1.);
    }
    // Rain throws soil against the foot of walls and posts.
    let splash=1.-smoothstep(0.04,0.46,p.y+0.42*(brush(vec2f(p.x+p.z,p.x-p.z)*1.6+p.y*2.)-0.4));
    base=mix(base,SOIL*1.25,0.62*splash*(1.-smoothstep(0.4,0.6,abs(n.y))));
    let facing=dot(n,SUN);
    let tone=steps(facing)+0.10*facing;
    let shaft=mix(0.78,1.,lit(p.xz-SUN.xz/SUN.y*p.y));
    let shadow=mix(0.16,1.,cover(p+n*0.07,0.05));
    var moonlight=KEY*tone*shaft*shadow*1.25+(FILL+KEY*0.10)*(0.80+0.36*n.y);
    // Moonlight on walls is greyer than on turf, as on the boulders.
    moonlight=mix(moonlight,vec3f(0.92,0.97,1.12)*dot(moonlight,vec3f(0.3,0.5,0.2)),0.72)*1.25;
    let foot=0.72+0.28*smoothstep(-0.05,0.7,p.y);
    let warm=lamps(p,n)+pool(spill(p))*max(0.30,0.5+0.5*dot(n,eye))*0.8;
    return vec4f(distance_of(base*moonlight*foot+base*warm,p,vec3f(0.)),1.);
}
