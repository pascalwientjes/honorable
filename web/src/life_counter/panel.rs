use leptos::prelude::*;

use super::card_art::fallback_image;
use super::game::{EpicAction, TokenMode, TokenState};
use super::{LifeCounter, Overlay, game::Token};
use crate::i18n::Msg;

const EPIC_ACTIONS: [(EpicAction, &str, Msg); 3] = [
    (EpicAction::Base, "Base", Msg::BaseEpicUsed),
    (EpicAction::Leader1, "L1", Msg::Leader1EpicUsed),
    (EpicAction::Leader2, "L2", Msg::Leader2EpicUsed),
];

#[component]
pub fn PlayerPanel(player: usize) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let game = state.game;
    let base = Memo::new(move |_| state.base_for(player));
    let rotation = move || game.with(|g| g.players[player].rotation);
    let damage = move || game.with(|g| g.players[player].damage);
    let hp = move || base.with(|b| b.as_ref().map(|b| b.hp));
    // A memo, so the token area only rebuilds when the format changes, not on every damage change.
    let is_premier = Memo::new(move |_| game.with(|g| g.player_count.is_premier()));
    let is_defeated = move || hp().is_some_and(|hp| damage() >= hp);

    // Remembers which base's image failed, so the fallback picture resets when the seat gets another base.
    let failed_image_for = RwSignal::new(None::<String>);
    let image = move || {
        base.with(|base| {
            let base = base.as_ref()?;
            let has_failed = failed_image_for.with(|id| id.as_deref() == Some(base.id.as_str()));
            let shows_art = state.settings.with(|s| s.shows_base_art);
            match (&base.image_url, has_failed) {
                (Some(url), false) if shows_art => Some(url.clone()),
                _ => Some(fallback_image(base)),
            }
        })
    };
    let on_image_error = move |_| {
        failed_image_for.set(base.with_untracked(|b| b.as_ref().map(|b| b.id.clone())));
    };

    // Blast damage landing on this seat; two classes take turns so a quick second Blast shakes the seat again.
    let hit = move || {
        state
            .effects
            .blast
            .get()
            .filter(|blast| blast.from != player)
    };
    let slot_class = move || {
        let highlight = state.effects.highlight.get();
        let picked = match highlight {
            Some(h) if h.player == player && h.is_settled => "seat seat--picked seat--chosen",
            Some(h) if h.player == player => "seat seat--picked",
            Some(_) => "seat seat--dimmed",
            None => "seat",
        };
        match hit() {
            Some(blast) if !blast.is_released => {
                format!(
                    "{picked} seat--hit-{}",
                    if blast.id % 2 == 0 { "a" } else { "b" }
                )
            }
            _ => picked.to_string(),
        }
    };
    // Which way the damage last moved, so the number punches up or settles down.
    let damage_change = Memo::new(move |last: Option<&(u32, &'static str)>| {
        let now = damage();
        let direction = match last {
            Some(&(before, _)) if now > before => "up",
            Some(&(before, _)) if now < before => "down",
            Some(&(_, direction)) => direction,
            None => "still",
        };
        (now, direction)
    });
    // The flourish on this seat: Blast going out or landing, or the token just claimed here.
    let flourish = move || {
        let blast = state.effects.blast.get();
        let claim = state.effects.claim.get();
        let blast_view = blast.map(|blast| match (blast.from == player, blast.is_released) {
            (true, false) => view! { <div class="fx-seat fx-seat--blast-out"></div> }.into_any(),
            (true, true) => ().into_any(),
            (false, false) => view! {
                <div class="fx-seat fx-seat--hit">
                    <span class="fx-seat__float">"+1"</span>
                </div>
            }
            .into_any(),
            (false, true) => view! {
                <div class="fx-seat fx-seat--heal">
                    <span class="fx-seat__float">"−1"</span>
                </div>
            }
            .into_any(),
        });
        let claim_view = claim
            .filter(|c| c.player == player && c.token != Token::Blast)
            .map(|c| {
                let class = match c.token {
                    Token::Initiative => "fx-seat fx-seat--initiative",
                    Token::Plan => "fx-seat fx-seat--plan",
                    _ => "fx-seat fx-seat--pass",
                };
                view! { <div class=class></div> }
            });
        (blast_view, claim_view)
    };
    let card_class = move || match rotation().is_sideways() {
        true => "card card--sideways",
        false => "card",
    };
    let card_style = move || format!("--rotation:{}deg", rotation().degrees());

    let name = move || base.with(|b| b.as_ref().map(|b| b.name.clone()));
    let subtitle = move || {
        base.with(|b| match b {
            Some(base) => match &base.location {
                Some(location) => format!("{location} · {} HP", base.hp),
                None => format!("{} HP", base.hp),
            },
            None => String::new(),
        })
    };

    view! {
        <div class=slot_class style=format!("grid-area:p{}", player + 1)>
            <div class=card_class style=card_style data-turn=move || rotation().degrees()>
                {move || image().map(|src| view! { <img class="card__art" src=src alt="" on:error=on_image_error /> })}
                <div class="card__shade" class:card__shade--defeated=is_defeated></div>
                <div class="card__content">
                    <div class="card__header">
                        <button
                            class="card__base"
                            aria-label=move || state.t(Msg::ChangeBase)
                            on:click=move |_| state.overlay.set(Overlay::BasePicker(player))
                        >
                            <span class="card__name">
                                {move || name().unwrap_or_else(|| state.t(Msg::LoadingBases).to_string())}
                            </span>
                            <span class="card__subtitle">{subtitle}</span>
                        </button>
                        <div class="card__epics">
                            {EPIC_ACTIONS
                                .map(|(action, label, msg)| {
                                    let is_used = move || game.with(|g| g.players[player].is_epic_used(action));
                                    // Premier has one leader: its L1 chip reads Leader and L2 is hidden.
                                    let is_premier = move || game.with(|g| g.player_count.is_premier());
                                    let is_shown = move || action != EpicAction::Leader2 || !is_premier();
                                    let label = move || match (action, is_premier()) {
                                        (EpicAction::Leader1, true) => state.t(Msg::LeaderChip),
                                        _ => label,
                                    };
                                    let title = move || match (action, is_premier()) {
                                        (EpicAction::Leader1, true) => state.t(Msg::LeaderEpicUsed),
                                        _ => state.t(msg),
                                    };
                                    view! {
                                        <Show when=is_shown>
                                            <button
                                                class="chip"
                                                class:chip--on=is_used
                                                aria-pressed=move || is_used().to_string()
                                                title=title
                                                on:click=move |_| game.update(|g| g.toggle_epic_action(player, action))
                                            >
                                                {label}
                                            </button>
                                        </Show>
                                    }
                                })}
                        </div>
                    </div>
                    <div class="card__counter">
                        <button
                            class="step"
                            aria-label=move || state.t(Msg::RemoveDamage)
                            on:click=move |_| game.update(|g| g.change_damage(player, -1))
                        >
                            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M1 12h22"></path></svg>
                        </button>
                        <button
                            type="button"
                            class="card__inspect"
                            aria-haspopup="dialog"
                            aria-label=move || format!("{}. {} {}", state.t(Msg::ViewBase), damage(), state.t(Msg::Damage))
                            disabled=move || base.with(Option::is_none)
                            on:click=move |_| state.overlay.set(Overlay::BaseDetails(player))
                        >
                            <span class="card__damage">
                                <span class="card__number" class:card__number--defeated=is_defeated>
                                    {move || {
                                        let (value, direction) = damage_change.get();
                                        view! { <span class=format!("card__value card__value--{direction}")>{value}</span> }
                                    }}
                                </span>
                                {move || hp().map(|hp| view! { <span class="card__hp">"/ "{hp}</span> })}
                            </span>
                        </button>
                        <button
                            class="step"
                            aria-label=move || state.t(Msg::AddDamage)
                            on:click=move |_| game.update(|g| g.change_damage(player, 1))
                        >
                            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M1 12h22M12 1v22"></path></svg>
                        </button>
                    </div>
                    {move || {
                        hp()
                            .map(|hp| {
                                view! {
                                    <div
                                        class="card__meter"
                                        class:card__meter--defeated=is_defeated
                                        style=move || format!("--hp:{hp};--damage:{}", damage())
                                        aria-hidden="true"
                                    ></div>
                                }
                            })
                    }}
                    {move || match state.settings.with(|s| s.token_mode) {
                        TokenMode::InApp => view! { <TokenBar player=player /> }.into_any(),
                        // Premier has no Blast, so with physical tokens there is nothing to tap.
                        TokenMode::Physical if is_premier.get() => ().into_any(),
                        TokenMode::Physical => {
                            view! {
                                <button class="tok tok--blast" on:click=move |_| {
                                    game.update(|g| g.deal_physical_blast(player));
                                    state.effects.blast(player, false);
                                }>
                                    <span class="tok__long">{move || state.t(Msg::PhysicalBlast)}</span>
                                    <span class="tok__short">{move || state.t(Msg::PhysicalBlastShort)}</span>
                                </button>
                            }
                                .into_any()
                        }
                    }}
                </div>
                <div class="card__fx" aria-hidden="true">{flourish}</div>
                <Show when=is_defeated>
                    <div class="card__defeated">{move || state.t(Msg::Defeated)}</div>
                </Show>
            </div>
        </div>
    }
}

