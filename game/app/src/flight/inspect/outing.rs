//! The authored orbit pivots stay with each action and never feed the pilot.
use super::{Inspection, Subject, View, story::ASPECT};
use cf_gameplay::flight::{
    DT, Pose,
    ceremony::{Lesson, Phase},
    journey::{
        Hall, Journey,
        finale::{self, STAGE},
        lesson,
        opera::{Act, Beat, reprise},
        rehearsal::outing::OutingReel,
    },
};
use glam::{Vec3, vec3};

pub(super) fn reel(subject: Subject) -> Option<OutingReel> {
    Some(match subject {
        Subject::RiverBend => OutingReel::RiverBend,
        Subject::AwningWeaver => OutingReel::AwningWeaver,
        Subject::Opera => OutingReel::Opera,
        Subject::MoonRopes => OutingReel::MoonRopes,
        Subject::Mend => OutingReel::Mend,
        Subject::RainGallery => OutingReel::RainGallery,
        Subject::SilkSpider => OutingReel::SilkSpider,
        Subject::MovingSeam => OutingReel::MovingSeam,
        Subject::Encore => OutingReel::Encore,
        Subject::LastDance => OutingReel::LastDance,
        _ => return None,
    })
}

impl Inspection {
    // The game HUD is hidden in the viewer. Read the mask from the nested
    // performance so the caption works mid-scrub and with sound off.
    pub fn caption(&self) -> &'static str {
        if self.subject == Subject::BellPractice {
            // The take changes on its first simulated step. The preceding
            // frame is still the previous take, even on a direct seek.
            return match self.tick.saturating_sub(1) / super::BELL_TAKE {
                0 => "Take 1 / 3    Interrupt the charge.",
                1 => "Take 2 / 3    Jump the wave.",
                _ => "Take 3 / 3    Rescue the bell.",
            };
        }
        if self.subject == Subject::Bats {
            return crate::flight::capture::bats::caption(self.tick.saturating_sub(1));
        }
        if self.subject == Subject::Rival {
            return self
                .replay()
                .and_then(crate::flight::rival::caption)
                .unwrap_or(self.subject.blurb());
        }
        if matches!(
            self.subject,
            Subject::RainGallery | Subject::SilkSpider | Subject::MovingSeam | Subject::Encore
        ) && let Some(n) = self.replay().and_then(|s| s.night.as_ref())
        {
            return match n.hall.act {
                Act::Ready => "Launch from the fan to start the race.",
                Act::Race { gates: 0, .. } => "Fly through the wave fan.",
                Act::Race { gates: 1, .. } => "Climb to the crane fan.",
                Act::Race { gates: 2, .. } => "Bank left and dive through the pearl fan.",
                Act::Race { .. } => match n.hall.landing {
                    reprise::Landing::Approach => "Glide over the west carpet.",
                    reprise::Landing::Drop => "The edge turns jade. Drop now.",
                    reprise::Landing::Falling => "Touch down on the west carpet.",
                },
                Act::Challenge => "Face the pearl, then send a scout to start the rematch.",
                Act::Cast => "The scout flies ahead to the pearl.",
                Act::Braced if n.hall.keeper.phase() == reprise::Pull::Catch => {
                    "The keeper catches the scout."
                }
                Act::Braced if n.hall.keeper.phase() == reprise::Pull::Draw => {
                    "The keeper pulls the silk taut."
                }
                Act::Braced if n.hall.keeper.phase() == reprise::Pull::Shift => {
                    "Hold the line as the keeper shifts the seam."
                }
                Act::Braced if n.hall.stitch_ready => "The scout can reach the seam. Recall now.",
                Act::Braced => "Bank away while the spider holds the line.",
                Act::Reel => "One recall draws the seam together.",
                Act::West => "Send the scout through the west loop.",
                Act::East => "Now catch the east loop on the return.",
                Act::Idle => match n.hall.last_result(n.age) {
                    Some(Beat::Mended) if n.hall.keeper.rematch => {
                        "The keeper bows. You matched the moving seam."
                    }
                    Some(Beat::Slipped) => {
                        crate::flight::guidance::outing::recovery(n.hall.keeper.slip)
                    }
                    Some(Beat::Mended) => "The spiders follow you home.",
                    Some(Beat::Landed(_)) => "Across before the boat.",
                    Some(Beat::Curtain) => "Two voices carry over the water.",
                    _ => self.subject.blurb(),
                },
            };
        }
        if self.subject == Subject::LastDance
            && let Some(n) = self.replay().and_then(|s| s.night.as_ref())
        {
            use finale::Act;
            return match n.finale.map(|f| (f.act, f.round)) {
                Some((Act::Waiting, _)) => self.subject.blurb(),
                Some((Act::Steps, 0)) => "Two steps from Lantern Street.",
                Some((Act::Steps, _)) => "The same two steps, once more.",
                Some((Act::Echo, 0)) => "The Ox and the children answer.",
                Some((Act::Echo, _)) => "The whole square answers.",
                Some((Act::Leap, _)) => "Everyone looks up.",
                Some((Act::Air, _)) => "One call brings all three groups home.",
                Some((Act::Close, _)) => "The square bows. The player can still move.",
                None => "The Ox walks back to the procession.",
            };
        }
        if self.subject == Subject::Mend
            && let Some(n) = self.replay().and_then(|s| s.night.as_ref())
        {
            return match (n.mask, n.mended()) {
                (3, false) => self.subject.blurb(),
                (_, false) => "Chip lost. Mend ready.",
                (3, true) => "Chip restored. Mend spent.",
                (_, true)
                    if n.ox
                        .as_ref()
                        .is_some_and(|ox| ox.lesson == Lesson::Final && ox.interrupted) =>
                {
                    "Second stop. No repair."
                }
                (_, true) => "New crack. Mend spent.",
            };
        }
        self.subject.blurb()
    }
}

