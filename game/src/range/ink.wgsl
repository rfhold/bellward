// RGB is linear HDR. The fourth ink component offsets individual strokes.
struct Scene {
    row: array<vec4f, 28>,
}
@group(3) @binding(0) var<uniform> scene: Scene;

struct Surface {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) color: vec4f,
    @location(2) ink: vec4f,
    @location(3) south: vec4f,
    @location(4) north: vec4f,
}
// Separate the two districts and the share of the second from bare earth before the corners are
// interpolated. See `blend_of` in water.rs.
fn landscape_vertex(clip:vec4f, p:vec3f, c:vec4f, ink:vec4f) -> Surface {
    var face=Surface(clip,p,c,ink,vec4f(0.),vec4f(0.));
    if ink.z>=147. && ink.z<=151. {
        let site=floor(0.5*ink.x);
        face.ink.x-=site*2.;
        let share=floor((site+0.5)/81.);
        let pair=site-81.*share;
        let second=floor((pair+0.5)/9.);
        let first=pair-9.*second;
        let a=vec4f(1.,2.,3.,4.);
        let b=vec4f(5.,6.,7.,8.);
        face.south=mix(select(vec4f(0.),vec4f(1.),vec4f(first)==a),select(vec4f(0.),vec4f(1.),vec4f(second)==a),share/8.);
        face.north=mix(select(vec4f(0.),vec4f(1.),vec4f(first)==b),select(vec4f(0.),vec4f(1.),vec4f(second)==b),share/8.);
    }
    return face;
}
@vertex
fn vertex(@location(0) p: vec3f, @location(1) c: vec4f, @location(2) ink: vec4f) -> Surface {
    let v = vec4f(p, 1.);
    let clip = vec4f(dot(scene.row[0], v), dot(scene.row[1], v), dot(scene.row[2], v), 1.);
    var color = c;
    if i32(ink.z+0.5)==106 { color = vec4f(lamplight(p), c.a); }
    if i32(ink.z+0.5)==114 { color = vec4f(c.rgb*(vec3f(0.33,0.40,0.52)+lamplight(p)*0.95), c.a); }
    return landscape_vertex(clip, p, color, ink);
}

fn spill(p: vec3f) -> vec3f {
    var sum = vec3f(0.);
    for (var i = 0u; i < u32(scene.row[3].z); i++) {
        let span = scene.row[4 + i*2];
        let light = scene.row[5 + i*2];
        let a = p.xz - span.xy;
        let d = span.zw - span.xy;
        let nearest = a - d * saturate(dot(d,a)/max(0.0001,dot(d,d)));
        var squared = dot(nearest,nearest);
        if light.w < 0. {
            let edge = length(a)-span.z;
            squared = edge*edge;
        }
        let dist = squared/(light.w*light.w);
        let falloff=select(exp2(-3.3*dist),0.82*exp2(-2.6*dist)+0.18*exp2(-0.53*dist),scene.row[3].w>1.5);
        sum += light.rgb * falloff;
    }
    return sum;
}
fn dots(p: vec2f) -> f32 {
    let cell = fract(vec2f(p.x+p.y,p.x-p.y)*0.155);
    return 1. - smoothstep(0.11,0.32,length(cell-0.5));
}
fn grain(p: vec2f) -> f32 {
    let q = fract(vec3f(p.xyx)*vec3f(0.1031,0.103,0.0973));
    let q1 = q + dot(q,q.yzx+33.33);
    return fract((q1.x+q1.y)*q1.z);
}
// Four numbers for one place.
fn grains(p: vec2f) -> vec4f {
    var q=fract(p.xyxy*vec4f(0.1031,0.1030,0.0973,0.1099));
    q+=dot(q,q.wzxy+33.33);
    return fract((q.xxyz+q.yzzw)*q.zywx);
}
fn band(t: f32, a: f32, b: f32) -> f32 {
    return 1.-smoothstep(a,b,abs(t));
}

fn brush(p: vec2f) -> f32 {
    let cell = floor(p);
    let f = smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(grain(cell),grain(cell+vec2f(1.,0.)),f.x),
               mix(grain(cell+vec2f(0.,1.)),grain(cell+1.),f.x),f.y);
}

// Lantern dusk: the training grounds, where scene.row[3].w is 2.
// Kinds: 0 ground, 1 solids, 14 shadows, 140 pond bed, 141 water, 142 haze, 145 raised turf, 146 leaves.
// The world outside the training grounds: 147 river and sea, 148 their bed, 149 ground, 150 shadows, 151 raised
// turf, 152 rock walls. 148 to 151 are 140, 0, 14 and 145 with what the land is in their corners.
const SUN=vec3f(0.420,0.840,0.344);     // toward the moon, shared with Rust shadows and figure.wesl
const KEY=vec3f(0.23,0.30,0.66);
const FILL=vec3f(0.085,0.090,0.225);
const AIR=vec3f(0.055,0.055,0.155);     // far tint
const LOW=vec3f(0.028,0.058,0.062);     // grass in hollows, then on rises
const HIGH=vec3f(0.056,0.092,0.066);
const CLAY=vec3f(0.098,0.092,0.086);    // path
const SOIL=vec3f(0.042,0.045,0.050);
const PEBBLE=vec3f(0.118,0.114,0.116);
const LOAM=vec3f(0.050,0.037,0.031);
const DEEP=vec3f(0.010,0.030,0.085);    // colour of thick water
const FADE=vec3f(0.52,0.36,0.20);       // absorption per metre
const BED=vec3f(0.120,0.115,0.120);
const SHELF=vec3f(0.27,0.25,0.25);      // pale stone and the sandy shelf
const FOAM=vec3f(0.50,0.55,0.85);
const SAND=vec3f(0.176,0.156,0.132);
const NEEDLE=vec3f(0.080,0.064,0.049);
const MOSS=vec3f(0.046,0.080,0.034);
const STRAW=vec3f(0.112,0.100,0.060);

// What the land is here: metres from the shore (more than 0 in the water), share of sea, share of
// wood, metres to a dug field. The fragment stage fills it in; anything else stands on plain turf.
var<private> lay: vec4f=vec4f(-12.,0.,0.,4.);
// Stones (more than 0) or dry earth (less), then moss, then 1 in the world.
var<private> skin: vec3f=vec3f(0.);
// Beach, meadows, hills, desert. Swamp, tundra, haunted forest, waste.
var<private> south: vec4f=vec4f(0.);
var<private> north: vec4f=vec4f(0.);

// Port of shore() and depth() in src/sim/land.rs.
fn tarn(at:vec2f) -> f32 {
    let q=(at-vec2f(1.,-6.))/vec2f(4.65,3.55);
    if dot(q,q)>2. {return 2.;}
    let a=atan2(q.y,q.x);
    return length(q)/(1.+0.085*sin(3.*a+0.6)+0.055*cos(5.*a)+0.025*sin(9.*a+1.));
}
// Turned well off the screen axes, so no noise cell ever lines up with the view.
fn askew(p:vec2f) -> vec2f { return vec2f(0.819*p.x-0.574*p.y,0.574*p.x+0.819*p.y); }
// Moonlight through the canopy, in broad patches.
fn lit(v:vec2f) -> f32 {
    let q=askew(v);
    let c=brush(q*vec2f(0.23,0.27)+vec2f(3.3,8.2))*0.54+0.46*brush(askew(q)*0.58+2.);
    return smoothstep(0.40,0.62,c);
}
fn steps(x:f32) -> f32 {
    return 0.40*smoothstep(0.02,0.10,x)+0.34*smoothstep(0.36,0.43,x)+0.26*smoothstep(0.70,0.76,x);
}
// Hold back the long faint tail of each light, with no visible rim.
fn pool(e:vec3f) -> vec3f {
    return e*mix(0.30,1.,smoothstep(0.,1.3,max(e.r,max(e.g,e.b))));
}
// SKY: sky.wgsl goes here, with the shadows, lamps and ground of buildings.
// Small stones side by side: where one is, its tone, and its luck.
fn pebble(q:vec2f) -> vec3f {
    let cell=floor(q);
    var best=vec3f(9.,0.,0.);
    var second=9.;
    for(var j=-1;j<2;j++) {
        for(var i=-1;i<2;i++) {
            let c=cell+vec2f(f32(i),f32(j));
            let luck=vec2f(grain(c+3.7),grain(c+91.3));
            let d=length(c+0.15+0.7*luck-q)*(0.8+0.5*luck.y);
            if d<best.x {second=best.x;best=vec3f(d,luck.y,luck.x);} else {second=min(second,d);}
        }
    }
    return vec3f(smoothstep(0.04,0.16,second-best.x),best.y,fract(best.y*7.3+best.z*3.1));
}
// How trodden the ground is.
fn trodden(p:vec2f) -> f32 { return land(p).x; }
// Beach sand, ribbed by the water, with a wet dark rim.
fn beach(q:vec2f, d:f32) -> vec3f {
    let grit=0.6*brush(q*1.3+9.)+0.4*brush(vec2f(q.x*2.2,q.y*7.)+3.);
    let shells=smoothstep(0.80,0.86,brush(q*13.));
    let wet=smoothstep(-1.1,-0.35,d+0.5*(brush(q*0.7+3.)-0.5));
    return SAND*(0.80+0.34*smoothstep(0.38,0.62,grit)+0.35*shells)*mix(vec3f(1.),vec3f(0.60,0.62,0.68),wet);
}
// What grows or lies on open ground in place of plain turf.
fn cover_of(turf:vec3f, q:vec2f, chip:f32, rise:f32) -> vec3f {
    var c=turf;
    let dry=max(-skin.x,0.);
    let some=0.55*brush(q*0.8+31.)+0.45*brush(q*2.3+5.);
    if dry>0. {
        let straw=STRAW*(0.62+0.55*smoothstep(0.45,0.60,brush(vec2f(q.x*5.,q.y*16.))));
        c=mix(c,straw,dry*(0.30+0.55*smoothstep(0.42,0.60,some+0.2*chip)));
    }
    if lay.z>0. {
        // Needles and old leaves under the trees, in drifts with turf between.
        let drift=smoothstep(0.60,0.88,some+0.46*lay.z+0.25*chip);
        let lie=brush(q*3.4);
        let bits=mix(brush(vec2f(q.x*13.,q.y*37.)),brush(vec2f(q.x*37.,q.y*13.)),smoothstep(0.44,0.56,lie));
        c=mix(c,NEEDLE*(0.86+0.20*smoothstep(0.42,0.58,bits)+0.18*smoothstep(0.62,0.76,bits)+0.4*(some-0.5)),0.80*drift);
    }
    let moss=max(skin.y,0.75*lay.z);
    if moss>0. {
        let pad=smoothstep(0.52,0.80,0.75*brush(q*0.8+57.)+0.25*brush(q*3.3+7.)+0.22*chip+0.16*moss);
        c=mix(c,MOSS*(0.92+0.30*smoothstep(0.36,0.66,brush(q*6.+2.))),0.85*pad*min(1.,1.5*moss));
    }
    let stony=max(skin.x,0.);
    if stony>0. {
        let bit=pebble(q*5.2);
        let where_=smoothstep(0.50,0.72,some*0.8+0.42*stony+0.22*chip);
        let rock=PEBBLE*(0.52+0.34*bit.y)*mix(vec3f(1.10,1.,0.86),vec3f(1.,0.98,0.96),bit.z);
        let bare=mix(SOIL,CLAY,0.45)*(0.80+0.30*smoothstep(0.44,0.58,rise+0.2*chip));
        c=mix(c,mix(bare,rock,bit.x*smoothstep(0.52,0.60,bit.z+0.35*(some-0.5))),where_);
    }
    return c;
}
fn earth(p:vec3f, normal:vec3f, shade:f32, dirt:f32, ember:vec3f, px:f32) -> vec3f {
    let q=askew(p.xz);
    let rise=0.72*brush(q*0.40+6.)+0.28*brush(q*1.15+2.);
    let chip=0.62*brush(q*2.7+11.)+0.38*brush(q*6.1+3.)-0.5;
    // Broad bites of turf reach into the clay, so the path has no outline.
    let rough=0.24*chip+0.34*(brush(q*1.5+17.)-0.5);
    let by=land(p.xz);
    // Paths: more bites, some grass in them, and no dark outline.
    let weeds=0.62*smoothstep(0.56,0.74,brush(q*1.25+23.))*smoothstep(-0.25,0.45,by.x)*(1.-smoothstep(0.75,1.2,by.x));
    let k=by.x+rough+0.36*(brush(q*3.6+41.)-0.5)+weeds;
    var grass=mix(LOW,HIGH,0.55*smoothstep(0.42,0.50,rise+0.10*chip)+0.45*smoothstep(0.56,0.65,rise+0.10*chip));
    if skin.z>0. && north.w<0.5 {grass=cover_of(grass*vec3f(1.56,1.40,1.02),q,chip,rise);}
    let turf=smoothstep(0.78,1.00,k);
    let worn=1.-smoothstep(0.58,0.85,k);
    let heart=1.-smoothstep(0.14,0.46,k);
    var albedo=mix(mix(CLAY,HIGH,0.52)*0.94,grass,turf);
    var fissure=vec3f(0.);
    // Grass that is walked on is dry and short.
    albedo*=mix(vec3f(1.),vec3f(1.32,1.14,0.86),turf*(1.-smoothstep(0.95,1.75,k+0.5*(rise-0.5))));
    albedo=mix(albedo,CLAY*(0.84+0.20*heart+0.16*smoothstep(0.45,0.52,rise)),worn);
    // The path sits a hand lower than the turf: one bank catches light, the other shades.
    let lip=0.18*band(k-0.74,0.,0.13)*(1.-dirt);
    var bank=1.;
    if lip>0.01 {
        let away=normalize(vec2f(trodden(p.xz+vec2f(0.05,0.)),trodden(p.xz+vec2f(0.,0.05)))-by.x+0.0001);
        bank=clamp(1.-1.0*dot(away,SUN.xz),0.50,1.5);
    }
    if worn>0. {
        // Cart ruts, as far apart as the road is wide, broken where the ground is hard.
        let rut=by.x+0.16+0.10*(brush(q*0.9+13.)-0.5);
        let press=worn*smoothstep(0.50,0.62,brush(q*0.42+9.))*smoothstep(0.4,1.,by.y);
        let groove=band(rut,0.045,0.070+px)*press;
        let wall=band(rut-0.085,0.014,0.026+px)*press;
        albedo=mix(albedo,SOIL*0.95,groove*0.50)*(1.+0.15*wall);
    }
    if min(by.y,by.z)<0.6 {
        // Single grains lie further out than the rest.
        let grain_at=pebble(q*8.5);
        let far=by.y+0.7*rough+0.75*(grain_at.z-0.5)*smoothstep(-0.55,0.1,by.y);
        let gravel=(1.-smoothstep(-0.03,0.03,far))*(1.-0.75*smoothstep(0.57,0.70,rise));
        let stones=PEBBLE*mix(vec3f(1.05,1.,0.94),vec3f(0.93,1.,1.10),grain_at.y)*(0.72+0.62*grain_at.y);
        albedo=mix(albedo,mix(albedo*0.74,stones,grain_at.x),gravel);
        let mulch=1.-smoothstep(-0.03,0.03,by.z+0.5*rough+0.5*(brush(q*9.+2.)-0.5)*smoothstep(-0.4,0.1,by.z));
        let chips=brush(vec2f(q.x*9.,q.y*25.))*step(0.5,brush(q*3.))+brush(vec2f(q.x*25.,q.y*9.))*step(brush(q*3.),0.5);
        albedo=mix(albedo,LOAM*(0.60+0.55*smoothstep(0.44,0.52,chips)+0.5*smoothstep(0.66,0.72,chips)),mulch);
    }
    if skin.z>0. {
        // Dug earth, then the shore: mud and trodden sedge at the river, a beach at the sea.
        let dug=1.-smoothstep(-0.10,0.10,lay.w+0.8*rough);
        albedo=mix(albedo,LOAM*vec3f(1.46,1.44,1.32)*(1.05+0.55*smoothstep(0.36,0.66,rise+0.5*chip)),dug);
        let mud=smoothstep(-1.5,-0.35,lay.x+1.1*(brush(q*1.05+29.)-0.5)+0.6*chip)*(1.-lay.y);
        let silt=mix(SOIL,CLAY,0.35)*(0.86+0.5*smoothstep(0.42,0.60,brush(q*3.1+7.)));
        albedo=mix(albedo,silt,0.86*mud);
        let sandy=smoothstep(0.35,0.62,lay.y*smoothstep(-5.4,-2.2,lay.x+2.6*(brush(q*0.55+5.)-0.5))+0.30*chip);
        albedo=mix(albedo,beach(q,lay.x),sandy);
        let streak=smoothstep(0.36,0.66,rise+0.19*chip);
        if south.x>0. {
            albedo=mix(albedo,beach(q,lay.x)*vec3f(3.65,3.21,2.7),south.x);
        }
        albedo=mix(albedo,mix(vec3f(0.18,0.26,0.08),vec3f(0.37,0.43,0.145),streak)*(1.+0.21*chip),south.y*0.84*(1.-dug)*turf);
        albedo=mix(albedo,albedo*vec3f(0.72,0.88,0.92),south.z);
        let peat=mix(vec3f(0.080,0.060,0.040),vec3f(0.15,0.178,0.055),streak);
        albedo=mix(albedo,peat*(0.96+chip*0.46)*(1.-0.56*mud),north.x);
        if north.y>0. {
            let plane=brush(q*vec2f(0.18,1.15)+2.);
            let crust=0.80+0.11*streak+0.09*smoothstep(0.38,0.58,plane)+0.063*chip;
            let snow=mix(vec3f(0.69,0.76,0.91),vec3f(1.0,0.99,0.98),streak);
            albedo=mix(albedo,snow*crust*(1.-0.25*mud),north.y*(1.-0.48*max(0.,skin.x)));
        }
        albedo=mix(albedo,albedo*vec3f(0.46,0.39,0.87)+vec3f(0.012,0.016,0.037),north.z);
        if north.w>0. {
            let ash=mix(vec3f(0.064,0.043,0.048),vec3f(0.158,0.122,0.128),streak);
            let crack=pebble(q*0.61+0.15*brush(q*1.3));
            albedo=mix(albedo,ash*(0.56+0.42*crack.x+chip*0.35),north.w);
            let hot=smoothstep(0.53,0.72,brush(q*0.21+5.)+0.13*chip);
            let vein=1.-smoothstep(0.,0.26,crack.x);
            fissure=vec3f(1.03,0.14,0.016)*north.w*hot*(0.09+vein*0.76)*(1.-dug);
            let basin=distance(p.xz,vec2f(-225.,-150.));
            let ring=1.-smoothstep(2.,16.,abs(basin-62.+4.*chip));
            albedo*=1.-north.w*(0.37*ring+0.27*(1.-smoothstep(28.,53.,basin)));
            if skin.x > -3. {
                let current=p.xz*vec2f(0.65,1.55)-scene.row[3].x*vec2f(0.26,0.052);
                let stone=pebble(current+0.28*brush(current*1.6));
                let flame=brush(current*1.4)+0.24*chip;
                let edge=skin.x+0.52*chip+0.18*flame;
                let flow=mix(vec3f(0.82,0.07,0.008),vec3f(2.9,0.67,0.032),smoothstep(0.14,0.96,flame));
                let crust=stone.x*smoothstep(0.19,0.33,stone.y)*smoothstep(0.21,0.30,stone.z);
                let light=flow*(1.-0.94*crust)*smoothstep(-0.08,0.24,edge);
                fissure+=north.w*(light+vec3f(0.48,0.054,0.006)*smoothstep(-2.6,1.5,edge));
            }
        }
        let path=smoothstep(0.07,0.89,-skin.y+0.35*chip);
        if lay.z<0. {
            let dune=smoothstep(0.,0.9,-lay.z+0.16*chip);
            let drift=brush(q*0.18+9.);
            let sand=mix(vec3f(0.59,0.31,0.13),vec3f(0.99,0.74,0.38),0.24+0.28*drift+0.26*rise+0.22*saturate(p.y));
            let ripple=sin(16.*p.z-6.8*p.x+3.8*brush(q*0.65)+4.1*drift);
            let wind=1.+0.045*ripple*smoothstep(0.34,0.78,rise)+0.12*chip;
            let dry=1.-smoothstep(-2.6,-0.28,lay.x+0.65*chip);
            albedo=mix(albedo,sand*wind,dune*dry);
        }
        var track=mix(CLAY,vec3f(0.58,0.34,0.20),0.48);
        track=mix(track,vec3f(0.36,0.42,0.55),north.y);
        track=mix(track,vec3f(0.155,0.115,0.103),north.x+north.z+north.w);
        albedo=mix(albedo,track*(0.89+rise*0.21+0.13*chip),path);
        fissure*=1.-path;
    }
    // Ground at a wall is damp and sees less of the sky.
    let near=1.-smoothstep(0.15,1.5,by.w);
    albedo*=1.-0.34*near;
    // Damp ground darkens toward the water and sets off the bright shoreline.
    let damp=max(1.-smoothstep(1.030,1.060,tarn(p.xz)+0.03*chip),smoothstep(-0.55,-0.30,lay.x+0.3*chip)*(1.-lay.y));
    albedo*=mix(1.,0.80,damp);
    // The cut bank is pale sand by the water, so no dark band sits under the shoreline.
    albedo=mix(albedo,mix(SOIL*0.8,SHELF*0.42,damp),dirt);
    let open=select(0.,0.74-0.34*max(lay.z,0.),skin.z>0.);
    let desert=smoothstep(0.,0.85,-lay.z);
    let bright=clamp(dot(normal,SUN)/SUN.y+desert*normal.z*0.92,0.,1.5);
    var sun=mix(KEY,vec3f(0.53,0.42,0.50),desert);
    sun=mix(sun,vec3f(0.46,0.405,0.48),south.y+south.x*0.82);
    sun=mix(sun,vec3f(0.37,0.435,0.60),north.y);
    sun=mix(sun,vec3f(0.21,0.32,0.40),north.x);
    sun=mix(sun,vec3f(0.18,0.34,0.64),north.z);
    sun=mix(sun,vec3f(0.48,0.28,0.34),north.w);
    let light=sun*bright*mix(0.42,1.,max(lit(p.xz),0.85*open))*shade;
    return fissure+albedo*mix(1.,bank,lip)*(light+FILL*(1.+0.30*open-0.29*desert))+pool(ember)*(0.026+albedo*2.4)*mix(1.,0.88,damp);
}

