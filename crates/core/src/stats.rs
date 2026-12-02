//! Pure functions over a slice of tasks. Each takes `now` as a parameter so it can
//! be tested without touching the clock.

use std::cmp::Ordering;

use chrono::{DateTime, Duration, TimeZone, Timelike, Utc};

use crate::model::{Stats, Task};

/// Window before `due_at` in which a task counts as "due soon" for the mood.
pub const DUE_SOON_WINDOW: Duration = Duration::hours(2);
/// Window before `due_at` in which a "due soon" notification is sent.
pub const NOTIFY_WINDOW: Duration = Duration::minutes(15);

/// Computes the task counts the mood is based on.
///
/// `now` is generic over the time zone: the app passes `Local::now()`, tests pass
/// a fixed offset so they don't depend on the machine's time zone. "Today" and
/// "night" are evaluated in `now`'s time zone.
pub fn compute_stats<Tz: TimeZone>(tasks: &[Task], now: DateTime<Tz>) -> Stats {
    let now_utc = now.with_timezone(&Utc);
    let today = now.date_naive();
    let hour = now.hour();

    let mut stats = Stats {
        is_night: !(7..23).contains(&hour),
        ..Stats::default()
    };

    for task in tasks {
        match task.completed_at {
            Some(done) => {
                if done.with_timezone(&now.timezone()).date_naive() == today {
                    stats.done_today += 1;
                }
            }
            None => {
                stats.pending += 1;
                if let Some(due) = task.due_at {
                    if due < now_utc {
                        stats.overdue += 1;
                    } else if due <= now_utc + DUE_SOON_WINDOW {
                        stats.due_soon += 1;
                    }
                }
            }
        }
    }
    stats
}

/// The task the mascot should talk about: the pending task with the earliest
/// due date (so the most overdue one comes first), or else any pending task.
pub fn next_task(tasks: &[Task]) -> Option<&Task> {
    let pending = tasks.iter().filter(|t| !t.is_done());
    pending
        .clone()
        .filter(|t| t.due_at.is_some())
        .min_by_key(|t| t.due_at)
        .or_else(|| pending.min_by_key(|t| t.created_at))
}

/// Pending tasks whose due date falls in `[now, now + 15 min]` and that have not
/// been notified yet.
pub fn tasks_to_notify(tasks: &[Task], now: DateTime<Utc>) -> Vec<&Task> {
    tasks
        .iter()
        .filter(|t| !t.is_done() && t.notified_at.is_none())
        .filter(|t| {
            t.due_at
                .is_some_and(|due| due >= now && due <= now + NOTIFY_WINDOW)
        })
        .collect()
}

/// Orders tasks for the list: pending first (by due date, undated last), then
/// tasks completed today. Tasks completed on earlier days are left out.
pub fn display_order<Tz: TimeZone>(tasks: Vec<Task>, now: DateTime<Tz>) -> Vec<Task> {
    let today = now.date_naive();
    let mut visible: Vec<Task> = tasks
        .into_iter()
        .filter(|t| match t.completed_at {
            None => true,
            Some(done) => done.with_timezone(&now.timezone()).date_naive() == today,
        })
        .collect();

    visible.sort_by(|a, b| match (a.completed_at, b.completed_at) {
        (None, None) => cmp_due(a.due_at, b.due_at).then(a.created_at.cmp(&b.created_at)),
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(x), Some(y)) => x.cmp(&y),
    });
    visible
}

