//! Deterministic mood engine.

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use crate::model::Stats;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    Happy,
    Proud,
    Alert,
    Worried,
    Desperate,
    Sleeping,
}

impl Mood {
    pub fn emoji(self) -> &'static str {
        match self {
            Mood::Happy => "😊",
            Mood::Proud => "🥳",
            Mood::Alert => "😬",
            Mood::Worried => "😟",
            Mood::Desperate => "😱",
            Mood::Sleeping => "😴",
        }
    }

    /// Happy < Proud < Alert < Worried < Desperate. Sleeping is neutral and
    /// ranks with Happy.
    fn severity(self) -> u8 {
        match self {
            Mood::Happy | Mood::Sleeping => 0,
            Mood::Proud => 1,
            Mood::Alert => 2,
            Mood::Worried => 3,
            Mood::Desperate => 4,
        }
    }
}

pub fn compute_mood(s: &Stats) -> Mood {
    if s.overdue >= 3 {
        return Mood::Desperate;
    }
    if s.overdue > 0 {
        return Mood::Worried;
    }
    if s.due_soon > 0 {
        return Mood::Alert;
    }
    if s.is_night {
        return Mood::Sleeping;
    }
    if s.done_today >= 3 {
        return Mood::Proud;
    }
    Mood::Happy
}

/// How long a calmer mood has to persist before the mascot shows it.
pub const MOOD_HOLD: Duration = Duration::seconds(30);

/// Smooths the displayed mood: a worse mood shows at once, any other change
/// only after it has been the computed mood for [`MOOD_HOLD`].
#[derive(Debug, Default)]
pub struct MoodTracker {
    shown: Option<Mood>,
    /// A mood waiting to be shown, and when it was first seen.
    candidate: Option<(Mood, DateTime<Utc>)>,
}

impl MoodTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds the freshly computed mood and returns the mood to display.
    pub fn update(&mut self, computed: Mood, now: DateTime<Utc>) -> Mood {
        let shown = match self.shown {
            None => computed,
            Some(shown) if computed == shown => shown,
            Some(shown) if computed.severity() > shown.severity() => computed,
            Some(shown) => match self.candidate {
                Some((mood, since)) if mood == computed => {
                    if now - since >= MOOD_HOLD {
                        computed
                    } else {
                        return shown;
                    }
                }
                _ => {
                    self.candidate = Some((computed, now));
                    return shown;
                }
            },
        };
        self.shown = Some(shown);
        self.candidate = None;
        shown
    }

    /// When a pending calmer mood will be allowed to show, if there is one.
    pub fn settles_at(&self) -> Option<DateTime<Utc>> {
        self.candidate.map(|(_, since)| since + MOOD_HOLD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn stats(overdue: u32, due_soon: u32, done_today: u32, is_night: bool) -> Stats {
        Stats {
            pending: overdue + due_soon,
            overdue,
            due_soon,
            done_today,
            is_night,
        }
    }

    #[test]
    fn every_mood() {
        assert_eq!(compute_mood(&stats(0, 0, 0, false)), Mood::Happy);
        assert_eq!(compute_mood(&stats(0, 0, 3, false)), Mood::Proud);
        assert_eq!(compute_mood(&stats(0, 1, 0, false)), Mood::Alert);
        assert_eq!(compute_mood(&stats(1, 0, 0, false)), Mood::Worried);
        assert_eq!(compute_mood(&stats(3, 0, 0, false)), Mood::Desperate);
        assert_eq!(compute_mood(&stats(0, 0, 0, true)), Mood::Sleeping);
    }

    #[test]
    fn thresholds() {
        assert_eq!(compute_mood(&stats(2, 0, 0, false)), Mood::Worried);
        assert_eq!(compute_mood(&stats(0, 0, 2, false)), Mood::Happy);
    }

    #[test]
    fn priority_order() {
        // Overdue beats everything, including night and a productive day.
        assert_eq!(compute_mood(&stats(3, 2, 5, true)), Mood::Desperate);
        assert_eq!(compute_mood(&stats(1, 2, 5, true)), Mood::Worried);
        // Something due soon keeps the mascot awake.
        assert_eq!(compute_mood(&stats(0, 1, 5, true)), Mood::Alert);
        // Sleeping beats Proud.
        assert_eq!(compute_mood(&stats(0, 0, 5, true)), Mood::Sleeping);
    }

    fn t(secs: i64) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 3, 10, 12, 0, 0).unwrap() + Duration::seconds(secs)
    }

    #[test]
    fn tracker_first_mood_shows_immediately() {
        let mut tr = MoodTracker::new();
        assert_eq!(tr.update(Mood::Alert, t(0)), Mood::Alert);
    }

    #[test]
    fn tracker_worse_mood_shows_immediately() {
        let mut tr = MoodTracker::new();
        tr.update(Mood::Happy, t(0));
        assert_eq!(tr.update(Mood::Worried, t(1)), Mood::Worried);
        assert_eq!(tr.update(Mood::Desperate, t(2)), Mood::Desperate);
    }

    #[test]
    fn tracker_calmer_mood_waits_for_hold() {
        let mut tr = MoodTracker::new();
        tr.update(Mood::Desperate, t(0));
        assert_eq!(tr.update(Mood::Worried, t(10)), Mood::Desperate);
        assert_eq!(tr.settles_at(), Some(t(40)));
        assert_eq!(tr.update(Mood::Worried, t(39)), Mood::Desperate);
        assert_eq!(tr.update(Mood::Worried, t(40)), Mood::Worried);
        assert_eq!(tr.settles_at(), None);
    }

    #[test]
    fn tracker_resets_hold_when_candidate_changes() {
        let mut tr = MoodTracker::new();
        tr.update(Mood::Desperate, t(0));
        tr.update(Mood::Worried, t(0));
        // A different calmer mood restarts the clock.
        assert_eq!(tr.update(Mood::Happy, t(20)), Mood::Desperate);
        assert_eq!(tr.update(Mood::Happy, t(45)), Mood::Desperate);
        assert_eq!(tr.update(Mood::Happy, t(50)), Mood::Happy);
    }

    #[test]
    fn tracker_flicker_back_cancels_candidate() {
        let mut tr = MoodTracker::new();
        tr.update(Mood::Alert, t(0));
        tr.update(Mood::Happy, t(0));
        assert_eq!(tr.update(Mood::Alert, t(10)), Mood::Alert);
        // The earlier Happy candidate is gone, so the hold starts over.
        assert_eq!(tr.update(Mood::Happy, t(35)), Mood::Alert);
        assert_eq!(tr.update(Mood::Happy, t(65)), Mood::Happy);
    }

    #[test]
    fn tracker_sleeping_is_neutral() {
        let mut tr = MoodTracker::new();
        tr.update(Mood::Happy, t(0));
        // Neutral → not worse → waits.
        assert_eq!(tr.update(Mood::Sleeping, t(1)), Mood::Happy);
        assert_eq!(tr.update(Mood::Sleeping, t(31)), Mood::Sleeping);
        // Anything above neutral wakes it immediately.
        assert_eq!(tr.update(Mood::Alert, t(32)), Mood::Alert);
    }
}
