mod base_details;
mod base_picker;
pub mod bases;
mod card_art;
mod effects;
pub mod game;
mod hub;
mod menu;
mod panel;
pub mod persistence;
mod wake_lock;

use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use crate::app_bar::{App, AppBar};
use crate::i18n::{self, Locale, Msg};
use crate::motion::Presence;
use bases::{Base, SWUAPI_BASES_URL, parse_swuapi_bases};
use effects::{Effects, EffectsOverlay, Toast};
use game::{ClaimOutcome, Game, PlayerCount, Token};
use persistence::Settings;
use wake_lock::WakeLockStatus;

/// The old app waited this long after the last claim, so players see the final token before it resets.
const ROUND_END_DELAY: Duration = Duration::from_millis(420);
const CLOCK_TICK: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    None,
    Menu,
    BasePicker(usize),
    BaseDetails(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasesStatus {
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Copy)]
pub struct LifeCounter {
    pub game: RwSignal<Game>,
    pub settings: RwSignal<Settings>,
    pub api_bases: RwSignal<Vec<Base>>,
    pub custom_bases: RwSignal<Vec<Base>>,
    pub bases_status: RwSignal<BasesStatus>,
    pub is_landscape: RwSignal<bool>,
    pub overlay: RwSignal<Overlay>,
    pub wake_lock: RwSignal<WakeLockStatus>,
    pub effects: Effects,
    /// The current time in milliseconds, refreshed every second so the clock display moves.
    pub now_ms: RwSignal<u64>,
}

impl LifeCounter {
    pub fn locale(&self) -> Locale {
        self.settings.with(|s| s.locale)
    }

    pub fn t(&self, msg: Msg) -> &'static str {
        i18n::t(self.locale(), msg)
    }

    pub fn all_bases(&self) -> Vec<Base> {
        let mut bases = self.custom_bases.get();
        bases.extend(self.api_bases.get());
        bases
    }

    /// The base a seat plays; a seat without a known base gets one by seat number until a player picks one.
    pub fn base_for(&self, player: usize) -> Option<Base> {
        let base_id = self.game.with(|g| g.players[player].base_id.clone());
        let custom = self.custom_bases.read();
        let api = self.api_bases.read();
        let all = || custom.iter().chain(api.iter());
        if let Some(id) = base_id
            && let Some(base) = all().find(|base| base.id == id)
        {
            return Some(base.clone());
        }
        let count = custom.len() + api.len();
        match count {
            0 => None,
            _ => all().nth(player % count).cloned(),
        }
    }

    pub fn claim_token(&self, player: usize, token: Token) {
        let mut outcome = ClaimOutcome::Rejected;
        self.game.update(|g| outcome = g.claim_token(player, token));
        match outcome {
            ClaimOutcome::Claimed | ClaimOutcome::ClaimedAndRoundReady => {
                self.effects.claimed(player, token);
                if token == Token::Blast {
                    self.effects.blast(player, false);
                }
            }
            ClaimOutcome::Released if token == Token::Blast => self.effects.blast(player, true),
            _ => {}
        }
        if token == Token::Blast
            && outcome != ClaimOutcome::Rejected
            && outcome != ClaimOutcome::Released
        {
            self.effects
                .show_toast(self.t(Msg::BlastClaimed).to_string(), Toast::SHORT);
        }
        if outcome == ClaimOutcome::ClaimedAndRoundReady {
            let this = *self;
            let round = self.game.with_untracked(|g| g.round);
            // A release, a new game or Next round inside the delay means this round end no longer applies.
            set_timeout(
                move || {
                    let still_ready = this
                        .game
                        .with_untracked(|g| g.round == round && g.is_round_ready());
                    if still_ready {
                        this.complete_round();
                    }
                },
                ROUND_END_DELAY,
            );
        }
    }

    pub fn complete_round(&self) {
        self.game.update(Game::complete_round);
        let round = self.game.with(|g| g.round);
        self.effects.new_round(round);
        self.effects
            .show_toast(i18n::regroup_started(self.locale(), round), Toast::SHORT);
    }

    pub fn set_player_count(&self, count: PlayerCount) {
        self.effects.clear_highlight();
        let is_landscape = self.is_landscape.get_untracked();
        self.game
            .update(|g| g.set_player_count(count, is_landscape));
    }

    pub fn reset_game(&self) {
        self.effects.clear_all();
        let is_landscape = self.is_landscape.get_untracked();
        let now_ms = current_time_ms();
        self.game.update(|g| g.reset_game(is_landscape, now_ms));
        self.overlay.set(Overlay::None);
        self.effects
            .show_toast(self.t(Msg::NewGameStarted).to_string(), Toast::SHORT);
    }

    pub fn pick_first_player(&self) {
        self.overlay.set(Overlay::None);
        let count = self.game.with_untracked(|g| g.player_count.get());
        let this = *self;
        self.effects.pick_random_player(count, move |winner| {
            let name = this
                .base_for(winner)
                .map(|base| base.name)
                .unwrap_or_default();
            this.effects.show_toast(
                i18n::first_player_picked(this.locale(), winner + 1, &name),
                Toast::LONG,
            );
        });
    }

    pub fn load_bases(&self, show_feedback: bool) {
        let this = *self;
        this.bases_status.set(BasesStatus::Loading);
        spawn_local(async move {
            match fetch_bases().await {
                Ok(bases) if !bases.is_empty() => {
                    persistence::save_cached_bases(&bases);
                    let count = bases.len();
                    this.api_bases.set(bases);
                    this.bases_status.set(BasesStatus::Ready);
                    if show_feedback {
                        this.effects
                            .show_toast(i18n::bases_loaded(this.locale(), count), Toast::SHORT);
                    }
                }
                result => {
                    if let Err(error) = &result {
                        leptos::logging::warn!(
                            "Loading bases from {SWUAPI_BASES_URL} failed: {error}"
                        );
                    }
                    this.bases_status.set(BasesStatus::Failed);
                    if show_feedback {
                        this.effects
                            .show_toast(this.t(Msg::BasesUnreachable).to_string(), Toast::SHORT);
                    }
                }
            }
        });
    }
}

