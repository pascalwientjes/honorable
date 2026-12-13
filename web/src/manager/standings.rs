use leptos::prelude::*;

use super::{Manager, Sheet};
use crate::i18n::Locale;

/// The three leaders in one line, for the standings bar at the bottom of the phone screen.
pub fn top_line() -> String {
    let state = expect_context::<Manager>();
    state.tournament.with(|t| {
        if t.locked_rounds() == 0 {
            return match state.locale() {
                Locale::En => format!("{} players · all on 0", t.players.len()),
                Locale::Nl => format!("{} spelers · allemaal 0", t.players.len()),
            };
        }
        t.standings()
            .iter()
            .take(3)
            .map(|s| format!("{}. {} {}", s.rank, s.name, s.points))
            .collect::<Vec<_>>()
            .join("  ·  ")
    })
}

/// Every player's rank, rounds played, points of the last round and total.
#[component]
pub fn StandingsPanel(#[prop(optional)] closable: bool) -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let has_results = move || tournament.with(|t| t.locked_rounds() > 0);
    let note = move || {
        tournament.with(|t| match (t.locked_rounds(), state.locale()) {
            (0, _) => state
                .pick(
                    "Fills in once round 1 is locked",
                    "Vult zich zodra ronde 1 vastligt",
                )
                .to_string(),
            (n, Locale::En) => format!("After round {n} of {}", t.round_count),
            (n, Locale::Nl) => format!("Na ronde {n} van {}", t.round_count),
        })
    };
    let rows = move || tournament.with(|t| t.standings());

    view! {
        <div class="standings">
            <div class="standings__head">
                <div class="standings__titles">
                    <h2 class="standings__title">{move || state.pick("Standings", "Stand")}</h2>
                    <span class="muted">{note}</span>
                </div>
                <Show when=move || closable>
                    <button
                        class="icon-button icon-button--round"
                        aria-label=move || state.pick("Close standings", "Stand sluiten")
                        on:click=move |_| state.sheet.set(Sheet::None)
                    >
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                    </button>
                </Show>
            </div>
            <div class="standings__row standings__row--head label" aria-hidden="true">
                <span>"#"</span>
                <span>{move || state.pick("Player", "Speler")}</span>
                <span class="num">{move || state.pick("Rounds", "Rondes")}</span>
                <span class="num">{move || state.pick("Last", "Laatst")}</span>
                <span class="num">{move || state.pick("Pts", "Ptn")}</span>
            </div>
            <ol class="standings__list">
                <For each=rows key=|s| (s.name.clone(), s.points, s.rank, s.rounds_played) let:s>
                    <li class="standings__row" class:standings__row--top=move || has_results() && s.rank <= 3>
                        <span class="standings__rank" class:standings__rank--first=move || has_results() && s.rank == 1>
                            {move || if has_results() { s.rank.to_string() } else { "–".to_string() }}
                        </span>
                        <span class="standings__name">{s.name.clone()}</span>
                        <span class="num muted">{s.rounds_played}</span>
                        <span class="num standings__last">{s.last_points.map(|p| format!("+{p}"))}</span>
                        <span class="num standings__points">{s.points}</span>
                    </li>
                </For>
            </ol>
        </div>
    }
}
