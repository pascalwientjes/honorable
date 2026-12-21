//! Frozen pre-database schedule, used only by the one-time migration export and parity tests.
//! This module is excluded from WebAssembly builds. Live calendar views use database records only.
use super::schedule::*;

const EVENING: Option<(&str, &str)> = Some(("19:00", "23:00"));
const HOLIDAY_CLOSURES: [Day; 3] = [
    Day::new(2026, 12, 25),
    Day::new(2026, 12, 26),
    Day::new(2027, 1, 1),
];

fn weekdays_of_month(year: i32, month: u32, weekday: u32) -> Vec<Day> {
    let first = Day::new(year, month, 1);
    let first_match = 1 + (weekday + 7 - first.weekday()) % 7;
    (first_match..=Day::days_in_month(year, month))
        .step_by(7)
        .map(|day| Day::new(year, month, day))
        .collect()
}

fn weekdays_of_year(year: i32, weekday: u32) -> Vec<Day> {
    (1..=12)
        .flat_map(|month| weekdays_of_month(year, month, weekday))
        .collect()
}

/// Every event of a year, by date, then by title as the old calendar sorted them.
pub fn year_events(year: i32) -> Vec<Event> {
    const WEDNESDAY: u32 = 3;
    const FRIDAY: u32 = 5;
    let regional_opening = (year == 2026).then_some(Day::new(2026, 10, 30));
    let mut events = Vec::new();

    for month in 1..=12 {
        let fridays = weekdays_of_month(year, month, FRIDAY);
        for (index, &day) in fridays.iter().enumerate() {
            if index == 1 || index == 3 {
                events.push(Event {
                    custom: None,
                    id: format!("twin-suns-{day}"),
                    day,
                    kind: Kind::TwinSuns,
                    venue: Venue::GamerzParadize,
                    detail: Detail::FridayTwinSuns { second: index == 1 },
                    time: EVENING,
                    url: None,
                });
            } else if Some(day) != regional_opening {
                events.push(Event {
                    custom: None,
                    id: format!("premier-{day}"),
                    day,
                    kind: Kind::Premier,
                    venue: Venue::GamerzParadize,
                    detail: Detail::FridayPremier,
                    time: EVENING,
                    url: None,
                });
            }
        }
    }

    // Wednesdays at Spelkwartier rotate through the year: Premier, Twin Suns, Premier, Draft.
    const ROTATION: [Kind; 4] = [Kind::Premier, Kind::TwinSuns, Kind::Premier, Kind::Draft];
    for (index, day) in weekdays_of_year(year, WEDNESDAY).into_iter().enumerate() {
        events.push(Event {
            custom: None,
            id: format!("spelkwartier-{day}"),
            day,
            kind: ROTATION[index % ROTATION.len()],
            venue: Venue::Spelkwartier,
            detail: Detail::Wednesday,
            time: EVENING,
            url: Some("https://spelkwartier.nl/"),
        });
    }

    if year == 2026 {
        for (index, day) in [
            Day::new(2026, 10, 30),
            Day::new(2026, 10, 31),
            Day::new(2026, 11, 1),
        ]
        .into_iter()
        .enumerate()
        {
            events.push(Event {
                custom: None,
                id: format!("regional-{day}"),
                day,
                kind: Kind::Regional,
                venue: Venue::Jaarbeurs,
                detail: Detail::RegionalDay(index as u32 + 1),
                time: None,
                url: Some(REGIONAL_URL),
            });
        }
        events.push(Event {
            custom: None,
            id: "icons-release-2026-11-20".into(),
            day: Day::new(2026, 11, 20),
            kind: Kind::Release,
            venue: Venue::Online,
            detail: Detail::IconsRelease,
            time: None,
            url: Some(ICONS_URL),
        });
    }

    for (replaces, event) in one_off_events(year) {
        if let Some(replaces) = replaces {
            events.retain(|e| e.id != replaces);
        }
        events.push(event);
    }

    events.retain(|event| !HOLIDAY_CLOSURES.contains(&event.day));
    events.sort_by(|a, b| {
        a.day
            .cmp(&b.day)
            .then_with(|| english_title(a).cmp(english_title(b)))
    });
    events
}

