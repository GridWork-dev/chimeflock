//! Lock-free state shared by one producer thread and the audio callback.
//! Events carry a host cue index, a strength and a pan. The mode word
//! carries mute and isolation, and every transition advances a generation
//! so a round trip between two callbacks cannot revive an old event. Any
//! other state the callback needs, such as scene parameters, lives in the
//! host's own `H` value, which the transport only carries.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

pub const QUEUE_SIZE: usize = 32;
// The low bits select the mix. Every transition also advances its generation
// so a round trip between two callbacks cannot revive an old note.
pub const MUTED: u32 = 1;
pub const ISOLATED: u32 = 2;
pub const NEXT_GENERATION: u32 = 4;

pub fn unit_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn unit_value(value: u8) -> f32 {
    f32::from(value) / 255.0
}

/// One queued event as the callback decodes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// The mode word when the event was queued.
    pub mode: u32,
    pub cue: u8,
    pub strength: f32,
    pub pan: f32,
}

/// The only write position for one transport. Each constructor returns
/// exactly one, and it is not `Sync`, so a single thread at a time can
/// queue events. A producer pushed to another transport queues nothing.
pub struct Producer {
    next: Cell<usize>,
    owner: u64,
}

/// The audio callback's read position. Each constructor returns exactly
/// one. Reading takes it by `&mut`, so only its holder drains the queue,
/// and a consumer from another transport reads nothing.
pub struct Consumer {
    next: usize,
    owner: u64,
}
impl Consumer {
    /// The next queue position this consumer will read.
    pub fn position(&self) -> usize {
        self.next
    }
}

static TRANSPORTS: AtomicU64 = AtomicU64::new(0);

/// The queue, the mode word and a failure flag, plus the host's `H`.
///
/// Single producer: only the [`Producer`] from the constructor can
/// [`push`](Self::push) or change the mode. Single consumer: only the
/// [`Consumer`] from the constructor can drain events. Its holder reads
/// [`published`](Self::published), takes that many with
/// [`next_event`](Self::next_event), then calls [`mark_read`](Self::mark_read).
pub struct Transport<H = ()> {
    host: H,
    // Low word identifies the active event queue. The high word remembers
    // the last explicit cut through any mute/unmute between callbacks.
    transport: AtomicU64,
    failed: AtomicBool,
    events: [AtomicU64; QUEUE_SIZE],
    written: AtomicUsize,
    read: AtomicUsize,
    id: u64,
}

impl<H: Default> Transport<H> {
    /// An open mix, as offline renders use.
    pub fn new() -> (Self, Producer, Consumer) {
        Self::at(0, 0)
    }

    // The first device callback can arrive before the host has applied
    // focus, mute and the saved profile. The normal sync opens the mix.
    /// A muted mix for a device stream.
    pub fn live() -> (Self, Producer, Consumer) {
        Self::at(u64::from(MUTED), 0)
    }

    /// Start both queue cursors at `position` to exercise wrap-around.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn starting_at(position: usize) -> (Self, Producer, Consumer) {
        Self::at(0, position)
    }

    fn at(word: u64, position: usize) -> (Self, Producer, Consumer) {
        let id = TRANSPORTS.fetch_add(1, Ordering::Relaxed);
        let transport = Self {
            host: H::default(),
            transport: AtomicU64::new(word),
            failed: AtomicBool::new(false),
            events: std::array::from_fn(|_| AtomicU64::new(0)),
            written: AtomicUsize::new(position),
            read: AtomicUsize::new(position),
            id,
        };
        let producer = Producer {
            next: Cell::new(position),
            owner: id,
        };
        let consumer = Consumer {
            next: position,
            owner: id,
        };
        (transport, producer, consumer)
    }
}

impl<H> Transport<H> {
    /// The host's shared state.
    pub fn host(&self) -> &H {
        &self.host
    }

    pub fn fail(&self) {
        self.failed.store(true, Ordering::Relaxed);
    }

    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    pub fn mode(&self) -> u32 {
        self.transport.load(Ordering::Relaxed) as u32
    }

