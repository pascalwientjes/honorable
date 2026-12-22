//! The tournament and settings in localStorage, and the one-time carry-over from the old JavaScript manager.

use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::players_api::SavedPlayer;
use super::tournament::{MAX_ROUNDS, MIN_ROUNDS, Round, Table, Tournament, max_points};
use crate::i18n::Locale;

const TOURNAMENT_KEY: &str = "twin_suns.manager.tournament.v1";
const SETTINGS_KEY: &str = "twin_suns.manager.settings.v1";
const SAVED_PLAYERS_KEY: &str = "twin_suns.manager.saved_players.v2";
/// Names only, before play counts were kept.
const SAVED_NAMES_KEY: &str = "twin_suns.manager.saved_players.v1";
/// Tournaments whose players could not be reported yet, for lack of a connection.
const PENDING_PLAYED_KEY: &str = "twin_suns.manager.pending_played.v1";

/// Keys of the old manager. They are read, never removed: the old page may still be open somewhere.
const LEGACY_SESSION_KEY: &str = "holotable-session-v1";
const LEGACY_SAVED_PLAYERS_KEY: &str = "holotable-saved-players-v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Locale,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read_raw(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn read<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = read_raw(key)?;
    match serde_json::from_str(&raw) {
        Ok(value) => Some(value),
        Err(error) => {
            leptos::logging::warn!("Ignoring unreadable saved data under {key}: {error}");
            None
        }
    }
}

fn write<T: Serialize>(key: &str, value: &T) {
    let Some(storage) = storage() else { return };
    let Ok(json) = serde_json::to_string(value) else {
        return;
    };
    if let Err(error) = storage.set_item(key, &json) {
        leptos::logging::warn!("Could not save {key}: {error:?}");
    }
}

pub fn load_settings(browser_language: Option<String>) -> Settings {
    read(SETTINGS_KEY).unwrap_or_else(|| Settings {
        locale: browser_language
            .map(|tag| Locale::from_language_tag(&tag))
            .unwrap_or_default(),
    })
}

pub fn save_settings(settings: &Settings) {
    write(SETTINGS_KEY, settings);
}

/// The saved tournament, else a session carried over from the old manager, else `None`.
pub fn load_tournament() -> Option<Tournament> {
    read(TOURNAMENT_KEY)
        .or_else(|| read_raw(LEGACY_SESSION_KEY).and_then(|raw| tournament_from_legacy(&raw)))
}

pub fn save_tournament(tournament: &Tournament) {
    write(TOURNAMENT_KEY, tournament);
}

/// The tournament another tab just saved, when a storage event is about it.
pub fn tournament_from_storage_event(
    key: Option<String>,
    new_value: Option<String>,
) -> Option<Tournament> {
    if key.as_deref() != Some(TOURNAMENT_KEY) {
        return None;
    }
    serde_json::from_str(&new_value?).ok()
}

/// The player database as last loaded, for offline use.
pub fn load_saved_players() -> Vec<SavedPlayer> {
    read(SAVED_PLAYERS_KEY).unwrap_or_else(|| {
        read::<Vec<String>>(SAVED_NAMES_KEY)
            .or_else(|| read(LEGACY_SAVED_PLAYERS_KEY))
            .unwrap_or_default()
            .into_iter()
            .map(SavedPlayer::new)
            .collect()
    })
}

pub fn save_saved_players(players: &[SavedPlayer]) {
    write(SAVED_PLAYERS_KEY, &players);
}

/// The players of a tournament, and the day it started, waiting to be reported to the player database.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingPlayed {
    pub day: String,
    pub names: Vec<String>,
}

pub fn load_pending_played() -> Vec<PendingPlayed> {
    read(PENDING_PLAYED_KEY).unwrap_or_default()
}

