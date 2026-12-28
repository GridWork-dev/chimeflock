//! The pause view makes the route legible without turning the five
//! optional moments into gates. Seals are kept across new nights.
use super::{DARK, GOLD, Hud, RED, SOFT, Session, WHITE, district};
use cf_gameplay::flight::{
    ceremony::Lesson,
    journey::{Journey, Place, Progress},
};
use glam::{Vec2, vec2};

fn destination(n: &Journey) -> (&'static str, &'static str) {
    let p = n.progress;
    if n.in_bow() {
        return ("Share the bow", "Resume to finish the dance together.");
    }
    if let Some(o) = &n.ox {
        return match o.lesson {
            Lesson::Charge => (
                "Answer the charge",
                "Call the flock back through the lit bell.",
            ),
            Lesson::Sweep => (
                "Cross the sweep",
                "Pass the far bell and ring it on the return.",
            ),
            Lesson::Final => (
                "One unbroken pass",
                "Answer both shoulders in the same dance.",
            ),
        };
    }
    match p.place {
        Place::Aviary if !p.fitted => (
            "Gather the stray",
            "Fly past the last bird, then recall the flock.",
        ),
        Place::Aviary if p.trusted && !p.finished && !p.mixed() => {
            ("Mix your flock", "Trade one group at the low perch.")
        }
        Place::Aviary if p.trusted && !p.finished => (
            "Two paths, one call",
            "Take a mixed flock past the hanging ribbons.",
        ),
        Place::Aviary if p.opened() && !p.trusted => (
            "Reach the gardens",
            "Take the small green arch to the east.",
        ),
        Place::Aviary if p.finished => (
            "The night is yours",
            "Try a new flock or invite the Ox back.",
        ),
        Place::Aviary => ("Leave the Aviary", "The gold arch leads to Lantern Street."),
        Place::Street if !p.through => (
            "Catch the moving gap",
            "Slip through the low tear in the parade float.",
        ),
        Place::Street if n.street.jade.is_some() => (
            "Enter the square",
            "Dive beneath the arch beyond the awning.",
        ),
        Place::Street if p.toy => (
            "Enter the square",
            "Climb right for jade or head for the arch.",
        ),
        Place::Street => (
            "Enter the square",
            "Low left for the toy, high right for the chimes.",
        ),
        Place::Square if p.finished => (
            "Join the procession",
            "Invite the Ox again or visit the gardens.",
        ),
        Place::Square => (
            "Follow the procession",
            "Walk through the north arch to the gardens.",
        ),
        Place::Garden if !p.trusted => {
            ("Earn the beetle's trust", "Keep pace along the outer bank.")
        }
        Place::Garden if p.finished => {
            ("Follow the river", "The north arch opens onto Silk Canal.")
        }
        Place::Garden => (
            "Bring the beetles home",
            "The north arch leads to Silk Canal.",
        ),
        Place::Opera => (
            "A seat for the moon",
            "Lower the stage moon for the sisters.",
        ),
        Place::Canal if !p.trusted && !p.upstream => {
            ("Reach the gardens", "Go south to the arch by the boat.")
        }
        Place::Canal if !p.trusted => (
            "Reach the gardens",
            "Follow the canal back through the bridge.",
        ),
        Place::Canal if p.upstream => (
            "Return to the Aviary",
            "Head north to the arch beside the lamps.",
        ),
        Place::Canal => (
            "Return to the Aviary",
            "Pass under or over the bridge. Go on to the arch.",
        ),
    }
}

fn stop(p: Progress) -> usize {
    match p.place {
        Place::Aviary if p.opened() && !p.finished => 5,
        Place::Aviary => 0,
        Place::Street => 1,
        Place::Square => 2,
        Place::Garden => 3,
        Place::Canal => 4,
        Place::Opera => 5,
    }
}

impl Hud {
    // This is an itinerary. Returning early or taking the east gate can
    // move the marker in either direction without earning a single stamp.
    fn route(&mut self, p: Progress, x: f32, y: f32) {
        let here = stop(p);
        let stops = [
            "Aviary",
            "Street",
            "Square",
            "Garden",
            "Canal",
            if p.finished { "Opera" } else { "Home" },
        ];
        let start = x + 19.;
        let gap = 60.;
        self.box_at(start, y - 0.5, gap * 5., 1., GOLD, 0.43);
        for (i, label) in stops.into_iter().enumerate() {
            let at = vec2(start + i as f32 * gap, y);
            let ink = if here == i { GOLD } else { SOFT };
            self.diamond(at, 9., DARK, 0.98);
            if i == here {
                self.diamond(at, 8., GOLD, 1.);
                self.diamond(at, 6., RED, 1.);
                self.diamond(at, 2.5, WHITE, 1.);
            } else {
                self.diamond(at, 4., ink, 0.9);
                self.diamond(at, 2.6, DARK, 1.);
            }
            let w = self.width(label, 13.5, false);
            self.text(label, at + vec2(-w * 0.5, 24.), 13.5, ink, false);
        }
    }

