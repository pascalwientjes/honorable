//! "Who's playing?": every saved player as a row to check in or out, last time's players first, and one search
//! field that also adds a name that isn't on the list yet. A sheet on a phone, beside the setup on a laptop.

use leptos::html;
use leptos::prelude::*;

use super::players_api::SavedPlayer;
use super::tournament::{MIN_PLAYERS, clean_name};
use super::{Manager, SavedStatus, Sheet};
use crate::i18n::Locale;
use crate::motion::Presence;

/// The rows of the list for a search: last time's players, everyone else, and whether the search is a new name.
#[derive(Debug, PartialEq, Eq)]
pub struct Rows {
    pub last_time: Vec<SavedPlayer>,
    pub others: Vec<SavedPlayer>,
    pub new_name: Option<String>,
}

/// Splits the saved players, plus anyone checked in who isn't saved (added offline, demo players), into last
/// time's players (the latest day anyone played) and the rest, each A–Z and filtered by the search.
pub fn rows(saved: &[SavedPlayer], checked_in: &[String], query: &str) -> Rows {
    let mut everyone: Vec<SavedPlayer> = saved.to_vec();
    for name in checked_in {
        if !everyone
            .iter()
            .any(|p| p.name.to_lowercase() == name.to_lowercase())
        {
            everyone.push(SavedPlayer::new(name.clone()));
        }
    }
    everyone.sort_by_key(|p| p.name.to_lowercase());
    let latest = everyone.iter().filter_map(|p| p.last_played.clone()).max();

    let wanted = clean_name(query);
    let needle = wanted.to_lowercase();
    let matches = |p: &&SavedPlayer| needle.is_empty() || p.name.to_lowercase().contains(&needle);
    let is_last_time = |p: &SavedPlayer| latest.is_some() && p.last_played == latest;
    let exists = everyone.iter().any(|p| p.name.to_lowercase() == needle);

    Rows {
        last_time: everyone
            .iter()
            .filter(matches)
            .filter(|p| is_last_time(p))
            .cloned()
            .collect(),
        others: everyone
            .iter()
            .filter(matches)
            .filter(|p| !is_last_time(p))
            .cloned()
            .collect(),
        new_name: (!needle.is_empty() && !exists).then(|| title_case(&wanted)),
    }
}

/// "captain rex" becomes "Captain Rex"; letters already capitalised stay as typed.
pub fn title_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut start = true;
    for c in name.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = c == ' ' || c == '-';
    }
    out
}

/// "2 tables: 4 + 4", or what's missing.
pub fn table_plan(state: Manager, count: usize) -> String {
    if count < MIN_PLAYERS {
        return match (count, state.locale()) {
            (0, Locale::En) => "No tables yet".to_string(),
            (0, Locale::Nl) => "Nog geen tafels".to_string(),
            (_, Locale::En) => format!("{} more needed for a table", MIN_PLAYERS - count),
            (_, Locale::Nl) => format!("Nog {} nodig voor een tafel", MIN_PLAYERS - count),
        };
    }
    let sizes = super::tournament::table_sizes(count);
    let joined = sizes
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(" + ");
    match (sizes.len(), state.locale()) {
        (1, Locale::En) => format!("1 table of {joined}"),
        (1, Locale::Nl) => format!("1 tafel van {joined}"),
        (n, Locale::En) => format!("{n} tables: {joined}"),
        (n, Locale::Nl) => format!("{n} tafels: {joined}"),
    }
}

