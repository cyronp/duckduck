//! What the mascot says.

use chrono::{DateTime, Duration, Utc};

use crate::lang::Lang;
use crate::model::{Stats, Task};
use crate::mood::Mood;

/// Produces the mascot's line. Callers only depend on this trait, so an
/// LLM-backed generator can replace [`TemplateSpeech`] later.
///
/// `now` is passed in (rather than read from the clock) to keep generators
/// deterministic and testable.
pub trait SpeechGenerator: Send + Sync {
    fn speak(
        &self,
        lang: Lang,
        mood: Mood,
        stats: &Stats,
        next: Option<&Task>,
        now: DateTime<Utc>,
    ) -> String;
}

/// Picks one of a few fixed lines per mood. The pick rotates every
/// [`ROTATE_EVERY`] so the mascot doesn't flip lines on every refresh.
pub struct TemplateSpeech;

pub const ROTATE_EVERY: Duration = Duration::seconds(30);

/// What the lines are filled in with.
struct Facts<'a> {
    title: &'a str,
    /// Time left until the next task is due.
    left: String,
    /// How late the next task is.
    late: String,
    pending: u32,
    overdue: u32,
    done: u32,
}

impl SpeechGenerator for TemplateSpeech {
    fn speak(
        &self,
        lang: Lang,
        mood: Mood,
        stats: &Stats,
        next: Option<&Task>,
        now: DateTime<Utc>,
    ) -> String {
        let due = next.and_then(|t| t.due_at);
        let facts = Facts {
            title: next.map(|t| t.title.as_str()).unwrap_or(match lang {
                Lang::En => "that task",
                Lang::PtBr => "aquela tarefa",
            }),
            left: due.map(|d| format_duration(d - now)).unwrap_or_default(),
            late: due.map(|d| format_duration(now - d)).unwrap_or_default(),
            pending: stats.pending,
            overdue: stats.overdue,
            done: stats.done_today,
        };
        let lines = match lang {
            Lang::En => english(mood, &facts),
            Lang::PtBr => portuguese(mood, &facts),
        };

        let slot = now.timestamp().div_euclid(ROTATE_EVERY.num_seconds()) as usize;
        lines[slot % lines.len()].clone()
    }
}

fn english(mood: Mood, f: &Facts) -> Vec<String> {
    let Facts { title, left, late, pending, overdue, done } = f;
    let tasks = |n: u32| plural(n, "task", "tasks");
    match mood {
        Mood::Desperate => vec![
            format!("{overdue} tasks overdue! 😱 Let's start with “{title}”, it's {late} late."),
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
                tasks(*pending)
            ),
        ],
        Mood::Proud => vec![
            format!("{done} tasks done today! I'm so proud of you ✨"),
            format!("Look at you go! {} finished today 🥳", tasks(*done)),
            "What a productive day! Keep it up!".into(),
        ],
        Mood::Happy if *pending == 0 => vec![
            "Nothing to do! Add a task and I'll keep an eye on it 😊".into(),
            "All clear! Enjoy the calm ☀️".into(),
        ],
        Mood::Happy => vec![
            format!("All good! {} on the list, nothing urgent 😊", tasks(*pending)),
            "No rush right now. Pick something small and get it done?".into(),
            format!("Next up: “{title}”. Easy does it!"),
        ],
    }
}

