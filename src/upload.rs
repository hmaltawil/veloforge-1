//! Sending finished rides to Strava and intervals.icu so that none is lost.
//!
//! A ride to be sent is marked so in the saved state
//! (`ride::Summary::strava_waiting`, `icu_waiting`) as soon as it is saved,
//! and the mark goes only once the service has it (or can never take it).
//! So a ride finished without a connection, or just before the app was
//! closed, goes the next time there is one. This module says when to try:
//! one ride at a time, and after a failure less and less often.

use std::collections::HashSet;
use std::time::{Duration, Instant};

/// When it is worth trying to send a ride again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Again {
    /// Later: no connection, or the service is busy or down.
    Later,
    /// Once the account is connected again: it no longer lets us in.
    Reconnected,
    /// Not at all: the ride itself is refused.
    Never,
}

/// Why something sent to a service did not work.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    pub why: String,
    pub again: Again,
}

impl Failure {
    pub fn later(why: impl Into<String>) -> Failure {
        Failure {
            why: why.into(),
            again: Again::Later,
        }
    }

    pub fn reconnect(why: impl Into<String>) -> Failure {
        Failure {
            why: why.into(),
            again: Again::Reconnected,
        }
    }

    /// For a reply with HTTP `status`: worth another try if the trouble is
    /// the service's own (5xx) or passing (a timeout, too many requests).
    pub fn status(status: u16, why: impl Into<String>) -> Failure {
        Failure {
            why: why.into(),
            again: match status {
                408 | 425 | 429 | 500..=599 => Again::Later,
                _ => Again::Never,
            },
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Failure {}

/// Any other error is taken as final, so nothing is ever sent over and over
/// for a reason nobody thought of.
impl From<anyhow::Error> for Failure {
    fn from(e: anyhow::Error) -> Failure {
        match e.downcast_ref::<Failure>() {
            Some(f) => Failure {
                why: format!("{e:#}"),
                again: f.again,
            },
            None => Failure {
                why: format!("{e:#}"),
                again: Again::Never,
            },
        }
    }
}

/// One service's rides on their way: which is being sent, and when to try
/// again after a failure. Rides are known by their file.
#[derive(Debug, Default)]
pub struct Queue {
    sending: HashSet<String>,
    /// Failed since the last pause: the others go first.
    tried: HashSet<String>,
    pauses: usize,
    /// No sending before this.
    not_before: Option<Instant>,
    /// The account must be connected again first.
    refused: bool,
}

/// How long to wait after each round of failures.
const PAUSES: [Duration; 5] = [
    Duration::from_secs(60),
    Duration::from_secs(2 * 60),
    Duration::from_secs(5 * 60),
    Duration::from_secs(15 * 60),
    Duration::from_secs(30 * 60),
];

impl Queue {
    /// Which of the `waiting` rides (oldest first) to send now, if any. The
    /// caller sends it, then reports back with [`Queue::arrived`] or
    /// [`Queue::failed`].
    pub fn next<'a>(
        &mut self,
        mut waiting: impl Iterator<Item = &'a str>,
        now: Instant,
    ) -> Option<&'a str> {
        if self.refused || !self.sending.is_empty() || self.not_before.is_some_and(|t| now < t) {
            return None;
        }
        let first = waiting.next()?;
        let pick = std::iter::once(first)
            .chain(waiting)
            .find(|f| !self.tried.contains(*f));
        if pick.is_none() {
            // Every one has been tried: wait a while before the next round.
            self.not_before = Some(now + PAUSES[self.pauses.min(PAUSES.len() - 1)]);
            self.pauses += 1;
            self.tried.clear();
        }
        pick
    }

    pub fn sent(&mut self, file: String) {
        self.sending.insert(file);
    }

    pub fn is_sending(&self, file: &str) -> bool {
        self.sending.contains(file)
    }

    pub fn busy(&self) -> bool {
        !self.sending.is_empty()
    }

    pub fn arrived(&mut self, file: &str) {
        self.sending.remove(file);
        // It works again: the others go straight after.
        self.tried.clear();
        self.pauses = 0;
        self.not_before = None;
    }

    pub fn failed(&mut self, file: &str, again: Again) {
        self.sending.remove(file);
        match again {
            Again::Later => {
                self.tried.insert(file.to_string());
            }
            Again::Reconnected => self.refused = true,
            Again::Never => {}
        }
    }

    /// Try again at once: the rider asked, or the account was connected.
    pub fn hurry(&mut self) {
        self.refused = false;
        self.not_before = None;
        self.tried.clear();
        self.pauses = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rides_go_one_at_a_time_oldest_first() {
        let mut q = Queue::default();
        let now = Instant::now();
        let mut waiting = vec!["a", "b"];
        assert_eq!(q.next(waiting.iter().copied(), now), Some("a"));
        q.sent("a".into());
        assert!(q.is_sending("a") && q.busy());
        assert_eq!(q.next(waiting.iter().copied(), now), None);
        q.arrived("a");
        waiting.remove(0);
        assert_eq!(q.next(waiting.iter().copied(), now), Some("b"));
        q.sent("b".into());
        q.arrived("b");
        assert_eq!(q.next(std::iter::empty(), now), None);
        assert!(!q.busy());
    }

    /// Without a connection each ride is tried once, then all wait, longer
    /// each time; a ride that fails never holds up the others.
    #[test]
    fn failures_are_tried_again_less_and_less_often() {
        let mut q = Queue::default();
        let mut now = Instant::now();
        let waiting = ["a", "b"];
        let mut tries = 0;
        let mut gaps = Vec::new();
        let mut last_round = now;
        // Two hours, looking every second.
        for _ in 0..7200 {
            now += Duration::from_secs(1);
            if let Some(f) = q.next(waiting.into_iter(), now) {
                if f == "a" {
                    gaps.push(now.duration_since(last_round).as_secs());
                    last_round = now;
                }
                tries += 1;
                q.sent(f.into());
                q.failed(f, Again::Later);
            }
        }
        assert_eq!(gaps[0], 1);
        assert!((60..=63).contains(&gaps[1]), "{gaps:?}");
        assert!((120..=123).contains(&gaps[2]), "{gaps:?}");
        assert!((1800..=1803).contains(gaps.last().unwrap()), "{gaps:?}");
        assert!(tries <= 18, "{tries}");
        // Asked for by hand: at once.
        q.hurry();
        assert_eq!(q.next(waiting.into_iter(), now), Some("a"));
    }

    #[test]
    fn a_refused_account_waits_to_be_connected() {
        let mut q = Queue::default();
        let now = Instant::now();
        q.sent("a".into());
        q.failed("a", Again::Reconnected);
        let later = now + Duration::from_secs(86_400);
        assert_eq!(q.next(["a"].into_iter(), later), None);
        q.hurry();
        assert_eq!(q.next(["a"].into_iter(), later), Some("a"));
    }

    #[test]
    fn what_kind_of_failure_it_was() {
        let kind = |e: anyhow::Error| Failure::from(e).again;
        assert_eq!(kind(Failure::later("no network").into()), Again::Later);
        assert_eq!(kind(Failure::status(503, "down").into()), Again::Later);
        assert_eq!(kind(Failure::status(429, "slow down").into()), Again::Later);
        assert_eq!(kind(Failure::status(422, "bad file").into()), Again::Never);
        assert_eq!(kind(anyhow::anyhow!("something else")), Again::Never);
        // Kept through added context, with all of the words.
        use anyhow::Context;
        let e = Err::<(), _>(anyhow::Error::from(Failure::later("no network")))
            .context("sending the ride")
            .unwrap_err();
        let f = Failure::from(e);
        assert_eq!(f.again, Again::Later);
        assert_eq!(f.why, "sending the ride: no network");
    }
}
