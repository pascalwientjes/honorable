use leptos::prelude::*;

use super::game::TokenMode;
use super::{LifeCounter, Overlay, format_short_time};
use crate::i18n::Msg;

#[component]
pub fn DieIcon() -> impl IntoView {
    view! {
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
            <rect x="3" y="3" width="18" height="18" rx="4"></rect>
            <circle cx="8.5" cy="8.5" r="1.3" fill="currentColor"></circle>
            <circle cx="15.5" cy="15.5" r="1.3" fill="currentColor"></circle>
            <circle cx="12" cy="12" r="1.3" fill="currentColor"></circle>
        </svg>
    }
}

#[component]
pub fn CoinIcon() -> impl IntoView {
    view! {
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M12 7v10M9 10h6"></path>
        </svg>
    }
}

#[component]
pub fn Hub() -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let tracks_rounds = move || state.settings.with(|s| s.token_mode == TokenMode::InApp);
    let round = move || state.game.with(|g| g.round);
    let time = move || {
        let now_ms = state.now_ms.get();
        state
            .game
            .with(|g| format_short_time(g.clock.elapsed_seconds(now_ms)))
    };

    view! {
        <div class="hub">
            <button class="hub__button js-dice" aria-label=move || state.t(Msg::RollDie) on:click=move |_| state.effects.roll_die()>
                <DieIcon />
            </button>
            <button class="hub__status" aria-label=move || state.t(Msg::OpenMenu) on:click=move |_| state.overlay.set(Overlay::Menu)>
                <Show when=tracks_rounds>
                    // A new element per round, so the number flips in when the round changes.
                    {move || view! { <span class="hub__round">"R"{round()}</span> }}
                    <span class="hub__dot" aria-hidden="true">"·"</span>
                </Show>
                <span class:hub__paused=move || state.game.with(|g| g.clock.is_paused())>{time}</span>
            </button>
            <button class="hub__button js-coin" aria-label=move || state.t(Msg::FlipCoin) on:click=move |_| state.effects.flip_coin()>
                <CoinIcon />
            </button>
        </div>
    }
}
