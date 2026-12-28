// The material stays in world space through orbit, reflection and flight.
struct Scene {
  view: mat4x4<f32>,
  light: mat4x4<f32>,
  eye_time: vec4<f32>,
  actor: vec4<f32>,
  origin: vec4<f32>,
  plane: vec4<f32>,
  details: vec4<f32>,
  // One world-space contact light plus the three most recent wet steps.
  source: vec4<f32>,
  tint: vec4<f32>,
  foil: vec4<f32>,
  ripples: array<vec4<f32>,3>,
  studio: vec4<f32>, // moon, lanterns, mist, event intensity
  response: vec4<f32>, // recall envelope and horizon offset
  wash: vec4<f32>, // district fill and local lighting
  positions: array<vec4<f32>,3>,
  colours: array<vec4<f32>,3>,
  spacing: vec4<f32>,
  surfaces: array<vec4<u32>,10>,
};
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var shadow: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(0) @binding(3) var reflection: texture_2d<f32>;
@group(0) @binding(4) var linear_filter: sampler;
@group(0) @binding(5) var letters: texture_2d<f32>;

struct Point {
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) color: vec4<f32>,
  @location(3) glow: f32,
  @location(4) impression: vec4<f32>,
};
struct Surface {
  @builtin(position) clip: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) color: vec3<f32>,
  @location(3) glow: f32,
  @location(4) @interpolate(flat) material:f32,
  @location(6) @interpolate(flat) flags:u32,
  @location(5) impression: vec4<f32>,
};
fn project(p: Point) -> Surface {
  let clip=scene.view*vec4(p.world,1.);
  let row=scene.surfaces[u32(round(p.color.a*255.))];
  return Surface(clip,p.world,p.normal,p.color.rgb*p.color.rgb,p.glow,f32(row.x),row.y,p.impression);
}
@vertex fn shape(p:Point)->Surface {return project(p);}
// A mark is one rain sliver, fleck of silk or half of a letter.
@vertex fn mark(@builtin(vertex_index) i:u32,
    @location(0) a:vec3<f32>, @location(1) b:vec3<f32>, @location(2) c:vec3<f32>,
    @location(3) normal:vec3<f32>, @location(4) color:vec4<f32>,
    @location(5) glow:f32, @location(6) glyph:vec4<u32>)->Surface {
  let p=select(select(a,b,i==1u),c,i==2u);
  var ink=vec4(0.);
  if glyph.x!=0u {
    let cut=select(vec2(1.,0.),vec2(1.,1.),glyph.y==1u);
    let end=select(vec2(1.,1.),vec2(0.,1.),glyph.y==1u);
    let uv=select(select(vec2(0.),cut,i==1u),end,i==2u);
    ink=vec4(uv,f32(glyph.x)/255.,0.);
  }
  return project(Point(p,normal,color,glow,ink));
}
@vertex fn caster(p: Point) -> @builtin(position) vec4<f32> {
  return scene.light*vec4(p.world,1.);
}

