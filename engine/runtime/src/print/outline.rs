//! Rasterize system outlines in memory. Coordinates are in pixel units.
use ab_glyph_rasterizer::{Point, Rasterizer, point};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

pub fn raster(
    font: &Face<'_>,
    id: GlyphId,
    size: [usize; 2],
    offset: [f32; 2],
    scale: f32,
    mut write: impl FnMut(usize, usize, u8),
) {
    let mut pen = Pen {
        origin: point(offset[0], offset[1]),
        raster: Rasterizer::new(size[0], size[1]),
        scale,
        first: point(0., 0.),
        last: point(0., 0.),
    };
    font.outline_glyph(id, &mut pen);
    pen.raster
        .for_each_pixel_2d(|x, y, a| write(x as usize, y as usize, (a.clamp(0., 1.) * 255.) as u8));
}
struct Pen {
    origin: Point,
    raster: Rasterizer,
    scale: f32,
    first: Point,
    last: Point,
}
impl Pen {
    fn at(&self, x: f32, y: f32) -> Point {
        point(
            self.origin.x + x * self.scale,
            self.origin.y - y * self.scale,
        )
    }
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.first = self.at(x, y);
        self.last = self.first;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.at(x, y);
        self.raster.draw_line(self.last, p);
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p = self.at(x, y);
        self.raster.draw_quad(self.last, self.at(x1, y1), p);
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p = self.at(x, y);
        self.raster
            .draw_cubic(self.last, self.at(x1, y1), self.at(x2, y2), p);
        self.last = p;
    }
    fn close(&mut self) {
        self.raster.draw_line(self.last, self.first);
        self.last = self.first;
    }
}
