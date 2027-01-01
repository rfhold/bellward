// A small companion of the moon map. For every 8 by 8 texels it knows the highest and the lowest thing
// in and next to them, and the highest and lowest within the reach of the contact shade. Where nothing stands
// close, one look here saves all looks into the map itself. It holds heights above ground 0, not
// distances toward the moon, so that a flat floor is flat.
@group(0) @binding(0) var<storage, read> sky: array<vec4f>; // as in sky.wgsl
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var target_map: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8,8) fn gather(@builtin(global_invocation_id) id: vec3u) {
    var high=-65000.;
    var low=65000.;
    let half=1./length(sky[0].xyz);
    for(var j=0u;j<8u;j++) {
        for(var i=0u;i<8u;i++) {
            let at=id.xy*8u+vec2u(i,j);
            let far=textureLoad(source,vec2i(at),0).r;
            let up=1.-2.*(f32(at.y)+0.5)/sky[3].z;
            let place=(up-sky[1].w)*sky[1].y*half*half+(far-sky[2].w)*sky[2].y;
            let h=select(place,-60000.,far<-500.);
            high=max(high,h);
            low=min(low,h);
        }
    }
    textureStore(target_map,vec2i(id.xy),vec4f(high,low,high,low));
}
fn spread(at:vec2i, way:vec2i) -> vec4f {
    let metre=length(sky[0].xyz)*sky[3].z*0.5;
    // Two texels more, for looks that lie between texels.
    let reach=min(i32(ceil((0.5*metre+2.)/8.)),12);
    let last=vec2i(textureDimensions(source))-1;
    var out=textureLoad(source,at,0);
    for(var i=1;i<=reach;i++) {
        let a=textureLoad(source,clamp(at-way*i,vec2i(0),last),0);
        let b=textureLoad(source,clamp(at+way*i,vec2i(0),last),0);
        if i==1 {
            out.r=max(out.r,max(a.r,b.r));
            out.g=min(out.g,min(a.g,b.g));
        }
        out.b=max(out.b,max(a.b,b.b));
        out.a=min(out.a,min(a.a,b.a));
    }
    return out;
}
@compute @workgroup_size(8,8) fn across(@builtin(global_invocation_id) id: vec3u) {
    textureStore(target_map,vec2i(id.xy),spread(vec2i(id.xy),vec2i(1,0)));
}
@compute @workgroup_size(8,8) fn down(@builtin(global_invocation_id) id: vec3u) {
    textureStore(target_map,vec2i(id.xy),spread(vec2i(id.xy),vec2i(0,1)));
}
