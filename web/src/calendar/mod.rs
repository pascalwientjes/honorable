//! The SWU Arnhem calendar, the site's homepage: what's on next, the agenda by type, a month view, and the events a
//! player picks as a file for their own calendar app.

mod agenda;
mod details;
mod export;
mod ics;
#[cfg(not(target_arch = "wasm32"))]
pub mod legacy;
mod month;
pub mod schedule;
mod text;

use leptos::ev;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use wasm_bindgen::JsCast;

use crate::app_bar::{App, AppBar};
use crate::i18n::Locale;
use crate::motion::Presence;
use schedule::{Day, Event, Group};

const SETTINGS_KEY: &str = "twin_suns.calendar.settings.v1";
const TOAST_ON_SCREEN: Duration = Duration::from_millis(2800);
/// From this width the month and the agenda sit side by side.
const WIDE_QUERY: &str = "(min-width: 960px)";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    #[default]
    List,
    Month,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Locale,
    #[serde(default)]
    pub view: View,
    /// The kinds of event shown; never empty.
    #[serde(default = "all_groups")]
    pub groups: Vec<Group>,
}

fn all_groups() -> Vec<Group> {
    Group::ALL.to_vec()
}

#[derive(Clone, Copy)]
pub struct Calendar {
    pub events_by_year: RwSignal<HashMap<i32, Vec<schedule::ManagedEvent>>>,
    requested: RwSignal<HashSet<i32>>,
    pub settings: RwSignal<Settings>,
    pub today: Day,
    pub wide: RwSignal<bool>,
    /// The first day of the month on screen.
    pub month: RwSignal<Day>,
    pub selected_day: RwSignal<Day>,
    /// The event whose details are open: its day and id.
    pub open: RwSignal<Option<(Day, String)>>,
    pub export_open: RwSignal<bool>,
    pub toast: RwSignal<Option<(u32, String)>>,
    next_toast: StoredValue<u32>,
}

impl Calendar {
    pub fn year_events(&self, year: i32) -> Vec<Event> {
        if !(2020..=2100).contains(&year) {
            return Vec::new();
        }
        if !self.requested.with_untracked(|years| years.contains(&year)) {
            self.requested.update(|years| {
                years.insert(year);
            });
            let key = format!("calendar.database.year.v1.{year}");
            if let Some(raw) = window()
                .local_storage()
                .ok()
                .flatten()
                .and_then(|s| s.get_item(&key).ok().flatten())
            {
                if let Ok(saved) = serde_json::from_str::<Vec<schedule::ManagedEvent>>(&raw) {
                    self.events_by_year.update(|years| {
                        years.insert(year, saved);
                    });
                }
            }
            let state = *self;
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(response) =
                    gloo_net::http::Request::get(&format!("/api/events?year={year}"))
                        .send()
                        .await
                {
                    if response.ok() {
                        if let Ok(events) = response.json::<Vec<schedule::ManagedEvent>>().await {
                            if let Some(storage) = window().local_storage().ok().flatten() {
                                if let Ok(raw) = serde_json::to_string(&events) {
                                    let _ = storage.set_item(&key, &raw);
                                }
                            }
                            state.events_by_year.update(|years| {
                                years.insert(year, events);
                            });
                            return;
                        }
                    }
                }
                state.show_toast(state.pick("Calendar unavailable. Saved dates are shown when available.", "Agenda niet beschikbaar. Opgeslagen datums worden getoond indien beschikbaar.").into());
            });
        }
        self.events_by_year.with(|years| {
            schedule::database_events(year, years.get(&year).map(Vec::as_slice).unwrap_or(&[]))
        })
    }

    pub fn locale(&self) -> Locale {
        self.settings.with(|s| s.locale)
    }

    pub fn pick(&self, en: &'static str, nl: &'static str) -> &'static str {
        self.locale().pick(en, nl)
    }

    pub fn shows(&self, group: Group) -> bool {
        self.settings.with(|s| s.groups.contains(&group))
    }

    /// The shown events from `from` up to and including `to`.
    pub fn events_between(&self, from: Day, to: Day) -> Vec<Event> {
        let groups = self.settings.with(|s| s.groups.clone());
        (from.year..=to.year)
            .flat_map(|year| self.year_events(year))
            .filter(|e| e.day >= from && e.day <= to && groups.contains(&e.kind.group()))
            .collect()
    }

    pub fn open_event(&self) -> Option<Event> {
        let (day, id) = self.open.get()?;
        self.year_events(day.year).into_iter().find(|e| e.id == id)
    }

    pub fn show(&self, event: &Event) {
        self.open.set(Some((event.day, event.id.clone())));
    }

    pub fn show_toast(&self, message: String) {
        let id = self.next_toast.get_value() + 1;
        self.next_toast.set_value(id);
        self.toast.set(Some((id, message)));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.with_untracked(|t| t.as_ref().is_some_and(|(shown, _)| *shown == id)) {
                    toast.set(None);
                }
            },
            TOAST_ON_SCREEN,
        );
    }

    /// Hands the events to the browser as a calendar file, which a phone opens in its calendar app.
    pub fn download(&self, events: &[Event], year: i32, single: bool) {
        let locale = self.locale();
        let name = match locale {
            Locale::En => format!("SWU Arnhem Events {year}"),
            Locale::Nl => format!("SWU Arnhem-evenementen {year}"),
        };
        let file = ics::calendar(events, &name, locale, &utc_stamp());
        let file_name = ics::file_name(year, single.then(|| &events[0]));
        if let Err(error) = save_file(&file, &file_name) {
            leptos::logging::warn!("Could not make the calendar file: {error:?}");
            self.show_toast(
                self.pick(
                    "Couldn't make the calendar file",
                    "Agendabestand maken lukte niet",
                )
                .into(),
            );
            return;
        }
        self.show_toast(match (single, locale) {
            (true, Locale::En) => "Calendar event downloaded".into(),
            (true, Locale::Nl) => "Agenda-item gedownload".into(),
            (false, Locale::En) => format!("{} events downloaded", events.len()),
            (false, Locale::Nl) => format!("{} evenementen gedownload", events.len()),
        });
    }
}

