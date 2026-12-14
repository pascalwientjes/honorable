use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use leptos::prelude::*;

use super::LifeCounter;
use super::game::Token;
use crate::i18n::{self, Msg};

const DICE_ON_SCREEN: Duration = Duration::from_millis(6500);
const COIN_ON_SCREEN: Duration = Duration::from_millis(5500);
const DIE_SCRAMBLE_TICK: Duration = Duration::from_millis(95);
const DIE_SCRAMBLE_TICKS: u32 = 6;
const PICK_TICK: Duration = Duration::from_millis(85);
const PICK_MIN_STEPS: usize = 10;
/// How long a token, Blast or round flourish stays on the page; longer than its longest animation.
const FLOURISH_ON_SCREEN: Duration = Duration::from_millis(1400);
/// A tap right after the pick would otherwise clear it before anyone saw it.
const PICK_LOCK_MS: f64 = 1400.0;
/// Where dice come to rest, as angles around the centre, so several dice don't stack.
const DIE_ANGLES: [f64; 12] = [
    215.0, 325.0, 145.0, 35.0, 270.0, 90.0, 180.0, 0.0, 240.0, 300.0, 120.0, 60.0,
];

pub struct Toast;

impl Toast {
    pub const SHORT: Duration = Duration::from_millis(2400);
    pub const LONG: Duration = Duration::from_millis(4500);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Die {
    id: u32,
    value: u8,
    shown: u8,
    from_x: f64,
    from_y: f64,
    x: f64,
    y: f64,
    spin: i32,
    rest: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coin {
    id: u32,
    is_heads: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Highlight {
    pub player: usize,
    /// The highlight stopped on this player: the pick is made.
    pub is_settled: bool,
    locked_until: f64,
}

/// Blast damage on its way from one player to the others, or taken back when the Blast is released.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub id: u32,
    pub from: usize,
    pub is_released: bool,
}

/// A player just claimed a token.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Claim {
    pub id: u32,
    pub player: usize,
    pub token: Token,
}

#[derive(Clone, Copy)]
pub struct Effects {
    toast: RwSignal<Option<(u32, String)>>,
    dice: RwSignal<Vec<Die>>,
    coin: RwSignal<Option<Coin>>,
    pub highlight: RwSignal<Option<Highlight>>,
    pub blast: RwSignal<Option<Blast>>,
    pub claim: RwSignal<Option<Claim>>,
    /// A new round started; its number.
    pub regroup: RwSignal<Option<(u32, u32)>>,
    next_id: StoredValue<u32>,
    is_picking: StoredValue<bool>,
}

fn random_below(limit: usize) -> usize {
    ((js_sys::Math::random() * limit as f64) as usize).min(limit - 1)
}

fn random_between(low: f64, high: f64) -> f64 {
    low + js_sys::Math::random() * (high - low)
}

fn roll_d6() -> u8 {
    random_below(6) as u8 + 1
}

impl Effects {
    pub fn new() -> Self {
        Self {
            toast: RwSignal::new(None),
            dice: RwSignal::new(Vec::new()),
            coin: RwSignal::new(None),
            highlight: RwSignal::new(None),
            blast: RwSignal::new(None),
            claim: RwSignal::new(None),
            regroup: RwSignal::new(None),
            next_id: StoredValue::new(0),
            is_picking: StoredValue::new(false),
        }
    }

    fn take_id(&self) -> u32 {
        self.next_id.update_value(|id| *id += 1);
        self.next_id.get_value()
    }

