//! Notion client: finds a database's task properties, pulls its pages as
//! [`RemoteTask`]s and writes edits made in the app back to their pages.
//!
//! Auth is an internal integration's secret, sent as a bearer token. The
//! database must be shared with the integration (••• → Connections).

pub mod fields;
pub mod mapping;

use std::collections::BTreeMap;

use chrono::Local;
use mascot_core::RemoteTask;
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

pub use fields::{edit_properties, Choice, DateRange, Field, FieldEdit, FieldValue, Role};
pub use mapping::{Done, Mapping, Page, Schema};
use mapping::PropertySchema;

const BASE_URL: &str = "https://api.notion.com/v1";
/// Pinned API version. Newer versions (2026-12-01 on) return only the title
/// of each page unless the query lists `filter_properties`.
const API_VERSION: &str = "2025-09-03";
const PAGE_SIZE: u32 = 100;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("couldn't reach Notion: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Notion rejected the token: check it's your integration's secret")]
    Unauthorized,
    #[error("Notion can't find that database: in Notion, open it, then ••• → Connections → add your integration")]
    NotFound,
    #[error("Notion won't let the integration change that page: in your integration's settings, allow it to update content")]
    Forbidden,
    #[error("Notion is limiting requests; try again in a minute")]
    RateLimited,
    #[error("Notion error ({status}): {message}")]
    Api { status: u16, message: String },
    #[error("that doesn't look like a link to a Notion database")]
    BadLink,
    #[error("that database has no data source to read tasks from")]
    NoDataSource,
    #[error("that database has no title property")]
    NoTitle,
    #[error("that database has no checkbox or status to mark tasks done with")]
    NoDoneProperty,
    #[error("the \"{property}\" property has no option in its {group} group")]
    NoStatusOption {
        property: String,
        group: &'static str,
    },
    #[error("\"{0}\" can't be changed from the app; change it in Notion")]
    NotEditable(String),
    #[error("unexpected response from Notion: {0}")]
    Decode(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// A database, resolved to the data source its tasks are read from.
#[derive(Debug, Clone)]
pub struct Database {
    pub id: String,
    pub title: String,
    /// The first of the database's data sources.
    pub data_source_id: String,
    /// Its icon, if it has one that lasts (see [`Icon::from_value`]).
    pub icon: Option<Icon>,
}

/// A database's icon: an emoji, or a picture at a lasting link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Icon {
    Emoji(String),
    Image(String),
}

impl Icon {
    /// Reads Notion's icon object. An uploaded file's link expires within the
    /// hour, so those count as no icon.
    pub fn from_value(value: &Value) -> Option<Self> {
        let url = |kind: &str| Some(value.get(kind)?.get("url")?.as_str()?.to_owned());
        match value.get("type")?.as_str()? {
            "emoji" => Some(Self::Emoji(value.get("emoji")?.as_str()?.to_owned())),
            "external" => url("external").map(Self::Image),
            "custom_emoji" => url("custom_emoji").map(Self::Image),
            _ => None,
        }
    }
}

/// The tasks of one data source and the schema they were read with.
#[derive(Debug, Clone)]
pub struct Fetched {
    pub schema: Schema,
    pub tasks: Vec<RemoteTask>,
}

pub struct Client {
    http: reqwest::Client,
    token: String,
}

