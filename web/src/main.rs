mod i18n;
mod life_counter;
mod offline;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(life_counter::LifeCounterPage);
    offline::register_service_worker();
}
