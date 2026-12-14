use leptos::prelude::*;

use super::schedule::{Day, Event, Group};
use super::{Calendar, text};
use crate::i18n::Locale;

/// How many events the list shows at first, and adds per "Show more".
const PAGE: usize = 30;

/// Colour class per kind of event, shared with the month view and the details.
pub fn group_class(group: Group) -> &'static str {
    match group {
        Group::TwinSuns => "kind--twin-suns",
        Group::Premier => "kind--premier",
        Group::Draft => "kind--draft",
        Group::Special => "kind--special",
    }
}

#[component]
pub fn AgendaView() -> impl IntoView {
    let state = expect_context::<Calendar>();
    let limit = RwSignal::new(PAGE);
    // Today's events stay in the list all day; the agenda runs to the end of next year.
    let upcoming = Memo::new(move |_| {
        state.events_between(state.today, Day::new(state.today.year + 1, 12, 31))
    });
    let next = move || upcoming.with(|events| events.first().cloned());
    let groups = move || {
        let locale = state.locale();
        let shown = limit.get();
        let mut groups: Vec<(String, Vec<Event>)> = Vec::new();
        upcoming.with(|events| {
            for event in events.iter().skip(1).take(shown) {
                let title = text::month_title(locale, event.day);
                match groups.last_mut() {
                    Some((last, items)) if *last == title => items.push(event.clone()),
                    _ => groups.push((title, vec![event.clone()])),
                }
            }
        });
        groups
    };
    let has_more = move || upcoming.with(|events| events.len() > limit.get() + 1);

    view! {
        <section class="agenda" aria-label=move || state.pick("Upcoming events", "Komende evenementen")>
            {move || next().map(|event| view! { <NextUp event=event /> })}
            <div class="filters" role="group" aria-label=move || state.pick("Show", "Toon")>
                {Group::ALL
                    .map(|group| {
                        let is_on = move || state.shows(group);
                        view! {
                            <button
                                class="filter"
                                class:filter--on=is_on
                                aria-pressed=move || is_on().to_string()
                                on:click=move |_| {
                                    state
                                        .settings
                                        .update(|s| {
                                            if s.groups.contains(&group) {
                                                // The last kind left stays: an empty agenda helps nobody.
                                                if s.groups.len() > 1 {
                                                    s.groups.retain(|g| *g != group);
                                                }
                                            } else {
                                                s.groups.push(group);
                                            }
                                        })
                                }
                            >
                                <i class=format!("dot {}", group_class(group)) aria-hidden="true"></i>
                                {move || text::group_label(state.locale(), group)}
                            </button>
                        }
                    })}
            </div>
            <For
                each=groups
                key=|(title, items)| (title.clone(), items.iter().map(|e| e.id.clone()).collect::<Vec<_>>())
                let:group
            >
                <div class="agenda__month">
                    <h2 class="label">{group.0.clone()}</h2>
                    <ul class="event-list">
                        {group.1.into_iter().map(|event| view! { <li><EventRow event=event /></li> }).collect_view()}
                    </ul>
                </div>
            </For>
            <Show when=has_more>
                <button class="button" on:click=move |_| limit.update(|l| *l += PAGE)>
                    {move || state.pick("Show more", "Meer tonen")}
                </button>
            </Show>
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
        </section>
    }
}

#[component]
fn NextUp(event: Event) -> impl IntoView {
    let state = expect_context::<Calendar>();
    let day = event.day;
    let days_away = day.ordinal() - state.today.ordinal();
    let open = event.clone();
    view! {
        <button class="next-up" on:click=move |_| state.show(&open)>
            <span class="next-up__date" aria-hidden="true">
                <span>{move || text::weekday_short(state.locale(), day.weekday()).to_uppercase()}</span>
                <strong>{day.day}</strong>
                <span>{move || text::month_short(state.locale(), day.month).to_uppercase()}</span>
            </span>
            <span class="next-up__text">
                <span class="label label--accent">
                    {move || state.pick("Next up", "Hierna")} " · " {move || text::relative(state.locale(), days_away)}
                </span>
                <span class="visually-hidden">{move || text::long_date(state.locale(), day)}</span>
                <strong class="next-up__title">{
                    let event = event.clone();
                    move || text::title(state.locale(), &event)
                }</strong>
                <span class="muted">
                    {
                        let event = event.clone();
                        move || text::time(state.locale(), &event)
                    } " · " {event.venue.info().name}
                </span>
            </span>
        </button>
    }
}

#[component]
pub fn EventRow(event: Event) -> impl IntoView {
    let state = expect_context::<Calendar>();
    let day = event.day;
    let kind = event.kind;
    let id = event.id.clone();
    let is_open = move || {
        state
            .open
            .with(|open| open.as_ref().is_some_and(|(_, open_id)| *open_id == id))
    };
    let venue = event.venue.info().name;
    let time = {
        let event = event.clone();
        move || text::time(state.locale(), &event)
    };
    view! {
        <button class="event-row" class:event-row--open=is_open on:click=move |_| state.show(&event)>
            <span class="visually-hidden">{move || text::long_date(state.locale(), day)}</span>
            <span class="event-row__date" aria-hidden="true">
                <span class="event-row__weekday">{move || text::weekday_short(state.locale(), day.weekday()).to_uppercase()}</span>
                <span class="event-row__day">{day.day}</span>
            </span>
            <span class="event-row__text">
                <span class="event-row__title">
                    <i class=format!("dot {}", group_class(kind.group())) aria-hidden="true"></i>
                    <strong>{
                        let event = event.clone();
                        move || text::title(state.locale(), &event)
                    }</strong>
                </span>
                <span class="muted">{time} " · " {venue}</span>
            </span>
            <svg class="chevron" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true">
                <path d="M9 6l6 6-6 6"></path>
            </svg>
        </button>
    }
}
