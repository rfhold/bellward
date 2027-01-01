// RGB is linear HDR. The fourth ink component offsets individual strokes.
struct Scene {
    row: array<vec4f, 44>,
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
fn vertex(@location(0) number: u32) -> Surface {
    // What lies past the last corner falls together to nothing.
    if number>=strokes.count {return Surface(vec4f(0.,0.,0.,1.),vec3f(0.),vec4f(0.),vec4f(0.),vec4f(0.),vec4f(0.));}
    let i=number*11u;
    let p = vec3f(strokes.at[i],strokes.at[i+1u],strokes.at[i+2u]);
    let c = vec4f(strokes.at[i+3u],strokes.at[i+4u],strokes.at[i+5u],strokes.at[i+6u]);
    let ink = vec4f(strokes.at[i+7u],strokes.at[i+8u],strokes.at[i+9u],strokes.at[i+10u]);
    let v = vec4f(p, 1.);
    let clip = vec4f(dot(scene.row[0], v), dot(scene.row[1], v), dot(scene.row[2], v), 1.);
    var color = c;
    if i32(ink.z+0.5)==106 { color = vec4f(lamplight(p), c.a); }
    if i32(ink.z+0.5)==114 { color = vec4f(c.rgb*(vec3f(0.33,0.40,0.52)+lamplight(p)*0.95), c.a); }
    return landscape_vertex(clip, p, color, ink);
}
// See strokes.rs.
struct Strokes { count: u32, at: array<f32>, }
@group(3) @binding(8) var<storage, read> strokes: Strokes;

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
        var pan=0.;
        if north.w>0. {
            // Cold ash outside, soot on the rim, warm ash and hot seams on the floor of the pit.
            let basin=distance(p.xz,vec2f(-225.,-150.));
            let drift=brush(q*0.13+21.);
            // Soot was blown out over the rim in tongues, longer in some directions than in others.
            let out=(p.xz-vec2f(-225.,-150.))/max(basin,1.);
            let near_=basin+7.*(drift-0.5)+2.*chip-20.*smoothstep(0.44,0.72,brush(out*4.3+8.))*smoothstep(30.,42.,basin);
            let field=smoothstep(0.40,0.62,brush(q*0.055+31.)+0.10*streak);
            let cold=mix(vec3f(0.120,0.116,0.143),vec3f(0.162,0.156,0.187),streak)*mix(vec3f(0.80,0.78,0.84),vec3f(1.18,1.14,1.08),field);
            let soot=mix(vec3f(0.050,0.036,0.041),vec3f(0.080,0.057,0.058),streak);
            let bed=mix(vec3f(0.30,0.170,0.112),vec3f(0.42,0.256,0.168),streak);
            // Round the floor the walls end the warm ground. In the gap it runs out by itself.
            pan=(1.-smoothstep(23.,35.,basin+11.*(brush(q*0.19+3.)-0.5)+3.*chip))*(1.-smoothstep(0.1,0.7,p.y));
            let crack=pebble(q*0.37+0.15*brush(q*1.3));
            let ash=mix(mix(soot,cold,smoothstep(31.,49.,near_)),bed,pan);
            albedo=mix(albedo,ash*(0.80+0.14*crack.x+chip*0.30),north.w);
            let heat=pan*smoothstep(12.5,20.5,near_+13.*(brush(q*0.17+5.)-0.5))*(1.-smoothstep(22.,29.,near_));
            let vein=1.-smoothstep(0.,0.24,crack.x);
            fissure=vec3f(1.03,0.14,0.016)*north.w*(heat*(0.05+vein*0.80)+0.16*smoothstep(16.5,21.5,basin)*(1.-smoothstep(21.5,27.,near_))*pan)*(1.-dug);
            if skin.x > -3. {
                let current=p.xz*vec2f(0.62,0.92)-scene.row[3].x*vec2f(0.26,0.052);
                let stone=pebble(current+0.28*brush(current*1.6));
                let flame=0.66*brush(current*0.8)+0.34*brush(current*2.1+4.)+0.10*chip;
                let edge=skin.x+0.52*chip+0.18*flame;
                let white=smoothstep(1.7,3.0,skin.x)*smoothstep(0.46,0.62,flame);
                let flow=mix(mix(vec3f(0.60,0.045,0.007),vec3f(1.45,0.29,0.020),smoothstep(0.34,0.66,flame)),vec3f(2.1,0.80,0.10),white);
                let crust=stone.x*smoothstep(0.19,0.33,stone.y)*smoothstep(0.21,0.30,stone.z);
                let light=flow*(1.-0.94*crust)*smoothstep(-0.08,0.24,edge);
                fissure+=north.w*(light+vec3f(0.24,0.027,0.004)*smoothstep(-2.4,1.0,edge));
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
        track=mix(track,vec3f(0.41,0.245,0.158),pan);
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
    // Stone takes little hue from a lamp. Open fire is stronger than its grey.
    let blaze=smoothstep(9.,18.,light.r/max(light.b,0.001));
    if mat>0. {glow=mix(glow,vec3f(0.86,0.87,0.76)*dot(glow,vec3f(0.36,0.52,0.12)),0.82*cold*(1.-0.75*blaze));}
    var moon=KEY*tone*shaft*1.05+fill;
    if mat>0. {moon=mix(moon,vec3f(0.86,0.95,1.16)*dot(moon,vec3f(0.3,0.5,0.2)),0.62*cold);}
    // In firelight the blue of dusk is lost, or stone turns pink.
    let dazed=blaze*saturate(max(glow.r,0.));
    moon*=mix(vec3f(1.),vec3f(0.60,0.42,0.22),dazed);
    glow*=1./(1.+0.55*blaze*max(glow.r-0.5,0.));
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
    var ember=spill(p)+hearth(p);
    let flat_on=kind==0 || kind==14 || kind==140 || kind==145 || kind==146;
    ember+=windows(p,select(normal,vec3f(0.,1.,0.),flat_on));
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
        // Lava keeps its red on cold stone, which greys the light of lamps.
        let own=min(base,vec3f(1.));
        col=solid_of(p,base,normal,mat,ember)+molten(p,normal)*mix(own,vec3f(dot(own,vec3f(0.3,0.5,0.2))),0.5)*6.;
    }
    if kind==0 || kind==140 || kind==145 {col*=nestled(p,select(vec3f(0.,1.,0.),normalize(normal),normal.y>0.3));}
    return distance_of(col,p,ember);
}

// What bodies do to the water and lava they are in, see `ripples` in pond.rs. Kinds: 205 water, 206 lava,
// 207 a place to fish, 208 thrown water. `at` is metres ahead and aside of the middle of the body, `c` its speed, its radius,
// half its length (less than 0: how far a person swims), and how much water is here. The torn shapes are tied to the ground, so they stay behind.
fn hurry(speed:f32) -> f32 { return smoothstep(0.25,2.,speed); }
// Metres from the skin of a body with round ends.
fn beside(at:vec2f, c:vec4f) -> f32 {
    return length(at-vec2f(clamp(at.x,-c.z,c.z),0.))-c.y;
}
// Flat strokes with pointed ends, like the light on calm water: one in each cell of `size` metres, with a
// life of its own. They thin out where `much` is less. How far inside of one, and its luck.
fn strokes_at(q:vec2f, size:vec2f, much:f32, time:f32, seed:f32) -> vec2f {
    let row=floor(q.y/size.y);
    let shift=grain(vec2f(row,seed+5.))*0.9;
    let cell=vec2f(floor(q.x/size.x+shift),row);
    let luck=vec2f(grain(cell+seed),grain(cell+seed+37.));
    let l=(vec2f(q.x/size.x+shift,q.y/size.y)-cell-0.5)*size;
    let long=size.x*(0.30+0.18*luck.x);
    let u=l.x/long+0.25*(luck.y-0.5);
    let bent=l.y-size.y*(0.30*(luck.y-0.5)+0.24*(luck.x-0.5)*u*2.);
    let life=0.62+0.38*sin(time*(0.7+0.6*luck.y)+luck.x*40.);
    let thick=size.y*0.27*much*life*(0.55+0.75*luck.y)*max(1.-u*u,0.);
    return vec2f(thick-abs(bent),luck.x);
}
fn stroke(q:vec2f, size:vec2f, much:f32, share:f32, time:f32, seed:f32, px:f32) -> f32 {
    let one=strokes_at(q,size,much,time,seed);
    return smoothstep(-px*0.4,px*0.6+0.003,one.x)*step(one.y,share)*step(0.05,much);
}
// The arms of a wake: strokes like those of the river, one in each cell, that lie still on the water, grow
// while an arm passes over them and shrink again. `r` is the radius and `size` half the length of the
// body, `far` how far the arms go behind its front, `way` where it moves.
fn arms(q:vec2f, at:vec2f, r:f32, size:f32, far:f32, way:vec2f, px:f32) -> f32 {
    let room=0.40*sqrt(clamp(size/0.35,0.8,4.));
    let here=floor(q/room);
    let left=vec2f(-way.y,way.x);
    var most=0.;
    for(var i=0;i<9;i++) {
        let cell=here+vec2f(f32(i%3)-1.,f32(i/3)-1.);
        let luck=grains(cell+7.);
        if luck.w>0.88 {continue;}
        var to=q-(cell+0.5+0.5*(luck.xy-0.5))*room;
        // Its middle, in metres ahead and aside of the body.
        let l=at-vec2f(dot(to,way),dot(to,left));
        let past=size+0.16-l.x;
        let old=past/far;
        if past<0.55*size || old>1. {continue;}
        let arm=sqrt(0.62*r*past+0.115*past*past);
        let apart=arm-abs(l.y);
        let near=1.-smoothstep(0.30,0.46,abs(apart)/room);
        // The arm carries it outward, so that all of them together show its line.
        to-=left*sign(l.y)*apart*0.8;
        // Flat like the river's and only tilted a little, or two arms that meet make a cross.
        let along=normalize(left*sign(l.y)*(0.31*r+0.115*past)-way*arm);
        let d=normalize(vec2f(select(-1.,1.,along.x>0.),0.)*4.5+along);
        let u=dot(to,d)/(room*(0.34+0.20*luck.x));
        let v=dot(to,vec2f(-d.y,d.x));
        let grow=near*(1.-old)*smoothstep(0.55,0.90,past/size);
        let thick=(0.017+0.016*luck.y)*sqrt(clamp(size/0.35,1.,2.5)*grow)*max(1.-u*u,0.);
        most=max(most,smoothstep(-px*0.4,px*0.6+0.004,thick-abs(v))*min(grow*1.7,1.)*step(0.03,grow));
    }
    return most;
}
// The bow wave of a swimmer: a thin torn line, open behind. `past` is metres behind its front.
fn bow(q:vec2f, aside:f32, past:f32, r:f32, far:f32, px:f32) -> f32 {
    let sway=brush(q*1.5)-0.5;
    let behind=past+0.10*sway;
    let old=saturate(behind/far);
    let b=max(behind,0.);
    let stray=(brush(q*0.95)-0.5)*1.5+(brush(q*2.6)-0.5)*0.5;
    let side=max(abs(aside+0.30*sway*old)+stray*old*(0.25+0.35*r),0.);
    // Metres from the crest, less than 0 between the arms.
    let away=(side*side-0.62*r*behind-0.115*b*b)/max(length(vec2f(2.*side,0.62*r+0.23*b)),0.05);
    // It gets thin before it tears, so the pieces have pointed ends.
    let whole=smoothstep(0.14+0.50*old,0.44+0.50*old,brush(q*1.45));
    let thick=(0.022+0.055*r)*(0.55+0.9*brush(q*4.3))*(1.-old*old)*whole*1.35;
    let line=band(away,thick*0.22,thick*0.30+px+0.004);
    return line*(0.62-0.40*old)*smoothstep(0.002,0.012,thick)*step(0.,behind+0.1);
}
fn wake(p:vec3f, at:vec2f, body:vec4f, angle:f32, time:f32) -> vec4f {
    let swims=max(-body.z,0.);
    let c=vec4f(body.xy,max(body.z,0.),body.w);
    let q=p.xz;
    let px=2.4/(length(scene.row[0].xyz)*1280.);
    let go=hurry(c.x);
    let big=c.y+c.z;
    let off=beside(at,c);
    // Standing: a few strokes lap at the skin.
    var foam=stroke(q,vec2f(0.60,0.21),smoothstep(0.30,0.05,off),0.50,time,3.,px)*(1.-go)*0.50;
    let far=2.*big+go*(1.6+1.1*big);
    let past=big+0.16-at.x;
    if go>0.01 {
        let strokes=arms(q,at,c.y,big,far,vec2f(cos(angle),sin(angle)),px)*0.60*(1.-swims);
        foam=max(foam,go*max(strokes,bow(q,at.y,past,c.y,far,px)*swims));
    }
    // The water is darker where the body has gone and against its skin.
    let b=max(past,0.);
    let away=(at.y*at.y-0.62*c.y*past-0.115*b*b)/max(length(vec2f(2.*at.y,0.62*c.y+0.23*b)),0.05);
    let trod=0.22*go*smoothstep(0.10,-0.40,away)*(1.-saturate(past/far));
    let dark=max(trod,0.20*(1.-smoothstep(-0.05,0.20,off+0.25*(brush(q*2.1)-0.5))));
    let ember=spill(p)+hearth(p);
    let light=FOAM*(0.60+0.22*go)+ember*1.2;
    let deep=DEEP*(KEY+FILL)+ember*0.05;
    let alpha=1.-(1.-foam)*(1.-dark);
    let col=(light*foam+deep*dark*(1.-foam))/max(alpha,0.001);
    return vec4f(distance_of(col,p,vec3f(0.)),alpha*c.a);
}
// Water thrown up, see `splash` in pond.rs: a jet, clear and with light at its tip. x runs from its foot
// to its tip, y across it from -1 to 1. `t` is its age from 0 to 1, -1 for a drop, -2 for a flat stroke.
fn thrown(p:vec3f, x:f32, y:f32, t:f32, much:f32, seed:f32) -> vec4f {
    let ember=spill(p)+hearth(p);
    if t< -1.5 {
        let u=2.*x-1.;
        let edge=1.-u*u-abs(y);
        return vec4f(distance_of(FOAM*1.25+ember*1.2,p,vec3f(0.)),smoothstep(0.,fwidth(y)*1.2+0.02,edge)*much);
    }
    let flash=1.+1.6*step(0.,t)*(1.-smoothstep(0.25,0.75,t));
    let light=(FOAM*1.05+ember*1.1)*flash;
    let clear=(mix(DEEP,FOAM,0.52)+ember*0.5)*flash;
    if t<0. {
        let rim=smoothstep(0.25,0.85,abs(y+0.35));
        return vec4f(distance_of(mix(clear,light,0.35+0.65*rim),p,vec3f(0.)),much*mix(0.55,0.85,rim));
    }
    // Both sides are torn, each in its own way.
    let torn=mix(brush(vec2f(x*2.7+seed,3.)),brush(vec2f(x*2.7-seed,9.)),smoothstep(-0.3,0.3,y));
    let hole=brush(vec2f(y*1.2+seed,x*2.6-seed))+0.22-0.95*smoothstep(0.30,1.,t)*(1.-0.5*x);
    let edge=min(0.42+0.62*torn-abs(y),hole*0.9);
    let soft=fwidth(edge)+0.02;
    // The light catches its tip and hardly its foot, or it looks like a splinter of glass.
    let rim=(1.-smoothstep(0.02,0.36,edge))*smoothstep(0.15,0.85,x+0.5);
    let foot=smoothstep(0.,0.22,x);
    return vec4f(distance_of(mix(clear,light,rim),p,vec3f(0.)),
        smoothstep(0.,soft,edge)*foot*much*mix(0.76,0.84,rim));
}
// The crust of the lava gives way round the legs of a body. The melt shows, a little brighter, and two or
// three loose pieces of the crust drift apart.
fn broken(p:vec3f, at:vec2f, c:vec4f, seed:f32, time:f32) -> vec4f {
    let q=p.xz;
    let go=hurry(c.x);
    let big=c.y+c.z;
    // An animal stands on two pairs of legs.
    let legs=length(vec2f(abs(at.x)-0.8*c.z,at.y))-c.y;
    let rough=brush(q*1.7+seed+time*0.03)-0.5;
    let past=big-at.x;
    let old=saturate(past/(2.*big+go*(0.8+1.1*big)));
    let path=go*smoothstep(0.25,-0.15,abs(at.y)-c.y+0.7*rough)*smoothstep(0.,0.3,past)*(1.-old);
    let open=max(1.-smoothstep(-0.15,0.50,legs+0.9*rough),path*0.8);
    // Colors of the stream, see the ground.
    let current=q*vec2f(0.65,1.55)-time*vec2f(0.26,0.052);
    let flame=smoothstep(0.10,0.80,brush(current*1.4));
    let melt=mix(vec3f(1.5,0.22,0.014),vec3f(3.1,0.86,0.05),flame);
    var loose=0.;
    // Under people and small animals the melt alone is enough.
    let count=select(0,3,big>0.7);
    for(var i=0;i<count;i++) {
        let luck=grains(vec2f(f32(i)*7.+3.,floor(seed*9.)));
        let life=fract(time*0.09+luck.x);
        let turn=6.283*(f32(i)+0.7*luck.y)/f32(count)+seed;
        let d=vec2f(cos(turn),sin(turn));
        let l=at-vec2f(d.x*(c.z+c.y),d.y*c.y)-d*(0.08+0.40*life);
        let tilt=luck.z*3.;
        let m=vec2f(l.x*cos(tilt)+l.y*sin(tilt),l.y*cos(tilt)-l.x*sin(tilt));
        let r=length(m/vec2f(0.30+0.12*luck.w,0.17+0.07*luck.x))+1.5*(brush(l*4.+seed+f32(i)*5.)-0.5);
        loose=max(loose,(1.-smoothstep(0.75,1.05,r))*smoothstep(0.,0.2,life)*smoothstep(1.,0.7,life));
    }
    loose*=1.-go;
    let col=mix(melt,vec3f(0.55,0.085,0.022),loose);
    return vec4f(col,max(open*0.72,loose*0.90)*c.a);
}
// Something stirs below a place to fish, and the water over it is never quiet.
fn boil(p:vec3f, at:vec2f, hot:bool, seed:f32, time:f32) -> vec4f {
    let px=2.4/(length(scene.row[0].xyz)*1280.);
    let t=time*select(1.,0.45,hot);
    let r=length(at)+0.30*(brush(at*2.1+seed+t*0.2)-0.5);
    // Strokes burst up in the middle, run outward and thin out.
    let size=vec2f(0.84,0.29)*select(1.,1.3,hot);
    let much=smoothstep(0.98,0.30,r);
    let one=strokes_at(at+vec2f(0.,0.14),size,much*1.09,t*2.6,seed);
    let two=strokes_at(at.xy*vec2f(1.,1.15)+vec2f(0.31,0.),size*vec2f(0.8,0.9),much*(0.55+0.45*sin(t*1.9+seed)),t*3.3,seed+9.);
    let inside=max(select(-1.,one.x,one.y<0.80),select(-1.,two.x,two.y<0.6));
    let rim=step(0.05,much);
    let foam=smoothstep(-px*0.4,px*0.6+0.003,inside)*rim;
    let core=smoothstep(0.014,0.022+px*0.5,inside)*rim;
    let swell=1.-smoothstep(0.35,0.90,r);
    if hot {
        // Bright against a dark skin, or nobody finds it on the bright stream.
        let col=mix(vec3f(0.13,0.022,0.014),mix(vec3f(3.0,0.80,0.05),vec3f(5.0,3.2,0.75),core),foam);
        return vec4f(col,max(foam,swell*0.78));
    }
    let ember=spill(p)+hearth(p);
    let light=mix(vec3f(0.27,0.42,0.62),vec3f(0.62,0.84,0.98),core)+ember*0.8;
    let alpha=1.-(1.-foam*0.88)*(1.-swell*0.42);
    return vec4f(mix(DEEP*0.8+ember*0.05,light,foam*0.88/max(alpha,0.001)),alpha);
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

// Broad uneven planes, as in glass cut by hand: which way the plane here tips, -0.5 to 0.5.
fn planes(p:vec3f) -> vec3f {
    let c=floor(p-0.5);
    var best=9.;
    var which=c;
    for(var i=0;i<8;i++) {
        let g=c+vec3f(f32(i&1),f32((i>>1)&1),f32(i>>2));
        let o=vec3f(hash3(g+3.7),hash3(g+19.1),hash3(g+41.3));
        let d=g+0.15+0.7*o-p;
        let l=dot(d,d);
        if l<best {best=l; which=g;}
    }
    return vec3f(hash3(which+57.),hash3(which+83.),hash3(which+101.))-0.5;
}

// Shields are hard light with thickness: 9 Guard, 32 Wall, 33 Dome, 35 cut faces, 29 splinters.
// c.rgb is the way out of the surface, longer where a blow stirs the light in it. c.a is how much of
// it is there. q is a place that moves with the shield, front the metres since it grew past here.
fn glass(p:vec3f, q:vec2f, k:i32, c:vec4f, front:f32, time:f32) -> vec4f {
    let eye=normalize(scene.row[2].xyz);
    let long=max(length(c.rgb),0.001);
    let stir=max(long-1.,0.);
    // A flat Wall must not lie on a plane of the noise, where rounding tears it.
    let at=vec3f(q.x,p.y,q.y+0.37);
    // It grows with a ragged hot edge, and goes in pieces.
    var there=1.;
    var hot=0.;
    if front<1.6 {
        let f=front-0.30*brush(at.xz*3.1+at.y*2.3);
        if f<0. {discard;}
        hot=exp2(-f*5.5);
    }
    if c.a<0.999 {
        let n=turb(at*2.1+3.);
        let hold=smoothstep(n-0.09,n+0.09,c.a*1.30-0.18);
        if hold<0.01 {discard;}
        there=hold*smoothstep(0.,0.25,c.a);
        hot+=1.6*hold*(1.-hold)*(1.-c.a);
    }
    let broad=cloud(at*1.15+5.);
    let wave=vec3f(cloud(at*1.9+11.),cloud(at*2.3+23.),broad)-0.5;
    // Seen along its length a Wall would press every pattern into stripes.
    var plain=1.;
    if k==32 {plain=smoothstep(0.16,0.72,abs(dot(c.rgb/long,eye)));}
    var tip=vec3f(0.);
    if k==33 {tip=planes(at*0.95+0.35*wave);}
    if k==9 {tip=planes(at*1.7+0.35*wave);}
    if k==32 {tip=planes(at*vec3f(0.85,0.62,0.85)+0.35*wave);}
    tip*=plain;
    var n=normalize(c.rgb/long+0.16*wave*plain+0.46*tip);
    let face=tip.x+tip.z;
    if dot(n,eye)<0. {n=-n;}
    let front_on=dot(n,eye);
    let far=dot(c.rgb,eye)<0.;
    // The longer the way through it, the more of its light the eye gathers.
    var h=0.17;
    if k==32 {h=0.20;}
    if k==33 {h=0.050+0.20*exp2(-p.y*2.2);}
    if k==35 {h=0.26;}
    if k==29 {h=0.20;}
    h*=mix(1.,0.45+1.1*broad,plain)*(1.+0.7*tip.x);
    let through=1.-exp(-1.9*h/max(front_on,select(0.20,0.62,k==32)));
    let slant=pow(1.-front_on,3.);
    // Slow streaks at two depths, so they shift against each other.
    let a=at-eye*0.10;
    let b=at-eye*0.42;
    let tight=select(1.,0.55,k!=9);
    let near=turb(vec3f(a.x*2.2,a.y*0.90-time*0.050,a.z*2.2)*tight);
    let deep=turb(vec3f(b.x*1.3,b.y*0.60+time*0.035,b.z*1.3)*tight+17.);
    let streak=(smoothstep(0.42,0.85,near)+0.7*smoothstep(0.42,0.80,deep))*(0.5+0.5*tight)*(0.15+0.85*plain);
    // The night sky lies in the planes that face up and away, never in front of whoever stands inside.
    let gleam=saturate(dot(n,normalize(vec3f(-0.62,0.76,-0.18))));
    let moon=(pow(gleam,34.)*0.55+pow(gleam,7.)*0.10)*select(1.,0.30,far);
    let lamp=lamplight(p+n*0.7);
    let amber=vec3f(1.05,0.36,0.030);
    let honey=vec3f(1.55,0.86,0.24);
    var light=amber*(0.10+0.22*streak+0.16*(tip.y+0.5))*through;
    // Uneven along the edge: here thick and bright, there almost nothing.
    let uneven=smoothstep(0.26,0.74,broad);
    light+=honey*slant*through*(0.04+0.62*uneven*uneven)*(1.+1.5*face);
    // Light gathers in slow folds deep inside, with dark amber between them.
    let fold=1.-abs(2.*deep-1.);
    // Fewer of them in the Dome, whose people stand behind it.
    let folds=pow(fold,7.)*smoothstep(0.35,0.65,near)*(0.25+0.75*plain)*select(1.,0.45,k==33);
    let shade=(1.-smoothstep(0.34,0.58,deep))*(0.35+0.65*plain);
    light+=honey*folds*(0.10+0.55*through);
    light*=1.-0.42*shade;
    light+=vec3f(0.62,0.40,0.20)*max(face,0.)*(0.05+0.20*through);
    light+=vec3f(1.00,0.84,0.62)*moon*(0.45+0.55*near);
    light+=lamp*vec3f(1.,0.72,0.36)*(0.10*through+0.30*slant);
    // Stirred light is amber first and white only where the blow itself runs.
    // Planes and streaks break the wave up, so it never runs as a clean circle.
    var torn=saturate(0.10+1.5*smoothstep(0.30,0.68,near)+1.1*tip.z);
    if stir>0.05 && k!=9 {
        // Wide surfaces need finer tears, or a blow is a smooth egg of light.
        let fine=turb(at*vec3f(2.9,2.3,2.9)+31.);
        torn=saturate(0.06+0.40*torn+1.25*smoothstep(0.44,0.66,fine))*(0.45+0.75*smoothstep(0.30,0.62,near));
    }
    let struck=2.4*(1.-exp(-0.42*stir*torn));
    light+=amber*struck*0.55+vec3f(2.6,1.65,0.62)*smoothstep(0.55,2.1,struck)*struck;
    var cover=0.36*through+0.16*slant*through+0.07*streak*through+0.30*moon+0.10*abs(face);
    cover+=(0.16*shade+0.12*folds)*(0.3+through);
    cover+=0.42*smoothstep(0.1,1.8,struck);
    light+=mix(vec3f(1.7,0.55,0.05),vec3f(3.4,2.4,1.1),saturate(hot))*hot*0.75;
    cover+=0.7*saturate(hot);
    light*=select(1.,0.72,far)*select(1.,0.74,k==33);
    if k==29 {
        // Pieces are clear, and flash as they turn.
        let flash=pow(gleam,9.);
        cover=cover*0.62+0.5*flash;
        light+=vec3f(2.3,1.7,0.95)*flash;
    }
    cover=saturate(cover);
    return vec4f(light/max(cover,0.02),cover*there);
}

// Light that has gone through a shield lies round its foot in uneven bright threads.
// Wall (32), Dome (33) and the cut faces of a Wall (30): clear amber. Whoever stands behind it keeps their
// colors. Its weight lies at the foot, at the ends and where one looks along it.
fn clear_amber(p:vec3f, q:vec2f, k:i32, c:vec4f, front:f32, time:f32) -> vec4f {
    let eye=normalize(scene.row[2].xyz);
    let long=max(length(c.rgb),0.001);
    let stir=max(long-1.,0.);
    let wall=k!=33;
    // On a Wall q.y is the way to its nearer end.
    let at=vec3f(q.x,p.y,select(q.y,0.,wall)+0.37);
    var there=1.;
    var hot=0.;
    if front<1.6 {
        let f=front-0.30*brush(at.xz*3.1+at.y*2.3);
        if f<0. {discard;}
        hot=exp2(-f*5.5);
    }
    if c.a<0.999 {
        let n=turb(at*2.1+3.);
        let hold=smoothstep(n-0.09,n+0.09,c.a*1.30-0.18);
        if hold<0.01 {discard;}
        there=hold*smoothstep(0.,0.25,c.a);
        hot+=1.6*hold*(1.-hold)*(1.-c.a);
    }
    let broad=cloud(at*1.15+5.);
    let wave=vec3f(cloud(at*1.9+11.),cloud(at*2.3+23.),broad)-0.5;
    let smooth_out=c.rgb/long;
    let far=dot(smooth_out,eye)<0.;
    // A few large planes.
    let tip=planes(select(at*0.78,at*vec3f(0.55,0.40,0.55),wall)+0.12*wave);
    var n=normalize(smooth_out+0.06*wave+0.42*tip);
    if dot(n,eye)<0. {n=-n;}
    let along=1.-abs(dot(smooth_out,eye));
    let gleam=saturate(dot(n,normalize(vec3f(-0.62,0.76,-0.18))));
    let lamp=lamplight(p+n*0.7);
    let deep=vec3f(0.34,0.115,0.012);
    let honey=vec3f(1.30,0.66,0.15);
    let low=exp2(-p.y*select(1.7,1.25,wall));
    let uneven=smoothstep(0.38,0.62,broad);
    // Each plane holds its own share of light: some full, some almost none.
    let share=smoothstep(-0.30,0.42,tip.z)*(0.35+0.65*uneven);
    // What it holds back of the picture behind, and its own light.
    var body=select(0.022,0.085,wall)+low*(0.07+0.42*share);
    var light=mix(honey*0.42,deep,0.25+0.45*low)*body+honey*low*low*share*0.16;
    if k==32 {
        let end=exp2(-max(q.y,0.)*3.2)*(0.25+0.75*uneven);
        body+=0.20*end;
        light+=deep*0.20*end+honey*0.07*end*end;
        // A few long reflections, sharp on one side.
        let s=at.x*0.62-at.y*0.50+0.08*wave.x+0.10*tip.x+dot(eye,smooth_out)*0.4;
        let lane=brush(vec2f(s*2.1+7.3,2.7));
        let streak=smoothstep(0.52,0.545,lane)*(1.-0.92*smoothstep(0.545,0.635,lane));
        let shine=streak*smoothstep(0.02,1.3,p.y)*(0.30+0.70*uneven)*select(1.,0.30,far);
        light+=vec3f(1.05,0.70,0.33)*0.19*shine+lamp*vec3f(1.,0.66,0.30)*0.16*shine;
        body+=0.05*shine;
    }
    if k==33 {
        // Bright here and gone there, by whole planes, so that no even rim closes round it.
        let rim=smoothstep(0.25,0.95,along);
        light+=honey*rim*rim*0.52*share*share+deep*rim*0.16*share;
        body+=rim*(0.015+0.34*share*share);
        // Moon and lanterns stand in a few planes, with sharp borders.
        let pick=smoothstep(0.10,0.13,tip.y)*select(1.,0.25,far);
        let grade=saturate(0.5+0.9*tip.x+0.8*wave.y);
        light+=vec3f(0.95,0.76,0.50)*pick*pow(gleam,7.)*0.24*grade;
        light+=lamp*vec3f(1.,0.62,0.26)*pick*0.20*smoothstep(0.15,0.7,along);
        body+=0.07*pick*pow(gleam,5.);
    }
    if k==30 {
        // Cut glass gathers its light at the edges.
        // Bright for a stretch, then almost clear.
        let run=smoothstep(0.40,0.64,brush(vec2f(at.x*1.5+3.1,at.y*1.9+8.)));
        let nick=0.65+0.7*smoothstep(0.35,0.65,brush(vec2f(at.x*6.5,at.y*6.5+4.)));
        light=honey*(0.05+0.55*run*run)*nick*(1.-0.35*low)+deep*0.24;
        body=0.17+0.30*run+0.10*low;
    }
    light+=vec3f(1.00,0.88,0.70)*pow(gleam,60.)*0.75*select(1.,0.25,far);
    // A blow shows as before.
    if stir>0.02 {
        let a=at-eye*0.10;
        let near=turb(vec3f(a.x*2.2,a.y*0.90-time*0.050,a.z*2.2)*0.55);
        let old=planes(select(at*0.95,at*vec3f(0.85,0.62,0.85),wall)+0.35*wave);
        var torn=saturate(0.10+1.5*smoothstep(0.30,0.68,near)+1.1*old.z);
        let fine=turb(at*vec3f(2.9,2.3,2.9)+31.);
        let finer=saturate(0.06+0.40*torn+1.25*smoothstep(0.44,0.66,fine))*(0.45+0.75*smoothstep(0.30,0.62,near));
        torn=mix(torn,finer,smoothstep(0.02,0.08,stir));
        let struck=2.4*(1.-exp(-0.42*stir*torn));
        light+=vec3f(1.05,0.36,0.030)*struck*0.55*smoothstep(0.12,0.75,struck)+vec3f(2.6,1.65,0.62)*smoothstep(0.55,2.1,struck)*struck;
        // Its last light only glows. If it covered as well, it would drift there as brown smoke.
        body+=0.42*smoothstep(0.55,1.9,struck);
    }
    light+=mix(vec3f(1.7,0.55,0.05),vec3f(3.4,2.4,1.1),saturate(hot))*hot*0.75;
    body+=0.7*saturate(hot);
    light*=select(1.,0.72,far);
    let cover=saturate(body);
    return vec4f(light/max(cover,0.02),cover*there);
}
fn caustic(p:vec3f, y:f32, c:vec4f, time:f32) -> vec4f {
    let q=p.xz*1.7+0.7*vec2f(brush(p.xz*1.3+time*0.10),brush(p.xz*1.3+31.-time*0.08));
    let m=1.-abs(2.*brush(q*1.3+time*0.09)-1.);
    let n=1.-abs(2.*brush(q*2.4-time*0.07+9.)-1.);
    let thread=pow(m,5.)*0.8+pow(n,6.)*0.6+0.10;
    let broad=smoothstep(0.30,0.72,brush(p.xz*0.75+3.));
    let soft=pow(max(1.-abs(y),0.),2.2);
    return vec4f(c.rgb,c.a*soft*(0.30+0.55*thread)*(0.12+0.88*broad));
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

// Where a Strike will fall. c: true radius, strength, and how much of the warning has run, 0 to 1.
// Cracks gather along the edge at once and close in on the middle until the bolt falls. A dark
// band under them keeps the edge readable on snow and sand.
// The branched mark that a stroke burns into the ground. c: reach, heat 1 to 0, alpha in a.
// Soft light on the ground under Mend and Revive. The cloth above it carries the folds, this shows the reach.
// q in metres. c: how far it has come, strength, gold.
fn spring_light(q:vec2f,c:vec4f,seed:f32,time:f32) -> vec4f {
    let d=length(q);
    if d>c.r { return vec4f(0.); }
    let dir=q/max(d,0.001);
    // It thins out toward its reach, more in some places than in others, and never ends at a line.
    let shore=0.55*smoothstep(0.28,0.75,brush(dir*c.r*0.55+seed*1.7))+0.35*brush(q*2.0+seed);
    let e=c.r-d-shore*min(1.,0.3*c.r);
    let inside=smoothstep(0.,0.55,e);
    let warp=vec2f(brush(q*0.70+seed),brush(q.yx*0.70+seed+9.))-0.5;
    let mist=smoothstep(0.30,0.75,brush(q*0.75+warp*1.2+vec2f(seed,time*0.10)));
    let near=exp2(-max(e,0.)*1.6);
    let light=inside*(0.10+0.16*mist+0.34*near*(0.35+0.65*mist));
    let base=mix(vec3f(0.070,0.420,0.170),vec3f(0.640,0.420,0.120),c.b);
    let pale=mix(vec3f(0.360,0.740,0.270),vec3f(0.980,0.740,0.300),c.b);
    return vec4f(mix(base,pale,smoothstep(0.15,0.55,light)),c.g*light);
}

// Air that the wings of a dragon drive over the ground, x metres from her and w across one tongue of it. c is how far
// its front has come, how strong it is, water, and how bare the ground is. 7 to 10 are mist, 11 the sheen on grass.
fn driven(p:vec3f,x:f32,w:f32,c:vec4f,seed:f32,loose:f32) -> vec4f {
    let m=w*(0.35+0.27*x);
    let broad=brush(vec2f(x*0.55+seed,m*0.8+seed));
    let small=brush(vec2f(x*1.5+seed,m*1.9));
    // It runs a little slower than its front, so it rolls and tears on its way.
    let along=x-0.86*c.r;
    let bent=vec2f(brush(vec2f(along*0.6+seed,m*0.9)),brush(vec2f(along*0.5+seed+7.,m*1.1+4.)))-0.5;
    let q=vec2f(along,m)+vec2f(0.6,0.45)*bent;
    // Parts of the front hang far back. It is never a line across.
    let hang=brush(vec2f(m*1.05+seed*1.7,c.r*0.35+seed));
    let back=c.r-x-0.55*w*w-1.5*hang*hang-0.9*brush(q*vec2f(0.5,3.0)+seed);
    // Long along its way and narrow across it, or the gaps close to loops.
    let torn=0.55*brush(q*vec2f(0.30,1.5)+seed)+0.45*brush(q*vec2f(0.62,3.6)+seed*1.3);
    // The weaker it gets, the more it falls apart.
    let cut=0.33-0.10*saturate(c.g);
    let shred=smoothstep(cut,cut+0.44,torn);
    let sides=1.-smoothstep(0.40,1.05,abs(w)+0.50*(broad-0.5)+0.30*(small-0.5));
    let mist=smoothstep(0.,1.1,back)*exp(-max(back,0.)*0.34)*shred*sides*saturate(c.g);
    if loose>10.5 {
        // Blades that lie down show their pale side. This multiplies what is there, see `swept`.
        let press=smoothstep(0.,0.9,back)*exp(-max(back,0.)*0.50)*(0.55+0.60*torn)*sides*saturate(c.g);
        return vec4f(0.,0.,0.,-0.80*press*(1.-c.a));
    }
    var tint=vec3f(0.60,0.64,0.64);
    if loose>7.5 { tint=vec3f(0.70,0.61,0.56); }
    if loose>8.5 { tint=vec3f(0.92,0.96,1.06); }
    if loose>9.5 { tint=vec3f(0.98,0.88,0.82); }
    let light=moonlight(1.0,1.)+lamplight(p)*0.6;
    let ground=smoothstep(0.,0.10,p.y);
    return vec4f(tint*(0.40+0.60*light)*(0.86+0.28*torn),saturate(0.74*mist*ground*mix(0.25,1.,c.a)));
}
// Ground under the front of a Push. x is metres along its way, w goes from -1 to 1 across it. c: seconds since it
// was let go, strength, share of water, share of path. The hundreds of the seed: 1 is snow, 2 is sand, and
// 4 more is mist over bare ground; its last share says how bare.
fn swept(p:vec3f,x:f32,w:f32,c:vec4f,offset:f32) -> vec4f {
    let seed=offset%100.;
    let loose=floor(offset/100.);
    if loose>6.5 { return driven(p,x,w,c,seed,loose); }
    let m=w*(0.46+0.17*x);
    let broad=brush(vec2f(x*0.9+seed,m*1.1+seed));
    let small=brush(vec2f(x*2.3+seed,m*2.6));
    // The front hangs back at its sides and here and there. It is never one line.
    let since=c.r-x/29.-0.010*w*w-0.016*broad-0.008*small;
    // Mist has a front of its own. This line through it would be the rim of a pane.
    if since<=0.&&loose<3.5 { return vec4f(0.); }
    let edge=(1.-smoothstep(0.65,1.10,abs(w)+0.35*(broad-0.5)+0.30*(small-0.5)))*(1.-smoothstep(0.85,1.18,abs(w)))*smoothstep(0.05,0.60,x*(0.55+0.9*small))*c.g;
    let light=moonlight(1.0,1.)+lamplight(p)*1.1;
    let film=smoothstep(0.30,0.80,0.6*brush(vec2f(x*1.3-since*6.,m*1.8+seed+5.))+0.4*brush(vec2f(x*2.4-since*9.,m*3.4+seed)));
    if loose>3.5 {
        // It runs along with the front. `back` is how many metres it lies behind that.
        let along=x-23.*c.r;
        // The farther it comes, the more it falls apart, or it gathers to a cloud.
        let wane=smoothstep(2.6,6.5,x);
        let bent=vec2f(brush(vec2f(along*0.9+seed,m*1.3)),brush(vec2f(along*0.8+seed+7.,m*1.5+4.)))-0.5;
        let q=vec2f(along,m)+vec2f(0.9,0.55)*bent;
        // Some places hang far back, so the front is never a line, and what is behind it thins out unevenly.
        let hang=brush(vec2f(m*1.5+seed*1.7,c.r*5.+seed));
        // Each shred ends at its own distance, and its end is torn.
        let own=smoothstep(0.30,0.70,brush(vec2f(m*3.1+seed*2.3+1.2*bent.y,along*0.35+seed)));
        let back=29.*c.r-x-0.20*w*w-(0.75+1.5*wane)*hang*hang-0.95*own-0.55*brush(q*vec2f(2.6,7.)+seed);
        let torn=0.62*brush(q*vec2f(0.95,2.3)+seed)+0.38*brush(q*vec2f(2.1,5.2)+seed*1.3);
        let wisp=(1.-0.45*wane)*smoothstep(0.40+0.08*wane,0.72+0.04*wane,torn+0.10*smoothstep(0.9,0.1,back));
        let mist=smoothstep(0.,0.60+0.7*wane,back)*exp(-max(back,0.)*mix(2.6,1.15,hang))*wisp;
        let sides=1.-smoothstep(0.45,1.02,abs(w)+0.55*(broad-0.5)+0.25*(small-0.5));
        var tint=vec3f(0.52,0.62,0.68)*(0.35+0.65*light);
        if loose>4.5 { tint=select(vec3f(0.92,0.96,1.06),vec3f(0.98,0.88,0.82),loose>5.5)*(0.30+0.70*light); }
        return vec4f(tint,saturate(mix(0.68,0.80,step(4.5,loose))*c.g*sides*mist*c.a*(1.-0.75*c.b)*smoothstep(0.30,1.10,x)));
    }
    if c.b>0.02 {
        // Water is ruffled: dark, with its light on the backs of small waves that run crosswise.
        let sway=brush(vec2f(x*1.6+seed,m*2.6-since*2.))-0.5;
        let ripple=x*8.5-since*15.+3.4*sway+1.6*(brush(vec2f(x*4.,m*5.))-0.5);
        let ruffle=0.62*brush(vec2f(ripple,m*2.1+1.7*sway+seed))+0.38*brush(vec2f(ripple*2.3+4.,m*4.7+3.*sway));
        let back=smoothstep(0.56,0.76,ruffle);
        let wet=smoothstep(0.,0.03,since)*exp(-since*3.2)*(0.92-0.12*back);
        return vec4f(mix(vec3f(0.006,0.012,0.034),vec3f(0.070,0.105,0.170)*(1.+1.8*exp(-since*16.)),back*exp(-since*2.))*(0.4+light),saturate(edge*wet*c.b));
    }
    if loose>0.5 {
        // Snow and sand are pale already: the front lights them up for a moment and leaves torn shade behind it.
        let veil=edge*(0.35+0.65*film)*smoothstep(0.,0.02,since)*exp(-since*22.);
        let combed=0.6*brush(vec2f(x*0.8+seed,m*4.6+seed*1.3))+0.4*brush(vec2f(x*2.1,m*9.+seed));
        let furrow=edge*smoothstep(0.42,0.66,combed)*smoothstep(0.006,0.020,since)*(1.-smoothstep(0.03,0.11,since));
        return vec4f(0.,0.,0.,0.30*furrow-select(0.45,0.80,loose>1.5)*veil);
    }
    // Turf lies down and shows the pale side of its blades. A negative alpha without a color multiplies what is
    // painted there, so all of it stays to be seen. Clay and stone do not change.
    let tuft=0.6*brush(p.xz*4.)+0.4*brush(p.zx*13.+7.);
    // The farther it runs, the more its front tears, or it is a drawn arc.
    let far=0.35+0.65*smoothstep(1.2,4.2,x);
    let ragged=since-far*(0.060*smoothstep(0.30,0.72,brush(vec2f(x*0.5+seed*1.3,m*2.4+seed)))+0.018*tuft);
    let pale=smoothstep(0.,0.010+0.040*far,ragged)*exp(-max(ragged,0.)*46.)*(0.70+0.60*tuft)*(1.-0.35*far);
    let shade=0.22*smoothstep(0.030,0.060,ragged);
    let change=(0.72*pale-shade)*(1.-smoothstep(0.060,0.12,since));
    return vec4f(0.,0.,0.,-change*edge*(1.-c.a));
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

// Where a blow landed on a shield. c is its force, how far it has healed, whether something still
// pours on it, and how much of the shield is there. White at first, then honey, then dark red.
fn scar(q:vec2f,c:vec4f,seed:f32) -> vec4f {
    let way=q/max(length(q),0.001);
    let ragged=brush(way*2.3+seed)-0.5;
    let d=length(q)*(1.+0.55*ragged)+0.10*(brush(q*7.+seed)-0.5);
    let left=1.-c.g;
    let size=(0.20+0.12*c.r)*(0.30+0.70*left);
    // A hard blow burns whiter, but not longer.
    let heat=min(c.r,0.8)*mix(exp2(-c.g*(3.5+9.*c.r)),1.,c.b);
    // Shell-shaped chips and a few short splits, only here.
    let shell=abs(fract(d*5.2/(0.5+c.r)+0.6*ragged)-0.5)*2.;
    let chips=smoothstep(0.80,0.97,shell)*smoothstep(0.35,0.62,brush(q*5.3+seed+7.));
    let split=1.-smoothstep(0.015,0.075,faults(q*2.4+0.35*way+seed));
    let within_=1.-smoothstep(size*0.9,size*(1.5+0.9*left)+0.03,d);
    let crack=(0.60*chips+split)*within_*left;
    let pit=1.-smoothstep(size*0.35,size,d);
    let glow=1.-smoothstep(0.,size*2.6,d);
    let t=saturate(pit*(0.25+1.0*heat)+0.35*crack+glow*glow*heat*0.8);
    var col=mix(vec3f(0.20,0.022,0.004),vec3f(1.25,0.33,0.018),smoothstep(0.10,0.40,t));
    col=mix(col,vec3f(2.3,1.25,0.28),smoothstep(0.38,0.68,t));
    col=mix(col,vec3f(4.6,3.9,2.7),smoothstep(0.70,1.,t));
    let cover=saturate(pit*(0.30*left+0.8*heat)+crack*(0.30+0.6*left)+glow*glow*0.7*heat);
    return vec4f(col,c.a*cover*(1.-smoothstep(0.86,1.,max(abs(q.x),abs(q.y))/1.15)));
}

// Kinds 102, a torn wisp, and 104, scorched ground. Fire itself is in plume.wgsl.
// Only the fire of an imp is still here, 101 and 108.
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
fn fire(k:i32,p:vec3f,x:f32,y:f32,c:vec4f,offset:f32,time:f32,texel:f32) -> vec4f {
    let uv=vec2f(x*2.-1.,y);
    if k==101 {
        // A rolling mass, only for the imp, see world/blows.rs: c is heat, radius, wear and the way to its lit side.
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
    if k==108 {
        // A long tongue, only for the imp, root to tip: c is heat, half width, length, wear.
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
    if k==102 {
        // A torn wisp: c is heat, half width, speed, length.
        let a=x*c.a/max(c.g,0.02)*0.5-time*c.b;
        let n=turb(vec3f(a*0.8+offset,y*1.5,offset*1.3))*0.6+turb(vec3f(a*1.5,y*4.6+offset,offset))*0.4-0.5;
        let w=2.1*sqrt(x)*pow(max(1.-x,0.),0.6)*0.72;
        let h=w-abs(y+0.36*x*sin(x*4.6-time*7.+offset))+n*(0.4+2.*x)-0.45*x*x;
        let t=min(c.r-1.3*x+n*1.8,1.05+2.5*h+n*1.4);
        return vec4f(tones(t),0.9*smoothstep(0.,0.5,h)*(1.-0.45*x)*smoothstep(0.,0.06,w)*smoothstep(1.,0.75,abs(y)));
    }
    // Soot feathers into the ground around it.
    let st=p.xz*1.3+vec2f(c.b*0.3,c.b*0.17);
    let r=length(uv)+(brush(st)-0.5)*0.4;
    let soft=1.-smoothstep(0.3,0.95,r);
    let near=1.-smoothstep(0.1,0.62,r);
    // Embers lie in crumbs and cracks, not as a round glow.
    let crumbs=smoothstep(0.42,0.80,0.6*brush(p.xz*9.)+0.4*brush(p.zx*21.+7.));
    let col=mix(vec3f(0.032,0.020,0.020),vec3f(0.62,0.090,0.012),near*saturate(c.r)*crumbs);
    return vec4f(col,c.a*(0.5*soft+0.3*near)*smoothstep(1.,0.9,length(uv)));
}
// Painted ice, kinds 160-168: matte painted ice, lit like the boulders.
// Cards carry metres in ink.xy; solids are traced per pixel in that space.
// 160 spear, 161 wake, 162 chunk, 163 frost puff, 164 leg ice, 165 frost on the ground,
// 166 settled Frost of a held field, drawn by `rimed`, 167 front of the Frost burst, 168 ice on a frozen body.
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

// Kinds 188 and 191: arcane matter on the ground. White only in the thinnest heart, a magenta body below the bloom
// threshold and a deep violet edge. See src/spells/weft.rs.
const DUSKY=vec3f(0.115,0.004,0.330);
const ROSE=vec3f(0.900,0.006,0.385);
const PALE=vec3f(2.500,1.350,2.150);
// c.r is how far it has cooled, 0 to 1. y runs from the inside to the front.
// A hewn body of ice. x is the distance to the nearest edge of the face in metres, y the hoar on it, c the
// place in the body and how much it hides. Its inside is dark and clear, with cracks and bubbles behind the face.
fn crystal(p:vec3f,x:f32,hoar:f32,c:vec4f,offset:f32,flat_:vec3f,px:f32,slip:mat2x3f,inner:mat2x3f,rise:vec2f) -> vec4f {
    let eye=normalize(scene.row[2].xyz);
    let n=flat_*select(-1.,1.,dot(flat_,eye)>0.);
    let seed=floor(offset);
    let crack=fract(offset);
    // The ice of a lance is deep and dark, with a cloud inside.
    // 4 more marks a crystal of Frost: pale, white at its foot, dark only far inside.
    // 6 more marks clear ice that lies on something: one sees through it.
    let clear=step(5.,hoar);
    let pale_=step(3.,hoar)*(1.-clear);
    let deep=step(1.5,hoar)*(1.-pale_)*(1.-clear);
    // Every 2 more make it bluer and thicker, up to 8.
    let blue=clear*floor((hoar-6.)*0.5)*0.25;
    let y=hoar-2.*deep-4.*pale_-(6.+8.*blue)*clear;
    // The way into the body, in its own directions.
    let e1=normalize(slip[0]);
    let f1=normalize(inner[0]);
    let e3=normalize(cross(slip[0],slip[1]));
    let f3=normalize(cross(inner[0],inner[1]));
    let to=f1*dot(eye,e1)+cross(f3,f1)*dot(eye,cross(e3,e1))+f3*dot(eye,e3);
    let q=c.rgb+seed*vec3f(1.7,3.1,0.9);
    let lamp=lamps(p);
    let sun=normalize(SUN);
    let faces=max(dot(n,sun),0.);
    let steep=1.-abs(dot(n,eye));
    // Two sheets of cracks at different depths, and a cloudy heart.
    var veil=0.;
    // Clear ice never shows them, a lance only at its point.
    let sheets=select(3,0,clear>0.5 || (deep>0.5 && y>=-0.02));
    for (var i=0;i<sheets;i++) {
        let d=0.025+0.045*f32(i);
        let at=q-to*d;
        let sheet=abs(cloud(at*vec3f(2.6,6.,6.)+f32(i)*7.)-0.5);
        veil+=(1.-smoothstep(0.,0.022+0.05*crack,sheet))*smoothstep(0.52,0.74,cloud(at*4.+17.+f32(i)))*(0.62-0.14*f32(i));
    }
    let heart=smoothstep(0.36,0.74,turb((q-to*0.06)*vec3f(3.,5.,5.)));
    let cell=(q-to*0.05)*26.;
    let id=floor(cell);
    let bubble=(1.-smoothstep(0.10,0.24,length(fract(cell)-0.5)))*step(0.90,hash3(id));
    var split=0.;
    if deep+clear<0.5 {
        split=(1.-smoothstep(0.,0.05,abs(cloud(q*vec3f(9.,13.,13.)+3.)-0.5)))*smoothstep(0.50,0.66,cloud(q*5.+31.))*smoothstep(0.,0.5,crack);
    }
    // Deep and dark where one looks straight in, pale where the light stands on a face.
    let high=smoothstep(0.55,1.,faces);
    let grain_=cloud(q*23.)-0.5;
    let tone=0.02+0.15*faces+0.20*high+0.20*heart+0.10*veil+0.12*bubble+0.24*split+0.08*steep*steep+0.14*grain_;
    var col=tinted(tone,lamp);
    if deep>0.5 {
        // Each face is light or dark as it stands to the moon. The cloud lies deep behind it.
        let lit_=smoothstep(0.38,0.90,faces);
        // Two breaks go through a piece, each on its own way and a little bent. Nothing in it repeats.
        var broken=0.;
        if crack>0.2 {
            let odds=vec4f(hash3(vec3f(seed,1.7,4.1)),hash3(vec3f(seed,9.2,2.6)),hash3(vec3f(seed,5.3,7.9)),hash3(vec3f(seed,3.8,6.4)));
            let one_=normalize(vec3f(0.55+odds.x,1.5*odds.y-0.75,1.5*odds.z-0.75));
            let two_=normalize(vec3f(0.7*odds.z-0.35,odds.x-0.5,odds.w-0.45)+vec3f(0.,0.02,0.02));
            let first_=dot(c.rgb-vec3f(0.14+0.34*odds.w,0.,0.),one_);
            let second_=dot(c.rgb-vec3f(0.25,0.,0.),two_);
            // They bend by 0.105 at most.
            if min(abs(first_),abs(second_))<0.12 {
                let bend_=0.16*(cloud(q*3.3+5.)-0.5)+0.05*(cloud(q*11.)-0.5);
                let gap_=min(abs(first_+bend_),abs(second_-bend_)+0.02*odds.y);
                broken=(1.-smoothstep(0.003,0.011,gap_))*smoothstep(0.40,0.56,cloud(q*3.1+41.))*smoothstep(0.2,0.7,crack);
            }
        }
        let mist=smoothstep(0.40,0.74,turb((q-to*0.17)*vec3f(1.5,2.6,2.6)));
        var ice=mix(vec3f(0.022,0.060,0.135),vec3f(0.14,0.29,0.44),lit_);
        ice=mix(ice,vec3f(0.36,0.57,0.71),0.80*smoothstep(0.82,1.,faces));
        ice=mix(ice,vec3f(0.20,0.34,0.46),0.45*mist*smoothstep(0.015,0.09,x));
        ice+=vec3f(0.26,0.36,0.42)*broken+0.025*grain_;
        col=ice*lamp.a+lamp.rgb*(0.016+0.72*ice);
    }
    if pale_>0.5 {
        let depth=smoothstep(0.03,0.11,x)*(1.-0.75*heart)*(1.-0.6*high);
        var ice=mix(vec3f(0.20,0.37,0.54),vec3f(0.40,0.60,0.74),saturate(0.75*faces+0.35*high));
        ice=mix(ice,vec3f(0.48,0.65,0.75),0.55*heart);
        ice=mix(ice,vec3f(0.07,0.17,0.32),0.62*depth);
        ice+=vec3f(0.12,0.17,0.19)*(0.6*veil+0.5*bubble+0.5*split)+0.06*grain_;
        // Its thin end lets the light through.
        ice=mix(ice,vec3f(0.56,0.76,0.88),0.70*(1.-smoothstep(0.14,0.42,y)));
        col=ice*lamp.a+lamp.rgb/(1.+0.9*max(lamp.r,max(lamp.g,lamp.b)))*(0.016+0.72*ice);
    }
    if clear>0.5 {
        let lit_=smoothstep(0.30,0.88,faces);
        var ice=mix(vec3f(0.060,0.165,0.285),vec3f(0.155,0.345,0.500),lit_);
        ice=mix(ice,vec3f(0.33,0.56,0.70),0.70*smoothstep(0.80,1.,faces));
        // A cloud deep inside, and light that gathers along the sides as in thick glass.
        ice=mix(ice,vec3f(0.24,0.42,0.55),0.40*heart*smoothstep(0.01,0.06,x));
        ice*=mix(vec3f(1.),vec3f(0.34,0.66,1.02),blue);
        ice+=vec3f(0.10,0.17,0.21)*exp2(-x*55.)*(0.35+0.65*lit_)+0.02*grain_;
        let planes=abs(fract(vec2f(dot(q,vec3f(4.1,2.3,-1.4)),dot(q,vec3f(-2.2,3.9,2.6))))-0.5);
        ice+=vec3f(0.24,0.33,0.38)*(1.-smoothstep(0.005,0.018,min(planes.x,planes.y)/5.))*smoothstep(0.1,0.6,crack);
        col=ice*lamp.a+lamp.rgb/(1.+0.9*max(lamp.r,max(lamp.g,lamp.b)))*(0.016+0.72*ice);
    }
    // The point of a lance is thin and clear.
    let point_=deep*smoothstep(0.02,0.36,-y);
    let point_ice=vec3f(0.34,0.54,0.68)*(0.55+0.60*faces+0.25*veil);
    col=mix(col,point_ice*lamp.a+lamp.rgb*(0.016+0.72*point_ice),0.85*point_);
    // Edges are chipped and catch the light.
    let wear=0.55+0.9*brush(q.xy*7.+q.z*5.);
    let line=max(0.008*wear,(0.6+0.45*deep)*px);
    let up=dot(rise/max(length(rise),0.000001),vec2f(-0.30,0.95));
    let edge=(1.-smoothstep(line*0.55,line*1.5,x))*smoothstep(-0.35,0.75,up);
    // On a lance only some edges that run along the shaft are lit.
    let along=vec2f(inner[0].x,inner[1].x);
    let across_=abs(dot(rise/max(length(rise),0.000001),along/max(length(along),0.000001)));
    let few=mix(1.,(1.-0.92*smoothstep(0.30,0.70,across_))*(0.10+0.90*smoothstep(0.50,0.62,cloud(vec3f(q.x*2.2,q.y*5.,q.z*5.)+13.))),deep);
    // A soft light runs in from such an edge, as in thick glass.
    let inner_=exp2(-x*38.)*smoothstep(-0.2,0.9,up);
    let sheen=pow(max(dot(n,normalize(eye+sun)),0.),26.);
    col+=(vec3f(0.62,0.86,1.02)*(edge*few*mix(mix(0.27*(0.10+0.90*faces),0.40*(0.55+0.45*faces),deep),0.42,pale_)*smoothstep(0.35,0.70,wear-0.25+0.15*pale_))+vec3f(0.10,0.24,0.36)*(0.20-0.14*deep)*inner_+vec3f(0.70,0.90,1.05)*0.13*sheen)*lamp.a+lamp.rgb*(0.40*edge*few+0.20*sheen+0.20*heart*faces);
    // Hoar grows from the root, grainy, never as an even veil.
    let grit=0.65*cloud(q*8.)+0.35*cloud(q*29.);
    let rime=smoothstep(0.66-0.75*y,1.02-0.75*y,grit+0.12*n.y)*step(0.01,y)*mix(1.,1.-smoothstep(0.03,0.16,c.x),deep);
    col=mix(col,tinted(0.66+0.35*faces+0.25*(grit-0.5),lamp),0.85*rime);
    // A sliver seen from its side has no measure.
    let sum=dot(col,vec3f(1.));
    col=select(tinted(0.3,lamp),col*min(1.,2.5/max(sum,0.001)),sum<9.);
    // Thick clear ice hides more where one looks along it and where the light stands on it.
    let through=0.60+0.22*smoothstep(0.55,1.,faces)+0.14*heart+0.16*blue;
    let cover=c.a*mix(mix(0.95,through,clear),1.,max(edge*mix(1.,0.75,clear),rime));
    return vec4f(distance_of(col,p,vec3f(0.)),cover);
}
// A strong lance: clear at its edges and its point, deep blue inside, with a cloud and a few cracks in it.
// `thin` runs to 1 at the point, 2 more marks the far side, which one sees through the near one.
fn spar(p:vec3f,x:f32,thin_:f32,c:vec4f,offset:f32,flat_:vec3f,px:f32,slip:mat2x3f,inner:mat2x3f,rise:vec2f) -> vec4f {
    let eye=normalize(scene.row[2].xyz);
    let n=flat_*select(-1.,1.,dot(flat_,eye)>0.);
    let far=step(1.5,thin_);
    let thin=saturate(thin_-2.*far);
    let crack=fract(offset);
    let e1=normalize(slip[0]);
    let f1=normalize(inner[0]);
    let e3=normalize(cross(slip[0],slip[1]));
    let f3=normalize(cross(inner[0],inner[1]));
    let to=f1*dot(eye,e1)+cross(f3,f1)*dot(eye,cross(e3,e1))+f3*dot(eye,e3);
    let q=c.rgb+floor(offset)*vec3f(1.7,3.1,0.9);
    let lamp=lamps(p);
    let sun=normalize(SUN);
    let faces=max(dot(n,sun),0.);
    let steep=1.-abs(dot(n,eye));
    let lit_=smoothstep(0.25,0.90,faces);
    let wear=0.55+0.9*brush(q.xy*7.+q.z*5.);
    let line=max(0.006*wear,0.85*px);
    let up=dot(rise/max(length(rise),0.000001),vec2f(-0.30,0.95));
    let rim=1.-smoothstep(line*0.5,line*1.5,x);
    if far>0.5 {
        var ice=mix(vec3f(0.018,0.060,0.135),vec3f(0.10,0.24,0.38),lit_);
        ice=mix(ice,vec3f(0.22,0.40,0.52),0.5*thin)+vec3f(0.06,0.11,0.15)*rim;
        let col=ice*lamp.a+lamp.rgb/(1.+0.9*max(lamp.r,max(lamp.g,lamp.b)))*(0.016+0.72*ice);
        return vec4f(distance_of(col,p,vec3f(0.)),c.a*(0.72-0.42*thin));
    }
    let mist=smoothstep(0.38,0.72,turb((q-to*0.10)*vec3f(1.9,5.,5.)));
    var veil=0.;
    for (var i=0;i<2;i++) {
        let at=q-to*(0.03+0.06*f32(i));
        let sheet=abs(cloud(at*vec3f(2.3,5.,5.)+f32(i)*7.+3.)-0.5);
        veil+=(1.-smoothstep(0.004,0.020+0.03*crack,sheet))*smoothstep(0.54-0.12*crack,0.70,cloud(at*3.+17.+f32(i)*5.))*(0.8-0.3*f32(i));
    }
    // In the middle of the body one looks into the deep, along its outline through thin ice. No face has a rim of its own.
    let round_=abs(dot(c.gb,to.yz))/max(length(c.gb)*length(to.yz),0.00001);
    let heart=smoothstep(0.16,0.72,round_+0.26*(mist-0.5))*(1.-0.85*thin);
    // Some faces throw the sky back, others let one look in.
    let turned_=smoothstep(0.05,0.75,dot(n,vec3f(0.72,0.38,-0.58)));
    var ice=mix(vec3f(0.060,0.165,0.290),vec3f(0.190,0.390,0.540),lit_);
    ice=mix(ice,mix(vec3f(0.008,0.038,0.115),vec3f(0.030,0.120,0.265),lit_),0.94*heart);
    ice=mix(ice,vec3f(0.23,0.43,0.57),0.58*turned_*(1.-0.62*heart));
    ice=mix(ice,vec3f(0.38,0.61,0.75),0.60*smoothstep(0.93,0.995,faces));
    ice=mix(ice,vec3f(0.25,0.42,0.54),0.38*mist*mist*(1.-0.6*thin));
    ice=mix(ice,vec3f(0.33,0.54,0.67)*(0.65+0.5*faces),0.62*thin);
    ice+=vec3f(0.16,0.25,0.31)*min(veil,1.)+0.03*(cloud(q*23.)-0.5);
    // Light gathers behind an edge, and only some edges catch it.
    let few=smoothstep(0.52,0.66,cloud(q*vec3f(2.4,6.,6.)+13.));
    ice+=vec3f(0.05,0.10,0.13)*exp2(-x*60.)*few*(0.30+0.70*lit_);
    let edge=rim*smoothstep(-0.35,0.75,up)*few;
    let sheen=pow(max(dot(n,normalize(eye+sun)),0.),30.);
    var col=ice*lamp.a+lamp.rgb/(1.+0.9*max(lamp.r,max(lamp.g,lamp.b)))*(0.016+0.72*ice);
    col+=vec3f(0.62,0.86,1.02)*(0.46*edge+0.14*sheen)*lamp.a+lamp.rgb*(0.30*edge+0.15*sheen);
    let sum=dot(col,vec3f(1.));
    col=select(tinted(0.3,lamp),col*min(1.,2.5/max(sum,0.001)),sum<9.);
    let body=0.50+0.44*heart+0.08*mist+0.08*turned_-0.22*thin+0.04*steep;
    return vec4f(distance_of(col,p,vec3f(0.)),c.a*clamp(max(body,0.95*edge),0.,0.97));
}
// Plates between cracks: how far the next crack is, and a number of the plate.
fn plates(q:vec2f) -> vec2f {
    let id=floor(q);
    var one=9.;
    var two=9.;
    var own=0.;
    for (var k=0;k<9;k++) {
        let o=id+vec2f(f32(k%3)-1.,f32(k/3)-1.);
        let h=grains(o);
        let d=length(o+0.1+0.8*h.xy-q);
        if d<one { two=one; one=d; own=h.z; } else { two=min(two,d); }
    }
    return vec2f(two-one,own);
}
// Where the thick ice of a crust runs out from its middle. `m` is a number of the crust. `tongue` in
// spells/frost.rs is the same from 0.42 to 0.64.
fn tongue(way:vec2f,m:f32) -> f32 {
    let s=vec2f(m,3.7)+1.55*way;
    return 0.74*brush(s)+0.26*brush(s*2.3+11.);
}
// A few long cracks in a sheet of ice. Each starts wide, wanders, sends out one branch and runs out. None closes a
// cell with others: every one lies in a field of its own.
fn fissures(at:vec2f) -> f32 {
    var all=0.;
    for (var n=0;n<2;n++) {
        let m=f32(n);
        let way=select(vec2f(0.951,0.309),vec2f(-0.407,0.914),n==1);
        let q=vec2f(dot(at,way),dot(at,vec2f(-way.y,way.x)))+m*vec2f(7.3,3.9);
        let size=vec2f(4.6,2.9);
        let id=floor(q/size);
        let h=grains(id+m*31.);
        let g=grains(id+m*17.+5.);
        if h.z<0.30+0.25*m { continue; }
        let l=(fract(q/size)-0.5)*size*vec2f(select(-1.,1.,g.x>0.5),1.);
        let row=id.y*7.3+id.x*3.1;
        let start=-2.1+0.5*h.x;
        let long=2.3+1.6*g.y;
        let lean=0.30*(h.y-0.5);
        let u=(l.x-start)/long;
        if u>0. && u<1. {
            let y=lean*l.x+0.9*(brush(vec2f(l.x*0.8,row))-0.5)+0.16*(brush(vec2f(l.x*4.3,row+9.))-0.5);
            let w=0.026*pow(1.-u,0.8)*(0.25+1.5*brush(vec2f(l.x*2.7,row+3.)));
            all=max(all,(1.-smoothstep(0.5*w,w+0.007,abs(l.y-y)))*(1.-smoothstep(0.75,1.,u)));
        }
        let fork=start+long*(0.25+0.35*g.z);
        let root=vec2f(fork,lean*fork+0.9*(brush(vec2f(fork*0.8,row))-0.5)+0.16*(brush(vec2f(fork*4.3,row+9.))-0.5));
        let turn=(0.55+0.45*h.x)*select(-1.,1.,root.y<0.);
        let d=l-root;
        let t=(d.x*cos(turn)+d.y*sin(turn))/(0.6+0.5*g.x);
        if t>0. && t<1. {
            let off=-d.x*sin(turn)+d.y*cos(turn)+0.22*t*(brush(vec2f(t*3.1,row+21.))-0.5);
            let w=0.013*(1.-t)*(0.4+1.2*brush(vec2f(t*5.,row+13.)));
            all=max(all,0.8*(1.-smoothstep(0.5*w,w+0.006,abs(off)))*(1.-smoothstep(0.6,1.,t)));
        }
    }
    return all;
}
// The ground itself has frozen. Thick pale ice lies round the middle and runs out in a few broad tongues.
// Between them lies thin rime, and the ground shows through. All grain is bound to the place. q is the way from
// the middle, c how far it has come, how much is left, the full reach and the number for its tongues.
fn rimed(p:vec3f,q:vec2f,c:vec4f,offset:f32) -> vec4f {
    let d=length(q);
    if d>c.r*1.19 || c.g<=0.01 { return vec4f(0.); }
    let snow=step(99.,offset)*step(offset,199.);
    let at=askew(p.xz);
    let warp=vec2f(brush(at*0.9),brush(at.yx*0.9+7.))-0.5;
    let jag_=vec2f(brush(at*3.1+warp),brush(at.yx*2.3+19.));
    let broad_one=smoothstep(1.5,3.,c.b);
    // Its sides wander, so none of them runs straight out from the middle.
    let bent=warp*min(0.9*d,0.42*c.b)+(jag_-0.5)*min(0.55*d,0.95)*broad_one;
    let way=normalize(q+bent+vec2f(0.0001,0.));
    let raw=tongue(way,c.a);
    let bold=mix(0.25+0.6*brush(at*2.1+c.a),smoothstep(0.42,0.64,raw),broad_one);
    let jag=0.6*jag_.x+0.4*brush(at*9.);
    // Who is hit by a wide one stands on frost: its edge only ever runs ahead of c.r. Small ones hit nobody
    // and may be more ragged.
    let ahead=mix(clamp(0.55*bold+0.75*jag-0.62,-0.45,0.17),0.015+0.115*bold+0.045*jag,broad_one);
    let e=c.r*(1.+ahead)-d;
    if e<=0. { return vec4f(0.); }
    let grit=0.55*brush(at*11.)+0.45*brush(at*27.+3.);
    let broad=0.62*brush(at*0.8+11.+warp)+0.38*brush(at*2.3+warp*2.);
    // Thin places thaw first.
    let gone=max(1.-c.g,0.);
    // Under somebody frozen on a wide crust it is thick and dark.
    let dark_=saturate(c.g-1.)*(1.-broad_one);
    let film=(0.16+0.46*smoothstep(0.30,0.66,0.45*jag+0.55*broad))*(0.45+1.1*grit);
    // How thick it is. From full ice to bare rime it takes 0.3 to 0.8 m, and only here and there less.
    let wide_=mix(0.40,0.95,smoothstep(0.25,0.60,brush(at*0.65+51.)));
    let inside=mix((bold-0.45)*0.9,(raw-0.50)*0.85*max(d,0.5),broad_one);
    let near=(0.30*c.b-d)*mix(0.6,1.,broad_one)+0.55*(broad-0.5);
    let thick=saturate(0.5+max(inside,near)/wide_)*(0.30+0.70*smoothstep(0.,min(wide_,0.3*c.b),e))+0.30*(broad-0.5);
    var col=vec3f(0.17,0.27,0.37);
    var body=0.;
    var hard=0.;
    if thick>0.02 {
        // Plates as wide as a foot and facets as wide as a thumb. Each holds out to a thickness of its own, so the
        // ice ends in pieces and gaps.
        let big=plates(at*2.9+0.9*warp+0.14*jag_);
        let facet=plates(at*7.5+1.5*warp);
        hard=0.5*(facet.y-0.5)+0.35*(grit-0.5);
        let holds=thick+0.52*(big.y-0.5)+0.36*(facet.y-0.5)+0.14*(grit-0.5)-0.10*(1.-smoothstep(0.,0.16,big.x))*(1.-thick);
        body=smoothstep(0.42,0.50,holds);
        // White where it is thick and full of air, grey and glassy elsewhere. Never one white area.
        let air=smoothstep(0.34,0.72,0.50*broad+0.30*jag_.y+0.34*(big.y-0.5)+0.16*thick);
        let clear_=smoothstep(0.52,0.78,brush(at*1.15+40.+warp))*(1.-0.6*air);
        var ice=mix(vec3f(0.155,0.255,0.355),vec3f(0.265,0.385,0.485),smoothstep(0.30,0.95,thick));
        ice=mix(ice,vec3f(0.385,0.520,0.610),air*smoothstep(0.45,1.,thick));
        ice=mix(ice,vec3f(0.095,0.195,0.315),0.60*clear_);
        // Slopes catch the moon.
        let sun=normalize(vec2f(SUN.x,SUN.z))*0.15;
        let slope=(brush(at*1.9+warp)-brush((at+sun)*1.9+warp))*1.5+0.20*(big.y-0.5);
        ice*=1.+0.9*max(slope,0.)+0.45*min(slope,0.)+0.30*hard-0.10*(1.-smoothstep(0.,0.10,facet.x))*smoothstep(0.40,0.70,jag_.y);
        // The broken rim of a plate is lit, and short cracks run between some of them.
        let here=smoothstep(0.60,0.74,brush(at*1.6+60.))*smoothstep(0.55,0.85,thick);
        let dark=(1.-smoothstep(0.,0.012,big.x/2.9-0.004*grit+0.05*(1.-here)));
        ice*=1.+0.22*(1.-smoothstep(0.50,0.62,holds));
        ice=mix(ice,vec3f(0.08,0.17,0.28),0.5*dark);
        col=mix(col,ice,body);
    }
    let stays=smoothstep(0.,0.25,0.5*saturate(thick)+0.5*(0.55*brush(at*3.3+29.)+0.45*grit)+0.26-1.35*gone);
    let rim=smoothstep(0.,mix(0.22,0.07,body),e-0.06*grit-0.22*max(-hard,0.));
    // Thin plates let the ground through.
    var cover=mix(mix(film,film*1.25,snow),0.72+0.25*smoothstep(0.35,0.85,thick),body)*rim*stays;
    // Water closes over with one clear dark sheet: a few long cracks, white only at its rim and at the bank.
    let deep_=saturate((offset-100.*floor(offset/100.))/40.);
    let sheet=smoothstep(0.16,0.42,deep_+0.30*(jag-0.5))*broad_one;
    if cover<=0.004 && sheet<=0. { return vec4f(0.); }
    if broad_one<1. {
        // A small one is a thin glaze that runs out into the ground.
        let soft=smoothstep(0.,0.62*c.b,e-0.10*(grit-0.5)*c.b);
        cover=max(cover,0.95*dark_*rim*stays);
        cover*=mix(mix(0.62,0.92,dark_)*mix(soft,sqrt(soft),dark_),1.,broad_one);
        col=mix(mix(col,mix(vec3f(0.075,0.180,0.290),vec3f(0.030,0.100,0.215),dark_),0.80+0.12*dark_),col,broad_one);
    }
    // On snow it is the clear blue ice that one sees.
    col=mix(col,vec3f(0.16,0.33,0.50)*(0.75+0.9*dot(col,vec3f(0.5))),snow*0.62*(0.5+0.5*body));
    if sheet>0. {
        let split=fissures(at);
        let hem=(1.-smoothstep(0.05,0.50,e+0.5*(grit-0.5)))*smoothstep(0.30,0.60,0.5*grit+0.5*jag_.y);
        let bank=(1.-smoothstep(0.30,0.75,deep_+0.5*(grit-0.5)));
        let white=saturate(0.75*hem+0.70*bank);
        var clear_=mix(vec3f(0.030,0.095,0.185),vec3f(0.060,0.165,0.275),smoothstep(0.30,0.70,broad)+0.25*(brush(at*0.55+17.)-0.5));
        clear_=mix(clear_,vec3f(0.30,0.44,0.53),max(0.75*split,0.85*white));
        let left_=smoothstep(0.,0.3,1.-1.25*gone+0.35*(jag_.x-0.5));
        let over=(0.60+0.10*broad+0.25*max(split,white))*smoothstep(0.,0.05,e)*left_;
        col=mix(col,clear_,sheet);
        cover=mix(cover,over,sheet);
        if cover<=0.004 { return vec4f(0.); }
    }
    col*=1.+0.16*(grit-0.5);
    let lamp=lamps(p);
    // Close to a lantern it gets warm, but plates and cracks stay visible.
    let warm=lamp.rgb/(1.+0.55*max(lamp.r,max(lamp.g,lamp.b)));
    col=col*lamp.a+warm*(0.016+0.72*col);
    return vec4f(distance_of(col,p,vec3f(0.)),cover);
}
// A branch of frost that runs ahead over the ground. x runs along it and y across, in metres. c is how far it
// has grown, its length, half the width of its card, and how much is left.
fn fern(p:vec3f,x:f32,y:f32,c:vec4f,offset:f32,px:f32) -> vec4f {
    if c.a<=0.01 || x>c.r { return vec4f(0.); }
    let at=askew(p.xz);
    let grit=brush(at*17.+offset);
    let mott=brush(at*5.1+offset);
    let t=saturate(x/c.g);
    let off=abs(y+0.16*c.b*(brush(vec2f(x*9.,offset))-0.5));
    let half=c.b*(0.24*(1.-t)+0.04)*(0.25+1.5*grit)*smoothstep(0.,0.07,c.r-x);
    let core=1.-smoothstep(half*0.6,half+max(0.008,px),off);
    let haze=(1.-smoothstep(0.1,0.95,off/c.b))*smoothstep(0.30,0.80,0.6*mott+0.5*grit)*(1.-0.6*t);
    let ends=smoothstep(0.,0.08,c.g-x);
    let cover=max(0.92*core*smoothstep(0.22,0.52,0.5*mott+0.5*grit),0.55*haze)*ends*c.a;
    if cover<0.004 { return vec4f(0.); }
    return vec4f(distance_of(painted(0.42+0.26*core+0.34*(grit-0.5),p),p,vec3f(0.)),min(cover,0.95));
}
fn lip(x:f32,y:f32,c:vec4f,seed:f32,time:f32) -> vec4f {
    // The ground where the front runs. x is the angle, c.b the radius, c.g how much of a surge lies
    // over it. It breaks into patches everywhere, but no wide stretch of the front stays dark.
    let q=0.5+0.5*y;
    let dir=vec2f(cos(x),sin(x))*c.b;
    let patchy=brush(dir*1.55+seed)*0.55+0.45*brush(dir*4.1+vec2f(-seed,q*3.));
    let torn=smoothstep(0.24,0.56,patchy);
    let hem=0.97-0.30*brush(dir*2.4+vec2f(seed+5.,0.));
    let edge=smoothstep(hem+0.05,hem-0.14,q);
    let grain=smoothstep(0.15,0.80,brush(dir*4.6+vec2f(seed,q*6.)));
    let light=torn*pow(q,1.9)*edge*(0.45+0.85*patchy)*(0.75+0.95*grain)*(1.-0.55*c.r)*(1.-0.25*c.g);
    let col=mix(mix(DUSKY*1.5,ROSE,smoothstep(0.12,0.55,light)),PALE*0.55,smoothstep(0.70,1.15,light)*(1.-c.r));
    return vec4f(col,c.a*saturate(1.15*light));
}
// c is its reach, its strength, how full it is and where the swell is.
fn calm(q:vec2f,c:vec4f,seed:f32,time:f32) -> vec4f {
    // The ground round a caster who holds Nova. Dark by itself: small patches light up and go out where
    // they are, at the feet and here and there along the true border. No fill and no outline.
    let d=length(q);
    let e=c.r-d;
    if e<0. { return vec4f(0.); }
    let beat=time*1.5+seed;
    let k=floor(beat);
    let f=smoothstep(0.,1.,fract(beat));
    let broad=mix(brush(q*1.15+vec2f(k*3.7,k*1.9)),brush(q*1.15+vec2f(k*3.7+3.7,k*1.9+1.9)),f);
    let fine=brush(q*3.7+vec2f(seed,2.*seed)+1.4*broad);
    let grain=smoothstep(0.25,0.85,brush(q*5.2+seed+0.8*fine));
    // Each patch keeps its own distance from the border, so they never join into a line.
    let hem=0.10+0.42*fine;
    let border=exp2(-9.*(e-hem)*(e-hem))*smoothstep(0.,0.12,e)*smoothstep(0.44,0.78,broad);
    let foot=exp2(-2.6*d)*smoothstep(0.40,0.70,fine)*(0.25+0.75*c.b);
    let front=c.a-d;
    let swell=smoothstep(0.,0.2,front)*exp2(-front*3.4)*smoothstep(0.,0.6,c.a)*(1.-smoothstep(0.,0.6,c.a-c.r))*smoothstep(0.46,0.66,0.45*broad+0.55*fine);
    // Glowing seams between dark crumbs of earth, not a smooth stain.
    let bend=q*4.3+1.6*vec2f(fine,broad);
    let seam=pow(1.-abs(2.*brush(bend+seed)-1.),3.);
    let hair=pow(1.-abs(2.*brush(bend*2.3+seed+7.)-1.),6.);
    let light=(0.95*border*(0.50+0.50*c.b)+0.80*foot+0.70*swell)*(0.26+0.34*grain+(0.42*seam+0.40*hair)*grain);
    let col=mix(DUSKY*1.7,ROSE*0.75,smoothstep(0.26,0.90,light));
    return vec4f(col,c.g*0.80*smoothstep(0.04,1.,light));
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
    let dpdx_c=dpdx(c.rgb);
    let dpdy_c=dpdy(c.rgb);
    south=v.south;
    north=v.north;
    if k==205 {return wake(p,vec2f(x,y),c,offset,time);}
    if k==206 {return broken(p,vec2f(x,y),c,offset,time);}
    if k==207 {return boil(p,vec2f(x,y),c.r>0.5,offset,time);}
    if k==208 {return thrown(p,x,y,c.r,c.a,offset);}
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
        return vec4f((dim*(vec3f(0.24,0.23,0.39)+1.88*lamp)+0.025*lamp)*nestled(p,vec3f(0.,1.,0.)),select(1.,2.,k==179 && abs(normal.y)>0.6));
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
    if k==166 || k==198 { return rimed(p,vec2f(x,y),c,offset); }
    if k >= 160 && k <= 168 { return ice(k,p,x,y,c,offset,time,map,slip); }
    if k==196 { return crystal(p,x,y,c,offset,normal,texel,slip,mat2x3f(dpdx_c,dpdy_c),vec2f(map.x,map.z)); }
    if k==199 { return spar(p,x,y,c,offset,normal,texel,slip,mat2x3f(dpdx_c,dpdy_c),vec2f(map.x,map.z)); }
    if k==197 { return fern(p,x,y,c,offset,texel); }
    if k==188 { return lip(x,y,c,offset,time); }
    if k==191 { return calm(vec2f(x,y),c,offset,time); }
    if k==194 { return spring_light(vec2f(x,y),c,offset,time); }
    if k==195 { return swept(p,x,y,c,offset); }
    if k==174 { return scar(vec2f(x,y),c,offset); }
    if k==176 { return tether(x,y,c,offset,time); }
    if k==170 || k==171 { return breath(k,x,y,c,offset,time); }
    if k>=111 && k<=114 { return air(k,p,x,y,c,offset); }
    if k==101 || k==102 || k==104 || k==108 { return fire(k,p,x,y,c,offset,time,texel); }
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
        // 2 marks open ground, the only thing that a wind may bend, see `bend` in plume.wgsl. The screen shows 1.
        let ground=(k==0 || k==14 || k==140 || k==145) && abs(normal.y)>0.6;
        return vec4f(vista(p,c.rgb,k,x,normal),select(1.,2.,ground));
    }
    if k==121 || k==129 || k==132 || k==134 || k==137 { return breath(k,x,y,c,offset,time); }
    if k == 31 {
        let chip = abs(uv.x + uv.y*0.34*sin(offset)) + abs(uv.y)*0.79;
        let core = 1.-smoothstep(0.095,0.32,chip);
        let glow = 0.29*(1.-smoothstep(0.05,1.,r));
        return vec4f(c.rgb*1.96+vec3f(0.57,0.21,0.36)*core,c.a*max(core,glow));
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
    if k == 30 || k == 32 || k == 33 {
        return clear_amber(p,v.ink.xy,k,c,offset,time);
    }
    if k == 9 || k == 35 || k == 29 {
        return glass(p,v.ink.xy,k,c,offset,time);
    }
    if k == 34 { return caustic(p,y,c,time); }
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
    return c;
}
