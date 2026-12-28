//! Guidance follows the nearest playable action. Every call, step and
//! invitation remains readable with the speakers muted.
use super::{
    DARK, GOLD, Hud, RED, SOFT, Session, View, WHITE, district,
    paper::{CORAL, JADE},
};
use crate::flight::guidance::{
    outing::{CARD, pacing},
    prompt::brief,
};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    DT, FLOAT_DEPTH, FLOAT_HEIGHT, FLOAT_LINTEL, FLOAT_OPENING, FLOAT_WIDTH, HZ, Kind, Pose, Solid,
    ceremony::{Lesson, Phase},
    journey::{
        CarpPhase, Journey, Place, finale,
        opera::{Act, Beat, RACE_TICKS, reprise::Pull},
    },
};
use glam::{Vec2, Vec3, vec2, vec3};

#[cfg(test)]
mod tests;

// The camera collides with a solid cart. The eye can see between the wheels,
// over the screens and through the opening. Test the timber and paper from
// pageant/cart.rs only, without a camera radius or unrelated court solids.
fn behind_float(eye: Vec3, bell: Vec3, cart: Vec3) -> bool {
    let eye = eye - cart;
    let bell = bell - cart;
    let length = eye.distance(bell);
    let covered = |x0, x1, low, high, depth: f32| {
        let panel = Solid {
            kind: Kind::Pier,
            min: vec3(x0, low, -depth),
            max: vec3(x1, high, depth),
        };
        let hit = panel.clearance(eye, bell, 0.) * length;
        hit > 0.055 && hit < length - 0.055
    };
    let outer = FLOAT_WIDTH / 2.;
    let inner = FLOAT_OPENING / 2.;
    let depth = FLOAT_DEPTH / 2.;
    // Full lintel and the higher central ridge of the sloping roof.
    covered(-outer, outer, FLOAT_LINTEL, FLOAT_LINTEL + 0.23, depth)
        || covered(-outer, outer, FLOAT_LINTEL, FLOAT_HEIGHT - 0.105, 0.)
        || [(-outer, -inner), (inner, outer)]
            .into_iter()
            .any(|(a, b)| {
                covered(a, b, 0.645, 3.24, depth - 0.02)
                    || covered(a, a + 0.24, 3.24, FLOAT_LINTEL, depth - 0.02)
                    || covered(b - 0.24, b, 3.24, FLOAT_LINTEL, depth - 0.02)
            })
}

/// The square is bowing and the card has the foot of the screen.
pub(super) fn closing(n: &Journey) -> bool {
    n.finale.is_some_and(|f| f.act == finale::Act::Close)
}

/// How much of the closing card shows. It lets the last wings land first
/// and has gone before the act ends and the objective returns.
fn card(age: f32) -> f32 {
    let ramp = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    ramp((age - 0.6) / 0.9) * (1. - ramp((age - (finale::CLOSE - 2.)) / 1.2))
}

impl Hud {
    /// The foot of the screen after a ceremony: a serif line over a
    /// spaced gold one, on a wash that leaves the Saint clear.
    fn epilogue(&mut self, title: &str, place: &str, alpha: f32) {
        if alpha <= 0. {
            return;
        }
        let h = self.size.y;
        let start = self.vertices.len();
        self.wash(vec2(0., h - 180.), self.size, [0., 0., 0.86, 0.86]);
        self.centered(title, h - 65., 36., WHITE, true);
        self.centered(place, h - 31., 14., GOLD, false);
        if alpha < 1. {
            for v in &mut self.vertices[start..] {
                v.rgba[3] = (f32::from(v.rgba[3]) * alpha) as u8;
            }
        }
    }

