//! Motion shared by the apps. Its styles are in each app's `style.css`, under "Motion".

use leptos::prelude::*;
use std::time::Duration;

/// How long a sheet takes to leave; matches the `sheet-out` animation in the styles.
const LEAVE: Duration = Duration::from_millis(200);

/// Like `<Show>`, but a sheet and its backdrop animate out before they leave the page. The wrapper is
/// `display: contents`, so it doesn't change the layout.
#[component]
pub fn Presence(#[prop(into)] when: Signal<bool>, children: ChildrenFn) -> impl IntoView {
    view! {
        <AnimatedShow when=when show_class="presence" hide_class="presence presence--leaving" hide_delay=LEAVE>
            {children()}
        </AnimatedShow>
    }
}