pub fn save_pending_played(pending: &[PendingPlayed]) {
    write(PENDING_PLAYED_KEY, &pending);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacySession {
    #[serde(default)]
    players: Vec<LegacyPlayer>,
    #[serde(default)]
    rounds: Vec<LegacyRound>,
    round_count: Option<f64>,
    session_id: Option<String>,
    prize_order: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct LegacyPlayer {
    name: String,
}

#[derive(Deserialize)]
struct LegacyRound {
    #[serde(default)]
    tables: Vec<LegacyTable>,
    #[serde(default)]
    complete: bool,
}

#[derive(Deserialize)]
struct LegacyTable {
    #[serde(default)]
    players: Vec<String>,
    #[serde(default)]
    scores: HashMap<String, f64>,
}

/// The old manager kept players, rounds, tables and scores by name; scores count per round, so totals follow.
fn tournament_from_legacy(raw: &str) -> Option<Tournament> {
    let legacy: LegacySession = match serde_json::from_str(raw) {
        Ok(legacy) => legacy,
        Err(error) => {
            leptos::logging::warn!("Not carrying over the old manager's session: {error}");
            return None;
        }
    };
    let players: Vec<String> = legacy.players.into_iter().map(|p| p.name).collect();
    if players.is_empty() && legacy.rounds.is_empty() {
        return None;
    }
    let rounds: Vec<Round> = legacy
        .rounds
        .into_iter()
        .enumerate()
        .map(|(index, round)| Round {
            number: index as u32 + 1,
            is_locked: round.complete,
            tables: round
                .tables
                .into_iter()
                .map(|table| {
                    let max = max_points(table.players.len());
                    let scores = table
                        .players
                        .iter()
                        .map(|name| {
                            table
                                .scores
                                .get(name)
                                .map(|&v| (v.max(0.0) as u32).min(max))
                        })
                        .collect();
                    Table {
                        players: table.players,
                        scores,
                    }
                })
                .collect(),
        })
        .collect();
    let round_count = legacy
        .round_count
        .map_or(3, |count| count as u32)
        .clamp(MIN_ROUNDS, MAX_ROUNDS);
    Some(Tournament {
        session_id: legacy.session_id.unwrap_or_else(|| "HT-0000".into()),
        started_at: String::new(),
        day: String::new(),
        round_count,
        players,
        rounds,
        prize_order: legacy.prize_order,
        demo: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_over_a_running_session_from_the_old_manager() {
        let raw = r#"{"players":[{"name":"Leia","score":3,"rounds":1},{"name":"Hera","score":1,"rounds":1},
            {"name":"Jyn","score":0,"rounds":1}],
            "rounds":[{"number":1,"tables":[{"name":"Table A","players":["Hera","Leia","Jyn"],
            "scores":{"Hera":1,"Leia":3,"Jyn":0}}],"complete":true},
            {"number":2,"tables":[{"name":"Table A","players":["Leia","Hera","Jyn"],"scores":{"Leia":2}}],
            "complete":false}],"roundCount":4,"sessionId":"HT-4821"}"#;
        let tournament = tournament_from_legacy(raw).unwrap();
        assert_eq!(tournament.session_id, "HT-4821");
        assert_eq!(tournament.round_count, 4);
        assert_eq!(tournament.players, vec!["Leia", "Hera", "Jyn"]);
        assert_eq!(tournament.rounds.len(), 2);
        assert!(tournament.rounds[0].is_locked);
        assert_eq!(
            tournament.rounds[0].tables[0].scores,
            vec![Some(1), Some(3), Some(0)]
        );
        assert_eq!(
            tournament.rounds[1].tables[0].scores,
            vec![Some(2), None, None]
        );
        assert_eq!(tournament.open_round(), Some(1));
        let leader = &tournament.standings()[0];
        assert_eq!((leader.name.as_str(), leader.points), ("Leia", 3));
    }

    #[test]
    fn a_session_waiting_for_its_next_round_gets_it_seated() {
        let raw = r#"{"players":[{"name":"A"},{"name":"B"},{"name":"C"}],
            "rounds":[{"tables":[{"players":["A","B","C"],"scores":{"A":3,"B":2,"C":1}}],"complete":true}],
            "roundCount":2}"#;
        let mut tournament = tournament_from_legacy(raw).unwrap();
        tournament.continue_play(&mut |_| 0);
        assert_eq!(tournament.rounds.len(), 2);
        assert_eq!(tournament.rounds[1].tables[0].players, vec!["A", "B", "C"]);
    }

    #[test]
    fn an_empty_or_unreadable_old_session_is_ignored() {
        assert_eq!(
            tournament_from_legacy(r#"{"players":[],"rounds":[],"roundCount":3}"#),
            None
        );
        assert_eq!(tournament_from_legacy("not json"), None);
    }
}

// Durable outbox: one latest snapshot per tournament, including completed tournaments after starting a new one.
pub fn queue_archive(t: &Tournament) {
    if !t.has_started() || t.demo || t.started_at.is_empty() {
        return;
    }
    let mut pending = load_archives();
    pending.retain(|old| old.session_id != t.session_id);
    pending.push(t.clone());
    write("twin_suns.manager.archives.v1", &pending);
}
pub fn load_archives() -> Vec<Tournament> {
    read("twin_suns.manager.archives.v1").unwrap_or_default()
}
pub fn acknowledge_archive(t: &Tournament) {
    let mut pending = load_archives();
    pending.retain(|old| old != t);
    write("twin_suns.manager.archives.v1", &pending);
}
