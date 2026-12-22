//! Public season standings. Sample scores stay in this page and never touch player or tournament records.
use crate::app_bar::{App, AppBar};
use crate::i18n::Locale;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Player {
    id: u32,
    name: String,
    points: u32,
    played: u32,
    #[serde(default)]
    rank: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Season {
    year: i32,
    tournaments: u32,
    players: Vec<Player>,
}

fn ranked(mut players: Vec<Player>) -> Vec<Player> {
    players.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut rank = 0;
    let mut previous = None;
    for (index, player) in players.iter_mut().enumerate() {
        if previous != Some(player.points) {
            rank = index + 1;
        }
        player.rank = rank;
        previous = Some(player.points);
    }
    players
}

fn sample_season(year: i32) -> Season {
    let scores = [108, 76, 57, 81, 43, 64, 49, 36, 89, 70, 28, 96];
    Season {
        year,
        tournaments: 12,
        players: ranked(
            crate::manager::DEMO_PLAYERS
                .iter()
                .enumerate()
                .map(|(index, name)| Player {
                    id: index as u32 + 1,
                    name: name.to_string(),
                    points: scores[index],
                    played: 8 + (index as u32 % 5),
                    rank: 0,
                })
                .collect(),
        ),
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[component]
fn Trophy() -> impl IntoView {
    view! { <svg viewBox="0 0 64 64" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M20 12h24v14a12 12 0 0 1-24 0V12ZM32 38v10M23 54h18M26 48h12v6M20 17H10v5a12 12 0 0 0 13 12M44 17h10v5a12 12 0 0 1-13 12"></path><path d="m32 18 2.3 4.7 5.2.8-3.8 3.6.9 5.2-4.6-2.4-4.6 2.4.9-5.2-3.8-3.6 5.2-.8L32 18Z" stroke-width="1.5"></path></svg> }
}

#[component]
pub fn LeaderboardPage() -> impl IntoView {
    let locale = RwSignal::new(
        window()
            .navigator()
            .language()
            .map(|s| Locale::from_language_tag(&s))
            .unwrap_or_default(),
    );
    let t = move |en: &'static str, nl: &'static str| locale.get().pick(en, nl);
    let year = js_sys::Date::new_0().get_full_year() as i32;
    let sample = RwSignal::new(true);
    let live = RwSignal::new(None::<Season>);
    let loading = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let request_id = StoredValue::new(0_u32);
    let fetch_live = move || {
        if loading.get_untracked() {
            return;
        }
        let id = request_id.get_value() + 1;
        request_id.set_value(id);
        loading.set(true);
        failed.set(false);
        spawn_local(async move {
            let result = async {
                let response = gloo_net::http::Request::get("/api/leaderboard")
                    .send()
                    .await
                    .ok()?;
                if !response.ok() {
                    return None;
                }
                let mut season = response.json::<Season>().await.ok()?;
                season.players = ranked(season.players);
                Some(season)
            }
            .await;
            if request_id.get_value() != id {
                return;
            }
            loading.set(false);
            failed.set(result.is_none());
            if let Some(season) = result {
                live.set(Some(season));
            }
        });
    };
    let season = Memo::new(move |_| {
        if sample.get() {
            Some(sample_season(year))
        } else {
            live.get()
        }
    });
    let players = Memo::new(move |_| {
        season.with(|s| s.as_ref().map(|s| s.players.clone()).unwrap_or_default())
    });
    Effect::new(move |_| {
        let lang = locale.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", lang.code());
        }
        document().set_title(lang.pick(
            "Season leaderboard · SWU Arnhem",
            "Seizoensranglijst · SWU Arnhem",
        ));
    });
    view! {
        <div class="app leaderboard-app">
            <AppBar active=App::Leaderboard locale=Signal::derive(move || locale.get()) on_locale_change=move |lang| locale.set(lang)/>
            <main class="leaderboard-scroll" id="leaderboard-main">
                <div class="leaderboard-shell">
                    <header class="season-hero">
                        <div class="season-hero__copy">
                            <div class="season-kicker"><span class="season-kicker__line"></span><span>{move || t("Twin Suns · Championship", "Twin Suns · Kampioenschap")}</span></div>
                            <h1>{move || t("The race for", "De strijd om")}<br/><span>{move || t("the crown.", "de kroon.")}</span></h1>
                            <p>{move || t("Every table. Every point. One champion.", "Elke tafel. Elk punt. Eén kampioen.")}<br/>{move || t("Follow Arnhem’s finest on their way to the top.", "Volg de spelers van Arnhem op weg naar de top.")}</p>
                        </div>
                        <div class="season-emblem" aria-hidden="true"><div class="season-emblem__orbit"></div><span class="season-emblem__sun season-emblem__sun--one"></span><span class="season-emblem__sun season-emblem__sun--two"></span><Trophy/><span>"TWIN SUNS"</span><strong>{move || season.with(|s| s.as_ref().map_or(year, |s| s.year))}</strong></div>
                    </header>
                    <section class="season-toolbar" aria-label=move || t("Season overview", "Seizoensoverzicht")>
                        <div class="season-stats">
                            <div><span class="season-stat__label">{move || t("Season", "Seizoen")}</span><strong>{move || season.with(|s| s.as_ref().map_or(year, |s| s.year))}</strong></div>
                            <div><span class="season-stat__label">{move || t("Players", "Spelers")}</span><strong>{move || season.with(|s| s.as_ref().map_or("—".to_string(), |s| s.players.len().to_string()))}</strong></div>
                            <div><span class="season-stat__label">{move || t("Tournaments", "Toernooien")}</span><strong>{move || season.with(|s| s.as_ref().map_or("—".to_string(), |s| s.tournaments.to_string()))}</strong></div>
                        </div>
                        <div class="season-source" role="group" aria-label=move || t("Standings source", "Bron van de ranglijst")>
                            <button type="button" aria-pressed=move || sample.get().to_string() on:click=move |_| sample.set(true)>{move || t("Sample players", "Voorbeeldspelers")}</button>
                            <button type="button" aria-pressed=move || (!sample.get()).to_string() on:click=move |_| { sample.set(false); fetch_live(); }>{move || t("Live season", "Live seizoen")}</button>
                        </div>
                    </section>
                    <div class="season-notice" class:season-notice--live=move || !sample.get() role="status">
                        <span class="season-notice__dot"></span>
                        {move || if sample.get() { t("Preview · Sample players and scores for testing. These results do not affect the real season.", "Voorbeeld · Spelers en scores om te testen. Deze resultaten tellen niet mee voor het echte seizoen.") }
                            else if loading.get() { t("Updating season standings…", "Seizoensranglijst bijwerken…") }
                            else if failed.get() { t("Live standings could not be loaded. Please try again.", "De live ranglijst kon niet worden geladen. Probeer het opnieuw.") }
                            else { t("Live standings · Completed tournaments in the current season. Tied players share a rank.", "Live ranglijst · Afgeronde toernooien in het huidige seizoen. Gelijke scores delen een plaats.") }}
                        <Show when=move || !sample.get()><button type="button" class="season-refresh" disabled=move || loading.get() on:click=move |_| fetch_live()>{move || t("Refresh", "Vernieuwen")}</button></Show>
                    </div>
                    <Show when=move || !players.with(|p| p.is_empty())>
                        <section class="podium-section" aria-labelledby="podium-title">
                            <div class="leaderboard-section-title"><h2 id="podium-title">{move || t("The frontrunners", "De koplopers")}</h2><span>{move || t("Eyes on the prize", "De prijs in zicht")}</span></div>
                            <div class="season-podium">
                                {move || players.with(|players| players.iter().take(3).enumerate().map(|(slot, player)| {
                                    let player = player.clone();
                                    let tied = players.iter().filter(|other| other.points == player.points).count() > 1;
                                    let gap = players.first().map_or(0, |leader| leader.points - player.points);
                                    view! {
                                        <article class=format!("contender contender--{}", slot + 1) aria-label=move || format!("{} · {} {}", player.name, t("rank", "plaats"), player.rank)>
                                            <div class="contender__topline"><span>{move || match (slot, tied) { (_, true) => t("Shared rank", "Gedeelde plaats"), (0, _) => t("Season leader", "Seizoensleider"), (1, _) => t("The challenger", "De uitdager"), _ => t("In the hunt", "In de race") }}</span><span class="contender__position">{format!("{:02}", player.rank)}</span></div>
                                            <div class="contender__crest"><div class="contender__crest-ring"></div><span>{initials(&player.name)}</span><div class="contender__medal">{player.rank}</div></div>
                                            <h3>{player.name.clone()}</h3>
                                            <div class="contender__score"><strong>{player.points}</strong><span>{move || t("season points", "seizoenspunten")}</span></div>
                                            <div class="contender__foot"><span>{move || format!("{} {}", player.played, t("tournaments", "toernooien"))}</span><span>{move || if gap == 0 { t("Setting the pace", "Bepaalt het tempo").into() } else { format!("−{gap} {}", t("from lead", "op koploper")) }}</span></div>
                                            <span class="contender__watermark" aria-hidden="true">{format!("{:02}", slot + 1)}</span>
                                        </article>
                                    }
                                }).collect_view())}
                            </div>
                        </section>
                        <section class="standings-section" aria-labelledby="season-standings-title">
                            <div class="leaderboard-section-title"><h2 id="season-standings-title">{move || t("The full standings", "De volledige ranglijst")}</h2><span>{move || format!("{} {}", players.with(|p| p.len()), t("contenders", "kanshebbers"))}</span></div>
                            <div class="season-table-wrap"><table class="season-table">
                                <caption class="visually-hidden">{move || t("Season leaderboard ordered by points", "Seizoensranglijst op volgorde van punten")}</caption>
                                <thead><tr><th scope="col">"#"</th><th scope="col">{move || t("Player", "Speler")}</th><th scope="col">{move || t("Played", "Gespeeld")}</th><th scope="col">{move || t("Points", "Punten")}</th></tr></thead>
                                <tbody>{move || players.with(|players| players.iter().map(|player| {
                                    let player = player.clone();
                                    view! { <tr class:season-table__top=player.rank <= 3><td><span class="season-table__rank">{format!("{:02}", player.rank)}</span></td><th scope="row"><span class="season-table__player"><span class="season-table__avatar" aria-hidden="true">{initials(&player.name)}</span><span>{player.name}</span></span></th><td>{player.played}</td><td><strong>{player.points}</strong><span class="season-table__unit">{move || t("pts", "pnt")}</span></td></tr> }
                                }).collect_view())}</tbody>
                            </table></div>
                        </section>
                    </Show>
                    <Show when=move || !sample.get() && !loading.get() && !failed.get() && players.with(|p| p.is_empty())>
                        <section class="season-empty"><Trophy/><h2>{move || t("A new season. A blank slate.", "Een nieuw seizoen. Een schone lei.")}</h2><p>{move || t("The first completed tournament starts the race. Your place on the podium is waiting.", "Het eerste afgeronde toernooi opent de strijd. Je plek op het podium wacht op je.")}</p><a class="button" href="/manager/">{move || t("Start a tournament", "Start een toernooi")}</a></section>
                    </Show>
                    <footer class="season-footer"><span class="season-footer__suns" aria-hidden="true">"● ◦"</span><p>{move || t("Built at the table. Earned one point at a time.", "Verdiend aan tafel. Punt voor punt.")}</p><span>"SWU ARNHEM · TWIN SUNS"</span></footer>
                </div>
            </main>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn competition_ranks_share_places_and_skip_the_following_rank() {
        let players = ranked(vec![
            Player {
                id: 1,
                name: "Zeb".into(),
                points: 5,
                played: 2,
                rank: 0,
            },
            Player {
                id: 2,
                name: "Leia".into(),
                points: 9,
                played: 3,
                rank: 0,
            },
            Player {
                id: 3,
                name: "Ahsoka".into(),
                points: 9,
                played: 3,
                rank: 0,
            },
            Player {
                id: 4,
                name: "Rex".into(),
                points: 0,
                played: 1,
                rank: 0,
            },
        ]);
        assert_eq!(
            players
                .iter()
                .map(|p| (p.name.as_str(), p.rank))
                .collect::<Vec<_>>(),
            vec![("Ahsoka", 1), ("Leia", 1), ("Zeb", 3), ("Rex", 4)]
        );
        assert!(ranked(vec![]).is_empty());
    }
    #[test]
    fn sample_data_uses_all_manager_demo_players_and_has_a_clear_podium() {
        let season = sample_season(2026);
        assert_eq!(season.players.len(), crate::manager::DEMO_PLAYERS.len());
        assert_eq!(
            season
                .players
                .iter()
                .take(3)
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Ahsoka", "Sabine", "Leia"]
        );
        assert!(
            season
                .players
                .iter()
                .all(|p| p.played <= season.tournaments)
        );
        assert_eq!(initials("Din Djarin"), "DD");
    }
}
