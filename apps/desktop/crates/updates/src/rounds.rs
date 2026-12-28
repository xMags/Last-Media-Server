use crate::Updater;
use std::time::{Duration, SystemTime};

/// How long to pause between two calls of [`Rounds::fetch_if_due`].
pub const ROUND_PAUSE: Duration = Duration::from_secs(10 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const HOUR: Duration = Duration::from_secs(60 * 60);

/// Looks for a new version once a day. It goes by the clock and not by a long pause, because
/// a pause doesn't go on while the PC sleeps.
pub struct Rounds {
    updater: Updater,
    next: SystemTime,
}

impl Rounds {
    /// The first look is due at once.
    pub fn new(updater: Updater) -> Self {
        Self {
            updater,
            next: SystemTime::now(),
        }
    }

    pub fn updater(&self) -> &Updater {
        &self.updater
    }

    /// Waits for the network when it is time to look.
    pub fn fetch_if_due(&mut self) {
        let now = SystemTime::now();
        if !is_due(self.next, now) {
            return;
        }
        let fetched = self.updater.fetch();
        if let Err(error) = &fetched {
            // Most often the PC is offline. No one has to know, as it is tried again.
            eprintln!("Could not look for a new version: {error}");
        }
        let pause = if fetched.is_ok() { DAY } else { HOUR };
        self.next = SystemTime::now() + pause;
    }
}

/// A look planned more than a day ahead means that the clock was set back.
fn is_due(next: SystemTime, now: SystemTime) -> bool {
    next <= now || next > now + DAY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_again_when_it_is_time() {
        let now = SystemTime::now();
        assert!(is_due(now, now));
        assert!(is_due(now - HOUR, now));
        assert!(!is_due(now + HOUR, now));
        assert!(!is_due(now + DAY, now));
    }

    #[test]
    fn a_clock_set_back_does_not_stop_it() {
        let now = SystemTime::now();
        assert!(is_due(now + DAY * 30, now));
    }
}
