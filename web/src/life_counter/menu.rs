use leptos::prelude::*;

use super::card_art::fallback_image;
use super::game::{PlayerCount, TokenMode};
use super::wake_lock::WakeLockStatus;
use super::{LifeCounter, Overlay, current_time_ms, format_long_time, format_short_time};
use crate::app_bar::App;
use crate::i18n::{self, Locale, Msg};

#[component]
pub fn Menu() -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let game = state.game;
    let close = move || state.overlay.set(Overlay::None);
    let tracks_rounds = move || state.settings.with(|s| s.token_mode == TokenMode::InApp);
    let is_paused = move || game.with(|g| g.clock.is_paused());

    let clock_label = move || match tracks_rounds() {
        true => i18n::round_label(state.locale(), game.with(|g| g.round)),
        false => state.t(Msg::GameTime).to_string(),
    };
    let average = move || {
        let now_ms = state.now_ms.get();
        let seconds = game.with(|g| g.average_round_seconds(now_ms));
        format!(
            "{} · ",
            i18n::average_per_round(state.locale(), &format_short_time(seconds))
        )
    };
    let screen_status = move || match state.wake_lock.get() {
        WakeLockStatus::Active => Some(state.t(Msg::ScreenStaysOn)),
        WakeLockStatus::Inactive | WakeLockStatus::Requesting => {
            Some(state.t(Msg::ScreenStaysOnAfterTouch))
        }
        WakeLockStatus::Unsupported => None,
    };

    view! {
        <div class="sheet-backdrop" on:click=move |_| close()></div>
        <section class="sheet" role="dialog" aria-modal="true" aria-labelledby="menu-title">
            <div class="sheet__grabber" aria-hidden="true"></div>
            <div class="sheet__header">
                <h1 id="menu-title" class="sheet__title">{move || state.t(Msg::MenuTitle)}</h1>
                <button class="icon-button icon-button--round" aria-label=move || state.t(Msg::CloseMenu) on:click=move |_| close()>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                        <path d="M6 6l12 12M18 6L6 18"></path>
                    </svg>
                </button>
            </div>

            <div class="clock-card">
                <div class="clock-card__text">
                    <span class="label">{clock_label}</span>
                    <span class="clock-card__time">{move || {
                        let now_ms = state.now_ms.get();
                        game.with(|g| format_long_time(g.clock.elapsed_seconds(now_ms)))
                    }}</span>
                    <span class="clock-card__meta">
                        <Show when=tracks_rounds>{average}</Show>
                        <span class="clock-card__screen">{screen_status}</span>
                    </span>
                </div>
                <div class="clock-card__actions">
                    <button
                        class="icon-button"
                        aria-label=move || state.t(if is_paused() { Msg::ResumeClock } else { Msg::PauseClock })
                        on:click=move |_| game.update(|g| g.toggle_timer_pause(current_time_ms()))
                    >
                        <Show
                            when=is_paused
                            fallback=|| view! {
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                    <rect x="6" y="5" width="4" height="14" rx="1"></rect>
                                    <rect x="14" y="5" width="4" height="14" rx="1"></rect>
                                </svg>
                            }
                        >
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M8 5l11 7-11 7z"></path>
                            </svg>
                        </Show>
                    </button>
                    <button class="icon-button" aria-label=move || state.t(Msg::ResetClock) on:click=move |_| game.update(|g| g.reset_timer(current_time_ms()))>
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                            <path d="M4 12a8 8 0 1 0 2.4-5.7M4 4v5h5"></path>
                        </svg>
                    </button>
                </div>
            </div>

            <div class="menu-row">
                <div class="menu-field menu-field--players">
                    <span class="label">{move || state.t(Msg::Players)}</span>
                    <div class="segmented">
                        {PlayerCount::ALL
                            .map(|count| {
                                let is_on = move || game.with(|g| g.player_count == count);
                                view! {
                                    <button class="segmented__option" class:segmented__option--on=is_on on:click=move |_| state.set_player_count(count)>
                                        {count.get()}
                                    </button>
                                }
                            })}
                    </div>
                </div>
                <div class="menu-field">
                    <span class="label">{move || state.t(Msg::Tokens)}</span>
                    <div class="segmented">
                        {[(TokenMode::InApp, Msg::TokenModeInApp), (TokenMode::Physical, Msg::TokenModePhysical)]
                            .map(|(mode, msg)| {
                                let is_on = move || state.settings.with(|s| s.token_mode == mode);
                                view! {
                                    <button
                                        class="segmented__option"
                                        class:segmented__option--on=is_on
                                        on:click=move |_| state.settings.update(|s| s.token_mode = mode)
                                    >
                                        {move || state.t(msg)}
                                    </button>
                                }
                            })}
                    </div>
                </div>
            </div>
            <span class="menu-hint">{move || state.t(Msg::FormatHint)}</span>
            <div class="menu-field">
                <span class="label">{move || state.t(Msg::BaseArt)}</span>
                <div class="segmented">
                    {[(false, Msg::Off), (true, Msg::On)]
                        .map(|(shows, msg)| {
                            let is_on = move || state.settings.with(|s| s.shows_base_art == shows);
                            view! {
                                <button
                                    class="segmented__option"
                                    class:segmented__option--on=is_on
                                    aria-pressed=move || is_on().to_string()
                                    on:click=move |_| state.settings.update(|s| s.shows_base_art = shows)
                                >
                                    {move || state.t(msg)}
                                </button>
                            }
                        })}
                </div>
            </div>

            <div class="seats">
                <span class="label">{move || state.t(Msg::Seats)}</span>
                <For each=move || 0..game.with(|g| g.player_count.get()) key=|player| *player let:player>
                    <SeatRow player=player />
                </For>
            </div>

            <div class="menu-actions">
                <button class="button button--primary" on:click=move |_| state.pick_first_player()>
                    {move || state.t(Msg::PickFirstPlayer)}
                </button>
                <div class="menu-actions__row">
                    <Show when=tracks_rounds>
                        <button class="button" on:click=move |_| {
                            state.complete_round();
                            close();
                        }>{move || state.t(Msg::NextRound)}</button>
                    </Show>
                    <button class="button button--danger" on:click=move |_| state.reset_game()>
                        {move || state.t(Msg::NewGame)}
                    </button>
                </div>
            </div>

            <div class="sheet__footer">
                <a class="button button--compact" href=App::Calendar.href()>{move || state.t(Msg::BackHome)}</a>
                <div class="segmented segmented--small" role="group" aria-label=move || state.t(Msg::Language)>
                    {Locale::ALL
                        .map(|locale| {
                            let is_on = move || state.locale() == locale;
                            view! {
                                <button
                                    class="segmented__option"
                                    class:segmented__option--on=is_on
                                    lang=locale.code()
                                    on:click=move |_| state.settings.update(|s| s.locale = locale)
                                >
                                    {locale.label()}
                                </button>
                            }
                        })}
                </div>
            </div>
        </section>
    }
}