#[component]
pub fn CheckInList() -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let query = RwSignal::new(String::new());
    let is_open = move || state.sheet.get() == Sheet::CheckIn;
    let close_button = NodeRef::<html::Button>::new();

    // On a phone the list is a dialog: focus goes to its close button when it opens.
    Effect::new(move |_| {
        if is_open()
            && let Some(button) = close_button.get()
        {
            let _ = button.focus();
        }
    });

    let rows = Memo::new(move |_| {
        let q = query.get();
        state
            .saved_players
            .with(|saved| tournament.with(|t| rows(saved, &t.players, &q)))
    });
    let count = move || tournament.with(|t| t.players.len());
    let close = move || state.sheet.set(Sheet::None);
    // The list stays a sheet while it animates out after closing (the same time as `Presence` takes).
    let leaving = RwSignal::new(false);
    Effect::new(move |was_open: Option<bool>| {
        let open = is_open();
        if open {
            leaving.set(false);
        } else if was_open == Some(true) {
            leaving.set(true);
            set_timeout(
                move || {
                    if state.sheet.get_untracked() != Sheet::CheckIn {
                        leaving.set(false);
                    }
                },
                std::time::Duration::from_millis(200),
            );
        }
        open
    });
    // However the sheet closes (Close, Done, Escape, the backdrop), the search starts empty next time.
    Effect::new(move |_| {
        if !is_open() {
            query.set(String::new());
        }
    });
    // Turned or resized into the laptop layout, the list is a column, not a dialog any more.
    let resize = window_event_listener(leptos::ev::resize, move |_| {
        let wide = window()
            .match_media("(min-width: 960px)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        if wide && state.sheet.get_untracked() == Sheet::CheckIn {
            state.sheet.set(Sheet::None);
        }
    });
    on_cleanup(move || resize.remove());
    let add_new = move || {
        if let Some(name) = rows.with_untracked(|r| r.new_name.clone()) {
            state.add_typed_player(&name, move || query.set(String::new()));
        }
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let (single, has_new) = rows.with_untracked(|r| {
            let all: Vec<&SavedPlayer> = r.last_time.iter().chain(&r.others).collect();
            (
                (all.len() == 1).then(|| all[0].name.clone()),
                r.new_name.is_some(),
            )
        });
        // One match wins over adding a new name, so a typo doesn't end up in the shared list.
        if let Some(name) = single {
            state.toggle_player(&name);
            query.set(String::new());
        } else if has_new {
            add_new();
        }
    };
    let count_line = move || {
        let n = count();
        match (n < MIN_PLAYERS, state.locale()) {
            (true, Locale::En) => format!("{n} checked in · {} more needed", MIN_PLAYERS - n),
            (true, Locale::Nl) => format!("{n} aangemeld · nog {} nodig", MIN_PLAYERS - n),
            (false, Locale::En) => format!("{n} players checked in"),
            (false, Locale::Nl) => format!("{n} spelers aangemeld"),
        }
    };
    let status_note = move || match state.saved_status.get() {
        SavedStatus::Loading => {
            Some(state.pick("Loading saved players…", "Opgeslagen spelers laden…"))
        }
        SavedStatus::Offline => Some(state.pick(
            "Offline: the list as last loaded on this device.",
            "Offline: de lijst zoals laatst geladen op dit apparaat.",
        )),
        SavedStatus::Online => None,
    };

    view! {
        <Presence when=Signal::derive(is_open)>
            <div class="backdrop backdrop--checkin" on:click=move |_| close()></div>
        </Presence>
        <section
            class="checkin"
            class:checkin--open=is_open
            class:checkin--leaving=move || leaving.get()
            role=move || is_open().then_some("dialog")
            aria-modal=move || is_open().then_some("true")
            aria-labelledby="checkin-title"
        >
            <div class="checkin__head">
                <h2 id="checkin-title" class="checkin__title">{move || state.pick("Who's playing?", "Wie speelt er?")}</h2>
                <button
                    node_ref=close_button
                    class="icon-button icon-button--round checkin__close"
                    aria-label=move || state.pick("Close", "Sluiten")
                    on:click=move |_| close()
                >
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                </button>
            </div>
            <form class="search" on:submit=submit>
                <label class="visually-hidden" for="find-player">{move || state.pick("Search or add a player", "Zoek of voeg een speler toe")}</label>
                <svg class="search__icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-3.5-3.5"></path></svg>
                <input
                    id="find-player"
                    class="search__input"
                    maxlength="28"
                    autocomplete="off"
                    placeholder=move || state.pick("Search or add a player", "Zoek of voeg een speler toe")
                    prop:value=move || query.get()
                    on:input=move |event| query.set(event_target_value(&event))
                />
            </form>
            <div class="checkin__list">
                {move || status_note().map(|note| view! { <p class="muted muted--small checkin__note">{note}</p> })}
                <Show when=move || rows.with(|r| !r.last_time.is_empty())>
                    <h3 class="label checkin__group">{move || state.pick("Played last time", "Speelden vorige keer")}</h3>
                    <ul class="checkin__rows">
                        <For each=move || rows.with(|r| r.last_time.clone()) key=|p| (p.name.clone(), p.played, p.season_points) let:player>
                            <li><PlayerRow player=player /></li>
                        </For>
                    </ul>
                </Show>
                <Show when=move || rows.with(|r| !r.others.is_empty())>
                    <h3 class="label checkin__group">
                        {move || match rows.with(|r| r.last_time.is_empty()) {
                            true => state.pick("Players · A–Z", "Spelers · A–Z"),
                            false => state.pick("Everyone else · A–Z", "Alle anderen · A–Z"),
                        }}
                    </h3>
                    <ul class="checkin__rows">
                        <For each=move || rows.with(|r| r.others.clone()) key=|p| (p.name.clone(), p.played, p.season_points) let:player>
                            <li><PlayerRow player=player /></li>
                        </For>
                    </ul>
                </Show>
                {move || {
                    rows.with(|r| r.new_name.clone())
                        .map(|name| {
                            view! {
                                <button class="player-row player-row--new" on:click=move |_| add_new()>
                                    <span class="player-row__box" aria-hidden="true">
                                        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"><path d="M12 5v14M5 12h14"></path></svg>
                                    </span>
                                    <span class="player-row__name">
                                        {match state.locale() {
                                            Locale::En => format!("Add “{name}” as a new player"),
                                            Locale::Nl => format!("“{name}” toevoegen als nieuwe speler"),
                                        }}
                                    </span>
                                </button>
                                <p class="muted muted--small checkin__note">
                                    {state.pick(
                                        "Saved to the shared player list, so it's here next time.",
                                        "Komt in de gedeelde spelerslijst, zodat de naam er volgende keer staat.",
                                    )}
                                </p>
                            }
                        })
                }}
            </div>
            <div class="checkin__bar">
                <div class="checkin__count">
                    <strong class:checkin__short=move || count() < MIN_PLAYERS>{count_line}</strong>
                    <span class="muted">{move || table_plan(state, count())}</span>
                </div>
                <button class="primary checkin__done" on:click=move |_| close()>
                    {move || state.pick("Done", "Klaar")}
                </button>
            </div>
        </section>
    }
}

