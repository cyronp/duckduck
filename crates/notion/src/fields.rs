//! Every property of a Notion page as a [`Field`] the app shows and edits,
//! and the page update that writes edited fields back.
//!
//! Fields are stored with the task (as JSON) and sent to the page as they
//! are, so their serialized shape is the contract with `ui/src/lib/api.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::Error;

/// A select, multi-select or status option. `color` is Notion's name for it
/// (`default`, `gray`, `brown`, `orange`, `yellow`, `green`, `blue`, `purple`,
/// `pink` or `red`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
}

fn default_color() -> String {
    "default".into()
}

/// A date or date range as Notion writes it: `2026-12-03` for a day, or
/// RFC 3339 for a time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateRange {
    pub start: String,
    #[serde(default)]
    pub end: Option<String>,
}

/// What the app uses a property for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Title,
    Description,
    Start,
    Due,
    Done,
}

/// One property of a page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub role: Option<Role>,
    /// False for what Notion computes (formulas, rollups, timestamps) and for
    /// what the app can't pick values for (people, relations, files).
    pub editable: bool,
    #[serde(flatten)]
    pub value: FieldValue,
}

/// A property's value, tagged with its Notion type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FieldValue {
    Title { text: String },
    RichText { text: String },
    Number { number: Option<f64> },
    Select { option: Option<Choice> },
    MultiSelect { options: Vec<Choice> },
    Status { option: Option<Choice> },
    Date { date: Option<DateRange> },
    Checkbox { checked: bool },
    Url { text: Option<String> },
    Email { text: Option<String> },
    PhoneNumber { text: Option<String> },
    /// Only shown, as text: people, relations, files, ids and rollup lists.
    Other { text: String },
}

/// A field's new value, as the page sends it to be saved.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FieldEdit {
    pub name: String,
    #[serde(flatten)]
    pub value: FieldValue,
}

/// The page's properties as fields, in name order. Kinds with nothing to show
/// (buttons, verification) are left out.
pub fn read_fields(
    properties: &BTreeMap<String, Value>,
    role: impl Fn(&str) -> Option<Role>,
) -> Vec<Field> {
    properties
        .iter()
        .filter_map(|(name, prop)| {
            let (value, editable) = read_value(prop)?;
            Some(Field {
                name: name.clone(),
                role: role(name),
                editable,
                value,
            })
        })
        .collect()
}

/// One property value from a page, and whether the app can change it.
fn read_value(prop: &Value) -> Option<(FieldValue, bool)> {
    use FieldValue::*;
    let kind = prop.get("type")?.as_str()?;
    let body = prop.get(kind).unwrap_or(&Value::Null);
    let text = || body.as_str().map(str::to_owned);
    let value = match kind {
        "title" => Title { text: plain_text(body) },
        "rich_text" => RichText { text: plain_text(body) },
        "number" => Number { number: body.as_f64() },
        "select" => Select { option: choice(body) },
        "status" => Status { option: choice(body) },
        "multi_select" => MultiSelect {
            options: body
                .as_array()
                .map(|items| items.iter().filter_map(choice).collect())
                .unwrap_or_default(),
        },
        "date" => Date { date: date(body) },
        "checkbox" => Checkbox { checked: body.as_bool().unwrap_or(false) },
        "url" => Url { text: text() },
        "email" => Email { text: text() },
        "phone_number" => PhoneNumber { text: text() },
        // Everything below is computed by Notion or not editable here.
        "created_time" | "last_edited_time" => {
            return Some((Date { date: text().map(|start| DateRange { start, end: None }) }, false))
        }
        "formula" | "rollup" => return Some((computed(body)?, false)),
        "people" => return Some((Other { text: people(body) }, false)),
        "created_by" | "last_edited_by" => {
            let name = body.get("name").and_then(Value::as_str).unwrap_or("someone");
            return Some((Other { text: name.to_owned() }, false));
        }
        "relation" => {
            let n = body.as_array().map_or(0, Vec::len);
            return Some((Other { text: count(n, "linked page", "linked pages") }, false));
        }
        "files" => {
            let names: Vec<&str> = body
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f.get("name").and_then(Value::as_str))
                .collect();
            return Some((Other { text: names.join(", ") }, false));
        }
        "unique_id" => {
            let number = body.get("number").and_then(Value::as_i64)?;
            let text = match body.get("prefix").and_then(Value::as_str) {
                Some(prefix) => format!("{prefix}-{number}"),
                None => number.to_string(),
            };
            return Some((Other { text }, false));
        }
        _ => return None,
    };
    Some((value, true))
}

