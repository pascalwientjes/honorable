//! The header every app shows on top, with a tab for each of the three apps. Its styles are in `app-bar.css`.

use leptos::prelude::*;

use crate::i18n::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Calendar,
    Manager,
    LifeCounter,
}

impl App {
    const ALL: [App; 3] = [App::Calendar, App::Manager, App::LifeCounter];

    /// Where the app is served; the build script puts each app at this path.
    pub fn href(self) -> &'static str {
        match self {
            App::Calendar => "/",
            App::Manager => "/manager/",
            App::LifeCounter => "/life-counter/",
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            App::Calendar => locale.pick("Events", "Agenda"),
            App::Manager => locale.pick("Tournament", "Toernooi"),
            App::LifeCounter => "Life counter",
        }
    }

    fn icon(self) -> impl IntoView {
        let shape = match self {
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
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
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
        </header>
    }
}
