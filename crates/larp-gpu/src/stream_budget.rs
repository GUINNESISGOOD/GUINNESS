//! Feedback for optional texture upgrades on the next frame.
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const MAX_UPGRADES: u32 = 40;
const MIN_UPGRADES: u32 = 4;
static LIMIT: AtomicU32 = AtomicU32::new(MAX_UPGRADES);

struct Feedback {
    filtered_us: u64,
    quiet_frames: u32,
}

static FEEDBACK: Mutex<Feedback> = Mutex::new(Feedback {
    filtered_us: 0,
    quiet_frames: 0,
});

pub(crate) fn limit() -> u32 {
    LIMIT.load(Relaxed)
}

pub(crate) fn finish_frame(drain_us: u64, preparation_us: u64) -> u64 {
    let mut feedback = FEEDBACK.lock().unwrap_or_else(|e| e.into_inner());
    let current = limit();
    // Bound a single stall's influence while retaining its immediate signal.
    let sample = drain_us.min(24_000);
    feedback.filtered_us = (feedback.filtered_us * 7 + sample) / 8;
    let next = if drain_us >= 8_000 {
        feedback.quiet_frames = 0;
        MIN_UPGRADES
    } else if drain_us >= 3_000 || feedback.filtered_us >= 2_500 {
        feedback.quiet_frames = 0;
        (current * 3 / 4).max(MIN_UPGRADES)
    } else if preparation_us < 14_000 && feedback.filtered_us < 1_000 && drain_us < 1_500 {
        feedback.quiet_frames += 1;
        if feedback.quiet_frames >= 12 {
            feedback.quiet_frames = 0;
            (current + 2).min(MAX_UPGRADES)
        } else {
            current
        }
    } else {
        feedback.quiet_frames = 0;
        current
    };
    LIMIT.store(next, Relaxed);
    u64::from(next)
}
