@group(0) @binding(0) var page: texture_2d<f32>;
@group(0) @binding(1) var filter_glyph: sampler;

struct Stamp {
    @builtin(position) point: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) half_size: vec2<f32>,
    @location(3) @interpolate(flat) edge: vec4<f32>,
};

@vertex fn ink(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>, @location(3) edge: vec4<u32>) -> Stamp {
    // A panel's four corners all carry the same absolute offset from
    // its centre. Keep that size flat while the signed position varies.
    let line = vec3<f32>(edge.rgb) / 255.;
    return Stamp(vec4(p, 0., 1.), uv, vec4(color.rgb * color.rgb, color.a),
        abs(uv) - 2., vec4(line * line, (f32(edge.a) - 1.) / 16.));
}

// At small sizes, thin stems can fall between two atlas samples.
// Integrate the glyph footprint while leaving filled polygons solid.
fn coverage(uv: vec2<f32>, step_uv: vec2<f32>) -> f32 {
    let footprint = step_uv.x * f32(textureDimensions(page).x);
    if footprint < 0.001 { return 1.; }
    if footprint < 1.35 {
        let a = textureSampleLevel(page, filter_glyph, uv, 0.).r;
        let band = clamp(0.55 * footprint, 0.28, 0.50);
        return smoothstep(0.5 - band, 0.5 + band, a);
    }
    // At the 1x minimum, a single display pixel can cover six atlas
    // samples. Include the centre so narrow stems don't blink out.
    if footprint > 4. {
        var sum = 0.;
        for (var i = -1; i <= 1; i++) {
            for (var j = -1; j <= 1; j++) {
                let at = uv + step_uv * vec2(f32(i), f32(j)) / 3.;
                sum += textureSampleLevel(page, filter_glyph, at, 0.).r;
            }
        }
        return min(1., sum * 0.13);
    }
    let d = step_uv * 0.235;
    let turn = vec2(d.x, -d.y);
    let a = textureSampleLevel(page, filter_glyph, uv + d, 0.).r
          + textureSampleLevel(page, filter_glyph, uv - d, 0.).r
          + textureSampleLevel(page, filter_glyph, uv + turn, 0.).r
          + textureSampleLevel(page, filter_glyph, uv - turn, 0.).r;
    return min(1., a * 0.267);
}

@fragment fn letter(p: Stamp) -> @location(0) vec4<f32> {
    let dx = dpdx(p.uv);
    let dy = dpdy(p.uv);
    if p.edge.a < 0. {
        return vec4(p.color.rgb, p.color.a * coverage(p.uv, abs(dx) + abs(dy)));
    }
    let r = min(8., min(p.half_size.x, p.half_size.y) * 0.44);
    let q = abs(p.uv) - p.half_size + r;
    let distance = length(max(q, vec2(0.))) + min(max(q.x, q.y), 0.) - r;
    // A chevron rotates the pixel basis. Its stroke needs the same
    // one-pixel transition as a horizontal rule at every angle.
    let px = max(0.001, max(length(dx), length(dy)));
    let cover = clamp(0.5 - distance / px, 0., 1.);
    let line = select(0., max(px, p.edge.a), p.edge.a > 0.);
    let border = select(0., clamp(0.5 + (distance + line) / px, 0., 1.), line > 0.);
    return vec4(mix(p.color.rgb, p.edge.rgb, border), p.color.a * cover);
}
