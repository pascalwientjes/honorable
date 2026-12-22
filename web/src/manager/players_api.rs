//! The shared player database at `/api/players` (`api/players.js`): a list of names anyone can add to or delete
//! from, with how often and when each played.

use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

const PLAYERS_URL: &str = "/api/players";

pub enum ApiError {
    /// No connection: the caller keeps the change on this device.
    Offline,
    /// The server answered with an error, in its own words when it gave some.
    Server(Option<String>),
}

#[derive(Deserialize)]
struct SavedName {
    name: String,
}

/// A name in the player database, with the number of tournaments played and the day of the last one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPlayer {
    pub name: String,
    #[serde(default)]
    pub played: u32,
    #[serde(default)]
    pub season_points: u32,
    /// `YYYY-MM-DD`, so these sort by date.
    #[serde(default)]
    pub last_played: Option<String>,
}

impl SavedPlayer {
    pub fn new(name: String) -> Self {
        Self {
            name,
            played: 0,
            season_points: 0,
            last_played: None,
        }
    }
}

/// Counts a tournament that started on `day` for `names` on this device, by the same rules as the database: once per
/// player per day, a name not saved yet is added, and `last_played` never moves back.
pub fn apply_played(saved: &mut Vec<SavedPlayer>, names: &[String], day: &str) {
    for name in names {
        let index = match saved
            .iter()
            .position(|p| p.name.to_lowercase() == name.to_lowercase())
        {
            Some(index) => index,
            None => {
                saved.push(SavedPlayer::new(name.clone()));
                saved.len() - 1
            }
        };
        let player = &mut saved[index];
        if player.last_played.as_deref() != Some(day) {
            player.played += 1;
        }
        if player.last_played.as_deref().is_none_or(|last| last < day) {
            player.last_played = Some(day.to_string());
        }
    }
    saved.sort_by_key(|p| p.name.to_lowercase());
}

/// The details list, or the plain names an older server still answers with.
#[derive(Deserialize)]
#[serde(untagged)]
enum ListEntry {
    Player(SavedPlayer),
    Name(String),
}

#[derive(Deserialize)]
struct ErrorBody {
    error: Option<String>,
}

async fn error_from(response: gloo_net::http::Response) -> ApiError {
    let message = response
        .json::<ErrorBody>()
        .await
        .ok()
        .and_then(|body| body.error);
    ApiError::Server(message)
}

pub async fn list() -> Result<Vec<SavedPlayer>, ApiError> {
    let response = Request::get(&format!("{PLAYERS_URL}?details=1"))
        .send()
        .await
        .map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    let entries: Vec<ListEntry> = response.json().await.map_err(|_| ApiError::Server(None))?;
    Ok(entries
        .into_iter()
        .map(|entry| match entry {
            ListEntry::Player(player) => player,
            ListEntry::Name(name) => SavedPlayer::new(name),
        })
        .collect())
}

pub enum RecordError {
    /// No connection: try again later.
    Offline,
    /// The server failed: try again later.
    Retry,
    /// The server refused this report (such as a date it won't accept): sending it again won't help.
    Rejected,
}

/// Reports the players of a tournament that started on `day` (`YYYY-MM-DD`).
pub async fn record_played(day: &str, names: &[String]) -> Result<(), RecordError> {
    let request = Request::post(PLAYERS_URL)
        .json(&serde_json::json!({ "played": names, "day": day }))
        .map_err(|_| RecordError::Rejected)?;
    let response = request.send().await.map_err(|_| RecordError::Offline)?;
    match response.status() {
        200..=299 => Ok(()),
        400..=499 => Err(RecordError::Rejected),
        _ => Err(RecordError::Retry),
    }
}

/// Saves a name and returns it as the database keeps it (an existing name keeps its spelling).
pub async fn save(name: &str) -> Result<String, ApiError> {
    let request = Request::post(PLAYERS_URL)
        .json(&serde_json::json!({ "name": name }))
        .map_err(|_| ApiError::Server(None))?;
    let response = request.send().await.map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    response
        .json::<SavedName>()
        .await
        .map(|saved| saved.name)
        .map_err(|_| ApiError::Server(None))
}

pub async fn delete(name: &str) -> Result<(), ApiError> {
    let url = format!("{PLAYERS_URL}?name={}", js_sys::encode_uri_component(name));
    let response = Request::delete(&url)
        .send()
        .await
        .map_err(|_| ApiError::Offline)?;
    if !response.ok() {
        return Err(error_from(response).await);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_counts_once_per_player_and_last_played_never_moves_back() {
        let mut saved = vec![SavedPlayer {
            name: "Ahsoka".into(),
            played: 4,
            season_points: 0,
            last_played: Some("2026-12-11".into()),
        }];
        let names = vec!["ahsoka".to_string(), "Rex".to_string()];
        apply_played(&mut saved, &names, "2026-12-18");
        apply_played(&mut saved, &names, "2026-12-18");
        assert_eq!(saved[0].played, 5);
        assert_eq!(saved[0].last_played.as_deref(), Some("2026-12-18"));
        assert_eq!((saved[1].name.as_str(), saved[1].played), ("Rex", 1));

        // A report of an earlier day, sent late, still counts but keeps the latest day.
        apply_played(&mut saved, &names[..1], "2026-12-04");
        assert_eq!(saved[0].played, 6);
        assert_eq!(saved[0].last_played.as_deref(), Some("2026-12-18"));
    }

    #[test]
    fn an_older_server_answering_with_names_still_reads() {
        let entries: Vec<ListEntry> =
            serde_json::from_str(r#"["Ahsoka", {"name": "Rex", "played": 2, "lastPlayed": "2026-12-04"}, {"name": "Zeb", "played": 0, "lastPlayed": null}]"#)
                .unwrap();
        assert!(matches!(&entries[0], ListEntry::Name(n) if n == "Ahsoka"));
        assert!(
            matches!(&entries[1], ListEntry::Player(p) if p.played == 2 && p.last_played.as_deref() == Some("2026-12-04"))
        );
        assert!(matches!(&entries[2], ListEntry::Player(p) if p.last_played.is_none()));
    }
}

pub async fn archive(t: &super::tournament::Tournament) -> Result<(), RecordError> {
    let results: Vec<_> = t
        .standings()
        .iter()
        .map(|s| serde_json::json!({"name":s.name,"points":s.points}))
        .collect();
    let request = Request::post("/api/tournaments").json(&serde_json::json!({
        "id":t.session_id,"day":t.day,"startedAt":t.started_at,"revision":t.locked_rounds(),"finished":t.is_finished(),"results":results
    })).map_err(|_| RecordError::Rejected)?;
    let response = request.send().await.map_err(|_| RecordError::Offline)?;
    if response.ok() {
        Ok(())
    } else {
        Err(RecordError::Retry)
    }
}