fn floor_of(p:vec3f, shade:f32, ember:vec3f) -> vec3f {
    let q=askew(p.xz);
    let drift=0.7*brush(q*0.62+3.)+0.3*brush(q*1.7+8.);
    let f=select(tarn(p.xz),1.-0.235*lay.x,skin.z>0. && lay.x>-1.)+0.05*(drift-0.5);
    var albedo=mix(BED*0.52,BED*1.05,smoothstep(0.44,0.50,drift));
    // A pale shelf under the bank, then a clear step down into the dark.
    albedo=mix(albedo,mix(BED,SHELF,0.62),smoothstep(0.80,0.83,f));
    albedo=mix(albedo,SHELF,0.45*smoothstep(0.905,0.925,f));
    // The bottom of the sea is sand, with weed on it further out.
    if lay.y>0. {
        let weed=smoothstep(0.50,0.62,brush(q*0.45+19.))*smoothstep(1.2,3.5,lay.x);
        albedo=mix(albedo,mix(beach(q,0.)*1.05,LOW*0.8,0.8*weed),lay.y);
    }
    let light=KEY*1.05*mix(0.62,1.,lit(p.xz))*shade;
    return albedo*(light+FILL*1.05)+pool(ember)*(0.02+albedo*2.6);
}
// What water does to anything below it. The surface itself only adds light.
fn sunken(col:vec3f, y:f32, ember:vec3f) -> vec3f {
    let keep=exp(-FADE*max(-y,0.)*1.3);
    return col*keep+(DEEP*(KEY*0.62+FILL)+ember*DEEP*1.6)*(1.-keep);
}
// Anything seen this low lies in the water, for the ground would hide it.
fn under(p:vec3f) -> bool { return p.y<-0.05 || (p.y<-0.004 && (tarn(p.xz)<1.01 || lay.x>0.)); }
// Distance is up the screen; the player's ground stays clean.
fn distance_of(clear:vec3f, p:vec3f, near_ember:vec3f) -> vec3f {
    var col=clear;
    var ember=near_ember;
    if under(p) {
        // The sea goes on down where the rules call it two metres deep.
        let more=lay.y*0.42*max(lay.x-2.5,0.);
        col=sunken(col,p.y-more,ember);
        ember*=0.4;
    }
    let q=vec4f(p,1.);
    let screen=vec2f(dot(scene.row[0],q),dot(scene.row[1],q));
    let far=smoothstep(0.10,1.35,screen.y+0.16*abs(screen.x));
    let near=smoothstep(-0.35,-1.25,screen.y);
    let side=smoothstep(0.55,1.35,length(screen*vec2f(0.9,0.72)));
    let grey=dot(col,vec3f(0.25,0.6,0.15));
    var c=mix(col,mix(vec3f(grey),AIR,0.62)+ember*0.10,far*0.40);
    c*=1.-(0.24*near+0.24*side);
    return mix(c,c*vec3f(0.82,0.90,1.10),near)+vec3f(0.0015,0.003,0.006);
}
// Rocks, bark, needles and props. mat: 1 stone.
fn solid_of(p:vec3f, base:vec3f, normal:vec3f, mat:f32, light:vec3f) -> vec3f {
    let eye=normalize(scene.row[2].xyz);
    let hot=max(base-1.25,vec3f(0.));
    let leaf=base.g>base.r*1.13 && base.g>base.b;
    let facing=dot(normal,SUN);
    var tone=steps(facing)+0.10*facing;
    var albedo=min(base,vec3f(1.25));
    let shaft=mix(0.74,1.,lit(p.xz-SUN.xz/SUN.y*p.y))*mix(0.24,1.,cover(p,0.08));
    var fill=(FILL+KEY*0.06)*(0.78+0.38*normal.y);
    // Cold stone stays grey in any light. Heated stone keeps its red.
    let cold=1.-smoothstep(1.25,2.0,base.r/max(base.b,0.001));
    if mat>0. {
        let cool=dot(albedo,vec3f(0.3,0.5,0.2));
        albedo=mix(albedo,vec3f(cool)*mix(vec3f(1.),vec3f(0.94,1.0,1.02),0.7),0.80*cold)*1.12;
        let cap=smoothstep(0.70,0.74,normal.y+0.10*(brush(p.xz*1.3+3.)-0.5));
        albedo=mix(albedo,HIGH*(1.1+0.5*normal.y),cap*0.56*step(0.9,mat)*step(base.r,base.b*1.7));
        fill*=0.72+0.28*tone;
    } else if leaf {
        albedo=mix(albedo,LOW*1.1,0.45);
        tone=0.18+0.82*tone;
    }
    let edge=pow(saturate(1.-abs(dot(normal,eye))),3.)*max(dot(normal,normalize(SUN-eye*0.5)),0.);
    let rooted=0.50+0.50*smoothstep(-0.02,0.55,select(p.y,1.,p.y<-0.03));
    let warm=max(0.35,0.5+0.5*dot(normal,eye));
    var glow=pool(light);
    if mat>0. {glow=mix(glow,vec3f(0.86,0.87,0.76)*dot(glow,vec3f(0.36,0.52,0.12)),0.82*cold);}
    var moon=KEY*tone*shaft*1.05+fill;
    if mat>0. {moon=mix(moon,vec3f(0.86,0.95,1.16)*dot(moon,vec3f(0.3,0.5,0.2)),0.62*cold);}
    return (albedo*moon+KEY*edge*0.16*shaft)*rooted
        +glow*(0.026+albedo*1.4)*warm+hot*0.9;
}
// Blades, reeds, weeds and lilies: one tone per leaf, lit as if they face the light.
fn blade_of(p:vec3f, base:vec3f, light:vec3f) -> vec3f {
    let shaft=mix(0.34,1.,lit(p.xz-SUN.xz/SUN.y*p.y))*mix(0.24,1.,cover(p,0.08));
    return base*(KEY*0.86*shaft+FILL*1.1)+pool(light)*(0.015+base*1.7);
}
fn vista(p:vec3f, base:vec3f, kind:i32, mat:f32, normal:vec3f) -> vec3f {
    let px=2.4/(length(scene.row[0].xyz)*1280.);
    let ember=spill(p)+hearth(p);
    var col=vec3f(0.);
    var shade=1.;
    if kind==0 || kind==140 || kind==145 {shade=mix(0.20,1.,cover(p,0.08));}
    if kind==140 {
        col=floor_of(p,shade,ember);
    } else if kind==14 {
        if p.y<-0.004 {col=floor_of(p-vec3f(0.,0.03,0.),0.20,ember);}
        else {col=earth(p,vec3f(0.,1.,0.),0.20,0.,ember,px);}
    } else if kind==0 {
        let slope=select(-normal,normal,normal.y>0.);
        let sand=lay.z<0. || north.w>0.;
        // A hill is not steep. One side is lit and one is dark all the same, or nobody would see it.
        let hill=select(smoothstep(0.03,0.25,p.y),0.,sand);
        let fall=hill*slope.xz/max(slope.y,0.2);
        let tone=clamp(1.+2.6*dot(fall,normalize(SUN.xz)),0.42,1.75);
        col=earth(p,select(vec3f(0.,1.,0.),slope,sand),shade,0.,ember,px)*tone;
    } else if kind==145 {
        col=earth(p,normal,shade,mat,ember,px)*mix(1.,0.84+0.26*max(normal.y,0.),mat);
    } else if kind==146 {
        col=blade_of(p,base,ember);
    } else {
        col=solid_of(p,base,normal,mat,ember);
    }
    return distance_of(col,p,ember);
}

// The surface: a bright shoreline and one moonlit road over clear water. Alpha stays low elsewhere.
fn surface(p:vec3f, time:f32) -> vec4f {
    let q=p.xz;
    let f=tarn(q);
    if f>1.004 {discard;}
    let d=clamp((1.-f)*3.4,0.,2.);
    let px=2.4/(length(scene.row[0].xyz)*1280.);
    let ember=spill(p);
    // Fixed to the ground, so that nothing slides when the camera turns.
    let forward=vec2f(0.,1.);
    let off=q-vec2f(1.6,-6.);
    let v=dot(off,forward);
    let u=dot(off,vec2f(forward.y,-forward.x));
    let sway=brush(q*0.8+vec2f(time*0.05,-time*0.08));
    // Moonlight breaks into scattered glints, a few in the middle of the road and none at its sides.
    let road=1.-smoothstep(0.10,1.70,abs(u+1.5*(sway-0.5)+0.5*sin(v*0.9))+0.08*abs(v));
    let lean=u*0.16*sin(v*1.3+2.);
    var dash=0.;
    for(var n=0;n<2;n++) {
        let rate=select(1.5,2.9,n==1);
        let run=(v+lean)*rate+0.5*brush(vec2f(u*0.7+f32(n)*9.,v*0.7+time*0.13))-time*0.13;
        let row=floor(run);
        let gate=brush(vec2f(u*(1.2+1.1*grain(vec2f(row,3.)))+row*3.7+time*(0.26-0.5*grain(vec2f(row,8.))),row*1.9+time*0.11));
        let open=smoothstep(1.08-0.52*road,1.18-0.42*road,gate)*smoothstep(0.1,0.4,d);
        let thick=select(0.040,0.020,n==1)*open;
        dash=max(dash,band((fract(run)-0.5)/rate,thick,thick+px)*step(0.03,open)*(0.45+0.55*open));
    }
    // Broad flat pieces of sky.
    let pane=brush(vec2f(u*0.36+3.,v*0.95+0.9*sway+time*0.02));
    let sky=smoothstep(0.56,0.58+px,pane)*0.6+smoothstep(0.70,0.72+px,pane)*0.4;
    // The waterline is one clear stroke; a thin broken echo follows it.
    let hem=(1.-f)*4.-0.020*sin(time*0.9+q.x*2.3)-0.018*sin(q.y*3.1-time*0.7);
    let breaks=brush(q*1.6+vec2f(time*0.05,3.));
    let swell=smoothstep(0.30,0.72,breaks);
    let first=band(hem-0.055,0.006+0.036*swell,0.016+0.036*swell+px)*(0.30+0.70*swell);
    let second=band(hem-0.33,0.010,0.012+px)*smoothstep(0.55,0.66,breaks);
    let line=max(dash*0.62,max(first*0.52,second*0.24));
    let glare=(0.21*sky+0.15*road)*smoothstep(0.1,0.7,d);
    let veil=0.05+0.07*smoothstep(0.2,1.8,d);
    let light=FOAM*(0.52+0.75*road)+ember*1.2;
    let body=DEEP*(KEY+FILL)+ember*0.10;
    let skyward=AIR*1.7+KEY*0.22+ember*0.5;
    let alpha=1.-(1.-line)*(1.-glare)*(1.-veil);
    let col=(light*line+skyward*glare*(1.-line)+body*veil*(1.-line)*(1.-glare))/max(alpha,0.001);
    return vec4f(distance_of(col,p,vec3f(0.)),alpha);
}
// c: metres from shore, share of sea (-1 in a pool), metres down and across the river.
fn water(p:vec3f, c:vec4f, time:f32, sea:f32, shoal:f32) -> vec4f {
    let q=p.xz;
    let still=c.y<0.;
    let salt=max(0.,c.y);
    let px=2.4/(length(scene.row[0].xyz)*1280.);
    // The sea breathes on the beach.
    let wash=salt*(0.20*sin(time*0.52+q.x*0.23+q.y*0.11)+0.12*sin(time*0.81+q.y*0.49)+0.5*(brush(q*0.42+3.)-0.5));
    let d=c.x+wash+0.05*sin(time*0.9+q.x*2.3)*sin(q.y*3.1-time*0.7);
    if d<0. || tarn(q)<1. {discard;}
    let ember=spill(p)+hearth(p);
    let forward=vec2f(0.,1.);
    let v=dot(q,forward);
    let u=dot(q,vec2f(forward.y,-forward.x));
    // Everything on the river is carried down it. The sea only drifts.
    let run=vec2f(c.z-time*select(0.62,0.085,still),c.w);
    let tide=q+vec2f(-0.20,0.05)*time;
    let deep=smoothstep(0.2,1.8,d)*(1.-0.85*shoal);
    // Moonlight lies in broad reaches.
    let reach=smoothstep(0.42,0.66,brush(askew(q)*0.13+vec2f(5.,time*0.01)));
    var dash=0.;
    for(var n=0;n<2;n++) {
        let fine=n==1;
        let rate=select(1.35,2.7,fine);
        let bent=brush(vec2f(u*0.42+f32(n)*9.,v*0.35))+0.5*mix(brush(run*vec2f(0.4,0.3)+4.),0.4*brush(tide*vec2f(0.4,0.3)+4.),salt);
        let row_at=(v+0.30*sin(u*0.13+v*0.21+2.))*rate+0.36*bent;
        let row=floor(row_at);
        let shift=vec2f(row*3.7,row*1.9);
        let gate=mix(brush(run*vec2f(0.62,1.0)*select(1.,1.6,fine)+shift),brush(tide*vec2f(0.55,0.55)*select(1.,1.7,fine)+shift+time*0.08)-0.05,salt);
        let open=smoothstep(0.80-0.17*reach,0.92-0.12*reach,gate-0.055*(1.-salt))*smoothstep(0.1,0.5,d);
        let thick=select(0.026,0.014,fine)*open;
        dash=max(dash,band((fract(row_at)-0.5)/rate,thick,thick+px)*step(0.03,open)*(0.30+0.46*open)*(1.-0.35*salt));
    }
    // Broad flat pieces of sky, long along the stream.
    let pane=mix(brush(run*vec2f(0.17,0.62)+7.),brush(askew(tide)*vec2f(0.16,0.42)+3.),salt);
    var sky=smoothstep(0.50,0.62,pane)*0.55+smoothstep(0.64,0.74,pane)*0.35;
    // Slack threads of current between the banks.
    let thread=brush(run*vec2f(0.30,2.4)+vec2f(0.,1.2*brush(run*vec2f(0.24,0.5))));
    let current=band(thread-0.5,0.010,0.022)*smoothstep(0.50,0.66,brush(run*vec2f(0.21,0.55)+17.))*(1.-smoothstep(0.02,0.30,abs(c.y)))*deep;
    // Long low waves run in from the open sea. They stand up and break near the beach.
    let warp=brush(q*0.10+3.)*1.3+0.30*brush(q*0.34);
    let phase=fract(dot(q,vec2f(-0.155,-0.062))+warp-time*0.085);
    let back=smoothstep(0.,0.55,phase)*(1.-smoothstep(0.55,0.62,phase));
    // A crest swells and tapers along its length, so it never looks like a dashed line.
    let stand=smoothstep(0.50,0.74,brush(q*0.42+vec2f(time*0.05,9.)));
    let crest=band(phase-0.57+0.024*(brush(q*0.9+13.)-0.5),0.008*stand,0.004+0.018*stand+0.1*px)*stand*(0.45+0.55*smoothstep(0.30,0.62,brush(q*1.7)));
    sky=mix(sky,0.45*sky+0.55*back,salt*deep);
    let lift=salt*deep*crest;
    // The waterline is one clear stroke; a thin broken echo follows it.
    let hem=d-0.020*sin(time*0.9+q.x*2.3)-0.018*sin(q.y*3.1-time*0.7);
    let breaks=brush(q*1.6+vec2f(time*0.05,3.));
    let swell=smoothstep(0.30,0.72,breaks);
    let torn=smoothstep(0.34,0.60,brush(q*3.7+vec2f(3.,time*0.06)));
    let first=band(hem-0.050,0.004+0.022*swell,0.012+0.026*swell+px)*(0.14+0.56*swell*(0.35+0.65*torn));
    let second=band(hem-0.33,0.010,0.012+px)*smoothstep(0.55,0.66,breaks);
    // Foam on the beach: a torn sheet that thins out, and one line that rolls in.
    let lace=brush(q*2.3+vec2f(0.,time*0.07))*0.6+0.4*brush(q*5.3-time*0.05);
    let sheet=smoothstep(0.48,0.72,lace+0.14*(1.-d/0.6))*(1.-smoothstep(0.10,0.75,d));
    let rolling=fract(d*0.34+time*0.10+0.5*brush(q*0.30));
    let roll=band(rolling-0.5,0.012,0.035)*smoothstep(0.46,0.66,brush(q*1.3+vec2f(time*0.04,1.)))*smoothstep(0.5,1.,d)*(1.-smoothstep(1.8,3.4,d));
    let spray=smoothstep(29.,49.,sea);
    let torrent=spray*smoothstep(0.4,0.69,brush(vec2f(sea*1.3-time*2.9,0.94*dot(q,vec2f(0.91,1.11))))+0.36*spray);
    let race=run*vec2f(0.75,3.4)-vec2f(time*0.7,0.)+vec2f(0.,0.9*brush(run*vec2f(0.5,0.9)));
    let rapid=smoothstep(0.2,0.95,shoal)*smoothstep(0.1,0.5,d)*max(0.75*smoothstep(0.62,0.80,brush(race)),0.5*smoothstep(0.66,0.80,brush(race*vec2f(1.9,2.1)+5.))*smoothstep(0.35,0.6,lace));
    let foam=0.64*rapid+0.74*torrent+salt*(1.+south.x*1.6)*max(0.22*sheet,0.30*roll);
    let line=max(max(dash*0.60,max(first*0.52,second*0.24)),max(max(0.085*current,0.26*lift),foam));
    let glare=(0.17*sky+0.08*reach)*smoothstep(0.1,0.7,d);
    let peat=(north.x+north.z*0.74)*(1.-salt);
    let frost=north.y*(1.-salt);
    let veil=min(0.97,0.05+0.07*deep+0.08*salt*smoothstep(2.,7.,d)+select(0.,0.21,still)+0.52*peat+0.19*frost+0.65*spray);
    let light=FOAM*(0.56+0.34*reach)+ember*1.2;
    var body=select(DEEP*(KEY+FILL),mix(vec3f(0.038,0.25,0.24),vec3f(0.009,0.11,0.17),deep),still)+ember*0.10;
    body=mix(body,vec3f(0.004,0.012,0.015),peat);
    body=mix(body,vec3f(0.07,0.19,0.29),frost);
    body=mix(body,vec3f(0.09,0.19,0.36),spray);
    let skyward=AIR*1.7+KEY*0.22+ember*0.5;
    let alpha=1.-(1.-line)*(1.-glare)*(1.-veil);
    var col=(light*line+skyward*glare*(1.-line)+body*veil*(1.-line)*(1.-glare))/max(alpha,0.001);
    // Ice grows from the banks in the cold, and floes that broke off drift along.
    let cold=smoothstep(0.35,0.9,frost);
    if cold>0. {
        let rim=0.5+1.9*brush(q*0.55+31.)+0.5*brush(q*2.1);
        let floe=vec2f(brush(run*0.62+vec2f(3.,11.)),brush(run*2.6));
        let edge=max(rim*cold-d,(floe.x+0.10*floe.y-0.80+0.06*cold)*5.);
        let solid=smoothstep(0.,2.*px,edge)*cold;
        let rift=band(brush(q*0.9+7.)-0.5,0.004,0.018)*smoothstep(0.35,0.6,brush(q*0.6+2.));
        let sheen=0.80+0.26*smoothstep(0.42,0.62,brush(askew(q)*0.9+5.))-0.34*rift;
        let thick=1.-0.45*band(edge-0.05,0.03,0.05+px);
        let crust=vec3f(0.42,0.56,0.70)*(KEY*0.80+FILL*1.1)*sheen*thick+ember*0.4;
        col=mix(col,crust,solid*0.9);
        return vec4f(distance_of(col,p,vec3f(0.)),max(alpha,0.92*solid));
    }
    return vec4f(distance_of(col,p,vec3f(0.)),alpha);
}
// True where something between the player and the camera opens up.
fn parted(p:vec3f, wide:f32) -> bool {
    let q=vec4f(p,1.);
    let screen=vec2f(dot(scene.row[0],q)/length(scene.row[0].xyz),
                     dot(scene.row[1],q)/length(scene.row[1].xyz));
    let ahead=(dot(scene.row[2],q)-0.5)*50.;
    let radius=length((screen-vec2f(0.,0.11))*vec2f(1.13,0.83))/wide;
    let open=(1.-smoothstep(0.45,0.93,radius))*smoothstep(0.24,0.75,ahead);
    return open>0.5;
}
// A flat sheet of haze at a fixed height. It thins out over the play area.
fn haze(p:vec3f, layer:f32, density:f32, time:f32) -> vec4f {
    let q=vec4f(p.x,0.,p.z,1.);
    let screen=vec2f(dot(scene.row[0],q),dot(scene.row[1],q));
    let clear=smoothstep(0.62,1.10,length(screen*vec2f(0.86,select(1.05,0.72,screen.y<0.))));
    if clear<=0. {return vec4f(0.);}
    let drift=vec2f(time*(0.050+0.022*layer),time*0.012);
    let u=p.xz*vec2f(0.17,0.42)+drift+layer*7.3;
    let n=brush(u)*0.66+brush(u*2.3+1.7)*0.34;
    let shape=smoothstep(0.48,0.56,n)*0.62+smoothstep(0.59,0.67,n)*0.38;
    return vec4f(AIR*1.25+KEY*0.03+spill(p)*0.14,density*shape*clear);
}
// Freezing breath, lit like the boulders: grey moonlight from above, warm beside a lantern.
// Kinds: 105 frost on the ground, 106 mist, 107 chips.
fn lamplight(p:vec3f) -> vec3f {
    let near=pool(spill(p));
    let level=dot(near,vec3f(0.3,0.5,0.2));
    // Warm beside a lantern, but never brighter than the painted ground can carry.
    return mix(near,vec3f(level),0.20)*0.80/(1.+1.5*level);
}
fn moonlight(tone:f32, open:f32) -> vec3f {
    let moon=KEY*tone*mix(0.62,1.,open)*1.05+FILL*1.25;
    return vec3f(0.80,0.98,1.20)*dot(moon,vec3f(0.3,0.5,0.2));
}
fn chilled(p:vec3f, albedo:vec3f, tone:f32) -> vec3f {
    return albedo*(moonlight(tone,lit(p.xz-SUN.xz/SUN.y*p.y))+lamplight(p));
}
// Loose small uneven facets, not dots.
fn grit(g:vec2f) -> f32 {
    let cell=floor(g);
    let nick=vec2f(grain(cell),grain(cell+31.7));
    let e=g-cell-0.28-0.44*nick;
    let size=0.05+0.23*nick.x*nick.y;
    let facet=max(abs(e.x*0.8+e.y*(nick.y-0.2)),abs(e.y*0.9-e.x*nick.x*0.8));
    return smoothstep(size,size*0.55,facet)*step(0.45,fract(nick.x*7.3+nick.y*3.1));
}
fn rime(k:i32, p:vec3f, uv:vec2f, c:vec4f, offset:f32, time:f32) -> vec4f {
    let r=length(uv);
    if k==107 { return vec4f(chilled(p,c.rgb,0.9)+c.rgb*0.16,c.a); }
    if k==105 {
        // The paint lies still in the world, so neighbouring patches grow into one.
        let q=askew(p.xz);
        let broad=brush(q*0.95+3.);
        let mid=brush(q*2.3+broad*1.5+8.);
        let cover=c.a*smoothstep(0.95,0.,r+0.6*(broad-0.5)+0.85*(mid-0.5));
        let bits=max(grit(q*9.+broad*2.),0.8*grit(q.yx*14.+mid*2.+5.));
        let grown=smoothstep(0.26,1.20,cover+0.42*broad+0.30*mid+0.05)*smoothstep(0.,0.45,cover)*smoothstep(1.,0.8,r);
        let tone=0.45+0.35*smoothstep(0.36,0.60,broad)+0.22*smoothstep(0.48,0.70,mid);
        let albedo=mix(vec3f(0.24,0.44,0.68),vec3f(0.72,0.94,1.12),tone-0.25);
        let crisp=bits*smoothstep(0.05,0.35,cover);
        return vec4f(chilled(p,mix(albedo,vec3f(1.1,1.3,1.4),crisp),tone+0.3*crisp),max(grown*(0.26+0.22*tone),0.62*crisp*min(1.,grown*3.)));
    }
    // Mist lies in many layers, so its lamplight comes from the corners: the vertex stage puts it in c.
    if r>=1. {return vec4f(0.);}
    let q=uv*1.55+vec2f(offset,offset*0.37-time*0.22);
    let a=brush(q)-0.5;
    let b=brush(q*2.1+vec2f(a*1.6,time*0.25))-0.5;
    let lump=a*0.75+b*0.4;
    let body=band(r+lump*0.62,0.22,1.)*band(r,0.62,1.);
    if c.a*body<0.006 {return vec4f(0.);}
    // Lit from above, dark below, with soft painted steps between the tones.
    let face=0.70*uv.y+0.85*lump+0.05;
    let mid=smoothstep(-0.42,-0.05,face);
    let top=smoothstep(0.16,0.50,face);
    // Snow carried in the breath: small pale grains, thicker where the lumps are lit.
    let snow=grit(uv*7.5+offset*1.9-vec2f(time*0.5,0.))*(0.3+0.7*mid);
    let cold=mix(mix(vec3f(0.07,0.21,0.47),vec3f(0.30,0.66,0.98),mid),vec3f(0.98,1.28,1.45),top);
    let albedo=mix(cold,vec3f(1.25,1.50,1.62),0.80*snow);
    let ground=smoothstep(0.015,0.33,p.y);
    // The fraction of the seed is the tone.
    let col=albedo*fract(offset)*(moonlight(0.45+0.35*mid+0.45*top,0.7)+c.rgb+0.075);
    return vec4f(col,c.a*body*ground*(1.+0.7*snow));
}
// End of Lantern dusk.

