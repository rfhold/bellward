@group(3) @binding(0) var letters: texture_2d<f32>;
@group(3) @binding(1) var smooth_sampler: sampler;
@group(3) @binding(2) var icons: texture_2d<f32>;
@group(3) @binding(3) var icon_sampler: sampler;
struct Dot {
    @builtin(position) clip:vec4f,
    @location(0) color:vec4f,
    @location(1) uv:vec4f,
    @location(2) shape:vec4f,
}
@vertex fn vertex(@location(0) pos:vec3f,@location(1) c:vec4f,@location(2) uv:vec4f,@location(3) shape:vec4f)->Dot {
    return Dot(vec4f(pos,1.),c,uv,shape);
}
// Box with its corners cut at 45 degrees.
fn chamfer(p:vec2f,half:vec2f,cut:f32)->f32 {
    let q=abs(p)-half;
    let side=max(q.x,q.y);
    return max(side,(q.x+q.y+cut)*0.70711);
}
fn splat(uv:vec2f,seed:f32,fade:f32)->vec4f {
    let p=uv*2.-1.;
    let v=p.y+0.18*p.x+0.04*sin(5.*p.x+seed);
    let strand=sin(33.*v+seed+3.*p.x)*0.067+sin(19.*v-2.*p.x)*0.092;
    let ragged=abs(p.x+0.06*sin(8.*v))+strand;
    let body=1.-smoothstep(0.43,0.98,length(vec2f(ragged,1.18*v)));
    let sweep=(1.-smoothstep(0.024,0.18,abs(v-0.36+0.045*strand)))*(1.-smoothstep(0.41,0.9,ragged));
    let alpha=max(body*0.92,sweep*0.67)*(1.-smoothstep(0.74,1.,abs(p.x)));
    return vec4f(mix(vec3f(0.035,0.006,0.013),vec3f(0.36,0.029,0.02),0.21+0.53*sweep+0.16*p.x),fade*alpha);
}
@fragment fn fragment(g:Dot)->@location(0) vec4f {
    let mode=u32(g.uv.z+0.5);
    let p=g.uv.xy;
    let half=g.shape.xy;
    let width=max(fwidth(p),vec2f(0.000001));
    let px=max(width.x,width.y);
    let glyph=textureSample(letters,smooth_sampler,p).r;
    // A light above 0 asks for a sharp icon.
    let sharp=select(0.,-0.7,mode==2u&&g.uv.w>0.);
    let art=textureSampleBias(icons,icon_sampler,p,sharp);
    // Shapes in a round window end at its rim.
    let local=length(half);
    let soft=max(fwidth(local),0.00001);
    let window=select(1.,clamp(0.5-(local-g.shape.z)/soft,0.,1.),g.shape.z>0.);
    var a=g.color.a;
    switch mode {
        case 0u: {
            // The atlas stores distance over 6 texels each way; 1280 texels across.
            let texels=(glyph-0.5)*12.+g.uv.w;
            a*=clamp(texels/(width.x*1280.)+0.5,0.,1.);
        }
        case 1u: { return splat(p,g.uv.w,a); }
        case 2u: {
            var c=art.rgb/max(art.a,0.004)*g.color.rgb;
            if g.uv.w>0. {
                // Below 1 the picture also loses its color.
                let grey=vec3f(dot(c,vec3f(0.21,0.72,0.07)));
                c=mix(grey,c,clamp(g.uv.w*1.6-0.6,0.,1.))*g.uv.w;
            }
            return vec4f(c,a*art.a*window);
        }
        case 3u: { a*=art.a; }
        case 4u: {
            let d=chamfer(p,half,g.shape.z);
            a*=clamp(0.5-d/px,0.,1.);
            if g.shape.w>0. { a*=clamp(0.5+(d+g.shape.w)/px,0.,1.); }
        }
        case 5u: {
            let q=p*vec2f(1.,select(1.,-1.,g.uv.w<0.));
            var d=max(abs(q.x)*0.87-0.5*q.y-0.38,q.y-0.7);
            if g.uv.w==0. { d=max(abs(q.x)-0.8,abs(q.y)-0.2); }
            a*=clamp(0.5-d/width.x,0.,1.);
        }
        case 6u: {
            // A flat ring: radius, width.
            let d=abs(length(p)-half.x+half.y*0.5)-half.y*0.5;
            a*=clamp(0.5-d/px,0.,1.);
        }
        case 7u: {
            // Cooldown: the dark part shrinks clockwise.
            let turn=fract(atan2(p.x,-p.y)/6.2831853+1.);
            let left=turn-(1.-g.uv.w);
            let edge=(1.-smoothstep(0.,0.035,abs(left)))*step(0.02,g.uv.w);
            return vec4f(vec3f(0.5)*edge,a*max(select(0.,0.74,left>0.),edge*0.8));
        }
        case 8u: { a*=window; }
        case 9u: {
            // A triangle from y -1 at the tip to 1 at its base. The mode value is its width over its length.
            let one=max(length(vec2f(dpdx(p.y),dpdy(p.y))),0.00001);
            let side=(abs(p.x)-0.5*(p.y+1.))*g.uv.w/sqrt(1.+0.25*g.uv.w*g.uv.w);
            a*=clamp(0.5-max(side,p.y-1.)/one,0.,1.)*window;
        }
        default: {}
    }
    return vec4f(g.color.rgb,a);
}
