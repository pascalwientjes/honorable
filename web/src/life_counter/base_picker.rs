use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use super::bases::{Aspect, Base, DEFAULT_BASE_HP, set_codes};
use super::card_art::{aspect_colors, fallback_image};
use super::persistence::new_custom_base;
use super::{BasesStatus, LifeCounter, Overlay};
use crate::i18n::{self, Msg};

/// The HP range the old app allowed for a custom base.
const CUSTOM_HP_MIN: u32 = 15;
const CUSTOM_HP_MAX: u32 = 45;

fn aspect_label(state: &LifeCounter, aspect: Aspect) -> &'static str {
    match aspect {
        Aspect::Vigilance => "Vigilance",
        Aspect::Command => "Command",
        Aspect::Aggression => "Aggression",
        Aspect::Cunning => "Cunning",
        Aspect::Neutral => state.t(Msg::NoAspect),
    }
}

fn matches_query(base: &Base, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let haystack = format!(
        "{} {} {} {}hp {} hp",
        base.name,
        base.location.as_deref().unwrap_or_default(),
        base.set_code,
        base.hp,
        base.hp
    );
    haystack.to_lowercase().contains(query)
}

#[component]
pub fn BasePicker(player: usize) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let query = RwSignal::new(String::new());
    let set_filter = RwSignal::new(None::<String>);
    let aspect_filter = RwSignal::new(None::<Aspect>);
    let is_custom_form_open = RwSignal::new(false);
    let custom_url = RwSignal::new(String::new());
    let custom_hp = RwSignal::new(DEFAULT_BASE_HP);

    let close = move || state.overlay.set(Overlay::None);
    let current = Memo::new(move |_| state.base_for(player));
    let all_bases = Memo::new(move |_| state.all_bases());
    let sets = Memo::new(move |_| all_bases.with(|bases| set_codes(bases)));
    let shown = Memo::new(move |_| {
        let query = query.get().trim().to_lowercase();
        let set = set_filter.get();
        let aspect = aspect_filter.get();
        all_bases.with(|bases| {
            bases
                .iter()
                .filter(|b| set.as_ref().is_none_or(|set| &b.set_code == set))
                .filter(|b| aspect.is_none_or(|aspect| b.aspect == aspect))
                .filter(|b| matches_query(b, &query))
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    let choose = move |base_id: String| {
        state
            .game
            .update(|g| g.players[player].base_id = Some(base_id));
        close();
    };
    let chosen_hp = move || {
        custom_hp
            .get_untracked()
            .clamp(CUSTOM_HP_MIN, CUSTOM_HP_MAX)
    };
    let add_custom = move |name: String, hp: u32, image_url: String| {
        let id = format!("CUSTOM-{}", js_sys::Date::now() as u64);
        let base = new_custom_base(id.clone(), name, hp, image_url);
        state.custom_bases.update(|bases| bases.insert(0, base));
        // The picker may have closed while an image was loading; then the base is kept but no seat changes.
        if state.overlay.get_untracked() == Overlay::BasePicker(player) {
            choose(id);
        }
    };
    let use_link = move |_| {
        let url = custom_url.get_untracked().trim().to_string();
        if !url.is_empty() {
            add_custom(state.t(Msg::CustomBase).to_string(), chosen_hp(), url);
        }
    };
    let use_file = move |event: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        let name = file
            .name()
            .rsplit_once('.')
            .map(|(stem, _)| stem.to_string())
            .unwrap_or_else(|| file.name());
        let Ok(reader) = web_sys::FileReader::new() else {
            return;
        };
        let hp = chosen_hp();
        let reader_in_load = reader.clone();
        let on_load = Closure::once(move || {
            if let Some(data_url) = reader_in_load.result().ok().and_then(|r| r.as_string()) {
                add_custom(name, hp, data_url);
            }
        });
        reader.set_onload(Some(on_load.as_ref().unchecked_ref()));
        on_load.forget();
        if let Err(error) = reader.read_as_data_url(&file) {
            leptos::logging::warn!("Could not read the chosen image: {error:?}");
        }
    };

    let filter_pill = move |label: Signal<String>,
                            is_on: Signal<bool>,
                            dot: Option<&'static str>,
                            on_pick: Callback<()>| {
        view! {
            <button class="pill" class:pill--on=is_on aria-pressed=move || is_on.get().to_string() on:click=move |_| on_pick.run(())>
                {dot.map(|color| view! { <span class="pill__dot" style=format!("background:{color}")></span> })}
                {label}
            </button>
        }
    };

    view! {
        <section class="picker" role="dialog" aria-modal="true" aria-labelledby="picker-title">
            <div class="picker__header">
                <div class="picker__heading">
                    <h1 id="picker-title" class="sheet__title">{move || state.t(Msg::ChooseBase)}</h1>
                    <span class="picker__current">
                        {move || {
                            let name = current.with(|b| b.as_ref().map(|b| b.name.clone()).unwrap_or_default());
                            i18n::current_base(state.locale(), player + 1, &name)
                        }}
                    </span>
                </div>
                <button
                    class="icon-button icon-button--round"
                    class:icon-button--busy=move || state.bases_status.get() == BasesStatus::Loading
                    aria-label=move || state.t(Msg::RefreshBases)
                    title=move || state.t(Msg::RefreshBases)
                    on:click=move |_| state.load_bases(true)
                >
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                        <path d="M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5"></path>
                    </svg>
                </button>
                <button class="icon-button icon-button--round" aria-label=move || state.t(Msg::Close) on:click=move |_| close()>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                        <path d="M6 6l12 12M18 6L6 18"></path>
                    </svg>
                </button>
            </div>

            <label class="search">
                <span class="visually-hidden">{move || state.t(Msg::SearchBases)}</span>
                <svg class="search__icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                    <circle cx="11" cy="11" r="7"></circle>
                    <path d="M20 20l-4-4"></path>
                </svg>
                <input
                    class="search__input"
                    type="search"
                    placeholder=move || state.t(Msg::SearchPlaceholder)
                    prop:value=query
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
            </label>

            <div class="pill-row">
                {filter_pill(
                    Signal::derive(move || state.t(Msg::AllSets).to_string()),
                    Signal::derive(move || set_filter.with(Option::is_none)),
                    None,
                    Callback::new(move |_| set_filter.set(None)),
                )}
                <For each=move || sets.get() key=|code| code.clone() let:code>
                    {
                        let value = code.clone();
                        filter_pill(
                            Signal::derive(move || code.clone()),
                            Signal::derive({
                                let value = value.clone();
                                move || set_filter.with(|s| s.as_ref() == Some(&value))
                            }),
                            None,
                            Callback::new(move |_| set_filter.set(Some(value.clone()))),
                        )
                    }
                </For>
            </div>
            <div class="pill-row">
                {filter_pill(
                    Signal::derive(move || state.t(Msg::AllAspects).to_string()),
                    Signal::derive(move || aspect_filter.with(Option::is_none)),
                    None,
                    Callback::new(move |_| aspect_filter.set(None)),
                )}
                {Aspect::ALL
                    .map(|aspect| {
                        filter_pill(
                            Signal::derive(move || aspect_label(&state, aspect).to_string()),
                            Signal::derive(move || aspect_filter.get() == Some(aspect)),
                            Some(aspect_colors(aspect).light),
                            Callback::new(move |_| aspect_filter.set(Some(aspect))),
                        )
                    })}
            </div>

            <div class="picker__results">
                <Show
                    when=move || !all_bases.with(Vec::is_empty)
                    fallback=move || {
                        let message = move || match state.bases_status.get() {
                            BasesStatus::Failed => state.t(Msg::BasesNotLoaded),
                            _ => state.t(Msg::LoadingBases),
                        };
                        view! { <p class="picker__empty">{message}</p> }
                    }
                >
                    <div class="picker__grid">
                        <For each=move || shown.get() key=|base| base.id.clone() let:base>
                            <BaseTile base=base player=player on_choose=Callback::new(choose) />
                        </For>
                    </div>
                    <Show when=move || shown.with(Vec::is_empty)>
                        <p class="picker__empty">{move || state.t(Msg::NoBaseFound)}</p>
                    </Show>
                </Show>
            </div>

            <div class="picker__footer">
                <Show
                    when=move || is_custom_form_open.get()
                    fallback=move || view! {
                        <button class="button button--dashed" on:click=move |_| is_custom_form_open.set(true)>
                            {move || state.t(Msg::AddCustomBase)}
                        </button>
                    }
                >
                    <div class="custom-base">
                        <input
                            class="custom-base__url"
                            type="url"
                            placeholder=move || state.t(Msg::ImageLink)
                            aria-label=move || state.t(Msg::ImageLink)
                            prop:value=custom_url
                            on:input=move |ev| custom_url.set(event_target_value(&ev))
                        />
                        <input
                            class="custom-base__hp"
                            type="number"
                            min=CUSTOM_HP_MIN
                            max=CUSTOM_HP_MAX
                            aria-label="HP"
                            prop:value=move || custom_hp.get().to_string()
                            on:input=move |ev| {
                                if let Ok(hp) = event_target_value(&ev).parse::<u32>() {
                                    custom_hp.set(hp);
                                }
                            }
                        />
                        <button class="button button--primary button--compact" on:click=use_link>
                            {move || state.t(Msg::UseLink)}
                        </button>
                        <label class="button button--compact">
                            {move || state.t(Msg::ChooseImage)}
                            <input class="visually-hidden" type="file" accept="image/*" on:change=use_file />
                        </label>
                    </div>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn BaseTile(base: Base, player: usize, on_choose: Callback<String>) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let id = base.id.clone();
    let is_current = Memo::new({
        let id = id.clone();
        move |_| state.base_for(player).is_some_and(|b| b.id == id)
    });
    let fallback = fallback_image(&base);
    let has_failed = RwSignal::new(false);
    let image = {
        let url = base.image_url.clone();
        move || match (&url, has_failed.get()) {
            (Some(url), false) => url.clone(),
            _ => fallback.clone(),
        }
    };
    let detail = match &base.location {
        Some(location) => format!("{} · {location} · {} HP", base.set_code, base.hp),
        None => format!("{} · {} HP", base.set_code, base.hp),
    };
    let label = base.name.clone();
    view! {
        <button class="tile" class:tile--on=is_current aria-pressed=move || is_current.get().to_string() on:click=move |_| on_choose.run(id.clone())>
            <img class="tile__image" src=image alt="" loading="lazy" on:error=move |_| has_failed.set(true) />
            <span class="tile__caption">
                <span class="tile__text">
                    <span class="tile__name">{label}</span>
                    <span class="tile__detail">{detail}</span>
                </span>
                <span class="tile__dot" style=format!("background:{}", aspect_colors(base.aspect).light)></span>
            </span>
        </button>
    }
}