/// A formula's or rollup's result.
fn computed(body: &Value) -> Option<FieldValue> {
    use FieldValue::*;
    let kind = body.get("type")?.as_str()?;
    let value = body.get(kind).unwrap_or(&Value::Null);
    Some(match kind {
        "string" => RichText {
            text: value.as_str().unwrap_or_default().to_owned(),
        },
        "number" => Number { number: value.as_f64() },
        "boolean" => Checkbox {
            checked: value.as_bool().unwrap_or(false),
        },
        "date" => Date { date: date(value) },
        "array" => Other {
            text: count(value.as_array().map_or(0, Vec::len), "item", "items"),
        },
        _ => return None,
    })
}

/// The plain text of a rich text array (a title or text property's value).
pub(crate) fn plain_text(parts: &Value) -> String {
    parts
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p.get("plain_text").and_then(Value::as_str))
        .collect()
}

fn choice(value: &Value) -> Option<Choice> {
    serde_json::from_value(value.clone()).ok()
}

fn date(value: &Value) -> Option<DateRange> {
    serde_json::from_value(value.clone()).ok()
}

/// Names of the people in a people property; people the integration can't
/// see the names of are counted instead.
fn people(body: &Value) -> String {
    let all = body.as_array().map(Vec::as_slice).unwrap_or_default();
    let names: Vec<&str> = all
        .iter()
        .filter_map(|p| p.get("name").and_then(Value::as_str))
        .collect();
    match all.len() - names.len() {
        0 => names.join(", "),
        _ if names.is_empty() => count(all.len(), "person", "people"),
        hidden => format!("{}, +{hidden}", names.join(", ")),
    }
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The `properties` of a page update that writes `edits`.
pub fn edit_properties(edits: &[FieldEdit]) -> Result<Value, Error> {
    let mut properties = Map::new();
    for edit in edits {
        properties.insert(edit.name.clone(), property_value(&edit.name, &edit.value)?);
    }
    Ok(Value::Object(properties))
}

fn property_value(name: &str, value: &FieldValue) -> Result<Value, Error> {
    use FieldValue::*;
    let id = |o: &Choice| json!({ "id": o.id });
    let blank_is_none = |text: &Option<String>| {
        text.as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    Ok(match value {
        Title { text } => json!({ "title": rich_text(text) }),
        RichText { text } => json!({ "rich_text": rich_text(text) }),
        Number { number } => json!({ "number": number }),
        Select { option } => json!({ "select": option.as_ref().map(id) }),
        Status { option } => json!({ "status": option.as_ref().map(id) }),
        MultiSelect { options } => {
            json!({ "multi_select": options.iter().map(id).collect::<Vec<_>>() })
        }
        Date { date } => json!({
            "date": date.as_ref().map(|d| json!({ "start": d.start, "end": d.end }))
        }),
        Checkbox { checked } => json!({ "checkbox": checked }),
        Url { text } => json!({ "url": blank_is_none(text) }),
        Email { text } => json!({ "email": blank_is_none(text) }),
        PhoneNumber { text } => json!({ "phone_number": blank_is_none(text) }),
        Other { .. } => return Err(Error::NotEditable(name.to_owned())),
    })
}

/// Text as a rich text array, in pieces under Notion's 2000-character limit
/// per piece (which counts UTF-16 units, hence the margin). Formatting is
/// not kept: the app edits plain text.
fn rich_text(text: &str) -> Vec<Value> {
    let chars: Vec<char> = text.chars().collect();
    chars
        .chunks(1800)
        .map(|piece| json!({ "type": "text", "text": { "content": piece.iter().collect::<String>() } }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(value: Value) -> BTreeMap<String, Value> {
        serde_json::from_value(value).unwrap()
    }

    fn values(value: Value) -> BTreeMap<String, (FieldValue, bool)> {
        read_fields(&props(value), |_| None)
            .into_iter()
            .map(|f| (f.name, (f.value, f.editable)))
            .collect()
    }

    #[test]
    fn reads_editable_kinds() {
        let v = values(json!({
            "Points": { "type": "number", "number": 3.5 },
            "Priority": { "type": "select", "select": { "id": "p1", "name": "High", "color": "red" } },
            "Tags": { "type": "multi_select", "multi_select": [
                { "id": "t1", "name": "work", "color": "blue" },
                { "id": "t2", "name": "q4" }
            ] },
            "When": { "type": "date", "date": { "start": "2026-11-30", "end": "2026-12-02", "time_zone": null } },
            "Link": { "type": "url", "url": null },
            "Flag": { "type": "checkbox", "checkbox": true }
        }));
        assert_eq!(v["Points"], (FieldValue::Number { number: Some(3.5) }, true));
        let FieldValue::MultiSelect { options } = &v["Tags"].0 else { panic!() };
        assert_eq!(options[1].color, "default");
        assert_eq!(
            v["When"].0,
            FieldValue::Date {
                date: Some(DateRange { start: "2026-11-30".into(), end: Some("2026-12-02".into()) })
            }
        );
        assert_eq!(v["Link"].0, FieldValue::Url { text: None });
        assert_eq!(v["Flag"].0, FieldValue::Checkbox { checked: true });
    }

    #[test]
    fn reads_computed_kinds_as_read_only() {
        let v = values(json!({
            "Score": { "type": "formula", "formula": { "type": "number", "number": 7 } },
            "Owner": { "type": "people", "people": [{ "object": "user", "id": "u1", "name": "Ana" }, { "object": "user", "id": "u2" }] },
            "Blocked by": { "type": "relation", "relation": [{ "id": "a" }, { "id": "b" }], "has_more": false },
            "ID": { "type": "unique_id", "unique_id": { "prefix": "TASK", "number": 12 } },
            "Created": { "type": "created_time", "created_time": "2026-11-01T10:00:00.000Z" },
            "Go": { "type": "button", "button": {} }
        }));
        assert_eq!(v["Score"], (FieldValue::Number { number: Some(7.0) }, false));
        assert_eq!(v["Owner"].0, FieldValue::Other { text: "Ana, +1".into() });
        assert_eq!(v["Blocked by"].0, FieldValue::Other { text: "2 linked pages".into() });
        assert_eq!(v["ID"].0, FieldValue::Other { text: "TASK-12".into() });
        assert!(matches!(&v["Created"], (FieldValue::Date { date: Some(_) }, false)));
        assert!(!v.contains_key("Go"));
    }

    #[test]
    fn fields_serialize_flat() {
        let field = Field {
            name: "Priority".into(),
            role: None,
            editable: true,
            value: FieldValue::Select {
                option: Some(Choice { id: "p1".into(), name: "High".into(), color: "red".into() }),
            },
        };
        assert_eq!(
            serde_json::to_value(&field).unwrap(),
            json!({
                "name": "Priority", "role": null, "editable": true, "type": "select",
                "option": { "id": "p1", "name": "High", "color": "red" }
            })
        );
    }

    fn edit(value: Value) -> FieldEdit {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn builds_a_page_update() {
        let edits = [
            edit(json!({ "name": "Name", "type": "title", "text": "New title" })),
            edit(json!({ "name": "Priority", "type": "select", "option": null })),
            edit(json!({ "name": "Tags", "type": "multi_select", "options": [{ "id": "t1", "name": "work", "color": "blue" }] })),
            edit(json!({ "name": "When", "type": "date", "date": { "start": "2026-12-03", "end": null } })),
            edit(json!({ "name": "Link", "type": "url", "text": "  " })),
        ];
        assert_eq!(
            edit_properties(&edits).unwrap(),
            json!({
                "Name": { "title": [{ "type": "text", "text": { "content": "New title" } }] },
                "Priority": { "select": null },
                "Tags": { "multi_select": [{ "id": "t1" }] },
                "When": { "date": { "start": "2026-12-03", "end": null } },
                "Link": { "url": null }
            })
        );
    }

    #[test]
    fn takes_fields_as_the_page_sends_them() {
        // The edit form sends whole fields back, role and editable included.
        let edits: Vec<FieldEdit> = serde_json::from_value(json!([
            { "name": "Status", "role": "done", "editable": true, "type": "status",
              "option": { "id": "s3", "name": "Done", "color": "green" } },
            { "name": "Due date", "role": "due", "editable": true, "type": "date",
              "date": { "start": "2026-12-03T10:30:00-03:00", "end": null } },
            { "name": "Points", "role": null, "editable": true, "type": "number", "number": null }
        ]))
        .unwrap();
        assert_eq!(
            edit_properties(&edits).unwrap(),
            json!({
                "Status": { "status": { "id": "s3" } },
                "Due date": { "date": { "start": "2026-12-03T10:30:00-03:00", "end": null } },
                "Points": { "number": null }
            })
        );
    }

    #[test]
    fn long_text_is_split_and_empty_text_clears() {
        let long = "a".repeat(4000);
        let v = property_value("Notes", &FieldValue::RichText { text: long }).unwrap();
        assert_eq!(v["rich_text"].as_array().unwrap().len(), 3);
        let v = property_value("Notes", &FieldValue::RichText { text: String::new() }).unwrap();
        assert_eq!(v, json!({ "rich_text": [] }));
    }

    #[test]
    fn read_only_fields_cannot_be_written() {
        let edits = [edit(json!({ "name": "Owner", "type": "other", "text": "Ana" }))];
        assert!(matches!(edit_properties(&edits), Err(Error::NotEditable(n)) if n == "Owner"));
    }
}