impl Client {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            token: token.into(),
        }
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{BASE_URL}{path}"))
            .bearer_auth(&self.token)
            .header("Notion-Version", API_VERSION)
    }

    async fn send<T: DeserializeOwned>(&self, req: RequestBuilder) -> Result<T> {
        let res = req.send().await?;
        let status = res.status();
        let body = res.bytes().await?;
        if status.is_success() {
            return Ok(serde_json::from_slice(&body)?);
        }
        Err(match status {
            StatusCode::UNAUTHORIZED => Error::Unauthorized,
            StatusCode::FORBIDDEN => Error::Forbidden,
            StatusCode::NOT_FOUND => Error::NotFound,
            StatusCode::TOO_MANY_REQUESTS => Error::RateLimited,
            _ => Error::Api {
                status: status.as_u16(),
                message: serde_json::from_slice::<Value>(&body)
                    .ok()
                    .and_then(|v| v.get("message")?.as_str().map(str::to_owned))
                    .unwrap_or_else(|| status.to_string()),
            },
        })
    }

    /// Looks up a database by id (see [`parse_database_id`]).
    pub async fn database(&self, id: &str) -> Result<Database> {
        #[derive(Deserialize)]
        struct Raw {
            id: String,
            #[serde(default)]
            title: Vec<RichText>,
            #[serde(default)]
            data_sources: Vec<DataSourceRef>,
            #[serde(default)]
            icon: Option<Value>,
        }
        #[derive(Deserialize)]
        struct DataSourceRef {
            id: String,
        }

        let raw: Raw = self
            .send(self.request(Method::GET, &format!("/databases/{id}")))
            .await?;
        let data_source_id = raw
            .data_sources
            .into_iter()
            .next()
            .ok_or(Error::NoDataSource)?
            .id;
        let title = raw
            .title
            .iter()
            .map(|t| t.plain_text.as_str())
            .collect::<String>();
        Ok(Database {
            id: raw.id,
            title: match title.trim() {
                "" => "Untitled".to_owned(),
                t => t.to_owned(),
            },
            data_source_id,
            icon: raw.icon.as_ref().and_then(Icon::from_value),
        })
    }

    /// Reads the data source's schema: its task properties and options.
    pub async fn schema(&self, data_source_id: &str) -> Result<Schema> {
        #[derive(Deserialize)]
        struct Raw {
            properties: BTreeMap<String, PropertySchema>,
        }

        let raw: Raw = self
            .send(self.request(Method::GET, &format!("/data_sources/{data_source_id}")))
            .await?;
        Schema::detect(&raw.properties).ok_or(Error::NoTitle)
    }

    /// Reads the data source's schema, then every page that is pending or was
    /// edited in the last week (see [`Mapping::query_filter`]).
    pub async fn fetch_tasks(&self, data_source_id: &str) -> Result<Fetched> {
        #[derive(Deserialize)]
        struct QueryPage {
            results: Vec<Value>,
            has_more: bool,
            next_cursor: Option<String>,
        }

        let schema = self.schema(data_source_id).await?;
        let mapping = &schema.mapping;

        let path = format!("/data_sources/{data_source_id}/query");
        let mut tasks = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut body = json!({ "page_size": PAGE_SIZE });
            if let Some(filter) = mapping.query_filter() {
                body["filter"] = filter;
            }
            if let Some(c) = &cursor {
                body["start_cursor"] = json!(c);
            }
            let res: QueryPage = self
                .send(self.request(Method::POST, &path).json(&body))
                .await?;
            for result in res.results {
                // Results can include child data sources; only pages are tasks.
                if result.get("object").and_then(Value::as_str) != Some("page") {
                    continue;
                }
                let page: Page = serde_json::from_value(result)?;
                tasks.push(mapping.to_remote(&page, &Local));
            }
            match res.next_cursor {
                Some(next) if res.has_more => cursor = Some(next),
                _ => break,
            }
        }
        Ok(Fetched { schema, tasks })
    }

    /// Writes `properties` (from [`Mapping::done_properties`] or
    /// [`edit_properties`]) to a page and returns the page as it is now.
    /// Needs the integration's "Update content" capability.
    pub async fn update_page(&self, page_id: &str, properties: Value) -> Result<Page> {
        let body = json!({ "properties": properties });
        self.send(
            self.request(Method::PATCH, &format!("/pages/{page_id}"))
                .json(&body),
        )
        .await
    }
}

#[derive(Deserialize)]
struct RichText {
    plain_text: String,
}

/// The web link to a page, from its id. Notion's desktop app takes these
/// links over when it's set to open them; otherwise they open in the browser.
pub fn page_url(page_id: &str) -> String {
    let compact: String = page_id.chars().filter(|c| *c != '-').collect();
    format!("https://www.notion.so/{compact}")
}

/// Extracts a database id from a Notion link (`notion.so/…/Tasks-<id>?v=…`)
/// or a bare id, with or without dashes. Returns it in dashed UUID form.
pub fn parse_database_id(input: &str) -> Option<String> {
    let input = input.trim();
    // The `?v=` view id is also 32 hex digits: drop the query first.
    let path = input.split(['?', '#']).next()?;
    let last = path.trim_end_matches('/').rsplit('/').next()?;
    let compact: String = last.chars().filter(|c| *c != '-').collect();
    let hex = compact.get(compact.len().checked_sub(32)?..)?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let hex = hex.to_ascii_lowercase();
    Some(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "a8aec433-84f4-47ed-8439-0e8e42c2e089";

    #[test]
    fn parses_links_and_ids() {
        for input in [
            "https://www.notion.so/myteam/a8aec43384f447ed84390e8e42c2e089?v=0123456789abcdef0123456789abcdef",
            "https://www.notion.so/Tasks-a8aec43384f447ed84390e8e42c2e089",
            "https://www.notion.so/My-Big-Task-List-A8AEC43384F447ED84390E8E42C2E089/",
            "notion.so/myteam/Tasks-a8aec43384f447ed84390e8e42c2e089#heading",
            "a8aec43384f447ed84390e8e42c2e089",
            "  a8aec433-84f4-47ed-8439-0e8e42c2e089 ",
        ] {
            assert_eq!(parse_database_id(input).as_deref(), Some(ID), "{input}");
        }
    }

    #[test]
    fn page_url_uses_the_compact_id() {
        assert_eq!(
            page_url(ID),
            "https://www.notion.so/a8aec43384f447ed84390e8e42c2e089"
        );
    }

    #[test]
    fn reads_lasting_icons_only() {
        let icon = |v: Value| Icon::from_value(&v);
        assert_eq!(
            icon(json!({"type": "emoji", "emoji": "✅"})),
            Some(Icon::Emoji("✅".into()))
        );
        assert_eq!(
            icon(json!({"type": "external", "external": {"url": "https://x.test/i.png"}})),
            Some(Icon::Image("https://x.test/i.png".into()))
        );
        assert_eq!(
            icon(json!({"type": "file", "file": {"url": "https://s3.test/i.png", "expiry_time": "2026-12-03T00:00:00Z"}})),
            None
        );
        assert_eq!(icon(json!(null)), None);
    }

    #[test]
    fn rejects_non_ids() {
        for input in [
            "",
            "https://www.notion.so/",
            "Tasks",
            "a8aec43384f447ed84390e8e42c2e08g",
        ] {
            assert_eq!(parse_database_id(input), None, "{input}");
        }
    }
}
