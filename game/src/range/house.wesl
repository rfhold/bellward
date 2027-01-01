// Buildings. houses.rs puts the scene, spill, grain and Lantern dusk parts of ink.wgsl before
// this text, so walls stand in the same light as the ground.
struct Wall {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) @interpolate(flat) matter: f32, // see BUILT, STRAW, SPLIT, GROUND and LEAF in src/build/shape.rs
    @location(4) @interpolate(flat) run: vec2f, // the way straw and split wood run down their slope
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
    let turn=(round(n.w*127.)-8.)*0.7853982;
    let run=(place*vec4f(cos(turn),0.,sin(turn),0.)).xz;
    return Wall(clip,v.xyz,normal,color,n.w,run);
}
// Short straight strokes that taper toward the eave, in groups with quiet straw between them, and
// moss in the shade.
fn straw(base:vec3f, p:vec3f, run:vec2f) -> vec3f {
    let at=vec2f(dot(p.xz,vec2f(-run.y,run.x)),dot(p.xz,run)-p.y);
    var color=base;
    for(var k=0;k<2;k++) {
        let size=select(vec2f(0.060,0.75),vec2f(0.095,1.25),k==1);
        let q=at/size+f32(k)*17.3;
        let row=q.y+7.*grain(vec2f(floor(q.x),3.+f32(k)));
        let luck=grains(vec2f(floor(q.x),floor(row)));
        let t=fract(row);
        // Wide where the stroke starts, a point where it ends.
        let half=0.42*smoothstep(0.,0.06,t)*(1.-smoothstep(0.25,0.55+0.4*luck.y,t));
        let soft=max(fwidth(q.x),0.02);
        let on=(1.-smoothstep(half-soft,half+soft*0.3,abs(fract(q.x)-0.5)))*step(0.02,half);
        let group=smoothstep(0.42,0.62,brush(at*vec2f(1.5,0.7)+f32(k)*9.+3.));
        let there=step(luck.x,0.16+0.60*group);
        color*=1.+on*there*select(-0.12,0.12,luck.z>0.5);
    }
    let blot=brush(p.xz*0.42+2.7);
    let shade=smoothstep(0.1,-0.2,dot(run,SUN.xz));
    return mix(color,color*vec3f(0.74,0.86,0.70),shade*smoothstep(0.35,1.0,blot));
}
// Long cuts down the grain of split wood: few, dark, and never across a whole roof.
fn grained(base:vec3f, p:vec3f, run:vec2f) -> vec3f {
    let at=vec2f(dot(p.xz,vec2f(-run.y,run.x)),dot(p.xz,run)-p.y);
    let q=at/vec2f(0.105,0.8);
    let row=q.y+5.*grain(vec2f(floor(q.x),11.));
    let luck=grains(vec2f(floor(q.x),floor(row)));
    let t=fract(row);
    let half=0.20*smoothstep(0.,0.3,t)*(1.-smoothstep(0.5,0.95,t));
    let soft=max(fwidth(q.x),0.03);
    let on=(1.-smoothstep(half-soft,half+soft*0.3,abs(fract(q.x)-0.5)))*step(0.03,half);
    return base*(1.-0.34*on*step(luck.x,0.42));
}
// Fire and candles. They have a height, so a table shades the floor side of itself.
fn lamps(p:vec3f, n:vec3f) -> vec3f {
    var sum=0.;
    for(var i=0u;i<u32(sky.info.x);i++) {
        let lamp=sky.lamps[i];
        let to=lamp.xyz-p;
        let far=dot(to,to);
        // No light from there. Most lamps of a large house are farther than this.
        if far>=42.25 {continue;}
        let d=sqrt(far);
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
        // A pane seen from the side is a sliver behind its frame, and would break into bright dots.
        let glow=abs(vec3f(v.color.a)-vec3f(0.55,0.30,0.20)); // lit, dim and cold, see wall.rs
        let pane=1.-step(0.015,min(glow.x,min(glow.y,glow.z)));
        let seen=mix(1.,smoothstep(0.24,0.45,abs(dot(n,eye))),pane);
        return vec4f(distance_of(base*(0.5+2.6*v.color.a)*mix(0.12,1.,seen),p,vec3f(0.)),1.);
    }
    if v.matter>0.12 {base=grained(base,p,v.run);}
    else if v.matter>0.05 {base=straw(base,p,v.run);}
    // Rain throws soil against the foot of walls and posts.
    let splash=1.-smoothstep(0.04,0.46,p.y+0.42*(brush(vec2f(p.x+p.z,p.x-p.z)*1.6+p.y*2.)-0.4));
    base=mix(base,SOIL*1.25,0.62*splash*(1.-smoothstep(0.4,0.6,abs(n.y))));
    let facing=dot(n,SUN);
    let tone=steps(facing)+0.10*facing;
    let shaft=mix(0.78,1.,lit(p.xz-SUN.xz/SUN.y*p.y));
    // What looks away from the moon stands in its own shade.
    var shadow=0.16;
    if facing>0. {shadow=mix(0.16,1.,cover(p+n*0.07,0.05));}
    var moonlight=KEY*tone*shaft*shadow*1.25+(FILL+KEY*0.10)*(0.80+0.36*n.y);
    // The sky lifts walls that stand away from the moon, so that a back still has its drawing.
    moonlight+=FILL*0.34*(1.-smoothstep(0.2,0.7,abs(n.y)))*smoothstep(0.25,-0.35,facing);
    // Moonlight on walls is greyer than on turf, as on the boulders.
    moonlight=mix(moonlight,vec3f(0.92,0.97,1.12)*dot(moonlight,vec3f(0.3,0.5,0.2)),0.72)*1.25;
    let foot=0.72+0.28*smoothstep(-0.05,0.7,p.y);
    // Broad strokes: every wall is a little warmer here and a little darker there.
    let stroke=brush(askew(p.xz+p.y*vec2f(0.6,0.35))*0.8+4.);
    base*=mix(vec3f(0.86,0.90,0.97),vec3f(1.12,1.08,1.00),stroke);
    let warm=lamps(p,n)+windows(p,n)+molten(p,n)+pool(spill(p))*max(0.30,0.5+0.5*dot(n,eye))*0.8;
    let held=nestled(p,n);
    return vec4f(distance_of((base*moonlight*foot+base*warm)*held,p,vec3f(0.)),1.);
}