    pub(super) fn crest(&mut self, x: f32, y: f32) {
        let at = vec2(x + 14., y - 4.);
        // Two leaves of ivory, gilt brow and the same red knot as the mask.
        for side in [-1.0_f32, 1.] {
            let p = |x, y| at + vec2(x * side, y);
            self.fold(
                [p(0., -4.), p(16., -14.), p(10., 4.), p(0., 14.)],
                [GOLD, WHITE],
                1.,
            );
            self.fold(
                [p(1., 1.), p(11., -5.), p(7., 2.), p(4., 4.)],
                [DARK; 2],
                1.,
            );
            self.fold([p(1., 6.), p(6., 5.), p(1., 10.), p(0., 8.)], [RED; 2], 1.);
        }
        self.diamond(at - Vec2::Y * 6., 5., RED, 1.);
        self.diamond(at - Vec2::Y * 6., 2., WHITE, 1.);
    }
    // The float can cover the leading shoulder at the start of a pass.
    // Keep a small suspended bell on its actual sight line while hidden.
    fn hidden_bell(&mut self, s: &Session, pos: Vec2) {
        let over_notice = pos.y + 5. > self.notice_y(s) - 20.
            && s.notice().is_some_and(|text| {
                (pos.x - self.size.x * 0.5).abs() < self.width(text, 18., false) * 0.5 + 40.
            });
        if pos.y < 178. || pos.y > self.size.y - 75. || over_notice {
            return;
        }
        let at = pos - vec2(0., 33.);
        self.box_at(at.x - 1.6, at.y + 9., 3.2, 24., DARK, 0.93);
        self.box_at(at.x - 0.8, at.y + 9., 1.6, 24., GOLD, 0.98);
        self.diamond(pos, 4.3, DARK, 1.);
        self.diamond(pos, 2.9, WHITE, 1.);
        self.diamond(at, 17., DARK, 0.94);
        self.diamond(at, 15., GOLD, 1.);
        self.diamond(at, 13., DARK, 1.);
        for (h, span) in [
            (-6., 1.),
            (-4., 3.),
            (-2., 4.),
            (0., 4.),
            (2., 5.),
            (5., 1.6),
        ] {
            self.box_at(at.x - span, at.y + h, 2. * span, 2., GOLD, 1.);
        }
    }

