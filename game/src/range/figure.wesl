import bevy_pbr::render::mesh_functions::get_tag;

// Characters, what they wear and hold, and items on the ground. Written by src/range/figures.rs.
struct Owner {
    status: vec4f,   // hit flash, wet, frost, healing
    dye: vec4f,      // cloth color, for an animal below 0 and metres through its body; the brightness of plain cloth in the texture
    impact: vec4f,
    look: vec4f,     // heat or how much of a ghost shows, below 0; 1 for the player; 1 for a character; height of the floor
    water: vec4f,    // height of the water that it stands in, far below without any; only caves need it. Then force of a wind round oneself
    air: vec4f,      // force of a wind that takes hold of the cloth, and where the body stands
}
struct Slot {
    posed: mat4x4f,
    rest: mat4x4f,
}
struct Figures {
    rows: array<vec4f,44>,
    owners: array<Owner,203>,
    slots: array<Slot>,
}
@group(3) @binding(0) var<storage, read> figures: Figures;
@group(3) @binding(1) var paint: texture_2d<f32>;
@group(3) @binding(2) var ink: sampler;
struct Vertex {
    @invariant @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) n: vec3f,
    @location(2) world: vec3f,
    @location(3) rest: vec3f,
    @location(4) color: vec4f,
    @location(5) @interpolate(flat) owner: u32,
}
// Cloth in a wind. The tag says what hangs: 1 a cape, 2 a skirt, 3 hair. It swings up round the line it hangs
// from, and slides round the body where the wind pushes it in.
fn blown(v:vec3f, rest:vec3f, tag:u32) -> vec3f {
    let owner=figures.owners[tag>>24u];
    var to=v;
    if dot(owner.air.xy,owner.air.xy)>0.00001 { to=v+pushed(v,rest,tag); }
    if whirls(owner) { to+=whipped(v,rest,tag); }
    return to;
}
// A wind that somebody lets run over themselves. It has a sum of its own, so that no number of blows looks like it
// and no blow ends it.
fn whirls(owner:Owner) -> bool { return dot(owner.water.yz,owner.water.yz)>0.00001; }
fn whipped(v:vec3f, rest:vec3f, tag:u32) -> vec3f {
    let kind=(tag>>20u)&3u;
    let owner=figures.owners[tag>>24u];
    let force=min(length(owner.water.yz),0.75);
    let dir=normalize(owner.water.yz);
    let hang=max(vec4f(0.,1.40,0.98,1.68)[kind]-rest.y,0.);
    let u=min(hang/vec4f(1.,0.75,0.45,0.35)[kind],1.);
    let off=v.xz-owner.air.zw;
    let out=off/max(length(off),0.08);
    let into=max(-dot(dir,out),0.);
    let way=dir+out*into;
    let time=figures.rows[3].x;
    // The very hem flutters all round, whichever way the wind comes from.
    let wave=sin(time*33.+rest.x*12.+rest.z*9.)+0.7*sin(time*47.-rest.x*17.+rest.z*14.+2.);
    let flutter=vec3f(out.x,0.35,out.y)*(vec4f(0.,0.045,0.036,0.012)[kind]*u*u*u*wave*min(force*6.,1.));
    if kind==2u {
        // The skirt hangs and only leans. Turned up, one side of it would stand like a board.
        return flutter+vec3f(way.x,0.,way.y)*(0.05*u*u*min(force*2.,1.));
    }
    // Quick and uneven: runs of waves that cross, and little where the wind presses the cloth on.
    var idle=0.9*sin(time*29.-hang*9.+rest.x*10.+rest.z*7.)+0.7*sin(time*43.-hang*13.-rest.x*15.+rest.z*12.+1.);
    idle=mix(-0.6,idle,smoothstep(-0.5,0.5,dot(dir,out)));
    let angle=force*0.85*u*u*(1.+0.55*idle)*(1.-0.4*into);
    let deep=dot(off,dir)*u;
    let turned=vec2f(hang*sin(angle)-max(deep,0.)*(1.-cos(angle)),hang*(1.-cos(angle))+deep*sin(angle)*0.25);
    return vec3f(way.x*turned.x,turned.y,way.y*turned.x)+flutter;
}
fn pushed(v:vec3f, rest:vec3f, tag:u32) -> vec3f {
    let kind=(tag>>20u)&3u;
    let air=figures.owners[tag>>24u].air;
    let force=length(air.xy);
    let hang=max(vec4f(0.,1.40,0.98,1.68)[kind]-rest.y,0.);
    let u=min(hang/vec4f(1.,0.75,0.45,0.35)[kind],1.);
    let dir=air.xy/force;
    let off=v.xz-air.zw;
    let out=off/max(length(off),0.08);
    let into=max(-dot(dir,out),0.);
    let way=dir+out*into;
    let time=figures.rows[3].x;
    let flap=sin(hang*6.-time*34.+rest.x*5.)+0.4*sin(hang*11.-time*51.+rest.x*9.+2.);
    // A light draw takes only the loose end, here more and there less. A blow takes all of it.
    let blow=smoothstep(0.30,0.85,force);
    let idle=0.6*sin(time*5.3-hang*5.+rest.x*9.+rest.z*6.)+0.4*sin(time*8.9-hang*8.-rest.x*13.+rest.z*11.+1.);
    let top=vec4f(0.,0.55,0.34,0.50)[kind];
    let share=mix(0.85*u*u*(1.+0.55*idle),top+(0.85-top)*u,blow);
    // Its end never turns over, or the lining lies on top.
    // A skirt that is pressed onto the legs stays on them, or a knee comes through.
    let held=1.-select(0.4*into,0.92*smoothstep(0.,0.65,into),kind==2u);
    let angle=min(force,1.2)*share*held+0.08*flap*u*blow*min(force,1.)*min(held+0.3,1.);
    // What lies behind the body turns up with it, or the lining comes through the cloth.
    let deep=dot(off,dir)*u;
    let turned=vec2f(hang*sin(angle)-max(deep,0.)*(1.-cos(angle)),hang*(1.-cos(angle))+deep*sin(angle)*mix(0.25,1.,blow));
    return vec3f(way.x*turned.x,turned.y,way.y*turned.x);
}
fn windy(tag:u32) -> bool {
    let owner=figures.owners[tag>>24u];
    return ((tag>>20u)&3u)!=0u && (dot(owner.air.xy,owner.air.xy)>0.00001 || whirls(owner));
}
// The player behind a tree or a wall: one quiet color, and only where something at least a metre
// nearer to the camera covers them.
@vertex fn behind(@builtin(instance_index) instance: u32,
                  @location(0) p: vec3f, @location(4) idx: vec4u, @location(5) weights: vec4f) -> @builtin(position) vec4f {
    let at=idx+vec4u(get_tag(instance)&0xfffffu);
    var skin=figures.slots[at.x].posed*weights.x;
    if weights.x<1. {
        skin+=figures.slots[at.y].posed*weights.y+figures.slots[at.z].posed*weights.z+figures.slots[at.w].posed*weights.w;
    }
    var v=skin*vec4f(p,1.);
    if windy(get_tag(instance)) {
        var rest=figures.slots[at.x].rest*weights.x;
        if weights.x<1. {
            rest+=figures.slots[at.y].rest*weights.y+figures.slots[at.z].rest*weights.z+figures.slots[at.w].rest*weights.w;
        }
        v=vec4f(blown(v.xyz,(rest*vec4f(p,1.)).xyz,get_tag(instance)),1.);
    }
    // Far enough not to see one's own limbs through the body. An animal says how far that is.
    let dye=figures.owners[get_tag(instance)>>24u].dye;
    let near=select(1.,dye.y,dye.x<0.);
    return project(v+vec4f(normalize(figures.rows[2].xyz)*near,0.),figures.rows[0],figures.rows[1],figures.rows[2]);
}
@fragment fn silhouette()->@location(0) vec4f {
    return vec4f(0.105,0.235,0.270,1.);
}
@vertex fn vertex(@builtin(instance_index) instance: u32,
                  @location(0) p: vec3f, @location(1) n: vec3f, @location(2) color: vec4f,
                  @location(3) uv: vec2f, @location(4) idx: vec4u, @location(5) weights: vec4f) -> Vertex {
    // The tag holds the first slot and, in the top bits, the owner.
    let tag=get_tag(instance);
    let at=idx+vec4u(tag&0xfffffu);
    var skin=figures.slots[at.x].posed*weights.x;
    var rest=figures.slots[at.x].rest*weights.x;
    if weights.x<1. {
        skin+=figures.slots[at.y].posed*weights.y+figures.slots[at.z].posed*weights.z+figures.slots[at.w].posed*weights.w;
        rest+=figures.slots[at.y].rest*weights.y+figures.slots[at.z].rest*weights.z+figures.slots[at.w].rest*weights.w;
    }
    var v=skin*vec4f(p,1.);
    // Normals of a stretched or squashed item stay square to its surface.
    let x=skin[0].xyz;
    let y=skin[1].xyz;
    let z=skin[2].xyz;
    var normal=cross(y,z)*n.x+cross(z,x)*n.y+cross(x,y)*n.z;
    let still=(rest*vec4f(p,1.)).xyz;
    if windy(tag) {
        // The surface turns with the cloth: two short steps on it are blown too.
        let square=normalize(normal);
        let a=normalize(cross(square,select(vec3f(1.,0.,0.),vec3f(0.,1.,0.),abs(square.y)<0.7)))*0.02;
        let b=cross(square,a);
        let here=blown(v.xyz,still,tag);
        normal=cross(blown(v.xyz+a,still+a,tag)-here,blown(v.xyz+b,still+b,tag)-here)*2500.;
        v=vec4f(here,1.);
    }
    let clip=project(v,figures.rows[0],figures.rows[1],figures.rows[2]);
    return Vertex(clip,uv,normal,v.xyz,still,color,tag>>24u);
}
// Dusk light and water, as SUN, DEEP and FADE in ink.wgsl; key and fill are brighter on characters.
const SUN=vec3f(0.420,0.840,0.344);
const KEY=vec3f(0.72,0.74,1.16);
const FILL=vec3f(0.15,0.13,0.28);
const DEEP=vec3f(0.010,0.030,0.085);
const FADE=vec3f(0.52,0.36,0.20);
fn dusk(base:vec3f, n:vec3f, eye:vec3f, face:f32, gain:f32, rim:f32, open:f32) -> vec3f {
    // A soft front light keeps faces readable when the light comes from behind.
    let front=max(dot(n,normalize(eye+vec3f(0.,0.35,0.))),0.);
    let lit=0.62*max(dot(n,SUN),0.)+0.38*smoothstep(0.10,0.30,dot(n,SUN));
    return base*(FILL*(1.1+0.5*n.y)+KEY*(0.94*lit*open+0.34*front*(1.+0.4*face)*(0.45+0.55*open)))*gain
        +KEY*rim*(0.05+0.42*max(dot(n,normalize(SUN-eye*0.6)),0.));
}
fn mottled(p:vec3f) -> f32 {
    let i=floor(p);
    let f=fract(p);
    let u=f*f*(3.-2.*f);
    var sum=0.;
    for(var k=0;k<8;k++){
        let o=vec3f(f32(k&1),f32((k>>1)&1),f32((k>>2)&1));
        let q=i+o;
        let h=fract(sin(dot(q,vec3f(12.99,78.23,37.72)))*43758.5);
        let w=mix(1.-u,u,o);
        sum+=h*w.x*w.y*w.z;
    }
    return sum;
}
fn waterline(at:vec2f) -> f32 {
    let q=(at-vec2f(1.,-6.))/vec2f(4.65,3.55);
    if dot(q,q)>2. {return 2.;}
    let a=atan2(q.y,q.x);
    return length(q)/(1.+0.085*sin(3.*a+0.6)+0.055*cos(5.*a)+0.025*sin(9.*a+1.));
}
// Clear water tints what is below it. The surface draws a fine line on what stands up through it, not
// on what lies flat in it, like the cloak of someone who floats.
fn submerged(c:vec3f, p:vec3f, n:vec3f, water:f32) -> vec3f {
    var y=p.y;
    if figures.rows[3].w>2.5 {
        // Caves lie low, wet or dry. Only the rules know who stands in water there.
        y-=water;
        if y>=0.03 {return c;}
    } else if y>=0.03 || (waterline(p.xz)>=1. && y>-0.05) {
        // Outside the pond only what is well under the ground must be in the river or the sea.
        return c;
    }
    let keep=exp(-FADE*max(-y,0.)*1.3);
    let deep=c*keep+DEEP*(KEY*0.62+FILL)*(1.-keep);
    let upright=1.-smoothstep(0.35,0.75,abs(n.y));
    return mix(deep,KEY*0.40+FILL,0.42*upright*(1.-smoothstep(0.008,0.020,abs(y-0.006))));
}
// A few broad planes of moonlit sky, so that polished metal reads as metal without a glossy finish.
fn sheen(n:vec3f, eye:vec3f, base:vec3f, polish:f32) -> vec3f {
    let r=reflect(-eye,n);
    let moon=smoothstep(0.80,0.90,dot(r,SUN));
    let sky=smoothstep(0.10,0.55,r.y)*0.5+smoothstep(0.62,0.70,r.y)*0.5;
    return polish*(base*1.5+0.04)*(KEY*(1.15*moon+0.20*sky));
}
// A ghost keeps its painted planes, but pale. It ends above the ground.
fn faded(h:f32, side:f32) -> f32 {
    return smoothstep(0.04,0.62,h+0.05*side);
}
fn pale(c:vec3f, rim:f32) -> vec3f {
    let grey=dot(c,vec3f(0.2126,0.7152,0.0722));
    let level=0.10+0.62*pow(grey,0.62);
    return mix(vec3f(0.74,0.90,1.10)*level,c+0.10*level,0.50)+vec3f(0.10,0.15,0.20)*rim;
}
// Light on somebody who is being healed. They keep their colors: it shines at the chest, and once in a beat
// one gleam runs from there over the body.
fn soothed(base:vec3f, rest:vec3f, n:vec3f, eye:vec3f, rim:f32, face:f32, m:f32, gold:f32, time:f32) -> vec3f {
    let tint=mix(vec3f(0.36,0.86,0.36),vec3f(1.10,0.68,0.20),gold);
    let warm=mix(vec3f(0.92,0.86,0.36),vec3f(1.25,0.84,0.32),gold);
    let to=rest-vec3f(0.,1.16,0.);
    let far=length(to);
    let beat=fract(time/1.15);
    let front=0.45+0.55*max(dot(n,eye),0.);
    let heart=exp(-far*far*13.)*(0.80+0.20*cos(6.2832*beat))*(1.-0.7*face);
    let at=(far+0.05*sin(rest.x*5.+rest.z*4.)-1.45*beat)/0.10;
    let gleam=exp(-at*at)*(1.-beat)*(1.-0.5*face);
    return m*(warm*heart*front*(0.13+0.95*base)+tint*rim*(0.16+0.10*gold)*(1.-0.5*face)+mix(tint,warm,0.6)*gleam*(0.10+0.80*base+0.70*rim));
}
@fragment fn fragment(v:Vertex)->@location(0) vec4f {
    if from_moon() {return vec4f(dot(sky.sun,vec4f(v.world,1.)),0.,0.,1.);}
    let owner=figures.owners[v.owner];
    let status=owner.status;
    let dye=owner.dye;
    let impact=owner.impact;
    let heat=max(owner.look.x,0.);
    let body=step(1.5,v.color.a);
    let polish=v.color.a*(1.-body);
    var n=normalize(v.n);
    // Cloth that whips round shows its inside now and then. It takes the light like the outside, or it is a black hole.
    if whirls(owner) && dot(n,figures.rows[2].xyz)<0. { n=-n; }
    // Alpha is the amount of dye. The texture keeps folds and shade.
    let raw=textureSample(paint,ink,v.uv);
    let bright=dot(raw.rgb,vec3f(0.2126,0.7152,0.0722))/dye.w;
    let base=mix(v.color.rgb,mix(raw.rgb,dye.rgb*bright,raw.a),body);
    let h=v.rest.y;
    let fold=sin(atan2(v.rest.z,v.rest.x)*10.+h*3.6);
    let eye=normalize(figures.rows[2].xyz);
    let rim=pow(saturate(1.-abs(dot(n,eye))),3.);
    let moon=max(dot(n,vec3f(-0.52,0.69,0.49)),0.);
    let face=smoothstep(1.39,1.56,h)*body;
    // Height above the floor under the character.
    let above=v.world.y-owner.look.w;
    let raised=mix(0.62,smoothstep(0.03,1.13,above),owner.look.z);
    let key=0.66+0.33*owner.look.y+0.24*face+0.20*(1.-owner.look.z);
    // Slack of a metre, so that nobody stands in their own shadow.
    let sunlit=mix(0.12,1.,cover(v.world,1.));
    var c=dusk(base,n,eye,face,key,rim,sunlit)*(0.62+0.38*raised);
    c+=sheen(n,eye,base,polish);
    if RIM {
        // The sky behind the upper edges of a body. Dark creatures need it most; it keeps some of their
        // own color. People hardly take it, for a whole fold of a cloak would turn pale.
        let edge=pow(saturate(1.-abs(dot(n,eye))),3.)*smoothstep(-0.10,0.50,n.y);
        let dark=1.-0.80*smoothstep(0.03,0.26,dot(base,vec3f(0.2126,0.7152,0.0722)));
        let sky_edge=vec3f(0.27,0.33,0.56)*(0.45+2.4*base);
        c+=sky_edge*edge*dark*(0.40+0.60*sunlit)*select(0.30,1.5,dye.x<0.);
    }
    let time=figures.rows[3].x;
    if status.y>0. {
        // Wet cloth and hide are darker and a little cooler, with a soft shine where they face the moon.
        let sheen=pow(max(dot(n,normalize(eye+vec3f(-0.6,0.64,0.33))),0.),18.);
        let wet=smoothstep(-0.15,0.42,status.y-0.37*h+0.08*fold)*(1.-0.51*face);
        // It keeps the color of the cloth, or every second fold of a dark cloak turns into a pale stripe.
        let shine=vec3f(0.40,0.52,0.72)*sheen*(0.02+0.40*base)*smoothstep(-0.02,0.10,v.world.y);
        // An animal keeps its tone, or a crocodile would sink into the dark of the marsh.
        let tone=select(vec3f(0.58,0.66,0.76),vec3f(1.),dye.x<0.);
        c=mix(c,c*tone+shine,wet);
    }
    c+=vec3f(0.98,0.73,0.39)*rim*(0.03+0.16*owner.look.y)*raised;
    // A hit: the own colors light up with their shading, and the edge glows warm. Pale bodies take less.
    // The dark hide of an animal takes more, or nobody sees it. Pale stone in full light burns out less.
    let animal=step(dye.r,-0.5);
    let most=max(base.r,max(base.g,base.b));
    let dark=animal*(1.-smoothstep(0.08,0.32,most));
    let burnt=animal*(1.-dark)*smoothstep(0.55,1.10,max(c.r,max(c.g,c.b)));
    c+=status.x*dark*(base*vec3f(1.20,1.,0.80)*(0.8+2.4*moon)+base/max(most,0.03)*(0.025+0.05*moon)+vec3f(0.55,0.30,0.12)*rim);
    c+=status.x*(1.-0.6*burnt)*(base*vec3f(1.25,0.95,0.70)*(0.55+0.65*moon)*(1.-0.55*most)
        +vec3f(0.62,0.34,0.14)*rim*(1.-0.5*face)+vec3f(0.035,0.022,0.012));
    if status.w<1.5 {
        c+=status.w*vec3f(0.05,0.57,0.23)*(0.11+rim);
    } else {
        c+=soothed(base,v.rest,n,eye,rim,face,fract(status.w),step(3.5,status.w),time);
    }
    if heat>0. {
        let licking=sin(v.rest.x*18.+fold*2.-h*7.+time*12.)*0.5+0.5;
        let coal=smoothstep(0.12,0.62,h)*(1.-smoothstep(1.18,1.58,h));
        c+=heat*vec3f(1.28,0.18,0.018)*(0.12+0.88*coal)*(0.12+rim*1.39+0.47*licking*licking);
    }
    if status.z>0. {
        let band=sin(v.rest.z*17.+v.rest.x*9.+h*11.+fold)*0.087;
        let ice=smoothstep(0.,0.38,status.z-abs(h-0.97)*0.49+band);
        // The body stays solid. Its own colors show darker and colder through the ice.
        let grey=dot(c,vec3f(0.30,0.50,0.20));
        let cold=mix(c,vec3f(grey),0.35)*vec3f(0.50,0.68,0.88)+vec3f(0.006,0.018,0.034)*(0.5+moon);
        let pale=mix(c,vec3f(grey),0.35)*vec3f(0.84,0.95,1.06)+vec3f(0.010,0.020,0.028);
        var frozen=mix(cold,pale,face);
        if dye.r<0. {
            // On hide and scales it lies in sheets, thickest on dark animals, which would not show it.
            let sheet=smoothstep(0.34,0.56,mottled(v.rest*vec3f(4.1,3.3,4.1))+0.10*moon);
            let dim=1.-smoothstep(0.04,0.26,dot(base,vec3f(0.30,0.50,0.20)));
            let glaze=vec3f(0.075,0.195,0.300)*(0.45+1.1*moon)+vec3f(0.42,0.66,0.78)*rim;
            frozen=mix(frozen,glaze,(0.22+0.50*dim)*(0.35+0.65*sheet));
        }
        c=mix(c,frozen,ice);
    }
    var lamp=vec3f(0.);
    // Light of open fire, which has almost no blue. Lamps and other spells have more.
    var blaze=0.;
    for(var i=0u;i<u32(figures.rows[3].z);i++){
        let span=figures.rows[4+2*i];
        let light=figures.rows[5+2*i];
        let delta=v.world.xz-span.xy;
        let d=span.zw-span.xy;
        let to=delta-d*saturate(dot(delta,d)/max(dot(d,d),0.0001));
        let dist=select(length(to),length(delta)-span.z,light.w<0.);
        let dir=normalize(vec3f(-to.x,1.28-above+0.001,-to.y));
        let incidence=max(dot(n,dir),0.);
        let shine=pow(max(dot(n,normalize(dir+eye)),0.),20.);
        let near=exp2(-2.5*dist*dist/(light.w*light.w));
        blaze+=light.r*near*smoothstep(9.,18.,light.r/max(light.b,0.001));
        lamp+=light.rgb*near*(0.018+base*0.27+incidence*(0.22+base*1.75)+shine*(0.29+status.y+0.5*polish));
    }
    for(var i=0u;i<u32(sky.info.x);i++){
        let lantern=sky.lamps[i];
        let to=lantern.xyz-v.world;
        let dist=dot(to,to);
        if dist>30. {continue;}
        let incidence=max(dot(n,to/sqrt(max(dist,0.0001))),0.);
        lamp+=vec3f(1.16,0.62,0.27)*abs(lantern.w)*exp2(-0.42*dist)*(0.018+base*0.27+incidence*(0.14+base*1.5));
    }
    lamp+=windows(v.world,n)*(0.018+base*1.5)+molten(v.world,n)*base*1.5;
    // Eyes that look into a fire lose the blue of dusk. Without this, red cloth turns pink.
    let red=saturate(3.*(base.r-base.b)/max(base.r,0.05));
    c*=mix(vec3f(1.),vec3f(0.62,0.50,0.30),saturate(blaze)*red);
    // Close to a flame, white hair and pale cloth level off before they lose their planes.
    let full=c+lamp;
    let peak=max(full.r,max(full.g,full.b));
    let cap=0.70+0.35*(1.-exp((0.70-max(peak,0.70))/0.35));
    c+=lamp*min(1.,cap/max(peak,0.001));
    if impact.w>0. {
        let sweep=sin(12.*h-figures.rows[3].x*8.+4.*fold+v.rest.z*14.);
        let veil=smoothstep(0.09,0.74,h)*(1.-0.85*face);
        let edgeLight=0.047+rim*1.72+0.37*pow(0.5+0.5*sweep,4.);
        c+=impact.rgb*impact.w*veil*edgeLight;
    }
    let ghost=-owner.look.x;
    if ghost>0. && dye.r<0. {
        return vec4f(submerged(c,v.world,n,owner.water.x),ghost);
    }
    if ghost>0. {
        let a=ghost*faded(above,sin(v.rest.x*21.)*cos(v.rest.z*17.));
        if a<0.03 {discard;}
        return vec4f(pale(c,rim),a);
    }
    return vec4f(submerged(c,v.world,n,owner.water.x),1.);
}