async fn fetch_bases() -> Result<Vec<Base>, String> {
    let response = gloo_net::http::Request::get(SWUAPI_BASES_URL)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    let body = response.text().await.map_err(|e| e.to_string())?;
    parse_swuapi_bases(&body).map_err(|e| e.to_string())
}

pub fn current_time_ms() -> u64 {
    js_sys::Date::now() as u64
}

fn is_landscape_now() -> bool {
    let window = window();
    let width = window
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let height = window
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    width > height
}

pub fn format_short_time(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub fn format_long_time(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

#[component]
pub fn LifeCounterPage() -> impl IntoView {
    let is_landscape = is_landscape_now();
    let settings = persistence::load_settings(window().navigator().language());
    let cached = persistence::load_cached_bases();
    let state = LifeCounter {
        game: RwSignal::new(persistence::load_game(is_landscape, current_time_ms())),
        settings: RwSignal::new(settings),
        bases_status: RwSignal::new(BasesStatus::Loading),
        api_bases: RwSignal::new(cached),
        custom_bases: RwSignal::new(persistence::load_custom_bases()),
        is_landscape: RwSignal::new(is_landscape),
        overlay: RwSignal::new(Overlay::None),
        wake_lock: RwSignal::new(WakeLockStatus::Inactive),
        effects: Effects::new(),
        now_ms: RwSignal::new(current_time_ms()),
    };
    provide_context(state);

    Effect::new(move |_| state.game.with(persistence::save_game));
    Effect::new(move |_| {
        state
            .custom_bases
            .with(|b| persistence::save_custom_bases(b))
    });
    Effect::new(move |_| {
        let settings = state.settings.get();
        persistence::save_settings(&settings);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", settings.locale.code());
        }
    });

    state.load_bases(false);
    wake_lock::request(state.wake_lock);

    if let Ok(handle) =
        set_interval_with_handle(move || state.now_ms.set(current_time_ms()), CLOCK_TICK)
    {
        on_cleanup(move || handle.clear());
    }

    let resize = window_event_listener(ev::resize, move |_| {
        let now = is_landscape_now();
        if now != state.is_landscape.get_untracked() {
            state.is_landscape.set(now);
            state.game.update(|g| g.apply_default_rotations(now));
        }
    });
    let pointer = window_event_listener(ev::pointerdown, move |event| {
        let target = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        state.effects.dismiss_on_pointer(target.as_ref());
        if state.wake_lock.get_untracked() != WakeLockStatus::Active {
            wake_lock::request(state.wake_lock);
        }
    });
    let visibility = window_event_listener(ev::visibilitychange, move |_| {
        if document().visibility_state() == web_sys::VisibilityState::Visible {
            wake_lock::request(state.wake_lock);
        }
    });
    // Another tab saved the game: follow it, so tabs don't overwrite each other's changes.
    let storage = window_event_listener(ev::storage, move |event| {
        if let Some(game) = persistence::game_from_storage_event(event.key(), event.new_value()) {
            state.game.set(game);
        }
    });
    on_cleanup(move || {
        storage.remove();
        resize.remove();
        pointer.remove();
        visibility.remove();
    });

    let picker_seat = Memo::new(
        move |last: Option<&Option<usize>>| match state.overlay.get() {
            Overlay::BasePicker(player) => Some(player),
            _ => last.copied().flatten(),
        },
    );

    let table_class = move || {
        let count = state.game.with(|g| g.player_count.get());
        format!("table table--{count}p")
    };
    let seats = move || 0..state.game.with(|g| g.player_count.get());

    view! {
        <AppBar active=App::LifeCounter locale=Signal::derive(move || state.locale()) on_locale_change=move |locale| state.settings.update(|settings| settings.locale = locale) class="app-bar--table" />
        <div class=table_class>
            <For each=seats key=|player| *player let:player>
                <panel::PlayerPanel player=player />
            </For>
            <hub::Hub />
        </div>
        <EffectsOverlay />
        {move || match state.overlay.get() {
            Overlay::BaseDetails(player) => untrack(|| state.base_for(player)).map(|base| {
                let rotation = state.game.with_untracked(|g| g.players[player].rotation);
                view! { <base_details::BaseDetails base=base initial_rotation=rotation /> }
            }),
            _ => None,
        }}
        <Presence when=Signal::derive(move || state.overlay.get() == Overlay::Menu)>
            <menu::Menu />
        </Presence>
        // The picker of the seat last opened stays while it animates out.
        <Presence when=Signal::derive(move || matches!(state.overlay.get(), Overlay::BasePicker(_)))>
            {move || picker_seat.get().map(|player| view! { <base_picker::BasePicker player=player /> })}
        </Presence>
    }
}