    fn destination(&mut self, s: &Session, n: &Journey, p: Pose, v: View, to: Vec3, timed: bool) {
        let Some(o) = &n.ox else {
            if matches!(n.hall.act, Act::Race { gates: 3, .. }) {
                // The pennant itself changes with Drop. Avoid a second,
                // gold diamond directly below the jade cue.
                if !v
                    .project(crate::flight::opera::finish_lamp())
                    .is_some_and(|uv| uv.min_element() > 0.07 && uv.max_element() < 0.93)
                {
                    self.bearing(v, p, to);
                }
            } else if s.flight_opening(to) {
                self.opening(s, v, p, to);
            } else {
                self.guide(v, p, to, true);
            }
            return;
        };
        let run_up = o.run_up(p).is_some();
        // The bell can ring before the mask crosses. Sending the player
        // back to it at that instant would undo the rest of their pass.
        if o.active() && o.answered {
            return;
        }
        // Match the moving bronze and the cart drawn in districts.rs.
        // Run-ups and the forecast at the pivot remain separate goals.
        let lag = (s.game.pose.time - p.time).clamp(0., DT);
        let sample = o.sampled(1. - lag / DT);
        let bell = o.active() && !run_up;
        let to = if bell { sample.target() } else { to };
        if let Some(uv) = v
            .project(to)
            .filter(|q| q.min_element() > 0.065 && q.max_element() < 0.935)
        {
            if bell && behind_float(v.eye, to, sample.float()) {
                self.hidden_bell(s, uv * self.size);
            } else if run_up {
                self.guide(v, p, to, true);
            }
        } else if !timed || (o.loose <= 0. && !o.release_now()) {
            // Just past the bell, the downward arrow can cover Strike
            // or Recall. Each works without turning back. A wind-up still
            // needs the direction of the upcoming sweep.
            self.bearing(v, p, to);
        }
    }
    pub(super) fn bearing(&mut self, v: View, p: Pose, to: Vec3) {
        let dir = super::toward_chime(v, p, to);
        let wing = dir.perp();
        let pin = self.bearing_position(dir);
        let central = vec2(1., super::H as f32 - 2.);
        for (stretch, color) in [(1.29, DARK), (1., GOLD)] {
            for side in [-1., 1.] {
                let ink = |d| self.vertex(pin + d * stretch, central, color, 0.96);
                self.vertices.extend_from_slice(&[
                    ink(dir * 19.),
                    ink(wing * side * 13. - dir * 9.),
                    ink(dir * 0.3),
                ]);
            }
        }
        self.diamond(pin - dir * 8., 4.6, DARK, 1.);
        self.diamond(pin - dir * 8., 3.4, WHITE, 1.);
    }
    fn marks(&mut self, s: &Session, n: &Journey, p: Pose, captured: bool) {
        let x = self.size.x - 38.;
        let state = n.progress;
        // Once a swap is queued, the mark belongs to that group until
        // everyone returns, even if the player has moved off the perch.
        let selected = n
            .pending_group()
            .or_else(|| n.at_perch(p).then_some(n.group));
        let clock = if state.place == Place::Opera {
            match n.hall.act {
                Act::Race { gates, ticks } => Some(format!(
                    "{} / 3 fans     {:.2} s left",
                    gates,
                    f32::from(RACE_TICKS - ticks) / HZ
                )),
                Act::Ready => Some(format!(
                    "Rain gallery    {:.2} s",
                    f32::from(RACE_TICKS) / HZ
                )),
                Act::Idle if let Some(Beat::Landed(ticks)) = n.hall.last_result(n.age) => {
                    Some(format!(
                        "{:.2} s     Best {:.2} s",
                        f32::from(ticks) / HZ,
                        f32::from(state.outing.rain_best) / HZ
                    ))
                }
                _ => None,
            }
        } else {
            None
        };
        let keeper = n.hall.keeper;
        let stitch = match n.hall.act {
            Act::Challenge => Some("1 / 3    Rematch"),
            Act::Cast => Some("1 / 3    Cast"),
            Act::Braced if n.hall.stitch_ready => Some("3 / 3    Recall"),
            Act::Braced if keeper.aligned => Some("3 / 3    Wait"),
            Act::Braced if keeper.phase() == Pull::Catch => Some("1 / 3    Caught"),
            Act::Braced => Some("2 / 3    Turn"),
            Act::Reel => Some("3 / 3    Stitch"),
            Act::Idle if n.hall.last_result(n.age) == Some(Beat::Mended) => Some("Seam mended"),
            _ => None,
        };
        let caption = if let Some(clock) = clock.as_deref().or(stitch) {
            clock
        } else if n.ox.as_ref().is_some_and(|o| o.double_turn) {
            "Bell Ox encore"
        } else if let Some(test) = &s.comparison {
            match test.style {
                crate::flight::comparison::Style::Carry => "1    Carry",
                crate::flight::comparison::Style::Launch => "2    Launch",
                crate::flight::comparison::Style::Wingbeat => "3    Wingbeat",
            }
        } else if let Some(o) = &n.ox {
            match (o.rematch(), o.lesson) {
                (false, Lesson::Charge) => "1 / 3    Charge",
                (false, Lesson::Sweep) => "2 / 3    Sweep",
                (false, Lesson::Final) => "3 / 3    One pass",
                (true, Lesson::Charge) => "1 / 3    Rematch",
                (true, Lesson::Sweep) => "2 / 3    High sweep",
                (true, Lesson::Final) => "3 / 3    Final pass",
            }
        } else if let Some(slot) = selected {
            ["First group", "Second group", "Third group"][slot]
        } else if let Some(act) = n.hall.act.lead() {
            crate::flight::folio::title(state, act)
        } else if let Some(pin) = crate::flight::folio::tracked_quest(state)
            && (state.finished || pin != cf_gameplay::flight::journey::Lead::Story)
        {
            crate::flight::folio::title(state, pin)
        } else if state.mixed() {
            "Mixed colony"
        } else if state.groups[0] == Species::Beetle {
            "Porcelain beetles"
        } else if state.groups[0] == Species::Spider {
            "Silk spiders"
        } else {
            "Starlings"
        };
        let masked = n.ox.is_some() || state.place == Place::Canal || n.mask < 3;
        let entry = (!masked
            && s.options.guidance.words()
            && s.idle > 2.5
            && s.game.grounded()
            && !s.gesture.charging())
        .then_some(if s.pad {
            "D-pad up   Journal    /    Start   Menu"
        } else if captured {
            "Enter   Journal    /    Esc   Menu"
        } else {
            "Click to look   /   Enter   Journal"
        });
        let status = if let Some(note) = s.save_note {
            Some((note, GOLD))
        } else if let Some(slot) = n.pending_group() {
            Some((
                match state.cycle(state.groups[slot], 1) {
                    Species::Starling => "Starlings on return",
                    Species::Beetle => "Beetles on return",
                    Species::Spider => "Silk spiders on return",
                },
                JADE,
            ))
        } else if s.saved > 0. && n.age > 0.45 {
            Some(("Checkpoint saved", JADE))
        } else if s.audio_available && s.options.muted && s.notice() != Some("Sound off") {
            Some(("Sound off", SOFT))
        } else {
            None
        };
        let second = masked || entry.is_some();
        let width = (self.width(caption, 16., false) + 88.)
            .max(self.width(entry.unwrap_or(""), 14., false))
            .max(self.width(status.map_or("", |(t, _)| t), 14., false));
        let moving = n.hall.act == Act::Braced && keeper.rematch && keeper.aligned;
        let stitched = n.hall.seam_lit() || n.hall.last_result(n.age) == Some(Beat::Mended);
        let bottom = 56. + 29. * (u8::from(second) + u8::from(status.is_some())) as f32;
        self.status_field(width, bottom + if moving { 17. } else { 0. });
        if moving {
            // The hems approach each other as the gap shrinks. On the
            // open beat a jade thread shortens towards the same knot.
            let center = vec2(x - width * 0.5, bottom + 0.5);
            let half = width * 0.47;
            let gap = keeper.displacement().abs();
            let dye = if stitched { JADE } else { GOLD };
            for side in [-1., 1.] {
                let ray = Vec2::X * (half * side);
                self.stroke(center, center + ray, 2., 0x4a5360);
                let a = if stitched { 0. } else { gap * 0.86 };
                let b = if stitched { keeper.window() } else { 1. };
                self.stroke(center + ray * a, center + ray * b, 3.5, dye);
                self.diamond(center + ray * if stitched { b } else { a }, 3.6, dye, 1.);
            }
            self.diamond(center, 6., DARK, 1.);
            self.diamond(center, if stitched { 4.8 } else { 3. }, WHITE, 1.);
        }
        self.right(
            caption,
            x - 88.,
            42.,
            16.,
            if stitched { JADE } else { WHITE },
        );
        for i in 0..3 {
            let pos = vec2(x - (2 - i) as f32 * 27., 36.);
            self.group_stamp(pos, state.groups[i], p.home[i]);
            if selected == Some(i) {
                self.diamond(pos - Vec2::Y * 16., 5.4, WHITE, 1.);
                self.diamond(pos - Vec2::Y * 16., 3., RED, 1.);
            }
        }
        if masked {
            let label = if state.finished && n.ox.as_ref().is_some_and(|ox| ox.mends()) {
                if n.mended() {
                    "Mend spent"
                } else {
                    "Mend ready"
                }
            } else {
                "Mask"
            };
            self.right(label, x - 89., 71., 14., SOFT);
            for i in 0..3 {
                let a = vec2(x - f32::from(2 - i) * 27., 66.);
                self.diamond(a, 6., if i < n.mask { WHITE } else { RED }, 1.);
                if i >= n.mask {
                    self.diamond(a, 4.7, DARK, 1.);
                } else if let Some((slot, age)) = n.repair()
                    && i == slot
                {
                    self.mend(a, age, s.options.steady);
                }
            }
        } else if let Some(hint) = entry {
            self.right(hint, x, 71., 14., WHITE);
        }
        if let Some((message, ink)) = status {
            self.right(message, x, if second { 100. } else { 71. }, 14., ink);
        }
    }
    pub(super) fn journey(&mut self, s: &Session, n: &Journey, p: Pose, v: View, captured: bool) {
        let w = self.size.x;
        if let Some(f) = n.finale.filter(|_| closing(n)) {
            // The player keeps control and the act ends by itself.
            self.epilogue(CARD, "T H E   S E C O N D   O U T I N G", card(f.age));
            return;
        }
        if n.in_bow() || n.ending > 1.5 {
            let ending = if let Some(o) = n.ox.as_ref().filter(|o| o.double_turn && n.in_bow()) {
                if o.low_stop {
                    "Under the shoulder"
                } else {
                    "Through the high bell"
                }
            } else if n.in_bow() {
                "Two bells, one voice"
            } else {
                "All here"
            };
            let second = if n.in_bow() {
                "F E S T I V A L   S Q U A R E"
            } else {
                "T H E   F I R S T   N I G H T"
            };
            self.epilogue(ending, second, 1.);
            return;
        }
        // The mask must be inside the frame for its binding to move there.
        let mask = v
            .project(p.center())
            .filter(|q| q.min_element() >= 0. && q.max_element() <= 1.);
        let brief = brief(s, n, p, captured, mask.is_some());
        let d = &brief.plan.direction;
        let mut line = if s.comparison.as_ref().is_some_and(|t| t.double_turn) {
            "PRACTICE    /    DOUBLE TURN".to_owned()
        } else if s.comparison.is_some() {
            "COMPARE FLIGHT    /    BELL OX".to_owned()
        } else {
            district(n.progress.place).to_ascii_uppercase()
        };
        if let Some(o) = &n.ox
            && matches!(o.phase, Phase::Pivot | Phase::Sweep)
        {
            line.push_str(if o.interrupted {
                "    /    INSIDE TURN"
            } else {
                "    /    WIDE TURN"
            });
        }
        let help_width = (w * 0.56).min(502.);
        let width = self
            .width(d.action, 27., true)
            .max(29. + self.width(&line, 13., false));
        let has_meter =
            n.ox.as_ref()
                .is_some_and(|o| (o.active() && !o.answered) || o.phase == Phase::Pivot)
                || (n.ox.is_none() && pacing(n, p) && !n.invitation(p))
                || (n.progress.place == Place::Garden && !n.progress.trusted)
                || (n.progress.place == Place::Canal && n.carp.phase() == CarpPhase::Follow);
        // Keep the district and the current objective. During familiar travel
        // the extra line and the control strip fade together.
        let strength = if has_meter { 1. } else { s.fade(p).words };
        let explain = s.options.guidance.words() && strength > 0.;
        // A quiet decision leaves its sub-line empty.
        let line_two = explain && !d.sub.is_empty();
        let width = if line_two {
            width.max(self.width(d.sub, 16., false).min(help_width))
        } else {
            width
        };
        self.objective_field(
            if has_meter { width.max(200.) } else { width },
            // Keep the field steady so the meter does not jump.
            match (explain, has_meter) {
                (true, true) => 139.,
                (true, false) => 118.,
                (false, true) => 108.,
                (false, false) => 90.,
            },
        );
        self.title(d.action, &line, 36., 39.);
        self.marks(s, n, p, captured);
        if let Some(o) = &n.ox {
            self.exchange(s, o, p, v);
        }
        let timed = brief.timing.is_some();
        if let (Some(t), Some(uv)) = (&brief.timing, mask) {
            let ink = if t.strike { CORAL } else { JADE };
            self.timing_word(uv * self.size, &t.key, t.word, ink);
        }
        if explain {
            let start = self.vertices.len();
            if line_two {
                self.run_in(d.sub, vec2(37., 103.), help_width, 16., SOFT, false);
            }
            self.hints(&brief.hints.pairs());
            if strength < 1. {
                for v in &mut self.vertices[start..] {
                    v.rgba[3] = (f32::from(v.rgba[3]) * strength) as u8;
                }
            }
        }
        if n.hurt > 0. {
            self.chip(n.hurt, n.mask, s.options.steady);
        }
        if n.ox.is_none() && pacing(n, p) && !n.invitation(p) {
            let y = if s.options.guidance.words() {
                122.
            } else {
                94.
            };
            for i in 0..3u8 {
                let q = vec2(43. + f32::from(i) * 23., y);
                self.diamond(q, 6., GOLD, 1.);
                if i >= n.favors.steps {
                    self.diamond(q, 4.6, DARK, 1.);
                }
            }
        }
        if n.progress.place == Place::Garden && !n.progress.trusted {
            let y = if s.options.guidance.words() {
                119.
            } else {
                91.
            };
            for i in 0..12 {
                let pos = vec2(39. + f32::from(i) * 14. + f32::from(i / 4) * 8., y);
                self.diamond(
                    pos,
                    if i < n.trust.beats { 4. } else { 2.5 },
                    if i < n.trust.beats { JADE } else { SOFT },
                    0.98,
                );
            }
        }
        if n.progress.place == Place::Canal && n.carp.phase() == CarpPhase::Follow {
            let y = if s.options.guidance.words() {
                123.
            } else {
                94.
            };
            for gate in 0..2 {
                let at = vec2(42. + 20. * gate as f32, y);
                self.diamond(at, 6., JADE, 0.98);
                if gate >= n.carp.passed() {
                    self.diamond(at, 4.6, DARK, 1.);
                }
            }
        }
        if s.options.guidance.marks()
            && let Some(to) = brief.plan.goal.at
        {
            self.destination(s, n, p, v, to, timed);
        }
        self.notice(s);
    }
}
