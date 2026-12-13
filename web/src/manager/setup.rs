use leptos::prelude::*;

use super::tournament::{MAX_ROUNDS, MIN_PLAYERS, MIN_ROUNDS, table_sizes};
use super::{Manager, SavedStatus};
use crate::i18n::Locale;

/// How many saved names show as suggestions under the name field.
const SUGGESTIONS: usize = 8;

#[component]
pub fn SetupView() -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let draft = RwSignal::new(String::new());
    let is_locked = move || tournament.with(|t| t.has_started());

    let rounds_hint = move || match is_locked() {
        true => state
            .pick("Locked since round 1 started", "Vast sinds ronde 1 begon")
            .to_string(),
        false => match state.locale() {
            Locale::En => format!("{MIN_ROUNDS}–{MAX_ROUNDS}, can't change once round 1 starts"),
            Locale::Nl => format!("{MIN_ROUNDS}–{MAX_ROUNDS}, ligt vast zodra ronde 1 begint"),
        },
    };
    let table_plan = move || {
        let count = tournament.with(|t| t.players.len());
        if count < MIN_PLAYERS {
            return state
                .pick("At least 3 players", "Minstens 3 spelers")
                .to_string();
        }
        let sizes = table_sizes(count);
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
    };
    let suggestions = move || {
        let query = draft.get().trim().to_lowercase();
        state.saved_players.with(|names| {
            tournament.with(|t| {
                names
                    .iter()
                    .filter(|name| !t.has_player(name))
                    .filter(|name| query.is_empty() || name.to_lowercase().contains(&query))
                    .take(SUGGESTIONS)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    };
    let saved_note = move || {
        match state.saved_status.get() {
        SavedStatus::Loading => state.pick("Loading saved players…", "Opgeslagen spelers laden…").to_string(),
        SavedStatus::Offline => state
            .pick(
                "Offline: showing names saved on this device. New names are kept here.",
                "Offline: namen van dit apparaat. Nieuwe namen worden hier bewaard.",
            )
            .to_string(),
        SavedStatus::Online => state
            .pick(
                "Dashed names come from the shared player database. A new name is saved there too.",
                "Gestippelde namen komen uit de gedeelde spelersdatabase. Een nieuwe naam komt daar ook in.",
            )
            .to_string(),
    }
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = draft.get_untracked();
        // Typing a saved name picks it rather than saving it again.
        let saved = state.saved_players.with_untracked(|names| {
            names
                .iter()
                .find(|name| name.to_lowercase() == typed.trim().to_lowercase())
                .cloned()
        });
        match saved {
            Some(name) => {
                state.add_saved_player(&name);
                draft.set(String::new());
            }
            None => state.add_typed_player(&typed, move || draft.set(String::new())),
        }
    };

    view! {
        <div class="setup">
            <section class="card card--row">
                <div class="card__text">
                    <span class="label">{move || state.pick("Rounds", "Rondes")}</span>
                    <span class="muted">{rounds_hint}</span>
                </div>
                <div class="stepper">
                    <button
                        class="icon-button"
                        disabled=is_locked
                        aria-label=move || state.pick("One round fewer", "Een ronde minder")
                        on:click=move |_| tournament.update(|t| t.set_round_count(t.round_count.saturating_sub(1)))
                    >
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true"><path d="M5 12h14"></path></svg>
                    </button>
                    <span class="stepper__value">{move || tournament.with(|t| t.round_count)}</span>
                    <button
                        class="icon-button"
                        disabled=is_locked
                        aria-label=move || state.pick("One round more", "Een ronde meer")
                        on:click=move |_| tournament.update(|t| t.set_round_count(t.round_count + 1))
                    >
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true"><path d="M12 5v14M5 12h14"></path></svg>
                    </button>
                </div>
            </section>

            <section class="card">
                <div class="card__heading">
                    <span class="label">
                        {move || state.pick("Players", "Spelers")} " · " {move || tournament.with(|t| t.players.len())}
                    </span>
                    <span class="muted">{table_plan}</span>
                </div>
                <Show when=move || !is_locked()>
                    <form class="name-form" on:submit=submit>
                        <label class="visually-hidden" for="new-player">{move || state.pick("Player name", "Naam speler")}</label>
                        <input
                            id="new-player"
                            class="name-form__input"
                            maxlength="28"
                            autocomplete="off"
                            placeholder=move || state.pick("Type or search a name", "Typ of zoek een naam")
                            prop:value=move || draft.get()
                            on:input=move |event| draft.set(event_target_value(&event))
                        />
                        <button type="submit" class="icon-button icon-button--accent" aria-label=move || state.pick("Add player", "Speler toevoegen")>
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" aria-hidden="true"><path d="M12 5v14M5 12h14"></path></svg>
                        </button>
                    </form>
                    <div class="chips">
                        <For
                            each=suggestions
                            key=|name| name.clone()
                            children=move |name| {
                                let label = name.clone();
                                view! {
                                    <button class="chip chip--saved" on:click=move |_| state.add_saved_player(&name)>
                                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" aria-hidden="true"><path d="M12 5v14M5 12h14"></path></svg>
                                        {label}
                                    </button>
                                }
                            }
                        />
                    </div>
                    <span class="muted muted--small">{saved_note}</span>
                    <div class="divider"></div>
                </Show>
                <div class="chips">
                    <For each=move || tournament.with(|t| t.players.clone()) key=|name| name.clone() let:name>
                        <span class="chip">
                            {name.clone()}
                            <Show when=move || !is_locked()>
                                <button
                                    class="chip__remove"
                                    aria-label={
                                        let name = name.clone();
                                        move || match state.locale() {
                                            Locale::En => format!("Remove {name}"),
                                            Locale::Nl => format!("{name} verwijderen"),
                                        }
                                    }
                                    on:click={
                                        let name = name.clone();
                                        move |_| tournament.update(|t| t.remove_player(&name))
                                    }
                                >
                                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                                </button>
                            </Show>
                        </span>
                    </For>
                </div>
            </section>
        </div>
    }
}
