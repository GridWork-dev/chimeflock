//! A mode change can land on the peak of a bell. Taper the last 2.5 ms
//! back from that exact sample. Pending strikes and long echo lines can
//! then be discarded immediately, without delaying the next attack.

#[derive(Clone, Copy, Default)]
struct Frame {
    foreground: [f32; 2],
    whole: [f32; 2],
}

pub(super) struct Release {
    history: Box<[Frame]>,
    write: usize,
    read: usize,
    remaining: usize,
    keep_rain: bool,
    active: bool,
}

impl Release {
    pub(super) fn new(hz: u32) -> Self {
        // The forward writer and the reversing taper must never overlap.
        let frames = (hz as usize / 400).max(1);
        Self {
            history: vec![Frame::default(); 2 * frames].into_boxed_slice(),
            write: 0,
            read: 0,
            remaining: 0,
            keep_rain: false,
            active: false,
        }
    }

    pub(super) fn begin(&mut self, keep_rain: bool) {
        // A second mode change during silence must neither replay a
        // completed release nor lengthen one already in progress.
        if !std::mem::take(&mut self.active) {
            return;
        }
        self.read = self.write;
        self.remaining = self.history.len() / 2;
        self.keep_rain = keep_rain;
    }

    pub(super) fn mix(&mut self, mut foreground: [f32; 2], bed: [f32; 2]) -> [f32; 2] {
        self.active = self.active || foreground != [0.; 2] || bed != [0.; 2];
        if self.remaining != 0 {
            if self.read == 0 {
                self.read = self.history.len();
            }
            self.read -= 1;
            let old = self.history[self.read];
            let prior = if self.keep_rain {
                old.foreground
            } else {
                old.whole
            };
            let t = self.remaining as f32 / (self.history.len() / 2) as f32;
            let gain = t * t * (3. - 2. * t);
            self.remaining -= 1;
            for (next, previous) in foreground.iter_mut().zip(prior) {
                *next += previous * gain;
            }
        }
        let whole = std::array::from_fn(|ear| foreground[ear] + bed[ear]);
        self.history[self.write] = Frame { foreground, whole };
        self.write += 1;
        if self.write == self.history.len() {
            self.write = 0;
        }
        whole.map(|value| value / (1. + value * value).sqrt())
    }
}