// Moving air. It shows by the dust, spray and leaves it carries, and stays see-through.
// Kinds: 111 turning mass, 112 torn streak, 113 pressed front, 114 rolling dust (lit in the vertex stage).
fn air(k:i32, p:vec3f, x:f32, y:f32, c:vec4f, offset:f32) -> vec4f {
    let ground=smoothstep(0.,0.16,p.y);
    if k==114 {
        let uv=vec2f(x*2.-1.,y);
        let r=length(uv);
        if r>=1. {return vec4f(0.);}
        let q=uv*1.35+vec2f(offset,offset*0.37);
        let a=brush(q)-0.5;
        let b=brush(q*2.3+vec2f(a*1.5,7.))-0.5;
        let d=brush(q*5.3+vec2f(b*1.3,3.))-0.5;
        let lump=a*0.7+b*0.42+d*0.2;
        let body=band(r+lump*0.85,0.30,0.92)*band(r,0.62,1.);
        // Lit from above in soft painted steps, dark and thin below.
        let face=0.55*y+0.95*lump;
        let mid=smoothstep(-0.32,0.02,face);
        let top=smoothstep(0.12,0.42,face);
        return vec4f(c.rgb*(0.40+0.50*mid+0.62*top),c.a*body*(0.62+0.38*mid)*ground);
    }
    let light=vec3f(0.36,0.43,0.55)+min(spill(p),vec3f(0.6))*1.1;
    if k==111 {
        let uv=vec2f(x*2.-1.,y);
        let r=length(uv);
        if r>=1. {return vec4f(0.);}
        // The paint is wound up toward the middle.
        let turn=1.7*log(r+0.30);
        let q=vec2f(uv.x*cos(turn)-uv.y*sin(turn),uv.x*sin(turn)+uv.y*cos(turn));
        let broad=brush(q*2.3+offset);
        let fine=brush(q*5.1+offset*1.7+broad);
        let arm=0.62*broad+0.38*fine;
        let dense=smoothstep(0.30,0.78,arm+0.10*(1.-r));
        let top=smoothstep(0.54,0.72,arm);
        let body=band(r+0.9*(broad-0.5)+0.3*(fine-0.5),0.25,0.95)*band(r,0.6,1.);
        return vec4f(c.rgb*light*(0.80+0.45*top),c.a*body*(0.22+0.78*dense));
    }
    if k==112 {
        let n=0.6*brush(vec2f(x*4.+offset,y*1.3+offset))+0.4*brush(vec2f(x*11.+offset,y*3.1));
        let end=min(x*3.4,(1.-x)*2.6);
        let d=abs(y)+0.75*(n-0.5);
        let body=band(d,-0.15,0.92)*band(abs(y),0.45,1.);
        let tear=smoothstep(0.,1.1,end-0.5*(1.-n));
        return vec4f(c.rgb*light*(0.80+0.40*smoothstep(0.40,0.70,n)),c.a*body*tear*smoothstep(0.,0.05,p.y));
    }
    // 113: dense along its leading edge at y 1, torn open behind it.
    let along=x*2.-1.;
    let n=0.55*brush(vec2f(x*7.+offset,y*1.6+offset))+0.45*brush(vec2f(x*19.+offset,y*2.7));
    let back=(y+1.)*0.5;
    let edge=0.76+0.24*brush(vec2f(x*5.+offset,offset))+0.10*(n-0.5);
    let press=smoothstep(edge,edge-0.11,back);
    // A pressed lip in front, a hollow behind it, and ribs torn out of that.
    let gap=edge-back;
    let lip=1.-smoothstep(0.05,0.24,gap+0.10*(n-0.5));
    let rib=smoothstep(0.42,0.60,0.62*brush(vec2f(x*13.+offset,y*0.9+offset))+0.38*n);
    let fade=smoothstep(0.02,0.75,back+0.35*(n-0.5));
    let dense=max(lip*(0.72+0.28*n),fade*(0.16+0.66*rib));
    let side=1.-smoothstep(0.55,1.,abs(along)+0.35*(n-0.5));
    return vec4f(c.rgb*light*(0.62+0.42*rib+0.62*lip*smoothstep(0.35,0.6,n)),c.a*press*dense*side);
}

fn laser(x:f32, y:f32, t:f32, alpha:f32) -> vec4f {
    let trail = x*14.-t*12.;
    let pulse = pow(0.5+0.5*cos(x*4.2-t*11.2),5.);
    let cut = abs(y)*(1.+0.028*sin(trail*2.7)+0.034*cos(trail*3.3));
    let core = band(cut,0.087+pulse*0.02,0.122+pulse*0.021);
    let rose = vec3f(2.14,0.001,0.61);
    var col = mix(rose,vec3f(2.75,1.36,2.1),core);
    var opacity = max(band(cut,0.123,0.183+0.055*pulse),
                      0.38*band(cut,0.075,0.52)+0.061*band(cut,0.13,1.));
    let envelope = pow(max(0.,4.*x*(1.-x)),0.65);
    for(var i=0;i<2;i++){
        let j=f32(i);
        let phase=trail*0.84+0.33*sin(trail*1.26+2.8*t)+j*3.17+0.28*sin(x*9.+t*3.+j);
        let z=cos(phase);
        let ribbon=(0.45*sin(phase)+0.042*sin(phase*3.5+2.*t))*envelope;
        let width=0.022+envelope*(0.079+0.024*sin(trail*1.12+2.*j));
        let d=(y-ribbon)/width;
        let mask=band(d,0.63,1.14)*smoothstep(0.,0.3,envelope);
        let shade=mix(vec3f(0.066,0.001,0.24),vec3f(0.45,0.002,0.57),smoothstep(-0.9,0.5,d));
        let edge=vec3f(1.2,0.06,0.52)*band(d-0.48,0.05,0.29);
        let front=mix(1.-opacity,0.96,smoothstep(-0.52,0.4,z));
        let split=band(d+0.32+0.17*sin(trail*2.5),0.05,0.22);
        col=mix(col,shade*(1.-split*0.65)+edge,mask*front);
        opacity=max(opacity,mask);
    }
    let end=band(y,0.1,0.32)+smoothstep(0.,0.055,min(x,1.-x));
    return vec4f(col,alpha*opacity*saturate(end));
}

fn orb(x:f32,y:f32,reach:f32,t:f32)->vec4f {
    // World units behind the nose and across the flight path.
    let d=mix(reach,-0.47,x);
    let v=y*0.68;
    let lead=length(vec2f((d-0.53)*0.55,v));
    let wake=smoothstep(0.16,1.6,d);
    let ripple=vec2f((d-t*9.4)*2.1,v*21.+1.4*sin(d*2.+t*14.));
    let drag=brush(ripple)+0.47*brush(ripple*2.36)-0.76;
    let r=v+0.056*drag*wake;
    let edge=abs(r)-0.287-wake*(0.035+0.028*sin(9.*d-t*24.));
    let split=abs(r+0.037*sin(t*17.+d*3.));
    let extent=1.36+1.01*smoothstep(0.,0.21,split)+drag*0.71+0.16*sin(v*52.+t*28.);
    let fork=max(edge+(d-0.64)*0.046,d*0.27-extent*0.27);
    let shape=select(fork,lead-0.287,d<0.53);
    let skin=band(max(0.,shape),0.,0.018);
    let gleam=band(max(0.,shape),0.,0.093);
    let burn=1.-smoothstep(-0.123,-0.036,shape+0.128*wake+0.077*drag);
    let streak=band(r+0.071+0.053*sin(2.7*d+t*9.),0.003,0.027)*wake;
    let shreds=0.36*band(d-1.22,0.12,0.96)*smoothstep(0.05,0.51,drag);
    let plasma=mix(vec3f(1.75,0.001,0.33),vec3f(3.21,1.77,2.39),burn)+vec3f(0.62,0.49,0.68)*(streak+shreds);
    let light=skin*0.81+gleam*0.19;
    let rim=length(vec2f(d-0.49,v))-0.647;
    let bow=band(rim,0.002,0.014)*band(v,0.11,0.57)*band(d+0.19,0.03,0.52);
    let haze=band(rim,0.012,0.091)*band(v,0.08,0.54)*band(d+0.2,0.005,0.51);
    let glow=band(max(0.,shape),0.02,0.26)*0.25;
    let col=mix(plasma,vec3f(1.83,1.31,2.),bow);
    return vec4f(col,saturate(max(glow,light)+bow*0.83+haze*0.29)*smoothstep(0.,0.086,x));
}

fn nova(a:f32, h:f32, t:f32, c:vec4f) -> vec4f {
    let spoke = vec2f(cos(a),sin(a));
    let radial = h*3.6-9.*t;
    let grainy = brush(spoke*23.+radial)+0.47*brush(spoke*78.+radial*1.5)-0.71;
    let streak = brush(spoke*45.+h*1.72)-0.5;
    let across = 0.76*sin(9.*a+h*0.58+c.y*1.4)+streak*0.51+grainy*0.2;
    let along = h + 0.071*grainy + 0.051*sin(32.*a+radial) - 0.018*c.x;
    let plasma = orb(along, across, 3.14+0.43*c.z, t+c.y*0.27);
    let tear = smoothstep(0.01,0.21,c.a-0.42+grainy*0.46+streak*0.67);
    let gaps = smoothstep(0.32,0.73,brush(spoke*5.1+0.45*h)+0.14*c.x+0.08*streak);
    let wake = smoothstep(0.26,0.79,h+grainy*0.22+streak*0.32);
    let core = mix(vec3f(0.84,0.001,0.49),plasma.rgb,wake*0.83);
    return vec4f(core,plasma.a*c.a*tear*(0.12+0.88*wake)*(0.09+0.91*gaps));
}
fn shock(uv:vec2f,t:f32,alpha:f32) -> vec4f {
    let r=length(uv)*1.44;
    let spoke=uv/max(length(uv),0.0001);
    let ray=brush(spoke*24.+r*1.4)+0.52*brush(spoke*95.+r);
    let drag=brush(uv*13.-spoke*t*11.);
    let cut=r-1.+0.046*(ray-0.74)+0.029*(drag-0.5);
    let hot=band(cut,0.002,0.009)*smoothstep(0.82,1.16,ray);
    let red=band(cut,0.02,0.084);
    let rim=band(cut,0.026,0.27);
    let pulse=band(r-0.72-0.08*drag,0.005,0.081)*ray;
    let slashes=band(r-0.62,0.,0.58)*smoothstep(0.71,1.36,ray+0.29*drag);
    let rose=vec3f(1.75,0.002,0.47);
    let col=rose*(0.2*red+0.21*rim+0.17*pulse+0.93*slashes)+vec3f(3.,1.27,1.96)*hot;
    let mask=max(max(red*0.72,0.61*rim),max(0.42*pulse,0.84*slashes));
    return vec4f(col,mask*alpha*smoothstep(0.,0.26,alpha+ray*0.34-0.35));
}
// Cell boundaries on the rock remain fixed while the heat spreads.
fn faults(p:vec2f) -> f32 {
    var d=vec2f(5.);
    for(var i=-1;i<=1;i++){
        for(var j=-1;j<=1;j++){
            let cell=floor(p)+vec2f(f32(i),f32(j));
            let center=cell+0.1+0.8*vec2f(grain(cell),grain(cell+18.));
            let delta=center-p;
            let dist=dot(delta,delta);
            d=vec2f(min(d.x,dist),min(d.y,max(d.x,dist)));
        }
    }
    return sqrt(d.y)-sqrt(d.x);
}

