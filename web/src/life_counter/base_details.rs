use leptos::prelude::*;

use super::bases::{ApiEffects, Base, BaseSource};
use super::card_art::fallback_image;
use super::game::Rotation;
use super::{LifeCounter, Overlay};
use crate::i18n::Msg;

#[component]
pub(super) fn BaseDetails(base: Base, initial_rotation: Rotation) -> impl IntoView {
    let state = expect_context::<LifeCounter>();
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let rotation = RwSignal::new(initial_rotation);
    Effect::new(move |_| {
        if let Some(dialog) = dialog.get() {
            let _ = dialog.show_modal();
        }
    });

    let image_failed = RwSignal::new(false);
    let fallback = fallback_image(&base);
    let image_url = base.image_url;
    let image = move || match &image_url {
        Some(url) if !image_failed.get() => url.clone(),
        _ => fallback.clone(),
    };
    let effects = LocalResource::new(move || {
        let cached = base.effects.clone();
        let official = base.source == BaseSource::Swuapi;
        let id = base.api_uuid.as_ref().unwrap_or(&base.id).clone();
        async move {
            match cached {
                Some(effects) => Ok(effects),
                None if official => fetch_effects(&id).await,
                None => Err(()),
            }
        }
    });

    view! {
        <dialog
            node_ref=dialog
            class="base-details"
            class:base-details--sideways=move || rotation.get().is_sideways()
            style=move || format!("--rotation:{}deg", rotation.get().degrees())
            aria-labelledby="base-details-title"
            on:close=move |_| state.overlay.set(Overlay::None)
        >
            <div class="base-details__stage">
                <div class="base-details__frame">
                    <div class="base-details__panel">
                        <header class="base-details__header">
                            <h2 class="sheet__title" id="base-details-title">{base.name.clone()}</h2>
                        </header>
                        <img class="base-details__image" src=image alt=base.name on:error=move |_| image_failed.set(true) />
                        <div class="base-details__effects" aria-live="polite">
                            {move || match effects.get() {
                                Some(Ok(lines)) if !lines.is_empty() => lines.into_iter().map(|line| {
                                    view! { <p>{line}</p> }
                                }).collect_view().into_any(),
                                status => {
                                    let label = match status {
                                        None => Msg::LoadingBaseEffects,
                                        Some(Ok(_)) => Msg::NoBaseEffects,
                                        Some(Err(())) => Msg::BaseEffectsUnavailable,
                                    };
                                    view! { <p>{state.t(label)}</p> }.into_any()
                                }
                            }}
                        </div>
                    </div>
                </div>
            </div>
            <form class="base-details__controls" method="dialog">
                <button type="button" class="icon-button" on:click=move |_| rotation.update(|turn| *turn = turn.next())>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                        <path d="M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5"></path>
                    </svg>
                    {move || state.t(Msg::RotateBaseDetails)}
                </button>
                <button type="submit" class="icon-button" autofocus>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                        <path d="M6 6l12 12M18 6L6 18"></path>
                    </svg>
                    {move || state.t(Msg::Close)}
                </button>
            </form>
        </dialog>
    }
}

async fn fetch_effects(id: &str) -> Result<Vec<String>, ()> {
    let id = js_sys::encode_uri_component(id);
    let response = gloo_net::http::Request::get(&format!("https://api.swuapi.com/cards/{id}"))
        .send()
        .await
        .map_err(|_| ())?;
    if !response.ok() {
        return Err(());
    }
    let effects: ApiEffects = response.json().await.map_err(|_| ())?;
    Ok(effects.into_lines())
}
