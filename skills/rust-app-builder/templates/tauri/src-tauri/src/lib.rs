use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{State, ipc::Channel};

#[derive(Default)]
struct Notes(Mutex<Vec<String>>);

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "code", content = "message", rename_all = "camelCase")]
enum AppError {
    #[error("{0}")]
    InvalidInput(String),
    #[error("internal error")]
    Internal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewNote {
    body_text: String,
}

#[derive(Clone, Serialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
enum Progress {
    Step { done: u32, total: u32 },
    Finished,
}

// Plain Rust: testable with no window.
fn add(notes: &mut Vec<String>, body: &str) -> Result<usize, AppError> {
    let body = body.trim();
    if body.is_empty() || body.len() > 10_000 {
        return Err(AppError::InvalidInput(
            "note must be 1 to 10,000 bytes".into(),
        ));
    }
    notes.push(body.to_owned());
    Ok(notes.len())
}

#[tauri::command]
fn add_note(state: State<'_, Notes>, note: NewNote) -> Result<usize, AppError> {
    let mut notes = state.0.lock().map_err(|_| AppError::Internal)?;
    add(&mut notes, &note.body_text)
}

#[tauri::command]
async fn export_notes(on_progress: Channel<Progress>) -> Result<(), AppError> {
    let total = 3;
    for done in 1..=total {
        on_progress
            .send(Progress::Step { done, total })
            .map_err(|_| AppError::Internal)?;
    }
    on_progress
        .send(Progress::Finished)
        .map_err(|_| AppError::Internal)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Notes::default())
        .invoke_handler(tauri::generate_handler![add_note, export_notes])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_note_is_rejected_with_a_stable_code() {
        let error = add(&mut vec![], "  ").unwrap_err();
        assert_eq!(serde_json::to_value(error).unwrap()["code"], "invalidInput");
    }

    #[test]
    fn camel_case_payload_is_accepted() {
        let note: NewNote = serde_json::from_str(r#"{"bodyText":"hi"}"#).unwrap();
        assert_eq!(add(&mut vec![], &note.body_text).unwrap(), 1);
    }
}
