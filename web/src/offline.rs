//! Registers the service worker (`sw.js`) that keeps the app working without a connection.

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Release builds only: in development the cached files would hide every change.
pub fn register_service_worker() {
    if cfg!(debug_assertions) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    // `navigator.serviceWorker` is missing on plain http and in some private windows.
    let container = js_sys::Reflect::get(&window.navigator(), &JsValue::from_str("serviceWorker"))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null());
    let Some(container) = container else {
        return;
    };
    let register = js_sys::Reflect::get(&container, &JsValue::from_str("register"))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Function>().ok());
    let Some(register) = register else {
        return;
    };
    let Ok(promise) = register.call1(&container, &JsValue::from_str("sw.js")) else {
        return;
    };
    let Ok(promise) = promise.dyn_into::<js_sys::Promise>() else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(error) = JsFuture::from(promise).await {
            leptos::logging::warn!("Offline support is not available: {error:?}");
        }
    });
}
