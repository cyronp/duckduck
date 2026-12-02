//! Which properties of a Notion data source hold a task's title, due date and
//! "done" state, and how a page turns into a [`RemoteTask`].
//!
//! Pure functions over the API's JSON, so they're tested without the network.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use mascot_core::RemoteTask;
use serde::Deserialize;
use serde_json::{json, Value};

/// A property in a data source's schema.
#[derive(Debug, Clone, Deserialize)]
pub struct PropertySchema {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub status: Option<StatusSchema>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StatusSchema {
    #[serde(default)]
    pub options: Vec<StatusOption>,
    #[serde(default)]
    pub groups: Vec<StatusGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct StatusOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StatusGroup {
    pub name: String,
    #[serde(default)]
    pub option_ids: Vec<String>,
}

/// How a page's "done" state is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    Checkbox(String),
    /// A status property; done when the page's option is in the "Complete" group.
    Status {
        property: String,
        complete: Vec<StatusOption>,
    },
}

/// The properties a data source's tasks are read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapping {
    pub title: String,
    pub due: Option<String>,
    pub done: Option<Done>,
}

/// Names that mark a date property as the due date, in order of preference.
const DUE_NAMES: &[&str] = &["due", "due date", "deadline", "due on", "date"];
/// Names that mark a checkbox as the "done" flag.
const DONE_NAMES: &[&str] = &["done", "completed", "complete", "finished"];

impl Mapping {
    /// Picks the title property, a due-date property and a "done" property.
    ///
    /// Due date: a date property named like [`DUE_NAMES`], else the first one.
    /// Done: a checkbox named like [`DONE_NAMES`], else a status property
    /// (preferring one named "Status"), else any checkbox. Without one, every
    /// page counts as pending.
    pub fn detect(properties: &BTreeMap<String, PropertySchema>) -> Option<Mapping> {
        let of_kind = |kind: &'static str| {
            properties
                .iter()
                .filter(move |(_, p)| p.kind == kind)
                .map(|(name, p)| (name.as_str(), p))
        };
        let named = |name: &str, names: &[&str]| {
            names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(name.trim()))
        };

        let title = of_kind("title").next()?.0.to_owned();

        let due = of_kind("date")
            .min_by_key(|(name, _)| named(name, DUE_NAMES).unwrap_or(usize::MAX))
            .map(|(name, _)| name.to_owned());

        let named_checkbox = of_kind("checkbox")
            .filter_map(|(name, _)| named(name, DONE_NAMES).map(|rank| (rank, name)))
            .min()
            .map(|(_, name)| Done::Checkbox(name.to_owned()));
        let status = || {
            of_kind("status")
                .min_by_key(|(name, _)| !name.trim().eq_ignore_ascii_case("status"))
                .map(|(name, p)| Done::Status {
                    property: name.to_owned(),
                    complete: complete_options(p),
                })
        };
        let any_checkbox = || {
            of_kind("checkbox")
                .next()
                .map(|(name, _)| Done::Checkbox(name.to_owned()))
        };
        let done = named_checkbox.or_else(status).or_else(any_checkbox);

        Some(Mapping { title, due, done })
    }

    /// The name of the "done" property, for display.
    pub fn done_name(&self) -> Option<&str> {
        match self.done.as_ref()? {
            Done::Checkbox(name) | Done::Status { property: name, .. } => Some(name),
        }
    }

    /// Pages still to do, plus pages edited in the last week so tasks done
    /// recently still show (and count for the duck). `None` means all pages.
    pub fn query_filter(&self) -> Option<Value> {
        let pending = match self.done.as_ref()? {
            Done::Checkbox(name) => json!({ "property": name, "checkbox": { "equals": false } }),
            Done::Status { complete, .. } if complete.is_empty() => return None,
            Done::Status { property, complete } => json!({
                "and": complete
                    .iter()
                    .map(|o| json!({ "property": property, "status": { "does_not_equal": o.name } }))
                    .collect::<Vec<_>>()
            }),
        };
        Some(json!({
            "or": [
                pending,
                { "timestamp": "last_edited_time", "last_edited_time": { "past_week": {} } }
            ]
        }))
    }

    /// Reads a page as a task. Done pages use their last edit as the
    /// completion time: Notion doesn't record when a task was finished.
    pub fn to_remote<Tz: TimeZone>(&self, page: &Page, tz: &Tz) -> RemoteTask {
        let prop = |name: &str| page.properties.get(name);

        let title = prop(&self.title)
            .and_then(|v| v.get("title"))
            .and_then(Value::as_array)
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|p| p.get("plain_text").and_then(Value::as_str))
                    .collect::<String>()
            })
            .unwrap_or_default();

        let due_at = self
            .due
            .as_deref()
            .and_then(prop)
            .and_then(|v| v.pointer("/date/start"))
            .and_then(Value::as_str)
            .and_then(|start| parse_due(start, tz));

        let done = match &self.done {
            None => false,
            Some(Done::Checkbox(name)) => prop(name)
                .and_then(|v| v.get("checkbox"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            Some(Done::Status { property, complete }) => prop(property)
                .and_then(|v| v.pointer("/status/id"))
                .and_then(Value::as_str)
                .is_some_and(|id| complete.iter().any(|o| o.id == id)),
        };

        RemoteTask {
            external_id: page.id.clone(),
            title: title.trim().to_owned(),
            due_at,
            completed_at: done.then_some(page.last_edited_time),
        }
    }
}

