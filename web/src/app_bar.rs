//! The header every app shows on top, with a tab for each app. Its styles are in `app-bar.css`.

use leptos::prelude::*;

use crate::i18n::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Calendar,
    Calculator,
    Manager,
    LifeCounter,
}

impl App {
    const ALL: [App; 4] = [
        App::Calendar,
        App::Manager,
        App::LifeCounter,
        App::Calculator,
    ];

    /// Where the app is served; the build script puts each app at this path.
    pub fn href(self) -> &'static str {
        match self {
            App::Calendar => "/",
            App::Calculator => "/calculator/",
            App::Manager => "/manager/",
            App::LifeCounter => "/life-counter/",
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            App::Calendar => locale.pick("Events", "Agenda"),
            App::Manager => locale.pick("Tournament", "Toernooi"),
            App::LifeCounter => "Life counter",
            App::Calculator => "Calculator",
        }
    }

    fn icon(self) -> impl IntoView {
        let shape = match self {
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
    view! {
        <header class=format!("app-bar {class}")>
            <a class="app-bar__brand" href=App::Calendar.href()>
                <svg width="24" height="24" viewBox="0 0 26 26" aria-hidden="true">
                    <circle cx="10" cy="14" r="7" fill="currentColor"></circle>
                    <circle cx="19" cy="8" r="4" fill="currentColor" opacity=".6"></circle>
                </svg>
                <span>"SWU Arnhem"</span>
            </a>
            <nav class="app-bar__tabs" aria-label="Apps">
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