    // A mirrored cut in the lacquer. Each seal is drawn from a folded
    // silhouette, so its smallest details remain sharp at menu scale.
    fn seal(&mut self, at: Vec2, index: usize, earned: bool) {
        let edge = if earned { 0xff8560 } else { SOFT };
        let alpha = if earned { 1. } else { 0.58 };
        let ink = if earned { WHITE } else { SOFT };
        if earned {
            self.box_at(at.x - 15., at.y - 15., 30., 30., 0x942320, 0.95);
        }
        for side in [-1., 1.] {
            self.box_at(at.x - 15., at.y + side * 15. - 0.65, 30., 1.3, edge, alpha);
            self.box_at(at.x + side * 15. - 0.65, at.y - 15., 1.3, 30., edge, alpha);
            let mut fold = |a: (i8, i8), b: (i8, i8), c: (i8, i8)| {
                for (x, y) in [a, b, c] {
                    let v = self.vertex(
                        at + vec2(side * f32::from(x), f32::from(y)),
                        vec2(1., super::H as f32 - 2.),
                        ink,
                        alpha,
                    );
                    self.vertices.push(v);
                }
            };
            match index {
                0 => {
                    fold((0, -5), (12, -8), (4, 1));
                    fold((0, -8), (4, 2), (0, 5));
                    fold((0, 1), (3, 0), (6, 11));
                }
                1 => {
                    fold((0, -6), (7, -4), (0, 10));
                    fold((5, -3), (12, -10), (10, -2));
                    fold((5, -3), (10, -2), (4, 1));
                    fold((5, 0), (9, 5), (2, 5));
                }
                2 => {
                    fold((0, -10), (5, -5), (0, 1));
                    fold((7, -4), (12, 2), (7, 9));
                    fold((7, -4), (3, 2), (7, 9));
                }
                3 => {
                    fold((0, -11), (4, -3), (0, 6));
                    fold((3, 2), (9, -7), (7, 4));
                    fold((1, 6), (12, 0), (7, 7));
                    fold((0, 7), (9, 7), (0, 10));
                }
                _ => {
                    fold((5, -10), (9, 1), (1, 1));
                    fold((2, -4), (8, -5), (8, 1));
                    fold((5, -3), (11, 5), (0, 5));
                    fold((4, 7), (7, 7), (5, 10));
                }
            }
        }
    }
    pub(super) fn journal(&mut self, s: &Session, n: &Journey) {
        let mid = self.size.y * 0.5;
        let end = self.size.x;
        let x = end - 393.;
        // Fade out towards the centre. The two banks frame the frozen view.
        self.wash(
            vec2((x - 155.).max(478.), 0.),
            vec2(x - 18., self.size.y),
            [0., 0.92, 0.92, 0.],
        );
        self.wash(vec2(x - 18., 0.), self.size, [0.92, 0.96, 0.96, 0.92]);
        let (goal, how) = if n.progress.finished
            || n.progress.outing.pin != cf_gameplay::flight::journey::Lead::Story
        {
            let d = crate::flight::guidance::objective(s, n, s.game.pose);
            (d.action, d.sub)
        } else {
            destination(n)
        };
        self.title(
            goal,
            &district(n.progress.place).to_ascii_uppercase(),
            x,
            mid - 268.,
        );
        self.run_in(how, vec2(x, mid - 203.), 344., 15.5, SOFT, false);
        self.route(n.progress, x, mid - 172.);
        let r = s.records;
        let stamps = [
            (
                r.kite,
                "Paper swallow",
                "Aviary   /   Climb through the kite",
            ),
            (
                r.toy,
                "Lost ox",
                "Lantern Street   /   Recall through the toy",
            ),
            (r.parade, "Three steps", "Square   /   Walk beside the Ox"),
            (
                r.lotus,
                "Lotus lights",
                "Silk Canal   /   Recall through the flower",
            ),
            (r.encore, "High sweep", "Square   /   Finish a second dance"),
        ];
        self.text(
            "F E S T I V A L    F A V O R S",
            vec2(x, mid - 105.),
            14.,
            GOLD,
            false,
        );
        let done = stamps.iter().filter(|s| s.0).count();
        self.right(
            &format!("{done}   /   {}", stamps.len()),
            x + 340.,
            mid - 105.,
            15.,
            GOLD,
        );
        for (i, (earned, name, line)) in stamps.into_iter().enumerate() {
            let y = mid - 55. + i as f32 * 64.;
            self.seal(vec2(x + 17., y), i, earned);
            self.text(
                name,
                vec2(x + 53., y - 2.),
                19.5,
                if earned { GOLD } else { WHITE },
                true,
            );
            self.text(line, vec2(x + 53., y + 19.), 14., SOFT, false);
        }
        self.text(
            "Optional stamps carry across nights.",
            vec2(x, mid + 276.),
            14.,
            SOFT,
            false,
        );
    }
}
