use leptos::prelude::*;

use super::tournament::{MAX_ROUNDS, MIN_ROUNDS};
use super::{Manager, Sheet, checkin};
use crate::i18n::Locale;

#[component]
pub fn SetupView() -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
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
    let player_count = move || tournament.with(|t| t.players.len());
    let open_button = NodeRef::<leptos::html::Button>::new();
    // Back from the check-in sheet: focus returns to the button that opened it.
    Effect::new(move |was_open: Option<bool>| {
        let open = state.sheet.get() == Sheet::CheckIn;
        if was_open == Some(true)
            && !open
            && let Some(button) = open_button.get_untracked()
        {
            let _ = button.focus();
        }
        open
    });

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
                        {move || state.pick("Players", "Spelers")} " · " {player_count}
                    </span>
                    <span class="muted">{move || checkin::table_plan(state, player_count())}</span>
                </div>
                <Show
                    when=move || { player_count() > 0 }
                    fallback=move || view! {
                        <p class="muted">
                            {move || state.pick(
                                "Nobody checked in yet. Last time's players are at the top of the list.",
                                "Nog niemand aangemeld. De spelers van vorige keer staan bovenaan de lijst.",
                            )}
                        </p>
                    }
                >
                    <div class="chips">
                        <For each=move || tournament.with(|t| {
                            let mut names = t.players.clone();
                            names.sort_by_key(|n| n.to_lowercase());
                            names
                        }) key=|name| name.clone() let:name>
                            <span class="chip chip--static">{name}</span>
                        </For>
                    </div>
                </Show>
                <Show when=move || !is_locked()>
                    <button
                        node_ref=open_button
                        class="button checkin-open"
                        aria-haspopup="dialog"
                        on:click=move |_| state.sheet.set(Sheet::CheckIn)
                    >
                        {move || match player_count() {
                            0 => state.pick("Check players in", "Spelers aanmelden"),
                            _ => state.pick("Check players in or out", "Spelers aan- of afmelden"),
                        }}
                    </button>
                </Show>
            </section>
            <Show when=move || !is_locked()>
                <checkin::CheckInList />
            </Show>
        </div>
    }
}