#[component]
fn SeatRow(player: usize) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let base = Memo::new(move |_| state.base_for(player));
    let thumbnail = move || {
        base.with(|b| {
            b.as_ref().map(|base| {
                base.image_url
                    .clone()
                    .unwrap_or_else(|| fallback_image(base))
            })
        })
    };
    let detail = move || {
        let label = i18n::player_label(state.locale(), player + 1);
        base.with(|b| match b {
            Some(base) => match &base.location {
                Some(location) => format!("{label} · {location} · {} HP", base.hp),
                None => format!("{label} · {} HP", base.hp),
            },
            None => label,
        })
    };
    view! {
        <div class="seat-row">
            {move || thumbnail().map(|src| view! { <img class="seat-row__image" src=src alt="" /> })}
            <div class="seat-row__text">
                <span class="seat-row__name">{move || base.with(|b| b.as_ref().map(|b| b.name.clone()))}</span>
                <span class="seat-row__detail">{detail}</span>
            </div>
            <button class="icon-button" aria-label=move || state.t(Msg::TurnPanel) on:click=move |_| state.game.update(|g| g.rotate(player))>
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                    <path d="M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5"></path>
                </svg>
            </button>
            <button class="button button--compact" on:click=move |_| state.overlay.set(Overlay::BasePicker(player))>
                {move || state.t(Msg::Change)}
            </button>
        </div>
    }
}