fn portuguese(mood: Mood, f: &Facts) -> Vec<String> {
    let Facts { title, left, late, pending, overdue, done } = f;
    let tasks = |n: u32| plural(n, "tarefa", "tarefas");
    match mood {
        Mood::Desperate => vec![
            format!(
                "{overdue} tarefas atrasadas! 😱 Vamos começar por “{title}”, que já tem {late} de atraso."
            ),
            format!("Socorro! “{title}” está {late} atrasada e não é a única…"),
            format!("Respira fundo. Uma de cada vez: “{title}” primeiro. A gente consegue!"),
        ],
        Mood::Worried => vec![
            format!("Ih, “{title}” venceu há {late} 😟"),
            format!("Ei… “{title}” já passou do prazo. Bora resolver agora?"),
            format!("Não paro de pensar em “{title}”. Já são {late} de atraso!"),
        ],
        Mood::Alert => vec![
            format!("Ei! Só {left} para “{title}” 😬"),
            format!("Atenção: “{title}” vence em {left}."),
            format!("Tique-taque… “{title}” em {left}!"),
        ],
        Mood::Sleeping => vec![
            "Zzz… já é tarde. Suas tarefas podem esperar até amanhã 💤".into(),
            format!(
                "*bocejo* {} na lista. Amanhã a gente resolve. Zzz…",
                tasks(*pending)
            ),
        ],
        Mood::Proud => vec![
            format!("{done} tarefas concluídas hoje! Estou muito orgulhoso de você ✨"),
            format!(
                "Olha só! {} hoje 🥳",
                plural(*done, "tarefa concluída", "tarefas concluídas")
            ),
            "Que dia produtivo! Continue assim!".into(),
        ],
        Mood::Happy if *pending == 0 => vec![
            "Nada para fazer! Adicione uma tarefa que eu fico de olho 😊".into(),
            "Tudo tranquilo! Aproveite a calmaria ☀️".into(),
        ],
        Mood::Happy => vec![
            format!("Tudo certo! {} na lista, nada urgente 😊", tasks(*pending)),
            "Sem pressa agora. Que tal escolher algo pequeno e resolver?".into(),
            format!("Próxima: “{title}”. Vai com calma!"),
        ],
    }
}

/// What the duck says when it comes out with a reminder: `title` is due in
/// `left`.
pub fn reminder_line(lang: Lang, title: &str, left: Duration) -> String {
    let left = format_duration(left);
    match lang {
        Lang::En => format!("Psst! “{title}” is due in {left} ⏰"),
        Lang::PtBr => format!("Psiu! “{title}” vence em {left} ⏰"),
    }
}

/// Short human duration, sign ignored: "40 min", "2 h", "1 h 20 min", "3 d".
/// Anything under a minute reads "1 min". The units read the same in every
/// [`Lang`].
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

/// "1 task", "3 tasks": `n` and the word for it.
pub fn plural(n: u32, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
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
    fn reminder_names_the_task_and_time_left() {
        let left = Duration::minutes(125);
        assert_eq!(
            reminder_line(Lang::En, "Q4 Report", left),
            "Psst! “Q4 Report” is due in 2 h 5 min ⏰"
        );
        assert_eq!(
            reminder_line(Lang::PtBr, "Q4 Report", left),
            "Psiu! “Q4 Report” vence em 2 h 5 min ⏰"
        );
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
        // Try every rotation slot, in every language.
        for lang in Lang::ALL {
            for i in 0..3 {
                let at = now() + ROTATE_EVERY * i;
                let line = TemplateSpeech.speak(lang, Mood::Alert, &stats, Some(&t), at);
                assert!(line.contains("Q4 Report"), "{line}");
            }
            let line = TemplateSpeech.speak(lang, Mood::Alert, &stats, Some(&t), now());
            assert!(line.contains("40 min"), "{line}");
        }
    }

    #[test]
    fn languages_differ() {
        let t = task("x", 40);
        let stats = Stats {
            pending: 1,
            ..Stats::default()
        };
        let en = TemplateSpeech.speak(Lang::En, Mood::Alert, &stats, Some(&t), now());
        let pt = TemplateSpeech.speak(Lang::PtBr, Mood::Alert, &stats, Some(&t), now());
        assert_ne!(en, pt);
    }

    #[test]
    fn rotation_is_stable_within_a_slot_and_changes_across_slots() {
        let stats = Stats {
            pending: 2,
            ..Stats::default()
        };
        let t = task("x", 600);
        let speak = |at| TemplateSpeech.speak(Lang::En, Mood::Happy, &stats, Some(&t), at);
        let a = speak(now());
        let b = speak(now() + Duration::seconds(29));
        let c = speak(now() + ROTATE_EVERY);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn every_mood_speaks_without_a_task() {
        let stats = Stats::default();
        for lang in Lang::ALL {
            for mood in [
                Mood::Happy,
                Mood::Proud,
                Mood::Alert,
                Mood::Worried,
                Mood::Desperate,
                Mood::Sleeping,
            ] {
                assert!(!TemplateSpeech.speak(lang, mood, &stats, None, now()).is_empty());
            }
        }
    }
}
