import bevy_pbr::render::mesh_functions::get_tag;

// Characters, what they wear and hold, and items on the ground. Written by src/range/figures.rs.
struct Owner {
    status: vec4f,   // hit flash, wet, frost, healing
    dye: vec4f,      // cloth color, for an animal below 0 and metres through its body; the brightness of plain cloth in the texture
    impact: vec4f,
    look: vec4f,     // heat or how much of a ghost shows, below 0; 1 for the player; 1 for a character; height of the floor
}
struct Slot {
    posed: mat4x4f,
    rest: mat4x4f,
}
struct Figures {
    rows: array<vec4f,28>,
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
// The player behind a tree or a wall: one quiet color, and only where something at least a metre
// nearer to the camera covers them.
@vertex fn behind(@builtin(instance_index) instance: u32,
                  @location(0) p: vec3f, @location(4) idx: vec4u, @location(5) weights: vec4f) -> @builtin(position) vec4f {
    let at=idx+vec4u(get_tag(instance)&0xffffffu);
    var skin=figures.slots[at.x].posed*weights.x;
    if weights.x<1. {
        skin+=figures.slots[at.y].posed*weights.y+figures.slots[at.z].posed*weights.z+figures.slots[at.w].posed*weights.w;
    }
    let v=skin*vec4f(p,1.);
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
    let at=idx+vec4u(tag&0xffffffu);
    var skin=figures.slots[at.x].posed*weights.x;
    var rest=figures.slots[at.x].rest*weights.x;
    if weights.x<1. {
        skin+=figures.slots[at.y].posed*weights.y+figures.slots[at.z].posed*weights.z+figures.slots[at.w].posed*weights.w;
        rest+=figures.slots[at.y].rest*weights.y+figures.slots[at.z].rest*weights.z+figures.slots[at.w].rest*weights.w;
    }
    let v=skin*vec4f(p,1.);
    // Normals of a stretched or squashed item stay square to its surface.
    let x=skin[0].xyz;
    let y=skin[1].xyz;
    let z=skin[2].xyz;
    let normal=cross(y,z)*n.x+cross(z,x)*n.y+cross(x,y)*n.z;
    let clip=project(v,figures.rows[0],figures.rows[1],figures.rows[2]);
    return Vertex(clip,uv,normal,v.xyz,(rest*vec4f(p,1.)).xyz,color,tag>>24u);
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
fn waterline(at:vec2f) -> f32 {
    let q=(at-vec2f(1.,-6.))/vec2f(4.65,3.55);
    if dot(q,q)>2. {return 2.;}
    let a=atan2(q.y,q.x);
    return length(q)/(1.+0.085*sin(3.*a+0.6)+0.055*cos(5.*a)+0.025*sin(9.*a+1.));
}
// Clear water tints what is below it and draws a pale line at the surface.
fn submerged(c:vec3f, p:vec3f) -> vec3f {
    // Outside the pond only what is well under the ground must be in the river or the sea.
    if p.y>=0.03 || (waterline(p.xz)>=1. && p.y>-0.05) {return c;}
    let keep=exp(-FADE*max(-p.y,0.)*1.3);
    let deep=c*keep+DEEP*(KEY*0.62+FILL)*(1.-keep);
    return mix(deep,KEY*0.55+FILL,0.55*(1.-smoothstep(0.010,0.020,abs(p.y-0.006))));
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
@fragment fn fragment(v:Vertex)->@location(0) vec4f {
    if from_moon() {return vec4f(dot(sky.sun,vec4f(v.world,1.)),0.,0.,1.);}
    let owner=figures.owners[v.owner];
    let status=owner.status;
    let dye=owner.dye;
    let impact=owner.impact;
    let heat=max(owner.look.x,0.);
    let body=step(1.5,v.color.a);
    let polish=v.color.a*(1.-body);
    let n=normalize(v.n);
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
    let time=figures.rows[3].x;
    if status.y>0. {
        let runoff=sin(v.rest.x*47.+v.rest.z*29.+h*2.8+fold*0.54);
        let bead=pow(saturate(0.5+0.5*runoff),8.)*pow(0.5+0.5*sin(h*23.+time*10.+fold*2.),6.);
        let sheen=pow(max(dot(n,normalize(eye+vec3f(-0.6,0.64,0.33))),0.),24.);
        let wet=smoothstep(-0.15,0.42,status.y-0.37*h+0.08*fold)*(1.-0.51*face);
        let reflected=vec3f(0.43,0.79,1.03)*(rim*0.27+sheen*0.58+0.52*bead);
        c=mix(c,c*vec3f(0.36,0.54,0.68)+reflected,wet);
    }
    c+=vec3f(0.98,0.73,0.39)*rim*(0.03+0.16*owner.look.y)*raised+status.x*vec3f(0.77,0.17,0.065);
    c+=status.w*vec3f(0.05,0.57,0.23)*(0.11+rim);
    if heat>0. {
        let licking=sin(v.rest.x*18.+fold*2.-h*7.+time*12.)*0.5+0.5;
        let coal=smoothstep(0.12,0.62,h)*(1.-smoothstep(1.18,1.58,h));
        c+=heat*vec3f(1.28,0.18,0.018)*(0.12+0.88*coal)*(0.12+rim*1.39+0.47*licking*licking);
    }
    if status.z>0. {
        let band=sin(v.rest.z*17.+v.rest.x*9.+h*11.+fold)*0.087;
        let ice=smoothstep(0.,0.38,status.z-abs(h-0.97)*0.49+band);
        let crust=smoothstep(-0.06,0.1,band+0.095*moon);
        let glaze=vec3f(0.069,0.231,0.372)*(0.26+moon+base.g)+vec3f(0.64,0.96,1.09)*(rim+0.13*crust);
        c=mix(c,glaze,ice*(0.55+0.21*crust-0.34*face));
    }
    var lamp=vec3f(0.);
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
        lamp+=light.rgb*exp2(-2.5*dist*dist/(light.w*light.w))*(0.018+base*0.27+incidence*(0.22+base*1.75)+shine*(0.29+status.y+0.5*polish));
    }
    for(var i=0u;i<u32(sky.info.x);i++){
        let lantern=sky.lamps[i];
        let to=lantern.xyz-v.world;
        let dist=dot(to,to);
        if dist>30. {continue;}
        let incidence=max(dot(n,to/sqrt(max(dist,0.0001))),0.);
        lamp+=vec3f(1.16,0.62,0.27)*abs(lantern.w)*exp2(-0.42*dist)*(0.018+base*0.27+incidence*(0.14+base*1.5));
    }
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
        return vec4f(submerged(c,v.world),ghost);
    }
    if ghost>0. {
        let a=ghost*faded(above,sin(v.rest.x*21.)*cos(v.rest.z*17.));
        if a<0.03 {discard;}
        return vec4f(pale(c,rim),a);
    }
    return vec4f(submerged(c,v.world),1.);
}