fn ward(p:vec3f, local:vec2f, k:i32, contact:vec4f, pulse:f32, time:f32) -> vec4f {
    let burning=pulse>=2.;
    let age=select(pulse,pulse-2.,burning);
    let dome=k==33;
    let wall=k==32;
    let radius=select(length(local),max(abs(local.x),local.y),k==9);
    let edge=select(radius,max(abs(local.x*2.-1.),abs(local.y)),wall);
    let base=select(radius*radius,1.-(local.y+1.)*0.5,wall);
    let paper=select(local*select(2.45,4.4,dome),local*vec2f(7.7,1.82),wall);
    let dist=length(p-contact.xyz);
    let heat=select(0.,band(age,0.099,0.39),age>=0.);
    if k==9 && age<0. {
        let rim=smoothstep(0.48,0.96,radius);
        let glint=smoothstep(0.3,0.87,local.y+0.15*sin(time*1.8+local.x*4.));
        let bevel=band(local.y-0.89,0.,0.021)*(0.13+glint);
        let sweep=local.x+0.36*local.y+0.16*base-0.09*sin(time*1.2);
        let gloss=band(sweep+0.29,0.058,0.085)+0.62*band(sweep+0.14,0.,0.026);
        let tint=vec3f(1.22,0.38,0.008)+vec3f(0.94,0.67,0.17)*(rim+glint+gloss*0.48);
        let opacity=0.046+0.104*rim+0.29*bevel+0.11*glint+0.092*gloss+0.12*band(local.y,0.,0.28);
        return vec4f(tint,opacity*contact.a);
    }
    let force=heat*band(dist,0.02,2.24);
    let clock=vec2f(time*0.21,-time*0.42);
    let flow=brush(paper*1.32+clock)-0.5;
    let wash=brush(paper*3.6-clock*1.56);
    let crest=dist-0.12-7.8*age+0.4*flow+0.14*wash;
    let front=heat*(band(crest,0.,0.19)+0.43*band(crest+0.64,0.,0.13));
    let wind=paper+vec2f(flow*0.46,flow*0.27)+front*0.21;
    let st=vec2f(wind.x-wind.y*0.44,wind.y+wind.x*0.25);
    let cell=floor(st);
    let f=fract(st);
    let cut=step(1.,f.x+f.y);
    let facet=grain(cell+cut*22.);
    let shards=pow(facet,3.)*(0.51+0.49*sin(time*2.7+facet*27.));
    let seam=faults(wind*1.15+clock*0.28+vec2f(flow,wash-0.5)*0.29);
    let filament=band(seam,0.,0.047)*(0.26+0.74*wash);
    let film=band(seam,0.,0.26);
    let edgeHeat=smoothstep(0.71,1.04,edge+flow*0.1);
    let root=pow(saturate(base),6.)*select(0.67,1.22,wall);
    let bright=0.33*shards+0.19*film+0.68*edgeHeat+root+force*0.93+front;
    let vein=filament*(0.41+0.55*base+1.11*force)+band(crest,0.,0.033)*heat;
    let core=vec3f(1.55,0.39,0.005)*(0.39+bright)+vec3f(1.77,1.18,0.14)*(vein+front*0.28);
    let tint=mix(core,vec3f(3.4,1.93,0.67),force*band(dist,0.04,0.52));
    let shade=select(1.,0.34+0.26*edgeHeat,dome);
    let facets=select(0.18,0.48,wall)*shards;
    let opacity=shade*(0.044+facets+0.061*film+0.126*edgeHeat+0.21*root+select(0.51,0.19,wall)*vein)+0.23*force+0.31*front;
    if burning {
        let flicker=brush(paper*2.4+vec2f(0.,-time*2.7));
        let hot=band(dist+0.24*flow,0.32,1.95)*(0.84+0.16*flicker);
        let line=band(seam,0.006,0.079)*hot;
        let char=mix(tint,vec3f(1.31,0.106,0.003),hot*0.81);
        return vec4f(char+vec3f(2.9,1.77,0.28)*line,saturate(opacity+hot*0.27+line)*contact.a);
    }
    return vec4f(tint,saturate(opacity)*contact.a);
}

fn discharge(p:vec3f, x:f32, y:f32, width:f32, seed:f32, power:f32, aa:f32) -> vec4f {
    let st=vec2f(p.x+p.y*0.65,p.z-p.y*0.82);
    let fine=brush(st*62.)-0.5;
    let bend=brush(st*18.)-0.5;
    let grainy=brush(st*7.);
    let thick=smoothstep(0.04,0.38,width);
    let q=y+(bend*0.16+fine*0.043)*mix(0.81,0.38,thick);
    let r=abs(q);
    let filament=mix(0.112,0.071,thick)*(0.75+grainy*0.5+fine*0.23);
    let core=band(q,max(0.,filament-aa),filament+aa);
    let sheath=exp2(-r*9.);
    let haze=exp2(-r*3.6)*band(y,0.65,1.);
    let split=q+(0.25+bend*0.37+fine*0.095)*select(1.,-1.,seed<0.5);
    let thread=band(split,0.008,0.047+aa*0.46)*smoothstep(0.4,0.85,seed);
    let blue=mix(vec3f(0.059,0.115,2.9),vec3f(0.023,1.5,3.85),sheath*1.4);
    let light=mix(blue,vec3f(3.64,4.11,4.7),core);
    return vec4f(light+thread*vec3f(0.24,0.85,1.12),power*saturate(core+sheath*1.11+haze*0.34+thread*0.28));
}

fn furnace(h:f32) -> vec3f {
    var col=mix(vec3f(0.41,0.006,0.001),vec3f(1.49,0.089,0.002),smoothstep(-0.03,0.21,h));
    col=mix(col,vec3f(1.99,0.42,0.011),smoothstep(0.24,0.4,h));
    col=mix(col,vec3f(2.49,1.01,0.073),smoothstep(0.48,0.66,h));
    return mix(col,vec3f(3.55,2.86,1.39),smoothstep(0.72,0.94,h));
}

// Stretch the fine strokes along the flow and bend them with the slower rolling front.
fn eddies(st:vec2f,t:f32) -> f32 {
    let roll=brush(st*vec2f(0.79,0.54)+vec2f(0.,t*0.32))-0.5;
    let a=st+vec2f(0.49,1.45)*roll;
    let mid=brush(a*vec2f(1.62,1.84)+t*0.12)-0.5;
    let b=a+vec2f(-0.61,0.91)*mid;
    let small=brush(b*vec2f(2.9,3.8))-0.5;
    let fleck=brush(b*vec2f(5.6,7.3)+small*0.52)-0.5;
    return roll*0.64+mid*0.55+small*0.28+fleck*0.11;
}

fn combustion(uv:vec2f, k:i32, c:vec4f, seed:f32, time:f32) -> vec4f {
    let t=time*c.b;
    let x=uv.x;
    let taper=max(0.035,(0.55+1.9*x)*(1.-x));
    let y=select(uv.y,uv.y*0.8/taper,k==20);
    if k==8 {
        let q=vec2f(x*1.37,y*1.29);
        let r=length(q);
        let radial=q/(0.18+r);
        let flow=q*3.4+vec2f(1.,0.)*t+radial.yx*vec2f(-1.,1.)*sin(r*4.-t*0.46);
        let burn=eddies(flow+seed,t);
        let edge=r+burn*(0.49-0.28*x)-0.11*radial.x;
        let hot=1.03-edge*1.09+0.14*x-burn*0.39+0.08*c.r;
        let plume=band(edge,0.71,1.11)*band(r,0.94,1.27);
        return vec4f(furnace(hot),plume*c.a);
    }
    let jet=k==7;
    let flowing=jet&&seed>=0.;
    let a=select(x*select(1.92,4.3,jet),seed*1.14,flowing);
    let phase=a*1.51-t*0.9+select(seed,0.,flowing);
    let bend=sin(phase+1.7*y)+0.38*sin(2.34*phase+seed);
    let q=y+c.g*bend*(1.-y*y);
    let st=vec2f(a-t,q*select(2.27,4.6,jet)+select(seed,0.,flowing)+0.38*sin(phase*0.69));
    let curl=brush(st*vec2f(0.64,0.48)+t*0.13)-0.5;
    let noise=eddies(st+vec2f(-1.08*q,1.73)*curl,t);
    let fold=abs(q+curl*0.42+noise*0.27);
    let edge=fold*1.04-noise*1.04;
    let h=c.r-edge-select(x*select(0.24,0.37,jet),0.,flowing);
    let opacity=smoothstep(-0.06,0.094,h)*band(y,0.65,1.);
    let base=select(smoothstep(0.,0.15,x),1.,jet);
    return vec4f(furnace(h),c.a*opacity*base*band(x,0.82,1.));
}

// Healing breath, kinds 121, 129, 132, 134, 137, 170 and 171.
// Bristles along a stroke. x is broad tone, y is fine fibre, both 0..1.
fn bristle(x:f32,y:f32,seed:f32,flow:f32) -> vec2f {
    let bend=0.10*sin(x*5.+seed*2.+flow*0.6);
    let v=y+bend;
    let broad=brush(vec2f(x*2.1-flow+seed*3.7,v*2.6+seed*5.));
    let fine=brush(vec2f(x*3.4-flow*1.7+seed,v*9.5+seed*9.))*0.65+brush(vec2f(x*6.-flow*2.3,v*15.+seed*4.))*0.35;
    return vec2f(broad,fine);
}
// Reach of Mend and Revive on the ground: a gentle rim of uneven width and a wash that thins
// toward an open middle. c is radius, gold, soft (no marked edge) and opacity.
fn exhale(uv:vec2f,c:vec4f,age:f32) -> vec4f {
    let d=length(uv);
    if d>1. { return vec4f(0.); }
    let e=c.r*(1.-d);
    let gold=c.g>0.5;
    let dir=uv/max(d,0.001);
    let s=0.35*age;
    let drift=vec2f(dir.x*cos(s)-dir.y*sin(s),dir.x*sin(s)+dir.y*cos(s));
    let grow=smoothstep(0.1,2.2,c.r);
    let swell=cloud(vec3f(drift*(1.1+0.25*c.r),0.5*age));
    let n=turb(vec3f(uv*c.r*0.62,3.+0.35*age));
    let deep=select(vec3f(0.022,0.260,0.120),vec3f(0.36,0.17,0.040),gold);
    let base=select(vec3f(0.070,0.550,0.235),vec3f(0.82,0.40,0.070),gold);
    let pale=select(vec3f(0.250,0.900,0.420),vec3f(1.00,0.72,0.28),gold);
    // Parts of the ring let go first as it fades.
    let hold=smoothstep(0.,0.70,c.a*1.35-0.35*swell-0.0001);
    let wide=(0.14+0.34*swell)*(0.3+0.7*grow);
    // Broad petals lean along the ribbons and end at different lengths, so no line runs round.
    let lean=0.5*e;
    let way=vec2f(drift.x*cos(lean)-drift.y*sin(lean),drift.x*sin(lean)+drift.y*cos(lean));
    let petal=smoothstep(0.34,0.70,0.72*brush(way*(1.6+0.75*c.r)+9.)+0.28*brush(way*c.r*4.6+3.));
    let tip=grow*(0.01+0.20*brush(dir*c.r*1.7+vec2f(5.,0.3*age)));
    let rim=(1.-c.b)*petal*smoothstep(0.,0.16*grow+0.05,e-tip)*(1.-smoothstep(wide*(0.4+0.5*petal),wide+0.20+0.5*petal,e));
    let wash=smoothstep(0.,mix(0.45,0.8,c.b),e-tip)*(1.-smoothstep(0.4,(1.5+1.4*swell)*grow+0.2,e+1.3*(n-0.5)));
    let tone=0.5*swell+0.5*n+0.25*rim;
    let col=mix(mix(deep,base,smoothstep(0.30,0.55,tone)),pale,smoothstep(0.58,0.85,tone)*0.7);
    return vec4f(col,hold*saturate(rim*(0.14+0.62*swell*swell+0.20*n)+wash*(0.05+0.26*n)));
}
fn breath(k:i32,x:f32,y:f32,c:vec4f,offset:f32,time:f32) -> vec4f {
    if k==121 {
        // Fine hair, or a round mote when offset is negative.
        let d=select(abs(y),length(vec2f(x*2.-1.,y)),offset<0.);
        return vec4f(c.rgb*mix(1.,0.72,smoothstep(0.25,0.8,d)),c.a*(1.-smoothstep(0.38,0.98,d)));
    }
    if k==132 { return exhale(vec2f(x*2.-1.,y),c,offset); }
    if k==170 {
        // A broad ribbon of light: two soft tones and a paler heart that wanders across it.
        let wave=brush(vec2f(x*3.1-time*0.5,offset*3.7));
        let v=y+0.30*(wave-0.5);
        let bank=brush(vec2f(x*4.3-time*0.7+offset,y*1.5+offset*5.));
        let body=1.-smoothstep(0.38,0.98,abs(y)+0.22*(bank-0.5));
        let ends=smoothstep(0.,0.24,x)*(1.-smoothstep(0.80,1.,x));
        let heart=exp2(-pow((v-0.12)/0.42,2.)*2.);
        let light=smoothstep(-0.55,0.45,v+0.5*(bank-0.5));
        let col=mix(c.rgb*0.55,c.rgb,light)+(c.rgb*0.16+vec3f(0.03,0.04,0.02))*heart;
        return vec4f(col,c.a*ends*body*(0.62+0.38*heart));
    }
    if k==171 {
        // A mote like a small leaf, lighter on one side of its rib.
        let u=x*2.-1.;
        let w=0.92*pow(max(1.-u*u,0.),0.8)*(1.-0.25*u);
        let d=abs(y)-w;
        let col=c.rgb*mix(0.62,1.1,smoothstep(-0.12,0.12,y+0.1*u));
        return vec4f(col,c.a*(1.-smoothstep(-0.30,0.02,d)));
    }
    if k==137 {
        // Plain light: a smooth falloff to nothing at every edge.
        let ends=smoothstep(0.,0.34,min(x,1.-x));
        let fall=(1.-y*y)*(1.-y*y);
        return vec4f(c.rgb,c.a*ends*fall*exp2(-1.6*y*y));
    }
    if k==134 {
        // A strand and its close glow share one strip.
        let v=y*2.1;
        let s=bristle(x*0.62,v,offset,time*1.5);
        let d=abs(v)+0.42*(s.x-0.5);
        let body=(1.-smoothstep(0.18,0.86,d))*(1.-smoothstep(0.8,1.,abs(v)));
        let thread=smoothstep(0.56,0.80,s.y);
        let core=exp2(-pow((v+0.16*(s.x-0.5))/0.17,2.));
        let near=pow(1.-y*y,2.)*exp2(-2.6*y*y);
        let line=saturate(body*(0.40+0.72*s.y)+0.92*core);
        let col=c.rgb*(0.72+0.30*thread+0.45*core)+vec3f(0.05,0.16,0.07)*core;
        let light=c.rgb*0.72;
        return vec4f(mix(light,col,line),c.a*max(line,0.46*near));
    }
    let s=bristle(x,y,offset,time*0.45);
    // Ends part along the bristles, so they fray instead of closing to a point.
    let end=min(x*3.1,(1.-x)*2.2);
    let d=abs(y)+0.42*(s.x-0.5);
    let body=(1.-smoothstep(0.18,0.86,d))*(1.-smoothstep(0.8,1.,abs(y)));
    let tear=smoothstep(0.10,0.62,end-0.85*(1.-s.y));
    let thread=smoothstep(0.56,0.80,s.y);
    let light=smoothstep(-0.35,0.65,y+0.9*(s.x-0.5));
    let col=c.rgb*(0.58+0.42*light+0.62*thread*body+0.30*thread);
    return vec4f(col,c.a*saturate(body*tear*(0.42+0.76*s.y)));
}

