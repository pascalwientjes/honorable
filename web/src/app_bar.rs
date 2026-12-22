//! Shared page navigation: desktop tabs and an animated modal drawer on compact screens.

use leptos::prelude::*;

use crate::i18n::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Calendar,
    Calculator,
    Leaderboard,
    Manager,
    LifeCounter,
}

impl App {
    const ALL: [App; 5] = [
        App::Calendar,
        App::Manager,
        App::Leaderboard,
        App::LifeCounter,
        App::Calculator,
    ];

    /// Where the app is served; the build script puts each app at this path.
    pub fn href(self) -> &'static str {
        match self {
            App::Calendar => "/",
            App::Leaderboard => "/leaderboard/",
            App::Calculator => "/calculator/",
            App::Manager => "/manager/",
            App::LifeCounter => "/life-counter/",
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            App::Leaderboard => locale.pick("Leaderboard", "Ranglijst"),
            App::Calendar => locale.pick("Events", "Agenda"),
            App::Manager => locale.pick("Tournament", "Toernooi"),
            App::LifeCounter => "Life counter",
            App::Calculator => "Calculator",
        }
    }

    fn icon(self) -> impl IntoView {
        let shape = match self {
            App::Leaderboard => view! { <path d="M3 21V11h6v10M9 21V4h6v17M15 21v-7h6v7M2 21h20"></path> }.into_any(),
            App::Calculator => view! { <rect x="5" y="2" width="14" height="20" rx="2"></rect><path d="M8 6h8M8 11h2m4 0h2M8 15h2m4 0h2M8 19h2m4 0h2"></path> }.into_any(),
            App::Calendar => view! { <rect x="3" y="5" width="18" height="16" rx="3"></rect><path d="M3 10h18M8 3v4M16 3v4"></path> }.into_any(),
            App::Manager => view! { <path d="M8 4h8v4a4 4 0 0 1-8 0V4zM12 12v4M8 20h8M16 6h3a2 2 0 0 1-2 4h-1M8 6H5a2 2 0 0 0 2 4h1"></path> }.into_any(),
            App::LifeCounter => view! { <circle cx="9" cy="12" r="5"></circle><circle cx="16" cy="9" r="3"></circle> }.into_any(),
        };
        view! {
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                {shape}
            </svg>
        }
    }
}