    pub fn show_toast(&self, text: String, duration: Duration) {
        let id = self.take_id();
        self.toast.set(Some((id, text)));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.with_untracked(|t| t.as_ref().is_some_and(|(shown, _)| *shown == id)) {
                    toast.set(None);
                }
            },
            duration,
        );
    }

    /// Shows `value` for the length of a flourish, unless a newer one replaced it by then.
    fn flourish<T: Clone + PartialEq + Send + Sync + 'static>(
        signal: RwSignal<Option<T>>,
        value: T,
    ) {
        signal.set(Some(value.clone()));
        set_timeout(
            move || {
                if signal.with_untracked(|shown| shown.as_ref() == Some(&value)) {
                    signal.set(None);
                }
            },
            FLOURISH_ON_SCREEN,
        );
    }

    pub fn blast(&self, from: usize, is_released: bool) {
        let id = self.take_id();
        Self::flourish(
            self.blast,
            Blast {
                id,
                from,
                is_released,
            },
        );
    }

    pub fn claimed(&self, player: usize, token: Token) {
        let id = self.take_id();
        Self::flourish(self.claim, Claim { id, player, token });
    }

    pub fn new_round(&self, round: u32) {
        let id = self.take_id();
        Self::flourish(self.regroup, (id, round));
    }

    pub fn clear_highlight(&self) {
        self.highlight.set(None);
    }

    pub fn clear_all(&self) {
        self.dice.set(Vec::new());
        self.coin.set(None);
        self.highlight.set(None);
    }

    /// Any tap outside the dice and coin buttons clears dice, coin and a settled first-player pick.
    pub fn dismiss_on_pointer(&self, target: Option<&web_sys::Element>) {
        let is_inside = |selector: &str| {
            target.is_some_and(|element| element.closest(selector).ok().flatten().is_some())
        };
        if !is_inside(".js-dice") && !self.dice.with_untracked(Vec::is_empty) {
            self.dice.set(Vec::new());
        }
        if !is_inside(".js-coin") && self.coin.with_untracked(Option::is_some) {
            self.coin.set(None);
        }
        let is_unlocked = self
            .highlight
            .with_untracked(|h| h.is_some_and(|h| js_sys::Date::now() > h.locked_until));
        if is_unlocked {
            self.highlight.set(None);
        }
    }

    /// Every tap adds one die, so tapping three times rolls three dice.
    pub fn roll_die(&self) {
        self.coin.set(None);
        self.highlight.set(None);
        let id = self.take_id();
        let index = self.dice.with_untracked(Vec::len);
        let angle = (DIE_ANGLES[index % DIE_ANGLES.len()] + random_between(-9.0, 9.0)).to_radians();
        let ring = (index / 6) as f64;
        let radius_x = (16.0 + ring * 8.0 + (index % 2) as f64 * 4.0).min(28.0);
        let radius_y = (18.0 + ring * 8.0 + ((index + 1) % 2) as f64 * 4.0).min(30.0);
        let from_top = js_sys::Math::random() > 0.5;
        let spin_direction = if js_sys::Math::random() > 0.5 { 1 } else { -1 };
        let die = Die {
            id,
            value: roll_d6(),
            shown: roll_d6(),
            from_x: random_between(15.0, 85.0),
            from_y: if from_top { -8.0 } else { 108.0 },
            x: (50.0 + angle.cos() * radius_x).clamp(14.0, 86.0),
            y: (50.0 + angle.sin() * radius_y).clamp(16.0, 84.0),
            spin: spin_direction * (360 + random_below(360) as i32),
            rest: random_below(34) as i32 - 17,
        };
        self.dice.update(|dice| dice.push(die));

        let dice = self.dice;
        let ticks = Rc::new(Cell::new(0));
        let handle: Rc<Cell<Option<IntervalHandle>>> = Rc::new(Cell::new(None));
        let handle_in_tick = handle.clone();
        let started = set_interval_with_handle(
            move || {
                ticks.set(ticks.get() + 1);
                let is_done = ticks.get() >= DIE_SCRAMBLE_TICKS;
                dice.update(|dice| {
                    if let Some(die) = dice.iter_mut().find(|d| d.id == id) {
                        die.shown = if is_done { die.value } else { roll_d6() };
                    }
                });
                if is_done && let Some(handle) = handle_in_tick.take() {
                    handle.clear();
                }
            },
            DIE_SCRAMBLE_TICK,
        );
        handle.set(started.ok());

        set_timeout(
            move || {
                let is_last_roll = dice.with_untracked(|d| d.last().is_some_and(|d| d.id == id));
                if is_last_roll {
                    dice.set(Vec::new());
                }
            },
            DICE_ON_SCREEN,
        );
    }

    pub fn flip_coin(&self) {
        self.dice.set(Vec::new());
        self.highlight.set(None);
        let id = self.take_id();
        self.coin.set(Some(Coin {
            id,
            is_heads: js_sys::Math::random() < 0.5,
        }));
        let coin = self.coin;
        set_timeout(
            move || {
                if coin.with_untracked(|c| c.is_some_and(|c| c.id == id)) {
                    coin.set(None);
                }
            },
            COIN_ON_SCREEN,
        );
    }

    /// Runs the highlight around the table and stops on a random player, then calls `on_picked` with that player.
    pub fn pick_random_player(&self, count: usize, on_picked: impl Fn(usize) + 'static) {
        if self.is_picking.get_value() {
            return;
        }
        let is_picking = self.is_picking;
        is_picking.set_value(true);
        self.dice.set(Vec::new());
        self.coin.set(None);
        let winner = random_below(count);
        let total_steps = PICK_MIN_STEPS + winner;
        let locked_until = js_sys::Date::now() + PICK_LOCK_MS;
        let highlight = self.highlight;
        highlight.set(Some(Highlight {
            player: 0,
            is_settled: false,
            locked_until,
        }));
        let step = Rc::new(Cell::new(0usize));
        let handle: Rc<Cell<Option<IntervalHandle>>> = Rc::new(Cell::new(None));
        let handle_in_tick = handle.clone();
        let started = set_interval_with_handle(
            move || {
                step.set(step.get() + 1);
                let is_done = step.get() > total_steps;
                let player = if is_done { winner } else { step.get() % count };
                highlight.set(Some(Highlight {
                    player,
                    is_settled: is_done,
                    locked_until,
                }));
                if is_done {
                    if let Some(handle) = handle_in_tick.take() {
                        handle.clear();
                    }
                    is_picking.set_value(false);
                    on_picked(winner);
                }
            },
            PICK_TICK,
        );
        if started.is_err() {
            is_picking.set_value(false);
        }
        handle.set(started.ok());
    }
}