#[component]
fn PlayerRow(player: SavedPlayer) -> impl IntoView {
    let state = expect_context::<Manager>();
    let name = player.name.clone();
    let is_in = {
        let name = name.clone();
        move || state.tournament.with(|t| t.has_player(&name))
    };
    let meta = match player.played {
        0 => None,
        n => Some(format!("{n}×")),
    };
    let label = player.name.clone();
    view! {
        <button
            class="player-row"
            class:player-row--in=is_in.clone()
            aria-pressed=move || is_in().to_string()
            on:click=move |_| state.toggle_player(&name)
        >
            <span class="player-row__box" aria-hidden="true">
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.4"><path d="M5 12l5 5 9-10"></path></svg>
            </span>
            <span class="player-row__name">{label}</span>
            <span class="player-row__meta">{move || match state.locale() {
                Locale::En => format!("{} season pts", player.season_points),
                Locale::Nl => format!("{} seizoenspunten", player.season_points),
            }}</span>
            {meta.map(|text| {
                let played = player.played;
                view! {
                    <span class="player-row__meta" aria-label=move || match state.locale() {
                        Locale::En => format!("played {played} times"),
                        Locale::Nl => format!("{played} keer gespeeld"),
                    }>{text}</span>
                }
            })}
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(name: &str, played: u32, last: Option<&str>) -> SavedPlayer {
        SavedPlayer {
            name: name.into(),
            played,
            season_points: 0,
            last_played: last.map(Into::into),
        }
    }

    fn names(players: &[SavedPlayer]) -> Vec<&str> {
        players.iter().map(|p| p.name.as_str()).collect()
    }

    fn database() -> Vec<SavedPlayer> {
        vec![
            saved("leia", 3, Some("2026-12-11")),
            saved("Boba", 9, Some("2026-12-04")),
            saved("Ahsoka", 14, Some("2026-12-11")),
            saved("Grogu", 0, None),
        ]
    }

    #[test]
    fn last_time_is_the_latest_day_and_both_groups_go_a_to_z() {
        let rows = rows(&database(), &[], "");
        assert_eq!(names(&rows.last_time), ["Ahsoka", "leia"]);
        assert_eq!(names(&rows.others), ["Boba", "Grogu"]);
        assert_eq!(rows.new_name, None);
    }

    #[test]
    fn without_any_history_everyone_is_in_one_group() {
        let fresh: Vec<_> = ["Zeb", "Ahsoka"].map(|n| saved(n, 0, None)).to_vec();
        let rows = rows(&fresh, &[], "");
        assert!(rows.last_time.is_empty());
        assert_eq!(names(&rows.others), ["Ahsoka", "Zeb"]);
    }

    #[test]
    fn checked_in_players_who_arent_saved_still_get_a_row() {
        let rows = rows(&database(), &["Moff Gideon".into(), "ahsoka".into()], "");
        assert_eq!(names(&rows.others), ["Boba", "Grogu", "Moff Gideon"]);
        assert_eq!(names(&rows.last_time), ["Ahsoka", "leia"]);
    }

    #[test]
    fn search_filters_and_offers_only_a_name_that_is_new() {
        let rows_a = rows(&database(), &[], "  ob ");
        assert_eq!(names(&rows_a.others), ["Boba"]);
        assert_eq!(rows_a.new_name.as_deref(), Some("Ob"));

        let exact = rows(&database(), &[], "LEIA");
        assert_eq!(names(&exact.last_time), ["leia"]);
        assert_eq!(exact.new_name, None);

        let new = rows(&database(), &[], "captain   rex");
        assert!(new.last_time.is_empty() && new.others.is_empty());
        assert_eq!(new.new_name.as_deref(), Some("Captain Rex"));
    }

    #[test]
    fn title_case_capitalises_each_word_and_keeps_the_rest() {
        assert_eq!(title_case("captain rex"), "Captain Rex");
        assert_eq!(title_case("bo-katan kryze"), "Bo-Katan Kryze");
        assert_eq!(title_case("DJ"), "DJ");
        assert_eq!(title_case("élan"), "Élan");
    }
}
