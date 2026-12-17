//! The SWU Arnhem events: the weekly nights at Spelkwartier and GamerzParadize, the Utrecht Regional and set
//! releases. The same rules as the old calendar (`calendar-page.js`), event ids included, so calendar files a
//! player already imported update instead of doubling up.

use std::fmt;

/// A calendar day, without a time or time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    pub year: i32,
    /// 1–12.
    pub month: u32,
    pub day: u32,
}

impl Day {
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    pub fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            4 | 6 | 9 | 11 => 30,
            2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// 0 = Sunday … 6 = Saturday.
    pub fn weekday(self) -> u32 {
        const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = if self.month < 3 {
            self.year - 1
        } else {
            self.year
        };
        let w = year + year / 4 - year / 100
            + year / 400
            + OFFSETS[self.month as usize - 1]
            + self.day as i32;
        w.rem_euclid(7) as u32
    }

    /// Days since 1970-01-01, for counting and stepping.
    pub fn ordinal(self) -> i64 {
        let (y, m) = if self.month <= 2 {
            (self.year as i64 - 1, self.month as i64 + 9)
        } else {
            (self.year as i64, self.month as i64 - 3)
        };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * m + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_ordinal(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_ordinal(self.ordinal() + days)
    }

    /// The first day of the month `months` away from this day's month.
    pub fn month_start(self, months: i32) -> Self {
        let index = self.year * 12 + self.month as i32 - 1 + months;
        Self::new(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
    }
}

impl fmt::Display for Day {
    /// `YYYY-MM-DD`, as event ids and file names use it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    TwinSuns,
    Premier,
    Draft,
    Regional,
    Release,
    Prerelease,
}

/// The groups players filter on and pick for their own calendar: regionals, releases and prereleases go together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    TwinSuns,
    Premier,
    Draft,
    Special,
}

impl Group {
    pub const ALL: [Group; 4] = [
        Group::TwinSuns,
        Group::Premier,
        Group::Draft,
        Group::Special,
    ];
}

impl Kind {
    pub fn group(self) -> Group {
        match self {
            Kind::TwinSuns => Group::TwinSuns,
            Kind::Premier => Group::Premier,
            Kind::Draft => Group::Draft,
            Kind::Regional | Kind::Release | Kind::Prerelease => Group::Special,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Venue {
    GamerzParadize,
    Spelkwartier,
    Jaarbeurs,
    Online,
}

pub struct VenueInfo {
    pub name: &'static str,
    pub address: Option<&'static str>,
    pub website: &'static str,
    pub directions: Option<&'static str>,
}

const REGIONAL_URL: &str =
    "https://www.fanfinity.gg/event/star-wars-unlimited-regional-championship-utrecht-2026/";
const ICONS_URL: &str = "https://starwarsunlimited.com/articles/unlimited-icons";
const LEGACY_URL: &str = "https://starwarsunlimited.com/articles/legacy-of-skywalker";

impl Venue {
    pub fn info(self) -> VenueInfo {
        match self {
            Venue::GamerzParadize => VenueInfo {
                name: "GamerzParadize",
                address: Some("Looierstraat 50, 6811 AZ Arnhem"),
                website: "https://gamerzparadize.nl/",
                directions: Some(
                    "https://www.google.com/maps/dir/?api=1&destination=Looierstraat+50%2C+6811AZ+Arnhem",
                ),
            },
            Venue::Spelkwartier => VenueInfo {
                name: "Spelkwartier",
                address: Some("Steenstraat 4, 6828 CJ Arnhem"),
                website: "https://spelkwartier.nl/",
                directions: Some(
                    "https://www.google.com/maps/dir/?api=1&destination=Steenstraat+4%2C+6828+CJ+Arnhem",
                ),
            },
            Venue::Jaarbeurs => VenueInfo {
                name: "Jaarbeurs",
                address: Some("Jaarbeursplein, 3521 AL Utrecht"),
                website: REGIONAL_URL,
                directions: Some(
                    "https://www.google.com/maps/dir/?api=1&destination=Jaarbeursplein%2C+3521+AL+Utrecht",
                ),
            },
            Venue::Online => VenueInfo {
                name: "Online",
                address: None,
                website: ICONS_URL,
                directions: None,
            },
        }
    }
}

/// What the event is, for its description: the words are chosen per language by the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Twin Suns at GamerzParadize: true on the second Friday, false on the fourth.
    FridayTwinSuns {
        second: bool,
    },
    FridayPremier,
    Wednesday,
    /// Day 1, 2 or 3.
    RegionalDay(u32),
    IconsRelease,
    /// Free entry, as a thank-you to the community for collecting the empty cans.
    FreeTwinSuns,
    LegacyRelease,
    LegacyPrereleaseGamerzParadize,
    /// Its date is not announced by the store yet.
    LegacyPrereleaseSpelkwartier,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub day: Day,
    pub kind: Kind,
    pub venue: Venue,
    pub detail: Detail,
    /// `None` for all-day events; else start and end as `HH:MM`.
    pub time: Option<(&'static str, &'static str)>,
    /// A link for the event itself, when it has its own page.
    pub url: Option<&'static str>,
}

impl Event {
    pub fn website(&self) -> &'static str {
        self.url.unwrap_or(self.venue.info().website)
    }
}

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

/// The English title, which also orders events on the same day the way the old calendar did.
pub fn english_title(event: &Event) -> &'static str {
    super::text::title(crate::i18n::Locale::En, event)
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
