//! Watches over the overlay page. One whose process died or whose script hangs draws nothing
//! more and takes no clicks, and looks like a page with nothing to show.

use std::{thread, time::Duration};

use super::{bridge::Bridge, overlay::OverlayWindow};

const BEAT: Duration = Duration::from_secs(3);
/// Beats without an answer that make a page dead: one is slow to answer while a match loads.
const SILENT: u32 = 4;
/// Loads tried before the whole app is started again.
const RELOADS: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cure {
    Reload,
    Restart,
}

#[derive(Debug, Default)]
struct Pulse {
    /// It answered once: a page that never did would not after a restart either.
    lived: bool,
    silent: u32,
    reloads: u32,
}

impl Pulse {
    fn beat(&mut self, answered: bool) -> Option<Cure> {
        if answered {
            *self = Self { lived: true, ..Self::default() };
            return None;
        }
        self.silent += 1;
        if self.silent < SILENT {
            return None;
        }
        self.silent = 0;
        if self.reloads < RELOADS {
            self.reloads += 1;
            return Some(Cure::Reload);
        }
        self.lived.then_some(Cure::Restart)
    }
}

/// Runs for the life of the app.
pub(super) fn watch(overlay: &OverlayWindow, bridge: &Bridge) {
    let mut pulse = Pulse::default();
    loop {
        overlay.ask();
        thread::sleep(BEAT);
        match pulse.beat(overlay.answered()) {
            Some(Cure::Reload) => {
                log::warn!("the overlay page does not answer: loaded again");
                overlay.reload();
            }
            Some(Cure::Restart) if bridge.settled() => bridge.recover("the overlay page does not answer"),
            Some(Cure::Restart) | None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cures(pulse: &mut Pulse, silent_beats: u32) -> Vec<Cure> {
        (0..silent_beats).filter_map(|_| pulse.beat(false)).collect()
    }

    #[test]
    fn a_page_that_stops_answering_is_loaded_again_and_then_the_app_starts_again() {
        let mut pulse = Pulse::default();
        assert_eq!(pulse.beat(true), None);
        assert!(cures(&mut pulse, SILENT - 1).is_empty(), "a slow page is left alone");
        assert_eq!(pulse.beat(true), None);
        assert_eq!(cures(&mut pulse, SILENT * 3), [Cure::Reload, Cure::Reload, Cure::Restart]);

        pulse.beat(true);
        assert_eq!(cures(&mut pulse, SILENT), [Cure::Reload], "an answer starts the count over");
    }

    #[test]
    fn a_page_that_never_answered_does_not_restart_the_app_over_and_over() {
        assert_eq!(cures(&mut Pulse::default(), SILENT * 50), [Cure::Reload, Cure::Reload]);
    }
}
