use leptos::prelude::*;

use super::{Manager, SavedStatus, Sheet};
use crate::i18n::Locale;

#[component]
pub fn MenuSheet() -> impl IntoView {
    let state = expect_context::<Manager>();
    let close = move || state.sheet.set(Sheet::None);
    let has_started = move || state.tournament.with(|t| t.has_started());
    let saved_title = move || {
        let count = state.saved_players.with(Vec::len);
        match state.locale() {
            Locale::En => format!("Saved players · {count}"),
            Locale::Nl => format!("Opgeslagen spelers · {count}"),
        }
    };

    view! {
        <div class="backdrop" on:click=move |_| close()></div>
        <section class="sheet" role="dialog" aria-modal="true" aria-labelledby="menu-title">
            <div class="sheet__grabber"></div>
            <div class="sheet__head">
                <h2 id="menu-title" class="sheet__title">{move || state.pick("Tournament", "Toernooi")}</h2>
                <button class="icon-button icon-button--round" aria-label=move || state.pick("Close menu", "Menu sluiten") on:click=move |_| close()>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                </button>
            </div>
            <div class="sheet__body">
                <div class="menu-actions">
                    <Show when=move || !has_started()>
                        <button class="button" on:click=move |_| state.load_demo_players()>
                            {move || state.pick("Load 12 demo players", "12 demospelers laden")}
                        </button>
                    </Show>
                    <Show when=has_started>
                        <button class="button" on:click=move |_| state.new_tournament(true)>
                            {move || state.pick("New tournament (keeps the players)", "Nieuw toernooi (houdt de spelers)")}
                        </button>
                    </Show>
                    <button class="button button--danger" on:click=move |_| state.reset_everything()>
                        {move || state.pick("Clear everything", "Alles wissen")}
                    </button>
                </div>

                <section class="menu-section">
                    <div class="card__heading">
                        <span class="label">{saved_title}</span>
                        <Show when=move || state.saved_status.get() == SavedStatus::Offline>
                            <span class="muted muted--small">{move || state.pick("Offline", "Offline")}</span>
                        </Show>
                    </div>
                    <ul class="saved-list">
                        <For each=move || state.saved_players.with(|saved| saved.iter().map(|p| p.name.clone()).collect::<Vec<_>>()) key=|name| name.clone() let:name>
                            <li class="saved-list__row">
                                <span class="standings__name">{name.clone()}</span>
                                <button
                                    class="icon-button icon-button--small"
                                    aria-label={
                                        let name = name.clone();
                                        move || match state.locale() {
                                            Locale::En => format!("Delete {name} from the player database"),
                                            Locale::Nl => format!("{name} uit de spelersdatabase verwijderen"),
                                        }
                                    }
                                    on:click={
                                        let name = name.clone();
                                        move |_| state.delete_saved_player(name.clone())
                                    }
                                >
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"></path></svg>
                                </button>
                            </li>
                        </For>
                    </ul>
                </section>

                <nav class="menu-links" aria-label=move || state.pick("Other pages", "Andere pagina's")>
                    <a class="button" href="/life-counter/">{move || state.pick("Life counter", "Life counter")}</a>
                    <a class="button" href="/">{move || state.pick("Calendar", "Kalender")}</a>
                </nav>

                <div class="segmented segmented--small" role="group" aria-label=move || state.pick("Language", "Taal")>
                    {Locale::ALL
                        .map(|locale| {
                            let is_on = move || state.locale() == locale;
                            view! {
                                <button
                                    class="segmented__option"
                                    class:segmented__option--on=is_on
                                    aria-pressed=move || is_on().to_string()
                                    on:click=move |_| state.settings.update(|s| s.locale = locale)
                                >
                                    {locale.label()}
                                </button>
                            }
                        })}
                </div>
            </div>
        </section>
    }
}
