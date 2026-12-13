use leptos::prelude::*;

use super::Manager;
use crate::i18n::Locale;

/// Places on the podium, in the order they stand: second, first, third.
const PODIUM_ORDER: [usize; 3] = [1, 0, 2];

#[component]
pub fn ResultsView() -> impl IntoView {
    let state = expect_context::<Manager>();
    let tournament = state.tournament;
    let prizes = move || tournament.with(|t| t.prizes());
    let headline = move || {
        let pot = tournament.with(|t| t.booster_pot());
        match state.locale() {
            Locale::En => format!(
                "Tournament complete · {pot} booster{} in the pot",
                if pot == 1 { "" } else { "s" }
            ),
            Locale::Nl => format!(
                "Toernooi klaar · {pot} booster{} in de pot",
                if pot == 1 { "" } else { "s" }
            ),
        }
    };
    let podium = move || {
        let prizes = prizes();
        PODIUM_ORDER
            .iter()
            .filter_map(|&place| prizes.get(place).cloned().map(|prize| (place, prize)))
            .collect::<Vec<_>>()
    };
    let note = move || match prizes().iter().any(|p| p.is_tied) {
        true => state.pick(
            "Players level on points share a place; the prize order between them was drawn by lot.",
            "Spelers met evenveel punten delen een plaats; de prijsvolgorde tussen hen is geloot.",
        ),
        false => state.pick(
            "Boosters split 3 : 2 : 1 over the top three.",
            "Boosters verdeeld 3 : 2 : 1 over de top drie.",
        ),
    };
    let boosters = move |count: u32| match state.locale() {
        Locale::En => format!("{count} booster{}", if count == 1 { "" } else { "s" }),
        Locale::Nl => format!("{count} booster{}", if count == 1 { "" } else { "s" }),
    };

    view! {
        <div class="results">
            <section class="card card--podium">
                <span class="label label--accent">{headline}</span>
                <div class="podium">
                    <For each=podium key=|(place, prize)| (*place, prize.name.clone()) let:entry>
                        {
                            let (place, prize) = entry;
                            view! {
                                <div class="podium__place">
                                    <span class="podium__name">{prize.name.clone()}</span>
                                    <span class="muted muted--small">
                                        {prize.points} " " {move || state.pick("pts", "ptn")}
                                    </span>
                                    <div class=format!("podium__block podium__block--{}", place + 1)>
                                        <span class="podium__rank">{place + 1}</span>
                                        <span class="podium__boosters">
                                            {(prize.boosters > 0).then(|| boosters(prize.boosters))}
                                        </span>
                                    </div>
                                </div>
                            }
                        }
                    </For>
                </div>
                <span class="muted muted--small">{note}</span>
            </section>

            <section class="card">
                <span class="label">{move || state.pick("Final ranking", "Eindstand")}</span>
                <ol class="ranking">
                    <For each=move || tournament.with(|t| t.standings()) key=|s| s.name.clone() let:s>
                        {
                            let name = s.name.clone();
                            let won = move || tournament.with(|t| t.boosters_for(&name));
                            view! {
                                <li class="ranking__row">
                                    <span class="standings__rank">{s.rank}</span>
                                    <span class="standings__name">{s.name.clone()}</span>
                                    <span class="num muted">{s.points} " " {move || state.pick("pts", "ptn")}</span>
                                    <span class="num ranking__boosters">
                                        {move || (won() > 0).then(|| boosters(won()))}
                                    </span>
                                </li>
                            }
                        }
                    </For>
                </ol>
            </section>
        </div>
    }
}
