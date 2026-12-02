//! Which properties of a Notion data source hold a task's title, description,
//! dates and "done" state, how a page turns into a [`RemoteTask`], and how a
//! page is marked done.
//!
//! Pure functions over the API's JSON, so they're tested without the network.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use mascot_core::RemoteTask;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::fields::{plain_text, read_fields, Choice, Role};
use crate::Error;

/// A property in a data source's schema.
#[derive(Debug, Clone, Deserialize)]
pub struct PropertySchema {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub status: Option<StatusSchema>,
    #[serde(default)]
    pub select: Option<OptionsSchema>,
    #[serde(default)]
    pub multi_select: Option<OptionsSchema>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OptionsSchema {
    #[serde(default)]
    pub options: Vec<Choice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StatusSchema {
    #[serde(default)]
    pub options: Vec<Choice>,
    #[serde(default)]
    pub groups: Vec<StatusGroup>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StatusGroup {
    pub name: String,
    #[serde(default)]
    pub option_ids: Vec<String>,
}

/// How a page's "done" state is read and written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Done {
    Checkbox(String),
    /// A status property; done when the page's option is in the "Complete"
    /// group. Checking a task off sets the first of those; unchecking it sets
    /// the first option of the "To-do" group.
    Status {
        property: String,
        complete: Vec<Choice>,
        todo: Vec<Choice>,
    },
}

/// The properties a data source's tasks are read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapping {
    pub title: String,
    pub description: Option<String>,
    pub start: Option<String>,
    pub due: Option<String>,
    pub done: Option<Done>,
}

/// What the app knows about a data source: its task properties, and the
/// options of its select, multi-select and status properties (for editing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schema {
    pub mapping: Mapping,
    pub options: BTreeMap<String, Vec<Choice>>,
}

impl Schema {
    pub fn detect(properties: &BTreeMap<String, PropertySchema>) -> Option<Schema> {
        let mapping = Mapping::detect(properties)?;
        let options = properties
            .iter()
            .filter_map(|(name, p)| {
                let options = match p.kind.as_str() {
                    "select" => p.select.as_ref()?.options.clone(),
                    "multi_select" => p.multi_select.as_ref()?.options.clone(),
                    "status" => p.status.as_ref()?.options.clone(),
                    _ => return None,
                };
                Some((name.clone(), options))
            })
            .collect();
        Some(Schema { mapping, options })
    }
}

/// Names that mark a date property as the due date, in order of preference.
const DUE_NAMES: &[&str] = &["due", "due date", "deadline", "due on", "date"];
/// Names that mark a date property as the start date.
const START_NAMES: &[&str] = &["start", "start date", "starts", "starts on", "begin", "begins"];
/// Names that mark a text property as the description.
const DESCRIPTION_NAMES: &[&str] = &["description", "notes", "summary", "details", "note"];
/// Names that mark a checkbox as the "done" flag.
const DONE_NAMES: &[&str] = &["done", "completed", "complete", "finished"];

