//! Drawing without replacement, with no mulligan, search effects or extra draws.
use crate::app_bar::{App, AppBar};
use crate::i18n::Locale;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deck {
    pub size: u32,
    pub hand: u32,
    pub hits: u32,
}
impl Deck {
    pub fn valid(self) -> bool {
        (3..=10000).contains(&self.size) && self.hand <= self.size && self.hits <= self.size
    }
    pub fn seen(self, turn: u32) -> u32 {
        self.hand
            .saturating_add(turn.saturating_sub(1) * 2)
            .min(self.size)
    }
    /// Complement of drawing only misses. log1p/expm1 retain precision for rare hits.
    pub fn at_least_one(self, draws: u32) -> f64 {
        let draws = draws.min(self.size);
        if self.hits == 0 || draws == 0 {
            return 0.;
        }
        if draws > self.size - self.hits {
            return 1.;
        }
        let log_miss: f64 = (0..draws)
            .map(|i| (-(self.hits as f64) / (self.size - i) as f64).ln_1p())
            .sum();
        (-log_miss.exp_m1()).clamp(0., 1.)
    }
    pub fn exactly(self, draws: u32, hits: u32) -> f64 {
        let draws = draws.min(self.size);
        if hits > self.hits || hits > draws || draws - hits > self.size - self.hits {
            return 0.;
        }
        (log_choose(self.hits, hits) + log_choose(self.size - self.hits, draws - hits)
            - log_choose(self.size, draws))
        .exp()
        .clamp(0., 1.)
    }
}
fn log_choose(n: u32, k: u32) -> f64 {
    (0..k.min(n - k))
        .map(|i| ((n - i) as f64).ln() - ((i + 1) as f64).ln())
        .sum()
}
fn percent(value: f64, locale: Locale) -> String {
    let decimal = |text: String| {
        if locale == Locale::Nl {
            text.replace('.', ",")
        } else {
            text
        }
    };
    if value > 0. && value < 0.00005 {
        return decimal("<0.01%".into());
    }
    if value < 1. && value > 0.99995 {
        return decimal(">99.99%".into());
    }
    decimal(format!("{:.2}%", value * 100.))
}

const LOCALE_KEY: &str = "twin_suns.calculator.locale.v1";
fn load_locale() -> Locale {
    let saved = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|storage| storage.get_item(LOCALE_KEY).ok().flatten());
    preferred_locale(saved.as_deref(), window().navigator().language().as_deref())
}
fn preferred_locale(saved: Option<&str>, language: Option<&str>) -> Locale {
    match saved {
        Some("en") => Locale::En,
        Some("nl") => Locale::Nl,
        _ => language.map(Locale::from_language_tag).unwrap_or_default(),
    }
}
fn opening_caption(deck: Deck, locale: Locale) -> String {
    match locale {
        Locale::En => format!(
            "Chance of at least one hit in your first {} cards, with {} matching card{} in your deck.",
            deck.hand,
            deck.hits,
            if deck.hits == 1 { "" } else { "s" }
        ),
        Locale::Nl => format!(
            "Kans op minstens één treffer bij je eerste {} kaarten, met {} passende kaart{} in je deck.",
            deck.hand,
            deck.hits,
            if deck.hits == 1 { "" } else { "en" }
        ),
    }
}