// Held Nova and Burst. The ground inside a field: c is its reach, its strength, the spell
// (0 arcane, 1 lightning, 2 Mend, 3 Revive) and how far the swell has run. Past the reach a swell dies away.
fn charged(q:vec2f,c:vec4f,seed:f32,time:f32) -> vec4f {
    let d=length(q);
    if d>c.r { return vec4f(0.); }
    let e=c.r-d;
    let dir=q/max(d,0.001);
    let slow=time*0.32;
    let warp=vec2f(brush(q*0.9+vec2f(slow,seed)),brush(q*0.9+vec2f(seed+17.,-slow)))-0.5;
    let front=c.a-d;
    let roll=smoothstep(0.,0.22,front)*exp2(-front*1.5)*smoothstep(0.,0.6,c.a)*(1.-smoothstep(0.,1.1,c.a-c.r));
    let near=exp2(-e*1.7);
    // Some places are strong and some nearly open, and they wander.
    let part=smoothstep(0.22,0.66,brush(dir*c.r*0.9+vec2f(seed*3.+slow*0.7,4.-slow)));
    if c.b<0.5 {
        // Brushed strokes of plasma run out to the border and end there at slightly different
        // lengths, like the last light of the burst.
        let ray=brush(dir*c.r*4.6+vec2f(d*0.45,seed+slow*0.9));
        let hairs=brush(dir*c.r*15.+vec2f(seed,d*0.9-slow*1.4));
        let stroke=smoothstep(0.50,0.86,ray+0.55*(hairs-0.5));
        let tip=0.02+0.19*brush(dir*c.r*3.7+vec2f(seed-slow,7.));
        let long=0.30+1.15*pow(brush(dir*c.r*2.1+vec2f(slow*1.2,seed)),2.);
        let along=(e-tip)/long;
        let body=smoothstep(0.,0.10,along)*pow(saturate(1.-along),1.6);
        // Fainter shreds drift over the ground inside.
        let a=q*1.1+warp*2.4;
        let v=abs(brush(a+vec2f(0.,slow*1.3))+0.45*brush(a*2.3-slow)-0.72);
        let shred=(1.-smoothstep(0.02,0.15,v+0.10*hairs))*smoothstep(0.42,0.75,brush(q*0.8+vec2f(seed,slow*1.6)));
        let wash=near*(0.4+0.6*part)*(0.5+0.5*ray)*smoothstep(0.,0.16,e-0.6*tip);
        let edge=body*stroke*(0.30+0.70*part);
        let light=saturate(edge*0.95+shred*(0.10+0.16*near+0.50*roll)+roll*(0.10+0.42*stroke)+wash*0.17);
        let heat=saturate(edge*edge*(0.35+0.9*hairs)+0.55*roll*stroke*hairs);
        let rose=mix(vec3f(0.30,0.002,0.46),vec3f(1.50,0.006,0.50),saturate(edge+0.8*roll*stroke+0.35*near));
        return vec4f(mix(rose,vec3f(2.7,1.15,1.95),heat),c.g*light);
    }
    if c.b>1.5 {
        // Breath of life: broad petals that lean into a slow turn, over a faint wash.
        let gold=c.b>2.5;
        let lean=slow*0.6+0.42*e;
        let turned=vec2f(dir.x*cos(lean)-dir.y*sin(lean),dir.x*sin(lean)+dir.y*cos(lean));
        let petal=brush(turned*(2.2+0.9*c.r)+vec2f(seed,slow*0.8));
        let fine=brush(turned*c.r*6.+vec2f(seed+e*1.3,3.-slow));
        let tip=0.02+0.18*brush(dir*c.r*1.9+vec2f(seed-slow,7.));
        let long=0.35+1.25*petal*petal;
        let along=(e-tip)/long;
        let body=smoothstep(0.,0.16,along)*pow(saturate(1.-along),1.4);
        let edge=body*smoothstep(0.22,0.72,petal+0.28*(fine-0.5));
        let wash=near*smoothstep(0.,0.25,e-0.7*tip)*(0.5+0.5*warp.x+0.5*part);
        let deep=select(vec3f(0.022,0.260,0.120),vec3f(0.36,0.17,0.040),gold);
        let base=select(vec3f(0.070,0.550,0.235),vec3f(0.82,0.40,0.070),gold);
        let pale=select(vec3f(0.250,0.900,0.420),vec3f(1.00,0.72,0.28),gold);
        let tone=0.65*edge+0.30*fine+0.35*roll;
        let col=mix(mix(deep,base,smoothstep(0.18,0.45,tone)),pale,smoothstep(0.50,0.85,tone)*0.8);
        return vec4f(col,c.g*saturate(edge*0.66+wash*0.20+roll*(0.12+0.24*petal)));
    }
    // Charge in the ground: short cracks of light that jump, never all at once.
    let beat=floor(time*11.);
    let seam=faults(q*1.25+warp*0.5+seed);
    let crack=(1.-smoothstep(0.012,0.040,seam))*smoothstep(0.50,0.68,brush(q*2.3+seed+0.3*beat));
    let lit=smoothstep(0.60,0.80,brush(q*1.05+vec2f(beat*1.7,beat*0.9)));
    let jump=smoothstep(0.50,0.74,brush(dir*c.r*1.6+vec2f(beat*2.3,seed)));
    let hem=0.02+0.16*brush(dir*c.r*4.+vec2f(seed,beat*0.37));
    let wash=exp2(-e*2.6)*smoothstep(0.,0.14,e-hem)*(0.35+0.65*part);
    let pull=0.10+0.95*near*near+0.8*roll;
    let light=saturate(crack*(0.26+0.9*max(lit,jump*near))*pull*smoothstep(0.,0.05,e-0.5*hem)+wash*(0.15+0.10*jump)+roll*0.10);
    let col=mix(vec3f(0.020,0.16,1.05),vec3f(1.6,2.7,4.0),saturate(crack*max(lit,jump)*pull));
    return vec4f(col,c.g*smoothstep(0.,0.03,e)*light);
}
// A slow strand of arcane plasma: hot heart, rose skin and a violet fold that crosses it.
fn strand(x:f32,y:f32,c:vec4f,seed:f32,time:f32) -> vec4f {
    let run=x*c.r;
    let drag=brush(vec2f(run*3.1-time*1.1,seed+y*1.2))-0.5;
    let fine=brush(vec2f(run*9.-time*2.3,seed*3.+y*4.))-0.5;
    let v=y+0.42*drag+0.12*fine;
    let ends=smoothstep(0.,0.22,min(x,1.-x));
    let heart=1.-smoothstep(0.05,0.17,abs(v));
    let skin=1.-smoothstep(0.17,0.42,abs(v)+0.10*fine);
    let fold=v-0.34*sin(run*2.6-time*1.7+seed);
    let shade=band(fold,0.05,0.15)*skin;
    let glow=exp2(-6.*v*v)*(1.-y*y)*(1.-y*y);
    var col=mix(vec3f(1.55,0.004,0.55),vec3f(3.0,1.5,2.3),heart);
    col=mix(col,vec3f(0.30,0.004,0.52),0.75*shade);
    return vec4f(col,c.a*ends*max(max(skin*0.92,heart),glow*0.30));
}

// What ties a ghost to its body: one thin pale line with light running slowly along it.
fn tether(x:f32,y:f32,c:vec4f,seed:f32,time:f32) -> vec4f {
    let run=x*c.r;
    let drag=brush(vec2f(run*1.7-time*0.35,seed))-0.5;
    let fine=brush(vec2f(run*7.-time*0.8,seed*3.+y*2.))-0.5;
    let v=y+0.62*drag+0.14*fine;
    let ends=smoothstep(0.,0.07,min(x,1.-x)*c.r);
    let heart=1.-smoothstep(0.06,0.17,abs(v));
    let skin=1.-smoothstep(0.15,0.38,abs(v)+0.10*fine);
    let pulse=0.35+0.65*smoothstep(0.35,0.75,brush(vec2f(run*1.3-time*0.55,seed+7.)));
    let col=mix(vec3f(0.13,0.24,0.42),vec3f(0.95,1.18,1.40),heart*pulse);
    return vec4f(col,c.a*ends*max(skin*0.55,heart*(0.55+0.45*pulse)));
}

// A weak spot in a shield: thinned and dark, with cracks that glow while it closes.
// c is the force of the hit, how far it has healed and how bright the shield is.
fn worn(q:vec2f,c:vec4f,seed:f32) -> vec4f {
    let d=length(q)+0.30*(brush(q*2.6+seed)-0.5);
    let r=(0.34+0.50*c.r)*(1.-smoothstep(0.10,1.,c.g));
    let hole=(1.-smoothstep(r-0.22,r+0.02,d))*smoothstep(0.,0.12,r);
    let seam=faults(q*2.3+seed);
    let crack=(1.-smoothstep(0.012,0.075,seam))*(1.-smoothstep(r*0.9,r+0.26,d))*smoothstep(0.,0.10,r);
    let lip=band(d-r,0.015,0.085)*smoothstep(0.,0.15,r)*(0.45+0.55*brush(q*5.+seed));
    let heat=saturate(crack*(1.2-c.g)+lip*0.55);
    let col=mix(vec3f(0.13,0.028,0.012),mix(vec3f(1.50,0.36,0.01),vec3f(3.2,1.75,0.55),heat*(1.-c.g)),saturate(heat*1.6));
    let edge=1.-smoothstep(0.84,1.,max(abs(q.x),abs(q.y))/(0.62+0.38*c.r));
    return vec4f(col,c.a*edge*saturate(hole*(0.30+0.28*c.r)*(1.-0.6*c.g)+heat*0.80));
}
// The orb before it flies: the round head of `orb`, mirrored.
fn ball(q:vec2f,c:vec4f,t:f32) -> vec4f {
    let d=0.53-abs(q.x)/0.55;
    let head=orb((3.-d)/3.47,q.y/0.68,3.,t);
    let edge=1.-smoothstep(0.80,1.,max(abs(q.x)/0.52,abs(q.y)/0.64));
    // Matter still winds up in it: rose and violet folds turn round a small hot heart, which
    // fills the orb by the time it leaves. c.r is how far it has come.
    let p=vec2f(q.x,q.y);
    let r=length(p);
    let turn=t*3.1-r*9.;
    let w=vec2f(p.x*cos(turn)-p.y*sin(turn),p.x*sin(turn)+p.y*cos(turn));
    let fold=brush(w*7.5+3.)+0.4*brush(w*17.)-0.7;
    let open=smoothstep(0.05+0.13*c.r,0.12+0.17*c.r,r+0.10*fold);
    let skin=mix(vec3f(0.42,0.002,0.50),vec3f(1.75,0.010,0.52),smoothstep(-0.18,0.16,fold));
    let line=band(fold-0.05,0.015,0.07)*vec3f(1.1,0.75,0.85);
    let col=mix(head.rgb,skin+line,open*(1.-0.35*c.r)*step(r,0.40));
    return vec4f(col,head.a*c.a*edge);
}

// Fire, kinds 100-104. `tones` matches `tone` in blaze.rs.
fn hash3(p:vec3f) -> f32 {
    var q=fract(p*vec3f(0.1031,0.1030,0.0973));
    q+=dot(q,q.zyx+31.32);
    return fract((q.x+q.y)*q.z);
}
fn cloud(p:vec3f) -> f32 {
    let c=floor(p);
    let g=fract(p);
    let f=g*g*(3.-2.*g);
    let o=vec2f(0.,1.);
    let a=mix(mix(hash3(c),hash3(c+o.yxx),f.x),mix(hash3(c+o.xyx),hash3(c+o.yyx),f.x),f.y);
    let b=mix(mix(hash3(c+o.xxy),hash3(c+o.yxy),f.x),mix(hash3(c+o.xyy),hash3(c+o.yyy),f.x),f.y);
    return mix(a,b,f.z);
}
// Each octave is turned and pushed by the last, so no cell edges line up into a pattern.
fn turb(p:vec3f) -> f32 {
    let a=cloud(p);
    let q=vec3f(0.8*p.y+0.6*p.z,-0.8*p.x+0.36*p.y-0.48*p.z,-0.6*p.x-0.48*p.y+0.64*p.z)*2.03+vec3f(a*1.7,3.1-a,7.7);
    let b=cloud(q);
    let r=vec3f(0.6*q.y-0.8*q.z,0.8*q.x+0.48*q.y+0.36*q.z,0.6*q.x-0.64*q.y-0.48*q.z)*2.17+vec3f(b*1.3,9.2,b);
    return a*0.53+b*0.31+cloud(r)*0.16;
}
// The steps are wide and overlap, so a hint of them stays inside a continuous glow.
fn tones(t:f32) -> vec3f {
    let w=0.39;
    var col=mix(vec3f(0.060,0.040,0.050),vec3f(0.50,0.045,0.011),smoothstep(0.5-w,0.5+w,t));
    col=mix(col,vec3f(1.12,0.215,0.021),smoothstep(1.5-w,1.5+w,t));
    col=mix(col,vec3f(1.56,0.62,0.066),smoothstep(2.5-w,2.5+w,t));
    return mix(col,vec3f(2.10,1.50,0.66),smoothstep(3.5-w,3.5+w,t));
}
// The whole body of a blast in one card: a few masses melted together and torn by gaps.
// c is progress, reach in metres, the angle of a ward's normal (9 without a ward) and of the flight.
// `tones` without the steps, so heat runs on evenly inside a mass.
fn embers(t:f32) -> vec3f {
    var col=mix(vec3f(0.060,0.040,0.050),vec3f(0.40,0.040,0.012),saturate(t));
    col=mix(col,vec3f(1.05,0.190,0.020),smoothstep(0.7,2.1,t));
    col=mix(col,vec3f(1.52,0.52,0.052),smoothstep(1.6,3.2,t));
    return mix(col,vec3f(2.05,1.36,0.52),smoothstep(2.9,4.,t));
}
// `heavy` rises into a leaning column that comes apart from below.
fn blast(uv:vec2f,c:vec4f,seed:f32,heavy:bool) -> vec4f {
    let t=c.r;
    let q=select(uv*1.6,uv*vec2f(1.6,2.1)+vec2f(0.,0.55),heavy);
    let e=1.-exp(select(-7.,-5.,heavy)*t);
    let lean=select(-0.30,0.30,fract(seed)>0.5);
    let far=length(q);
    let way=q/max(far,0.001);
    let warded=c.b<8.;
    let wall=vec2f(cos(c.b),sin(c.b));
    // The paint swells with the fire and streams outward and up.
    let fine=(1.5+0.35*c.g)*mix(1.7,1.,e);
    let flow=q*fine-vec2f(0.,1.5*t);
    let n=turb(vec3f(flow,seed+1.3*t))-0.5;
    let m=turb(vec3f(flow.yx*1.9+n*2.2,seed*1.7-1.8*t))-0.5;
    let lick=turb(vec3f(way*2.6,far*0.8-1.7*e+seed))-0.5;
    let w=q+vec2f(n,m)*0.62;
    var sum=0.;
    let count=select(6,9,heavy);
    for(var i=0;i<count;i++){
        let j=f32(i);
        let a=vec3f(grain(vec2f(j,seed*13.)),grain(vec2f(j+9.,seed*17.)),grain(vec2f(j+21.,seed*7.)));
        let turn=j*2.399+a.x*1.1+seed;
        var g=vec2f(cos(turn),sin(turn));
        if warded { g-=wall*min(dot(wall,g),0.)*2.; }
        let big=select(0.17+0.15*a.y,0.46+0.08*a.y,i<2);
        let out=select(0.52+0.22*a.y,0.16+0.14*a.y,i<2)*e;
        var mid=vec2f(g.x,g.y*0.74)*out+vec2f(0.,0.42*a.z*e+t*t*(0.25+0.6*a.z));
        if heavy {
            let up=(0.25+0.75*a.z)*(0.50*e+0.85*t);
            mid=vec2f(g.x,g.y*0.74)*out*(1.-0.45*a.z*t)+vec2f(lean*up*up,up-0.12);
        }
        sum+=exp(-7.*(length(w-mid)-big*(0.45+0.65*e)));
    }
    var body=min(log(sum+0.00001)/7.,0.5);
    if warded { body-=1.4*smoothstep(0.02,-0.30,dot(q-vec2f(0.,0.12),wall)+0.4*n); }
    // Every place cools and tears at its own time, so nothing fades as a whole.
    let local=t+0.75*n+0.30*m+select(0.,0.55*t*smoothstep(0.75,-0.35,q.y+0.6*n),heavy);
    let worn=smoothstep(0.24,1.12,local);
    // Dark streaks run outward with the fire.
    let bent=normalize(q+0.55*vec2f(m,n)+vec2f(0.001,0.24));
    let streak=(turb(vec3f(bent*(1.9+0.3*c.g)+n*1.3,far*1.7-2.3*e-t+seed*2.3))-0.5)*smoothstep(0.12,0.65,far);
    let gap=smoothstep(0.02,0.26,-0.9*m-0.6*n-0.02+0.20*worn);
    var h=body+0.55*n+0.30*m+1.3*lick*smoothstep(0.25,0.9,far)*e+0.10*smoothstep(1.9,1.3,c.g)-0.95*worn-0.34*gap*smoothstep(0.08,0.4,t);
    // It opens round whoever it struck, just past the contact.
    let who=(q*c.g-vec2f(0.5*cos(c.a),0.37*sin(c.a)+0.6-0.13*c.g))/vec2f(0.50,0.80);
    h-=select(1.,0.,warded)*0.62*smoothstep(1.7,0.2,length(who)+3.*n)*smoothstep(0.10,0.28,t);
    // Hot and deep in the middle of a mass, darker toward its edge.
    let deep=1.-exp(-3.4*max(h,0.));
    let hot=1.25+2.3*deep-3.1*max(local-0.10,0.)+3.8*m+2.4*n+2.6*streak-1.9*gap;
    let hit=smoothstep(0.10,0.03,t)*smoothstep(select(0.50,0.34,heavy),0.05,far+0.5*m);
    let heat=clamp(hot+select(2.2,1.5,heavy)*hit,0.,3.9);
    let ash=smoothstep(-0.25,0.3,n+m+0.35*q.y);
    let live=smoothstep(0.2,1.7,heat);
    let col=mix(embers(heat),vec3f(0.118,0.088,0.106),ash*smoothstep(1.0,0.25,heat));
    let thick=mix(0.60-0.35*t,0.96,live);
    return vec4f(col,smoothstep(0.,mix(0.50,0.24,live),h)*thick*smoothstep(1.,0.86,max(abs(uv.x),abs(uv.y))));
}
fn fire(k:i32,p:vec3f,x:f32,y:f32,c:vec4f,offset:f32,time:f32,texel:f32) -> vec4f {
    let uv=vec2f(x*2.-1.,y);
    if k==100 {
        // A stream: long streaks that bend round broad rolls.
        let q=y/c.g;
        let a=offset-time*c.b;
        let body=1.-q*q;
        let n=turb(vec3f(a*0.8+0.5*q*q,q*(0.8+0.5*c.g),0.7*sqrt(max(body,0.))+time*0.35))-0.5;
        let streak=turb(vec3f(a*0.62+n*1.5+3.,q*(2.2+1.9*c.g)+n*2.4,time*0.8+0.13*offset))-0.5;
        let h=body*1.05+n*1.3+streak*0.9-0.2-(1.-c.a)*1.3-0.5*smoothstep(0.1,-0.7,c.r);
        let t=0.85+2.4*(c.r+body*0.85-1.08)+n*2.3+streak*3.9;
        return vec4f(tones(min(t,3.7)),0.96*(1.-exp(-3.4*max(h,0.)))*smoothstep(0.,0.22,body)*smoothstep(0.,0.4,p.y));
    }
    if k==101 {
        // A rolling mass: c is heat, radius, wear and the way to its lit side.
        let q=uv*1.4;
        let r=length(q);
        if r>1.38 {return vec4f(0.);}
        let lit=dot(q,vec2f(cos(c.a),sin(c.a)));
        let z=sqrt(max(1.45-r*r,0.));
        // The surface streams along its own axis and folds over at the front.
        let seed=vec3f(offset,offset*1.7,offset*0.6);
        let size=0.8+1.15*min(c.g,1.8);
        let roll=time*(1.1+0.35*sin(offset*7.));
        let s=vec3f(q.x*(0.72+0.24*r)-roll,q.y*1.15,z)*size;
        let n=turb(s+seed)-0.5;
        let m=turb(vec3f(s.x*1.3+n*1.4,s.y*2.7-n*1.8,s.z*1.8+roll*0.5)+seed.zxy)-0.5;
        let h=1.02-r+n*1.15+m*0.5-c.b*(1.3+1.1*m);
        // Live fire is lit from within. Shade only takes hold as it cools.
        let live=smoothstep(0.5,2.,c.r);
        let gap=smoothstep(0.1,0.95,-lit+n*0.7+0.12*r);
        let raw=c.r-0.2+lit*0.4+n*2.5+m*3.+0.7*live*(0.6-r)-gap*mix(1.3,0.8,live);
        let t=min(mix(raw,max(raw,1.15+0.5*raw/3.),live),3.95);
        let ash=smoothstep(-0.4,0.45,lit*0.5+n*1.2+m*0.9);
        let col=mix(tones(t),vec3f(0.118,0.088,0.106),ash*smoothstep(0.6,0.1,t));
        let thick=mix(0.76-0.4*c.b,0.96,smoothstep(0.1,1.5,t));
        // Large masses thin out toward the ground instead of ending in a straight cut.
        return vec4f(col,smoothstep(0.,0.1+0.5*c.g,p.y)*thick*smoothstep(0.,mix(0.6,0.44,live),h)*smoothstep(1.38,1.15,r));
    }
    if k==102 {
        // A torn wisp: c is heat, half width, speed, length.
        let a=x*c.a/max(c.g,0.02)*0.5-time*c.b;
        let n=turb(vec3f(a*0.8+offset,y*1.5,offset*1.3))*0.6+turb(vec3f(a*1.5,y*4.6+offset,offset))*0.4-0.5;
        let w=2.1*sqrt(x)*pow(max(1.-x,0.),0.6)*0.72;
        let h=w-abs(y+0.36*x*sin(x*4.6-time*7.+offset))+n*(0.4+2.*x)-0.45*x*x;
        let t=min(c.r-1.3*x+n*1.8,1.05+2.5*h+n*1.4);
        return vec4f(tones(t),0.9*smoothstep(0.,0.5,h)*(1.-0.45*x)*smoothstep(0.,0.06,w)*smoothstep(1.,0.75,abs(y)));
    }
    if k==108 {
        // A long tongue, root to tip: c is heat, half width, length, wear.
        let a=x*c.b;
        let run=time*(2.2+0.12*offset)+offset;
        let n=turb(vec3f(a*1.15-run,y*(0.55+1.1*c.g)+offset,time*0.5+offset))-0.5;
        let streak=turb(vec3f(a*0.8-run*0.8+n,y*(1.5+2.2*c.g)+n*1.6,offset*1.7))-0.5;
        let w=smoothstep(0.,0.2,x)*pow(max(1.-x,0.),0.72)*0.86;
        let v=abs(y+0.26*x*sin(a*2.3-time*5.+offset));
        let h=w-v+n*(0.35+1.3*x)-c.a*(0.35+1.1*(streak+0.5));
        // Rents run along the flame and widen toward the tip.
        let rent=smoothstep(0.06,0.26,streak-0.16+0.22*x);
        let t=c.r-1.15*x+1.2*(w-v)-0.35+n*2.2+streak*2.4-1.1*rent;
        return vec4f(tones(clamp(t,0.7,3.9)),0.95*smoothstep(0.,0.30,h)*(1.-0.55*rent*x)*smoothstep(1.,0.86,abs(y)));
    }
    // Soot feathers into the ground around it.
    let st=p.xz*1.3+vec2f(c.b*0.3,c.b*0.17);
    let r=length(uv)+(brush(st)-0.5)*0.4;
    let soft=1.-smoothstep(0.3,0.95,r);
    let near=1.-smoothstep(0.1,0.62,r);
    let col=mix(vec3f(0.032,0.020,0.020),vec3f(0.44,0.060,0.009),near*saturate(c.r)*0.8);
    return vec4f(col,c.a*(0.5*soft+0.3*near)*smoothstep(1.,0.9,length(uv)));
}
// Painted ice, kinds 160-168: matte painted ice, lit like the boulders.
// Cards carry metres in ink.xy; solids are traced per pixel in that space.
// 160 spear, 161 wake, 162 chunk, 163 frost puff, 164 leg ice, 165 frost on the ground,
// 166 settled Frost, 167 front of the Frost burst, 168 ice on a frozen body.
// c.r is a length, c.g the roll, c.b seed plus crack.
const SPEAR=0.142;                       // half width at the swell
// Shade, middle and lit tone.
const ICE=mat3x3f(vec3f(0.014,0.040,0.112),vec3f(0.092,0.192,0.330),vec3f(0.355,0.480,0.580));

