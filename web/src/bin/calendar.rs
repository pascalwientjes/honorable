fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(twin_suns::calendar::CalendarPage);
    twin_suns::offline::register_service_worker();
}