const WET=1u;
const CURRENT=2u;
const FABRIC=4u;
const METAL=8u;
const BARBS=16u;
const GLAZE=32u;
const DROPLET=64u;
fn has(s:Surface, mask:u32)->bool {return (s.flags & mask)!=0u;}
// A repeatable number from 0 to 1 for a point. Counting in sixty-fourths
// keeps the offset seeds apart, and whole cells stay exact.
fn hash(at:vec2<f32>)->f32{
  return f32(scatter_cell(vec2<i32>(floor(at*64.)))>>8u)/16777216.;
}
fn noise(p:vec2<f32>)->f32{
  let i=floor(p);
  let f=fract(p);
  let u=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1.,0.)),u.x),
             mix(hash(i+vec2(0.,1.)),hash(i+1.),u.x),u.y);
}
fn cloud(p:vec2<f32>)->f32{
  return noise(p)*0.59+noise(p*2.18+3.1)*0.26+noise(p*5.67)*0.12+noise(p*15.07)*0.03;
}
const moon_pos=vec3(0.289,0.275,-0.921);
const mist=vec3(0.087,0.199,0.28);
struct Ray {
  @builtin(position) clip: vec4<f32>,
  @location(0) direction: vec3<f32>,
};
@vertex fn backdrop(@builtin(vertex_index) vi:u32)->Ray{
  let ndc=vec2(f32((vi<<1u)&2u),f32(vi&2u))*2.-1.;
  // The symmetric perspective rows are scaled right, up and forward.
  // Undo the two lens scales at each corner and interpolate the rays.
  // Leaving translation out keeps the distant sky still during a strafe.
  let rows=transpose(scene.view);
  let x=rows[0].xyz;
  let y=rows[1].xyz;
  let ray=rows[3].xyz+x*(ndc.x/dot(x,x))+y*(ndc.y/dot(y,y));
  return Ray(vec4(ndc,1.,1.),ray);
}
@fragment fn sky(in:Ray)->@location(0) vec4<f32>{
  let dir=normalize(in.direction);
  let vertical=max(0.,dir.y);
  let high=vec3(0.006,0.013,0.054);
  let base=mix(mist+scene.response.yzw,high+0.095*scene.response.yzw,1.-exp(-vertical*6.9));
  let projected=dir.xz/(0.13+vertical);
  let n=cloud(projected*vec2(1.5,3.3)+vec2(scene.eye_time.w*0.008,2.1));
  let d=distance(dir,normalize(moon_pos));
  let haze=exp(-d*6.);
  let stars=projected*98.;
  // Widen unresolved points within their cells and conserve their energy.
  // The low sky and the half-resolution mirror need the most filtering.
  let span=fwidth(stars);
  let pitch=max(span.x,span.y);
  let radius=clamp(0.47*pitch,0.28,0.5);
  let energy=(0.28*0.28)/(radius*radius)*(1.-smoothstep(0.93,1.85,pitch));
  let star=f32(hash(floor(stars))>0.996)*(1.-smoothstep(0.,radius,length(fract(stars)-0.5)))*energy;
  let clouds=smoothstep(0.35,0.8,n)*smoothstep(0.01,0.28,vertical);
  let thin=smoothstep(0.43,0.71,n)*(1.-smoothstep(0.62,0.84,n));
  let silver=thin*haze*smoothstep(0.04,0.21,vertical);
  var c=base+(vec3(0.021,0.071,0.102)+scene.response.yzw*0.39)*clouds+vec3(0.42,0.68,0.95)*haze*0.76;
  c+=vec3(0.29,0.34,0.37)*silver;
  c+=star*(1.-clouds)*vec3(0.66,0.83,1.)*smoothstep(0.1,0.5,vertical);
  let pixel=fwidth(d);
  let pen=max(0.00075,0.54*pixel);
  let disc=1.-smoothstep(0.06475-pen,0.06475+pen,d);
  if disc>0. {
      let paper=noise(dir.xy*128.)*0.125+noise(dir.xy*52.)*0.22;
      c+=vec3(2.82,2.32,1.45)*disc*(1.-paper-clouds*0.50);
  }
  let stroke=max(0.0012,0.78*pixel);
  let arc=(1.-smoothstep(0.00025,stroke,abs(d-0.078)))*0.00145/(stroke+0.00025);
  c+=vec3(0.86,0.63,0.315)*arc*0.56;
  return vec4(c,1.);
}

fn shade(world:vec3<f32>,normal:vec3<f32>)->f32{
  let pos=scene.light*vec4(world+normal*0.019,1.);
  let tc=pos.xy*vec2(0.5,-0.5)+0.5;
  if any(tc<vec2(0.)) || any(tc>vec2(1.)){return 1.;}
  let pix=vec2(0.65/2048.,0.65/2048.);
  var s=0.;
  for(var i=0;i<4;i++){
    let offset=vec2(f32((i&1)*2-1),f32((i&2)-1))*pix;
    s+=textureSampleCompareLevel(shadow,shadow_sampler,tc+offset,pos.z-0.00027);
  }
  return s*0.25;
}
fn warm_pool(p:vec3<f32>)->vec3<f32>{
  let span=scene.spacing;
  if span.w==0. {return vec3(0.);}
  let a=scene.positions[0];
  let b=scene.positions[1];
  let c=scene.positions[2];
  let side=vec2(abs(p.x)-a.x,fract((p.z-a.z+span.x*0.5)/span.x)*span.x-span.x*0.5);
  let end=vec2(fract((p.x-b.x+span.y*0.5)/span.y)*span.y-span.y*0.5,abs(p.z)-b.z);
  let post=vec2(abs(p.x)-c.x,abs(p.z-c.z)-span.z);
  // Preserve the least attenuated pool at a crossing, with no additive hot seam.
  let d=vec3(dot(side,side),dot(end,end),dot(post,post));
  let radii=vec3(a.w,b.w,c.w);
  let height=vec3(p.y)-vec3(a.y,b.y,c.y);
  let falloff=d*0.57/(radii*radii)+height*height*0.33;
  let second=span.w>=2. && falloff.y<falloff.x;
  let third=span.w>=3. && falloff.z<min(falloff.x,falloff.y);
  let i=select(select(0u,1u,second),2u,third);
  let lamp=scene.positions[i];
  let dy=p.y-lamp.y;
  return scene.studio.y*scene.colours[i].rgb/(1.+d[i]*0.57/(lamp.w*lamp.w)+dy*dy*0.33);
}
// A travelling pair of fine crests shears the existing wet image.
// Keep positions on the stones when the pilot and camera move on.
fn water_marks(p:vec2<f32>,width:f32)->vec4<f32>{
  var slope=vec2(0.);
  var spec=vec2(0.);
  if scene.details.y>0.5 {
    for(var i=0;i<3;i++){
      let step=scene.ripples[i];
      let d=p-step.xy;
      if step.w>0. && dot(d,d)<4. {
        let r=length(d);
        let age=step.z;
        let h=r-0.12-age*(1.85+step.w);
        let fade=step.w*(1.-smoothstep(0.05,0.59,age))*(1.-smoothstep(0.045,0.21,width));
        let outer=1.-smoothstep(0.006,0.072,abs(h));
        let inner=1.-smoothstep(0.006,0.047,abs(h+0.18));
        let crest=(outer-0.51*inner)*fade;
        slope+=d/max(r,0.015)*crest;
        spec.x+=(outer+0.43*inner)*fade;
      }
    }
    if scene.tint.w>0. {
      let d=p-scene.source.xz;
      let r=length(d);
      let h=r-0.36-12.4*scene.source.w;
      let outer=1.-smoothstep(0.036,0.235,abs(h));
      let inner=1.-smoothstep(0.014,0.131,abs(h+0.46));
      let fade=scene.tint.w*(1.-smoothstep(3.5,11.,scene.source.y))*(1.-smoothstep(0.16,0.55,width));
      slope+=d/max(r,0.04)*(outer-0.64*inner)*fade;
      spec.y+=(outer+0.31*inner)*fade;
    }
  }
  return vec4(slope,spec);
}
// A raindrop displaces the same mirror as the footfalls. Keep both crests
// inside the tile, move each centre on the next drop and soften the far ones.
fn raindrop(p:vec2<f32>,width:f32,t:f32)->vec3<f32>{
  if scene.details.y<0.5 || width>0.095 {return vec3(0.);}
  let tile=p*0.52;
  let id=floor(tile);
  let period=t*(0.66+0.36*hash(id))+hash(id+52.);
  let seed=id+floor(period)*vec2(23.,19.);
  let age=fract(period);
  let center=vec2(hash(seed),hash(seed+4.3));
  let delta=fract(tile)-0.5-(center-0.5)*0.48;
  let radius=length(delta);
  let fade=smoothstep(0.,0.085,age)*(1.-age)*(1.-smoothstep(0.025,0.095,width));
  let front=radius-0.208*sqrt(age);
  let span=max(0.008,width*0.53);
  let outer=1.-smoothstep(0.,span,abs(front));
  let inner=1.-smoothstep(0.,span,abs(front+0.045));
  let weight=fade*0.008/span;
  return vec3(delta/max(0.005,radius)*(outer-inner*0.55),outer+0.29*inner)*weight;
}

