@group(0) @binding(0) var art: texture_2d<f32>;
@group(0) @binding(1) var tap: sampler;
@group(0) @binding(2) var halo: texture_2d<f32>;
struct Quad{
    @builtin(position) pos:vec4<f32>,
    @location(0) uv:vec2<f32>,
    @location(1) @interpolate(flat) extent:vec2<f32>,
};
@vertex fn page(@builtin(vertex_index) i:u32,@builtin(instance_index) size:u32)->Quad{
    let p=vec2(f32((i<<1u)&2u),f32(i&2u))*2.-1.;
    return Quad(vec4(p,0.,1.),p*vec2(0.5,-0.5)+0.5,vec2<f32>(f32(size&65535u), f32(size>>16u)));
}
fn read_at(p:vec2<f32>)->vec3<f32>{return textureSampleLevel(art,tap,p,0.).rgb;}
fn luma(c:vec3<f32>)->f32{return dot(c,vec3(0.2126,0.7152,0.0722));}
// Soften stair steps along an edge without blurring across it. The idea of
// finding edges by their brightness is known from FXAA. This is our own way:
// compare opposite neighbours, turn the slope a quarter to walk along the
// edge, and average one step either side.
fn resolve(uv:vec2<f32>)->vec3<f32>{
   let texel=1./vec2<f32>(textureDimensions(art));
   let center=read_at(uv);
   let west=luma(read_at(uv-vec2(texel.x,0.)));
   let east=luma(read_at(uv+vec2(texel.x,0.)));
   let north=luma(read_at(uv-vec2(0.,texel.y)));
   let south=luma(read_at(uv+vec2(0.,texel.y)));
   let slope=vec2(east-west,south-north);
   let steep=length(slope);
   // Flat paint, and a lone speck with no direction, stay as they are.
   if steep<max(0.045,0.12*max(max(west,east),max(north,south))){return center;}
   let along=vec2(-slope.y,slope.x)/steep;
   // A level or upright edge has long steps and needs the longer reach.
   let level=abs(abs(along.x)-abs(along.y));
   let reach=along*texel*mix(0.33,0.69,level);
   return mix(center,0.5*(read_at(uv+reach)+read_at(uv-reach)),0.68);
}

// Geometry writes an integral material index to the HDR alpha channel.
// Never filter that index across a boundary. The fit uses a cell footprint;
// silhouette retention uses the original pixel on the same side of the edge.
struct Alphabet{
    tones:vec4<u32>,
    edges:vec4<u32>,
    fit:vec4<f32>,
    size:vec4<f32>,
    light:vec4<f32>,
};
struct Spec{
    rows:array<Alphabet,32>,
};
@group(0) @binding(3) var glyphs:texture_2d<f32>;
@group(0) @binding(4) var<uniform> press:Spec;

fn pixel(p:vec2<f32>,size:vec2<f32>)->vec4<f32>{
    return textureLoad(art,vec2<i32>(clamp(p*size,vec2(0.),size-1.)),0);
}
// A neighbour can dictate a cut, but contributes to the ink colour only
// when the exact texel is on the same plate. Alpha is never interpolated.
fn pigment(sampled:vec4<f32>,plate:f32)->vec4<f32>{
    return select(vec4(0.),vec4(sampled.rgb,1.),sampled.a==plate);
}
// Krzysztof Narkowicz's tone curve (CC0) with our own numbers.
fn grade(value:vec3<f32>)->vec3<f32>{
    let c=max(value,vec3(0.));
    return (c*(2.15*c+0.11))/(c*(1.98*c+0.78)+0.21);
}
fn density(c:vec3<f32>)->f32{return sqrt(max(0.,luma(c)));}
fn mark(code:u32,local:vec2<f32>,dims:vec2<f32>)->f32{
    let n=code-32u;
    let slot=vec2(f32(n%16u),f32(n/16u));
    let span=vec2(16.,6.);
    let du=vec2(0.225,0.)/(dims*span);
    let dv=vec2(0.,0.225)/(dims*span);
    // At small cell sizes, keep all four filtered samples inside the slot.
    let inset=du+dv+0.5/vec2<f32>(textureDimensions(glyphs));
    let uv=clamp((slot+local)/span,slot/span+inset,(slot+1.)/span-inset);
    let ink=textureSampleLevel(glyphs,tap,uv-du-dv,0.).r+textureSampleLevel(glyphs,tap,uv+du-dv,0.).r+
            textureSampleLevel(glyphs,tap,uv-du+dv,0.).r+textureSampleLevel(glyphs,tap,uv+du+dv,0.).r;
    return clamp(ink*0.305,0.,1.);
}
fn letter(pick:Alphabet,level:u32,shift:u32)->u32{
    return (pick.tones[level]>>shift)&255u;
}