fn spun(q:vec3f,a:f32) -> vec3f {
    let s=sin(a);
    let o=cos(a);
    return vec3f(q.x,q.y*o-q.z*s,q.y*s+q.z*o);
}
// The faces of one piece, set once per pixel by hew(). Spears and chunks use xy as a direction across
// the piece. Leg ice uses pairs: a centre with its size, then the turn of that lump.
var<private> face:array<vec4f,14>;
// How much slimmer than a power 1 spear. Longer spears do not thicken as fast.
var<private> slim:f32=1.;
var<private> lumps:i32=7;
fn hew(k:i32,seed:f32,roll:f32,long:f32,lean:vec2f,bone:vec3f) {
    if k==168 {
        // Uneven lumps wound along a limb. One unit is the girth of the limb.
        let b1=normalize(cross(bone,vec3f(0.31,0.22,0.93)));
        let b2=normalize(cross(bone,b1));
        for (var i=0;i<lumps;i++) {
            let f=f32(i);
            let id=vec3f(f,seed,6.);
            let a=seed+f*2.4;
            let t=(f+0.2+0.6*hash3(id))/f32(lumps)-0.5;
            let arm=b1*cos(a)+b2*sin(a);
            // Only what lies on the near side of the body, so clothes show between the chunks.
            let r=(0.44+0.34*hash3(id+3.))*step(-0.15,dot(arm,normalize(scene.row[2].xyz)));
            face[2*i]=vec4f(bone*t+arm*(0.66+0.16*hash3(id+15.)),r);
            let b=6.283*hash3(id+7.);
            let e=1.3*hash3(id+11.)-0.65;
            face[2*i+1]=vec4f(cos(b),sin(b),cos(e),sin(e));
        }
        return;
    }
    if k==164 {
        for (var i=0;i<7;i++) {
            let f=f32(i);
            let id=vec3f(f,seed,2.);
            let low=i<4;
            let up=select(long*(0.30+0.17*(f-4.)+0.10*hash3(id+3.)),0.035+0.05*hash3(id+3.),low);
            let r=select(0.092-0.012*(f-4.),0.072+0.075*hash3(id),low)*smoothstep(0.,0.25,long);
            let a=seed+f*select(2.3,1.7,low);
            let side=select(0.070,0.120+0.05*hash3(id+15.),low);
            face[2*i]=vec4f(lean.x*up+cos(a)*side,up,lean.y*up+sin(a)*side,r);
            let b=6.283*hash3(id+7.);
            let t=1.3*hash3(id+11.)-0.65;
            face[2*i+1]=vec4f(cos(b),sin(b),cos(t),sin(t));
        }
        return;
    }
    for (var i=0;i<5;i++) {
        let id=vec3f(f32(i),seed,4.);
        let a=roll+1.2566*(f32(i)+0.55*hash3(id));
        face[i]=vec4f(cos(a),sin(a),6.283*hash3(id+5.),2.2+3.*hash3(id+9.));
    }
}
// How far a point lies inside the ice. x runs along a spear or chunk. Leg ice uses world offsets.
fn girth(k:i32,q:vec3f,long:f32,seed:f32) -> f32 {
    if k==164 || k==168 {
        // Rounded blocks frozen together, big ones round the boot and smaller ones up the shin.
        var sum=-1.;
        let melt=select(0.032,0.05,k==168);
        for (var i=0;i<lumps;i++) {
            let c=face[2*i];
            let e=face[2*i+1];
            let d=q-c.xyz;
            let u=vec2f(d.x*e.x+d.z*e.y,d.z*e.x-d.x*e.y);
            var v=vec3f(u.x*e.z-d.y*e.w,0.88*(u.x*e.w+d.y*e.z),1.12*u.y);
            // Slabs rather than pebbles on a body.
            if k==168 { v*=vec3f(1.12,0.66,1.20); v+=0.16*v.yzx; }
            let w=v*v*v*v;
            let g=c.w-sqrt(sqrt(w.x+w.y+w.z));
            let h=saturate(0.5+0.5*(sum-g)/melt);
            sum=mix(g,sum,h)+melt*h*(1.-h);
        }
        return select(min(sum,q.y+0.01),sum,k==168);
    }
    let rho=length(q.yz);
    // Broad hewn sides that swell and give way to each other. Every corner is rounded over.
    var sum=0.;
    for (var i=0;i<5;i++) {
        let f=face[i];
        let d=max(dot(q.yz,f.xy)/max(rho,0.0001)*(1.+0.17*sin(q.x*f.w+f.z)),0.);
        let d2=d*d;
        let d4=d2*d2;
        sum+=d4*d4*d2;
    }
    let across=rho*pow(max(sum,0.0001),0.1)*1.10;
    if k==160 {
        let t=q.x/long;
        if t<0. { return -rho+t*long; }
        // Small breaks along the sides, none at the point.
        let worn=1.+0.30*smoothstep(0.10,0.45,t)*(cloud(vec3f(q.x*6.5,q.yz*9.)+seed)-0.55);
        return SPEAR*slim*worn*(1.-exp2(-4.2*t))*(1.-0.98*smoothstep(0.24,0.95,t))-across;
    }
    let t=abs(q.x);
    let body=pow(max(1.-t,0.),0.45+0.35*fract(seed*0.37))*(1.+0.45*q.x*sin(seed*7.));
    let g=(0.29+0.20*fract(seed*0.61))*body-across-max(t-1.,0.);
    // One end is a point, the other a slanted break with its corner worn off.
    let snap=0.80*(q.x+0.30+0.35*fract(seed*0.23)+0.7*q.y*sin(seed*3.1)+0.6*q.z*cos(seed*2.3));
    let h=saturate(0.5+0.5*(g-snap)/0.10);
    return mix(g,snap,h)-0.10*h*(1.-h);
}
fn slope_of(k:i32,q:vec3f,long:f32,seed:f32,h:f32) -> vec3f {
    let o=girth(k,q,long,seed);
    return -vec3f(girth(k,q+vec3f(h,0.,0.),long,seed)-o,
        girth(k,q+vec3f(0.,h,0.),long,seed)-o,girth(k,q+vec3f(0.,0.,h),long,seed)-o)/h;
}
// Paint for ice in the light of the scene: cool from above, warm beside a lantern.
// `tone` runs from shade to lit.
fn painted(tone:f32,p:vec3f) -> vec3f { return tinted(tone,lamps(p)); }
// Lantern light in rgb and moonlight in a, so several tones at one place share the work.
fn lamps(p:vec3f) -> vec4f {
    return vec4f(pool(spill(p)),mix(0.80,1.,lit(p.xz-SUN.xz/SUN.y*p.y)));
}
fn tinted(tone:f32,lamp:vec4f) -> vec3f {
    var col=mix(ICE[0],ICE[1],smoothstep(0.26,0.44,tone));
    col=mix(col,ICE[2],smoothstep(0.58,0.76,tone));
    return col*lamp.a+lamp.rgb*(0.016+col*0.72);
}
// One layer of snow: flecks of uneven size, shape and strength. Few cells hold one.
fn flecks(at:vec2f,cells:f32,seed:f32,few:f32,px:f32) -> f32 {
    let q=askew(at)*cells+seed*vec2f(1.7,3.1);
    let id=floor(q);
    if grain(id+3.)<few { return 0.; }
    let to=fract(q)-0.3-0.4*vec2f(grain(id+11.),grain(id+29.));
    let a=6.28*grain(id+41.);
    let turned=vec2f(to.x*cos(a)+to.y*sin(a),to.y*cos(a)-to.x*sin(a));
    let g=grain(id+53.);
    let size=max(0.06+0.22*g*g*g,px*cells*0.8);
    let far=length(turned*vec2f(1.,1.+1.8*grain(id+61.)))*(0.75+0.5*brush(turned*9./size*0.2+id));
    let soft=mix(0.15,0.8,grain(id+71.));
    return (1.-smoothstep(size*(1.-soft),size,far))*(0.35+0.65*grain(id+83.));
}
// Pieces of ice on the ground, one to a cell and each with its own size. Returns how far inside a
// piece the place lies (negative outside), its number, and the way to its middle.
fn pieces(at:vec2f,few:f32,small:f32,big:f32) -> vec4f {
    let corner=floor(at);
    var one=9.;
    var two=9.;
    var best=vec3f(0.);
    for (var i=0;i<9;i++) {
        let id=corner+vec2f(f32(i%3)-1.,f32(i/3)-1.);
        let four=grains(id);
        // Pieces come and go by size, so none blinks while the field moves.
        let there=smoothstep(0.,0.16,few-four.z);
        if there<=0. { continue; }
        let to=id+0.12+0.76*four.xy-at;
        let a=6.283*four.w;
        let u=vec2f(to.x*cos(a)+to.y*sin(a),(to.y*cos(a)-to.x*sin(a))*1.32);
        // Six straight sides of unlike distance, with the corners worn off.
        let v=abs(u+vec2f(0.10,-0.07)*(four.x-0.5));
        let six=max(v.x*0.97,0.52*v.x+0.86*v.y);
        let far=mix(six,length(u),0.22)*1.06-mix(small,big,fract(four.w*17.3)*fract(four.w*17.3))*there;
        if far<one { two=one; one=far; best=vec3f(fract(four.z*37.7+four.w),to); }
        else { two=min(two,far); }
    }
    // Rounded where two of them meet.
    let a=-one;
    let b=(two-one)*0.5-0.022;
    let h=saturate(0.5+0.5*(b-a)/0.12);
    return vec4f(mix(b,a,h)-0.12*h*(1.-h),best);
}
// Settled frost on land: rime that thins out into grass and earth, with worn pieces of ice in it.
// c is how far it has grown, how much is left, and the full reach.
fn hoar(p:vec3f,q:vec2f,c:vec4f,seed:f32) -> vec4f {
    let d=length(q);
    let g=askew(p.xz)+seed*vec2f(1.7,3.1);
    let out=d/c.a;
    let broad=brush(g*0.85);
    let mid=brush(g*2.3+5.);
    // It lies thick toward the reach, and in single patches near the caster.
    let fresh=1.-smoothstep(0.1,1.5,c.r-d);
    let gone=1.-c.g;
    let thick=mix(0.27,0.57,smoothstep(0.12,0.66,out))+0.16*fresh+0.10*(1.-smoothstep(0.15,0.5,c.r-d))-1.05*gone*(0.55+0.45*out);
    let edge=smoothstep(0.,0.20,c.r-d+0.05-0.17*brush(g*1.9+3.));
    // How many pieces lie here follows the broad drift alone. Finer paint would bite into their sides.
    let few=saturate(0.50+2.4*(thick-1.05*(0.44*broad+0.18)));
    // Open ground: no piece, and no rime whatever the finer paint says.
    if edge<=0. || (few<=0. && thick-1.05*(0.56*broad+0.27*mid-0.10)<=-0.02) { return vec4f(0.); }
    let fine=brush(g*6.7+broad);
    // Blades of grass and grit hold it longer.
    let blade=brush(vec2f(p.x*15.+1.2*mid,p.z*4.2));
    let rough=0.56*broad+0.27*mid+0.08*fine+0.09*blade;
    let lies=thick-1.05*(rough-0.10);
    let rime=smoothstep(-0.02,0.30,lies)*edge;
    // Only a little wear: more of it bends the sides of a piece into waves.
    let worn=vec2f(mid-0.5,broad-0.5)*0.07+vec2f(fine-0.5,mid-fine)*0.035;
    var ice=pieces(g*0.72+worn,few*0.95,0.26,0.78);
    var wide=1.39;
    if ice.x<0. {
        let crumbs=pieces(g*1.75+worn*1.6+31.,few*0.62,0.10,0.60);
        if crumbs.x*0.571>ice.x*1.39 { ice=crumbs; wide=0.571; }
    }
    let inside=ice.x*wide;
    let slab=smoothstep(0.,0.035+0.03*fine,inside)*edge;
    if max(rime,slab)<0.004 { return vec4f(0.); }
    // A piece is lit across its top, worn dull in places, and carries hoar along its edge.
    let lean=dot(ice.zw,vec2f(0.45,-0.75))*wide;
    var tone=0.45+0.13*ice.y+0.13*(mid-0.5)+0.13*(fine-0.5)+0.24*lean;
    tone+=0.10*(1.-smoothstep(0.02,0.16,inside))*smoothstep(0.35,0.65,mid+0.4*(fine-0.5));
    // Rime is pale where it is thick, and lets the ground through where it thins out.
    let dust=0.42+0.12*(mid-0.5)+0.18*(fine-0.5)+0.18*(blade-0.5)+0.14*smoothstep(0.05,0.4,lies);
    let shade=smoothstep(-0.05,0.,inside)*(1.-slab);
    let col=painted(mix(dust-0.05*shade,tone,slab),p);
    let cover=mix(rime*(0.34+0.36*smoothstep(0.3,0.7,0.45*fine+0.55*blade)),0.80,slab*0.98);
    return vec4f(distance_of(col,p,vec3f(0.)),cover);
}

