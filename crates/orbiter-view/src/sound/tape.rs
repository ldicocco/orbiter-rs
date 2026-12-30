//! A loudspeaker that nobody hears: it gives the samples back.
//!
//! New: for videos, and for tests on computers without a sound card.

use std::convert::Infallible;
use std::sync::Mutex;

use kira::backend::{Backend, Renderer};

// ANCHOR: tape
/// It plays only when somebody turns it, and exactly as much as they want.
#[derive(Default)]
pub(super) struct Tape {
    /// Only one thread uses it, but Bevy cannot know that.
    renderer: Option<Mutex<Renderer>>,
    block: usize,
}

impl Tape {
    /// The number of samples in a second, for each ear.
    pub(super) const RATE: u32 = 48_000;

    /// Plays so many samples for each ear, and returns them: left, right, left, right …
    pub(super) fn turn(&mut self, count: usize) -> Vec<f32> {
        const EARS: u16 = 2;
        let mut samples = vec![0.0; count * usize::from(EARS)];
        let renderer = self.renderer.as_mut();
        if let Some(renderer) = renderer.and_then(|it| it.get_mut().ok()) {
            for block in samples.chunks_mut(self.block * usize::from(EARS)) {
                // A sound card asks for one block after the other, too. In between, orders
                // from the program get through.
                renderer.on_start_processing();
                renderer.process(block, EARS);
            }
        }
        samples
    }
}

impl Backend for Tape {
    type Settings = ();
    type Error = Infallible;

    fn setup((): (), block: usize) -> Result<(Self, u32), Infallible> {
        let tape = Self {
            renderer: None,
            block,
        };
        Ok((tape, Self::RATE))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), Infallible> {
        self.renderer = Some(Mutex::new(renderer));
        Ok(())
    }
}
// ANCHOR_END: tape
