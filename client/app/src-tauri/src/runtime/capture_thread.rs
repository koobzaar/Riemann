//! The capture thread: samples the game at the engine's rate (4 Hz, 8 Hz while a panel is up,
//! asleep otherwise).

use std::{
    sync::{Condvar, Mutex, PoisonError, atomic::Ordering, mpsc::SyncSender},
    time::{Duration, Instant},
};

use riemann_core::{
    engine::{Capture, CaptureOrder, CaptureRate, Event},
    source::FrameSource,
};
use riemann_vision::Rect;
use winsafe::HWND;

use super::{
    Shared,
    capture::{GameScreen, Sampler},
};
use crate::win::{self, WindowId};

#[derive(Debug)]
pub struct CaptureControl {
    order: Mutex<CaptureOrder>,
    changed: Condvar,
}

impl Default for CaptureControl {
    fn default() -> Self {
        Self { order: Mutex::new(CaptureOrder { rate: CaptureRate::Off, game: 0 }), changed: Condvar::new() }
    }
}

impl CaptureControl {
    pub fn set(&self, order: CaptureOrder) {
        *self.order.lock().unwrap_or_else(PoisonError::into_inner) = order;
        self.changed.notify_all();
    }

    /// Waits until a grab is due at the current rate, counted from `last` grab. A faster rate
    /// cuts the wait short. While capture is off it waits for a rate, and says it `resumed`.
    fn due(&self, last: Option<Instant>) -> Due {
        let mut order = self.order.lock().unwrap_or_else(PoisonError::into_inner);
        let mut resumed = false;
        loop {
            let period = match order.rate {
                CaptureRate::Off => {
                    resumed = true;
                    order = self.changed.wait(order).unwrap_or_else(PoisonError::into_inner);
                    continue;
                }
                CaptureRate::Idle(_) => Duration::from_millis(250),
                CaptureRate::Panel(_) => Duration::from_millis(125),
            };
            let left = last.map_or(Duration::ZERO, |last| period.saturating_sub(last.elapsed()));
            if left.is_zero() || resumed {
                return Due { order: *order, resumed };
            }
            order = self.changed.wait_timeout(order, left).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Due {
    order: CaptureOrder,
    /// Capture was off since the last grab.
    resumed: bool,
}

/// The game window this thread found in the foreground: capture only matters while the
/// game has the focus, so its handle is the foreground's, never one rebuilt from an id.
struct Foreground {
    game: HWND,
    overlay: WindowId,
}

impl GameScreen for Foreground {
    fn client(&self) -> Option<Rect> {
        win::client_rect(&self.game)
    }

    fn unobscured(&self, area: Rect) -> bool {
        win::unobscured(&self.game, area, self.overlay)
    }

    fn cursor(&self) -> Option<(i32, i32)> {
        win::cursor()
    }
}

/// Runs until the engine is gone.
pub fn capture(
    control: &CaptureControl,
    shared: &Shared,
    overlay: WindowId,
    mut frames: Box<dyn FrameSource>,
    events: &SyncSender<Event>,
) {
    let start = Instant::now();
    let mut sampler = Sampler::default();
    let (mut last, mut seen) = (None, None);
    loop {
        let due = control.due(last);
        let CaptureOrder { rate, game: ordered_in } = due.order;
        last = Some(Instant::now());
        // A panel seen before the game lost the focus, in another mode or in another match is
        // not on screen.
        if due.resumed || seen != Some((rate.mode(), ordered_in)) {
            sampler.reset();
            seen = Some((rate.mode(), ordered_in));
        }
        let game = WindowId(shared.game.load(Ordering::Acquire));
        let foreground = win::foreground().filter(|window| WindowId::of(window) == game);
        let capture = match foreground {
            Some(game) => {
                let screen = Foreground { game, overlay };
                sampler.sample(&screen, frames.as_mut(), rate.profiles(), start.elapsed().as_secs_f64())
            }
            None => {
                sampler.reset();
                Capture::Unusable
            }
        };
        if events.send(Event::Capture(ordered_in, capture)).is_err() {
            return;
        }
    }
}