impl Mapping {
    /// Picks the title property and, when there are some, the description,
    /// start, due-date and "done" properties.
    ///
    /// Start: a date property named like [`START_NAMES`].
    /// Due date: another date property named like [`DUE_NAMES`], else the
    /// first other one.
    /// Description: a text property named like [`DESCRIPTION_NAMES`], else
    /// the first one.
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
        let best_named = |kind: &'static str, names: &[&str]| {
            of_kind(kind)
                .filter_map(|(name, _)| named(name, names).map(|rank| (rank, name)))
                .min()
                .map(|(_, name)| name.to_owned())
        };

        let title = of_kind("title").next()?.0.to_owned();

        let start = best_named("date", START_NAMES);
        let due = of_kind("date")
            .filter(|(name, _)| Some(*name) != start.as_deref())
            .min_by_key(|(name, _)| named(name, DUE_NAMES).unwrap_or(usize::MAX))
            .map(|(name, _)| name.to_owned());

        let description = best_named("rich_text", DESCRIPTION_NAMES)
            .or_else(|| of_kind("rich_text").next().map(|(name, _)| name.to_owned()));

        let named_checkbox = best_named("checkbox", DONE_NAMES).map(Done::Checkbox);
        let status = || {
            of_kind("status")
                .min_by_key(|(name, _)| !name.trim().eq_ignore_ascii_case("status"))
                .map(|(name, p)| Done::Status {
                    property: name.to_owned(),
                    complete: group_options(p, &["complete"]),
                    todo: group_options(p, &["to-do", "to do", "todo"]),
                })
        };
        let any_checkbox = || {
            of_kind("checkbox")
                .next()
                .map(|(name, _)| Done::Checkbox(name.to_owned()))
        };
        let done = named_checkbox.or_else(status).or_else(any_checkbox);

        Some(Mapping {
            title,
            description,
            start,
            due,
            done,
        })
    }

    /// The name of the "done" property, for display.
    pub fn done_name(&self) -> Option<&str> {
        match self.done.as_ref()? {
            Done::Checkbox(name) | Done::Status { property: name, .. } => Some(name),
        }
    }

    /// What the app uses the property `name` for.
    pub fn role(&self, name: &str) -> Option<Role> {
        let is = |p: &Option<String>| p.as_deref() == Some(name);
        if name == self.title {
            Some(Role::Title)
        } else if self.done_name() == Some(name) {
            Some(Role::Done)
        } else if is(&self.due) {
            Some(Role::Due)
        } else if is(&self.start) {
            Some(Role::Start)
        } else if is(&self.description) {
            Some(Role::Description)
        } else {
            None
        }
    }

    /// Pages still to do, plus pages edited in the last week so tasks done
    /// recently still show (and count for the duck). `None` means all pages.
    pub fn query_filter(&self) -> Option<Value> {
        let pending = match self.done.as_ref()? {
            Done::Checkbox(name) => json!({ "property": name, "checkbox": { "equals": false } }),
            Done::Status { complete, .. } if complete.is_empty() => return None,
            Done::Status {
                property, complete, ..
            } => json!({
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

    /// The `properties` of a page update that marks it done or not done.
    pub fn done_properties(&self, done: bool) -> Result<Value, Error> {
        match self.done.as_ref().ok_or(Error::NoDoneProperty)? {
            Done::Checkbox(name) => Ok(json!({ name: { "checkbox": done } })),
            Done::Status {
                property,
                complete,
                todo,
            } => {
                let option = if done { complete.first() } else { todo.first() };
                let option = option.ok_or(Error::NoStatusOption {
                    property: property.clone(),
                    group: if done { "Complete" } else { "To-do" },
                })?;
                Ok(json!({ property: { "status": { "id": option.id } } }))
            }
        }
    }

    /// Reads a page as a task, with all of its properties as fields. Done
    /// pages use their last edit as the completion time: Notion doesn't
    /// record when a task was finished.
    ///
    /// A due date that is a range is due at its end and starts at its start,
    /// unless there's a start property.
    pub fn to_remote<Tz: TimeZone>(&self, page: &Page, tz: &Tz) -> RemoteTask {
        let prop = |name: &str| page.properties.get(name);
        let text_of = |name: &Option<String>, kind: &str| {
            name.as_deref()
                .and_then(prop)
                .and_then(|v| v.get(kind))
                .map(plain_text)
                .unwrap_or_default()
        };
        let date_of = |name: &Option<String>, part: &str| {
            name.as_deref()
                .and_then(prop)
                .and_then(|v| v.get("date"))
                .and_then(|d| d.get(part))
                .and_then(Value::as_str)
        };

        let title = text_of(&Some(self.title.clone()), "title");
        let notes = text_of(&self.description, "rich_text");

        let due_start = date_of(&self.due, "start");
        let due_end = date_of(&self.due, "end");
        let due_at = due_end.or(due_start).and_then(|d| parse_due(d, tz));
        let start_at = match &self.start {
            Some(_) => date_of(&self.start, "start"),
            None => due_end.and(due_start),
        }
        .and_then(|d| parse_start(d, tz));

        let done = match &self.done {
            None => false,
            Some(Done::Checkbox(name)) => prop(name)
                .and_then(|v| v.get("checkbox"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            Some(Done::Status {
                property, complete, ..
            }) => prop(property)
                .and_then(|v| v.pointer("/status/id"))
                .and_then(Value::as_str)
                .is_some_and(|id| complete.iter().any(|o| o.id == id)),
        };

        let fields = read_fields(&page.properties, |name| self.role(name));

        RemoteTask {
            external_id: page.id.clone(),
            title: title.trim().to_owned(),
            notes: Some(notes.trim().to_owned()).filter(|n| !n.is_empty()),
            start_at,
            due_at,
            completed_at: done.then_some(page.last_edited_time),
            properties: serde_json::to_value(fields).ok(),
        }
    }
}

/// A page from a data source query or a page update.
#[derive(Debug, Clone, Deserialize)]
pub struct Page {
    pub id: String,
    pub last_edited_time: DateTime<Utc>,
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
}

/// The options of a status property's group named like one of `names`, in the
/// property's option order.
fn group_options(p: &PropertySchema, names: &[&str]) -> Vec<Choice> {
    let Some(status) = &p.status else {
        return Vec::new();
    };
    let ids: Vec<&str> = status
        .groups
        .iter()
        .filter(|g| names.iter().any(|n| g.name.trim().eq_ignore_ascii_case(n)))
        .flat_map(|g| g.option_ids.iter().map(String::as_str))
        .collect();
    status
        .options
        .iter()
        .filter(|o| ids.contains(&o.id.as_str()))
        .cloned()
        .collect()
}

/// A Notion date as a due time. A date without a time is due at the end of
/// that day in `tz`; a time without an offset is taken as `tz` time.
pub fn parse_due<Tz: TimeZone>(date: &str, tz: &Tz) -> Option<DateTime<Utc>> {
    parse_date(date, tz, NaiveTime::from_hms_opt(23, 59, 0)?)
}

/// A Notion date as a start time: like [`parse_due`], but a date without a
/// time starts at the beginning of that day.
pub fn parse_start<Tz: TimeZone>(date: &str, tz: &Tz) -> Option<DateTime<Utc>> {
    parse_date(date, tz, NaiveTime::MIN)
}

fn parse_date<Tz: TimeZone>(date: &str, tz: &Tz, day_time: NaiveTime) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(date) {
        return Some(dt.with_timezone(&Utc));
    }
    let naive = match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(day) => day.and_time(day_time),
        Err(_) => NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M:%S%.f").ok()?,
    };
    tz.from_local_datetime(&naive)
        .earliest()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::{Field, FieldValue};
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

    /// [`status_schema`] plus a start date, a description and a few others.
    fn full_schema() -> Value {
        let mut props = status_schema();
        props["Start date"] = json!({ "id": "s", "type": "date", "date": {} });
        props["Summary"] = json!({ "id": "x", "type": "rich_text", "rich_text": {} });
        props["Comments"] = json!({ "id": "y", "type": "rich_text", "rich_text": {} });
        props["Priority"] = json!({
            "id": "p", "type": "select",
            "select": { "options": [
                { "id": "p1", "name": "High", "color": "red" },
                { "id": "p2", "name": "Low", "color": "gray" }
            ] }
        });
        props["Tags"] = json!({
            "id": "t", "type": "multi_select",
            "multi_select": { "options": [{ "id": "t1", "name": "work", "color": "blue" }] }
        });
        props
    }

    #[test]
    fn detects_status_database() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        assert_eq!(m.title, "Name");
        assert_eq!(m.due.as_deref(), Some("Due date"));
        assert_eq!(m.done_name(), Some("Status"));
        assert_eq!((&m.start, &m.description), (&None, &None));
        let Some(Done::Status { complete, .. }) = &m.done else {
            panic!("expected a status mapping")
        };
        let names: Vec<_> = complete.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["Done", "Archived"]);
    }

    #[test]
    fn detects_start_description_and_options() {
        let s = Schema::detect(&schema(full_schema())).unwrap();
        assert_eq!(s.mapping.start.as_deref(), Some("Start date"));
        assert_eq!(s.mapping.due.as_deref(), Some("Due date"));
        assert_eq!(s.mapping.description.as_deref(), Some("Summary"));
        assert_eq!(s.mapping.role("Summary"), Some(Role::Description));
        assert_eq!(s.mapping.role("Comments"), None);
        let names = |p: &str| -> Vec<String> { s.options[p].iter().map(|o| o.name.clone()).collect() };
        assert_eq!(names("Priority"), ["High", "Low"]);
        assert_eq!(names("Tags"), ["work"]);
        assert_eq!(names("Status").len(), 4);
    }

    #[test]
    fn a_lone_start_date_is_not_the_due_date() {
        let m = Mapping::detect(&schema(json!({
            "Name": { "id": "title", "type": "title", "title": {} },
            "Start": { "id": "s", "type": "date", "date": {} }
        })))
        .unwrap();
        assert_eq!((m.start.as_deref(), m.due.as_deref()), (Some("Start"), None));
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

    #[test]
    fn done_properties_for_a_status() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        assert_eq!(
            m.done_properties(true).unwrap(),
            json!({ "Status": { "status": { "id": "o3" } } })
        );
        assert_eq!(
            m.done_properties(false).unwrap(),
            json!({ "Status": { "status": { "id": "o1" } } })
        );
    }

    #[test]
    fn done_properties_for_a_checkbox() {
        let mut props = status_schema();
        props["Done"] = json!({ "id": "d", "type": "checkbox", "checkbox": {} });
        let m = Mapping::detect(&schema(props)).unwrap();
        assert_eq!(
            m.done_properties(false).unwrap(),
            json!({ "Done": { "checkbox": false } })
        );
    }

    #[test]
    fn done_properties_need_somewhere_to_write() {
        let m = Mapping::detect(&schema(json!({
            "Name": { "id": "title", "type": "title", "title": {} }
        })))
        .unwrap();
        assert!(matches!(m.done_properties(true), Err(Error::NoDoneProperty)));

        let mut props = status_schema();
        props["Status"]["status"]["groups"][0]["option_ids"] = json!([]);
        let m = Mapping::detect(&schema(props)).unwrap();
        assert!(m.done_properties(true).is_ok());
        assert!(matches!(
            m.done_properties(false),
            Err(Error::NoStatusOption { group: "To-do", .. })
        ));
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
        assert_eq!(task.start_at, None);
        assert_eq!(task.completed_at, Some(p.last_edited_time));

        let fields: Vec<Field> = serde_json::from_value(task.properties.unwrap()).unwrap();
        let status = fields.iter().find(|f| f.name == "Status").unwrap();
        assert_eq!(status.role, Some(Role::Done));
        assert!(matches!(&status.value, FieldValue::Status { option: Some(o) } if o.color == "green"));
    }

    #[test]
    fn reads_description_and_start() {
        let m = Mapping::detect(&schema(full_schema())).unwrap();
        let task = m.to_remote(
            &page(json!({
                "Name": { "type": "title", "title": [{ "plain_text": "A" }] },
                "Summary": { "type": "rich_text", "rich_text": [{ "plain_text": " Pull the numbers. " }] },
                "Start date": { "type": "date", "date": { "start": "2026-12-01" } },
                "Due date": { "type": "date", "date": { "start": "2026-12-02T09:00:00.000-03:00", "end": null } }
            })),
            &brt(),
        );
        assert_eq!(task.notes.as_deref(), Some("Pull the numbers."));
        // Start of 1 Dec in UTC-3.
        assert_eq!(task.start_at, Some(Utc.with_ymd_and_hms(2026, 12, 1, 3, 0, 0).unwrap()));
        assert_eq!(task.due_at, Some(Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).unwrap()));
    }

    #[test]
    fn a_due_range_starts_at_its_start_and_is_due_at_its_end() {
        let m = Mapping::detect(&schema(status_schema())).unwrap();
        let task = m.to_remote(
            &page(json!({
                "Due date": { "type": "date", "date": { "start": "2026-11-30", "end": "2026-12-02" } }
            })),
            &brt(),
        );
        assert_eq!(task.start_at, Some(Utc.with_ymd_and_hms(2026, 11, 30, 3, 0, 0).unwrap()));
        assert_eq!(task.due_at, Some(Utc.with_ymd_and_hms(2026, 12, 3, 2, 59, 0).unwrap()));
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
            (task.title.as_str(), task.due_at, task.completed_at, task.notes),
            ("", None, None, None)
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
        assert_eq!(parse_start("2026-12-03", &brt()), utc(3, 0));
        assert_eq!(parse_due("tomorrow", &brt()), None);
    }
}
