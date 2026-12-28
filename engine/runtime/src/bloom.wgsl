@group(0) @binding(0) var art: texture_2d<f32>;
@group(0) @binding(1) var tap: sampler;
@group(0) @binding(2) var<uniform> lens: array<vec4<f32>,11>;
struct Quad{
    @builtin(position) pos:vec4<f32>,
    @location(0) uv:vec2<f32>,
};
@vertex fn vs(@builtin(vertex_index) i:u32)->Quad{
    let p=vec2(f32((i<<1u)&2u),f32(i&2u))*2.-1.;
    return Quad(vec4(p,0.,1.),p*vec2(0.5,-0.5)+0.5);
}
fn read_at(p:vec2<f32>)->vec3<f32>{return textureSampleLevel(art,tap,p,0.).rgb;}
fn source(p:vec2<u32>)->vec3<f32>{
    let c=textureLoad(art,p,0).rgb;
    let peak=max(max(c.r,c.g),c.b);
    let white=min(min(c.r,c.g),c.b);
    // Give saturated sources more reach than pale ones.
    let chroma=(peak-white)/max(peak,0.001);
    let power=mix(0.61,1.18,chroma)*smoothstep(0.57,1.45,peak);
    return c*power/(1.+0.099*peak);
}
@fragment fn bright(q:Quad)->@location(0) vec4<f32>{
    // Threshold each source centre before averaging. Thresholding a
    // bilinear pair can extinguish a thin moving filament entirely.
    // Partition the whole source, including odd sizes on Retina.
    let size=textureDimensions(art);
    // A source under four pixels on an axis still gets one glow texel.
    let out_size=max(size/4u,vec2(1u));
    let cell=vec2<u32>(q.pos.xy);
    let first=cell*size/out_size;
    let end=(cell+1u)*size/out_size;
    let dx=vec2(1u,0u);
    var c=vec3(0.);
    // A block of a source at least four wide has four columns or more.
    // Keep that common row unrolled.
    let wide=end.x-first.x>=4u;
    for(var y=first.y; y<end.y; y++){
        var x=first.x;
        if wide{
            let p=vec2(first.x,y);
            c+=source(p)+source(p+dx)+source(p+2u*dx)+source(p+3u*dx);
            x=first.x+4u;
        }
        for(; x<end.x; x++){
            c+=source(vec2(x,y));
        }
    }
    let span=end-first;
    return vec4(c/f32(span.x*span.y),1.);
}
// Both Gaussian lobes and their bilinear centres are fixed at resize.
fn blur(uv:vec2<f32>,pairs:u32)->vec4<f32>{
    var c=read_at(uv)*lens[0].z;
    for(var n=1u; n<=pairs; n++){
        let t=lens[n];
        c+=(read_at(uv+t.xy)+read_at(uv-t.xy))*t.z;
    }
    return vec4(c,1.);
}
@fragment fn horizontal(q:Quad)->@location(0) vec4<f32>{
    return blur(q.uv,10u);
}
@fragment fn vertical(q:Quad)->@location(0) vec4<f32>{
    return blur(q.uv,7u);
}