#[component]
pub fn CalculatorPage() -> impl IntoView {
    let locale = RwSignal::new(load_locale());
    let t = move |en: &'static str, nl: &'static str| locale.get().pick(en, nl);
    Effect::new(move |_| {
        let language = locale.get();
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item(LOCALE_KEY, language.code());
        }
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", language.code());
        }
        document().set_title(language.pick(
            "Draw calculator · SWU Arnhem",
            "Trekkanscalculator · SWU Arnhem",
        ));
    });
    // Keep raw text so clearing a field never silently substitutes a different deck.
    let size = RwSignal::new("50".to_string());
    let hand = RwSignal::new("6".to_string());
    let hits = RwSignal::new("3".to_string());
    let twin_suns = RwSignal::new(false);
    let apply_preset = move |twin: bool| {
        batch(move || {
            twin_suns.set(twin);
            size.set(if twin { "80" } else { "50" }.to_string());
            hand.set("6".to_string());
            hits.set(if twin { "1" } else { "3" }.to_string());
        });
    };
    let deck = Memo::new(move |_| {
        let value = Deck {
            size: size.get().parse().ok()?,
            hand: hand.get().parse().ok()?,
            hits: hits.get().parse().ok()?,
        };
        value.valid().then_some(value)
    });
    view! {
        <div class="app">
        <AppBar active=App::Calculator locale=Signal::derive(move || locale.get()) on_locale_change=move |language| locale.set(language)/>
        <header class="top">
            <div class="top__row"><div class="top__titles"><span class="label">"SWU Arnhem"</span><h1 class="top__heading">{move || t("Draw calculator", "Trekkanscalculator")}</h1></div>

            </div>
            <p class="calculator-intro">{move || t("Find your opening-hand odds and see how they improve as you draw two cards each turn.", "Bereken je kans op een treffer in je starthand en zie hoe die stijgt als je elke beurt twee kaarten trekt.")}</p>
        </header>
        <main class="calculator">
            <div class="calculator-layout">
                <section class="panel settings" aria-labelledby="deck-heading"><p class="eyebrow">{move || t("Your deck", "Je deck")}</p><h2 id="deck-heading">{move || t("Set up your draw", "Stel je deck in")}</h2>
                    <div class="segmented calculator-presets" role="group" aria-label=move || t("Deck preset", "Deckinstelling")>
                        <button type="button" class="segmented__option" class:segmented__option--on=move || !twin_suns.get()
                            aria-pressed=move || (!twin_suns.get()).to_string() on:click=move |_| apply_preset(false)>"Premier"</button>
                        <button type="button" class="segmented__option" class:segmented__option--on=move || twin_suns.get()
                            aria-pressed=move || twin_suns.get().to_string() on:click=move |_| apply_preset(true)>"Twin Suns"</button>
                    </div>
                    <p class="help">{move || t("Choose a starting point. All settings below remain adjustable.", "Kies een begininstelling. Alle instellingen hieronder blijven aanpasbaar.")}</p>
                    <label for="deck-size">{move || t("Deck size", "Deckgrootte")}</label>
                    <input id="deck-size" type="number" min="3" max="10000" step="1" prop:value=move || size.get() on:input=move |ev| size.set(event_target_value(&ev)) aria-describedby="deck-help"/>
                    <p class="help" id="deck-help">{move || t("Cards in your draw deck. Adjust for your base or format (3–10,000).", "Kaarten in je trekstapel. Pas dit aan voor je basis of spelvorm (3–10.000).")}</p>
                    <label for="opening-hand">{move || t("Opening hand", "Starthand")}</label>
                    <input id="opening-hand" type="number" min="0" max=move || size.get() step="1" prop:value=move || hand.get() on:input=move |ev| hand.set(event_target_value(&ev)) aria-describedby="hand-help"/>
                    <p class="help" id="hand-help">{move || t("Cards you start with. Usually 6; change this for your base.", "Kaarten waarmee je begint. Meestal 6; pas dit aan voor je basis.")}</p>
                    <label for="hits">{move || t("Hits in your deck", "Treffers in je deck")}</label>
                    <input id="hits" type="number" min="0" max=move || size.get() step="1" prop:value=move || hits.get() on:input=move |ev| hits.set(event_target_value(&ev)) aria-describedby="hits-help"/>
                    <p class="help" id="hits-help">{move || t("Use 1 for a Twin Suns card, or 1–3 copies in Premier. If several cards do the same job, count all of them as hits. Count each physical card once.", "Gebruik 1 voor een Twin Suns-kaart, of 1–3 exemplaren in Premier. Vervullen meerdere kaarten dezelfde functie? Tel ze dan allemaal als treffers. Tel elke fysieke kaart één keer.")}</p>
                    <button type="button" class="reset" on:click=move |_| apply_preset(twin_suns.get_untracked())>{move || if twin_suns.get() { t("Reset to 80 / 6 / 1", "Herstel 80 / 6 / 1") } else { t("Reset to 50 / 6 / 3", "Herstel 50 / 6 / 3") }}</button>
                </section>
                <div class="results" aria-live="polite" aria-atomic="true">
                    {move || match deck.get() {
                        None => view! { <section class="panel error" role="status"><h2>{move || t("Check your deck", "Controleer je deck")}</h2><p>{move || t("Enter whole numbers: deck size 3–10,000; opening hand and hits between 0 and the deck size.", "Vul hele getallen in: deckgrootte 3–10.000; starthand en treffers tussen 0 en de deckgrootte.")}</p></section> }.into_any(),
                        Some(deck) => {
                            let opening = deck.at_least_one(deck.hand);
                            let zero = deck.exactly(deck.hand, 0);
                            let one = deck.exactly(deck.hand, 1);
                            view! {
                                <section class="panel opening" aria-labelledby="opening-heading"><p class="eyebrow">{move || t("Opening hand", "Starthand")}</p><h2 id="opening-heading">{move || t("At least one hit", "Minstens één treffer")}</h2>
                                    <p class="big-probability">{percent(opening, locale.get())}</p>
                                    <p class="result-caption">{opening_caption(deck, locale.get())}</p>
                                    <dl class="breakdown"><div><dt>{move || t("No hits", "Geen treffers")}</dt><dd>{percent(zero, locale.get())}</dd></div><div><dt>{move || t("Exactly one", "Precies één")}</dt><dd>{percent(one, locale.get())}</dd></div><div><dt>{move || t("Two or more", "Twee of meer")}</dt><dd>{percent((1. - zero - one).clamp(0., 1.), locale.get())}</dd></div></dl>
                                </section>
                                <section class="panel timeline" aria-labelledby="turn-heading"><p class="eyebrow">{move || t("Turn by turn", "Beurt voor beurt")}</p><h2 id="turn-heading">{move || t("Find it by turn…", "Gevonden vóór beurt…")}</h2>
                                    <p class="help">{move || t("Cumulative chance to have drawn at least one hit. Turn 1 is your opening hand; each later turn adds two cards from the previous regroup. Draws stop when the deck is empty.", "Totale kans om minstens één treffer te hebben getrokken. Beurt 1 is je starthand; elke volgende beurt telt twee kaarten van de vorige hergroepeerfase erbij. Bij een leeg deck stopt het trekken.")}</p>
                                    <div class="table-scroll"><table><caption class="sr-only">{move || t("Chance of at least one hit by the start of each turn", "Kans op minstens één treffer aan het begin van elke beurt")}</caption><thead><tr><th scope="col">{move || t("Turn", "Beurt")}</th><th scope="col">{move || t("Cards seen", "Kaarten gezien")}</th><th scope="col">{move || t("At least one hit", "Minstens één treffer")}</th></tr></thead><tbody>
                                    {(1..=8).map(|turn| {
                                        let seen = deck.seen(turn); let chance = deck.at_least_one(seen);
                                        view! { <tr><th scope="row">{if turn == 1 { t("1 · Opening", "1 · Starthand").to_string() } else { format!("{turn}") }}</th><td>{seen}</td><td><div class="chance"><span class="bar" aria-hidden="true"><span style:width=format!("{}%", chance * 100.)></span></span><strong>{percent(chance, locale.get())}</strong></div></td></tr> }
                                    }).collect_view()}
                                    </tbody></table></div>
                                </section>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
            <section class="assumptions"><h2>{move || t("What these odds mean", "Wat betekenen deze kansen?")}</h2><p>{move || t("This hypergeometric calculator models random draws without replacement: a drawn card cannot be drawn again. “By turn” means you have seen a hit by then, even if you have already played or resourced it. It does not mean the card is still in your hand.", "Deze hypergeometrische calculator rekent met willekeurig trekken zonder terugleggen: een getrokken kaart kun je niet opnieuw trekken. De beurtkans betekent dat je dan een treffer hebt gezien, ook als je die al hebt gespeeld of als grondstof hebt gebruikt. De kaart hoeft dus niet meer in je hand te zitten.")}</p><p>{move || t("No mulligan, extra draw, search, discard or shuffle effects are included. For example, three copies in a 50-card deck give you a 32.43% chance of at least one in a six-card opening hand.", "Mulligans, extra kaarten trekken, zoeken, afleggen en schudden tellen niet mee. Met drie exemplaren in een deck van 50 kaarten heb je bijvoorbeeld 32,43% kans op minstens één in een starthand van zes kaarten.")}</p><details><summary>{move || t("The calculation", "De berekening")}</summary><p>{move || t("P(at least one hit) = 1 − C(deck size − hits, cards seen) / C(deck size, cards seen). C(n, k) counts the ways to choose k cards from n cards.", "P(minstens één treffer) = 1 − C(deckgrootte − treffers, kaarten gezien) / C(deckgrootte, kaarten gezien). C(n, k) is het aantal manieren om k kaarten uit n kaarten te kiezen.")}</p></details></section>
        </main>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-10, "{a} != {b}");
    }
    #[test]
    fn locale_choice_and_percentage_formatting() {
        assert_eq!(preferred_locale(Some("nl"), Some("en-US")), Locale::Nl);
        assert_eq!(preferred_locale(Some("en"), Some("nl-NL")), Locale::En);
        assert_eq!(preferred_locale(None, Some("nl-NL")), Locale::Nl);
        assert_eq!(preferred_locale(Some("invalid"), None), Locale::En);
        assert_eq!(percent(0.3243, Locale::En), "32.43%");
        assert_eq!(percent(0.3243, Locale::Nl), "32,43%");
        assert_eq!(percent(0.000001, Locale::Nl), "<0,01%");
        assert_eq!(percent(0.999999, Locale::Nl), ">99,99%");
    }
    #[test]
    fn translated_caption_handles_one_or_multiple_matching_cards() {
        let deck = Deck {
            size: 50,
            hand: 6,
            hits: 1,
        };
        assert!(opening_caption(deck, Locale::En).contains("1 matching card in"));
        assert!(opening_caption(deck, Locale::Nl).contains("1 passende kaart in"));
        assert!(
            opening_caption(Deck { hits: 3, ..deck }, Locale::Nl).contains("3 passende kaarten in")
        );
    }
    #[test]
    fn default_opening_and_turns() {
        let deck = Deck {
            size: 50,
            hand: 6,
            hits: 3,
        };
        close(
            deck.at_least_one(6),
            1. - (44. * 43. * 42.) / (50. * 49. * 48.),
        );
        assert_eq!(deck.seen(1), 6);
        assert_eq!(deck.seen(2), 8);
        assert_eq!(deck.seen(8), 20);
    }
    #[test]
    fn boundaries_and_empty_deck() {
        let deck = Deck {
            size: 3,
            hand: 0,
            hits: 0,
        };
        close(deck.at_least_one(3), 0.);
        close(deck.exactly(0, 0), 1.);
        let deck = Deck { hits: 3, ..deck };
        close(deck.at_least_one(0), 0.);
        close(deck.at_least_one(1), 1.);
        assert_eq!(deck.seen(8), 3);
        close(deck.exactly(3, 3), 1.);
        close(deck.exactly(3, 2), 0.);
        assert!(!Deck { hand: 4, ..deck }.valid());
        assert!(!Deck { hits: 4, ..deck }.valid());
        assert!(!Deck { size: 2, ..deck }.valid());
    }
    #[test]
    fn distribution_sums_to_one_and_matches_complement() {
        for size in 3..25 {
            for hits in 0..=size {
                for draws in 0..=size {
                    let deck = Deck {
                        size,
                        hand: draws,
                        hits,
                    };
                    close((0..=hits).map(|k| deck.exactly(draws, k)).sum(), 1.);
                    close(deck.at_least_one(draws), 1. - deck.exactly(draws, 0));
                    if draws < size {
                        assert!(deck.at_least_one(draws + 1) + 1e-12 >= deck.at_least_one(draws));
                    }
                }
            }
        }
    }
    #[test]
    fn one_copy_and_large_decks() {
        let deck = Deck {
            size: 10000,
            hand: 6,
            hits: 1,
        };
        close(deck.at_least_one(6), 6. / 10000.);
        close(deck.at_least_one(10000), 1.);
        let deck = Deck {
            size: 50,
            hand: 6,
            hits: 9,
        };
        assert!(deck.at_least_one(6) > Deck { hits: 3, ..deck }.at_least_one(6));
    }
}