/// The wild spider and its earned counterpart use the same geometry and
/// colony simulation as the story. The samples never borrow a live save.
pub(super) fn detail(subject: Subject) -> (Journey, cf_gameplay::flight::Flight) {
    use cf_gameplay::flight::{Species, journey::Place};
    if subject == Subject::LanternBoat {
        return OutingReel::RainGallery.start();
    }
    let pair = OutingReel::SilkSpider.start();
    if subject == Subject::Pearl {
        return pair;
    }
    let mut p = pair.0.progress;
    p.place = Place::Aviary;
    p.outing.silk = true;
    p.groups = [Species::Spider, Species::Beetle, Species::Starling];
    Journey::resume(p)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Fly the inspection lens through the same three apertures after the
// mask. Smoothly interpolate the dolly positions between gate centres.
// The keyframes are ticks in the isolated rain gallery take.
fn gallery_eye(tick: f32) -> Vec3 {
    use reprise::GATES;
    let marks = [
        (0., vec3(-6., 3.7, 23.)),
        (130., vec3(-4., 2.2, 20.)),
        (198., vec3(-0.8, 3.3, 15.2)),
        (241., vec3(4.55, 4.6, 11.1)),
        (284., GATES[0]),
        (310., vec3(0.35, 13.85, 4.45)),
        (342., vec3(-0.72, 17.7, 2.01)),
        (372., GATES[1]),
        (398., vec3(-5.64, 10.16, -3.37)),
        (430., vec3(-7.65, 11.06, -5.55)),
        (474., GATES[2]),
        (542., vec3(-14.1, 8.4, -0.65)),
    ];
    let last = marks.len() - 1;
    let i = marks
        .partition_point(|&(time, _)| time <= tick)
        .saturating_sub(1)
        .min(last - 1);
    let (time, a) = marks[i];
    let (end, b) = marks[i + 1];
    let d = end - time;
    let t = ((tick - time) / d).clamp(0., 1.);
    let tangent = |j: usize| {
        if j == 0 || j == last {
            return Vec3::ZERO;
        }
        (marks[j + 1].1 - marks[j - 1].1) * (d / (marks[j + 1].0 - marks[j - 1].0))
    };
    a.lerp(b, ease(t)) + t * (1. - t) * (tangent(i) * (1. - t) - tangent(i + 1) * t)
}

pub(super) fn view(reel: OutingReel, n: &Journey, p: Pose, alpha: f32) -> View {
    let c = p.center();
    let (aim, eye) = match reel {
        OutingReel::RiverBend => {
            // Look down past the ferry's roof so the scout's turn is
            // legible against the water, clear of the boatman and the reed.
            let aim = c.lerp(lesson::reed(n), 0.54) + Vec3::X * 0.8;
            (aim, aim + vec3(4.8, 9.8, 4.5))
        }
        OutingReel::AwningWeaver => {
            let knot = n.waters.weaver.knot();
            // Face the planted foot between the two posts. Leave room
            // above the spider for the lantern as it rises through the hem.
            let far = ease((c.distance(knot) - 3.5) / 8.);
            let lift = n
                .waters
                .release
                .map_or(0., |age| ease((age - (1. - alpha) * DT) * 0.62));
            let aim =
                c.lerp(knot, 0.6 - 0.15 * far) + vec3(0.32, 1.26 + 0.73 * lift - 0.64 * far, 0.);
            let arm = vec3(3.5, 2.18, -9.55) + vec3(1.5, 1.25, -3.4) * far;
            (aim, aim + arm)
        }
        OutingReel::Opera => {
            // Begin under the balcony, then centre the mask between the sisters.
            let far = ease((c.z - Hall::SISTERS.z - 2.) / 21.);
            let aim = c + vec3(0., 0.75, -1.85 - 2.6 * far);
            let eye = c + vec3(-0.4 - 0.9 * far, 1.98 + 1.23 * far, 6.3);
            (aim, eye)
        }
        OutingReel::RainGallery => {
            // Track across the faces of the paper fans. Turn along the
            // rail for the landing, leaving the last hoop to frame right.
            let top = ease((7. - c.z) / 9.);
            let dive = ease((-c.x - 5.) / 10.);
            let rail = ease((-c.x - 13.) / 4.);
            let aim = c + vec3(
                -0.7 * top,
                0.85 - 1.3 * top - 0.45 * dive,
                -1.3 + 1.3 * dive,
            );
            let eye = gallery_eye(n.age / DT - (1. - alpha));
            (aim.lerp(c - Vec3::Y * 0.55, rail), eye)
        }
        OutingReel::SilkSpider | OutingReel::MovingSeam => {
            // Hold the pearl and the torn seam in frame at the same time.
            let enter = ease((17. - c.z) / 10.);
            let focus = c.lerp(reprise::EYE, 0.47 * enter);
            let eye = focus + vec3(-5. - 5.8 * enter, 3. + 1.5 * enter, 6.2 + 2.4 * enter);
            (focus, eye)
        }
        OutingReel::Encore if n.hall.invitation.is_none() => {
            let far = ease((c.z - Hall::SISTERS.z - 2.) / 21.);
            (
                c + vec3(0., 0.75, -1.85 - 2.6 * far),
                c + vec3(-0.4 - 0.9 * far, 1.98 + 1.23 * far, 6.3),
            )
        }
        OutingReel::MoonRopes | OutingReel::Encore => {
            // Change shoulder with the crossing. The second real catch
            // releases the lens from the low loop to the full reflection.
            let wing = (c.x / Hall::EAST.x).clamp(-1., 1.);
            let cord = Hall::WEST.lerp(Hall::EAST, (wing + 1.) * 0.5);
            let at = c.with_y((c.y + cord.y) * 0.5);
            let encore = reel == OutingReel::Encore;
            let reveal = n.hall.pulls[usize::from(!encore)]
                .map_or(0., |start| ease((n.age - start - (1. - alpha) * DT) / 1.15));
            let aim = (at - 4.3 * Vec3::Z).lerp(vec3(-0.7, 2., -13.), reveal);
            let eye = (at + vec3(5.8 * wing, 3.6, 7.8)).lerp(vec3(0., 3.7, 9.), reveal);
            if encore {
                let shift = n.hall.invitation.map_or(0., |t| ease((n.age - t) / 0.72));
                (
                    (c + vec3(0., 0.75, -1.85)).lerp(aim, shift),
                    (c + vec3(-0.4, 1.98, 6.3)).lerp(eye, shift),
                )
            } else {
                (aim, eye)
            }
        }
        OutingReel::LastDance => {
            // Stay south of the Saint with the gathered square beyond.
            // Climb with the flight, then settle low for the bow.
            let bow = match n.finale {
                Some(f) if f.act == finale::Act::Close => {
                    ease((f.age - (1. - alpha) * DT - 1.) / 3.)
                }
                Some(_) => 0.,
                None => 1.,
            };
            let aim = c.lerp(STAGE + Vec3::Y * 2.2, 0.32) - Vec3::Y * 0.4 * bow;
            let eye = vec3(
                c.x * 0.55 + 3.3 - 0.9 * bow,
                2.1 + c.y * 0.8 - 0.6 * bow,
                (c.z + 8.4).min(28.4),
            );
            (aim, eye)
        }
        OutingReel::Mend => {
            let (yoke, side) = n.ox.as_ref().map_or((c, 1.), |ox| {
                let ox = ox.sampled(alpha);
                // The final charge switches shoulders. Cross the square
                // during recovery so neither halt hides behind the yoke.
                let side = if ox.lesson == Lesson::Final && ox.phase == Phase::Recover {
                    ox.lead * (1. - 2. * ease(ox.progress()))
                } else {
                    ox.lead
                };
                (ox.origin() + Vec3::Y * 2., side)
            });
            let aim = c.lerp(yoke, 0.55);
            let arm = vec3(0.69 * side, 0.47, 0.86).normalize() * (8.8 + c.distance(yoke) * 0.74);
            (aim, aim + arm)
        }
    };
    View {
        aim,
        eye,
        fov: 46f32.to_radians(),
        aspect: ASPECT,
    }
}
