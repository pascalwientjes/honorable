use leptos::prelude::*;

use super::agenda::{EventRow, group_class};
use super::schedule::{Day, Event};
use super::{Calendar, text};

/// Monday first, as calendars in the Netherlands start the week.
const WEEK: [u32; 7] = [1, 2, 3, 4, 5, 6, 0];

/// One cell of the month grid.
#[derive(Clone, PartialEq)]
struct Cell {
    day: Day,
    in_month: bool,
    events: Vec<Event>,
}

#[component]
pub fn MonthView() -> impl IntoView {
    let state = expect_context::<Calendar>();
    let cells = Memo::new(move |_| {
        let first = state.month.get();
        let lead = (first.weekday() + 6) % 7;
        let days = Day::days_in_month(first.year, first.month);
        let weeks = (lead + days).div_ceil(7);
        let start = first.add_days(-(lead as i64));
        let end = start.add_days(weeks as i64 * 7 - 1);
        let events = state.events_between(start, end);
        (0..weeks * 7)
            .map(|offset| {
                let day = start.add_days(offset as i64);
                Cell {
                    day,
                    in_month: day.month == first.month,
                    events: events.iter().filter(|e| e.day == day).cloned().collect(),
                }
            })
            .collect::<Vec<_>>()
    });
    // Which way the last month change went, so the new days slide in from that side.
    let direction = RwSignal::new("");
    let move_month = move |months: i32| {
        direction.set(if months < 0 { "back" } else { "forward" });
        state.month.update(|m| *m = m.month_start(months));
        let month = state.month.get_untracked();
        // On a phone the day below the grid follows the month: today when it's this month, else the first.
        let today = state.today;
        state.selected_day.set(if today.month_start(0) == month {
            today
        } else {
            month
        });
    };
    let day_events = move || {
        let day = state.selected_day.get();
        state.events_between(day, day)
    };

    view! {
        <section class="month" aria-label=move || state.pick("Month", "Maand")>
            <div class="month__head">
                <button class="icon-button" aria-label=move || state.pick("Previous month", "Vorige maand") on:click=move |_| move_month(-1)>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true"><path d="M15 6l-6 6 6 6"></path></svg>
                </button>
                <h2 class="month__title" aria-live="polite">{move || text::month_title(state.locale(), state.month.get())}</h2>
                <button class="icon-button" aria-label=move || state.pick("Next month", "Volgende maand") on:click=move |_| move_month(1)>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true"><path d="M9 6l6 6-6 6"></path></svg>
                </button>
            </div>
            <div class="month__weekdays" aria-hidden="true">
                {WEEK.map(|weekday| view! { <span class="label">{move || text::weekday_short(state.locale(), weekday)}</span> })}
            </div>
            <div class="month__grid" data-direction=direction>
                <For each=move || cells.get() key=|cell| (cell.day, cell.events.iter().map(|e| e.id.clone()).collect::<Vec<_>>()) let:cell>
                    <MonthCell cell=cell />
                </For>
            </div>
            <Show when=move || !state.wide.get()>
                <div class="month__day">
                    <h3 class="label">{move || text::day_title(state.locale(), state.selected_day.get())}</h3>
                    <Show
                        when=move || !day_events().is_empty()
                        fallback=move || view! { <p class="muted">{move || state.pick("Nothing on this day.", "Niets op deze dag.")}</p> }
                    >
                        <ul class="event-list">
                            {move || day_events().into_iter().map(|event| view! { <li><EventRow event=event /></li> }).collect_view()}
                        </ul>
                    </Show>
                </div>
            </Show>
        </section>
    }
}

#[component]
fn MonthCell(cell: Cell) -> impl IntoView {
    let state = expect_context::<Calendar>();
    let day = cell.day;
    let is_today = day == state.today;
    let is_past = day < state.today;
    let label = {
        let events = cell.events.clone();
        move || {
            let locale = state.locale();
            let titles: Vec<&str> = events.iter().map(|e| text::title(locale, e)).collect();
            let date = text::day_title(locale, day);
            if titles.is_empty() {
                date
            } else {
                format!("{date}: {}", titles.join(", "))
            }
        }
    };
    let events = cell.events;
    let in_month = cell.in_month;

    // A laptop shows each event as its own button in the cell; a phone makes the cell one button that picks the day.
    view! {
        {move || {
            if state.wide.get() {
                let chips = events.clone();
                view! {
                    <div class="cell cell--wide" class:cell--other=!in_month class:cell--today=is_today class:cell--past=is_past>
                        <span class="cell__num" aria-hidden="true">{day.day}</span>
                        <span class="visually-hidden">{text::day_title(state.locale(), day)}</span>
                        {chips
                            .into_iter()
                            .map(|event| {
                                let kind = event.kind;
                                view! {
                                    <button class=format!("chip {}", group_class(kind.group())) on:click=move |_| state.show(&event)>
                                        {move || text::short_title(state.locale(), kind)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            } else {
                let dots = events.clone();
                let is_selected = move || state.selected_day.get() == day;
                view! {
                    <button
                        class="cell"
                        class:cell--other=!in_month
                        class:cell--today=is_today
                        class:cell--past=is_past
                        class:cell--selected=is_selected
                        aria-pressed=move || is_selected().to_string()
                        aria-label=label.clone()
                        on:click=move |_| state.selected_day.set(day)
                    >
                        <span class="cell__num">{day.day}</span>
                        <span class="cell__dots">
                            {dots.iter().map(|event| view! { <i class=format!("dot {}", group_class(event.kind.group()))></i> }).collect_view()}
                        </span>
                    </button>
                }
                    .into_any()
            }
        }}
    }
}