const PIP_POSITIONS: [&[usize]; 6] = [
    &[4],
    &[0, 8],
    &[0, 4, 8],
    &[0, 2, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 3, 5, 6, 8],
];

fn die_face(value: u8) -> impl IntoView {
    let active = PIP_POSITIONS[(value.clamp(1, 6) - 1) as usize];
    (0..9)
        .map(|cell| {
            let class = match active.contains(&cell) {
                true => "die__pip die__pip--on",
                false => "die__pip",
            };
            view! { <span class=class></span> }
        })
        .collect_view()
}

#[component]
pub fn EffectsOverlay() -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let effects = state.effects;

    let dice_summary = move || {
        let dice = effects.dice.get();
        if dice.is_empty() || dice.iter().any(|d| d.shown != d.value) {
            return None;
        }
        let total: u32 = dice.iter().map(|d| u32::from(d.value)).sum();
        let sum = match dice.len() {
            1 => total.to_string(),
            _ => {
                let parts: Vec<String> = dice.iter().map(|d| d.value.to_string()).collect();
                format!("{} = {total}", parts.join(" + "))
            }
        };
        Some((i18n::dice_count(state.locale(), dice.len()), sum))
    };

    view! {
        <div class="fx" aria-live="polite">
            <For each=move || effects.dice.get() key=|die| die.id let:die>
                {
                    let style = format!(
                        "--from-x:{}%;--from-y:{}%;--x:{}%;--y:{}%;--spin:{}deg;--rest:{}deg",
                        die.from_x, die.from_y, die.x, die.y, die.spin, die.rest,
                    );
                    let id = die.id;
                    let shown = move || {
                        effects
                            .dice
                            .with(|dice| dice.iter().find(|d| d.id == id).map(|d| d.shown).unwrap_or(1))
                    };
                    let is_settled = move || {
                        effects
                            .dice
                            .with(|dice| dice.iter().any(|d| d.id == id && d.shown == d.value))
                    };
                    view! {
                        <div class="die" class:die--settled=is_settled style=style>
                            <div class="die__body">{move || die_face(shown())}</div>
                        </div>
                    }
                }
            </For>
            {move || {
                dice_summary()
                    .map(|(count, sum)| {
                        view! {
                            <div class="fx__banner">
                                <span class="fx__label">{count}</span>
                                <span class="fx__value">{sum}</span>
                            </div>
                        }
                    })
            }}
            {move || {
                effects
                    .coin
                    .get()
                    .map(|coin| {
                        let class = match coin.is_heads {
                            true => "coin coin--heads",
                            false => "coin coin--tails",
                        };
                        view! {
                            <div class="coin-stage">
                                <div class="coin-stage__shadow"></div>
                                <div class="coin-stage__ring"></div>
                                <div class=class>
                                    <div class="coin__face coin__face--heads">
                                        <svg viewBox="0 0 24 24" aria-hidden="true">
                                            <polygon points="12 2 14.9 8.6 22 9.3 16.6 14 18.2 21 12 17.3 5.8 21 7.4 14 2 9.3 9.1 8.6 12 2"></polygon>
                                        </svg>
                                        <span>{state.t(Msg::Heads)}</span>
                                    </div>
                                    <div class="coin__face coin__face--tails">
                                        <svg viewBox="0 0 24 24" aria-hidden="true">
                                            <circle cx="9.5" cy="10.5" r="4.5"></circle>
                                            <circle cx="15.5" cy="14.5" r="3.5"></circle>
                                            <path d="M3 19h18"></path>
                                        </svg>
                                        <span>{state.t(Msg::Tails)}</span>
                                    </div>
                                </div>
                                <div class="fx__banner fx__banner--delayed">
                                    <span class="fx__value">{i18n::coin_result(state.locale(), coin.is_heads)}</span>
                                    <span class="fx__label">{state.t(Msg::TapToClose)}</span>
                                </div>
                            </div>
                        }
                    })
            }}
            {move || {
                effects
                    .regroup
                    .get()
                    .map(|_| view! { <div class="regroup" aria-hidden="true"></div> })
            }}
            {move || {
                effects.toast.get().map(|(_, text)| view! { <div class="toast">{text}</div> })
            }}
        </div>
    }
}
