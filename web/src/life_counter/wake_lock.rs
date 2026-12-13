use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeLockStatus {
    Inactive,
    Requesting,
    Active,
    /// The browser has no Screen Wake Lock API.
    Unsupported,
}

/// Asks the browser to keep the screen on. Browsers only allow this after a user gesture and drop it
/// when the page is hidden, so the caller requests it again on every tap and when the page shows again.
pub fn request(status: RwSignal<WakeLockStatus>) {
    if matches!(
        status.get_untracked(),
        WakeLockStatus::Active | WakeLockStatus::Requesting | WakeLockStatus::Unsupported
    ) {
        return;
    }
    let navigator = window().navigator();
    let wake_lock =
        js_sys::Reflect::get(&navigator, &"wakeLock".into()).unwrap_or(JsValue::UNDEFINED);
    let request = js_sys::Reflect::get(&wake_lock, &"request".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    let Some(request) = request else {
        status.set(WakeLockStatus::Unsupported);
        return;
    };
    let Ok(promise) = request.call1(&wake_lock, &"screen".into()) else {
        return;
    };
    status.set(WakeLockStatus::Requesting);
    spawn_local(async move {
        match JsFuture::from(js_sys::Promise::from(promise)).await {
            Ok(sentinel) => {
                status.set(WakeLockStatus::Active);
                let on_release =
                    Closure::<dyn Fn()>::new(move || status.set(WakeLockStatus::Inactive));
                let target: web_sys::EventTarget = sentinel.unchecked_into();
                let _ = target.add_event_listener_with_callback(
                    "release",
                    on_release.as_ref().unchecked_ref(),
                );
                // The sentinel lives as long as the lock; the listener has to as well.
                on_release.forget();
            }
            // Refused without a user gesture or while hidden; the next tap tries again.
            Err(_) => status.set(WakeLockStatus::Inactive),
        }
    });
}