// Project the world-space slope into the horizontal and depth axes of
// the mirrored view. Ripples stay planted through a bank or full orbit.
fn disturbance(slope:vec2<f32>)->vec2<f32>{
  let side=normalize(vec2(scene.view[0].x,scene.view[2].x));
  return vec2(dot(slope,side),dot(slope,vec2(-side.y,side.x)))*vec2(0.008,0.019);
}
// Average an unresolved layer to its neutral tone. The footprint is in
// cycles per pixel along each world axis, including striations across a turn.
fn wet_noise(p:vec2<f32>,span:vec2<f32>)->f32{
  let cycles=max(span.x,span.y);
  if cycles>=1.15 {return 0.5;}
  return mix(noise(p),0.5,smoothstep(0.28,1.15,cycles));
}
// Adjacent linear taps make one contiguous stroke even when the mirror
// changes size. Ease displacement out before it can stretch a border texel.
fn wet_light(pixel:vec2<f32>,eye:vec3<f32>,offset:vec2<f32>,rough:f32,film:f32)->vec4<f32>{
  let uv=pixel/scene.plane.xy;
  let margin=min(uv,1.-uv);
  let texel=1./vec2<f32>(textureDimensions(reflection));
  let disc=dot(eye*vec3(-1.,1.,-1.),normalize(moon_pos));
  let moon=smoothstep(0.986,0.997,disc);
  let shift=offset+vec2(0.,(film-0.5)*0.085*moon);
  let roll=smoothstep(vec2(0.),abs(shift)*2.+texel*4.,margin);
  let at=vec2(uv.x,1.-uv.y)+shift*roll;
  let bleed=texel*mix(vec2(0.11,0.83),vec2(0.32,1.),rough);
  let center=textureSampleLevel(reflection,linear_filter,at,0.).rgb;
  let flanks=textureSampleLevel(reflection,linear_filter,at-bleed,0.).rgb+
             textureSampleLevel(reflection,linear_filter,at+bleed,0.).rgb;
  let glow=mix(center,0.5*flanks,0.34+0.27*rough);
  // Break the pale disc into glints. Keep the reds and golds of the
  // playhouse, even when the moon is directly behind an eave.
  let pale=smoothstep(0.36,1.22,min(glow.r,min(glow.g,glow.b)));
  let light=glow*(1.-moon*pale*(0.29+0.46*smoothstep(0.24,0.71,film)));
  let edge=smoothstep(vec2(0.),texel*2.6,margin);
  return vec4(light,min(edge.x,edge.y));
}
fn paving(in:Surface,eye:vec3<f32>,lit:f32,foot:vec2<f32>)->vec3<f32>{
  let pos=in.world.xz;
  let t=scene.eye_time.w;
  let width=max(foot.x,foot.y);
  var uv=pos/vec2(1.76,1.25);
  uv.x+=floor(uv.y)*0.5;
  let edge=0.5-abs(fract(uv)-0.5);
  let line=min(edge.x*1.36,edge.y);
  let variation=hash(floor(uv));
  let stone=0.77+variation*0.34;
  let moss=wet_noise(pos*vec2(1.8,4.7),foot*vec2(1.8,4.7));
  let vein=wet_noise(pos*vec2(4.,41.),foot*vec2(4.,41.));
  let grains=mix(moss,vein,0.26);
  let glaze=smoothstep(0.32,0.73,cloud(pos*vec2(0.37,0.51))+grains*0.16);
  // A distant seam covers a fraction of the pixel. Without the footprint
  // the narrow grooves pop in and out along the entire street during flight.
  let pen=max(0.016,width*0.63);
  let n=(1.-smoothstep(0.003,pen,line))*0.016/pen;
  let marks=water_marks(pos,width);
  let drop=raindrop(pos,width,t)*glaze;
  let drift=vec2(0.025,-0.012)*t;
  let puddle=wet_noise(pos*vec2(1.5,11.)+drift,foot*vec2(1.5,11.));
  let shade_color=mix(vec3(0.012,0.029,0.049),vec3(0.029,0.071,0.104),lit);
  let golden=warm_pool(in.world);
  var color=shade_color*stone*(0.68+0.58*grains)+golden*vec3(0.085,0.095,0.12);
  let f=pow(1.-max(eye.y,0.),3.);
  var rim=vec3(0.);
  if scene.plane.w>0.5 {
    let warp=vec2((vein-0.5)*0.003,(grains-0.5)*0.027)*(1.-smoothstep(0.025,0.15,width));
    let shape=warp+disturbance(marks.xy+0.56*drop.xy);
    let light=wet_light(in.clip.xy,eye,shape,1.-glaze,puddle);
    // Lower reflected window contrast between the brass inlays.
    let lane_gloss=mix(0.68,1.,smoothstep(1.4,3.15,abs(pos.x)));
    let sheen=(0.072+0.46*f)*(0.25+0.75*glaze)*lane_gloss;
    color=mix(color,light.rgb*(0.6+grains*0.52),light.w*sheen);
    rim=min(light.rgb,vec3(0.5))*light.w;
  }
  color*=1.-n*0.68;
  color+=vec3(0.029,0.047,0.06)*(1.-smoothstep(0.,1.9*pen,edge.y))*f32(fract(uv.y)>0.5)*0.016/pen;
  let lane=abs(abs(pos.x)-3.15);
  let trim=(1.-smoothstep(0.009,max(0.035,pen),lane))*0.45*min(1.,0.035/pen);
  let medallion=pos-vec2(0.,12.);
  let theta=atan2(medallion.y,medallion.x);
  let radius=length(medallion);
  let seal=min(abs(radius-4.4),min(abs(radius-4.21),abs(radius-2.8-0.87*cos(theta*8.))));
  let ink=trim+0.55*(1.-smoothstep(0.008,max(0.038,pen),seal))*min(1.,0.038/pen);
  color+=vec3(0.27,0.178,0.07)*ink*(0.55+grains)*(1.-n);
  // Floor contact and a small landing reflection remain visible under the mask.
  let agent=pos-scene.actor.xz;
  let h=scene.actor.y;
  let contact=exp(-dot(agent,agent)/(0.13+0.075*h))*exp(-h*0.30);
  color*=1.-0.74*contact;
  // The contact gleam follows the wet sole. World-space rings stay at impact.
  let landing=scene.actor.w*(1.-smoothstep(0.035,0.18,h));
  color+=vec3(0.44,0.21,0.066)*exp(-dot(agent,agent)*2.)*landing;
  color+=(vec3(0.16,0.39,0.5)*marks.z+scene.tint.rgb*marks.w*0.52)
         *(0.42+0.58*glaze)*(1.-0.55*n);
  color+=vec3(0.05,0.17,0.22)*glaze*f*smoothstep(0.64,1.,puddle);
  let ox=(pos-scene.origin.xz)/vec2(2.7,3.6);
  color*=1.-0.76*exp(-dot(ox,ox)*1.28);
  color+=drop.z*(vec3(0.031,0.059,0.072)+0.095*rim)*(1.-n);
  return color;
}
// Water surfaces in garden.rs sit a finger above the wet stones.
// Share the mirror with the pavement. The cross-current moves in world
// space so turning around a lantern keeps the undulations under its image.
fn shallows(in:Surface,eye:vec3<f32>,lit:f32,foot:vec2<f32>)->vec3<f32>{
  let p=in.world.xz;
  let t=scene.eye_time.w;
  let width=max(foot.x,foot.y);
  let wave=wet_noise(p*vec2(1.7,8.5)+t*vec2(0.13,-0.55),foot*vec2(1.7,8.5));
  let drift=wet_noise(p.yx*vec2(11.7,1.5)+t*vec2(0.65,-0.24),foot.yx*vec2(11.7,1.5));
  let slope=(wave*0.65+drift*0.35)-0.5;
  let fresnel=pow(1.-clamp(eye.y,0.,1.),3.);
  let bed=in.color*(0.18+lit*0.15+0.12*wave);
  let clarity=1.-smoothstep(0.025,0.14,width);
  let caustic=mix(0.10,1.-smoothstep(0.,0.065,abs(slope-0.175)),clarity);
  let marks=water_marks(p,width);
  let drop=raindrop(p,width,t);
  var color=bed+in.color*caustic*0.34
        +vec3(0.18,0.49,0.57)*marks.z+scene.tint.rgb*marks.w*0.75;
  if scene.plane.w>0.5 {
    // A broad current still bends the reflected windows as the fine ripples fade.
    let swell=wet_noise(p*vec2(0.57,1.72)+t*vec2(0.065,-0.27),foot*vec2(0.57,1.72))-0.5;
    let flow=vec2(0.004*(drift-0.5),slope*0.045)*clarity+
        vec2(0.00045,0.009)*swell*(1.-clarity)*(1.-smoothstep(0.085,0.19,width));
    let shift=flow+disturbance(1.4*marks.xy+0.88*drop.xy);
    let light=wet_light(in.clip.xy,eye,shift,0.36+0.52*wave,wave);
    color=mix(color,light.rgb*vec3(0.78,0.95,1.),light.w*(0.24+0.53*fresnel));
  }
  if scene.wash.w>0. {
      // The floating stage breaks into ribbons of plum and turquoise.
      let curtain=0.5+0.5*sin(1.64*p.x+0.37*p.y+3.8*slope);
      let pool=mix(vec3(0.17,0.018,0.19),vec3(0.016,0.25,0.29),curtain);
      color+=scene.studio.x*pool*(0.22+0.76*caustic+0.3*fresnel);
  }
  color+=drop.z*vec3(0.065,0.14,0.16);
  let d=distance(p,scene.actor.xz);
  color*=1.-0.67*exp(-d*d*4.-scene.actor.y*0.36);
  let ring=1.-smoothstep(0.01,0.075,abs(d-0.88*(1.-scene.actor.w)));
  let landing=scene.actor.w*(1.-smoothstep(0.035,0.18,scene.actor.y));
  return color+vec3(0.43,0.91,0.96)*ring*landing;
}
// Stitches open one at a time in 64 steps. The two factors come from trying
// every pair and keeping one whose open stitches stay far apart at any
// density. Every face of a hollow object must cut at the same threshold.
fn hatch(point:vec2<f32>)->f32{
  // Print a broken stitch a few pixels wide. Single-pixel diagonals are
  // picked up as hard contours by the press and stripe whatever is behind.
  let h=max(2.,round(scene.plane.y/315.));
  let stitch=vec2<u32>(point/vec2(max(2.,h-1.),h));
  return (f32((stitch.x*29u+stitch.y*19u)&63u)+0.5)/64.;
}
// The yoke catches a broad line of warm shop windows below a cold sky.
// Their reflection moves across the actual facets as the shoulder turns.
// Glaze keeps only a fine cold catch. Cloth catches a softer grazing light.
fn finish(in:Surface,c:vec3<f32>,normal:vec3<f32>,view:vec3<f32>)->vec3<f32>{
  let ray=reflect(-view,normal);
  let elevation=ray.y-0.093;
  let horizon=exp2(-92.*elevation*elevation);
  let up=smoothstep(-0.12,0.61,ray.y);
  let edge=1.-clamp(dot(normal,view),0.,1.);
  if has(in,METAL) {
      let falloff=0.44+0.56*smoothstep(0.05,0.94,abs(ray.x));
      let angle=dot(ray.xz,vec2(0.88,-0.475))-0.21;
      let pane=exp2(-61.*angle*angle)*(1.-smoothstep(0.25,0.79,abs(ray.y)));
      let fire=vec3(0.57,0.26,0.055)*(horizon*falloff+0.76*pane);
      let sky=vec3(0.047,0.052,0.064)*up;
      let patina=vec3(0.66,0.57,0.50)+vec3(0.44,0.52,0.56)*up;
      return c*patina+(fire+sky)*(0.34+0.66*in.color.r);
  }
  if has(in,GLAZE) {
      let ivory=smoothstep(0.20,0.63,in.color.g);
      let porcelain=mix(vec3(0.43,0.49,0.68),vec3(1.03,1.02,0.96),
                     smoothstep(-0.58,0.58,normal.y));
      let glaze=vec3(0.27,0.35,0.44)*horizon*horizon;
      return mix(c,c*porcelain+glaze,ivory);
  }
  let rim=edge*edge*scene.origin.w;
  if has(in,BARBS) {
      // The blue-green shoulder of a feather changes with the bank.
      let barbs=smoothstep(0.20,0.96,ray.y+0.33*ray.x);
      let shine=mix(vec3(0.035,0.017,0.095),vec3(0.022,0.21,0.30),barbs);
      return c+shine*(0.52*rim+0.13*barbs);
  }
  let silk=vec3(0.27,0.053,0.019)*rim*smoothstep(0.27,0.71,in.color.r);
  return c+silk;
}
// The bell throws a short coloured flash. Keep its bright centre on the
// metal, a wider glint on the fibres and the warm reflection on the floor.
// The same world-space source also lights the reflected silhouettes.
fn contact_light(in:Surface,normal:vec3<f32>,view:vec3<f32>)->vec3<f32>{
  let delta=scene.source.xyz-in.world;
  let r2=dot(delta,delta);
  if r2>=144. {return vec3(0.);}
  let light=scene.tint.rgb*scene.tint.w*(1.-smoothstep(44.,144.,r2))/(1.+0.19*r2);
  let incoming=delta*inverseSqrt(max(0.04,r2));
  let face=0.32+1.22*max(0.,dot(normal,incoming));
  let alignment=clamp(dot(reflect(-incoming,normal),view),0.,1.);
  let core=pow(alignment,15.);
  if has(in,WET) {return light*(0.32*face+1.8*core);}
  let broad=alignment*alignment*alignment*alignment;
  if has(in,METAL) {
      // A warm, broad shoulder keeps the highlight moving between facets.
      let brass=vec3(1.,0.83,0.61);
      return light*((in.color*1.11+0.053)*face+brass*(0.49*broad+0.94*core));
  }
  if has(in,GLAZE) {
      // Only the pale glaze gets a catch. Preserve the painted eye cuts.
      let ivory=smoothstep(0.20,0.63,in.color.g);
      return light*((in.color*0.82+0.018)*face+0.68*ivory*core);
  }
  if has(in,BARBS) || has(in,FABRIC) {
      let edge=1.-clamp(dot(normal,view),0.,1.);
      let velvet=select(0.047,0.13,has(in,FABRIC));
      let sheen=velvet+0.36*edge*edge*scene.origin.w;
      return light*((in.color*1.12+0.014)*face+sheen*broad);
  }
  return light*((in.color*1.48+0.085)*face+0.91*core);
}
// A cut must leave both colour and depth to the next surface. On Metal,
// discard alone can hide a later draw behind the disappearing geometry.
struct Paint {
  @location(0) color:vec4<f32>,
  @builtin(sample_mask) coverage:u32,
};
const clear=Paint(vec4(0.),0u);
@fragment fn paint(in:Surface)->Paint{
  let eye=scene.eye_time.xyz;
  let view=normalize(eye-in.world);
  // Derivatives are taken before any per-pixel return. Fade stitches that
  // become too small or edge-on to resolve, especially in the reflection.
  let footprint=fwidth(in.impression.xy);
  let ground_width=fwidth(in.world.xz);
  // Reflect only geometry above the waterline. Test it before lighting or
  // sampling the mirror so a reflected floor never overwrites the sky.
  if scene.plane.z>0.5 && (has(in,WET) || in.world.y < -0.002) {return clear;}
  // A marked rain face is a loose character. Leave the air between
  // strokes open, including in the reflection and the depth buffer.
  if has(in,DROPLET) && in.impression.z>0. {
      let slot=round(in.impression.z*255.)-32.;
      let cell=vec2(slot%16.,floor(slot/16.));
      let glyph=(cell+clamp(in.impression.xy,vec2(0.032),vec2(0.968)))/vec2(16.,6.);
      let ink=textureSampleLevel(letters,linear_filter,glyph,0.).r;
      if ink<0.26 {return clear;}
      let fade=1.-smoothstep(0.07,0.16,max(footprint.x,footprint.y));
      if fade<0.05 {return clear;}
      return Paint(vec4(in.color*(1.2+in.glow)*ink*fade,in.material),1u);
  }
  let live=scene.details.x<0.5 && scene.plane.z<0.5;
  // The last byte is a geometric role, independent of the alphabet.
  let role=round(in.impression.w*255.);
  let player=role==255.;
  let guardian=role==128.;
  let walkable=abs(in.normal.y)>0.88 && in.world.y<=scene.actor.y+0.18;
  var cut=0.;
  if player && live {
      let gap=distance(eye,scene.actor.xyz+vec3(0.,1.17,0.));
      let visible=smoothstep(0.62,1.57,gap)*smoothstep(0.15,0.72,distance(eye,in.world));
      cut=1.-visible;
  }
  if (guardian || role==64.) && live && !walkable && !has(in,WET) {
      // Project each ray against the mask and the closing collar. A
      // single screen-space stipple cuts all bronze on the sight line.
      let mask=scene.actor.xyz+vec3(0.,scene.details.z,0.);
      let at_mask=eye-view*dot(eye-mask,view);
      let height=clamp(at_mask.y,scene.actor.y+0.59,mask.y);
      let focus=vec3(mask.x,height,mask.z);
      let gap=length(cross(focus-eye,view));
      let ahead=dot(in.world-focus,view);
      // Fade a horn or a hanging lantern before it fills the lens. Keep
      // the fractional coverage locked to the screen across every layer.
      // The inspection lens, mirror and shadow map keep the object intact.
      let near=1.-smoothstep(1.35,3.28,distance(eye,in.world));
      // Leave the active rim beside the mask. Widen the opening only
      // for a nearer shoulder hiding the returning flock from the camera.
      let width=0.31+min(0.095*length(eye-focus),0.72)*smoothstep(0.25,2.35,ahead);
      let close=1.-smoothstep(width,2.*width,gap);
      cut=max(near,close)*smoothstep(0.,0.23,ahead);
  }
  // A paper lantern on a rail or a pier opens before the lens is in it.
  if role==32. && live {
      cut=1.-smoothstep(1.35,3.28,distance(eye,in.world));
  }
  // A hoop behind the player dissolves on its way through the camera.
  if role==192. && live {
      let focus=scene.actor.xyz+vec3(0.,1.15,0.);
      let axis=(focus-eye)/max(0.001,length(focus-eye));
      let depth=dot(in.world-eye,axis);
      let gap=length((in.world-eye)-axis*depth);
      let behind=dot(focus-eye,axis)-depth;
      let fade=smoothstep(0.12,1.05,behind)*max(1.-smoothstep(0.45,2.55,gap),1.-smoothstep(1.,3.68,depth));
      if depth<0.53 {return clear;}
      cut=max(cut,fade);
  }
  if cut>0. && cut>hatch(in.clip.xy) {return clear;}
  return Paint(lighting(in,view,footprint,ground_width,role,cut),0xffffffffu);
}