fn utc_stamp() -> String {
    let iso: String = js_sys::Date::new_0().to_iso_string().into();
    // 2026-12-13T21:30:00.000Z → 20261213T213000Z
    let without_millis = iso.split('.').next().unwrap_or_default();
    format!("{}Z", without_millis.replace(['-', ':'], ""))
}

fn save_file(contents: &str, file_name: &str) -> Result<(), wasm_bindgen::JsValue> {
    let parts = js_sys::Array::of1(&contents.into());
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/calendar;charset=utf-8");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let link: web_sys::HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(file_name);
    link.click();
    web_sys::Url::revoke_object_url(&url)
}

/// For a dialog: moves focus to `target` once it is on the page, and back to what had focus before when the dialog
/// goes away (if that is still on the page).
pub fn keep_focus(target: NodeRef<leptos::html::Button>) {
    let previous = send_wrapper::SendWrapper::new(document().active_element());
    Effect::new(move |_| {
        if let Some(button) = target.get() {
            let _ = button.focus();
        }
    });
    on_cleanup(move || {
        if let Some(element) = previous
            .take()
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            && element.is_connected()
        {
            let _ = element.focus();
        }
    });
}

fn today() -> Day {
    let now = js_sys::Date::new_0();
    Day::new(
        now.get_full_year() as i32,
        now.get_month() + 1,
        now.get_date(),
    )
}

fn load_settings() -> Settings {
    let saved = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|storage| storage.get_item(SETTINGS_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok());
    match saved {
        Some(settings) if !settings.groups.is_empty() => settings,
        _ => Settings {
            locale: window()
                .navigator()
                .language()
                .map(|tag| Locale::from_language_tag(&tag))
                .unwrap_or_default(),
            view: View::List,
            groups: all_groups(),
        },
    }
}

fn save_settings(settings: &Settings) {
    let Some(storage) = window().local_storage().ok().flatten() else {
        return;
    };
    if let Ok(json) = serde_json::to_string(settings)
        && let Err(error) = storage.set_item(SETTINGS_KEY, &json)
    {
        leptos::logging::warn!("Could not save the calendar settings: {error:?}");
    }
}

