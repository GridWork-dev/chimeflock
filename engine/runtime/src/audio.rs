//! Event-driven sound that renders the same samples offline and on a device.
//! The host names its cues, chooses the voices for each one and owns the
//! mix. The engine supplies the voice bank, the lock-free event transport,
//! a small synthesized ensemble and, on macOS, the output device.
#[cfg(target_os = "macos")]
mod device;
pub mod instruments;
mod transport;
mod voice;

#[cfg(target_os = "macos")]
pub use device::{FromSample, Output, Render, Sample, SizedSample, interleave, start};
pub use transport::{
    Consumer, Event, ISOLATED, MUTED, NEXT_GENERATION, Producer, QUEUE_SIZE, Transport, unit_byte,
    unit_value,
};
pub use voice::{
    Band, Source, Strike, TABLE_SIZE, Table, Voice, Weight, admit, mix, sine, table, white,
};