#[component]
fn TokenBar(player: usize) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let game = state.game;
    let token_button = move |token: Token, long: Msg, short: Msg| {
        let token_state = move || game.with(|g| g.token_state(player, token));
        let had_initiative = move || {
            token == Token::Initiative
                && game.with(|g| g.previous_initiative_player == Some(player))
                && token_state() != TokenState::HeldByMe
        };
        view! {
            <button
                class="tok"
                class:tok--pass=token == Token::Pass
                class:tok--on=move || token_state() == TokenState::HeldByMe
                class:tok--off=move || token_state() == TokenState::Unavailable
                class:tok--previous=had_initiative
                aria-pressed=move || (token_state() == TokenState::HeldByMe).to_string()
                on:click=move |_| state.claim_token(player, token)
            >
                <span class="tok__long">{move || state.t(long)}</span>
                <span class="tok__short">{move || state.t(short)}</span>
            </button>
        }
    };
    let is_premier = move || game.with(|g| g.player_count.is_premier());
    // Premier always shows Pass; Twin Suns only once a player can take it.
    let shows_pass = move || {
        is_premier() || game.with(|g| g.token_state(player, Token::Pass) != TokenState::Unavailable)
    };
    let is_twin_suns = move || !is_premier();
    view! {
        <div class="card__tokens">
            {token_button(Token::Initiative, Msg::TokenInitiative, Msg::TokenInitiativeShort)}
            <Show when=is_twin_suns>
                {token_button(Token::Blast, Msg::TokenBlast, Msg::TokenBlast)}
                {token_button(Token::Plan, Msg::TokenPlan, Msg::TokenPlan)}
            </Show>
            <Show when=shows_pass>{token_button(Token::Pass, Msg::TokenPass, Msg::TokenPass)}</Show>
        </div>
    }
}