#[component]
pub fn CalendarPage() -> impl IntoView {
    let today = today();
    let media = window().match_media(WIDE_QUERY).ok().flatten();
    let state = Calendar {
        events_by_year: RwSignal::new(HashMap::new()),
        requested: RwSignal::new(HashSet::new()),
        settings: RwSignal::new(load_settings()),
        today,
        wide: RwSignal::new(media.as_ref().is_some_and(|m| m.matches())),
        month: RwSignal::new(today.month_start(0)),
        selected_day: RwSignal::new(today),
        open: RwSignal::new(None),
        export_open: RwSignal::new(false),
        toast: RwSignal::new(None),
        next_toast: StoredValue::new(0),
    };
    provide_context(state);
    Effect::new(move |_| {
        let settings = state.settings.get();
        save_settings(&settings);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", settings.locale.code());
        }
    });

    // The layout follows the window: side by side from 960px, one view at a time below.
    if let Some(media) = media {
        let wide = state.wide;
        let on_change = wasm_bindgen::closure::Closure::<dyn Fn(web_sys::MediaQueryListEvent)>::new(
            move |event: web_sys::MediaQueryListEvent| wide.set(event.matches()),
        );
        let _ =
            media.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
        // The page lives as long as the tab, so the listener does too.
        on_change.forget();
    }

    // An installed app can be resumed days later: then today's highlight and "Next up" are stale, so start afresh.
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if document().visibility_state() == web_sys::VisibilityState::Visible
            && self::today() != today
        {
            let _ = window().location().reload();
        }
    });
    on_cleanup(move || resumed.remove());

    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() != "Escape" {
            return;
        }
        if state.export_open.get_untracked() {
            state.export_open.set(false);
        } else if state.open.with_untracked(Option::is_some) {
            state.open.set(None);
        }
    });
    on_cleanup(move || escape.remove());

    let view_mode = move || state.settings.with(|s| s.view);
    let set_view = move |view: View| state.settings.update(|s| s.view = view);

    view! {
        <div class="app">
            <AppBar active=App::Calendar locale=Signal::derive(move || state.locale()) on_locale_change=move |locale| state.settings.update(|settings| settings.locale = locale) />
            <header class="top">
                <div class="top__row">
                    <div class="top__titles">
                        <span class="label">"SWU Arnhem"</span>
                        <h1 class="top__heading">{move || state.pick("What's on", "Agenda")}</h1>
                    </div>
                    <div class="top__actions">
                        <button
                            class="icon-button"
                            aria-label=move || state.pick("Add events to my calendar", "Evenementen aan mijn agenda toevoegen")
                            on:click=move |_| state.export_open.set(true)
                        >
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                                <rect x="3" y="5" width="18" height="16" rx="3"></rect>
                                <path d="M3 10h18M8 3v4M16 3v4M12 13v5M9.5 15.5L12 18l2.5-2.5"></path>
                            </svg>
                        </button>
                    </div>
                </div>
                <Show when=move || !state.wide.get()>
                    <div class="segmented" role="group" aria-label=move || state.pick("View", "Weergave")>
                        <button
                            class="segmented__option"
                            class:segmented__option--on=move || view_mode() == View::List
                            aria-pressed=move || (view_mode() == View::List).to_string()
                            on:click=move |_| set_view(View::List)
                        >
                            {move || state.pick("List", "Lijst")}
                        </button>
                        <button
                            class="segmented__option"
                            class:segmented__option--on=move || view_mode() == View::Month
                            aria-pressed=move || (view_mode() == View::Month).to_string()
                            on:click=move |_| set_view(View::Month)
                        >
                            {move || state.pick("Month", "Maand")}
                        </button>
                    </div>
                </Show>
            </header>

            <div class="body">
                <Show when=move || state.wide.get() || view_mode() == View::Month>
                    <month::MonthView />
                </Show>
                // On a laptop the agenda stays mounted while an event is open, so its "Show more" pages and the
                // row that opened the event are still there when the details close.
                <Show when=move || state.wide.get() || view_mode() == View::List>
                    <div class="agenda-wrap" class:agenda-wrap--hidden=move || state.wide.get() && state.open.with(Option::is_some)>
                        <agenda::AgendaView />
                    </div>
                </Show>
                <Show when=move || state.wide.get() && state.open.with(Option::is_some)>
                    <aside class="side" aria-label=move || state.pick("Event details", "Details van het evenement")>
                        <details::EventDetails />
                    </aside>
                </Show>
            </div>

            <Presence when=Signal::derive(move || !state.wide.get() && state.open.with(Option::is_some))>
                <div class="backdrop" on:click=move |_| state.open.set(None)></div>
                <section class="sheet" role="dialog" aria-modal="true" aria-label=move || state.pick("Event details", "Details van het evenement")>
                    <div class="sheet__grabber" aria-hidden="true"></div>
                    <details::EventDetails />
                </section>
            </Presence>
            <Presence when=state.export_open>
                <export::ExportSheet />
            </Presence>
            // Always mounted: screen readers announce a change in a live region, not a region added with its text.
            <div class="toast" class:toast--shown=move || state.toast.with(Option::is_some) role="status">
                {move || state.toast.get().map(|(_, message)| message)}
            </div>
        </div>
    }
}
