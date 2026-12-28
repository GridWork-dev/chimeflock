//! Build the input track from the same pilot as the First Night rehearsal.
//! Each shot starts on a real district transition. Only original cuts and
//! art bookmarks live here. An active replay owns its own scrub checkpoints.
use super::{
    Subject::{self, *},
    View,
    studies::Bookmarks,
};
use crate::flight::{
    camera::Camera,
    capture::{aim, lens},
    records::Records,
    session::{Session, emit},
    sound::Cue,
    wake::Wake,
};
use cf_gameplay::flight::{
    DT, Flight, HZ, Input,
    journey::{Journey, Place, rehearsal::Tour},
};
use glam::Vec3;
use std::sync::OnceLock;

pub(super) const ASPECT: f32 = 16. / 9.;

pub(super) fn travel(
    s: &mut Session,
    action: (Input, bool),
    play: &mut dyn FnMut(Cue, f32, f32),
) -> View {
    drive(s, action, play);
    present(s, false)
}

fn drive(s: &mut Session, (input, strike): (Input, bool), mut play: &mut dyn FnMut(Cue, f32, f32)) {
    if let Some(n) = &s.night {
        let (yaw, tilt) = lens(s, n);
        aim(s, yaw, tilt, input);
    }
    let e = s.travel(input, strike, false, &mut play);
    s.wake.observe(&s.game, e);
    emit(e, &s.game, play);
}

fn present(s: &mut Session, opening: bool) -> View {
    if opening {
        return s.advance(0., ASPECT, |_, _, _| {}).1;
    }
    let p = s.game.pose;
    let court = s.night.as_ref().map_or(&s.game.court, |n| &n.scenery);
    let standard = s.camera.update(p, court, ASPECT, DT, s.options.steady);
    s.story_view(standard, p.center())
}

// The input is already resolved into game commands. No held buttons, OS
// resources, save path or viewer state belong to a chapter checkpoint.
struct Keyframe {
    subject: Subject,
    tick: u16,
    game: Flight,
    night: Journey,
    wake: Wake,
    camera: Camera,
    bow_start: Option<(View, Vec3)>,
    records: Records,
    saved: f32,
}

impl Keyframe {
    fn apply(&self, s: &mut Session) -> View {
        s.enter_scene(self.night.clone(), self.game.clone());
        s.checkpoint = Some(self.night.progress);
        s.camera = self.camera.clone();
        s.wake = self.wake.clone();
        s.bow_start = self.bow_start;
        s.records = self.records;
        s.saved = self.saved;
        present(s, self.tick == 0)
    }
}

struct Story {
    inputs: Vec<(Input, bool)>,
    frames: Vec<Keyframe>,
    marks: Bookmarks,
}

impl Story {
    fn record() -> Self {
        let mut tour = Tour::default();
        let mut s = Session::default();
        s.resume_journey(Default::default());
        let mut story = Self {
            inputs: Vec::new(),
            frames: Vec::new(),
            marks: Bookmarks::default(),
        };
        // Bound even a future rehearsal whose last objective has moved.
        let mut tail = 0;
        for tick in 0..(HZ * 90.) as u16 {
            let Some(n) = &s.night else { break };
            let subject = match n.progress.place {
                Place::Aviary if n.progress.trusted => Homecoming,
                Place::Aviary => Aviary,
                Place::Street => Street,
                Place::Square => Festival,
                Place::Garden => Garden,
                Place::Canal => Canal,
                Place::Opera => break,
            };
            if story
                .frames
                .last()
                .is_none_or(|prev| prev.subject != subject)
            {
                // The district transition resets the camera. Save its pose
                // before the first update so either lens can start here
                // without baking camera motion into the shared input track.
                story.frames.push(Keyframe {
                    subject,
                    tick,
                    game: s.game.clone(),
                    night: n.clone(),
                    camera: s.camera.clone(),
                    wake: s.wake.clone(),
                    bow_start: s.bow_start,
                    records: s.records,
                    saved: s.saved,
                });
            }
            // Let the paper strips settle after the initial mixed recall.
            let action = if n.progress.finished {
                if tail >= 2 * HZ as u16 {
                    break;
                }
                tail += 1;
                (Input::default(), false)
            } else {
                tour.input(n, &s.game)
            };
            story.marks.record(n, &s.game, action.0);
            story.inputs.push(action);
            present(&mut s, tick == 0);
            drive(&mut s, action, &mut |_, _, _| {});
        }
        story
    }
}

pub(super) fn bookmark(subject: Subject) -> Option<(Flight, Journey)> {
    track().marks.select(subject)
}

fn track() -> &'static Story {
    // This is immutable rehearsal data, with no references to the live game.
    static TRACK: OnceLock<Story> = OnceLock::new();
    TRACK.get_or_init(Story::record)
}

#[derive(Clone, Copy)]
pub(super) struct Chapter {
    start: u16,
    pub last: u16,
}
impl Chapter {
    pub fn get(subject: Subject) -> Option<Self> {
        if !matches!(
            subject,
            Aviary | Street | Festival | Garden | Canal | Homecoming | FirstNight
        ) {
            return None;
        }
        let story = track();
        let end = story.inputs.len() as u16;
        if subject == FirstNight {
            return Some(Self {
                start: 0,
                last: end,
            });
        }
        let index = story
            .frames
            .iter()
            .position(|part| part.subject == subject)?;
        let start = story.frames[index].tick;
        let last = story
            .frames
            .get(index + 1)
            .map_or(end, |part| part.tick - 1);
        Some(Self {
            start,
            last: last - start,
        })
    }

    pub fn step(self, s: &mut Session, tick: u16, play: &mut dyn FnMut(Cue, f32, f32)) -> View {
        let action = track().inputs[usize::from(self.start + tick)];
        travel(s, action, play)
    }

    pub fn restore(self, s: &mut Session, current: Option<u16>, next: u16) -> Option<(u16, View)> {
        let frames = &track().frames;
        let i = frames.partition_point(|f| f.tick <= self.start + next);
        let key = frames.get(i.checked_sub(1)?)?;
        let tick = key.tick - self.start;
        if current.is_some_and(|now| now >= tick && now <= next) {
            return None;
        }
        Some((tick, key.apply(s)))
    }
}