/// `class` adds a class to the header, for an app that places or hides it differently.
#[component]
pub fn AppBar(
    active: App,
    #[prop(into)] locale: Signal<Locale>,
    #[prop(into)] on_locale_change: Callback<Locale>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    // One origin-wide preference wins over the page's legacy saved language.
    let saved = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|storage| storage.get_item(LANGUAGE_KEY).ok().flatten());
    let initial = preferred_locale(saved.as_deref(), locale.get_untracked());
    on_locale_change.run(initial);
    remember_locale(initial);
    let storage_listener = window_event_listener(leptos::ev::storage, move |event| {
        if event.key().as_deref() == Some(LANGUAGE_KEY) {
            if let Some(language) = event.new_value().as_deref().and_then(parse_locale) {
                on_locale_change.run(language);
            }
        }
    });
    on_cleanup(move || storage_listener.remove());
    let menu = NodeRef::<leptos::html::Dialog>::new();
    let expanded = RwSignal::new(false);
    let closing = RwSignal::new(false);
    let cycle = StoredValue::new(0_u32);
    let close_menu = move || {
        if closing.get_untracked() {
            return;
        }
        let token = cycle.get_value() + 1;
        cycle.set_value(token);
        let animate = expanded.get_untracked();
        batch(move || {
            expanded.set(false);
            closing.set(animate);
        });
        if !animate {
            if let Some(dialog) = menu.get() {
                dialog.close();
            }
            return;
        }
        set_timeout(
            move || {
                if cycle.get_value() == token {
                    if let Some(dialog) = menu.get() {
                        dialog.close();
                    }
                    closing.set(false);
                }
            },
            menu_motion_duration(),
        );
    };
    let resize = window_event_listener(leptos::ev::resize, move |_| {
        if window()
            .match_media("(min-width: 1080px)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches())
        {
            cycle.update_value(|value| *value += 1);
            expanded.set(false);
            closing.set(false);
            if let Some(dialog) = menu.get() {
                dialog.close();
            }
        }
    });
    on_cleanup(move || resize.remove());
    view! {
        <header class=format!("app-bar {class}")>
            <a class="app-bar__brand" href=App::Calendar.href()>
                <svg width="24" height="24" viewBox="0 0 26 26" aria-hidden="true">
                    <circle cx="10" cy="14" r="7" fill="currentColor"></circle>
                    <circle cx="19" cy="8" r="4" fill="currentColor" opacity=".6"></circle>
                </svg>
                <span>"SWU Arnhem"</span>
            </a>
            <nav class="app-bar__tabs" aria-label=move || locale.get().pick("Pages", "Pagina’s")>
                {App::ALL
                    .map(|app| {
                        view! {
                            <a
                                class="app-bar__tab"
                                class:app-bar__tab--on=app == active
                                href=app.href()
                                aria-current=(app == active).then_some("page")
                            >
                                {app.icon()}
                                <span>{move || app.label(locale.get())}</span>
                            </a>
                        }
                    })}
            </nav>
            <button type="button" class="app-bar__menu-button"
                aria-label=move || locale.get().pick("Open menu", "Menu openen")
                aria-expanded=move || expanded.get().to_string() aria-controls="app-navigation"
                on:click=move |_| {
                    if let Some(dialog) = menu.get() {
                        if dialog.open() { return; }
                        expanded.set(false);
                        closing.set(false);
                        if dialog.show_modal().is_ok() {
                            let token = cycle.get_value() + 1;
                            cycle.set_value(token);
                            // Native focus happens at the final, untransformed position. Start the visual
                            // slide only after that layout has painted, rather than racing a 16ms timer.
                            request_animation_frame(move || request_animation_frame(move || {
                                if cycle.get_value() == token {
                                    expanded.set(true);
                                }
                            }));
                        }
                    }
                }>
                <svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h16"></path></svg>
                <span>{move || locale.get().pick("Menu", "Menu")}</span>
            </button>
            <div class="app-bar__language" role="group" aria-label=move || locale.get().pick("Language", "Taal")>
                {Locale::ALL.map(|language| view! {
                    <button type="button" lang=language.code()
                        class="app-bar__language-option"
                        aria-label=language.pick("English", "Nederlands")
                        aria-pressed=move || (locale.get() == language).to_string()
                        on:click=move |_| { remember_locale(language); on_locale_change.run(language); }
                    >{language.label()}</button>
                })}
            </div>
        </header>
        <dialog node_ref=menu id="app-navigation" class="app-menu" class:app-menu--open=move || expanded.get() class:app-menu--closing=move || closing.get()
            aria-labelledby="app-menu-title"
            on:cancel=move |event: leptos::ev::Event| { event.prevent_default(); close_menu(); }>
            <button class="app-menu__scrim" type="button" tabindex="-1"
                aria-label=move || locale.get().pick("Close menu", "Menu sluiten") on:click=move |_| close_menu()></button>
            <div class="app-menu__panel">
                <div class="app-menu__head">
                    <div><span class="app-menu__eyebrow">"SWU ARNHEM"</span><h2 id="app-menu-title">{move || locale.get().pick("Explore the galaxy", "Ontdek het sterrenstelsel")}</h2></div>
                    <button class="app-menu__close" type="button" autofocus
                        aria-label=move || locale.get().pick("Close menu", "Menu sluiten") on:click=move |_| close_menu()>
                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"></path></svg>
                    </button>
                </div>
                <nav class="app-menu__links" aria-label=move || locale.get().pick("Pages", "Pagina’s")>
                    {App::ALL.into_iter().map(|app| view! {
                        <a class="app-menu__link" href=app.href() aria-current=(app == active).then_some("page")
                            on:click=move |event| {
                                if event.button() == 0 && !event.ctrl_key() && !event.meta_key() && !event.shift_key() && !event.alt_key() {
                                    event.prevent_default();
                                    close_menu();
                                    set_timeout(move || { let _ = window().location().set_href(app.href()); }, menu_motion_duration());
                                }
                            }>
                            <span class="app-menu__icon">{app.icon()}</span>
                            <span>{move || app.label(locale.get())}</span>
                            <span class="app-menu__arrow" aria-hidden="true">"↗"</span>
                        </a>
                    }).collect_view()}
                </nav>
                <div class="app-menu__footer"><span class="app-menu__suns" aria-hidden="true">"● ◦"</span><p>{move || locale.get().pick("One community. Two suns.", "Eén community. Twee zonnen.")}</p><span>"STAR WARS: UNLIMITED · ARNHEM"</span></div>
            </div>
        </dialog>
    }
}

/// Keep the native dialog in the top layer through the exit animation, unless motion is reduced.
fn menu_motion_duration() -> std::time::Duration {
    if window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
    {
        std::time::Duration::ZERO
    } else {
        std::time::Duration::from_millis(300)
    }
}

const LANGUAGE_KEY: &str = "twin_suns.locale.v1";
fn parse_locale(value: &str) -> Option<Locale> {
    match value {
        "en" => Some(Locale::En),
        "nl" => Some(Locale::Nl),
        _ => None,
    }
}
fn preferred_locale(saved: Option<&str>, fallback: Locale) -> Locale {
    saved.and_then(parse_locale).unwrap_or(fallback)
}
fn remember_locale(locale: Locale) {
    if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.set_item(LANGUAGE_KEY, locale.code());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_language_wins_over_independent_page_settings() {
        for page_locale in Locale::ALL {
            assert_eq!(preferred_locale(Some("nl"), page_locale), Locale::Nl);
            assert_eq!(preferred_locale(Some("en"), page_locale), Locale::En);
            assert_eq!(preferred_locale(None, page_locale), page_locale);
            assert_eq!(preferred_locale(Some("invalid"), page_locale), page_locale);
        }
        assert_eq!(parse_locale("en"), Some(Locale::En));
        assert_eq!(parse_locale("Nl"), None);
    }
}