    /// Set mute and isolation. `flush` also cuts every queued event. Only
    /// this transport's producer can change the mode.
    pub fn transition(&self, producer: &Producer, muted: bool, isolated: bool, flush: bool) {
        if producer.owner != self.id {
            return;
        }
        // Only the producer writes this word. A callback can see the
        // previous or the next room, never an intermediate unmuted one.
        let flags = (u32::from(muted) * MUTED) | (u32::from(isolated) * ISOLATED);
        let word = self.transport.load(Ordering::Relaxed);
        let mode = word as u32;
        if flush || mode & (MUTED | ISOLATED) != flags {
            let generation = (mode & !(MUTED | ISOLATED)).wrapping_add(NEXT_GENERATION);
            let cut = if flush {
                u64::from(generation)
            } else {
                word >> 32
            };
            self.transport.store(
                (cut << 32) | u64::from(generation | flags),
                Ordering::Release,
            );
        }
    }

    /// Change the mute alone and keep the isolation.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn set_quiet(&self, producer: &Producer, muted: bool) {
        self.transition(producer, muted, self.mode() & ISOLATED != 0, false);
    }

    /// Queue an event. A muted or full queue, or another transport's
    /// producer, drops the event.
    pub fn push(&self, producer: &Producer, cue: impl Into<u8>, strength: f32, pan: f32) {
        let mode = self.mode();
        let next = producer.next.get();
        if producer.owner != self.id
            || mode & MUTED != 0
            || next.wrapping_sub(self.read.load(Ordering::Acquire)) >= QUEUE_SIZE
        {
            return;
        }
        let pan = (pan.clamp(-1.0, 1.0) * 127.0).round() as i8;
        let event = (u64::from(mode) << 32)
            | (u64::from(pan as u8) << 16)
            | (u64::from(unit_byte(strength)) << 8)
            | u64::from(cue.into());
        self.events[next % QUEUE_SIZE].store(event, Ordering::Relaxed);
        let next = next.wrapping_add(1);
        producer.next.set(next);
        self.written.store(next, Ordering::Release);
    }

    /// At the start of a callback: how many events the producer has
    /// published since the consumer's position, then the mode word and its
    /// last explicit cut. Take no more events than that count.
    pub fn published(&self, consumer: &Consumer) -> (usize, u32, u32) {
        let written = self.written.load(Ordering::Acquire);
        let word = self.transport.load(Ordering::Acquire);
        let pending = if consumer.owner == self.id {
            written.wrapping_sub(consumer.next)
        } else {
            0
        };
        (pending, word as u32, (word >> 32) as u32)
    }

    /// Decode the event at the consumer's position and step past it. Call
    /// at most as many times as [`published`](Self::published) counted.
    /// Another transport's consumer gets nothing and stays where it is.
    pub fn next_event(&self, consumer: &mut Consumer) -> Option<Event> {
        if consumer.owner != self.id {
            return None;
        }
        let event = self.events[consumer.next % QUEUE_SIZE].load(Ordering::Relaxed);
        consumer.next = consumer.next.wrapping_add(1);
        Some(Event {
            mode: (event >> 32) as u32,
            cue: event as u8,
            strength: unit_value((event >> 8) as u8),
            pan: f32::from((event >> 16) as i8) / 127.0,
        })
    }

    /// Release the slots before the consumer's position to the producer.
    pub fn mark_read(&self, consumer: &Consumer) {
        if consumer.owner == self.id {
            self.read.store(consumer.next, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drain(transport: &Transport, reader: &mut Consumer) -> Vec<Event> {
        let (pending, ..) = transport.published(reader);
        let events = (0..pending)
            .filter_map(|_| transport.next_event(reader))
            .collect();
        transport.mark_read(reader);
        events
    }

    #[test]
    fn queue_wraps_and_overflow_preserves_published_events() {
        let start = usize::MAX - 1;
        let (transport, cursor, mut reader) = Transport::<()>::starting_at(start);
        for i in 0..QUEUE_SIZE {
            transport.push(&cursor, i as u8, 0.5, -1.);
        }
        let full = cursor.next.get();
        transport.push(&cursor, 99, 1.0, 0.0);
        assert_eq!(cursor.next.get(), full);
        let events = drain(&transport, &mut reader);
        assert_eq!(reader.position(), full);
        assert_eq!(events.len(), QUEUE_SIZE);
        for (i, event) in events.iter().enumerate() {
            assert_eq!(event.cue, i as u8);
            assert_eq!(event.strength, unit_value(128));
            assert_eq!(event.pan, -1.);
            assert_eq!(event.mode, 0);
        }
        transport.push(&cursor, 99, 1.0, 0.25);
        let events = drain(&transport, &mut reader);
        assert_eq!(events.len(), 1);
        assert_eq!((events[0].cue, events[0].strength), (99, 1.));
        assert_eq!(events[0].pan, 32. / 127.);
    }

    #[test]
    fn a_muted_queue_drops_events_and_every_transition_advances_the_generation() {
        let (transport, cursor, mut reader) = Transport::<()>::live();
        transport.push(&cursor, 1, 1., 0.);
        assert_eq!(cursor.next.get(), 0);
        let (_, muted, cut) = transport.published(&reader);
        assert_eq!((muted, cut), (MUTED, 0));
        transport.set_quiet(&cursor, false);
        transport.set_quiet(&cursor, false);
        let (_, open, cut) = transport.published(&reader);
        assert_eq!((open & (MUTED | ISOLATED), cut), (0, 0));
        assert_ne!(open, 0);
        transport.transition(&cursor, false, true, true);
        let (_, isolated, cut) = transport.published(&reader);
        assert_eq!(isolated & (MUTED | ISOLATED), ISOLATED);
        assert_eq!(cut, isolated & !(MUTED | ISOLATED));
        transport.set_quiet(&cursor, true);
        assert_eq!(transport.mode() & (MUTED | ISOLATED), MUTED | ISOLATED);
        assert_eq!(transport.published(&reader).2, cut);
        transport.push(&cursor, 1, 1., 0.);
        transport.set_quiet(&cursor, false);
        transport.push(&cursor, 2, 1., 0.);
        let events = drain(&transport, &mut reader);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].mode, transport.mode());
    }

    #[test]
    fn a_producer_only_writes_to_its_own_transport() {
        let (first, producer, mut reader) = Transport::<()>::new();
        let (second, ..) = Transport::<()>::new();
        second.push(&producer, 7, 1., 0.);
        second.transition(&producer, true, true, true);
        assert_eq!(second.mode(), 0);
        assert_eq!(producer.next.get(), 0);
        first.push(&producer, 7, 1., 0.);
        assert_eq!(drain(&first, &mut reader).len(), 1);
    }

    #[test]
    fn a_consumer_only_reads_its_own_transport() {
        let (first, producer, _) = Transport::<()>::new();
        let (_, _, mut stranger) = Transport::<()>::new();
        first.push(&producer, 3, 1., 0.);
        assert_eq!(first.published(&stranger).0, 0);
        first.mark_read(&stranger);
        assert!(drain(&first, &mut stranger).is_empty());
        // A direct call that skips the count is refused too.
        assert!(first.next_event(&mut stranger).is_none());
        assert_eq!(stranger.next, 0);
        // The stranger released nothing, so the queue still holds the event.
        for _ in 1..QUEUE_SIZE {
            first.push(&producer, 3, 1., 0.);
        }
        first.push(&producer, 4, 1., 0.);
        assert_eq!(producer.next.get(), QUEUE_SIZE);
    }

    #[test]
    fn the_host_value_travels_with_the_transport() {
        let (transport, ..) = Transport::<AtomicUsize>::new();
        transport.host().store(5, Ordering::Relaxed);
        assert_eq!(transport.host().load(Ordering::Relaxed), 5);
    }
}
