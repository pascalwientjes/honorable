use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::bases::{Aspect, Base, BaseSource, DEFAULT_BASE_HP, legacy_base_id_to_collector_number};
use super::game::{Game, MAX_PLAYERS, PlayerCount, TokenMode};
use crate::i18n::Locale;

const GAME_KEY: &str = "twin_suns.life_counter.game.v1";
const SETTINGS_KEY: &str = "twin_suns.life_counter.settings.v1";
const CUSTOM_BASES_KEY: &str = "twin_suns.life_counter.custom_bases.v1";
const BASES_CACHE_KEY: &str = "twin_suns.life_counter.bases_cache.v1";

/// Keys of the old JavaScript life counter, read once to carry chosen and custom bases over.
const LEGACY_GAME_KEYS: [&str; 2] = ["swu_twinsuns_v6", "swu_twinsuns_v5"];
const LEGACY_CUSTOM_BASES_KEY: &str = "swu_custom_bases_v2";
const LEGACY_CUSTOM_ID_PREFIXES: [&str; 2] = ["CUSTOM-", "FILE-"];
const CUSTOM_SET_CODE: &str = "CUSTOM";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Locale,
    pub token_mode: TokenMode,
    /// The base's card art behind its seat; off shows the base's aspect colour. Settings saved before this
    /// option existed read as off too.
    #[serde(default)]
    pub shows_base_art: bool,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = storage()?.get_item(key).ok().flatten()?;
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
        // Usually a full storage quota, for example after uploading large custom images.
        leptos::logging::warn!("Could not save {key}: {error:?}");
    }
}