fn ice(k:i32,p:vec3f,x:f32,y:f32,c:vec4f,offset:f32,time:f32,map:vec4f,slip:mat2x3f) -> vec4f {
    let alpha=c.a;
    let px=max(length(map.xy),length(map.zw));
    let mark=select(c.b,offset,k==168);
    let seed=floor(mark);
    let crack=saturate(fract(mark)*1.02-0.01);
    if k==161 {
        // Wake. x is a fixed place on the flight path, so the snow hangs in the air and sinks.
        let t=(c.r-x)/24.;
        if t<0. { return vec4f(0.); }
        let live=smoothstep(0.045*c.g,0.045*c.g+0.045,t)*(1.-smoothstep(0.15,0.27,t))*smoothstep(0.,0.7,x);
        let wide=(0.050+0.46*t)*c.g;
        let slow=brush(vec2f(x*1.3+seed,seed));
        let bend=y+0.09*c.g*(slow-0.5);
        let n=turb(vec3f(x*1.5,y*5./c.g,seed+2.5*t));
        let vapor=exp2(-pow(bend/(wide*(0.5+0.9*slow)),2.)*2.)*smoothstep(0.24,0.62,n);
        let near=1.-smoothstep(0.4*wide,1.7*wide+0.05,abs(y));
        let sunk=vec2f(x,y+3.2*t*t*offset);
        let snow=near*max(flecks(sunk,4.2,seed,0.74-0.16*c.g,px),0.8*flecks(sunk,8.7,seed+9.,0.80-0.16*c.g,px));
        let col=painted(0.48+0.35*snow+0.3*(n-0.3),p);
        return vec4f(distance_of(col,p,vec3f(0.)),alpha*live*saturate(0.74*vapor+0.80*snow));
    }
    if k==163 {
        // One soft puff of frost that spreads low and thins out. c.r is its age.
        let uv=vec2f(x,y*1.25);
        let front=1.-exp2(-c.r*9.);
        let q=uv/(0.30+0.70*front);
        if length(uv)>0.98 || length(q)>1.26 { return vec4f(0.); }
        let n=turb(vec3f(q*1.7,seed+c.r*1.4));
        let fine=turb(vec3f(q*3.9,seed*1.3-c.r));
        let r=length(q)+0.85*(n-0.5)+0.22*(fine-0.5);
        let body=(1.-smoothstep(0.18,0.72,r))*(1.-smoothstep(0.62,0.98,length(uv)));
        let life=smoothstep(0.,0.05,c.r)*(1.-smoothstep(0.10,0.46,c.r));
        let tone=0.42+0.45*(n-0.5)+0.30*uv.y+0.25*(fine-0.5);
        return vec4f(distance_of(painted(tone,p),p,vec3f(0.)),alpha*body*life*0.72);
    }
    if k==165 {
        // Frost settled on the ground. c.r is how far it has crept, 0 to 1.
        let uv=vec2f(x,y);
        if length(uv)>1.02 || length(uv)>1.32*c.r { return vec4f(0.); }
        let n=turb(vec3f(uv*1.9,seed));
        let fine=turb(vec3f(uv*5.3,seed+4.));
        let r=length(uv)/max(c.r,0.01)+0.80*(n-0.5)+0.35*(fine-0.5);
        let body=(1.-smoothstep(0.22,0.82,r))*(1.-smoothstep(0.80,1.02,length(uv)));
        let col=painted(0.40+0.50*(n-0.5)+0.3*(fine-0.5),p);
        return vec4f(distance_of(col,p,vec3f(0.)),alpha*body*mix(0.62,0.80,smoothstep(0.45,0.6,fine)));
    }

    if k==166 {
        // Settled frost: broad flat plates, each in one of three tones. c is how far it has grown,
        // how much is left, and the full reach.
        let q=vec2f(x,y);
        let d=length(q);
        if d>c.r+0.05 { return vec4f(0.); }
        // The pond closes over with a few large plates.
        if tarn(p.xz)>=1. { return hoar(p,q,c,seed); }
        let cell=2.5;
        let shift=seed*vec2f(1.7,3.1);
        // The plates belong to the ground, so a field that moves only uncovers others.
        let hub=askew(p.xz-q)/cell+shift;
        let at=askew(q)/cell+hub;
        let corner=floor(at);
        // A slow wander, so that edges look cut by hand.
        let hand=brush(at*2.6+7.)-0.5;
        var sum=0.;
        var top=0.;
        var now=0.;
        var was=0.;
        var tone=0.;
        // Find the nearest plate first. Only the few about as near can show.
        var near=9.;
        var plates: array<vec4f,9>;
        for (var i=0;i<9;i++) {
            let id=corner+vec2f(f32(i%3)-1.,f32(i/3)-1.);
            let four=grains(id);
            let middle=id+0.15+0.70*four.xy;
            let g=four.z;
            let far=length(middle-at)+0.10*hand*(g-0.5);
            let out=length(middle-hub)*cell/c.a;
            plates[i]=vec4f(middle,g,far);
            near=min(near,far);
        }
        for (var i=0;i<9;i++) {
            let far=plates[i].w;
            if far>near+0.115 { continue; }
            let id=corner+vec2f(f32(i%3)-1.,f32(i/3)-1.);
            let middle=plates[i].xy;
            let to=middle-at;
            let g=plates[i].z;
            let out=length(middle-hub)*cell/c.a;
            let a=6.283*fract(g*41.3);
            let u=vec2f(to.x*cos(a)+to.y*sin(a),to.y*cos(a)-to.x*sin(a));
            // An uneven outline with blunt corners, so that no two pieces look alike.
            let s=vec4f(0.80,0.80,0.80,0.80)+vec4f(0.75,0.75,0.75,0.75)*vec4f(g,fract(g*7.1),fract(g*13.7),fract(g*23.3));
            let e=max(vec4f(u.x*s.x,dot(u,vec2f(0.21,0.98))*s.y,dot(u,vec2f(-0.88,0.47))*s.z,dot(u,vec2f(-0.66,-0.75))*s.w),vec4f(0.));
            let f=max(dot(u,vec2f(0.45,-0.89)),0.);
            let e4=e*e*e*e;
            let side=pow(dot(e4,e4)+pow(f,8.),0.125)+0.16*hand;
            // Each plate grows from its middle when the front comes by and shrinks back to it,
            // the outer ones first.
            let grown=1.4*(c.r-out*c.a)/cell+0.35;
            let order=0.45*fract(g*73.9)+0.55*(1.-min(out,1.));
            let left=1.35*(1.75*c.g-0.75*(1.-order));
            let own=min(left,1.35);
            // The change is gradual, so that no plate blinks while the field moves.
            let shut=smoothstep(0.,0.08,1.05-g);
            let rest=mix(min(own,1.5-1.1*max(c.r-out*c.a-0.45,0.)/cell),own,shut);
            let lies=smoothstep(0.,0.13,rest-side);
            let w=exp2(-52.*far);
            let m=smoothstep(0.,0.07,grown-side);
            sum+=w;
            top=max(top,w);
            was+=w*m;
            now+=w*m*lies;
            tone+=w*(0.32+0.155*floor(3.*fract(g*57.1))+0.11*dot(to,vec2f(cos(a),sin(a))));
        }
        let ice=smoothstep(0.35,0.65,now/sum);
        let wet=smoothstep(0.35,0.65,was/sum)*(1.-ice)*0.42*smoothstep(0.,0.45,c.g);
        tone=tone/sum;
        let a=0.76;
        tone=0.42+0.45*(tone-0.49);
        // Dark seams between the plates, and a broad pale sheen.
        tone-=0.16*smoothstep(0.72,0.52,top/sum);
        tone+=0.12*smoothstep(0.45,0.75,sin(1.1*(at.x+0.6*at.y)));
        let edge=smoothstep(0.,0.12,c.r-d+0.05-0.30*brush(at*1.7+3.));
        let cover=(ice*a+wet)*edge;
        if cover<0.002 { return vec4f(0.); }
        let col=mix(vec3f(0.006,0.013,0.026),painted(tone,p),ice*a/max(ice*a+wet,0.0001));
        return vec4f(distance_of(col,p,vec3f(0.)),cover);
    }
    if k==167 {
        // Cold air rolling out. x runs round the ring, y from its tail (-1) to its front (1).
        // c is age, radius and layer.
        let dir=vec2f(cos(x*6.2832),sin(x*6.2832));
        let run=c.g+y*0.9;
        // Strong in places and open in others, never a closed ring.
        let part=smoothstep(0.30,0.66,cloud(vec3f(dir*(3.1+0.35*c.g),seed+c.b*5.+0.7*c.r)));
        if part*alpha<=0. { return vec4f(0.); }
        // The noise moves outward a little slower than the front, so the air seems to roll.
        let q=dir*run-dir*0.62*c.g;
        let n=turb(vec3f(0.80*q.x+0.36*q.y,0.93*q.y-0.36*q.x,0.9*c.r+0.4*q.x)*1.25+seed+c.b*3.);
        let lead=0.95-1.5*abs(n-0.5)-0.5*(1.-n);
        let across=smoothstep(-1.,0.1,y)*(1.-smoothstep(lead-0.55,lead,y));
        if across<=0. { return vec4f(0.); }
        let fine=turb(vec3f(q*3.1,seed+5.+c.b+1.4*c.r));
        let body=part*smoothstep(0.36,0.62,0.6*n+0.4*fine+0.10*across);
        if body<=0. { return vec4f(0.); }
        let tone=0.36+0.75*(n-0.45)+0.40*(fine-0.5)+0.12*y+0.10*c.b;
        return vec4f(distance_of(painted(tone,p),p,vec3f(0.)),alpha*across*body*0.46);
    }

    // The card is a flat map, so its derivatives give the axes of the piece in the world.
    let det=map.x*map.w-map.y*map.z;
    let wide_x=(slip[0]*map.w-slip[1]*map.y)/det;
    let ax=normalize(wide_x);
    let ay=normalize((slip[1]*map.x-slip[0]*map.z)/det);
    let eye=normalize(scene.row[2].xyz);
    var az=normalize(cross(ax,ay));
    az=az*select(-1.,1.,dot(az,eye)>0.);
    let cased=k==168;
    let leg=k==164 || cased;
    var root=vec3f(x,y,0.);
    var ray=vec3f(clamp(dot(eye,ax)/max(dot(eye,az),0.25),-2.,2.),0.,1.);
    if leg { root=ax*x+ay*y; ray=eye; }
    let lean=vec2f(c.g,offset);
    let long=c.r;
    let scale=select(1.,length(wide_x),k==162 || cased);
    if k==160 { slim=offset; }
    // Only the stretch of the view ray that can meet ice is traced.
    var near=0.55;
    var deepest=-0.55;
    var count=9;
    if k==160 {
        let t=x/long;
        let w=SPEAR*slim*1.12*(1.-0.98*smoothstep(0.24,0.95,t-0.10));
        if abs(y)>w+0.15 { return vec4f(0.); }
        near=sqrt(max(w*w-y*y,0.));
        deepest=-near;
        count=select(1,9,near>0.);
    }
    if cased { lumps=5; }
    hew(k,seed,c.g,long,lean,c.rgb);
    if leg {
        near=-9.;
        deepest=9.;
        var gone=true;
        let wide=select(1.32,1.75,cased);
        for (var i=0;i<lumps;i++) {
            let c=face[2*i];
            let d=c.xyz-root;
            let h=dot(d,ray);
            let miss=length(d-ray*h)-wide*c.w;
            gone=gone && miss>select(0.14,0.,cased);
            if miss<0. { near=max(near,h+wide*c.w); deepest=min(deepest,h-wide*c.w); }
        }
        if gone { return vec4f(0.); }
        count=12;
        if near<deepest { near=0.; deepest=0.; count=1; }
    }
    // Trace from the viewer inward. An odd count puts one sample on the axis itself.
    let gap=(near-deepest)/f32(max(count-1,1));
    var best=-9.;
    var enter=-9.;
    var leave=9.;
    var last=-1.;
    for (var i=0;i<count;i++) {
        let h=near-gap*f32(i);
        let g=girth(k,root+ray*h,long,seed);
        best=max(best,g);
        if g>0. {
            if enter<-8. { enter=h+gap*g/max(g-last,0.0001)*select(1.,0.,i==0); }
            leave=h;
        }
        last=min(g,-0.0001);
    }
    let edge=max(px*0.9,0.006/scale);
    var solid=smoothstep(-edge,edge,best);
    let out=max(-best,0.)*scale;
    // Nothing but clear air here. Chunks have no vapor around them.
    if solid<=0. && (k==162 || out>0.15) { return vec4f(0.); }

    let ph=select(enter,0.,enter<-8.);
    let thick=select(0.,max(ph-leave,max(gap,0.002)*0.5),enter>-8.)*scale;
    let hit=root+ray*ph;
    let n=normalize(slope_of(k,hit,long,seed,select(0.012,0.05,k==162 || cased))+select(vec3f(0.,0.,0.001),eye*0.001,leg));
    var world=n;
    if !leg { world=ax*n.x+ay*n.y+az*n.z; }
    // Marks are fixed to the ice, so they turn with the roll.
    let body=select(spun(hit,c.g)*select(1.,0.30,k==162),hit*select(1.,scale,cased),leg)+seed*0.37;
    let streak=cloud(body*select(vec3f(1.7,15.,15.),vec3f(5.),leg)+5.);
    let wash=cloud(body*select(vec3f(3.1,8.,8.),vec3f(9.),leg)+17.);

    // Broad painted tones. The brush wanders a little over each change.
    let facing=dot(world,SUN);
    var tone=0.09+0.72*smoothstep(0.08,1.0,facing)+0.30*(wash-0.5);
    // One or two wide cloudy streaks lie inside.
    let cloudy=smoothstep(0.50,0.68,streak)*smoothstep(0.02,0.09,thick);
    tone+=0.13*cloudy;
    // Clear ice between the streaks is deeper.
    if !leg { tone-=0.22*smoothstep(0.52,0.30,streak)*smoothstep(0.03,0.10,thick); }
    if k==160 {
        // Steel blue all over, deep on the shadow side, with one narrow pale plane.
        tone=0.17+0.32*smoothstep(0.12,0.66,facing)+0.21*smoothstep(0.90,0.985,facing)+0.12*(wash-0.5)+0.05*cloudy;
    }
    if leg { tone=0.13+0.50*smoothstep(0.1,1.05,facing)+0.42*(wash-0.5)+0.10*cloudy-select(0.12*(1.-smoothstep(0.,0.16,hit.y)),-0.15,cased); }
    let at=p+select(vec3f(0.),eye*(ph-0.3),leg);
    let lamp=lamps(at);
    var col=tinted(tone,lamp);
    // Thin ice lets a little cold light through.
    col+=vec3f(0.010,0.050,0.080)*(exp2(-thick*15.)+0.55*smoothstep(0.35,-0.25,facing));
    let shine=smoothstep(0.90,0.995,dot(world,normalize(SUN+eye)))*(0.45+0.55*smoothstep(0.35,0.6,wash));
    col=mix(col,vec3f(0.56,0.67,0.76),shine*0.60*select(1.,0.22,leg));
    if k==160 {
        // Three short cracks that taper and end. After contact they run on and open.
        let b=spun(hit,c.g);
        for (var i=0;i<3;i++) {
            let f=f32(i);
            let a=seed+f*2.2;
            let mid=long*(0.22+0.19*f+0.08*hash3(vec3f(f,seed,1.)));
            let span=0.10+0.05*hash3(vec3f(f,seed,2.))+0.30*smoothstep(0.,0.3,crack*1.6-0.12*f);
            let u=(b.x-mid)/span;
            if abs(u)>1. || dot(b.yz,vec2f(cos(a),sin(a)))<0. { continue; }
            let across=dot(b.yz,vec2f(-sin(a),cos(a)))-0.035*u+0.022*(brush(vec2f(b.x*13.,f+seed))-0.5);
            let w=(0.0045+0.010*crack)*(1.-u*u);
            let line=1.-smoothstep(w*0.4,w+px,abs(across));
            col=mix(col,tinted(0.30,lamp),line*(0.35+0.4*crack));
        }
    }

    solid*=mix(select(0.76,0.93,k==160),0.98,1.-exp2(-thick*16.));
    // Vapor of uneven size comes off the sides. The point stays clean.
    var bare=1.;
    var vapor=0.;
    if k==160 {
        bare=smoothstep(0.55,0.88,x/long);
        let run=x-time*2.2;
        let big=turb(vec3f(run*1.9,y*4.5,seed));
        vapor=bare*(1.-smoothstep(long-0.35,long+0.20,x))*exp2(-out*mix(46.,17.,big))
            *smoothstep(0.30,0.66,big)*0.70*(1.-smoothstep(0.09,0.15,out));
        // The tail thins into it.
        solid*=1.-smoothstep(long*0.66,long*0.97,x+0.18*long*(big-0.5));
        // Frost lies on the skin toward the tail.
        let rime=bare*smoothstep(0.42,0.66,wash)*0.30;
        col=mix(col,tinted(tone+0.20,lamp),rime);
        if crack>0.42 {
            // The shaft parts at a few slanted breaks.
            let gone=smoothstep(0.42,1.,crack);
            let ragged=x+0.16*(cloud(vec3f(x*5.,y*11.,seed))-0.5)+0.05*(brush(vec2f(y*31.,seed+x*7.))-0.5);
            let id=round(ragged/0.40);
            let s=(ragged+y*(2.6*grain(vec2f(id,seed+5.))-1.3))/0.40;
            let far=abs(s-id-0.4*(grain(vec2f(id,seed))-0.5));
            // Each opens at its own pace, wider on one side.
            let open=gone*(0.10+0.55*cloud(vec3f(x*3.,y*8.,seed+3.)));
            solid*=smoothstep(open-0.03,open+0.06,far)*(1.-smoothstep(0.55,1.,gone));
            vapor*=1.-gone;
        }
    }
    if leg {
        // Rooted in the frost, never cut off.
        if !cased { solid*=smoothstep(-0.005,0.085,hit.y+0.05*(wash-0.5)); }
        vapor=select(0.20,0.,cased)*exp2(-out*30.)*smoothstep(0.35,0.7,wash)*(1.-smoothstep(0.08,0.14,out))*smoothstep(0.,0.1,hit.y);
        if crack>0. { solid*=smoothstep(crack-0.1,crack+0.1,wash+0.15); }
    }
    let mist=tinted(0.58,lamp);
    let a=solid+vapor*(1.-solid);
    col=mix(mist,col,solid/max(a,0.0001));
    return vec4f(distance_of(col,p,vec3f(0.)),a*alpha);
}

