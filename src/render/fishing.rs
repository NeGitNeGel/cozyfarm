//! The fishing animation (render-only): cast, wait, reel in, catch.

use crate::*;

/// How long a caught fish hangs from the rod before it goes in the basket, real seconds.
pub(crate) const CATCH_SHOW: f64 = 0.9;

/// The fishing animation, render-only: each fishing job is a cast, a wait with the bobber out, and a reel-in over
/// its last moments; a catch swings a fish up on the line. Timed in real seconds, so it reads at any speed.
#[derive(Default)]
pub(crate) struct Fishing {
    active: bool,
    left: f32,     // sim seconds of work left last frame (a jump up means a new cast)
    total: f32,    // real seconds the job lasts at the pace it began
    cast_at: f64,  // real time the cast starts (held back while a catch is still shown)
    catches: u32,  // fish + golden fish, to notice a catch
    caught_at: f64,
}

/// Where the bobber is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Bobber { Tip, Flying(f32), Water { pull: f32 } }

/// What to draw this frame: the body pose (None = the plain standing picture), the rod's swing, the bobber.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct FishView { pub(crate) pose: Option<usize>, pub(crate) swing: f32, pub(crate) bobber: Bobber }

pub(crate) fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl Fishing {
    /// `left`: sim seconds of fishing left while the farmer stands at the pier, else None; `pace`: sim s per real s.
    pub(crate) fn update(&mut self, left: Option<f32>, catches: u32, pace: f32, now: f64) {
        if catches > self.catches && (self.active || left.is_some()) { self.caught_at = now; }
        self.catches = catches;
        match left {
            Some(l) => {
                if !self.active || l > self.left + 0.01 {
                    self.active = true;
                    self.total = l / pace.max(1e-3);
                    self.cast_at = now.max(self.caught_at + CATCH_SHOW);
                }
                self.left = l;
            }
            None => self.active = false,
        }
    }
    /// Age of the fish on the line, while one is shown.
    pub(crate) fn catch_age(&self, now: f64) -> Option<f32> {
        let age = now - self.caught_at;
        (self.caught_at > 0.0 && (0.0..CATCH_SHOW).contains(&age)).then_some(age as f32)
    }
    pub(crate) fn view(&self, now: f64, pace: f32) -> FishView {
        use sprites_life::{CAST_BACK, CAST_OUT, REEL};
        let rest = FishView { pose: None, swing: 0.3 + (now as f32 * 1.3).sin() * 0.04, bobber: Bobber::Water { pull: 0.0 } };
        if !self.active { return rest; }
        let cast_d = (self.total * 0.25).min(1.1);
        let reel_d = (self.total * 0.3).min(1.6);
        let rem = (self.left / pace.max(1e-3)).max(0.0);
        let u = ((now - self.cast_at) as f32 / cast_d.max(1e-3)).max(-1.0);
        if u < 0.0 {
            // a fish is still being shown: hold the rod up
            return FishView { pose: None, swing: 0.05, bobber: Bobber::Tip };
        }
        if rem < reel_d && u >= 1.0 {
            let v = 1.0 - rem / reel_d.max(1e-3);
            let t = now as f32;
            return FishView { pose: Some(REEL + (t * 10.0) as usize % 2), swing: 0.12 + (t * 23.0).sin() * 0.06, bobber: Bobber::Water { pull: ease(v) } };
        }
        if u < 0.45 {
            FishView { pose: Some(CAST_BACK), swing: 0.3 + (-1.25 - 0.3) * ease(u / 0.45), bobber: Bobber::Tip }
        } else if u < 0.6 {
            FishView { pose: Some(CAST_OUT), swing: -1.25 + 2.05 * ease((u - 0.45) / 0.15), bobber: Bobber::Tip }
        } else if u < 1.0 {
            let w = (u - 0.6) / 0.4;
            FishView { pose: Some(CAST_OUT), swing: 0.8 - 0.5 * ease(w), bobber: Bobber::Flying(w) }
        } else { rest }
    }
}