@fragment fn print(q:Quad)->@location(0) vec4<f32>{
    let uv=q.uv;
    let edge=uv-0.5;
    let focus=1.-0.74*dot(edge,edge);
    let size=vec2<f32>(textureDimensions(art));
    // The quarter-resolution lens already carries the core and the long
    // warm wash. Feed neither back into the type or the edge fit.
    let bloom=textureSampleLevel(halo,tap,uv,0.).rgb*1.326;
    let lit=resolve(uv);
    let base=pixel(uv,size);
    let material=u32(clamp(round(base.a),0.,31.));
    let pick=press.rows[material];
    let page_size=q.extent;
    let h=max(6.,round(page_size.y/82.*pick.size.x));
    let dims=vec2(round(h*0.60),h);
    let step_uv=dims/page_size;
    // Bend a row in its own material, keeping the origin fixed while idle.
    let plane=(floor(uv*page_size)+0.5)/dims;
    let column=plane.x+pick.fit.y*plane.y;
    let curve=pick.fit.z*sin(column*step_uv.x*21.+1.8);
    let grid=vec2(column,plane.y+curve);
    let cell=floor(grid);
    let spot=fract(grid);
    // Invert both bends at the cell centre. Every pixel in the cell
    // then asks for the same colour stencil, even on a strongly curved row.
    let row=cell.y+0.5-pick.fit.z*sin((cell.x+0.5)*step_uv.x*21.+1.8);
    let origin=step_uv*vec2(cell.x+0.5-pick.fit.y*row,row);
    let dx=vec2(step_uv.x*0.32,0.);
    let dy=step_uv*vec2(-pick.fit.y,1.)*0.34;
    let a=origin-dx-dy;
    let b=origin+dx-dy;
    let c=origin-dx+dy;
    let d=origin+dx+dy;
    let sum=pigment(pixel(a,size),base.a)+pigment(pixel(b,size),base.a)+
            pigment(pixel(c,size),base.a)+pigment(pixel(d,size),base.a)+
            2.*pigment(pixel(origin,size),base.a);
    let avg=mix(lit,sum.rgb/max(sum.w,0.001),smoothstep(0.,2.,sum.w));
    let weights=vec4(density(read_at(a)),density(read_at(b)),density(read_at(c)),density(read_at(d)));
    let gradient=vec2(dot(weights,vec4(-1.,1.,-1.,1.)),dot(weights,vec4(-1.,-1.,1.,1.)));
    let contrast=length(gradient);
    // The same cell always draws the same number, so still surfaces never crawl.
    let n=scatter_cell(vec2<i32>(cell));
    let seed=f32((n>>16u)&255u)/255.-0.5;
    let value=density(grade(avg*1.12));
    // Under a moving light, the old mark fades into the next density
    // instead of replacing the entire letter the instant it crosses a band.
    let level=clamp(value*3.76+seed*0.94,0.5,3.5)-0.5;
    let shift=(n%4u)*8u;
    let blend=smoothstep(0.29,0.71,fract(level));
    let lower=u32(level);
    let upper=min(lower+1u,3u);
    let tone=letter(pick,select(lower,upper,blend==1.),shift);
    var shape=mark(tone,spot,dims);
    if blend>0. && blend<1. {
        shape=mix(shape,mark(letter(pick,upper,shift),spot,dims),blend);
    }
    let edge_mix=smoothstep(0.20,0.46,contrast-value*0.24);
    if edge_mix>0. {
        let direction=abs(gradient)/contrast;
        let axis=select(0u,1u,direction.y>direction.x);
        let diagonal=select(2u,3u,gradient.x*gradient.y>0.);
        let slant=smoothstep(0.34,0.56,min(direction.x,direction.y));
        var cut=mark(pick.edges[select(axis,diagonal,slant==1.)],spot,dims);
        if slant>0. && slant<1. {
            cut=mix(cut,mark(pick.edges[diagonal],spot,dims),slant);
        }
        shape=mix(shape,cut,edge_mix);
    }
    let relief=smoothstep(0.065,0.51,contrast);
    let grain_field=0.56+0.39*relief;
    let retain=pick.fit.w;
    let fine=1.-(0.50-0.44*retain)*smoothstep(2.,6.,sum.w);
    let tone_color=mix(avg,lit,fine);
    let ink=clamp(pick.fit.x*grain_field,0.,1.);
    let base_weight=0.19;
    let gain=mix(1.,base_weight+shape*2.05,ink);
    let paper=vec3(0.005,0.009,0.018);
    let thread=vec3(0.008,0.013,0.019)*shape*ink;
    var color=tone_color*gain+thread;
    let luminous=max(max(lit.r,lit.g),lit.b);
    let rim=smoothstep(0.44,1.65,luminous)*retain;
    color=mix(color,lit*(0.67+0.62*shape),rim*0.73);
    let vignette=focus*(0.89+0.11*shape);
    // Retain the ink silhouette even when it crosses a bright halo.
    let halo_gain=0.245-0.138*retain*(1.-smoothstep(0.018,0.47,luma(lit)));
    color=grade((color*pick.light.rgb+halo_gain*bloom*pick.light.w)*vignette);
    let shade=luma(color);
    color=mix(vec3(shade),color,1.09);
    let grain=f32(scatter_cell(vec2<i32>(q.pos.xy))>>8u)/16777216.-0.5;
    return vec4(max(paper,color+grain*0.004),1.);
}