fn read_raw(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn load_settings(browser_language: Option<String>) -> Settings {
    read(SETTINGS_KEY).unwrap_or_else(|| Settings {
        locale: browser_language
            .map(|tag| Locale::from_language_tag(&tag))
            .unwrap_or_default(),
        token_mode: TokenMode::default(),
        shows_base_art: false,
    })
}

pub fn save_settings(settings: &Settings) {
    write(SETTINGS_KEY, settings);
}

pub fn load_game(is_landscape: bool, now_ms: u64) -> Game {
    if let Some(mut game) = read::<Game>(GAME_KEY) {
        // Panels face the seats of the orientation the phone has now, as in the old app.
        game.apply_default_rotations(is_landscape);
        return game;
    }
    let mut game = Game::new(is_landscape, now_ms);
    if let Some(legacy) = LEGACY_GAME_KEYS.iter().find_map(|key| read_raw(key)) {
        apply_legacy_seats(&mut game, &legacy, is_landscape);
    }
    game
}

/// The game another tab just saved, when a storage event is about the saved game.
pub fn game_from_storage_event(key: Option<String>, new_value: Option<String>) -> Option<Game> {
    if key.as_deref() != Some(GAME_KEY) {
        return None;
    }
    serde_json::from_str(&new_value?).ok()
}

pub fn save_game(game: &Game) {
    write(GAME_KEY, game);
}

pub fn load_custom_bases() -> Vec<Base> {
    if let Some(bases) = read(CUSTOM_BASES_KEY) {
        return bases;
    }
    read_raw(LEGACY_CUSTOM_BASES_KEY)
        .map(|raw| parse_legacy_custom_bases(&raw))
        .unwrap_or_default()
}

pub fn save_custom_bases(bases: &[Base]) {
    write(CUSTOM_BASES_KEY, &bases);
}

pub fn load_cached_bases() -> Vec<Base> {
    read(BASES_CACHE_KEY).unwrap_or_default()
}

pub fn save_cached_bases(bases: &[Base]) {
    write(BASES_CACHE_KEY, &bases);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyGame {
    player_count: Option<usize>,
    #[serde(default)]
    players: Vec<LegacyPlayer>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyPlayer {
    base_id: Option<String>,
}

/// Keeps the player count and each seat's base from the old app; damage, tokens and the clock start fresh.
fn apply_legacy_seats(game: &mut Game, json: &str, is_landscape: bool) {
    let Ok(legacy) = serde_json::from_str::<LegacyGame>(json) else {
        return;
    };
    let count = PlayerCount::ALL
        .into_iter()
        .find(|count| Some(count.get()) == legacy.player_count);
    if let Some(count) = count {
        game.set_player_count(count, is_landscape);
    }
    for (player, legacy_player) in game
        .players
        .iter_mut()
        .zip(legacy.players)
        .take(MAX_PLAYERS)
    {
        player.base_id = legacy_player
            .base_id
            .as_deref()
            .and_then(convert_legacy_base_id);
    }
}

fn convert_legacy_base_id(legacy_id: &str) -> Option<String> {
    let is_custom = LEGACY_CUSTOM_ID_PREFIXES
        .iter()
        .any(|prefix| legacy_id.starts_with(prefix));
    match is_custom {
        true => Some(legacy_id.to_string()),
        false => legacy_base_id_to_collector_number(legacy_id),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyCustomBase {
    id: String,
    name: Option<String>,
    hp: Option<u32>,
    custom_img: Option<String>,
}

fn parse_legacy_custom_bases(json: &str) -> Vec<Base> {
    let Ok(legacy) = serde_json::from_str::<Vec<LegacyCustomBase>>(json) else {
        return Vec::new();
    };
    legacy
        .into_iter()
        .filter(|base| base.custom_img.is_some())
        .map(|base| Base {
            id: base.id,
            set_code: CUSTOM_SET_CODE.to_string(),
            name: base.name.unwrap_or_default(),
            location: None,
            aspect: Aspect::Neutral,
            hp: base.hp.unwrap_or(DEFAULT_BASE_HP),
            image_url: base.custom_img,
            source: BaseSource::Custom,
            api_uuid: None,
            effects: None,
        })
        .collect()
}

pub fn new_custom_base(id: String, name: String, hp: u32, image_url: String) -> Base {
    Base {
        id,
        set_code: CUSTOM_SET_CODE.to_string(),
        name,
        location: None,
        aspect: Aspect::Neutral,
        hp,
        image_url: Some(image_url),
        source: BaseSource::Custom,
        api_uuid: None,
        effects: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_saved_before_the_base_art_option_show_no_art() {
        let saved = serde_json::to_string(&Settings {
            locale: Locale::Nl,
            token_mode: TokenMode::Physical,
            shows_base_art: true,
        })
        .unwrap()
        .replace(",\"shows_base_art\":true", "");
        assert!(!saved.contains("shows_base_art"), "{saved}");
        let settings: Settings = serde_json::from_str(&saved).unwrap();
        assert!(!settings.shows_base_art);
        assert_eq!(settings.token_mode, TokenMode::Physical);
        assert_eq!(settings.locale, Locale::Nl);
    }

    #[test]
    fn legacy_game_keeps_count_and_bases_but_not_damage() {
        let json = r#"{"playerCount":3,"round":6,"elapsedSeconds":900,"players":[
            {"id":0,"damage":12,"baseId":"SOR-025-tarkintown"},
            {"id":1,"damage":3,"baseId":"CUSTOM-1730000000000"},
            {"id":2,"damage":0,"baseId":"P25-098"},
            {"id":3,"damage":0,"baseId":null},
            {"id":4,"damage":0}]}"#;
        let mut game = Game::new(false, 0);
        apply_legacy_seats(&mut game, json, false);
        assert_eq!(game.player_count, PlayerCount::Three);
        let ids: Vec<Option<&str>> = game.players.iter().map(|p| p.base_id.as_deref()).collect();
        assert_eq!(
            ids,
            vec![
                Some("SOR_025"),
                Some("CUSTOM-1730000000000"),
                Some("P25_098"),
                None,
                None
            ]
        );
        assert!(game.players.iter().all(|p| p.damage == 0));
        assert_eq!((game.round, game.clock.elapsed_seconds(0)), (1, 0));
    }

    #[test]
    fn unreadable_legacy_game_is_ignored() {
        let mut game = Game::new(false, 0);
        apply_legacy_seats(&mut game, "not json", false);
        assert_eq!(game, Game::new(false, 0));
    }

    #[test]
    fn legacy_custom_bases_keep_id_name_hp_and_image() {
        let json = r#"[{"id":"FILE-1","set":"CUSTOM","num":"999","name":"My base","planet":"Eigen Planeet","aspect":"Neutral","hp":28,"customImg":"data:image/png;base64,AAAA","apiImages":["data:image/png;base64,AAAA"]},
                       {"id":"CUSTOM-2","name":"Broken"}]"#;
        let bases = parse_legacy_custom_bases(json);
        assert_eq!(bases.len(), 1);
        assert_eq!(bases[0].id, "FILE-1");
        assert_eq!(bases[0].name, "My base");
        assert_eq!(bases[0].hp, 28);
        assert_eq!(bases[0].location, None);
        assert_eq!(bases[0].source, BaseSource::Custom);
    }
}
