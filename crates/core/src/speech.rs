//! What the mascot says.

use chrono::{DateTime, Duration, Utc};

use crate::model::{Stats, Task};
use crate::mood::Mood;

/// Produces the mascot's line. Callers only depend on this trait, so an
/// LLM-backed generator can replace [`TemplateSpeech`] later.
///
/// `now` is passed in (rather than read from the clock) to keep generators
/// deterministic and testable.
pub trait SpeechGenerator: Send + Sync {
    fn speak(&self, mood: Mood, stats: &Stats, next: Option<&Task>, now: DateTime<Utc>) -> String;
}

/// Picks one of a few fixed lines per mood. The pick rotates every
/// [`ROTATE_EVERY`] so the mascot doesn't flip lines on every refresh.
pub struct TemplateSpeech;

pub const ROTATE_EVERY: Duration = Duration::seconds(30);

impl SpeechGenerator for TemplateSpeech {
    fn speak(&self, mood: Mood, stats: &Stats, next: Option<&Task>, now: DateTime<Utc>) -> String {
        let title = next.map(|t| t.title.as_str()).unwrap_or("that task");
        let due = next.and_then(|t| t.due_at);
        let left = due.map(|d| format_duration(d - now)).unwrap_or_default();
        let late = due.map(|d| format_duration(now - d)).unwrap_or_default();
        let (pending, overdue, done) = (stats.pending, stats.overdue, stats.done_today);

        let lines: Vec<String> = match mood {
            Mood::Desperate => vec![
                format!(
                    "{overdue} tasks overdue! 😱 Let's start with “{title}”, it's {late} late."
                ),
                format!("Help! “{title}” is {late} late and it's not alone…"),
                format!("Deep breath. One at a time: “{title}” first. We've got this!"),
            ],
            Mood::Worried => vec![
                format!("Uh-oh, “{title}” was due {late} ago 😟"),
                format!("Hey… “{title}” is overdue. Want to tackle it now?"),
                format!("I keep thinking about “{title}”. It's {late} late!"),
            ],
            Mood::Alert => vec![
                format!("Hey! {left} left for “{title}” 😬"),
                format!("Heads up: “{title}” is due in {left}."),
                format!("Tick tock… “{title}” in {left}!"),
            ],
            Mood::Sleeping => vec![
                "Zzz… it's late. Your tasks can wait until morning 💤".into(),
                format!(
                    "*yawn* {} on the list. Tomorrow-us will handle it. Zzz…",
                    plural(pending, "task")
                ),
            ],
            Mood::Proud => vec![
                format!("{done} tasks done today! I'm so proud of you ✨"),
                format!("Look at you go! {} finished today 🥳", plural(done, "task")),
                "What a productive day! Keep it up!".into(),
            ],
            Mood::Happy if pending == 0 => vec![
                "Nothing to do! Add a task and I'll keep an eye on it 😊".into(),
                "All clear! Enjoy the calm ☀️".into(),
            ],
            Mood::Happy => vec![
                format!(
                    "All good! {} on the list, nothing urgent 😊",
                    plural(pending, "task")
                ),
                "No rush right now. Pick something small and get it done?".into(),
                format!("Next up: “{title}”. Easy does it!"),
            ],
        };

        let slot = now.timestamp().div_euclid(ROTATE_EVERY.num_seconds()) as usize;
        lines[slot % lines.len()].clone()
    }
}

/// Short human duration, sign ignored: "40 min", "2 h", "1 h 20 min", "3 d".
/// Anything under a minute reads "1 min".
pub fn format_duration(d: Duration) -> String {
    let mins = d.num_minutes().abs().max(1);
    match mins {
        m if m < 60 => format!("{m} min"),
        m if m < 24 * 60 => match (m / 60, m % 60) {
            (h, 0) => format!("{h} h"),
            (h, r) => format!("{h} h {r} min"),
        },
        m => format!("{} d", m / (24 * 60)),
    }
}

fn plural(n: u32, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 3, 10, 12, 0, 0).unwrap()
    }

    fn task(title: &str, due_in_min: i64) -> Task {
        Task {
            id: "1".into(),
            title: title.into(),
            notes: None,
            due_at: Some(now() + Duration::minutes(due_in_min)),
            completed_at: None,
            created_at: now(),
            notified_at: None,
            source: "local".into(),
            external_id: None,
            start_at: None,
            properties: None,
        }
    }

    #[test]
    fn durations() {
        assert_eq!(format_duration(Duration::seconds(20)), "1 min");
        assert_eq!(format_duration(Duration::minutes(40)), "40 min");
        assert_eq!(format_duration(Duration::minutes(120)), "2 h");
        assert_eq!(format_duration(Duration::minutes(80)), "1 h 20 min");
        assert_eq!(format_duration(Duration::days(3)), "3 d");
        assert_eq!(format_duration(Duration::minutes(-40)), "40 min");
    }

    #[test]
    fn alert_mentions_title_and_time_left() {
        let t = task("Q4 Report", 40);
        let stats = Stats {
            pending: 1,
            due_soon: 1,
            ..Stats::default()
        };
        // Try every rotation slot.
        for i in 0..3 {
            let at = now() + ROTATE_EVERY * i;
            let line = TemplateSpeech.speak(Mood::Alert, &stats, Some(&t), at);
            assert!(line.contains("Q4 Report"), "{line}");
        }
        let line = TemplateSpeech.speak(Mood::Alert, &stats, Some(&t), now());
        assert!(line.contains("40 min"), "{line}");
    }

    #[test]
    fn rotation_is_stable_within_a_slot_and_changes_across_slots() {
        let stats = Stats {
            pending: 2,
            ..Stats::default()
        };
        let t = task("x", 600);
        let a = TemplateSpeech.speak(Mood::Happy, &stats, Some(&t), now());
        let b = TemplateSpeech.speak(Mood::Happy, &stats, Some(&t), now() + Duration::seconds(29));
        let c = TemplateSpeech.speak(Mood::Happy, &stats, Some(&t), now() + ROTATE_EVERY);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn every_mood_speaks_without_a_task() {
        let stats = Stats::default();
        for mood in [
            Mood::Happy,
            Mood::Proud,
            Mood::Alert,
            Mood::Worried,
            Mood::Desperate,
            Mood::Sleeping,
        ] {
            assert!(!TemplateSpeech.speak(mood, &stats, None, now()).is_empty());
        }
    }
}
