use leptos::prelude::*;

use super::agenda::group_class;
use super::schedule::Group;
use super::{Calendar, keep_focus, text};
use crate::i18n::Locale;

/// "Add to my calendar": the kinds of night a player wants and the year, as one calendar file.
#[component]
pub fn ExportSheet() -> impl IntoView {
    let state = expect_context::<Calendar>();
    // Everything is picked at first, as the old "Add full year" gave everything.
    let picked = RwSignal::new(Group::ALL.to_vec());
    let year = RwSignal::new(state.today.year);
    let events = Memo::new(move |_| {
        let picked = picked.get();
        state
            .year_events(year.get())
            .into_iter()
            .filter(|e| picked.contains(&e.kind.group()))
            .collect::<Vec<_>>()
    });
    let count_of = move |group: Group| {
        state
            .year_events(year.get())
            .iter()
            .filter(|e| e.kind.group() == group)
            .count()
    };
    let close = move || state.export_open.set(false);
    let close_button = NodeRef::new();
    keep_focus(close_button);
    let download_label = move || {
        let count = events.with(Vec::len);
        match (count, state.locale()) {
            (0, Locale::En) => "Pick at least one".to_string(),
            (0, Locale::Nl) => "Kies er minstens één".to_string(),
            (n, Locale::En) => format!("Download {n} events"),
            (n, Locale::Nl) => format!("{n} evenementen downloaden"),
        }
    };

    view! {
        <div class="backdrop" on:click=move |_| close()></div>
        <section class="sheet sheet--export" role="dialog" aria-modal="true" aria-labelledby="export-title">
            <div class="sheet__grabber" aria-hidden="true"></div>
            <div class="sheet__head">
                <h2 id="export-title" class="sheet__title">{move || state.pick("Add to my calendar", "Aan mijn agenda toevoegen")}</h2>
                <button
                    node_ref=close_button
                    class="icon-button icon-button--round"
                    aria-label=move || state.pick("Close", "Sluiten")
                    on:click=move |_| close()
                >
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                </button>
            </div>
            <p class="muted muted--body">
                {move || state.pick(
                    "Pick the nights you play. You get one file that your phone's calendar app opens.",
                    "Kies de avonden die je speelt. Je krijgt één bestand dat de agenda-app van je telefoon opent.",
                )}
            </p>
            <div class="pick-list" role="group" aria-label=move || state.pick("Kinds of event", "Soorten evenementen")>
                {Group::ALL
                    .map(|group| {
                        let is_on = move || picked.with(|p| p.contains(&group));
                        let detail = move || {
                            let count = count_of(group);
                            match state.locale() {
                                Locale::En => format!("{count} event{} in {}", if count == 1 { "" } else { "s" }, year.get()),
                                Locale::Nl => format!("{count} evenement{} in {}", if count == 1 { "" } else { "en" }, year.get()),
                            }
                        };
                        view! {
                            <button
                                class="pick"
                                class:pick--on=is_on
                                aria-pressed=move || is_on().to_string()
                                on:click=move |_| {
                                    picked
                                        .update(|p| {
                                            if p.contains(&group) {
                                                p.retain(|g| *g != group);
                                            } else {
                                                p.push(group);
                                            }
                                        })
                                }
                            >
                                <i class=format!("dot {}", group_class(group)) aria-hidden="true"></i>
                                <span class="pick__text">
                                    <strong>{move || text::group_label(state.locale(), group)}</strong>
                                    <span class="muted muted--small">{detail}</span>
                                </span>
                                <span class="pick__box" aria-hidden="true">
                                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.4"><path d="M5 12l5 5 9-10"></path></svg>
                                </span>
                            </button>
                        }
                    })}
            </div>
            <div class="segmented" role="group" aria-label=move || state.pick("Year", "Jaar")>
                {[state.today.year, state.today.year + 1]
                    .map(|option| {
                        let is_on = move || year.get() == option;
                        view! {
                            <button
                                class="segmented__option"
                                class:segmented__option--on=is_on
                                aria-pressed=move || is_on().to_string()
                                on:click=move |_| year.set(option)
                            >
                                {option}
                            </button>
                        }
                    })}
            </div>
            <button
                class="button button--primary"
                disabled=move || events.with(Vec::is_empty)
                on:click=move |_| {
                    events.with_untracked(|list| state.download(list, year.get_untracked(), false));
                    close();
                }
            >
                {download_label}
            </button>
        </section>
    }
}
