//! Rules for the Notion import. The app crate does the requests.

use serde_json::Value;

use crate::tasks::{Task, TaskList};

pub const API: &str = "https://api.notion.com/v1";
pub const VERSION: &str = "2026-03-11";
pub const MAX_INPUT: usize = 12_000;
pub const MAX_PAGES: usize = 5;

pub const TOO_LARGE: &str = "Request too large.";
pub const MISSING: &str = "Add your Notion integration token and data source ID.";
pub const NO_READ: &str =
    "Notion could not read that database. Check the token, ID, and sharing permissions.";
pub const NO_QUERY: &str = "Notion could not query that database.";
pub const NO_CONNECT: &str = "Could not connect to Notion.";

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub source_id: String,
    pub title: String,
    pub project: String,
}

/// Trims both values. The id may only hold letters, digits and hyphens, so it cannot change the URL.
pub fn check_input<'a>(token: &'a str, id: &'a str) -> Result<(&'a str, &'a str), &'static str> {
    if token.len() + id.len() > MAX_INPUT {
        return Err(TOO_LARGE);
    }
    let (token, id) = (token.trim(), id.trim());
    if token.is_empty() || id.is_empty() {
        return Err(MISSING);
    }
    if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(NO_READ);
    }
    Ok((token, id))
}

/// The id to query: the database's first data source, or the given id.
pub fn source_id(database: &Value, given: &str) -> String {
    database["data_sources"][0]["id"]
        .as_str()
        .filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .unwrap_or(given)
        .to_owned()
}

/// Rows of one query page that have a title.
pub fn rows(page: &Value) -> Vec<Row> {
    let Some(results) = page["results"].as_array() else {
        return Vec::new();
    };
    results
        .iter()
        .filter_map(|row| {
            let props = row["properties"].as_object()?;
            let title: String = props.values().find(|p| p["type"] == "title")?["title"]
                .as_array()?
                .iter()
                .filter_map(|part| part["plain_text"].as_str())
                .collect();
            let title = title.trim().to_owned();
            let project = props
                .values()
                .find(|p| p["type"] == "select")
                .and_then(|p| p["select"]["name"].as_str())
                .unwrap_or_default();
            (!title.is_empty()).then(|| Row {
                source_id: row["id"].as_str().unwrap_or_default().to_owned(),
                title,
                project: project.to_owned(),
            })
        })
        .collect()
}

/// Adds the rows not imported before and returns how many were added. The active task is kept.
pub fn import(list: &mut TaskList, rows: Vec<Row>) -> usize {
    let active = list.active;
    let mut added = 0;
    for row in rows {
        if list.items.iter().any(|t| t.source_id == row.source_id) {
            continue;
        }
        list.add_project(&row.project);
        added += usize::from(list.save(Task {
            title: row.title,
            project: row.project.trim().to_owned(),
            note: "Imported from Notion".into(),
            estimate: 1,
            source_id: row.source_id,
            ..Task::default()
        }));
    }
    list.active = active.or(list.active);
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rows_are_mapped_and_not_imported_twice() {
        let page = json!({"results": [
            {"id": "a", "properties": {
                "Name": {"type": "title", "title": [{"plain_text": "Write "}, {"plain_text": "intro"}]},
                "Area": {"type": "select", "select": {"name": "Thesis"}}}},
            {"id": "b", "properties": {"Name": {"type": "title", "title": []}}}
        ]});
        let mut list = TaskList::default();
        assert_eq!(import(&mut list, rows(&page)), 1);
        assert_eq!(import(&mut list, rows(&page)), 0);
        assert_eq!(list.items[0].title, "Write intro");
        assert_eq!(list.projects, ["Thesis"]);
    }

    #[test]
    fn input_is_checked() {
        assert_eq!(check_input(" ", "abc"), Err(MISSING));
        assert_eq!(check_input("t", "../x"), Err(NO_READ));
        assert_eq!(check_input(&"t".repeat(MAX_INPUT), "a"), Err(TOO_LARGE));
        assert_eq!(check_input(" t ", " ab-1 "), Ok(("t", "ab-1")));
        assert_eq!(
            source_id(&json!({"data_sources": [{"id": "s1"}]}), "d"),
            "s1"
        );
        assert_eq!(source_id(&json!({}), "d"), "d");
    }
}