/// Earlier due dates first; tasks without a due date go last.
fn cmp_due(a: Option<DateTime<Utc>>, b: Option<DateTime<Utc>>) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use chrono::FixedOffset;

    /// A fixed UTC-3 offset, so "today" and "night" are tested away from UTC.
    pub fn tz() -> FixedOffset {
        FixedOffset::west_opt(3 * 3600).unwrap()
    }

    /// Local time on 2026-03-10 in the test time zone.
    pub fn at(h: u32, m: u32) -> DateTime<FixedOffset> {
        tz().with_ymd_and_hms(2026, 3, 10, h, m, 0).unwrap()
    }

    pub fn task(id: &str) -> Task {
        Task {
            id: id.into(),
            title: format!("Task {id}"),
            notes: None,
            due_at: None,
            completed_at: None,
            created_at: at(8, 0).with_timezone(&Utc),
            notified_at: None,
            source: "local".into(),
            external_id: None,
            start_at: None,
            properties: None,
        }
    }

    pub fn due(id: &str, due: DateTime<FixedOffset>) -> Task {
        Task {
            due_at: Some(due.with_timezone(&Utc)),
            ..task(id)
        }
    }

    pub fn done(id: &str, completed: DateTime<FixedOffset>) -> Task {
        Task {
            completed_at: Some(completed.with_timezone(&Utc)),
            ..task(id)
        }
    }

    #[test]
    fn empty_list() {
        assert_eq!(compute_stats(&[], at(12, 0)), Stats::default());
    }

    #[test]
    fn counts_pending_overdue_and_due_soon() {
        let now = at(12, 0);
        let tasks = [
            due("overdue", at(11, 0)),
            due("soon", at(13, 0)),
            due("later", at(18, 0)),
            task("undated"),
            done("done", at(9, 0)),
        ];
        let s = compute_stats(&tasks, now);
        assert_eq!(s.pending, 4);
        assert_eq!(s.overdue, 1);
        assert_eq!(s.due_soon, 1);
        assert_eq!(s.done_today, 1);
        assert!(!s.is_night);
    }

    #[test]
    fn completed_tasks_are_never_overdue() {
        let mut t = due("a", at(10, 0));
        t.completed_at = Some(at(11, 0).with_timezone(&Utc));
        let s = compute_stats(&[t], at(12, 0));
        assert_eq!((s.pending, s.overdue, s.due_soon), (0, 0, 0));
    }

    #[test]
    fn due_exactly_now_is_due_soon_not_overdue() {
        let s = compute_stats(&[due("a", at(12, 0))], at(12, 0));
        assert_eq!((s.overdue, s.due_soon), (0, 1));
    }

    #[test]
    fn one_second_late_is_overdue() {
        let now = at(12, 0) + Duration::seconds(1);
        let s = compute_stats(&[due("a", at(12, 0))], now);
        assert_eq!((s.overdue, s.due_soon), (1, 0));
    }

    #[test]
    fn two_hour_boundary_is_inclusive() {
        let now = at(12, 0);
        let edge = compute_stats(&[due("a", at(14, 0))], now);
        assert_eq!(edge.due_soon, 1);
        let past_edge = compute_stats(&[due("a", at(14, 0) + Duration::seconds(1))], now);
        assert_eq!(past_edge.due_soon, 0);
    }

    #[test]
    fn night_is_23_to_7_local() {
        let night = |h, m| compute_stats(&[], at(h, m)).is_night;
        assert!(!night(22, 59));
        assert!(night(23, 0));
        assert!(night(0, 0));
        assert!(night(6, 59));
        assert!(!night(7, 0));
    }

    #[test]
    fn done_today_uses_the_local_day() {
        let now = at(0, 30);
        // 23:59 yesterday local, which is already "today" in UTC (02:59Z).
        let yesterday = tz().with_ymd_and_hms(2026, 3, 9, 23, 59, 0).unwrap();
        let tasks = [done("yesterday", yesterday), done("today", at(0, 0))];
        assert_eq!(compute_stats(&tasks, now).done_today, 1);
    }

    #[test]
    fn done_today_resets_at_local_midnight() {
        let tasks = [done("a", at(22, 0))];
        assert_eq!(compute_stats(&tasks, at(23, 59)).done_today, 1);
        let next_day = tz().with_ymd_and_hms(2026, 3, 11, 0, 0, 0).unwrap();
        assert_eq!(compute_stats(&tasks, next_day).done_today, 0);
    }

    #[test]
    fn notify_window_is_now_to_15_min() {
        let now = at(12, 0).with_timezone(&Utc);
        let tasks = [
            due("past", at(11, 59)),
            due("now", at(12, 0)),
            due("edge", at(12, 15)),
            due("too_far", at(12, 15) + Duration::seconds(1)),
        ];
        let ids: Vec<_> = tasks_to_notify(&tasks, now)
            .iter()
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(ids, ["now", "edge"]);
    }

    #[test]
    fn notify_skips_done_and_already_notified() {
        let now = at(12, 0).with_timezone(&Utc);
        let mut notified = due("notified", at(12, 10));
        notified.notified_at = Some(now);
        let mut finished = due("finished", at(12, 10));
        finished.completed_at = Some(now);
        assert!(tasks_to_notify(&[notified, finished], now).is_empty());
    }

    #[test]
    fn next_task_prefers_earliest_due() {
        let tasks = [
            task("undated"),
            due("b", at(15, 0)),
            due("a", at(9, 0)),
            done("x", at(8, 0)),
        ];
        assert_eq!(next_task(&tasks).unwrap().id, "a");
        assert_eq!(next_task(&[task("undated")]).unwrap().id, "undated");
        assert!(next_task(&[done("x", at(8, 0))]).is_none());
    }

    #[test]
    fn display_order_pending_then_completed_today() {
        let now = at(12, 0);
        let yesterday = tz().with_ymd_and_hms(2026, 3, 9, 10, 0, 0).unwrap();
        let tasks = vec![
            done("done_late", at(11, 0)),
            task("undated"),
            done("old", yesterday),
            due("later", at(15, 0)),
            done("done_early", at(9, 0)),
            due("sooner", at(10, 0)),
        ];
        let ids: Vec<_> = display_order(tasks, now)
            .into_iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(
            ids,
            ["sooner", "later", "undated", "done_early", "done_late"]
        );
    }
}