/// Events that happen once, each with the id of the regular event it takes the place of, if any.
fn one_off_events(year: i32) -> Vec<(Option<&'static str>, Event)> {
    match year {
        2026 => vec![(
            Some("premier-2026-12-18"),
            Event {
                custom: None,
                id: "free-twin-suns-2026-12-18".into(),
                day: Day::new(2026, 12, 18),
                kind: Kind::TwinSuns,
                venue: Venue::GamerzParadize,
                detail: Detail::FreeTwinSuns,
                time: EVENING,
                url: None,
            },
        )],
        2027 => vec![
            (
                Some("premier-2027-02-05"),
                Event {
                    custom: None,
                    id: "legacy-prerelease-gamerzparadize-2027-02-05".into(),
                    day: Day::new(2027, 2, 5),
                    kind: Kind::Prerelease,
                    venue: Venue::GamerzParadize,
                    detail: Detail::LegacyPrereleaseGamerzParadize,
                    time: Some(("18:00", "22:00")),
                    url: Some("https://www.facebook.com/events/1715521903539502"),
                },
            ),
            (
                Some("spelkwartier-2027-02-10"),
                Event {
                    custom: None,
                    id: "legacy-prerelease-spelkwartier-2027-02-10".into(),
                    day: Day::new(2027, 2, 10),
                    kind: Kind::Prerelease,
                    venue: Venue::Spelkwartier,
                    detail: Detail::LegacyPrereleaseSpelkwartier,
                    time: Some(("18:30", "22:30")),
                    url: Some("https://spelkwartier.nl/"),
                },
            ),
            (
                None,
                Event {
                    custom: None,
                    id: "legacy-release-2027-02-12".into(),
                    day: Day::new(2027, 2, 12),
                    kind: Kind::Release,
                    venue: Venue::Online,
                    detail: Detail::LegacyRelease,
                    time: None,
                    url: Some(LEGACY_URL),
                },
            ),
        ],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_know_their_weekday_and_count() {
        assert_eq!(Day::new(2026, 12, 13).weekday(), 0);
        assert_eq!(Day::new(2026, 12, 16).weekday(), 3);
        assert_eq!(Day::new(2027, 1, 1).weekday(), 5);
        assert_eq!(Day::days_in_month(2028, 2), 29);
        assert_eq!(Day::new(2026, 12, 31).add_days(1), Day::new(2027, 1, 1));
        assert_eq!(Day::new(2027, 3, 1).add_days(-1), Day::new(2027, 2, 28));
        assert_eq!(Day::new(2026, 12, 13).month_start(1), Day::new(2027, 1, 1));
        assert_eq!(Day::new(2026, 1, 13).month_start(-1), Day::new(2025, 12, 1));
        assert_eq!(Day::new(2026, 3, 9).to_string(), "2026-03-09");
    }

    fn on(year: i32, month: u32, day: u32) -> Vec<(String, Kind)> {
        year_events(year)
            .into_iter()
            .filter(|e| e.day == Day::new(year, month, day))
            .map(|e| (e.id, e.kind))
            .collect()
    }

    #[test]
    fn second_and_fourth_friday_are_twin_suns_the_others_premier() {
        assert_eq!(
            on(2026, 12, 4),
            vec![("premier-2026-12-04".into(), Kind::Premier)]
        );
        assert_eq!(
            on(2026, 12, 11),
            vec![("twin-suns-2026-12-11".into(), Kind::TwinSuns)]
        );
        assert_eq!(
            on(2026, 11, 20)
                .iter()
                .filter(|(_, k)| *k == Kind::Premier)
                .count(),
            1
        );
        assert_eq!(
            on(2026, 11, 27),
            vec![("twin-suns-2026-11-27".into(), Kind::TwinSuns)]
        );
    }

    #[test]
    fn the_calendar_has_no_events_on_the_2026_2027_holiday_closures() {
        assert!(on(2026, 12, 25).is_empty());
        assert!(on(2026, 12, 26).is_empty());
        assert!(on(2027, 1, 1).is_empty());
    }

    #[test]
    fn wednesdays_rotate_through_the_year() {
        // The first Wednesdays of 2027: 6, 13, 20, 27 January, then 3 February starts over.
        let kinds: Vec<Kind> = [6, 13, 20, 27]
            .iter()
            .map(|&d| on(2027, 1, d)[0].1)
            .chain([on(2027, 2, 3)[0].1])
            .collect();
        assert_eq!(
            kinds,
            vec![
                Kind::Premier,
                Kind::TwinSuns,
                Kind::Premier,
                Kind::Draft,
                Kind::Premier
            ]
        );
        assert_eq!(on(2026, 12, 16)[0].0, "spelkwartier-2026-12-16");
    }

    #[test]
    fn the_regional_replaces_its_opening_friday_premier() {
        let opening = on(2026, 10, 30);
        assert_eq!(
            opening,
            vec![("regional-2026-10-30".into(), Kind::Regional)]
        );
        assert_eq!(
            on(2026, 11, 20)
                .iter()
                .filter(|(_, k)| *k == Kind::Release)
                .count(),
            1
        );
        assert!(year_events(2027).iter().all(|e| e.kind != Kind::Regional));
    }

    fn find(id: &str) -> Event {
        let year = id.rsplit('-').nth(2).and_then(|y| y.parse().ok()).unwrap();
        year_events(year)
            .into_iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("no event {id}"))
    }

    #[test]
    fn the_free_twin_suns_replaces_the_premier_of_18_december() {
        assert_eq!(
            on(2026, 12, 18),
            vec![("free-twin-suns-2026-12-18".into(), Kind::TwinSuns)]
        );
        let event = find("free-twin-suns-2026-12-18");
        assert_eq!(event.venue, Venue::GamerzParadize);
        assert_eq!(event.detail, Detail::FreeTwinSuns);
        assert_eq!(event.time, Some(("19:00", "23:00")));
    }

    #[test]
    fn legacy_of_skywalker_releases_on_12_february_2027() {
        let event = find("legacy-release-2027-02-12");
        assert_eq!(event.kind, Kind::Release);
        assert_eq!(event.time, None);
        assert_eq!(event.url, Some(LEGACY_URL));
        // The Friday night itself stays.
        assert!(on(2027, 2, 12).contains(&("twin-suns-2027-02-12".into(), Kind::TwinSuns)));
    }

    #[test]
    fn the_spelkwartier_prerelease_replaces_its_wednesday() {
        assert_eq!(
            on(2027, 2, 10),
            vec![(
                "legacy-prerelease-spelkwartier-2027-02-10".into(),
                Kind::Prerelease
            )]
        );
        let event = find("legacy-prerelease-spelkwartier-2027-02-10");
        assert_eq!(event.venue, Venue::Spelkwartier);
        assert_eq!(event.detail, Detail::LegacyPrereleaseSpelkwartier);
        assert_eq!(event.time, Some(("18:30", "22:30")));
        assert_eq!(event.kind.group(), Group::Special);
    }

    #[test]
    fn the_gamerzparadize_prerelease_replaces_the_premier_of_5_february() {
        assert_eq!(
            on(2027, 2, 5),
            vec![(
                "legacy-prerelease-gamerzparadize-2027-02-05".into(),
                Kind::Prerelease
            )]
        );
        let event = find("legacy-prerelease-gamerzparadize-2027-02-05");
        assert_eq!(event.venue, Venue::GamerzParadize);
        assert_eq!(event.detail, Detail::LegacyPrereleaseGamerzParadize);
        assert_eq!(event.time, Some(("18:00", "22:00")));
        assert_eq!(
            event.url,
            Some("https://www.facebook.com/events/1715521903539502")
        );
    }

    #[test]
    fn the_2027_schedule_skips_new_years_day() {
        let events = year_events(2027);
        let wednesdays = events
            .iter()
            .filter(|e| e.venue == Venue::Spelkwartier)
            .count();
        let fridays = events
            .iter()
            .filter(|e| e.venue == Venue::GamerzParadize)
            .count();
        assert_eq!(wednesdays, 52);
        assert_eq!(fridays, 52);
        assert!(events.windows(2).all(|w| w[0].day <= w[1].day));
    }
}
