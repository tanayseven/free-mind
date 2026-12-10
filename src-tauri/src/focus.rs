//! The focus session state machine (FR-04.x), pure: every transition takes the
//! current time, so tests drive it with a fake clock.
//!
//! ```text
//! Idle → Running ⇄ Paused → Ended(completed | stopped | interrupted)
//! ```
//!
//! Elapsed time comes from wall-clock timestamps, not a ticking counter, so
//! sleep, suspend or a killed app don't make it drift:
//! `elapsed = accumulated + (now − last_resumed_at, while running)`.

use serde::{Deserialize, Serialize};

/// Milliseconds since the Unix epoch.
pub type Millis = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Paused,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndReason {
    /// The user said they were done.
    Completed,
    /// The user stopped early.
    Stopped,
    /// Ended after the app quit or crashed mid-session.
    Interrupted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    pub status: Status,
    /// `None` for an open-ended session.
    pub planned_ms: Option<Millis>,
    pub started_at: Millis,
    /// Time run before the current stretch.
    pub accumulated_ms: Millis,
    /// Start of the current stretch, while running.
    pub last_resumed_at: Option<Millis>,
    pub ended_at: Option<Millis>,
    pub end_reason: Option<EndReason>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransitionError {
    NotRunning,
    NotPaused,
    AlreadyEnded,
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotRunning => "The session isn't running",
            Self::NotPaused => "The session isn't paused",
            Self::AlreadyEnded => "The session has already ended",
        })
    }
}

impl Clock {
    pub fn start(now: Millis, planned_ms: Option<Millis>) -> Self {
        Self {
            status: Status::Running,
            planned_ms,
            started_at: now,
            accumulated_ms: 0,
            last_resumed_at: Some(now),
            ended_at: None,
            end_reason: None,
        }
    }

    /// Time focused so far. A clock that went backwards counts as no time.
    pub fn elapsed(&self, now: Millis) -> Millis {
        let stretch = match (self.status, self.last_resumed_at) {
            (Status::Running, Some(since)) => (now - since).max(0),
            _ => 0,
        };
        self.accumulated_ms + stretch
    }

    /// When the planned time runs out, if running.
    pub fn deadline(&self) -> Option<Millis> {
        match (self.status, self.planned_ms, self.last_resumed_at) {
            (Status::Running, Some(planned), Some(since)) => {
                Some(since + planned - self.accumulated_ms)
            }
            _ => None,
        }
    }

    pub fn pause(&mut self, now: Millis) -> Result<(), TransitionError> {
        match self.status {
            Status::Running => {
                self.accumulated_ms = self.elapsed(now);
                self.last_resumed_at = None;
                self.status = Status::Paused;
                Ok(())
            }
            Status::Paused => Err(TransitionError::NotRunning),
            Status::Ended => Err(TransitionError::AlreadyEnded),
        }
    }

    pub fn resume(&mut self, now: Millis) -> Result<(), TransitionError> {
        match self.status {
            Status::Paused => {
                self.last_resumed_at = Some(now);
                self.status = Status::Running;
                Ok(())
            }
            Status::Running => Err(TransitionError::NotPaused),
            Status::Ended => Err(TransitionError::AlreadyEnded),
        }
    }

    pub fn end(&mut self, now: Millis, reason: EndReason) -> Result<(), TransitionError> {
        if self.status == Status::Ended {
            return Err(TransitionError::AlreadyEnded);
        }
        self.accumulated_ms = self.elapsed(now);
        self.last_resumed_at = None;
        self.ended_at = Some(now);
        self.end_reason = Some(reason);
        self.status = Status::Ended;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Millis = 60_000;
    const T0: Millis = 1_800_000_000_000;

    #[test]
    fn running_time_counts_from_the_start() {
        let clock = Clock::start(T0, Some(25 * MIN));
        assert_eq!(clock.elapsed(T0 + 10 * MIN), 10 * MIN);
        assert_eq!(clock.deadline(), Some(T0 + 25 * MIN));
    }

    #[test]
    fn paused_time_does_not_count() {
        let mut clock = Clock::start(T0, Some(25 * MIN));
        clock.pause(T0 + 10 * MIN).unwrap();
        assert_eq!(clock.elapsed(T0 + 40 * MIN), 10 * MIN);
        assert_eq!(clock.deadline(), None);

        clock.resume(T0 + 40 * MIN).unwrap();
        assert_eq!(clock.elapsed(T0 + 45 * MIN), 15 * MIN);
        // 10 minutes left after resuming at 40.
        assert_eq!(clock.deadline(), Some(T0 + 55 * MIN));
    }

    #[test]
    fn ending_freezes_elapsed_time() {
        let mut clock = Clock::start(T0, None);
        clock.end(T0 + 7 * MIN, EndReason::Stopped).unwrap();
        assert_eq!(clock.status, Status::Ended);
        assert_eq!(clock.elapsed(T0 + 60 * MIN), 7 * MIN);
        assert_eq!(clock.deadline(), None);
        assert_eq!(clock.ended_at, Some(T0 + 7 * MIN));
    }

    #[test]
    fn ending_while_paused_keeps_the_time_before_the_pause() {
        let mut clock = Clock::start(T0, Some(50 * MIN));
        clock.pause(T0 + 20 * MIN).unwrap();
        clock.end(T0 + 90 * MIN, EndReason::Completed).unwrap();
        assert_eq!(clock.accumulated_ms, 20 * MIN);
    }

    #[test]
    fn invalid_transitions_are_refused() {
        let mut clock = Clock::start(T0, None);
        assert_eq!(clock.resume(T0), Err(TransitionError::NotPaused));
        clock.pause(T0).unwrap();
        assert_eq!(clock.pause(T0), Err(TransitionError::NotRunning));
        clock.end(T0, EndReason::Stopped).unwrap();
        assert_eq!(clock.pause(T0), Err(TransitionError::AlreadyEnded));
        assert_eq!(clock.resume(T0), Err(TransitionError::AlreadyEnded));
        assert_eq!(
            clock.end(T0, EndReason::Completed),
            Err(TransitionError::AlreadyEnded)
        );
    }

    #[test]
    fn a_clock_going_backwards_adds_no_time() {
        let clock = Clock::start(T0, Some(MIN));
        assert_eq!(clock.elapsed(T0 - 5 * MIN), 0);
    }

    #[test]
    fn open_ended_sessions_have_no_deadline() {
        let clock = Clock::start(T0, None);
        assert_eq!(clock.deadline(), None);
        assert_eq!(clock.elapsed(T0 + 200 * MIN), 200 * MIN);
    }
}
