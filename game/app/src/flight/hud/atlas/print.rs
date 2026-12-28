//! A single HUD stream. Slopes and water use the same ink as the type.
//! A landmark uses a uniform local scale even on a very wide page.
use super::{DARK, GOLD, Hud, WHITE};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

pub(in crate::flight::hud) struct Print<'a> {
    pub hud: &'a mut Hud,
    pub origin: Vec2,
    pub unit: f32,
}

impl Print<'_> {
    pub fn inset(&mut self, at: Vec2, unit: f32) -> Print<'_> {
        Print {
            hud: self.hud,
            origin: self.origin + self.unit * at,
            unit: self.unit * unit,
        }
    }

    pub fn rect(&mut self, p: Vec2, size: Vec2, ink: u32, alpha: f32) {
        let corner = self.origin + p * self.unit;
        self.hud.box_at(
            corner.x,
            corner.y,
            size.x * self.unit,
            size.y * self.unit,
            ink,
            alpha,
        );
    }

    pub fn gem(&mut self, at: Vec2, r: f32, ink: u32, alpha: f32) {
        self.hud
            .diamond(self.origin + at * self.unit, r * self.unit, ink, alpha);
    }

    pub fn slab(&mut self, p: [Vec2; 4], ink: u32, alpha: f32) {
        self.hud
            .fold(p.map(|v| self.origin + v * self.unit), [ink; 2], alpha);
    }

    pub fn facet(&mut self, p: [Vec2; 3], ink: [u32; 3], alpha: [f32; 3]) {
        let uv = vec2(1., super::super::H as f32 - 2.);
        let triangle = [0, 1, 2].map(|i| {
            self.hud
                .vertex(self.origin + p[i] * self.unit, uv, ink[i], alpha[i])
        });
        self.hud.vertices.extend_from_slice(&triangle);
    }

    pub fn triangle(&mut self, p: [Vec2; 3], ink: u32, alpha: f32) {
        self.facet(p, [ink; 3], [alpha; 3]);
    }

    pub fn fade(&mut self, p: [Vec2; 4], ink: [u32; 4], alpha: [f32; 4]) {
        for i in [[0, 1, 2], [0, 2, 3]] {
            self.facet(i.map(|j| p[j]), i.map(|j| ink[j]), i.map(|j| alpha[j]));
        }
    }

    pub fn stroke(&mut self, path: &[Vec2], width: f32, ink: u32, alpha: f32) {
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let n = (b - a).normalize_or_zero().perp() * width * 0.5;
            self.slab([a - n, b - n, b + n, a + n], ink, alpha);
        }
    }

    // The centre and edge have separate coverage so the same fan can
    // print a solid sun, a pinprick of fire or a soft pool of reflected light.
    pub fn ellipse(&mut self, at: Vec2, r: Vec2, ink: u32, opacity: [f32; 2], steps: usize) {
        let stride = Vec2::from_angle(TAU / steps as f32);
        let mut last = Vec2::X;
        for _ in 0..steps {
            let next = last.rotate(stride);
            self.facet(
                [at, at + r * last, at + r * next],
                [ink; 3],
                [opacity[0], opacity[1], opacity[1]],
            );
            last = next;
        }
    }

    pub fn glow(&mut self, at: Vec2, r: Vec2, ink: u32, alpha: f32) {
        self.ellipse(at, r, ink, [alpha, 0.], 12);
    }

    pub fn bird(&mut self, at: Vec2, span: f32, angle: f32, ink: u32) {
        let wing = Vec2::from_angle(angle) * span;
        let point = |x, y| at + wing.rotate(vec2(x, y));
        for side in [-1., 1.] {
            self.slab(
                [
                    at,
                    point(side * 0.36, -0.44),
                    point(side, -0.5),
                    point(side * 0.44, -0.22),
                ],
                ink,
                1.,
            );
            self.triangle([at, point(side * 0.4, -0.25), point(0., 0.26)], ink, 1.);
        }
    }

    pub fn lantern(&mut self, at: Vec2, r: f32) {
        self.glow(at, Vec2::splat(r * 3.2), 0xff6a1a, 0.22);
        self.rect(at - vec2(0.42, 1.43) * r, vec2(0.84, 2.86) * r, DARK, 1.);
        self.ellipse(at, vec2(1., 1.18) * r, 0xf76a29, [1.; 2], 8);
        self.ellipse(at, vec2(0.61, 1.04) * r, GOLD, [1.; 2], 8);
        self.rect(at - vec2(0.16, 0.94) * r, vec2(0.32, 1.88) * r, WHITE, 0.92);
        self.rect(at + vec2(-0.12, 1.42) * r, vec2(0.24, 0.81) * r, GOLD, 0.83);
    }
}
