use leptos::prelude::*;

use super::agenda::group_class;
use super::{Calendar, keep_focus, text};

/// One event: what, when, where, how it repeats, and the actions. A sheet on a phone, a column on a laptop.
#[component]
pub fn EventDetails() -> impl IntoView {
    let state = expect_context::<Calendar>();
    // The last open event stays while the sheet animates out, so the sheet doesn't empty as it leaves.
    let shown = Memo::new(move |last: Option<&Option<_>>| {
        state.open_event().or_else(|| last.cloned().flatten())
    });
    view! {
        {move || {
            shown
                .get()
                .map(|event| {
                    let locale = state.locale();
                    let venue = event.venue.info();
                    let add = event.clone();
                    let close = NodeRef::new();
                    keep_focus(close);
                    view! {
                        <div class="details">
                            <div class="details__head">
                                <span class=format!("badge {}", group_class(event.kind.group()))>{text::kind_label(locale, event.kind)}</span>
                                <button
                                    node_ref=close
                                    class="icon-button icon-button--round"
                                    aria-label=state.pick("Close event details", "Details sluiten")
                                    on:click=move |_| state.open.set(None)
                                >
                                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                                </button>
                            </div>
                            <h2 class="details__title">{text::title(locale, &event).to_owned()}</h2>
                            <p class="details__description">{text::description(locale, &event)}</p>
                            <dl class="details__facts">
                                <div>
                                    <dt class="label">{state.pick("When", "Wanneer")}</dt>
                                    <dd>
                                        <strong>{text::long_date(locale, event.day)}</strong>
                                        <span class="muted">{text::time(locale, &event)}</span>
                                    </dd>
                                </div>
                                <div>
                                    <dt class="label">{state.pick("Where", "Waar")}</dt>
                                    <dd>
                                        <strong>{venue.name}</strong>
                                        {venue.address.map(|address| view! { <span class="muted">{address}</span> })}
                                    </dd>
                                </div>
                                <p class="details__repeat">{text::repeat(locale, &event).to_owned()}</p>
                            </dl>
                            <button class="button button--primary" on:click=move |_| state.download(std::slice::from_ref(&add), add.day.year, true)>
                                {state.pick("Add to my calendar", "Aan mijn agenda toevoegen")}
                            </button>
                            <div class="details__links">
                                {venue
                                    .directions
                                    .map(|url| {
                                        view! {
                                            <a class="button" href=url target="_blank" rel="noopener">
                                                {state.pick("Directions", "Route")}
                                            </a>
                                        }
                                    })}
                                <a class="button" href=event.website().to_owned() target="_blank" rel="noopener">
                                    {state.pick("Website", "Website")}
                                </a>
                            </div>
                        </div>
                    }
                })
        }}
    }
}