@fragment
fn fragment(v: Surface) -> @location(0) vec4f {
    let c = v.color;
    let p = v.world;
    let x = v.ink.x;
    let y = v.ink.y;
    let aa=clamp(fwidth(y)*0.48,0.015,0.42);
    let geom=cross(dpdy(p),dpdx(p));
    let normal=geom/max(0.00000001,length(geom));
    var k = i32(v.ink.z+0.5);
    let offset = v.ink.w;
    let time = scene.row[3].x;
    // Derivatives must be taken before any branch on the kind.
    let texel=length(dpdx(p));
    let map=vec4f(dpdx(v.ink.xy),dpdy(v.ink.xy));
    let slip=mat2x3f(dpdx(p),dpdy(p));
    south=v.south;
    north=v.north;
    if k>=179 && k<=184 {
        let q=askew(p.xz);
        let lamp=spill(p);
        if k==182 {
            let pale=mix(c.rgb,vec3f(0.16,0.84,0.68),0.58);
            return vec4f(pale*(0.64+0.40*normal.y+0.09*sin(time*1.3+p.x)),1.);
        }
        if k==184 {return vec4f(c.rgb*(0.86+0.14*normal.y),1.);}
        if k==183 {
            // Falling water: x goes across from 0 to 1, y up in metres.
            let fall=vec2f(x*4.6,y*0.42+time*1.35);
            let foam=0.6*brush(fall*vec2f(1.9,1.))+0.4*brush(fall*vec2f(4.7,1.9)+3.1);
            let side=min(x,1.-x)*2.;
            if side<0.34*brush(vec2f(x*3.,y*0.9+time*1.1)) {discard;}
            let lit=smoothstep(0.40,0.74,foam+0.16*(1.-side));
            return vec4f(mix(vec3f(0.012,0.115,0.165),vec3f(0.36,0.83,0.86),lit)+lamp*0.07,1.);
        }
        if k==181 {
            if x<0. {discard;}
            let drift=brush(q*vec2f(1.2,4.3)+time*0.28);
            let seam=band(x-0.18+0.19*drift,0.016,0.061);
            let glint=smoothstep(0.71,0.91,0.62*drift+0.38*brush(q*vec2f(1.7,8.)-time*0.43));
            let bottom=mix(vec3f(0.051,0.21,0.18),vec3f(0.006,0.021,0.066),smoothstep(0.,1.9,x));
            let pool_light=bottom+vec3f(0.27,0.75,0.84)*(0.12*seam+0.59*glint+0.043*drift);
            return vec4f(pool_light+lamp*0.08,1.);
        }
        if k==180 {
            let rock=c.rgb*(0.28+0.43*max(normal.y,0.)+0.38*max(dot(normal,SUN),0.));
            let shale=0.71+0.26*brush(q*2.+p.y*4.);
            let shade=0.48+0.52*smoothstep(-3.,-1.65,p.y);
            return vec4f(rock*(vec3f(0.52,0.57,0.83)+lamp*1.26)*shade*shale,1.);
        }
        let riven=pebble(q*0.94+brush(q*1.8)*0.23);
        let scatter=pebble(q*7.5);
        let wash=brush(q*0.58);
        let fleck=brush(q*20.);
        let vein=smoothstep(0.01,0.065,riven.x);
        let ground=mix(vec3f(0.032,0.028,0.049),vec3f(0.11,0.094,0.119),0.42*wash+0.30*riven.y+0.28*fleck);
        let grit=mix(1.,0.54+scatter.y,smoothstep(0.42,0.81,wash));
        let dim=ground*c.rgb*(0.80+0.20*vein)*grit;
        return vec4f(dim*(vec3f(0.24,0.23,0.39)+1.88*lamp)+0.025*lamp,1.);
    }
    if k==14 && p.y < -1.8 && scene.row[3].w>2.5 {
        return vec4f(vec3f(0.008,0.007,0.014)+spill(p)*0.024,1.);
    }
    if k==177 {
        let q=p.xz*vec2f(0.14,0.3)+vec2f(-time*0.085,x*16.+time*0.027);
        let layers=brush(q)*0.56+0.26*brush(q*2.+3.)+0.18*brush(q*5.);
        let cover=smoothstep(0.31,0.73,layers);
        return vec4f(c.rgb,c.a*cover);
    }
    if k==178 {
        let q=vec2f(x*2.-1.,y);
        let billow=0.55*brush(q*2.+offset)+0.45*brush(q*4.+offset);
        let smoke=1.-smoothstep(0.05,0.96,length(q)+0.69*(billow-0.5));
        return vec4f(c.rgb*(0.54+billow),c.a*smoke);
    }
    if k>=148 && k<=151 {
        lay=c;
        skin=vec3f(y,offset,1.);
        // The top of a cliff opens before the player, like its walls.
        if p.y>1. && lay.z>=0. && north.w<=0. && parted(p,1.9) {discard;}
        if k==148 {k=140;} else if k==149 {k=0;} else if k==150 {k=14;} else {k=145;}
    }
    if k==105 || k==106 || k==107 { return rime(k,p,vec2f(x*2.-1.,y),c,offset,time); }
    if k >= 160 && k <= 168 { return ice(k,p,x,y,c,offset,time,map,slip); }
    if k==172 { return charged(vec2f(x,y),c,offset,time); }
    if k==173 { return strand(x,y,c,offset,time); }
    if k==174 { return worn(vec2f(x,y),c,offset); }
    if k==176 { return tether(x,y,c,offset,time); }
    if k==175 { return ball(vec2f(x,y),c,offset); }
    if k==170 || k==171 { return breath(k,x,y,c,offset,time); }
    if k==109 || k==110 { return blast(vec2f(x*2.-1.,y),c,offset,k==110); }
    if k>=111 && k<=114 { return air(k,p,x,y,c,offset); }
    if (k >= 100 && k <= 104) || k==108 { return fire(k,p,x,y,c,offset,time,texel); }
    let beat = scene.row[3].y;
    let uv = vec2f(x*2.-1., y);
    let r = length(uv);
    let print = dots(v.clip.xy);
    let white = vec3f(1.65,1.51,1.61);
    if scene.row[3].w>1.5 && (k==0 || k==1 || k==14 || k>=140) {
        if k==141 {return surface(p,time);}
        if k==142 {return haze(p,x,c.a,time);}
        if k==147 {return water(p,c,time,y,offset);}
        if k==152 {
            if parted(p,1.9) {discard;}
            return vec4f(vista(p,c.rgb,1,x,normal),1.);
        }
        if (k==0 || k==14) && p.y>-0.004 && tarn(p.xz)<1. {discard;}
        return vec4f(vista(p,c.rgb,k,x,normal),1.);
    }
    if k==121 || k==129 || k==132 || k==134 || k==137 { return breath(k,x,y,c,offset,time); }
    if k == 24 {
        if scene.row[3].w>1.5 {
            let wind=vec2f(x*8.-offset*5.,y*4.);
            let turbulence=brush(wind)*0.62+brush(wind*2.9)*0.29+brush(wind*7.2)*0.09;
            let dist=abs(y+(turbulence-0.5)*0.093);
            if c.r>9.5 {
                // Runes build a solid pink body around the core instead of loose haze.
                let flow=vec2f(x*9.-offset*7.,y*3.1);
                let warp=brush(flow)-0.5;
                let wisp=0.6*brush(vec2f(x*6.-offset*6.+1.3*warp,y*8.5+2.6*warp))+0.4*brush(vec2f(x*17.-offset*11.,y*19.+3.4*warp));
                let edge=dist+0.075*warp+0.05*(wisp-0.5);
                let core=band(edge,0.022,0.062);
                let body=band(edge,0.165,0.235);
                let groove=band(abs(y)-0.145-0.055*sin(x*19.-offset*23.+5.*warp),0.004,0.03);
                let mist=band(edge,0.15,0.55)*smoothstep(0.3,0.75,wisp);
                let rose=mix(vec3f(0.95,0.004,0.3),vec3f(1.5,0.045,0.55),smoothstep(0.35,0.7,wisp));
                let hot=mix(rose+vec3f(0.7,0.3,0.5)*groove*body,vec3f(3.91,2.18,2.68),core);
                return vec4f(hot,c.a*saturate(core+0.9*body+0.38*mist+0.07*band(dist,0.1,0.95)));
            }
            let heart=band(dist,0.038,0.081+aa*0.39);
            let flare=band(dist,0.056,0.16+0.071*turbulence);
            let gas=band(dist,0.07,0.74)*smoothstep(0.31,0.84,turbulence);
            let color=mix(vec3f(1.53,0.032,0.36),vec3f(3.91,2.18,2.68),heart);
            return vec4f(color,c.a*saturate(heart+0.69*flare+0.53*gas+0.086*band(dist,0.1,0.95)));
        }
        return laser(x,y,offset,c.a);
    }
    if k == 31 {
        let chip = abs(uv.x + uv.y*0.34*sin(offset)) + abs(uv.y)*0.79;
        let core = 1.-smoothstep(0.095,0.32,chip);
        let glow = 0.29*(1.-smoothstep(0.05,1.,r));
        return vec4f(c.rgb*1.96+vec3f(0.57,0.21,0.36)*core,c.a*max(core,glow));
    }
    if k == 28 { return nova(x,y,offset,c); }
    if k == 29 { return shock(uv,offset,c.a); }
    if k == 30 {
        let plasma = orb(x,y,c.r,offset);
        return vec4f(plasma.rgb,plasma.a*c.a);
    }
    if k == 27 {
        let flow=uv*vec2f(3.7,6.8)/(0.37+r);
        let jets=flow+vec2f(offset*0.83,offset*1.37)+uv*brush(uv*6.-offset*3.);
        let churn=brush(jets)+0.49*brush(jets*2.9+offset*1.4)+0.2*brush(jets*5.1);
        let edge=r+(churn-0.84)*min(r*1.52,0.49);
        let plasma=band(edge,0.06,0.57);
        let core=band(edge,0.025,0.24)*band(r,0.14,0.39);
        let hot=c.rgb*(1.23+1.17*plasma)+vec3f(1.85,1.49,1.44)*core;
        return vec4f(hot,c.a*band(r,0.46,1.)*(plasma*0.83+0.17*band(edge,0.2,0.84)));
    }
    if k == 26 {
        let flow=uv*vec2f(2.7,2.1)+vec2f(offset,-time*0.73);
        let churn=brush(flow)+0.46*brush(flow*2.8)+0.24*brush(flow*6.2);
        let density=smoothstep(0.08,0.95,churn-r*0.72);
        let lit=c.rgb*(0.63+0.48*y+0.37*churn)+spill(p)*0.19;
        return vec4f(lit,c.a*density*band(r,0.47,1.));
    }
    if k == 25 {
        let heat=offset;
        let delta=p-vec3f(x,0.96,y);
        let depth=length(delta);
        let n=vec2f(cos(c.a),sin(c.a));
        let projected=vec2f(dot(delta.xz,vec2f(n.y,-n.x)),0.85*delta.y-0.53*dot(delta.xz,n));
        let st=projected*min(1.6,depth/max(0.01,length(projected)));
        let tex=p.xz+vec2f(0.86,-0.57)*p.y;
        let grainy=0.5*brush(tex*4.)+0.35*brush(tex*19.)+0.15*brush(tex*77.);
        let stone=c.rgb*vec3f(0.156,0.151,0.24)*(0.31+1.43*grainy);
        let irradiance=spill(p);
        let warm=max(0.,irradiance.r-irradiance.b*3.)*smoothstep(0.02,0.34,irradiance.g);
        let surface=select(mix(c.rgb,stone,heat),stone,scene.row[3].w>0.)+irradiance*0.078
            +vec3f(1.,0.31,0.038)*warm*(0.07+grainy*0.25);
        let warp=vec2f(brush(st*5.),brush(st*5.+31.))-0.5;
        let chipped=st+warp*0.134+0.028*(brush(st*23.)-0.5)+0.014*(brush(st*61.)-0.5);
        let cracks=faults(chipped*1.7);
        let split=chipped+0.27*(brush(st*2.1)-0.5);
        let a=abs(dot(split,vec2f(0.77,0.64)));
        let b=abs(dot(split,vec2f(0.51,-0.86)));
        let branch=abs(dot(chipped,vec2f(0.93,-0.37))+0.34);
        let major=min(min(a,b),branch+0.16*band(depth,0.24,0.54));
        let gate=brush(st*3.3);
        let strength=heat*band(depth,0.16,0.46+1.27*heat);
        let fine=band(cracks,0.,0.043)*smoothstep(0.08,0.69,gate);
        let hot=band(major,0.,0.01+0.017*strength)+band(major,0.,0.089)*0.16;
        let seam=(hot*(0.3+1.3*grainy)+0.58*fine)*strength;
        let pool=heat*band(depth+0.24*(grainy-0.5),0.,0.49);
        let glow=vec3f(2.72,0.012,0.45)*(seam+pool)+vec3f(1.3,0.34,0.82)*seam*seam;
        return vec4f(surface+glow,1.);
    }
    if k == 43 {
        let eye=normalize(scene.row[2].xyz);
        let edge=pow(saturate(1.-abs(dot(eye,normal))),2.);
        let moon=pow(max(dot(normal,normalize(eye+vec3f(-0.6,0.64,0.33))),0.),22.);
        let cloth=vista(p,c.rgb,1,0.,normal);
        let wet=cloth*vec3f(0.39,0.54,0.71)+vec3f(0.4,0.76,0.97)*(0.36*edge+0.51*moon);
        let ice=vec3f(0.08,0.24,0.37)*(0.31+max(normal.y,0.))+vec3f(0.54,0.85,1.05)*(edge+moon*0.42);
        let warmth=vec3f(1.14,0.18,0.012)*(0.14+edge+0.07*sin(time*16.+p.y*14.));
        return vec4f(mix(mix(cloth,wet,x),ice,y*0.72)+warmth*offset,1.);
    }
    if k == 44 {
        let drop=length(vec2f(uv.x*(1.17+0.25*y),y));
        let glint=1.-smoothstep(0.08,0.55,length(uv-vec2f(-0.18,0.29)));
        let rim=smoothstep(0.39,0.87,drop);
        return vec4f(mix(c.rgb*(0.26+rim*0.54),vec3f(0.94,1.18,1.24),glint),c.a*(1.-smoothstep(0.68,1.,drop)));
    }
    if k == 42 {
        return vec4f(vista(p,c.rgb,1,0.,normal),1.);
    }
    if k == 0 || k == 1 || k == 14 {
        let glow = spill(p);
        var col = c.rgb;
        if scene.row[3].w > 0. {
            let st=vec2f(p.x-p.z*0.46,p.z+p.x*0.46);
            let mark=brush(st*vec2f(11.,55.)+brush(st*5.)*2.);
            let mottle=brush(p.xz*1.69)*0.57+0.53+0.39*mark;
            if k == 0 {
                let base=mix(c.rgb,vec3f(0.18,0.203,0.115),0.45);
                let tint=brush(st*0.48);
                col=base*mix(vec3f(0.10,0.115,0.23),vec3f(0.276,0.224,0.17),tint)*mottle;
                let blades=smoothstep(0.52,0.71,mark)*smoothstep(0.44,0.74,brush(st*vec2f(2.3,7.)));
                col+=glow*mottle*(0.48-0.52*blades+0.12*mark);
            } else if k == 14 {
                col=c.rgb*0.24+glow*0.023;
            } else {
                let leaf = c.g>c.r*1.11;
                col*=select(vec3f(0.29,0.29,0.41),vec3f(0.075,0.168,0.39),leaf)*mottle;
                col+=glow*(0.047+c.rgb*0.77)*clamp(p.y,0.12,1.46);
            }
            return vec4f(col,1.);
        }
        if k != 1 {
            let shade = 0.98+0.071*sin(p.x*1.38+p.z)*sin(0.94*p.z)+0.043*sin(4.1*p.z-2.9*p.x);
            let tip = grain(floor(p.xz*75.));
            col *= shade + (tip-0.5)*0.088;
            col += glow*(0.61+0.19*print+0.33*col);
        } else {
            col += glow*(0.16+col*1.28)*clamp(p.y,0.22,1.27);
            col += vec3f(0.004,0.003,0.008);
        }
        return vec4f(col,1.);
    }
    if k == 3 {
        let t = abs(y);
        let col = mix(c.rgb*1.83,white,band(t,0.095,0.25));
        return vec4f(col,c.a*max(0.21*band(t,0.18,1.),band(t,0.29,0.44)));
    }
    if k == 4 {
        let crest = sin(x*31.-beat*18.)+0.5*sin(x*45.+beat*16.);
        let b = abs(y)*(1.+0.052*crest);
        let light = mix(c.rgb*2.8,white,band(b,0.16,0.21));
        return vec4f(light,c.a*max(band(b,0.272,0.375),0.41*band(b,0.23,0.95)));
    }
    if k == 6 {
        return discharge(p,x,y,c.r,offset,c.a,aa);
    }
    if k == 36 {
        let st=uv+offset;
        let ash=brush(st*5.)*0.57+brush(st*13.)*0.28+brush(st*37.)*0.15;
        let charred=r+0.85*(ash-0.5);
        let soot=band(charred,0.19,0.72)*band(r,0.52,0.97);
        let brown=vec3f(0.034,0.016,0.006);
        return vec4f(mix(c.rgb,brown,smoothstep(0.08,0.56,charred)),soot*c.a);
    }
    if k == 7 || k == 20 || k == 8 {
        return combustion(select(vec2f(x,y),uv,k==8),k,c,offset,time);
    }
    if k == 37 {
        let f=eddies(uv*3.8+vec2f(offset,-time*1.25),time);
        let density=band(r+f*0.53,0.13,0.94)*band(r,0.61,1.);
        let ash=vec3f(0.013,0.012,0.017)*(1.+f+0.39*y);
        return vec4f(ash+c.rgb*max(0.,0.51-y*0.48+f)*density,c.a*density);
    }
    if k == 39 {
        let puffs = uv*2.96+vec2f(offset,-time*0.56);
        let a = brush(puffs*0.78)-0.5;
        let b = brush(puffs*1.76+vec2f(a*1.59,time*0.39))-0.5;
        let noise = a*0.65+b*0.44+(brush(puffs*4.7+b*1.7)-0.5)*0.16;
        let depth = band(r+noise*0.51,0.07,1.)*band(r,0.6,1.);
        let light = smoothstep(-0.41,0.51,noise+0.31*y+0.15*r);
        let rim = band(r+noise*0.85-0.64,0.02,0.21);
        let pigment = mix(c.rgb*0.47,c.rgb*1.34+vec3f(0.36),light);
        let ground=select(1.,smoothstep(0.015,0.33,p.y),scene.row[3].w>1.5);
        return vec4f(pigment+rim*0.12,c.a*depth*ground*(0.65+noise*0.57+rim*0.26));
    }
    if k == 40 {
        let n = brush(vec2f(x*6.+offset-time*1.7,y*2.))-0.5;
        let drift = y+0.36*n+0.16*sin(x*7.+offset+time*2.5);
        let core = band(drift,0.024,0.17);
        let wisp = band(drift,0.,0.81);
        return vec4f(c.rgb+core*vec3f(0.68),c.a*(wisp*0.5+core*0.64)*band(uv.x,0.32,1.));
    }
    if k == 38 {
        let q = uv*vec2f(1.07,0.89);
        let roll = 1.38*dot(q,q)-time*2.9+offset;
        let flow = q*2.6 + vec2f(0.43*sin(roll),offset-time*2.45);
        let n = eddies(flow + vec2f(-q.y,q.x)*sin(roll),time);
        let density = 1.-length(q) + n*0.95;
        let heat = c.r + n*0.37 - r*0.55 - y*0.24;
        return vec4f(furnace(heat),c.a*band(r,0.59,1.)*smoothstep(0.02,0.36,density));
    }
    if k == 9 || k == 32 || k == 33 {
        return ward(p,v.ink.xy,k,c,offset,time);
    }
    if k == 34 {
        let drag = brush(vec2f(6.*x-offset,y*3.2));
        let wind = 0.27*sin(x*6.6+offset)+0.18*(drag-0.52);
        let h = y+wind;
        let cut = band(h,0.01,0.11)+0.54*band(h-0.45,0.,0.054);
        let glass = band(h,0.,0.75)*(0.32+drag*0.31);
        let color = c.rgb+vec3f(1.26,0.93,0.36)*cut;
        return vec4f(color,c.a*saturate(glass+cut)*smoothstep(0.,0.31,x)*band(x,0.84,1.));
    }
    if k == 35 {
        let nib=0.15+0.1*sin(x*24.-time*4.)+0.068*sin(x*37.+time*5.);
        let whitehot=band(y,nib*0.44,nib+0.19);
        let gold=band(y,0.15,0.96);
        let tint=mix(vec3f(2.6,0.74,0.003),c.rgb,whitehot);
        return vec4f(tint,c.a*max(whitehot,0.65*gold));
    }
    if k == 10 {
        let wind = sin(14.*x+offset-time*6.7);
        let h = y + 0.29*wind*(1.-y*y);
        let f = 0.23+0.22*sin(x*15.+offset-time*4.);
        let line = band(h-0.38,0.015,0.064)+0.39*band(h+0.48,0.02,0.058);
        let shade = mix(c.rgb,vec3f(1.48,1.61,1.81),band(h-0.32,0.07,0.4)*0.79);
        let a = band(h,0.15,1.)*(0.22+f)+line*0.41+band(h-0.35,0.04,0.25)*0.36;
        return vec4f(shade,c.a*saturate(a)*smoothstep(0.,0.099,x)*band(x,0.94,1.));
    }
    if k == 22 || k == 23 {
        let frost = k == 22;
        let phase = x*10.+offset-time*4.8;
        let curl = y + 0.28*sin(phase)*(1.-y*y);
        let wisp = 0.5+0.5*sin(phase*1.37+y*5.);
        let rim = 0.33+0.25*sin(x*9.+offset-time*3.5);
        let whip = band(curl-rim,0.025,0.08+0.18*wisp);
        let vein = band(curl+0.34,0.01,0.095)*wisp;
        let body = band(curl,0.11,0.99)*(0.35+0.37*wisp);
        let roll = smoothstep(0.54,0.82,x);
        let highlight = whip*(0.47+0.27*wisp)+0.36*vein;
        let shade = mix(c.rgb,vec3f(1.31,1.42,1.47),saturate(highlight+roll*0.28));
        let opacity = body*select(0.7,1.,frost)+highlight*0.68+roll*body*0.31;
        return vec4f(shade,c.a*saturate(opacity)*smoothstep(0.,0.12,x)*band(x,0.90,1.));
    }
    if k == 11 {
        let h = y+0.31*(1.-y*y)*sin(12.*x+offset-time*6.7);
        let filaments = 0.5+0.5*sin(h*30.+x*5.+offset);
        let wisp = 0.37+0.25*sin(x*12.-time*5.+h*3.8+offset);
        let blade = band(h-0.41,0.01,0.12+0.28*wisp);
        let veil = band(h,0.29,1.)*(wisp+0.05*filaments);
        let shade = mix(c.rgb*0.92,vec3f(1.18,1.29,1.33),blade*0.74);
        return vec4f(shade,c.a*(veil+blade*wisp*0.66)*smoothstep(0.,0.1,x)*band(x,0.83,1.));
    }
    if k == 12 {
        return vec4f(c.rgb,c.a*pow(saturate(1.-r),2.4));
    }
    if k == 13 {
        let th = atan2(y,uv.x);
        let radius = r+0.108*sin(5.*th+offset+time*2.4)+0.038*cos(8.*th-offset);
        return vec4f(c.rgb*(0.91+y*0.25+0.18*step(0.64,radius)),c.a*band(radius,0.8,0.88));
    }
    if k == 17 {
        if scene.row[3].w>1.5 {
            let noise=brush(p.xz*1.7);
            let sheet=faults(p.xz*1.82+noise*0.19);
            let vein=band(sheet,0.002,0.032)*smoothstep(0.19,0.63,noise);
            let face=mix(vec3f(0.065,0.21,0.34),c.rgb,0.3+0.47*noise);
            let rim=band(r+noise*0.17,0.63,1.);
            return vec4f(face+vec3f(0.38,0.74,0.96)*vein,c.a*rim*(0.42+0.17*noise+0.35*vein));
        }
        let frost = grain(floor(p.xz*95.));
        let streak = sin(p.x*17.+sin(p.z*16.))*sin(p.z*5.-p.x*4.);
        let d = r+streak*0.094;
        let ice = mix(c.rgb,white,frost*frost*0.36);
        return vec4f(ice,c.a*band(d,0.16,1.)*(0.32+0.52*frost+0.15*streak));
    }
    if k == 18 {
        let angle = atan2(y,uv.x);
        let lines = max(0.,cos(22.*angle+1.2*sin(7.*angle)+0.54*cos(15.*angle)));
        let h = pow(lines,9.)*0.58+0.22*pow(lines,2.)+0.16*pow(abs(cos(35.*angle)),8.);
        return vec4f(c.rgb*(1.66+print*0.14),c.a*(h+band(r,0.,0.42))*band(r,0.37,1.));
    }
    if k == 19 {
        if c.g > 0. {
            let neck=smoothstep(0.,0.62,x);
            let tail=orb(x,y/mix(1.,0.16+0.84*neck,c.g),c.r,offset);
            return vec4f(tail.rgb,tail.a*mix(1.,smoothstep(0.02,0.3,x),c.g));
        }
        return orb(x,y,c.r,offset);
    }
    return c;
}
