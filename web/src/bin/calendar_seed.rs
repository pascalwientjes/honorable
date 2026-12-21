#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let out = std::env::args().nth(1).expect("output directory");
    std::fs::create_dir_all(&out).unwrap();
    for year in 2020..=2100 {
        let events: Vec<_> = twin_suns::calendar::legacy::year_events(year)
            .iter()
            .map(|e| e.managed())
            .collect();
        std::fs::write(
            format!("{out}/{year}.json"),
            serde_json::to_string(&events).unwrap(),
        )
        .unwrap();
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}