/// A page from a data source query.
#[derive(Debug, Clone, Deserialize)]
pub struct Page {
    pub id: String,
    pub last_edited_time: DateTime<Utc>,
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
}

fn complete_options(p: &PropertySchema) -> Vec<StatusOption> {
    let Some(status) = &p.status else {
        return Vec::new();
    };
    let ids: Vec<&str> = status
        .groups
        .iter()
        .filter(|g| g.name.eq_ignore_ascii_case("complete"))
        .flat_map(|g| g.option_ids.iter().map(String::as_str))
        .collect();
    status
        .options
        .iter()
        .filter(|o| ids.contains(&o.id.as_str()))
        .cloned()
        .collect()
}

/// A Notion date's `start` as a due time. A date without a time is due at the
/// end of that day in `tz`; a time without an offset is taken as `tz` time.
pub fn parse_due<Tz: TimeZone>(start: &str, tz: &Tz) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(start) {
        return Some(dt.with_timezone(&Utc));
    }
    let naive = match NaiveDate::parse_from_str(start, "%Y-%m-%d") {
        Ok(date) => date.and_time(NaiveTime::from_hms_opt(23, 59, 0)?),
        Err(_) => NaiveDateTime::parse_from_str(start, "%Y-%m-%dT%H:%M:%S%.f").ok()?,
    };
    tz.from_local_datetime(&naive)
        .earliest()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    fn schema(value: Value) -> BTreeMap<String, PropertySchema> {
        serde_json::from_value(value).unwrap()
    }

    fn brt() -> FixedOffset {
        FixedOffset::west_opt(3 * 3600).unwrap()
    }

    fn status_schema() -> Value {
        json!({
            "Name": { "id": "title", "type": "title", "title": {} },
            "Due date": { "id": "a", "type": "date", "date": {} },
            "Created": { "id": "b", "type": "date", "date": {} },
            "Status": {
                "id": "c", "type": "status",
                "status": {
                    "options": [
                        { "id": "o1", "name": "Not started", "color": "default" },
                        { "id": "o2", "name": "In progress", "color": "blue" },
                        { "id": "o3", "name": "Done", "color": "green" },
                        { "id": "o4", "name": "Archived", "color": "gray" }
                    ],
                    "groups": [
                        { "id": "g1", "name": "To-do", "option_ids": ["o1"] },
                        { "id": "g2", "name": "In progress", "option_ids": ["o2"] },
                        { "id": "g3", "name": "Complete", "option_ids": ["o3", "o4"] }
                    ]
                }
            }
        })
    }

    #[test]
    fn detects_status_database() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        assert_eq!(m.title, "Name");
        assert_eq!(m.due.as_deref(), Some("Due date"));
        assert_eq!(m.done_name(), Some("Status"));
        let Some(Done::Status { complete, .. }) = &m.done else {
            panic!("expected a status mapping")
        };
        let names: Vec<_> = complete.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["Done", "Archived"]);
    }

    #[test]
    fn prefers_a_done_checkbox_and_falls_back_to_any() {
        let mut props = status_schema();
        props["Done"] = json!({ "id": "d", "type": "checkbox", "checkbox": {} });
        let m = Mapping::detect(&schema(props)).unwrap();
        assert_eq!(m.done, Some(Done::Checkbox("Done".into())));

        let m = Mapping::detect(&schema(json!({
            "Task": { "id": "title", "type": "title", "title": {} },
            "Shipped?": { "id": "d", "type": "checkbox", "checkbox": {} },
            "When": { "id": "w", "type": "date", "date": {} }
        })))
        .unwrap();
        assert_eq!(m.done, Some(Done::Checkbox("Shipped?".into())));
        assert_eq!(m.due.as_deref(), Some("When"));
    }

    #[test]
    fn title_only_database() {
        let m = Mapping::detect(&schema(json!({
            "Name": { "id": "title", "type": "title", "title": {} }
        })))
        .unwrap();
        assert_eq!((&m.due, &m.done), (&None, &None));
        assert_eq!(m.query_filter(), None);
    }

    #[test]
    fn filter_excludes_complete_options_unless_recent() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        assert_eq!(
            m.query_filter().unwrap(),
            json!({ "or": [
                { "and": [
                    { "property": "Status", "status": { "does_not_equal": "Done" } },
                    { "property": "Status", "status": { "does_not_equal": "Archived" } }
                ] },
                { "timestamp": "last_edited_time", "last_edited_time": { "past_week": {} } }
            ] })
        );
    }

    fn page(props: Value) -> Page {
        serde_json::from_value(json!({
            "object": "page",
            "id": "59833787-2cf9-4fdf-8782-e53db20768a5",
            "last_edited_time": "2026-12-01T12:00:00.000Z",
            "in_trash": false,
            "properties": props
        }))
        .unwrap()
    }

    #[test]
    fn reads_a_page() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        let p = page(json!({
            "Name": { "type": "title", "title": [
                { "type": "text", "plain_text": "Write " },
                { "type": "text", "plain_text": "report " }
            ] },
            "Due date": { "type": "date", "date": { "start": "2026-12-03", "end": null, "time_zone": null } },
            "Status": { "type": "status", "status": { "id": "o3", "name": "Done", "color": "green" } }
        }));
        let task = m.to_remote(&p, &brt());
        assert_eq!(task.external_id, "59833787-2cf9-4fdf-8782-e53db20768a5");
        assert_eq!(task.title, "Write report");
        // End of 3 Dec in UTC-3.
        assert_eq!(
            task.due_at,
            Some(Utc.with_ymd_and_hms(2026, 12, 4, 2, 59, 0).unwrap())
        );
        assert_eq!(task.completed_at, Some(p.last_edited_time));
    }

    #[test]
    fn missing_values_mean_pending_and_undated() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        let task = m.to_remote(
            &page(json!({
                "Name": { "type": "title", "title": [] },
                "Due date": { "type": "date", "date": null },
                "Status": { "type": "status", "status": null }
            })),
            &brt(),
        );
        assert_eq!(
            (task.title.as_str(), task.due_at, task.completed_at),
            ("", None, None)
        );
    }

    #[test]
    fn parses_due_formats() {
        let utc = |h, m| Some(Utc.with_ymd_and_hms(2026, 12, 3, h, m, 0).unwrap());
        assert_eq!(
            parse_due("2026-12-03T10:30:00.000-03:00", &brt()),
            utc(13, 30)
        );
        assert_eq!(parse_due("2026-12-03T10:30:00.000Z", &brt()), utc(10, 30));
        assert_eq!(parse_due("2026-12-03T10:30:00", &brt()), utc(13, 30));
        assert_eq!(parse_due("tomorrow", &brt()), None);
    }
}
