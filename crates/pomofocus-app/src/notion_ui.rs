//! The Notion import dialog. This is the only part of the app that uses the network, and only
//! after the user presses the import button. The token is kept in memory and never saved.

use eframe::egui;
use pomofocus_core::{
    notion::{self, Row},
    tasks::TaskList,
};
use serde_json::Value;
use std::{sync::mpsc, thread, time::Duration};

#[derive(Default)]
pub struct Notion {
    token: String,
    source: String,
    status: String,
    pending: Option<mpsc::Receiver<Result<Vec<Row>, String>>>,
}

fn read(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    fallback: &str,
) -> Result<Value, String> {
    let mut response = response.map_err(|_| notion::NO_CONNECT)?;
    let ok = response.status().is_success();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|_| notion::NO_CONNECT)?;
    let body: Value = serde_json::from_str(&text).map_err(|_| notion::NO_CONNECT)?;
    if ok {
        Ok(body)
    } else {
        Err(body["message"].as_str().unwrap_or(fallback).to_owned())
    }
}

fn fetch(token: &str, id: &str) -> Result<Vec<Row>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let auth = format!("Bearer {token}");
    let database = read(
        agent
            .get(format!("{}/databases/{id}", notion::API))
            .header("Authorization", &auth)
            .header("Notion-Version", notion::VERSION)
            .call(),
        notion::NO_READ,
    )?;
    let url = format!(
        "{}/data_sources/{}/query",
        notion::API,
        notion::source_id(&database, id)
    );
    let (mut rows, mut cursor) = (Vec::new(), None::<String>);
    for _ in 0..notion::MAX_PAGES {
        let body = match &cursor {
            Some(c) => serde_json::json!({ "start_cursor": c }),
            None => serde_json::json!({}),
        };
        let page = read(
            agent
                .post(&url)
                .header("Authorization", &auth)
                .header("Notion-Version", notion::VERSION)
                .header("Content-Type", "application/json")
                .send(body.to_string()),
            notion::NO_QUERY,
        )?;
        rows.extend(notion::rows(&page));
        cursor = page["next_cursor"].as_str().map(str::to_owned);
        if page["has_more"] != true || cursor.is_none() {
            break;
        }
    }
    Ok(rows)
}

/// Returns false once the dialog is closed, and whether tasks were added.
pub fn show(ctx: &egui::Context, state: &mut Notion, list: &mut TaskList) -> (bool, bool) {
    let mut added = false;
    if let Some(result) = state.pending.as_ref().and_then(|r| r.try_recv().ok()) {
        state.pending = None;
        state.status = match result {
            Ok(rows) => {
                let n = notion::import(list, rows);
                added = n > 0;
                format!("Imported {n} task{}.", if n == 1 { "" } else { "s" })
            }
            Err(message) => message,
        };
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("notion")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading("Import from Notion");
        ui.label("Your token is sent only to Notion and is never saved.");
        let token = ui.add(
            egui::TextEdit::singleline(&mut state.token)
                .password(true)
                .hint_text("Internal integration token"),
        );
        crate::focus::on_open(&token);
        ui.add(egui::TextEdit::singleline(&mut state.source).hint_text("Data source ID"));
        ui.label("In Notion, share the database with your integration and give it read access.");
        ui.label(&state.status);
        ui.horizontal(|ui| {
            close = ui.button("Close").clicked();
            let idle = state.pending.is_none();
            if ui
                .add_enabled(idle, egui::Button::new("Connect & import"))
                .clicked()
            {
                match notion::check_input(&state.token, &state.source) {
                    Ok((token, id)) => {
                        let (send, receive) = mpsc::channel();
                        let (token, id) = (token.to_owned(), id.to_owned());
                        // A closed dialog drops the receiver, so a late answer is ignored.
                        thread::spawn(move || send.send(fetch(&token, &id)));
                        state.pending = Some(receive);
                        state.status = "Connecting…".into();
                    }
                    Err(message) => state.status = message.into(),
                }
            }
        });
    });
    (!(close || modal.should_close()), added)
}
