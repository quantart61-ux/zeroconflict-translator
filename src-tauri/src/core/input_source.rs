//! Input-source abstraction (v2 extension point).
//!
//! v1 ships exactly one source, `platform::clipboard::ClipboardInputSource`, which
//! listens for OS clipboard-update events. Nothing in `core/` knows how text is
//! captured, so a future source can be added without touching the pipeline.
//!
//! ## Design contract for `OneShotOcrInputSource` (implemented 2026-12-20 in `region.rs`)
//! - Triggered **once** per explicit user hotkey press; it captures a single
//!   user-selected screen region, runs OCR locally, emits one [`CapturedText`],
//!   and then releases every capture resource.
//! - It must never capture continuously, never hook graphics APIs, never inject
//!   into or read memory of the game process.
//! - The captured bitmap must stay in RAM and be dropped right after OCR.
//! - It emits through the same [`InputSink`], so filtering, routing, caching and
//!   provider calls stay identical.

use std::time::Instant;
use zeroize::Zeroize;

/// Which source produced the text (used for routing/trigger policy only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOrigin {
    Clipboard,
    /// Reserved for v2 one-shot OCR.
    OneShotOcr,
}

/// A piece of text captured from an input source. Lives only in RAM and is
/// wiped when dropped.
#[derive(Debug, Clone)]
pub struct CapturedText {
    pub origin: InputOrigin,
    pub text: String,
    pub captured_at: Instant,
}

impl Drop for CapturedText {
    fn drop(&mut self) {
        self.text.zeroize();
    }
}

/// What a source reports.
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Text that passed the source's own privacy checks.
    Captured(CapturedText),
    /// The source changed but its content was skipped (privacy-flagged, not plain
    /// text, too long, ...). Lets trigger state (e.g. double-copy) start over.
    Skipped { at: Instant },
}

/// Callback receiving input events. Must be cheap and non-blocking.
pub type InputSink = Box<dyn Fn(InputEvent) + Send + Sync + 'static>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSourceError {
    AlreadyRunning,
    Platform(&'static str),
}

/// A source of text to translate.
pub trait InputSource: Send {
    fn origin(&self) -> InputOrigin;
    /// Begin delivering text to `sink`.
    fn start(&mut self, sink: InputSink) -> Result<(), InputSourceError>;
    /// Stop delivering; must release OS resources.
    fn stop(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Minimal in-memory source proving the contract is implementable without Win32.
    struct FakeSource {
        sink: Option<InputSink>,
    }

    impl InputSource for FakeSource {
        fn origin(&self) -> InputOrigin {
            InputOrigin::OneShotOcr
        }
        fn start(&mut self, sink: InputSink) -> Result<(), InputSourceError> {
            if self.sink.is_some() {
                return Err(InputSourceError::AlreadyRunning);
            }
            self.sink = Some(sink);
            Ok(())
        }
        fn stop(&mut self) {
            self.sink = None;
        }
    }

    #[test]
    fn fake_source_delivers() {
        let got = Arc::new(Mutex::new(Vec::new()));
        let g2 = got.clone();
        let mut s = FakeSource { sink: None };
        s.start(Box::new(move |ev| {
            if let InputEvent::Captured(t) = ev {
                g2.lock().unwrap().push(t.text.clone());
            }
        }))
        .unwrap();
        assert_eq!(s.start(Box::new(|_| {})), Err(InputSourceError::AlreadyRunning));
        let sink = s.sink.as_ref().unwrap();
        sink(InputEvent::Captured(CapturedText {
            origin: s.origin(),
            text: "你好".into(),
            captured_at: Instant::now(),
        }));
        sink(InputEvent::Skipped { at: Instant::now() });
        s.stop();
        assert_eq!(got.lock().unwrap().as_slice(), ["你好"]);
    }
}