// Solid scenery uses exactly the same light, ink and water, without a
// sample mask. The early depth test can then skip hidden fragments.
@fragment fn opaque(in:Surface)->@location(0) vec4<f32>{
  let view=normalize(scene.eye_time.xyz-in.world);
  return lighting(in,view,fwidth(in.impression.xy),fwidth(in.world.xz),0.,0.);
}

fn lighting(in:Surface,view:vec3<f32>,footprint:vec2<f32>,ground_width:vec2<f32>,
            role:f32,cut:f32)->vec4<f32>{
  let eye=scene.eye_time.xyz;
  let player=role==255.;
  let guardian=role==128.;
  let normal=select(-in.normal,in.normal,dot(in.normal,view)>0.);
  let light=normalize(vec3(-0.54,0.89,-0.28));
  let lit=shade(in.world,normal);
  let dist=length(in.world-eye);
  let fog=0.92*(1.-exp(-pow(max(0.,dist-10.)*0.010,1.14)));
  var c=vec3(0.);
  if has(in,WET) {
     if has(in,CURRENT) {
         c=shallows(in,view,lit,ground_width);
     }else{
         c=paving(in,view,lit,ground_width);
     }
  }else{
     let facing=max(0.,dot(normal,light));
     let rim=pow(1.-clamp(dot(view,normal),0.,1.),3.);
     let key=scene.studio.x*vec3(0.66,0.98,1.36)*(0.2+0.8*lit)*(0.25*facing+0.75*smoothstep(0.03,0.62,facing));
     let ambient=vec3(0.31,0.39,0.535)*(0.94+0.4*normal.y);
     let warm=smoothstep(0.,0.86,dot(normal,normalize(vec3(0.75,0.4,0.73))));
     let light_local=warm_pool(in.world)*0.56;
     let bounce=vec3(0.68,0.34,0.145)*warm;
     let player_light=0.68*exp(-dot(in.world-scene.actor.xyz,in.world-scene.actor.xyz)*0.166);
     let half_vector=(light+view)*inverseSqrt(max(dot(light+view,light+view),1e-6));
     let spec=pow(max(0.,dot(half_vector,normal)),23.);
     let glazed=smoothstep(0.15,0.73,max(in.color.r,in.color.b));
     let base=(ambient+bounce+key+light_local+vec3(0.64,0.52,0.36)*player_light)*in.color;
     // Split cool skylight from the red-gold light wrapping up from the shops.
     // The thin rear silk, feather edges and porcelain keep a distinct outline.
     let ink_object=has(in,FABRIC|METAL|BARBS|GLAZE);
     let high=0.5+0.5*normal.y;
     let pearl=select(0.,1.,has(in,GLAZE));
     let glaze_color=mix(vec3(0.13,0.045,0.016),vec3(0.051,0.192,0.292),high);
     let sky_edge=mix(vec3(0.074,0.145,0.19),glaze_color,select(0.,1.,ink_object))
                 *rim*(0.54+facing)*(1.+0.48*select(0.,in.impression.w,player))*scene.origin.w;
     let stamp=pow(max(0.,dot(half_vector,normal)),88.);
     let enamel=vec3(0.58,0.83,1.)*stamp*(0.58*pearl+0.24*select(0.,1.,has(in,METAL)));
     c=base+sky_edge+((vec3(0.008,0.02,0.045)+0.22*glazed)*spec+enamel)*lit;
     {
         // Split the lamp side from the moon side on turning shoulders.
         let edge=select(vec3(0.034,0.08,0.17),vec3(0.12,0.38,0.58),player || guardian);
         c+=scene.studio.x*edge*rim*high*scene.origin.w + scene.studio.y*vec3(0.28,0.085,0.024)*warm*in.color;
         // Raking gold catches the turned bronze of the Ox, leaving its dark planes legible.
         if guardian && has(in,METAL) {
             let bronze=pow(max(0.,dot(normal,normalize(vec3(0.82,0.32,0.47)))),6.);
             c+=scene.studio.y*vec3(0.58,0.24,0.046)*bronze*(0.35+rim);
         }
         c+=vec3(0.13,0.27,0.36)*spec*pearl*lit;
     }
     // Colour the receiving surfaces before the contact and return
     // lights are added. World coordinates keep the mirror registered.
     if !player && !guardian {
         c*=vec3(1.)+scene.wash.rgb*(0.92-0.46*facing);
         if scene.wash.w>0. && has(in,FABRIC) {
             let wave=0.5+0.5*sin(dot(in.world,vec3(1.64,3.1,0.37))+scene.eye_time.w*scene.details.y*1.15);
             let bounce_light=vec3(0.036,0.37,0.43)*(0.18+0.82*wave*wave);
             c+=scene.studio.x*bounce_light*(0.24+rim)*(1.-smoothstep(0.,9.,in.world.y));
         } else if scene.wash.w<0. {
             let leaf=sin(dot(in.world,vec3(2.3,-1.7,1.2)));
             let lace=smoothstep(0.42,1.42,leaf+sin(dot(in.world,vec3(-1.1,2.5,3.7))));
             c+=scene.studio.y*vec3(0.78,0.52,0.16)*in.color*lace*lit*(0.4+high);
             c+=scene.studio.x*vec3(0.04,0.22,0.13)*rim*high*scene.origin.w;
         }
     }
     if ink_object {c=finish(in,c,normal,view);}
     c=mix(c,in.color,clamp(in.glow,0.,1.))+in.color*(1.2*max(in.glow-0.75,0.)+0.17*in.glow);
  }
  if scene.tint.w>0. {c+=scene.studio.w*1.32*contact_light(in,normal,view);}
  // A narrow wash runs along the folded edges and into the wet stones.
  // Its centre and radius stay in metres in both the eye and mirror pass.
  if (scene.foil.w>0. || scene.response.x>0.) && (player || has(in,WET)) {
      let relative=in.world-scene.actor.xyz-vec3(0.,scene.details.z*0.81,0.);
      let radius=length(relative);
      let h=abs(scene.foil.w-radius);
      let edge=1.-clamp(dot(view,normal),0.,1.);
      let band=1.-smoothstep(0.052,0.31,h);
      let lacquer=0.065+scene.origin.w*(0.13+0.82*edge*edge);
      let sleeve=band*lacquer+0.024*(1.-smoothstep(0.48,1.62,radius));
      let wet=(0.042+0.16*edge)*band*(1.-smoothstep(1.25,3.2,radius));
      let returning=vec3(0.07,0.95,0.81)*scene.response.x;
      let pool=1.-smoothstep(0.35,3.4,radius);
      let wash=select(0.19,0.08+0.6*edge*edge*scene.origin.w,player)*pool;
      c+=scene.studio.w*(1.5*scene.foil.rgb*select(wet,sleeve,player)
          +(returning+0.38*scene.foil.rgb)*wash);
  }
  if in.impression.z>0. {
      let slot=round(in.impression.z*255.)-32.;
      let grid=vec2(16.,6.);
      let cell=vec2(slot%16.,floor(slot/16.));
      let glyph=(cell+clamp(in.impression.xy,vec2(0.032),vec2(0.968)))/grid;
      let width=max(footprint.x,footprint.y);
      let ink=textureSampleLevel(letters,linear_filter,glyph,0.).r*(1.-smoothstep(0.067,0.19,width));
      let gilt=select(vec3(1.95,0.82,0.13),vec3(1.48,0.48,0.06),player);
      c+=gilt*ink;
  }
  // A low, uneven veil of lantern steam separates the next row of houses
  // from the play lane. Grounded world positions match in the wet mirror.
  let street=1.-smoothstep(2.,13.,abs(in.world.y-3.));
  let depths=smoothstep(12.,41.,dist)*(1.-smoothstep(67.,155.,dist));
  let cool=vec3(0.018,0.089,0.154);
  let spill=mix(cool,vec3(0.13,0.051,0.029),smoothstep(-8.,23.,in.world.x));
  let air=mist+scene.response.yzw;
  let haze=mix(air*0.48,air,clamp(0.16+in.world.y/31.,0.,1.));
  let layer=depths*street;
  if layer>0. && !guardian && !player {
      let drift=vec2(-0.024,0.016)*scene.eye_time.w*scene.details.y;
      let bank=noise(in.world.xz*0.082+in.world.y*0.16+drift);
      let amount=min(0.86,scene.studio.z*layer*(0.12+0.43*bank));
      c=mix(c,spill+0.35*scene.response.yzw,amount);
  }
  var color=mix(c,haze,min(0.98,fog*(0.65+0.35*scene.studio.z)));
  if scene.details.w>0.5 {
      // At the fitting, expose for the porcelain and catch the upper edges
      // of the starling's plumage against the warm paper windows.
      if player {
          let silk=1.-smoothstep(0.10,0.6,in.color.r);
          let edge=pow(1.-clamp(dot(view,normal),0.,1.),1.9)*scene.origin.w;
          let high=smoothstep(-0.36,0.75,normal.y);
          color+=mix(vec3(0.29,0.13,0.046),vec3(0.04,0.14,0.24),high)*edge;
          color+=vec3(0.007,0.024,0.047)*high*silk;
      }else{
          color*=vec3(0.43,0.50,0.59);
      }
  }
  return vec4(color*(1.-cut*0.28),in.material);
}
