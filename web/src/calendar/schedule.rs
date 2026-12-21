//! Database-backed calendar records and date arithmetic.
//! The frozen pre-database schedule lives in `legacy`, solely for migration checks.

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

pub(super) const REGIONAL_URL: &str =
    "https://www.fanfinity.gg/event/star-wars-unlimited-regional-championship-utrecht-2026/";
pub(super) const ICONS_URL: &str = "https://starwarsunlimited.com/articles/unlimited-icons";
#[cfg(not(target_arch = "wasm32"))]
pub(super) const LEGACY_URL: &str = "https://starwarsunlimited.com/articles/legacy-of-skywalker";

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Event {
    pub custom: Option<ManagedEvent>,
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
    pub fn website(&self) -> &str {
        self.custom
            .as_ref()
            .map(|e| e.url.as_str())
            .filter(|u| !u.is_empty())
            .or(self.url)
            .unwrap_or(self.venue.info().website)
    }
}

/// The English title, which also orders events on the same day the way the old calendar did.
pub fn english_title(event: &Event) -> &str {
    super::text::title(crate::i18n::Locale::En, event)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedEvent {
    pub id: String,
    pub date: String,
    pub kind: String,
    pub venue: String,
    pub title_en: String,
    pub title_nl: String,
    pub description_en: String,
    pub description_nl: String,
    pub start: String,
    pub end: String,
    pub url: String,
    pub deleted: bool,
    #[serde(default)]
    pub repeat_en: String,
    #[serde(default)]
    pub repeat_nl: String,
}
impl Event {
    pub fn timing(&self) -> Option<(&str, &str)> {
        match &self.custom {
            Some(e) if e.start.is_empty() => None,
            Some(e) => Some((&e.start, &e.end)),
            None => self.time,
        }
    }
    pub fn managed(&self) -> ManagedEvent {
        use crate::i18n::Locale::{En, Nl};
        ManagedEvent {
            id: self.id.clone(),
            date: self.day.to_string(),
            kind: format!("{:?}", self.kind),
            venue: format!("{:?}", self.venue),
            title_en: super::text::title(En, self).into(),
            title_nl: super::text::title(Nl, self).into(),
            description_en: super::text::description(En, self),
            description_nl: super::text::description(Nl, self),
            start: self.timing().map(|t| t.0).unwrap_or("").into(),
            end: self.timing().map(|t| t.1).unwrap_or("").into(),
            url: self.website().into(),
            deleted: false,
            repeat_en: super::text::repeat(En, self).into(),
            repeat_nl: super::text::repeat(Nl, self).into(),
        }
    }
}
pub fn database_events(year: i32, changes: &[ManagedEvent]) -> Vec<Event> {
    let mut events: Vec<Event> = Vec::new();
    for change in changes {
        events.retain(|e| e.id != change.id);
        if change.deleted {
            continue;
        }
        let parts: Vec<u32> = change
            .date
            .split('-')
            .filter_map(|s| s.parse().ok())
            .collect();
        if parts.len() != 3 || parts[0] as i32 != year {
            continue;
        }
        let kind = match change.kind.as_str() {
            "TwinSuns" => Kind::TwinSuns,
            "Premier" => Kind::Premier,
            "Draft" => Kind::Draft,
            "Regional" => Kind::Regional,
            "Release" => Kind::Release,
            _ => Kind::Prerelease,
        };
        let venue = match change.venue.as_str() {
            "GamerzParadize" => Venue::GamerzParadize,
            "Spelkwartier" => Venue::Spelkwartier,
            "Jaarbeurs" => Venue::Jaarbeurs,
            _ => Venue::Online,
        };
        events.push(Event {
            custom: Some(change.clone()),
            id: change.id.clone(),
            day: Day::new(year, parts[1], parts[2]),
            kind,
            venue,
            detail: Detail::Wednesday,
            time: None,
            url: None,
        });
    }
    events.sort_by(|a, b| {
        a.day
            .cmp(&b.day)
            .then_with(|| english_title(a).cmp(english_title(b)))
    });
    events
}

#[cfg(test)]
mod managed_tests {
    use super::*;
    #[test]
    fn edits_move_across_years_and_cancellations_do_not_reappear() {
        let event = super::super::legacy::year_events(2027)
            .into_iter()
            .find(|e| e.id == "premier-2027-01-15")
            .unwrap();
        let mut change = event.managed();
        change.date = "2028-02-29".into();
        change.title_en = "Moved event".into();
        change.start = "18:00".into();
        assert!(
            !database_events(2027, &[change.clone()])
                .iter()
                .any(|e| e.id == event.id)
        );
        let events = database_events(2028, &[change.clone()]);
        let moved = events.iter().find(|e| e.id == event.id).unwrap();
        assert_eq!(moved.day, Day::new(2028, 2, 29));
        assert_eq!(english_title(moved), "Moved event");
        assert_eq!(moved.timing(), Some(("18:00", "23:00")));
        let file = super::super::ics::calendar(
            &[moved.clone()],
            "Events",
            crate::i18n::Locale::En,
            "20270101T000000Z",
        );
        assert!(file.contains("UID:premier-2027-01-15@holotable"));
        assert!(file.contains("DTSTART:20280229T180000"));
        change.deleted = true;
        assert!(
            !database_events(2028, &[change])
                .iter()
                .any(|e| e.id == event.id)
        );
    }
}
