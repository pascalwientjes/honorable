use leptos::prelude::*;

use super::Manager;
use crate::i18n::Locale;

/// One round: a card per table, with a points button per possible score for every player.
#[component]
pub fn RoundView(index: usize) -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let round = move || tournament.with(|t| t.rounds.get(index).cloned());
    let is_open = move || tournament.with(|t| t.open_round() == Some(index));

    let intro = move || match index {
        0 => state.pick("Seats drawn at random", "Plaatsen willekeurig geloot"),
        _ => state.pick(
            "Seated by points, highest first",
            "Ingedeeld op punten, hoogste eerst",
        ),
    };
    let status = move || {
        let missing = round().map_or(0, |r| r.missing_scores());
        match (is_open(), missing) {
            (false, _) => ("status status--locked", state.pick("Locked", "Vast")),
            (true, 0) => (
                "status status--ready",
                state.pick("Ready to lock", "Klaar om vast te zetten"),
            ),
            (true, _) => ("status status--playing", state.pick("In play", "Bezig")),
        }
    };
    let table_count = move || round().map_or(0, |r| r.tables.len());

    view! {
        <div class="round">
            <div class="round__intro">
                <span class="muted">{intro}</span>
                <span class=move || status().0>{move || status().1}</span>
            </div>
            <div class="tables">
                <For each=move || 0..table_count() key=|table| *table let:table>
                    <TableCard round=index table=table />
                </For>
            </div>
        </div>
    }
}

#[component]
fn TableCard(round: usize, table: usize) -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let data = move || {
        tournament.with(|t| {
            t.rounds
                .get(round)
                .and_then(|r| r.tables.get(table))
                .cloned()
        })
    };
    let is_open = move || tournament.with(|t| t.open_round() == Some(round));
    let is_locked = move || !is_open();
    let name = move || {
        let letter = char::from(b'A' + (table as u8 % 26));
        format!("{} {letter}", state.pick("Table", "Tafel"))
    };
    let range = move || {
        data().map(|t| match state.locale() {
            Locale::En => format!("{} players · 0–{} pts", t.players.len(), t.max_points()),
            Locale::Nl => format!("{} spelers · 0–{} ptn", t.players.len(), t.max_points()),
        })
    };
    let progress = move || {
        data().map(|t| match (t.is_scored(), state.locale()) {
            (true, _) => state.pick("All scored", "Alles ingevuld").to_string(),
            (false, Locale::En) => format!("{} of {} scored", t.scored_count(), t.players.len()),
            (false, Locale::Nl) => format!("{} van {} ingevuld", t.scored_count(), t.players.len()),
        })
    };
    let is_scored = move || data().is_some_and(|t| t.is_scored());
    let seats = move || data().map_or(0, |t| t.players.len());

    view! {
        <section class="card">
            <div class="card__heading">
                <div class="table-title">
                    <h2 class="table-title__name">{name}</h2>
                    <span class="muted muted--small">{range}</span>
                </div>
                <span class="table-progress" class:table-progress--done=is_scored>{progress}</span>
            </div>
            <For each=move || 0..seats() key=|seat| *seat let:seat>
                {
                    let player = move || data().and_then(|t| t.players.get(seat).cloned()).unwrap_or_default();
                    let score = move || data().and_then(|t| t.scores.get(seat).copied().flatten());
                    let total = move || {
                        let name = player();
                        // A locked round shows the total after that round; the open one the total so far.
                        let points = tournament.with(|t| t.points_through(&name, round));
                        match (is_locked(), state.locale()) {
                            (true, Locale::En) => format!("{points} pts total"),
                            (true, Locale::Nl) => format!("{points} ptn totaal"),
                            (false, Locale::En) => format!("{points} pts so far"),
                            (false, Locale::Nl) => format!("{points} ptn tot nu"),
                        }
                    };
                    let max = move || data().map_or(3, |t| t.max_points());
                    view! {
                        <div class="score-row">
                            <div class="score-row__player">
                                <span class="score-row__name">{player}</span>
                                <span class="muted muted--small">{total}</span>
                            </div>
                            <div
                                class="points"
                                role="group"
                                aria-label=move || match state.locale() {
                                    Locale::En => format!("Points for {}", player()),
                                    Locale::Nl => format!("Punten voor {}", player()),
                                }
                            >
                                <For each=move || 0..=max() key=|points| *points let:points>
                                    <button
                                        class="points__option"
                                        class:points__option--on=move || score() == Some(points)
                                        aria-pressed=move || (score() == Some(points)).to_string()
                                        disabled=is_locked
                                        on:click=move |_| tournament.update(|t| t.set_score(round, table, seat, points))
                                    >
                                        {points}
                                    </button>
                                </For>
                            </div>
                        </div>
                    }
                }
            </For>
        </section>
    }
}
